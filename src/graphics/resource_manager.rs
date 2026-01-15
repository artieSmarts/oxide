//! Resource manager for automatic GPU resource lifecycle management.
//!
//! This module provides the ResourceManager for tracking and managing
//! GPU resources with automatic cleanup and memory management.

use crate::graphics::types::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Resource manager for automatic GPU resource lifecycle management.
#[derive(Debug)]
pub struct ResourceManager {
    /// Tracked buffers.
    buffers: Mutex<HashMap<String, Arc<dyn Resource + Send + Sync>>>,
    /// Tracked textures.
    textures: Mutex<HashMap<String, Arc<dyn Resource + Send + Sync>>>,
    /// Tracked pipelines.
    pipelines: Mutex<HashMap<String, Arc<dyn Resource + Send + Sync>>>,
    /// Total memory usage tracking.
    memory_usage: Mutex<u64>,
}

impl ResourceManager {
    /// Create a new resource manager.
    pub unsafe fn new() -> Self {
        Self {
            buffers: Mutex::new(HashMap::new()),
            textures: Mutex::new(HashMap::new()),
            pipelines: Mutex::new(HashMap::new()),
            memory_usage: Mutex::new(0),
        }
    }

    /// Register a buffer resource.
    pub unsafe fn register_buffer(&self, name: String, buffer: Arc<dyn Resource + Send + Sync>) {
        let size = unsafe { buffer.size_bytes() };
        self.buffers.lock().unwrap().insert(name, buffer);
        *self.memory_usage.lock().unwrap() += size;
    }

    /// Register a texture resource.
    pub unsafe fn register_texture(&self, name: String, texture: Arc<dyn Resource + Send + Sync>) {
        let size = unsafe { texture.size_bytes() };
        self.textures.lock().unwrap().insert(name, texture);
        *self.memory_usage.lock().unwrap() += size;
    }

    /// Register a pipeline resource.
    pub unsafe fn register_pipeline(
        &self,
        name: String,
        pipeline: Arc<dyn Resource + Send + Sync>,
    ) {
        // Pipelines don't contribute to memory usage in the same way
        self.pipelines.lock().unwrap().insert(name, pipeline);
    }

    /// Get a buffer by name.
    pub unsafe fn get_buffer(&self, name: &str) -> Option<Arc<dyn Resource + Send + Sync>> {
        self.buffers.lock().unwrap().get(name).cloned()
    }

    /// Get a texture by name.
    pub unsafe fn get_texture(&self, name: &str) -> Option<Arc<dyn Resource + Send + Sync>> {
        self.textures.lock().unwrap().get(name).cloned()
    }

    /// Get a pipeline by name.
    pub unsafe fn get_pipeline(&self, name: &str) -> Option<Arc<dyn Resource + Send + Sync>> {
        self.pipelines.lock().unwrap().get(name).cloned()
    }

    /// Remove a buffer by name.
    pub unsafe fn remove_buffer(&self, name: &str) -> bool {
        if let Some(buffer) = self.buffers.lock().unwrap().remove(name) {
            let size = unsafe { buffer.size_bytes() };
            *self.memory_usage.lock().unwrap() -= size;
            true
        } else {
            false
        }
    }

    /// Remove a texture by name.
    pub unsafe fn remove_texture(&self, name: &str) -> bool {
        if let Some(texture) = self.textures.lock().unwrap().remove(name) {
            unsafe {
                *self.memory_usage.lock().unwrap() -= texture.size_bytes();
            }
            true
        } else {
            false
        }
    }

    /// Remove a pipeline by name.
    pub unsafe fn remove_pipeline(&self, name: &str) -> bool {
        self.pipelines.lock().unwrap().remove(name).is_some()
    }

    /// Get total memory usage.
    pub unsafe fn memory_usage(&self) -> u64 {
        *self.memory_usage.lock().unwrap()
    }

    /// Clear all resources.
    pub unsafe fn clear(&self) {
        self.buffers.lock().unwrap().clear();
        self.textures.lock().unwrap().clear();
        self.pipelines.lock().unwrap().clear();
        *self.memory_usage.lock().unwrap() = 0;
    }

    /// Get resource counts.
    pub unsafe fn counts(&self) -> ResourceCounts {
        ResourceCounts {
            buffers: self.buffers.lock().unwrap().len(),
            textures: self.textures.lock().unwrap().len(),
            pipelines: self.pipelines.lock().unwrap().len(),
        }
    }
}

/// Statistics about managed resources.
#[derive(Debug, Clone)]
pub struct ResourceCounts {
    /// Number of buffers.
    pub buffers: usize,
    /// Number of textures.
    pub textures: usize,
    /// Number of pipelines.
    pub pipelines: usize,
}
