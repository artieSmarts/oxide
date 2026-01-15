//! Safe casting utilities to replace bytemuck functionality
//! Provides safe casting for GPU buffer operations with proper size and alignment checks

use std::mem;

/// Trait for Plain Old Data types that can be safely cast to bytes
pub unsafe trait Pod: Copy + 'static {}

/// Trait for types that can be zeroed
pub unsafe trait Zeroable: Pod {}
/// Trait for types that don't have uninitialized values
pub unsafe trait NoUninit: Pod {}

/// Marker trait for types that are POD (Plain Old Data)
pub trait IsPod {}

/// Marker trait for types that are zeroable
pub trait IsZeroable {}

/// Cast a slice of T to a slice of bytes
/// This is safe because T implements Pod
pub fn cast_slice<T: Pod>(slice: &[T]) -> &[u8] {
    let len = slice.len() * std::mem::size_of::<T>();
    unsafe { std::slice::from_raw_parts(slice.as_ptr() as *const u8, len) }
}

/// Cast a mutable slice of T to a mutable slice of bytes
/// This is safe because T implements Pod
pub fn cast_slice_mut<T: Pod>(slice: &mut [T]) -> &mut [u8] {
    let len = slice.len() * std::mem::size_of::<T>();
    unsafe { std::slice::from_raw_parts_mut(slice.as_mut_ptr() as *mut u8, len) }
}

/// Cast a reference to T to a reference to U
/// This is safe if T and U have the same size and alignment
pub fn cast_as<T: Pod, U: Pod>(value: &T) -> &U {
    assert_eq!(std::mem::size_of::<T>(), std::mem::size_of::<U>());
    assert_eq!(std::mem::align_of::<T>(), std::mem::align_of::<U>());
    unsafe { &*(value as *const T as *const U) }
}

/// Cast a mutable reference to T to a mutable reference to U
/// This is safe if T and U have the same size and alignment
pub fn cast_as_mut<T: Pod, U: Pod>(value: &mut T) -> &mut U {
    assert_eq!(std::mem::size_of::<T>(), std::mem::size_of::<U>());
    assert_eq!(std::mem::align_of::<T>(), std::mem::align_of::<U>());
    unsafe { &mut *(value as *mut T as *mut U) }
}

/// Convert a slice of bytes to a slice of T
/// This requires the byte slice to be properly aligned and sized
pub fn from_bytes<T: Pod>(bytes: &[u8]) -> &[T] {
    assert_eq!(bytes.len() % std::mem::size_of::<T>(), 0);
    assert_eq!(bytes.as_ptr().align_offset(std::mem::align_of::<T>()), 0);
    let len = bytes.len() / std::mem::size_of::<T>();
    unsafe { std::slice::from_raw_parts(bytes.as_ptr() as *const T, len) }
}

/// Convert a mutable slice of bytes to a mutable slice of T
/// This requires the byte slice to be properly aligned and sized
pub fn from_bytes_mut<T: Pod>(bytes: &mut [u8]) -> &mut [T] {
    assert_eq!(bytes.len() % std::mem::size_of::<T>(), 0);
    assert_eq!(bytes.as_ptr().align_offset(std::mem::align_of::<T>()), 0);
    let len = bytes.len() / std::mem::size_of::<T>();
    unsafe { std::slice::from_raw_parts_mut(bytes.as_mut_ptr() as *mut T, len) }
}

// Implement Pod and Zeroable for basic types
unsafe impl Pod for u8 {}
unsafe impl Pod for u16 {}
unsafe impl Pod for u32 {}
unsafe impl Pod for u64 {}
unsafe impl Pod for i8 {}
unsafe impl Pod for i16 {}
unsafe impl Pod for i32 {}
unsafe impl Pod for i64 {}
unsafe impl Pod for f32 {}
unsafe impl Pod for f64 {}
unsafe impl Pod for bool {}

// Arrays of POD types are POD
unsafe impl<T: Pod, const N: usize> Pod for [T; N] {}

// Zeroable implementations
unsafe impl Zeroable for u8 {}
unsafe impl Zeroable for u16 {}
unsafe impl Zeroable for u32 {}
unsafe impl Zeroable for u64 {}
unsafe impl Zeroable for i8 {}
unsafe impl Zeroable for i16 {}
unsafe impl Zeroable for i32 {}
unsafe impl Zeroable for i64 {}
unsafe impl Zeroable for f32 {}
unsafe impl Zeroable for f64 {}
unsafe impl Zeroable for bool {}

// Arrays of Zeroable types are Zeroable
unsafe impl<T: Zeroable, const N: usize> Zeroable for [T; N] {}
// NoUninit implementations
unsafe impl NoUninit for u8 {}
unsafe impl NoUninit for u16 {}
unsafe impl NoUninit for u32 {}
unsafe impl NoUninit for u64 {}
unsafe impl NoUninit for i8 {}
unsafe impl NoUninit for i16 {}
unsafe impl NoUninit for i32 {}
unsafe impl NoUninit for i64 {}
// Implement for specific structs
use crate::rendering::additional_types::{
    EffectParams, GlobalUniforms, GlyphInstance, RectInstance,
};
unsafe impl Pod for RectInstance {}
unsafe impl Zeroable for RectInstance {}
unsafe impl NoUninit for RectInstance {}

unsafe impl Pod for GlyphInstance {}
unsafe impl Zeroable for GlyphInstance {}
unsafe impl NoUninit for GlyphInstance {}

unsafe impl Pod for GlobalUniforms {}
unsafe impl Zeroable for GlobalUniforms {}
unsafe impl NoUninit for GlobalUniforms {}

unsafe impl Pod for EffectParams {}
unsafe impl Zeroable for EffectParams {}
unsafe impl NoUninit for EffectParams {}
unsafe impl NoUninit for f32 {}
unsafe impl NoUninit for f64 {}
unsafe impl NoUninit for bool {}

// Arrays of NoUninit types are NoUninit
// Pixel format for RGBA data
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelRGBA {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

unsafe impl Pod for PixelRGBA {}
unsafe impl Zeroable for PixelRGBA {}
unsafe impl NoUninit for PixelRGBA {}
unsafe impl<T: NoUninit, const N: usize> NoUninit for [T; N] {}
