//! Shared utilities and conversions between vector types

use super::Vector;
use super::traits::VectorOps;
use super::{Vec2, Vec3, Vec4};

/// Conversion utilities between vector types
pub trait VectorConversions {
    /// Convert to Vec2 (drops higher dimensions)
    fn to_vec2(&self) -> Vec2;

    /// Convert to Vec3 (adds z=0.0 if needed, drops w)
    fn to_vec3(&self) -> Vec3;

    /// Convert to Vec4 (adds w=1.0 if needed)
    fn to_vec4(&self) -> Vec4;
}

impl VectorConversions for Vec2 {
    fn to_vec2(&self) -> Vec2 {
        *self
    }

    fn to_vec3(&self) -> Vec3 {
        Vec3::new_vec3(self.x(), self.y(), 0.0)
    }

    fn to_vec4(&self) -> Vec4 {
        Vec4::new_vec4(self.x(), self.y(), 0.0, 1.0)
    }
}

impl VectorConversions for Vec3 {
    fn to_vec2(&self) -> Vec2 {
        Vec2::new_vec2(self.x(), self.y())
    }

    fn to_vec3(&self) -> Vec3 {
        *self
    }

    fn to_vec4(&self) -> Vec4 {
        Vec4::new_vec4(self.x(), self.y(), self.z(), 1.0)
    }
}

impl VectorConversions for Vec4 {
    fn to_vec2(&self) -> Vec2 {
        Vec2::new_vec2(self.x(), self.y())
    }

    fn to_vec3(&self) -> Vec3 {
        Vec3::new_vec3(self.x(), self.y(), self.z())
    }

    fn to_vec4(&self) -> Vec4 {
        *self
    }
}

/// Common vector operations
pub trait VectorUtils {
    /// Check if vector is approximately zero
    fn is_zero(&self, epsilon: f32) -> bool;

    /// Check if two vectors are approximately equal
    fn approx_eq(&self, other: &Self, epsilon: f32) -> bool;
}

impl VectorUtils for Vec2 {
    fn is_zero(&self, epsilon: f32) -> bool {
        self.x().abs() < epsilon && self.y().abs() < epsilon
    }

    fn approx_eq(&self, other: &Self, epsilon: f32) -> bool {
        (self.x() - other.x()).abs() < epsilon && (self.y() - other.y()).abs() < epsilon
    }
}

impl VectorUtils for Vec3 {
    fn is_zero(&self, epsilon: f32) -> bool {
        self.x().abs() < epsilon && self.y().abs() < epsilon && self.z().abs() < epsilon
    }

    fn approx_eq(&self, other: &Self, epsilon: f32) -> bool {
        (self.x() - other.x()).abs() < epsilon
            && (self.y() - other.y()).abs() < epsilon
            && (self.z() - other.z()).abs() < epsilon
    }
}

impl VectorUtils for Vec4 {
    fn is_zero(&self, epsilon: f32) -> bool {
        self.x().abs() < epsilon
            && self.y().abs() < epsilon
            && self.z().abs() < epsilon
            && self.w().abs() < epsilon
    }

    fn approx_eq(&self, other: &Self, epsilon: f32) -> bool {
        (self.x() - other.x()).abs() < epsilon
            && (self.y() - other.y()).abs() < epsilon
            && (self.z() - other.z()).abs() < epsilon
            && (self.w() - other.w()).abs() < epsilon
    }
}

/// Utility functions for vector math
pub mod utils {
    use super::{Vec2, Vec3, Vec4};

    /// Clamp a value between min and max
    pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
        if value < min {
            min
        } else if value > max {
            max
        } else {
            value
        }
    }

    /// Linear interpolation between two scalars
    pub fn lerp_scalar(a: f32, b: f32, t: f32) -> f32 {
        a + (b - a) * t
    }

    /// Create a 2D vector from polar coordinates (angle in radians, magnitude)
    pub fn from_polar(angle: f32, magnitude: f32) -> Vec2 {
        Vec2::new_vec2(angle.cos() * magnitude, angle.sin() * magnitude)
    }

    /// Create a 3D vector from spherical coordinates (azimuth, elevation, radius)
    pub fn from_spherical(azimuth: f32, elevation: f32, radius: f32) -> Vec3 {
        let x = radius * elevation.cos() * azimuth.cos();
        let y = radius * elevation.cos() * azimuth.sin();
        let z = radius * elevation.sin();
        Vec3::new_vec3(x, y, z)
    }
}
