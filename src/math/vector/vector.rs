//! Generic vector implementation

use crate::custom_num_traits::Float;

/// Generic vector with N components of type T
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector<T, const N: usize>
where
    T: Float,
{
    pub data: [T; N],
}

impl<T, const N: usize> Vector<T, N>
where
    T: Float,
{
    /// Create a new vector with given components
    pub fn from_array(data: [T; N]) -> Self {
        Self { data }
    }

    /// Create a new vector from array (alias for from_array for backwards compatibility)
    pub fn new(data: [T; N]) -> Self {
        Self::from_array(data)
    }

    /// Create a zero vector
    pub fn zero() -> Self {
        Self::new([unsafe { T::zero() }; N])
    }

    /// Get the components as a slice
    pub fn as_slice(&self) -> &[T; N] {
        &self.data
    }

    /// Get mutable access to components
    pub fn as_mut_slice(&mut self) -> &mut [T; N] {
        &mut self.data
    }
}

impl<T, const N: usize> std::ops::Add for Vector<T, N>
where
    T: Float,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let mut result = [unsafe { T::zero() }; N];
        for i in 0..N {
            result[i] = self.data[i] + rhs.data[i];
        }
        Self::new(result)
    }
}

impl<T, const N: usize> std::ops::Sub for Vector<T, N>
where
    T: Float,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut result = [unsafe { T::zero() }; N];
        for i in 0..N {
            result[i] = self.data[i] - rhs.data[i];
        }
        Self::new(result)
    }
}

impl<T, const N: usize> std::ops::Mul<T> for Vector<T, N>
where
    T: Float,
{
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        let mut result = [unsafe { T::zero() }; N];
        for i in 0..N {
            result[i] = self.data[i] * rhs;
        }
        Self::new(result)
    }
}

/// Vector metadata for type information
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VectorMetadata {
    pub dimension: usize,
    pub component_type: &'static str,
}

impl VectorMetadata {
    pub fn new(dimension: usize, component_type: &'static str) -> Self {
        Self {
            dimension,
            component_type,
        }
    }
}

// Implement VectorOps for Vector
use super::traits::VectorOps;

impl<T, const N: usize> VectorOps<T, N> for Vector<T, N>
where
    T: Float,
{
    fn zero() -> Self {
        Vector::<T, N>::zero()
    }

    fn length(&self) -> T {
        let mut sum = unsafe { T::zero() };
        for &component in &self.data {
            sum = sum + component * component;
        }
        unsafe { sum.sqrt() }
    }

    fn length_squared(&self) -> T {
        let mut sum = unsafe { T::zero() };
        for &component in &self.data {
            sum = sum + component * component;
        }
        sum
    }

    fn normalize(&self) -> Self {
        let len = self.length();
        if len > unsafe { T::zero() } {
            let mut result = [unsafe { T::zero() }; N];
            for i in 0..N {
                result[i] = self.data[i] / len;
            }
            Self::new(result)
        } else {
            Self::zero()
        }
    }

    fn distance(&self, other: &Self) -> T {
        let diff = *self - *other;
        diff.length()
    }

    fn dot(&self, other: &Self) -> T {
        let mut sum = unsafe { T::zero() };
        for i in 0..N {
            sum = sum + self.data[i] * other.data[i];
        }
        sum
    }

    fn lerp(&self, other: &Self, t: T) -> Self {
        let mut result = [unsafe { T::zero() }; N];
        for i in 0..N {
            result[i] = self.data[i] + (other.data[i] - self.data[i]) * t;
        }
        Self::new(result)
    }
}

impl std::ops::Index<usize> for Vector<f32, 2> {
    type Output = f32;
    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

impl std::ops::IndexMut<usize> for Vector<f32, 2> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.data[index]
    }
}

impl std::ops::Index<usize> for Vector<f32, 3> {
    type Output = f32;
    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

impl std::ops::IndexMut<usize> for Vector<f32, 3> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.data[index]
    }
}
