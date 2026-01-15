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

/// 2D Rectangle for rendering bounds
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Default for Rectangle {
    fn default() -> Self {
        Rectangle {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        }
    }
}

/// Text rendering information
#[derive(Debug, Clone)]
pub struct TextRenderInfo {
    pub text: String,
    pub font_size: f32,
    pub font_family: String,
    pub color: ColorValue,
    pub baseline: f32,
    pub bounds: Rectangle,
}

/// Rendering information for layout boxes
#[derive(Debug, Clone)]
pub struct RenderInfo {
    pub bounds: Rectangle,
    pub clip_rect: Option<Rectangle>,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub visible: bool,
}

impl Default for RenderInfo {
    fn default() -> Self {
        RenderInfo {
            bounds: Rectangle::default(),
            clip_rect: None,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            visible: true,
        }
    }
}

/// 2D transformation matrix
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub m11: f32,
    pub m12: f32,
    pub m21: f32,
    pub m22: f32,
    pub dx: f32,
    pub dy: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Transform {
            m11: 1.0,
            m12: 0.0,
            m21: 0.0,
            m22: 1.0,
            dx: 0.0,
            dy: 0.0,
        }
    }
}

impl Transform {
    /// Create an identity transform
    pub fn identity() -> Self {
        Self::default()
    }

    /// Create a translation transform
    pub fn translate(dx: f32, dy: f32) -> Self {
        Transform {
            m11: 1.0,
            m12: 0.0,
            m21: 0.0,
            m22: 1.0,
            dx,
            dy,
        }
    }

    /// Create a scale transform
    pub fn scale(sx: f32, sy: f32) -> Self {
        Transform {
            m11: sx,
            m12: 0.0,
            m21: 0.0,
            m22: sy,
            dx: 0.0,
            dy: 0.0,
        }
    }
}
