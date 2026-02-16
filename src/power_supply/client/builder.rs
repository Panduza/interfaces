use panduza_helpers::PzaMqttClient;

use super::PowerSupplyClient;

#[derive(Default)]
/// Builder pattern for creating PowerSupplyClient instances
pub struct PowerSupplyClientBuilder {
    /// Name of the power supply unit
    pub name: Option<String>,

    /// MQTT broker configuration
    pub url: Option<String>,
}

impl PowerSupplyClientBuilder {
    // ------------------------------------------------------------------------

    /// Create a new builder from broker configuration
    pub fn with_url(mut self, url: String) -> Self {
        self.url = Some(url);
        self
    }

    // ------------------------------------------------------------------------

    /// Set the power supply name for the client
    pub fn with_power_supply_name<A: Into<String>>(mut self, name: A) -> Self {
        self.name = Some(name.into());
        self
    }

    // ------------------------------------------------------------------------

    /// Build the PowerSupplyClient instance
    pub fn build(self) -> anyhow::Result<PowerSupplyClient> {
        let name = self
            .name
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Power supply name not set"))?;

        let (client, event_loop) = PzaMqttClient::builder()
            .with_base_id("power-supply")
            .build();

        Ok(PowerSupplyClient::new_from_builder(
            name.clone(),
            client,
            event_loop,
        ))
    }
}
