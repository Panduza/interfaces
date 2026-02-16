use crate::payloads::JsonPayload;
use panduza_helpers::PzaMqttClient;

pub struct DownClient {
    mqtt_client: PzaMqttClient,
    topic_1: String,
}

impl Clone for DownClient {
    fn clone(&self) -> Self {
        Self {
            mqtt_client: self.mqtt_client.clone(),
            topic_1: self.topic_1.clone(),
        }
    }
}

impl DownClient {
    /// Creates a new DownClient instance.
    pub fn new(mqtt_client: PzaMqttClient, topic_1: String) -> Self {
        Self {
            mqtt_client,
            topic_1,
        }
    }

    /// Creates a new DownClient instance.
    pub async fn send(&mut self, payload: impl JsonPayload) -> anyhow::Result<()> {
        // Publish the payload to topic_1
        self.mqtt_client
            .publish(&self.topic_1, payload.to_json_bytes()?)
            .await?;
        Ok(())
    }
}
