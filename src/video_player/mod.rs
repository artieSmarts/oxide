//! # Video Player Module
//!
//! Modular video player implementation with separated concerns.
//!
//! This module provides a clean, organized video player implementation
//! with proper separation of types, graphics, and core functionality.

pub mod core;
pub mod graphics;
pub mod types;

// Re-export main types for convenient access
pub use core::CustomVideoPlayer;
pub use graphics::*;
pub use types::*;
