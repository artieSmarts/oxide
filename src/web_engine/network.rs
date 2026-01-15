//! Network module
//! Contains network-related types, URL parsing, and HTTP client functionality

/// Parsed URL components
#[derive(Debug, Clone)]
pub struct ParsedUrl {
    pub hostname: String,
    pub port: u16,
    pub path: String,
    pub scheme: String,
}

impl ParsedUrl {
    /// Get hostname with port for connection
    pub fn hostname_with_port(&self) -> String {
        if self.port == 443 && self.scheme == "https" {
            self.hostname.clone()
        } else if self.port == 80 && self.scheme == "http" {
            self.hostname.clone()
        } else {
            format!("{}:{}", self.hostname, self.port)
        }
    }
}
