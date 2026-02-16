use bytes::Bytes;
use serde::{Deserialize, Serialize};
use serde_with::{base64::Base64, serde_as};

use crate::{JsonPayload, PzaPayload};

/// Error payload for communicating error messages
#[serde_as]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BytesPayload {
    /// PZA identifier
    pub pza_id: String,
    /// Data
    #[serde_as(as = "Base64")]
    pub data: Bytes,
}

impl BytesPayload {
    pub fn from_data(data: Bytes) -> Self {
        Self {
            pza_id: super::generate_pza_id(),
            data,
        }
    }
}

impl PzaPayload for BytesPayload {
    fn pza_id(&self) -> &crate::PzaId {
        &self.pza_id
    }
}

impl JsonPayload for BytesPayload {}

impl PartialEq for BytesPayload {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}
