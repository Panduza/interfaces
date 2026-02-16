use crate::payloads::{ErrorPayload, JsonPayload, PzaPayload};
use anyhow::anyhow;
use panduza_helpers::PzaMqttClient;
use std::{fmt::Debug, sync::Arc};
use tokio::sync::broadcast::Receiver as BroadcastReceiver;

pub struct DualSyncClient<PYL1: JsonPayload + PzaPayload> {
    mqtt_client: PzaMqttClient,
    topic_1: String,
    // topic_2: String,
    // topic_error: String,
    // receiver_1: BroadcastReceiver<Arc<PYL1>>,
    receiver_2: BroadcastReceiver<Arc<PYL1>>,
    receiver_error: BroadcastReceiver<Arc<ErrorPayload>>,
}

impl<PYL1: JsonPayload + PzaPayload> Clone for DualSyncClient<PYL1> {
    fn clone(&self) -> Self {
        Self {
            mqtt_client: self.mqtt_client.clone(),
            topic_1: self.topic_1.clone(),
            // topic_2: self.topic_2.clone(),
            // topic_error: self.topic_error.clone(),
            // receiver_1: self.receiver_1.resubscribe(),
            receiver_2: self.receiver_2.resubscribe(),
            receiver_error: self.receiver_error.resubscribe(),
        }
    }
}

impl<PYL1: JsonPayload + PzaPayload + PartialEq + Debug> DualSyncClient<PYL1> {
    /// Creates a new DualSyncClient instance.
    pub fn new(
        mqtt_client: PzaMqttClient,
        topic_1: String,
        // topic_2: String,
        // topic_error: String,
        // receiver_1: BroadcastReceiver<Arc<PYL1>>,
        receiver_2: BroadcastReceiver<Arc<PYL1>>,
        receiver_error: BroadcastReceiver<Arc<ErrorPayload>>,
    ) -> Self {
        Self {
            mqtt_client,
            topic_1,
            // topic_2,
            // topic_error,
            // receiver_1,
            receiver_2,
            receiver_error,
        }
    }

    /// Creates a new DualSyncClient instance.
    pub async fn set(&mut self, payload: PYL1, timeout: std::time::Duration) -> anyhow::Result<()> {
        // Clone the request ID
        let request_id = payload.pza_id().clone();

        // Publish the payload to topic_1
        self.mqtt_client
            .publish(&self.topic_1, payload.to_json_bytes()?)
            .await?;

        // Wait for a response on topic_2 or an error on topic_error
        let result = tokio::time::timeout(timeout, async {
            loop {
                tokio::select! {
                    response = self.receiver_2.recv() => {
                        match response {
                            Ok(response_payload) => {
                                let id = response_payload.pza_id();
                                if id != &request_id {
                                    continue; // Ignore messages with different request IDs
                                }
                                if &*response_payload == &payload {
                                    return Ok(());
                                }
                                else {
                                    return Err(anyhow!("Received unexpected response payload: {:?}", response_payload));
                                }
                            }
                            Err(e) => {
                                return Err(anyhow!("Error receiving response: {}", e));
                            }
                        }
                    }
                    error_response = self.receiver_error.recv() => {
                        match error_response {
                            Ok(error_payload) => {
                                let id = error_payload.pza_id();
                                if id != &request_id {
                                    continue; // Ignore messages with different request IDs
                                }
                                return Err(anyhow!("Received error: {:?}", error_payload));
                            }
                            Err(e) => {
                                return Err(anyhow!("Error receiving error payload: {}", e));
                            }
                        }
                    }
                }
            }
        })
        .await;

        // Process the result
        match result {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow!("Timeout waiting for response")),
        }
    }
}
