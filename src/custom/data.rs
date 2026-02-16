use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

// ================

/// Serial port endpoint configuration with port name and communication parameters.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct SerialEndpointConfig {
    /// Serial port device name (e.g., "/dev/ttyUSB0" or "COM3").
    pub port_name: String,
    /// Baud rate for serial communication.
    pub baud_rate: u32,
    /// Data bits (typically 5, 6, 7, or 8).
    pub data_bits: u8,
    /// Parity setting (e.g., "None", "Even", "Odd").
    pub parity: String,
    /// Stop bits (typically 1 or 2).
    pub stop_bits: u8,
}

// ================

/// USB-based serial endpoint configuration with vendor/product IDs and communication parameters.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct SerialOverUsbEndpointConfig {
    /// USB vendor ID in hexadecimal format.
    pub usb_vid: String,
    /// USB product ID in hexadecimal format.
    pub usb_pid: String,
    /// Optional USB serial number for device identification.
    pub usb_serial: Option<String>,
    /// Baud rate for serial communication.
    pub baud_rate: u32,
    /// Data bits (typically 5, 6, 7, or 8).
    pub data_bits: u8,
    /// Parity setting (e.g., "None", "Even", "Odd").
    pub parity: String,
    /// Stop bits (typically 1 or 2).
    pub stop_bits: u8,
}

// ================

/// TCP endpoint configuration for network-based communication.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
pub struct TcpEndpointConfig {
    /// TCP host address (IP or domain name).
    pub host: String,
    /// TCP port number.
    pub port: u16,
}

// ================

/// Converts a 16-bit USB ID to a hexadecimal string representation.
pub fn usb_id_to_string(id: u16) -> String {
    format!("0x{:04x}", id)
}

// ================

/// Parses a USB ID from a string in decimal or hexadecimal format.
///
/// Accepts formats like "0x1234", "0X5678", or "1234".
/// Returns `None` if the string cannot be parsed as a valid u16.
pub fn usb_id_from_string(id_str: impl Into<String>) -> Option<u16> {
    let id_str = id_str.into();
    if id_str.starts_with("0x") || id_str.starts_with("0X") {
        u16::from_str_radix(&id_str[2..], 16).ok()
    } else {
        id_str.parse::<u16>().ok()
    }
}
