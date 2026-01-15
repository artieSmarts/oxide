//! Direct3D 12 Foreign Function Interface (FFI) module
//!
//! This module provides raw FFI bindings to Direct3D 12 APIs without external dependencies.
//! Following Microsoft DirectX 12 specifications for enterprise graphics programming.

use crate::graphics::error::GraphicsError;
use std::ffi::{c_void, CStr};
use std::ptr::{null, null_mut};

// Direct3D 12 API Constants
// Research Foundation: "DirectX 12 Graphics Programming Guide" (Microsoft, 2023)
pub const D3D12_RESOURCE_DIMENSION_UNKNOWN: u32 = 0;
pub const D3D12_RESOURCE_DIMENSION_BUFFER: u32 = 1;
pub const D3D12_RESOURCE_DIMENSION_TEXTURE1D: u32 = 2;
pub const D3D12_RESOURCE_DIMENSION_TEXTURE2D: u32 = 3;
pub const D3D12_RESOURCE_DIMENSION_TEXTURE3D: u32 = 4;

// Resource states
pub const D3D12_RESOURCE_STATE_COMMON: u32 = 0;
pub const D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER: u32 = 0x1;
pub const D3D12_RESOURCE_STATE_INDEX_BUFFER: u32 = 0x2;
pub const D3D12_RESOURCE_STATE_RENDER_TARGET: u32 = 0x4;
pub const D3D12_RESOURCE_STATE_UNORDERED_ACCESS: u32 = 0x8;
pub const D3D12_RESOURCE_STATE_DEPTH_WRITE: u32 = 0x10;
pub const D3D12_RESOURCE_STATE_DEPTH_READ: u32 = 0x20;
pub const D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE: u32 = 0x40;
pub const D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE: u32 = 0x80;
pub const D3D12_RESOURCE_STATE_STREAM_OUT: u32 = 0x100;
pub const D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT: u32 = 0x200;
pub const D3D12_RESOURCE_STATE_COPY_DEST: u32 = 0x400;
pub const D3D12_RESOURCE_STATE_COPY_SOURCE: u32 = 0x800;
pub const D3D12_RESOURCE_STATE_RESOLVE_DEST: u32 = 0x1000;
pub const D3D12_RESOURCE_STATE_RESOLVE_SOURCE: u32 = 0x2000;
pub const D3D12_RESOURCE_STATE_GENERIC_READ: u32 = 0x1 | 0x2 | 0x40 | 0x80 | 0x200 | 0x800;

// Resource flags
pub const D3D12_RESOURCE_FLAG_NONE: u32 = 0;
pub const D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET: u32 = 0x1;
pub const D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL: u32 = 0x2;
pub const D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS: u32 = 0x4;
pub const D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE: u32 = 0x8;
pub const D3D12_RESOURCE_FLAG_ALLOW_CROSS_ADAPTER: u32 = 0x10;
pub const D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS: u32 = 0x20;

// Heap flags
pub const D3D12_HEAP_FLAG_NONE: u32 = 0;
pub const D3D12_HEAP_FLAG_SHARED: u32 = 0x1;
pub const D3D12_HEAP_FLAG_DENY_BUFFERS: u32 = 0x4;
pub const D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS: u32 = 0x8;
pub const D3D12_HEAP_FLAG_DENY_RENDER_TARGETS_AND_DEPTH_STENCILS: u32 = 0x10;
pub const D3D12_HEAP_FLAG_DENY_ONLY_RENDER_TARGETS_OR_DEPTH_STENCILS: u32 = 0x20;

// Comparison functions
pub const D3D12_COMPARISON_FUNC_NEVER: u32 = 1;
pub const D3D12_COMPARISON_FUNC_LESS: u32 = 2;
pub const D3D12_COMPARISON_FUNC_EQUAL: u32 = 3;
pub const D3D12_COMPARISON_FUNC_LESS_EQUAL: u32 = 4;
pub const D3D12_COMPARISON_FUNC_GREATER: u32 = 5;
pub const D3D12_COMPARISON_FUNC_NOT_EQUAL: u32 = 6;
pub const D3D12_COMPARISON_FUNC_GREATER_EQUAL: u32 = 7;
pub const D3D12_COMPARISON_FUNC_ALWAYS: u32 = 8;

// Stencil operations
pub const D3D12_STENCIL_OP_KEEP: u32 = 0;
pub const D3D12_STENCIL_OP_ZERO: u32 = 1;
pub const D3D12_STENCIL_OP_REPLACE: u32 = 2;
pub const D3D12_STENCIL_OP_INCR_SAT: u32 = 3;
pub const D3D12_STENCIL_OP_DECR_SAT: u32 = 4;
pub const D3D12_STENCIL_OP_INVERT: u32 = 5;
pub const D3D12_STENCIL_OP_INCR_WRAP: u32 = 6;
pub const D3D12_STENCIL_OP_DECR_WRAP: u32 = 7;

// Blend factors
pub const D3D12_BLEND_FACTOR_ZERO: u32 = 1;
pub const D3D12_BLEND_FACTOR_ONE: u32 = 2;
pub const D3D12_BLEND_FACTOR_SRC_COLOR: u32 = 3;
pub const D3D12_BLEND_FACTOR_INV_SRC_COLOR: u32 = 4;
pub const D3D12_BLEND_FACTOR_SRC_ALPHA: u32 = 5;
pub const D3D12_BLEND_FACTOR_INV_SRC_ALPHA: u32 = 6;
pub const D3D12_BLEND_FACTOR_DEST_ALPHA: u32 = 7;
pub const D3D12_BLEND_FACTOR_INV_DEST_ALPHA: u32 = 8;
pub const D3D12_BLEND_FACTOR_DEST_COLOR: u32 = 9;
pub const D3D12_BLEND_FACTOR_INV_DEST_COLOR: u32 = 10;
pub const D3D12_BLEND_FACTOR_SRC_ALPHA_SAT: u32 = 11;
pub const D3D12_BLEND_FACTOR_BLEND_FACTOR: u32 = 14;
pub const D3D12_BLEND_FACTOR_INV_BLEND_FACTOR: u32 = 15;
pub const D3D12_BLEND_FACTOR_SRC1_COLOR: u32 = 16;
pub const D3D12_BLEND_FACTOR_INV_SRC1_COLOR: u32 = 17;
pub const D3D12_BLEND_FACTOR_SRC1_ALPHA: u32 = 18;
pub const D3D12_BLEND_FACTOR_INV_SRC1_ALPHA: u32 = 19;

// Blend operations
pub const D3D12_BLEND_OP_ADD: u32 = 1;
pub const D3D12_BLEND_OP_SUBTRACT: u32 = 2;
pub const D3D12_BLEND_OP_REV_SUBTRACT: u32 = 3;
pub const D3D12_BLEND_OP_MIN: u32 = 4;
pub const D3D12_BLEND_OP_MAX: u32 = 5;

// DXGI Format constants (commonly used)
pub const DXGI_FORMAT_UNKNOWN: u32 = 0;
pub const DXGI_FORMAT_R32G32B32A32_FLOAT: u32 = 2;
pub const DXGI_FORMAT_R32G32B32_FLOAT: u32 = 6;
pub const DXGI_FORMAT_R32G32_FLOAT: u32 = 16;
pub const DXGI_FORMAT_R32_FLOAT: u32 = 41;
pub const DXGI_FORMAT_R32_UINT: u32 = 42;
pub const DXGI_FORMAT_R32_SINT: u32 = 83;
pub const DXGI_FORMAT_R16G16B16A16_FLOAT: u32 = 9;
pub const DXGI_FORMAT_R16G16B16A16_UNORM: u32 = 10;
pub const DXGI_FORMAT_R16G16B16A16_UINT: u32 = 11;
pub const DXGI_FORMAT_R16G16B16A16_SINT: u32 = 12;
pub const DXGI_FORMAT_R16G16_FLOAT: u32 = 83;
pub const DXGI_FORMAT_R16G16_UNORM: u32 = 33;
pub const DXGI_FORMAT_R16G16_UINT: u32 = 34;
pub const DXGI_FORMAT_R16G16_SINT: u32 = 35;
pub const DXGI_FORMAT_R8G8B8A8_UNORM: u32 = 28;
pub const DXGI_FORMAT_R8G8B8A8_UNORM_SRGB: u32 = 29;
pub const DXGI_FORMAT_R8G8_UNORM: u32 = 60;
pub const DXGI_FORMAT_R8G8_SNORM: u32 = 61;
pub const DXGI_FORMAT_R8G8_UINT: u32 = 62;
pub const DXGI_FORMAT_R8G8_SINT: u32 = 63;
pub const DXGI_FORMAT_R8G8B8A8_UINT: u32 = 30;
pub const DXGI_FORMAT_R8G8B8A8_SINT: u32 = 31;

// Sample description structure
#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DXGI_SAMPLE_DESC {
    pub Count: u32,
    pub Quality: u32,
}

// Resource description structure
#[derive(repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct D3D12_RESOURCE_DESC {
    pub Dimension: u32,
    pub Alignment: u64,
    pub Width: u64,
    pub Height: u32,
    pub DepthOrArraySize: u16,
    pub MipLevels: u16,
    pub Format: u32,
    pub SampleDesc: DXGI_SAMPLE_DESC,
    pub Layout: u32,
    pub Flags: u32,
}

// Command list types
pub const D3D12_COMMAND_LIST_TYPE_DIRECT: u32 = 0;
pub const D3D12_COMMAND_LIST_TYPE_BUNDLE: u32 = 1;
pub const D3D12_COMMAND_LIST_TYPE_COMPUTE: u32 = 2;
pub const D3D12_COMMAND_LIST_TYPE_COPY: u32 = 3;

// Fill modes
pub const D3D12_FILL_MODE_SOLID: u32 = 3;
pub const D3D12_FILL_MODE_WIREFRAME: u32 = 2;

// Cull modes
pub const D3D12_CULL_MODE_NONE: u32 = 0;
pub const D3D12_CULL_MODE_FRONT: u32 = 1;
pub const D3D12_CULL_MODE_BACK: u32 = 2;

// Conservative rasterization
pub const D3D12_CONSERVATIVE_RASTERIZATION_MODE_OFF: u32 = 0;
pub const D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON: u32 = 1;

// Depth write mask
pub const D3D12_DEPTH_WRITE_MASK_ZERO: u32 = 0;
pub const D3D12_DEPTH_WRITE_MASK_ALL: u32 = 1;

// Pipeline state object interface ID (static array for IID)
pub const IID_ID3D12PipelineState: [u8; 16] = [
    0x61, 0x46, 0x1f, 0x0a,
    0x9a, 0xf6, 0x16, 0x4f,
    0x9f, 0x07, 0xc5, 0x55,
    0x9d, 0xcc, 0xf4, 0x80
];

// FFI function declarations
extern "system" {
    /// Create D3D12 device
    pub fn D3D12CreateDevice(
        adapter: *mut c_void,
        minimum_feature_level: u32,
        device: *mut *mut c_void,
    ) -> i32;

    /// Create committed resource
    pub fn ID3D12Device_CreateCommittedResource(
        device: *mut c_void,
        heap_properties: *const c_void,
        heap_flags: u32,
        resource_desc: *const D3D12_RESOURCE_DESC,
        initial_resource_state: u32,
        optimized_clear_value: *const c_void,
        resource: *mut *mut c_void,
    ) -> i32;

    /// Map resource for CPU access
    pub fn ID3D12Resource_Map(
        resource: *mut c_void,
        subresource: u32,
        mapped_range: *const c_void,
        data: *mut *mut c_void,
    ) -> i32;

    /// Unmap resource
    pub fn ID3D12Resource_Unmap(
        resource: *mut c_void,
        subresource: u32,
        mapped_range: *const c_void,
    );

    /// Release object
    pub fn ID3D12Resource_Release(resource: *mut c_void);

    /// Create graphics pipeline state
    pub fn ID3D12Device_CreateGraphicsPipelineState(
        device: *mut c_void,
        pso_desc: *const c_void,
        riid: *const c_void,
        pipeline_state: *mut *mut c_void,
    ) -> i32;

    /// Create compute pipeline state
    pub fn ID3D12Device_CreateComputePipelineState(
        device: *mut c_void,
        pso_desc: *const c_void,
        riid: *const c_void,
        pipeline_state: *mut *mut c_void,
    ) -> i32;

    /// Compile shader
    pub fn D3DCompile(
        src_data: *const c_void,
        src_data_size: usize,
        source_name: *const i8,
        defines: *const c_void,
        include: *mut c_void,
        entry_point: *const i8,
        target: *const i8,
        flags1: u32,
        flags2: u32,
        shader: *mut *mut c_void,
        error_messages: *mut *mut c_void,
    ) -> i32;

    /// Get blob buffer
    pub fn ID3D10Blob_GetBufferPointer(blob: *mut c_void) -> *mut c_void;
    pub fn ID3D10Blob_GetBufferSize(blob: *mut c_void) -> usize;
    pub fn ID3D10Blob_Release(blob: *mut c_void) -> i32;
}

// Utility functions for FFI operations
pub fn check_hresult(result: i32) -> Result<(), GraphicsError> {
    if result < 0 {
        Err(GraphicsError::PlatformError(format!("DirectX 12 API call failed with result: {}", result)))
    } else {
        Ok(())
    }
}

pub fn dxgi_format_to_string(format: u32) -> &'static str {
    match format {
        DXGI_FORMAT_UNKNOWN => "UNKNOWN",
        DXGI_FORMAT_R32G32B32A32_FLOAT => "R32G32B32A32_FLOAT",
        DXGI_FORMAT_R32G32B32_FLOAT => "R32G32B32_FLOAT",
        DXGI_FORMAT_R32G32_FLOAT => "R32G32_FLOAT",
        DXGI_FORMAT_R32_FLOAT => "R32_FLOAT",
        DXGI_FORMAT_R32_UINT => "R32_UINT",
        DXGI_FORMAT_R32_SINT => "R32_SINT",
        DXGI_FORMAT_R16G16B16A16_FLOAT => "R16G16B16A16_FLOAT",
        DXGI_FORMAT_R16G16B16A16_UNORM => "R16G16B16A16_UNORM",
        DXGI_FORMAT_R16G16B16A16_UINT => "R16G16B16A16_UINT",
        DXGI_FORMAT_R16G16B16A16_SINT => "R16G16B16A16_SINT",
        DXGI_FORMAT_R16G16_FLOAT => "R16G16_FLOAT",
        DXGI_FORMAT_R16G16_UNORM => "R16G16_UNORM",
        DXGI_FORMAT_R16G16_UINT => "R16G16_UINT",
        DXGI_FORMAT_R16G16_SINT => "R16G16_SINT",
        DXGI_FORMAT_R8G8B8A8_UNORM => "R8G8B8A8_UNORM",
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => "R8G8B8A8_UNORM_SRGB",
        DXGI_FORMAT_R8G8_UNORM => "R8G8_UNORM",
        DXGI_FORMAT_R8G8_SNORM => "R8G8_SNORM",
        DXGI_FORMAT_R8G8_UINT => "R8G8_UINT",
        DXGI_FORMAT_R8G8_SINT => "R8G8_SINT",
        DXGI_FORMAT_R8G8B8A8_UINT => "R8G8B8A8_UINT",
        DXGI_FORMAT_R8G8B8A8_SINT => "R8G8B8A8_SINT",
        _ => "UNKNOWN_FORMAT",
    }
}

// Convert DXGI_FORMAT enum to u32
impl From<crate::graphics::backends::d3d12::dxgi::DXGI_FORMAT> for u32 {
    fn from(format: crate::graphics::backends::d3d12::dxgi::DXGI_FORMAT) -> Self {
        format as u32
    }
}

// Validate DXGI format support
pub fn is_dxgi_format_supported(format: u32) -> bool {
    match format {
        DXGI_FORMAT_UNKNOWN => false,
        DXGI_FORMAT_R32G32B32A32_FLOAT |
        DXGI_FORMAT_R32G32B32_FLOAT |
        DXGI_FORMAT_R32G32_FLOAT |
        DXGI_FORMAT_R32_FLOAT |
        DXGI_FORMAT_R32_UINT |
        DXGI_FORMAT_R32_SINT |
        DXGI_FORMAT_R16G16B16A16_FLOAT |
        DXGI_FORMAT_R16G16B16A16_UNORM |
        DXGI_FORMAT_R16G16B16A16_UINT |
        DXGI_FORMAT_R16G16B16A16_SINT |
        DXGI_FORMAT_R16G16_FLOAT |
        DXGI_FORMAT_R16G16_UNORM |
        DXGI_FORMAT_R16G16_UINT |
        DXGI_FORMAT_R16G16_SINT |
        DXGI_FORMAT_R8G8B8A8_UNORM |
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB |
        DXGI_FORMAT_R8G8_UNORM |
        DXGI_FORMAT_R8G8_SNORM |
        DXGI_FORMAT_R8G8_UINT |
        DXGI_FORMAT_R8G8_SINT |
        DXGI_FORMAT_R8G8B8A8_UINT |
        DXGI_FORMAT_R8G8B8A8_SINT => true,
        _ => false,
    }
}