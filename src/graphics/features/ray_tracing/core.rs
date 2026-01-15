//! # Core Ray Tracing Types
//!
//! Core data structures and types used across all ray tracing backends.
//! These types provide a unified interface regardless of the underlying graphics API.

use crate::graphics::error::{GraphicsError, GraphicsResult};
use crate::graphics::{Buffer, Pipeline, PipelineLayout, Shader};
use std::sync::Arc;

/// Ray tracing capabilities for the current backend.
#[derive(Debug, Clone)]
pub struct RayTracingCapabilities {
    /// Maximum number of ray types supported.
    pub max_ray_types: u32,
    /// Maximum recursion depth for ray tracing.
    pub max_recursion_depth: u32,
    /// Maximum number of instances in an acceleration structure.
    pub max_instance_count: u32,
    /// Maximum number of SBT entries for ray tracing.
    pub max_sbt_entry_count: u32,
    /// Maximum shader binding table size.
    pub max_shader_binding_table_size: u32,
    /// Supported ray tracing features.
    pub supported_features: RayTracingFeatures,
}

/// Ray tracing features supported by the backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RayTracingFeatures {
    /// Ray queries (inline ray tracing).
    pub ray_queries: bool,
    /// Pipeline-based ray tracing.
    pub ray_tracing_pipeline: bool,
    /// Acceleration structure indirect building.
    pub acceleration_structure_indirect_build: bool,
    /// Acceleration structure host commands.
    pub acceleration_structure_host_commands: bool,
    /// Acceleration structure build compaction.
    pub acceleration_structure_build_compaction: bool,
    /// Acceleration structure update support.
    pub acceleration_structure_update: bool,
    /// Instance culling support.
    pub instance_culling: bool,
    /// Triangle culling support.
    pub triangle_culling: bool,
}

/// Acceleration structure types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccelerationStructureType {
    /// Top-level acceleration structure (TLAS).
    TopLevel,
    /// Bottom-level acceleration structure (BLAS).
    BottomLevel,
}

/// Geometry types for acceleration structures.
#[derive(Debug, Clone)]
pub enum AccelerationStructureGeometry {
    /// Triangle geometry.
    Triangles {
        /// Vertex buffer.
        vertex_buffer: Arc<Buffer>,
        /// Index buffer (optional).
        index_buffer: Option<Arc<Buffer>>,
        /// Vertex format.
        vertex_format: crate::graphics::types::VertexFormat,
        /// Vertex stride.
        vertex_stride: u32,
        /// Transform buffer (optional).
        transform_buffer: Option<Arc<Buffer>>,
        /// Transform offset.
        transform_offset: Option<u64>,
        /// Primitive count.
        primitive_count: u32,
    },
    /// AABB geometry for procedural primitives.
    Aabbs {
        /// AABB buffer.
        aabb_buffer: Arc<Buffer>,
        /// AABB stride.
        stride: u32,
        /// AABB count.
        count: u32,
    },
}

/// Acceleration structure build flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccelerationStructureBuildFlags {
    /// Allow updates to the acceleration structure.
    AllowUpdates = 1,
    /// Allow compaction of the acceleration structure.
    AllowCompaction = 2,
    /// Prefer fast trace over fast build.
    PreferFastTrace = 4,
    /// Prefer fast build over fast trace.
    PreferFastBuild = 8,
    /// Minimize memory usage.
    MinimizeMemory = 16,
}

/// Acceleration structure description.
#[derive(Debug, Clone)]
pub struct AccelerationStructureDesc {
    /// Type of acceleration structure.
    pub ty: AccelerationStructureType,
    /// Build flags.
    pub flags: AccelerationStructureBuildFlags,
    /// Geometries for bottom-level structures.
    pub geometries: Vec<AccelerationStructureGeometry>,
    /// Instances for top-level structures.
    pub instances: Vec<AccelerationStructureInstance>,
    /// Optional label for debugging.
    pub label: Option<String>,
}

/// Instance description for top-level acceleration structures.
#[derive(Debug, Clone)]
pub struct AccelerationStructureInstance {
    /// Transform matrix (4x3 row-major).
    pub transform: [f32; 12],
    /// Instance custom index.
    pub instance_custom_index: u32,
    /// Mask for ray visibility.
    pub mask: u8,
    /// Instance shader binding table record offset.
    pub instance_shader_binding_table_record_offset: u32,
    /// Acceleration structure reference.
    pub acceleration_structure_reference: u64,
}

/// Ray tracing pipeline description.
#[derive(Debug, Clone)]
pub struct RayTracingPipelineDesc {
    /// Ray generation shader.
    pub ray_gen_shader: Shader,
    /// Miss shaders (indexed by miss index).
    pub miss_shaders: Vec<Shader>,
    /// Hit groups (closest hit and any hit shaders).
    pub hit_groups: Vec<HitGroup>,
    /// Maximum recursion depth.
    pub max_recursion_depth: u32,
    /// Pipeline layout.
    pub layout: PipelineLayout,
    /// Optional label for debugging.
    pub label: Option<String>,
}

/// Hit group containing closest hit and any hit shaders.
#[derive(Debug, Clone)]
pub struct HitGroup {
    /// Closest hit shader (optional).
    pub closest_hit: Option<Shader>,
    /// Any hit shader (optional).
    pub any_hit: Option<Shader>,
    /// Intersection shader for procedural geometry (optional).
    pub intersection: Option<Shader>,
}

/// Shader binding table entry types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderBindingTableEntryType {
    /// Ray generation shader.
    RayGeneration,
    /// Miss shader.
    Miss,
    /// Hit group.
    HitGroup,
    /// Callable shader.
    Callable,
}

/// Shader binding table description.
#[derive(Debug, Clone)]
pub struct ShaderBindingTableDesc {
    /// Pipeline to create the SBT for.
    pub pipeline: Arc<RayTracingPipeline>,
    /// Ray generation entry.
    pub ray_gen_entry: ShaderBindingTableEntry,
    /// Miss entries.
    pub miss_entries: Vec<ShaderBindingTableEntry>,
    /// Hit group entries.
    pub hit_group_entries: Vec<ShaderBindingTableEntry>,
    /// Callable entries (optional).
    pub callable_entries: Vec<ShaderBindingTableEntry>,
}

/// Shader binding table entry.
#[derive(Debug, Clone)]
pub struct ShaderBindingTableEntry {
    /// Entry type.
    pub ty: ShaderBindingTableEntryType,
    /// Shader index within the pipeline.
    pub shader_index: u32,
    /// Inline data to be copied into the SBT.
    pub inline_data: Vec<u8>,
}

/// Ray tracing pipeline state.
#[derive(Debug)]
pub struct RayTracingPipeline {
    /// Internal pipeline handle.
    pub inner: RayTracingPipelineInner,
    /// Maximum recursion depth.
    pub max_recursion_depth: u32,
    /// Shader binding table layout.
    pub sbt_layout: ShaderBindingTableLayout,
}

/// Internal pipeline representation.
#[derive(Debug)]
pub enum RayTracingPipelineInner {
    /// Vulkan ray tracing pipeline.
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    Vulkan {
        pipeline: crate::graphics::backends::vulkan::vulkan_ffi::Pipeline,
        device: crate::graphics::backends::vulkan::vulkan_ffi::Device,
        raygen_shader: crate::graphics::backends::vulkan::vulkan_ffi::ShaderModule,
        miss_shaders: Vec<crate::graphics::backends::vulkan::vulkan_ffi::ShaderModule>,
        hit_groups: Vec<HitGroup>,
    },
    /// Metal ray tracing pipeline.
    #[cfg(target_os = "macos")]
    Metal {
        pipeline:
            crate::graphics::backends::metal::metal_ffi::MTLAccelerationStructureCommandEncoder,
        library: crate::graphics::backends::metal::metal_ffi::MTLLibrary,
        intersection_function: crate::graphics::backends::metal::metal_ffi::MTLFunction,
    },
    /// D3D12 ray tracing pipeline.
    #[cfg(target_os = "windows")]
    D3D12 {
        pipeline: crate::graphics::backends::d3d12::ID3D12StateObject,
        device: crate::graphics::backends::d3d12::ID3D12Device5,
        shader_table: crate::graphics::backends::d3d12::ID3D12Resource,
    },
}

/// Shader binding table layout.
#[derive(Debug, Clone)]
pub struct ShaderBindingTableLayout {
    /// Ray generation entry size.
    pub ray_gen_entry_size: u32,
    /// Miss entry size.
    pub miss_entry_size: u32,
    /// Hit group entry size.
    pub hit_group_entry_size: u32,
    /// Callable entry size.
    pub callable_entry_size: u32,
    /// Base alignment for SBT entries.
    pub base_alignment: u32,
}

/// Shader binding table.
#[derive(Debug)]
pub struct ShaderBindingTable {
    /// Ray generation table buffer.
    pub ray_gen_table: Arc<Buffer>,
    /// Miss table buffer.
    pub miss_table: Arc<Buffer>,
    /// Hit group table buffer.
    pub hit_group_table: Arc<Buffer>,
    /// Callable table buffer (optional).
    pub callable_table: Option<Arc<Buffer>>,
    /// Layout information.
    pub layout: ShaderBindingTableLayout,
    /// Miss entries.
    pub miss_entries: Vec<ShaderBindingTableEntry>,
    /// Hit group entries.
    pub hit_group_entries: Vec<ShaderBindingTableEntry>,
    /// Callable entries.
    pub callable_entries: Vec<ShaderBindingTableEntry>,
}

/// Acceleration structure copy mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccelerationStructureCopyMode {
    /// Clone the acceleration structure.
    Clone,
    /// Compact the acceleration structure.
    Compact,
    /// Serialize the acceleration structure.
    Serialize,
    /// Deserialize the acceleration structure.
    Deserialize,
}

/// Performance statistics for ray tracing operations.
#[derive(Debug, Clone)]
pub struct RayTracingPerformanceStats {
    /// Total acceleration structure build time (nanoseconds).
    pub total_build_time_ns: u64,
    /// Total ray tracing dispatch time (nanoseconds).
    pub total_trace_time_ns: u64,
    /// Number of acceleration structures built.
    pub acceleration_structures_built: u32,
    /// Number of ray tracing dispatches.
    pub ray_tracing_dispatches: u32,
    /// Peak memory usage for acceleration structures.
    pub peak_memory_usage: u64,
    /// Current memory usage for acceleration structures.
    pub current_memory_usage: u64,
}

/// Ray tracing device trait for backend-specific implementations.
pub trait RayTracingDevice {
    /// Get ray tracing capabilities.
    unsafe fn ray_tracing_capabilities(&self) -> GraphicsResult<RayTracingCapabilities>;

    /// Create acceleration structure.
    unsafe fn create_acceleration_structure(
        &self,
        desc: &AccelerationStructureDesc,
    ) -> GraphicsResult<AccelerationStructure>;

    /// Build acceleration structure.
    unsafe fn build_acceleration_structure(
        &self,
        acceleration_structure: &AccelerationStructure,
        scratch_buffer: &Buffer,
        command_buffer: &mut crate::graphics::CommandBuffer,
    ) -> GraphicsResult<()>;

    /// Update acceleration structure.
    unsafe fn update_acceleration_structure(
        &self,
        acceleration_structure: &AccelerationStructure,
        scratch_buffer: &Buffer,
        command_buffer: &mut crate::graphics::CommandBuffer,
    ) -> GraphicsResult<()>;

    /// Copy acceleration structure.
    unsafe fn copy_acceleration_structure(
        &self,
        src: &AccelerationStructure,
        dst: &AccelerationStructure,
        mode: AccelerationStructureCopyMode,
        command_buffer: &mut crate::graphics::CommandBuffer,
    ) -> GraphicsResult<()>;

    /// Create ray tracing pipeline.
    unsafe fn create_ray_tracing_pipeline(
        &self,
        desc: &RayTracingPipelineDesc,
    ) -> GraphicsResult<RayTracingPipeline>;

    /// Create shader binding table.
    unsafe fn create_shader_binding_table(
        &self,
        desc: &ShaderBindingTableDesc,
    ) -> GraphicsResult<ShaderBindingTable>;

    /// Trace rays.
    unsafe fn trace_rays(
        &self,
        pipeline: &RayTracingPipeline,
        shader_binding_table: &ShaderBindingTable,
        width: u32,
        height: u32,
        depth: u32,
        command_buffer: &mut crate::graphics::CommandBuffer,
    ) -> GraphicsResult<()>;
}

/// Acceleration structure for ray tracing
#[derive(Debug, Clone)]
pub struct AccelerationStructure {
    /// Internal platform-specific representation
    pub inner: AccelerationStructureInner,
    /// Platform-agnostic handle
    pub handle: u64,
    /// Size in bytes
    pub size: u64,
    /// Type of acceleration structure
    pub ty: AccelerationStructureType,
    /// Device reference
    pub device: Arc<dyn crate::graphics::device::GraphicsDevice>,
    /// Geometries for building
    pub geometries: Vec<AccelerationStructureGeometry>,
    /// Build flags
    pub build_flags: AccelerationStructureBuildFlags,
}

/// Internal acceleration structure representation.
#[derive(Debug)]
pub enum AccelerationStructureInner {
    /// Vulkan acceleration structure.
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    Vulkan {
        acceleration_structure:
            crate::graphics::backends::vulkan::vulkan_ffi::AccelerationStructureKHR,
        buffer: crate::graphics::backends::vulkan::vulkan_ffi::Buffer,
        device: crate::graphics::backends::vulkan::vulkan_ffi::Device,
        memory: crate::graphics::backends::vulkan::vulkan_ffi::DeviceMemory,
    },
    /// Metal acceleration structure.
    #[cfg(target_os = "macos")]
    Metal {
        acceleration_structure:
            crate::graphics::backends::metal::metal_ffi::MTLAccelerationStructure,
        buffer: crate::graphics::backends::metal::metal_ffi::MTLBuffer,
        size: u64,
    },
    /// D3D12 acceleration structure.
    #[cfg(target_os = "windows")]
    D3D12 {
        acceleration_structure: crate::graphics::backends::d3d12::ID3D12Resource,
        device: crate::graphics::backends::d3d12::ID3D12Device5,
        scratch_buffer: crate::graphics::backends::d3d12::ID3D12Resource,
    },
}

/// Acceleration structure size requirements
#[derive(Debug, Clone)]
pub struct AccelerationStructureSizeRequirements {
    pub build_size: u64,
    pub update_size: u64,
    pub memory_requirements: crate::graphics::types::MemoryRequirements,
}
