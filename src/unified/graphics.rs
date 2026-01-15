//! Oxide Graphics Module - Unified Interface
//!
//! Re-exports the unified graphics framework for easy access through the unified module.

// Import from the main graphics module
pub use crate::graphics::{
    AntiAliasingLevel, ComponentHealth, GraphicsBackend, GraphicsDevice, GraphicsEngine,
    GraphicsEngineConfig, GraphicsMetrics, RenderContext, RenderTarget, Shader,
    ShaderOptimizationLevel, Texture, initialize_engine,
};

/// Graphics configuration for unified interface
pub type GraphicsConfig = GraphicsEngineConfig;

/// Unified graphics manager (alias for GraphicsEngine for backward compatibility)
pub type UnifiedGraphicsManager = GraphicsEngine;

/// Unified graphics framework alias for backward compatibility
pub type UnifiedGraphicsFramework = GraphicsEngine;

/// Unified graphics configuration
pub type UnifiedGraphicsConfig = GraphicsEngineConfig;
