//! Error types for the HA client.

use thiserror::Error;

/// Errors that can occur when interacting with Home Assistant or Omada.
#[derive(Debug, Error)]
pub enum Error {
    /// HTTP request failed.
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    /// SUPERVISOR_TOKEN environment variable not set.
    #[error("SUPERVISOR_TOKEN environment variable not set")]
    MissingSupervisorToken,

    /// Omada credentials not set.
    #[error(
        "Omada credentials not set: set OMADA_URL plus either (OMADA_OPENAPI_CLIENT_ID + OMADA_OPENAPI_CLIENT_SECRET) or (OMADA_USERNAME + OMADA_PASSWORD)"
    )]
    MissingOmadaCredentials,

    /// Omada API error.
    #[error("Omada API error: {0}")]
    OmadaApi(String),

    /// JSON serialization/deserialization error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
