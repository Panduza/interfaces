use crate::payloads::{ErrorPayload, JsonPayload, PzaPayload};
use anyhow::anyhow;
use panduza_helpers::PzaMqttClient;
use std::sync::Arc;
use tokio::sync::broadcast::Receiver as BroadcastReceiver;

pub struct DualAsyncClient<PYL2: JsonPayload + PzaPayload> {
    mqtt_client: PzaMqttClient,
    topic_1: String,
    // topic_2: String,
    // topic_error: String,
    // receiver_1: BroadcastReceiver<Arc<PYL1>>,
    receiver_2: BroadcastReceiver<Arc<PYL2>>,
    receiver_error: BroadcastReceiver<Arc<ErrorPayload>>,
}

impl<PYL2: JsonPayload + PzaPayload> Clone for DualAsyncClient<PYL2> {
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

impl<PYL2: JsonPayload + PzaPayload> DualAsyncClient<PYL2> {
    pub fn new(
        mqtt_client: PzaMqttClient,
        topic_1: String,
        // topic_2: String,
        // topic_error: String,
        // receiver_1: BroadcastReceiver<Arc<PYL1>>,
        receiver_2: BroadcastReceiver<Arc<PYL2>>,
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

    /// Creates a new DualAsyncClient instance.
    pub async fn execute(
        &mut self,
        payload: impl JsonPayload + PzaPayload,
        timeout: std::time::Duration,
    ) -> anyhow::Result<Arc<PYL2>> {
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
                                return Ok(response_payload);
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
            Ok(Ok(payload)) => Ok(payload),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow!("Timeout waiting for response")),
        }
    }
}
