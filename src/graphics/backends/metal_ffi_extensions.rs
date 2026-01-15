//! Additional Metal FFI bindings for ray tracing support

#[cfg(target_os = "macos")]
pub mod metal_ffi_extensions {
    use std::ffi::{c_char, c_void};
    use super::metal_ffi::*;

    // Additional Metal types and structs for ray tracing
    pub type MTLResourceDescriptor = *mut c_void;
    pub type MTLAccelerationStructureDescriptor = *mut c_void;
    pub type MTLAccelerationStructureTriangleGeometryDescriptor = *mut c_void;
    pub type MTLAccelerationStructureBoundingBoxGeometryDescriptor = *mut c_void;
    pub type MTLAccelerationStructure = *mut c_void;
    pub type MTLAccelerationStructureCommandEncoder = *mut c_void;
    pub type MTLAccelerationStructureType = u32;
    pub type MTLAttributeFormat = u32;
    pub type MTLIndexType = u32;
    pub type MTLStorageMode = u32;
    pub type MTLCacheMode = u32;
    pub type MTLResourceOptions = u32;
    pub type MTLResourceHazardTrackingMode = u32;
    pub type MTLCompileOptions = *mut c_void;
    pub type MTLOptimizationLevel = u32;
    pub type MTLGPUFamily = u32;
    pub type NSRange = *mut c_void;

    // Constants
    pub const MTLAccelerationStructureTypeBottomLevel: MTLAccelerationStructureType = 0;
    pub const MTLAccelerationStructureTypeInstance: MTLAccelerationStructureType = 1;
    pub const MTLAttributeFormatFloat3: MTLAttributeFormat = 3001;
    pub const MTLAttributeFormatFloat4: MTLAttributeFormat = 3002;
    pub const MTLIndexTypeUInt32: MTLIndexType = 10;
    pub const MTLStorageModeShared: MTLStorageMode = 0;
    pub const MTLStorageModePrivate: MTLStorageMode = 2;
    pub const MTLStorageModeManaged: MTLStorageMode = 1;
    pub const MTLStorageModeMemoryless: MTLStorageMode = 3;
    pub const MTLCacheModeDefaultCache: MTLCacheMode = 0;
    pub const MTLResourceOptionsStorageModePrivate: MTLResourceOptions = 0b10;
    pub const MTLResourceOptionsHazardTrackingModeUntracked: MTLResourceOptions = 0b1000;
    pub const MTLGPUFamilyMetal3: MTLGPUFamily = 6001;
    pub const MTLOptimizationLevelSize: MTLOptimizationLevel = 2;

    // Additional selectors for ray tracing
    pub unsafe fn sel_new_buffer_with_descriptor() -> *const c_void {
        unsafe { sel_registerName(b"newBufferWithDescriptor:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_length() -> *const c_void {
        unsafe { sel_registerName(b"setLength:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_resource_options() -> *const c_void {
        unsafe { sel_registerName(b"setResourceOptions:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_new_library_with_source() -> *const c_void {
        unsafe { sel_registerName(b"newLibraryWithSource:options:error:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_get_function() -> *const c_void {
        unsafe { sel_registerName(b"getFunction:error:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_function_names() -> *const c_void {
        unsafe { sel_registerName(b"functionNames\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_new_command_buffer() -> *const c_void {
        unsafe { sel_registerName(b"newCommandBuffer\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_new_acceleration_structure_command_encoder() -> *const c_void {
        unsafe { sel_registerName(b"newAccelerationStructureCommandEncoder\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_build_acceleration_structure() -> *const c_void {
        unsafe { sel_registerName(b"buildAccelerationStructure:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_scratch_buffer() -> *const c_void {
        unsafe { sel_registerName(b"setScratchBuffer:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_end_encoding() -> *const c_void {
        unsafe { sel_registerName(b"endEncoding\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_commit() -> *const c_void {
        unsafe { sel_registerName(b"commit\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_wait_until_completed() -> *const c_void {
        unsafe { sel_registerName(b"waitUntilCompleted\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_supports_family() -> *const c_void {
        unsafe { sel_registerName(b"supportsFamily:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_acceleration_structure_type() -> *const c_void {
        unsafe { sel_registerName(b"accelerationStructureType\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_size() -> *const c_void {
        unsafe { sel_registerName(b"size\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_contents() -> *const c_void {
        unsafe { sel_registerName(b"contents\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_did_modify_range() -> *const c_void {
        unsafe { sel_registerName(b"didModifyRange:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_storage_mode() -> *const c_void {
        unsafe { sel_registerName(b"storageMode\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_new_library_with_source_options_error() -> *const c_void {
        unsafe { sel_registerName(b"newLibraryWithSource:options:error:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_fast_math() -> *const c_void {
        unsafe { sel_registerName(b"setFastMath:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_optimization_level() -> *const c_void {
        unsafe { sel_registerName(b"setOptimizationLevel:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_new_buffer_with_source_options_error() -> *const c_void {
        unsafe { sel_registerName(b"newBufferWithSource:options:error:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_new_default_library() -> *const c_void {
        unsafe { sel_registerName(b"newDefaultLibrary\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_add_completed_handler() -> *const c_void {
        unsafe { sel_registerName(b"addCompletedHandler:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_synchronize_resource() -> *const c_void {
        unsafe { sel_registerName(b"synchronizeResource:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_copy_from_buffer() -> *const c_void {
        unsafe { sel_registerName(b"copyFromBuffer:sourceOffset:toBuffer:destinationOffset:size:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_vertex_buffer() -> *const c_void {
        unsafe { sel_registerName(b"setVertexBuffer:offset:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_vertex_stride() -> *const c_void {
        unsafe { sel_registerName(b"setVertexStride:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_triangle_count() -> *const c_void {
        unsafe { sel_registerName(b"setTriangleCount:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_vertex_format() -> *const c_void {
        unsafe { sel_registerName(b"setVertexFormat:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_index_buffer() -> *const c_void {
        unsafe { sel_registerName(b"setIndexBuffer:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_index_type() -> *const c_void {
        unsafe { sel_registerName(b"setIndexType:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_add_geometry_descriptor() -> *const c_void {
        unsafe { sel_registerName(b"addGeometryDescriptor:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_bounding_box_buffer() -> *const c_void {
        unsafe { sel_registerName(b"setBoundingBoxBuffer:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_bounding_box_stride() -> *const c_void {
        unsafe { sel_registerName(b"setBoundingBoxStride:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_bounding_box_count() -> *const c_void {
        unsafe { sel_registerName(b"setBoundingBoxCount:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_refit_acceleration_structure() -> *const c_void {
        unsafe { sel_registerName(b"refitAccelerationStructure:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_copy_acceleration_structure() -> *const c_void {
        unsafe { sel_registerName(b"copyAccelerationStructure:toAccelerationStructure:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_compact_acceleration_structure() -> *const c_void {
        unsafe { sel_registerName(b"compactAccelerationStructure:toAccelerationStructure:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_serialize_acceleration_structure() -> *const c_void {
        unsafe { sel_registerName(b"serializeAccelerationStructure:toBuffer:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_deserialize_acceleration_structure() -> *const c_void {
        unsafe { sel_registerName(b"deserializeAccelerationStructure:fromBuffer:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_ray_generation_shader_function() -> *const c_void {
        unsafe { sel_registerName(b"setRayGenerationShaderFunction:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_miss_shader_function() -> *const c_void {
        unsafe { sel_registerName(b"setMissShaderFunction:index:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_intersection_shader_function() -> *const c_void {
        unsafe { sel_registerName(b"setIntersectionShaderFunction:index:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_closest_hit_shader_function() -> *const c_void {
        unsafe { sel_registerName(b"setClosestHitShaderFunction:index:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_any_hit_shader_function() -> *const c_void {
        unsafe { sel_registerName(b"setAnyHitShaderFunction:index:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_ray_tracing_width() -> *const c_void {
        unsafe { sel_registerName(b"setRayTracingWidth:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_ray_tracing_height() -> *const c_void {
        unsafe { sel_registerName(b"setRayTracingHeight:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_ray_tracing_depth() -> *const c_void {
        unsafe { sel_registerName(b"setRayTracingDepth:\0".as_ptr() as *const c_char) }
    }

    pub unsafe fn sel_set_ray_tracing_ray_count() -> *const c_void {
        unsafe { sel_registerName(b"setRayTracingRayCount:\0".as_ptr() as *const c_char) }
    }

    // Device wrapper struct for ray tracing
    #[derive(Debug, Clone)]
    pub struct Device {
        device: MTLDevice,
    }

    impl Device {
        pub unsafe fn system_default() -> Option<Self> {
            let device = MTLCreateSystemDefaultDevice();
            if device.is_null() {
                None
            } else {
                Some(Self { device })
            }
        }

        pub fn create_system_default_device() -> Option<Self> {
            unsafe { Self::system_default() }
        }

        pub unsafe fn new_buffer_with_length(&self, length: usize, options: MTLResourceOptions) -> Option<MTLBuffer> {
            let buffer = newBufferWithLength(self.device, length, options);
            if buffer.is_null() {
                None
            } else {
                Some(buffer)
            }
        }

        pub unsafe fn new_library_with_source(&self, source: &str, options: &MTLCompileOptions) -> Result<MTLLibrary, Box<dyn std::error::Error>> {
            let source_cstr = std::ffi::CString::new(source)?;
            let selector = sel_new_library_with_source_options_error();
            let library = objc_msgSend(self.device as *mut c_void, selector, source_cstr.as_ptr(), options as *const c_void, std::ptr::null_mut());
            if library.is_null() {
                Err("Failed to create Metal library".into())
            } else {
                Ok(library)
            }
        }

        pub fn new_command_queue(&self) -> Option<MTLCommandQueue> {
            unsafe {
                let queue = newCommandQueue(self.device);
                if queue.is_null() {
                    None
                } else {
                    Some(queue)
                }
            }
        }

        pub unsafe fn new_buffer(&self, descriptor: &MTLResourceDescriptor) -> Option<MTLBuffer> {
            let selector = sel_new_buffer_with_descriptor();
            let buffer = objc_msgSend(self.device as *mut c_void, selector, descriptor as *const c_void);
            if buffer.is_null() {
                None
            } else {
                Some(buffer)
            }
        }

        pub unsafe fn new_default_library(&self) -> Option<MTLLibrary> {
            let selector = sel_new_default_library();
            let library = objc_msgSend(self.device as *mut c_void, selector);
            if library.is_null() {
                None
            } else {
                Some(library)
            }
        }

        pub fn supports_family(&self, family: MTLGPUFamily) -> bool {
            unsafe {
                let selector = sel_supports_family();
                objc_msgSend(self.device as *mut c_void, selector, family) != 0
            }
        }

        pub fn as_raw(&self) -> MTLDevice {
            self.device
        }
    }

    // Compile options wrapper
    #[derive(Debug)]
    pub struct MTLCompileOptionsWrapper {
        options: MTLCompileOptions,
    }

    impl MTLCompileOptionsWrapper {
        pub fn new() -> Self {
            unsafe {
                let options_class = objc_getClass("MTLCompileOptions".as_ptr() as *const c_char);
                let selector = sel_registerName(b"new\0".as_ptr() as *const c_char);
                let options = objc_msgSend(options_class as *mut c_void, selector) as MTLCompileOptions;
                Self { options }
            }
        }

        pub fn set_fast_math(&self, fast_math: bool) {
            unsafe {
                let selector = sel_set_fast_math();
                objc_msgSend(self.options as *mut c_void, selector, if fast_math { 1 } else { 0 });
            }
        }

        pub fn set_optimization_level(&self, level: MTLOptimizationLevel) {
            unsafe {
                let selector = sel_set_optimization_level();
                objc_msgSend(self.options as *mut c_void, selector, level);
            }
        }

        pub fn as_raw(&self) -> MTLCompileOptions {
            self.options
        }
    }

    // Resource descriptor for buffers
    #[derive(Debug)]
    pub struct MTLResourceDescriptorWrapper {
        descriptor: MTLResourceDescriptor,
    }

    impl MTLResourceDescriptorWrapper {
        pub fn buffer() -> Self {
            unsafe {
                let descriptor_class = objc_getClass("MTLBufferDescriptor".as_ptr() as *const c_char);
                let selector = sel_registerName(b"descriptor\0".as_ptr() as *const c_char);
                let descriptor = objc_msgSend(descriptor_class as *mut c_void, selector) as MTLResourceDescriptor;
                Self { descriptor }
            }
        }

        pub fn set_length(&self, length: u64) {
            unsafe {
                let selector = sel_set_length();
                objc_msgSend(self.descriptor as *mut c_void, selector, length);
            }
        }

        pub fn set_resource_options(&self, options: MTLResourceOptions) {
            unsafe {
                let selector = sel_set_resource_options();
                objc_msgSend(self.descriptor as *mut c_void, selector, options);
            }
        }

        pub fn as_raw(&self) -> MTLResourceDescriptor {
            self.descriptor
        }
    }

    // Helper functions for creating wrappers
    impl MTLCompileOptionsWrapper {
        pub fn as_ptr(&self) -> *const c_void {
            self.options as *const c_void
        }
    }

    impl MTLResourceDescriptorWrapper {
        pub fn as_ptr(&self) -> *const c_void {
            self.descriptor as *const c_void
        }
    }
}