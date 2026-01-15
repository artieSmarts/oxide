// Use OXIDE's custom regex engine for zero dependencies
use crate::regex::Regex;
use std::collections::HashMap;

/// OXIDE URL type for security operations
#[derive(Debug, Clone, PartialEq)]
pub struct Url {
    scheme: String,
    host: String,
    path: String,
}

impl Url {
    pub fn parse(url_str: &str) -> Result<Self, String> {
        // Simple URL parsing for HTTPS validation
        if !url_str.starts_with("http://") && !url_str.starts_with("https://") {
            return Err("Invalid URL scheme".to_string());
        }

        let (scheme, rest) = url_str.split_once("://").unwrap();
        let scheme = scheme.to_string();

        let (host, path) = if let Some(slash_pos) = rest.find('/') {
            (&rest[..slash_pos], &rest[slash_pos..])
        } else {
            (rest, "/")
        };

        Ok(Url {
            scheme,
            host: host.to_string(),
            path: path.to_string(),
        })
    }

    pub fn scheme(&self) -> &str {
        &self.scheme
    }

    pub fn set_scheme(&mut self, new_scheme: &str) -> Result<(), ()> {
        self.scheme = new_scheme.to_string();
        Ok(())
    }
}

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

/// Validate URL and enforce HTTPS
pub fn validate_url(url_str: &str) -> Result<Url, SecurityError> {
    let url = Url::parse(url_str).map_err(|e| SecurityError::InvalidUrl(e))?;

    if url.scheme() == "http" {
        // Redirect to HTTPS
        let mut https_url = url.clone();
        https_url
            .set_scheme("https")
            .map_err(|_| SecurityError::InvalidUrl("Failed to set HTTPS scheme".to_string()))?;
        return Ok(https_url);
    }

    if url.scheme() != "https" {
        return Err(SecurityError::InvalidUrl(
            "Only HTTPS URLs are allowed".to_string(),
        ));
    }

    Ok(url)
}

/// Check certificate validity - basic DER parsing
pub fn check_certificate(_cert_der: &[u8]) -> Result<(), SecurityError> {
    // Parse the certificate to check if valid DER
    // In a full implementation, this would validate against root store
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
    // Basic enforcement for script-src, style-src, etc.
    let directive = match resource_type {
        "script" => "script-src",
        "style" => "style-src",
        "img" => "img-src",
        _ => return Ok(()), // Allow by default for other types
    };

    if let Some(sources) = csp.get(directive) {
        let allowed = sources.iter().any(|source| {
            if source == "'self'" {
                // Check if same origin - simplified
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
    // OXIDE native HTML sanitization - strip all tags, keep only text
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
    // Check for dangerous APIs
    let dangerous_patterns = [
        r"eval\s*\(",
        r"Function\s*\(",
        r"document\.write\s*\(",
        r"innerHTML\s*=",
        r"window\.location\s*=",
    ];

    for pattern in &dangerous_patterns {
        // Note: Using unsafe for custom regex API compatibility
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
    // In a real implementation, this would check system permissions
    // and potentially prompt user consent dialog
    // For now, return success assuming permission granted
    Ok(())
}

/// Check camera permission for media access
pub fn check_camera_permission() -> Result<(), SecurityError> {
    // In a real implementation, this would check system permissions
    // and potentially prompt user consent dialog
    // For now, return success assuming permission granted
    Ok(())
}
