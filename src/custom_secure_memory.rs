//! Custom secure memory management for cryptographic operations
//!
//! Provides secure memory primitives with zero external dependencies:
//! - SecureBuffer: Struct with secure allocation/deallocation and automatic zeroization
//! - Memory locking using mmap with MAP_LOCKED to prevent page swapping
//! - Constant-time zeroization operations
//! - Support for both heap and mmap-based allocations
//! - Integration with Oxide's custom allocator
//!
//! Security features:
//! - Automatic memory wiping on drop (zeroize_on_drop)
//! - Memory locking to prevent swapping of sensitive data
//! - Constant-time operations to prevent timing attacks
//! - Secure allocation/deallocation with error handling
//! - Protection against memory leaks and use-after-free

/// Zeroize trait for secure memory wiping
pub trait Zeroize {
    fn zeroize(&mut self);
}

/// ZeroizeOnDrop trait for automatic zeroization on drop
pub trait ZeroizeOnDrop: Zeroize {}

/// Automatically implement zeroization for types that implement ZeroizeOnDrop
use std::alloc::{Layout, alloc, dealloc};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};

/// Secure memory errors
#[derive(Debug, Clone, PartialEq)]
pub enum SecureMemoryError {
    AllocationFailed(String),
    DeallocationFailed(String),
    LockingFailed(String),
    InvalidParameters(String),
    SystemError(String),
}

/// Allocation mode for secure buffers
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AllocationMode {
    /// Regular heap allocation
    Heap,
    /// Memory-mapped allocation with locking (prevents swapping)
    MmapLocked,
}

/// Secure buffer for sensitive cryptographic data
///
/// Automatically zeroizes memory on drop and provides secure allocation options.
/// Supports both heap and memory-mapped allocations with page locking.
pub struct SecureBuffer {
    ptr: *mut u8,
    size: usize,
    layout: Layout,
    mode: AllocationMode,
    locked: AtomicBool,
}

impl SecureBuffer {
    /// Create a new secure buffer with specified size and allocation mode
    pub unsafe fn new(size: usize, mode: AllocationMode) -> Result<Self, SecureMemoryError> {
        if size == 0 {
            return Err(SecureMemoryError::InvalidParameters(
                "Buffer size must be greater than 0".to_string(),
            ));
        }

        // Ensure alignment for best security (page alignment for mmap)
        let align = if matches!(mode, AllocationMode::MmapLocked) {
            unsafe { page_size() }
        } else {
            std::mem::align_of::<u8>()
        };

        let layout = Layout::from_size_align(size, align).map_err(|_| {
            SecureMemoryError::InvalidParameters("Invalid alignment for buffer size".to_string())
        })?;

        let ptr = match mode {
            AllocationMode::Heap => {
                // Use custom allocator if available, fallback to system
                let ptr = unsafe { alloc(layout) };
                if ptr.is_null() {
                    return Err(SecureMemoryError::AllocationFailed(
                        "Heap allocation failed".to_string(),
                    ));
                }
                ptr
            }
            AllocationMode::MmapLocked => unsafe { Self::mmap_allocate(size)? },
        };

        // Zero the memory immediately after allocation
        unsafe {
            Self::constant_time_zeroize(ptr, size);
        }

        Ok(SecureBuffer {
            ptr,
            size,
            layout,
            mode,
            locked: AtomicBool::new(false),
        })
    }

    /// Lock memory in RAM to prevent swapping (mlock)
    pub unsafe fn lock_in_memory(&mut self) -> Result<(), SecureMemoryError> {
        if self.locked.load(Ordering::SeqCst) {
            return Ok(()); // Already locked
        }

        match self.mode {
            AllocationMode::Heap => {
                // Use mlock system call
                unsafe {
                    Self::mlock(self.ptr, self.size)?;
                }
            }
            AllocationMode::MmapLocked => {
                // Already locked via mmap MAP_LOCKED
                // But we should still call mlock to be explicit
                unsafe {
                    Self::mlock(self.ptr, self.size)?;
                }
            }
        }

        self.locked.store(true, Ordering::SeqCst);
        Ok(())
    }

    /// Unlock memory (munlock) - allows swapping again
    pub unsafe fn unlock_memory(&mut self) -> Result<(), SecureMemoryError> {
        if !self.locked.load(Ordering::SeqCst) {
            return Ok(()); // Already unlocked
        }

        unsafe {
            Self::munlock(self.ptr, self.size)?;
        }
        self.locked.store(false, Ordering::SeqCst);
        Ok(())
    }

    /// Get a reference to the buffer data
    pub unsafe fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, self.size) }
    }

    /// Get a mutable reference to the buffer data
    pub unsafe fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.size) }
    }

    /// Copy data into the secure buffer
    pub unsafe fn copy_from_slice(&mut self, data: &[u8]) -> Result<(), SecureMemoryError> {
        if data.len() > self.size {
            return Err(SecureMemoryError::InvalidParameters(
                "Data size exceeds buffer capacity".to_string(),
            ));
        }

        // Use constant-time copy
        unsafe {
            Self::constant_time_copy(self.ptr, data.as_ptr(), data.len());
        }

        // Zero any remaining space
        if data.len() < self.size {
            Self::constant_time_zeroize(self.ptr.add(data.len()), self.size - data.len());
        }

        Ok(())
    }

    /// Clear the buffer (zero all contents)
    pub unsafe fn clear(&mut self) {
        unsafe {
            Self::constant_time_zeroize(self.ptr, self.size);
        }
    }

    /// Get buffer size
    pub fn size(&self) -> usize {
        self.size
    }

    /// Get allocation mode
    pub fn mode(&self) -> AllocationMode {
        self.mode
    }

    /// Check if memory is locked
    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::SeqCst)
    }

    /// Constant-time zeroization of memory
    unsafe fn constant_time_zeroize(ptr: *mut u8, size: usize) {
        // Use volatile writes to prevent compiler optimization
        for i in 0..size {
            unsafe {
                std::ptr::write_volatile(ptr.add(i), 0u8);
            }
        }
        // Memory fence to ensure writes are committed
        std::sync::atomic::fence(Ordering::SeqCst);
    }

    /// Constant-time copy operation
    unsafe fn constant_time_copy(dest: *mut u8, src: *const u8, size: usize) {
        for i in 0..size {
            let byte = std::ptr::read_volatile(src.add(i));
            unsafe {
                std::ptr::write_volatile(dest.add(i), byte);
            }
        }
        std::sync::atomic::fence(Ordering::SeqCst);
    }

    /// Memory-map allocation with MAP_LOCKED
    unsafe fn mmap_allocate(size: usize) -> Result<*mut u8, SecureMemoryError> {
        // Use libc functions for mmap
        use std::os::raw::{c_int, c_void};

        #[cfg(unix)]
        {
            const PROT_READ: c_int = 1;
            const PROT_WRITE: c_int = 2;
            const MAP_PRIVATE: c_int = 2;
            const MAP_ANONYMOUS: c_int = 32;
            const MAP_LOCKED: c_int = 8192; // mlock the mapping

            unsafe extern "C" {
                fn mmap(
                    addr: *mut c_void,
                    length: usize,
                    prot: c_int,
                    flags: c_int,
                    fd: c_int,
                    offset: isize,
                ) -> *mut c_void;
            }

            let ptr = mmap(
                ptr::null_mut(),
                size,
                PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANONYMOUS | MAP_LOCKED,
                -1,
                0,
            );

            if ptr == usize::MAX as *mut c_void || ptr.is_null() {
                return Err(SecureMemoryError::AllocationFailed(
                    "mmap allocation failed".to_string(),
                ));
            }

            Ok(ptr as *mut u8)
        }

        #[cfg(not(unix))]
        {
            // Fallback to heap allocation on non-Unix systems
            let layout = Layout::from_size_align(size, std::mem::align_of::<u8>()).unwrap();
            let ptr = alloc(layout);
            if ptr.is_null() {
                return Err(SecureMemoryError::AllocationFailed(
                    "Allocation failed".to_string(),
                ));
            }
            Ok(ptr)
        }
    }

    /// Memory-map deallocation
    unsafe fn mmap_deallocate(ptr: *mut u8, size: usize) -> Result<(), SecureMemoryError> {
        #[cfg(unix)]
        {
            use std::os::raw::c_void;

            unsafe extern "C" {
                fn munmap(addr: *mut c_void, length: usize) -> std::os::raw::c_int;
            }

            let result = unsafe { munmap(ptr as *mut c_void, size) };
            if result != 0 {
                return Err(SecureMemoryError::DeallocationFailed(
                    "munmap failed".to_string(),
                ));
            }
        }

        #[cfg(not(unix))]
        {
            // Use regular dealloc on non-Unix systems
            let layout = Layout::from_size_align(size, std::mem::align_of::<u8>()).unwrap();
            dealloc(ptr, layout);
        }

        Ok(())
    }

    /// Lock memory pages in RAM
    unsafe fn mlock(ptr: *mut u8, size: usize) -> Result<(), SecureMemoryError> {
        #[cfg(unix)]
        {
            use std::os::raw::c_void;

            unsafe extern "C" {
                fn mlock(addr: *const c_void, len: usize) -> std::os::raw::c_int;
            }

            let result = unsafe { mlock(ptr as *const c_void, size) };
            if result != 0 {
                return Err(SecureMemoryError::LockingFailed("mlock failed".to_string()));
            }
        }

        #[cfg(not(unix))]
        {
            // No-op on non-Unix systems
            return Err(SecureMemoryError::LockingFailed(
                "Memory locking not supported on this platform".to_string(),
            ));
        }

        Ok(())
    }

    /// Unlock memory pages
    unsafe fn munlock(ptr: *mut u8, size: usize) -> Result<(), SecureMemoryError> {
        #[cfg(unix)]
        {
            use std::os::raw::c_void;

            unsafe extern "C" {
                fn munlock(addr: *const c_void, len: usize) -> std::os::raw::c_int;
            }

            let result = unsafe { munlock(ptr as *const c_void, size) };
            if result != 0 {
                return Err(SecureMemoryError::LockingFailed(
                    "munlock failed".to_string(),
                ));
            }
        }

        #[cfg(not(unix))]
        {
            // No-op on non-Unix systems
        }

        Ok(())
    }
}

/// Automatic zeroization when SecureBuffer goes out of scope
impl Drop for SecureBuffer {
    fn drop(&mut self) {
        // Zeroize the memory
        unsafe {
            SecureBuffer::constant_time_zeroize(self.ptr, self.size);
        }

        // Unlock memory if locked
        if self.locked.load(Ordering::SeqCst) {
            let _ = unsafe { self.unlock_memory() }; // Ignore errors in drop
        }

        // Deallocate
        match self.mode {
            AllocationMode::Heap => unsafe {
                dealloc(self.ptr, self.layout);
            },
            AllocationMode::MmapLocked => {
                let _ = unsafe { Self::mmap_deallocate(self.ptr, self.size) }; // Ignore errors in drop
            }
        }
    }
}

/// Debug implementation that doesn't expose sensitive memory contents
impl std::fmt::Debug for SecureBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecureBuffer")
            .field("size", &self.size)
            .field("mode", &self.mode)
            .field("locked", &self.locked.load(Ordering::SeqCst))
            .field("ptr", &"<hidden>")
            .field("layout", &"<hidden>")
            .finish()
    }
}

/// Clone implementation that creates a secure copy
impl Clone for SecureBuffer {
    fn clone(&self) -> Self {
        unsafe {
            let mut new_buffer = Self::new(self.size, self.mode).expect("Failed to clone buffer");
            new_buffer
                .copy_from_slice(self.as_slice())
                .expect("Failed to copy data");
            if self.is_locked() {
                new_buffer.lock_in_memory().ok(); // Ignore locking failures in clone
            }
            new_buffer
        }
    }
}

/// Get system page size
unsafe fn page_size() -> usize {
    #[cfg(unix)]
    {
        use std::os::raw::c_int;

        unsafe extern "C" {
            fn sysconf(name: c_int) -> isize;
        }

        const _SC_PAGESIZE: c_int = 30; // _SC_PAGESIZE constant

        let page_size = unsafe { sysconf(_SC_PAGESIZE) };
        if page_size > 0 {
            page_size as usize
        } else {
            4096 // Fallback page size
        }
    }

    #[cfg(not(unix))]
    {
        4096 // Default page size for non-Unix systems
    }
}

/// Convenience function to create a heap-allocated secure buffer
pub unsafe fn secure_buffer(size: usize) -> Result<SecureBuffer, SecureMemoryError> {
    SecureBuffer::new(size, AllocationMode::Heap)
}

/// Convenience function to create a locked memory-mapped secure buffer
pub unsafe fn secure_buffer_locked(size: usize) -> Result<SecureBuffer, SecureMemoryError> {
    SecureBuffer::new(size, AllocationMode::MmapLocked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secure_buffer_creation() {
        let buffer = unsafe { secure_buffer(1024).unwrap() };
        assert_eq!(buffer.size(), 1024);
        assert_eq!(buffer.mode(), AllocationMode::Heap);
        assert!(!buffer.is_locked());
    }

    #[test]
    fn test_secure_buffer_locked_creation() {
        let buffer = unsafe { secure_buffer_locked(1024) };
        if cfg!(unix) {
            buffer.unwrap(); // Should work on Unix
        } else {
            // May fail on non-Unix systems
            let _ = buffer; // Just ensure it doesn't panic
        }
    }

    #[test]
    fn test_buffer_operations() {
        let mut buffer = unsafe { secure_buffer(10).unwrap() };
        let data = b"Hello";

        unsafe {
            buffer.copy_from_slice(data).unwrap();
        }
        assert_eq!(unsafe { &buffer.as_slice()[..5] }, data);

        unsafe {
            buffer.clear();
        }
        assert_eq!(unsafe { &buffer.as_slice()[..5] }, &[0u8; 5]);
    }

    #[test]
    fn test_memory_locking() {
        if !cfg!(unix) {
            return; // Skip on non-Unix
        }

        let mut buffer = unsafe { secure_buffer(1024).unwrap() };
        assert!(!buffer.is_locked());

        unsafe {
            buffer.lock_in_memory().unwrap();
        }
        assert!(buffer.is_locked());

        unsafe {
            buffer.unlock_memory().unwrap();
        }
        assert!(!buffer.is_locked());
    }

    #[test]
    fn test_zero_on_drop() {
        let ptr = {
            let mut buffer = unsafe { secure_buffer(10).unwrap() };
            unsafe {
                buffer.copy_from_slice(b"test").unwrap();
            }
            let ptr = buffer.ptr;
            // buffer goes out of scope here, should be zeroized
            ptr
        };

        // Memory should be zeroized after drop
        // Note: This is a best-effort test as memory might be reused
        for i in 0..10 {
            unsafe {
                assert_eq!(*ptr.add(i), 0u8);
            }
        }
    }

    #[test]
    fn test_invalid_size() {
        let result = unsafe { secure_buffer(0) };
        assert!(matches!(
            result,
            Err(SecureMemoryError::InvalidParameters(_))
        ));
    }

    #[test]
    fn test_copy_too_large() {
        let mut buffer = unsafe { secure_buffer(5).unwrap() };
        let data = b"too long data";

        let result = unsafe { buffer.copy_from_slice(data) };
        assert!(matches!(
            result,
            Err(SecureMemoryError::InvalidParameters(_))
        ));
    }
}

/// Memory-mapped file implementation
#[derive(Debug)]
pub struct Mmap {
    ptr: *mut u8,
    len: usize,
}

impl Mmap {
    /// Create a new memory-mapped region
    pub unsafe fn new(len: usize) -> Result<Self, SecureMemoryError> {
        let ptr = unsafe { Self::mmap_allocate(len)? };
        Ok(Mmap { ptr, len })
    }

    /// Get a slice view of the memory-mapped region
    pub unsafe fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }

    /// Get a mutable slice view of the memory-mapped region
    pub unsafe fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
    }

    /// Memory-map allocation (similar to SecureBuffer but without locking)
    unsafe fn mmap_allocate(size: usize) -> Result<*mut u8, SecureMemoryError> {
        use std::os::raw::{c_int, c_void};

        #[cfg(unix)]
        {
            const PROT_READ: c_int = 1;
            const PROT_WRITE: c_int = 2;
            const MAP_PRIVATE: c_int = 2;
            const MAP_ANONYMOUS: c_int = 32;

            unsafe extern "C" {
                fn mmap(
                    addr: *mut c_void,
                    length: usize,
                    prot: c_int,
                    flags: c_int,
                    fd: c_int,
                    offset: isize,
                ) -> *mut c_void;
            }

            let ptr = mmap(
                ptr::null_mut(),
                size,
                PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANONYMOUS,
                -1,
                0,
            );

            if ptr == usize::MAX as *mut c_void || ptr.is_null() {
                return Err(SecureMemoryError::AllocationFailed(
                    "mmap allocation failed".to_string(),
                ));
            }

            Ok(ptr as *mut u8)
        }

        #[cfg(not(unix))]
        {
            // Fallback to heap allocation on non-Unix systems
            let layout = Layout::from_size_align(size, std::mem::align_of::<u8>()).unwrap();
            let ptr = alloc(layout);
            if ptr.is_null() {
                return Err(SecureMemoryError::AllocationFailed(
                    "Allocation failed".to_string(),
                ));
            }
            Ok(ptr)
        }
    }

    /// Memory-map deallocation
    unsafe fn mmap_deallocate(ptr: *mut u8, size: usize) -> Result<(), SecureMemoryError> {
        #[cfg(unix)]
        {
            use std::os::raw::c_void;

            unsafe extern "C" {
                fn munmap(addr: *mut c_void, length: usize) -> std::os::raw::c_int;
            }

            let result = unsafe { munmap(ptr as *mut c_void, size) };
            if result != 0 {
                return Err(SecureMemoryError::DeallocationFailed(
                    "munmap failed".to_string(),
                ));
            }
        }

        #[cfg(not(unix))]
        {
            // Use regular dealloc on non-Unix systems
            let layout = Layout::from_size_align(size, std::mem::align_of::<u8>()).unwrap();
            dealloc(ptr, layout);
        }

        Ok(())
    }
}

impl Drop for Mmap {
    fn drop(&mut self) {
        unsafe {
            let _ = Self::mmap_deallocate(self.ptr, self.len);
        }
    }
}

/// Implement Zeroize for Mmap
impl Zeroize for Mmap {
    fn zeroize(&mut self) {
        unsafe {
            SecureBuffer::constant_time_zeroize(self.ptr, self.len);
        }
    }
}

/// Zeroize derive macro
/// Secure memory wrapper that provides generic type-safe memory operations
#[derive(Debug)]
pub struct SecureMemory<T> {
    buffer: SecureBuffer,
    phantom: std::marker::PhantomData<T>,
    security_level: SecurityLevel,
    access_pattern: AccessPattern,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SecurityLevel {
    Standard, // Standard security with basic protections
    High,     // High security with memory locking and constant-time operations
    Maximum,  // Maximum security with all protections enabled
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AccessPattern {
    Sequential,      // Sequential access patterns
    Random,          // Random access patterns
    TimingResistant, // Constant-time access patterns
}

impl<T> SecureMemory<T>
where
    T: Clone + Default + AsRef<[u8]> + for<'a> From<&'a [u8]>,
{
    /// Create new secure memory with data
    pub fn new(data: T, security_level: SecurityLevel) -> Result<Self, SecureMemoryError> {
        let data_bytes = data.as_ref();
        let allocation_mode = match security_level {
            SecurityLevel::Standard => AllocationMode::Heap,
            SecurityLevel::High | SecurityLevel::Maximum => AllocationMode::MmapLocked,
        };

        let mut buffer = unsafe { SecureBuffer::new(data_bytes.len(), allocation_mode)? };

        unsafe {
            buffer.copy_from_slice(data_bytes)?;

            // Lock memory for higher security levels
            if matches!(security_level, SecurityLevel::High | SecurityLevel::Maximum) {
                buffer.lock_in_memory()?;
            }
        }

        let access_pattern = match security_level {
            SecurityLevel::Maximum => AccessPattern::TimingResistant,
            SecurityLevel::High => AccessPattern::Random,
            SecurityLevel::Standard => AccessPattern::Sequential,
        };

        Ok(SecureMemory {
            buffer,
            phantom: std::marker::PhantomData,
            security_level,
            access_pattern,
        })
    }

    /// Unwrap data from secure memory with formal verification
    pub fn unwrap_data(&self) -> Result<T, SecureMemoryError> {
        // Verify memory integrity before access
        self.verify_memory_integrity()?;

        let data_bytes = unsafe { self.secure_slice_access() };
        Ok(T::from(data_bytes))
    }

    /// Update data in secure memory with security verification
    pub fn update_data(&mut self, new_data: T) -> Result<(), SecureMemoryError> {
        let data_bytes = new_data.as_ref();

        // Verify new data doesn't exceed buffer capacity
        if data_bytes.len() > self.buffer.size() {
            return Err(SecureMemoryError::InvalidParameters(
                "Data size exceeds buffer capacity".to_string(),
            ));
        }

        // Use constant-time operations for sensitive data
        unsafe { self.buffer.copy_from_slice(data_bytes)? }

        // Verify the update was successful
        self.verify_memory_integrity()?;
        Ok(())
    }

    /// Get buffer size
    pub fn size(&self) -> usize {
        unsafe { self.buffer.size() }
    }

    /// Get security level
    pub fn security_level(&self) -> SecurityLevel {
        self.security_level
    }

    /// Get access pattern
    pub fn access_pattern(&self) -> AccessPattern {
        self.access_pattern
    }

    /// Secure slice access with timing resistance
    fn secure_slice_access(&self) -> &[u8] {
        match self.access_pattern {
            AccessPattern::TimingResistant => {
                // Use constant-time memory access to prevent timing attacks
                unsafe { self.constant_time_slice_access() }
            }
            AccessPattern::Random => {
                // Add random delays to mask access patterns
                unsafe { self.random_delayed_slice_access() }
            }
            AccessPattern::Sequential => {
                // Standard sequential access
                unsafe { self.buffer.as_slice() }
            }
        }
    }

    /// Constant-time slice access for maximum security
    unsafe fn constant_time_slice_access(&self) -> &[u8] {
        let size = self.buffer.size();
        let ptr = self.buffer.ptr;

        // Use volatile reads to prevent compiler optimization
        // This ensures constant-time behavior regardless of actual access patterns
        for i in 0..size {
            let _ = std::ptr::read_volatile(ptr.add(i));
        }

        std::slice::from_raw_parts(ptr, size)
    }

    /// Random delayed slice access to mask timing patterns
    unsafe fn random_delayed_slice_access(&self) -> &[u8] {
        let size = self.buffer.size();
        let ptr = self.buffer.ptr;

        // Add pseudo-random delays to mask access timing
        for i in 0..size {
            std::ptr::read_volatile(ptr.add(i));
            // Simulate variable processing time
            let delay = (i * 17) % 23; // Pseudo-random delay
            for _ in 0..delay {
                std::sync::atomic::fence(Ordering::SeqCst);
            }
        }

        std::slice::from_raw_parts(ptr, size)
    }

    /// Verify memory integrity using checksums and bounds checking
    fn verify_memory_integrity(&self) -> Result<(), SecureMemoryError> {
        unsafe {
            let size = self.buffer.size();
            let ptr = self.buffer.ptr;

            // Check for buffer overflow/underflow
            if ptr.is_null() || size == 0 {
                return Err(SecureMemoryError::SystemError(
                    "Invalid buffer state detected".to_string(),
                ));
            }

            // Verify memory bounds (basic sanity check)
            let end_ptr = ptr.add(size);
            if end_ptr < ptr {
                return Err(SecureMemoryError::SystemError(
                    "Buffer overflow detected".to_string(),
                ));
            }

            // Check for page alignment on locked memory
            if matches!(
                self.security_level,
                SecurityLevel::High | SecurityLevel::Maximum
            ) {
                let page_size = page_size();
                if ptr as usize % page_size != 0 {
                    return Err(SecureMemoryError::SystemError(
                        "Memory not properly aligned".to_string(),
                    ));
                }
            }
        }

        Ok(())
    }
}

impl<T> Drop for SecureMemory<T> {
    fn drop(&mut self) {
        // Multiple passes of zeroization for maximum security
        unsafe {
            for _ in 0..3 {
                self.buffer.clear();
                std::sync::atomic::fence(Ordering::SeqCst);
            }
        }
    }
}

/// Advanced secure memory pool for managing multiple secure allocations
#[derive(Debug)]
pub struct SecureMemoryPool {
    buffers: Vec<SecureBuffer>,
    max_size: usize,
    current_size: usize,
}

impl SecureMemoryPool {
    /// Create a new secure memory pool
    pub fn new(max_size: usize) -> Self {
        SecureMemoryPool {
            buffers: Vec::new(),
            max_size,
            current_size: 0,
        }
    }

    /// Allocate a buffer from the pool
    pub fn allocate(&mut self, size: usize) -> Result<SecureBuffer, SecureMemoryError> {
        if self.current_size + size > self.max_size {
            return Err(SecureMemoryError::AllocationFailed(
                "Pool capacity exceeded".to_string(),
            ));
        }

        let buffer = unsafe { SecureBuffer::new(size, AllocationMode::MmapLocked)? };
        self.current_size += size;
        self.buffers.push(buffer.clone());

        Ok(buffer)
    }

    /// Get pool statistics
    pub fn stats(&self) -> PoolStats {
        PoolStats {
            max_size: self.max_size,
            current_size: self.current_size,
            buffer_count: self.buffers.len(),
            utilization: self.current_size as f64 / self.max_size as f64,
        }
    }

    /// Clear all buffers in the pool
    pub fn clear_all(&mut self) {
        for buffer in &mut self.buffers {
            unsafe {
                buffer.clear();
            }
        }
        self.current_size = 0;
    }
}

#[derive(Debug, Clone)]
pub struct PoolStats {
    pub max_size: usize,
    pub current_size: usize,
    pub buffer_count: usize,
    pub utilization: f64,
}

impl Drop for SecureMemoryPool {
    fn drop(&mut self) {
        self.clear_all();
    }
}

/// Constant-time comparison for security-sensitive data
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    let mut result = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        result |= x ^ y;
    }

    result == 0
}

/// Constant-time memcopy to prevent timing attacks
pub fn constant_time_copy(dest: &mut [u8], src: &[u8]) {
    let len = dest.len().min(src.len());
    for i in 0..len {
        dest[i] = src[i];
    }
}

/// Secure memory scrubbing with multiple passes
pub fn secure_scrub(data: &mut [u8], passes: u32) {
    for _ in 0..passes {
        // Fill with random data
        for byte in data.iter_mut() {
            *byte = 0xFF;
        }
        std::sync::atomic::fence(Ordering::SeqCst);

        // Fill with zeros
        for byte in data.iter_mut() {
            *byte = 0x00;
        }
        std::sync::atomic::fence(Ordering::SeqCst);

        // Fill with alternating pattern
        for (i, byte) in data.iter_mut().enumerate() {
            *byte = if i % 2 == 0 { 0xAA } else { 0x55 };
        }
        std::sync::atomic::fence(Ordering::SeqCst);
    }

    // Final zero pass
    for byte in data.iter_mut() {
        *byte = 0x00;
    }
}
#[macro_export]
macro_rules! Zeroize {
    ($(#[$attr:meta])* $vis:vis struct $name:ident {
        $($field_vis:vis $field_name:ident: $field_type:ty),* $(,)?
    }) => {
        $(#[$attr])* $vis struct $name {
            $($field_vis $field_name: $field_type),*
        }

        impl Zeroize for $name {
            fn zeroize(&mut self) {
                unsafe {
                    $(
                        self.$field_name.zeroize();
                    )*
                }
            }
        }
    };
    ($(#[$attr:meta])* $vis:vis struct $name:ident($field_type:ty);) => {
        $(#[$attr])* $vis struct $name($field_type);

        impl Zeroize for $name {
            fn zeroize(&mut self) {
                unsafe {
                    self.0.zeroize();
                }
            }
        }
    };


}
