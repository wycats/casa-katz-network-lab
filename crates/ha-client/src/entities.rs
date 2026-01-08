//! Entity types for Home Assistant API responses.

use serde::{Deserialize, Serialize};

/// Represents the state of a Home Assistant entity.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EntityState {
    /// The entity ID (e.g., "device_tracker.router").
    pub entity_id: String,
    /// The current state value.
    pub state: String,
    /// Entity attributes as a JSON object.
    pub attributes: serde_json::Value,
    /// ISO timestamp of last state change.
    pub last_changed: String,
    /// ISO timestamp of last update.
    pub last_updated: String,
}
