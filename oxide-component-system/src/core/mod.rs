//! Oxide Component System - Core Module
//! 
//! This module defines the core component trait, types, and execution context
//! that form the foundation of the oxide component system.

pub mod component;
pub mod context;
pub mod types;

pub use component::*;
pub use context::*;
pub use types::*;