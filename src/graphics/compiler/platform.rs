//! Graphics Compiler Platform Support
//!
//! Platform-specific shader compilation targets and optimization strategies
//! with zero-dependency implementation for Vulkan, Metal, and DirectX 12.

use crate::graphics::error::GraphicsResult;
use std::collections::HashMap;

/// Supported graphics API platforms
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GraphicsApi {
    Vulkan,
    Metal,
    DirectX12,
    OpenGL,
    WebGPU,
}

/// Shader language and dialect
#[derive(Debug, Clone, PartialEq)]
pub enum ShaderLanguage {
    GLSL,
    HLSL,
    WGSL,
    MSL, // Metal Shading Language
}

/// Optimization levels for shader compilation
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OptimizationLevel {
    None,        // No optimization
    Size,        // Optimize for size
    Performance, // Optimize for performance
    Aggressive,  // Maximum optimization
}

/// Platform-specific shader compilation target
#[derive(Debug, Clone)]
pub struct ShaderTarget {
    pub api: GraphicsApi,
    pub language: ShaderLanguage,
    pub optimization_level: OptimizationLevel,
    pub target_version: String,
    pub features: Vec<String>,
    pub extensions: Vec<String>,
}

impl ShaderTarget {
    /// Create a new shader target for Vulkan
    pub fn vulkan(version: &str, optimization: OptimizationLevel) -> Self {
        Self {
            api: GraphicsApi::Vulkan,
            language: ShaderLanguage::GLSL,
            optimization_level: optimization,
            target_version: version.to_string(),
            features: vec![
                "shaderFloat64".to_string(),
                "shaderInt64".to_string(),
                "variablePointers".to_string(),
            ],
            extensions: vec![
                "VK_EXT_descriptor_indexing".to_string(),
                "VK_KHR_acceleration_structure".to_string(),
                "VK_KHR_ray_tracing_pipeline".to_string(),
            ],
        }
    }

    /// Create a new shader target for Metal
    pub fn metal(version: &str, optimization: OptimizationLevel) -> Self {
        Self {
            api: GraphicsApi::Metal,
            language: ShaderLanguage::MSL,
            optimization_level: optimization,
            target_version: version.to_string(),
            features: vec!["metal".to_string(), "ray_tracing".to_string()],
            extensions: vec![],
        }
    }

    /// Create a new shader target for DirectX 12
    pub fn directx12(version: &str, optimization: OptimizationLevel) -> Self {
        Self {
            api: GraphicsApi::DirectX12,
            language: ShaderLanguage::HLSL,
            optimization_level: optimization,
            target_version: version.to_string(),
            features: vec!["dxil".to_string(), "ray_tracing".to_string()],
            extensions: vec![],
        }
    }
}
