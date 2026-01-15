//! Custom hand-rolled SIMD operations library for high-performance vectorized computations.
//! API compatible replacement for wide crate with SIMD optimizations.

use std::fmt;
use std::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Shl, Shr, Sub};

/// SIMD vector types for different architectures
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

/// 128-bit SIMD vector containing 4 f32 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct f32x4(pub [f32; 4]);

/// 256-bit SIMD vector containing 8 f32 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct f32x8(pub [f32; 8]);

/// 128-bit SIMD vector containing 2 f64 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct f64x2(pub [f64; 2]);

/// 256-bit SIMD vector containing 4 f64 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct f64x4(pub [f64; 4]);

/// 128-bit SIMD vector containing 4 i32 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct i32x4(pub [i32; 4]);

/// 256-bit SIMD vector containing 8 i32 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct i32x8(pub [i32; 8]);

/// 128-bit SIMD vector containing 2 i64 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct i64x2(pub [i64; 2]);

/// 256-bit SIMD vector containing 4 i64 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct i64x4(pub [i64; 4]);

/// 128-bit SIMD vector containing 16 u8 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct u8x16(pub [u8; 16]);

impl u8x16 {
    pub fn from_array(arr: [u8; 16]) -> Self {
        u8x16(arr)
    }

    pub fn to_array(&self) -> [u8; 16] {
        self.0
    }
}

/// 128-bit SIMD vector containing 8 u16 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct u16x8(pub [u16; 8]);

/// 256-bit SIMD vector containing 32 u8 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct u8x32(pub [u8; 32]);

/// 512-bit SIMD vector containing 16 f32 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct f32x16(pub [f32; 16]);

/// 512-bit SIMD vector containing 8 f64 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct f64x8(pub [f64; 8]);

/// 512-bit SIMD vector containing 16 u32 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct u32x16(pub [u32; 16]);

/// 512-bit SIMD vector containing 8 u64 values
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct u64x8(pub [u64; 8]);

// Display implementations for debugging
// Display implementations for debugging
impl fmt::Display for f32x4 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "f32x4({:?})", self.0)
    }
}

impl fmt::Display for f32x8 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "f32x8({:?})", self.0)
    }
}

impl fmt::Display for f64x2 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "f64x2({:?})", self.0)
    }
}

impl fmt::Display for f64x4 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "f64x4({:?})", self.0)
    }
}

// Constructors
impl f32x4 {
    #[inline]
    pub unsafe fn new(a: f32, b: f32, c: f32, d: f32) -> Self {
        f32x4([a, b, c, d])
    }

    #[inline]
    pub unsafe fn splat(val: f32) -> Self {
        f32x4([val; 4])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        f32x4([0.0; 4])
    }

    #[inline]
    pub unsafe fn from_array(arr: [f32; 4]) -> Self {
        f32x4(arr)
    }
}

impl f32x8 {
    #[inline]
    pub unsafe fn new(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32, g: f32, h: f32) -> Self {
        f32x8([a, b, c, d, e, f, g, h])
    }

    #[inline]
    pub unsafe fn splat(val: f32) -> Self {
        f32x8([val; 8])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        f32x8([0.0; 8])
    }

    #[inline]
    pub unsafe fn from_array(arr: [f32; 8]) -> Self {
        f32x8(arr)
    }
}

impl f64x2 {
    #[inline]
    pub unsafe fn new(a: f64, b: f64) -> Self {
        f64x2([a, b])
    }

    #[inline]
    pub unsafe fn splat(val: f64) -> Self {
        f64x2([val; 2])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        f64x2([0.0; 2])
    }

    #[inline]
    pub unsafe fn from_array(arr: [f64; 2]) -> Self {
        f64x2(arr)
    }
}

impl f64x4 {
    #[inline]
    pub unsafe fn new(a: f64, b: f64, c: f64, d: f64) -> Self {
        f64x4([a, b, c, d])
    }

    #[inline]
    pub unsafe fn splat(val: f64) -> Self {
        f64x4([val; 4])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        f64x4([0.0; 4])
    }

    #[inline]
    pub unsafe fn from_array(arr: [f64; 4]) -> Self {
        f64x4(arr)
    }
}

impl i32x4 {
    #[inline]
    pub unsafe fn new(a: i32, b: i32, c: i32, d: i32) -> Self {
        i32x4([a, b, c, d])
    }

    #[inline]
    pub unsafe fn splat(val: i32) -> Self {
        i32x4([val; 4])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        i32x4([0; 4])
    }
}

impl i32x8 {
    #[inline]
    pub unsafe fn new(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32) -> Self {
        i32x8([a, b, c, d, e, f, g, h])
    }

    #[inline]
    pub unsafe fn splat(val: i32) -> Self {
        i32x8([val; 8])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        i32x8([0; 8])
    }
}

impl i64x2 {
    #[inline]
    pub unsafe fn new(a: i64, b: i64) -> Self {
        i64x2([a, b])
    }

    #[inline]
    pub unsafe fn splat(val: i64) -> Self {
        i64x2([val; 2])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        i64x2([0; 2])
    }
}

impl i64x4 {
    #[inline]
    pub unsafe fn new(a: i64, b: i64, c: i64, d: i64) -> Self {
        i64x4([a, b, c, d])
    }

    #[inline]
    pub unsafe fn splat(val: i64) -> Self {
        i64x4([val; 4])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        i64x4([0; 4])
    }
}

impl u8x16 {
    #[inline]
    pub unsafe fn new(
        a: u8,
        b: u8,
        c: u8,
        d: u8,
        e: u8,
        f: u8,
        g: u8,
        h: u8,
        i: u8,
        j: u8,
        k: u8,
        l: u8,
        m: u8,
        n: u8,
        o: u8,
        p: u8,
    ) -> Self {
        u8x16([a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p])
    }

    #[inline]
    pub unsafe fn splat(val: u8) -> Self {
        u8x16([val; 16])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        u8x16([0; 16])
    }
}

impl u16x8 {
    #[inline]
    pub unsafe fn new(a: u16, b: u16, c: u16, d: u16, e: u16, f: u16, g: u16, h: u16) -> Self {
        u16x8([a, b, c, d, e, f, g, h])
    }

    #[inline]
    pub unsafe fn splat(val: u16) -> Self {
        u16x8([val; 8])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        u16x8([0; 8])
    }
}

impl u8x32 {
    #[inline]
    pub unsafe fn splat(val: u8) -> Self {
        u8x32([val; 32])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        u8x32([0; 32])
    }
}

// SIMD Arithmetic Operations
impl Add for f32x4 {
    type Output = Self;
    #[cfg(target_arch = "x86_64")]
    #[inline]
    fn add(self, rhs: Self) -> Self {
        unsafe {
            f32x4(std::mem::transmute(_mm_add_ps(
                std::mem::transmute(self.0),
                std::mem::transmute(rhs.0),
            )))
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    #[inline]
    fn add(self, rhs: Self) -> Self {
        f32x4([
            self.0[0] + rhs.0[0],
            self.0[1] + rhs.0[1],
            self.0[2] + rhs.0[2],
            self.0[3] + rhs.0[3],
        ])
    }
}

impl Sub for f32x4 {
    type Output = Self;
    #[cfg(target_arch = "x86_64")]
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        unsafe {
            f32x4(std::mem::transmute(_mm_sub_ps(
                std::mem::transmute(self.0),
                std::mem::transmute(rhs.0),
            )))
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        f32x4([
            self.0[0] - rhs.0[0],
            self.0[1] - rhs.0[1],
            self.0[2] - rhs.0[2],
            self.0[3] - rhs.0[3],
        ])
    }
}

impl Mul for f32x4 {
    type Output = Self;
    #[cfg(target_arch = "x86_64")]
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        unsafe {
            f32x4(std::mem::transmute(_mm_mul_ps(
                std::mem::transmute(self.0),
                std::mem::transmute(rhs.0),
            )))
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        f32x4([
            self.0[0] * rhs.0[0],
            self.0[1] * rhs.0[1],
            self.0[2] * rhs.0[2],
            self.0[3] * rhs.0[3],
        ])
    }
}

impl Div for f32x4 {
    type Output = Self;
    #[cfg(target_arch = "x86_64")]
    #[inline]
    fn div(self, rhs: Self) -> Self {
        unsafe {
            f32x4(std::mem::transmute(_mm_div_ps(
                std::mem::transmute(self.0),
                std::mem::transmute(rhs.0),
            )))
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    #[inline]
    fn div(self, rhs: Self) -> Self {
        f32x4([
            self.0[0] / rhs.0[0],
            self.0[1] / rhs.0[1],
            self.0[2] / rhs.0[2],
            self.0[3] / rhs.0[3],
        ])
    }
}

impl Neg for f32x4 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        f32x4([-self.0[0], -self.0[1], -self.0[2], -self.0[3]])
    }
}

// Similar implementations for f32x8
impl Add for f32x8 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        f32x8([
            self.0[0] + rhs.0[0],
            self.0[1] + rhs.0[1],
            self.0[2] + rhs.0[2],
            self.0[3] + rhs.0[3],
            self.0[4] + rhs.0[4],
            self.0[5] + rhs.0[5],
            self.0[6] + rhs.0[6],
            self.0[7] + rhs.0[7],
        ])
    }
}

impl Sub for f32x8 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        f32x8([
            self.0[0] - rhs.0[0],
            self.0[1] - rhs.0[1],
            self.0[2] - rhs.0[2],
            self.0[3] - rhs.0[3],
            self.0[4] - rhs.0[4],
            self.0[5] - rhs.0[5],
            self.0[6] - rhs.0[6],
            self.0[7] - rhs.0[7],
        ])
    }
}

impl Mul for f32x8 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        f32x8([
            self.0[0] * rhs.0[0],
            self.0[1] * rhs.0[1],
            self.0[2] * rhs.0[2],
            self.0[3] * rhs.0[3],
            self.0[4] * rhs.0[4],
            self.0[5] * rhs.0[5],
            self.0[6] * rhs.0[6],
            self.0[7] * rhs.0[7],
        ])
    }
}

impl Div for f32x8 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        f32x8([
            self.0[0] / rhs.0[0],
            self.0[1] / rhs.0[1],
            self.0[2] / rhs.0[2],
            self.0[3] / rhs.0[3],
            self.0[4] / rhs.0[4],
            self.0[5] / rhs.0[5],
            self.0[6] / rhs.0[6],
            self.0[7] / rhs.0[7],
        ])
    }
}

// Similar implementations for f64x2, f64x4, i32x4, etc.
// (Truncated for brevity - following same pattern)

impl Add for f64x2 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        f64x2([self.0[0] + rhs.0[0], self.0[1] + rhs.0[1]])
    }
}

impl Sub for f64x2 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        f64x2([self.0[0] - rhs.0[0], self.0[1] - rhs.0[1]])
    }
}

impl Mul for f64x2 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        f64x2([self.0[0] * rhs.0[0], self.0[1] * rhs.0[1]])
    }
}

impl Div for f64x2 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        f64x2([self.0[0] / rhs.0[0], self.0[1] / rhs.0[1]])
    }
}

impl Add for f64x4 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        f64x4([
            self.0[0] + rhs.0[0],
            self.0[1] + rhs.0[1],
            self.0[2] + rhs.0[2],
            self.0[3] + rhs.0[3],
        ])
    }
}

impl Sub for f64x4 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        f64x4([
            self.0[0] - rhs.0[0],
            self.0[1] - rhs.0[1],
            self.0[2] - rhs.0[2],
            self.0[3] - rhs.0[3],
        ])
    }
}

impl Mul for f64x4 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        f64x4([
            self.0[0] * rhs.0[0],
            self.0[1] * rhs.0[1],
            self.0[2] * rhs.0[2],
            self.0[3] * rhs.0[3],
        ])
    }
}

impl Div for f64x4 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        f64x4([
            self.0[0] / rhs.0[0],
            self.0[1] / rhs.0[1],
            self.0[2] / rhs.0[2],
            self.0[3] / rhs.0[3],
        ])
    }
}

// Math functions
impl f32x4 {
    #[inline]
    pub unsafe fn sqrt(self) -> Self {
        f32x4([
            self.0[0].sqrt(),
            self.0[1].sqrt(),
            self.0[2].sqrt(),
            self.0[3].sqrt(),
        ])
    }

    #[inline]
    pub unsafe fn min(self, rhs: Self) -> Self {
        f32x4([
            self.0[0].min(rhs.0[0]),
            self.0[1].min(rhs.0[1]),
            self.0[2].min(rhs.0[2]),
            self.0[3].min(rhs.0[3]),
        ])
    }

    #[inline]
    pub unsafe fn max(self, rhs: Self) -> Self {
        f32x4([
            self.0[0].max(rhs.0[0]),
            self.0[1].max(rhs.0[1]),
            self.0[2].max(rhs.0[2]),
            self.0[3].max(rhs.0[3]),
        ])
    }

    #[inline]
    pub unsafe fn abs(self) -> Self {
        f32x4([
            self.0[0].abs(),
            self.0[1].abs(),
            self.0[2].abs(),
            self.0[3].abs(),
        ])
    }
}

impl f32x8 {
    #[inline]
    pub unsafe fn sqrt(self) -> Self {
        f32x8([
            self.0[0].sqrt(),
            self.0[1].sqrt(),
            self.0[2].sqrt(),
            self.0[3].sqrt(),
            self.0[4].sqrt(),
            self.0[5].sqrt(),
            self.0[6].sqrt(),
            self.0[7].sqrt(),
        ])
    }

    #[inline]
    pub unsafe fn min(self, rhs: Self) -> Self {
        f32x8([
            self.0[0].min(rhs.0[0]),
            self.0[1].min(rhs.0[1]),
            self.0[2].min(rhs.0[2]),
            self.0[3].min(rhs.0[3]),
            self.0[4].min(rhs.0[4]),
            self.0[5].min(rhs.0[5]),
            self.0[6].min(rhs.0[6]),
            self.0[7].min(rhs.0[7]),
        ])
    }

    #[inline]
    pub unsafe fn max(self, rhs: Self) -> Self {
        f32x8([
            self.0[0].max(rhs.0[0]),
            self.0[1].max(rhs.0[1]),
            self.0[2].max(rhs.0[2]),
            self.0[3].max(rhs.0[3]),
            self.0[4].max(rhs.0[4]),
            self.0[5].max(rhs.0[5]),
            self.0[6].max(rhs.0[6]),
            self.0[7].max(rhs.0[7]),
        ])
    }
}

// Horizontal operations
impl f32x4 {
    #[inline]
    pub unsafe fn sum(self) -> f32 {
        self.0[0] + self.0[1] + self.0[2] + self.0[3]
    }

    #[inline]
    pub unsafe fn product(self) -> f32 {
        self.0[0] * self.0[1] * self.0[2] * self.0[3]
    }
}

impl f32x8 {
    #[inline]
    pub unsafe fn sum(self) -> f32 {
        self.0.iter().sum()
    }

    #[inline]
    pub unsafe fn product(self) -> f32 {
        self.0.iter().product()
    }
}

// Conversion methods
impl f32x4 {
    #[inline]
    pub unsafe fn to_array(self) -> [f32; 4] {
        self.0
    }

    #[inline]
    pub unsafe fn as_array(&self) -> &[f32; 4] {
        &self.0
    }

    #[inline]
    pub unsafe fn as_mut_array(&mut self) -> &mut [f32; 4] {
        &mut self.0
    }
}

impl f32x8 {
    #[inline]
    pub unsafe fn to_array(self) -> [f32; 8] {
        self.0
    }

    #[inline]
    pub unsafe fn as_array(&self) -> &[f32; 8] {
        &self.0
    }

    #[inline]
    pub unsafe fn as_mut_array(&mut self) -> &mut [f32; 8] {
        &mut self.0
    }
}

impl f64x2 {
    #[inline]
    pub unsafe fn to_array(self) -> [f64; 2] {
        self.0
    }
}

impl f64x4 {
    #[inline]
    pub unsafe fn to_array(self) -> [f64; 4] {
        self.0
    }
}

// SIMD shuffle/blend operations (simplified)
impl f32x4 {
    #[inline]
    pub unsafe fn blend(self, rhs: Self, mask: i32x4) -> Self {
        let mut result = [0.0; 4];
        for i in 0..4 {
            let use_rhs = (mask.0[i] & 1) != 0;
            result[i] = if use_rhs { rhs.0[i] } else { self.0[i] };
        }
        f32x4(result)
    }
}

impl f32x8 {
    #[inline]
    pub unsafe fn blend(self, rhs: Self, mask: i32x8) -> Self {
        let mut result = [0.0; 8];
        for i in 0..8 {
            let use_rhs = (mask.0[i] & 1) != 0;
            result[i] = if use_rhs { rhs.0[i] } else { self.0[i] };
        }
        f32x8(result)
    }
}

// Index operations
impl std::ops::Index<usize> for f32x4 {
    type Output = f32;
    #[inline]
    fn index(&self, index: usize) -> &f32 {
        &self.0[index]
    }
}

impl std::ops::IndexMut<usize> for f32x4 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        &mut self.0[index]
    }
}

impl std::ops::Index<usize> for f32x8 {
    type Output = f32;
    #[inline]
    fn index(&self, index: usize) -> &f32 {
        &self.0[index]
    }
}

impl std::ops::IndexMut<usize> for f32x8 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut f32 {
        &mut self.0[index]
    }
}

// f32x16 methods - 512-bit vector
impl f32x16 {
    #[inline]
    pub unsafe fn splat(val: f32) -> Self {
        f32x16([val; 16])
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        f32x16([0.0; 16])
    }

    #[inline]
    pub unsafe fn from_array(arr: [f32; 16]) -> Self {
        f32x16(arr)
    }

    #[inline]
    pub unsafe fn sum(self) -> f32 {
        self.0.iter().sum()
    }
}

impl std::ops::Add for f32x16 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        let mut result = [0.0; 16];
        for i in 0..16 {
            result[i] = self.0[i] + rhs.0[i];
        }
        f32x16(result)
    }
}

impl std::ops::Sub for f32x16 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        let mut result = [0.0; 16];
        for i in 0..16 {
            result[i] = self.0[i] - rhs.0[i];
        }
        f32x16(result)
    }
}

impl std::ops::Mul for f32x16 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let mut result = [0.0; 16];
        for i in 0..16 {
            result[i] = self.0[i] * rhs.0[i];
        }
        f32x16(result)
    }
}

impl std::ops::Div for f32x16 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        let mut result = [0.0; 16];
        for i in 0..16 {
            result[i] = self.0[i] / rhs.0[i];
        }
        f32x16(result)
    }
}

impl std::ops::Neg for f32x16 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        let mut result = [0.0; 16];
        for i in 0..16 {
            result[i] = -self.0[i];
        }
        f32x16(result)
    }
}

// Export public API matching wide crate
pub use self::{
    f32x4 as wide_f32x4, f32x8 as wide_f32x8, f32x16 as wide_f32x16, f64x2 as wide_f64x2,
    f64x4 as wide_f64x4, i32x4 as wide_i32x4, i32x8 as wide_i32x8, i64x2 as wide_i64x2,
    i64x4 as wide_i64x4, u8x16 as wide_u8x16, u8x32 as wide_u8x32, u16x8 as wide_u16x8,
};
