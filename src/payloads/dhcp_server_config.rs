use serde::{Deserialize, Serialize};

use crate::{
    payloads::{JsonPayload, PzaPayload},
    PzaId,
};

/// DhcpServer endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DhcpServerConfigPayload {
    /// PZA identifier
    pub pza_id: String,

    interface: Option<String>,
    start_address: Option<String>,
    end_address: Option<String>,
    subnet_mask: Option<String>,
    // Seconds
    lease_time: u32,
}

impl PartialEq for DhcpServerConfigPayload {
    fn eq(&self, other: &Self) -> bool {
        self.interface == other.interface
            && self.start_address == other.start_address
            && self.end_address == other.end_address
            && self.subnet_mask == other.subnet_mask
            && self.lease_time == other.lease_time
    }
}

impl DhcpServerConfigPayload {
    pub fn new() -> Self {
        DhcpServerConfigPayload {
            pza_id: super::generate_pza_id(),
            interface: None,
            start_address: None,
            end_address: None,
            subnet_mask: None,
            lease_time: 86400,
        }
    }

    pub fn new_as_response(pza_id: PzaId) -> Self {
        DhcpServerConfigPayload {
            pza_id: pza_id,
            interface: None,
            start_address: None,
            end_address: None,
            subnet_mask: None,
            lease_time: 86400,
        }
    }

    pub fn from_other_as_response(other: &DhcpServerConfigPayload, pza_id: PzaId) -> Self {
        DhcpServerConfigPayload {
            pza_id: pza_id,
            interface: other.interface.clone(),
            start_address: other.start_address.clone(),
            end_address: other.end_address.clone(),
            subnet_mask: other.subnet_mask.clone(),
            lease_time: other.lease_time,
        }
    }

    pub fn with_interface(mut self, interface: String) -> Self {
        self.interface = Some(interface);
        self
    }

    pub fn with_start_address(mut self, start_address: String) -> Self {
        self.start_address = Some(start_address);
        self
    }

    pub fn with_end_address(mut self, end_address: String) -> Self {
        self.end_address = Some(end_address);
        self
    }

    pub fn with_subnet_mask(mut self, subnet_mask: String) -> Self {
        self.subnet_mask = Some(subnet_mask);
        self
    }

    pub fn with_lease_time(mut self, lease_time: u32) -> Self {
        self.lease_time = lease_time;
        self
    }
}

// ================

impl PzaPayload for DhcpServerConfigPayload {
    fn pza_id(&self) -> &PzaId {
        &self.pza_id
    }
}

// ================

impl JsonPayload for DhcpServerConfigPayload {}
