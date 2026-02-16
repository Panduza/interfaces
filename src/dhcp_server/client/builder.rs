use super::DhcpServerClient;
use panduza_helpers::PzaMqttClient;

#[derive(Default)]
/// Builder pattern for creating DhcpServerClient instances
pub struct DhcpServerClientBuilder {
    /// Name of the instance
    pub name: Option<String>,

    /// MQTT broker configuration
    pub url: Option<String>,
}

impl DhcpServerClientBuilder {
    // ------------------------------------------------------------------------

    /// Create a new builder from broker configuration
    pub fn with_url(mut self, url: String) -> Self {
        self.url = Some(url);
        self
    }

    // ------------------------------------------------------------------------

    /// Set the instance name for the client
    pub fn with_instance_name<A: Into<String>>(mut self, name: A) -> Self {
        self.name = Some(name.into());
        self
    }

    // ------------------------------------------------------------------------

    /// Build the DhcpServerClient instance
    pub fn build(self) -> anyhow::Result<DhcpServerClient> {
        let name = self
            .name
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Instance name not set"))?;

        let (client, event_loop) = PzaMqttClient::builder().with_base_id("dhcp-server").build();

        Ok(DhcpServerClient::new_from_builder(
            name.clone(),
            client,
            event_loop,
        ))
    }
}
