use crate::JsonPayload;
use crate::PzaId;
use crate::PzaPayload;
use serde::{Deserialize, Serialize};

/// Trigger payload for signaling events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerPayload {
    /// PZA identifier
    pub pza_id: PzaId,
}

impl TriggerPayload {
    /// Create a new TriggerPayload
    pub fn new() -> Self {
        Self {
            pza_id: super::generate_pza_id(),
        }
    }
}

// ================

impl PzaPayload for TriggerPayload {
    fn pza_id(&self) -> &PzaId {
        &self.pza_id
    }
}

// ================

impl JsonPayload for TriggerPayload {}
