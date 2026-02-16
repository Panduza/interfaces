use crate::JsonPayload;
use crate::PzaId;
use crate::PzaPayload;
use serde::{Deserialize, Serialize};

/// Voltage value payload for power supply measurements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumberPayload {
    /// PZA identifier
    /// On the command, the client generates this ID
    /// On the response, the server echoes this ID
    pub pza_id: String,
    /// Voltage value in Volts as string for stability
    pub value: String,
}

impl NumberPayload {
    /// Create a new NumberPayload from a voltage value
    pub fn from_string(value: String) -> Self {
        Self {
            pza_id: super::generate_pza_id(),
            value,
        }
    }

    /// Create a new NumberPayload from f32 value with specified decimal places
    pub fn from_f32(value: f32, decimals: usize) -> Self {
        Self {
            pza_id: super::generate_pza_id(),
            value: format!("{:.1$}", value, decimals),
        }
    }

    pub fn from_f32_as_response(value: f32, decimals: usize, pza_id: String) -> Self {
        Self {
            pza_id,
            value: format!("{:.1$}", value, decimals),
        }
    }

    pub fn into_f32(&self) -> anyhow::Result<f32> {
        Ok(self.value.parse::<f32>()?)
    }

    /// Create a new NumberPayload as a response to a command with the given pza_id
    pub fn from_value_as_response(value: String, pza_id: String) -> Self {
        Self { pza_id, value }
    }
}

// ================

impl PzaPayload for NumberPayload {
    fn pza_id(&self) -> &PzaId {
        &self.pza_id
    }
}

// ================

impl JsonPayload for NumberPayload {}
