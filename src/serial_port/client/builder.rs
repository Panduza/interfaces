use super::SerialPortClient;
use panduza_helpers::PzaMqttClient;

#[derive(Default)]
/// Builder pattern for creating SerialPortClient instances
pub struct SerialPortClientBuilder {
    /// Name of the serial port unit
    pub instance_name: Option<String>,
    /// MQTT broker configuration
    pub url: Option<String>,
}

impl SerialPortClientBuilder {
    // ------------------------------------------------------------------------

    /// Create a new builder from broker configuration
    pub fn with_url(mut self, url: String) -> Self {
        self.url = Some(url);
        self
    }

    // ------------------------------------------------------------------------

    /// Set the serial port instance name for the client
    pub fn with_instance_name<A: Into<String>>(mut self, instance_name: A) -> Self {
        self.instance_name = Some(instance_name.into());
        self
    }

    // ------------------------------------------------------------------------

    /// Build the SerialPortClient instance
    pub fn build(self) -> anyhow::Result<SerialPortClient> {
        let instance_name = self
            .instance_name
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Serial port instance name not set"))?;

        let (client, event_loop) = PzaMqttClient::builder().with_base_id("serial-port").build();

        Ok(SerialPortClient::new_from_builder(
            instance_name.clone(),
            client,
            event_loop,
        ))
    }
}
