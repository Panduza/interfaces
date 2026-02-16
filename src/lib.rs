pub mod custom;
pub mod dhcp_server;
pub mod hello;
pub mod modbus_client;
mod payloads;
pub mod power_supply;
pub mod serial_port;

/// Type alias for PZA ID
pub type PzaId = String;

pub use payloads::JsonPayload;
pub use payloads::PzaPayload;

pub use custom::*;
