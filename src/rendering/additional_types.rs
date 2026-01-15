//! Additional rendering types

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
