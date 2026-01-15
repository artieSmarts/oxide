#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
    
    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::new(r, g, b, 1.0)
    }
    
    pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self::new(r, g, b, a)
    }
    
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0, 1.0);
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0, 1.0);
    pub const RED: Self = Self::new(1.0, 0.0, 0.0, 1.0);
    pub const GREEN: Self = Self::new(0.0, 1.0, 0.0, 1.0);
    pub const BLUE: Self = Self::new(0.0, 0.0, 1.0, 1.0);
}

#[derive(Debug, Clone)]
pub struct Buffer {
    pub size: u64,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct RenderedFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct GraphicsBuffer {
    pub size: usize,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct TextureDescriptor {
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
}

#[derive(Debug, Clone)]
pub enum TextureFormat {
    RGBA8,
    BGRA8,
    R8,
}

#[derive(Debug, Clone)]
pub struct Pipeline {
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Command {
    pub cmd_type: CommandType,
}

#[derive(Debug, Clone)]
pub enum CommandType {
    Draw,
    Clear,
    Copy,
}

#[derive(Debug, Clone)]
pub struct Extent3d {
    pub width: u32,
    pub height: u32,
    pub depth_or_array_layers: u32,
}

#[derive(Debug, Clone)]
pub struct ImageCopyTexture {
    pub texture: Texture,
    pub mip_level: u32,
    pub origin: Origin3d,
    pub aspect: TextureAspect,
}

#[derive(Debug, Clone)]
pub struct ImageDataLayout {
    pub offset: u32,
    pub bytes_per_row: u32,
    pub rows_per_image: u32,
}

#[derive(Debug, Clone)]
pub struct Origin3d {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

#[derive(Debug, Clone)]
pub enum TextureAspect {
    All,
    StencilOnly,
    DepthOnly,
}

#[derive(Debug, Clone)]
pub struct TextureDesc {
    pub size: Extent3d,
    pub format: TextureFormat,
    pub dimension: TextureDimension,
    pub usage: TextureUsages,
}

#[derive(Debug, Clone)]
pub enum TextureDimension {
    D1,
    D2,
    D3,
}

#[derive(Debug, Clone)]
pub struct TextureUsages {
    pub bits: u32,
}

#[derive(Debug, Clone)]
pub struct TextureView {
    pub texture: Texture,
}

#[derive(Debug, Clone)]
pub struct TextureViewDescriptor {
    pub format: Option<TextureFormat>,
    pub dimension: TextureViewDimension,
    pub aspect: TextureAspect,
}

#[derive(Debug, Clone)]
pub enum TextureViewDimension {
    D1,
    D2,
    D2Array,
    Cube,
    CubeArray,
    D3,
}