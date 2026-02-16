// Module to define MQTT topics for Power Supply interface

/// Topic layer used for MQTT communication with the power supply.
const INTERFACE_NAME: &str = "dhcp-server";

// ================

/// Topic identifier types for power supply MQTT communication.
///
/// ===== OVER
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DhcpServerTopicId {
    /// Status update topic.
    Hello,
    /// Error message topic.
    Error,

    InterfaceList,
    InterfaceListRequest,

    Enable,
    EnableSet,

    Config,
    ConfigSet,
}

// ================

/// Topics used for MQTT communication with the power supply.
///
/// ===== OVER
#[derive(Debug, Clone)]
pub struct DhcpServerTopics {
    /// Topic for status updates.
    pub hello: String,
    /// Topic for error messages (pza_id matches the command that caused the error).
    pub error: String,
    pub interface_list: String,
    pub interface_list_request: String,
    pub enable: String,
    pub enable_set: String,
    pub config: String,
    pub config_set: String,
}

// ================

impl DhcpServerTopics {
    // ------------------------------------------------------------------------------

    /// Create a new Topics instance with the given prefix.
    ///
    pub fn new<A: AsRef<str>>(name: A) -> Self {
        let prefix = format!("{}/{}", INTERFACE_NAME, name.as_ref());
        Self {
            hello: format!("{}/hello", prefix),
            error: format!("{}/error", prefix),
            interface_list: format!("{}/interface_list", prefix),
            interface_list_request: format!("{}/interface_list/request", prefix),
            enable: format!("{}/enable", prefix),
            enable_set: format!("{}/enable/set", prefix),
            config: format!("{}/config", prefix),
            config_set: format!("{}/config/set", prefix),
        }
    }

    // ------------------------------------------------------------------------------

    /// Get a vector of all client subscription topics.
    ///
    pub fn vec_sub_client(&self) -> Vec<String> {
        vec![
            self.hello.clone(),
            self.error.clone(),
            self.interface_list.clone(),
            self.interface_list_request.clone(),
            self.enable.clone(),
            self.enable_set.clone(),
            self.config.clone(),
            self.config_set.clone(),
        ]
    }

    // ------------------------------------------------------------------------------

    /// Get a vector of all server subscription topics.
    ///
    pub fn vec_sub_server(&self) -> Vec<String> {
        vec![self.enable_set.clone(), self.config_set.clone()]
    }

    // ------------------------------------------------------------------------------

    /// Convert a topic string to its corresponding topic ID.
    ///
    pub fn topic_to_id(&self, topic: &str) -> Option<DhcpServerTopicId> {
        match topic {
            t if t == self.hello => Some(DhcpServerTopicId::Hello),
            t if t == self.error => Some(DhcpServerTopicId::Error),
            t if t == self.interface_list => Some(DhcpServerTopicId::InterfaceList),
            t if t == self.interface_list_request => Some(DhcpServerTopicId::InterfaceListRequest),
            t if t == self.enable => Some(DhcpServerTopicId::Enable),
            t if t == self.enable_set => Some(DhcpServerTopicId::EnableSet),
            t if t == self.config => Some(DhcpServerTopicId::Config),
            t if t == self.config_set => Some(DhcpServerTopicId::ConfigSet),
            _ => None,
        }
    }

    // ------------------------------------------------------------------------------

    /// Get the topic string for a given topic ID.
    ///
    pub fn id_to_topic(&self, id: &DhcpServerTopicId) -> &str {
        match id {
            DhcpServerTopicId::Hello => &self.hello,
            DhcpServerTopicId::Error => &self.error,
            DhcpServerTopicId::InterfaceList => &self.interface_list,
            DhcpServerTopicId::InterfaceListRequest => &self.interface_list_request,
            DhcpServerTopicId::Enable => &self.enable,
            DhcpServerTopicId::EnableSet => &self.enable_set,
            DhcpServerTopicId::Config => &self.config,
            DhcpServerTopicId::ConfigSet => &self.config_set,
        }
    }

    // ------------------------------------------------------------------------------
}
