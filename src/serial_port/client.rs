mod builder;

use super::OnOffPayload;
use super::OnOffValue;
use crate::handle_incoming_payload;
use crate::payloads::BytesPayload;
use crate::payloads::ErrorPayload;
use crate::payloads::SerialConfigPayload;
use crate::serial_port::client::builder::SerialPortClientBuilder;
use crate::serial_port::SerialPortTopicId;
use crate::serial_port::SerialPortTopics;
use crate::DownClient;
use crate::DualSyncClient;
use crate::UpClient;
use bytes::Bytes;
use panduza_helpers::PzaMqttClient;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::sync::broadcast::Sender as BroadcastSender;
use tracing::error;

/// Client for interacting with a serial port device via MQTT protocol.
///
/// Provides high-level operations for controlling serial port communication.
#[derive(Clone)]
pub struct SerialPortClient {
    /// Name identifier of the serial port device.
    pub instance_name: String,
    /// The underlying MQTT client for network communication.
    mqtt_client: PzaMqttClient,

    /// MQTT topics configuration for this device instance.
    topics: SerialPortTopics,

    rx_channel: BroadcastSender<Arc<BytesPayload>>,
    tx_channel: BroadcastSender<Arc<BytesPayload>>,
    // error_channel: broadcast::Sender<Arc<ErrorPayload>>,

    // ///
    // config_channel: BroadcastSender<Arc<SerialConfigPayload>>,

    // ///
    // co_state_channel: BroadcastSender<Arc<OnOffPayload>>,
    /// Dual sync client for configuration commands.
    config_client: DualSyncClient<SerialConfigPayload>,
    /// Dual sync client for connection state commands.
    co_state_client: DualSyncClient<OnOffPayload>,

    tx_client: DownClient,
    rx_client: UpClient<BytesPayload>,

    /// Timeout duration for requests
    request_timeout: Duration,
}

// ================

impl SerialPortClient {
    // ------------------------------------------------------------------------------

    /// Creates a new builder for configuring SerialPortClient instances.
    pub fn builder() -> SerialPortClientBuilder {
        SerialPortClientBuilder::default()
    }

    // ------------------------------------------------------------------------------

    pub fn tx(&self) -> DownClient {
        self.tx_client.clone()
    }

    // ------------------------------------------------------------------------------

    pub fn rx(&self) -> UpClient<BytesPayload> {
        self.rx_client.clone()
    }

    // ------------------------------------------------------------------------------

    /// Sets the configuration of the serial port client.
    ///
    pub async fn set_config(&mut self, config: SerialConfigPayload) -> anyhow::Result<()> {
        self.config_client.set(config, self.request_timeout).await
    }

    // ------------------------------------------------------------------------------

    /// Sets the connection state of the serial port client.
    ///
    pub async fn set_connection_state(&mut self, state: OnOffValue) -> anyhow::Result<()> {
        self.co_state_client
            .set(OnOffPayload::from_value(state), self.request_timeout)
            .await
    }

    // ------------------------------------------------------------------------------

    /// Creates a new SerialPortClient with existing MQTT client and event loop.
    ///
    /// Automatically starts the background task loop for handling MQTT events.
    fn new_from_builder(
        instance_name: String,
        client: PzaMqttClient,
        event_loop: rumqttc::EventLoop,
    ) -> Self {
        // Topics
        let topics = SerialPortTopics::new(&instance_name);

        //
        let (rx_tx, rx_rx) = broadcast::channel::<Arc<BytesPayload>>(32);
        //
        let (tx_tx, _tx_rx) = broadcast::channel::<Arc<BytesPayload>>(32);
        //
        let (_error_tx, error_rx) = broadcast::channel::<Arc<ErrorPayload>>(32);
        //
        let (_config_tx, config_rx) = broadcast::channel::<Arc<SerialConfigPayload>>(32);
        //
        let (_co_state_tx, co_state_rx) = broadcast::channel::<Arc<OnOffPayload>>(32);

        // Create the client instance
        let obj = Self {
            instance_name: instance_name.clone(),
            mqtt_client: client.clone(),
            rx_channel: rx_tx,
            tx_channel: tx_tx,
            // error_channel: error_tx,
            // config_channel: config_tx,
            // co_state_channel: co_state_tx,
            config_client: DualSyncClient::new(
                client.clone(),
                topics.config_set.clone(),
                config_rx,
                error_rx.resubscribe(),
            ),
            co_state_client: DualSyncClient::new(
                client.clone(),
                topics.connection_state_set.clone(),
                co_state_rx,
                error_rx.resubscribe(),
            ),
            tx_client: DownClient::new(client.clone(), topics.tx.clone()),
            rx_client: UpClient::new(client.clone(), rx_rx),
            topics: topics,
            request_timeout: Duration::from_secs(5),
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
    async fn task_loop(client: SerialPortClient, mut event_loop: rumqttc::EventLoop) {
        // Subscribe to all relevant topics
        client
            .mqtt_client
            .subscribe_to_topics(client.topics.vec_sub_client())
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
        let id = self.topics.topic_to_id(topic);
        match id {
            None => {
                error!("[{}] Unknown topic received: {}", self.instance_name, topic);
                return;
            }
            Some(SerialPortTopicId::Rx) => {
                handle_incoming_payload::<BytesPayload>(
                    &self.instance_name,
                    payload,
                    &self.rx_channel,
                    "rx",
                );
            }
            Some(SerialPortTopicId::Tx) => {
                handle_incoming_payload::<BytesPayload>(
                    &self.instance_name,
                    payload,
                    &self.tx_channel,
                    "tx",
                );
            }
            _ => {
                error!(
                    "[{}] Unexpected topic received: {}",
                    self.instance_name, topic
                );
            }
        }
    }

    // ------------------------------------------------------------------------------
}
