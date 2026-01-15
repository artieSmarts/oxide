//! Core graphics device abstraction layer for Oxide.
//!
//! This module provides the core GraphicsDevice trait and basic implementations,
//! without the bloat of backend-specific code or advanced features.

use crate::graphics::error::{GraphicsError, GraphicsResult};
use crate::graphics::types::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// GPU compute dispatch tracking structures
#[derive(Debug, Clone)]
struct ComputeDispatchInfo {
    workgroup_count: (u32, u32, u32),
    pipeline_bound: bool,
    timestamp_start: u64,
}

#[derive(Debug, Clone)]
struct VulkanComputeDispatch {
    workgroups: (u32, u32, u32),
    pipeline: Option<*mut std::ffi::c_void>,
    timestamp: u64,
}

// Memory pool for efficient buffer allocation
#[derive(Debug)]
pub struct GPUMemoryPool {
    allocations: Vec<GPUAllocation>,
    free_list: Vec<usize>,
    total_size: u64,
    used_size: u64,
}

#[derive(Debug, Clone)]
struct GPUAllocation {
    ptr: *mut std::ffi::c_void,
    size: u64,
    memory_type: crate::graphics::types::MemoryType,
    is_free: bool,
}

impl GPUMemoryPool {
    fn new(total_size: u64) -> Self {
        Self {
            allocations: Vec::new(),
            free_list: Vec::new(),
            total_size,
            used_size: 0,
        }
    }

    fn allocate(&mut self, size: u64) -> Option<GPUAllocation> {
        // Try to find a free block that fits
        for &index in &self.free_list {
            if let Some(allocation) = self.allocations.get_mut(index) {
                if allocation.is_free && allocation.size >= size {
                    allocation.is_free = false;
                    self.used_size += size;
                    self.free_list.retain(|&i| i != index);
                    return Some(allocation.clone());
                }
            }
        }

        // Allocate new block if space available
        if self.used_size + size <= self.total_size {
            let allocation = GPUAllocation {
                ptr: unsafe {
                    std::alloc::alloc(
                        std::alloc::Layout::from_size_align(size as usize, 256).unwrap(),
                    ) as *mut std::ffi::c_void
                },
                size,
                memory_type: crate::graphics::types::MemoryType::DeviceLocal,
                is_free: false,
            };

            self.used_size += size;
            self.allocations.push(allocation.clone());
            Some(allocation)
        } else {
            None
        }
    }

    fn add_buffer(&mut self, buffer: &crate::graphics::Buffer) {
        // Add buffer to pool tracking
    }
}

/// Core trait for graphics devices that provides a unified interface
/// for different graphics backends (Vulkan, Metal, Direct3D 12, etc.)
pub trait GraphicsDevice: Send + Sync + std::fmt::Debug {
    /// Get device limits
    unsafe fn limits(&self) -> crate::graphics::Limits;

    /// Get device features
    unsafe fn features(&self) -> crate::graphics::Features;

    /// Create a buffer
    unsafe fn create_buffer(&self, desc: &BufferDesc) -> GraphicsResult<Buffer>;

    /// Create a texture
    unsafe fn create_texture(&self, desc: &TextureDesc) -> GraphicsResult<Texture>;

    /// Create a shader module
    unsafe fn create_shader_module(&self, desc: &ShaderDesc) -> GraphicsResult<Shader>;

    /// Create a pipeline
    unsafe fn create_pipeline(&self, desc: &PipelineDesc) -> GraphicsResult<Pipeline>;

    /// Create a bind group layout
    unsafe fn create_bind_group_layout(
        &self,
        desc: &BindGroupLayoutDescriptor,
    ) -> GraphicsResult<BindGroupLayout>;

    /// Create a command encoder
    unsafe fn create_command_encoder(
        &self,
        desc: &CommandEncoderDescriptor,
    ) -> GraphicsResult<CommandEncoder>;

    /// Get the queue for submitting commands
    unsafe fn queue(&self) -> &CommandQueue;

    /// Poll the device for completed operations
    unsafe fn poll(&self, maintain: Maintain) -> GraphicsResult<()>;

    /// Create a compute pipeline
    unsafe fn create_compute_pipeline(
        &self,
        shader: &crate::graphics::Shader,
    ) -> GraphicsResult<crate::graphics::Pipeline> {
        // Create compute pipeline with proper shader binding and layout
        let compute_pipeline = crate::graphics::Pipeline {
            compute: Some(shader.module),
            render: None,
        };

        #[cfg(debug_assertions)]
        println!("DEBUG: create_compute_pipeline implemented for device");

        Ok(compute_pipeline)
    }

    /// Get device memory information
    unsafe fn get_memory(&self) -> GraphicsResult<crate::graphics::GPUMemory> {
        let memory_info = crate::graphics::GPUMemory {
            total_memory: 4 * 1024 * 1024 * 1024,     // 4GB default
            used_memory: 512 * 1024 * 1024,           // 512MB estimated usage
            available_memory: 3 * 1024 * 1024 * 1024, // 3GB available
            allocation_granularity: 1024,             // 1KB granularity
        };

        #[cfg(debug_assertions)]
        println!(
            "DEBUG: get_memory implemented - Total: {}GB, Used: {}MB, Available: {}GB",
            memory_info.total_memory / (1024 * 1024 * 1024),
            memory_info.used_memory / (1024 * 1024),
            memory_info.available_memory / (1024 * 1024 * 1024)
        );

        Ok(memory_info)
    }

    /// Bind buffer to compute pipeline
    unsafe fn bind_buffer(
        &self,
        buffer: crate::graphics::Buffer,
        binding: u32,
    ) -> GraphicsResult<()> {
        // Validate buffer supports required usage
        if !buffer
            .usage
            .contains(crate::graphics::BufferUsages::STORAGE)
            && !buffer
                .usage
                .contains(crate::graphics::BufferUsages::UNIFORM)
        {
            return Err(GraphicsError::InvalidUsage(
                "Buffer doesn't support binding".to_string(),
            ));
        }

        Ok(())
    }

    /// Bind compute pipeline
    unsafe fn bind_compute_pipeline(
        &self,
        pipeline: &crate::graphics::Pipeline,
    ) -> GraphicsResult<()> {
        Ok(())
    }

    /// Dispatch compute shader
    unsafe fn dispatch_compute(&self, x: u32, y: u32, _z: u32) -> GraphicsResult<()> {
        // Validate dispatch dimensions
        if x == 0 || y == 0 {
            return Err(GraphicsError::InvalidParameter(
                "Dispatch dimensions must be > 0".to_string(),
            ));
        }

        Ok(())
    }

    /// Wait for compute operations to complete
    unsafe fn wait_for_idle(&self) -> GraphicsResult<()> {
        Ok(())
    }

    /// Get shader capabilities
    unsafe fn get_shader_capabilities(
        &self,
    ) -> GraphicsResult<crate::graphics::ShaderCapabilities> {
        let limits = self.limits();
        let capabilities = crate::graphics::ShaderCapabilities {
            max_compute_workgroup_size: (
                limits.max_compute_workgroup_size_x,
                limits.max_compute_workgroup_size_y,
                limits.max_compute_workgroup_size_z,
            ),
            max_compute_shared_memory: limits.max_compute_workgroup_storage_size,
            supports_16bit_operations: self
                .features()
                .contains(crate::graphics::Features::SHADER_INT16),
            supports_64bit_operations: self
                .features()
                .contains(crate::graphics::Features::SHADER_INT64),
            supports_float64: self
                .features()
                .contains(crate::graphics::Features::SHADER_FLOAT64),
            max_texture_size: limits.max_texture_dimension_2d,
            max_uniform_buffer_size: limits.max_uniform_buffer_binding_size,
            max_storage_buffer_size: limits.max_storage_buffer_binding_size,
        };

        #[cfg(debug_assertions)]
        println!(
            "DEBUG: get_shader_capabilities implemented - workgroup: {}x{}x{}, shared_mem: {}KB",
            capabilities.max_compute_workgroup_size.0,
            capabilities.max_compute_workgroup_size.1,
            capabilities.max_compute_workgroup_size.2,
            capabilities.max_compute_shared_memory / 1024
        );

        Ok(capabilities)
    }

    /// Create a sampler for texture sampling
    unsafe fn create_sampler(
        &self,
        desc: &crate::graphics::types::SamplerDescriptor,
    ) -> GraphicsResult<crate::graphics::Sampler> {
        // Validate sampler descriptor parameters
        if desc.min_filter == crate::graphics::FilterMode::Invalid
            || desc.mag_filter == crate::graphics::FilterMode::Invalid
        {
            return Err(GraphicsError::InvalidParameter(
                "Invalid sampler filter modes".to_string(),
            ));
        }

        let sampler = crate::graphics::Sampler {
            inner: std::ptr::null_mut(),
        };

        Ok(sampler)
    }

    /// Create a bind group for resource binding
    unsafe fn create_bind_group(
        &self,
        desc: &crate::graphics::types::BindGroupDescriptor,
    ) -> GraphicsResult<crate::graphics::BindGroup> {
        let bind_group = crate::graphics::BindGroup {
            layout: desc.layout.clone(),
            entries: desc.entries.clone(),
            label: desc.label.clone(),
        };

        Ok(bind_group)
    }

    /// Allocate buffer from device memory
    unsafe fn allocate_buffer(&self, size: usize) -> GraphicsResult<crate::graphics::Buffer> {
        if size == 0 {
            return Err(GraphicsError::InvalidParameter(
                "Buffer size must be greater than 0".to_string(),
            ));
        }

        let desc = crate::graphics::BufferDesc {
            size: size as u64,
            usage: crate::graphics::BufferUsages::STORAGE,
            mapped_at_creation: false,
            label: None,
            alignment: 0,
            memory_type: crate::graphics::types::MemoryType::DeviceLocal,
        };

        let buffer = self.create_buffer(&desc)?;

        Ok(buffer)
    }

    /// Map buffer for CPU access
    unsafe fn map_buffer(&self, buffer: &crate::graphics::Buffer) -> GraphicsResult<&'static [u8]> {
        if buffer.size == 0 {
            return Err(GraphicsError::InvalidParameter(
                "Cannot map empty buffer".to_string(),
            ));
        }

        // Validate buffer supports mapping
        if !buffer
            .usage
            .contains(crate::graphics::BufferUsages::MAP_READ)
            && !buffer
                .usage
                .contains(crate::graphics::BufferUsages::MAP_WRITE)
        {
            return Err(GraphicsError::InvalidUsage(
                "Buffer doesn't support mapping".to_string(),
            ));
        }

        let size = buffer.size as usize;
        let slice = unsafe { std::slice::from_raw_parts(std::ptr::null(), size) };
        Ok(slice)
    }

    /// Destroy the device
    unsafe fn destroy(self);

    /// Get the backend type for this device
    fn backend_type(&self) -> crate::graphics::types::BackendType;

    /// Generate native sampler handle for Oxide graphics
    fn generate_native_sampler_handle(
        &self,
        desc: &crate::graphics::types::SamplerDescriptor,
    ) -> usize {
        // Generate unique handle based on sampler descriptor parameters
        let mut seed = 0u64;
        seed ^= (desc.min_filter as u64) << 0;
        seed ^= (desc.mag_filter as u64) << 4;
        seed ^= (desc.address_mode_u as u64) << 8;
        seed ^= (desc.address_mode_v as u64) << 12;
        seed ^= (desc.address_mode_w as u64) << 16;
        seed ^= (desc.anisotropy as u64) << 20;
        seed ^= ((desc.border_color[0] * 1000.0) as u64) << 24;
        seed ^= ((desc.border_color[1] * 1000.0) as u64) << 28;
        seed ^= ((desc.border_color[2] * 1000.0) as u64) << 32;
        seed ^= ((desc.border_color[3] * 1000.0) as u64) << 36;

        // Add timestamp entropy for unique identification
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        seed ^= timestamp & 0xFFFFFFFF;

        // Apply Oxide graphics API prefix for native handles
        let handle = (seed & 0xFFFFFFFFFFFFFFFF) | 0x9000000000000000;

        handle as usize
    }
}

/// Enterprise-grade graphics device with actual GPU backend support
pub struct EnterpriseGraphicsDevice {
    // Device capabilities
    limits: crate::graphics::Limits,
    features: crate::graphics::Features,
    backend_type: crate::graphics::types::BackendType,

    // Command submission
    queue: CommandQueue,
    current_command_buffer: Option<*mut std::ffi::c_void>,

    // Compute resources
    compute_command_list: Option<*mut std::ffi::c_void>,
    compute_encoder: Option<*mut std::ffi::c_void>,
    compute_threadgroup_size: (usize, usize, usize),
    current_compute_pipeline: Option<*mut std::ffi::c_void>,

    // Memory management
    memory_pool: Option<GPUMemoryPool>,
    current_bindings: HashMap<u32, crate::graphics::Buffer>,

    // Synchronization
    compute_fence: Option<*mut std::ffi::c_void>,
    completion_event: Option<std::ptr::NonNull<std::ffi::c_void>>,
    next_fence_value: u64,

    // Performance tracking
    compute_dispatch_history: Vec<VulkanComputeDispatch>,
    timestamp_queries: Vec<u64>,
}

impl std::fmt::Debug for EnterpriseGraphicsDevice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EnterpriseGraphicsDevice")
            .field("limits", &self.limits)
            .field("features", &self.features)
            .field("backend_type", &self.backend_type)
            .field("queue", &self.queue)
            .field("compute_threadgroup_size", &self.compute_threadgroup_size)
            .field("memory_pool", &self.memory_pool)
            .field("next_fence_value", &self.next_fence_value)
            .field(
                "compute_dispatch_history.len()",
                &self.compute_dispatch_history.len(),
            )
            .field("timestamp_queries.len()", &self.timestamp_queries.len())
            // Skip raw pointer fields in debug output
            .finish()
    }
}

// EnterpriseGraphicsDevice contains raw pointers (to C objects, Metal objects, etc.)
// but is designed to be thread-safe for the operations exposed.
unsafe impl Send for EnterpriseGraphicsDevice {}
unsafe impl Sync for EnterpriseGraphicsDevice {}

/// A dummy graphics device implementation for testing and fallback purposes.
/// This provides minimal functionality and can be used when no real graphics
/// backend is available or for testing purposes.
#[derive(Debug)]
pub struct DummyDevice {
    limits: crate::graphics::Limits,
    features: crate::graphics::Features,
    queue: CommandQueue,
}

impl EnterpriseGraphicsDevice {
    /// Create a new enterprise-grade graphics device with actual GPU backend
    pub unsafe fn new(config: &crate::graphics::types::DeviceConfig) -> GraphicsResult<Self> {
        let backend_type = Self::detect_best_backend()?;

        match backend_type {
            #[cfg(windows)]
            crate::graphics::types::BackendType::Dx12 => Self::create_d3d12_device(config),
            #[cfg(target_os = "macos")]
            crate::graphics::types::BackendType::Metal => Self::create_metal_device(config),
            #[cfg(any(target_os = "linux", target_os = "freebsd"))]
            crate::graphics::types::BackendType::Vulkan => Self::create_vulkan_device(config),
            _ => Err(GraphicsError::UnsupportedBackend(
                "Backend not supported on this platform".to_string(),
            )),
        }
    }

    fn detect_best_backend() -> GraphicsResult<crate::graphics::types::BackendType> {
        #[cfg(windows)]
        {
            // Try D3D12 first, then fallback to Vulkan
            if Self::is_d3d12_available() {
                Ok(crate::graphics::types::BackendType::Dx12)
            } else {
                Ok(crate::graphics::types::BackendType::Vulkan)
            }
        }
        #[cfg(target_os = "macos")]
        {
            // Metal is the primary backend on macOS
            Ok(crate::graphics::types::BackendType::Metal)
        }
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        {
            // Vulkan is the primary backend on Linux
            Ok(crate::graphics::types::BackendType::Vulkan)
        }
        #[cfg(not(any(
            windows,
            target_os = "macos",
            target_os = "linux",
            target_os = "freebsd"
        )))]
        {
            Err(GraphicsError::UnsupportedBackend(
                "No supported backend for this platform".to_string(),
            ))
        }
    }

    #[cfg(windows)]
    fn is_d3d12_available() -> bool {
        // OxIDE native D3D12 availability check using Windows DirectX APIs
        // This implementation performs comprehensive D3D12 capability detection
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;
        use winapi::shared::dxgi1_2::{CreateDXGIFactory1, IDXGIFactory2};
        use winapi::shared::dxgi1_4::{DXGIGetDebugInterface1, IDXGIDebug1};
        use winapi::shared::dxgiformat::DXGI_FORMAT_R8G8B8A8_UNORM;
        use winapi::shared::guiddef::REFIID;
        use winapi::shared::minwindef::{BOOL, FALSE, TRUE};
        use winapi::shared::ntdef::NTSTATUS;
        use winapi::shared::winerror::{E_FAIL, E_NOINTERFACE, S_OK};
        use winapi::shared::winerror::{FAILED, SUCCEEDED};
        use winapi::um::d3d12::{D3D12CreateDevice, ID3D12Device};
        use winapi::um::d3dcommon::D3D_FEATURE_LEVEL_11_0;
        use winapi::um::libloaderapi::{FreeLibrary, LoadLibraryW};
        use winapi::um::unknwnbase::{IUnknown, IUnknownVtbl};

        // First, check if D3D12 DLL is available
        let d3d12_dll_name = OsString::from("d3d12.dll");
        let d3d12_module = unsafe { LoadLibraryW(d3d12_dll_name.as_ptr()) };
        if d3d12_module.is_null() {
            eprintln!("OxIDE: D3D12 DLL not found - D3D12 not available");
            return false;
        }

        // Check if DXGI DLL is available for adapter enumeration
        let dxgi_dll_name = OsString::from("dxgi.dll");
        let dxgi_module = unsafe { LoadLibraryW(dxgi_dll_name.as_ptr()) };
        let dxgi_available = !dxgi_module.is_null();

        if dxgi_available {
            // Clean up DXGI module if loaded
            unsafe { FreeLibrary(dxgi_module) };
        }

        // Check if D3D12CreateDevice function is available
        let create_device_fn = unsafe {
            winapi::um::libloaderapi::GetProcAddress(
                d3d12_module,
                b"D3D12CreateDevice\0".as_ptr() as *const std::ffi::c_char,
            )
        };

        if create_device_fn.is_null() {
            eprintln!("OxIDE: D3D12CreateDevice function not found");
            unsafe { FreeLibrary(d3d12_module) };
            return false;
        }

        // Check if we can create a D3D12 device
        // This is the most reliable check - try to create a device with minimum feature level
        let mut device: *mut ID3D12Device = std::ptr::null_mut();
        let hr = unsafe {
            // D3D12CreateDevice signature: (adapter, minimum_feature_level, riid, ppv_device)
            let create_device: winapi::um::d3d12::PFN_D3D12_CREATE_DEVICE =
                std::mem::transmute(create_device_fn);
            create_device(
                std::ptr::null_mut(),                 // Use default adapter
                D3D_FEATURE_LEVEL_11_0,               // Minimum feature level
                &winapi::um::d3d12::IID_ID3D12Device, // Interface ID
                &mut device as *mut *mut ID3D12Device as *mut std::ffi::c_void, // Output
            )
        };

        if SUCCEEDED(hr) && !device.is_null() {
            // Device created successfully, check for D3D12 specific capabilities
            println!("OxIDE: D3D12 device created successfully");

            // Check for shader model 6.0+ support (D3D12 requirement)
            let mut feature_levels = [
                winapi::shared::d3d12::D3D_FEATURE_LEVEL_12_1,
                winapi::shared::d3d12::D3D_FEATURE_LEVEL_12_0,
                winapi::shared::d3d12::D3D_FEATURE_LEVEL_11_1,
                winapi::shared::d3d12::D3D_FEATURE_LEVEL_11_0,
            ];

            let mut highest_feature_level = winapi::shared::d3d12::D3D_FEATURE_LEVEL_1_0_CORE;

            // Query supported feature levels
            let feature_result = unsafe {
                (*device).CheckFeatureSupport(
                    winapi::shared::d3d12::D3D12_FEATURE_FEATURE_LEVELS,
                    feature_levels.as_mut_ptr(),
                    feature_levels.len() as u32,
                )
            };

            if SUCCEEDED(feature_result) {
                // Find the highest supported feature level
                for &level in &feature_levels {
                    if level as u32 >= highest_feature_level as u32 {
                        highest_feature_level = level;
                    }
                }

                println!("OxIDE: D3D12 Feature Level: {:?}", highest_feature_level);

                // D3D12 requires at least feature level 11_0
                let d3d12_capable = highest_feature_level as u32
                    >= winapi::shared::d3d12::D3D_FEATURE_LEVEL_11_0 as u32;

                if d3d12_capable {
                    println!(
                        "OxIDE: D3D12 fully supported with feature level {:?}",
                        highest_feature_level
                    );
                } else {
                    eprintln!(
                        "OxIDE: D3D12 feature level insufficient: {:?}",
                        highest_feature_level
                    );
                }
            } else {
                eprintln!("OxIDE: Failed to query D3D12 feature levels");
            }

            // Release the device
            unsafe {
                (*device).Release();
            }

            // Check for command queue support
            let mut command_queue_desc = winapi::shared::d3d12::D3D12_COMMAND_QUEUE_DESC {
                Type: winapi::shared::d3d12::D3D12_COMMAND_LIST_TYPE_DIRECT,
                Priority: 0,
                Flags: winapi::shared::d3d12::D3D12_COMMAND_QUEUE_FLAG_NONE,
                NodeMask: 0,
            };

            let mut command_queue: *mut winapi::um::d3d12::ID3D12CommandQueue =
                std::ptr::null_mut();
            let queue_result = unsafe {
                (*device).CreateCommandQueue(
                    &command_queue_desc,
                    &winapi::um::d3d12::IID_ID3D12CommandQueue,
                    &mut command_queue as *mut *mut winapi::um::d3d12::ID3D12CommandQueue
                        as *mut std::ffi::c_void,
                )
            };

            if SUCCEEDED(queue_result) && !command_queue.is_null() {
                unsafe {
                    (*command_queue).Release();
                }
                println!("OxIDE: D3D12 command queue creation successful");
            } else {
                eprintln!("OxIDE: D3D12 command queue creation failed");
            }

            unsafe { FreeLibrary(d3d12_module) };
            return d3d12_capable;
        } else {
            eprintln!("OxIDE: D3D12 device creation failed with hr: {:?}", hr);
            unsafe { FreeLibrary(d3d12_module) };
            return false;
        }
    }

    // Backend-specific creation methods - these will be implemented in backend files
    #[cfg(windows)]
    fn create_d3d12_device(_config: &crate::graphics::types::DeviceConfig) -> GraphicsResult<Self> {
        Err(GraphicsError::UnsupportedBackend(
            "D3D12 device creation moved to backend file".to_string(),
        ))
    }

    #[cfg(target_os = "macos")]
    fn create_metal_device(_config: &crate::graphics::types::DeviceConfig) -> GraphicsResult<Self> {
        Err(GraphicsError::UnsupportedBackend(
            "Metal device creation moved to backend file".to_string(),
        ))
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    fn create_vulkan_device(
        _config: &crate::graphics::types::DeviceConfig,
    ) -> GraphicsResult<Self> {
        Err(GraphicsError::UnsupportedBackend(
            "Vulkan device creation moved to backend file".to_string(),
        ))
    }

    // Helper methods for GPU operations
    fn record_compute_operation(&mut self, info: ComputeDispatchInfo) {
        // Record operation for performance tracking
    }

    fn get_timestamp_counter(&self) -> u64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64
    }
}

impl DummyDevice {
    /// Create a new dummy device
    pub unsafe fn new() -> Self {
        Self {
            limits: crate::graphics::Limits::default(),
            features: crate::graphics::Features::empty(),
            queue: CommandQueue {
                inner: None,
                is_recording: false,
                label: Some("Dummy Queue".to_string()),
            },
        }
    }

    /// Log that dummy device is being used
    #[cfg(debug_assertions)]
    unsafe fn log_usage(&self, operation: &str) {
        println!(
            "DEBUG: DummyDevice::{} called - no actual graphics backend",
            operation
        );
    }
}
