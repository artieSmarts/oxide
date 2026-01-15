//! Font rendering system for Oxide
//! 
//! This module provides font loading, glyph caching, and text rendering
//! functionality with support for complex Unicode scripts and anti-aliased rendering.

pub mod ab_glyph;
pub mod cache;
pub mod drawing;
pub mod unicode;
pub mod rasterization;

/// Re-export main types for convenience
pub use ab_glyph::{Font, Glyph, GlyphId, OutlinedGlyph, Point, Rect, PixelFormat, FontLoadError, PxScale};
pub use cache::{HybridGlyphCache, CacheStats};
pub use drawing::{TextLayout, draw_glyph_to_buffer};
pub use unicode::{ScriptType, ShapingAnalysis};
pub use rasterization::{bitmap_to_outline, evaluate_quadratic_bezier, evaluate_cubic_bezier};