//! # Simplified Oxide Graphics Implementation
//!
//! Basic graphics abstraction for functional compilation

use std::collections::HashMap;
use std::sync::Arc;

pub mod types;
pub mod device;
pub mod shader;

pub use types::*;
pub use device::*;
pub use shader::*;

// Re-export for other modules
pub use device::GraphicsDevice;
pub use types::{Texture, Buffer, Command, Pipeline};

// Type aliases for compatibility
pub type GraphicsEngine = dyn GraphicsDevice;
pub type RenderTarget = Texture;
pub type RenderContext = GraphicsDevice;
pub type GraphicsContext = GraphicsDevice;

pub type GraphicsResult<T> = Result<T, GraphicsError>;

#[derive(Debug)]
pub enum GraphicsError {
    DeviceCreationFailed(String),
    InvalidParameter(String),
    UnsupportedOperation(String),
    InvalidState(String),
}

impl std::fmt::Display for GraphicsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GraphicsError::DeviceCreationFailed(msg) => write!(f, "Device creation failed: {}", msg),
            GraphicsError::InvalidParameter(msg) => write!(f, "Invalid parameter: {}", msg),
            GraphicsError::UnsupportedOperation(msg) => write!(f, "Unsupported operation: {}", msg),
            GraphicsError::InvalidState(msg) => write!(f, "Invalid state: {}", msg),
        }
    }
}

impl std::error::Error for GraphicsError {}

pub fn create_device() -> Arc<dyn GraphicsDevice> {
    Arc::new(SoftwareDevice::new())
}