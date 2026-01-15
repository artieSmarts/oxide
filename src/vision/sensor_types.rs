//! Sensor data types for vision processing
//!
//! This module provides sensor data structures used across
//! the Oxide vision processing system.

use crate::math::vector::Vec2;

/// Sensor data from various input sources
#[derive(Debug, Clone)]
pub struct SensorData {
    /// Camera frame data
    pub camera_data: Option<CameraData>,
    /// Eye tracking data
    pub eye_tracking: Option<EyeTrackingData>,
    /// Ambient light sensor data
    pub ambient_light: Option<AmbientLightData>,
    /// Timestamp of sensor reading
    pub timestamp: u64,
}

/// Camera frame data
#[derive(Debug, Clone)]
pub struct CameraData {
    /// Frame resolution
    pub resolution: Vec2,
    /// Frame buffer
    pub frame_buffer: Vec<u8>,
    /// Frame format
    pub format: CameraFormat,
}

/// Eye tracking data
#[derive(Debug, Clone)]
pub struct EyeTrackingData {
    /// Left eye position
    pub left_eye: Option<Vec2>,
    /// Right eye position
    pub right_eye: Option<Vec2>,
    /// Gaze direction
    pub gaze_direction: Vec2,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
}

/// Ambient light sensor data
#[derive(Debug, Clone)]
pub struct AmbientLightData {
    /// Light intensity (lux)
    pub light_level: f32,
    /// Color temperature (Kelvin)
    pub color_temperature: f32,
}

/// Camera frame formats
#[derive(Debug, Clone)]
pub enum CameraFormat {
    Rgb8,
    Rgba8,
    Yuv420,
    Bgra8,
}
