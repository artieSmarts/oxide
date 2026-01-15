use super::{Force, ForceState};
use crate::math::vector::Vec2;
use std::boxed::Box;

/// Attraction force implementation with serialization support
/// Applies forces that attract particles towards each other
pub struct Attraction {
    /// Attraction strength coefficient
    pub strength: f32,
    /// Center point for attraction (optional, defaults to origin)
    pub center: Vec2,
}

impl Attraction {
    /// Create a new attraction force
    pub fn new(strength: f32) -> Self {
        Self {
            strength,
            center: Vec2::zero(),
        }
    }

    /// Create a new attraction force with center point
    pub fn new_with_center(strength: f32, center: Vec2) -> Self {
        Self { strength, center }
    }

    /// Create a deterministic attraction force
    pub fn new_deterministic(strength: f32, center: Vec2) -> Self {
        Self { strength, center }
    }
}

impl Force for Attraction {
    fn calculate_force(&self, _position: Vec2) -> Vec2 {
        // Basic attraction force without neighbors - not very meaningful
        Vec2::zero()
    }

    fn get_state(&self) -> ForceState {
        ForceState::Attraction {
            strength: self.strength,
            center: self.center.clone(),
        }
    }

    fn get_type_id(&self) -> &'static str {
        "attraction"
    }
}
