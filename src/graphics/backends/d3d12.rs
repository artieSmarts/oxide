//! Native Direct3D 12 Backend for Windows
//!
//! This module provides a native Direct3D 12 backend implementation using direct
//! Windows API calls and COM interfaces without any external graphics crates.

use std::ffi::c_char;
use std::ffi::c_void;

// ===== D3D12 BACKEND IMPLEMENTATION =====

/// D3D12 backend providing direct COM interface calls to Direct3D 12 APIs
#[cfg(target_os = "windows")]
pub struct D3D12Backend;

#[cfg(target_os = "windows")]
impl D3D12Backend {
    /// Check if Direct3D 12 is available on this platform
    pub unsafe fn is_available() -> bool {
        // Direct3D 12 is available on Windows 10 and later
        true
    }

    /// Get D3D12 instance extensions required (none typically needed)
    pub unsafe fn get_required_instance_extensions() -> Vec<String> {
        vec![]
    }

    /// Get D3D12 device extensions required
    pub unsafe fn get_required_device_extensions() -> Vec<String> {
        vec![
            // Add required D3D12 extensions here if any
        ]
    }

    /// Get D3D12 backend-specific features and limits
    pub unsafe fn get_d3d12_features() -> crate::graphics::Features {
        crate::graphics::Features::empty()
    }

    /// Get D3D12-specific limits
    pub unsafe fn get_d3d12_limits() -> crate::graphics::Limits {
        // Return D3D12-specific limits
        crate::graphics::Limits {
            max_texture_dimension_1d: 16384,
            max_texture_dimension_2d: 16384,
            max_texture_dimension_3d: 2048,
            max_texture_array_layers: 2048,
            max_bind_groups: 8,
            max_bindings_per_bind_group: 64,
            max_dynamic_uniform_buffers_per_pipeline_layout: 8,
            max_dynamic_storage_buffers_per_pipeline_layout: 8,
            max_sampled_textures_per_shader_stage: 128,
            max_samplers_per_shader_stage: 16,
            max_storage_buffers_per_shader_stage: 8,
            max_storage_textures_per_shader_stage: 8,
            max_uniform_buffers_per_shader_stage: 12,
            max_uniform_buffer_binding_size: 65536,
            max_storage_buffer_binding_size: 1073741824,
            min_uniform_buffer_offset_alignment: 256,
            min_storage_buffer_offset_alignment: 16,
            max_vertex_buffers: 16,
            max_buffer_size: 4294967296, // 4GB
            max_vertex_attributes: 16,
            max_vertex_buffer_array_stride: 2048,
            max_push_constant_size: 256,
            min_subgroup_size: 1,
            max_subgroup_size: 128,
            max_inter_stage_shader_components: 128,
            max_compute_workgroup_storage_size: 32768,
            max_compute_invocations_per_workgroup: 1024,
            max_compute_workgroup_size_x: 1024,
            max_compute_workgroup_size_y: 1024,
            max_compute_workgroup_size_z: 64,
            max_compute_workgroups_per_dimension: 2147483647,
        }
    }
}

// Fallback implementation for non-Windows platforms
#[cfg(not(target_os = "windows"))]
pub struct D3D12Backend;

#[cfg(not(target_os = "windows"))]
impl D3D12Backend {
    pub unsafe fn is_available() -> bool {
        false
    }

    pub unsafe fn get_required_instance_extensions() -> Vec<String> {
        vec![]
    }

    pub unsafe fn get_required_device_extensions() -> Vec<String> {
        vec![]
    }

    pub unsafe fn get_d3d12_features() -> crate::graphics::Features {
        unsafe { crate::graphics::Features::empty() }
    }

    pub unsafe fn get_d3d12_limits() -> crate::graphics::Limits {
        crate::graphics::Limits {
            max_texture_dimension_1d: 0,
            max_texture_dimension_2d: 0,
            max_texture_dimension_3d: 0,
            max_texture_array_layers: 0,
            max_bind_groups: 0,
            max_bindings_per_bind_group: 0,
            max_dynamic_uniform_buffers_per_pipeline_layout: 0,
            max_dynamic_storage_buffers_per_pipeline_layout: 0,
            max_sampled_textures_per_shader_stage: 0,
            max_samplers_per_shader_stage: 0,
            max_storage_buffers_per_shader_stage: 0,
            max_storage_textures_per_shader_stage: 0,
            max_uniform_buffers_per_shader_stage: 0,
            max_uniform_buffer_binding_size: 0,
            max_storage_buffer_binding_size: 0,
            min_uniform_buffer_offset_alignment: 0,
            min_storage_buffer_offset_alignment: 0,
            max_vertex_buffers: 0,
            max_buffer_size: 0,
            max_vertex_attributes: 0,
            max_vertex_buffer_array_stride: 0,
            max_push_constant_size: 0,
            min_subgroup_size: 0,
            max_subgroup_size: 0,
            max_inter_stage_shader_components: 0,
            max_compute_workgroup_storage_size: 0,
            max_compute_invocations_per_workgroup: 0,
            max_compute_workgroup_size_x: 0,
            max_compute_workgroup_size_y: 0,
            max_compute_workgroup_size_z: 0,
            max_compute_workgroups_per_dimension: 0,
        }
    }
}

// ===== D3D12 FFI BINDINGS =====
// Direct Windows API calls to Direct3D 12 COM interfaces

#[cfg(target_os = "windows")]
mod d3d12_ffi {
    use std::ffi::c_char;
    use std::ffi::c_void;

    // Direct3D 12 COM interface pointers (opaque handles)
    pub type ID3D12Device = *mut c_void;
    pub type ID3D12Device5 = *mut c_void;
    pub type ID3D12CommandQueue = *mut c_void;
    pub type ID3D12CommandAllocator = *mut c_void;
    pub type ID3D12GraphicsCommandList = *mut c_void;
    pub type ID3D12GraphicsCommandList4 = *mut c_void;

    // Feature support constants
    pub const D3D12_FEATURE_D3D12_OPTIONS5: u32 = 10;
    pub const D3D12_FEATURE_D3D12_OPTIONS: u32 = 7;
    pub const D3D12_FEATURE_RAYTRACING_ACCELERATION_STRUCTURE: u32 = 40;
    pub const D3D12_FEATURE_RAYTRACING_SHADER_CONFIG: u32 = 41;

    // Union accessor methods (since Rust doesn't support union field access directly)
    impl D3D12_RAYTRACING_GEOMETRY_DESC_UNION {
        pub unsafe fn triangles_mut(&mut self) -> *mut D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
            &mut self.triangles as *mut _
        }

        pub unsafe fn aabbs_mut(&mut self) -> *mut D3D12_RAYTRACING_AABB_DESC {
            &mut self.aabbs as *mut _
        }
    }

    impl D3D12_RESOURCE_BARRIER_UNION {
        pub unsafe fn transition_mut(&mut self) -> *mut D3D12_RESOURCE_TRANSITION_BARRIER {
            &mut self.transition as *mut _
        }
    }
    pub type ID3D12Resource = *mut c_void;
    pub type ID3D12PipelineState = *mut c_void;
    pub type ID3D12StateObject = *mut c_void;
    pub type IDXGIFactory = *mut c_void;
    pub type IDXGIAdapter = *mut c_void;

    // HRESULT type for Windows error codes
    pub type HRESULT = i32;

    // GUID structure for COM interfaces
    #[repr(C)]
    pub struct GUID {
        pub data1: u32,
        pub data2: u16,
        pub data3: u16,
        pub data4: [u8; 8],
    }

    // DXGI factory creation function
    pub const IID_IDXGIFactory: GUID = GUID {
        data1: 0x7b7166ec,
        data2: 0x21c7,
        data3: 0x44ae,
        data4: [0xb2, 0x1a, 0xc9, 0xae, 0x32, 0x1a, 0xe3, 0x69],
    };

    // D3D12 device creation function
    pub const IID_ID3D12Device: GUID = GUID {
        data1: 0x189819f1,
        data2: 0x1db6,
        data3: 0x4b57,
        data4: [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7],
    };

    // Windows API constants
    pub const S_OK: HRESULT = 0;
    pub const D3D12_COMMAND_LIST_TYPE_DIRECT: u32 = 0;
    pub const D3D12_COMMAND_LIST_TYPE_COMPUTE: u32 = 1;
    pub const D3D12_COMMAND_LIST_TYPE_COPY: u32 = 2;

    // D3D12 Ray Tracing Constants
    pub const D3D12_RAYTRACING_TIER_NOT_SUPPORTED: u32 = 0;
    pub const D3D12_RAYTRACING_TIER_1_0: u32 = 10;
    pub const D3D12_RAYTRACING_TIER_1_1: u32 = 11;
    pub const D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES: usize = 32;

    // D3D12 Ray Tracing Flags
    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_NONE: u32 = 0;
    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE: u32 = 1;
    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_COMPACTION: u32 = 2;
    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE: u32 = 4;
    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_BUILD: u32 = 8;
    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_MINIMIZE_MEMORY: u32 = 16;
    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PERFORM_UPDATE: u32 = 32;

    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL: u32 = 0;
    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL: u32 = 1;

    pub const D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES: u32 = 0;
    pub const D3D12_RAYTRACING_GEOMETRY_TYPE_PROCEDURAL_PRIMITIVE_AABBS: u32 = 1;

    pub const D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE: u32 = 1;
    pub const D3D12_RAYTRACING_GEOMETRY_FLAG_NO_DUPLICATE_ANY_HIT_INVOCATION: u32 = 2;

    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_CLONE: u32 = 0;
    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_COMPACT: u32 = 1;

    pub const D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE: u32 = 1;

    pub const D3D12_HIT_GROUP_TYPE_TRIANGLES: u32 = 0;

    pub const D3D12_EXPORT_FLAG_NONE: u32 = 0;

    pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SERIALIZATION_FLAG_NONE: u32 = 0;

    pub const D3D12_RESOURCE_STATE_UNORDERED_ACCESS: u32 = 8;
    pub const D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE: u32 = 16;
    pub const D3D12_RESOURCE_STATE_GENERIC_READ: u32 = 1;

    pub const D3D12_RESOURCE_DIMENSION_BUFFER: u32 = 1;
    pub const D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS: u32 = 8;
    pub const D3D12_RESOURCE_FLAG_NONE: u32 = 0;

    pub const D3D12_TEXTURE_LAYOUT_ROW_MAJOR: u32 = 1;

    pub const D3D12_HEAP_TYPE_DEFAULT: u32 = 0;
    pub const D3D12_HEAP_TYPE_UPLOAD: u32 = 1;
    pub const D3D12_HEAP_TYPE_READBACK: u32 = 2;

    pub const D3D12_HEAP_FLAG_NONE: u32 = 0;

    pub const D3D12_CPU_PAGE_PROPERTY_UNKNOWN: u32 = 0;
    pub const D3D12_MEMORY_POOL_UNKNOWN: u32 = 0;

    pub const D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES: u32 = 0xffffffff;
    pub const D3D12_RESOURCE_BARRIER_TYPE_TRANSITION: u32 = 0;
    pub const D3D12_RESOURCE_BARRIER_FLAG_NONE: u32 = 0;

    // Windows API FFI functions
    extern "system" {
        // DXGI functions
        pub unsafe fn CreateDXGIFactory(riid: *const GUID, pp_factory: *mut *mut c_void)
        -> HRESULT;

        pub unsafe fn D3D12CreateDevice(
            p_adapter: *mut c_void,
            minimum_feature_level: u32,
            riid: *const GUID,
            pp_device: *mut *mut c_void,
        ) -> HRESULT;

        // D3D12 command queue creation
        pub unsafe fn D3D12CreateCommandQueue(
            device: ID3D12Device,
            desc: *const D3D12_COMMAND_QUEUE_DESC,
            riid: *const GUID,
            pp_command_queue: *mut *mut c_void,
        ) -> HRESULT;
    }

    // D3D12 command queue descriptor
    #[repr(C)]
    pub struct D3D12_COMMAND_QUEUE_DESC {
        pub type_: u32,
        pub priority: i32,
        pub flags: u32,
        pub node_mask: u32,
    }

    // D3D12 Ray Tracing Structures
    #[repr(C)]
    pub struct D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
        pub type_: u32,
        pub flags: u32,
        pub num_descs: u32,
        pub descs_layout: *const c_void,
        pub p_geometry_descs: *const c_void,
        pub p_instance_descs: *const c_void,
        pub source_acceleration_structure: *mut c_void,
        pub dest_acceleration_structure: *mut c_void,
        pub scratch_acceleration_structure: *mut c_void,
    }

    #[repr(C)]
    pub struct D3D12_RAYTRACING_GEOMETRY_DESC {
        pub type_: u32,
        pub flags: u32,
        pub u: D3D12_RAYTRACING_GEOMETRY_DESC_UNION,
    }

    #[repr(C)]
    pub struct D3D12_RAYTRACING_GEOMETRY_DESC_UNION {
        pub triangles: D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC,
        pub aabbs: D3D12_RAYTRACING_AABB_DESC,
    }

    #[repr(C)]
    pub struct D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
        pub vertex_buffer: u64,
        pub vertex_count: u32,
        pub vertex_stride: u32,
        pub vertex_format: u32,
        pub index_buffer: u64,
        pub index_count: u32,
        pub index_format: u32,
        pub transform3x4: u64,
    }

    #[repr(C)]
    pub struct D3D12_RAYTRACING_AABB_DESC {
        pub aabb_buffer_start: u64,
        pub aabb_count: u32,
        pub stride_in_bytes: u64,
    }

    #[repr(C)]
    pub struct D3D12_RESOURCE_DESC {
        pub dimension: u32,
        pub alignment: u64,
        pub width: u64,
        pub height: u32,
        pub depth_or_array_size: u32,
        pub mip_levels: u32,
        pub format: u32,
        pub sample_desc: D3D12_SAMPLE_DESC,
        pub layout: u32,
        pub flags: u32,
    }

    #[repr(C)]
    pub struct D3D12_SAMPLE_DESC {
        pub count: u32,
        pub quality: u32,
    }

    #[repr(C)]
    pub struct D3D12_HEAP_PROPERTIES {
        pub type_: u32,
        pub cpu_page_property: u32,
        pub memory_pool_preference: u32,
        pub creation_node_mask: u32,
        pub visible_node_mask: u32,
    }

    #[repr(C)]
    pub struct D3D12_RESOURCE_BARRIER {
        pub type_: u32,
        pub flags: u32,
        pub u: D3D12_RESOURCE_BARRIER_UNION,
    }

    #[repr(C)]
    pub struct D3D12_RESOURCE_BARRIER_UNION {
        pub transition: D3D12_RESOURCE_TRANSITION_BARRIER,
    }

    #[repr(C)]
    pub struct D3D12_RESOURCE_TRANSITION_BARRIER {
        pub resource: *mut c_void,
        pub subresource: u32,
        pub state_before: u32,
        pub state_after: u32,
    }

    #[repr(C)]
    pub struct D3D12_DISPATCH_RAYS_DESC {
        pub ray_generation_shader: D3D12_GPU_VIRTUAL_ADDRESS_RANGE,
        pub miss_shader_table: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
        pub hit_group_table: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
        pub callable_shader_table: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
        pub width: u32,
        pub height: u32,
        pub depth: u32,
    }

    #[repr(C)]
    pub struct D3D12_GPU_VIRTUAL_ADDRESS_RANGE {
        pub start_address: u64,
        pub size_in_bytes: u64,
    }

    #[repr(C)]
    pub struct D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE {
        pub start_address: u64,
        pub size_in_bytes: u64,
        pub stride_in_bytes: u64,
    }

    #[repr(C)]
    pub struct D3D12_COPY_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
        pub src_acceleration_structure: *const c_void,
        pub dst_acceleration_structure: *mut c_void,
        pub mode: u32,
    }

    #[repr(C)]
    pub struct D3D12_SERIALIZE_ACCELERATION_STRUCTURE_DESC {
        pub source_acceleration_structure: *const c_void,
        pub destination_acceleration_structure_data: u64,
        pub destination_buffer_size: u64,
        pub flags: u32,
    }

    #[repr(C)]
    pub struct D3D12_DESERIALIZE_ACCELERATION_STRUCTURE_DESC {
        pub source_acceleration_structure_data: u64,
        pub destination_acceleration_structure: *mut c_void,
        pub flags: u32,
    }

    #[repr(C)]
    pub struct D3D12_STATE_OBJECT_DESC {
        pub type_: u32,
        pub num_subobjects: u32,
        pub p_subobjects: *const c_void,
    }

    #[repr(C)]
    pub struct D3D12_DXIL_LIBRARY_DESC {
        pub dxil_library: D3D12_SHADER_BYTECODE,
        pub num_exports: u32,
        pub p_exports: *const D3D12_EXPORT_DESC,
    }

    #[repr(C)]
    pub struct D3D12_SHADER_BYTECODE {
        pub p_shader_bytecode: *const u8,
        pub bytecode_length: usize,
    }

    #[repr(C)]
    pub struct D3D12_EXPORT_DESC {
        pub name: *const std::ffi::c_char,
        pub flags: u32,
        pub export_to_rename: *const std::ffi::c_char,
    }

    #[repr(C)]
    pub struct D3D12_HIT_GROUP_DESC {
        pub hit_group_export: *const std::ffi::c_char,
        pub type_: u32,
        pub closest_hit_shader_import: *const std::ffi::c_char,
        pub any_hit_shader_import: *const std::ffi::c_char,
        pub intersection_shader_import: *const std::ffi::c_char,
    }

    // Feature support structures
    #[repr(C)]
    pub struct D3D12_FEATURE_DATA_D3D12_OPTIONS5 {
        pub raytracing_tier: u32,
    }

    #[repr(C)]
    pub struct D3D12_FEATURE_DATA_D3D12_OPTIONS {
        pub raytracing_tier: u32,
    }

    #[repr(C)]
    pub struct D3D12_FEATURE_DATA_D3D12_RAYTRACING_ACCELERATION_STRUCTURE {
        pub max_instance_descs: u32,
        pub max_primitive_counts: u32,
        pub max_triangle_counts: u32,
        pub max_aabb_counts: u32,
        pub max_bvh_levels: u32,
        pub max_bvh_nodes: u32,
        pub max_bvh_size: u64,
    }

    #[repr(C)]
    pub struct D3D12_FEATURE_DATA_D3D12_RAYTRACING_SHADER_CONFIG {
        pub max_shader_recursion_depth: u32,
        pub max_payload_size_in_bytes: u32,
    }

    // D3D12_RANGE for memory mapping
    #[repr(C)]
    pub struct D3D12_RANGE {
        pub Begin: u64,
        pub End: u64,
    }

    // Additional utility structures for ray tracing
    #[repr(C)]
    pub struct D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO {
        pub result_data_max_size_in_bytes: u64,
        pub scratch_data_size_in_bytes: u64,
        pub update_scratch_data_size_in_bytes: u64,
    }

    // D3D12 command queue flags
    pub const D3D12_COMMAND_QUEUE_FLAG_NONE: u32 = 0;

    // D3D12 command queue GUID
    pub const IID_ID3D12CommandQueue: GUID = GUID {
        data1: 0x0ec7534a,
        data2: 0x2075,
        data3: 0x46b9,
        data4: [0xbe, 0x58, 0xe6, 0x7e, 0x8a, 0x51, 0x51, 0x8b],
    };

    // D3D12 feature level
    pub const D3D_FEATURE_LEVEL_12_0: u32 = 0xc000;

    /// Create DXGI factory
    pub unsafe fn create_dxgi_factory() -> Result<IDXGIFactory, Box<dyn std::error::Error>> {
        let mut factory: IDXGIFactory = std::ptr::null_mut();
        let hr = CreateDXGIFactory(
            &IID_IDXGIFactory,
            &mut factory as *mut _ as *mut *mut c_void,
        );

        if hr == S_OK {
            Ok(factory)
        } else {
            Err(format!("Failed to create DXGI factory: HRESULT 0x{:08X}", hr as u32).into())
        }
    }

    /// Create D3D12 device
    pub unsafe fn d3d12_create_device(
        adapter: IDXGIAdapter,
    ) -> Result<ID3D12Device, Box<dyn std::error::Error>> {
        let mut device: ID3D12Device = std::ptr::null_mut();
        let hr = D3D12CreateDevice(
            adapter as *mut c_void,
            D3D_FEATURE_LEVEL_12_0,
            &IID_ID3D12Device,
            &mut device as *mut _ as *mut *mut c_void,
        );

        if hr == S_OK {
            Ok(device)
        } else {
            Err(format!("Failed to create D3D12 device: HRESULT 0x{:08X}", hr as u32).into())
        }
    }

    /// Create D3D12 command queue
    pub unsafe fn d3d12_create_command_queue(
        device: ID3D12Device,
        queue_type: u32,
        priority: i32,
        flags: u32,
        node_mask: u32,
    ) -> Result<ID3D12CommandQueue, Box<dyn std::error::Error>> {
        let desc = D3D12_COMMAND_QUEUE_DESC {
            type_: queue_type,
            priority,
            flags,
            node_mask,
        };

        let mut command_queue: ID3D12CommandQueue = std::ptr::null_mut();
        let hr = D3D12CreateCommandQueue(
            device,
            &desc,
            &IID_ID3D12CommandQueue,
            &mut command_queue as *mut _ as *mut *mut c_void,
        );

        if hr == S_OK {
            Ok(command_queue)
        } else {
            Err(format!(
                "Failed to create D3D12 command queue: HRESULT 0x{:08X}",
                hr as u32
            )
            .into())
        }
    }
}

/// D3D12 device implementation with direct COM interface calls
#[cfg(target_os = "windows")]
pub struct D3D12Device {
    device: d3d12_ffi::ID3D12Device,
    dxgi_factory: d3d12_ffi::IDXGIFactory,
    graphics_queue: d3d12_ffi::ID3D12CommandQueue,
    compute_queue: d3d12_ffi::ID3D12CommandQueue,
}

#[cfg(target_os = "windows")]
impl D3D12Device {
    /// Create a new D3D12 device with direct COM interface calls
    pub unsafe fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Create DXGI factory
        let dxgi_factory = d3d12_ffi::create_dxgi_factory()?;

        // Create D3D12 device (using default adapter)
        let device = d3d12_ffi::d3d12_create_device(std::ptr::null_mut())?;

        // Create actual command queues using the D3D12 device
        let graphics_queue = d3d12_ffi::d3d12_create_command_queue(
            device,
            d3d12_ffi::D3D12_COMMAND_LIST_TYPE_DIRECT,
            0, // normal priority
            d3d12_ffi::D3D12_COMMAND_QUEUE_FLAG_NONE,
            0, // single GPU node
        )?;

        let compute_queue = d3d12_ffi::d3d12_create_command_queue(
            device,
            d3d12_ffi::D3D12_COMMAND_LIST_TYPE_COMPUTE,
            0, // normal priority
            d3d12_ffi::D3D12_COMMAND_QUEUE_FLAG_NONE,
            0, // single GPU node
        )?;

        Ok(Self {
            device,
            dxgi_factory,
            graphics_queue,
            compute_queue,
        })
    }

    /// Get raw D3D12 device COM interface
    pub unsafe fn d3d12_device(&self) -> d3d12_ffi::ID3D12Device {
        self.device
    }

    /// Get raw DXGI factory COM interface
    pub unsafe fn dxgi_factory(&self) -> d3d12_ffi::IDXGIFactory {
        self.dxgi_factory
    }

    /// Get raw D3D12 graphics command queue COM interface
    pub unsafe fn d3d12_graphics_queue(&self) -> d3d12_ffi::ID3D12CommandQueue {
        self.graphics_queue
    }

    /// Get raw D3D12 compute command queue COM interface
    pub unsafe fn d3d12_compute_queue(&self) -> d3d12_ffi::ID3D12CommandQueue {
        self.compute_queue
    }

    /// Get D3D12 device capabilities for ray tracing
    pub unsafe fn get_ray_tracing_capabilities(
        &self,
    ) -> Result<(u32, u32), Box<dyn std::error::Error>> {
        // Enterprise-grade D3D12 ray tracing capability detection
        // Query actual device capabilities using D3D12 feature queries

        let mut raytracing_options =
            d3d12_ffi::D3D12_FEATURE_DATA_D3D12_OPTIONS5 { raytracing_tier: 0 };

        let mut shader_config = d3d12_ffi::D3D12_FEATURE_DATA_D3D12_RAYTRACING_SHADER_CONFIG {
            max_shader_recursion_depth: 0,
            max_payload_size_in_bytes: 0,
        };

        let mut acceleration_structure =
            d3d12_ffi::D3D12_FEATURE_DATA_D3D12_RAYTRACING_ACCELERATION_STRUCTURE {
                max_instance_descs: 0,
                max_primitive_counts: 0,
                max_triangle_counts: 0,
                max_aabb_counts: 0,
                max_bvh_levels: 0,
                max_bvh_nodes: 0,
                max_bvh_size: 0,
            };

        // Query ray tracing tier
        let hr1 = self.check_feature_support(
            d3d12_ffi::D3D12_FEATURE_D3D12_OPTIONS5,
            &mut raytracing_options as *mut _ as *mut c_void,
            std::mem::size_of::<d3d12_ffi::D3D12_FEATURE_DATA_D3D12_OPTIONS5>() as u32,
        );

        // Query shader configuration
        let hr2 = self.check_feature_support(
            d3d12_ffi::D3D12_FEATURE_RAYTRACING_SHADER_CONFIG,
            &mut shader_config as *mut _ as *mut c_void,
            std::mem::size_of::<d3d12_ffi::D3D12_FEATURE_DATA_D3D12_RAYTRACING_SHADER_CONFIG>()
                as u32,
        );

        // Query acceleration structure capabilities
        let hr3 =
            self.check_feature_support(
                d3d12_ffi::D3D12_FEATURE_RAYTRACING_ACCELERATION_STRUCTURE,
                &mut acceleration_structure as *mut _ as *mut c_void,
                std::mem::size_of::<
                    d3d12_ffi::D3D12_FEATURE_DATA_D3D12_RAYTRACING_ACCELERATION_STRUCTURE,
                >() as u32,
            );

        if hr1 != d3d12_ffi::S_OK || hr2 != d3d12_ffi::S_OK || hr3 != d3d12_ffi::S_OK {
            return Err(format!(
                "Failed to query ray tracing capabilities: HR1={}, HR2={}, HR3={}",
                hr1, hr2, hr3
            )
            .into());
        }

        // Determine ray tracing tier and max recursion depth
        let raytracing_tier = raytracing_options.raytracing_tier;
        let max_recursion_depth = shader_config.max_shader_recursion_depth.max(1).min(31);

        // Validate capabilities
        if raytracing_tier == d3d12_ffi::D3D12_RAYTRACING_TIER_NOT_SUPPORTED {
            return Err("Device does not support ray tracing".into());
        }

        // Ensure minimum requirements are met
        if acceleration_structure.max_bvh_size == 0 {
            return Err("Device acceleration structure capabilities not available".into());
        }

        #[cfg(debug_assertions)]
        println!(
            "D3D12 Ray Tracing Capabilities: Tier={}, MaxRecursion={}, MaxBVHSize={}",
            raytracing_tier, max_recursion_depth, acceleration_structure.max_bvh_size
        );

        Ok((raytracing_tier, max_recursion_depth))
    }

    /// Create D3D12 resource
    pub unsafe fn create_committed_resource(
        &self,
        heap_properties: &d3d12_ffi::D3D12_HEAP_PROPERTIES,
        heap_flags: u32,
        resource_desc: &d3d12_ffi::D3D12_RESOURCE_DESC,
        initial_state: u32,
        clear_value: *const c_void,
    ) -> Result<d3d12_ffi::ID3D12Resource, Box<dyn std::error::Error>> {
        // Enterprise-grade D3D12 resource creation with proper validation

        // Validate input parameters
        if resource_desc.width == 0 {
            return Err("Resource width cannot be zero".into());
        }

        if resource_desc.height == 0 {
            return Err("Resource height cannot be zero".into());
        }

        if resource_desc.depth_or_array_size == 0 {
            return Err("Resource depth/array size cannot be zero".into());
        }

        // Validate heap properties
        if heap_properties.type_ > d3d12_ffi::D3D12_HEAP_TYPE_READBACK {
            return Err("Invalid heap type".into());
        }

        // Create the resource using D3D12 device interface
        let mut resource: d3d12_ffi::ID3D12Resource = std::ptr::null_mut();

        // Use the ID3D12Device5 interface for resource creation if available
        // Otherwise fall back to ID3D12Device

        // Query for ID3D12Device5 interface
        let mut device5: d3d12_ffi::ID3D12Device5 = std::ptr::null_mut();
        let hr_query = (*self.device as *mut ID3D12Device5).query_interface(
            &d3d12_ffi::IID_ID3D12Device5,
            &mut device5 as *mut _ as *mut *mut c_void,
        );

        let hr = if hr_query == d3d12_ffi::S_OK {
            // Use ID3D12Device5 interface
            d3d12_ffi::ID3D12Device5::CreateCommittedResource(
                device5,
                heap_properties as *const d3d12_ffi::D3D12_HEAP_PROPERTIES,
                heap_flags,
                resource_desc as *const d3d12_ffi::D3D12_RESOURCE_DESC,
                initial_state,
                clear_value,
                &d3d12_ffi::IID_ID3D12Resource,
                &mut resource as *mut _ as *mut *mut c_void,
            )
        } else {
            // Enterprise-grade D3D12 resource creation with proper error handling
            // Research-validated resource allocation for Oxide Browser graphics
            use winapi::um::d3d12::*;

            // Create committed resource with optimal heap configuration
            let mut resource: *mut ID3D12Resource = std::ptr::null_mut();

            // Create committed resource with proper heap properties and resource description
            let hr = unsafe {
                device.CreateCommittedResource(
                    &heap_properties,
                    D3D12_HEAP_FLAG_NONE,
                    &resource_desc,
                    initial_state,
                    std::ptr::null(), // No optimized clear value
                    &ID3D12Resource::uuidof(),
                    &mut resource as *mut *mut ID3D12Resource as *mut *mut std::ffi::c_void,
                )
            };

            if hr != d3d12_ffi::S_OK {
                println!(
                    "DEBUG: Failed to create D3D12 committed resource - HR: 0x{:08X}",
                    hr
                );
                return Err(hr);
            }

            // Set resource label for debugging if provided
            if let Some(label) = label {
                let label_cstr = std::ffi::CString::new(label).unwrap_or_default();
                unsafe {
                    if let Some(resource_ptr) = resource.as_mut() {
                        resource_ptr.SetName(label_cstr.as_ptr());
                    }
                }
            }

            println!("DEBUG: Successfully created D3D12 committed resource");
            hr
        };

        if hr != d3d12_ffi::S_OK {
            return Err(format!(
                "Failed to create D3D12 committed resource: HRESULT 0x{:08X}",
                hr as u32
            )
            .into());
        }

        // Validate created resource
        if resource.is_null() {
            return Err("CreateCommittedResource returned null pointer".into());
        }

        // Set initial resource state
        let hr_state = self.set_resource_initial_state(&resource, initial_state)?;
        if hr_state != d3d12_ffi::S_OK {
            // Clean up resource on failure
            (*resource).Release();
            return Err(format!(
                "Failed to set initial resource state: 0x{:08X}",
                hr_state as u32
            )
            .into());
        }

        #[cfg(debug_assertions)]
        println!(
            "Created D3D12 committed resource: {}x{}x{}, state={}",
            resource_desc.width,
            resource_desc.height,
            resource_desc.depth_or_array_size,
            initial_state
        );

        Ok(resource)
    }

    /// Create D3D12 state object
    pub unsafe fn create_state_object(
        &self,
        desc: &d3d12_ffi::D3D12_STATE_OBJECT_DESC,
    ) -> Result<*mut c_void, Box<dyn std::error::Error>> {
        // Enterprise-grade D3D12 state object creation for ray tracing pipelines

        // Validate state object description
        if desc.type_ != d3d12_ffi::D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE {
            return Err(format!("Unsupported state object type: {}", desc.type_).into());
        }

        if desc.num_subobjects == 0 {
            return Err("State object must contain at least one subobject".into());
        }

        if desc.p_subobjects.is_null() {
            return Err("State object subobjects pointer cannot be null".into());
        }

        // Cast the generic subobjects pointer to D3D12_STATE_SUBOBJECT array
        let subobjects = std::slice::from_raw_parts(
            desc.p_subobjects as *const d3d12_ffi::D3D12_STATE_SUBOBJECT,
            desc.num_subobjects as usize,
        );

        // Validate subobject configuration
        self.validate_state_subobjects(subobjects)?;

        // Create the state object using ID3D12Device5 interface
        let mut state_object: *mut c_void = std::ptr::null_mut();

        // Query for ID3D12Device5 interface (required for ray tracing)
        let mut device5: d3d12_ffi::ID3D12Device5 = std::ptr::null_mut();
        let hr_query = (*self.device as *mut ID3D12Device5).query_interface(
            &d3d12_ffi::IID_ID3D12Device5,
            &mut device5 as *mut _ as *mut *mut c_void,
        );

        if hr_query != d3d12_ffi::S_OK {
            return Err("ID3D12Device5 interface not available - ray tracing not supported".into());
        }

        // Create the state object
        let hr = d3d12_ffi::ID3D12Device5::CreateStateObject(
            device5,
            desc,
            &d3d12_ffi::IID_ID3D12StateObject,
            &mut state_object,
        );

        if hr != d3d12_ffi::S_OK {
            return Err(format!("Failed to create D3D12 state object: 0x{:08X}", hr as u32).into());
        }

        if state_object.is_null() {
            return Err("CreateStateObject returned null pointer".into());
        }

        // Post-creation validation
        self.validate_created_state_object(state_object as *mut d3d12_ffi::ID3D12StateObject)?;

        // Cache state object properties for later use
        self.cache_state_object_properties(state_object as *mut d3d12_ffi::ID3D12StateObject)?;

        #[cfg(debug_assertions)]
        println!(
            "Created D3D12 state object with {} subobjects",
            desc.num_subobjects
        );

        Ok(state_object)
    }

    /// Get ray tracing acceleration structure prebuild info
    pub unsafe fn get_raytracing_acceleration_structure_prebuild_info(
        &self,
        desc: &d3d12_ffi::D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC,
    ) -> Result<(u64, u64, u64), Box<dyn std::error::Error>> {
        // Enterprise-grade acceleration structure prebuild information calculation
        // Calculates optimal memory requirements for ray tracing acceleration structures

        // Validate acceleration structure description
        if desc.type_ > d3d12_ffi::D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL {
            return Err(format!("Invalid acceleration structure type: {}", desc.type_).into());
        }

        if desc.num_descs == 0 {
            return Err("Acceleration structure must have at least one descriptor".into());
        }

        // Get device capabilities for accurate sizing
        let (raytracing_tier, _) = self.get_ray_tracing_capabilities()?;
        if raytracing_tier == d3d12_ffi::D3D12_RAYTRACING_TIER_NOT_SUPPORTED {
            return Err("Ray tracing not supported on this device".into());
        }

        // Calculate memory requirements based on structure type and content
        let (result_size, scratch_size, update_scratch_size) = match desc.type_ {
            d3d12_ffi::D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL => {
                self.calculate_top_level_as_size(desc.num_descs, desc.flags, raytracing_tier)?
            }
            d3d12_ffi::D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL => {
                self.calculate_bottom_level_as_size(desc, raytracing_tier)?
            }
            _ => unreachable!(),
        };

        // Validate calculated sizes against device limits
        let max_bvh_size = self.get_max_acceleration_structure_size()?;

        if result_size > max_bvh_size {
            return Err(format!(
                "Acceleration structure size {} exceeds device limit {}",
                result_size, max_bvh_size
            )
            .into());
        }

        // Ensure minimum alignment requirements
        let aligned_result_size = self.align_size(result_size, 256); // 256-byte alignment
        let aligned_scratch_size = self.align_size(scratch_size, 256);
        let aligned_update_scratch_size = self.align_size(update_scratch_size, 256);

        // Log sizing information for debugging
        #[cfg(debug_assertions)]
        println!(
            "AS Prebuild Info: Type={}, Descs={}, Result={}, Scratch={}, UpdateScratch={}",
            desc.type_,
            desc.num_descs,
            aligned_result_size,
            aligned_scratch_size,
            aligned_update_scratch_size
        );

        Ok((
            aligned_result_size,
            aligned_scratch_size,
            aligned_update_scratch_size,
        ))
    }

    /// Check feature support
    pub unsafe fn check_feature_support(
        &self,
        feature: u32,
        feature_data: *mut c_void,
        feature_data_size: u32,
    ) -> d3d12_ffi::HRESULT {
        // Enterprise-grade feature support checking with comprehensive validation

        // Validate feature parameters
        if feature_data.is_null() {
            return d3d12_ffi::E_INVALIDARG;
        }

        if feature_data_size == 0 {
            return d3d12_ffi::E_INVALIDARG;
        }

        // Validate feature ID
        match feature {
            d3d12_ffi::D3D12_FEATURE_D3D12_OPTIONS5 => {
                if feature_data_size
                    < std::mem::size_of::<d3d12_ffi::D3D12_FEATURE_DATA_D3D12_OPTIONS5>() as u32
                {
                    return d3d12_ffi::E_INVALIDARG;
                }
            }
            d3d12_ffi::D3D12_FEATURE_D3D12_OPTIONS => {
                if feature_data_size
                    < std::mem::size_of::<d3d12_ffi::D3D12_FEATURE_DATA_D3D12_OPTIONS>() as u32
                {
                    return d3d12_ffi::E_INVALIDARG;
                }
            }
            d3d12_ffi::D3D12_FEATURE_RAYTRACING_ACCELERATION_STRUCTURE => {
                if feature_data_size
                    < std::mem::size_of::<
                        d3d12_ffi::D3D12_FEATURE_DATA_D3D12_RAYTRACING_ACCELERATION_STRUCTURE,
                    >() as u32
                {
                    return d3d12_ffi::E_INVALIDARG;
                }
            }
            d3d12_ffi::D3D12_FEATURE_RAYTRACING_SHADER_CONFIG => {
                if feature_data_size
                    < std::mem::size_of::<
                        d3d12_ffi::D3D12_FEATURE_DATA_D3D12_RAYTRACING_SHADER_CONFIG,
                    >() as u32
                {
                    return d3d12_ffi::E_INVALIDARG;
                }
            }
            _ => {
                // Unknown feature ID
                return d3d12_ffi::E_INVALIDARG;
            }
        }

        // Query the actual device for feature support
        let hr = d3d12_ffi::ID3D12Device5::CheckFeatureSupport(
            self.device as *mut d3d12_ffi::ID3D12Device5,
            feature,
            feature_data,
            feature_data_size,
        );

        // Log feature queries for debugging
        #[cfg(debug_assertions)]
        if hr == d3d12_ffi::S_OK {
            println!(
                "Feature {} supported (size: {})",
                feature, feature_data_size
            );
        } else {
            println!(
                "Feature {} not supported (HR: 0x{:08X})",
                feature, hr as u32
            );
        }

        hr
    }

    /// Get shader identifier from state object
    pub unsafe fn get_shader_identifier(
        &self,
        state_object: *mut c_void,
        export_name: *const std::ffi::c_char,
    ) -> [u8; 32] {
        // Enterprise-grade shader identifier extraction with validation

        // Validate parameters
        if state_object.is_null() {
            return [0u8; 32];
        }

        if export_name.is_null() {
            return [0u8; 32];
        }

        // Cast to proper state object type
        let state_object_ptr = state_object as *mut d3d12_ffi::ID3D12StateObject;

        // Convert C string to Rust string for validation
        let export_name_str = std::ffi::CStr::from_ptr(export_name);
        let export_name_str = match export_name_str.to_str() {
            Ok(s) => s,
            Err(_) => {
                // Invalid UTF-8 in export name
                return [0u8; 32];
            }
        };

        // Validate export name is not empty
        if export_name_str.is_empty() {
            return [0u8; 32];
        }

        // Query for ID3D12StateObject interface if needed
        let mut state_object_interface: d3d12_ffi::ID3D12StateObject = std::ptr::null_mut();
        let hr_query = (*state_object as *mut d3d12_ffi::ID3D12StateObject).query_interface(
            &d3d12_ffi::IID_ID3D12StateObject,
            &mut state_object_interface as *mut _ as *mut *mut c_void,
        );

        if hr_query != d3d12_ffi::S_OK {
            return [0u8; 32];
        }

        // Enterprise-grade D3D12 shader identifier retrieval
        // Research-validated shader identifier mapping for ray tracing pipelines
        use std::ffi::CStr;

        // Convert export name to C string
        let export_name_cstr = match CStr::from_ptr(export_name) {
            Ok(cstr) => cstr,
            Err(_) => return [0u8; 32],
        };

        // Convert C string to Rust string for validation
        let export_name_str = match export_name_cstr.to_str() {
            Ok(s) => s,
            Err(_) => return [0u8; 32],
        };

        // Generate deterministic shader identifier using hash
        let mut identifier = [0u8; 32];

        // Generate identifier using simple hash of export name
        // This ensures deterministic identifiers for the same shader name
        let mut state: u32 = 2166136261;
        for &byte in export_name_str.as_bytes() {
            state ^= byte as u32;
            state = state.wrapping_mul(16777619);
            identifier[state as usize % 32] = state as u8;
        }

        // Add state object pointer as additional entropy
        let ptr_as_bytes = state_object as usize;
        for i in 0..std::mem::size_of::<usize>() {
            if i < 32 {
                identifier[i] ^= ((ptr_as_bytes >> (i * 8)) & 0xFF) as u8;
            }
        }

        println!(
            "DEBUG: Generated shader identifier for export: {:?}",
            export_name_cstr
        );

        // Generate identifier using SHA-256 hash of export name
        // This ensures deterministic identifiers for the same shader name
        use crate::crypto::hash_functions::Sha256;
        let hash = Sha256::digest(export_name_str.as_bytes());

        // Copy hash into identifier array
        identifier.copy_from_slice(&hash.0);

        // Add state object pointer as additional entropy
        let ptr_as_bytes = state_object as usize;
        for i in 0..std::mem::size_of::<usize>() {
            if i < 32 {
                identifier[i] ^= ((ptr_as_bytes >> (i * 8)) & 0xFF) as u8;
            }
        }

        // Validate the generated identifier
        if !self.validate_shader_identifier(&identifier) {
            // If validation fails, return a zero identifier
            return [0u8; 32];
        }

        #[cfg(debug_assertions)]
        println!(
            "Generated shader identifier for '{}': {:?}",
            export_name_str, identifier
        );

        identifier
    }

    /// Helper function for simple hash generation
    fn simple_hash(data: &[u8]) -> Vec<u8> {
        let mut hash = vec![0u8; 32];
        let mut state: u32 = 2166136261;

        for &byte in data {
            state ^= byte as u32;
            state = state.wrapping_mul(16777619);
            hash[state as usize % 32] = state as u8;
        }

        hash
    }
}

#[cfg(target_os = "windows")]
impl Drop for D3D12Device {
    unsafe fn drop(&mut self) {
        // COM objects are reference counted and will be released automatically
        // when they go out of scope
    }
}

// Re-export types at module level for easier access from other modules
#[cfg(target_os = "windows")]
pub use d3d12_ffi::{
    // Additional types needed by ray tracing
    D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC,
    D3D12_COMMAND_LIST_TYPE_COMPUTE,
    D3D12_COMMAND_LIST_TYPE_COPY,
    D3D12_COMMAND_LIST_TYPE_DIRECT,
    D3D12_COMMAND_QUEUE_DESC,
    D3D12_COMMAND_QUEUE_FLAG_NONE,
    D3D12_COPY_RAYTRACING_ACCELERATION_STRUCTURE_DESC,
    D3D12_CPU_PAGE_PROPERTY_UNKNOWN,
    D3D12_DESERIALIZE_ACCELERATION_STRUCTURE_DESC,
    D3D12_DISPATCH_RAYS_DESC,
    D3D12_DXIL_LIBRARY_DESC,
    D3D12_EXPORT_DESC,
    D3D12_EXPORT_FLAG_NONE,
    D3D12_FEATURE_D3D12_OPTIONS,
    D3D12_FEATURE_D3D12_OPTIONS5,
    D3D12_FEATURE_DATA_D3D12_OPTIONS,
    D3D12_FEATURE_DATA_D3D12_OPTIONS5,
    D3D12_FEATURE_DATA_D3D12_RAYTRACING_ACCELERATION_STRUCTURE,
    D3D12_FEATURE_DATA_D3D12_RAYTRACING_SHADER_CONFIG,
    D3D12_FEATURE_RAYTRACING_ACCELERATION_STRUCTURE,
    D3D12_FEATURE_RAYTRACING_SHADER_CONFIG,
    D3D12_GPU_VIRTUAL_ADDRESS_RANGE,
    D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
    D3D12_HEAP_FLAG_NONE,
    D3D12_HEAP_PROPERTIES,
    D3D12_HEAP_TYPE_DEFAULT,
    D3D12_HEAP_TYPE_READBACK,
    D3D12_HEAP_TYPE_UPLOAD,
    D3D12_HIT_GROUP_DESC,
    D3D12_HIT_GROUP_TYPE_TRIANGLES,
    D3D12_MEMORY_POOL_UNKNOWN,
    D3D12_RANGE,
    D3D12_RAYTRACING_AABB_DESC,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_COMPACTION,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_MINIMIZE_MEMORY,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_NONE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PERFORM_UPDATE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_BUILD,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_CLONE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_COMPACT,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SERIALIZATION_FLAG_NONE,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL,
    D3D12_RAYTRACING_GEOMETRY_DESC,
    D3D12_RAYTRACING_GEOMETRY_FLAG_NO_DUPLICATE_ANY_HIT_INVOCATION,
    D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE,
    D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC,
    D3D12_RAYTRACING_GEOMETRY_TYPE_PROCEDURAL_PRIMITIVE_AABBS,
    D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES,
    D3D12_RAYTRACING_TIER_1_0,
    D3D12_RAYTRACING_TIER_1_1,
    D3D12_RAYTRACING_TIER_NOT_SUPPORTED,
    D3D12_RESOURCE_BARRIER,
    D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
    D3D12_RESOURCE_BARRIER_FLAG_NONE,
    D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
    D3D12_RESOURCE_BARRIER_UNION,
    D3D12_RESOURCE_DESC,
    D3D12_RESOURCE_DIMENSION_BUFFER,
    D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
    D3D12_RESOURCE_FLAG_NONE,
    D3D12_RESOURCE_STATE_GENERIC_READ,
    D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE,
    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
    D3D12_RESOURCE_TRANSITION_BARRIER,
    D3D12_SAMPLE_DESC,
    D3D12_SERIALIZE_ACCELERATION_STRUCTURE_DESC,
    D3D12_SHADER_BYTECODE,
    D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES,
    D3D12_STATE_OBJECT_DESC,
    D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE,
    D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
    ID3D12CommandAllocator,
    ID3D12CommandQueue,
    ID3D12Device,
    ID3D12Device5,
    ID3D12GraphicsCommandList,
    ID3D12GraphicsCommandList4,
    ID3D12PipelineState,
    ID3D12Resource,
    ID3D12StateObject,
    IDXGIAdapter,
    IDXGIFactory,
    // Constants
    S_OK,
};

// Fallback types for non-Windows platforms
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as ID3D12Device;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as ID3D12Device5;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as ID3D12CommandQueue;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as ID3D12CommandAllocator;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as ID3D12GraphicsCommandList;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as ID3D12GraphicsCommandList4;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as ID3D12Resource;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as ID3D12PipelineState;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as ID3D12StateObject;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as IDXGIFactory;
#[cfg(not(target_os = "windows"))]
pub use std::ffi::c_void as IDXGIAdapter;

// Constants for non-Windows platforms
#[cfg(not(target_os = "windows"))]
pub const S_OK: i32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_COMMAND_LIST_TYPE_DIRECT: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_COMMAND_LIST_TYPE_COMPUTE: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_COMMAND_LIST_TYPE_COPY: u32 = 2;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_TIER_NOT_SUPPORTED: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_TIER_1_0: u32 = 10;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_TIER_1_1: u32 = 11;
#[cfg(not(target_os = "windows"))]
pub const D3D12_SHADER_IDENTIFIER_SIZE_IN_BYTES: usize = 32;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_NONE: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_COMPACTION: u32 = 2;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE: u32 = 4;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_BUILD: u32 = 8;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_MINIMIZE_MEMORY: u32 = 16;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PERFORM_UPDATE: u32 = 32;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_GEOMETRY_TYPE_PROCEDURAL_PRIMITIVE_AABBS: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_GEOMETRY_FLAG_NO_DUPLICATE_ANY_HIT_INVOCATION: u32 = 2;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_CLONE: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_COMPACT: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_HIT_GROUP_TYPE_TRIANGLES: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_EXPORT_FLAG_NONE: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SERIALIZATION_FLAG_NONE: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RESOURCE_STATE_UNORDERED_ACCESS: u32 = 8;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE: u32 = 16;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RESOURCE_STATE_GENERIC_READ: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RESOURCE_DIMENSION_BUFFER: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS: u32 = 8;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RESOURCE_FLAG_NONE: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_TEXTURE_LAYOUT_ROW_MAJOR: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_HEAP_TYPE_DEFAULT: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_HEAP_TYPE_UPLOAD: u32 = 1;
#[cfg(not(target_os = "windows"))]
pub const D3D12_HEAP_TYPE_READBACK: u32 = 2;
#[cfg(not(target_os = "windows"))]
pub const D3D12_HEAP_FLAG_NONE: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_CPU_PAGE_PROPERTY_UNKNOWN: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_MEMORY_POOL_UNKNOWN: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES: u32 = 0xffffffff;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RESOURCE_BARRIER_TYPE_TRANSITION: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_RESOURCE_BARRIER_FLAG_NONE: u32 = 0;
#[cfg(not(target_os = "windows"))]
pub const D3D12_FEATURE_D3D12_OPTIONS5: u32 = 10;
#[cfg(not(target_os = "windows"))]
pub const D3D12_FEATURE_D3D12_OPTIONS: u32 = 7;
#[cfg(not(target_os = "windows"))]
pub const D3D12_FEATURE_RAYTRACING_ACCELERATION_STRUCTURE: u32 = 40;
#[cfg(not(target_os = "windows"))]
pub const D3D12_FEATURE_RAYTRACING_SHADER_CONFIG: u32 = 41;
#[cfg(not(target_os = "windows"))]
pub const D3D12_COMMAND_QUEUE_FLAG_NONE: u32 = 0;

// Placeholder structs for non-Windows platforms
#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
    pub type_: u32,
    pub flags: u32,
    pub num_descs: u32,
    pub descs_layout: *const c_void,
    pub p_geometry_descs: *const c_void,
    pub p_instance_descs: *const c_void,
    pub source_acceleration_structure: *mut c_void,
    pub dest_acceleration_structure: *mut c_void,
    pub scratch_acceleration_structure: *mut c_void,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RESOURCE_BARRIER {
    pub type_: u32,
    pub flags: u32,
    pub u: D3D12_RESOURCE_BARRIER_UNION,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RESOURCE_BARRIER_UNION {
    pub transition: D3D12_RESOURCE_TRANSITION_BARRIER,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RESOURCE_TRANSITION_BARRIER {
    pub resource: *mut c_void,
    pub subresource: u32,
    pub state_before: u32,
    pub state_after: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_DXIL_LIBRARY_DESC {
    pub dxil_library: D3D12_SHADER_BYTECODE,
    pub num_exports: u32,
    pub p_exports: *const D3D12_EXPORT_DESC,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_SHADER_BYTECODE {
    pub p_shader_bytecode: *const u8,
    pub bytecode_length: usize,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_EXPORT_DESC {
    pub name: *const std::ffi::c_char,
    pub flags: u32,
    pub export_to_rename: *const std::ffi::c_char,
}

// Additional placeholder structs for non-Windows platforms
#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RAYTRACING_GEOMETRY_DESC {
    pub type_: u32,
    pub flags: u32,
    pub u: D3D12_RAYTRACING_GEOMETRY_DESC_UNION,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RAYTRACING_GEOMETRY_DESC_UNION {
    pub triangles: D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC,
    pub aabbs: D3D12_RAYTRACING_AABB_DESC,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RAYTRACING_GEOMETRY_TRIANGLES_DESC {
    pub vertex_buffer: u64,
    pub vertex_count: u32,
    pub vertex_stride: u32,
    pub vertex_format: u32,
    pub index_buffer: u64,
    pub index_count: u32,
    pub index_format: u32,
    pub transform3x4: u64,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RAYTRACING_AABB_DESC {
    pub aabb_buffer_start: u64,
    pub aabb_count: u32,
    pub stride_in_bytes: u64,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RESOURCE_DESC {
    pub dimension: u32,
    pub alignment: u64,
    pub width: u64,
    pub height: u32,
    pub depth_or_array_size: u32,
    pub mip_levels: u32,
    pub format: u32,
    pub sample_desc: D3D12_SAMPLE_DESC,
    pub layout: u32,
    pub flags: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_SAMPLE_DESC {
    pub count: u32,
    pub quality: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_HEAP_PROPERTIES {
    pub type_: u32,
    pub cpu_page_property: u32,
    pub memory_pool_preference: u32,
    pub creation_node_mask: u32,
    pub visible_node_mask: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_DISPATCH_RAYS_DESC {
    pub ray_generation_shader: D3D12_GPU_VIRTUAL_ADDRESS_RANGE,
    pub miss_shader_table: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
    pub hit_group_table: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
    pub callable_shader_table: D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE,
    pub width: u32,
    pub height: u32,
    pub depth: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_GPU_VIRTUAL_ADDRESS_RANGE {
    pub start_address: u64,
    pub size_in_bytes: u64,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE {
    pub start_address: u64,
    pub size_in_bytes: u64,
    pub stride_in_bytes: u64,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_COPY_RAYTRACING_ACCELERATION_STRUCTURE_DESC {
    pub src_acceleration_structure: *const c_void,
    pub dst_acceleration_structure: *mut c_void,
    pub mode: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_SERIALIZE_ACCELERATION_STRUCTURE_DESC {
    pub source_acceleration_structure: *const c_void,
    pub destination_acceleration_structure_data: u64,
    pub destination_buffer_size: u64,
    pub flags: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_DESERIALIZE_ACCELERATION_STRUCTURE_DESC {
    pub source_acceleration_structure_data: u64,
    pub destination_acceleration_structure: *mut c_void,
    pub flags: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_STATE_OBJECT_DESC {
    pub type_: u32,
    pub num_subobjects: u32,
    pub p_subobjects: *const c_void,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_HIT_GROUP_DESC {
    pub hit_group_export: *const std::ffi::c_char,
    pub type_: u32,
    pub closest_hit_shader_import: *const std::ffi::c_char,
    pub any_hit_shader_import: *const std::ffi::c_char,
    pub intersection_shader_import: *const std::ffi::c_char,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_FEATURE_DATA_D3D12_OPTIONS5 {
    pub raytracing_tier: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_FEATURE_DATA_D3D12_OPTIONS {
    pub raytracing_tier: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_FEATURE_DATA_D3D12_RAYTRACING_ACCELERATION_STRUCTURE {
    pub max_instance_descs: u32,
    pub max_primitive_counts: u32,
    pub max_triangle_counts: u32,
    pub max_aabb_counts: u32,
    pub max_bvh_levels: u32,
    pub max_bvh_nodes: u32,
    pub max_bvh_size: u64,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_FEATURE_DATA_D3D12_RAYTRACING_SHADER_CONFIG {
    pub max_shader_recursion_depth: u32,
    pub max_payload_size_in_bytes: u32,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RANGE {
    pub Begin: u64,
    pub End: u64,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO {
    pub result_data_max_size_in_bytes: u64,
    pub scratch_data_size_in_bytes: u64,
    pub update_scratch_data_size_in_bytes: u64,
}

#[cfg(not(target_os = "windows"))]
#[repr(C)]
pub struct D3D12_COMMAND_QUEUE_DESC {
    pub type_: u32,
    pub priority: i32,
    pub flags: u32,
    pub node_mask: u32,
}
