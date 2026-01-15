//! Common types used throughout the Oxide system
//!
//! This module defines shared types and type aliases that are used
//! across multiple modules in the Oxide system.

/// Common type alias for byte arrays
pub type ByteArray = Vec<u8>;

/// Common type alias for identifiers
pub type Id = String;

/// Common type alias for timestamps
pub type Timestamp = std::time::SystemTime;

/// Common type alias for duration
pub type Duration = std::time::Duration;

/// Configuration values
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigValue {
    /// String configuration value
    String(String),
    /// Boolean configuration value
    Boolean(bool),
    /// Integer configuration value
    Integer(i64),
    /// Float configuration value
    Float(f64),
    /// Array configuration value
    Array(Vec<ConfigValue>),
    /// Object configuration value
    Object(std::collections::HashMap<String, ConfigValue>),
}

/// Privacy level enumeration
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrivacyLevel {
    /// Public information - can be shared freely
    Public,
    /// Internal information - limited sharing
    Internal,
    /// Confidential information - restricted access
    Confidential,
    /// Highly confidential - very restricted access
    HighlyConfidential,
}

/// Connection type enumeration
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionType {
    /// Local connection (localhost)
    Local,
    /// Network connection
    Network,
    /// Secure connection
    Secure,
    /// Wireless connection
    Wireless,
}

/// Common result type alias for Oxide operations
pub type CommonResult<T> = Result<T, crate::foundation::error::OxideError>;

/// Window type for audio/video processing
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowType {
    /// Rectangular window
    Rectangular,
    /// Hanning window
    Hanning,
    /// Hamming window
    Hamming,
    /// Blackman window
    Blackman,
}

/// CommonType enumeration (alias for backwards compatibility)
pub type CommonType = ConfigValue;

/// Cache eviction policies
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvictionPolicy {
    /// Least Recently Used
    LRU,
    /// First In First Out
    FIFO,
    /// Least Frequently Used
    LFU,
    /// Most Recently Used
    MRU,
}

/// Cache strategies
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheStrategy {
    /// No caching
    None,
    /// Simple in-memory caching
    Memory,
    /// Disk-based caching
    Disk,
    /// Distributed caching
    Distributed,
}

/// Compression levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompressionLevel {
    /// Fastest compression
    Fast,
    /// Balanced compression
    Balanced,
    /// Maximum compression
    Maximum,
    /// No compression
    None,
}

/// Compression formats
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Format {
    /// Gzip format
    Gzip,
    /// Deflate format
    Deflate,
    /// Brotli format
    Brotli,
    /// LZ4 format
    LZ4,
    /// Zstd format
    Zstd,
}