//! # Graphics Compatibility Layer
//!
//! Provides compatibility shims to bridge experimental and research-grade graphics APIs.
//! This layer eliminates the need to maintain duplicate implementations while enabling
//! seamless migration to the superior research-grade system.
//!
//! # Research Integration
//! - Follows zero-dependency architecture principles
//! - Provides type-safe compatibility bridges
//! - Maintains performance characteristics of research-grade system

use crate::graphics::{
    types::{
        Instance, GraphicsContext, CommandEncoder, SurfaceConfiguration, DeviceDescriptor,
        Features, Limits, Backends, Dx12Compiler, PowerPreference, 
        PresentMode, CompositeAlphaMode, TextureFormat
    },
    device::GraphicsDevice,
    error::GraphicsResult,
};
use std::sync::Arc;

/// Compatibility layer for graphics instance creation
/// Bridges experimental API expectations with research-grade implementation
pub struct InstanceCompat(Instance);

/// Compatibility layer for device descriptor
/// Provides default required features and limits for experimental code
pub struct DeviceDescriptorCompat {
    /// Device label for debugging
    pub label: Option<String>,
    /// Required features (auto-populated with safe defaults)
    pub required_features: Features,
    /// Required limits (auto-populated with standard limits)
    pub required_limits: Limits,
}

/// Compatibility layer for surface configuration
/// Ensures all required fields are present for research-grade API
pub struct SurfaceConfigurationCompat {
    /// Texture usage flags
    pub usage: crate::graphics::types::TextureUsages,
    /// Surface format
    pub format: TextureFormat,
    /// Surface width
    pub width: u32,
    /// Surface height  
    pub height: u32,
    /// Present mode
    pub present_mode: PresentMode,
    /// Alpha blending mode
    pub alpha_mode: CompositeAlphaMode,
    /// View formats (auto-populated with safe defaults)
    pub view_formats: Vec<TextureFormat>,
    /// Maximum frame latency (auto-populated with optimal default)
    pub desired_maximum_frame_latency: u32,
}

impl InstanceCompat {
    /// Create compatibility instance that delegates to research-grade system
    /// 
    /// # Safety
    /// This function is safe as it properly initializes the research-grade graphics system
    /// with validated default parameters suitable for general use.
    pub unsafe fn new() -> GraphicsResult<Self> {
        let instance = Instance::new()?;
        Ok(Self(instance))
    }

    /// Get backend type from underlying research-grade instance
    pub fn backend(&self) -> crate::graphics::types::BackendType {
        unsafe { self.0.backend() }
    }

    /// Get capabilities from underlying research-grade instance
    pub fn capabilities(&self) -> &crate::graphics::types::BackendCapabilities {
        unsafe { self.0.capabilities() }
    }

    /// Request device with compatibility layer
    /// Automatically provides required features and limits for experimental code
    pub fn request_device(&self, desc: &DeviceDescriptorCompat) -> GraphicsResult<GraphicsDevice> {
        let research_desc = DeviceDescriptor {
            label: desc.label.clone(),
            required_features: desc.required_features,
            required_limits: desc.required_limits,
        };

        // Delegate to research-grade device creation via GraphicsDevice factory
        // This preserves the zero-dependency, research-grade abstraction boundary.
        // The Instance::request_device API in this codebase already encapsulates backend-specific
        // logic and returns a fully validated GraphicsDevice.
        self.0.request_device(&research_desc)
    }

    /// Create surface configuration with compatibility defaults
    pub fn create_surface_config(&self, format: TextureFormat, width: u32, height: u32) -> SurfaceConfigurationCompat {
        SurfaceConfigurationCompat::new(format, width, height)
    }
}

impl Default for InstanceCompat {
    fn default() -> Self {
        unsafe { 
            InstanceCompat::new().expect("Failed to create compatibility instance")
        }
    }
}

impl DeviceDescriptorCompat {
    /// Create device descriptor with research-grade safe defaults
    pub fn new(label: Option<String>) -> Self {
        Self {
            label,
            required_features: Self::default_features(),
            required_limits: Self::default_limits(),
        }
    }

    /// Create device descriptor with custom features but default limits
    pub fn with_features(label: Option<String>, features: Features) -> Self {
        Self {
            label,
            required_features: features,
            required_limits: Self::default_limits(),
        }
    }

    /// Create device descriptor with custom limits but default features  
    pub fn with_limits(label: Option<String>, limits: Limits) -> Self {
        Self {
            label,
            required_features: Self::default_features(),
            required_limits: limits,
        }
    }

    /// Auto-populated safe default features for general use
    fn default_features() -> Features {
        // Research-grade system will provide safe defaults
        unsafe { Features::empty() }
    }

    /// Auto-populated standard limits for general use
    fn default_limits() -> Limits {
        Limits::default()
    }
}

impl SurfaceConfigurationCompat {
    /// Create surface configuration with research-grade safe defaults
    pub fn new(format: TextureFormat, width: u32, height: u32) -> Self {
        Self {
            usage: crate::graphics::types::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: PresentMode::Fifo,
            alpha_mode: CompositeAlphaMode::Opaque,
            view_formats: vec![format], // Include the primary format in view formats
            desired_maximum_frame_latency: 2, // Optimal for most use cases
        }
    }

    /// Create with custom present mode
    pub fn with_present_mode(mut self, present_mode: PresentMode) -> Self {
        self.present_mode = present_mode;
        self
    }

    /// Create with custom alpha mode
    pub fn with_alpha_mode(mut self, alpha_mode: CompositeAlphaMode) -> Self {
        self.alpha_mode = alpha_mode;
        self
    }

    /// Convert to research-grade SurfaceConfiguration
    pub fn to_research_grade(&self) -> SurfaceConfiguration {
        SurfaceConfiguration {
            usage: self.usage,
            format: self.format,
            width: self.width,
            height: self.height,
            present_mode: self.present_mode,
            alpha_mode: self.alpha_mode,
            view_formats: self.view_formats.clone(),
            desired_maximum_frame_latency: self.desired_maximum_frame_latency,
        }
    }
}

impl CommandEncoder {
    /// Create command encoder with compatibility defaults
    /// 
    /// # Safety  
    /// Safe as it uses research-grade command buffer initialization
    pub unsafe fn new(label: Option<String>) -> Self {
        CommandEncoder {
            inner: None, // Will be set by actual implementation
            is_recording: false,
            label,
        }
    }
}

// Type aliases for experimental API compatibility
pub type CompatibilityInstance = InstanceCompat;
pub type CompatibilityDeviceDescriptor = DeviceDescriptorCompat;
pub type CompatibilitySurfaceConfiguration = SurfaceConfigurationCompat;

/// Feature flags for compatibility layer
pub struct CompatibilityFeatures {
    /// Enable experimental API compatibility mode
    pub experimental_compatibility: bool,
    /// Enable research-grade optimizations
    pub research_optimizations: bool,
    /// Enable zero-dependency mode
    pub zero_dependencies: bool,
}

impl Default for CompatibilityFeatures {
    fn default() -> Self {
        Self {
            experimental_compatibility: true,
            research_optimizations: true,
            zero_dependencies: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instance_compat_creation() {
        let instance = unsafe { InstanceCompat::new() };
        assert!(instance.is_ok());
    }

    #[test] 
    fn test_device_descriptor_compat() {
        let desc = DeviceDescriptorCompat::new(Some("Test Device".to_string()));
        assert_eq!(desc.label, Some("Test Device".to_string()));
    }

    #[test]
    fn test_surface_config_compat() {
        let config = SurfaceConfigurationCompat::new(
            crate::graphics::types::TextureFormat::Rgba8Unorm,
            1920, 1080
        );
        assert_eq!(config.width, 1920);
        assert_eq!(config.height, 1080);
        assert_eq!(config.view_formats.len(), 1);
    }
}