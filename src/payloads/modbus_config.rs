use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    custom::{SerialEndpointConfig, SerialOverUsbEndpointConfig, TcpEndpointConfig},
    payloads::{JsonPayload, PzaPayload},
    PzaId,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub enum ModbusEndpoint {
    /// Modbus RTU endpoint
    #[serde(rename = "serial")]
    Serial(SerialEndpointConfig),
    /// Modbus RTU over USB endpoint
    #[serde(rename = "serial-over-usb")]
    SerialOverUsb(SerialOverUsbEndpointConfig),
    /// Modbus TCP endpoint
    #[serde(rename = "tcp")]
    Tcp(TcpEndpointConfig),
}

/// Modbus configuration payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModbusConfigPayload {
    /// PZA identifier
    pub pza_id: String,

    /// Modbus endpoint configuration
    pub endpoint: ModbusEndpoint,

    /// Targeted Modbus slave ID
    pub unit_id: u8,
}

impl PartialEq for ModbusConfigPayload {
    fn eq(&self, other: &Self) -> bool {
        self.endpoint == other.endpoint && self.unit_id == other.unit_id
    }
}

impl PzaPayload for ModbusConfigPayload {
    fn pza_id(&self) -> &String {
        &self.pza_id
    }
}

impl JsonPayload for ModbusConfigPayload {}

impl ModbusConfigPayload {
    pub fn from_endpoint_and_unit_id(endpoint: ModbusEndpoint, unit_id: u8) -> Self {
        ModbusConfigPayload {
            pza_id: super::generate_pza_id(),
            endpoint,
            unit_id,
        }
    }

    pub fn from_other_as_response(other: &Self, pza_id: PzaId) -> Self {
        ModbusConfigPayload {
            pza_id: pza_id,
            endpoint: other.endpoint.clone(),
            unit_id: other.unit_id,
        }
    }
}
