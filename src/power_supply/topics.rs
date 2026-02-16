// ===== OVER
// Module to define MQTT topics for Power Supply interface

/// Topic layer used for MQTT communication with the power supply.
const INTERFACE_NAME: &str = "power-supply";

// ================

/// Topic identifier types for power supply MQTT communication.
///
/// ===== OVER
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerSupplyTopicId {
    /// Status update topic.
    Hello,
    /// Error message topic.
    Error,
    /// State change command topic.
    StateCmd,
    /// State update topic.
    State,
    /// Voltage change command topic.
    VoltageCmd,
    /// Voltage update topic.
    Voltage,
    /// Current change command topic.
    CurrentCmd,
    /// Current update topic.
    Current,
}

// ================

/// Topics used for MQTT communication with the power supply.
///
/// ===== OVER
#[derive(Debug, Clone)]
pub struct PowerSupplyTopics {
    /// Topic for status updates.
    pub hello: String,
    /// Topic for error messages (pza_id matches the command that caused the error).
    pub error: String,
    /// Topic to send state change commands.
    pub state_cmd: String,
    /// Topic to receive state updates and acknowledgments from server.
    pub state: String,
    /// Topic to send voltage change commands.
    pub voltage_cmd: String,
    /// Topic to receive voltage updates.
    pub voltage: String,
    /// Topic to send current change commands.
    pub current_cmd: String,
    /// Topic to receive current updates.
    pub current: String,
}

// ================

impl PowerSupplyTopics {
    // ------------------------------------------------------------------------------

    /// Create a new Topics instance with the given prefix.
    ///
    /// ===== OVER
    pub fn new<A: AsRef<str>>(name: A) -> Self {
        let prefix = format!("{}/{}", INTERFACE_NAME, name.as_ref());
        Self {
            hello: format!("{}/hello", prefix),
            error: format!("{}/error", prefix),
            state_cmd: format!("{}/state/cmd", prefix),
            state: format!("{}/state", prefix),
            voltage_cmd: format!("{}/voltage/cmd", prefix),
            voltage: format!("{}/voltage", prefix),
            current_cmd: format!("{}/current/cmd", prefix),
            current: format!("{}/current", prefix),
        }
    }

    // ------------------------------------------------------------------------------

    /// Get a vector of all client subscription topics.
    ///
    /// ===== OVER
    pub fn vec_sub_client(&self) -> Vec<String> {
        vec![
            self.hello.clone(),
            self.error.clone(),
            self.state.clone(),
            self.voltage.clone(),
            self.current.clone(),
        ]
    }

    // ------------------------------------------------------------------------------

    /// Get a vector of all server subscription topics.
    ///
    /// ===== OVER
    pub fn vec_sub_server(&self) -> Vec<String> {
        vec![
            self.state_cmd.clone(),
            self.voltage_cmd.clone(),
            self.current_cmd.clone(),
        ]
    }

    // ------------------------------------------------------------------------------

    /// Convert a topic string to its corresponding topic ID.
    ///
    /// ===== OVER
    pub fn topic_to_id(&self, topic: &str) -> Option<PowerSupplyTopicId> {
        match topic {
            t if t == self.hello => Some(PowerSupplyTopicId::Hello),
            t if t == self.error => Some(PowerSupplyTopicId::Error),
            t if t == self.state_cmd => Some(PowerSupplyTopicId::StateCmd),
            t if t == self.state => Some(PowerSupplyTopicId::State),
            t if t == self.voltage_cmd => Some(PowerSupplyTopicId::VoltageCmd),
            t if t == self.voltage => Some(PowerSupplyTopicId::Voltage),
            t if t == self.current_cmd => Some(PowerSupplyTopicId::CurrentCmd),
            t if t == self.current => Some(PowerSupplyTopicId::Current),
            _ => None,
        }
    }

    // ------------------------------------------------------------------------------

    /// Get the topic string for a given topic ID.
    ///
    /// ===== OVER
    pub fn id_to_topic(&self, id: &PowerSupplyTopicId) -> &str {
        match id {
            PowerSupplyTopicId::Hello => &self.hello,
            PowerSupplyTopicId::Error => &self.error,
            PowerSupplyTopicId::StateCmd => &self.state_cmd,
            PowerSupplyTopicId::State => &self.state,
            PowerSupplyTopicId::VoltageCmd => &self.voltage_cmd,
            PowerSupplyTopicId::Voltage => &self.voltage,
            PowerSupplyTopicId::CurrentCmd => &self.current_cmd,
            PowerSupplyTopicId::Current => &self.current,
        }
    }

    // ------------------------------------------------------------------------------
}
