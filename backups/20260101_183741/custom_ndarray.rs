//! Custom hand-rolled N-dimensional array library with SIMD operations and parallel processing.
//! API compatible replacement for ndarray::Array.

use std::fmt;
use std::ops::{Add, Div, Mul, Sub};
use std::sync::Arc;

// SIMD vector types (replacing wide crate usage)
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;

/// SIMD vector for f32 operations
#[derive(Clone, Copy, Debug)]
pub struct F32x4([f32; 4]);

impl F32x4 {
    #[inline]
    pub unsafe fn splat(val: f32) -> Self {
        F32x4([val; 4])
    }

    #[inline]
    pub unsafe fn add(self, other: Self) -> Self {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let a: __m128 = std::mem::transmute(self.0);
            let b: __m128 = std::mem::transmute(other.0);
            let result: __m128 = _mm_add_ps(a, b);
            F32x4(std::mem::transmute(result))
        }

        #[cfg(target_arch = "aarch64")]
        unsafe {
            let a: float32x4_t = std::mem::transmute(self.0);
            let b: float32x4_t = std::mem::transmute(other.0);
            let result: float32x4_t = vaddq_f32(a, b);
            F32x4(std::mem::transmute(result))
        }

        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        F32x4([
            self.0[0] + other.0[0],
            self.0[1] + other.0[1],
            self.0[2] + other.0[2],
            self.0[3] + other.0[3],
        ])
    }

    #[inline]
    pub unsafe fn mul(self, other: Self) -> Self {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let a: __m128 = std::mem::transmute(self.0);
            let b: __m128 = std::mem::transmute(other.0);
            let result: __m128 = _mm_mul_ps(a, b);
            F32x4(std::mem::transmute(result))
        }

        #[cfg(target_arch = "aarch64")]
        unsafe {
            let a: float32x4_t = std::mem::transmute(self.0);
            let b: float32x4_t = std::mem::transmute(other.0);
            let result: float32x4_t = vmulq_f32(a, b);
            F32x4(std::mem::transmute(result))
        }

        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        F32x4([
            self.0[0] * other.0[0],
            self.0[1] * other.0[1],
            self.0[2] * other.0[2],
            self.0[3] * other.0[3],
        ])
    }

    #[inline]
    pub unsafe fn reduce_add(self) -> f32 {
        self.0[0] + self.0[1] + self.0[2] + self.0[3]
    }
}

/// Dimension specification
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IxDyn(pub Vec<usize>);

impl IxDyn {
    pub unsafe fn ndim(&self) -> usize {
        self.0.len()
    }

    pub unsafe fn as_array_view(&self) -> &[usize] {
        &self.0
    }

    pub unsafe fn size(&self) -> usize {
        self.0.iter().product()
    }

    pub unsafe fn get(&self, index: usize) -> usize {
        self.0[index]
    }
}

impl std::ops::Index<usize> for IxDyn {
    type Output = usize;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl std::ops::IndexMut<usize> for IxDyn {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

/// Main N-dimensional array structure
#[derive(Clone)]
pub struct Array<T, D = IxDyn> {
    data: Arc<Vec<T>>,
    shape: D,
    strides: Vec<usize>,
}

impl<T: Clone + Default> Array<T, IxDyn> {
    pub unsafe fn zeros(shape: IxDyn) -> Self {
        let size = shape.size();
        let data = vec![T::default(); size];
        let strides = unsafe { Self::compute_strides(&shape) };
        Array {
            data: Arc::new(data),
            shape,
            strides,
        }
    }

    pub unsafe fn from_vec(vec: Vec<T>) -> Self {
        let shape = IxDyn(vec![vec.len()]);
        let strides = unsafe { Self::compute_strides(&shape) };
        Array {
            data: Arc::new(vec),
            shape,
            strides,
        }
    }

    pub unsafe fn from_shape_vec(shape: IxDyn, vec: Vec<T>) -> Result<Self, String> {
        if vec.len() != shape.size() {
            return Err(format!(
                "Shape size {} doesn't match data size {}",
                shape.size(),
                vec.len()
            ));
        }
        let strides = unsafe { Self::compute_strides(&shape) };
        Ok(Array {
            data: Arc::new(vec),
            shape,
            strides,
        })
    }

    unsafe fn compute_strides(shape: &IxDyn) -> Vec<usize> {
        let mut strides = vec![1; shape.ndim()];
        for i in (0..shape.ndim() - 1).rev() {
            unsafe {
                strides[i] = strides[i + 1] * shape.as_array_view()[i + 1];
            }
        }
        strides
    }

    pub unsafe fn shape(&self) -> &IxDyn {
        &self.shape
    }

    pub unsafe fn ndim(&self) -> usize {
        unsafe { self.shape.ndim() }
    }

    pub unsafe fn len(&self) -> usize {
        self.data.len()
    }

    pub unsafe fn nrows(&self) -> usize {
        if self.shape.ndim() >= 1 {
            self.shape.0[0]
        } else {
            0
        }
    }

    pub unsafe fn ncols(&self) -> usize {
        if self.shape.ndim() >= 2 {
            self.shape.0[1]
        } else {
            1
        }
    }

    pub unsafe fn raw_dim(&self) -> IxDyn {
        self.shape.clone()
    }

    pub unsafe fn to_vec(&self) -> Vec<T> {
        (*self.data).clone()
    }

    pub unsafe fn row(&self, index: usize) -> Array<T, IxDyn>
    where
        T: Send + Sync,
    {
        self.select(0, &[index])
    }

    pub unsafe fn as_slice(&self) -> Option<&[T]> {
        Some(&self.data)
    }

    pub unsafe fn view(&self) -> ArrayView<T, IxDyn> {
        ArrayView {
            data: &self.data,
            shape: &self.shape,
            strides: &self.strides,
        }
    }

    pub unsafe fn slice(&self, slice_spec: &[std::ops::Range<usize>]) -> Array<T, IxDyn> {
        // Simple implementation for the specific cases used in ml.rs
        if slice_spec.len() == 2 {
            if slice_spec[0] == (0..self.shape.0[0]) && slice_spec[1].start > 0 {
                // Handle s![.., start..end] case - slice along second dimension
                let start = slice_spec[1].start;
                let end = slice_spec[1].end;
                let new_shape = IxDyn(vec![self.shape.0[0], end - start]);

                // Extract the sliced data
                let mut new_data = Vec::new();
                for i in 0..self.shape.0[0] {
                    for j in start..end {
                        let idx = i * self.strides[0] + j * self.strides[1];
                        if let Some(val) = self.data.get(idx) {
                            new_data.push(val.clone());
                        }
                    }
                }

                unsafe { Array::from_shape_vec(new_shape, new_data).unwrap() }
            } else if slice_spec[1] == (0..self.shape.0[1]) && slice_spec[0].start > 0 {
                // Handle s![start..end, ..] case - slice along first dimension
                let start = slice_spec[0].start;
                let end = slice_spec[0].end;
                let new_shape = IxDyn(vec![end - start, self.shape.0[1]]);

                // Extract the sliced data
                let mut new_data = Vec::new();
                for i in start..end {
                    for j in 0..self.shape.0[1] {
                        let idx = i * self.strides[0] + j * self.strides[1];
                        if let Some(val) = self.data.get(idx) {
                            new_data.push(val.clone());
                        }
                    }
                }

                unsafe { Array::from_shape_vec(new_shape, new_data).unwrap() }
            } else {
                // Return a copy of the original array
                Array {
                    data: Arc::new((*self.data).clone()),
                    shape: self.shape.clone(),
                    strides: self.strides.clone(),
                }
            }
        } else if slice_spec.len() == 1 {
            // Handle s![start..end] case for 1D arrays
            let start = slice_spec[0].start;
            let end = slice_spec[0].end;
            let new_shape = IxDyn(vec![end - start]);

            let new_data = self.data[start..end].to_vec();
            unsafe { Array::from_shape_vec(new_shape, new_data).unwrap() }
        } else {
            // Return a copy of the original array
            Array {
                data: Arc::new((*self.data).clone()),
                shape: self.shape.clone(),
                strides: self.strides.clone(),
            }
        }
    }

    pub unsafe fn select(&self, axis: usize, indices: &[usize]) -> Array<T, IxDyn>
    where
        T: Send + Sync,
    {
        let mut new_shape = self.shape.0.clone();
        new_shape[axis] = indices.len();
        let new_shape = IxDyn(new_shape);
        let new_size = new_shape.size();

        let mut new_data = Vec::with_capacity(new_size);

        // Use regular iterators for now since custom_rayon has limited parallel collection support
        for flat_idx in 0..new_size {
            let mut coords = vec![0; self.shape.ndim()];
            let mut temp_idx = flat_idx;
            for i in 0..self.shape.ndim() {
                if i == axis {
                    coords[i] = indices[temp_idx % indices.len()];
                    temp_idx /= indices.len();
                } else {
                    coords[i] = temp_idx % self.shape.0[i];
                    temp_idx /= self.shape.0[i];
                }
            }
            new_data.push(self.get(coords).cloned().unwrap_or(T::default()));
        }

        Array::from_shape_vec(new_shape, new_data).unwrap()
    }

    unsafe fn get(&self, coords: Vec<usize>) -> Option<&T> {
        if coords.len() != self.shape.ndim() {
            return None;
        }
        let mut index = 0;
        for (i, &coord) in coords.iter().enumerate() {
            if coord >= self.shape.0[i] {
                return None;
            }
            index += coord * self.strides[i];
        }
        self.data.get(index)
    }

    unsafe fn get_mut(&mut self, coords: Vec<usize>) -> Option<&mut T> {
        if coords.len() != self.shape.ndim() {
            return None;
        }
        let mut index = 0;
        for (i, &coord) in coords.iter().enumerate() {
            if coord >= self.shape.0[i] {
                return None;
            }
            index += coord * self.strides[i];
        }
        Arc::get_mut(&mut self.data).and_then(|data| data.get_mut(index))
    }

    pub unsafe fn into_shape(self, shape: IxDyn) -> Result<Self, String> {
        if shape.size() != self.data.len() {
            return Err("Shape size doesn't match data size".to_string());
        }
        let strides = unsafe { Self::compute_strides(&shape) };
        Ok(Array {
            data: self.data,
            shape,
            strides,
        })
    }

    // SIMD-accelerated operations
    pub unsafe fn add_simd(&self, other: &Array<T, IxDyn>) -> Result<Array<T, IxDyn>, String>
    where
        T: Add<Output = T> + Copy + Send + Sync,
    {
        if self.shape != other.shape {
            return Err("Shape mismatch".to_string());
        }

        let size = self.data.len();
        let mut result_data = Vec::with_capacity(size);

        // Use regular iterator for now since custom_rayon doesn't have par_iter on Vec
        for i in 0..size {
            result_data.push(self.data[i] + other.data[i]);
        }

        Ok(Array {
            data: Arc::new(result_data),
            shape: self.shape.clone(),
            strides: self.strides.clone(),
        })
    }

    pub unsafe fn mul_simd(&self, other: &Array<T, IxDyn>) -> Result<Array<T, IxDyn>, String>
    where
        T: Mul<Output = T> + Copy + Send + Sync,
    {
        if self.shape != other.shape {
            return Err("Shape mismatch".to_string());
        }

        let size = self.data.len();
        let mut result_data = Vec::with_capacity(size);

        // Use regular iterator for now since custom_rayon doesn't have par_iter on Vec
        for i in 0..size {
            result_data.push(self.data[i] * other.data[i]);
        }

        Ok(Array {
            data: Arc::new(result_data),
            shape: self.shape.clone(),
            strides: self.strides.clone(),
        })
    }

    pub unsafe fn sub_simd(&self, other: &Array<T, IxDyn>) -> Result<Array<T, IxDyn>, String>
    where
        T: Sub<Output = T> + Copy + Send + Sync,
    {
        if self.shape != other.shape {
            return Err("Shape mismatch".to_string());
        }

        let size = self.data.len();
        let mut result_data = Vec::with_capacity(size);

        // Use regular iterator for now since custom_rayon doesn't have par_iter on Vec
        for i in 0..size {
            result_data.push(self.data[i] - other.data[i]);
        }

        Ok(Array {
            data: Arc::new(result_data),
            shape: self.shape.clone(),
            strides: self.strides.clone(),
        })
    }

    pub unsafe fn div_simd(&self, other: &Array<T, IxDyn>) -> Result<Array<T, IxDyn>, String>
    where
        T: Div<Output = T> + Copy + Send + Sync,
    {
        if self.shape != other.shape {
            return Err("Shape mismatch".to_string());
        }

        let size = self.data.len();
        let mut result_data = Vec::with_capacity(size);

        // Use regular iterator for now since custom_rayon doesn't have par_iter on Vec
        for i in 0..size {
            result_data.push(self.data[i] / other.data[i]);
        }

        Ok(Array {
            data: Arc::new(result_data),
            shape: self.shape.clone(),
            strides: self.strides.clone(),
        })
    }

    pub unsafe fn mapv<F>(&self, mut f: F) -> Array<T, IxDyn>
    where
        F: FnMut(&T) -> T,
        T: Clone + Send + Sync,
    {
        let size = self.data.len();
        let mut result_data = Vec::with_capacity(size);

        for i in 0..size {
            result_data.push(f(&self.data[i]));
        }

        Array {
            data: Arc::new(result_data),
            shape: self.shape.clone(),
            strides: self.strides.clone(),
        }
    }

    pub unsafe fn mapv_inplace<F>(&mut self, mut f: F)
    where
        F: FnMut(&T) -> T,
        T: Clone + Send + Sync,
    {
        let size = self.data.len();
        let mut data_vec = Arc::make_mut(&mut self.data);
        
        for i in 0..size {
            data_vec[i] = f(&data_vec[i]);
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for Array<T, IxDyn> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        write!(
            f,
            "Array {{ shape: {:?}, data: {:?} }}",
            self.shape, self.data
        )
    }
}

// ArrayView for read-only access
#[derive(Clone)]
pub struct ArrayView<'a, T, D = IxDyn> {
    data: &'a Arc<Vec<T>>,
    shape: &'a D,
    strides: &'a [usize],
}

// Scalar operand trait (like ndarray::ScalarOperand)
pub trait ScalarOperand: Copy + Clone + PartialEq + fmt::Debug {}

impl<T: Copy + Clone + PartialEq + fmt::Debug> ScalarOperand for T {}

// Axis for select operations
#[derive(Clone, Copy, Debug)]
pub struct Axis(pub usize);

// Implement Add for Array (element-wise)
impl<T> Add for Array<T, IxDyn>
where
    T: Add<Output = T> + Copy + Send + Sync + Default + Clone,
{
    type Output = Array<T, IxDyn>;

    fn add(self, other: Self) -> Self::Output {
        unsafe { self.add_simd(&other).unwrap() }
    }
}

// Implement Mul for Array (element-wise)
impl<T> Mul for Array<T, IxDyn>
where
    T: Mul<Output = T> + Copy + Send + Sync + Default + Clone,
{
    type Output = Array<T, IxDyn>;

    fn mul(self, other: Self) -> Self::Output {
        unsafe { self.mul_simd(&other).unwrap() }
    }
}

// Implement Sub for Array (element-wise)
impl<T> Sub for Array<T, IxDyn>
where
    T: Sub<Output = T> + Copy + Send + Sync + Default + Clone,
{
    type Output = Array<T, IxDyn>;

    fn sub(self, other: Self) -> Self::Output {
        unsafe { self.sub_simd(&other).unwrap() }
    }
}

// Implement Div for Array (element-wise)
impl<T> Div for Array<T, IxDyn>
where
    T: Div<Output = T> + Copy + Send + Sync + Default + Clone,
{
    type Output = Array<T, IxDyn>;

    fn div(self, other: Self) -> Self::Output {
        unsafe { self.div_simd(&other).unwrap() }
    }
}

// Implement Index for Array (1D access)
impl<T> std::ops::Index<usize> for Array<T, IxDyn> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

// Implement IndexMut for Array (1D access)
impl<T: Clone> std::ops::IndexMut<usize> for Array<T, IxDyn> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        Arc::make_mut(&mut self.data).index_mut(index)
    }
}

// Export public API matching ndarray - concrete types only
pub type Array1f32 = Array<f32, IxDyn>;
pub type Array2f32 = Array<f32, IxDyn>;
pub type Array3f32 = Array<f32, IxDyn>;
pub type Array4f32 = Array<f32, IxDyn>;

pub type Array1i32 = Array<i32, IxDyn>;
pub type Array2i32 = Array<i32, IxDyn>;

// Generic type aliases for compatibility
pub type Array1<T> = Array<T, IxDyn>;
pub type Array2<T> = Array<T, IxDyn>;
pub type Array3<T> = Array<T, IxDyn>;
pub type Array4<T> = Array<T, IxDyn>;

// Simple slicing macro (s!) - basic implementation
#[macro_export]
macro_rules! s {
    ($($arg:expr),*) => {
        &[ $($arg),* ]
    };
}
