//! Format-specific encoders
//!
//! Provides specialized encoding for different file types.

pub mod text_encoder;

// Re-export
pub use text_encoder::TextEncoder;
