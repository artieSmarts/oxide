//! 2D vector implementation

use super::vector::Vector;

/// 2D vector with f32 components - type alias for Vector<f32, 2>
pub type Vec2 = Vector<f32, 2>;

// Additional 2D-specific methods that were on the old Vec2 struct
impl Vec2 {
    /// Create a new 2D vector
    pub fn new_vec2(x: f32, y: f32) -> Self {
        Self::from([x, y])
    }

    /// Create a zero vector
    pub fn zero() -> Self {
        <Vector<f32, 2>>::zero()
    }

    /// Get x component
    pub fn x(&self) -> f32 {
        self.data[0]
    }

    /// Get y component
    pub fn y(&self) -> f32 {
        self.data[1]
    }

    /// Set x component
    pub fn set_x(&mut self, x: f32) {
        self.data[0] = x;
    }

    /// Set y component
    pub fn set_y(&mut self, y: f32) {
        self.data[1] = y;
    }
}

use super::traits::Vector2DOps;

impl Vector2DOps for Vec2 {
    fn x(&self) -> f32 {
        self.x()
    }

    fn y(&self) -> f32 {
        self.y()
    }

    fn set_x(&mut self, x: f32) {
        self.set_x(x);
    }

    fn set_y(&mut self, y: f32) {
        self.set_y(y);
    }

    fn cross(&self, other: &Self) -> f32 {
        self.x() * other.y() - self.y() * other.x()
    }
}
