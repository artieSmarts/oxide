use crate::custom_fontdue::{Font, Metrics};
use crate::graphics::{
    Extent3d, GraphicsDevice, ImageCopyTexture, ImageDataLayout, Origin3d, Texture, TextureAspect,
    TextureDesc, TextureDimension, TextureFormat, TextureUsages, TextureView,
    TextureViewDescriptor, TextureViewDimension,
};
use std::collections::HashMap;
use std::sync::Arc;

/// Manages a texture atlas for glyph rendering
pub struct TextureAtlas {
    pub texture: Arc<Texture>,
    pub view: Arc<TextureView>,
    pub width: u32,
    pub height: u32,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    glyph_cache: HashMap<(char, u32), GlyphLocation>, // Key: (char, size_px)
}

#[derive(Clone, Debug)]
pub struct GlyphLocation {
    pub u_min: f32,
    pub v_min: f32,
    pub u_max: f32,
    pub v_max: f32,
    pub width: u32,
    pub height: u32,
    pub metrics: Metrics,
}

impl TextureAtlas {
    pub fn new(device: &dyn GraphicsDevice, width: u32, height: u32) -> Self {
        let texture = unsafe {
            device.create_texture(&TextureDesc {
                label: Some("Font Atlas".to_string()),
                size: Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::R8Unorm, // Single channel for alpha/SDF
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: vec![],
            })
        }
        .unwrap();

        let texture = Arc::new(texture);

        let view = Arc::new(unsafe {
            texture.create_view(&TextureViewDescriptor {
                label: Some("Font Atlas View".to_string()),
                format: Some(TextureFormat::R8Unorm),
                dimension: Some(TextureViewDimension::D2),
                aspect: TextureAspect::All,
                base_mip_level: 0,
                mip_level_count: None,
                base_array_layer: 0,
                array_layer_count: None,
            })
        });

        Self {
            texture,
            view,
            width,
            height,
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
            glyph_cache: HashMap::new(),
        }
    }

    /// Get or upload a glyph to the atlas
    pub fn get_glyph(
        &mut self,
        device: &Arc<dyn GraphicsDevice>,
        font: &mut Font,
        character: char,
        size_px: f32,
    ) -> Option<GlyphLocation> {
        let key = (character, size_px as u32);

        if let Some(location) = self.glyph_cache.get(&key) {
            return Some(location.clone());
        }

        // Rasterize glyph
        // SAFETY: Font::rasterize is marked unsafe but we are calling it in a controlled context
        let (metrics, bitmap) = unsafe { font.rasterize(character, size_px) };

        if bitmap.is_empty() {
            return None; // Whitespace or empty glyph
        }

        let glyph_width = metrics.width as u32;
        let glyph_height = metrics.height as u32;

        // Simple row-based packing
        if self.cursor_x + glyph_width > self.width {
            // Move to next row
            self.cursor_x = 0;
            self.cursor_y += self.row_height + 1; // +1 padding
            self.row_height = 0;
        }

        if self.cursor_y + glyph_height > self.height {
            // Atlas full! In a real engine we'd resize or clear unused.
            // For now, just log error and return None
            eprintln!("Font atlas full!");
            return None;
        }

        // Upload to texture
        let x = self.cursor_x;
        let y = self.cursor_y;

        unsafe {
            (**device).write_texture(
                ImageCopyTexture {
                    texture: Arc::clone(&self.texture),
                    mip_level: 0,
                    origin: Origin3d { x, y, z: 0 },
                    aspect: TextureAspect::All,
                },
                &bitmap,
                ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(glyph_width),
                    rows_per_image: Some(glyph_height),
                },
                Extent3d {
                    width: glyph_width,
                    height: glyph_height,
                    depth_or_array_layers: 1,
                },
            );
        }

        // Update cursor
        self.cursor_x += glyph_width + 1; // +1 padding
        self.row_height = self.row_height.max(glyph_height);

        // Calculate UVs
        let u_min = x as f32 / self.width as f32;
        let v_min = y as f32 / self.height as f32;
        let u_max = (x + glyph_width) as f32 / self.width as f32;
        let v_max = (y + glyph_height) as f32 / self.height as f32;

        let location = GlyphLocation {
            u_min,
            v_min,
            u_max,
            v_max,
            width: glyph_width,
            height: glyph_height,
            metrics,
        };

        self.glyph_cache.insert(key, location.clone());
        Some(location)
    }
}

/// Main text renderer for browser interfaces
pub struct TextRenderer {
    font_size: u32,
    font_name: String,
}

impl TextRenderer {
    pub fn new() -> Self {
        Self {
            font_size: 16,
            font_name: "Arial".to_string(),
        }
    }

    pub fn render_browser_interface(
        &self,
        frame_buffer: &mut [u8],
        web_content: &str,
        width: u32,
        height: u32,
    ) -> Result<(), TextRenderError> {
        // Simple text rendering implementation
        let text_bytes = web_content.as_bytes();
        let pixels_per_char = (self.font_size * 8) as usize;

        for (i, &byte) in text_bytes.iter().enumerate() {
            let x = (i * pixels_per_char) % (width as usize);
            let y = ((i * pixels_per_char) / (width as usize)) * (self.font_size as usize);

            if y < height as usize && x < width as usize {
                let pixel_index = (y * width as usize + x) * 4; // RGBA
                if pixel_index + 3 < frame_buffer.len() {
                    frame_buffer[pixel_index] = 255; // R
                    frame_buffer[pixel_index + 1] = 255; // G
                    frame_buffer[pixel_index + 2] = 255; // B
                    frame_buffer[pixel_index + 3] = 255; // A
                }
            }
        }

        Ok(())
    }
}

#[derive(Debug)]
pub enum TextRenderError {
    BufferTooSmall,
    InvalidFont,
    RenderFailed(String),
}

impl std::fmt::Display for TextRenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            TextRenderError::BufferTooSmall => write!(f, "Frame buffer too small"),
            TextRenderError::InvalidFont => write!(f, "Invalid font specified"),
            TextRenderError::RenderFailed(msg) => write!(f, "Render failed: {}", msg),
        }
    }
}

impl std::error::Error for TextRenderError {}
