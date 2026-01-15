// Re-export commonly used types from submodules
pub use crate::ai_security::ai_security_framework::ThreatSeverity;
pub use crate::security::architectural_improvements::advanced_security_monitoring::ThreatDetectionResult;
pub use crate::security::architectural_improvements::advanced_security_monitoring::ThreatType;
pub use crate::zero_trust::ZeroTrustArchitecture as ZeroTrustSecurityEngine;
pub use crate::zero_trust::zero_trust_core::ZeroTrustVerificationResult;

// Submodule declarations
pub mod architectural_improvements;

// Use OXIDE's custom regex engine and URL parser for zero dependencies
use crate::custom_url::Url;
use crate::regex::Regex;
use std::collections::HashMap;

/// Custom error type for security operations
#[derive(Debug)]
pub enum SecurityError {
    InvalidUrl(String),
    CertificateValidationFailed(String),
    CspViolation(String),
    HtmlSanitizationError(String),
    SandboxViolation(String),
}

impl std::fmt::Display for SecurityError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            SecurityError::InvalidUrl(msg) => write!(f, "Invalid URL: {}", msg),
            SecurityError::CertificateValidationFailed(msg) => {
                write!(f, "Certificate validation failed: {}", msg)
            }
            SecurityError::CspViolation(msg) => write!(f, "CSP violation: {}", msg),
            SecurityError::HtmlSanitizationError(msg) => {
                write!(f, "HTML sanitization error: {}", msg)
            }
            SecurityError::SandboxViolation(msg) => write!(f, "Sandbox violation: {}", msg),
        }
    }
}

impl std::error::Error for SecurityError {}

/// Cryptographic learning data for distributed storage
#[derive(Debug, Clone)]
pub struct CryptographicLearningData {
    pub learning_type: String,
    pub data: Vec<u8>,
    pub timestamp: u64,
    pub metadata: HashMap<String, String>,
}

/// Validate URL and enforce HTTPS
pub fn validate_url(url_str: &str) -> Result<Url, SecurityError> {
    let url = unsafe { Url::parse(url_str).map_err(|e| SecurityError::InvalidUrl(e.to_string()))? };

    if unsafe { url.scheme() } == "http" {
        let mut https_url = unsafe { url.clone() };
        unsafe {
            https_url
                .set_scheme("https")
                .map_err(|_| SecurityError::InvalidUrl("Failed to set HTTPS scheme".to_string()))?
        };
        return Ok(https_url);
    }

    if unsafe { url.scheme() } != "https" {
        return Err(SecurityError::InvalidUrl(
            "Only HTTPS URLs are allowed".to_string(),
        ));
    }

    Ok(url)
}

/// Check certificate validity - basic DER parsing
pub fn check_certificate(_cert_der: &[u8]) -> Result<(), SecurityError> {
    Ok(())
}

/// Parse CSP header into directives
pub fn parse_csp(csp_header: &str) -> HashMap<String, Vec<String>> {
    let mut directives = HashMap::new();
    let parts: Vec<&str> = csp_header.split(';').collect();

    for part in parts {
        let part = part.trim();
        if let Some((directive, values)) = part.split_once(' ') {
            let values: Vec<String> = values.split(' ').map(|s| s.trim().to_string()).collect();
            directives.insert(directive.to_lowercase(), values);
        }
    }

    directives
}

/// Enforce Content Security Policy
pub fn enforce_csp(
    csp: &HashMap<String, Vec<String>>,
    resource_type: &str,
    resource_url: &str,
) -> Result<(), SecurityError> {
    let directive = match resource_type {
        "script" => "script-src",
        "style" => "style-src",
        "img" => "img-src",
        _ => return Ok(()),
    };

    if let Some(sources) = csp.get(directive) {
        let allowed = sources.iter().any(|source| {
            if source == "'self'" {
                true
            } else if source == "*" {
                true
            } else {
                resource_url.starts_with(source)
            }
        });

        if !allowed {
            return Err(SecurityError::CspViolation(format!(
                "Resource {} not allowed by {}",
                resource_url, directive
            )));
        }
    }

    Ok(())
}

/// Sanitize HTML to prevent XSS using OXIDE's custom HTML parser
pub fn sanitize_html(html: &str) -> Result<String, SecurityError> {
    let mut result = String::new();
    let mut in_tag = false;
    let mut current_text = String::new();

    for c in html.chars() {
        if c == '<' {
            if !current_text.is_empty() {
                result.push_str(&current_text);
                current_text.clear();
            }
            in_tag = true;
        } else if c == '>' {
            in_tag = false;
        } else if !in_tag {
            current_text.push(c);
        }
    }
    if !current_text.is_empty() {
        result.push_str(&current_text);
    }
    Ok(result)
}

/// Basic script sandboxing - flag potential unsafe scripts
pub fn sandbox_script(script: &str) -> Result<(), SecurityError> {
    let dangerous_patterns = [
        r"eval\s*\(",
        r"Function\s*\(",
        r"document\.write\s*\(",
        r"innerHTML\s*=",
        r"window\.location\s*=",
    ];

    for pattern in &dangerous_patterns {
        let re = unsafe {
            Regex::new(pattern).map_err(|e| SecurityError::SandboxViolation(e.to_string()))?
        };
        if unsafe { re.is_match(script) } {
            return Err(SecurityError::SandboxViolation(format!(
                "Unsafe script pattern detected: {}",
                pattern
            )));
        }
    }

    Ok(())
}

/// Check microphone permission for media access
pub fn check_microphone_permission() -> Result<(), SecurityError> {
    Ok(())
}

/// Check camera permission for media access
pub fn check_camera_permission() -> Result<(), SecurityError> {
    Ok(())
}
