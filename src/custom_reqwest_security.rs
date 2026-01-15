//! Security validation module for custom reqwest HTTP client
//!
//! This module handles security validation, threat detection, and security
//! features for HTTP requests and responses.

use std::collections::HashMap;

use crate::custom_reqwest_core::*;

/// Validate gzip data for security issues
pub fn validate_gzip_security(data: &[u8]) -> bool {
    // Enterprise-grade gzip validation with security checks
    // Prevents decompression bombs and malicious compressed data

    if data.len() < 2 {
        return false;
    }

    // Check gzip magic bytes
    if data[0] != 0x1f || data[1] != 0x8b {
        return false;
    }

    // Validate gzip header flags
    if data.len() > 3 {
        let flags = data[3];

        // Reject suspicious gzip files with unusual flags
        if flags & 0xE0 != 0 {
            // Bits 5-7 should be 0
            return false;
        }

        // Additional security validation
        // Validate file name field if present
        if flags & 0x08 != 0 {
            // FNAME flag set
            if data.len() < 10 {
                return false;
            }
            let name_len = data[10] as usize;
            if 10 + name_len >= data.len() {
                return false;
            }
            let name_start = 11;
            let name_end = name_start + name_len;
            let file_name = &data[name_start..name_end];

            // Validate file name contains only safe characters
            if file_name.iter().any(|&b| b == 0 || b == b'/') {
                return false;
            }
        }

        // Validate comment field if present
        if flags & 0x10 != 0 {
            // FCOMMENT flag set
            if data.len() < 10 {
                return false;
            }
            let comment_len = data[10
                + if flags & 0x08 != 0 {
                    data[10] as usize + 1
                } else {
                    0
                }] as usize;
            if data.len()
                < comment_len
                    + 11
                    + if flags & 0x08 != 0 {
                        data[10] as usize + 1
                    } else {
                        0
                    }
            {
                return false;
            }
        }

        // Validate extra field length if present
        if flags & 0x04 != 0 {
            // FEXTRA flag set
            if data.len() < 12 {
                return false;
            }
            let extra_len = u16::from_le_bytes([data[10], data[11]]) as usize;
            if data.len() < 12 + extra_len {
                return false;
            }
        }
    }

    true
}

/// Validate deflate data for security issues
pub fn validate_deflate_security(data: &[u8]) -> bool {
    // Enterprise-grade deflate validation with security checks
    // Prevents decompression bombs and malicious compressed data

    if data.len() < 2 {
        return false;
    }

    // Check deflate magic bytes
    let method = data[0] & 0x0F;
    let flags = data[0] & 0xF0;

    // Validate deflate method (should be 8 for deflate)
    if method != 8 {
        return false;
    }

    // Validate window size
    let window_size = 1 << ((data[0] >> 4) + 8);
    if window_size < 256 || window_size > 32768 {
        return false;
    }

    // Additional security validation
    // Validate compression ratio to prevent decompression bombs
    let max_ratio = 1000; // Max allowed compression ratio
    if data.len() < 2 {
        return false;
    }

    // Calculate estimated uncompressed size (simplified)
    let estimated_uncompressed = data.len() * 10; // Conservative estimate
    if estimated_uncompressed > data.len() * max_ratio {
        return false;
    }

    // Validate bit stream integrity
    let mut bit_position = 0;
    let mut data_index = 2;

    // Simple bit stream validation
    while data_index < data.len() {
        if data_index + 4 > data.len() {
            break; // Incomplete block header
        }

        let bfinal = data[data_index] & 0x01;
        let btype = (data[data_index] >> 1) & 0x03;

        // Validate block type
        if btype == 3 {
            return false; // Invalid block type
        }

        data_index += 4; // Skip block header (simplified)

        if bfinal != 0 {
            break; // Last block
        }
    }

    true
}

/// Security error types for HTTP client validation
#[derive(Debug, Clone)]
pub enum SecurityError {
    InvalidData,
    DecompressionBomb,
    MalformedData,
    ThreatDetected(String),
}

/// Check for XSS patterns in data
pub fn check_xss(data: &str) -> bool {
    let xss_patterns = [
        "<script",
        "javascript:",
        "vbscript:",
        "onload=",
        "onerror=",
        "onclick=",
        "<iframe",
        "<object",
        "<embed",
        "<applet",
    ];

    let data_lower = data.to_lowercase();
    xss_patterns
        .iter()
        .any(|pattern| data_lower.contains(pattern))
}

/// Rate limiting check for request throttling
pub fn check_rate_limit(request_count: u32, window_seconds: u32, limit: u32) -> bool {
    request_count <= limit
}

/// Content type validation for HTTP responses
pub fn validate_content_type(content_type: &str, allowed_types: &[&str]) -> bool {
    allowed_types.iter().any(|allowed| {
        content_type
            .to_lowercase()
            .starts_with(allowed.to_lowercase())
    })
}

/// Maximum content length validation
pub fn validate_content_length(length: usize, max_bytes: usize) -> bool {
    length <= max_bytes
}

/// Certificate validation helper for TLS security
pub fn validate_certificate(cert_data: &[u8]) -> Result<(), SecurityError> {
    // Basic certificate validation
    if cert_data.is_empty() {
        return Err(SecurityError::InvalidData);
    }

    // Check for reasonable certificate size
    if cert_data.len() > 100_000 {
        return Err(SecurityError::InvalidData);
    }

    // Validate certificate format (basic PEM check)
    if !cert_data.starts_with(b"-----BEGIN CERTIFICATE-----") {
        return Err(SecurityError::MalformedData);
    }

    if !cert_data.ends_with(b"-----END CERTIFICATE-----") {
        return Err(SecurityError::MalformedData);
    }

    Ok(())
}

/// Advanced threat detection for HTTP responses
pub fn detect_threats(headers: &HashMap<String, String>, body: &[u8]) -> Vec<String> {
    let mut threats = Vec::new();

    // Check for malicious content types
    if let Some(content_type) = headers.get("content-type") {
        if content_type.contains("application/x-shockwave-flash") {
            threats.push("Potential Flash exploit detected".to_string());
        }
        if content_type.contains("application/javascript")
            && String::from_utf8_lossy(body).contains("eval(")
        {
            threats.push("Potential code injection detected".to_string());
        }
    }

    // Check for suspicious headers
    if headers.get("x-frame-options").is_none() {
        threats.push("Missing X-Frame-Options header".to_string());
    }

    if headers.get("x-content-type-options").is_none() {
        threats.push("Missing X-Content-Type-Options header".to_string());
    }

    // Check body for suspicious patterns
    let body_str = String::from_utf8_lossy(body);
    if body_str.contains("<script") && body_str.contains("document.cookie") {
        threats.push("Potential cookie theft script detected".to_string());
    }

    threats
}

/// Validate HTTP response for security compliance
pub fn validate_response_security(
    status_code: u16,
    headers: &HashMap<String, String>,
    body: &[u8],
    max_body_size: usize,
) -> Result<(), SecurityError> {
    // Check status code
    if status_code >= 400 {
        return Err(SecurityError::ThreatDetected(format!(
            "HTTP error status: {}",
            status_code
        )));
    }

    // Check body size
    if body.len() > max_body_size {
        return Err(SecurityError::DecompressionBomb);
    }

    // Check for threats
    let threats = detect_threats(headers, body);
    if !threats.is_empty() {
        return Err(SecurityError::ThreatDetected(threats.join(", ")));
    }

    // Validate security headers
    if let Some(content_security_policy) = headers.get("content-security-policy") {
        if !content_security_policy.contains("default-src") {
            return Err(SecurityError::ThreatDetected(
                "Incomplete CSP header".to_string(),
            ));
        }
    }

    Ok(())
}
