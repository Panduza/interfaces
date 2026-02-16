// ===== OVER
// Module to define MQTT topics for Modbus Client interface

/// Topic layer used for MQTT communication with the modbus client.
const INTERFACE_NAME: &str = "modbus-client";

// ================

/// Topic identifier types for modbus client MQTT communication.
///
/// ===== OVER
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModbusClientTopicId {
    /// Status update topic.
    Hello,
    /// Error message topic.
    Error,
    /// State change command topic.
    Request,
    /// State update and acknowledgment topic.
    Response,
    /// Configuration topic.
    Config,
    /// Configuration set topic.
    ConfigSet,
    /// Coil state topic.
    CoState,
    /// Coil state set topic.
    CoStateSet,
}

// ================

/// Topics used for MQTT communication with the modbus client.
///
/// ===== OVER
#[derive(Debug, Clone)]
pub struct ModbusClientTopics {
    /// Topic for status updates.
    pub hello: String,
    /// Topic for error messages (pza_id matches the command that caused the error).
    pub error: String,
    /// Topic to send state change commands.
    pub request: String,
    /// Topic to receive state updates and acknowledgments from server.
    pub response: String,
    /// Configuration topic.
    pub config: String,
    /// Configuration set topic.
    pub config_set: String,
    /// Coil state topic.
    pub co_state: String,
    /// Coil state set topic.
    pub co_state_set: String,
}

// ================

impl ModbusClientTopics {
    // ------------------------------------------------------------------------------

    /// Create a new Topics instance with the given prefix.
    ///
    /// ===== OVER
    pub fn new<A: AsRef<str>>(name: A) -> Self {
        let prefix = format!("{}/{}", INTERFACE_NAME, name.as_ref());
        Self {
            hello: format!("{}/hello", prefix),
            error: format!("{}/error", prefix),
            request: format!("{}/request", prefix),
            response: format!("{}/response", prefix),
            config: format!("{}/config", prefix),
            config_set: format!("{}/config_set", prefix),
            co_state: format!("{}/co_state", prefix),
            co_state_set: format!("{}/co_state_set", prefix),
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
            self.response.clone(),
            self.config.clone(),
            self.co_state.clone(),
        ]
    }

    // ------------------------------------------------------------------------------

    /// Get a vector of all server subscription topics.
    ///
    /// ===== OVER
    pub fn vec_sub_server(&self) -> Vec<String> {
        vec![
            self.request.clone(),
            self.config_set.clone(),
            self.co_state_set.clone(),
        ]
    }

    // ------------------------------------------------------------------------------

    /// Convert a topic string to its corresponding topic ID.
    ///
    /// ===== OVER
    pub fn topic_to_id(&self, topic: &str) -> Option<ModbusClientTopicId> {
        match topic {
            t if t == self.hello => Some(ModbusClientTopicId::Hello),
            t if t == self.error => Some(ModbusClientTopicId::Error),
            t if t == self.request => Some(ModbusClientTopicId::Request),
            t if t == self.response => Some(ModbusClientTopicId::Response),
            t if t == self.config => Some(ModbusClientTopicId::Config),
            t if t == self.config_set => Some(ModbusClientTopicId::ConfigSet),
            t if t == self.co_state => Some(ModbusClientTopicId::CoState),
            t if t == self.co_state_set => Some(ModbusClientTopicId::CoStateSet),
            _ => None,
        }
    }

    // ------------------------------------------------------------------------------

    /// Get the topic string for a given topic ID.
    ///
    /// ===== OVER
    pub fn id_to_topic(&self, id: &ModbusClientTopicId) -> &str {
        match id {
            ModbusClientTopicId::Hello => &self.hello,
            ModbusClientTopicId::Error => &self.error,
            ModbusClientTopicId::Request => &self.request,
            ModbusClientTopicId::Response => &self.response,
            ModbusClientTopicId::Config => &self.config,
            ModbusClientTopicId::ConfigSet => &self.config_set,
            ModbusClientTopicId::CoState => &self.co_state,
            ModbusClientTopicId::CoStateSet => &self.co_state_set,
        }
    }

    // ------------------------------------------------------------------------------
}
