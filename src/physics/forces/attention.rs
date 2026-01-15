use super::{Force, ForceState};
use crate::math::vector::Vec2;
use std::boxed::Box;

/// Attention force implementation with serialization support
/// Applies forces based on attention/focus mechanisms
/// This could be used for user interaction or AI-driven attention
pub struct Attention {
    /// Attention strength coefficient
    pub strength: f32,
    /// Focus point that attracts particles
    pub focus_point: Vec2,
    /// Influence radius for attention effect
    pub influence_radius: f32,
}

impl Attention {
    /// Create a new attention force
    pub fn new(strength: f32, focus_point: Vec2) -> Self {
        Self {
            strength,
            focus_point,
            influence_radius: 100.0, // Default influence radius
        }
    }

    /// Create a deterministic attention force
    pub fn new_deterministic(strength: f32, focus_point: Vec2, influence_radius: f32) -> Self {
        Self {
            strength,
            focus_point,
            influence_radius,
        }
    }

    /// Update the focus point
    pub fn set_focus_point(&mut self, point: Vec2) {
        self.focus_point = point;
    }
}

impl Force for Attention {
    fn calculate_force(&self, position: Vec2) -> Vec2 {
        // Calculate direction from particle to focus point
        let direction = self.focus_point - position;
        let distance = direction.length();

        // Avoid division by zero and apply inverse square law
        if distance > 0.0 {
            let force_magnitude = self.strength / (distance * distance + 1.0); // Add 1.0 to avoid extreme forces at very close distances
            direction.normalize() * force_magnitude
        } else {
            Vec2::zero()
        }
    }

    fn get_state(&self) -> ForceState {
        ForceState::Attention {
            focus_point: self.focus_point.clone(),
            influence_radius: self.influence_radius,
        }
    }

    fn get_type_id(&self) -> &'static str {
        "attention"
    }
}
