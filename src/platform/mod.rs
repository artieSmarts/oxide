//! Platform-specific windowing implementations
//!
//! This module provides native windowing for each platform:
//! - macOS: Cocoa/AppKit via Objective-C FFI
//! - Windows: Win32 API via FFI (future)
//! - Linux: Wayland/X11 via FFI (future)

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub mod linux;

// Re-export the appropriate platform implementation
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(target_os = "windows")]
pub use windows::*;

#[cfg(target_os = "linux")]
pub use linux::*;
