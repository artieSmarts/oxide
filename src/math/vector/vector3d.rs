//! 3D vector implementation

use super::traits::VectorOps;
use super::vector::Vector;
use std::ops::{Add, Mul, Sub};

/// 3D vector with f32 components - type alias for Vector<f32, 3>
pub type Vec3 = Vector<f32, 3>;

// Additional 3D-specific methods that were on the old Vec3 struct
impl Vec3 {
    /// Create a new Vec3 with given components
    pub fn new_vec3(x: f32, y: f32, z: f32) -> Self {
        Vector::<f32, 3>::new([x, y, z])
    }

    /// Create a zero vector
    pub fn zero() -> Self {
        <Vector<f32, 3>>::zero()
    }

    /// Get x component
    pub fn x(&self) -> f32 {
        self.data[0]
    }

    /// Get y component
    pub fn y(&self) -> f32 {
        self.data[1]
    }

    /// Get z component
    pub fn z(&self) -> f32 {
        self.data[2]
    }

    /// Set x component
    pub fn set_x(&mut self, x: f32) {
        self.data[0] = x;
    }

    /// Set y component
    pub fn set_y(&mut self, y: f32) {
        self.data[1] = y;
    }

    /// Set z component
    pub fn set_z(&mut self, z: f32) {
        self.data[2] = z;
    }

    /// Compute the cross product of two Vec3
    pub fn cross(&self, other: &Self) -> Self {
        Vector::<f32, 3>::new([
            self.y() * other.z() - self.z() * other.y(),
            self.z() * other.x() - self.x() * other.z(),
            self.x() * other.y() - self.y() * other.x(),
        ])
    }
}

use super::traits::Vector3DOps;

impl Vector3DOps for Vec3 {
    fn x(&self) -> f32 {
        self.data[0]
    }

    fn y(&self) -> f32 {
        self.data[1]
    }

    fn z(&self) -> f32 {
        self.data[2]
    }

    fn set_x(&mut self, x: f32) {
        self.data[0] = x;
    }

    fn set_y(&mut self, y: f32) {
        self.data[1] = y;
    }

    fn set_z(&mut self, z: f32) {
        self.data[2] = z;
    }

    fn cross(&self, other: &Self) -> Self {
        Vec3::cross(self, other)
    }
}
