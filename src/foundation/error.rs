//! Core error types for the Oxide system
//!
//! This module provides unified error handling across all Oxide subsystems.

use std::fmt;

/// Unified error type for the Oxide system
#[derive(Debug, Clone)]
pub enum OxideError {
    Io(String),
    InvalidInput(String),
    Network(String),
    Security(String),
    Config(String),
    NotFound(String),
    PermissionDenied(String),
    Timeout(String),
    Serialization(String),
    Crypto(String),
    Resource(String),
    Unknown(String),
}

impl fmt::Display for OxideError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OxideError::Io(msg) => write!(f, "IO error: {}", msg),
            OxideError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            OxideError::Network(msg) => write!(f, "Network error: {}", msg),
            OxideError::Security(msg) => write!(f, "Security error: {}", msg),
            OxideError::Config(msg) => write!(f, "Configuration error: {}", msg),
            OxideError::NotFound(msg) => write!(f, "Resource not found: {}", msg),
            OxideError::PermissionDenied(msg) => write!(f, "Permission denied: {}", msg),
            OxideError::Timeout(msg) => write!(f, "Timeout: {}", msg),
            OxideError::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            OxideError::Crypto(msg) => write!(f, "Cryptographic error: {}", msg),
            OxideError::Resource(msg) => write!(f, "System resource error: {}", msg),
            OxideError::Unknown(msg) => write!(f, "Unknown error: {}", msg),
        }
    }
}

impl std::error::Error for OxideError {}

impl From<std::io::Error> for OxideError {
    fn from(err: std::io::Error) -> Self {
        OxideError::Io(err.to_string())
    }
}

impl From<String> for OxideError {
    fn from(err: String) -> Self {
        OxideError::Unknown(err)
    }
}

/// Result type alias for Oxide operations
pub type OxideResult<T> = Result<T, OxideError>;

/// Random number generator error
#[derive(Debug, Clone)]
pub enum RngError {
    InvalidSeed(String),
    InsufficientEntropy(String),
    GenerationFailed(String),
}

impl fmt::Display for RngError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RngError::InvalidSeed(msg) => write!(f, "Invalid seed: {}", msg),
            RngError::InsufficientEntropy(msg) => write!(f, "Insufficient entropy: {}", msg),
            RngError::GenerationFailed(msg) => {
                write!(f, "Random number generation failed: {}", msg)
            }
        }
    }
}

impl std::error::Error for RngError {}

/// Core error type (alias for backwards compatibility)
pub type Error = OxideError;
