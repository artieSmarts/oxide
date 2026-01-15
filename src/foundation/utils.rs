//! Utility functions for the Oxide system
//!
//! This module provides common utility functions and helpers that are used
//! throughout the Oxide system.

/// Convert a string to title case
pub fn to_title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Convert a string to snake_case
pub fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    
    while let Some(ch) = chars.next() {
        if ch.is_uppercase() {
            if !result.is_empty() {
                result.push('_');
            }
            result.push(ch.to_lowercase().next().unwrap());
        } else {
            result.push(ch);
        }
    }
    
    result.to_lowercase()
}

/// Check if a string is valid UTF-8
pub fn is_valid_utf8(s: &[u8]) -> bool {
    std::str::from_utf8(s).is_ok()
}

/// Convert bytes to hex string
pub fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Convert hex string to bytes
pub fn hex_to_bytes(hex: &str) -> Result<Vec<u8>, crate::foundation::error::OxideError> {
    if hex.len() % 2 != 0 {
        return Err(crate::foundation::error::OxideError::InvalidInput(
            "Hex string must have even length".to_string(),
        ));
    }
    
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        let byte = u8::from_str_radix(&hex[i..i+2], 16)
            .map_err(|_| crate::foundation::error::OxideError::InvalidInput(
                format!("Invalid hex byte: {}", &hex[i..i+2])
            ))?;
        bytes.push(byte);
    }
    
    Ok(bytes)
}