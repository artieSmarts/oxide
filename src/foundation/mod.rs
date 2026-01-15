//! Core Foundation Module
//! 
//! Provides essential types, error handling, and utilities that are used
//! throughout the Oxide system.

pub mod error;
pub mod platform;
pub mod utils;
pub mod common_types;

/// Re-export core error types for convenience
pub use error::{Error, OxideError, OxideResult, RngError};

/// Re-export common types
pub use common_types::CommonType;