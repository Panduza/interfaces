use bytes::Bytes;
use panduza_helpers::PzaMqttClient;
use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::broadcast;
use tokio::sync::Mutex;

use tracing::error;

use tracing::warn;

use crate::payloads::HelloPayload;
use crate::payloads::JsonPayload;

pub type HelloPack = (String, Arc<HelloPayload>);

#[derive(Default)]
/// Builder pattern for creating HelloClient instances
pub struct HelloClientBuilder {
    /// MQTT broker configuration
    pub url: Option<String>,
}

impl HelloClientBuilder {
    // ------------------------------------------------------------------------

    /// Create a new builder from broker configuration
    pub fn with_url(mut self, url: String) -> Self {
        self.url = Some(url);
        self
    }

    // ------------------------------------------------------------------------

    /// Build the HelloClient instance
    pub fn build(self) -> anyhow::Result<HelloClient> {
        let (client, event_loop) = PzaMqttClient::builder().with_base_id("hello").build();

        Ok(HelloClient::new_from_builder(client, event_loop))
    }
}

/// Client for interacting with a power supply device via MQTT protocol.
///
/// Provides high-level operations for controlling power supply voltage, current,
/// and output state, with real-time updates via broadcast channels.
pub struct HelloClient {
    /// The underlying MQTT client for network communication.
    mqtt_client: PzaMqttClient,

    /// Channel for broadcasting output enable state changes.
    new_hello_channel: (
        broadcast::Sender<HelloPack>, // must also send the topic
        broadcast::Receiver<HelloPack>,
    ),

    /// Key: interface topic
    /// Value: last received payload
    hello_book: Arc<Mutex<HashMap<String, HelloPayload>>>,
}

// ================

impl Clone for HelloClient {
    // ------------------------------------------------------------------------------

    /// Creates a clone of the HelloClient with new channel receivers.
    fn clone(&self) -> Self {
        Self {
            mqtt_client: self.mqtt_client.clone(),
            new_hello_channel: (
                self.new_hello_channel.0.clone(),
                self.new_hello_channel.1.resubscribe(),
            ),
            hello_book: self.hello_book.clone(),
        }
    }
    // ------------------------------------------------------------------------------
}

// ================

impl HelloClient {
    // ------------------------------------------------------------------------------

    /// Creates a new builder for configuring HelloClient instances.
    pub fn builder() -> HelloClientBuilder {
        HelloClientBuilder::default()
    }

    // ------------------------------------------------------------------------------

    /// Creates a new PowerSupplyClient with existing MQTT client and event loop.
    ///
    /// Automatically starts the background task loop for handling MQTT events.
    fn new_from_builder(client: PzaMqttClient, event_loop: rumqttc::EventLoop) -> Self {
        // Initialize broadcast channels for state updates
        let (hello_tx, hello_rx) = broadcast::channel::<HelloPack>(100);

        // Create the client instance
        let obj = Self {
            mqtt_client: client,
            new_hello_channel: (hello_tx, hello_rx),
            hello_book: Arc::new(Mutex::new(HashMap::new())),
        };

        // Start the background task loop for handling MQTT events
        let _task_handler = tokio::spawn(Self::task_loop(obj.clone(), event_loop));
        obj
    }

    // ------------------------------------------------------------------------------

    /// Background task loop to handle MQTT events and update client state.
    ///
    /// Subscribes to all relevant topics and processes incoming messages,
    /// updating internal state and broadcasting changes to subscribers.
    async fn task_loop(client: HelloClient, mut event_loop: rumqttc::EventLoop) {
        // Subscribe to all relevant topics
        client
            .mqtt_client
            .subscribe_to_topics(vec!["+/+/hello".to_string()])
            .await;

        // Event loop to process incoming MQTT messages
        loop {
            while let Ok(event) = event_loop.poll().await {
                match event {
                    rumqttc::Event::Incoming(incoming) => match incoming {
                        rumqttc::Packet::Publish(packet) => {
                            let topic = packet.topic;
                            let payload = packet.payload;
                            client.handle_incoming_message(&topic, payload).await;
                        }
                        _ => {}
                    },
                    rumqttc::Event::Outgoing(outgoing) => match outgoing {
                        _ => {}
                    },
                }
            }
        }
    }

    // ------------------------------------------------------------------------------

    /// Handles incoming MQTT messages and updates internal state.
    ///
    /// Processes messages based on topic type and broadcasts updates
    /// to appropriate channels for real-time notifications.
    async fn handle_incoming_message(&self, topic: &String, payload: Bytes) {
        if topic.ends_with("/hello") {
            match HelloPayload::from_json_bytes(payload) {
                Ok(hello_payload) => {
                    // Check if this is the first time we receive this topic
                    let is_first_time = {
                        let mut book = self.hello_book.lock().await;
                        let is_new = !book.contains_key(topic);
                        book.insert(topic.clone(), hello_payload.clone());
                        is_new
                    };

                    // Broadcast only the first time
                    if is_first_time {
                        let _ = self
                            .new_hello_channel
                            .0
                            .send((topic.clone(), Arc::new(hello_payload.clone())));
                    }
                }
                Err(e) => {
                    error!("Failed to parse HelloPayload from topic {}: {}", topic, e);
                }
            }
        } else {
            warn!("Received message on unknown topic: {}", topic);
        }
    }

    /// Subscribes to output current state changes.
    ///
    /// Returns a receiver that will receive notifications when the power
    /// supply current limit is modified.
    pub fn subscribe_new_hello(&self) -> broadcast::Receiver<HelloPack> {
        self.new_hello_channel.0.subscribe()
    }

    // ------------------------------------------------------------------------------
}
