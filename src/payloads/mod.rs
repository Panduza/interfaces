mod bytes;
mod dhcp_server_config;
mod error;
mod hello;
mod modbus_config;
mod modbus_frame;
mod number;
mod object;
mod onoff;
mod serial_config;
mod string;
mod trigger;

pub use bytes::*;
pub use dhcp_server_config::*;
pub use error::*;
pub use hello::*;
pub use modbus_config::*;
pub use modbus_frame::*;
pub use number::*;
pub use object::*;
pub use onoff::*;
pub use serial_config::*;
pub use string::*;
pub use trigger::*;

use ::bytes::Bytes;
use serde::{de::DeserializeOwned, Serialize};

use crate::PzaId;

pub trait PzaPayload {
    /// Get the PZA ID from the payload
    fn pza_id(&self) -> &PzaId;
}

/// Trait for payloads that can be serialized to and deserialized from JSON bytes
pub trait JsonPayload: Sized + Serialize + DeserializeOwned {
    /// Serialize the payload to JSON bytes
    fn to_json_bytes(&self) -> anyhow::Result<Bytes> {
        Ok(Bytes::from(serde_json::to_string(self)?))
    }

    /// Deserialize a payload from JSON bytes
    fn from_json_bytes(bytes: Bytes) -> anyhow::Result<Self> {
        Ok(serde_json::from_slice(&bytes)?)
    }
}

/// Generate a random 5-character PZA ID
pub fn generate_pza_id() -> PzaId {
    panduza_helpers::generate_random_string(5)
}
