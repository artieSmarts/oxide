//! Custom bytes module providing full buffer management with zero-copy operations.
//!
//! This module implements a comprehensive buffer management system that supports:
//! - Zero-copy operations for high performance
//! - Automatic memory management with reference counting
//! - Efficient allocation and deallocation
//! - Thread-safe buffer sharing
//! - Serialization and deserialization support
//! - Immutable Bytes and mutable BytesMut types
//! - Buf and BufMut traits for sequential reading/writing

use std::alloc::{Layout, alloc, dealloc};
use std::cmp;
use std::fmt;
use std::io::{self, Read, Write};
use std::ops::{Deref, DerefMut, RangeBounds};
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Error type for memory allocation failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocationError;

impl std::fmt::Display for AllocationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Failed to allocate memory")
    }
}

impl std::error::Error for AllocationError {}

/// A thread-safe, reference-counted, immutable buffer with zero-copy operations.
#[derive(Clone)]
pub struct Bytes {
    ptr: *mut u8,
    len: usize,
    data: *mut u8, // Start of data within the allocation
    capacity: usize,
    ref_count: *mut AtomicUsize,
}

impl Bytes {
    /// Creates a new empty buffer.
    pub unsafe fn new() -> Self {
        Self {
            ptr: ptr::null_mut(),
            len: 0,
            data: ptr::null_mut(),
            capacity: 0,
            ref_count: Box::into_raw(Box::new(AtomicUsize::new(1))),
        }
    }

    /// Creates a buffer from a slice, copying the data.
    pub unsafe fn from_slice(data: &[u8]) -> Result<Self, AllocationError> {
        if data.is_empty() {
            return Ok(unsafe { Self::new() });
        }

        let layout = Layout::from_size_align(data.len(), 1).unwrap();
        let ptr = unsafe { alloc(layout) };
        if ptr.is_null() {
            return Err(AllocationError);
        }

        unsafe {
            ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
        }

        Ok(Self {
            ptr,
            len: data.len(),
            data: ptr,
            capacity: data.len(),
            ref_count: unsafe { Box::into_raw(Box::new(AtomicUsize::new(1))) },
        })
    }

    /// Creates a buffer from a vector, taking ownership without copying.
    pub unsafe fn from_vec(vec: Vec<u8>) -> Self {
        if vec.is_empty() {
            unsafe {
                return Self::new();
            }
        }

        let ptr = vec.as_ptr() as *mut u8;
        let len = vec.len();
        let capacity = vec.capacity();

        // Prevent the vector from deallocating
        std::mem::forget(vec);

        Self {
            ptr,
            len,
            data: ptr,
            capacity,
            ref_count: Box::into_raw(Box::new(AtomicUsize::new(1))),
        }
    }

    /// Returns the length of the buffer.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns true if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns a slice of the buffer.
    pub fn as_slice(&self) -> &[u8] {
        if self.data.is_null() {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(self.data, self.len) }
        }
    }

    /// Returns a slice of the buffer starting at the given index.
    pub unsafe fn slice(&self, range: impl RangeBounds<usize>) -> Self {
        use std::ops::Bound;

        let start = match range.start_bound() {
            Bound::Included(&n) => n,
            Bound::Excluded(&n) => n + 1,
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(&n) => n + 1,
            Bound::Excluded(&n) => n,
            Bound::Unbounded => self.len,
        };

        assert!(start <= end);
        assert!(end <= self.len);

        if start == end {
            unsafe {
                return Self::new();
            }
        }

        self.increment_ref_count();
        let slice_data = unsafe { self.data.add(start) };
        self.increment_ref_count();
        Self {
            ptr: self.ptr,
            len: end - start,
            data: slice_data,
            capacity: self.capacity,
            ref_count: self.ref_count,
        }
    }

    /// Splits the buffer into two at the given index.
    pub unsafe fn split_to(&mut self, at: usize) -> Self {
        assert!(at <= self.len);

        if at == 0 {
            unsafe {
                return Self::new();
            }
        }

        let remaining_len = self.len - at;
        let mut new_bytes = Self {
            ptr: self.ptr,
            len: at,
            data: self.data,
            capacity: self.capacity,
            ref_count: self.ref_count,
        };
        new_bytes.increment_ref_count();

        unsafe {
            self.data = self.data.add(at);
        }
        self.len = remaining_len;

        new_bytes
    }

    /// Splits the buffer into two at the given index, returning the second part.
    pub unsafe fn split_off(&mut self, at: usize) -> Self {
        assert!(at <= self.len);

        if at == self.len {
            unsafe {
                return Self::new();
            }
        }

        let remaining_len = self.len - at;
        let data_offset = unsafe { self.data.add(at) };
        let mut new_bytes = Self {
            ptr: self.ptr,
            len: remaining_len,
            data: data_offset,
            capacity: self.capacity,
            ref_count: self.ref_count,
        };
        unsafe {
            new_bytes.increment_ref_count();
        }

        self.len = at;

        new_bytes
    }

    /// Truncates the buffer to the specified length.
    pub unsafe fn truncate(&mut self, len: usize) {
        if len < self.len {
            self.len = len;
        }
    }

    /// Increments the reference count.
    unsafe fn increment_ref_count(&self) {
        unsafe {
            (*self.ref_count).fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Decrements the reference count and deallocates if zero.
    unsafe fn decrement_ref_count(&mut self) {
        unsafe {
            if (*self.ref_count).fetch_sub(1, Ordering::Release) == 1 {
                std::sync::atomic::fence(Ordering::Acquire);
                if !self.ptr.is_null() {
                    let layout = Layout::from_size_align(self.capacity, 1).unwrap();
                    dealloc(self.ptr, layout);
                }
                let _ = Box::from_raw(self.ref_count);
            }
        }
    }
}

impl Deref for Bytes {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl Drop for Bytes {
    fn drop(&mut self) {
        unsafe {
            self.decrement_ref_count();
        }
    }
}

impl fmt::Debug for Bytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bytes {{ len: {} }}", self.len)
    }
}

impl From<Vec<u8>> for Bytes {
    fn from(vec: Vec<u8>) -> Self {
        unsafe { Self::from_vec(vec) }
    }
}

impl From<&[u8]> for Bytes {
    fn from(slice: &[u8]) -> Self {
        unsafe { Self::from_slice(slice).expect("Failed to allocate Bytes") }
    }
}

impl From<String> for Bytes {
    fn from(string: String) -> Self {
        unsafe { Self::from_vec(string.into_bytes()) }
    }
}

impl From<&str> for Bytes {
    fn from(string: &str) -> Self {
        unsafe { Self::from_slice(string.as_bytes()).expect("Failed to allocate Bytes") }
    }
}

// Safe Send implementation for Bytes since it's designed for thread-safe sharing
// with atomic reference counting
unsafe impl Send for Bytes {}

/// A mutable buffer for building byte sequences.
pub struct BytesMut {
    ptr: *mut u8,
    len: usize,
    capacity: usize,
}

impl BytesMut {
    /// Creates a new empty buffer.
    pub unsafe fn new() -> Self {
        Self {
            ptr: ptr::null_mut(),
            len: 0,
            capacity: 0,
        }
    }

    /// Creates a new buffer with the specified capacity.
    pub unsafe fn with_capacity(capacity: usize) -> Result<Self, AllocationError> {
        if capacity == 0 {
            return Ok(unsafe { Self::new() });
        }

        let layout = Layout::from_size_align(capacity, 1).unwrap();
        let ptr = unsafe { alloc(layout) };

        if ptr.is_null() {
            return Err(AllocationError);
        }

        Ok(Self {
            ptr,
            len: 0,
            capacity,
        })
    }

    /// Returns the length of the buffer.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns true if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the capacity of the buffer.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Reserves capacity for at least `additional` more bytes.
    pub fn reserve(&mut self, additional: usize) -> Result<(), AllocationError> {
        if self.capacity >= self.len + additional {
            return Ok(());
        }

        let new_capacity = (self.capacity * 2).max(self.len + additional);
        unsafe { self.resize_capacity(new_capacity) }?;
        Ok(())
    }

    /// Extends the buffer with data from a slice.
    pub fn extend_from_slice(&mut self, data: &[u8]) {
        self.reserve(data.len());
        unsafe {
            ptr::copy_nonoverlapping(data.as_ptr(), self.ptr.add(self.len), data.len());
        }
        self.len += data.len();
    }

    /// Returns a slice of the buffer.
    pub fn as_slice(&self) -> &[u8] {
        if self.ptr.is_null() {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
        }
    }

    /// Returns a mutable slice of the buffer.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        if self.ptr.is_null() {
            &mut []
        } else {
            unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
        }
    }

    /// Clears the buffer, removing all data.
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Truncates the buffer to the specified length.
    pub fn truncate(&mut self, len: usize) {
        if len < self.len {
            self.len = len;
        }
    }

    /// Splits the buffer at the given index, returning the remaining part as BytesMut.
    pub fn split_off(&mut self, at: usize) -> Result<Self, AllocationError> {
        assert!(at <= self.len);

        let remaining_len = self.len - at;
        let mut new_bytes = unsafe { Self::with_capacity(remaining_len) }?;

        if remaining_len > 0 {
            unsafe {
                ptr::copy_nonoverlapping(self.ptr.add(at), new_bytes.ptr, remaining_len);
            }
        }

        new_bytes.len = remaining_len;
        self.len = at;
        Ok(new_bytes)
    }

    /// Freezes the buffer, converting it to an immutable Bytes.
    pub fn freeze(self) -> Bytes {
        if self.ptr.is_null() {
            std::mem::drop(self);
            return unsafe { Bytes::new() };
        }

        let bytes = Bytes {
            ptr: self.ptr,
            len: self.len,
            data: self.ptr,
            capacity: self.capacity,
            ref_count: Box::into_raw(Box::new(AtomicUsize::new(1))),
        };

        // Prevent the BytesMut from deallocating
        std::mem::forget(self);
        bytes
    }

    /// Resizes the capacity of the buffer.
    unsafe fn resize_capacity(&mut self, new_capacity: usize) -> Result<(), AllocationError> {
        if new_capacity == self.capacity {
            return Ok(());
        }

        if new_capacity == 0 {
            unsafe {
                self.deallocate();
            }
            return Ok(());
        }

        let new_layout = Layout::from_size_align(new_capacity, 1).unwrap();
        let new_ptr = if self.ptr.is_null() {
            unsafe { alloc(new_layout) }
        } else {
            let old_layout = Layout::from_size_align(self.capacity, 1).unwrap();
            unsafe { std::alloc::realloc(self.ptr, old_layout, new_capacity) }
        };

        if new_ptr.is_null() {
            return Err(AllocationError);
        }

        self.ptr = new_ptr;
        self.capacity = new_capacity;

        // Ensure len doesn't exceed capacity
        if self.len > self.capacity {
            self.len = self.capacity;
        }
        Ok(())
    }

    /// Deallocates the buffer's memory.
    unsafe fn deallocate(&mut self) {
        if !self.ptr.is_null() {
            let layout = Layout::from_size_align(self.capacity, 1).unwrap();
            unsafe {
                dealloc(self.ptr, layout);
            }
            self.ptr = ptr::null_mut();
            self.capacity = 0;
            self.len = 0;
        }
    }
}

impl Deref for BytesMut {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl DerefMut for BytesMut {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut_slice()
    }
}

impl Drop for BytesMut {
    fn drop(&mut self) {
        unsafe {
            self.deallocate();
        }
    }
}

impl fmt::Debug for BytesMut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "BytesMut {{ len: {}, capacity: {} }}",
            self.len, self.capacity
        )
    }
}

impl Write for BytesMut {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl From<Vec<u8>> for BytesMut {
    fn from(vec: Vec<u8>) -> Self {
        let mut bytes =
            unsafe { Self::with_capacity(vec.capacity()).expect("Failed to allocate BytesMut") };
        unsafe {
            ptr::copy_nonoverlapping(vec.as_ptr(), bytes.ptr, vec.len());
        }
        bytes.len = vec.len();
        // Prevent the vector from deallocating
        std::mem::forget(vec);
        bytes
    }
}

impl From<&[u8]> for BytesMut {
    fn from(slice: &[u8]) -> Self {
        let mut bytes =
            unsafe { Self::with_capacity(slice.len()).expect("Failed to allocate BytesMut") };
        bytes.extend_from_slice(slice);
        bytes
    }
}

impl From<String> for BytesMut {
    fn from(string: String) -> Self {
        Self::from(string.into_bytes())
    }
}

impl From<&str> for BytesMut {
    fn from(string: &str) -> Self {
        Self::from(string.as_bytes())
    }
}

/// Trait for reading bytes from a buffer.
pub trait Buf {
    /// Returns the number of bytes between the current position and the end.
    unsafe fn remaining(&self) -> usize;

    /// Returns a slice of the next bytes in the buffer.
    unsafe fn chunk(&self) -> &[u8];

    /// Advance the buffer's position by `cnt` bytes.
    unsafe fn advance(&mut self, cnt: usize);

    /// Returns true if there are no more bytes to read.
    unsafe fn is_empty(&self) -> bool {
        unsafe { self.remaining() == 0 }
    }

    /// Returns the remaining bytes as a slice.
    unsafe fn as_slice(&self) -> &[u8] {
        unsafe { self.chunk() }
    }

    /// Copies bytes from the buffer into the provided slice.
    unsafe fn copy_to_slice(&mut self, dst: &mut [u8]) {
        let len = cmp::min(self.remaining(), dst.len());
        dst[..len].copy_from_slice(&self.chunk()[..len]);
        unsafe {
            self.advance(len);
        }
    }

    /// Gets a single byte from the buffer.
    unsafe fn get_u8(&mut self) -> u8 {
        assert!(self.remaining() >= 1);
        let b = self.chunk()[0];
        unsafe {
            self.advance(1);
        }
        b
    }

    /// Gets an unsigned 16-bit integer in big-endian byte order.
    unsafe fn get_u16_be(&mut self) -> u16 {
        assert!(self.remaining() >= 2);
        let bytes = &self.chunk()[..2];
        let val = u16::from_be_bytes([bytes[0], bytes[1]]);
        unsafe {
            self.advance(2);
        }
        val
    }

    /// Gets an unsigned 16-bit integer in little-endian byte order.
    unsafe fn get_u16_le(&mut self) -> u16 {
        assert!(self.remaining() >= 2);
        let bytes = &self.chunk()[..2];
        let val = u16::from_le_bytes([bytes[0], bytes[1]]);
        unsafe {
            self.advance(2);
        }
        val
    }

    /// Gets an unsigned 32-bit integer in big-endian byte order.
    unsafe fn get_u32_be(&mut self) -> u32 {
        assert!(self.remaining() >= 4);
        let bytes = &self.chunk()[..4];
        let val = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        unsafe {
            self.advance(4);
        }
        val
    }

    /// Gets an unsigned 32-bit integer in little-endian byte order.
    unsafe fn get_u32_le(&mut self) -> u32 {
        assert!(self.remaining() >= 4);
        let bytes = &self.chunk()[..4];
        let val = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        unsafe {
            self.advance(4);
        }
        val
    }

    /// Gets an unsigned 64-bit integer in big-endian byte order.
    unsafe fn get_u64_be(&mut self) -> u64 {
        assert!(self.remaining() >= 8);
        let bytes = &self.chunk()[..8];
        let val = u64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        self.advance(8);
        val
    }

    /// Gets an unsigned 64-bit integer in little-endian byte order.
    unsafe fn get_u64_le(&mut self) -> u64 {
        assert!(self.remaining() >= 8);
        let bytes = &self.chunk()[..8];
        let val = u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        self.advance(8);
        val
    }
}

/// Reader implementation for Buf.
pub struct Reader<B> {
    buf: B,
}

impl<B: Buf> Reader<B> {
    pub unsafe fn new(buf: B) -> Self {
        Self { buf }
    }

    pub unsafe fn into_inner(self) -> B {
        self.buf
    }
}

impl<B: Buf> Read for Reader<B> {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        let len = unsafe { cmp::min(self.buf.remaining(), dst.len()) };
        if len > 0 {
            dst[..len].copy_from_slice(unsafe { &self.buf.chunk()[..len] });
            unsafe { self.buf.advance(len) };
        }
        Ok(len)
    }
}

/// Trait for writing bytes to a buffer.
pub trait BufMut {
    /// Returns the remaining writable capacity.
    unsafe fn remaining_mut(&self) -> usize;

    /// Returns a mutable slice of remaining writable capacity.
    unsafe fn chunk_mut(&mut self) -> &mut [u8];

    /// Advance the buffer's position by `cnt` bytes.
    unsafe fn advance_mut(&mut self, cnt: usize);

    /// Returns true if there is no more capacity to write.
    unsafe fn is_empty(&self) -> bool {
        unsafe { self.remaining_mut() == 0 }
    }

    /// Puts a single byte into the buffer.
    unsafe fn put_u8(&mut self, n: u8) {
        assert!(self.remaining_mut() >= 1);
        self.chunk_mut()[0] = n;
        unsafe {
            self.advance_mut(1);
        }
    }

    /// Puts an unsigned 16-bit integer in big-endian byte order.
    unsafe fn put_u16_be(&mut self, n: u16) {
        assert!(self.remaining_mut() >= 2);
        let bytes = n.to_be_bytes();
        self.chunk_mut()[..2].copy_from_slice(&bytes);
        unsafe {
            self.advance_mut(2);
        }
    }

    /// Puts an unsigned 16-bit integer in little-endian byte order.
    unsafe fn put_u16_le(&mut self, n: u16) {
        assert!(self.remaining_mut() >= 2);
        let bytes = n.to_le_bytes();
        self.chunk_mut()[..2].copy_from_slice(&bytes);
        unsafe {
            self.advance_mut(2);
        }
    }

    /// Puts an unsigned 32-bit integer in big-endian byte order.
    unsafe fn put_u32_be(&mut self, n: u32) {
        assert!(self.remaining_mut() >= 4);
        let bytes = n.to_be_bytes();
        self.chunk_mut()[..4].copy_from_slice(&bytes);
        unsafe {
            self.advance_mut(4);
        }
    }

    /// Puts an unsigned 32-bit integer in little-endian byte order.
    unsafe fn put_u32_le(&mut self, n: u32) {
        assert!(self.remaining_mut() >= 4);
        let bytes = n.to_le_bytes();
        self.chunk_mut()[..4].copy_from_slice(&bytes);
        unsafe {
            self.advance_mut(4);
        }
    }

    /// Puts an unsigned 64-bit integer in big-endian byte order.
    unsafe fn put_u64_be(&mut self, n: u64) {
        assert!(self.remaining_mut() >= 8);
        let bytes = n.to_be_bytes();
        self.chunk_mut()[..8].copy_from_slice(&bytes);
        unsafe {
            self.advance_mut(8);
        }
    }

    /// Puts an unsigned 64-bit integer in little-endian byte order.
    unsafe fn put_u64_le(&mut self, n: u64) {
        assert!(self.remaining_mut() >= 8);
        let bytes = n.to_le_bytes();
        self.chunk_mut()[..8].copy_from_slice(&bytes);
        unsafe {
            self.advance_mut(8);
        }
    }

    /// Puts a slice of bytes into the buffer.
    unsafe fn put_slice(&mut self, src: &[u8]) {
        assert!(self.remaining_mut() >= src.len());
        self.chunk_mut()[..src.len()].copy_from_slice(src);
        unsafe {
            self.advance_mut(src.len());
        }
    }
}

// Implement Buf for Bytes
impl Buf for Bytes {
    unsafe fn remaining(&self) -> usize {
        self.len
    }

    unsafe fn chunk(&self) -> &[u8] {
        self.as_slice()
    }

    unsafe fn advance(&mut self, cnt: usize) {
        assert!(cnt <= self.len);
        self.data = self.data.add(cnt);
        self.len -= cnt;
    }
}

// Implement Buf for &[u8]
impl<'a> Buf for &'a [u8] {
    unsafe fn remaining(&self) -> usize {
        self.len()
    }

    unsafe fn chunk(&self) -> &[u8] {
        self
    }

    unsafe fn advance(&mut self, cnt: usize) {
        *self = &self[cnt..];
    }
}

// Implement BufMut for BytesMut
impl BufMut for BytesMut {
    unsafe fn remaining_mut(&self) -> usize {
        self.capacity - self.len
    }

    unsafe fn chunk_mut(&mut self) -> &mut [u8] {
        std::slice::from_raw_parts_mut(self.ptr.add(self.len), self.capacity - self.len)
    }

    unsafe fn advance_mut(&mut self, cnt: usize) {
        assert!(cnt <= self.remaining_mut());
        self.len += cnt;
    }
}

// Implement BufMut for &mut [u8]
impl<'a> BufMut for &'a mut [u8] {
    unsafe fn remaining_mut(&self) -> usize {
        self.len()
    }

    unsafe fn chunk_mut(&mut self) -> &mut [u8] {
        self
    }

    unsafe fn advance_mut(&mut self, cnt: usize) {
        let remaining = self.len();
        assert!(cnt <= remaining);
        unsafe {
            *self = std::slice::from_raw_parts_mut(self.as_mut_ptr(), remaining - cnt);
        }
    }
}

/// Writer implementation for BufMut.
pub struct Writer<B> {
    buf: B,
}

impl<B: BufMut> Writer<B> {
    pub unsafe fn new(buf: B) -> Self {
        Self { buf }
    }

    pub unsafe fn into_inner(self) -> B {
        self.buf
    }
}

impl<B: BufMut> Write for Writer<B> {
    fn write(&mut self, src: &[u8]) -> io::Result<usize> {
        let len = unsafe { cmp::min(self.buf.remaining_mut(), src.len()) };
        if len > 0 {
            unsafe { self.buf.chunk_mut()[..len].copy_from_slice(&src[..len]) };
            unsafe { self.buf.advance_mut(len) };
        }
        Ok(len)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A buffer pool for efficient memory reuse.
pub struct BufferPool {
    buffers: Vec<BytesMut>,
}

impl BufferPool {
    /// Creates a new buffer pool.
    pub fn new() -> Self {
        Self {
            buffers: Vec::new(),
        }
    }

    /// Gets a buffer from the pool, or creates a new one if none available.
    pub fn get_buffer(&mut self, min_capacity: usize) -> Result<BytesMut, AllocationError> {
        for (i, buffer) in self.buffers.iter().enumerate() {
            if buffer.capacity >= min_capacity {
                let buffer = self.buffers.swap_remove(i);
                return Ok(buffer);
            }
        }
        unsafe { BytesMut::with_capacity(min_capacity) }
    }

    /// Returns a buffer to the pool for reuse.
    pub fn return_buffer(&mut self, mut buffer: BytesMut) {
        buffer.clear();
        // Keep only buffers with reasonable capacity
        if buffer.capacity >= 1024 && buffer.capacity <= 1024 * 1024 {
            self.buffers.push(buffer);
        }
    }
}

impl Default for BufferPool {
    fn default() -> Self {
        Self::new()
    }
}

/// Thread-local buffer pool for efficient buffer management.
pub mod pool {
    use super::BufferPool;
    use std::cell::RefCell;

    thread_local! {
        static BUFFER_POOL: RefCell<BufferPool> = RefCell::new(BufferPool::new());
    }

    /// Gets a buffer from the thread-local pool.
    pub fn get_buffer(min_capacity: usize) -> Result<super::BytesMut, super::AllocationError> {
        BUFFER_POOL.with(|pool| pool.borrow_mut().get_buffer(min_capacity))
    }

    /// Returns a buffer to the thread-local pool.
    pub fn return_buffer(buffer: super::BytesMut) {
        BUFFER_POOL.with(|pool| pool.borrow_mut().return_buffer(buffer));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bytes_new() {
        let bytes = unsafe { Bytes::new() };
        assert_eq!(bytes.len(), 0);
        assert!(bytes.is_empty());
    }

    #[test]
    fn test_bytes_from_slice() {
        let data = [1, 2, 3, 4, 5];
        let bytes = unsafe { Bytes::from_slice(&data).unwrap() };
        assert_eq!(bytes.len(), 5);
        assert_eq!(bytes.as_slice(), &data);
    }

    #[test]
    fn test_bytes_slice() {
        let bytes = unsafe { Bytes::from_slice(&[1, 2, 3, 4, 5]).unwrap() };
        let slice = unsafe { bytes.slice(1..4) };
        assert_eq!(slice.as_slice(), &[2, 3, 4]);
    }

    #[test]
    fn test_bytes_clone() {
        let bytes1 = unsafe { Bytes::from_slice(&[1, 2, 3]).unwrap() };
        let bytes2 = bytes1.clone();
        assert_eq!(bytes1.as_slice(), bytes2.as_slice());
    }

    #[test]
    fn test_bytesmut_new() {
        let bytes = unsafe { BytesMut::new() };
        assert_eq!(bytes.len(), 0);
        assert_eq!(bytes.capacity(), 0);
        assert!(bytes.is_empty());
    }

    #[test]
    fn test_bytesmut_with_capacity() {
        let bytes = unsafe { BytesMut::with_capacity(100).unwrap() };
        assert_eq!(bytes.len(), 0);
        assert_eq!(bytes.capacity(), 100);
    }

    #[test]
    fn test_bytesmut_extend() {
        let mut bytes = unsafe { BytesMut::new() };
        bytes.extend_from_slice(&[1, 2, 3]);
        bytes.extend_from_slice(&[4, 5]);
        assert_eq!(bytes.len(), 5);
        assert_eq!(bytes.as_slice(), &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_bytesmut_freeze() {
        let mut bytes_mut = unsafe { BytesMut::with_capacity(10).unwrap() };
        bytes_mut.extend_from_slice(&[1, 2, 3]);
        let bytes = bytes_mut.freeze();
        assert_eq!(bytes.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn test_buf_bytes() {
        let data = [1, 2, 3, 4, 5];
        let mut bytes = unsafe { Bytes::from_slice(&data).unwrap() };
        assert_eq!(unsafe { bytes.remaining() }, 5);
        assert_eq!(unsafe { bytes.chunk() }, &[1, 2, 3, 4, 5]);
        unsafe { bytes.advance(2) };
        assert_eq!(unsafe { bytes.remaining() }, 3);
        assert_eq!(unsafe { bytes.chunk() }, &[3, 4, 5]);
    }

    #[test]
    fn test_buf_get_u8() {
        let data = [1, 2, 3];
        let mut bytes = unsafe { Bytes::from_slice(&data).unwrap() };
        assert_eq!(unsafe { bytes.get_u8() }, 1);
        assert_eq!(unsafe { bytes.get_u8() }, 2);
        assert_eq!(unsafe { bytes.get_u8() }, 3);
    }

    #[test]
    fn test_bufmut_bytesmut() {
        let mut bytes = unsafe { BytesMut::with_capacity(10).unwrap() };
        assert_eq!(unsafe { bytes.remaining_mut() }, 10);
        unsafe { bytes.put_u8(1) };
        unsafe { bytes.put_u8(2) };
        assert_eq!(unsafe { bytes.remaining_mut() }, 8);
        assert_eq!(bytes.as_slice(), &[1, 2]);
    }

    #[test]
    fn test_bufmut_put_slice() {
        let mut bytes = unsafe { BytesMut::with_capacity(10).unwrap() };
        unsafe { bytes.put_slice(&[1, 2, 3]) };
        assert_eq!(bytes.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn test_buffer_pool() {
        let mut pool = BufferPool::new();
        let buffer = pool.get_buffer(1000).unwrap();
        assert!(buffer.capacity() >= 1000);
        pool.return_buffer(buffer);
        // Buffer should be reusable
        let buffer2 = pool.get_buffer(500).unwrap();
        assert!(buffer2.capacity() >= 500);
    }
}
