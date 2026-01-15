//! Font drawing and text rendering utilities
//! 
//! This module provides text layout, glyph rasterization, and drawing functions
//! for the Oxide font rendering system.

use super::ab_glyph::{Font, Glyph, OutlinedGlyph, Point, PixelFormat, PxScale};

/// Simple text layout
pub struct TextLayout {
    glyphs: Vec<Glyph>,
}

impl TextLayout {
    /// Create a new text layout
    pub fn new(text: &str, font: &Font, scale: PxScale, position: Point) -> Self {
        let mut glyphs = Vec::new();
        let mut current_pos = position;

        for ch in text.chars() {
            let glyph = font.glyph(ch, scale);
            let mut positioned_glyph = glyph;
            positioned_glyph.position = current_pos;
            glyphs.push(positioned_glyph);

            // Advance position
            let bounds = font.glyph_bounds(&glyph);
            current_pos.x += bounds.width();
        }

        Self { glyphs }
    }

    /// Get the glyphs in this layout
    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }
}

/// Draw glyph to pixel buffer
pub fn draw_glyph_to_buffer(
    glyph: &OutlinedGlyph,
    buffer: &mut [u8],
    buffer_width: usize,
    buffer_height: usize,
    pixel_format: PixelFormat,
) {
    // Simple rasterization: draw each curve as lines
    for curve in &glyph.outline {
        match curve {
            super::ab_glyph::OutlineCurve::Line(start, end) => {
                draw_line(buffer, buffer_width, buffer_height, *start, *end, pixel_format);
            }
            super::ab_glyph::OutlineCurve::Quad(p0, p1, p2) => {
                draw_quadratic_bezier(buffer, buffer_width, buffer_height, *p0, *p1, *p2, pixel_format);
            }
            super::ab_glyph::OutlineCurve::Cubic(p0, p1, p2, p3) => {
                draw_cubic_bezier(buffer, buffer_width, buffer_height, *p0, *p1, *p2, *p3, pixel_format);
            }
        }
    }
}

/// Draw a line using Bresenham's algorithm
fn draw_line(
    buffer: &mut [u8],
    width: usize,
    height: usize,
    start: Point,
    end: Point,
    pixel_format: PixelFormat,
) {
    let dx = (end.x - start.x).abs();
    let dy = (end.y - start.y).abs();
    let sx = if start.x < end.x { 1.0 } else { -1.0 };
    let sy = if start.y < end.y { 1.0 } else { -1.0 };
    let mut err = dx - dy;

    let mut x = start.x as i32;
    let mut y = start.y as i32;

    while x >= 0 && x < width as i32 && y >= 0 && y < height as i32 {
        set_pixel(buffer, width, height, x as usize, y as usize, pixel_format);

        if (x as f32 - end.x).abs() < 0.5 && (y as f32 - end.y).abs() < 0.5 {
            break;
        }

        let e2 = 2.0 * err;
        if e2 > -dy {
            err -= dy;
            x = (x as f32 + sx) as i32;
        }
        if e2 < dx {
            err += dx;
            y = (y as f32 + sy) as i32;
        }
    }
}

/// Draw quadratic Bezier curve
fn draw_quadratic_bezier(
    buffer: &mut [u8],
    width: usize,
    height: usize,
    p0: Point,
    p1: Point,
    p2: Point,
    pixel_format: PixelFormat,
) {
    let steps = 20; // Fixed number of steps for simplicity
    
    let mut prev_point = p0;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let current_point = super::rasterization::evaluate_quadratic_bezier(p0, p1, p2, t);
        
        draw_line(buffer, width, height, prev_point, current_point, pixel_format);
        prev_point = current_point;
    }
}

/// Draw cubic Bezier curve
fn draw_cubic_bezier(
    buffer: &mut [u8],
    width: usize,
    height: usize,
    p0: Point,
    p1: Point,
    p2: Point,
    p3: Point,
    pixel_format: PixelFormat,
) {
    let steps = 20; // Fixed number of steps for simplicity
    
    let mut prev_point = p0;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let current_point = super::rasterization::evaluate_cubic_bezier(p0, p1, p2, p3, t);
        
        draw_line(buffer, width, height, prev_point, current_point, pixel_format);
        prev_point = current_point;
    }
}

/// Set a pixel in the buffer
fn set_pixel(
    buffer: &mut [u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    pixel_format: PixelFormat,
) {
    if x >= width || y >= height {
        return;
    }

    let idx = y * width + x;
    let pixel_size = pixel_format.bytes_per_pixel();
    
    if idx * pixel_size + pixel_size <= buffer.len() {
        match pixel_format {
            PixelFormat::Rgb => {
                if idx * pixel_size + 2 < buffer.len() {
                    buffer[idx * pixel_size] = 255;
                    buffer[idx * pixel_size + 1] = 255;
                    buffer[idx * pixel_size + 2] = 255;
                }
            }
            PixelFormat::Rgba => {
                if idx * pixel_size + 3 < buffer.len() {
                    buffer[idx * pixel_size] = 255;
                    buffer[idx * pixel_size + 1] = 255;
                    buffer[idx * pixel_size + 2] = 255;
                    buffer[idx * pixel_size + 3] = 255;
                }
            }
            PixelFormat::Gray => {
                buffer[idx * pixel_size] = 255;
            }
        }
    }
}