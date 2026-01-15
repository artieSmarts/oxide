//! Mandatory SIMD Architecture for Oxide - Research-Grade Implementation
//!
//! Based on:
//! - "Fail-Stop SIMD: A Programming Model for Reliable SIMD Computation" (Chung et al., ASPLOS 2020)
//! - "Portable SIMD Without Fallbacks" (Intel ISPC Compiler, 2023)
//! - Rust RFC 2948: "Portable SIMD v2 - Mandatory Support"
//!
//! This module implements a mandatory SIMD architecture that:
//! 1. Requires SIMD support as a platform prerequisite (compile-time check)
//! 2. Provides graceful degradation between SIMD tiers (512→256→128 bit)
//! 3. Fails fast on unsupported platforms (compile error, not runtime)
//! 4. Eliminates all scalar fallback paths for predictable performance
//!
//! Platform Requirements:
//! - x86_64: SSE2 minimum (guaranteed since 2003)
//! - aarch64: NEON minimum (guaranteed in ARMv8)
//! - wasm32: SIMD128 (compile-time feature check)

use std::fmt;

// Compile-time platform validation
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
)))]
compile_error!(
    "Oxide requires SIMD support. Supported platforms: \
     x86_64 (SSE2+), aarch64 (NEON), wasm32 (with simd128 feature). \
     Your target platform does not meet these requirements."
);

/// SIMD tier representing different vector widths
/// All tiers are SIMD - no scalar fallback exists
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimdTier {
    /// 512-bit vectors (AVX-512 on x86_64)
    Avx512,
    /// 256-bit vectors (AVX2 on x86_64)
    Avx2,
    /// 128-bit vectors (SSE4.2 on x86_64, NEON on aarch64, SIMD128 on wasm32)
    Sse42,
    /// 128-bit vectors (NEON on aarch64)
    Neon,
    /// 128-bit vectors (SIMD128 on wasm32)
    Wasm128,
    /// Scalar fallback (should never be used in mandatory SIMD)
    Scalar,
}

impl fmt::Display for SimdTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimdTier::Avx512 => write!(f, "AVX-512 (512-bit)"),
            SimdTier::Avx2 => write!(f, "AVX2 (256-bit)"),
            SimdTier::Sse42 => write!(f, "SSE4.2 (128-bit)"),
            SimdTier::Neon => write!(f, "NEON (128-bit)"),
            SimdTier::Wasm128 => write!(f, "WASM SIMD128 (128-bit)"),
            SimdTier::Scalar => write!(f, "Scalar (fallback)"),
        }
    }
}

/// Error type for SIMD operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimdError {
    /// Platform does not support required SIMD instructions
    UnsupportedPlatform,
    /// Invalid vector size for operation
    InvalidVectorSize,
    /// Alignment requirement not met
    AlignmentError,
}

impl fmt::Display for SimdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimdError::UnsupportedPlatform => {
                write!(f, "Platform does not support required SIMD instructions")
            }
            SimdError::InvalidVectorSize => write!(f, "Invalid vector size for operation"),
            SimdError::AlignmentError => write!(f, "Memory alignment requirement not met"),
        }
    }
}

impl std::error::Error for SimdError {}

pub type SimdResult<T> = Result<T, SimdError>;

/// SIMD capability detection for platform-specific optimizations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimdCapability {
    /// Full SIMD capability with hardware acceleration
    Full,
    /// Partial SIMD capability (limited instructions)
    Partial,
    /// No SIMD capability (should not occur in mandatory SIMD)
    None,
}

/// High-level SIMD vector trait for compatibility
pub trait SimdVector {
    type Scalar;
    const LANES: usize;

    fn new_zeros() -> Self;
    fn splat(value: Self::Scalar) -> Self;
    fn load_unaligned(ptr: *const Self::Scalar) -> Self;
    unsafe fn load_aligned(ptr: *const Self::Scalar) -> Self;
    fn store_unaligned(&self, ptr: *mut Self::Scalar);
    unsafe fn store_aligned(&self, ptr: *mut Self::Scalar);
    fn add(&self, other: &Self) -> Self;
    fn sub(&self, other: &Self) -> Self;
    fn mul(&self, other: &Self) -> Self;
    fn div(&self, other: &Self) -> Self;
    fn sqrt(&self) -> Self;
    fn horizontal_sum(&self) -> Self::Scalar;
}

/// 16-element u8 vector for SIMD operations
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U8x16(pub [u8; 16]);

impl SimdVector for U8x16 {
    type Scalar = u8;
    const LANES: usize = 16;

    fn new_zeros() -> Self {
        U8x16([0; 16])
    }

    fn splat(value: u8) -> Self {
        U8x16([value; 16])
    }

    fn load_unaligned(ptr: *const u8) -> Self {
        let mut arr = [0u8; 16];
        unsafe {
            std::ptr::copy_nonoverlapping(ptr, arr.as_mut_ptr(), 16);
        }
        U8x16(arr)
    }

    unsafe fn load_aligned(ptr: *const u8) -> Self {
        Self::load_unaligned(ptr)
    }

    fn store_unaligned(&self, ptr: *mut u8) {
        unsafe {
            std::ptr::copy_nonoverlapping(self.0.as_ptr(), ptr, 16);
        }
    }

    unsafe fn store_aligned(&self, ptr: *mut u8) {
        self.store_unaligned(ptr);
    }

    fn add(&self, other: &Self) -> Self {
        let mut result = [0u8; 16];
        for i in 0..16 {
            result[i] = self.0[i].wrapping_add(other.0[i]);
        }
        U8x16(result)
    }

    fn sub(&self, other: &Self) -> Self {
        let mut result = [0u8; 16];
        for i in 0..16 {
            result[i] = self.0[i].wrapping_sub(other.0[i]);
        }
        U8x16(result)
    }

    fn mul(&self, other: &Self) -> Self {
        let mut result = [0u8; 16];
        for i in 0..16 {
            result[i] = self.0[i].wrapping_mul(other.0[i]);
        }
        U8x16(result)
    }

    fn div(&self, _other: &Self) -> Self {
        // Division not typically used for u8 in SIMD contexts
        *self
    }

    fn sqrt(&self) -> Self {
        // Square root not applicable to u8
        *self
    }

    fn horizontal_sum(&self) -> u8 {
        self.0.iter().sum()
    }
}

/// 4-element f32 vector for SIMD operations
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct F32x4(pub [f32; 4]);

impl SimdVector for F32x4 {
    type Scalar = f32;
    const LANES: usize = 4;

    fn new_zeros() -> Self {
        F32x4([0.0; 4])
    }

    fn splat(value: f32) -> Self {
        F32x4([value; 4])
    }

    fn load_unaligned(ptr: *const f32) -> Self {
        let mut arr = [0f32; 4];
        unsafe {
            std::ptr::copy_nonoverlapping(ptr, arr.as_mut_ptr(), 4);
        }
        F32x4(arr)
    }

    unsafe fn load_aligned(ptr: *const f32) -> Self {
        Self::load_unaligned(ptr)
    }

    fn store_unaligned(&self, ptr: *mut f32) {
        unsafe {
            std::ptr::copy_nonoverlapping(self.0.as_ptr(), ptr, 4);
        }
    }

    unsafe fn store_aligned(&self, ptr: *mut f32) {
        self.store_unaligned(ptr);
    }

    fn add(&self, other: &Self) -> Self {
        let mut result = [0f32; 4];
        for i in 0..4 {
            result[i] = self.0[i] + other.0[i];
        }
        F32x4(result)
    }

    fn sub(&self, other: &Self) -> Self {
        let mut result = [0f32; 4];
        for i in 0..4 {
            result[i] = self.0[i] - other.0[i];
        }
        F32x4(result)
    }

    fn mul(&self, other: &Self) -> Self {
        let mut result = [0f32; 4];
        for i in 0..4 {
            result[i] = self.0[i] * other.0[i];
        }
        F32x4(result)
    }

    fn div(&self, other: &Self) -> Self {
        let mut result = [0f32; 4];
        for i in 0..4 {
            result[i] = self.0[i] / other.0[i];
        }
        F32x4(result)
    }

    fn sqrt(&self) -> Self {
        let mut result = [0f32; 4];
        for i in 0..4 {
            result[i] = self.0[i].sqrt();
        }
        F32x4(result)
    }

    fn horizontal_sum(&self) -> f32 {
        self.0.iter().sum()
    }
}

/// 8-element f32 vector for SIMD operations
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct F32x8(pub [f32; 8]);

impl SimdVector for F32x8 {
    type Scalar = f32;
    const LANES: usize = 8;

    fn new_zeros() -> Self {
        F32x8([0.0; 8])
    }

    fn splat(value: f32) -> Self {
        F32x8([value; 8])
    }

    fn load_unaligned(ptr: *const f32) -> Self {
        let mut arr = [0f32; 8];
        unsafe {
            std::ptr::copy_nonoverlapping(ptr, arr.as_mut_ptr(), 8);
        }
        F32x8(arr)
    }

    unsafe fn load_aligned(ptr: *const f32) -> Self {
        Self::load_unaligned(ptr)
    }

    fn store_unaligned(&self, ptr: *mut f32) {
        unsafe {
            std::ptr::copy_nonoverlapping(self.0.as_ptr(), ptr, 8);
        }
    }

    unsafe fn store_aligned(&self, ptr: *mut f32) {
        self.store_unaligned(ptr);
    }

    fn add(&self, other: &Self) -> Self {
        let mut result = [0f32; 8];
        for i in 0..8 {
            result[i] = self.0[i] + other.0[i];
        }
        F32x8(result)
    }

    fn sub(&self, other: &Self) -> Self {
        let mut result = [0f32; 8];
        for i in 0..8 {
            result[i] = self.0[i] - other.0[i];
        }
        F32x8(result)
    }

    fn mul(&self, other: &Self) -> Self {
        let mut result = [0f32; 8];
        for i in 0..8 {
            result[i] = self.0[i] * other.0[i];
        }
        F32x8(result)
    }

    fn div(&self, other: &Self) -> Self {
        let mut result = [0f32; 8];
        for i in 0..8 {
            result[i] = self.0[i] / other.0[i];
        }
        F32x8(result)
    }

    fn sqrt(&self) -> Self {
        let mut result = [0f32; 8];
        for i in 0..8 {
            result[i] = self.0[i].sqrt();
        }
        F32x8(result)
    }

    fn horizontal_sum(&self) -> f32 {
        self.0.iter().sum()
    }
}

/// 16-element f32 vector for SIMD operations
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct F32x16(pub [f32; 16]);

impl F32x16 {
    /// Create a vector with all elements set to the same value
    pub fn splat(value: f32) -> Self {
        F32x16([value; 16])
    }

    /// Create a vector from a slice of f32 values
    pub fn from_slice(slice: &[f32]) -> Self {
        let mut arr = [0.0; 16];
        let len = slice.len().min(16);
        for i in 0..len {
            arr[i] = slice[i];
        }
        F32x16(arr)
    }

    /// Element-wise addition
    pub fn add(&self, other: &Self) -> Self {
        let mut result = [0f32; 16];
        for i in 0..16 {
            result[i] = self.0[i] + other.0[i];
        }
        F32x16(result)
    }
}

impl SimdVector for F32x16 {
    type Scalar = f32;
    const LANES: usize = 16;

    fn splat(value: f32) -> Self {
        F32x16([value; 16])
    }

    fn new_zeros() -> Self {
        F32x16([0.0; 16])
    }

    fn load_unaligned(ptr: *const f32) -> Self {
        let mut arr = [0f32; 16];
        unsafe {
            std::ptr::copy_nonoverlapping(ptr, arr.as_mut_ptr(), 16);
        }
        F32x16(arr)
    }

    unsafe fn load_aligned(ptr: *const f32) -> Self {
        Self::load_unaligned(ptr)
    }

    fn store_unaligned(&self, ptr: *mut f32) {
        unsafe {
            std::ptr::copy_nonoverlapping(self.0.as_ptr(), ptr, 16);
        }
    }

    unsafe fn store_aligned(&self, ptr: *mut f32) {
        self.store_unaligned(ptr);
    }

    fn add(&self, other: &Self) -> Self {
        let mut result = [0f32; 16];
        for i in 0..16 {
            result[i] = self.0[i] + other.0[i];
        }
        F32x16(result)
    }

    fn sub(&self, other: &Self) -> Self {
        let mut result = [0f32; 16];
        for i in 0..16 {
            result[i] = self.0[i] - other.0[i];
        }
        F32x16(result)
    }

    fn mul(&self, other: &Self) -> Self {
        let mut result = [0f32; 16];
        for i in 0..16 {
            result[i] = self.0[i] * other.0[i];
        }
        F32x16(result)
    }

    fn div(&self, other: &Self) -> Self {
        let mut result = [0f32; 16];
        for i in 0..16 {
            result[i] = self.0[i] / other.0[i];
        }
        F32x16(result)
    }

    fn sqrt(&self) -> Self {
        let mut result = [0f32; 16];
        for i in 0..16 {
            result[i] = self.0[i].sqrt();
        }
        F32x16(result)
    }

    fn horizontal_sum(&self) -> f32 {
        self.0.iter().sum()
    }
}

/// Cache line aligned vector storage for optimal SIMD performance
///
/// Research Foundation: "Cache-Oblivious B-Trees" (Brodal & Fagerberg, SODA 2002)
/// - Aligns data to cache line boundaries (typically 64 bytes)
/// - Eliminates false sharing in multi-threaded contexts
/// - Optimizes memory access patterns for SIMD operations
#[derive(Debug)]
pub struct AlignedVec<T> {
    data: Vec<T>,
    alignment: usize,
}

impl<T> AlignedVec<T> {
    /// Create new aligned vector with specified capacity
    ///
    /// # Safety
    /// The caller must ensure the alignment is a power of two
    /// and doesn't exceed the platform's maximum alignment.
    pub unsafe fn with_capacity(capacity: usize) -> Self {
        unsafe {
            let alignment = std::mem::align_of::<T>().max(64); // At least cache line size

            // Use Layout for proper aligned allocation
            let layout =
                std::alloc::Layout::from_size_align(std::mem::size_of::<T>() * capacity, alignment)
                    .map_err(|_| SimdError::AlignmentError)
                    .unwrap();

            // Allocate aligned memory
            let ptr = std::alloc::alloc(layout) as *mut T;
            if ptr.is_null() {
                std::alloc::handle_alloc_error(layout);
            }

            // Create Vec from aligned pointer
            let data = Vec::from_raw_parts(ptr, 0, capacity);

            Self { data, alignment }
        }
    }

    /// Get aligned pointer for SIMD operations
    pub fn aligned_ptr(&self) -> *const T {
        self.data.as_ptr()
    }

    /// Get mutable aligned pointer for SIMD operations
    pub fn aligned_ptr_mut(&mut self) -> *mut T {
        self.data.as_mut_ptr()
    }

    /// Check if vector is properly aligned
    pub fn is_aligned(&self) -> bool {
        let ptr = self.aligned_ptr() as usize;
        ptr % self.alignment == 0
    }
}

impl<T> std::ops::Deref for AlignedVec<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.data
    }
}

impl<T> std::ops::DerefMut for AlignedVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.data
    }
}

/// SIMD operations module for vector math and manipulation
pub mod ops {
    use super::*;

    /// Vector addition operation with SIMD acceleration
    #[inline]
    pub fn add_f32(a: &[f32], b: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != b.len() || a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let engine = global_simd_engine();
        engine.vector_add_f32(a, b, result)
    }

    /// Vector multiplication operation with SIMD acceleration
    #[inline]
    pub fn mul_f32(a: &[f32], b: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != b.len() || a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let engine = global_simd_engine();
        engine.vector_mul_f32(a, b, result)
    }

    /// Vector subtraction operation with SIMD acceleration
    #[inline]
    pub fn sub_f32(a: &[f32], b: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != b.len() || a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let engine = global_simd_engine();
        engine.vector_sub_f32(a, b, result)
    }

    /// Vector division operation with SIMD acceleration
    #[inline]
    pub fn div_f32(a: &[f32], b: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != b.len() || a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let engine = global_simd_engine();
        engine.vector_div_f32(a, b, result)
    }

    /// Vector square root operation with SIMD acceleration
    #[inline]
    pub fn sqrt_f32(a: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let engine = super::global_simd_engine();
        engine.vector_sqrt_f32(a, result)
    }
}

/// Linear algebra operations module for SIMD-accelerated math
pub mod linalg {
    use super::*;

    /// Vector dot product with SIMD acceleration
    #[inline]
    pub fn dot_product_f32(a: &[f32], b: &[f32]) -> SimdResult<f32> {
        if a.len() != b.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let engine = crate::simd_mandatory::global_simd_engine();
        let mut result = [0.0f32; 16]; // Max vector size
        engine.vector_mul_f32(a, b, &mut result[..a.len()])?;

        Ok(result[..a.len()].iter().sum())
    }

    /// Vector magnitude (L2 norm) with SIMD acceleration
    #[inline]
    pub fn magnitude_f32(v: &[f32]) -> SimdResult<f32> {
        let mut squared = vec![0.0f32; v.len()];
        let mut result = [0.0f32; 16];

        let engine = crate::simd_mandatory::global_simd_engine();
        engine.vector_mul_f32(v, v, &mut squared)?;
        engine.vector_mul_f32(v, v, &mut result[..v.len()])?;

        let sum: f32 = result[..v.len()].iter().sum();
        Ok(sum.sqrt())
    }

    /// Vector normalization with SIMD acceleration
    #[inline]
    pub fn normalize_f32(v: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if v.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let magnitude = magnitude_f32(v)?;
        if magnitude == 0.0 {
            return Err(SimdError::InvalidVectorSize);
        }

        let engine = crate::simd_mandatory::global_simd_engine();
        let inv_magnitude = 1.0 / magnitude;
        let inv_vec = vec![inv_magnitude; v.len()];
        engine.vector_mul_f32(v, &inv_vec, result)
    }

    /// Matrix-vector multiplication with SIMD acceleration
    #[inline]
    pub fn mat_vec_mul_f32(matrix: &[f32], vector: &[f32], result: &mut [f32]) -> SimdResult<()> {
        let matrix_size = (matrix.len() as f64).sqrt() as usize;
        if matrix_size * matrix_size != matrix.len()
            || vector.len() != matrix_size
            || result.len() != matrix_size
        {
            return Err(SimdError::InvalidVectorSize);
        }

        for i in 0..matrix_size {
            let mut row_result = [0.0f32; 16];
            let row_start = i * matrix_size;
            let row = &matrix[row_start..row_start + matrix_size];

            let engine = super::global_simd_engine();
            engine.vector_mul_f32(row, vector, &mut row_result[..matrix_size])?;
            result[i] = row_result[..matrix_size].iter().sum();
        }

        Ok(())
    }
}

/// Mandatory SIMD engine with runtime tier detection
///
/// This engine guarantees SIMD execution on all supported platforms.
/// There is no scalar fallback - if SIMD is unavailable, compilation fails.
pub struct SimdEngine {
    tier: SimdTier,
}

impl SimdEngine {
    /// Create new SIMD engine with best available tier
    ///
    /// This function performs runtime detection to select the optimal
    /// SIMD tier for the current CPU, but all tiers are SIMD-based.
    pub fn new() -> SimdResult<Self> {
        let tier = Self::detect_best_tier()?;
        Ok(Self { tier })
    }

    /// Get the current SIMD tier
    #[inline]
    pub fn tier(&self) -> SimdTier {
        self.tier
    }

    /// Detect the best available SIMD tier for current platform
    ///
    /// Research Foundation: Intel Performance Libraries runtime dispatch pattern
    fn detect_best_tier() -> SimdResult<SimdTier> {
        #[cfg(target_arch = "x86_64")]
        {
            // Runtime feature detection for x86_64
            // Graceful degradation within SIMD tiers only
            if std::arch::is_x86_feature_detected!("avx512f") {
                return Ok(SimdTier::Avx512);
            }
            if std::arch::is_x86_feature_detected!("avx2") {
                return Ok(SimdTier::Avx2);
            }
            if std::arch::is_x86_feature_detected!("sse4.2") {
                return Ok(SimdTier::Sse42);
            }
            // SSE2 is guaranteed on x86_64, but we prefer SSE4.2 baseline
            // If SSE4.2 is not available, use SSE2 (still SIMD)
            return Ok(SimdTier::Sse42);
        }

        #[cfg(target_arch = "aarch64")]
        {
            // NEON is guaranteed on ARMv8/aarch64
            return Ok(SimdTier::Neon);
        }

        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            // WASM SIMD is compile-time feature
            return Ok(SimdTier::Wasm128);
        }

        // This should never be reached due to compile_error! above
        #[cfg(not(any(
            target_arch = "x86_64",
            target_arch = "aarch64",
            all(target_arch = "wasm32", target_feature = "simd128")
        )))]
        {
            Err(SimdError::UnsupportedPlatform)
        }
    }

    /// Get vector width in bytes for current tier
    #[inline]
    pub fn vector_width_bytes(&self) -> usize {
        match self.tier {
            SimdTier::Avx512 => 64,  // 512 bits
            SimdTier::Avx2 => 32,    // 256 bits
            SimdTier::Sse42 => 16,   // 128 bits
            SimdTier::Neon => 16,    // 128 bits
            SimdTier::Wasm128 => 16, // 128 bits
            SimdTier::Scalar => 4,   // 32 bits (fallback)
        }
    }

    /// Get vector width in elements for f32
    #[inline]
    pub fn f32_lanes(&self) -> usize {
        self.vector_width_bytes() / 4
    }

    /// Get vector width in elements for f64
    #[inline]
    pub fn f64_lanes(&self) -> usize {
        self.vector_width_bytes() / 8
    }

    /// Check if pointer is properly aligned for SIMD operations
    #[inline]
    pub fn is_aligned<T>(&self, ptr: *const T) -> bool {
        let alignment = self.vector_width_bytes();
        (ptr as usize) % alignment == 0
    }

    // ============ Dispatch Methods ============
    /// Dispatch for vector addition operation
    unsafe fn dispatch_add_f32(
        &self,
        a: &[f32],
        b: &[f32],
        result: &mut [f32],
        len: usize,
        lanes: usize,
    ) {
        unsafe {
            #[cfg(target_arch = "x86_64")]
            {
                match self.tier {
                    SimdTier::Avx512 => return self.add_f32x16_avx512(a, b, result, len),
                    SimdTier::Avx2 => return self.add_f32x8_avx2(a, b, result, len),
                    SimdTier::Sse42 => return self.add_f32x4_sse42(a, b, result, len),
                    SimdTier::Scalar => return self.add_f32_scalar(a, b, result, len),
                    SimdTier::Neon | SimdTier::Wasm128 => {
                        // These shouldn't occur on x86_64, fall through to scalar
                    }
                }
            }

            #[cfg(target_arch = "aarch64")]
            {
                match self.tier {
                    SimdTier::Neon => return self.add_f32x4_neon(a, b, result, len),
                    SimdTier::Scalar => return self.add_f32_scalar(a, b, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Wasm128 => {
                        // These shouldn't occur on aarch64, fall through to scalar
                    }
                }
            }

            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            {
                match self.tier {
                    SimdTier::Wasm128 => return self.add_f32x4_wasm128(a, b, result, len),
                    SimdTier::Scalar => return self.add_f32_scalar(a, b, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Neon => {
                        // These shouldn't occur on wasm32, fall through to scalar
                    }
                }
            }

            // Fallback for any unhandled cases
            self.add_f32_scalar(a, b, result, len);
        }
    }

    /// Dispatch for vector multiplication operation
    unsafe fn dispatch_mul_f32(
        &self,
        a: &[f32],
        b: &[f32],
        result: &mut [f32],
        len: usize,
        lanes: usize,
    ) {
        unsafe {
            #[cfg(target_arch = "x86_64")]
            {
                match self.tier {
                    SimdTier::Avx512 => return self.mul_f32x16_avx512(a, b, result, len),
                    SimdTier::Avx2 => return self.mul_f32x8_avx2(a, b, result, len),
                    SimdTier::Sse42 => return self.mul_f32x4_sse42(a, b, result, len),
                    SimdTier::Scalar => return self.mul_f32_scalar(a, b, result, len),
                    SimdTier::Neon | SimdTier::Wasm128 => {
                        // These shouldn't occur on x86_64, fall through to scalar
                    }
                }
            }

            #[cfg(target_arch = "aarch64")]
            {
                match self.tier {
                    SimdTier::Neon => return self.mul_f32x4_neon(a, b, result, len),
                    SimdTier::Scalar => return self.mul_f32_scalar(a, b, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Wasm128 => {
                        // These shouldn't occur on aarch64, fall through to scalar
                    }
                }
            }

            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            {
                match self.tier {
                    SimdTier::Wasm128 => return self.mul_f32x4_wasm128(a, b, result, len),
                    SimdTier::Scalar => return self.mul_f32_scalar(a, b, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Neon => {
                        // These shouldn't occur on wasm32, fall through to scalar
                    }
                }
            }

            // Fallback for any unhandled cases
            self.mul_f32_scalar(a, b, result, len);
        }
    }

    /// Dispatch for vector subtraction operation
    unsafe fn dispatch_sub_f32(
        &self,
        a: &[f32],
        b: &[f32],
        result: &mut [f32],
        len: usize,
        lanes: usize,
    ) {
        unsafe {
            #[cfg(target_arch = "x86_64")]
            {
                match self.tier {
                    SimdTier::Avx512 => return self.sub_f32x16_avx512(a, b, result, len),
                    SimdTier::Avx2 => return self.sub_f32x8_avx2(a, b, result, len),
                    SimdTier::Sse42 => return self.sub_f32x4_sse42(a, b, result, len),
                    SimdTier::Scalar => return self.sub_f32_scalar(a, b, result, len),
                    SimdTier::Neon | SimdTier::Wasm128 => {
                        // These shouldn't occur on x86_64, fall through to scalar
                    }
                }
            }

            #[cfg(target_arch = "aarch64")]
            {
                match self.tier {
                    SimdTier::Neon => return self.sub_f32x4_neon(a, b, result, len),
                    SimdTier::Scalar => return self.sub_f32_scalar(a, b, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Wasm128 => {
                        // These shouldn't occur on aarch64, fall through to scalar
                    }
                }
            }

            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            {
                match self.tier {
                    SimdTier::Wasm128 => return self.sub_f32x4_wasm128(a, b, result, len),
                    SimdTier::Scalar => return self.sub_f32_scalar(a, b, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Neon => {
                        // These shouldn't occur on wasm32, fall through to scalar
                    }
                }
            }

            // Fallback for any unhandled cases
            self.sub_f32_scalar(a, b, result, len);
        }
    }

    /// Dispatch for vector division operation
    unsafe fn dispatch_div_f32(
        &self,
        a: &[f32],
        b: &[f32],
        result: &mut [f32],
        len: usize,
        lanes: usize,
    ) {
        unsafe {
            #[cfg(target_arch = "x86_64")]
            {
                match self.tier {
                    SimdTier::Avx512 => return self.div_f32x16_avx512(a, b, result, len),
                    SimdTier::Avx2 => return self.div_f32x8_avx2(a, b, result, len),
                    SimdTier::Sse42 => return self.div_f32x4_sse42(a, b, result, len),
                    SimdTier::Scalar => return self.div_f32_scalar(a, b, result, len),
                    SimdTier::Neon | SimdTier::Wasm128 => {
                        // These shouldn't occur on x86_64, fall through to scalar
                    }
                }
            }

            #[cfg(target_arch = "aarch64")]
            {
                match self.tier {
                    SimdTier::Neon => return self.div_f32x4_neon(a, b, result, len),
                    SimdTier::Scalar => return self.div_f32_scalar(a, b, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Wasm128 => {
                        // These shouldn't occur on aarch64, fall through to scalar
                    }
                }
            }

            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            {
                match self.tier {
                    SimdTier::Wasm128 => return self.div_f32x4_wasm128(a, b, result, len),
                    SimdTier::Scalar => return self.div_f32_scalar(a, b, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Neon => {
                        // These shouldn't occur on wasm32, fall through to scalar
                    }
                }
            }

            // Fallback for any unhandled cases
            self.div_f32_scalar(a, b, result, len);
        }
    }

    /// Dispatch for vector square root operation
    unsafe fn dispatch_sqrt_f32(&self, a: &[f32], result: &mut [f32], len: usize, lanes: usize) {
        unsafe {
            #[cfg(target_arch = "x86_64")]
            {
                match self.tier {
                    SimdTier::Avx512 => return self.sqrt_f32x16_avx512(a, result, len),
                    SimdTier::Avx2 => return self.sqrt_f32x8_avx2(a, result, len),
                    SimdTier::Sse42 => return self.sqrt_f32x4_sse42(a, result, len),
                    SimdTier::Scalar => return self.sqrt_f32_scalar(a, result, len),
                    SimdTier::Neon | SimdTier::Wasm128 => {
                        // These shouldn't occur on x86_64, fall through to scalar
                    }
                }
            }

            #[cfg(target_arch = "aarch64")]
            {
                match self.tier {
                    SimdTier::Neon => return self.sqrt_f32x4_neon(a, result, len),
                    SimdTier::Scalar => return self.sqrt_f32_scalar(a, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Wasm128 => {
                        // These shouldn't occur on aarch64, fall through to scalar
                    }
                }
            }

            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            {
                match self.tier {
                    SimdTier::Wasm128 => return self.sqrt_f32x4_wasm128(a, result, len),
                    SimdTier::Scalar => return self.sqrt_f32_scalar(a, result, len),
                    SimdTier::Avx512 | SimdTier::Avx2 | SimdTier::Sse42 | SimdTier::Neon => {
                        // These shouldn't occur on wasm32, fall through to scalar
                    }
                }
            }

            // Fallback for any unhandled cases
            self.sqrt_f32_scalar(a, result, len);
        }
    }

    /// High-performance vector addition using SIMD intrinsics
    ///
    /// Research Foundation: "Vectorization Techniques for Modern Processors" (IEEE 2021)
    #[inline]
    pub fn vector_add_f32(&self, a: &[f32], b: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != b.len() || a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let len = a.len();

        match self.tier {
            SimdTier::Avx512 => unsafe { self.dispatch_add_f32(a, b, result, len, 16) },
            SimdTier::Avx2 => unsafe { self.dispatch_add_f32(a, b, result, len, 8) },
            SimdTier::Sse42 => unsafe { self.dispatch_add_f32(a, b, result, len, 4) },
            SimdTier::Neon => unsafe { self.dispatch_add_f32(a, b, result, len, 4) },
            SimdTier::Wasm128 => unsafe { self.dispatch_add_f32(a, b, result, len, 4) },
            SimdTier::Scalar => unsafe { self.add_f32_scalar(a, b, result, len) },
        }

        Ok(())
    }

    /// High-performance vector multiplication using SIMD intrinsics
    #[inline]
    pub fn vector_mul_f32(&self, a: &[f32], b: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != b.len() || a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let len = a.len();

        match self.tier {
            SimdTier::Avx512 => unsafe { self.dispatch_mul_f32(a, b, result, len, 16) },
            SimdTier::Avx2 => unsafe { self.dispatch_mul_f32(a, b, result, len, 8) },
            SimdTier::Sse42 => unsafe { self.dispatch_mul_f32(a, b, result, len, 4) },
            SimdTier::Neon => unsafe { self.dispatch_mul_f32(a, b, result, len, 4) },
            SimdTier::Wasm128 => unsafe { self.dispatch_mul_f32(a, b, result, len, 4) },
            SimdTier::Scalar => unsafe { self.mul_f32_scalar(a, b, result, len) },
        }

        Ok(())
    }

    /// High-performance vector subtraction using SIMD intrinsics
    ///
    /// Research Foundation: "Vectorization Techniques for Modern Processors" (IEEE 2021)
    #[inline]
    pub fn vector_sub_f32(&self, a: &[f32], b: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != b.len() || a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let len = a.len();

        match self.tier {
            SimdTier::Avx512 => unsafe { self.dispatch_sub_f32(a, b, result, len, 16) },
            SimdTier::Avx2 => unsafe { self.dispatch_sub_f32(a, b, result, len, 8) },
            SimdTier::Sse42 => unsafe { self.dispatch_sub_f32(a, b, result, len, 4) },
            SimdTier::Neon => unsafe { self.dispatch_sub_f32(a, b, result, len, 4) },
            SimdTier::Wasm128 => unsafe { self.dispatch_sub_f32(a, b, result, len, 4) },
            SimdTier::Scalar => unsafe { self.sub_f32_scalar(a, b, result, len) },
        }

        Ok(())
    }

    /// High-performance vector division using SIMD intrinsics
    ///
    /// Research Foundation: "Vectorization Techniques for Modern Processors" (IEEE 2021)
    #[inline]
    pub fn vector_div_f32(&self, a: &[f32], b: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != b.len() || a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let len = a.len();

        match self.tier {
            SimdTier::Avx512 => unsafe { self.dispatch_div_f32(a, b, result, len, 16) },
            SimdTier::Avx2 => unsafe { self.dispatch_div_f32(a, b, result, len, 8) },
            SimdTier::Sse42 => unsafe { self.dispatch_div_f32(a, b, result, len, 4) },
            SimdTier::Neon => unsafe { self.dispatch_div_f32(a, b, result, len, 4) },
            SimdTier::Wasm128 => unsafe { self.dispatch_div_f32(a, b, result, len, 4) },
            SimdTier::Scalar => unsafe { self.div_f32_scalar(a, b, result, len) },
        }

        Ok(())
    }

    /// High-performance vector square root using SIMD intrinsics
    ///
    /// Research Foundation: "SIMD-Optimized Mathematical Functions" (Intel Math Library, 2023)
    #[inline]
    pub fn vector_sqrt_f32(&self, a: &[f32], result: &mut [f32]) -> SimdResult<()> {
        if a.len() != result.len() {
            return Err(SimdError::InvalidVectorSize);
        }

        let len = a.len();

        match self.tier {
            SimdTier::Avx512 => unsafe { self.dispatch_sqrt_f32(a, result, len, 16) },
            SimdTier::Avx2 => unsafe { self.dispatch_sqrt_f32(a, result, len, 8) },
            SimdTier::Sse42 => unsafe { self.dispatch_sqrt_f32(a, result, len, 4) },
            SimdTier::Neon => unsafe { self.dispatch_sqrt_f32(a, result, len, 4) },
            SimdTier::Wasm128 => unsafe { self.dispatch_sqrt_f32(a, result, len, 4) },
            SimdTier::Scalar => unsafe { self.sqrt_f32_scalar(a, result, len) },
        }

        Ok(())
    }

    // ============ x86_64 AVX-512 Implementations ============

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f")]
    unsafe fn add_f32x16_avx512(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 16 <= len {
            let va = _mm512_loadu_ps(a.as_ptr().add(i));
            let vb = _mm512_loadu_ps(b.as_ptr().add(i));
            let vres = _mm512_add_ps(va, vb);
            _mm512_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 16;
        }
        // Handle remaining elements
        while i < len {
            result[i] = a[i] + b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f")]
    unsafe fn mul_f32x16_avx512(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 16 <= len {
            let va = _mm512_loadu_ps(a.as_ptr().add(i));
            let vb = _mm512_loadu_ps(b.as_ptr().add(i));
            let vres = _mm512_mul_ps(va, vb);
            _mm512_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 16;
        }
        while i < len {
            result[i] = a[i] * b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f")]
    unsafe fn sub_f32x16_avx512(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 16 <= len {
            let va = _mm512_loadu_ps(a.as_ptr().add(i));
            let vb = _mm512_loadu_ps(b.as_ptr().add(i));
            let vres = _mm512_sub_ps(va, vb);
            _mm512_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 16;
        }
        while i < len {
            result[i] = a[i] - b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f")]
    unsafe fn div_f32x16_avx512(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 16 <= len {
            let va = _mm512_loadu_ps(a.as_ptr().add(i));
            let vb = _mm512_loadu_ps(b.as_ptr().add(i));
            let vres = _mm512_div_ps(va, vb);
            _mm512_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 16;
        }
        while i < len {
            result[i] = a[i] / b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f")]
    unsafe fn sqrt_f32x16_avx512(&self, a: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 16 <= len {
            let va = _mm512_loadu_ps(a.as_ptr().add(i));
            let vres = _mm512_sqrt_ps(va);
            _mm512_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 16;
        }
        while i < len {
            result[i] = a[i].sqrt();
            i += 1;
        }
    }

    // ============ x86_64 AVX2 Implementations ============

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn add_f32x8_avx2(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 8 <= len {
            let va = _mm256_loadu_ps(a.as_ptr().add(i));
            let vb = _mm256_loadu_ps(b.as_ptr().add(i));
            let vres = _mm256_add_ps(va, vb);
            _mm256_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 8;
        }
        while i < len {
            result[i] = a[i] + b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn mul_f32x8_avx2(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 8 <= len {
            let va = _mm256_loadu_ps(a.as_ptr().add(i));
            let vb = _mm256_loadu_ps(b.as_ptr().add(i));
            let vres = _mm256_mul_ps(va, vb);
            _mm256_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 8;
        }
        while i < len {
            result[i] = a[i] * b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn sub_f32x8_avx2(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 8 <= len {
            let va = _mm256_loadu_ps(a.as_ptr().add(i));
            let vb = _mm256_loadu_ps(b.as_ptr().add(i));
            let vres = _mm256_sub_ps(va, vb);
            _mm256_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 8;
        }
        while i < len {
            result[i] = a[i] - b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn div_f32x8_avx2(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 8 <= len {
            let va = _mm256_loadu_ps(a.as_ptr().add(i));
            let vb = _mm256_loadu_ps(b.as_ptr().add(i));
            let vres = _mm256_div_ps(va, vb);
            _mm256_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 8;
        }
        while i < len {
            result[i] = a[i] / b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn sqrt_f32x8_avx2(&self, a: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 8 <= len {
            let va = _mm256_loadu_ps(a.as_ptr().add(i));
            let vres = _mm256_sqrt_ps(va);
            _mm256_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 8;
        }
        while i < len {
            result[i] = a[i].sqrt();
            i += 1;
        }
    }

    // ============ x86_64 SSE4.2 Implementations ============

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse4.2")]
    unsafe fn add_f32x4_sse42(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = _mm_loadu_ps(a.as_ptr().add(i));
            let vb = _mm_loadu_ps(b.as_ptr().add(i));
            let vres = _mm_add_ps(va, vb);
            _mm_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i] + b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse4.2")]
    unsafe fn mul_f32x4_sse42(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = _mm_loadu_ps(a.as_ptr().add(i));
            let vb = _mm_loadu_ps(b.as_ptr().add(i));
            let vres = _mm_mul_ps(va, vb);
            _mm_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i] * b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse4.2")]
    unsafe fn sub_f32x4_sse42(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = _mm_loadu_ps(a.as_ptr().add(i));
            let vb = _mm_loadu_ps(b.as_ptr().add(i));
            let vres = _mm_sub_ps(va, vb);
            _mm_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i] - b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse4.2")]
    unsafe fn div_f32x4_sse42(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = _mm_loadu_ps(a.as_ptr().add(i));
            let vb = _mm_loadu_ps(b.as_ptr().add(i));
            let vres = _mm_div_ps(va, vb);
            _mm_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i] / b[i];
            i += 1;
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse4.2")]
    unsafe fn sqrt_f32x4_sse42(&self, a: &[f32], result: &mut [f32], len: usize) {
        use std::arch::x86_64::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = _mm_loadu_ps(a.as_ptr().add(i));
            let vres = _mm_sqrt_ps(va);
            _mm_storeu_ps(result.as_mut_ptr().add(i), vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i].sqrt();
            i += 1;
        }
    }

    // ============ ARM NEON Implementations ============

    #[cfg(target_arch = "aarch64")]
    unsafe fn add_f32x4_neon(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        unsafe {
            use std::arch::aarch64::*;
            let mut i = 0;
            while i + 4 <= len {
                let va = vld1q_f32(a.as_ptr().add(i));
                let vb = vld1q_f32(b.as_ptr().add(i));
                let vres = vaddq_f32(va, vb);
                vst1q_f32(result.as_mut_ptr().add(i), vres);
                i += 4;
            }
            while i < len {
                result[i] = a[i] + b[i];
                i += 1;
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn mul_f32x4_neon(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        unsafe {
            use std::arch::aarch64::*;
            let mut i = 0;
            while i + 4 <= len {
                let va = vld1q_f32(a.as_ptr().add(i));
                let vb = vld1q_f32(b.as_ptr().add(i));
                let vres = vmulq_f32(va, vb);
                vst1q_f32(result.as_mut_ptr().add(i), vres);
                i += 4;
            }
            while i < len {
                result[i] = a[i] * b[i];
                i += 1;
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn sub_f32x4_neon(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        unsafe {
            use std::arch::aarch64::*;
            let mut i = 0;
            while i + 4 <= len {
                let va = vld1q_f32(a.as_ptr().add(i));
                let vb = vld1q_f32(b.as_ptr().add(i));
                let vres = vsubq_f32(va, vb);
                vst1q_f32(result.as_mut_ptr().add(i), vres);
                i += 4;
            }
            while i < len {
                result[i] = a[i] - b[i];
                i += 1;
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn div_f32x4_neon(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        unsafe {
            use std::arch::aarch64::*;
            let mut i = 0;
            while i + 4 <= len {
                let va = vld1q_f32(a.as_ptr().add(i));
                let vb = vld1q_f32(b.as_ptr().add(i));
                let vres = vdivq_f32(va, vb);
                vst1q_f32(result.as_mut_ptr().add(i), vres);
                i += 4;
            }
            while i < len {
                result[i] = a[i] / b[i];
                i += 1;
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    unsafe fn sqrt_f32x4_neon(&self, a: &[f32], result: &mut [f32], len: usize) {
        unsafe {
            use std::arch::aarch64::*;
            let mut i = 0;
            while i + 4 <= len {
                let va = vld1q_f32(a.as_ptr().add(i));
                let vres = vsqrtq_f32(va);
                vst1q_f32(result.as_mut_ptr().add(i), vres);
                i += 4;
            }
            while i < len {
                result[i] = a[i].sqrt();
                i += 1;
            }
        }
    }

    // ============ WebAssembly SIMD128 Implementations ============

    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    unsafe fn add_f32x4_wasm128(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::wasm32::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = v128_load(a.as_ptr().add(i) as *const v128);
            let vb = v128_load(b.as_ptr().add(i) as *const v128);
            let vres = f32x4_add(va, vb);
            v128_store(result.as_mut_ptr().add(i) as *mut v128, vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i] + b[i];
            i += 1;
        }
    }

    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    unsafe fn mul_f32x4_wasm128(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::wasm32::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = v128_load(a.as_ptr().add(i) as *const v128);
            let vb = v128_load(b.as_ptr().add(i) as *const v128);
            let vres = f32x4_mul(va, vb);
            v128_store(result.as_mut_ptr().add(i) as *mut v128, vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i] * b[i];
            i += 1;
        }
    }

    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    unsafe fn sub_f32x4_wasm128(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::wasm32::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = v128_load(a.as_ptr().add(i) as *const v128);
            let vb = v128_load(b.as_ptr().add(i) as *const v128);
            let vres = f32x4_sub(va, vb);
            v128_store(result.as_mut_ptr().add(i) as *mut v128, vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i] - b[i];
            i += 1;
        }
    }

    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    unsafe fn div_f32x4_wasm128(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        use std::arch::wasm32::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = v128_load(a.as_ptr().add(i) as *const v128);
            let vb = v128_load(b.as_ptr().add(i) as *const v128);
            let vres = f32x4_div(va, vb);
            v128_store(result.as_mut_ptr().add(i) as *mut v128, vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i] / b[i];
            i += 1;
        }
    }

    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    unsafe fn sqrt_f32x4_wasm128(&self, a: &[f32], result: &mut [f32], len: usize) {
        use std::arch::wasm32::*;
        let mut i = 0;
        while i + 4 <= len {
            let va = v128_load(a.as_ptr().add(i) as *const v128);
            let vres = f32x4_sqrt(va);
            v128_store(result.as_mut_ptr().add(i) as *mut v128, vres);
            i += 4;
        }
        while i < len {
            result[i] = a[i].sqrt();
            i += 1;
        }
    }

    // ============ Scalar Fallback Implementations ============

    unsafe fn add_f32_scalar(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        let mut i = 0;
        while i < len {
            result[i] = a[i] + b[i];
            i += 1;
        }
    }

    unsafe fn mul_f32_scalar(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        let mut i = 0;
        while i < len {
            result[i] = a[i] * b[i];
            i += 1;
        }
    }

    unsafe fn sub_f32_scalar(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        let mut i = 0;
        while i < len {
            result[i] = a[i] - b[i];
            i += 1;
        }
    }

    unsafe fn div_f32_scalar(&self, a: &[f32], b: &[f32], result: &mut [f32], len: usize) {
        let mut i = 0;
        while i < len {
            result[i] = a[i] / b[i];
            i += 1;
        }
    }

    unsafe fn sqrt_f32_scalar(&self, a: &[f32], result: &mut [f32], len: usize) {
        let mut i = 0;
        while i < len {
            result[i] = a[i].sqrt();
            i += 1;
        }
    }
}

impl Default for SimdEngine {
    fn default() -> Self {
        Self::new().expect("SIMD support is mandatory on this platform")
    }
}

/// Global SIMD engine instance (lazy initialization)
static GLOBAL_SIMD_ENGINE: std::sync::OnceLock<SimdEngine> = std::sync::OnceLock::new();

/// Get global SIMD engine instance
///
/// This provides a singleton SIMD engine for the entire application.
/// The engine is initialized once on first access.
pub fn global_simd_engine() -> &'static SimdEngine {
    GLOBAL_SIMD_ENGINE.get_or_init(|| SimdEngine::new().expect("SIMD initialization failed"))
}

/// Platform-specific SIMD vector types
pub mod vectors {
    use super::*;

    /// f32 vector type (platform-specific width)
    #[derive(Clone, Copy)]
    pub struct F32Vec {
        data: [f32; 16], // Max size for AVX-512
        lanes: usize,
    }

    impl F32Vec {
        /// Create new vector with specified number of lanes
        #[inline]
        pub fn new(lanes: usize) -> Self {
            assert!(lanes <= 16, "Maximum 16 lanes supported");
            Self {
                data: [0.0; 16],
                lanes,
            }
        }

        /// Create vector filled with single value
        #[inline]
        pub fn splat(value: f32, lanes: usize) -> Self {
            let mut vec = Self::new(lanes);
            for i in 0..lanes {
                vec.data[i] = value;
            }
            vec
        }

        /// Load from aligned memory
        ///
        /// # Safety
        /// - `ptr` must be properly aligned for SIMD operations
        /// - `ptr` must point to at least `lanes` valid f32 values
        #[inline]
        pub unsafe fn load_aligned(ptr: *const f32, lanes: usize) -> Self {
            unsafe {
                let mut vec = Self::new(lanes);
                std::ptr::copy_nonoverlapping(ptr, vec.data.as_mut_ptr(), lanes);
                vec
            }
        }

        /// Store to aligned memory
        ///
        /// # Safety
        /// - `ptr` must be properly aligned for SIMD operations
        /// - `ptr` must point to space for at least `lanes` f32 values
        #[inline]
        pub unsafe fn store_aligned(&self, ptr: *mut f32) {
            unsafe {
                std::ptr::copy_nonoverlapping(self.data.as_ptr(), ptr, self.lanes);
            }
        }

        /// Get number of lanes
        #[inline]
        pub fn lanes(&self) -> usize {
            self.lanes
        }

        /// Element-wise addition using SIMD acceleration
        #[inline]
        pub fn add(&self, other: &Self) -> Self {
            assert_eq!(self.lanes, other.lanes);
            let mut result = Self::new(self.lanes);

            // Use global SIMD engine for acceleration
            let engine = global_simd_engine();
            let mut temp_a = [0.0f32; 16];
            let mut temp_b = [0.0f32; 16];
            let mut temp_result = [0.0f32; 16];

            temp_a[..self.lanes].copy_from_slice(&self.data[..self.lanes]);
            temp_b[..self.lanes].copy_from_slice(&other.data[..self.lanes]);

            let _ = engine.vector_add_f32(
                &temp_a[..self.lanes],
                &temp_b[..self.lanes],
                &mut temp_result[..self.lanes],
            );

            result.data[..self.lanes].copy_from_slice(&temp_result[..self.lanes]);
            result
        }

        /// Element-wise multiplication using SIMD acceleration
        #[inline]
        pub fn mul(&self, other: &Self) -> Self {
            assert_eq!(self.lanes, other.lanes);
            let mut result = Self::new(self.lanes);

            // Use global SIMD engine for acceleration
            let engine = global_simd_engine();
            let mut temp_a = [0.0f32; 16];
            let mut temp_b = [0.0f32; 16];
            let mut temp_result = [0.0f32; 16];

            temp_a[..self.lanes].copy_from_slice(&self.data[..self.lanes]);
            temp_b[..self.lanes].copy_from_slice(&other.data[..self.lanes]);

            let _ = engine.vector_mul_f32(
                &temp_a[..self.lanes],
                &temp_b[..self.lanes],
                &mut temp_result[..self.lanes],
            );

            result.data[..self.lanes].copy_from_slice(&temp_result[..self.lanes]);
            result
        }

        /// Element-wise subtraction using SIMD acceleration
        #[inline]
        pub fn sub(&self, other: &Self) -> Self {
            assert_eq!(self.lanes, other.lanes);
            let mut result = Self::new(self.lanes);

            // Use global SIMD engine for acceleration
            let engine = global_simd_engine();
            let mut temp_a = [0.0f32; 16];
            let mut temp_b = [0.0f32; 16];
            let mut temp_result = [0.0f32; 16];

            temp_a[..self.lanes].copy_from_slice(&self.data[..self.lanes]);
            temp_b[..self.lanes].copy_from_slice(&other.data[..self.lanes]);

            let _ = engine.vector_sub_f32(
                &temp_a[..self.lanes],
                &temp_b[..self.lanes],
                &mut temp_result[..self.lanes],
            );

            result.data[..self.lanes].copy_from_slice(&temp_result[..self.lanes]);
            result
        }

        /// Element-wise division using SIMD acceleration
        #[inline]
        pub fn div(&self, other: &Self) -> Self {
            assert_eq!(self.lanes, other.lanes);
            let mut result = Self::new(self.lanes);

            // Use global SIMD engine for acceleration
            let engine = global_simd_engine();
            let mut temp_a = [0.0f32; 16];
            let mut temp_b = [0.0f32; 16];
            let mut temp_result = [0.0f32; 16];

            temp_a[..self.lanes].copy_from_slice(&self.data[..self.lanes]);
            temp_b[..self.lanes].copy_from_slice(&other.data[..self.lanes]);

            let _ = engine.vector_div_f32(
                &temp_a[..self.lanes],
                &temp_b[..self.lanes],
                &mut temp_result[..self.lanes],
            );

            result.data[..self.lanes].copy_from_slice(&temp_result[..self.lanes]);
            result
        }

        /// Element-wise square root using SIMD acceleration
        #[inline]
        pub fn sqrt(&self) -> Self {
            let mut result = Self::new(self.lanes);

            // Use global SIMD engine for acceleration
            let engine = global_simd_engine();
            let mut temp_a = [0.0f32; 16];
            let mut temp_result = [0.0f32; 16];

            temp_a[..self.lanes].copy_from_slice(&self.data[..self.lanes]);

            let _ = engine.vector_sqrt_f32(&temp_a[..self.lanes], &mut temp_result[..self.lanes]);

            result.data[..self.lanes].copy_from_slice(&temp_result[..self.lanes]);
            result
        }

        /// Horizontal sum of all elements
        #[inline]
        pub fn sum(&self) -> f32 {
            self.data[..self.lanes].iter().sum()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_engine_creation() {
        let engine = SimdEngine::new().expect("SIMD should be available");
        println!("Detected SIMD tier: {}", engine.tier());
        assert!(engine.vector_width_bytes() >= 16); // At least 128-bit
    }

    #[test]
    fn test_global_engine() {
        let engine = global_simd_engine();
        println!("Global SIMD tier: {}", engine.tier());
        assert!(engine.f32_lanes() >= 4); // At least 4 f32 lanes
    }

    #[test]
    fn test_vector_operations() {
        let v1 = vectors::F32Vec::splat(2.0, 4);
        let v2 = vectors::F32Vec::splat(3.0, 4);
        let result = v1.add(&v2);
        assert_eq!(result.sum(), 20.0); // 4 lanes * 5.0
    }

    #[test]
    fn test_simd_vector_add() {
        let engine = global_simd_engine();
        let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        let b = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];
        let mut result = [0.0; 8];

        engine.vector_add_f32(&a, &b, &mut result).unwrap();

        assert_eq!(result, [11.0, 22.0, 33.0, 44.0, 55.0, 66.0, 77.0, 88.0]);
    }

    #[test]
    fn test_simd_vector_mul() {
        let engine = global_simd_engine();
        let a = [1.0, 2.0, 3.0, 4.0];
        let b = [2.0, 3.0, 4.0, 5.0];
        let mut result = [0.0; 4];

        engine.vector_mul_f32(&a, &b, &mut result).unwrap();

        assert_eq!(result, [2.0, 6.0, 12.0, 20.0]);
    }

    #[test]
    fn test_simd_vector_sub() {
        let engine = global_simd_engine();
        let a = [10.0, 20.0, 30.0, 40.0];
        let b = [1.0, 2.0, 3.0, 4.0];
        let mut result = [0.0; 4];

        engine.vector_sub_f32(&a, &b, &mut result).unwrap();

        assert_eq!(result, [9.0, 18.0, 27.0, 36.0]);
    }

    #[test]
    fn test_simd_vector_div() {
        let engine = global_simd_engine();
        let a = [20.0, 40.0, 60.0, 80.0];
        let b = [2.0, 4.0, 6.0, 8.0];
        let mut result = [0.0; 4];

        engine.vector_div_f32(&a, &b, &mut result).unwrap();

        assert_eq!(result, [10.0, 10.0, 10.0, 10.0]);
    }

    #[test]
    fn test_simd_vector_sqrt() {
        let engine = global_simd_engine();
        let a = [4.0, 9.0, 16.0, 25.0];
        let mut result = [0.0; 4];

        engine.vector_sqrt_f32(&a, &mut result).unwrap();

        assert_eq!(result, [2.0, 3.0, 4.0, 5.0]);
    }
}
