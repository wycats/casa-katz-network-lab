//! Omada Controller OpenAPI client.
//!
//! Uses the official Omada OpenAPI with client credentials authentication.

use futures_util::TryStreamExt;
use reqwest::Client;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

pub use omada_openapi::types as openapi_types;

use crate::Error;

/// Recursively redact sensitive credential fields in JSON payloads before logging or saving.
pub fn redact_secrets(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map.iter_mut() {
                let key_lower = k.to_ascii_lowercase();
                let is_secret = matches!(
                    key_lower.as_str(),
                    "securitykey"
                        | "password"
                        | "passphrase"
                        | "client_secret"
                        | "clientsecret"
                        | "secret"
                        | "accesstoken"
                        | "refreshtoken"
                        | "radiussecret"
                );
                if is_secret {
                    if let serde_json::Value::String(s) = v
                        && !s.is_empty()
                    {
                        *v = serde_json::Value::String("[REDACTED]".to_string());
                    }
                } else {
                    redact_secrets(v);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items.iter_mut() {
                redact_secrets(item);
            }
        }
        _ => {}
    }
}

/// Convert a live `GET .../ssids/{ssidId}` payload into an `UpdateSsidBasicConfigOpenApiVo`.
///
/// Omada 6.x GET responses include empty placeholder objects (such as
/// `vlanSetting.customConfig: {}` when `mode == 0`) that fail strict deserialization
/// into nested optional structs with required fields. Normalizing empty nested objects
/// away preserves all configured fields (including `pskSetting.securityKey`).
pub fn ssid_detail_to_basic_config(
    detail: &serde_json::Value,
) -> Result<openapi_types::UpdateSsidBasicConfigOpenApiVo, Error> {
    let mut normalized = detail.clone();
    if let Some(obj) = normalized.as_object_mut() {
        obj.entry("mloEnable")
            .or_insert(serde_json::Value::Bool(false));
        let vlan_mode_zero = obj
            .get("vlanSetting")
            .and_then(|v| v.get("mode"))
            .and_then(|v| v.as_i64())
            == Some(0);
        if vlan_mode_zero {
            obj.remove("vlanId");
            if let Some(vlan_obj) = obj.get_mut("vlanSetting").and_then(|v| v.as_object_mut()) {
                vlan_obj.remove("customConfig");
            }
        }
    }
    serde_json::from_value(normalized)
        .map_err(|e| Error::OmadaApi(format!("Failed to parse SSID basic config: {}", e)))
}

/// Convert a live `GET .../lan-networks/{networkId}` payload into a `LanNetworkOpenApiVo`.
///
/// Omada 6.x detail responses return `dhcpSettings` with `ipRangePool: [{ ipaddrStart, ipaddrEnd }]`,
/// while `PATCH /openapi/v1/.../lan-networks/{networkId}` expects `dhcpSettingsVO` with top-level
/// `ipaddrStart` and `ipaddrEnd`. This helper normalizes both shapes without dropping fields.
pub fn lan_network_to_update_vo(
    detail: &serde_json::Value,
) -> Result<openapi_types::LanNetworkOpenApiVo, Error> {
    let mut normalized = detail.clone();
    if let Some(obj) = normalized.as_object_mut() {
        if obj.get("dhcpSettingsVO").is_none()
            && let Some(mut dhcp) = obj.remove("dhcpSettings")
        {
            if let Some(dhcp_obj) = dhcp.as_object_mut()
                && let Some(pool0) = dhcp_obj
                    .get("ipRangePool")
                    .and_then(|v| v.as_array())
                    .and_then(|a| a.first())
                    .cloned()
            {
                if dhcp_obj.get("ipaddrStart").is_none()
                    && let Some(s) = pool0.get("ipaddrStart")
                {
                    dhcp_obj.insert("ipaddrStart".to_string(), s.clone());
                }
                if dhcp_obj.get("ipaddrEnd").is_none()
                    && let Some(e) = pool0.get("ipaddrEnd")
                {
                    dhcp_obj.insert("ipaddrEnd".to_string(), e.clone());
                }
            }
            obj.insert("dhcpSettingsVO".to_string(), dhcp);
        }
        if obj.get("lanNeworkIpv6Config").is_none()
            && let Some(v6) = obj.get("lanNetworkIpv6Config").cloned()
        {
            obj.insert("lanNeworkIpv6Config".to_string(), v6);
        }
    }
    serde_json::from_value(normalized)
        .map_err(|e| Error::OmadaApi(format!("Failed to parse LAN network config: {}", e)))
}

/// Authenticated OpenAPI session backed by the generated `omada_openapi::Client`.
struct OpenApiSession {
    api: omada_openapi::Client,
    controller_id: String,
    site_id: String,
}

async fn decode_openapi_value(
    resp: Result<
        omada_openapi::ResponseValue<omada_openapi::ByteStream>,
        omada_openapi::Error<()>,
    >,
    context: &str,
) -> Result<serde_json::Value, Error> {
    let resp = resp.map_err(|e| Error::OmadaApi(format!("{}: {}", context, e)))?;
    let mut stream = resp.into_inner();
    let mut body = Vec::new();
    while let Some(chunk) = stream
        .try_next()
        .await
        .map_err(|e| Error::OmadaApi(format!("{} (stream): {}", context, e)))?
    {
        body.extend_from_slice(&chunk);
    }

    let api_resp: ApiResponse<serde_json::Value> = serde_json::from_slice(&body).map_err(|e| {
        let preview = String::from_utf8_lossy(&body);
        let snippet: String = preview.chars().take(240).collect();
        Error::OmadaApi(format!("{}: invalid JSON ({}): {}", context, e, snippet))
    })?;

    if api_resp.error_code != 0 {
        return Err(Error::OmadaApi(format!(
            "{} (errorCode={}): {}",
            context,
            api_resp.error_code,
            api_resp.msg.unwrap_or_else(|| "Unknown error".to_string())
        )));
    }

    Ok(api_resp.result.unwrap_or(serde_json::Value::Null))
}

/// Omada Controller OpenAPI client.
#[derive(Debug, Clone)]
pub struct OmadaClient {
    base_url: String,
    client_id: String,
    client_secret: String,
    client: Client,
    site: String,
}

/// OpenAPI token response.
#[derive(Debug, Deserialize)]
struct TokenResponse {
    #[serde(rename = "errorCode")]
    error_code: i32,
    result: Option<TokenResult>,
    msg: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TokenResult {
    #[serde(rename = "accessToken")]
    access_token: String,
}

/// Generic OpenAPI response wrapper.
#[derive(Debug, Deserialize)]
struct ApiResponse<T> {
    #[serde(rename = "errorCode")]
    error_code: i32,
    result: Option<T>,
    msg: Option<String>,
}

/// Paginated result container.
#[derive(Debug, Deserialize)]
struct PagedResult<T> {
    data: Vec<T>,
}

/// Site info from OpenAPI.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Site {
    #[serde(rename = "siteId")]
    pub site_id: String,
    pub name: String,
}

/// Client (connected device) info from Omada Controller OpenAPI.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OmadaClientInfo {
    pub mac: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub ip: Option<String>,
    /// true if connected via WiFi, false if wired
    #[serde(default)]
    pub wireless: bool,
    /// SSID name (if wireless)
    #[serde(default)]
    pub ssid: Option<String>,
    /// AP name (if wireless)
    #[serde(rename = "apName", default)]
    pub ap_name: Option<String>,
    /// Switch name (if wired)
    #[serde(rename = "switchName", default)]
    pub switch_name: Option<String>,
    /// Switch port (if wired)
    #[serde(rename = "switchPort", default)]
    pub switch_port: Option<i32>,
    /// Uptime in seconds
    #[serde(default)]
    pub uptime: Option<i64>,
    /// Download traffic in bytes
    #[serde(rename = "trafficDown", default)]
    pub traffic_down: Option<i64>,
    /// Upload traffic in bytes
    #[serde(rename = "trafficUp", default)]
    pub traffic_up: Option<i64>,
    /// Vendor/manufacturer name
    #[serde(default)]
    pub vendor: Option<String>,
    /// Signal level (0-100, wireless only)
    #[serde(rename = "signalLevel", default)]
    pub signal_level: Option<i32>,
    /// RSSI in dBm (wireless only)
    #[serde(default)]
    pub rssi: Option<i32>,
}

impl OmadaClientInfo {
    pub fn display_name(&self) -> String {
        // If name equals MAC address, treat it as no name set
        match &self.name {
            Some(name) if name != &self.mac => name.clone(),
            _ => self.mac.clone(),
        }
    }

    pub fn connection_type(&self) -> &'static str {
        if self.wireless { "Wireless" } else { "Wired" }
    }

    pub fn connected_via(&self) -> String {
        if self.wireless {
            self.ssid
                .clone()
                .or_else(|| self.ap_name.clone())
                .unwrap_or_else(|| "WiFi".to_string())
        } else {
            match (&self.switch_name, self.switch_port) {
                (Some(name), Some(port)) => format!("{} port {}", name, port),
                (Some(name), None) => name.clone(),
                _ => "Wired".to_string(),
            }
        }
    }

    pub fn uptime_str(&self) -> String {
        self.uptime
            .map(|secs| {
                let days = secs / 86400;
                let hours = (secs % 86400) / 3600;
                let mins = (secs % 3600) / 60;

                if days > 0 {
                    format!("{}d {}h {}m", days, hours, mins)
                } else if hours > 0 {
                    format!("{}h {}m", hours, mins)
                } else {
                    format!("{}m", mins)
                }
            })
            .unwrap_or_else(|| "-".to_string())
    }
}

/// Alert log entry from Omada Controller.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OmadaAlert {
    /// Alert ID
    #[serde(default)]
    pub id: Option<String>,
    /// Timestamp in milliseconds
    #[serde(default)]
    pub time: Option<i64>,
    /// Alert module: "System" or "Device"
    #[serde(default)]
    pub module: Option<String>,
    /// Alert type/name
    #[serde(rename = "type", default)]
    pub alert_type: Option<String>,
    /// Alert message content
    #[serde(default)]
    pub content: Option<String>,
    /// Whether the alert is resolved
    #[serde(default)]
    pub resolved: bool,
    /// Site name
    #[serde(rename = "siteName", default)]
    pub site_name: Option<String>,
    /// Device name (if device-related)
    #[serde(rename = "deviceName", default)]
    pub device_name: Option<String>,
    /// Device MAC (if device-related)
    #[serde(rename = "deviceMac", default)]
    pub device_mac: Option<String>,
}

impl OmadaAlert {
    pub fn timestamp_str(&self) -> String {
        self.time
            .map(|t| {
                chrono::DateTime::from_timestamp_millis(t)
                    .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                    .unwrap_or_else(|| t.to_string())
            })
            .unwrap_or_else(|| "-".to_string())
    }

    pub fn status_str(&self) -> &'static str {
        if self.resolved { "Resolved" } else { "Active" }
    }
}

/// Device info from Omada Controller OpenAPI.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OmadaDevice {
    #[serde(rename = "type")]
    pub device_type: String,
    pub mac: String,
    pub name: String,
    pub model: String,
    #[serde(rename = "modelVersion", default)]
    pub model_version: Option<String>,
    #[serde(rename = "firmwareVersion", default)]
    pub firmware_version: Option<String>,
    pub status: i32,
    #[serde(default)]
    pub ip: Option<String>,
    /// Uptime as a human-readable string (e.g., "3h 49m 27s")
    #[serde(default)]
    pub uptime: Option<String>,
}

impl OmadaDevice {
    pub fn status_str(&self) -> &'static str {
        // OpenAPI status codes: 0=disconnected, 1=connected, 14=connected (detailed)
        match self.status {
            0 => "Disconnected",
            1 => "Connected",
            2 => "Pending",
            3 => "Heartbeat Missed",
            4 => "Isolated",
            5 => "Adopt Failed",
            6 => "Adopting",
            7 => "Configuring",
            8 => "Upgrading",
            14 => "Connected",
            _ => "Unknown",
        }
    }

    pub fn device_type_str(&self) -> &'static str {
        match self.device_type.as_str() {
            "gateway" => "Gateway",
            "switch" => "Switch",
            "ap" => "Access Point",
            _ => "Unknown",
        }
    }

    pub fn uptime_str(&self) -> String {
        // OpenAPI already returns uptime as a formatted string
        self.uptime.clone().unwrap_or_else(|| "-".to_string())
    }
}

impl OmadaClient {
    /// Create a new Omada OpenAPI client.
    pub fn new(
        url: impl Into<String>,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        site: Option<String>,
    ) -> Self {
        let client = Client::builder()
            .danger_accept_invalid_certs(true) // Many Omada controllers use self-signed certs
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to build HTTP client");

        let base = url.into();
        let base_url = base.trim_end_matches('/').to_string();

        Self {
            base_url,
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            client,
            site: site.unwrap_or_else(|| "Default".to_string()),
        }
    }

    /// Create client from environment variables.
    ///
    /// Requires: `OMADA_URL`, `OMADA_OPENAPI_CLIENT_ID`, `OMADA_OPENAPI_CLIENT_SECRET`
    /// Optional: `OMADA_SITE` (defaults to first site found)
    pub fn from_env() -> Result<Self, Error> {
        let url = std::env::var("OMADA_URL").map_err(|_| Error::MissingOmadaCredentials)?;
        let client_id =
            std::env::var("OMADA_OPENAPI_CLIENT_ID").map_err(|_| Error::MissingOmadaCredentials)?;
        let client_secret = std::env::var("OMADA_OPENAPI_CLIENT_SECRET")
            .map_err(|_| Error::MissingOmadaCredentials)?;
        let site = std::env::var("OMADA_SITE").ok();

        Ok(Self::new(url, client_id, client_secret, site))
    }

    /// Get the controller ID (required for API calls).
    async fn get_controller_id(&self) -> Result<String, Error> {
        let resp: ApiResponse<serde_json::Value> = self
            .client
            .get(format!("{}/api/info", self.base_url))
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(
                resp.msg.unwrap_or_else(|| "Unknown error".to_string()),
            ));
        }

        resp.result
            .and_then(|r| r.get("omadacId").and_then(|v| v.as_str()).map(String::from))
            .ok_or_else(|| Error::OmadaApi("No controller ID in response".to_string()))
    }

    /// Get OpenAPI access token using client credentials.
    async fn get_access_token(&self, controller_id: &str) -> Result<String, Error> {
        #[derive(Serialize)]
        struct TokenRequest<'a> {
            #[serde(rename = "omadacId")]
            omadac_id: &'a str,
            client_id: &'a str,
            client_secret: &'a str,
        }

        let resp: TokenResponse = self
            .client
            .post(format!(
                "{}/openapi/authorize/token?grant_type=client_credentials",
                self.base_url
            ))
            .json(&TokenRequest {
                omadac_id: controller_id,
                client_id: &self.client_id,
                client_secret: &self.client_secret,
            })
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(
                resp.msg
                    .unwrap_or_else(|| "Failed to get access token".to_string()),
            ));
        }

        resp.result
            .map(|r| r.access_token)
            .ok_or_else(|| Error::OmadaApi("No access token in response".to_string()))
    }

    /// Get the site ID for the configured site name.
    async fn get_site_id(&self, controller_id: &str, access_token: &str) -> Result<String, Error> {
        let resp: ApiResponse<PagedResult<Site>> = self
            .client
            .get(format!(
                "{}/openapi/v1/{}/sites?page=1&pageSize=100",
                self.base_url, controller_id
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(
                resp.msg
                    .unwrap_or_else(|| "Failed to get sites".to_string()),
            ));
        }

        let sites = resp.result.map(|r| r.data).unwrap_or_default();

        // Find site by name (case-insensitive)
        let site = sites
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(&self.site))
            .or_else(|| sites.first())
            .ok_or_else(|| Error::OmadaApi("No sites found".to_string()))?;

        Ok(site.site_id.clone())
    }

    /// Get all devices from the controller.
    pub async fn get_devices(&self) -> Result<Vec<OmadaDevice>, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;
        let site_id = self.get_site_id(&controller_id, &access_token).await?;

        let resp: ApiResponse<PagedResult<OmadaDevice>> = self
            .client
            .get(format!(
                "{}/openapi/v1/{}/sites/{}/devices?page=1&pageSize=1000",
                self.base_url, controller_id, site_id
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(
                resp.msg
                    .unwrap_or_else(|| "Failed to get devices".to_string()),
            ));
        }

        Ok(resp.result.map(|r| r.data).unwrap_or_default())
    }

    /// Get list of sites.
    pub async fn get_sites(&self) -> Result<Vec<Site>, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;

        let resp: ApiResponse<PagedResult<Site>> = self
            .client
            .get(format!(
                "{}/openapi/v1/{}/sites?page=1&pageSize=100",
                self.base_url, controller_id
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(
                resp.msg
                    .unwrap_or_else(|| "Failed to get sites".to_string()),
            ));
        }

        Ok(resp.result.map(|r| r.data).unwrap_or_default())
    }

    /// Debug: get raw sites response as JSON.
    pub async fn debug_sites_raw(&self) -> Result<serde_json::Value, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;

        let resp: serde_json::Value = self
            .client
            .get(format!(
                "{}/openapi/v1/{}/sites?page=1&pageSize=100",
                self.base_url, controller_id
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        Ok(resp)
    }

    /// Debug: get raw devices response as JSON.
    pub async fn debug_devices_raw(&self) -> Result<serde_json::Value, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;
        let site_id = self.get_site_id(&controller_id, &access_token).await?;

        let resp: serde_json::Value = self
            .client
            .get(format!(
                "{}/openapi/v1/{}/sites/{}/devices?page=1&pageSize=1000",
                self.base_url, controller_id, site_id
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        Ok(resp)
    }

    /// Debug: get raw clients response as JSON.
    pub async fn debug_clients_raw(&self) -> Result<serde_json::Value, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;
        let site_id = self.get_site_id(&controller_id, &access_token).await?;

        let resp: serde_json::Value = self
            .client
            .get(format!(
                "{}/openapi/v1/{}/sites/{}/clients?page=1&pageSize=1000",
                self.base_url, controller_id, site_id
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        Ok(resp)
    }

    /// Get all connected clients from the controller.
    pub async fn get_clients(&self) -> Result<Vec<OmadaClientInfo>, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;
        let site_id = self.get_site_id(&controller_id, &access_token).await?;

        let resp: ApiResponse<PagedResult<OmadaClientInfo>> = self
            .client
            .get(format!(
                "{}/openapi/v1/{}/sites/{}/clients?page=1&pageSize=1000",
                self.base_url, controller_id, site_id
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(
                resp.msg
                    .unwrap_or_else(|| "Failed to get clients".to_string()),
            ));
        }

        Ok(resp.result.map(|r| r.data).unwrap_or_default())
    }

    /// Get recent alerts from the controller.
    ///
    /// By default, fetches alerts from the last 7 days.
    pub async fn get_alerts(&self, days: Option<u32>) -> Result<Vec<OmadaAlert>, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;

        // Calculate time range (default: last 7 days)
        let days = days.unwrap_or(7);
        let now = chrono::Utc::now().timestamp_millis();
        let start = now - (days as i64 * 24 * 60 * 60 * 1000);

        let resp: ApiResponse<PagedResult<OmadaAlert>> = self
            .client
            .get(format!(
                "{}/openapi/v1/{}/logs/alerts?page=1&pageSize=100&filters.timeStart={}&filters.timeEnd={}",
                self.base_url, controller_id, start, now
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(
                resp.msg
                    .unwrap_or_else(|| "Failed to get alerts".to_string()),
            ));
        }

        Ok(resp.result.map(|r| r.data).unwrap_or_default())
    }

    /// Build an authenticated progenitor `omada_openapi::Client` session for the configured site.
    async fn openapi_session(&self) -> Result<OpenApiSession, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;
        let site_id = self.get_site_id(&controller_id, &access_token).await?;

        let mut headers = HeaderMap::new();
        let auth_val = HeaderValue::from_str(&format!("AccessToken={}", access_token))
            .map_err(|e| Error::OmadaApi(format!("Invalid access token header: {}", e)))?;
        headers.insert(AUTHORIZATION, auth_val);

        let authed_client = Client::builder()
            .danger_accept_invalid_certs(true)
            .timeout(std::time::Duration::from_secs(30))
            .default_headers(headers)
            .build()?;

        let api = omada_openapi::Client::new_with_client(&self.base_url, authed_client);

        Ok(OpenApiSession {
            api,
            controller_id,
            site_id,
        })
    }

    // ========================================================================
    // Typed OpenAPI reads & writes (generated omada-openapi client)
    // ========================================================================

    /// Get site roaming settings (`GET /openapi/v1/{omadacId}/sites/{siteId}/roaming`).
    pub async fn get_roaming_setting(&self) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api.get_roaming_setting(&s.controller_id, &s.site_id).await,
            "get_roaming_setting",
        )
        .await
    }

    /// Update site roaming settings (`PATCH /openapi/v1/{omadacId}/sites/{siteId}/roaming`).
    pub async fn update_roaming_setting(
        &self,
        body: &openapi_types::SiteRoamingSetting,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .update_roaming_setting(&s.controller_id, &s.site_id, body)
                .await,
            "update_roaming_setting",
        )
        .await
    }

    /// Get site band steering settings (`GET /openapi/v1/{omadacId}/sites/{siteId}/band-steering`).
    pub async fn get_band_steering_setting(&self) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .get_band_steering_setting(&s.controller_id, &s.site_id)
                .await,
            "get_band_steering_setting",
        )
        .await
    }

    /// Update site band steering settings (`PATCH /openapi/v1/{omadacId}/sites/{siteId}/band-steering`).
    pub async fn update_band_steering_setting(
        &self,
        body: &openapi_types::SiteBandSteeringSetting,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .update_band_steering_setting(&s.controller_id, &s.site_id, body)
                .await,
            "update_band_steering_setting",
        )
        .await
    }

    /// Get WLAN groups (`GET /openapi/v1/{omadacId}/sites/{siteId}/wireless-network/wlans`).
    pub async fn get_wlans(&self) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api.get_wlan_group_list(&s.controller_id, &s.site_id).await,
            "get_wlan_group_list",
        )
        .await
    }

    /// Get SSIDs for a WLAN group (`GET .../wlans/{wlanId}/ssids`).
    pub async fn get_ssids(&self, wlan_id: &str) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .get_ssid_list(&s.controller_id, &s.site_id, wlan_id, 1, 100)
                .await,
            "get_ssid_list",
        )
        .await
    }

    /// Get full SSID detail (`GET .../wlans/{wlanId}/ssids/{ssidId}`).
    ///
    /// Note: The raw response may include `pskSetting.securityKey`; call [`redact_secrets`]
    /// before displaying or writing to disk.
    pub async fn get_ssid_detail(
        &self,
        wlan_id: &str,
        ssid_id: &str,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .get_ssid_detail(&s.controller_id, &s.site_id, wlan_id, ssid_id)
                .await,
            "get_ssid_detail",
        )
        .await
    }

    /// Delete an SSID (`DELETE .../wlans/{wlanId}/ssids/{ssidId}`).
    pub async fn delete_ssid(
        &self,
        wlan_id: &str,
        ssid_id: &str,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .delete_ssid(&s.controller_id, &s.site_id, wlan_id, ssid_id)
                .await,
            "delete_ssid",
        )
        .await
    }

    /// Update SSID basic configuration (`PATCH .../ssids/{ssidId}/update-basic-config`).
    pub async fn update_ssid_basic_config(
        &self,
        wlan_id: &str,
        ssid_id: &str,
        body: &openapi_types::UpdateSsidBasicConfigOpenApiVo,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .update_ssid_basic_config(&s.controller_id, &s.site_id, wlan_id, ssid_id, body)
                .await,
            "update_ssid_basic_config",
        )
        .await
    }

    /// Update SSID multicast configuration (`PATCH .../ssids/{ssidId}/update-multicast-config`).
    pub async fn update_ssid_multicast_config(
        &self,
        wlan_id: &str,
        ssid_id: &str,
        body: &openapi_types::UpdateSsidMultiCastOpenApiVo,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .update_ssid_multi_cast_config(&s.controller_id, &s.site_id, wlan_id, ssid_id, body)
                .await,
            "update_ssid_multi_cast_config",
        )
        .await
    }

    /// Get AP radio live details (`GET .../aps/{apMac}/radios`).
    pub async fn get_ap_radios(&self, ap_mac: &str) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .get_radios_detail(&s.controller_id, &s.site_id, ap_mac)
                .await,
            "get_radios_detail",
        )
        .await
    }

    /// Get AP radio configuration (`GET .../aps/{apMac}/radio-config`).
    pub async fn get_ap_radio_config(&self, ap_mac: &str) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .get_radios_config(&s.controller_id, &s.site_id, ap_mac)
                .await,
            "get_radios_config",
        )
        .await
    }

    /// Modify AP radio configuration (`PUT .../aps/{apMac}/radio-config`).
    pub async fn modify_ap_radio_config(
        &self,
        ap_mac: &str,
        body: &openapi_types::ApRadiosConfig,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .modify_radios_config(&s.controller_id, &s.site_id, ap_mac, body)
                .await,
            "modify_radios_config",
        )
        .await
    }

    /// Get LAN networks list (`GET .../lan-networks`).
    pub async fn get_lan_networks(&self) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .get_lan_network_list(&s.controller_id, &s.site_id, 1, 100)
                .await,
            "get_lan_network_list",
        )
        .await
    }

    /// Get a single LAN network detail (`GET .../lan-networks/{networkId}`).
    pub async fn get_lan_network(&self, network_id: &str) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .get_lan_network(&s.controller_id, &s.site_id, network_id)
                .await,
            "get_lan_network",
        )
        .await
    }

    /// Modify a LAN network (`PATCH .../lan-networks/{networkId}`).
    pub async fn modify_lan_network(
        &self,
        network_id: &str,
        body: &openapi_types::LanNetworkOpenApiVo,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .modify_lan_network(&s.controller_id, &s.site_id, network_id, body)
                .await,
            "modify_lan_network",
        )
        .await
    }

    /// List DHCP reservations (`GET .../setting/service/dhcp`).
    pub async fn get_dhcp_reservations(&self) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .get_dhcp_reservation_grid(
                    &s.controller_id,
                    &s.site_id,
                    1,
                    200,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                )
                .await,
            "get_dhcp_reservation_grid",
        )
        .await
    }

    /// Create a DHCP reservation (`POST .../setting/service/dhcp`).
    pub async fn create_dhcp_reservation(
        &self,
        body: &openapi_types::CreateDhcpReservationOpenApiVo,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .create_dhcp_reservation(&s.controller_id, &s.site_id, body)
                .await,
            "create_dhcp_reservation",
        )
        .await
    }

    /// Modify an existing DHCP reservation (`PATCH .../setting/service/dhcp/{mac}`).
    pub async fn modify_dhcp_reservation(
        &self,
        mac: &str,
        body: &openapi_types::CreateDhcpReservationOpenApiVo,
    ) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .modify_dhcp_reservation(&s.controller_id, &s.site_id, mac, body)
                .await,
            "modify_dhcp_reservation",
        )
        .await
    }

    /// Delete a DHCP reservation (`DELETE .../setting/service/dhcp/{mac}`).
    pub async fn delete_dhcp_reservation(&self, mac: &str) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;
        decode_openapi_value(
            s.api
                .delete_dhcp_reservation(&s.controller_id, &s.site_id, mac)
                .await,
            "delete_dhcp_reservation",
        )
        .await
    }

    /// Force a wireless client to reconnect (`POST .../clients/{clientMac}/reconnect`).
    pub async fn reconnect_client(&self, mac: &str) -> Result<serde_json::Value, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;
        let site_id = self.get_site_id(&controller_id, &access_token).await?;

        let resp: ApiResponse<serde_json::Value> = self
            .client
            .post(format!(
                "{}/openapi/v1/{}/sites/{}/clients/{}/reconnect",
                self.base_url, controller_id, site_id, mac
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(format!(
                "reconnect_client (errorCode={}): {}",
                resp.error_code,
                resp.msg.unwrap_or_else(|| "Unknown error".to_string())
            )));
        }

        Ok(resp.result.unwrap_or(serde_json::Value::Null))
    }

    /// Forget/delete a known client record (`DELETE .../clients/{clientMac}`).
    pub async fn forget_client(&self, mac: &str) -> Result<serde_json::Value, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;
        let site_id = self.get_site_id(&controller_id, &access_token).await?;

        let resp: ApiResponse<serde_json::Value> = self
            .client
            .delete(format!(
                "{}/openapi/v1/{}/sites/{}/clients/{}",
                self.base_url, controller_id, site_id, mac
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(format!(
                "forget_client (errorCode={}): {}",
                resp.error_code,
                resp.msg.unwrap_or_else(|| "Unknown error".to_string())
            )));
        }

        Ok(resp.result.unwrap_or(serde_json::Value::Null))
    }

    /// Reboot an adopted Omada device (`POST .../devices/{deviceMac}/reboot`).
    pub async fn reboot_device(&self, mac: &str) -> Result<serde_json::Value, Error> {
        let controller_id = self.get_controller_id().await?;
        let access_token = self.get_access_token(&controller_id).await?;
        let site_id = self.get_site_id(&controller_id, &access_token).await?;

        let resp: ApiResponse<serde_json::Value> = self
            .client
            .post(format!(
                "{}/openapi/v1/{}/sites/{}/devices/{}/reboot",
                self.base_url, controller_id, site_id, mac
            ))
            .header("Authorization", format!("AccessToken={}", access_token))
            .send()
            .await?
            .json()
            .await?;

        if resp.error_code != 0 {
            return Err(Error::OmadaApi(format!(
                "reboot_device (errorCode={}): {}",
                resp.error_code,
                resp.msg.unwrap_or_else(|| "Unknown error".to_string())
            )));
        }

        Ok(resp.result.unwrap_or(serde_json::Value::Null))
    }

    /// Capture a redacted, single-session config snapshot of roaming, band steering,
    /// WLANs/SSIDs, AP radios/radio-configs, and LAN networks.
    pub async fn get_config_snapshot(&self) -> Result<serde_json::Value, Error> {
        let s = self.openapi_session().await?;

        let devices = decode_openapi_value(
            s.api
                .get_device_list(&s.controller_id, &s.site_id, None, 1, 1000, None, None, None, None)
                .await,
            "get_device_list",
        )
        .await?;

        let roaming = decode_openapi_value(
            s.api.get_roaming_setting(&s.controller_id, &s.site_id).await,
            "get_roaming_setting",
        )
        .await?;

        let band_steering = decode_openapi_value(
            s.api
                .get_band_steering_setting(&s.controller_id, &s.site_id)
                .await,
            "get_band_steering_setting",
        )
        .await?;

        let wlans = decode_openapi_value(
            s.api.get_wlan_group_list(&s.controller_id, &s.site_id).await,
            "get_wlan_group_list",
        )
        .await?;

        let mut ssid_details = Vec::new();
        if let Some(wlan_arr) = wlans.as_array() {
            for wlan in wlan_arr {
                if let Some(wlan_id) = wlan
                    .get("wlanId")
                    .or_else(|| wlan.get("id"))
                    .and_then(|v| v.as_str())
                {
                    let ssids = decode_openapi_value(
                        s.api
                            .get_ssid_list(&s.controller_id, &s.site_id, wlan_id, 1, 100)
                            .await,
                        "get_ssid_list",
                    )
                    .await?;
                    if let Some(ssid_arr) = ssids.get("data").and_then(|v| v.as_array()) {
                        for ssid in ssid_arr {
                            if let Some(ssid_id) = ssid.get("id").and_then(|v| v.as_str()) {
                                let mut detail = decode_openapi_value(
                                    s.api
                                        .get_ssid_detail(
                                            &s.controller_id,
                                            &s.site_id,
                                            wlan_id,
                                            ssid_id,
                                        )
                                        .await,
                                    "get_ssid_detail",
                                )
                                .await?;
                                redact_secrets(&mut detail);
                                ssid_details.push(serde_json::json!({
                                    "wlanId": wlan_id,
                                    "ssidId": ssid_id,
                                    "detail": detail,
                                }));
                            }
                        }
                    }
                }
            }
        }

        let mut ap_radios = Vec::new();
        if let Some(dev_arr) = devices.get("data").and_then(|v| v.as_array()) {
            for dev in dev_arr {
                if dev.get("type").and_then(|v| v.as_str()) == Some("ap")
                    && let Some(mac) = dev.get("mac").and_then(|v| v.as_str())
                {
                    let name = dev
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(mac)
                        .to_string();
                    let detail = decode_openapi_value(
                        s.api
                            .get_radios_detail(&s.controller_id, &s.site_id, mac)
                            .await,
                        "get_radios_detail",
                    )
                    .await
                    .unwrap_or_else(|e| serde_json::json!({ "error": e.to_string() }));
                    let config = decode_openapi_value(
                        s.api
                            .get_radios_config(&s.controller_id, &s.site_id, mac)
                            .await,
                        "get_radios_config",
                    )
                    .await
                    .unwrap_or_else(|e| serde_json::json!({ "error": e.to_string() }));
                    ap_radios.push(serde_json::json!({
                        "name": name,
                        "mac": mac,
                        "radios": detail,
                        "radioConfig": config,
                    }));
                }
            }
        }

        let lan_networks = decode_openapi_value(
            s.api
                .get_lan_network_list(&s.controller_id, &s.site_id, 1, 100)
                .await,
            "get_lan_network_list",
        )
        .await?;

        let dhcp_reservations = decode_openapi_value(
            s.api
                .get_dhcp_reservation_grid(
                    &s.controller_id,
                    &s.site_id,
                    1,
                    200,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                )
                .await,
            "get_dhcp_reservation_grid",
        )
        .await?;

        let mut snapshot = serde_json::json!({
            "capturedAt": chrono::Utc::now().to_rfc3339(),
            "controllerId": s.controller_id,
            "siteId": s.site_id,
            "roaming": roaming,
            "bandSteering": band_steering,
            "wlans": wlans,
            "ssids": ssid_details,
            "apRadios": ap_radios,
            "lanNetworks": lan_networks,
            "dhcpReservations": dhcp_reservations,
        });
        redact_secrets(&mut snapshot);
        Ok(snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_secrets_scrubs_nested_keys() {
        let mut val = serde_json::json!({
            "name": "HomeWiFi",
            "pskSetting": {
                "securityKey": "super-secret-passphrase",
                "versionPsk": 4
            },
            "nested": [
                { "password": "abc", "empty": "", "safe": "ok" }
            ]
        });

        redact_secrets(&mut val);

        assert_eq!(val["name"], "HomeWiFi");
        assert_eq!(val["pskSetting"]["securityKey"], "[REDACTED]");
        assert_eq!(val["pskSetting"]["versionPsk"], 4);
        assert_eq!(val["nested"][0]["password"], "[REDACTED]");
        assert_eq!(val["nested"][0]["safe"], "ok");
    }

    #[test]
    fn ssid_detail_deserializes_to_update_basic_config_preserving_psk() {
        let detail = serde_json::json!({
            "id": "ssid-1",
            "wlanId": "wlan-1",
            "name": "HomeWiFi",
            "band": 7,
            "broadcast": true,
            "enable11r": true,
            "guestNetEnable": false,
            "pmfMode": 2,
            "security": 3,
            "vlanEnable": false,
            "vlanId": 0,
            "vlanSetting": {
                "customConfig": {
                    "customMode": 0
                },
                "mode": 0
            },
            "pskSetting": {
                "encryptionPsk": 3,
                "gikRekeyPskEnable": false,
                "securityKey": "keep-me-intact",
                "versionPsk": 4
            },
            "multiCast": {
                "arpCastEnable": false,
                "channelUtil": 100,
                "filterEnable": false,
                "ipv6CastEnable": false,
                "multiCastEnable": true
            }
        });

        let mut body = ssid_detail_to_basic_config(&detail).expect("deserialize basic config");
        body.enable11r = false;

        let serialized = serde_json::to_value(&body).expect("serialize basic config");
        assert_eq!(serialized["enable11r"], false);
        assert_eq!(serialized["pskSetting"]["securityKey"], "keep-me-intact");
        assert_eq!(serialized["vlanSetting"]["mode"], 0);
        assert!(serialized["vlanSetting"].get("customConfig").is_none());
        assert!(serialized.get("vlanId").is_none());
        assert_eq!(serialized["band"], 7);
        assert_eq!(serialized["pmfMode"], 2);
    }

    #[test]
    fn lan_network_detail_normalizes_dhcp_settings_for_v1_patch() {
        let detail = serde_json::json!({
            "id": "lan-1",
            "name": "Default",
            "purpose": 1,
            "igmpSnoopEnable": true,
            "mldSnoopEnable": true,
            "gatewaySubnet": "192.168.1.1/24",
            "vlan": 1,
            "vlanType": 0,
            "dhcpSettings": {
                "enable": true,
                "dhcpns": "auto",
                "leasetime": 120,
                "ipRangePool": [
                    { "ipaddrStart": "192.168.1.1", "ipaddrEnd": "192.168.1.254" }
                ]
            },
            "lanNetworkIpv6Config": {
                "enable": 0,
                "proto": 0
            }
        });

        let mut vo = lan_network_to_update_vo(&detail).expect("normalize lan network");
        let dhcp = vo.dhcp_settings_vo.as_mut().expect("dhcpSettingsVO");
        dhcp.leasetime = Some(1440);
        dhcp.ipaddr_start = Some("192.168.1.3".to_string());

        let serialized = serde_json::to_value(&vo).expect("serialize lan network");
        assert_eq!(serialized["dhcpSettingsVO"]["leasetime"], 1440);
        assert_eq!(serialized["dhcpSettingsVO"]["ipaddrStart"], "192.168.1.3");
        assert_eq!(serialized["dhcpSettingsVO"]["ipaddrEnd"], "192.168.1.254");
    }

    #[test]
    fn dhcp_reservation_vo_serializes_expected_fields() {
        let vo = openapi_types::CreateDhcpReservationOpenApiVo {
            confirm_conflict: None,
            description: Some("Core Switch".to_string()),
            ip: Some("192.168.1.3".to_string()),
            mac: "AA-BB-CC-DD-EE-FF".to_string(),
            net_id: "lan-1".to_string(),
            options: Vec::new(),
            status: true,
        };

        let serialized = serde_json::to_value(&vo).expect("serialize dhcp reservation");
        assert_eq!(serialized["mac"], "AA-BB-CC-DD-EE-FF");
        assert_eq!(serialized["netId"], "lan-1");
        assert_eq!(serialized["ip"], "192.168.1.3");
        assert_eq!(serialized["description"], "Core Switch");
        assert_eq!(serialized["status"], true);
        assert!(serialized.get("confirmConflict").is_none());
        assert!(serialized.get("options").is_none());
    }
}
