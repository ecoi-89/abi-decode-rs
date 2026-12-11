use abidec::decode::{decode, parse_types};
use abidec::error::DecodeError;

const UINT_42: &str = "000000000000000000000000000000000000000000000000000000000000002a";
const ADDRESS_WORD: &str = "0000000000000000000000001234567890abcdef1234567890abcdef12345678";
const TRUE_WORD: &str = "0x0000000000000000000000000000000000000000000000000000000000000001";

#[test]
fn decodes_uint256_and_address() {
    let data = format!("0x{}{}", UINT_42, ADDRESS_WORD);
    let values = decode("uint256,address", &data).unwrap();
    assert_eq!(values.len(), 2);
    assert_eq!(values[0].to_string(), "42");
    assert_eq!(
        values[1].to_string(),
        "0x1234567890abcdef1234567890abcdef12345678"
    );
}

#[test]
fn decodes_max_uint256() {
    let data = "0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
    let values = decode("uint256", data).unwrap();
    assert_eq!(
        values[0].to_string(),
        "115792089237316195423570985008687907853269984665640564039457584007913129639935"
    );
}

#[test]
fn decodes_boolean_words() {
    let values = decode("bool", TRUE_WORD).unwrap();
    assert_eq!(values[0].to_string(), "true");
}

#[test]
fn rejects_non_boolean_word() {
    let data = "0x0000000000000000000000000000000000000000000000000000000000000002";
    let error = decode("bool", data).unwrap_err();
    assert_eq!(error, DecodeError::InvalidBool { index: 0 });
}

#[test]
fn rejects_wrong_payload_length() {
    let error = decode("uint256", "0x00").unwrap_err();
    assert_eq!(
        error,
        DecodeError::InvalidLength {
            expected: 32,
            actual: 1,
        }
    );
}

#[test]
fn parses_types_with_spaces() {
    let types = parse_types("uint256, address, bool, bytes32").unwrap();
    assert_eq!(types.len(), 4);
}

#[test]
fn rejects_unsupported_type() {
    let error = parse_types("uint8").unwrap_err();
    assert_eq!(error, DecodeError::UnsupportedType("uint8".to_string()));
}
