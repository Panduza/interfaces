use crate::hello::HelloPayload;
use std::sync::Arc;
use tokio::sync::broadcast;

const CHANNEL_BUFFER_SIZE: usize = 16;

#[derive(Clone)]
pub struct Channels {
    pub hello: broadcast::Sender<Arc<HelloPayload>>,
    // pub state: broadcast::Sender<Arc<OnOffPayload>>, //     ,
    //     broadcast::Receiver<Arc<OnOffPayload>>,
    // ),
    // /// Channel for broadcasting voltage setting changes.
    // voltage: (
    //     broadcast::Sender<Arc<NumberPayload>>,
    //     broadcast::Receiver<Arc<NumberPayload>>,
    // ),
    // /// Channel for broadcasting current limit changes.
    // current: (
    //     broadcast::Sender<Arc<NumberPayload>>,
    //     broadcast::Receiver<Arc<NumberPayload>>,
    // ),
}

impl Channels {
    // ------------------------------------------------------------------------------

    /// Create a new Channels instance with initialized broadcast channels.
    pub fn new() -> Self {
        let (hello_tx, _hello_rx) = broadcast::channel(CHANNEL_BUFFER_SIZE);
        // let (state_tx, _state_rx) = broadcast::channel(CHANNEL_BUFFER_SIZE);
        Self {
            hello: hello_tx,
            // state: state_tx,
        }
    }

    // ------------------------------------------------------------------------------

    // pub fn state_sender(&self) -> broadcast::Sender<Arc<OnOffPayload>> {
    //     self.state.clone()
    // }
}
