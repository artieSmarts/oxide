//! 4D vector implementation for homogeneous coordinates

use super::traits::VectorOps;
use std::ops::{Add, Mul, Sub};

/// 4D vector with f32 components for homogeneous coordinates
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl VectorOps<f32, 4> for Vec4 {
    fn zero() -> Self {
        Vec4 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        }
    }

    fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt()
    }

    fn length_squared(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w
    }

    fn normalize(&self) -> Self {
        let len = self.length();
        if len > 0.0 {
            Vec4 {
                x: self.x / len,
                y: self.y / len,
                z: self.z / len,
                w: self.w / len,
            }
        } else {
            Self::zero()
        }
    }

    fn distance(&self, other: &Self) -> f32 {
        (*self - *other).length()
    }

    fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    fn lerp(&self, other: &Self, t: f32) -> Self {
        Vec4 {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
            z: self.z + (other.z - self.z) * t,
            w: self.w + (other.w - self.w) * t,
        }
    }
}

impl Vec4 {
    /// Create a new Vec4 with given components
    pub fn new_vec4(x: f32, y: f32, z: f32, w: f32) -> Self {
        Vec4 { x, y, z, w }
    }

    /// Create a point (w=1.0)
    pub fn point(x: f32, y: f32, z: f32) -> Self {
        Vec4 { x, y, z, w: 1.0 }
    }

    /// Create a direction/vector (w=0.0)
    pub fn direction(x: f32, y: f32, z: f32) -> Self {
        Vec4 { x, y, z, w: 0.0 }
    }

    /// Convert to 3D point by perspective division
    pub fn to_point(&self) -> (f32, f32, f32) {
        if self.w != 0.0 {
            (self.x / self.w, self.y / self.w, self.z / self.w)
        } else {
            (self.x, self.y, self.z)
        }
    }
}

impl Add for Vec4 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Vec4 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
            w: self.w + rhs.w,
        }
    }
}

impl Sub for Vec4 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Vec4 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
            w: self.w - rhs.w,
        }
    }
}

impl Mul<f32> for Vec4 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Vec4 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
            w: self.w * rhs,
        }
    }
}

impl Mul<Vec4> for f32 {
    type Output = Vec4;

    fn mul(self, rhs: Vec4) -> Self::Output {
        Vec4 {
            x: self * rhs.x,
            y: self * rhs.y,
            z: self * rhs.z,
            w: self * rhs.w,
        }
    }
}
use super::traits::Vector4DOps;

impl Vector4DOps for Vec4 {
    fn x(&self) -> f32 {
        self.x
    }

    fn y(&self) -> f32 {
        self.y
    }

    fn z(&self) -> f32 {
        self.z
    }

    fn w(&self) -> f32 {
        self.w
    }

    fn set_x(&mut self, x: f32) {
        self.x = x;
    }

    fn set_y(&mut self, y: f32) {
        self.y = y;
    }

    fn set_z(&mut self, z: f32) {
        self.z = z;
    }

    fn set_w(&mut self, w: f32) {
        self.w = w;
    }

    fn point(x: f32, y: f32, z: f32) -> Self {
        Self::point(x, y, z)
    }

    fn direction(x: f32, y: f32, z: f32) -> Self {
        Self::direction(x, y, z)
    }
}
