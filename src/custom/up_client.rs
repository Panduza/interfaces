use crate::payloads::{JsonPayload, PzaPayload};
use panduza_helpers::PzaMqttClient;
use std::{fmt::Debug, sync::Arc};
use tokio::sync::broadcast::Receiver as BroadcastReceiver;

pub struct UpClient<PYL1: JsonPayload + PzaPayload> {
    mqtt_client: PzaMqttClient,
    receiver_2: BroadcastReceiver<Arc<PYL1>>,
}

impl<PYL1: JsonPayload + PzaPayload> Clone for UpClient<PYL1> {
    fn clone(&self) -> Self {
        Self {
            mqtt_client: self.mqtt_client.clone(),

            receiver_2: self.receiver_2.resubscribe(),
        }
    }
}

impl<PYL1: JsonPayload + PzaPayload + PartialEq + Debug> UpClient<PYL1> {
    /// Creates a new UpClient instance.
    pub fn new(mqtt_client: PzaMqttClient, receiver_2: BroadcastReceiver<Arc<PYL1>>) -> Self {
        Self {
            mqtt_client,
            receiver_2,
        }
    }

    pub fn subscribe(&mut self) -> BroadcastReceiver<Arc<PYL1>> {
        self.receiver_2.resubscribe()
    }
}
