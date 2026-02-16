use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InterfaceStructure {
    // user-defined structure
}

/// Status of a power supply instance
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum InterfaceStatus {
    /// The instance is starting up
    Initializing,
    /// The instance is fully operational
    Running,
    /// The instance is in a degraded state, use should read messages with care
    Warning,
    /// The instance has encountered a critical error
    Panicking,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InterfaceType {
    #[serde(rename = "power-supply")]
    PowerSupply,
    #[serde(rename = "serial-port")]
    SerialPort,
    #[serde(rename = "dhcp-server")]
    DhcpServer,
    #[serde(rename = "modbus-client")]
    ModbusClient,
    #[serde(rename = "flex")]
    Flex(InterfaceStructure), // user must provide the structure
}

/// Status payload for communicating power supply status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HelloPayload {
    /// PZA identifier
    pub pza_id: String,
    /// Type of the interface
    pub r#type: InterfaceType,
    /// Timestamp of the last update
    pub updated_at: DateTime<Utc>,
    /// Current status of the power supply instance
    pub status: InterfaceStatus,
    /// Optional panic message if status is Panicking
    pub message: Option<String>,
}

impl HelloPayload {
    /// Create a new HelloPayload
    pub fn from_type_and_status(r#type: InterfaceType, status: InterfaceStatus) -> Self {
        Self {
            pza_id: super::generate_pza_id(),
            r#type,
            updated_at: chrono::Utc::now(),
            status,
            message: None,
        }
    }

    /// Create a new HelloPayload with Initializing status
    pub fn from_type(r#type: InterfaceType) -> Self {
        Self::from_type_and_status(r#type, InterfaceStatus::Initializing)
    }

    /// Set a new PZA identifier
    pub fn update_id(&mut self) -> &mut Self {
        self.pza_id = super::generate_pza_id();
        self.updated_at = chrono::Utc::now();
        self
    }

    /// Set a new status
    pub fn update_status(&mut self, status: InterfaceStatus) -> &mut Self {
        self.status = status;
        self
    }

    /// Set or clear the panic message
    pub fn update_panic_message(&mut self, message: Option<String>) -> &mut Self {
        self.message = message;
        self
    }

    /// Set the panic message for Panicking status
    pub fn with_panic_message(mut self, message: String) -> Self {
        self.message = Some(message);
        self
    }
}

impl super::JsonPayload for HelloPayload {}
