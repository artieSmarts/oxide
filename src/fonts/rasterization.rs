//! Font rasterization and outline processing
//! 
//! This module handles bitmap to outline conversion and font rendering
//! for the Oxide font rendering system.

use super::ab_glyph::{Point, OutlineCurve, FontLoadError};

/// Convert bitmap to outline curves using marching squares algorithm
pub fn bitmap_to_outline(bitmap: &[u8], width: usize, height: usize) -> Result<Vec<OutlineCurve>, FontLoadError> {
    let mut curves = Vec::new();
    
    // Create binary mask for marching squares
    let mut binary_mask = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let idx = y * width + x;
            if idx < bitmap.len() {
                binary_mask[idx] = bitmap[idx] > 128;
            }
        }
    }
    
    // Apply marching squares algorithm for contour extraction
    for y in 0..height - 1 {
        for x in 0..width - 1 {
            // Get corner values for current cell
            let tl = binary_mask.get(y * width + x).unwrap_or(&false);
            let tr = binary_mask.get(y * width + x + 1).unwrap_or(&false);
            let bl = binary_mask.get((y + 1) * width + x).unwrap_or(&false);
            let br = binary_mask.get((y + 1) * width + x + 1).unwrap_or(&false);
            
            // Calculate case index for marching squares
            let mut case_index = 0;
            if *tl { case_index |= 1; }
            if *tr { case_index |= 2; }
            if *br { case_index |= 4; }
            if *bl { case_index |= 8; }
            
            // Handle different cases
            match case_index {
                0 | 15 => continue, // Empty or full cell
                1 | 14 => {
                    // Single corner cases
                    let p1 = interpolate_edge(x, y, x + 1, y, *tl, *tr);
                    let p2 = interpolate_edge(x, y, x, y + 1, *tl, *bl);
                    curves.push(OutlineCurve::Line(p1, p2));
                }
                2 | 13 => {
                    // Two corner cases
                    let p1 = interpolate_edge(x, y, x + 1, y, *tl, *tr);
                    let p2 = interpolate_edge(x + 1, y, x + 1, y + 1, *tr, *br);
                    curves.push(OutlineCurve::Line(p1, p2));
                }
                3 | 12 => {
                    // L-shape cases
                    let p1 = interpolate_edge(x, y, x + 1, y, *tl, *tr);
                    let p2 = interpolate_edge(x + 1, y, x + 1, y + 1, *tr, *br);
                    let p3 = interpolate_edge(x + 1, y + 1, x, y + 1, *br, *bl);
                    curves.push(OutlineCurve::Line(p1, p2));
                    curves.push(OutlineCurve::Line(p2, p3));
                }
                4 | 11 => {
                    // Opposite corner cases
                    let p1 = interpolate_edge(x + 1, y, x + 1, y + 1, *tr, *br);
                    let p2 = interpolate_edge(x + 1, y + 1, x, y + 1, *br, *bl);
                    curves.push(OutlineCurve::Line(p1, p2));
                }
                6 | 9 => {
                    // S-shape cases
                    let p1 = interpolate_edge(x, y, x + 1, y, *tl, *tr);
                    let p2 = interpolate_edge(x + 1, y, x + 1, y + 1, *tr, *br);
                    let p3 = interpolate_edge(x + 1, y + 1, x, y + 1, *br, *bl);
                    curves.push(OutlineCurve::Line(p1, p2));
                    curves.push(OutlineCurve::Line(p2, p3));
                }
                7 | 8 => {
                    // Reverse L-shape cases
                    let p1 = interpolate_edge(x + 1, y + 1, x, y + 1, *br, *bl);
                    let p2 = interpolate_edge(x, y + 1, x, y, *bl, *tl);
                    curves.push(OutlineCurve::Line(p1, p2));
                }
                _ => continue,
            }
        }
    }
    
    Ok(curves)
}

/// Interpolate edge point for marching squares
fn interpolate_edge(x1: usize, y1: usize, x2: usize, y2: usize, v1: bool, v2: bool) -> Point {
    // Linear interpolation for edge crossing
    let t = 0.5; // Threshold for binary edge
    let fx1 = x1 as f32;
    let fy1 = y1 as f32;
    let fx2 = x2 as f32;
    let fy2 = y2 as f32;
    
    Point::new(
        fx1 + t * (fx2 - fx1),
        fy1 + t * (fy2 - fy1),
    )
}

/// Evaluate quadratic Bezier curve at parameter t
pub fn evaluate_quadratic_bezier(p0: Point, p1: Point, p2: Point, t: f32) -> Point {
    let one_minus_t = 1.0 - t;
    let b0 = one_minus_t * one_minus_t;
    let b1 = 2.0 * one_minus_t * t;
    let b2 = t * t;
    
    Point::new(
        b0 * p0.x + b1 * p1.x + b2 * p2.x,
        b0 * p0.y + b1 * p1.y + b2 * p2.y,
    )
}

/// Evaluate cubic Bezier curve at parameter t
pub fn evaluate_cubic_bezier(p0: Point, p1: Point, p2: Point, p3: Point, t: f32) -> Point {
    let one_minus_t = 1.0 - t;
    let b0 = one_minus_t * one_minus_t * one_minus_t;
    let b1 = 3.0 * one_minus_t * one_minus_t * t;
    let b2 = 3.0 * one_minus_t * t * t;
    let b3 = t * t * t;
    
    Point::new(
        b0 * p0.x + b1 * p1.x + b2 * p2.x + b3 * p3.x,
        b0 * p0.y + b1 * p1.y + b2 * p2.y + b3 * p3.y,
    )
}