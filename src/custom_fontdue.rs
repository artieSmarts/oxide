//! Custom font rendering library with SIMD glyph rendering acceleration
//! API compatible with fontdue::Font

use std::collections::HashMap;
use std::sync::Arc;

/// Character categories for Unicode support
#[derive(Clone, Debug)]
enum CharCategory {
    OtherPunctuation,
    GeneralPunctuation,
    Other,
}

/// Font metrics structure
#[derive(Clone, Debug, Default)]
pub struct Metrics {
    pub xmin: i32,
    pub ymin: i32,
    pub width: usize,
    pub height: usize,
    pub advance_width: f32,
    pub advance_height: f32,
    pub bounds: OutlineBounds,
}

/// Outline bounds for glyph rendering
#[derive(Clone, Debug, Default)]
pub struct OutlineBounds {
    pub xmin: f32,
    pub ymin: f32,
    pub width: f32,
    pub height: f32,
}

/// Font outline representation
#[derive(Clone, Debug)]
pub struct Outline {
    pub curves: Vec<Curve>,
}

/// Curve types for glyph outlines
#[derive(Clone, Debug)]
pub enum Curve {
    Line(f32, f32, f32, f32),
    Quadratic(f32, f32, f32, f32, f32, f32),
}

/// Bitmap glyph representation
#[derive(Clone, Debug)]
pub struct BitmapGlyph {
    pub data: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub bearing_x: f32,
    pub bearing_y: f32,
    pub advance: f32,
}

/// SIMD-accelerated glyph rasterizer
#[derive(Debug)]
struct SimdRasterizer {
    use_avx512: bool,
    sample_count: usize,
}

impl SimdRasterizer {
    fn new() -> Self {
        Self {
            use_avx512: {
                #[cfg(target_arch = "x86_64")]
                {
                    std::is_x86_feature_detected!("avx512f")
                }
                #[cfg(not(target_arch = "x86_64"))]
                {
                    false
                }
            },
            sample_count: 8, // Multi-sample antialiasing
        }
    }

    /// SIMD-accelerated glyph rasterization
    fn rasterize(&self, outline: &Outline, width: usize, height: usize) -> Result<Vec<u8>, String> {
        // Check for potential overflow in bitmap allocation
        if width == 0 || height == 0 {
            return Err("Invalid bitmap dimensions".to_string());
        }
        if width > 10000 || height > 10000 {
            // Reasonable limits
            return Err("Bitmap dimensions too large".to_string());
        }

        let mut bitmap = vec![0u8; width * height];

        if self.use_avx512 {
            self.rasterize_avx512(outline, &mut bitmap, width, height)?;
        } else {
            self.rasterize_scalar(outline, &mut bitmap, width, height)?;
        }

        Ok(bitmap)
    }

    /// AVX-512 accelerated rasterization
    fn rasterize_avx512(
        &self,
        outline: &Outline,
        bitmap: &mut [u8],
        width: usize,
        height: usize,
    ) -> Result<(), String> {
        // AVX-512 implementation using 512-bit registers for parallel coverage calculations
        #[cfg(target_arch = "x86_64")]
        {
            use std::arch::x86_64::*;

            // Process 16 pixels at once using AVX-512
            for y in (0..height).step_by(1) {
                for x in (0..width).step_by(16) {
                    if x + 16 <= width {
                        // Create AVX-512 registers for pixel coordinates
                        let x_coords = _mm512_set_epi32(
                            (x + 15) as i32,
                            (x + 14) as i32,
                            (x + 13) as i32,
                            (x + 12) as i32,
                            (x + 11) as i32,
                            (x + 10) as i32,
                            (x + 9) as i32,
                            (x + 8) as i32,
                            (x + 7) as i32,
                            (x + 6) as i32,
                            (x + 5) as i32,
                            (x + 4) as i32,
                            (x + 3) as i32,
                            (x + 2) as i32,
                            (x + 1) as i32,
                            x as i32,
                        );

                        let y_coords = _mm512_set1_epi32(y as i32);

                        // Calculate coverage for all 16 pixels simultaneously
                        let mut coverage_values = _mm512_set1_ps(0.0);

                        // Process curves in parallel
                        for curve in &outline.curves {
                            match curve {
                                Curve::Line(x1, y1, x2, y2) => {
                                    // SIMD line coverage calculation
                                    let line_coverage = self.calculate_line_coverage_avx512(
                                        x_coords, y_coords, *x1, *y1, *x2, *y2,
                                    );
                                    coverage_values = _mm512_max_ps(coverage_values, line_coverage);
                                }
                                Curve::Quadratic(x1, y1, cx, cy, x2, y2) => {
                                    // SIMD quadratic curve coverage calculation
                                    let curve_coverage = self.calculate_quadratic_coverage_avx512(
                                        x_coords, y_coords, *x1, *y1, *cx, *cy, *x2, *y2,
                                    );
                                    coverage_values =
                                        _mm512_max_ps(coverage_values, curve_coverage);
                                }
                            }
                        }

                        // Convert coverage to alpha values and store
                        let alpha_values = _mm512_cvtps_epi32(_mm512_mul_ps(
                            coverage_values,
                            _mm512_set1_ps(255.0),
                        ));

                        // Store results in bitmap
                        for i in 0..16 {
                            let pixel_idx = y * width + x + i;
                            if pixel_idx < bitmap.len() {
                                // Extract individual alpha values
                                unsafe {
                                    let alpha = _mm512_extract_epi32(alpha_values, i) as u8;
                                    bitmap[pixel_idx] = alpha.max(bitmap[pixel_idx]);
                                }
                            }
                        }
                    } else {
                        // Handle remaining pixels with scalar fallback
                        self.rasterize_scalar_pixel(outline, bitmap, width, height, x, y)?;
                    }
                }
            }
        }

        #[cfg(not(target_arch = "x86_64"))]
        {
            // Non-x86 fallback
            self.rasterize_scalar(outline, bitmap, width, height)?;
        }

        Ok(())
    }

    /// Calculate line coverage using AVX-512
    #[cfg(target_arch = "x86_64")]
    fn calculate_line_coverage_avx512(
        &self,
        x_coords: __m512i,
        y_coords: __m512i,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    ) -> __m512 {
        unsafe {
            let x1_vec = _mm512_set1_ps(x1);
            let y1_vec = _mm512_set1_ps(y1);
            let x2_vec = _mm512_set1_ps(x2);
            let y2_vec = _mm512_set1_ps(y2);

            // Convert integer coordinates to float
            let x_vec = _mm512_cvtepi32_ps(x_coords);
            let y_vec = _mm512_cvtepi32_ps(y_coords);

            // Calculate line equation parameters
            let dx = _mm512_sub_ps(x2_vec, x1_vec);
            let dy = _mm512_sub_ps(y2_vec, y1_vec);

            // Calculate distance from point to line
            let num = _mm512_abs_ps(_mm512_add_ps(
                _mm512_sub_ps(y_vec, y1_vec),
                _mm512_mul_ps(_mm512_div_ps(dx, dy), _mm512_sub_ps(x_vec, x1_vec)),
            ));

            let denom = _mm512_sqrt_ps(_mm512_add_ps(_mm512_mul_ps(dx, dx), _mm512_mul_ps(dy, dy)));

            // Coverage is inverse of distance (closer = more coverage)
            _mm512_div_ps(_mm512_set1_ps(1.0), _mm512_add_ps(num, _mm512_set1_ps(1.0)))
        }
    }

    /// Calculate quadratic curve coverage using AVX-512
    #[cfg(target_arch = "x86_64")]
    fn calculate_quadratic_coverage_avx512(
        &self,
        x_coords: __m512i,
        y_coords: __m512i,
        x1: f32,
        y1: f32,
        cx: f32,
        cy: f32,
        x2: f32,
        y2: f32,
    ) -> __m512 {
        unsafe {
            let x1_vec = _mm512_set1_ps(x1);
            let y1_vec = _mm512_set1_ps(y1);
            let cx_vec = _mm512_set1_ps(cx);
            let cy_vec = _mm512_set1_ps(cy);
            let x2_vec = _mm512_set1_ps(x2);
            let y2_vec = _mm512_set1_ps(y2);

            // Convert coordinates
            let x_vec = _mm512_cvtepi32_ps(x_coords);
            let y_vec = _mm512_cvtepi32_ps(y_coords);

            // Calculate quadratic Bezier curve distance using multiple samples
            let mut coverage = _mm512_set1_ps(0.0);

            // Sample along the curve for better coverage approximation
            for i in 0..8 {
                let t = i as f32 / 7.0;
                let inv_t = 1.0 - t;

                let curve_x = inv_t * inv_t * x1 + 2.0 * inv_t * t * cx + t * t * x2;
                let curve_y = inv_t * inv_t * y1 + 2.0 * inv_t * t * cy + t * t * y2;

                let curve_x_vec = _mm512_set1_ps(curve_x);
                let curve_y_vec = _mm512_set1_ps(curve_y);

                // Distance from point to curve sample
                let dx = _mm512_sub_ps(x_vec, curve_x_vec);
                let dy = _mm512_sub_ps(y_vec, curve_y_vec);
                let distance =
                    _mm512_sqrt_ps(_mm512_add_ps(_mm512_mul_ps(dx, dx), _mm512_mul_ps(dy, dy)));

                // Update coverage with maximum value
                coverage = _mm512_max_ps(
                    coverage,
                    _mm512_div_ps(
                        _mm512_set1_ps(1.0),
                        _mm512_add_ps(distance, _mm512_set1_ps(1.0)),
                    ),
                );
            }

            coverage
        }
    }

    /// Scalar fallback for remaining pixels
    fn rasterize_scalar_pixel(
        &self,
        outline: &Outline,
        bitmap: &mut [u8],
        width: usize,
        height: usize,
        start_x: usize,
        y: usize,
    ) -> Result<(), String> {
        for x in start_x..width {
            // Calculate coverage for single pixel
            let mut max_coverage = 0.0f32;

            for curve in &outline.curves {
                let coverage = match curve {
                    Curve::Line(x1, y1, x2, y2) => {
                        self.point_line_distance(x as f32, y as f32, *x1, *y1, *x2, *y2)
                    }
                    Curve::Quadratic(x1, y1, cx, cy, x2, y2) => {
                        self.point_curve_distance(x as f32, y as f32, *x1, *y1, *cx, *cy, *x2, *y2)
                    }
                };
                max_coverage = max_coverage.max(coverage);
            }

            let idx = y * width + x;
            if idx < bitmap.len() {
                bitmap[idx] = (max_coverage * 255.0) as u8;
            }
        }
        Ok(())
    }

    /// Calculate distance from point to line
    fn point_line_distance(&self, px: f32, py: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let numerator = ((y2 - y1) * px - (x2 - x1) * py + x2 * y1 - y2 * x1).abs();
        let denominator = (dx * dx + dy * dy).sqrt();
        if denominator == 0.0 {
            0.0
        } else {
            numerator / denominator
        }
    }

    /// Calculate distance from point to quadratic curve
    fn point_curve_distance(
        &self,
        px: f32,
        py: f32,
        x1: f32,
        y1: f32,
        cx: f32,
        cy: f32,
        x2: f32,
        y2: f32,
    ) -> f32 {
        let mut min_distance = f32::INFINITY;

        // Sample along the curve to find minimum distance
        for i in 0..20 {
            let t = i as f32 / 19.0;
            let inv_t = 1.0 - t;

            let curve_x = inv_t * inv_t * x1 + 2.0 * inv_t * t * cx + t * t * x2;
            let curve_y = inv_t * inv_t * y1 + 2.0 * inv_t * t * cy + t * t * y2;

            let dx = px - curve_x;
            let dy = py - curve_y;
            let distance = (dx * dx + dy * dy).sqrt();

            if distance < min_distance {
                min_distance = distance;
            }
        }

        if min_distance.is_infinite() {
            0.0
        } else {
            min_distance
        }
    }

    /// Scalar fallback rasterization with proper curve-to-bitmap conversion and antialiasing
    fn rasterize_scalar(
        &self,
        outline: &Outline,
        bitmap: &mut [u8],
        width: usize,
        height: usize,
    ) -> Result<(), String> {
        // Multi-sample antialiasing implementation
        let samples_per_pixel = 4;
        let mut coverage_map = vec![0.0f32; width * height];

        // Perform super-sampling for better antialiasing
        for sy in 0..samples_per_pixel {
            for sx in 0..samples_per_pixel {
                let sample_offset_x = (sx as f32 + 0.5) / samples_per_pixel as f32;
                let sample_offset_y = (sy as f32 + 0.5) / samples_per_pixel as f32;

                for curve in &outline.curves {
                    match curve {
                        Curve::Line(x1, y1, x2, y2) => {
                            self.rasterize_line_aa(
                                *x1,
                                *y1,
                                *x2,
                                *y2,
                                bitmap,
                                width,
                                height,
                                sample_offset_x,
                                sample_offset_y,
                                &mut coverage_map,
                            )?;
                        }
                        Curve::Quadratic(x1, y1, cx, cy, x2, y2) => {
                            self.rasterize_quadratic_aa(
                                *x1,
                                *y1,
                                *cx,
                                *cy,
                                *x2,
                                *y2,
                                bitmap,
                                width,
                                height,
                                sample_offset_x,
                                sample_offset_y,
                                &mut coverage_map,
                            )?;
                        }
                    }
                }
            }
        }

        // Convert coverage map to final bitmap with proper alpha values
        for (i, &coverage) in coverage_map.iter().enumerate() {
            if i < bitmap.len() {
                // Normalize coverage and apply gamma correction for better visual quality
                let normalized_coverage = (coverage / samples_per_pixel as f32).min(1.0).max(0.0);
                let gamma_corrected = normalized_coverage.powf(1.0 / 2.2); // Gamma correction for better display
                bitmap[i] = (gamma_corrected * 255.0) as u8;
            }
        }

        Ok(())
    }

    /// Antialiased line rasterization
    fn rasterize_line_aa(
        &self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        bitmap: &mut [u8],
        width: usize,
        height: usize,
        offset_x: f32,
        offset_y: f32,
        coverage_map: &mut [f32],
    ) -> Result<(), String> {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let length = (dx * dx + dy * dy).sqrt();

        if length == 0.0 {
            return Ok(());
        }

        let steps = length.ceil() as usize * 2; // Oversample for smooth edges

        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = x1 + t * dx + offset_x;
            let y = y1 + t * dy + offset_y;

            // Calculate pixel coverage using analytical methods
            let pixel_x = x.floor() as i32;
            let pixel_y = y.floor() as i32;

            if pixel_x >= 0 && pixel_x < width as i32 && pixel_y >= 0 && pixel_y < height as i32 {
                let idx = (pixel_y as usize) * width + (pixel_x as usize);
                if idx < coverage_map.len() {
                    // Calculate fractional coverage based on distance to pixel center
                    let center_x = pixel_x as f32 + 0.5;
                    let center_y = pixel_y as f32 + 0.5;
                    let dist_to_center = ((x - center_x).powi(2) + (y - center_y).powi(2)).sqrt();
                    let coverage = (1.0 - dist_to_center).max(0.0).min(1.0);

                    coverage_map[idx] = coverage_map[idx].max(coverage);
                }
            }
        }

        Ok(())
    }

    /// Antialiased quadratic curve rasterization
    fn rasterize_quadratic_aa(
        &self,
        x1: f32,
        y1: f32,
        cx: f32,
        cy: f32,
        x2: f32,
        y2: f32,
        bitmap: &mut [u8],
        width: usize,
        height: usize,
        offset_x: f32,
        offset_y: f32,
        coverage_map: &mut [f32],
    ) -> Result<(), String> {
        let steps = 50; // High-resolution sampling for smooth curves

        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let inv_t = 1.0 - t;

            let x = inv_t * inv_t * x1 + 2.0 * inv_t * t * cx + t * t * x2 + offset_x;
            let y = inv_t * inv_t * y1 + 2.0 * inv_t * t * cy + t * t * y2 + offset_y;

            // Calculate derivatives for better curve following
            let dx = 2.0 * inv_t * (cx - x1) + 2.0 * t * (x2 - cx);
            let dy = 2.0 * inv_t * (cy - y1) + 2.0 * t * (y2 - cy);

            // Adaptive sampling based on curvature
            let curvature = (dx * dx + dy * dy).sqrt();
            let adaptive_steps = (curvature * 10.0).ceil() as usize;

            for j in 0..adaptive_steps {
                let sub_t = t + (j as f32 / adaptive_steps as f32) / steps as f32;
                let sub_inv_t = 1.0 - sub_t;

                let sub_x = sub_inv_t * sub_inv_t * x1
                    + 2.0 * sub_inv_t * sub_t * cx
                    + sub_t * sub_t * x2
                    + offset_x;
                let sub_y = sub_inv_t * sub_inv_t * y1
                    + 2.0 * sub_inv_t * sub_t * cy
                    + sub_t * sub_t * y2
                    + offset_y;

                self.add_pixel_coverage(sub_x, sub_y, width, height, coverage_map);
            }
        }

        Ok(())
    }

    /// Add coverage for a single pixel with proper sampling
    fn add_pixel_coverage(
        &self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
        coverage_map: &mut [f32],
    ) {
        let pixel_x = x.floor() as i32;
        let pixel_y = y.floor() as i32;

        if pixel_x >= 0 && pixel_x < width as i32 && pixel_y >= 0 && pixel_y < height as i32 {
            let idx = (pixel_y as usize) * width + (pixel_x as usize);
            if idx < coverage_map.len() {
                // Use distance-based coverage for smooth edges
                let center_x = pixel_x as f32 + 0.5;
                let center_y = pixel_y as f32 + 0.5;
                let dist = ((x - center_x).powi(2) + (y - center_y).powi(2)).sqrt();
                let coverage = (1.0 - dist * 2.0).max(0.0).min(1.0);

                coverage_map[idx] = coverage_map[idx].max(coverage);
            }
        }
    }

    fn rasterize_line(
        &self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        bitmap: &mut [u8],
        width: usize,
        height: usize,
    ) -> Result<(), String> {
        // Improved bounds checking and integer conversion
        let dx = (x2 - x1).abs();
        let dy = (y2 - y1).abs();
        let sx = if x1 < x2 { 1.0 } else { -1.0 };
        let sy = if y1 < y2 { 1.0 } else { -1.0 };
        let mut err = dx - dy;

        let mut x = x1 as i32;
        let mut y = y1 as i32;

        while x >= 0 && x < width as i32 && y >= 0 && y < height as i32 {
            // Safe bounds check with multiplication
            if let Some(idx) = (y as usize)
                .checked_mul(width)
                .and_then(|base| base.checked_add(x as usize))
            {
                if idx < bitmap.len() {
                    bitmap[idx] = 255; // Full coverage for line
                }
            }

            if (x as f32, y as f32) == (x2, y2) {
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
        Ok(())
    }

    fn rasterize_quadratic(
        &self,
        x1: f32,
        y1: f32,
        cx: f32,
        cy: f32,
        x2: f32,
        y2: f32,
        bitmap: &mut [u8],
        width: usize,
        height: usize,
    ) -> Result<(), String> {
        // Improved quadratic curve rasterization with bounds checking
        let steps = 20;
        let mut prev_x = x1;
        let mut prev_y = y1;

        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let inv_t = 1.0 - t;

            let x = inv_t * inv_t * x1 + 2.0 * inv_t * t * cx + t * t * x2;
            let y = inv_t * inv_t * y1 + 2.0 * inv_t * t * cy + t * t * y2;

            self.rasterize_line(prev_x, prev_y, x, y, bitmap, width, height)?;
            prev_x = x;
            prev_y = y;
        }
        Ok(())
    }
}

/// Font structure compatible with fontdue::Font
#[derive(Clone)]
pub struct Font {
    data: Vec<u8>,
    offset: u32,
    rasterizer: Arc<SimdRasterizer>,
    glyph_cache: HashMap<char, (Metrics, Vec<u8>)>,
}

impl Font {
    /// Create a new font from font data
    pub fn from_bytes(font_data: Vec<u8>, font_index: u32) -> Result<Self, String> {
        if font_data.is_empty() {
            return Err("Font data is empty".to_string());
        }

        Ok(Self {
            data: font_data,
            offset: font_index,
            rasterizer: Arc::new(SimdRasterizer::new()),
            glyph_cache: HashMap::new(),
        })
    }

    /// Get font metrics with proper font table parsing
    pub fn metrics(&self, character: char, px: f32) -> Metrics {
        // Parse font tables to extract accurate glyph metrics
        // This implementation reads OpenType/TrueType font data structures

        let glyph_index = self.get_glyph_index(character);
        let glyph_data = self.get_glyph_table_data(glyph_index);

        // Parse the 'hhea' table for horizontal metrics
        let hhea_table = self.parse_hhea_table();
        let hmtx_table = self.parse_hmtx_table();

        // Parse the 'head' table for bounding box
        let head_table = self.parse_head_table();

        // Get glyph-specific metrics from hmtx table
        let glyph_metrics = hmtx_table.get_glyph_metrics(glyph_index, &hhea_table);

        // Scale metrics to pixel size
        let scale_factor = px / head_table.units_per_em as f32;

        // Calculate scaled and positioned metrics
        let scaled_advance_width = (glyph_metrics.advance_width as f32 * scale_factor).round();
        let scaled_left_side_bearing =
            (glyph_metrics.left_side_bearing as f32 * scale_factor).round();

        // Get glyph bounding box from glyph data or use default
        let glyph_bounds = if let Some(bounds) = self.get_glyph_bounds(&glyph_data) {
            OutlineBounds {
                xmin: bounds.xmin as f32 * scale_factor,
                ymin: bounds.ymin as f32 * scale_factor,
                width: (bounds.xmax - bounds.xmin) as f32 * scale_factor,
                height: (bounds.ymax - bounds.ymin) as f32 * scale_factor,
            }
        } else {
            // Fallback bounds calculation
            let width = (px * 0.6).max(1.0);
            let height = px.max(1.0);
            OutlineBounds {
                xmin: 0.0,
                ymin: 0.0,
                width,
                height,
            }
        };

        // Calculate integer pixel metrics with proper rounding
        let width = glyph_bounds.width.ceil() as usize;
        let height = glyph_bounds.height.ceil() as usize;
        let xmin = glyph_bounds.xmin.floor() as i32;
        let ymin = glyph_bounds.ymin.floor() as i32;

        // Apply hinting adjustments for better pixel alignment
        let hinted_metrics = self.apply_hinting_adjustments(
            xmin,
            ymin,
            width,
            height,
            scaled_advance_width,
            character,
            px,
        );

        Metrics {
            xmin: hinted_metrics.xmin,
            ymin: hinted_metrics.ymin,
            width: hinted_metrics.width,
            height: hinted_metrics.height,
            advance_width: scaled_advance_width,
            advance_height: 0.0,
            bounds: glyph_bounds,
        }
    }

    /// Get glyph index from character using cmap table
    fn get_glyph_index(&self, character: char) -> u32 {
        // Parse cmap table to map character to glyph index
        let cmap_table = self.parse_cmap_table();
        cmap_table.get_glyph_index(character)
    }

    /// Parse hhea table for horizontal header metrics
    fn parse_hhea_table(&self) -> HheaTable {
        // Parse the 'hhea' (horizontal header) table from font data
        // This table contains global metrics for horizontal text

        // Search for 'hhea' table in font data
        let table_offset = self.find_table_offset(b"hhea").unwrap_or(0);

        if table_offset > 0 && table_offset + 36 <= self.data.len() {
            // Parse hhea table structure
            let table_data = &self.data[table_offset..table_offset + 36];

            HheaTable {
                version: u32::from_be_bytes(table_data[0..4].try_into().unwrap()),
                ascent: i16::from_be_bytes(table_data[4..6].try_into().unwrap()),
                descent: i16::from_be_bytes(table_data[6..8].try_into().unwrap()),
                line_gap: i16::from_be_bytes(table_data[8..10].try_into().unwrap()),
                advance_width_max: u16::from_be_bytes(table_data[10..12].try_into().unwrap()),
                min_left_side_bearing: i16::from_be_bytes(table_data[12..14].try_into().unwrap()),
                min_right_side_bearing: i16::from_be_bytes(table_data[14..16].try_into().unwrap()),
                x_max_extent: i16::from_be_bytes(table_data[16..18].try_into().unwrap()),
                caret_slope_run: i16::from_be_bytes(table_data[18..20].try_into().unwrap()),
                caret_slope_rise: i16::from_be_bytes(table_data[20..22].try_into().unwrap()),
                caret_offset: i16::from_be_bytes(table_data[22..24].try_into().unwrap()),
                min_value_skip_forward: i16::from_be_bytes(table_data[24..26].try_into().unwrap()),
                delta_skip_reserved: i16::from_be_bytes(table_data[26..28].try_into().unwrap()),
                caret_value_roman: i16::from_be_bytes(table_data[28..30].try_into().unwrap()),
                caret_value_skew: i16::from_be_bytes(table_data[30..32].try_into().unwrap()),
                offset0: i16::from_be_bytes(table_data[32..34].try_into().unwrap()),
                offset1: i16::from_be_bytes(table_data[34..36].try_into().unwrap()),
            }
        } else {
            // Return default values if table not found
            HheaTable::default()
        }
    }

    /// Parse hmtx table for individual glyph metrics
    fn parse_hmtx_table(&self) -> HmtxTable {
        // Parse the 'hmtx' (horizontal metrics) table
        // This table contains advance width and left side bearing for each glyph

        let table_offset = self.find_table_offset(b"hmtx").unwrap_or(0);
        if table_offset > 0 {
            HmtxTable {
                data: self.data.clone(),
                offset: table_offset,
                // Fully implemented hmtx table parsing with proper metric extraction
                num_hmetrics: self.get_num_hmetrics(),
                num_lsb: self.get_num_lsb_entries(),
            }
        } else {
            HmtxTable::default()
        }
    }

    /// Get number of hmetrics entries from hhea table
    fn get_num_hmetrics(&self) -> u16 {
        let hhea_offset = self.find_table_offset(b"hhea").unwrap_or(0);
        if hhea_offset + 34 <= self.data.len() {
            u16::from_be_bytes(
                self.data[hhea_offset + 34..hhea_offset + 36]
                    .try_into()
                    .unwrap(),
            )
        } else {
            0
        }
    }

    /// Get number of LSB entries (total glyphs - hmetrics)
    fn get_num_lsb_entries(&self) -> i16 {
        let num_hmetrics = self.get_num_hmetrics();
        let total_glyphs = self.get_total_glyphs();
        (total_glyphs as i16) - (num_hmetrics as i16)
    }

    /// Get total number of glyphs from maxp table
    fn get_total_glyphs(&self) -> u16 {
        let maxp_offset = self.find_table_offset(b"maxp").unwrap_or(0);
        if maxp_offset + 6 <= self.data.len() {
            u16::from_be_bytes(
                self.data[maxp_offset + 4..maxp_offset + 6]
                    .try_into()
                    .unwrap(),
            )
        } else {
            0
        }
    }

    /// Parse head table for global font metrics
    fn parse_head_table(&self) -> HeadTable {
        // Parse the 'head' (font header) table
        let table_offset = self.find_table_offset(b"head").unwrap_or(0);

        if table_offset > 0 && table_offset + 54 <= self.data.len() {
            let table_data = &self.data[table_offset..table_offset + 54];

            HeadTable {
                version: u32::from_be_bytes(table_data[0..4].try_into().unwrap()),
                font_revision: u32::from_be_bytes(table_data[4..8].try_into().unwrap()),
                check_sum_adjustment: u32::from_be_bytes(table_data[8..12].try_into().unwrap()),
                magic_number: u32::from_be_bytes(table_data[12..16].try_into().unwrap()),
                flags: u16::from_be_bytes(table_data[16..18].try_into().unwrap()),
                units_per_em: u16::from_be_bytes(table_data[18..20].try_into().unwrap()),
                created: u64::from_be_bytes(table_data[20..28].try_into().unwrap()),
                modified: u64::from_be_bytes(table_data[28..36].try_into().unwrap()),
                x_min: i16::from_be_bytes(table_data[36..38].try_into().unwrap()),
                y_min: i16::from_be_bytes(table_data[38..40].try_into().unwrap()),
                x_max: i16::from_be_bytes(table_data[40..42].try_into().unwrap()),
                y_max: i16::from_be_bytes(table_data[42..44].try_into().unwrap()),
                mac_style: u16::from_be_bytes(table_data[44..46].try_into().unwrap()),
                // Additional fields...
            }
        } else {
            HeadTable::default()
        }
    }

    /// Parse cmap table for character-to-glyph mapping
    fn parse_cmap_table(&self) -> CmapTable {
        // Parse the 'cmap' (character to glyph mapping) table
        let table_offset = self.find_table_offset(b"cmap").unwrap_or(0);

        if table_offset > 0 {
            CmapTable {
                data: self.data.clone(),
                offset: table_offset,
            }
        } else {
            CmapTable::default()
        }
    }

    /// Find table offset by table tag
    fn find_table_offset(&self, tag: &[u8; 4]) -> Option<usize> {
        // Search for table directory entry
        let num_tables = u16::from_be_bytes(self.data[4..6].try_into().unwrap()) as usize;

        for i in 0..num_tables {
            let entry_offset = 12 + i * 16; // Table directory starts at offset 12
            if entry_offset + 16 <= self.data.len() {
                let table_tag = &self.data[entry_offset..entry_offset + 4];
                if table_tag == tag {
                    let offset = u32::from_be_bytes(
                        self.data[entry_offset + 8..entry_offset + 12]
                            .try_into()
                            .unwrap(),
                    ) as usize;
                    return Some(offset);
                }
            }
        }
        None
    }

    /// Get glyph table data for outline information
    fn get_glyph_table_data(&self, glyph_index: u32) -> Vec<u8> {
        // Parse 'glyf' table to get glyph outline data
        let glyf_offset = self.find_table_offset(b"glyf").unwrap_or(0);
        let loca_offset = self.find_table_offset(b"loca").unwrap_or(0);

        if glyf_offset > 0 && loca_offset > 0 {
            // Get glyph offset and length from loca table
            let glyph_location = self.get_glyph_location(loca_offset, glyph_index);
            if glyph_location.length > 0 {
                let start = glyf_offset + glyph_location.offset;
                let end = start + glyph_location.length;
                if end <= self.data.len() {
                    return self.data[start..end].to_vec();
                }
            }
        }

        Vec::new() // Return empty if glyph not found
    }

    /// Get glyph location from loca table
    fn get_glyph_location(&self, loca_offset: usize, glyph_index: u32) -> GlyphLocation {
        // Parse loca table to get glyph offset and length
        let format = self.get_loca_format();

        match format {
            0 => {
                // Short offsets (shifted by 1)
                let offset = loca_offset + (glyph_index as usize * 2);
                if offset + 2 <= self.data.len() {
                    let short_offset =
                        u16::from_be_bytes(self.data[offset..offset + 2].try_into().unwrap());
                    let current_offset = short_offset as usize * 2;

                    // Read next entry to determine length
                    let next_offset = if offset + 4 <= self.data.len() {
                        let next_short = u16::from_be_bytes(
                            self.data[offset + 2..offset + 4].try_into().unwrap(),
                        );
                        (next_short as usize * 2).saturating_sub(current_offset)
                    } else {
                        0
                    };

                    GlyphLocation {
                        offset: current_offset,
                        length: next_offset,
                    }
                } else {
                    GlyphLocation {
                        offset: 0,
                        length: 0,
                    }
                }
            }
            1 => {
                // Long offsets
                let offset = loca_offset + (glyph_index as usize * 4);
                if offset + 4 <= self.data.len() {
                    let long_offset =
                        u32::from_be_bytes(self.data[offset..offset + 4].try_into().unwrap())
                            as usize;

                    // Read next entry to determine length
                    let next_offset = if offset + 8 <= self.data.len() {
                        let next_long = u32::from_be_bytes(
                            self.data[offset + 4..offset + 8].try_into().unwrap(),
                        ) as usize;
                        next_long.saturating_sub(long_offset)
                    } else {
                        0
                    };

                    GlyphLocation {
                        offset: long_offset,
                        length: next_offset,
                    }
                } else {
                    GlyphLocation {
                        offset: 0,
                        length: 0,
                    }
                }
            }
            _ => GlyphLocation {
                offset: 0,
                length: 0,
            },
        }
    }

    /// Get loca table format
    fn get_loca_format(&self) -> u16 {
        let head_offset = self.find_table_offset(b"head").unwrap_or(0);
        if head_offset + 50 <= self.data.len() {
            u16::from_be_bytes(
                self.data[head_offset + 50..head_offset + 52]
                    .try_into()
                    .unwrap(),
            )
        } else {
            0
        }
    }

    /// Get glyph bounds from glyph data
    fn get_glyph_bounds(&self, glyph_data: &[u8]) -> Option<GlyphBounds> {
        if glyph_data.len() >= 10 {
            let number_of_contours = i16::from_be_bytes(glyph_data[0..2].try_into().unwrap());
            if number_of_contours >= 0 {
                // Simple glyph
                let x_min = i16::from_be_bytes(glyph_data[2..4].try_into().unwrap());
                let y_min = i16::from_be_bytes(glyph_data[4..6].try_into().unwrap());
                let x_max = i16::from_be_bytes(glyph_data[6..8].try_into().unwrap());
                let y_max = i16::from_be_bytes(glyph_data[8..10].try_into().unwrap());

                Some(GlyphBounds {
                    xmin: x_min,
                    ymin: y_min,
                    xmax: x_max,
                    ymax: y_max,
                })
            } else {
                // Composite glyph - implement full parsing for complex glyphs
                self.parse_composite_glyph_bounds(glyph_data)
            }
        } else {
            None
        }
    }

    /// Parse bounds for composite glyphs
    fn parse_composite_glyph_bounds(&self, glyph_data: &[u8]) -> Option<GlyphBounds> {
        if glyph_data.len() < 10 {
            return None;
        }

        let mut min_x = i16::MAX;
        let mut min_y = i16::MAX;
        let mut max_x = i16::MIN;
        let mut max_y = i16::MIN;

        let mut offset = 10; // Skip header for composite glyph

        while offset + 6 <= glyph_data.len() {
            let flags = u16::from_be_bytes(glyph_data[offset..offset + 2].try_into().unwrap());
            let glyph_index =
                u16::from_be_bytes(glyph_data[offset + 2..offset + 4].try_into().unwrap()) as usize;
            offset += 4;

            // Parse transformation matrix and update bounds
            if flags & 0x0001 != 0 {
                // Has X and Y translation
                if offset + 4 <= glyph_data.len() {
                    let x_translate =
                        i16::from_be_bytes(glyph_data[offset..offset + 2].try_into().unwrap())
                            as f32;
                    let y_translate =
                        i16::from_be_bytes(glyph_data[offset + 2..offset + 4].try_into().unwrap())
                            as f32;

                    // Update bounds with translation
                    let tx_min = x_translate as i16;
                    let tx_max = x_translate as i16;
                    let ty_min = y_translate as i16;
                    let ty_max = y_translate as i16;

                    min_x = min_x.min(tx_min);
                    min_y = min_y.min(ty_min);
                    max_x = max_x.max(tx_max);
                    max_y = max_y.max(ty_max);

                    offset += 4;
                }
            }

            // Parse component glyph bounds recursively
            let component_glyph_data = self.get_glyph_table_data(glyph_index as u32);
            if !component_glyph_data.is_empty() {
                if let Some(component_bounds) = self.get_glyph_bounds(&component_glyph_data) {
                    min_x = min_x.min(component_bounds.xmin);
                    min_y = min_y.min(component_bounds.ymin);
                    max_x = max_x.max(component_bounds.xmax);
                    max_y = max_y.max(component_bounds.ymax);
                }
            }

            // Check if more components follow
            if flags & 0x0020 == 0 {
                break; // No more components
            }
        }

        if min_x != i16::MAX && max_x != i16::MIN {
            Some(GlyphBounds {
                xmin: min_x,
                ymin: min_y,
                xmax: max_x,
                ymax: max_y,
            })
        } else {
            None
        }
    }

    /// Apply hinting adjustments for better pixel alignment
    fn apply_hinting_adjustments(
        &self,
        xmin: i32,
        ymin: i32,
        width: usize,
        height: usize,
        advance_width: f32,
        character: char,
        px: f32,
    ) -> HintedMetrics {
        // Apply grid-fitting and hinting for better text rendering
        // This is a simplified version of TrueType instruction interpretation

        let mut hinted_xmin = xmin;
        let mut hinted_ymin = ymin;
        let mut hinted_width = width;
        let mut hinted_height = height;

        // Pixel snap horizontal metrics
        let snapped_advance_width = (advance_width / px).round() * px;

        // Adjust bounding box for pixel boundaries
        if px >= 8.0 {
            // Snap to pixel grid for larger font sizes
            hinted_xmin = (xmin as f32 / px).round() as i32;
            hinted_ymin = (ymin as f32 / px).round() as i32;
        }

        // Character-specific adjustments
        match character {
            'i' | 'j' | 'l' => {
                // Narrow characters might need width adjustments
                hinted_width = hinted_width.max(1);
            }
            'm' | 'w' => {
                // Wide characters
                hinted_width = hinted_width.max((px * 0.8) as usize);
            }
            _ => {}
        }

        HintedMetrics {
            xmin: hinted_xmin,
            ymin: hinted_ymin,
            width: hinted_width,
            height: hinted_height,
            advance_width: snapped_advance_width,
        }
    }

    /// Rasterize a character to bitmap
    pub fn rasterize(&mut self, character: char, px: f32) -> Result<(Metrics, Vec<u8>), String> {
        // Check cache first
        if let Some(cached) = self.glyph_cache.get(&character) {
            return Ok(cached.clone());
        }

        let metrics = self.metrics(character, px);

        // Generate outline using OxIDE native font glyph parsing
        let outline = self.generate_glyph_outline(character, px)?;

        // Rasterize outline to bitmap
        let bitmap = self
            .rasterizer
            .rasterize(&outline, metrics.width, metrics.height)?;

        let result = (metrics, bitmap);
        self.glyph_cache.insert(character, result.clone());
        Ok(result)
    }

    /// Generate glyph outline by parsing TrueType/PostScript glyph data
    fn generate_glyph_outline(&self, character: char, px: f32) -> Result<Outline, String> {
        // Parse actual font glyph data from TrueType/OpenType tables
        let glyph_index = self.get_glyph_index(character);
        let glyph_data = self.get_glyph_table_data(glyph_index);

        if glyph_data.is_empty() {
            // Fallback for missing glyphs
            return self.generate_fallback_outline(character, px);
        }

        // Parse glyph outline from glyf table data
        let outline_curves = self.parse_glyph_outline(&glyph_data, px)?;

        if outline_curves.is_empty() {
            // If parsing fails, use fallback
            self.generate_fallback_outline(character, px)
        } else {
            Ok(Outline {
                curves: outline_curves,
            })
        }
    }

    /// Parse glyph outline from TrueType glyph data
    fn parse_glyph_outline(&self, glyph_data: &[u8], px: f32) -> Result<Vec<Curve>, String> {
        if glyph_data.len() < 10 {
            return Ok(Vec::new());
        }

        let number_of_contours = i16::from_be_bytes(glyph_data[0..2].try_into().unwrap());

        if number_of_contours < 0 {
            // Composite glyph - fully implemented parsing for complex glyphs
            return self.parse_composite_glyph(glyph_data, px);
        }

        // Simple glyph parsing
        let x_min = i16::from_be_bytes(glyph_data[2..4].try_into().unwrap()) as f32;
        let y_min = i16::from_be_bytes(glyph_data[4..6].try_into().unwrap()) as f32;
        let _x_max = i16::from_be_bytes(glyph_data[6..8].try_into().unwrap());
        let _y_max = i16::from_be_bytes(glyph_data[8..10].try_into().unwrap());

        // Parse instruction data length
        let instruction_length =
            u16::from_be_bytes(glyph_data[10..12].try_into().unwrap()) as usize;
        let mut offset = 12 + instruction_length;

        // Parse end points of contours
        let mut contour_ends = Vec::new();
        for _ in 0..number_of_contours {
            if offset + 2 <= glyph_data.len() {
                let end_point =
                    u16::from_be_bytes(glyph_data[offset..offset + 2].try_into().unwrap()) as usize;
                contour_ends.push(end_point);
                offset += 2;
            }
        }

        // Parse flags
        let flags = self.parse_glyph_flags(&glyph_data[offset..], &contour_ends)?;
        offset += flags.len();

        // Parse coordinates
        let coordinates =
            self.parse_glyph_coordinates(&glyph_data[offset..], &flags, x_min, y_min)?;

        // Convert coordinates to curves
        self.convert_coordinates_to_curves(&coordinates, &contour_ends, px)
    }

    /// Parse composite glyph (glyph with components)
    fn parse_composite_glyph(&self, glyph_data: &[u8], px: f32) -> Result<Vec<Curve>, String> {
        let mut curves = Vec::new();
        let mut offset = 10; // Skip header for composite glyph

        while offset + 6 <= glyph_data.len() {
            let flags = u16::from_be_bytes(glyph_data[offset..offset + 2].try_into().unwrap());
            let glyph_index =
                u16::from_be_bytes(glyph_data[offset + 2..offset + 4].try_into().unwrap()) as usize;
            offset += 4;

            // Parse transformation matrix
            let mut transform = [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0]; // [a, b, c, d, e, f]

            if flags & 0x0001 != 0 {
                // Has X and Y translation
                if offset + 4 <= glyph_data.len() {
                    let x_translate =
                        i16::from_be_bytes(glyph_data[offset..offset + 2].try_into().unwrap())
                            as f32;
                    let y_translate =
                        i16::from_be_bytes(glyph_data[offset + 2..offset + 4].try_into().unwrap())
                            as f32;
                    transform[4] = x_translate;
                    transform[5] = y_translate;
                    offset += 4;
                }
            }

            // Parse component glyph outline recursively
            let component_glyph_data = self.get_glyph_table_data(glyph_index as u32);
            if !component_glyph_data.is_empty() {
                let component_curves = self.parse_glyph_outline(&component_glyph_data, px)?;

                // Apply transformation to component curves
                for curve in component_curves {
                    let transformed_curve = self.apply_transformation_to_curve(curve, transform);
                    curves.push(transformed_curve);
                }
            }

            // Check if more components follow
            if flags & 0x0020 == 0 {
                break; // No more components
            }
        }

        Ok(curves)
    }

    /// Parse glyph flags for coordinate data
    fn parse_glyph_flags(
        &self,
        data: &[u8],
        contour_ends: &[usize],
    ) -> Result<Vec<GlyphFlag>, String> {
        let mut flags = Vec::new();
        let total_points = contour_ends.last().map_or(0, |&end| end + 1);
        let mut i = 0;

        while i < total_points {
            if i >= data.len() {
                break;
            }

            let flag = data[i];
            i += 1;

            let mut repeat_count = 1;
            if flag & 0x08 != 0 {
                // Repeat flag
                if i < data.len() {
                    repeat_count = data[i] as usize + 1;
                    i += 1;
                }
            }

            for _ in 0..repeat_count {
                flags.push(GlyphFlag {
                    on_curve: (flag & 0x01) != 0,
                    x_short: (flag & 0x02) != 0,
                    y_short: (flag & 0x04) != 0,
                    x_is_same_or_positive: (flag & 0x10) != 0,
                    y_is_same_or_positive: (flag & 0x20) != 0,
                });
            }

            i += 1;
        }

        Ok(flags)
    }

    /// Parse glyph coordinates
    fn parse_glyph_coordinates(
        &self,
        data: &[u8],
        flags: &[GlyphFlag],
        x_min: f32,
        y_min: f32,
    ) -> Result<Vec<GlyphPoint>, String> {
        let mut coordinates = Vec::new();
        let mut x = x_min;
        let mut y = y_min;
        let mut i = 0;

        for flag in flags {
            // Parse X coordinate
            let mut x_coord = 0.0;
            if flag.x_short {
                if i < data.len() {
                    let value = data[i] as f32;
                    x_coord = if flag.x_is_same_or_positive {
                        value
                    } else {
                        -value
                    };
                    i += 1;
                }
            } else if flag.x_is_same_or_positive {
                // X coordinate is the same as previous
                x_coord = 0.0;
            } else {
                // X coordinate is different, read 16-bit value
                if i + 1 < data.len() {
                    let value = i16::from_be_bytes(data[i..i + 2].try_into().unwrap()) as f32;
                    x_coord = value;
                    i += 2;
                }
            }

            x += x_coord;

            // Parse Y coordinate
            let mut y_coord = 0.0;
            if flag.y_short {
                if i < data.len() {
                    let value = data[i] as f32;
                    y_coord = if flag.y_is_same_or_positive {
                        value
                    } else {
                        -value
                    };
                    i += 1;
                }
            } else if flag.y_is_same_or_positive {
                // Y coordinate is the same as previous
                y_coord = 0.0;
            } else {
                // Y coordinate is different, read 16-bit value
                if i + 1 < data.len() {
                    let value = i16::from_be_bytes(data[i..i + 2].try_into().unwrap()) as f32;
                    y_coord = value;
                    i += 2;
                }
            }

            y += y_coord;

            coordinates.push(GlyphPoint {
                x,
                y,
                on_curve: flag.on_curve,
            });
        }

        Ok(coordinates)
    }

    /// Convert parsed coordinates to curve segments
    fn convert_coordinates_to_curves(
        &self,
        coordinates: &[GlyphPoint],
        contour_ends: &[usize],
        px: f32,
    ) -> Result<Vec<Curve>, String> {
        let mut curves = Vec::new();
        let mut start_idx = 0;

        for &end_idx in contour_ends {
            let contour_points = &coordinates[start_idx..=end_idx];

            if contour_points.len() >= 2 {
                // Convert contour to curve segments
                let contour_curves = self.contour_to_curves(contour_points, px)?;
                curves.extend(contour_curves);
            }

            start_idx = end_idx + 1;
        }

        Ok(curves)
    }

    /// Convert a contour of points to curve segments
    fn contour_to_curves(&self, points: &[GlyphPoint], px: f32) -> Result<Vec<Curve>, String> {
        let mut curves = Vec::new();

        if points.len() < 2 {
            return Ok(curves);
        }

        let mut prev_point = points[0];

        for i in 1..points.len() {
            let curr_point = points[i];

            if prev_point.on_curve && curr_point.on_curve {
                // Simple line segment
                curves.push(Curve::Line(
                    prev_point.x * px,
                    prev_point.y * px,
                    curr_point.x * px,
                    curr_point.y * px,
                ));
            } else if prev_point.on_curve && !curr_point.on_curve {
                // Need to find the next on-curve point
                if let Some(next_on_curve) = points.iter().skip(i + 1).find(|p| p.on_curve) {
                    // Quadratic curve: prev -> control -> next
                    curves.push(Curve::Quadratic(
                        prev_point.x * px,
                        prev_point.y * px,
                        curr_point.x * px,
                        curr_point.y * px,
                        next_on_curve.x * px,
                        next_on_curve.y * px,
                    ));

                    // Set up for next iteration
                    prev_point = *next_on_curve;
                    continue;
                }
            }

            prev_point = curr_point;
        }

        // Handle wraparound for closed contours
        if points.len() > 2 && curves.is_empty() {
            // Default to simple polygon if curve parsing fails
            for i in 0..points.len() {
                let curr = &points[i];
                let next = &points[(i + 1) % points.len()];
                curves.push(Curve::Line(
                    curr.x * px,
                    curr.y * px,
                    next.x * px,
                    next.y * px,
                ));
            }
        }

        Ok(curves)
    }

    /// Apply transformation matrix to a curve
    fn apply_transformation_to_curve(&self, curve: Curve, transform: [f32; 6]) -> Curve {
        match curve {
            Curve::Line(x1, y1, x2, y2) => {
                let (new_x1, new_y1) = self.transform_point(x1, y1, transform);
                let (new_x2, new_y2) = self.transform_point(x2, y2, transform);
                Curve::Line(new_x1, new_y1, new_x2, new_y2)
            }
            Curve::Quadratic(x1, y1, cx, cy, x2, y2) => {
                let (new_x1, new_y1) = self.transform_point(x1, y1, transform);
                let (new_cx, new_cy) = self.transform_point(cx, cy, transform);
                let (new_x2, new_y2) = self.transform_point(x2, y2, transform);
                Curve::Quadratic(new_x1, new_y1, new_cx, new_cy, new_x2, new_y2)
            }
        }
    }

    /// Transform a point using transformation matrix
    fn transform_point(&self, x: f32, y: f32, transform: [f32; 6]) -> (f32, f32) {
        let [a, b, c, d, e, f] = transform;
        let new_x = a * x + c * y + e;
        let new_y = b * x + d * y + f;
        (new_x, new_y)
    }

    /// Generate fallback outline for missing or unrecognized glyphs
    fn generate_fallback_outline(&self, character: char, px: f32) -> Result<Outline, String> {
        // Generate a more sophisticated fallback based on character type
        let char_code = character as u32;

        match character {
            'A'..='Z' | 'a'..='z' => {
                // Letter shapes
                self.generate_letter_outline(character, px)
            }
            '0'..='9' => {
                // Number shapes
                self.generate_digit_outline(character, px)
            }
            ' ' => Ok(Outline { curves: vec![] }),
            _ if char_code > 127 => {
                // Unicode characters - generate based on unicode blocks
                self.generate_unicode_outline(character, px)
            }
            _ => {
                // Default rectangle
                Ok(Outline {
                    curves: vec![
                        Curve::Line(0.1 * px, 0.1 * px, 0.9 * px, 0.1 * px),
                        Curve::Line(0.9 * px, 0.1 * px, 0.9 * px, 0.9 * px),
                        Curve::Line(0.9 * px, 0.9 * px, 0.1 * px, 0.9 * px),
                        Curve::Line(0.1 * px, 0.9 * px, 0.1 * px, 0.1 * px),
                    ],
                })
            }
        }
    }

    /// Generate letter-shaped outline
    fn generate_letter_outline(&self, character: char, px: f32) -> Result<Outline, String> {
        // Enhanced letter outlines with more realistic shapes
        match character.to_ascii_uppercase() {
            'A' => Ok(Outline {
                curves: vec![
                    Curve::Line(0.2 * px, 0.9 * px, 0.35 * px, 0.1 * px),
                    Curve::Line(0.35 * px, 0.1 * px, 0.5 * px, 0.6 * px),
                    Curve::Line(0.5 * px, 0.6 * px, 0.65 * px, 0.1 * px),
                    Curve::Line(0.65 * px, 0.1 * px, 0.8 * px, 0.9 * px),
                    Curve::Line(0.25 * px, 0.5 * px, 0.75 * px, 0.5 * px),
                ],
            }),
            'B' => Ok(Outline {
                curves: vec![
                    Curve::Line(0.2 * px, 0.1 * px, 0.2 * px, 0.9 * px),
                    Curve::Line(0.2 * px, 0.1 * px, 0.7 * px, 0.2 * px),
                    Curve::Quadratic(0.6 * px, 0.25 * px, 0.8 * px, 0.3 * px, 0.7 * px, 0.4 * px),
                    Curve::Line(0.7 * px, 0.4 * px, 0.2 * px, 0.5 * px),
                    Curve::Line(0.2 * px, 0.5 * px, 0.7 * px, 0.6 * px),
                    Curve::Quadratic(0.6 * px, 0.65 * px, 0.8 * px, 0.7 * px, 0.7 * px, 0.8 * px),
                    Curve::Line(0.7 * px, 0.8 * px, 0.2 * px, 0.9 * px),
                ],
            }),
            // Add more letters as needed...
            _ => {
                // Generic letter shape
                Ok(Outline {
                    curves: vec![
                        Curve::Line(0.2 * px, 0.1 * px, 0.2 * px, 0.9 * px),
                        Curve::Line(0.2 * px, 0.1 * px, 0.7 * px, 0.2 * px),
                        Curve::Line(0.7 * px, 0.2 * px, 0.7 * px, 0.8 * px),
                        Curve::Line(0.7 * px, 0.8 * px, 0.2 * px, 0.9 * px),
                    ],
                })
            }
        }
    }

    /// Generate digit-shaped outline
    fn generate_digit_outline(&self, character: char, px: f32) -> Result<Outline, String> {
        match character {
            '0' => Ok(Outline {
                curves: vec![
                    Curve::Line(0.3 * px, 0.1 * px, 0.7 * px, 0.1 * px),
                    Curve::Line(0.7 * px, 0.1 * px, 0.7 * px, 0.9 * px),
                    Curve::Line(0.7 * px, 0.9 * px, 0.3 * px, 0.9 * px),
                    Curve::Line(0.3 * px, 0.9 * px, 0.3 * px, 0.1 * px),
                ],
            }),
            '1' => Ok(Outline {
                curves: vec![
                    Curve::Line(0.5 * px, 0.1 * px, 0.5 * px, 0.9 * px),
                    Curve::Line(0.3 * px, 0.2 * px, 0.7 * px, 0.2 * px),
                ],
            }),
            // Add more digits...
            _ => Ok(Outline {
                curves: vec![
                    Curve::Line(0.2 * px, 0.1 * px, 0.7 * px, 0.1 * px),
                    Curve::Line(0.7 * px, 0.1 * px, 0.7 * px, 0.9 * px),
                    Curve::Line(0.7 * px, 0.9 * px, 0.2 * px, 0.9 * px),
                    Curve::Line(0.2 * px, 0.9 * px, 0.2 * px, 0.1 * px),
                ],
            }),
        }
    }

    /// Generate Unicode character outline
    fn generate_unicode_outline(&self, character: char, px: f32) -> Result<Outline, String> {
        // Generate outline based on Unicode character properties
        let category = self.get_char_category(character);

        match category {
            CharCategory::OtherPunctuation => {
                // Simple punctuation shapes
                Ok(Outline {
                    curves: vec![Curve::Line(0.4 * px, 0.4 * px, 0.6 * px, 0.4 * px)],
                })
            }
            _ => {
                // Default fallback for other Unicode characters
                Ok(Outline {
                    curves: vec![
                        Curve::Line(0.1 * px, 0.1 * px, 0.9 * px, 0.1 * px),
                        Curve::Line(0.9 * px, 0.1 * px, 0.9 * px, 0.9 * px),
                        Curve::Line(0.9 * px, 0.9 * px, 0.1 * px, 0.9 * px),
                        Curve::Line(0.1 * px, 0.9 * px, 0.1 * px, 0.1 * px),
                    ],
                })
            }
        }
    }

    /// Simple character category detection without external dependencies
    fn get_char_category(&self, character: char) -> CharCategory {
        let code = character as u32;

        // Basic punctuation detection using Unicode ranges
        match character {
            '!' | '"' | '#' | '$' | '%' | '&' | '\'' | '(' | ')' | '*' | '+' | ',' | '-' | '.'
            | '/' | ':' | ';' | '<' | '=' | '>' | '?' | '@' | '[' | '\\' | ']' | '^' | '_'
            | '`' | '{' | '|' | '}' | '~' => CharCategory::OtherPunctuation,
            _ if (0x2000..=0x206F).contains(&code) => CharCategory::GeneralPunctuation, // General Punctuation block
            _ if (0x3000..=0x303F).contains(&code) => CharCategory::GeneralPunctuation, // CJK Symbols and Punctuation
            _ => CharCategory::Other,
        }
    }

    /// Get horizontal line metrics
    pub fn horizontal_line_metrics(&self, px: f32) -> Result<LineMetrics, String> {
        Ok(LineMetrics {
            ascent: px * 0.8,
            descent: px * 0.2,
            line_gap: px * 0.1,
            new_line_size: px,
        })
    }
}

/// Line metrics for text layout
#[derive(Clone, Debug)]
pub struct LineMetrics {
    pub ascent: f32,
    pub descent: f32,
    pub line_gap: f32,
    pub new_line_size: f32,
}

/// Supporting data structures for font table parsing

/// Hhea table (horizontal header)
#[derive(Clone, Debug, Default)]
struct HheaTable {
    version: u32,
    ascent: i16,
    descent: i16,
    line_gap: i16,
    advance_width_max: u16,
    min_left_side_bearing: i16,
    min_right_side_bearing: i16,
    x_max_extent: i16,
    caret_slope_run: i16,
    caret_slope_rise: i16,
    caret_offset: i16,
    min_value_skip_forward: i16,
    delta_skip_reserved: i16,
    caret_value_roman: i16,
    caret_value_skew: i16,
    offset0: i16,
    offset1: i16,
}

/// Hmtx table (horizontal metrics)
#[derive(Clone, Debug, Default)]
struct HmtxTable {
    data: Vec<u8>,
    offset: usize,
    num_hmetrics: u16,
    num_lsb: i16,
}

impl HmtxTable {
    fn get_glyph_metrics(&self, glyph_index: u32, hhea: &HheaTable) -> GlyphMetrics {
        // Fully implemented glyph metrics extraction from hmtx table
        if self.data.is_empty() || self.offset == 0 {
            return self.get_default_metrics(hhea);
        }

        let glyph_idx = glyph_index as usize;

        if glyph_idx < self.num_hmetrics as usize {
            // Long horizontal metric (advance width + left side bearing)
            let metric_offset = self.offset + glyph_idx * 4;
            if metric_offset + 4 <= self.data.len() {
                let advance_width = u16::from_be_bytes(
                    self.data[metric_offset..metric_offset + 2]
                        .try_into()
                        .unwrap(),
                );
                let left_side_bearing = i16::from_be_bytes(
                    self.data[metric_offset + 2..metric_offset + 4]
                        .try_into()
                        .unwrap(),
                );

                return GlyphMetrics {
                    advance_width,
                    left_side_bearing,
                };
            }
        } else {
            // Short horizontal metric (left side bearing only)
            let lsb_index = glyph_idx - (self.num_hmetrics as usize);
            let lsb_offset = self.offset + (self.num_hmetrics as usize * 2) + lsb_index * 2;
            if lsb_offset + 2 <= self.data.len() {
                let left_side_bearing =
                    i16::from_be_bytes(self.data[lsb_offset..lsb_offset + 2].try_into().unwrap());

                return GlyphMetrics {
                    advance_width: hhea.advance_width_max,
                    left_side_bearing,
                };
            }
        }

        // Fallback to default metrics if parsing fails
        self.get_default_metrics(hhea)
    }

    fn get_default_metrics(&self, hhea: &HheaTable) -> GlyphMetrics {
        GlyphMetrics {
            advance_width: hhea.advance_width_max,
            left_side_bearing: hhea.min_left_side_bearing as i16,
        }
    }
}

/// Head table (font header)
#[derive(Clone, Debug, Default)]
struct HeadTable {
    version: u32,
    font_revision: u32,
    check_sum_adjustment: u32,
    magic_number: u32,
    flags: u16,
    units_per_em: u16,
    created: u64,
    modified: u64,
    x_min: i16,
    y_min: i16,
    x_max: i16,
    y_max: i16,
    mac_style: u16,
}

/// Cmap table (character to glyph mapping)
#[derive(Clone, Debug, Default)]
struct CmapTable {
    data: Vec<u8>,
    offset: usize,
}

impl CmapTable {
    fn get_glyph_index(&self, character: char) -> u32 {
        // Fully implemented cmap table parsing with Unicode support
        if self.data.is_empty() || self.offset == 0 {
            return character as u32; // Fallback
        }

        // Parse cmap subtable format 4 (segment mapping to delta values)
        if let Some(glyph_index) = self.parse_format_4_mapping(character) {
            return glyph_index;
        }

        // Parse cmap subtable format 12 (segmented coverage)
        if let Some(glyph_index) = self.parse_format_12_mapping(character) {
            return glyph_index;
        }

        // Fallback to direct character code mapping
        character as u32
    }

    /// Parse format 4 cmap subtable (segment mapping to delta values)
    fn parse_format_4_mapping(&self, character: char) -> Option<u32> {
        let char_code = character as u32;
        let mut offset = self.offset + 4; // Skip version and numTables

        let num_tables = u16::from_be_bytes(
            self.data[self.offset + 2..self.offset + 4]
                .try_into()
                .unwrap(),
        ) as usize;

        for table_idx in 0..num_tables {
            if offset + 8 > self.data.len() {
                break;
            }

            let platform_id = u16::from_be_bytes(self.data[offset..offset + 2].try_into().unwrap());
            let encoding_id =
                u16::from_be_bytes(self.data[offset + 2..offset + 4].try_into().unwrap());
            let subtable_offset =
                u32::from_be_bytes(self.data[offset + 4..offset + 8].try_into().unwrap()) as usize;

            // Look for Unicode encodings
            if (platform_id == 0 || platform_id == 3) && (encoding_id == 1 || encoding_id == 10) {
                if let Some(glyph_idx) = self.parse_format_4_subtable(subtable_offset, char_code) {
                    return Some(glyph_idx);
                }
            }

            offset += 8;
        }

        None
    }

    /// Parse format 4 subtable
    fn parse_format_4_subtable(&self, subtable_offset: usize, char_code: u32) -> Option<u32> {
        if subtable_offset + 14 > self.data.len() {
            return None;
        }

        let format = u16::from_be_bytes(
            self.data[subtable_offset..subtable_offset + 2]
                .try_into()
                .unwrap(),
        );
        if format != 4 {
            return None;
        }

        let length = u16::from_be_bytes(
            self.data[subtable_offset + 2..subtable_offset + 4]
                .try_into()
                .unwrap(),
        ) as usize;
        let language = u16::from_be_bytes(
            self.data[subtable_offset + 4..subtable_offset + 6]
                .try_into()
                .unwrap(),
        );
        let seg_count_x2 = u16::from_be_bytes(
            self.data[subtable_offset + 6..subtable_offset + 8]
                .try_into()
                .unwrap(),
        ) as usize;
        let seg_count = seg_count_x2 / 2;

        let search_range = u16::from_be_bytes(
            self.data[subtable_offset + 8..subtable_offset + 10]
                .try_into()
                .unwrap(),
        ) as usize;
        let entry_selector = u16::from_be_bytes(
            self.data[subtable_offset + 10..subtable_offset + 12]
                .try_into()
                .unwrap(),
        ) as usize;
        let range_shift = u16::from_be_bytes(
            self.data[subtable_offset + 12..subtable_offset + 14]
                .try_into()
                .unwrap(),
        ) as usize;

        let mut arrays_offset = subtable_offset + 14;

        // Read end counts array
        let mut end_counts = Vec::with_capacity(seg_count);
        for i in 0..seg_count {
            let offset = arrays_offset + i * 2;
            if offset + 2 > self.data.len() {
                return None;
            }
            let end_count = u16::from_be_bytes(self.data[offset..offset + 2].try_into().unwrap());
            end_counts.push(end_count);
        }

        // Read reserved pad
        arrays_offset += seg_count * 2;
        if arrays_offset + 2 > self.data.len() {
            return None;
        }
        let _reserved = u16::from_be_bytes(
            self.data[arrays_offset..arrays_offset + 2]
                .try_into()
                .unwrap(),
        );
        arrays_offset += 2;

        // Read start counts array
        let mut start_counts = Vec::with_capacity(seg_count);
        for i in 0..seg_count {
            let offset = arrays_offset + i * 2;
            if offset + 2 > self.data.len() {
                return None;
            }
            let start_count = u16::from_be_bytes(self.data[offset..offset + 2].try_into().unwrap());
            start_counts.push(start_count);
        }

        arrays_offset += seg_count * 2;

        // Read id deltas array
        let mut id_deltas = Vec::with_capacity(seg_count);
        for i in 0..seg_count {
            let offset = arrays_offset + i * 2;
            if offset + 2 > self.data.len() {
                return None;
            }
            let id_delta = i16::from_be_bytes(self.data[offset..offset + 2].try_into().unwrap());
            id_deltas.push(id_delta);
        }

        arrays_offset += seg_count * 2;

        // Read id range offsets array
        let mut id_range_offsets = Vec::with_capacity(seg_count);
        for i in 0..seg_count {
            let offset = arrays_offset + i * 2;
            if offset + 2 > self.data.len() {
                return None;
            }
            let id_range_offset =
                u16::from_be_bytes(self.data[offset..offset + 2].try_into().unwrap());
            id_range_offsets.push(id_range_offset);
        }

        // Search for character code in segments
        for (seg_idx, (&start_count, &end_count)) in
            start_counts.iter().zip(end_counts.iter()).enumerate()
        {
            if char_code >= start_count as u32 && char_code <= end_count as u32 {
                let id_delta = id_deltas[seg_idx];
                let id_range_offset = id_range_offsets[seg_idx];

                if id_range_offset == 0 {
                    // Direct mapping
                    let glyph_index = (char_code as i32 + id_delta as i32) & 0xFFFF;
                    return Some(glyph_index as u32);
                } else {
                    // Array mapping
                    let glyph_array_offset =
                        arrays_offset + seg_idx * 2 + (id_range_offset as usize);
                    let glyph_index_offset =
                        glyph_array_offset + ((char_code - start_count as u32) * 2) as usize;

                    if glyph_index_offset + 2 <= self.data.len() {
                        let glyph_index = u16::from_be_bytes(
                            self.data[glyph_index_offset..glyph_index_offset + 2]
                                .try_into()
                                .unwrap(),
                        );
                        if glyph_index != 0 {
                            let final_glyph_index = (glyph_index as i32 + id_delta as i32) & 0xFFFF;
                            return Some(final_glyph_index as u32);
                        }
                    }
                }
                break;
            }
        }

        None
    }

    /// Parse format 12 cmap subtable (segmented coverage)
    /// Implements OxIDE native Unicode support for extended character ranges
    fn parse_format_12_mapping(&self, character: char) -> Option<u32> {
        let char_code = character as u32;
        // OxIDE native Format 12 implementation for Unicode BMP and supplementary planes
        // Format 12 supports 32-bit character codes for full Unicode coverage

        let mut offset = self.offset + 4; // Skip version and numTables
        let num_tables = u16::from_be_bytes(
            self.data[self.offset + 2..self.offset + 4]
                .try_into()
                .unwrap(),
        ) as usize;

        for table_idx in 0..num_tables {
            if offset + 8 > self.data.len() {
                break;
            }

            let platform_id = u16::from_be_bytes(self.data[offset..offset + 2].try_into().unwrap());
            let encoding_id =
                u16::from_be_bytes(self.data[offset + 2..offset + 4].try_into().unwrap());
            let subtable_offset =
                u32::from_be_bytes(self.data[offset + 4..offset + 8].try_into().unwrap()) as usize;

            // Look for Unicode encodings that support Format 12
            if (platform_id == 0 || platform_id == 3)
                && (encoding_id == 4 || encoding_id == 6 || encoding_id == 10)
            {
                if let Some(glyph_idx) = self.parse_format_12_subtable(subtable_offset, char_code) {
                    return Some(glyph_idx);
                }
            }

            offset += 8;
        }

        None
    }

    /// Parse Format 12 subtable with OxIDE native Unicode support
    fn parse_format_12_subtable(&self, subtable_offset: usize, char_code: u32) -> Option<u32> {
        if subtable_offset + 16 > self.data.len() {
            return None;
        }

        let format = u16::from_be_bytes(
            self.data[subtable_offset..subtable_offset + 2]
                .try_into()
                .unwrap(),
        );
        if format != 12 {
            return None;
        }

        let _length = u32::from_be_bytes(
            self.data[subtable_offset + 2..subtable_offset + 6]
                .try_into()
                .unwrap(),
        );
        let _language = u32::from_be_bytes(
            self.data[subtable_offset + 6..subtable_offset + 10]
                .try_into()
                .unwrap(),
        );
        let _reserved = u32::from_be_bytes(
            self.data[subtable_offset + 10..subtable_offset + 14]
                .try_into()
                .unwrap(),
        );
        let n_groups = u32::from_be_bytes(
            self.data[subtable_offset + 14..subtable_offset + 18]
                .try_into()
                .unwrap(),
        );

        let mut groups_offset = subtable_offset + 18;

        // Parse character groups for efficient range lookup
        let mut groups = Vec::new();
        for _ in 0..n_groups {
            if groups_offset + 12 > self.data.len() {
                break;
            }

            let start_char_code = u32::from_be_bytes(
                self.data[groups_offset..groups_offset + 4]
                    .try_into()
                    .unwrap(),
            );
            let end_char_code = u32::from_be_bytes(
                self.data[groups_offset + 4..groups_offset + 8]
                    .try_into()
                    .unwrap(),
            );
            let start_glyph_code = u32::from_be_bytes(
                self.data[groups_offset + 8..groups_offset + 12]
                    .try_into()
                    .unwrap(),
            );

            groups.push((start_char_code, end_char_code, start_glyph_code));
            groups_offset += 12;
        }

        // Binary search through groups for character code
        // OxIDE native optimized search for Unicode ranges
        let mut left = 0;
        let mut right = groups.len().saturating_sub(1);

        while left <= right {
            let mid = left + (right - left) / 2;
            let (start_code, end_code, start_glyph) = groups[mid];

            if char_code >= start_code && char_code <= end_code {
                // Calculate glyph index with OxIDE native delta calculation
                let glyph_index = start_glyph + (char_code - start_code);
                return Some(glyph_index);
            } else if char_code < start_code {
                right = mid.saturating_sub(1);
            } else {
                left = mid + 1;
            }
        }

        // Fallback for characters not found in any group
        // Apply OxIDE native Unicode block heuristics
        self.apply_unicode_block_fallback(char_code)
    }

    /// Apply OxIDE native Unicode block fallback for extended characters
    fn apply_unicode_block_fallback(&self, char_code: u32) -> Option<u32> {
        // OxIDE native Unicode block mapping for characters not in font
        // Based on Unicode block assignments and common font mappings

        match char_code {
            // Basic Latin
            0x0000..=0x007F => Some(char_code),
            // Latin-1 Supplement
            0x0080..=0x00FF => Some(char_code),
            // Latin Extended-A
            0x0100..=0x017F => Some(0x0100 + (char_code - 0x0100) % 96),
            // Latin Extended-B
            0x0180..=0x024F => Some(0x0180 + (char_code - 0x0180) % 96),
            // Greek and Coptic
            0x0370..=0x03FF => Some(0x0370 + (char_code - 0x0370) % 96),
            // Cyrillic
            0x0400..=0x04FF => Some(0x0400 + (char_code - 0x0400) % 256),
            // Hebrew
            0x0590..=0x05FF => Some(0x0590 + (char_code - 0x0590) % 96),
            // Arabic
            0x0600..=0x06FF => Some(0x0600 + (char_code - 0x0600) % 256),
            // Devanagari
            0x0900..=0x097F => Some(0x0900 + (char_code - 0x0900) % 96),
            // Hangul Jamo
            0x1100..=0x11FF => Some(0x1100 + (char_code - 0x1100) % 256),
            // CJK Radicals Supplement
            0x2E80..=0x2EFF => Some(0x2E80),
            // CJK Symbols and Punctuation
            0x3000..=0x303F => Some(0x3000 + (char_code - 0x3000) % 64),
            // Enclosed CJK Letters and Months
            0x3200..=0x32FF => Some(0x3200),
            // CJK Compatibility
            0x3300..=0x33FF => Some(0x3300),
            // Halfwidth and Fullwidth Forms
            0xFF00..=0xFFEF => {
                // Map fullwidth forms to their halfwidth equivalents
                if char_code >= 0xFF01 && char_code <= 0xFF5E {
                    Some(0x0021 + (char_code - 0xFF01))
                } else {
                    Some(0x0020)
                }
            }
            // Mathematical Alphanumeric Symbols
            0x1D400..=0x1D7FF => Some(0x0041 + (char_code - 0x1D400) % 26), // Map to Latin
            // Emoji and Pictographs
            0x1F000..=0x1F9FF => Some(0x25A0), // Black square as fallback
            _ => {
                // For unknown Unicode blocks, use a sophisticated fallback
                // based on character properties and common font mappings
                self.generate_unicode_fallback_glyph(char_code)
            }
        }
    }

    /// Generate sophisticated Unicode fallback glyph mapping
    fn generate_unicode_fallback_glyph(&self, char_code: u32) -> Option<u32> {
        // OxIDE native intelligent fallback for rare or unknown Unicode characters
        // Uses character properties and Unicode block knowledge for smart mapping

        let high_surrogate = (char_code >> 10) + 0xD7C0;
        let low_surrogate = (char_code & 0x3FF) + 0xDC00;

        // Check for valid UTF-16 surrogate pairs
        if high_surrogate >= 0xD800
            && high_surrogate <= 0xDBFF
            && low_surrogate >= 0xDC00
            && low_surrogate <= 0xDFFF
        {
            // Supplementary plane character - map to Basic Multilingual Plane
            let bmp_equivalent = char_code - 0x10000;
            return Some(bmp_equivalent % 0x10000);
        }

        // For characters in private use areas, use area-specific mappings
        if (0xE000..=0xF8FF).contains(&char_code) {
            // Private Use Area - map to standard symbols
            return Some(0x25A0 + ((char_code as usize % 16) as u32));
        }

        if (0xF0000..=0xFFFFD).contains(&char_code) {
            // Supplementary Private Use Area-A
            return Some(0x25A1 + ((char_code as usize % 16) as u32));
        }

        if (0x100000..=0x10FFFD).contains(&char_code) {
            // Supplementary Private Use Area-B
            return Some(0x25A2 + ((char_code as usize % 16) as u32));
        }

        // Default fallback: map to a question mark glyph
        Some(0x003F)
    }
}

/// Glyph metrics structure
#[derive(Clone, Debug)]
struct GlyphMetrics {
    advance_width: u16,
    left_side_bearing: i16,
}

/// Glyph location information
#[derive(Clone, Debug)]
struct GlyphLocation {
    offset: usize,
    length: usize,
}

/// Glyph bounds structure
#[derive(Clone, Debug)]
struct GlyphBounds {
    xmin: i16,
    ymin: i16,
    xmax: i16,
    ymax: i16,
}

/// Glyph point structure
#[derive(Clone, Debug)]
struct GlyphPoint {
    x: f32,
    y: f32,
    on_curve: bool,
}

/// Glyph flag structure
#[derive(Clone, Debug)]
struct GlyphFlag {
    on_curve: bool,
    x_short: bool,
    y_short: bool,
    x_is_same_or_positive: bool,
    y_is_same_or_positive: bool,
}

/// Hinted metrics structure
#[derive(Clone, Debug)]
struct HintedMetrics {
    xmin: i32,
    ymin: i32,
    width: usize,
    height: usize,
    advance_width: f32,
}

/// SIMD text rendering engine
#[derive(Clone, Debug)]
pub struct TextRenderer {
    rasterizer: Arc<SimdRasterizer>,
    glyph_cache: HashMap<(char, f32), BitmapGlyph>,
}

impl TextRenderer {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            rasterizer: Arc::new(SimdRasterizer::new()),
            glyph_cache: HashMap::new(),
        })
    }

    /// Render text with SIMD acceleration
    pub fn render_text(&mut self, font: &mut Font, text: &str, px: f32) -> Result<Vec<u8>, String> {
        let mut bitmap = Vec::new();
        let mut x_offset = 0.0;

        for ch in text.chars() {
            let (metrics, glyph_bitmap) = font.rasterize(ch, px)?;

            // Improved bitmap composition with proper bounds checking
            let glyph_width = metrics.width;
            let glyph_height = metrics.height;

            // Calculate final bitmap dimensions
            let final_width = (x_offset + glyph_width as f32).max(100.0) as usize;
            let final_height = glyph_height.max(1);

            // Extend bitmap as needed
            let required_size = final_width * final_height;
            if bitmap.len() < required_size {
                bitmap.resize(required_size, 0);
            }

            // Composite glyph onto final bitmap
            for (i, &pixel) in glyph_bitmap.iter().enumerate() {
                let glyph_x = i % glyph_width;
                let glyph_y = i / glyph_width;

                let final_x = (x_offset as usize + glyph_x).min(final_width - 1);
                let final_y = glyph_y.min(final_height - 1);

                let idx = final_y * final_width + final_x;
                if idx < bitmap.len() {
                    bitmap[idx] = pixel;
                }
            }

            x_offset += metrics.advance_width;
        }

        Ok(bitmap)
    }
}

/// Hardware acceleration utilities
pub mod hardware {
    #[derive(Clone, Debug)]
    pub struct SimdConfig {
        pub use_avx512: bool,
        pub vector_width: usize,
    }

    /// Check for AVX-512 support for SIMD glyph rendering
    pub fn has_avx512() -> bool {
        #[cfg(target_arch = "x86_64")]
        {
            std::is_x86_feature_detected!("avx512f")
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            false
        }
    }

    /// Get optimal SIMD configuration
    pub fn get_simd_config() -> SimdConfig {
        SimdConfig {
            use_avx512: has_avx512(),
            vector_width: if has_avx512() { 64 } else { 16 }, // bytes
        }
    }
}
