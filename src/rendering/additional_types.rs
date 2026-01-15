//! Additional rendering types

use std::collections::HashMap;

/// Overflow property for container elements
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Hidden,
    Scroll,
    Auto,
    Clip,
}

impl Default for Overflow {
    fn default() -> Self {
        Overflow::Visible
    }
}

/// Color value type for styling
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorValue(pub f32, pub f32, pub f32, pub f32); // r, g, b, a

impl Default for ColorValue {
    fn default() -> Self {
        ColorValue(0.0, 0.0, 0.0, 1.0)
    }
}

/// Blend mode for compositing operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
}

impl Default for BlendMode {
    fn default() -> Self {
        BlendMode::Normal
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RectInstance {
    pub position: [f32; 3],
    pub size: [f32; 2],
    pub color: [f32; 4],
    pub texture_rect: [f32; 4],
}

#[derive(Debug, Clone, Copy)]
pub struct GlyphInstance {
    pub position: [f32; 3],
    pub size: [f32; 2],
    pub color: [f32; 4],
    pub texture_rect: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct GlobalUniforms {
    pub mvp_matrix: [[f32; 4]; 4],
    pub time: f32,
    pub resolution: [f32; 2],
}

#[derive(Debug, Clone)]
pub struct EffectParams {
    pub blur_radius: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
}
