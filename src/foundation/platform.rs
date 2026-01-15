//! Platform-specific functionality for Oxide
//!
//! This module provides platform abstraction for macOS, Linux, and other supported platforms.

/// Platform type enumeration
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Platform {
    /// macOS platform
    MacOS,
    /// Linux platform
    Linux,
    /// Windows platform
    Windows,
    /// Unknown platform
    Unknown,
}

/// Get the current platform
pub fn current_platform() -> Platform {
    #[cfg(target_os = "macos")]
    return Platform::MacOS;
    
    #[cfg(target_os = "linux")]
    return Platform::Linux;
    
    #[cfg(target_os = "windows")]
    return Platform::Windows;
    
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    return Platform::Unknown;
}

/// Platform-specific system information
#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub platform: Platform,
    pub arch: String,
    pub version: String,
}

/// Get system information
pub fn system_info() -> SystemInfo {
    SystemInfo {
        platform: current_platform(),
        arch: std::env::consts::ARCH.to_string(),
        version: std::env::consts::OS.to_string(),
    }
}