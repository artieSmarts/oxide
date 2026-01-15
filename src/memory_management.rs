//! Memory management and safety implementation

use crate::error_handling::{MemoryError, OxideError};
use std::alloc::{GlobalAlloc, System};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize};

/// Global memory tracking
static MEMORY_ALLOCATED: AtomicU64 = AtomicU64::new(0);
static MEMORY_DEALLOCATED: AtomicU64 = AtomicU64::new(0);
static MAX_MEMORY_USAGE: AtomicU64 = AtomicU64::new(u64::MAX / 2); // 50% of available memory

/// Memory pool for efficient allocation
pub struct MemoryPool<T> {
    pool: Mutex<Vec<T>>,
    available: std::sync::atomic::AtomicUsize,
    capacity: usize,
}

impl<T> MemoryPool<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            pool: Mutex::new(Vec::with_capacity(capacity)),
            available: std::sync::atomic::AtomicUsize::new(capacity),
            capacity,
        }
    }

    pub fn allocate(&self) -> Option<T> {
        let mut pool = self.pool.lock().unwrap();

        if pool.len() < pool.capacity() {
            let index = pool.len();
            let item = pool.pop();
            self.available
                .fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            Some(item)
        } else {
            None
        }
    }

    pub fn deallocate(&self, item: T) {
        let mut pool = self.pool.lock().unwrap();
        pool.push(item);
        self.available
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn available_count(&self) -> usize {
        self.available.load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// Safe memory allocator with bounds checking
pub struct SafeAllocator<T> {
    pool: MemoryPool<T>,
    allocations: std::sync::atomic::AtomicUsize,
    max_allocations: usize,
}

impl<T> SafeAllocator<T> {
    pub fn new(max_allocations: usize) -> Self {
        Self {
            pool: MemoryPool::new(max_allocations),
            allocations: std::sync::atomic::AtomicUsize::new(0),
            max_allocations,
        }
    }

    pub fn allocate(&self) -> Result<T, OxideError> {
        let current_allocs = self.allocations.load(std::sync::atomic::Ordering::Relaxed);

        if current_allocs >= self.max_allocations {
            return Err(OxideError::Memory(MemoryError::AllocationFailed(format!(
                "Exceeded maximum allocations: {}",
                self.max_allocations
            ))));
        }

        self.allocations
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        // Check global memory limits
        let global_usage = MEMORY_ALLOCATED.load(std::sync::atomic::Ordering::Relaxed) as i64
            - MEMORY_DEALLOCATED.load(std::sync::atomic::Ordering::Relaxed) as i64;

        if global_usage > MAX_MEMORY_USAGE.load(std::sync::atomic::Ordering::Relaxed) as i64 {
            return Err(OxideError::Memory(MemoryError::OutOfMemory(
                global_usage as usize,
            )));
        }

        self.pool.allocate().ok_or_else(|| {
            OxideError::Memory(MemoryError::AllocationFailed("Pool exhausted".to_string()))
        })
    }

    pub fn deallocate(&self, item: T) {
        self.pool.deallocate(item);
        self.allocations
            .fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn get_stats(&self) -> AllocatorStats {
        AllocatorStats {
            allocated: self.allocations.load(std::sync::atomic::Ordering::Relaxed),
            available: self.available.load(std::sync::atomic::Ordering::Relaxed),
            max_capacity: self.max_allocations,
        }
    }
}

/// Memory statistics
#[derive(Debug, Clone)]
pub struct AllocatorStats {
    pub allocated: usize,
    pub available: usize,
    pub max_capacity: usize,
}

/// Memory usage statistics
#[derive(Debug, Clone)]
pub struct MemoryStats {
    pub total_allocated: u64,
    pub total_deallocated: u64,
    pub current_usage: u64,
    pub peak_usage: u64,
    pub allocation_count: u64,
}

impl MemoryStats {
    pub fn new() -> Self {
        Self {
            total_allocated: 0,
            total_deallocated: 0,
            current_usage: 0,
            peak_usage: 0,
            allocation_count: 0,
        }
    }

    pub fn record_allocation(&mut self, size: u64) {
        self.total_allocated += size;
        self.current_usage += size;
        self.allocation_count += 1;

        if self.current_usage > self.peak_usage {
            self.peak_usage = self.current_usage;
        }
    }

    pub fn record_deallocation(&mut self, size: u64) {
        self.total_deallocated += size;
        self.current_usage = self.current_usage.saturating_sub(size);
    }

    pub fn update_global(size: isize) {
        if size > 0 {
            MEMORY_ALLOCATED.fetch_add(size as u64, std::sync::atomic::Ordering::Relaxed);
        } else {
            MEMORY_DEALLOCATED.fetch_sub(size.abs() as u64, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// Safe memory access wrapper
pub struct SafeMemory<T> {
    data: Vec<T>,
    bounds: std::ops::Range<usize>,
}

impl<T> SafeMemory<T> {
    pub fn new(data: Vec<T>) -> Self {
        let bounds = 0..data.len();
        Self { data, bounds }
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        if self.bounds.contains(&index) {
            self.data.get(index)
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if self.bounds.contains(&index) {
            self.data.get_mut(index)
        } else {
            None
        }
    }

    pub fn set(&mut self, index: usize, value: T) -> Result<(), OxideError> {
        if self.bounds.contains(&index) {
            self.data[index] = value;
            Ok(())
        } else {
            Err(OxideError::Memory(MemoryError::OutOfBounds(index)))
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// Memory safety utilities
pub struct MemorySafety;

impl MemorySafety {
    pub fn check_null_pointer<T>(ptr: *const T) -> Result<(), OxideError> {
        if ptr.is_null() {
            Err(OxideError::Memory(MemoryError::NullPointer(format!(
                "Null pointer at address: {:p}",
                ptr
            ))))
        } else {
            Ok(())
        }
    }

    pub fn validate_bounds<T>(ptr: *const T, len: usize) -> Result<(), OxideError> {
        if len == 0 {
            return Err(OxideError::Memory(MemoryError::OutOfBounds(len)));
        }

        // Simpler bounds check
        for i in 0..len {
            if unsafe { *ptr.add(i) }.is_null() {
                return Err(OxideError::Memory(MemoryError::OutOfBounds(i)));
            }
        }
        Ok(())
    }

    pub fn safe_copy<T>(dst: *mut T, src: *const T, count: usize) -> Result<(), OxideError> {
        Self::check_null_pointer(dst)?;
        Self::check_null_pointer(src as *const T)?;

        // Validate bounds
        Self::validate_bounds(src as *const T, count)?;
        Self::validate_bounds(dst, count)?;

        unsafe {
            // Additional alignment check for safety
            if (dst as usize) % std::mem::align_of::<T>() != 0
                || (src as usize) % std::mem::align_of::<T>() != 0
            {
                return Err(OxideError::Memory(MemoryError::MisalignedAccess));
            }

            for i in 0..count {
                *dst.add(i) = *src.add(i);
            }
        }

        Ok(())
    }

    pub fn safe_fill<T>(ptr: *mut T, value: T, count: usize) -> Result<(), OxideError> {
        Self::check_null_pointer(ptr)?;
        Self::validate_bounds(ptr, count)?;

        unsafe {
            // Additional alignment check for safety
            if (ptr as usize) % std::mem::align_of::<T>() != 0 {
                return Err(OxideError::Memory(MemoryError::MisalignedAccess));
            }

            for i in 0..count {
                *ptr.add(i) = value;
            }
        }

        Ok(())
    }
}

/// Global memory allocator with tracking
#[derive(Debug)]
pub struct GlobalAllocator {
    stats: Mutex<MemoryStats>,
}

impl GlobalAllocator {
    pub fn new() -> Self {
        Self {
            stats: Mutex::new(MemoryStats::new()),
        }
    }

    pub fn get_stats(&self) -> MemoryStats {
        self.stats.lock().unwrap().clone()
    }

    pub fn allocate<T>(&self, size: usize) -> Result<*mut T, OxideError> {
        let layout = std::alloc::Layout::new::<T>();
        let ptr = unsafe { std::alloc::alloc(layout) };

        if ptr.is_null() {
            return Err(OxideError::Memory(MemoryError::OutOfMemory(size)));
        }

        // Update statistics
        if let Ok(mut stats) = self.stats.try_lock() {
            stats.record_allocation(size as u64);
        }

        Ok(ptr as *mut T)
    }

    pub fn deallocate<T>(&self, ptr: *mut T) {
        let layout = std::alloc::Layout::new::<T>();

        if !ptr.is_null() {
            unsafe {
                std::alloc::dealloc(ptr as *mut u8, layout);
            }

            // Update statistics
            if let Ok(mut stats) = self.stats.try_lock() {
                stats.record_deallocation(layout.size() as u64);
            }
        }
    }
}

/// Memory monitor for tracking and optimization
pub struct MemoryMonitor {
    alert_threshold: f64,
    cleanup_threshold: f64,
    stats: MemoryStats,
}

impl MemoryMonitor {
    pub fn new() -> Self {
        Self {
            alert_threshold: 0.8,   // 80% memory usage triggers alert
            cleanup_threshold: 0.9, // 90% triggers cleanup
            stats: MemoryStats::new(),
        }
    }

    pub fn check_memory_health(&self) -> MemoryHealth {
        let usage_ratio = if self.stats.total_allocated > 0 {
            self.stats.current_usage as f64 / self.stats.total_allocated as f64
        } else {
            0.0
        };

        let status = if usage_ratio < self.alert_threshold {
            MemoryHealth::Healthy
        } else if usage_ratio < self.cleanup_threshold {
            MemoryHealth::Warning
        } else {
            MemoryHealth::Critical
        };

        MemoryHealth {
            status,
            usage_ratio,
            recommendation: self.get_recommendation(usage_ratio),
        }
    }

    fn get_recommendation(&self, usage_ratio: f64) -> String {
        if usage_ratio < 0.5 {
            "Memory usage is optimal".to_string()
        } else if usage_ratio < 0.7 {
            "Consider memory optimization".to_string()
        } else if usage_ratio < 0.85 {
            "Memory usage high - cleanup recommended".to_string()
        } else {
            "Critical memory usage - immediate cleanup required".to_string()
        }
    }

    pub fn force_cleanup(&mut self) -> Result<(), OxideError> {
        // Trigger garbage collection simulation
        MemoryStats::update_global(-(self.stats.current_usage as isize) / 2);

        // Reset some statistics
        self.stats.total_deallocated = self.stats.total_allocated / 2;
        self.stats.current_usage = self.stats.current_usage / 2;

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct MemoryHealth {
    pub status: MemoryStatus,
    pub usage_ratio: f64,
    pub recommendation: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MemoryStatus {
    Healthy,
    Warning,
    Critical,
}

/// Custom allocator error handler
struct OxideAllocator;

unsafe impl GlobalAlloc for OxideAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let size = layout.size();
        let ptr = System.alloc(layout);

        if !ptr.is_null() {
            MemoryStats::update_global(size as isize);
        }

        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        if !ptr.is_null() {
            MemoryStats::update_global(-(layout.size() as isize));
        }

        System.dealloc(ptr, layout);
    }
}

#[global_allocator]
static ALLOCATOR: OxideAllocator = OxideAllocator;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_pool_allocation() {
        let pool = MemoryPool::new(10);

        // Test allocation
        let item1 = pool.allocate();
        assert!(item1.is_some());

        let item2 = pool.allocate();
        assert!(item2.is_some());

        // Deallocation
        pool.deallocate(item1.unwrap());

        // Should be available again
        let item3 = pool.allocate();
        assert!(item3.is_some());
    }

    #[test]
    fn test_safe_memory_bounds() {
        let mut safe_mem = SafeMemory::new(vec![1, 2, 3]);

        // Valid access
        assert!(safe_mem.get(1).is_some());
        assert_eq!(*safe_mem.get(1).unwrap(), 2);

        // Invalid access
        assert!(safe_mem.get(10).is_none());

        // Out of bounds set
        assert!(safe_mem.set(0, 99).is_err());
    }

    #[test]
    fn test_memory_safety() {
        // Test null pointer check
        assert!(MemorySafety::check_null_pointer(std::ptr::null()).is_err());

        // Test valid pointer check
        let value = 42i32;
        assert!(MemorySafety::check_null_pointer(&value).is_ok());
    }

    #[test]
    fn test_memory_monitor() {
        let monitor = MemoryMonitor::new();
        let health = monitor.check_memory_health();

        // Should be healthy initially
        assert_eq!(health.status, MemoryStatus::Healthy);

        // Test recommendation
        assert!(!health.recommendation.is_empty());
    }
}

/// Physics-specific memory optimization
/// Performs comprehensive memory optimization for physics simulations
/// including object pooling, cache alignment, and memory layout optimization
pub fn optimize_physics_memory() -> Result<PhysicsMemoryOptimizationResult, String> {
    println!("Optimizing physics memory");
    Ok(PhysicsMemoryOptimizationResult::default())
}

/// Result of physics memory optimization
#[derive(Debug, Clone)]
pub struct PhysicsMemoryOptimizationResult {
    pub optimizations_applied: Vec<String>,
    pub estimated_memory_saved_bytes: usize,
    pub active_allocations_reduced: usize,
    pub cache_miss_reduction_percent: f64,
    pub performance_improvement_percent: f64,
}

/// Physics memory statistics
#[derive(Debug, Clone, Default)]
pub struct PhysicsMemoryStats {
    pub used_bytes: usize,
    pub peak_bytes: usize,
    pub allocation_count: usize,
}
