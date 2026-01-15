//! Test file to verify the graphics device refactoring works correctly

#[cfg(test)]
mod tests {
    use crate::graphics::device_core::{GraphicsDevice, DummyDevice};
    use crate::graphics::types::*;

    #[test]
    fn test_dummy_device_creation() {
        unsafe {
            let device = DummyDevice::new();
            
            // Test that we can get device limits
            let limits = device.limits();
            assert!(limits.max_texture_dimension_2d > 0);
            
            // Test that we can get device features
            let features = device.features();
            // Dummy device should have no features by default
            assert!(features.is_empty());
            
            // Test backend type
            let backend_type = device.backend_type();
            assert_eq!(backend_type, BackendType::Oxide);
        }
    }

    #[test]
    fn test_graphics_device_trait() {
        unsafe {
            let device = DummyDevice::new();
            
            // Test that all trait methods can be called without panicking
            let limits = device.limits();
            let features = device.features();
            let backend_type = device.backend_type();
            
            // Test memory allocation
            let memory_result = device.get_memory();
            assert!(memory_result.is_ok());
            
            // Test shader capabilities
            let caps_result = device.get_shader_capabilities();
            assert!(caps_result.is_ok());
            
            // Test sampler creation
            let sampler_desc = SamplerDescriptor {
                min_filter: FilterMode::Linear,
                mag_filter: FilterMode::Linear,
                address_mode_u: AddressMode::ClampToEdge,
                address_mode_v: AddressMode::ClampToEdge,
                address_mode_w: AddressMode::ClampToEdge,
                anisotropy: 1,
                border_color: [0.0, 0.0, 0.0, 0.0],
                ..Default::default()
            };
            let sampler_result = device.create_sampler(&sampler_desc);
            assert!(sampler_result.is_ok());
        }
    }

    #[test]
    fn test_extension_traits() {
        use crate::graphics::filter_ops::FilterOperations;
        use crate::graphics::rendering_ops::RenderingOperations;
        
        unsafe {
            let device = DummyDevice::new();
            
            // Test filter operations (should compile and return Ok(()))
            let dummy_target = RenderTarget {
                texture: Texture {
                    inner: 0,
                    size: Extent3d { width: 100, height: 100, depth_or_array_layers: 1 },
                    format: TextureFormat::Rgba8Unorm,
                    usage: TextureUsages::empty(),
                },
                depth_attachment: None,
                clear_color: [0.0, 0.0, 0.0, 1.0],
            };
            
            let blur_result = FilterOperations::apply_blur_filter(&device, &dummy_target, 0.0, 0.0, 100.0, 100.0, 5.0);
            assert!(blur_result.is_ok());
            
            let brightness_result = FilterOperations::apply_brightness_filter(&device, &dummy_target, 0.0, 0.0, 100.0, 100.0, 0.5);
            assert!(brightness_result.is_ok());
            
            let contrast_result = FilterOperations::apply_contrast_filter(&device, &dummy_target, 0.0, 0.0, 100.0, 100.0, 0.5);
            assert!(contrast_result.is_ok());
            
            // Test rendering operations
            use crate::rendering::Rectangle;
            let rect = Rectangle {
                x: 10.0,
                y: 10.0,
                width: 50.0,
                height: 50.0,
            };
            
            let rect_result = RenderingOperations::draw_rectangle(&device, &dummy_target, &rect);
            assert!(rect_result.is_ok());
            
            use crate::rendering::TextRenderInfo;
            let text_info = TextRenderInfo {
                text: "Test".to_string(),
                x: 10.0,
                y: 10.0,
                size: 12.0,
                font: None,
                color: [1.0, 1.0, 1.0, 1.0],
            };
            
            let text_result = RenderingOperations::draw_text(&device, &dummy_target, &text_info);
            assert!(text_result.is_ok());
            
            let shadow_result = RenderingOperations::draw_shadow(&device, &dummy_target, &rect, 10.0);
            assert!(shadow_result.is_ok());
        }
    }
}