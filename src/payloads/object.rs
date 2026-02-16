use crate::JsonPayload;
use crate::PzaId;
use crate::PzaPayload;
use serde::{Deserialize, Serialize};

/// Voltage value payload for power supply measurements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectPayload {
    /// PZA identifier
    pub pza_id: PzaId,
    ///
    pub value: serde_json::Value,
}

impl ObjectPayload {
    /// Create a new ObjectPayload
    pub fn from_value(value: serde_json::Value) -> Self {
        Self {
            pza_id: super::generate_pza_id(),
            value,
        }
    }

    pub fn from_value_as_response(value: serde_json::Value, pza_id: PzaId) -> Self {
        Self { pza_id, value }
    }
}

// ================

impl PzaPayload for ObjectPayload {
    fn pza_id(&self) -> &PzaId {
        &self.pza_id
    }
}

// ================

impl JsonPayload for ObjectPayload {}
