use crate::{
    payloads::{JsonPayload, PzaPayload},
    PzaId,
};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

/// Power state of a power supply
#[derive(Debug, Clone, Serialize, PartialEq, JsonSchema)]
pub enum OnOffValue {
    /// Power supply is turned on
    #[serde(rename = "ON")]
    On,
    /// Power supply is turned off
    #[serde(rename = "OFF")]
    Off,
}

impl<'de> Deserialize<'de> for OnOffValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        use serde::de::{self, Unexpected, Visitor};

        struct OnOffVisitor;

        impl<'de> Visitor<'de> for OnOffVisitor {
            type Value = OnOffValue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str(
                    "a string like 'on', 'ON', 'true', 'off', 'OFF', 'false', or a boolean/integer",
                )
            }

            fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(if v { OnOffValue::On } else { OnOffValue::Off })
            }

            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(if v != 0 {
                    OnOffValue::On
                } else {
                    OnOffValue::Off
                })
            }

            fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(if v != 0 {
                    OnOffValue::On
                } else {
                    OnOffValue::Off
                })
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                match v.to_lowercase().as_str() {
                    "on" | "true" | "1" | "yes" | "enable" | "enabled" => Ok(OnOffValue::On),
                    "off" | "false" | "0" | "no" | "disable" | "disabled" => Ok(OnOffValue::Off),
                    _ => Err(de::Error::invalid_value(Unexpected::Str(v), &self)),
                }
            }
        }

        deserializer.deserialize_any(OnOffVisitor)
    }
}

/// Voltage value payload for power supply measurements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnOffPayload {
    /// PZA identifier
    /// On the command, the client generates this ID
    /// On the response, the server echoes this ID
    pub pza_id: String,
    ///
    pub value: OnOffValue,
}

impl PartialEq for OnOffPayload {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl OnOffPayload {
    /// Create a new OnOffPayload from a voltage value
    pub fn from_value(value: OnOffValue) -> Self {
        Self {
            pza_id: super::generate_pza_id(),
            value,
        }
    }

    /// Create a new OnOffPayload as a response to a command with the given pza_id
    pub fn from_value_as_response(value: OnOffValue, pza_id: PzaId) -> Self {
        Self { pza_id, value }
    }

    /// Create a new OnOffPayload with value ON
    ///
    /// ===== OVER
    pub fn on() -> Self {
        Self::from_value(OnOffValue::On)
    }

    /// Create a new OnOffPayload as a response with value ON
    ///
    /// ==== OVER
    pub fn on_as_response(pza_id: PzaId) -> Self {
        Self::from_value_as_response(OnOffValue::On, pza_id)
    }

    /// Create a new OnOffPayload with value OFF
    ///
    /// ==== OVER
    pub fn off() -> Self {
        Self::from_value(OnOffValue::Off)
    }

    /// Create a new OnOffPayload as a response with value OFF
    ///
    /// ==== OVER
    pub fn off_as_response(pza_id: PzaId) -> Self {
        Self::from_value_as_response(OnOffValue::Off, pza_id)
    }
}

impl PzaPayload for OnOffPayload {
    fn pza_id(&self) -> &String {
        &self.pza_id
    }
}

impl JsonPayload for OnOffPayload {}
