//! Minimal bytemuck subset implementation.
//! Provides basic Pod and Zeroable traits for memory casting.

/// Types that can be safely cast to and from byte arrays
pub unsafe trait Pod: Copy + 'static {}

/// Types that can be zero-initialized
pub unsafe trait Zeroable: Pod {}

/// Cast a slice to bytes
pub fn cast_slice<T: Pod>(slice: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            slice.as_ptr() as *const u8,
            slice.len() * std::mem::size_of::<T>(),
        )
    }
}

/// Cast bytes to slice
pub fn cast_slice_mut<T: Pod>(slice: &mut [u8]) -> &mut [T] {
    let size = std::mem::size_of::<T>();
    assert_eq!(
        slice.len() % size,
        0,
        "Slice length must be divisible by element size"
    );
    unsafe { std::slice::from_raw_parts_mut(slice.as_mut_ptr() as *mut T, slice.len() / size) }
}

/// Get bytes from a value
pub fn bytes_of<T: Pod>(value: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts(value as *const T as *const u8, std::mem::size_of::<T>()) }
}

/// Cast from bytes to value
pub fn from_bytes<T: Pod>(bytes: &[u8]) -> &T {
    assert_eq!(bytes.len(), std::mem::size_of::<T>());

    unsafe { &*(bytes.as_ptr() as *const T) }
}

// Implement for common types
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
unsafe impl Pod for usize {}
unsafe impl Pod for isize {}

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
unsafe impl Zeroable for usize {}
unsafe impl Zeroable for isize {}

// Derive macros for Pod and Zeroable traits

#[macro_export]
macro_rules! Pod {
    ($(#[$attr:meta])* $vis:vis struct $name:ident { $($field_vis:vis $field_name:ident: $field_type:ty),* $(,)? }) => {
        $(#[$attr])* $vis struct $name { $($field_vis $field_name: $field_type),* }

        unsafe impl Pod for $name {}
    };
    ($(#[$attr:meta])* $vis:vis struct $name:ident($field_type:ty);) => {
        $(#[$attr])* $vis struct $name($field_type);

        unsafe impl Pod for $name {}
    };
}

#[macro_export]
macro_rules! Zeroable {
    ($(#[$attr:meta])* $vis:vis struct $name:ident { $($field_vis:vis $field_name:ident: $field_type:ty),* $(,)? }) => {
        $(#[$attr])* $vis struct $name { $($field_vis $field_name: $field_type),* }

        unsafe impl Pod for $name {}
        unsafe impl Zeroable for $name {}
    };
    ($(#[$attr:meta])* $vis:vis struct $name:ident($field_type:ty);) => {
        $(#[$attr])* $vis struct $name($field_type);

        unsafe impl Pod for $name {}
        unsafe impl Zeroable for $name {}
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cast_slice() {
        let data = [1u32, 2, 3];
        let bytes = cast_slice(&data);
        assert_eq!(bytes.len(), 12);
        assert_eq!(bytes, &[1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0]);
    }

    #[test]
    fn test_bytes_of() {
        let value = 0x12345678u32;
        let bytes = bytes_of(&value);
        assert_eq!(bytes.len(), 4);
        // Depending on endianness, but for testing basic functionality
    }
}
