//! # Custom Video Player Engine
//!
//! Zero-dependency video decoding and playback with hardware acceleration support.
//! Provides full control over media experience with privacy-preserving playback.

// Re-export the main video player module for backward compatibility
pub use crate::video_player::CustomVideoPlayer;

// Re-export types for compatibility
pub use crate::video_player::{
    BufferStatus, PerformanceStats, PlaybackState, VideoFrame, VideoPlayerConfig,
};

// Re-export graphics types
pub use crate::video_player::graphics::{BackendGraphicsDevice, HardwareContext};

// Re-export ResourceCache from types module
pub use crate::video_player::types::ResourceCache;

// Re-export format converter from types module
pub use crate::video_player::types::FormatConverter;

// Re-export PipelineState from types module
pub use crate::video_player::types::PipelineState;

// Shader constants for compatibility
pub const VIDEO_VERTEX_SHADER: &str = crate::video_player::graphics::VIDEO_VERTEX_SHADER;
pub const VIDEO_FRAGMENT_SHADER: &str = crate::video_player::graphics::VIDEO_FRAGMENT_SHADER;
