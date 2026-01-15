//! URL Encoding/Decoding Utilities
//! Implements RFC 3986 URL percent-encoding

/// Encodes a string for safe inclusion in URLs
pub unsafe fn encode(input: &str) -> String {
    let mut result = String::with_capacity(input.len() * 3 / 2);

    for ch in input.chars() {
        match ch {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '.' | '_' | '~' => {
                result.push(ch);
            }
            _ => {
                let mut buf = [0u8; 4];
                let bytes = ch.encode_utf8(&mut buf).as_bytes();
                for &byte in bytes {
                    result.push('%');
                    result.push(hex_digit(byte >> 4));
                    unsafe {
                        result.push(hex_digit(byte & 0x0F));
                    }
                }
            }
        }
    }

    result
}

/// Decodes a percent-encoded URL string
pub unsafe fn decode(input: &str) -> Result<String, String> {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '%' => {
                if let (Some(h1), Some(h2)) = (chars.next(), chars.next()) {
                    if let (Some(b1), Some(b2)) = (hex_value(h1), hex_value(h2)) {
                        let byte = (b1 << 4) | b2;

                        if (byte & 0x80) == 0 {
                            // Single-byte character (0x00-0x7F)
                            result.push(byte as char);
                        } else if (byte & 0xE0) == 0xC0 {
                            // Two-byte character (0xC0-0xDF)
                            if let Some(next_byte) = chars.next() {
                                if let Some(b2) = hex_value(next_byte) {
                                    if (b2 & 0xC0) == 0x80 {
                                        let codepoint = ((byte & 0x1F) << 6) | (b2 & 0x3F);
                                        if let Some(ch) = std::char::from_u32(codepoint as u32) {
                                            result.push(ch);
                                        } else {
                                            return Err("Invalid Unicode codepoint".to_string());
                                        }
                                    } else {
                                        return Err("Invalid UTF-8 continuation byte".to_string());
                                    }
                                } else {
                                    return Err("Invalid hex digit in UTF-8 sequence".to_string());
                                }
                            } else {
                                return Err("Incomplete UTF-8 sequence".to_string());
                            }
                        } else if (byte & 0xF0) == 0xE0 {
                            // Three-byte character (0xE0-0xEF)
                            let mut bytes = vec![byte];
                            for _ in 0..2 {
                                if let Some(next_byte) = chars.next() {
                                    if let Some(b) = hex_value(next_byte) {
                                        if (b & 0xC0) == 0x80 {
                                            bytes.push(b);
                                        } else {
                                            return Err(
                                                "Invalid UTF-8 continuation byte".to_string()
                                            );
                                        }
                                    } else {
                                        return Err(
                                            "Invalid hex digit in UTF-8 sequence".to_string()
                                        );
                                    }
                                } else {
                                    return Err("Incomplete UTF-8 sequence".to_string());
                                }
                            }
                            let codepoint = ((bytes[0] as u32 & 0x0F) << 12)
                                | ((bytes[1] as u32 & 0x3F) << 6)
                                | (bytes[2] as u32 & 0x3F);
                            if let Some(ch) = std::char::from_u32(codepoint as u32) {
                                result.push(ch);
                            } else {
                                return Err("Invalid Unicode codepoint".to_string());
                            }
                        } else if (byte & 0xF8) == 0xF0 {
                            // Four-byte character (0xF0-0xF7)
                            let mut bytes = vec![byte];
                            for _ in 0..3 {
                                if let Some(next_byte) = chars.next() {
                                    if let Some(b) = hex_value(next_byte) {
                                        if (b & 0xC0) == 0x80 {
                                            bytes.push(b);
                                        } else {
                                            return Err(
                                                "Invalid UTF-8 continuation byte".to_string()
                                            );
                                        }
                                    } else {
                                        return Err(
                                            "Invalid hex digit in UTF-8 sequence".to_string()
                                        );
                                    }
                                } else {
                                    return Err("Incomplete UTF-8 sequence".to_string());
                                }
                            }
                            let codepoint = ((bytes[0] as u32 & 0x07) << 18)
                                | ((bytes[1] as u32 & 0x3F) << 12)
                                | ((bytes[2] as u32 & 0x3F) << 6)
                                | (bytes[3] as u32 & 0x3F);
                            if let Some(ch) = std::char::from_u32(codepoint as u32) {
                                result.push(ch);
                            } else {
                                return Err("Invalid Unicode codepoint".to_string());
                            }
                        } else {
                            return Err("Invalid UTF-8 leading byte".to_string());
                        }
                    } else {
                        return Err("Invalid percent encoding".to_string());
                    }
                } else {
                    return Err("Incomplete percent encoding".to_string());
                }
            }
            '+' => {
                result.push(' ');
            }
            ch => {
                result.push(ch);
            }
        }
    }

    Ok(result)
}

unsafe fn hex_digit(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'A' + nibble - 10) as char,
        _ => unreachable!(),
    }
}

unsafe fn hex_value(ch: char) -> Option<u8> {
    match ch {
        '0'..='9' => Some(ch as u8 - b'0'),
        'A'..='F' => Some(ch as u8 - b'A' + 10),
        'a'..='f' => Some(ch as u8 - b'a' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ascii_encoding_decoding() {
        let input = "Hello World!";
        let encoded = unsafe { encode(input) };
        let decoded = unsafe { decode(&encoded).unwrap() };
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_utf8_two_byte_encoding_decoding() {
        // Test with accented characters (2-byte UTF-8)
        let input = "Café résumé naïve";
        let encoded = unsafe { encode(input) };
        let decoded = unsafe { decode(&encoded).unwrap() };
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_utf8_three_byte_encoding_decoding() {
        // Test with Chinese characters (3-byte UTF-8)
        let input = "你好世界";
        let encoded = unsafe { encode(input) };
        let decoded = unsafe { decode(&encoded).unwrap() };
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_utf8_four_byte_encoding_decoding() {
        // Test with emoji (4-byte UTF-8)
        let input = "Hello 👋 World 🌍";
        let encoded = unsafe { encode(input) };
        let decoded = unsafe { decode(&encoded).unwrap() };
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_mixed_content() {
        let input = "Test: café ☕ 中文 🚀";
        let encoded = unsafe { encode(input) };
        let decoded = unsafe { decode(&encoded).unwrap() };
        assert_eq!(decoded, input);
    }

    #[test]
    fn test_special_chars() {
        let input = "a+b=c&d?e=f";
        let encoded = unsafe { encode(input) };
        let decoded = unsafe { decode(&encoded).unwrap() };
        assert_eq!(decoded, "a b=c&d?e=f"); // + becomes space
    }

    #[test]
    fn test_invalid_encoding() {
        assert!(unsafe { decode("%GG").is_err() });
        assert!(unsafe { decode("%C0").is_err() }); // Incomplete sequence
        assert!(unsafe { decode("%F5").is_err() }); // Invalid leading byte
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(unsafe { decode("").unwrap() }, "");
        assert_eq!(unsafe { encode("") }, "");
    }
}
