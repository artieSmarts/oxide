//! Custom hex module providing minimal hex encoding/decoding functionality.
//!
//! This module implements efficient hex encoding and decoding operations
//! with minimal dependencies and zero-copy operations where possible.

use std::fmt;

/// Error type for hex operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HexError {
    /// Invalid hex character encountered.
    InvalidHexChar(char),
    /// Odd number of hex characters.
    OddLength,
    /// Invalid length for the operation.
    InvalidLength,
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexError::InvalidHexChar(c) => write!(f, "invalid hex character: {}", c),
            HexError::OddLength => write!(f, "odd number of hex characters"),
            HexError::InvalidLength => write!(f, "invalid length"),
        }
    }
}

impl std::error::Error for HexError {}

/// Result type for hex operations.
pub type HexResult<T> = Result<T, HexError>;

/// Configuration for hex encoding/decoding.
#[derive(Clone, Copy, Debug)]
pub struct HexConfig {
    /// Whether to use uppercase letters (A-F) or lowercase (a-f).
    pub uppercase: bool,
}

impl Default for HexConfig {
    fn default() -> Self {
        Self { uppercase: false }
    }
}

impl HexConfig {
    /// Create a new config with uppercase enabled.
    pub fn uppercase() -> Self {
        Self { uppercase: true }
    }

    /// Create a new config with lowercase enabled.
    pub fn lowercase() -> Self {
        Self { uppercase: false }
    }
}

/// Encode bytes to hex string.
/// # Examples
/// ```
/// use custom_hex::encode;
///
/// let data = [1, 2, 255, 0];
/// assert_eq!(encode(&data), "0102ff00");
/// ```
pub fn encode(data: &[u8]) -> String {
    encode_with_config(data, HexConfig::default())
}

/// Encode bytes to hex string with custom configuration.
/// # Examples
/// ```
/// use custom_hex::{encode_with_config, HexConfig};
///
/// let data = [1, 2, 255, 0];
/// let config = HexConfig::uppercase();
/// assert_eq!(encode_with_config(&data, config), "0102FF00");
/// ```
pub fn encode_with_config(data: &[u8], config: HexConfig) -> String {
    let mut result = String::with_capacity(data.len() * 2);

    for &byte in data {
        let hex_chars = if config.uppercase {
            HEX_CHARS_UPPER
        } else {
            HEX_CHARS_LOWER
        };

        result.push(hex_chars[(byte >> 4) as usize]);
        result.push(hex_chars[(byte & 0xF) as usize]);
    }

    result
}

/// Decode hex string to bytes.
/// # Examples
/// ```
/// use custom_hex::decode;
///
/// assert_eq!(decode("0102ff00").unwrap(), vec![1, 2, 255, 0]);
/// assert!(decode("0102ff0").is_err()); // Odd length
/// ```
pub fn decode(hex: &str) -> HexResult<Vec<u8>> {
    decode_with_config(hex, HexConfig::default())
}

/// Decode hex string to bytes with custom configuration.
/// # Examples
/// ```
/// use custom_hex::{decode_with_config, HexConfig};
///
/// let config = HexConfig::uppercase();
/// assert_eq!(decode_with_config("0102FF00", config).unwrap(), vec![1, 2, 255, 0]);
/// ```
pub fn decode_with_config(hex: &str, _config: HexConfig) -> HexResult<Vec<u8>> {
    let hex = hex.as_bytes();

    if hex.len() % 2 != 0 {
        return Err(HexError::OddLength);
    }

    let mut result = Vec::with_capacity(hex.len() / 2);

    for chunk in hex.chunks(2) {
        let high = decode_hex_char(chunk[0])?;
        let low = decode_hex_char(chunk[1])?;
        result.push((high << 4) | low);
    }

    Ok(result)
}

/// Decode a single hex character to its numeric value.
fn decode_hex_char(c: u8) -> HexResult<u8> {
    match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        b'A'..=b'F' => Ok(c - b'A' + 10),
        _ => Err(HexError::InvalidHexChar(c as char)),
    }
}

/// Encode bytes to hex in-place in a provided buffer.
/// # Examples
/// ```
/// use custom_hex::encode_to_buf;
///
/// let data = [1, 2, 255, 0];
/// let mut buf = vec![0; 8];
/// encode_to_buf(&data, &mut buf);
/// assert_eq!(&buf, b"0102ff00");
/// ```
pub fn encode_to_buf(data: &[u8], buf: &mut [u8]) -> HexResult<()> {
    encode_to_buf_with_config(data, buf, HexConfig::default())
}

/// Encode bytes to hex in-place in a provided buffer with configuration.
pub fn encode_to_buf_with_config(data: &[u8], buf: &mut [u8], config: HexConfig) -> HexResult<()> {
    let required_len = data.len() * 2;
    if buf.len() < required_len {
        return Err(HexError::InvalidLength);
    }

    let hex_chars = if config.uppercase {
        HEX_CHARS_UPPER
    } else {
        HEX_CHARS_LOWER
    };

    for (i, &byte) in data.iter().enumerate() {
        let buf_idx = i * 2;
        buf[buf_idx] = hex_chars[(byte >> 4) as usize] as u8;
        buf[buf_idx + 1] = hex_chars[(byte & 0xF) as usize] as u8;
    }

    Ok(())
}

/// Decode hex from a buffer to bytes in-place.
/// # Examples
/// ```
/// use custom_hex::decode_from_buf;
///
/// let hex = b"0102ff00";
/// let mut buf = vec![0; 4];
/// decode_from_buf(hex, &mut buf).unwrap();
/// assert_eq!(&buf, &[1, 2, 255, 0]);
/// ```
pub fn decode_from_buf(hex: &[u8], buf: &mut [u8]) -> HexResult<()> {
    if hex.len() % 2 != 0 {
        return Err(HexError::OddLength);
    }

    let required_len = hex.len() / 2;
    if buf.len() < required_len {
        return Err(HexError::InvalidLength);
    }

    for (i, chunk) in hex.chunks(2).enumerate() {
        let high = decode_hex_char(chunk[0])?;
        let low = decode_hex_char(chunk[1])?;
        buf[i] = (high << 4) | low;
    }

    Ok(())
}

// Pre-computed hex character arrays for performance
const HEX_CHARS_LOWER: &[char] = &[
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
];

const HEX_CHARS_UPPER: &[char] = &[
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F',
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode() {
        assert_eq!(encode(&[]), "");
        assert_eq!(encode(&[0]), "00");
        assert_eq!(encode(&[1, 2, 255, 0]), "0102ff00");
        assert_eq!(encode(&[15, 255]), "0fff");
    }

    #[test]
    fn test_encode_uppercase() {
        let config = HexConfig::uppercase();
        assert_eq!(encode_with_config(&[1, 2, 255, 0], config), "0102FF00");
    }

    #[test]
    fn test_decode() {
        assert_eq!(decode("").unwrap(), vec![]);
        assert_eq!(decode("00").unwrap(), vec![0]);
        assert_eq!(decode("0102ff00").unwrap(), vec![1, 2, 255, 0]);
        assert_eq!(decode("0FFF").unwrap(), vec![15, 255]);
    }

    #[test]
    fn test_decode_uppercase() {
        assert_eq!(decode("0102FF00").unwrap(), vec![1, 2, 255, 0]);
    }

    #[test]
    fn test_decode_errors() {
        assert_eq!(decode("0"), Err(HexError::OddLength));
        assert_eq!(decode("gg"), Err(HexError::InvalidHexChar('g')));
        assert_eq!(decode("GG"), Err(HexError::InvalidHexChar('G')));
    }

    #[test]
    fn test_encode_to_buf() {
        let data = [1, 2, 255, 0];
        let mut buf = vec![0; 8];
        encode_to_buf(&data, &mut buf).unwrap();
        assert_eq!(&buf, b"0102ff00");
    }

    #[test]
    fn test_decode_from_buf() {
        let hex = b"0102ff00";
        let mut buf = vec![0; 4];
        decode_from_buf(hex, &mut buf).unwrap();
        assert_eq!(&buf, &[1, 2, 255, 0]);
    }

    #[test]
    fn test_roundtrip() {
        let original = vec![0, 1, 127, 128, 255];
        let encoded = encode(&original);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(original, decoded);
    }
}
