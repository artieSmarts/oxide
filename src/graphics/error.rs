//! Graphics error types and result handling.
//!
//! This module provides comprehensive error handling for the graphics abstraction layer,
//! including device errors, resource errors, shader compilation errors, and validation errors.

use std::fmt;

/// Result type for graphics operations.
pub type GraphicsResult<T> = Result<T, GraphicsError>;

/// Comprehensive error type for graphics operations.
///
/// This enum covers all possible error conditions in the graphics pipeline,
/// from device initialization to resource management and shader compilation.
#[derive(Debug)]
pub enum GraphicsError {
    /// Device creation or initialization failed.
    DeviceCreationFailed(String),

    /// Adapter enumeration or selection failed.
    AdapterNotFound(String),

    /// Surface creation or configuration failed.
    SurfaceError(String),

    /// Buffer creation or mapping failed.
    BufferError(String),

    /// Texture creation or manipulation failed.
    TextureError(String),

    /// Shader compilation or validation failed.
    ShaderError(String),

    /// Shader compilation failed with detailed error information.
    ShaderCompilation(String),

    /// Pipeline creation failed.
    PipelineError(String),

    /// Command buffer submission or execution failed.
    CommandError(String),

    /// Resource is not in the expected state.
    InvalidResourceState(String),

    /// Operation not supported on current backend.
    UnsupportedOperation(String),

    /// Out of memory condition.
    OutOfMemory(String),

    /// Validation error for graphics operations.
    ValidationError(String),

    /// Timeout occurred during operation.
    Timeout(String),

    /// Internal graphics API error.
    InternalError(String),

    /// Platform-specific error.
    PlatformError(String),

    /// Resource already exists or conflicts.
    ResourceConflict(String),

    /// Invalid parameters provided to graphics operation.
    InvalidParameter(String),

    /// Operation not supported on current backend.
    NotSupported(String),

    /// Resource usage flags are invalid for operation.
    InvalidUsage(String),

    /// Device enumeration failed.
    DeviceEnumerationFailed(String),

    /// No device available.
    NoDevice,

    /// Invalid device index.
    InvalidDeviceIndex(usize),

    /// Fence creation failed.
    FenceCreationFailed(String),

    /// Layer creation failed.
    LayerCreationFailed(String),

    /// Device-specific error.
    DeviceError(String),
}

impl fmt::Display for GraphicsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphicsError::DeviceCreationFailed(msg) => {
                write!(f, "Device creation failed: {}", msg)
            }
            GraphicsError::AdapterNotFound(msg) => write!(f, "Adapter not found: {}", msg),
            GraphicsError::SurfaceError(msg) => write!(f, "Surface error: {}", msg),
            GraphicsError::BufferError(msg) => write!(f, "Buffer error: {}", msg),
            GraphicsError::TextureError(msg) => write!(f, "Texture error: {}", msg),
            GraphicsError::ShaderError(msg) => write!(f, "Shader error: {}", msg),
            GraphicsError::ShaderCompilation(msg) => {
                write!(f, "Shader compilation failed: {}", msg)
            }
            GraphicsError::PipelineError(msg) => write!(f, "Pipeline error: {}", msg),
            GraphicsError::CommandError(msg) => write!(f, "Command error: {}", msg),
            GraphicsError::InvalidResourceState(msg) => {
                write!(f, "Invalid resource state: {}", msg)
            }
            GraphicsError::UnsupportedOperation(msg) => write!(f, "Unsupported operation: {}", msg),
            GraphicsError::OutOfMemory(msg) => write!(f, "Out of memory: {}", msg),
            GraphicsError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            GraphicsError::Timeout(msg) => write!(f, "Timeout: {}", msg),
            GraphicsError::InternalError(msg) => write!(f, "Internal error: {}", msg),
            GraphicsError::PlatformError(msg) => write!(f, "Platform error: {}", msg),
            GraphicsError::ResourceConflict(msg) => write!(f, "Resource conflict: {}", msg),
            GraphicsError::InvalidParameter(msg) => write!(f, "Invalid parameter: {}", msg),
            GraphicsError::NotSupported(msg) => write!(f, "Not supported: {}", msg),
            GraphicsError::InvalidUsage(msg) => write!(f, "Invalid usage: {}", msg),
            GraphicsError::DeviceEnumerationFailed(msg) => {
                write!(f, "Device enumeration failed: {}", msg)
            }
            GraphicsError::NoDevice => write!(f, "No device available"),
            GraphicsError::InvalidDeviceIndex(idx) => write!(f, "Invalid device index: {}", idx),
            GraphicsError::FenceCreationFailed(msg) => write!(f, "Fence creation failed: {}", msg),
            GraphicsError::LayerCreationFailed(msg) => write!(f, "Layer creation failed: {}", msg),
            GraphicsError::DeviceError(msg) => write!(f, "Device error: {}", msg),
        }
    }
}

impl std::error::Error for GraphicsError {}

impl From<std::io::Error> for GraphicsError {
    fn from(err: std::io::Error) -> Self {
        GraphicsError::InternalError(format!("IO error: {}", err))
    }
}

#[cfg(target_os = "linux")]
impl From<x11::xlib::Display> for GraphicsError {
    fn from(_: x11::xlib::Display) -> Self {
        GraphicsError::PlatformError("X11 display error".to_string())
    }
}

/// Error type alias for compatibility
pub type Error = GraphicsError;

/// Error handling utilities for graphics operations.
pub struct ErrorHandler;

impl ErrorHandler {
    /// Validates shader module creation.
    pub fn validate_shader_source(source: &str) -> GraphicsResult<()> {
        if source.is_empty() {
            return Err(GraphicsError::InvalidParameter(
                "Shader source cannot be empty".to_string(),
            ));
        }

        // Basic validation - could be extended with more sophisticated checks
        if !source.contains("@vertex")
            && !source.contains("@fragment")
            && !source.contains("@compute")
        {
            return Err(GraphicsError::ShaderError(
                "Shader must contain at least one entry point".to_string(),
            ));
        }

        Ok(())
    }
}
