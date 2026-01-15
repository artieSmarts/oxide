//! # Ray Tracing Performance Monitoring
//!
//! This module provides performance monitoring and optimization utilities
//! for ray tracing operations, including memory usage tracking and
//! performance statistics collection.

use std::sync::atomic::{AtomicU64, AtomicUsize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use super::core::*;

/// Performance monitoring for ray tracing operations.
#[derive(Debug)]
pub struct PerformanceMonitor {
    /// Total GPU memory allocated for acceleration structures.
    total_allocated: AtomicU64,
    /// Peak GPU memory usage.
    peak_usage: AtomicU64,
    /// Current GPU memory usage.
    current_usage: AtomicU64,
    /// Total build operations.
    build_operations: AtomicU64,
    /// Total ray tracing operations.
    trace_operations: AtomicU64,
    /// Accumulated build time in nanoseconds.
    total_build_time: AtomicU64,
    /// Accumulated trace time in nanoseconds.
    total_trace_time: AtomicU64,
    /// Memory allocation events.
    allocation_events: Mutex<Vec<MemoryAllocationEvent>>,
}

/// Memory allocation event for tracking.
#[derive(Debug, Clone)]
pub struct MemoryAllocationEvent {
    /// Timestamp of allocation.
    pub timestamp: SystemTime,
    /// Size allocated in bytes.
    pub size: usize,
    /// Memory type.
    pub memory_type: String,
}

impl Default for PerformanceMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl PerformanceMonitor {
    /// Create a new performance monitor.
    pub fn new() -> Self {
        Self {
            total_allocated: AtomicU64::new(0),
            peak_usage: AtomicU64::new(0),
            current_usage: AtomicU64::new(0),
            build_operations: AtomicU64::new(0),
            trace_operations: AtomicU64::new(0),
            total_build_time: AtomicU64::new(0),
            total_trace_time: AtomicU64::new(0),
            allocation_events: Mutex::new(Vec::new()),
        }
    }

    /// Record a memory allocation.
    pub fn record_allocation(&self, size: usize, memory_type: &str) {
        self.total_allocated
            .fetch_add(size as u64, std::sync::atomic::Ordering::Relaxed);
        self.current_usage
            .fetch_add(size as u64, std::sync::atomic::Ordering::Relaxed);

        // Update peak usage
        let current = self
            .current_usage
            .load(std::sync::atomic::Ordering::Relaxed);
        let peak = self.peak_usage.load(std::sync::atomic::Ordering::Relaxed);
        if current > peak {
            self.peak_usage
                .store(current, std::sync::atomic::Ordering::Relaxed);
        }

        // Record allocation event
        if let Ok(mut events) = self.allocation_events.lock() {
            events.push(MemoryAllocationEvent {
                timestamp: SystemTime::now(),
                size,
                memory_type: memory_type.to_string(),
            });

            // Keep only recent events to prevent memory bloat
            if events.len() > 1000 {
                events.remove(0);
            }
        }
    }

    /// Record memory deallocation.
    pub fn record_deallocation(&self, size: usize) {
        self.current_usage
            .fetch_sub(size as u64, std::sync::atomic::Ordering::Relaxed);
    }

    /// Record acceleration structure build operation.
    pub fn record_build_operation(&self, duration: Duration) {
        self.build_operations
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.total_build_time.fetch_add(
            duration.as_nanos() as u64,
            std::sync::atomic::Ordering::Relaxed,
        );
    }

    /// Record ray tracing operation.
    pub fn record_trace_operation(&self, duration: Duration) {
        self.trace_operations
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.total_trace_time.fetch_add(
            duration.as_nanos() as u64,
            std::sync::atomic::Ordering::Relaxed,
        );
    }

    /// Get current memory usage in bytes.
    pub fn current_memory_usage(&self) -> u64 {
        self.current_usage
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Get peak memory usage in bytes.
    pub fn peak_memory_usage(&self) -> u64 {
        self.peak_usage.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Get total memory allocated in bytes.
    pub fn total_memory_allocated(&self) -> u64 {
        self.total_allocated
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Get average build time in nanoseconds.
    pub fn average_build_time(&self) -> Option<Duration> {
        let builds = self
            .build_operations
            .load(std::sync::atomic::Ordering::Relaxed);
        if builds > 0 {
            let total_time = self
                .total_build_time
                .load(std::sync::atomic::Ordering::Relaxed);
            Some(Duration::from_nanos(total_time / builds))
        } else {
            None
        }
    }

    /// Get average trace time in nanoseconds.
    pub fn average_trace_time(&self) -> Option<Duration> {
        let traces = self
            .trace_operations
            .load(std::sync::atomic::Ordering::Relaxed);
        if traces > 0 {
            let total_time = self
                .total_trace_time
                .load(std::sync::atomic::Ordering::Relaxed);
            Some(Duration::from_nanos(total_time / traces))
        } else {
            None
        }
    }

    /// Get total number of build operations.
    pub fn build_operations_count(&self) -> u64 {
        self.build_operations
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Get total number of trace operations.
    pub fn trace_operations_count(&self) -> u64 {
        self.trace_operations
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Get recent allocation events.
    pub fn recent_allocation_events(&self) -> Vec<MemoryAllocationEvent> {
        if let Ok(events) = self.allocation_events.lock() {
            events.clone()
        } else {
            Vec::new()
        }
    }

    /// Reset all performance counters.
    pub fn reset(&self) {
        self.total_allocated
            .store(0, std::sync::atomic::Ordering::Relaxed);
        self.peak_usage
            .store(0, std::sync::atomic::Ordering::Relaxed);
        self.current_usage
            .store(0, std::sync::atomic::Ordering::Relaxed);
        self.build_operations
            .store(0, std::sync::atomic::Ordering::Relaxed);
        self.trace_operations
            .store(0, std::sync::atomic::Ordering::Relaxed);
        self.total_build_time
            .store(0, std::sync::atomic::Ordering::Relaxed);
        self.total_trace_time
            .store(0, std::sync::atomic::Ordering::Relaxed);

        if let Ok(mut events) = self.allocation_events.lock() {
            events.clear();
        }
    }
}

/// Ray tracing performance optimizer.
#[derive(Debug)]
pub struct RayTracingOptimizer {
    /// Performance monitor.
    monitor: Arc<PerformanceMonitor>,
    /// Acceleration structure cache for reuse.
    as_cache: Mutex<Vec<Arc<AccelerationStructure>>>,
    /// Pipeline cache for reuse.
    pipeline_cache: Mutex<Vec<Arc<RayTracingPipeline>>>,
}

impl RayTracingOptimizer {
    /// Create a new ray tracing optimizer.
    pub fn new() -> Self {
        Self {
            monitor: Arc::new(PerformanceMonitor::new()),
            as_cache: Mutex::new(Vec::new()),
            pipeline_cache: Mutex::new(Vec::new()),
        }
    }

    /// Get performance monitor.
    pub fn monitor(&self) -> Arc<PerformanceMonitor> {
        self.monitor.clone()
    }

    /// Cache an acceleration structure for reuse.
    pub fn cache_acceleration_structure(&self, as_structure: Arc<AccelerationStructure>) {
        if let Ok(mut cache) = self.as_cache.lock() {
            cache.push(as_structure);

            // Limit cache size to prevent memory bloat
            if cache.len() > 10 {
                cache.remove(0);
            }
        }
    }

    /// Get a cached acceleration structure (simple implementation).
    pub fn get_cached_acceleration_structure(&self) -> Option<Arc<AccelerationStructure>> {
        if let Ok(mut cache) = self.as_cache.lock() {
            cache.pop()
        } else {
            None
        }
    }

    /// Cache a pipeline for reuse.
    pub fn cache_pipeline(&self, pipeline: Arc<RayTracingPipeline>) {
        if let Ok(mut cache) = self.pipeline_cache.lock() {
            cache.push(pipeline);

            // Limit cache size
            if cache.len() > 5 {
                cache.remove(0);
            }
        }
    }

    /// Get a cached pipeline.
    pub fn get_cached_pipeline(&self) -> Option<Arc<RayTracingPipeline>> {
        if let Ok(mut cache) = self.pipeline_cache.lock() {
            cache.pop()
        } else {
            None
        }
    }

    /// Clear all caches.
    pub fn clear_caches(&self) {
        if let Ok(mut as_cache) = self.as_cache.lock() {
            as_cache.clear();
        }
        if let Ok(mut pipeline_cache) = self.pipeline_cache.lock() {
            pipeline_cache.clear();
        }
    }

    /// Get optimization recommendations based on performance data.
    pub fn get_optimization_recommendations(&self) -> Vec<String> {
        let mut recommendations = Vec::new();

        let current_memory = self.monitor.current_memory_usage();
        let peak_memory = self.monitor.peak_memory_usage();

        // Memory usage recommendations
        if current_memory > 1024 * 1024 * 1024 {
            // 1GB
            recommendations.push(
                "Consider using acceleration structure compaction to reduce memory usage"
                    .to_string(),
            );
        }

        if let Some(avg_build_time) = self.monitor.average_build_time() {
            if avg_build_time > Duration::from_millis(100) {
                recommendations.push(
                    "Acceleration structure build times are high. Consider using PreferFastBuild flag".to_string()
                );
            }
        }

        if let Some(avg_trace_time) = self.monitor.average_trace_time() {
            if avg_trace_time > Duration::from_millis(10) {
                recommendations.push(
                    "Ray tracing performance is slow. Consider optimizing shaders or reducing recursion depth".to_string()
                );
            }
        }

        // Cache efficiency recommendations
        let build_ops = self.monitor.build_operations_count();
        let trace_ops = self.monitor.trace_operations_count();

        if build_ops > 0 && trace_ops > build_ops * 10 {
            recommendations.push(
                "High ray tracing to build ratio detected. Consider caching acceleration structures".to_string()
            );
        }

        recommendations
    }
}
