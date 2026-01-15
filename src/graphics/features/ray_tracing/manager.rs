//! # Ray Tracing Manager
//!
//! The `RayTracingManager` coordinates ray tracing operations across backends,
//! providing a high-level interface for managing acceleration structures,
//! pipelines, and shader binding tables.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::core::*;
use crate::graphics::device::GraphicsDevice;
use crate::graphics::{Buffer, error::GraphicsResult, resource_manager::ResourceManager};

/// Ray tracing manager that coordinates ray tracing operations across backends.
#[derive(Debug)]
pub struct RayTracingManager {
    /// Backend capabilities.
    capabilities: RayTracingCapabilities,
    /// Resource manager reference.
    resource_manager: Arc<ResourceManager>,
    /// Acceleration structures cache.
    acceleration_structures: Mutex<HashMap<String, Arc<AccelerationStructure>>>,
    /// Ray tracing pipelines cache.
    pipelines: Mutex<HashMap<String, Arc<RayTracingPipeline>>>,
    /// Shader binding tables cache.
    shader_binding_tables: Mutex<HashMap<String, Arc<ShaderBindingTable>>>,
    /// Performance statistics.
    performance_stats: Mutex<RayTracingPerformanceStats>,
}

impl RayTracingManager {
    /// Create a new ray tracing manager.
    pub unsafe fn new(
        device: &dyn GraphicsDevice,
        resource_manager: Arc<ResourceManager>,
    ) -> GraphicsResult<Self> {
        let capabilities = device.ray_tracing_capabilities()?;

        Ok(Self {
            capabilities,
            resource_manager,
            acceleration_structures: Mutex::new(HashMap::new()),
            pipelines: Mutex::new(HashMap::new()),
            shader_binding_tables: Mutex::new(HashMap::new()),
            performance_stats: Mutex::new(RayTracingPerformanceStats {
                total_build_time_ns: 0,
                total_trace_time_ns: 0,
                acceleration_structures_built: 0,
                ray_tracing_dispatches: 0,
                peak_memory_usage: 0,
                current_memory_usage: 0,
            }),
        })
    }

    /// Get ray tracing capabilities.
    pub fn capabilities(&self) -> &RayTracingCapabilities {
        &self.capabilities
    }

    /// Create and cache an acceleration structure.
    pub unsafe fn create_acceleration_structure(
        &self,
        device: &dyn GraphicsDevice,
        name: &str,
        desc: &AccelerationStructureDesc,
    ) -> GraphicsResult<Arc<AccelerationStructure>> {
        let acceleration_structure = device.create_acceleration_structure(desc)?;
        let acceleration_structure = Arc::new(acceleration_structure);

        self.acceleration_structures
            .lock()
            .unwrap()
            .insert(name.to_string(), acceleration_structure.clone());

        Ok(acceleration_structure)
    }

    /// Get a cached acceleration structure.
    pub fn get_acceleration_structure(&self, name: &str) -> Option<Arc<AccelerationStructure>> {
        self.acceleration_structures
            .lock()
            .unwrap()
            .get(name)
            .cloned()
    }

    /// Build an acceleration structure.
    pub unsafe fn build_acceleration_structure(
        &self,
        device: &dyn GraphicsDevice,
        acceleration_structure: &AccelerationStructure,
        scratch_buffer: &Buffer,
        command_buffer: &mut crate::graphics::CommandBuffer,
    ) -> GraphicsResult<()> {
        let start_time = Instant::now();

        device.build_acceleration_structure(
            acceleration_structure,
            scratch_buffer,
            command_buffer,
        )?;

        let build_time = start_time.elapsed().as_nanos() as u64;

        let mut stats = self.performance_stats.lock().unwrap();
        stats.total_build_time_ns += build_time;
        stats.acceleration_structures_built += 1;
        stats.current_memory_usage += acceleration_structure.size;
        stats.peak_memory_usage = stats.peak_memory_usage.max(stats.current_memory_usage);

        Ok(())
    }

    /// Create and cache a ray tracing pipeline.
    pub unsafe fn create_ray_tracing_pipeline(
        &self,
        device: &dyn GraphicsDevice,
        name: &str,
        desc: &RayTracingPipelineDesc,
    ) -> GraphicsResult<Arc<RayTracingPipeline>> {
        let pipeline = device.create_ray_tracing_pipeline(desc)?;
        let pipeline = Arc::new(pipeline);

        self.pipelines
            .lock()
            .unwrap()
            .insert(name.to_string(), pipeline.clone());

        Ok(pipeline)
    }

    /// Get a cached ray tracing pipeline.
    pub fn get_ray_tracing_pipeline(&self, name: &str) -> Option<Arc<RayTracingPipeline>> {
        self.pipelines.lock().unwrap().get(name).cloned()
    }

    /// Create and cache a shader binding table.
    pub unsafe fn create_shader_binding_table(
        &self,
        device: &dyn GraphicsDevice,
        name: &str,
        desc: &ShaderBindingTableDesc,
    ) -> GraphicsResult<Arc<ShaderBindingTable>> {
        let shader_binding_table = device.create_shader_binding_table(desc)?;
        let shader_binding_table = Arc::new(shader_binding_table);

        self.shader_binding_tables
            .lock()
            .unwrap()
            .insert(name.to_string(), shader_binding_table.clone());

        Ok(shader_binding_table)
    }

    /// Get a cached shader binding table.
    pub fn get_shader_binding_table(&self, name: &str) -> Option<Arc<ShaderBindingTable>> {
        self.shader_binding_tables
            .lock()
            .unwrap()
            .get(name)
            .cloned()
    }

    /// Trace rays using the specified pipeline and shader binding table.
    pub unsafe fn trace_rays(
        &self,
        device: &dyn GraphicsDevice,
        pipeline: &RayTracingPipeline,
        shader_binding_table: &ShaderBindingTable,
        width: u32,
        height: u32,
        depth: u32,
        command_buffer: &mut crate::graphics::CommandBuffer,
    ) -> GraphicsResult<()> {
        let start_time = Instant::now();

        device.trace_rays(
            pipeline,
            shader_binding_table,
            width,
            height,
            depth,
            command_buffer,
        )?;

        let trace_time = start_time.elapsed().as_nanos() as u64;

        let mut stats = self.performance_stats.lock().unwrap();
        stats.total_trace_time_ns += trace_time;
        stats.ray_tracing_dispatches += 1;

        Ok(())
    }

    /// Get performance statistics.
    pub fn performance_stats(&self) -> RayTracingPerformanceStats {
        self.performance_stats.lock().unwrap().clone()
    }

    /// Clear all cached resources.
    pub fn clear_cache(&self) {
        self.acceleration_structures.lock().unwrap().clear();
        self.pipelines.lock().unwrap().clear();
        self.shader_binding_tables.lock().unwrap().clear();

        let mut stats = self.performance_stats.lock().unwrap();
        stats.current_memory_usage = 0;
    }
}
