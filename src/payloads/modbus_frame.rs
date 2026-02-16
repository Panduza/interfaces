use anyhow::anyhow;
use bytes::Bytes;
use serde::Deserialize;
use serde::Serialize;
use serde_with::base64::Base64;
use serde_with::serde_as;

use crate::payloads::JsonPayload;
use crate::payloads::PzaPayload;
use crate::PzaId;

/// Modbus frame payload for communicating Modbus frames
#[serde_as]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModbusFramePayload {
    /// PZA identifier
    pub pza_id: PzaId,
    /// Function code
    pub function_code: u8,
    /// Data
    #[serde_as(as = "Base64")]
    pub data: Bytes,
}

// ================

impl ModbusFramePayload {
    // Function code constants
    const FC_READ_COILS: u8 = 0x01;
    const FC_READ_DISCRETE_INPUTS: u8 = 0x02;
    const FC_READ_HOLDING_REGISTERS: u8 = 0x03;
    const FC_READ_INPUT_REGISTERS: u8 = 0x04;
    const FC_WRITE_SINGLE_COIL: u8 = 0x05;
    const FC_WRITE_SINGLE_REGISTER: u8 = 0x06;
    const FC_WRITE_MULTIPLE_COILS: u8 = 0x0F;
    const FC_WRITE_MULTIPLE_REGISTERS: u8 = 0x10;

    // ------------------------------------------------------------------------------

    /// Validates function code matches expected value.
    fn validate_function_code(&self, expected: u8) -> anyhow::Result<()> {
        if self.function_code != expected {
            return Err(anyhow!(
                "Invalid function code: expected 0x{:02X}, got 0x{:02X}",
                expected,
                self.function_code
            ));
        }
        Ok(())
    }

    /// Validates minimum data length.
    fn validate_min_data_length(&self, min_len: usize) -> anyhow::Result<()> {
        if self.data.len() < min_len {
            return Err(anyhow!(
                "Data too short: expected at least {}, got {}",
                min_len,
                self.data.len()
            ));
        }
        Ok(())
    }

    /// Validates exact data length.
    fn validate_exact_data_length(&self, expected_len: usize) -> anyhow::Result<()> {
        if self.data.len() != expected_len {
            return Err(anyhow!(
                "Invalid data length: expected {}, got {}",
                expected_len,
                self.data.len()
            ));
        }
        Ok(())
    }

    /// Validates data length for read responses with byte count.
    fn validate_read_response_length(&self) -> anyhow::Result<usize> {
        // Validate: ensure minimum length for byte count
        self.validate_min_data_length(1)?;

        // Parse: extract byte count and validate total length
        let byte_count = self.data[0] as usize;
        if self.data.len() != byte_count + 1 {
            return Err(anyhow!(
                "Data length mismatch: expected {}, got {}",
                byte_count + 1,
                self.data.len()
            ));
        }
        Ok(byte_count)
    }

    /// Packs boolean values into bytes using little-endian bit ordering.
    fn pack_bits_to_bytes(values: &[bool]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for chunk in values.chunks(8) {
            let mut byte_val = 0u8;
            for (i, &bit) in chunk.iter().enumerate() {
                if bit {
                    byte_val |= 1 << i;
                }
            }
            bytes.push(byte_val);
        }
        bytes
    }

    /// Unpacks bytes into boolean values using little-endian bit ordering.
    fn unpack_bytes_to_bits(bytes: &[u8]) -> Vec<bool> {
        let mut bits = Vec::new();
        for &byte_val in bytes {
            for i in 0..8 {
                bits.push((byte_val & (1 << i)) != 0);
            }
        }
        bits
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload from function code and data
    pub fn from_data(fc: u8, data: Bytes) -> Self {
        Self {
            pza_id: super::generate_pza_id(),
            function_code: fc,
            data,
        }
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for reading holding registers
    pub fn new_read_holding_registers(address: u16, quantity: u16) -> Self {
        // Prepare: build request data with address and quantity
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&address.to_be_bytes());
        data.extend_from_slice(&quantity.to_be_bytes());

        Self::from_data(Self::FC_READ_HOLDING_REGISTERS, Bytes::from(data))
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for reading input registers
    pub fn new_read_input_registers(address: u16, quantity: u16) -> Self {
        // Prepare: build request data with address and quantity
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&address.to_be_bytes());
        data.extend_from_slice(&quantity.to_be_bytes());

        Self::from_data(Self::FC_READ_INPUT_REGISTERS, Bytes::from(data))
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for reading coils
    pub fn new_read_coils(address: u16, quantity: u16) -> Self {
        // Prepare: build request data with address and quantity
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&address.to_be_bytes());
        data.extend_from_slice(&quantity.to_be_bytes());

        Self::from_data(Self::FC_READ_COILS, Bytes::from(data))
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for reading discrete inputs
    pub fn new_read_discrete_inputs(address: u16, quantity: u16) -> Self {
        // Prepare: build request data with address and quantity
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&address.to_be_bytes());
        data.extend_from_slice(&quantity.to_be_bytes());

        Self::from_data(Self::FC_READ_DISCRETE_INPUTS, Bytes::from(data))
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for writing a single coil
    pub fn new_write_single_coil(address: u16, value: bool) -> Self {
        // Prepare: build request data with address and coil value
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&address.to_be_bytes());
        data.extend_from_slice(&(if value { 0xFF00u16 } else { 0x0000u16 }).to_be_bytes());

        Self::from_data(Self::FC_WRITE_SINGLE_COIL, Bytes::from(data))
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for writing a single register
    pub fn new_write_single_register(address: u16, value: u16) -> Self {
        // Prepare: build request data with address and register value
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&address.to_be_bytes());
        data.extend_from_slice(&value.to_be_bytes());

        Self::from_data(Self::FC_WRITE_SINGLE_REGISTER, Bytes::from(data))
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for writing multiple coils
    pub fn new_write_multiple_coils(starting_address: u16, values: Vec<bool>) -> Self {
        // Calculate: determine quantities and sizes
        let quantity = values.len() as u16;
        let byte_count = ((values.len() + 7) / 8) as u8;
        let mut data = Vec::with_capacity(5 + byte_count as usize);

        // Build: construct request header
        data.extend_from_slice(&starting_address.to_be_bytes());
        data.extend_from_slice(&quantity.to_be_bytes());
        data.push(byte_count);

        // Encode: pack coil values into bytes
        let coil_bytes = Self::pack_bits_to_bytes(&values);
        data.extend_from_slice(&coil_bytes);

        Self::from_data(Self::FC_WRITE_MULTIPLE_COILS, Bytes::from(data))
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for writing multiple registers
    pub fn new_write_multiple_registers(starting_address: u16, values: Vec<u16>) -> Self {
        // Calculate: determine quantities and sizes
        let quantity = values.len() as u16;
        let byte_count = (values.len() * 2) as u8;
        let mut data = Vec::with_capacity(5 + byte_count as usize);

        // Build: construct request header
        data.extend_from_slice(&starting_address.to_be_bytes());
        data.extend_from_slice(&quantity.to_be_bytes());
        data.push(byte_count);

        // Encode: add register values
        for &value in &values {
            data.extend_from_slice(&value.to_be_bytes());
        }

        Self::from_data(Self::FC_WRITE_MULTIPLE_REGISTERS, Bytes::from(data))
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for read holding registers response
    pub fn new_read_holding_registers_response(registers: &[u16], pza_id: PzaId) -> Self {
        // Calculate: determine byte count for response
        let byte_count = (registers.len() * 2) as u8;
        let mut data = Vec::with_capacity(1 + registers.len() * 2);
        data.push(byte_count);

        // Encode: add register values
        for &reg in registers {
            data.extend_from_slice(&reg.to_be_bytes());
        }

        Self {
            pza_id,
            function_code: Self::FC_READ_HOLDING_REGISTERS,
            data: Bytes::from(data),
        }
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for read input registers response
    pub fn new_read_input_registers_response(registers: &[u16], pza_id: PzaId) -> Self {
        // Calculate: determine byte count for response
        let byte_count = (registers.len() * 2) as u8;
        let mut data = Vec::with_capacity(1 + registers.len() * 2);
        data.push(byte_count);

        // Encode: add register values
        for &reg in registers {
            data.extend_from_slice(&reg.to_be_bytes());
        }

        Self {
            pza_id,
            function_code: Self::FC_READ_INPUT_REGISTERS,
            data: Bytes::from(data),
        }
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for read coils response
    pub fn new_read_coils_response(coils: &[bool], pza_id: PzaId) -> Self {
        // Calculate: determine byte count for response
        let byte_count = ((coils.len() + 7) / 8) as u8;
        let mut data = Vec::with_capacity(1 + byte_count as usize);
        data.push(byte_count);

        // Encode: pack coils into bytes
        let coil_bytes = Self::pack_bits_to_bytes(coils);
        data.extend_from_slice(&coil_bytes);

        Self {
            pza_id,
            function_code: Self::FC_READ_COILS,
            data: Bytes::from(data),
        }
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for read discrete inputs response
    pub fn new_read_discrete_inputs_response(inputs: &[bool], pza_id: PzaId) -> Self {
        // Calculate: determine byte count for response
        let byte_count = ((inputs.len() + 7) / 8) as u8;
        let mut data = Vec::with_capacity(1 + byte_count as usize);
        data.push(byte_count);

        // Encode: pack inputs into bytes
        let input_bytes = Self::pack_bits_to_bytes(inputs);
        data.extend_from_slice(&input_bytes);

        Self {
            pza_id,
            function_code: Self::FC_READ_DISCRETE_INPUTS,
            data: Bytes::from(data),
        }
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for write single coil response
    pub fn new_write_single_coil_response(address: u16, value: bool, pza_id: PzaId) -> Self {
        // Prepare: build response data with address and coil value
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&address.to_be_bytes());
        data.extend_from_slice(&(if value { 0xFF00u16 } else { 0x0000u16 }).to_be_bytes());

        Self {
            pza_id,
            function_code: Self::FC_WRITE_SINGLE_COIL,
            data: Bytes::from(data),
        }
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for write single register response
    pub fn new_write_single_register_response(address: u16, value: u16, pza_id: PzaId) -> Self {
        // Prepare: build response data with address and register value
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&address.to_be_bytes());
        data.extend_from_slice(&value.to_be_bytes());

        Self {
            pza_id,
            function_code: Self::FC_WRITE_SINGLE_REGISTER,
            data: Bytes::from(data),
        }
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for write multiple coils response
    pub fn new_write_multiple_coils_response(
        starting_address: u16,
        quantity: u16,
        pza_id: PzaId,
    ) -> Self {
        // Prepare: build response data with address and quantity
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&starting_address.to_be_bytes());
        data.extend_from_slice(&quantity.to_be_bytes());

        Self {
            pza_id,
            function_code: Self::FC_WRITE_MULTIPLE_COILS,
            data: Bytes::from(data),
        }
    }

    // ------------------------------------------------------------------------------

    /// Create a new ModbusFramePayload for write multiple registers response
    pub fn new_write_multiple_registers_response(
        starting_address: u16,
        quantity: u16,
        pza_id: PzaId,
    ) -> Self {
        // Prepare: build response data with address and quantity
        let mut data = Vec::with_capacity(4);
        data.extend_from_slice(&starting_address.to_be_bytes());
        data.extend_from_slice(&quantity.to_be_bytes());

        Self {
            pza_id,
            function_code: Self::FC_WRITE_MULTIPLE_REGISTERS,
            data: Bytes::from(data),
        }
    }

    // ------------------------------------------------------------------------------

    /// Parse the response as a read holding registers response.
    pub fn as_read_holding_registers_response(&self) -> anyhow::Result<Vec<u16>> {
        // Validate: check function code and data format
        self.validate_function_code(Self::FC_READ_HOLDING_REGISTERS)?;
        let byte_count = self.validate_read_response_length()?;

        // Parse: extract register values from response data
        let mut registers = Vec::with_capacity(byte_count / 2);
        for chunk in self.data[1..].chunks(2) {
            if chunk.len() != 2 {
                return Err(anyhow!("Incomplete register data"));
            }
            let reg = u16::from_be_bytes([chunk[0], chunk[1]]);
            registers.push(reg);
        }
        Ok(registers)
    }

    // ------------------------------------------------------------------------------

    /// Parse the response as a read input registers response.
    pub fn as_read_input_registers_response(&self) -> anyhow::Result<Vec<u16>> {
        // Validate: check function code and data format
        self.validate_function_code(Self::FC_READ_INPUT_REGISTERS)?;
        let byte_count = self.validate_read_response_length()?;

        // Parse: extract register values from response data
        let mut registers = Vec::with_capacity(byte_count / 2);
        for chunk in self.data[1..].chunks(2) {
            if chunk.len() != 2 {
                return Err(anyhow!("Incomplete register data"));
            }
            let reg = u16::from_be_bytes([chunk[0], chunk[1]]);
            registers.push(reg);
        }
        Ok(registers)
    }

    // ------------------------------------------------------------------------------

    /// Parse the response as a read coils response.
    pub fn as_read_coils_response(&self) -> anyhow::Result<Vec<bool>> {
        // Validate: check function code and data format
        self.validate_function_code(Self::FC_READ_COILS)?;
        let _byte_count = self.validate_read_response_length()?;

        // Parse: unpack coil values from bytes
        let coils = Self::unpack_bytes_to_bits(&self.data[1..]);
        Ok(coils)
    }

    // ------------------------------------------------------------------------------

    /// Parse the response as a read discrete inputs response.
    pub fn as_read_discrete_inputs_response(&self) -> anyhow::Result<Vec<bool>> {
        // Validate: check function code and data format
        self.validate_function_code(Self::FC_READ_DISCRETE_INPUTS)?;
        let _byte_count = self.validate_read_response_length()?;

        // Parse: unpack input values from bytes
        let inputs = Self::unpack_bytes_to_bits(&self.data[1..]);
        Ok(inputs)
    }

    // ------------------------------------------------------------------------------

    /// Parse the response as a write single coil response.
    pub fn as_write_single_coil_response(&self) -> anyhow::Result<()> {
        // Validate: check function code and exact data length
        self.validate_function_code(Self::FC_WRITE_SINGLE_COIL)?;
        self.validate_exact_data_length(4)?;
        Ok(())
    }

    // ------------------------------------------------------------------------------

    /// Parse the response as a write single register response.
    pub fn as_write_single_register_response(&self) -> anyhow::Result<()> {
        // Validate: check function code and exact data length
        self.validate_function_code(Self::FC_WRITE_SINGLE_REGISTER)?;
        self.validate_exact_data_length(4)?;
        Ok(())
    }

    // ------------------------------------------------------------------------------

    /// Parse the response as a write multiple coils response.
    pub fn as_write_multiple_coils_response(&self) -> anyhow::Result<()> {
        // Validate: check function code and exact data length
        self.validate_function_code(Self::FC_WRITE_MULTIPLE_COILS)?;
        self.validate_exact_data_length(4)?;
        Ok(())
    }

    // ------------------------------------------------------------------------------

    /// Parse the response as a write multiple registers response.
    pub fn as_write_multiple_registers_response(&self) -> anyhow::Result<()> {
        // Validate: check function code and exact data length
        self.validate_function_code(Self::FC_WRITE_MULTIPLE_REGISTERS)?;
        self.validate_exact_data_length(4)?;
        Ok(())
    }

    // ------------------------------------------------------------------------------
}

// ================

impl PzaPayload for ModbusFramePayload {
    fn pza_id(&self) -> &PzaId {
        &self.pza_id
    }
}

// ================

impl JsonPayload for ModbusFramePayload {}
