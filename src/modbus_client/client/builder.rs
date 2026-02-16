use std::time::Duration;

use panduza_helpers::PzaMqttClient;

use crate::modbus_client::ModbusClientClient;

#[derive(Default)]
/// Builder pattern for creating ModbusClientClient instances
pub struct ModbusClientBuilder {
    /// Name of the modbus client unit
    pub instance_name: Option<String>,

    /// MQTT broker configuration
    pub mqtt_url: Option<String>,

    /// Timeout duration for requests
    pub timeout: Option<Duration>,
}

impl ModbusClientBuilder {
    // ------------------------------------------------------------------------

    /// Create a new builder from broker configuration
    pub fn with_url(mut self, url: String) -> Self {
        self.mqtt_url = Some(url);
        self
    }

    // ------------------------------------------------------------------------

    /// Set the modbus client name for the client
    pub fn with_instance_name<A: Into<String>>(mut self, name: A) -> Self {
        self.instance_name = Some(name.into());
        self
    }

    // ------------------------------------------------------------------------

    /// Set the timeout duration for requests
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    // ------------------------------------------------------------------------

    /// Build the ModbusClientClient instance
    pub fn build(self) -> anyhow::Result<ModbusClientClient> {
        let name = self
            .instance_name
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Modbus client name not set"))?;

        let (client, event_loop) = PzaMqttClient::builder()
            .with_base_id("modbus-client")
            .build();

        Ok(ModbusClientClient::new_from_builder(
            name.clone(),
            self.timeout.unwrap_or(Duration::from_secs(5)),
            client,
            event_loop,
        ))
    }
}
