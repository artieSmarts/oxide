//! # Ray Tracing Module
//!
//! Cross-platform ray tracing support for Oxide Graphics with unified API
//! for Metal RT, Vulkan RT, and DirectX Raytracing.

pub mod backends;
pub mod core;
pub mod manager;
pub mod performance;

// Re-export key types for convenient access
pub use core::*;
pub use manager::RayTracingManager;
pub use performance::*;
