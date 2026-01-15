use super::{Force, ForceState};
use crate::math::vector::Vec2;
use std::boxed::Box;

/// Surface tension force implementation with serialization support
/// Applies forces that tend to minimize surface area between particles
pub struct SurfaceTension {
    /// Surface tension coefficient
    pub coefficient: f32,
    /// Rest distance for surface tension (equilibrium distance)
    pub rest_distance: f32,
    /// Interaction radius for surface tension effects
    pub interaction_radius: f32,
}

impl SurfaceTension {
    /// Create a new surface tension force
    pub fn new(coefficient: f32, rest_distance: f32) -> Self {
        Self {
            coefficient,
            rest_distance,
            interaction_radius: rest_distance * 2.0, // Default interaction radius
        }
    }

    /// Create a deterministic surface tension force
    pub fn new_deterministic(
        coefficient: f32,
        rest_distance: f32,
        interaction_radius: f32,
    ) -> Self {
        Self {
            coefficient,
            rest_distance,
            interaction_radius,
        }
    }
}

impl Force for SurfaceTension {
    fn calculate_force(&self, _position: Vec2) -> Vec2 {
        // Basic surface tension force without neighbors
        Vec2::zero()
    }

    fn get_state(&self) -> ForceState {
        ForceState::SurfaceTension {
            coefficient: self.coefficient,
            radius: self.interaction_radius,
        }
    }

    fn get_type_id(&self) -> &'static str {
        "surface_tension"
    }
}
