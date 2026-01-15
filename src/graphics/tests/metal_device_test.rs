//! Metal Device Initialization Test
//! 
//! Tests the real Metal GPU device creation and validates that it works
//! instead of falling back to dummy implementations.

#[cfg(test)]
mod metal_device_test {
    use crate::graphics::backends::enhanced_metal::EnhancedMetalDevice;
    use crate::graphics::backends::metal::metal_ffi;
    
    #[test]
    #[cfg(target_os = "macos")]
    fn test_real_metal_device_creation() {
        println!("🧪 Testing Real Metal Device Creation");
        
        // Test 1: Create enhanced Metal device with real FFI
        let device_result = EnhancedMetalDevice::new();
        assert!(device_result.is_ok(), "Enhanced Metal device creation should succeed");
        
        let device = device_result.unwrap();
        println!("✅ Enhanced Metal device created: {}", device.device_id);
        
        // Test 2: Verify device has real capabilities
        assert!(device.ray_tracing.acceleration_structures || !device.ray_tracing.hardware_ray_tracing, 
               "Device ray tracing capabilities should be consistent");
        
        // Test 3: Get raw device handle
        let raw_device = unsafe { device.get_raw_device() };
        if let Some(device_ptr) = raw_device {
            assert!(!device_ptr.is_null(), "Raw device handle should not be null");
            println!("✅ Raw Metal device handle: 0x{:x}", device_ptr as usize);
        }
        
        println!("✅ All Metal device tests passed!");
    }
    
    #[test]
    #[cfg(target_os = "macos")]
    fn test_metal_ffi_device_creation() {
        println!("🧪 Testing Direct Metal FFI Device Creation");
        
        // Test direct Metal FFI device creation
        let device = unsafe { metal_ffi::MTLCreateSystemDefaultDevice() };
        assert!(!device.is_null(), "Metal FFI device creation should succeed");
        
        println!("✅ Direct Metal FFI device: 0x{:x}", device as usize);
        
        // Test command queue creation
        let command_queue = unsafe { metal_ffi::newCommandQueue(device) };
        assert!(!command_queue.is_null(), "Metal command queue creation should succeed");
        
        println!("✅ Metal command queue: 0x{:x}", command_queue as usize);
        
        // Test device capabilities
        let device_wrapper = metal_ffi::Device { device };
        let supports_metal3 = device_wrapper.supports_family(metal_ffi::MTLGPUFamilyMetal3);
        
        println!("✅ Metal 3 support: {}", supports_metal3);
        
        println!("✅ All Metal FFI tests passed!");
    }
    
    #[test]
    #[cfg(target_os = "macos")]
    fn test_metal_buffer_creation() {
        println!("🧪 Testing Metal Buffer Creation");
        
        let device = unsafe { metal_ffi::MTLCreateSystemDefaultDevice() };
        assert!(!device.is_null(), "Device should be created for buffer test");
        
        // Test buffer creation with real Metal API
        let buffer_size = 1024;
        let buffer = unsafe {
            metal_ffi::newBufferWithLength(
                device,
                buffer_size,
                metal_ffi::MTLResourceCPUCacheModeDefaultCache | 
                metal_ffi::MTLResourceStorageModeShared |
                metal_ffi::MTLResourceHazardTrackingModeDefault,
            )
        };
        
        assert!(!buffer.is_null(), "Metal buffer creation should succeed");
        
        // Test buffer content access
        let contents = unsafe { metal_ffi::buffer_contents(buffer) };
        assert!(!contents.is_null(), "Buffer contents should be accessible");
        
        println!("✅ Metal buffer created successfully (size: {} bytes)", buffer_size);
        println!("✅ Buffer contents accessible at: 0x{:x}", contents as usize);
        
        println!("✅ All Metal buffer tests passed!");
    }
    
    #[test]
    #[cfg(not(target_os = "macos"))]
    fn test_metal_not_available_on_non_macos() {
        println!("🧪 Testing Metal Unavailable on Non-macOS");
        
        // On non-macOS platforms, Metal should not be available
        let device_result = EnhancedMetalDevice::new();
        assert!(device_result.is_err(), "Enhanced Metal device should fail on non-macOS");
        
        println!("✅ Metal correctly unavailable on non-macOS platform");
    }
    
    #[test]
    #[cfg(target_os = "macos")]
    fn test_metal_performance_metrics() {
        println!("🧪 Testing Metal Performance Metrics");
        
        let device = EnhancedMetalDevice::new().expect("Device should be created");
        
        // Verify performance metrics are reasonable
        assert!(device.performance.memory_bandwidth > 0.0, "Memory bandwidth should be > 0");
        assert!(device.performance.shader_performance > 0.0, "Shader performance should be > 0");
        
        println!("✅ Memory bandwidth: {:.1} GB/s", device.performance.memory_bandwidth);
        println!("✅ Shader performance: {:.1} TFLOPS", device.performance.shader_performance);
        
        if device.ray_tracing.hardware_ray_tracing {
            println!("✅ Ray tracing performance: {:.1} GRay/s", device.performance.ray_tracing_performance);
        }
        
        println!("✅ All performance metrics tests passed!");
    }
    
    #[test]
    #[cfg(target_os = "macos")]
    fn test_real_vs_fallback_detection() {
        println!("🧪 Testing Real Metal vs Fallback Detection");
        
        // Create device using real Metal FFI
        let device = EnhancedMetalDevice::new().expect("Device should be created");
        
        // Check if this is a real device (has actual Metal handle) vs fallback
        let device_id = &device.device_id;
        
        // Real devices should have hex addresses in their ID
        let is_real_device = device_id.contains("0x") && device_id.contains("(") && device_id.contains(")");
        
        assert!(is_real_device, "Device ID should contain hex handle for real Metal device");
        
        println!("✅ Detected real Metal device: {}", device_id);
        println!("✅ Device is using real Metal FFI, not fallback implementation");
        
        // Verify ray tracing capabilities match real hardware
        if device.ray_tracing.hardware_ray_tracing {
            println!("✅ Hardware ray tracing supported (Metal 3 or later)");
        } else {
            println!("ℹ️  Software ray tracing (pre-Metal 3 hardware)");
        }
        
        println!("✅ Real vs fallback detection test passed!");
    }
}