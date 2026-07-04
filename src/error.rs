use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    EmptyTypes,
    UnsupportedType(String),
    InvalidHex(String),
    InvalidLength { expected: usize, actual: usize },
    InvalidAddress { index: usize },
    InvalidBool { index: usize },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::EmptyTypes => write!(f, "type list is empty"),
            DecodeError::UnsupportedType(name) => write!(f, "unsupported type: {name}"),
            DecodeError::InvalidHex(input) => write!(f, "invalid hex data: {input}"),
            DecodeError::InvalidLength { expected, actual } => {
                write!(f, "expected {expected} bytes of return data, got {actual}")
            }
            DecodeError::InvalidAddress { index } => {
                write!(f, "address at index {index} has non-zero padding")
            }
            DecodeError::InvalidBool { index } => {
                write!(f, "bool at index {index} is not 0 or 1")
            }
        }
    }
}

impl std::error::Error for DecodeError {}
