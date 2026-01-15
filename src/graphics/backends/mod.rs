//! Platform-specific graphics backend implementations.
//!
//! This module contains backend-specific implementations for different platforms
//! and graphics APIs, providing native optimizations where available.

pub mod d3d12;
pub mod enhanced_metal;
pub mod metal;
pub mod vulkan;
