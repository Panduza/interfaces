mod builder;

use bytes::Bytes;
use panduza_helpers::PzaMqttClient;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::sync::RwLock;

use tracing::error;
use tracing::trace;
use tracing::warn;

use super::topics::ModbusClientTopicId;
use super::topics::ModbusClientTopics;

use crate::custom::handle_incoming_payload;
use crate::custom::DualAsyncClient;
use crate::custom::DualSyncClient;
use crate::payloads::ErrorPayload;
use crate::payloads::ModbusConfigPayload;
use crate::payloads::ModbusFramePayload;
use crate::payloads::OnOffPayload;
use crate::payloads::OnOffValue;

use tokio::sync::broadcast::Sender as BroadcastSender;

use builder::ModbusClientBuilder;

/// Client for interacting with a modbus device via MQTT protocol.
///
/// Provides high-level operations for modbus communication and configuration,
/// with real-time updates via broadcast channels.
pub struct ModbusClientClient {
    /// Name identifier of the modbus client device.
    pub client_name: String,

    /// The underlying MQTT client for network communication.
    mqtt_client: PzaMqttClient,

    /// Channel for broadcasting response changes.
    response_channel: (
        broadcast::Sender<Arc<ModbusFramePayload>>,
        broadcast::Receiver<Arc<ModbusFramePayload>>,
    ),
    /// Channel for broadcasting error messages.
    error_channel: broadcast::Sender<Arc<ErrorPayload>>,

    ///
    config_channel: BroadcastSender<Arc<ModbusConfigPayload>>,

    ///
    co_state_channel: BroadcastSender<Arc<OnOffPayload>>,

    /// MQTT topics configuration for this device instance.
    topics: ModbusClientTopics,

    /// Timeout duration for requests
    request_timeout: Duration,

    /// Dual async client for sending requests and receiving responses.
    request_client: DualAsyncClient<ModbusFramePayload>,
    /// Dual sync client for configuration commands.
    config_client: DualSyncClient<ModbusConfigPayload>,
    /// Dual sync client for connection state commands.
    co_state_client: DualSyncClient<OnOffPayload>,
}

// ================

impl Clone for ModbusClientClient {
    // ------------------------------------------------------------------------------

    /// Creates a clone of the ModbusClientClient with new channel receivers.
    fn clone(&self) -> Self {
        Self {
            client_name: self.client_name.clone(),
            mqtt_client: self.mqtt_client.clone(),
            response_channel: (
                self.response_channel.0.clone(),
                self.response_channel.1.resubscribe(),
            ),
            config_channel: self.config_channel.clone(),
            co_state_channel: self.co_state_channel.clone(),
            error_channel: self.error_channel.clone(),
            topics: self.topics.clone(),
            request_timeout: self.request_timeout,
            request_client: self.request_client.clone(),
            config_client: self.config_client.clone(),
            co_state_client: self.co_state_client.clone(),
        }
    }
    // ------------------------------------------------------------------------------
}

// ================

impl ModbusClientClient {
    // ------------------------------------------------------------------------------

    /// Creates a new builder for configuring ModbusClientClient instances.
    pub fn builder() -> ModbusClientBuilder {
        ModbusClientBuilder::default()
    }

    /// Wraps the ModbusClientClient in an Arc and RwLock for shared access.
    pub fn into_shared(self) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(self))
    }

    // ------------------------------------------------------------------------------

    /// Creates a new ModbusClientClient with existing MQTT client and event loop.
    ///
    /// Automatically starts the background task loop for handling MQTT events.
    fn new_from_builder(
        client_name: String,
        request_timeout: Duration,
        client: PzaMqttClient,
        event_loop: rumqttc::EventLoop,
    ) -> Self {
        // Initialize MQTT topics for this client
        let topics = ModbusClientTopics::new(&client_name);

        // Initialize broadcast channels for state updates
        let (response_tx, response_rx) = broadcast::channel::<Arc<ModbusFramePayload>>(32);

        let (config_tx, config_rx) = broadcast::channel::<Arc<ModbusConfigPayload>>(32);

        let (co_state_tx, co_state_rx) = broadcast::channel::<Arc<OnOffPayload>>(32);

        let (error_tx, error_rx) = broadcast::channel::<Arc<ErrorPayload>>(32);

        // Create the client instance
        let obj = Self {
            topics: ModbusClientTopics::new(&client_name),
            client_name,
            mqtt_client: client.clone(),

            response_channel: (response_tx, response_rx.resubscribe()),

            config_channel: config_tx,
            co_state_channel: co_state_tx,

            error_channel: error_tx,

            request_timeout,

            request_client: DualAsyncClient::new(
                client.clone(),
                topics.request.clone(),
                response_rx.resubscribe(),
                error_rx.resubscribe(),
            ),

            config_client: DualSyncClient::new(
                client.clone(),
                topics.config_set.clone(),
                config_rx.resubscribe(),
                error_rx.resubscribe(),
            ),

            co_state_client: DualSyncClient::new(
                client.clone(),
                topics.co_state_set.clone(),
                // state_rx.resubscribe(),
                co_state_rx.resubscribe(),
                error_rx.resubscribe(),
            ),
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
    async fn task_loop(client: ModbusClientClient, mut event_loop: rumqttc::EventLoop) {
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
                error!("[{}] Unknown topic received: {}", self.client_name, topic);
                return;
            }
            Some(ModbusClientTopicId::Hello) => {
                // Handle status updates
                trace!("[{}] Hello message received", self.client_name);
            }
            Some(ModbusClientTopicId::Error) => {
                handle_incoming_payload::<ErrorPayload>(
                    &self.client_name,
                    payload,
                    &self.error_channel,
                    "error",
                );
            }
            Some(ModbusClientTopicId::Response) => {
                handle_incoming_payload::<ModbusFramePayload>(
                    &self.client_name,
                    payload,
                    &self.response_channel.0,
                    "modbus response",
                );
            }
            Some(ModbusClientTopicId::Config) => {
                handle_incoming_payload::<ModbusConfigPayload>(
                    &self.client_name,
                    payload,
                    &self.config_channel,
                    "modbus config",
                );
            }
            Some(ModbusClientTopicId::CoState) => {
                handle_incoming_payload::<OnOffPayload>(
                    &self.client_name,
                    payload,
                    &self.co_state_channel,
                    "modbus connection state",
                );
            }
            Some(ModbusClientTopicId::Request)
            | Some(ModbusClientTopicId::ConfigSet)
            | Some(ModbusClientTopicId::CoStateSet) => {
                // These are command topics that the client sends to, not receives from
                warn!(
                    "[{}] Unexpected command topic received: {}",
                    self.client_name, topic
                );
            }
        }
    }

    // ------------------------------------------------------------------------------

    /// Sets the configuration of the modbus client.
    ///
    /// ===== OVER
    pub async fn set_config(&mut self, config: ModbusConfigPayload) -> anyhow::Result<()> {
        self.config_client.set(config, self.request_timeout).await
    }

    // ------------------------------------------------------------------------------

    /// Sets the connection state of the modbus client.
    ///
    /// ===== OVER
    pub async fn set_connection_state(&mut self, state: OnOffValue) -> anyhow::Result<()> {
        self.co_state_client
            .set(OnOffPayload::from_value(state), self.request_timeout)
            .await
    }

    // ------------------------------------------------------------------------------

    /// Reads holding registers from the modbus device.
    ///
    /// ===== OVER
    pub async fn read_holding_registers(
        &mut self,
        starting_address: u16,
        quantity: u16,
    ) -> anyhow::Result<Vec<u16>> {
        self.request_client
            .execute(
                ModbusFramePayload::new_read_holding_registers(starting_address, quantity),
                self.request_timeout,
            )
            .await?
            .as_read_holding_registers_response()
    }

    // ------------------------------------------------------------------------------

    /// Reads coils from the modbus device.
    pub async fn read_coils(
        &mut self,
        starting_address: u16,
        quantity: u16,
    ) -> anyhow::Result<Vec<bool>> {
        self.request_client
            .execute(
                ModbusFramePayload::new_read_coils(starting_address, quantity),
                self.request_timeout,
            )
            .await?
            .as_read_coils_response()
    }

    // ------------------------------------------------------------------------------

    /// Reads discrete inputs from the modbus device.
    pub async fn read_discrete_inputs(
        &mut self,
        starting_address: u16,
        quantity: u16,
    ) -> anyhow::Result<Vec<bool>> {
        self.request_client
            .execute(
                ModbusFramePayload::new_read_discrete_inputs(starting_address, quantity),
                self.request_timeout,
            )
            .await?
            .as_read_discrete_inputs_response()
    }

    // ------------------------------------------------------------------------------

    /// Reads input registers from the modbus device.
    pub async fn read_input_registers(
        &mut self,
        starting_address: u16,
        quantity: u16,
    ) -> anyhow::Result<Vec<u16>> {
        self.request_client
            .execute(
                ModbusFramePayload::new_read_input_registers(starting_address, quantity),
                self.request_timeout,
            )
            .await?
            .as_read_input_registers_response()
    }

    // ------------------------------------------------------------------------------

    /// Writes a single coil to the modbus device.
    pub async fn write_single_coil(&mut self, address: u16, value: bool) -> anyhow::Result<()> {
        self.request_client
            .execute(
                ModbusFramePayload::new_write_single_coil(address, value),
                self.request_timeout,
            )
            .await?
            .as_write_single_coil_response()
    }

    // ------------------------------------------------------------------------------

    /// Writes a single register to the modbus device.
    pub async fn write_single_register(&mut self, address: u16, value: u16) -> anyhow::Result<()> {
        self.request_client
            .execute(
                ModbusFramePayload::new_write_single_register(address, value),
                self.request_timeout,
            )
            .await?
            .as_write_single_register_response()
    }

    // ------------------------------------------------------------------------------

    /// Writes multiple coils to the modbus device.
    pub async fn write_multiple_coils(
        &mut self,
        starting_address: u16,
        values: Vec<bool>,
    ) -> anyhow::Result<()> {
        self.request_client
            .execute(
                ModbusFramePayload::new_write_multiple_coils(starting_address, values),
                self.request_timeout,
            )
            .await?
            .as_write_multiple_coils_response()
    }

    // ------------------------------------------------------------------------------

    /// Writes multiple registers to the modbus device.
    pub async fn write_multiple_registers(
        &mut self,
        starting_address: u16,
        values: Vec<u16>,
    ) -> anyhow::Result<()> {
        self.request_client
            .execute(
                ModbusFramePayload::new_write_multiple_registers(starting_address, values),
                self.request_timeout,
            )
            .await?
            .as_write_multiple_registers_response()
    }

    // ------------------------------------------------------------------------------
}
