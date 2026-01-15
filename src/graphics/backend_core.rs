//! Core backend interfaces and types for GPU abstraction.
//!
//! This module provides the fundamental interfaces and types that all GPU backends
//! must implement, as well as common types used across all backends.

use crate::graphics::adaptive_graphics_engine::{
    ComputeShaderLevel, GraphicsApi, HardwareCapabilities, RayTracingSupport,
};
use crate::graphics::raytracing_integration::{
    AdvancedRayTracingConfig, EnhancedRayTracingIntegration, RaytracingLevel,
};
use crate::graphics::types::{
    Buffer, BufferUsages, Device, Extent3d, Pipeline, Texture, TextureFormat, TextureUsages,
};
use crate::graphics::{GraphicsError, GraphicsResult, Surface};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// GPU backend types for cross-platform support
#[derive(Debug, Clone, PartialEq)]
pub enum GpuBackend {
    /// Metal API (macOS/iOS)
    Metal,
    /// Vulkan API (Linux/Windows)
    Vulkan,
    /// Direct3D 12 API (Windows)
    Direct3D12,
    /// OpenGL ES (fallback)
    OpenGlEs,
    /// Software Rasterizer
    SoftwareRaster,
    /// Dummy Backend (for testing/fallback)
    Dummy,
}

/// Backend type enumeration for compatibility with graphics types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendType {
    /// Vulkan backend.
    Vulkan,
    /// Metal backend.
    Metal,
    /// DirectX 12 backend.
    Dx12,
    /// DirectX 11 backend.
    Dx11,
    /// WebGPU (wgpu) backend.
    Wgpu,
    /// OpenGL backend.
    Gl,
}

/// Platform enumeration for compatibility with graphics types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Windows platform.
    Windows,
    /// macOS platform.
    MacOS,
    /// Linux platform.
    Linux,
    /// iOS platform.
    IOS,
    /// Android platform.
    Android,
    /// Unknown platform.
    Unknown,
}

/// Platform information for backend selection
#[derive(Debug, Clone)]
pub struct PlatformInfo {
    /// Operating system
    pub os: OperatingSystem,
    /// Architecture
    pub arch: Architecture,
    /// Available GPU backends
    pub available_backends: Vec<GpuBackend>,
    /// Preferred backend
    pub preferred_backend: GpuBackend,
}

/// Supported operating systems
#[derive(Debug, Clone, PartialEq)]
pub enum OperatingSystem {
    MacOS,
    Linux,
    Windows,
    IOS,
    Android,
    Unknown,
}

/// CPU architectures
#[derive(Debug, Clone, PartialEq)]
pub enum Architecture {
    X86_64,
    Arm64,
    X86,
    Arm,
    Unknown,
}

/// GPU device information
#[derive(Debug, Clone)]
pub struct GpuDeviceInfo {
    /// Device name
    pub name: String,
    /// Vendor ID
    pub vendor_id: u32,
    /// Device ID
    pub device_id: u32,
    /// Device type
    pub device_type: GpuDeviceType,
    /// Supported features
    pub features: GpuFeatures,
    /// Memory limits
    pub memory_limits: GpuMemoryLimits,
    /// Performance tier
    pub performance_tier: PerformanceTier,
}

/// GPU device types
#[derive(Debug, Clone)]
pub enum GpuDeviceType {
    /// Discrete GPU
    Discrete,
    /// Integrated GPU
    Integrated,
    /// Virtual GPU
    Virtual,
    /// CPU-based rendering
    Software,
}

/// Supported GPU features
#[derive(Debug, Clone)]
pub struct GpuFeatures {
    /// Compute shader support
    pub compute_shaders: bool,
    /// Geometry shader support
    pub geometry_shaders: bool,
    /// Tessellation support
    pub tessellation: bool,
    /// Ray tracing support
    pub ray_tracing: bool,
    /// Mesh shader support
    pub mesh_shaders: bool,
    /// Variable rate shading
    pub variable_rate_shading: bool,
    /// Multi-sampling
    pub multi_sampling: bool,
    /// Conservative rasterization
    pub conservative_rasterization: bool,
    /// Cooperative vectors
    pub cooperative_vectors: bool,
    /// Work graphs support
    pub work_graphs: bool,
}

/// GPU memory limits
#[derive(Debug, Clone)]
pub struct GpuMemoryLimits {
    /// Total GPU memory in bytes
    pub total_memory: u64,
    /// Shared memory limit
    pub shared_memory: u64,
    /// Texture memory limit
    pub texture_memory: u64,
    /// Buffer memory limit
    pub buffer_memory: u64,
}

/// Performance tiers for adaptive rendering
#[derive(Debug, Clone, PartialEq)]
pub enum PerformanceTier {
    /// Low-end hardware (integrated, 2-4GB memory)
    Low,
    /// Mid-range hardware (6-8GB memory)
    Mid,
    /// High-end hardware (12GB+ memory)
    High,
    /// Professional hardware (workstation)
    Professional,
}

/// Command buffer for GPU operations
#[derive(Debug)]
pub struct CommandBuffer {
    /// Native command buffer handle (platform-specific)
    pub native_handle: u64,
    /// Command buffer type
    pub command_type: CommandType,
    /// Execution state
    pub state: CommandBufferState,
}

/// Command buffer types
#[derive(Debug, Clone)]
pub enum CommandType {
    /// Graphics rendering commands
    Graphics,
    /// Compute operations
    Compute,
    /// Transfer operations
    Transfer,
    /// Ray tracing operations
    RayTracing,
}

/// Command buffer execution states
#[derive(Debug, Clone)]
pub enum CommandBufferState {
    /// Ready for recording
    Ready,
    /// Currently recording
    Recording,
    /// Recorded and ready for execution
    Recorded,
    /// Currently executing
    Executing,
    /// Execution completed
    Completed,
}

/// GPU queue for command submission
#[derive(Debug)]
pub struct GpuQueue {
    /// Queue type
    pub queue_type: GpuQueueType,
    /// Native queue handle
    pub native_handle: u64,
    /// Queue family index
    pub family_index: u32,
    /// Current submission sequence
    pub submission_sequence: u64,
}

/// GPU queue types
#[derive(Debug, Clone)]
pub enum GpuQueueType {
    /// Graphics rendering queue
    Graphics,
    /// Compute operations queue
    Compute,
    /// Transfer queue
    Transfer,
    /// Present queue
    Present,
    /// Universal queue (graphics + compute)
    Universal,
}

/// GPU synchronization primitive
#[derive(Debug)]
pub struct GpuSync {
    /// Sync object type
    pub sync_type: GpuSyncType,
    /// Native sync handle
    pub native_handle: u64,
    /// Creation timestamp
    pub creation_time: std::time::Instant,
}

/// GPU synchronization types
#[derive(Debug, Clone)]
pub enum GpuSyncType {
    /// Fence for command completion
    Fence,
    /// Event for synchronization
    Event,
    /// Semaphore for resource access
    Semaphore,
}

/// GPU backend interface trait
pub trait GpuBackendInterface: Send + Sync {
    /// Initialize the backend
    fn initialize() -> GraphicsResult<Self>
    where
        Self: Sized;

    /// Get backend information
    fn backend_info(&self) -> &PlatformInfo;

    /// Enumerate available GPU devices
    fn enumerate_devices(&self) -> GraphicsResult<Vec<GpuDeviceInfo>>;

    /// Create a GPU device
    fn create_device(&self, device_info: &GpuDeviceInfo) -> GraphicsResult<GpuDevice>;

    /// Get current device
    fn current_device(&self) -> Option<&GpuDevice>;

    /// Create a surface for rendering
    fn create_surface(&self, window_handle: u64) -> GraphicsResult<Surface>;

    /// Submit command buffer for execution
    fn submit_commands(
        &self,
        queue: &GpuQueue,
        command_buffers: &[&CommandBuffer],
    ) -> GraphicsResult<GpuSync>;

    /// Wait for GPU operations to complete
    fn wait_for_completion(&self, sync: &GpuSync) -> GraphicsResult<()>;

    /// Get backend-specific features
    fn backend_features(&self) -> &BackendFeatures;
}

/// Backend-specific features
#[derive(Debug, Clone)]
pub struct BackendFeatures {
    /// Metal-specific features
    pub metal_features: Option<MetalFeatures>,
    /// Vulkan-specific features
    pub vulkan_features: Option<VulkanFeatures>,
    /// Direct3D 12 features
    pub d3d12_features: Option<D3D12Features>,
    /// Common features across all backends
    pub common_features: CommonFeatures,
}

/// Metal-specific features
#[derive(Debug, Clone)]
pub struct MetalFeatures {
    /// Metal version
    pub version: String,
    /// Tier 2 support
    pub tier2: bool,
    /// Memory heap support
    pub memory_heaps: bool,
    /// Argument buffers
    pub argument_buffers: bool,
}

/// Vulkan-specific features
#[derive(Debug, Clone)]
pub struct VulkanFeatures {
    /// Vulkan version
    pub version: String,
    /// Ray tracing extension support
    pub ray_tracing: bool,
    /// Mesh shaders support
    pub mesh_shaders: bool,
    /// Variable rate shading
    pub variable_rate_shading: bool,
    /// Work graphs support
    pub work_graphs: bool,
}

/// Direct3D 12 features
#[derive(Debug, Clone)]
pub struct D3D12Features {
    /// DirectX 12 version
    pub version: String,
    /// Ray tracing support
    pub ray_tracing: bool,
    /// Mesh shaders support
    pub mesh_shaders: bool,
    /// Variable rate shading
    pub variable_rate_shading: bool,
    /// Cooperative vectors
    pub cooperative_vectors: bool,
}

/// Common features across all backends
#[derive(Debug, Clone)]
pub struct CommonFeatures {
    /// Multi-threading support
    pub multi_threading: bool,
    /// Asynchronous operations
    pub asynchronous_operations: bool,
    /// Stream multiplexing
    pub stream_multiplexing: bool,
    /// Automatic resource management
    pub auto_resource_management: bool,
}

/// GPU device abstraction (unified across all backends)
#[derive(Debug)]
pub struct GpuDevice {
    /// Device information
    pub device_info: GpuDeviceInfo,
    /// Native device handle (platform-specific)
    pub native_handle: u64,
    /// Associated backend
    pub backend_type: GpuBackend,
    /// Command queues
    pub queues: HashMap<GpuQueueType, GpuQueue>,
    /// Memory pools
    pub memory_pools: HashMap<String, u64>,
    /// Performance metrics
    pub performance_metrics: DevicePerformanceMetrics,
}

/// Device performance metrics
#[derive(Debug, Clone)]
pub struct DevicePerformanceMetrics {
    /// Last measured GPU utilization (%)
    pub gpu_utilization: f32,
    /// Memory usage in bytes
    pub memory_usage: u64,
    /// Temperature in Celsius
    pub temperature: f32,
    /// Power consumption in watts
    pub power_consumption: f32,
    /// Clock speeds
    pub clock_speeds: GpuClockSpeeds,
}

/// GPU clock speeds
#[derive(Debug, Clone)]
pub struct GpuClockSpeeds {
    /// Base clock in MHz
    pub base_clock: u32,
    /// Boost clock in MHz
    pub boost_clock: u32,
    /// Memory clock in MHz
    pub memory_clock: u32,
}
