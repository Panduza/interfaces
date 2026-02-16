use crate::JsonPayload;
use crate::PzaId;
use crate::PzaPayload;
use serde::{Deserialize, Serialize};

/// Voltage value payload for power supply measurements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringPayload {
    /// PZA identifier
    pub pza_id: PzaId,
    ///
    pub value: String,
}

impl StringPayload {
    /// Create a new StringPayload from a voltage value
    pub fn from_string(value: String) -> Self {
        Self {
            pza_id: super::generate_pza_id(),
            value,
        }
    }

    pub fn from_string_as_response(value: String, pza_id: PzaId) -> Self {
        Self { pza_id, value }
    }
}

// ================

impl PzaPayload for StringPayload {
    fn pza_id(&self) -> &PzaId {
        &self.pza_id
    }
}

// ================

impl JsonPayload for StringPayload {}
