//! Test file for URL encoding/decoding functionality

use crate::urlencoding::{decode, encode};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ascii_encoding_decoding() {
        let input = "Hello World!";
        let encoded = encode(input);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_utf8_two_byte_encoding_decoding() {
        // Test with accented characters (2-byte UTF-8)
        let input = "Café résumé naïve";
        let encoded = encode(input);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_utf8_three_byte_encoding_decoding() {
        // Test with Chinese characters (3-byte UTF-8)
        let input = "你好世界";
        let encoded = encode(input);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_utf8_four_byte_encoding_decoding() {
        // Test with emoji (4-byte UTF-8)
        let input = "Hello 👋 World 🌍";
        let encoded = encode(input);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_mixed_content() {
        let input = "Test: café ☕ 中文 🚀";
        let encoded = encode(input);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_special_chars() {
        let input = "a+b=c&d?e=f";
        let encoded = encode(input);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, "a b=c&d?e=f"); // + becomes space
    }

    #[test]
    fn test_invalid_encoding() {
        assert!(decode("%GG").is_err());
        assert!(decode("%C0").is_err()); // Incomplete sequence
        assert!(decode("%F5").is_err()); // Invalid leading byte
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(decode("").unwrap(), "");
        assert_eq!(encode(""), "");
    }
}
