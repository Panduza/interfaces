mod client;
mod topics;

pub use crate::payloads::ErrorPayload;
pub use crate::payloads::HelloPayload;
pub use crate::payloads::InterfaceStatus;
pub use crate::payloads::InterfaceType;
pub use crate::payloads::NumberPayload;
pub use crate::payloads::OnOffPayload;
pub use crate::payloads::OnOffValue;
pub use crate::PzaId;
pub use client::*;
pub use topics::*;

#[derive(Debug, Clone)]
pub enum PowerSupplyPayload {
    Error(ErrorPayload),
    Hello(HelloPayload),
}
