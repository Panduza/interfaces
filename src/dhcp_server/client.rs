mod builder;
mod channels;

use crate::handle_incoming_payload;
use crate::hello::HelloPayload;
use crate::DualAsyncClient;
use crate::DualSyncClient;
use crate::HeartbeatClient;
use crate::HeartbeatEvent;
use bytes::Bytes;
use panduza_helpers::PzaMqttClient;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::error;

use super::topics::DhcpServerTopicId;
use super::topics::DhcpServerTopics;

use crate::dhcp_server::client::builder::DhcpServerClientBuilder;
use crate::payloads::OnOffPayload;

use crate::payloads::*;

use channels::Channels;
use tokio::sync::broadcast::Receiver as BroadcastReceiver;

/// Client for interacting with a power supply device via MQTT protocol.
///
/// Provides high-level operations for controlling power supply voltage, current,
/// and output state, with real-time updates via broadcast channels.
pub struct DhcpServerClient {
    /// Name identifier of the power supply device.
    pub instance_name: String,

    /// The underlying MQTT client for network communication.
    mqtt_client: PzaMqttClient,

    heartbeat_client: HeartbeatClient,

    channels: channels::Channels,

    ///
    interface_list_client: DualAsyncClient<ObjectPayload>,
    ///
    config_client: DualSyncClient<DhcpServerConfigPayload>,
    ///
    enable_state_client: DualSyncClient<OnOffPayload>,

    /// MQTT topics configuration for this device instance.
    topics: DhcpServerTopics,
}

// ================

impl Clone for DhcpServerClient {
    // ------------------------------------------------------------------------------

    /// Creates a clone of the DhcpServerClient with new channel receivers.
    fn clone(&self) -> Self {
        Self {
            instance_name: self.instance_name.clone(),
            mqtt_client: self.mqtt_client.clone(),

            channels: self.channels.clone(),
            topics: self.topics.clone(),

            interface_list_client: self.interface_list_client.clone(),
            config_client: self.config_client.clone(),
            enable_state_client: self.enable_state_client.clone(),

            heartbeat_client: self.heartbeat_client.clone(),
        }
    }
    // ------------------------------------------------------------------------------
}

// ================

impl DhcpServerClient {
    // ------------------------------------------------------------------------------

    /// Creates a new builder for configuring DhcpServerClient instances.
    pub fn builder() -> DhcpServerClientBuilder {
        DhcpServerClientBuilder::default()
    }

    /// Wraps the DhcpServerClient in an Arc and RwLock for shared access.
    pub fn into_shared(self) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(self))
    }

    // ------------------------------------------------------------------------------

    /// Creates a new DhcpServerClient with existing MQTT client and event loop.
    ///
    /// Automatically starts the background task loop for handling MQTT events.
    fn new_from_builder(
        instance_name: String,
        client: PzaMqttClient,
        event_loop: rumqttc::EventLoop,
    ) -> Self {
        // Initialize broadcast channels for state updates

        let channels = Channels::new();

        let topics = DhcpServerTopics::new(&instance_name);

        // Create the client instance
        let obj = Self {
            topics: DhcpServerTopics::new(&instance_name),

            instance_name,

            heartbeat_client: HeartbeatClient::new(client.clone(), channels.hello.subscribe()),

            interface_list_client: DualAsyncClient::new(
                client.clone(),
                topics.interface_list_request.clone(),
                channels.interface_list.subscribe(),
                channels.error.subscribe(),
            ),
            config_client: DualSyncClient::new(
                client.clone(),
                topics.config_set.clone(),
                channels.config.subscribe(),
                channels.error.subscribe(),
            ),
            enable_state_client: DualSyncClient::new(
                client.clone(),
                topics.enable_set.clone(),
                channels.enable.subscribe(),
                channels.error.subscribe(),
            ),

            mqtt_client: client,
            channels,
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
    async fn task_loop(client: DhcpServerClient, mut event_loop: rumqttc::EventLoop) {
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
            Some(DhcpServerTopicId::Hello) => {
                handle_incoming_payload::<HelloPayload>(
                    &self.instance_name,
                    payload,
                    &self.channels.hello,
                    "hello",
                );
            }
            Some(DhcpServerTopicId::Error) => {
                // Handle error messages
                let msg = String::from_utf8(payload.to_vec()).unwrap_or_default();
                error!("[{}] Error received: {}", self.instance_name, msg);
            }
            Some(DhcpServerTopicId::InterfaceList) => {
                handle_incoming_payload::<ObjectPayload>(
                    &self.instance_name,
                    payload,
                    &self.channels.interface_list,
                    "interface_list",
                );
            }
            Some(DhcpServerTopicId::InterfaceListRequest) => {
                handle_incoming_payload::<TriggerPayload>(
                    &self.instance_name,
                    payload,
                    &self.channels.interface_list_request,
                    "interface_list_request",
                );
            }
            Some(DhcpServerTopicId::Enable) => {
                handle_incoming_payload::<OnOffPayload>(
                    &self.instance_name,
                    payload,
                    &self.channels.enable,
                    "enable",
                );
            }
            Some(DhcpServerTopicId::EnableSet) => {
                handle_incoming_payload::<OnOffPayload>(
                    &self.instance_name,
                    payload,
                    &self.channels.enable_set,
                    "enable_set",
                );
            }
            Some(DhcpServerTopicId::Config) => {
                handle_incoming_payload::<DhcpServerConfigPayload>(
                    &self.instance_name,
                    payload,
                    &self.channels.config,
                    "config",
                );
            }
            Some(DhcpServerTopicId::ConfigSet) => {
                handle_incoming_payload::<DhcpServerConfigPayload>(
                    &self.instance_name,
                    payload,
                    &self.channels.config_set,
                    "config_set",
                );
            }
        }
    }

    // ------------------------------------------------------------------------------

    pub fn subscribe_heartbeat_events(&self) -> BroadcastReceiver<HeartbeatEvent> {
        self.heartbeat_client.subscribe_events()
    }

    pub async fn get_last_heartbeat_event(&self) -> Option<HeartbeatEvent> {
        self.heartbeat_client.last_event().await
    }

    // ------------------------------------------------------------------------------

    pub async fn request_interface_list(&mut self) -> anyhow::Result<Arc<ObjectPayload>> {
        let trigger = TriggerPayload::new();
        self.interface_list_client
            .execute(trigger, Duration::from_secs(5))
            .await
    }

    // ------------------------------------------------------------------------------

    pub async fn set_config(&mut self, config: DhcpServerConfigPayload) -> anyhow::Result<()> {
        self.config_client.set(config, Duration::from_secs(5)).await
    }

    // ------------------------------------------------------------------------------

    pub async fn set_enable_state(&mut self, state: OnOffPayload) -> anyhow::Result<()> {
        self.enable_state_client
            .set(state, Duration::from_secs(5))
            .await
    }
}
