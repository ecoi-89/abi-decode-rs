use std::fmt;

use crate::error::DecodeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiType {
    Uint256,
    Address,
    Bool,
    Bytes32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Uint256(String),
    Address(String),
    Bool(bool),
    Bytes32(String),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Uint256(value) => write!(f, "{value}"),
            Value::Address(value) => write!(f, "{value}"),
            Value::Bool(value) => write!(f, "{value}"),
            Value::Bytes32(value) => write!(f, "{value}"),
        }
    }
}

pub fn parse_types(spec: &str) -> Result<Vec<AbiType>, DecodeError> {
    if spec.trim().is_empty() {
        return Err(DecodeError::EmptyTypes);
    }

    spec.split(',')
        .map(|part| {
            let name = part.trim();
            match name {
                "uint256" => Ok(AbiType::Uint256),
                "address" => Ok(AbiType::Address),
                "bool" => Ok(AbiType::Bool),
                "bytes32" => Ok(AbiType::Bytes32),
                _ => Err(DecodeError::UnsupportedType(name.to_string())),
            }
        })
        .collect()
}

pub fn decode(spec: &str, data: &str) -> Result<Vec<Value>, DecodeError> {
    let types = parse_types(spec)?;
    let bytes = decode_hex(data)?;
    let expected = types.len() * 32;

    if bytes.len() != expected {
        return Err(DecodeError::InvalidLength {
            expected,
            actual: bytes.len(),
        });
    }

    let mut values = Vec::with_capacity(types.len());
    for (index, abi_type) in types.iter().enumerate() {
        let start = index * 32;
        let word = &bytes[start..start + 32];
        let value = match abi_type {
            AbiType::Uint256 => Value::Uint256(bytes_to_decimal(word)),
            AbiType::Address => {
                if word[..12].iter().any(|byte| *byte != 0) {
                    return Err(DecodeError::InvalidAddress { index });
                }
                Value::Address(format!("0x{}", encode_hex(&word[12..])))
            }
            AbiType::Bool => {
                let high_bytes_are_zero = word[..31].iter().all(|byte| *byte == 0);
                match (high_bytes_are_zero, word[31]) {
                    (true, 0) => Value::Bool(false),
                    (true, 1) => Value::Bool(true),
                    _ => return Err(DecodeError::InvalidBool { index }),
                }
            }
            AbiType::Bytes32 => Value::Bytes32(format!("0x{}", encode_hex(word))),
        };
        values.push(value);
    }

    Ok(values)
}

pub fn decode_hex(input: &str) -> Result<Vec<u8>, DecodeError> {
    let body = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input);
    let chars: Vec<char> = body.chars().collect();

    if chars.len() % 2 != 0 {
        return Err(DecodeError::InvalidHex(input.to_string()));
    }

    let mut bytes = Vec::with_capacity(chars.len() / 2);
    for pair in chars.chunks(2) {
        let high = hex_digit(pair[0], input)?;
        let low = hex_digit(pair[1], input)?;
        bytes.push((high << 4) | low);
    }
    Ok(bytes)
}

pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn hex_digit(character: char, input: &str) -> Result<u8, DecodeError> {
    match character {
        '0'..='9' => Ok(character as u8 - b'0'),
        'a'..='f' => Ok(character as u8 - b'a' + 10),
        'A'..='F' => Ok(character as u8 - b'A' + 10),
        _ => Err(DecodeError::InvalidHex(input.to_string())),
    }
}

fn bytes_to_decimal(bytes: &[u8]) -> String {
    let mut digits = vec![0u8];
    for &byte in bytes {
        let mut carry = u32::from(byte);
        for digit in &mut digits {
            let value = u32::from(*digit) * 256 + carry;
            *digit = (value % 10) as u8;
            carry = value / 10;
        }
        while carry > 0 {
            digits.push((carry % 10) as u8);
            carry /= 10;
        }
    }

    while digits.len() > 1 && digits.last() == Some(&0) {
        digits.pop();
    }

    digits
        .iter()
        .rev()
        .map(|digit| (b'0' + *digit) as char)
        .collect()
}
