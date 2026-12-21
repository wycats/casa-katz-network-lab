//! Home Assistant API client library.

mod entities;
mod error;
mod omada;

pub use entities::EntityState;
pub use error::Error;
pub use omada::{
    OmadaAlert, OmadaClient, OmadaClientInfo, OmadaDevice, Site, lan_network_to_update_vo,
    openapi_types, redact_secrets, ssid_detail_to_basic_config,
};

use reqwest::Client;

/// Home Assistant API client.
#[derive(Debug, Clone)]
pub struct HomeAssistantClient {
    base_url: String,
    token: String,
    client: Client,
}

impl HomeAssistantClient {
    /// Create a new client for external access (development).
    ///
    /// The URL should be the base HA URL (e.g., `https://home.katz.zone`).
    /// The `/api` suffix is added automatically.
    pub fn new(url: impl Into<String>, token: impl Into<String>) -> Self {
        let base = url.into();
        let base_url = base.trim_end_matches('/');
        let base_url = if base_url.ends_with("/api") {
            base_url.to_string()
        } else {
            format!("{}/api", base_url)
        };
        Self {
            base_url,
            token: token.into(),
            client: Client::new(),
        }
    }

    /// Create a client using Supervisor environment (inside add-on).
    pub fn from_supervisor() -> Result<Self, Error> {
        let token = std::env::var("SUPERVISOR_TOKEN").map_err(|_| Error::MissingSupervisorToken)?;
        Ok(Self {
            base_url: "http://supervisor/core/api".into(),
            token,
            client: Client::new(),
        })
    }

    /// Fetch all entity states from Home Assistant.
    pub async fn get_states(&self) -> Result<Vec<EntityState>, Error> {
        let response = self
            .client
            .get(format!("{}/states", self.base_url))
            .bearer_auth(&self.token)
            .send()
            .await?
            .error_for_status()?;

        Ok(response.json().await?)
    }

    /// Fetch entities matching a specific domain (e.g., "device_tracker").
    pub async fn get_entities_by_domain(&self, domain: &str) -> Result<Vec<EntityState>, Error> {
        let states = self.get_states().await?;
        let prefix = format!("{}.", domain);
        Ok(states
            .into_iter()
            .filter(|s| s.entity_id.starts_with(&prefix))
            .collect())
    }
}
