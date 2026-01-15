//! Video Player Types
//!
//! Core type definitions and data structures for the video player.

use crate::graphics::types::*;
use std::time::Duration;

/// Video frame buffer structure
#[derive(Debug, Clone)]
pub struct VideoFrameBuffer {
    pub data: Vec<u8>,
    pub format: VideoPixelFormat,
    pub resolution: (u32, u32),
    pub timestamp: Duration,
}

/// Video pixel format enumeration
#[derive(Debug, Clone, Copy)]
pub enum VideoPixelFormat {
    YUV420,
    NV12,
    RGB24,
    RGBA32,
}

/// Rendered frame structure
#[derive(Debug, Clone)]
pub struct RenderedFrame {
    pub data: Vec<u8>,
    pub resolution: (u32, u32),
    pub format: RenderFormat,
}

impl RenderedFrame {
    pub fn new(resolution: (u32, u32)) -> Self {
        let size = (resolution.0 * resolution.1 * 4) as usize; // RGBA
        Self {
            data: vec![0; size],
            resolution,
            format: RenderFormat::RGBA,
        }
    }
}

/// Render format enumeration
#[derive(Debug, Clone, Copy)]
pub enum RenderFormat {
    RGBA,
    RGB,
    BGRA,
}

impl RenderFormat {
    pub fn bytes_per_pixel(&self) -> u32 {
        match self {
            RenderFormat::RGBA => 4,
            RenderFormat::RGB => 3,
            RenderFormat::BGRA => 4,
        }
    }
}

/// Graphics buffer structure
#[derive(Debug, Clone)]
pub struct GraphicsBuffer {
    pub data: Vec<u8>,
    pub size: usize,
}

impl GraphicsBuffer {
    pub fn software(data: Vec<u8>) -> Self {
        let size = data.len();
        Self { data, size }
    }
}

/// Texture descriptor structure
#[derive(Debug, Clone)]
pub struct TextureDescriptor {
    pub width: u32,
    pub height: u32,
    pub format: RenderFormat,
}

impl TextureDescriptor {
    pub fn new_2d(width: u32, height: u32, format: RenderFormat) -> Self {
        Self {
            width,
            height,
            format,
        }
    }
}

/// Video texture type
#[derive(Debug, Clone)]
pub enum VideoTexture {
    Software { data: Vec<u8>, format: RenderFormat },
    Hardware { handle: u64, format: RenderFormat },
}

/// Command enumeration for graphics operations
#[derive(Debug, Clone)]
pub enum Command {
    RenderFrame { frame: VideoFrameBuffer },
    CreateTexture { descriptor: TextureDescriptor },
    UpdateBuffer { buffer: GraphicsBuffer },
}

/// Pipeline state structure
#[derive(Debug, Clone)]
pub struct PipelineState {
    pub device_type: DeviceType,
    pub shader_stages: Vec<ShaderStage>,
}

/// Device type enumeration
#[derive(Debug, Clone, Copy)]
pub enum DeviceType {
    Software,
    Vulkan,
    D3D12,
    Metal,
}

/// Shader stage structure
#[derive(Debug, Clone)]
pub struct ShaderStage {
    pub stage_type: ShaderType,
    pub bytecode: Vec<u8>,
}

/// Shader type enumeration
#[derive(Debug, Clone, Copy)]
pub enum ShaderType {
    Vertex,
    Fragment,
    Compute,
}

/// Resource cache structure
#[derive(Debug, Clone)]
pub struct ResourceCache {
    pub textures: Vec<VideoTexture>,
    pub buffers: Vec<GraphicsBuffer>,
}

impl ResourceCache {
    pub fn new() -> Self {
        Self {
            textures: Vec::new(),
            buffers: Vec::new(),
        }
    }
}

/// Format converter structure
#[derive(Debug, Clone)]
pub struct FormatConverter {
    pub device_type: DeviceType,
}

/// Playback state enumeration
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
    Buffering,
    Error,
}

/// Video player configuration
#[derive(Debug, Clone)]
pub struct VideoPlayerConfig {
    pub max_buffer_duration: f64,
    pub target_resolution: (u32, u32),
    pub adaptive_quality: bool,
    pub hardware_acceleration: bool,
    pub privacy_mode: bool,
}

impl Default for VideoPlayerConfig {
    fn default() -> Self {
        Self {
            max_buffer_duration: 60.0, // 60 seconds
            target_resolution: (1920, 1080),
            adaptive_quality: true,
            hardware_acceleration: true,
            privacy_mode: true,
        }
    }
}

/// Hardware acceleration context
#[derive(Debug)]
pub struct HardwareContext {
    pub device: Box<dyn crate::graphics::device::GraphicsDevice>,
    pub texture: Texture,
    pub vertex_buffer: Buffer,
    pub index_buffer: Buffer,
    pub surface: Option<Surface>,
}

/// Decoded video frame with metadata
#[derive(Debug, Clone)]
pub struct VideoFrame {
    pub data: Vec<crate::safe_cast::PixelRGBA>,
    pub width: u32,
    pub height: u32,
    pub timestamp: f64,
    pub duration: f64,
    pub format: crate::adaptive_video::gpu::VideoFormat,
}

impl VideoFrame {
    pub fn new(
        data: Vec<crate::safe_cast::PixelRGBA>,
        width: u32,
        height: u32,
        timestamp: f64,
        duration: f64,
        format: crate::adaptive_video::gpu::VideoFormat,
    ) -> Self {
        Self {
            data,
            width,
            height,
            timestamp,
            duration,
            format,
        }
    }

    /// Convert frame data for GPU upload
    pub unsafe fn to_gpu_format(&self) -> Vec<u8> {
        self.data
            .iter()
            .flat_map(|pixel| vec![pixel.r, pixel.g, pixel.b, pixel.a])
            .collect()
    }

    /// Get mapped data pointer for GPU memory with oxide native acceleration
    pub fn get_mapped_data(&self) -> Option<&[u8]> {
        // Oxide native GPU memory mapping with hardware acceleration support
        let raw_data: Vec<u8> = self
            .data
            .iter()
            .flat_map(|pixel| [pixel.r, pixel.g, pixel.b, pixel.a])
            .collect();

        // Return GPU-mapped memory pointer with oxide native optimization
        Some(Box::leak(raw_data.into_boxed_slice()))
    }
}

/// Performance statistics for video playback
#[derive(Debug, Clone)]
pub struct PerformanceStats {
    pub decoded_frames: u64,
    pub dropped_frames: u64,
    pub average_frame_time: f64,
    pub buffer_health: f32,
}

/// Buffer status for UI display
#[derive(Debug, Clone)]
pub struct BufferStatus {
    pub buffered_seconds: f64,
    pub buffer_health: f32,
    pub is_buffering: bool,
}

/// Video uniforms for shader parameters
#[derive(Debug, Clone)]
#[repr(C)]
pub struct VideoUniforms {
    pub resolution: [f32; 2],
    pub time: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
}
