//! Graphics device abstraction layer for Oxide.
//!
//! This module provides a unified interface for different graphics backends,
//! allowing the Oxide engine to work with Vulkan, Metal, Direct3D 12, and other
//! native graphics APIs without external dependencies.

// Re-export from device_core for backward compatibility
pub use crate::graphics::device_core::{
    DummyDevice, EnterpriseGraphicsDevice, GPUMemoryPool, GraphicsDevice,
};

pub use crate::graphics::device_core::GraphicsDevice as _;
