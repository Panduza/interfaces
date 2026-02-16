use crate::payloads::JsonPayload;
use bytes::Bytes;
use std::{fmt::Debug, sync::Arc};
use tokio::sync::broadcast::Sender as BroadcastSender;
use tracing::error;

/// Generic function to handle incoming payloads.
/// Parses the payload and sends it through the provided channel.
///
/// Not error return because we cannot handle errors in the calling loop properly for now.
///
/// ===== OVER
pub fn handle_incoming_payload<P: JsonPayload + Debug>(
    client_name: &String,
    payload: Bytes,
    sender: &BroadcastSender<Arc<P>>,
    payload_name: &str,
) {
    match P::from_json_bytes(payload) {
        Err(e) => {
            error!(
                "[{}] Failed to parse {} payload: {}",
                client_name, payload_name, e
            );
        }
        Ok(parsed_payload) => {
            sender
                .send(Arc::new(parsed_payload))
                .expect("channel error");
        }
    }
}
