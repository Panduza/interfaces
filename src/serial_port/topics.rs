const INTERFACE_NAME: &str = "serial-port";

pub enum SerialPortTopicId {
    Hello,
    Error,
    Tx,
    Rx,
    /// Configuration topic.
    Config,
    /// Configuration set topic.
    ConfigSet,
    /// Connection state topic.
    ConnectionState,
    /// Connection state set topic.
    ConnectionStateSet,
}

/// Topics used for MQTT communication with the power supply
#[derive(Debug, Clone)]
pub struct SerialPortTopics {
    // ---
    /// Topic for status updates
    pub hello: String,
    /// Topic for error messages
    /// pza_id match the one from the command that caused the error
    pub error: String,
    // ---
    /// Topic to send data to equipment
    pub tx: String,
    /// Topic to receive data from equipment
    pub rx: String,
    // ---
    /// Configuration topic.
    pub config: String,
    /// Configuration set topic.
    pub config_set: String,
    /// Connection state topic.
    pub connection_state: String,
    /// Connection state set topic.
    pub connection_state_set: String,
}

impl SerialPortTopics {
    /// Create a new Topics instance with the given prefix
    pub fn new<A: AsRef<str>>(name: A) -> Self {
        let prefix = format!("{}/{}", INTERFACE_NAME, name.as_ref());
        Self {
            hello: format!("{}/hello", prefix),
            error: format!("{}/error", prefix),
            tx: format!("{}/tx", prefix),
            rx: format!("{}/rx", prefix),
            config: format!("{}/config", prefix),
            config_set: format!("{}/config_set", prefix),
            connection_state: format!("{}/connection_state", prefix),
            connection_state_set: format!("{}/connection_state_set", prefix),
        }
    }

    /// Get a vector of all client subscription topics
    pub fn vec_sub_client(&self) -> Vec<String> {
        vec![self.hello.clone(), self.error.clone(), self.rx.clone()]
    }

    /// Get a vector of all server subscription topics
    pub fn vec_sub_server(&self) -> Vec<String> {
        vec![self.tx.clone()]
    }

    pub fn topic_to_id(&self, topic: &str) -> Option<SerialPortTopicId> {
        if topic == self.hello {
            Some(SerialPortTopicId::Hello)
        } else if topic == self.error {
            Some(SerialPortTopicId::Error)
        } else if topic == self.rx {
            Some(SerialPortTopicId::Rx)
        } else if topic == self.tx {
            Some(SerialPortTopicId::Tx)
        } else {
            None
        }
    }

    pub fn id_to_topic(&self, id: &SerialPortTopicId) -> &str {
        match id {
            SerialPortTopicId::Hello => &self.hello,
            SerialPortTopicId::Error => &self.error,
            SerialPortTopicId::Rx => &self.rx,
            SerialPortTopicId::Tx => &self.tx,
            SerialPortTopicId::Config => &self.config,
            SerialPortTopicId::ConfigSet => &self.config_set,
            SerialPortTopicId::ConnectionState => &self.connection_state,
            SerialPortTopicId::ConnectionStateSet => &self.connection_state_set,
        }
    }
}
