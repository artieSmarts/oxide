use super::world::ForceEnum;
use crate::custom_serde_json::Value;
use crate::math::vector::Vec2;

/// Force state representation for serialization and deterministic recreation
#[derive(Debug, Clone, PartialEq)]
pub enum ForceState {
    Gravity {
        acceleration: Vec2,
    },
    Attraction {
        strength: f32,
        center: Vec2,
    },
    SurfaceTension {
        coefficient: f32,
        radius: f32,
    },
    Attention {
        focus_point: Vec2,
        influence_radius: f32,
    },
}

/// Trait for force implementations with serialization support
pub trait Force: Send + Sync {
    /// Calculate the force applied to a particle at the given position
    fn calculate_force(&self, position: Vec2) -> Vec2 {
        Vec2::zero_vec2()
    }

    /// Get the force state for serialization
    fn get_state(&self) -> ForceState;

    /// Get the force type identifier
    fn get_type_id(&self) -> &'static str;
}

/// Create a Force from ForceState
pub fn force_from_state(state: &ForceState) -> ForceEnum {
    match state {
        ForceState::Gravity { acceleration } => {
            ForceEnum::Gravity(Gravity::new_deterministic(acceleration.clone()))
        }
        ForceState::Attention {
            focus_point,
            influence_radius,
        } => ForceEnum::Attention(Attention::new(focus_point.clone(), *influence_radius)),
        ForceState::Attraction { strength, center } => {
            ForceEnum::Attraction(Attraction::new(*strength, center.clone()))
        }
        ForceState::SurfaceTension {
            coefficient,
            radius,
        } => ForceEnum::SurfaceTension(SurfaceTension::new_deterministic(*coefficient, *radius)),
    }
}

// Re-export force implementations
pub use self::attention::Attention;
pub use self::attraction::Attraction;
pub use self::gravity::Gravity;
pub use self::surface_tension::SurfaceTension;

mod attention;
mod attraction;
pub mod gravity;
mod surface_tension;
