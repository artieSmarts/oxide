//! Command queue abstraction for GPU command submission.
//!
//! This module provides command queue-related functionality for managing GPU command submission.
//! The CommandQueue struct is defined in types.rs to avoid conflicts.

use crate::graphics::types::*;
use crate::graphics::{GraphicsError, GraphicsResult};

/// Command queue trait for GPU command submission
pub trait CommandQueue {
    /// Submit commands to GPU
    fn submit(&self, commands: &[Command]) -> GraphicsResult<()>;

    /// Present a frame to the screen
    fn present(&self, swapchain: &Swapchain) -> GraphicsResult<()>;

    /// Wait for GPU to finish all work
    fn wait_idle(&self) -> GraphicsResult<()>;
}

/// Command for GPU operations
#[derive(Debug, Clone)]
pub enum Command {
    /// Draw command
    Draw {
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
    },
    /// Copy buffer to buffer
    CopyBufferToBuffer {
        source: u64,
        destination: u64,
        size: u64,
    },
    /// Copy buffer to texture
    CopyBufferToTexture {
        source: u64,
        destination: u64,
        size: (u32, u32, u32),
    },
}

/// Swapchain for presentation
#[derive(Debug, Clone)]
pub struct Swapchain {
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub present_mode: PresentMode,
}

// CommandQueue methods are implemented in types.rs to avoid struct redefinition conflicts
