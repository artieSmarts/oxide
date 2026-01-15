//! Custom CPAL Implementation
//! Zero-dependendency cross-platform audio library

use std::sync::{Arc, Mutex};

// ============================================================================
// Host
// ============================================================================

#[derive(Clone)]
pub struct Host {
    devices: Vec<Device>,
}

impl Host {
    pub fn default_host() -> Self {
        Host {
            devices: vec![Device {
                name: "Default Input Device".to_string(),
                device_type: DeviceType::Input,
            }],
        }
    }

    pub fn default_output_device(&self) -> Option<Device> {
        self.devices
            .iter()
            .find(|d| d.device_type == DeviceType::Output)
            .cloned()
    }

    pub fn default_input_device(&self) -> Option<Device> {
        self.devices
            .iter()
            .find(|d| d.device_type == DeviceType::Input)
            .cloned()
    }
}

// ============================================================================
// Device
// ============================================================================

#[derive(Clone)]
pub struct Device {
    name: String,
    device_type: DeviceType,
}

impl Device {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn default_input_config(&self) -> Result<InputStreamConfig, String> {
        Ok(InputStreamConfig {
            channels: 1,
            sample_rate: SampleRate(44100),
            buffer_size: BufferSize::Fixed(512),
            sample_format: SampleFormat::F32,
        })
    }

    pub fn default_output_config(&self) -> Result<OutputStreamConfig, String> {
        Ok(OutputStreamConfig {
            channels: 2,
            sample_rate: SampleRate(44100),
            buffer_size: BufferSize::Fixed(512),
            sample_format: SampleFormat::F32,
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum DeviceType {
    Input,
    Output,
    Duplex,
}

// ============================================================================
// Stream Configs
// ============================================================================

#[derive(Clone)]
pub struct InputStreamConfig {
    pub channels: u16,
    pub sample_rate: SampleRate,
    pub buffer_size: BufferSize,
    pub sample_format: SampleFormat,
}

#[derive(Clone)]
pub struct OutputStreamConfig {
    pub channels: u16,
    pub sample_rate: SampleRate,
    pub buffer_size: BufferSize,
    pub sample_format: SampleFormat,
}

#[derive(Clone, Copy, PartialEq)]
pub struct SampleRate(pub u32);

#[derive(Clone, Copy, PartialEq)]
pub enum BufferSize {
    Fixed(u32),
    Variable { min: u32, max: u32 },
}

#[derive(Clone, Copy, PartialEq)]
pub enum SampleFormat {
    F32,
    F64,
    I16,
    I32,
    U16,
}

// ============================================================================
// Stream
// ============================================================================

pub struct Stream {
    running: Arc<Mutex<bool>>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Stream {
    pub fn play(&self) -> Result<(), String> {
        Ok(())
    }

    pub fn pause(&self) -> Result<(), String> {
        Ok(())
    }

    pub fn is_active(&self) -> bool {
        *self.running.lock().unwrap()
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        *self.running.lock().unwrap() = false;
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

// ============================================================================
// Device Trait
// ============================================================================

pub trait DeviceTrait {
    fn name(&self) -> &str;
    fn default_input_config(&self) -> Result<InputStreamConfig, String>;
    fn default_output_config(&self) -> Result<OutputStreamConfig, String>;
}

impl DeviceTrait for Device {
    fn name(&self) -> &str {
        &self.name
    }

    fn default_input_config(&self) -> Result<InputStreamConfig, String> {
        self.default_input_config()
    }

    fn default_output_config(&self) -> Result<OutputStreamConfig, String> {
        self.default_output_config()
    }
}

// ============================================================================
// Host Trait
// ============================================================================

pub trait HostTrait {
    fn default_input_device(&self) -> Option<impl DeviceTrait>;
    fn default_output_device(&self) -> Option<impl DeviceTrait>;
}

impl HostTrait for Host {
    fn default_input_device(&self) -> Option<impl DeviceTrait> {
        self.default_input_device()
    }

    fn default_output_device(&self) -> Option<impl DeviceTrait> {
        self.default_output_device()
    }
}

// ============================================================================
// Stream Trait
// ============================================================================

pub trait StreamTrait {
    fn is_active(&self) -> bool;
    fn pause(&self) -> Result<(), String>;
    fn play(&self) -> Result<(), String>;
}

impl StreamTrait for Stream {
    fn is_active(&self) -> bool {
        self.is_active()
    }

    fn pause(&self) -> Result<(), String> {
        self.pause()
    }

    fn play(&self) -> Result<(), String> {
        self.play()
    }
}

// ============================================================================
// Build Input Stream
// ============================================================================

impl Device {
    pub fn build_input_stream<T, F, E>(
        &self,
        config: &InputStreamConfig,
        callback: F,
        error_callback: E,
        _timeout: Option<std::time::Duration>,
    ) -> Result<Stream, String>
    where
        F: FnMut(&[T], &Self) + Send + 'static,
        E: FnMut(StreamError) + Send + 'static,
        T: Send + 'static,
    {
        let running = Arc::new(Mutex::new(true));
        let running_clone = Arc::clone(&running);

        let handle = std::thread::spawn(move || {
            while *running_clone.lock().unwrap() {
                // Simulate audio input with zeros
                let buffer_size = match config.buffer_size {
                    BufferSize::Fixed(size) => size as usize,
                    _ => 512,
                };
                let mut buffer = vec![0.0f32; buffer_size];
                callback(&buffer, self);
                std::thread::sleep(std::time::Duration::from_millis(
                    (buffer_size as u64 * 1000)
                        / (config.channels as u64 * config.sample_rate.0 as u64),
                ));
            }
        });

        Ok(Stream {
            running,
            handle: Some(handle),
        })
    }

    pub fn build_output_stream<T, F, E>(
        &self,
        config: &OutputStreamConfig,
        callback: F,
        error_callback: E,
        _timeout: Option<std::time::Duration>,
    ) -> Result<Stream, String>
    where
        F: FnMut(&mut [T]) + Send + 'static,
        E: FnMut(StreamError) + Send + 'static,
        T: Send + 'static,
    {
        let running = Arc::new(Mutex::new(true));
        let running_clone = Arc::clone(&running);

        let handle = std::thread::spawn(move || {
            while *running_clone.lock().unwrap() {
                let buffer_size = match config.buffer_size {
                    BufferSize::Fixed(size) => size as usize,
                    _ => 512,
                };
                let mut buffer = vec![0.0f32; buffer_size];
                callback(&mut buffer);
                std::thread::sleep(std::time::Duration::from_millis(
                    (buffer_size as u64 * 1000)
                        / (config.channels as u64 * config.sample_rate.0 as u64),
                ));
            }
        });

        Ok(Stream {
            running,
            handle: Some(handle),
        })
    }
}

// ============================================================================
// Stream Error
// ============================================================================

#[derive(Debug)]
pub struct StreamError {
    message: String,
}

impl std::fmt::Display for StreamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for StreamError {}

impl From<String> for StreamError {
    fn from(s: String) -> Self {
        StreamError { message: s }
    }
}

impl From<std::time::Duration> for StreamError {
    fn from(_: std::time::Duration) -> Self {
        StreamError {
            message: "Timeout".to_string(),
        }
    }
}

// ============================================================================
// Default Host
// ============================================================================

pub fn default_host() -> Host {
    Host::default_host()
}

// ============================================================================
// Traits Module (re-exports for compatibility)
// ============================================================================

pub mod traits {
    pub use super::DeviceTrait;
    pub use super::HostTrait;
    pub use super::StreamTrait;
}
