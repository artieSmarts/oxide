//! Custom Base64 encoding and decoding for Oxide browser.
//!
//! This module provides zero-dependency Base64 encoding and decoding
//! with configurable alphabet and padding options.

use std::fmt;

/// Result type for Base64 operations.
pub type Result<T> = std::result::Result<T, Base64Error>;

/// Errors that can occur during Base64 encoding/decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Base64Error {
    /// Invalid character encountered during decoding.
    InvalidCharacter(u8),
    /// Invalid length for Base64 input.
    InvalidLength(usize),
    /// Output buffer too small.
    OutputTooSmall,
    /// Invalid padding.
    InvalidPadding,
}

impl fmt::Display for Base64Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Base64Error::InvalidCharacter(c) => write!(f, "invalid base64 character: {}", c),
            Base64Error::InvalidLength(len) => write!(f, "invalid base64 length: {}", len),
            Base64Error::OutputTooSmall => write!(f, "output buffer too small"),
            Base64Error::InvalidPadding => write!(f, "invalid base64 padding"),
        }
    }
}

impl std::error::Error for Base64Error {}

/// Standard Base64 alphabet (RFC 4648).
pub const STANDARD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// URL-safe Base64 alphabet (RFC 4648).
pub const URL_SAFE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Configuration for Base64 encoding/decoding.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// The alphabet to use for encoding.
    alphabet: &'static [u8; 64],
    /// Whether to apply padding.
    padding: bool,
    /// Line length for MIME output (0 for no line breaks).
    line_length: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self::standard()
    }
}

impl Config {
    /// Create a standard Base64 configuration.
    pub fn standard() -> Self {
        Self {
            alphabet: STANDARD,
            padding: true,
            line_length: 0,
        }
    }

    /// Create a URL-safe Base64 configuration.
    pub fn url_safe() -> Self {
        Self {
            alphabet: URL_SAFE,
            padding: true,
            line_length: 0,
        }
    }

    /// Create a MIME Base64 configuration with line breaks.
    pub fn mime() -> Self {
        Self {
            alphabet: STANDARD,
            padding: true,
            line_length: 76,
        }
    }

    /// Create a custom configuration.
    pub fn new(alphabet: &'static [u8; 64], padding: bool, line_length: usize) -> Self {
        Self {
            alphabet,
            padding,
            line_length,
        }
    }

    /// Enable or disable padding.
    pub fn with_padding(mut self, padding: bool) -> Self {
        self.padding = padding;
        self
    }

    /// Set the line length for MIME output.
    pub fn with_line_length(mut self, line_length: usize) -> Self {
        self.line_length = line_length;
        self
    }
}

/// Encode a slice of bytes to Base64.
///
/// # Arguments
///
/// * `data` - The bytes to encode.
///
/// # Returns
///
/// A Base64 encoded string.
pub fn encode(data: &[u8]) -> String {
    encode_config(data, Config::standard())
}

/// Encode bytes to Base64 with configuration.
///
/// # Arguments
///
/// * `data` - The bytes to encode.
/// * `config` - The encoding configuration.
///
/// # Returns
///
/// A Base64 encoded string.
pub fn encode_config(data: &[u8], config: Config) -> String {
    if data.is_empty() {
        return String::new();
    }

    let mut result = String::with_capacity((data.len() + 2) / 3 * 4);
    let mut line_pos = 0;

    for chunk in data.chunks(3) {
        let n = chunk.len();

        // First 6 bits: first character
        result.push(config.alphabet[(chunk[0] >> 2) as usize] as char);

        // Next 6 bits: second character
        let second = if n >= 2 {
            ((chunk[0] & 0x03) << 4) | (chunk[1] >> 4)
        } else {
            (chunk[0] & 0x03) << 4
        };
        result.push(config.alphabet[second as usize] as char);

        // Next 6 bits: third character (or padding)
        if n >= 2 {
            result.push(config.alphabet[((chunk[1] & 0x0F) << 2) as usize] as char);
        } else if config.padding {
            result.push('=');
        }

        // Last 6 bits: fourth character (or padding)
        if n == 3 {
            result.push(config.alphabet[(chunk[2] & 0x3F) as usize] as char);
        } else if config.padding {
            result.push('=');
        }

        // Add line break for MIME
        line_pos += 4;
        if config.line_length > 0 && line_pos >= config.line_length && n == 3 {
            result.push('\r');
            result.push('\n');
            line_pos = 0;
        }
    }

    result
}

/// Decode a Base64 string to bytes.
///
/// # Arguments
///
/// * `encoded` - The Base64 encoded string.
///
/// # Returns
///
/// A vector of decoded bytes.
pub fn decode(encoded: &str) -> Result<Vec<u8>> {
    decode_config(encoded, Config::standard())
}

/// Decode a Base64 string with configuration.
///
/// # Arguments
///
/// * `encoded` - The Base64 encoded string.
/// * `config` - The decoding configuration.
///
/// # Returns
///
/// A vector of decoded bytes.
pub fn decode_config(encoded: &str, config: Config) -> Result<Vec<u8>> {
    // Remove whitespace and line breaks
    let cleaned: String = encoded
        .bytes()
        .filter(|&b| !b.is_ascii_whitespace())
        .collect();

    if cleaned.is_empty() {
        return Ok(Vec::new());
    }

    let padding = if cleaned.as_bytes().last() == Some(&b'=') {
        if cleaned.as_bytes().get(cleaned.len() - 2) == Some(&b'=') {
            2
        } else {
            1
        }
    } else {
        0
    };

    let output_len = (cleaned.len() * 3) / 4 - padding;
    let mut result = Vec::with_capacity(output_len);

    // Build reverse lookup table
    let mut lookup = [0xFFu8; 256];
    for (i, &c) in config.alphabet.iter().enumerate() {
        lookup[c as usize] = i as u8;
    }

    let bytes = cleaned.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        // Decode 4 characters to 3 bytes
        let mut values = [0u8; 4];
        let mut valid = 0usize;

        for j in 0..4 {
            if i + j < bytes.len() {
                let b = bytes[i + j];
                if b == b'=' {
                    // Padding - stop processing
                    break;
                }
                let value = lookup[b as usize];
                if value == 0xFF {
                    return Err(Base64Error::InvalidCharacter(b));
                }
                values[j] = value;
                valid += 1;
            }
        }

        if valid == 0 {
            break;
        }

        // First byte: first 6 bits of first char + first 2 bits of second char
        result.push((values[0] << 2) | (values[1] >> 4));

        if valid >= 3 {
            // Second byte: last 4 bits of second char + first 4 bits of third char
            result.push(((values[1] & 0x0F) << 4) | (values[2] >> 2));
        }

        if valid == 4 {
            // Third byte: last 6 bits of third char + first 2 bits of fourth char
            result.push(((values[2] & 0x03) << 6) | values[3]);
        }

        i += 4;
    }

    if result.len() != output_len {
        return Err(Base64Error::InvalidLength(encoded.len()));
    }

    Ok(result)
}

/// Encode bytes to a Base64 string, then encode that string to URL-safe format.
///
/// This is useful for encoding binary data in URLs.
pub fn encode_url_safe(data: &[u8]) -> String {
    encode_config(data, Config::url_safe())
}

/// Decode a URL-safe Base64 string.
pub fn decode_url_safe(encoded: &str) -> Result<Vec<u8>> {
    decode_config(encoded, Config::url_safe())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_standard() {
        // Empty input
        assert_eq!(encode(b""), "");

        // "f" -> "Zg=="
        assert_eq!(encode(b"f"), "Zg==");

        // "fo" -> "Zm8="
        assert_eq!(encode(b"fo"), "Zm8=");

        // "foo" -> "Zm9v"
        assert_eq!(encode(b"foo"), "Zm9v");

        // "Hello, World!" -> "SGVsbG8sIFdvcmxkIQ=="
        assert_eq!(encode(b"Hello, World!"), "SGVsbG8sIFdvcmxkIQ==");
    }

    #[test]
    fn test_decode_standard() {
        assert_eq!(decode("").unwrap(), b"");
        assert_eq!(decode("Zg==").unwrap(), b"f");
        assert_eq!(decode("Zm8=").unwrap(), b"fo");
        assert_eq!(decode("Zm9v").unwrap(), b"foo");
        assert_eq!(decode("SGVsbG8sIFdvcmxkIQ==").unwrap(), b"Hello, World!");
    }

    #[test]
    fn test_roundtrip() {
        let test_data = [
            0x00, 0x01, 0x02, 0xFF, 0xFE, 0xFD, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0,
            0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0, 0x12, 0x34,
        ];
        let encoded = encode(&test_data);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, test_data);
    }

    #[test]
    fn test_url_safe() {
        let data = b"Hello+World/";
        let encoded = encode_url_safe(data);
        assert!(!encoded.contains('+'));
        assert!(!encoded.contains('/'));
        assert!(encoded.contains('-') || encoded.contains('_'));
    }

    #[test]
    fn test_invalid_character() {
        assert!(decode("Zm$==").is_err());
    }
}
