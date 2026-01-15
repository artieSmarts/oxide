//! Vector operation traits

use crate::custom_num_traits::Float;

/// Common operations for all vector types
pub trait VectorOps<T, const N: usize>
where
    T: Float,
{
    /// Create a zero vector
    fn zero() -> Self;

    /// Get the length (magnitude) of the vector
    fn length(&self) -> T;

    /// Get the squared length of the vector (more efficient than length)
    fn length_squared(&self) -> T;

    /// Normalize the vector (make it unit length)
    fn normalize(&self) -> Self;

    /// Safe normalization with epsilon check to avoid division by zero
    fn safe_normalize(&self, epsilon: T) -> Self
    where
        Self: Sized,
    {
        let len = self.length();
        if len > epsilon {
            self.normalize()
        } else {
            Self::zero()
        }
    }

    /// Calculate distance between two vectors
    fn distance(&self, other: &Self) -> T;

    /// Calculate dot product with another vector
    fn dot(&self, other: &Self) -> T;

    /// Linear interpolation between two vectors
    fn lerp(&self, other: &Self, t: T) -> Self;
}
/// Dimension-specific operations for 2D vectors
pub trait Vector2DOps: VectorOps<f32, 2> {
    /// Get the x component
    fn x(&self) -> f32;

    /// Get the y component
    fn y(&self) -> f32;

    /// Set the x component
    fn set_x(&mut self, x: f32);

    /// Set the y component
    fn set_y(&mut self, y: f32);

    /// Compute the 2D cross product (returns scalar)
    fn cross(&self, other: &Self) -> f32;
}

/// Dimension-specific operations for 3D vectors
pub trait Vector3DOps: VectorOps<f32, 3> {
    /// Get the x component
    fn x(&self) -> f32;

    /// Get the y component
    fn y(&self) -> f32;

    /// Get the z component
    fn z(&self) -> f32;

    /// Set the x component
    fn set_x(&mut self, x: f32);

    /// Set the y component
    fn set_y(&mut self, y: f32);

    /// Set the z component
    fn set_z(&mut self, z: f32);

    /// Compute the 3D cross product (returns vector)
    fn cross(&self, other: &Self) -> Self;
}

/// Dimension-specific operations for 4D vectors
pub trait Vector4DOps: VectorOps<f32, 4> {
    /// Get the x component
    fn x(&self) -> f32;

    /// Get the y component
    fn y(&self) -> f32;

    /// Get the z component
    fn z(&self) -> f32;

    /// Get the w component
    fn w(&self) -> f32;

    /// Set the x component
    fn set_x(&mut self, x: f32);

    /// Set the y component
    fn set_y(&mut self, y: f32);

    /// Set the z component
    fn set_z(&mut self, z: f32);

    /// Set the w component
    fn set_w(&mut self, w: f32);

    /// Create a point (w = 1.0)
    fn point(x: f32, y: f32, z: f32) -> Self;

    /// Create a direction (w = 0.0)
    fn direction(x: f32, y: f32, z: f32) -> Self;
}
