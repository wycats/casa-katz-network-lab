//! Omada Controller OpenAPI client.
//!
//! Uses the official Omada OpenAPI with client credentials authentication.

use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::Error;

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
        if self.wireless {
            "Wireless"
        } else {
            "Wired"
        }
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
        if self.resolved {
            "Resolved"
        } else {
            "Active"
        }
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
}
