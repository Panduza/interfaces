mod builder;
mod channels;

use crate::handle_incoming_payload;
use crate::hello::HelloPayload;
use crate::HeartbeatClient;
use crate::HeartbeatEvent;
use bytes::Bytes;
use panduza_helpers::PzaMqttClient;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::sync::Mutex;
use tokio::sync::RwLock;
use tracing::debug;

use tracing::error;
use tracing::trace;
use tracing::warn;

use super::topics::PowerSupplyTopicId;

use crate::payloads::JsonPayload;
use crate::payloads::NumberPayload;
use crate::payloads::OnOffPayload;
use crate::payloads::OnOffValue;
use crate::power_supply::client::builder::PowerSupplyClientBuilder;
use crate::power_supply::PowerSupplyTopics;
use crate::PzaId;

use channels::Channels;
use tokio::sync::broadcast::Receiver as BroadcastReceiver;

pub struct MutableData {
    pub state: OnOffPayload,
    pub voltage: NumberPayload,
    pub current: NumberPayload,
}

impl Default for MutableData {
    fn default() -> Self {
        Self {
            state: OnOffPayload::from_value(OnOffValue::Off),
            voltage: NumberPayload::from_string("0.00".to_string()),
            current: NumberPayload::from_string("0.00".to_string()),
        }
    }
}

/// Client for interacting with a power supply device via MQTT protocol.
///
/// Provides high-level operations for controlling power supply voltage, current,
/// and output state, with real-time updates via broadcast channels.
pub struct PowerSupplyClient {
    /// Name identifier of the power supply device.
    pub instance_name: String,

    /// The underlying MQTT client for network communication.
    mqtt_client: PzaMqttClient,

    /// Thread-safe mutable data container for current device state.
    mutable_data: Arc<Mutex<MutableData>>,

    heartbeat_client: HeartbeatClient,

    /// Channel for broadcasting output enable state changes.
    state_channel: (
        broadcast::Sender<Arc<OnOffPayload>>,
        broadcast::Receiver<Arc<OnOffPayload>>,
    ),
    /// Channel for broadcasting voltage setting changes.
    voltage_channel: (
        broadcast::Sender<Arc<NumberPayload>>,
        broadcast::Receiver<Arc<NumberPayload>>,
    ),
    /// Channel for broadcasting current limit changes.
    current_channel: (
        broadcast::Sender<Arc<NumberPayload>>,
        broadcast::Receiver<Arc<NumberPayload>>,
    ),

    channels: channels::Channels,

    /// MQTT topics configuration for this device instance.
    topics: PowerSupplyTopics,
}

// ================

impl Clone for PowerSupplyClient {
    // ------------------------------------------------------------------------------

    /// Creates a clone of the PowerSupplyClient with new channel receivers.
    fn clone(&self) -> Self {
        Self {
            instance_name: self.instance_name.clone(),
            mqtt_client: self.mqtt_client.clone(),
            mutable_data: Arc::clone(&self.mutable_data),
            state_channel: (
                self.state_channel.0.clone(),
                self.state_channel.1.resubscribe(),
            ),
            voltage_channel: (
                self.voltage_channel.0.clone(),
                self.voltage_channel.1.resubscribe(),
            ),
            current_channel: (
                self.current_channel.0.clone(),
                self.current_channel.1.resubscribe(),
            ),
            channels: self.channels.clone(),
            topics: self.topics.clone(),
            heartbeat_client: self.heartbeat_client.clone(),
        }
    }
    // ------------------------------------------------------------------------------
}

// ================

impl PowerSupplyClient {
    // ------------------------------------------------------------------------------

    /// Creates a new builder for configuring PowerSupplyClient instances.
    pub fn builder() -> PowerSupplyClientBuilder {
        PowerSupplyClientBuilder::default()
    }

    /// Wraps the PowerSupplyClient in an Arc and RwLock for shared access.
    pub fn into_shared(self) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(self))
    }

    // ------------------------------------------------------------------------------

    /// Creates a new PowerSupplyClient with existing MQTT client and event loop.
    ///
    /// Automatically starts the background task loop for handling MQTT events.
    fn new_from_builder(
        instance_name: String,
        client: PzaMqttClient,
        event_loop: rumqttc::EventLoop,
    ) -> Self {
        // Initialize broadcast channels for state updates
        let (state_tx, state_rx) = broadcast::channel::<Arc<OnOffPayload>>(32);
        let (voltage_tx, voltage_rx) = broadcast::channel::<Arc<NumberPayload>>(32);
        let (current_tx, current_rx) = broadcast::channel::<Arc<NumberPayload>>(32);

        let channels = Channels::new();

        // Create the client instance
        let obj = Self {
            topics: PowerSupplyTopics::new(&instance_name),

            instance_name,

            mutable_data: Arc::new(Mutex::new(MutableData::default())),

            state_channel: (state_tx, state_rx),
            voltage_channel: (voltage_tx, voltage_rx),
            current_channel: (current_tx, current_rx),

            heartbeat_client: HeartbeatClient::new(client.clone(), channels.hello.subscribe()),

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
    async fn task_loop(client: PowerSupplyClient, mut event_loop: rumqttc::EventLoop) {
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
            Some(PowerSupplyTopicId::Hello) => {
                handle_incoming_payload::<HelloPayload>(
                    &self.instance_name,
                    payload,
                    &self.channels.hello,
                    "hello",
                );
            }
            Some(PowerSupplyTopicId::Error) => {
                // Handle error messages
                let msg = String::from_utf8(payload.to_vec()).unwrap_or_default();
                error!("[{}] Error received: {}", self.instance_name, msg);
            }
            Some(PowerSupplyTopicId::State) => {
                // Handle state updates (OnOffPayload)
                match OnOffPayload::from_json_bytes(payload) {
                    Ok(state_payload) => {
                        let _enabled = state_payload.value == OnOffValue::On;

                        // Update internal state
                        {
                            let mut data = self.mutable_data.lock().await;
                            data.state = state_payload.clone();
                        }

                        // Broadcast to all listeners
                        self.state_channel
                            .0
                            .send(Arc::new(state_payload))
                            .expect("channel error");
                    }
                    Err(e) => {
                        error!(
                            "[{}] Failed to parse state payload: {}",
                            self.instance_name, e
                        );
                    }
                }
            }
            Some(PowerSupplyTopicId::Voltage) => {
                // Handle voltage updates
                match NumberPayload::from_json_bytes(payload) {
                    Ok(voltage_payload) => {
                        //
                        debug!(
                            "[{}] Voltage updated to {}",
                            self.instance_name, voltage_payload.value
                        );

                        // Update internal state
                        {
                            let mut data = self.mutable_data.lock().await;
                            data.voltage = voltage_payload.clone();
                        }

                        // Broadcast to all listeners
                        self.voltage_channel
                            .0
                            .send(Arc::new(voltage_payload))
                            .expect("channel error");
                    }
                    Err(e) => {
                        error!(
                            "[{}] Failed to parse voltage payload: {}",
                            self.instance_name, e
                        );
                    }
                }
            }
            Some(PowerSupplyTopicId::Current) => {
                // Handle current updates
                match NumberPayload::from_json_bytes(payload) {
                    Ok(current_payload) => {
                        //
                        debug!(
                            "[{}] Current updated to {}",
                            self.instance_name, current_payload.value
                        );

                        // Update internal state
                        {
                            let mut data = self.mutable_data.lock().await;
                            data.current = current_payload.clone();
                        }

                        // Broadcast to all listeners
                        self.current_channel
                            .0
                            .send(Arc::new(current_payload))
                            .expect("channel error");
                    }
                    Err(e) => {
                        error!(
                            "[{}] Failed to parse current payload: {}",
                            self.instance_name, e
                        );
                    }
                }
            }
            Some(PowerSupplyTopicId::StateCmd)
            | Some(PowerSupplyTopicId::VoltageCmd)
            | Some(PowerSupplyTopicId::CurrentCmd) => {
                // These are command topics that the client sends to, not receives from
                warn!(
                    "[{}] Unexpected command topic received: {}",
                    self.instance_name, topic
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

    /// Gets the current output enable state of the power supply.
    pub async fn get_state(&self) -> OnOffValue {
        self.mutable_data.lock().await.state.value.clone()
    }

    // ------------------------------------------------------------------------------

    /// Gets the current voltage setting of the power supply.
    pub async fn get_voltage(&self) -> String {
        self.mutable_data.lock().await.voltage.value.clone()
    }

    // ------------------------------------------------------------------------------

    /// Gets the current current setting of the power supply.
    pub async fn get_current(&self) -> String {
        self.mutable_data.lock().await.current.value.clone()
    }

    // ------------------------------------------------------------------------------

    pub async fn toggle_state(&self) -> anyhow::Result<()> {
        let current_state = self.get_state().await;
        let new_state = match current_state {
            OnOffValue::On => OnOffValue::Off,
            OnOffValue::Off => OnOffValue::On,
        };
        self.change_state_wait_ack(new_state, Duration::from_secs(5))
            .await
    }

    // ------------------------------------------------------------------------------

    /// Changes the power supply output state.
    ///
    /// # Arguments
    /// * `state` - OnOffValue::On to enable output, OnOffValue::Off to disable output
    pub async fn change_state(&self, state: OnOffValue) -> anyhow::Result<PzaId> {
        trace!(
            "[{}] {} output",
            self.instance_name,
            match state {
                OnOffValue::On => "Enabling",
                OnOffValue::Off => "Disabling",
            }
        );

        let payload = OnOffPayload::from_value(state);

        self.mqtt_client
            .publish(&self.topics.state_cmd, payload.to_json_bytes()?)
            .await?;
        Ok(payload.pza_id)
    }

    // ------------------------------------------------------------------------------

    /// Changes the power supply output state and waits for confirmation.
    ///
    /// # Arguments
    /// * `state` - OnOffValue::On to enable output, OnOffValue::Off to disable output
    /// * `timeout_duration` - Maximum time to wait for confirmation
    ///
    /// Returns an error if the command fails or times out.
    pub async fn change_state_wait_ack(
        &self,
        state: OnOffValue,
        timeout_duration: Duration,
    ) -> anyhow::Result<()> {
        // Send the state change command
        let id = self.change_state(state.clone()).await?;

        // Wait for confirmation of state change
        let mut state_rx = self.subscribe_state_changes();
        let result = tokio::time::timeout(timeout_duration, async {
            loop {
                match state_rx.recv().await {
                    Ok(state_payload) => {
                        if state_payload.pza_id == id {
                            if state_payload.value == state {
                                return Ok(());
                            } else {
                                return Err(anyhow::anyhow!(
                                    "Change state command failed - expected: {:?}, received: {:?}",
                                    state,
                                    state_payload.value
                                ));
                            }
                        }
                    }
                    Err(e) => {
                        error!(
                            "[{}] Error receiving state change confirmation: {}",
                            self.instance_name, e
                        );
                    }
                }
            }
        })
        .await;

        // Return based on the result
        match result {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow::anyhow!(
                "Timeout waiting for state change confirmation"
            )),
        }
    }

    // ------------------------------------------------------------------------------

    /// Enables the power supply output by sending an ON command.
    pub async fn enable_output(&self) -> anyhow::Result<PzaId> {
        self.change_state(OnOffValue::On).await
    }

    // ------------------------------------------------------------------------------

    /// Enables the power supply output and waits for confirmation.
    ///
    /// Returns an error if the command fails or times out.
    pub async fn enable_output_wait_ack(&self, timeout_duration: Duration) -> anyhow::Result<()> {
        // Send the enable command
        let id = self.enable_output().await?;

        // Wait for confirmation of state change
        let mut state_rx = self.subscribe_state_changes();
        let result = tokio::time::timeout(timeout_duration, async {
            loop {
                match state_rx.recv().await {
                    Ok(state_payload) => {
                        if state_payload.pza_id == id {
                            if state_payload.value == OnOffValue::On {
                                return Ok(());
                            } else {
                                return Err(anyhow::anyhow!(
                                    "Enable output command failed - received state: {:?}",
                                    state_payload.value
                                ));
                            }
                        }
                    }
                    Err(e) => {
                        error!(
                            "[{}] Error receiving output enable state: {}",
                            self.instance_name, e
                        );
                    }
                }
            }
        })
        .await;

        // Return based on the result
        match result {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow::anyhow!(
                "Timeout waiting for output enable confirmation"
            )),
        }
    }

    // ------------------------------------------------------------------------------

    /// Disables the power supply output by sending an OFF command.
    pub async fn disable_output(&self) -> anyhow::Result<PzaId> {
        self.change_state(OnOffValue::Off).await
    }

    // ------------------------------------------------------------------------------

    /// Disables the power supply output and waits for confirmation.
    ///
    /// Returns an error if the command fails or times out.
    pub async fn disable_output_wait_ack(&self, timeout_duration: Duration) -> anyhow::Result<()> {
        // Send the disable command
        let id = self.disable_output().await?;

        // Wait for confirmation of state change
        let mut state_rx = self.subscribe_state_changes();
        let result = tokio::time::timeout(timeout_duration, async {
            loop {
                match state_rx.recv().await {
                    Ok(state_payload) => {
                        if state_payload.pza_id == id {
                            if state_payload.value == OnOffValue::Off {
                                return Ok(());
                            } else {
                                return Err(anyhow::anyhow!(
                                    "Disable output command failed - received state: {:?}",
                                    state_payload.value
                                ));
                            }
                        }
                    }
                    Err(e) => {
                        error!(
                            "[{}] Error receiving output disable state: {}",
                            self.instance_name, e
                        );
                    }
                }
            }
        })
        .await;

        // Return based on the result
        match result {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow::anyhow!(
                "Timeout waiting for output disable confirmation"
            )),
        }
    }

    // ------------------------------------------------------------------------------

    /// Sets the voltage of the power supply to the specified value.
    pub async fn set_voltage(&self, voltage: String) -> anyhow::Result<PzaId> {
        trace!("[{}] Setting voltage to {}", self.instance_name, voltage);
        let payload = NumberPayload::from_string(voltage);
        self.mqtt_client
            .publish(&self.topics.voltage_cmd, payload.to_json_bytes()?)
            .await?;
        Ok(payload.pza_id)
    }

    // ------------------------------------------------------------------------------

    /// Sets the voltage of the power supply and waits for confirmation.
    ///
    /// Returns an error if the command fails or times out.
    pub async fn set_voltage_wait_ack(
        &self,
        voltage: String,
        timeout_duration: Duration,
    ) -> anyhow::Result<()> {
        // Send the voltage command
        let id = self.set_voltage(voltage.clone()).await?;

        // Wait for confirmation of voltage change
        let mut voltage_rx = self.subscribe_voltage_changes();
        let result = tokio::time::timeout(timeout_duration, async {
            loop {
                match voltage_rx.recv().await {
                    Ok(voltage_payload) => {
                        if voltage_payload.pza_id == id {
                            if voltage_payload.value == voltage {
                                return Ok(());
                            } else {
                                return Err(anyhow::anyhow!(
                                    "Set voltage command failed - expected: {}, received: {}",
                                    voltage,
                                    voltage_payload.value
                                ));
                            }
                        }
                    }
                    Err(e) => {
                        error!(
                            "[{}] Error receiving voltage update: {}",
                            self.instance_name, e
                        );
                    }
                }
            }
        })
        .await;

        // Return based on the result
        match result {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow::anyhow!("Timeout waiting for voltage confirmation")),
        }
    }

    // ------------------------------------------------------------------------------

    /// Sets the current limit of the power supply to the specified value.
    pub async fn set_current(&self, current: String) -> anyhow::Result<PzaId> {
        trace!("[{}] Setting current to {}", self.instance_name, current);
        let payload = NumberPayload::from_string(current);
        self.mqtt_client
            .publish(&self.topics.current_cmd, payload.to_json_bytes()?)
            .await?;
        Ok(payload.pza_id)
    }

    // ------------------------------------------------------------------------------

    /// Sets the current limit of the power supply and waits for confirmation.
    ///
    /// Returns an error if the command fails or times out.
    pub async fn set_current_wait_ack(
        &self,
        current: String,
        timeout_duration: Duration,
    ) -> anyhow::Result<()> {
        // Send the current command
        let id = self.set_current(current.clone()).await?;

        // Wait for confirmation of current change
        let mut current_rx = self.subscribe_current_changes();
        let result = tokio::time::timeout(timeout_duration, async {
            loop {
                match current_rx.recv().await {
                    Ok(current_payload) => {
                        if current_payload.pza_id == id {
                            if current_payload.value == current {
                                return Ok(());
                            } else {
                                return Err(anyhow::anyhow!(
                                    "Set current command failed - expected: {}, received: {}",
                                    current,
                                    current_payload.value
                                ));
                            }
                        }
                    }
                    Err(e) => {
                        error!(
                            "[{}] Error receiving current update: {}",
                            self.instance_name, e
                        );
                    }
                }
            }
        })
        .await;

        // Return based on the result
        match result {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow::anyhow!("Timeout waiting for current confirmation")),
        }
    }

    // ------------------------------------------------------------------------------
    // Dynamic Callback Management
    // ------------------------------------------------------------------------------

    /// Subscribes to output enable state changes.
    ///
    /// Returns a receiver that will receive notifications when the power
    /// supply output state changes between ON and OFF.
    pub fn subscribe_state_changes(&self) -> broadcast::Receiver<Arc<OnOffPayload>> {
        self.state_channel.0.subscribe()
    }

    // ------------------------------------------------------------------------------

    /// Subscribes to output voltage state changes.
    ///
    /// Returns a receiver that will receive notifications when the power
    /// supply voltage setting is modified.
    pub fn subscribe_voltage_changes(&self) -> broadcast::Receiver<Arc<NumberPayload>> {
        self.voltage_channel.0.subscribe()
    }

    // ------------------------------------------------------------------------------

    /// Subscribes to output current state changes.
    ///
    /// Returns a receiver that will receive notifications when the power
    /// supply current limit is modified.
    pub fn subscribe_current_changes(&self) -> broadcast::Receiver<Arc<NumberPayload>> {
        self.current_channel.0.subscribe()
    }

    // ------------------------------------------------------------------------------
}
