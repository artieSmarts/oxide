//! Minimal num-integer subset implementation.
//! Provides basic integer-related traits.

/// Trait for integer types
pub trait Integer: Copy + Clone + PartialEq + Eq + PartialOrd + Ord {}

/// Trait for integers that can be divided
pub trait Euclidean: Integer {
    fn div_euclid(&self, rhs: &Self) -> Self;
    fn rem_euclid(&self, rhs: &Self) -> Self;
}

// Implement for common types
impl Integer for i8 {}
impl Integer for i16 {}
impl Integer for i32 {}
impl Integer for i64 {}
impl Integer for isize {}
impl Integer for u8 {}
impl Integer for u16 {}
impl Integer for u32 {}
impl Integer for u64 {}
impl Integer for usize {}

impl Euclidean for i8 {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}

impl Euclidean for i16 {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}

impl Euclidean for i32 {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}

impl Euclidean for i64 {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}

impl Euclidean for isize {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}

impl Euclidean for u8 {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}

impl Euclidean for u16 {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}

impl Euclidean for u32 {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}

impl Euclidean for u64 {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}

impl Euclidean for usize {
    fn div_euclid(&self, rhs: &Self) -> Self {
        self / *rhs
    }
    fn rem_euclid(&self, rhs: &Self) -> Self {
        self % *rhs
    }
}
