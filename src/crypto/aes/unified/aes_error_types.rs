//! AES error types for unified interface
//!
//! This module contains all error types used throughout the AES implementation

/// Error types for AES operations
#[derive(Debug, Clone)]
pub enum AesError {
    InvalidInput(String),
    KeyLengthError,
    InvalidBlock,
    EncryptionFailed(String),
    DecryptionFailed(String),
}

/// Error types for AES-GCM operations
#[derive(Debug, Clone)]
pub enum AesGcmError {
    InvalidInput(String),
    AuthenticationFailed,
    InitializationFailed,
    GcmError(String),
}

impl std::fmt::Display for AesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AesError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            AesError::KeyLengthError => write!(f, "Invalid key length"),
            AesError::InvalidBlock => write!(f, "Invalid block"),
            AesError::EncryptionFailed(msg) => write!(f, "Encryption failed: {}", msg),
            AesError::DecryptionFailed(msg) => write!(f, "Decryption failed: {}", msg),
        }
    }
}

impl std::fmt::Display for AesGcmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AesGcmError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            AesGcmError::AuthenticationFailed => write!(f, "Authentication failed"),
            AesGcmError::InitializationFailed => write!(f, "Initialization failed"),
            AesGcmError::GcmError(msg) => write!(f, "GCM error: {}", msg),
        }
    }
}

impl std::error::Error for AesError {}
impl std::error::Error for AesGcmError {}
