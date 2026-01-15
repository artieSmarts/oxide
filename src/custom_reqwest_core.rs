//! Core types and structures for custom reqwest HTTP client
//!
//! This module contains the fundamental types, enums, and basic structures
//! that are shared across all other custom_reqwest modules.

use std::collections::HashMap;
use std::time::Duration;

/// Compression types supported by the HTTP client
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionType {
    None,
    Gzip,
    Deflate,
    Brotli,
    LZW,
}

/// HTTP method
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Method {
    GET,
    POST,
    PUT,
    DELETE,
    HEAD,
    OPTIONS,
    CONNECT,
    PATCH,
    TRACE,
}

impl Method {
    pub unsafe fn as_str(&self) -> &str {
        match self {
            Method::GET => "GET",
            Method::POST => "POST",
            Method::PUT => "PUT",
            Method::DELETE => "DELETE",
            Method::HEAD => "HEAD",
            Method::OPTIONS => "OPTIONS",
            Method::CONNECT => "CONNECT",
            Method::PATCH => "PATCH",
            Method::TRACE => "TRACE",
        }
    }
}

/// HTTP version
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    Http09,
    Http10,
    Http11,
    Http2,
    Http3,
}

/// HTTP status code
pub type StatusCode = u16;

/// Error types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Network,
    Timeout,
    Decode,
    InvalidUrl,
    ConnectionFailed,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Network => write!(f, "Network error"),
            Error::Timeout => write!(f, "Request timeout"),
            Error::Decode => write!(f, "Decode error"),
            Error::InvalidUrl => write!(f, "Invalid URL"),
            Error::ConnectionFailed => write!(f, "Connection failed"),
        }
    }
}

impl std::error::Error for Error {}

impl From<crate::custom_quinn_proto::Error> for Error {
    fn from(_: crate::custom_quinn_proto::Error) -> Self {
        Error::ConnectionFailed
    }
}

/// URL conversion trait
pub trait IntoUrl {
    unsafe fn into_url(self) -> Result<crate::custom_url::Url, Error>;
}

impl IntoUrl for crate::custom_url::Url {
    unsafe fn into_url(self) -> Result<crate::custom_url::Url, Error> {
        Ok(self)
    }
}

impl IntoUrl for &str {
    unsafe fn into_url(self) -> Result<crate::custom_url::Url, Error> {
        unsafe { crate::custom_url::Url::parse(self).map_err(|_| Error::InvalidUrl) }
    }
}

impl IntoUrl for String {
    unsafe fn into_url(self) -> Result<crate::custom_url::Url, Error> {
        unsafe { crate::custom_url::Url::parse(&self).map_err(|_| Error::InvalidUrl) }
    }
}

/// Connection statistics for AI optimization
#[derive(Debug, Clone)]
pub struct ConnectionStats {
    pub requests: u64,
    pub errors: u64,
    pub avg_response_time: Duration,
    pub last_used: std::time::Instant,
}

impl Default for ConnectionStats {
    fn default() -> Self {
        Self {
            requests: 0,
            errors: 0,
            avg_response_time: Duration::from_millis(100),
            last_used: std::time::Instant::now(),
        }
    }
}
