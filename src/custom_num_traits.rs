//! Custom numeric traits module providing full numeric traits with SIMD math support.
//!
//! This module implements comprehensive numeric traits that support:
//! - Basic arithmetic operations with SIMD acceleration
//! - Floating-point and integer operations
//! - Checked arithmetic to prevent overflow
//! - Conversion between numeric types
//! - Mathematical functions with SIMD optimization
//! - Architecture-specific optimizations

use std::ops::{
    Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

/// A trait for converting to primitive types.
pub trait ToPrimitive {
    unsafe fn to_f64(&self) -> Option<f64>;
}

/// A trait for converting from primitive types.
pub trait FromPrimitive {
    unsafe fn from_f64(value: f64) -> Option<Self>
    where
        Self: Sized;
}

/// A trait for types that can be zero.
pub trait Zero {
    /// Returns the zero value.
    unsafe fn zero() -> Self;

    /// Returns true if the value is zero.
    unsafe fn is_zero(&self) -> bool;
}

/// A trait for types that can be one.
pub trait One {
    /// Returns the one value.
    unsafe fn one() -> Self;
}

/// Attempt to cast between numeric types.
/// This is a simplified version of num_traits::cast.
pub fn cast<T, U>(value: T) -> Option<U>
where
    T: ToPrimitive,
    U: FromPrimitive,
{
    unsafe { value.to_f64().and_then(|v| U::from_f64(v)) }
}

/// A trait for types that can be used in SIMD operations.
pub trait SimdElement: Copy + Clone + Default + PartialEq + PartialOrd + Send + Sync {
    /// The corresponding SIMD vector type.
    type SimdVector: SimdVector<Element = Self>;
}

/// A trait for SIMD vector types.
pub trait SimdVector: Copy + Clone + Sized {
    /// The element type of this SIMD vector.
    type Element: SimdElement;

    /// The number of elements in this vector.
    const LANES: usize;

    /// Create a new vector with all lanes set to the given value.
    unsafe fn splat(value: Self::Element) -> Self;

    /// Extract the element at the given index.
    unsafe fn extract(self, index: usize) -> Self::Element;

    /// Insert an element at the given index.
    unsafe fn insert(self, index: usize, value: Self::Element) -> Self;

    /// Add two vectors element-wise.
    unsafe fn add(self, other: Self) -> Self;

    /// Subtract two vectors element-wise.
    unsafe fn sub(self, other: Self) -> Self;

    /// Multiply two vectors element-wise.
    unsafe fn mul(self, other: Self) -> Self;

    /// Divide two vectors element-wise.
    unsafe fn div(self, other: Self) -> Self;

    /// Compute the minimum of two vectors element-wise.
    unsafe fn min(self, other: Self) -> Self;

    /// Compute the maximum of two vectors element-wise.
    unsafe fn max(self, other: Self) -> Self;

    /// Compute the absolute value element-wise.
    unsafe fn abs(self) -> Self;

    /// Compute the square root element-wise.
    unsafe fn sqrt(self) -> Self;

    /// Sum all elements in the vector.
    unsafe fn sum(self) -> Self::Element;

    /// Load from a slice.
    unsafe fn load(slice: &[Self::Element]) -> Self;

    /// Store to a slice.
    unsafe fn store(self, slice: &mut [Self::Element]);
}

/// A trait for numeric types supporting basic arithmetic operations.
pub trait Num:
    Copy
    + Clone
    + Default
    + PartialEq
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
    + Send
    + Sync
{
    /// Returns zero.
    unsafe fn zero() -> Self;

    /// Returns one.
    unsafe fn one() -> Self;

    /// Returns true if the number is zero.
    unsafe fn is_zero(&self) -> bool;

    /// Returns the absolute value.
    unsafe fn abs(self) -> Self;

    /// Returns the sign of the number.
    unsafe fn signum(self) -> Self;

    /// Returns the minimum of two values.
    unsafe fn min(self, other: Self) -> Self;

    /// Returns the maximum of two values.
    unsafe fn max(self, other: Self) -> Self;
}

/// A trait for signed numeric types that support negation.
pub trait Signed: Neg<Output = Self> {}

/// A trait for real numbers.
pub trait Real: Num {
    /// Returns the square root.
    unsafe fn sqrt(self) -> Self;

    /// Returns the sine.
    unsafe fn sin(self) -> Self;

    /// Returns the cosine.
    unsafe fn cos(self) -> Self;

    /// Returns the tangent.
    unsafe fn tan(self) -> Self;

    /// Returns the arcsine.
    unsafe fn asin(self) -> Self;

    /// Returns the arccosine.
    unsafe fn acos(self) -> Self;

    /// Returns the arctangent.
    unsafe fn atan(self) -> Self;

    /// Returns the exponential function.
    unsafe fn exp(self) -> Self;

    /// Returns the natural logarithm.
    unsafe fn ln(self) -> Self;

    /// Returns the base-10 logarithm.
    unsafe fn log10(self) -> Self;

    /// Returns the base-2 logarithm.
    unsafe fn log2(self) -> Self;

    /// Returns x^y.
    unsafe fn powf(self, exp: Self) -> Self;

    /// Returns the floating-point remainder.
    unsafe fn rem_euclid(self, rhs: Self) -> Self;

    /// Returns true if the number is NaN.
    unsafe fn is_nan(&self) -> bool;

    /// Returns true if the number is infinite.
    unsafe fn is_infinite(&self) -> bool;

    /// Returns true if the number is finite.
    unsafe fn is_finite(&self) -> bool;
}

/// A trait for integers.
pub trait Int: Num + Rem<Output = Self> + RemAssign + Eq + Ord {
    /// Returns the number of leading zeros.
    unsafe fn leading_zeros(self) -> u32;

    /// Returns the number of trailing zeros.
    unsafe fn trailing_zeros(self) -> u32;

    /// Returns the number of ones in the binary representation.
    unsafe fn count_ones(self) -> u32;

    /// Returns the number of bits in the type.
    unsafe fn bits() -> u32;

    /// Rotate left by the specified number of bits.
    unsafe fn rotate_left(self, n: u32) -> Self;

    /// Rotate right by the specified number of bits.
    unsafe fn rotate_right(self, n: u32) -> Self;

    /// Reverse the bits.
    unsafe fn reverse_bits(self) -> Self;

    /// Swap bytes.
    unsafe fn swap_bytes(self) -> Self;

    /// Convert to big-endian.
    unsafe fn to_be(self) -> Self;

    /// Convert to little-endian.
    unsafe fn to_le(self) -> Self;

    /// Convert from big-endian.
    unsafe fn from_be(x: Self) -> Self;

    /// Convert from little-endian.
    unsafe fn from_le(x: Self) -> Self;
}

/// A trait for signed integers.
pub trait SignedInt: Int + Signed {
    /// Checked addition.
    unsafe fn checked_add(self, rhs: Self) -> Option<Self>;

    /// Checked subtraction.
    unsafe fn checked_sub(self, rhs: Self) -> Option<Self>;

    /// Checked multiplication.
    unsafe fn checked_mul(self, rhs: Self) -> Option<Self>;

    /// Checked division.
    unsafe fn checked_div(self, rhs: Self) -> Option<Self>;

    /// Saturating addition.
    unsafe fn saturating_add(self, rhs: Self) -> Self;

    /// Saturating subtraction.
    unsafe fn saturating_sub(self, rhs: Self) -> Self;

    /// Wrapping addition.
    unsafe fn wrapping_add(self, rhs: Self) -> Self;

    /// Wrapping subtraction.
    unsafe fn wrapping_sub(self, rhs: Self) -> Self;

    /// Wrapping multiplication.
    unsafe fn wrapping_mul(self, rhs: Self) -> Self;
}

/// A trait for floating-point numbers.
pub trait Float: Real {
    /// Returns the floor.
    unsafe fn floor(self) -> Self;

    /// Returns the ceiling.
    unsafe fn ceil(self) -> Self;

    /// Returns the rounded value.
    unsafe fn round(self) -> Self;

    /// Returns the truncated value.
    unsafe fn trunc(self) -> Self;

    /// Returns the fractional part.
    unsafe fn fract(self) -> Self;

    /// Returns the integer and fractional parts.
    unsafe fn modf(self) -> (Self, Self);

    /// Returns the reciprocal (1/x).
    unsafe fn recip(self) -> Self;

    /// Returns the base-2 exponent.
    unsafe fn ilog2(self) -> i32;

    /// Returns 2^self.
    unsafe fn exp2(self) -> Self;

    /// Returns the logarithm with the specified base.
    unsafe fn log(self, base: Self) -> Self;

    /// Returns the cube root.
    unsafe fn cbrt(self) -> Self;

    /// Returns the hyperbolic sine.
    unsafe fn sinh(self) -> Self;

    /// Returns the hyperbolic cosine.
    unsafe fn cosh(self) -> Self;

    /// Returns the hyperbolic tangent.
    unsafe fn tanh(self) -> Self;

    /// Returns the inverse hyperbolic sine.
    unsafe fn asinh(self) -> Self;

    /// Returns the inverse hyperbolic cosine.
    unsafe fn acosh(self) -> Self;

    /// Returns the inverse hyperbolic tangent.
    unsafe fn atanh(self) -> Self;

    /// Returns positive infinity.
    unsafe fn infinity() -> Self;

    /// Returns negative infinity.
    unsafe fn neg_infinity() -> Self;
}

/// A trait for casting between numeric types.
pub trait CastFrom<T> {
    /// Cast from the source type.
    unsafe fn cast_from(value: T) -> Self;
}

/// A trait for casting to other numeric types.
pub trait CastTo<T> {
    /// Cast to the target type.
    unsafe fn cast_to(self) -> T;
}

// SIMD vector implementations for f32
#[cfg(target_arch = "x86_64")]
mod x86_64_simd {
    use super::*;
    use std::arch::x86_64::*;

    impl SimdElement for f32 {
        type SimdVector = F32x4;
    }

    #[derive(Clone, Copy)]
    pub struct F32x4(__m128);

    impl F32x4 {
        #[inline]
        pub unsafe fn new(a: f32, b: f32, c: f32, d: f32) -> Self {
            Self(_mm_set_ps(d, c, b, a))
        }
    }

    impl SimdVector for F32x4 {
        type Element = f32;
        const LANES: usize = 4;

        #[inline]
        unsafe fn splat(value: Self::Element) -> Self {
            Self(_mm_set1_ps(value))
        }

        #[inline]
        unsafe fn extract(self, index: usize) -> Self::Element {
            unsafe {
                let arr = std::mem::transmute::<__m128, [f32; 4]>(self.0);
                arr[index]
            }
        }

        #[inline]
        unsafe fn insert(self, index: usize, value: Self::Element) -> Self {
            let mut arr = std::mem::transmute::<__m128, [f32; 4]>(self.0);
            arr[index] = value;
            Self(std::mem::transmute::<[f32; 4], __m128>(arr))
        }

        #[inline]
        unsafe fn add(self, other: Self) -> Self {
            Self(_mm_add_ps(self.0, other.0))
        }

        #[inline]
        unsafe fn sub(self, other: Self) -> Self {
            Self(_mm_sub_ps(self.0, other.0))
        }

        #[inline]
        unsafe fn mul(self, other: Self) -> Self {
            Self(_mm_mul_ps(self.0, other.0))
        }

        #[inline]
        unsafe fn div(self, other: Self) -> Self {
            Self(_mm_div_ps(self.0, other.0))
        }

        #[inline]
        unsafe fn min(self, other: Self) -> Self {
            Self(_mm_min_ps(self.0, other.0))
        }

        #[inline]
        unsafe fn max(self, other: Self) -> Self {
            Self(_mm_max_ps(self.0, other.0))
        }

        #[inline]
        unsafe fn abs(self) -> Self {
            let mask = _mm_castsi128_ps(_mm_set1_epi32(0x7FFFFFFF));
            Self(_mm_and_ps(self.0, mask))
        }

        #[inline]
        unsafe fn sqrt(self) -> Self {
            Self(_mm_sqrt_ps(self.0))
        }

        #[inline]
        unsafe fn sum(self) -> Self::Element {
            let shuf = _mm_shuffle_ps(self.0, self.0, 0b10110001);
            let sums = _mm_add_ps(self.0, shuf);
            let shuf = _mm_shuffle_ps(sums, sums, 0b00011011);
            let sums = _mm_add_ps(sums, shuf);
            _mm_cvtss_f32(sums)
        }

        #[inline]
        unsafe fn load(slice: &[Self::Element]) -> Self {
            Self(_mm_loadu_ps(slice.as_ptr()))
        }

        #[inline]
        unsafe fn store(self, slice: &mut [Self::Element]) {
            _mm_storeu_ps(slice.as_mut_ptr(), self.0);
        }
    }
}

// Fallback implementations for non-x86_64 architectures
#[cfg(not(target_arch = "x86_64"))]
mod fallback_simd {
    use super::*;

    #[derive(Clone, Copy, Default)]
    pub struct F32x4([f32; 4]);

    impl F32x4 {
        pub unsafe fn new(a: f32, b: f32, c: f32, d: f32) -> Self {
            Self([a, b, c, d])
        }
    }

    impl SimdElement for f32 {
        type SimdVector = F32x4;
    }

    impl SimdVector for F32x4 {
        type Element = f32;
        const LANES: usize = 4;

        unsafe fn splat(value: Self::Element) -> Self {
            Self([value; 4])
        }

        unsafe fn extract(self, index: usize) -> Self::Element {
            self.0[index]
        }

        unsafe fn insert(mut self, index: usize, value: Self::Element) -> Self {
            self.0[index] = value;
            self
        }

        unsafe fn add(self, other: Self) -> Self {
            Self([
                self.0[0] + other.0[0],
                self.0[1] + other.0[1],
                self.0[2] + other.0[2],
                self.0[3] + other.0[3],
            ])
        }

        unsafe fn sub(self, other: Self) -> Self {
            Self([
                self.0[0] - other.0[0],
                self.0[1] - other.0[1],
                self.0[2] - other.0[2],
                self.0[3] - other.0[3],
            ])
        }

        unsafe fn mul(self, other: Self) -> Self {
            Self([
                self.0[0] * other.0[0],
                self.0[1] * other.0[1],
                self.0[2] * other.0[2],
                self.0[3] * other.0[3],
            ])
        }

        unsafe fn div(self, other: Self) -> Self {
            Self([
                self.0[0] / other.0[0],
                self.0[1] / other.0[1],
                self.0[2] / other.0[2],
                self.0[3] / other.0[3],
            ])
        }

        unsafe fn min(self, other: Self) -> Self {
            Self([
                self.0[0].min(other.0[0]),
                self.0[1].min(other.0[1]),
                self.0[2].min(other.0[2]),
                self.0[3].min(other.0[3]),
            ])
        }

        unsafe fn max(self, other: Self) -> Self {
            Self([
                self.0[0].max(other.0[0]),
                self.0[1].max(other.0[1]),
                self.0[2].max(other.0[2]),
                self.0[3].max(other.0[3]),
            ])
        }

        unsafe fn abs(self) -> Self {
            Self([
                self.0[0].abs(),
                self.0[1].abs(),
                self.0[2].abs(),
                self.0[3].abs(),
            ])
        }

        unsafe fn sqrt(self) -> Self {
            Self([
                self.0[0].sqrt(),
                self.0[1].sqrt(),
                self.0[2].sqrt(),
                self.0[3].sqrt(),
            ])
        }

        unsafe fn sum(self) -> Self::Element {
            self.0[0] + self.0[1] + self.0[2] + self.0[3]
        }

        unsafe fn load(slice: &[Self::Element]) -> Self {
            Self([slice[0], slice[1], slice[2], slice[3]])
        }

        unsafe fn store(self, slice: &mut [Self::Element]) {
            slice[0] = self.0[0];
            slice[1] = self.0[1];
            slice[2] = self.0[2];
            slice[3] = self.0[3];
        }
    }
}

// Re-export SIMD types
#[cfg(not(target_arch = "x86_64"))]
pub use fallback_simd::*;
#[cfg(target_arch = "x86_64")]
pub use x86_64_simd::*;

// Implement traits for primitive types

macro_rules! impl_num_signed {
    ($t:ty) => {
        impl Num for $t {
            unsafe fn zero() -> Self {
                0 as $t
            }
            unsafe fn one() -> Self {
                1 as $t
            }
            unsafe fn is_zero(&self) -> bool {
                *self == 0 as $t
            }
            unsafe fn abs(self) -> Self {
                self.abs()
            }
            unsafe fn signum(self) -> Self {
                self.signum()
            }
            unsafe fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            unsafe fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
        }
    };
}

macro_rules! impl_num_unsigned {
    ($t:ty) => {
        impl Num for $t {
            unsafe fn zero() -> Self {
                0 as $t
            }
            unsafe fn one() -> Self {
                1 as $t
            }
            unsafe fn is_zero(&self) -> bool {
                *self == 0 as $t
            }
            unsafe fn abs(self) -> Self {
                self
            } // identity for unsigned
            unsafe fn signum(self) -> Self {
                if self == 0 as $t { 0 as $t } else { 1 as $t }
            }
            unsafe fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            unsafe fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
        }
    };
}

macro_rules! impl_num_float {
    ($t:ty) => {
        impl Num for $t {
            unsafe fn zero() -> Self {
                0.0
            }
            unsafe fn one() -> Self {
                1.0
            }
            unsafe fn is_zero(&self) -> bool {
                *self == 0.0
            }
            unsafe fn abs(self) -> Self {
                self.abs()
            }
            unsafe fn signum(self) -> Self {
                self.signum()
            }
            unsafe fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            unsafe fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
        }
    };
}

macro_rules! impl_int {
    ($t:ty) => {
        impl Int for $t {
            unsafe fn leading_zeros(self) -> u32 {
                self.leading_zeros()
            }
            unsafe fn trailing_zeros(self) -> u32 {
                self.trailing_zeros()
            }
            unsafe fn count_ones(self) -> u32 {
                self.count_ones()
            }
            unsafe fn bits() -> u32 {
                std::mem::size_of::<$t>() as u32 * 8
            }
            unsafe fn rotate_left(self, n: u32) -> Self {
                self.rotate_left(n)
            }
            unsafe fn rotate_right(self, n: u32) -> Self {
                self.rotate_right(n)
            }
            unsafe fn reverse_bits(self) -> Self {
                self.reverse_bits()
            }
            unsafe fn swap_bytes(self) -> Self {
                self.swap_bytes()
            }
            unsafe fn to_be(self) -> Self {
                self.to_be()
            }
            unsafe fn to_le(self) -> Self {
                self.to_le()
            }
            unsafe fn from_be(x: Self) -> Self {
                <$t>::from_be(x)
            }
            unsafe fn from_le(x: Self) -> Self {
                <$t>::from_le(x)
            }
        }
    };
}

macro_rules! impl_signed_int {
    ($t:ty) => {
        impl SignedInt for $t {
            unsafe fn checked_add(self, rhs: Self) -> Option<Self> {
                self.checked_add(rhs)
            }
            unsafe fn checked_sub(self, rhs: Self) -> Option<Self> {
                self.checked_sub(rhs)
            }
            unsafe fn checked_mul(self, rhs: Self) -> Option<Self> {
                self.checked_mul(rhs)
            }
            unsafe fn checked_div(self, rhs: Self) -> Option<Self> {
                self.checked_div(rhs)
            }
            unsafe fn saturating_add(self, rhs: Self) -> Self {
                self.saturating_add(rhs)
            }
            unsafe fn saturating_sub(self, rhs: Self) -> Self {
                self.saturating_sub(rhs)
            }
            unsafe fn wrapping_add(self, rhs: Self) -> Self {
                self.wrapping_add(rhs)
            }
            unsafe fn wrapping_sub(self, rhs: Self) -> Self {
                self.wrapping_sub(rhs)
            }
            unsafe fn wrapping_mul(self, rhs: Self) -> Self {
                self.wrapping_mul(rhs)
            }
        }
    };
}

macro_rules! impl_real {
    ($t:ty) => {
        impl Real for $t {
            unsafe fn sqrt(self) -> Self {
                self.sqrt()
            }
            unsafe fn sin(self) -> Self {
                self.sin()
            }
            unsafe fn cos(self) -> Self {
                self.cos()
            }
            unsafe fn tan(self) -> Self {
                self.tan()
            }
            unsafe fn asin(self) -> Self {
                self.asin()
            }
            unsafe fn acos(self) -> Self {
                self.acos()
            }
            unsafe fn atan(self) -> Self {
                self.atan()
            }
            unsafe fn exp(self) -> Self {
                self.exp()
            }
            unsafe fn ln(self) -> Self {
                self.ln()
            }
            unsafe fn log10(self) -> Self {
                self.log10()
            }
            unsafe fn log2(self) -> Self {
                self.log2()
            }
            unsafe fn powf(self, exp: Self) -> Self {
                self.powf(exp)
            }
            unsafe fn rem_euclid(self, rhs: Self) -> Self {
                self.rem_euclid(rhs)
            }
            unsafe fn is_nan(&self) -> bool {
                <$t>::is_nan(*self)
            }
            unsafe fn is_infinite(&self) -> bool {
                <$t>::is_infinite(*self)
            }
            unsafe fn is_finite(&self) -> bool {
                <$t>::is_finite(*self)
            }
        }
    };
}

macro_rules! impl_float {
    ($t:ty) => {
        impl Float for $t {
            unsafe fn floor(self) -> Self {
                self.floor()
            }
            unsafe fn ceil(self) -> Self {
                self.ceil()
            }
            unsafe fn round(self) -> Self {
                self.round()
            }
            unsafe fn trunc(self) -> Self {
                self.trunc()
            }
            unsafe fn fract(self) -> Self {
                self.fract()
            }
            unsafe fn modf(self) -> (Self, Self) {
                (self.trunc(), self.fract())
            }
            unsafe fn recip(self) -> Self {
                1.0 / self
            }
            unsafe fn ilog2(self) -> i32 {
                self.log2() as i32
            }
            unsafe fn exp2(self) -> Self {
                self.exp2()
            }
            unsafe fn log(self, base: Self) -> Self {
                self.log(base)
            }
            unsafe fn cbrt(self) -> Self {
                self.cbrt()
            }
            unsafe fn sinh(self) -> Self {
                self.sinh()
            }
            unsafe fn cosh(self) -> Self {
                self.cosh()
            }
            unsafe fn tanh(self) -> Self {
                self.tanh()
            }
            unsafe fn asinh(self) -> Self {
                self.asinh()
            }
            unsafe fn acosh(self) -> Self {
                self.acosh()
            }
            unsafe fn atanh(self) -> Self {
                self.atanh()
            }
            unsafe fn infinity() -> Self {
                <$t>::INFINITY
            }
            unsafe fn neg_infinity() -> Self {
                <$t>::NEG_INFINITY
            }
        }
    };
}

impl_num_signed!(i8);
impl_num_signed!(i16);
impl_num_signed!(i32);
impl_num_signed!(i64);
impl_num_unsigned!(u8);
impl_num_unsigned!(u16);
impl_num_unsigned!(u32);
impl_num_unsigned!(u64);
impl_num_float!(f32);
impl_num_float!(f64);

impl_int!(i8);
impl_int!(i16);
impl_int!(i32);
impl_int!(i64);
impl_int!(u8);
impl_int!(u16);
impl_int!(u32);
impl_int!(u64);

impl_signed_int!(i8);
impl_signed_int!(i16);
impl_signed_int!(i32);
impl_signed_int!(i64);

impl_real!(f32);
impl_real!(f64);

// Implement Signed for signed types
impl Signed for i8 {}
impl Signed for i16 {}
impl Signed for i32 {}
impl Signed for i64 {}
impl Signed for f32 {}
impl Signed for f64 {}

impl_float!(f32);
impl_float!(f64);

// Implement ToPrimitive and FromPrimitive for primitive types
macro_rules! impl_primitive_conversions {
    ($t:ty) => {
        impl ToPrimitive for $t {
            unsafe fn to_f64(&self) -> Option<f64> {
                Some(*self as f64)
            }
        }

        impl FromPrimitive for $t {
            unsafe fn from_f64(value: f64) -> Option<Self> {
                Some(value as $t)
            }
        }

        impl Zero for $t {
            unsafe fn zero() -> Self {
                0 as $t
            }

            unsafe fn is_zero(&self) -> bool {
                *self == 0 as $t
            }
        }

        impl One for $t {
            unsafe fn one() -> Self {
                1 as $t
            }
        }
    };
}

impl_primitive_conversions!(i8);
impl_primitive_conversions!(i16);
impl_primitive_conversions!(i32);
impl_primitive_conversions!(i64);
impl_primitive_conversions!(u8);
impl_primitive_conversions!(u16);
impl_primitive_conversions!(u32);
impl_primitive_conversions!(u64);
impl_primitive_conversions!(f32);
impl_primitive_conversions!(f64);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_f32x4() {
        let a = unsafe { F32x4::splat(1.0) };
        let b = unsafe { F32x4::splat(2.0) };

        let sum = unsafe { a.add(b) };
        assert_eq!(unsafe { sum.extract(0) }, 3.0);
        assert_eq!(unsafe { sum.extract(1) }, 3.0);
        assert_eq!(unsafe { sum.extract(2) }, 3.0);
        assert_eq!(unsafe { sum.extract(3) }, 3.0);

        let prod = unsafe { a.mul(b) };
        assert_eq!(unsafe { prod.extract(0) }, 2.0);

        let abs_val = unsafe { F32x4::splat(-1.0).abs() };
        assert_eq!(unsafe { abs_val.extract(0) }, 1.0);
    }

    #[test]
    fn test_num_traits() {
        unsafe {
            assert_eq!(<i32 as Num>::zero(), 0);
            assert_eq!(<i32 as Num>::one(), 1);
            assert_eq!(5i32.abs(), 5);
            assert_eq!((-5i32).abs(), 5);
            assert_eq!(5i32.signum(), 1);
            assert_eq!((-5i32).signum(), -1);
        }
    }

    #[test]
    fn test_real_traits() {
        let x = 4.0f32;
        assert_eq!(x.sqrt(), 2.0);
        assert!(x.sin().is_finite());
        assert!(x.is_finite());
        assert!(!x.is_nan());
    }

    #[test]
    fn test_float_traits() {
        let x = 3.7f32;
        assert_eq!(x.floor(), 3.0);
        assert_eq!(x.ceil(), 4.0);
        assert_eq!(x.round(), 4.0);
    }
}
