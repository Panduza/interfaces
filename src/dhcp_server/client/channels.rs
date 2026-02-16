use crate::{
    hello::HelloPayload,
    payloads::{
        DhcpServerConfigPayload, ErrorPayload, ObjectPayload, OnOffPayload, TriggerPayload,
    },
};
use std::sync::Arc;
use tokio::sync::broadcast;

const CHANNEL_BUFFER_SIZE: usize = 16;

#[derive(Clone)]
pub struct Channels {
    pub hello: broadcast::Sender<Arc<HelloPayload>>,
    pub error: broadcast::Sender<Arc<ErrorPayload>>,
    //
    pub interface_list: broadcast::Sender<Arc<ObjectPayload>>,
    pub interface_list_request: broadcast::Sender<Arc<TriggerPayload>>,
    //
    pub enable: broadcast::Sender<Arc<OnOffPayload>>,
    pub enable_set: broadcast::Sender<Arc<OnOffPayload>>,
    //
    pub config: broadcast::Sender<Arc<DhcpServerConfigPayload>>,
    pub config_set: broadcast::Sender<Arc<DhcpServerConfigPayload>>,
}

impl Channels {
    // ------------------------------------------------------------------------------

    /// Create a new Channels instance with initialized broadcast channels.
    pub fn new() -> Self {
        Self {
            hello: broadcast::channel(CHANNEL_BUFFER_SIZE).0,
            error: broadcast::channel(CHANNEL_BUFFER_SIZE).0,
            interface_list: broadcast::channel(CHANNEL_BUFFER_SIZE).0,
            interface_list_request: broadcast::channel(CHANNEL_BUFFER_SIZE).0,
            enable: broadcast::channel(CHANNEL_BUFFER_SIZE).0,
            enable_set: broadcast::channel(CHANNEL_BUFFER_SIZE).0,
            config: broadcast::channel(CHANNEL_BUFFER_SIZE).0,
            config_set: broadcast::channel(CHANNEL_BUFFER_SIZE).0,
        }
    }

    // ------------------------------------------------------------------------------

    // pub fn state_sender(&self) -> broadcast::Sender<Arc<OnOffPayload>> {
    //     self.state.clone()
    // }
}
