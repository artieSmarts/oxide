//! Physics simulation crate providing particle dynamics, forces, integration, and collision handling
//!
//! This crate implements a trait-based physics engine supporting extensible forces,
//! numerical integration methods, and collision detection/response systems.

pub mod ai_integration;
pub mod collision;
pub mod fluid;
pub mod forces;
pub mod graphics_integration;
pub mod integration;
pub mod monitoring;
pub mod optimization;
pub mod particle;
pub mod soft_body;
pub mod wasm_integration;
pub mod world;

// Re-exports for convenient access
pub use ai_integration::AiPhysicsEngine;
pub use collision::Collision;
pub use fluid::SPHSimulation;
pub use forces::{Attention, Attraction, Force, Gravity, SurfaceTension};
pub use graphics_integration::GraphicsPhysicsInterface;
pub use integration::Integration;
pub use particle::Particle;
pub use soft_body::SoftBody;
pub use wasm_integration::{PhysicsWasmBridge, PhysicsWasmError, PhysicsWasmModule};
pub use world::Boundaries;
pub use world::ForceEnum;
pub use world::PhysicsWorld;
