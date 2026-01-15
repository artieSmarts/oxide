//! Oxide Component System - Registry Module
//! 
//! This module provides the component registry for managing component lifecycle,
//! discovery, and dependency resolution with concurrent access.

pub mod registry;
pub mod resolver;
pub mod index;

pub use registry::*;
pub use resolver::*;
pub use index::*;