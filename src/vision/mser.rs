//! MSER (Maximally Stable Extremal Regions) implementation for text detection
//!
//! This module provides algorithms for detecting stable regions in images,
//! which is commonly used as a first step in text detection pipelines.

/// Text region detection result
#[derive(Debug, Clone)]
pub struct TextRegion {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub confidence: f32,
}

/// MSER (Maximally Stable Extremal Regions) for text detection
#[derive(Debug, Clone)]
pub struct MSERRegion {
    pub bounds: BoundingBox,
    pub pixels: Vec<(u32, u32)>,
    pub stability: f32,
}

/// Connected component for MSER algorithm
#[derive(Debug, Clone)]
pub struct ConnectedComponent {
    pub pixels: Vec<(u32, u32)>,
    pub bounds: BoundingBox,
}

/// Bounding box for regions
#[derive(Debug, Clone, Copy)]
pub struct BoundingBox {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// MSER Detector implementation
pub struct MSERDetector;

impl MSERDetector {
    /// Detect text regions in a grayscale image
    pub fn detect_text_regions(
        gray_frame: &[u8],
        width: u32,
        height: u32,
    ) -> Result<Vec<TextRegion>, String> {
        let mut regions = Vec::new();

        // Detect MSER regions (candidate text regions)
        let mser_regions = Self::detect_mser_regions(gray_frame, width, height)?;

        // Filter regions using geometric and texture features
        for region in mser_regions {
            if Self::is_text_region_valid(&region, gray_frame, width, height)? {
                let confidence =
                    Self::calculate_text_confidence(&region, gray_frame, width, height)?;

                if confidence > 0.45 {
                    // Enterprise threshold
                    regions.push(TextRegion {
                        x: region.bounds.x,
                        y: region.bounds.y,
                        width: region.bounds.width,
                        height: region.bounds.height,
                        confidence,
                    });
                }
            }
        }

        // Merge overlapping regions
        regions = Self::merge_overlapping_text_regions(regions);

        Ok(regions)
    }

    /// MSER region detection for text candidates
    pub fn detect_mser_regions(
        gray_frame: &[u8],
        width: u32,
        height: u32,
    ) -> Result<Vec<MSERRegion>, String> {
        let mut regions = Vec::new();

        let delta = 5; // MSER delta parameter
        let min_area = 50usize;
        let max_area = (width * height) / 4;

        // Create intensity histogram
        let mut histogram = [0u32; 256];
        for &pixel in gray_frame {
            histogram[pixel as usize] += 1;
        }

        // Find stable regions across intensity thresholds
        for threshold in 0..(256 - delta) {
            let mut mask = vec![false; gray_frame.len()];

            // Create binary mask at current threshold
            for (i, &pixel) in gray_frame.iter().enumerate() {
                mask[i] = pixel >= threshold as u8;
            }

            // Find connected components
            let components = Self::find_connected_components(&mask, width, height);

            for component in components {
                let area = component.pixels.len();
                if area >= min_area && area <= (max_area as usize) {
                    let region = MSERRegion {
                        bounds: component.bounds,
                        pixels: component.pixels.clone(),
                        stability: Self::calculate_stability(
                            &component,
                            gray_frame,
                            width,
                            height,
                            delta as u8,
                        ),
                    };

                    if region.stability > 0.3 {
                        // Stability threshold
                        regions.push(region);
                    }
                }
            }
        }

        Ok(regions)
    }

    /// Find connected components in binary mask
    fn find_connected_components(
        mask: &[bool],
        width: u32,
        height: u32,
    ) -> Vec<ConnectedComponent> {
        let mut components = Vec::new();
        let mut visited = vec![false; mask.len()];

        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) as usize;
                if mask[idx] && !visited[idx] {
                    let component = Self::flood_fill(mask, &mut visited, x, y, width, height);
                    components.push(component);
                }
            }
        }

        components
    }

    /// Flood fill algorithm for connected components
    fn flood_fill(
        mask: &[bool],
        visited: &mut [bool],
        start_x: u32,
        start_y: u32,
        width: u32,
        height: u32,
    ) -> ConnectedComponent {
        let mut component = ConnectedComponent {
            pixels: Vec::new(),
            bounds: BoundingBox {
                x: start_x as i32,
                y: start_y as i32,
                width: 1,
                height: 1,
            },
        };

        let mut stack = vec![(start_x, start_y)];

        while let Some((x, y)) = stack.pop() {
            if x >= width || y >= height {
                continue;
            }

            let idx = (y * width + x) as usize;
            if !mask[idx] || visited[idx] {
                continue;
            }

            visited[idx] = true;
            component.pixels.push((x, y));

            // Update bounds
            let x_i32 = x as i32;
            let y_i32 = y as i32;
            if x_i32 < component.bounds.x {
                let diff = component.bounds.x - x_i32;
                component.bounds.x = x_i32;
                component.bounds.width += diff;
            } else if x_i32 >= component.bounds.x + component.bounds.width {
                component.bounds.width = x_i32 - component.bounds.x + 1;
            }

            if y_i32 < component.bounds.y {
                let diff = component.bounds.y - y_i32;
                component.bounds.y = y_i32;
                component.bounds.height += diff;
            } else if y_i32 >= component.bounds.y + component.bounds.height {
                component.bounds.height = y_i32 - component.bounds.y + 1;
            }

            // Add neighbors
            if x > 0 {
                stack.push((x - 1, y));
            }
            if x < width - 1 {
                stack.push((x + 1, y));
            }
            if y > 0 {
                stack.push((x, y - 1));
            }
            if y < height - 1 {
                stack.push((x, y + 1));
            }
        }

        component
    }

    /// Calculate MSER stability measure
    fn calculate_stability(
        component: &ConnectedComponent,
        gray_frame: &[u8],
        width: u32,
        _height: u32,
        delta: u8,
    ) -> f32 {
        let mut area_variance = 0.0;
        let area = component.pixels.len() as f32;

        // Calculate area changes across intensity range
        for i in 0..delta {
            let threshold_offset = i as u8;
            let mut count = 0;

            for &(x, y) in &component.pixels {
                let idx = (y * width + x) as usize;
                if idx < gray_frame.len() && gray_frame[idx] >= threshold_offset {
                    count += 1;
                }
            }

            let diff = (count as f32 - area).abs();
            area_variance += diff * diff;
        }

        if delta > 0 {
            1.0 / (1.0 + area_variance / (delta as f32))
        } else {
            1.0
        }
    }

    /// Validate text region using geometric features
    fn is_text_region_valid(
        region: &MSERRegion,
        gray_frame: &[u8],
        width: u32,
        height: u32,
    ) -> Result<bool, String> {
        let aspect_ratio = region.bounds.width as f32 / region.bounds.height as f32;
        let area = (region.bounds.width * region.bounds.height) as f32;

        // Text typically has aspect ratio between 0.2 and 10
        if aspect_ratio < 0.2 || aspect_ratio > 10.0 {
            return Ok(false);
        }

        // Check for uniform stroke width characteristics
        let stroke_uniformity =
            Self::calculate_stroke_uniformity(region, gray_frame, width, height)?;
        if stroke_uniformity < 0.4 {
            return Ok(false);
        }

        // Check density - text regions are usually dense
        let density = region.pixels.len() as f32 / area;
        if density < 0.3 || density > 0.9 {
            return Ok(false);
        }

        Ok(true)
    }

    /// Calculate text confidence score
    fn calculate_text_confidence(
        region: &MSERRegion,
        gray_frame: &[u8],
        width: u32,
        height: u32,
    ) -> Result<f32, String> {
        let mut confidence = 0.0;

        // Feature 1: Edge density
        let edge_density =
            Self::calculate_edge_density_in_region(region, gray_frame, width, height)?;
        confidence += edge_density * 0.3;

        // Feature 2: Stroke uniformity
        let stroke_uniformity =
            Self::calculate_stroke_uniformity(region, gray_frame, width, height)?;
        confidence += stroke_uniformity * 0.3;

        // Feature 3: Gradient consistency
        let gradient_consistency =
            Self::calculate_gradient_consistency(region, gray_frame, width, height)?;
        confidence += gradient_consistency * 0.2;

        // Feature 4: Aspect ratio score
        let aspect_ratio = region.bounds.width as f32 / region.bounds.height as f32;
        let aspect_score = if aspect_ratio >= 0.5 && aspect_ratio <= 5.0 {
            1.0
        } else {
            0.5
        };
        confidence += aspect_score * 0.2;

        Ok(confidence.min(1.0))
    }

    /// Merge overlapping text regions
    fn merge_overlapping_text_regions(regions: Vec<TextRegion>) -> Vec<TextRegion> {
        let mut merged = Vec::new();
        let mut used = vec![false; regions.len()];

        for i in 0..regions.len() {
            if used[i] {
                continue;
            }

            let mut merged_region = regions[i].clone();
            used[i] = true;

            for j in (i + 1)..regions.len() {
                if used[j] {
                    continue;
                }

                if Self::regions_overlap(&merged_region, &regions[j]) {
                    merged_region = Self::merge_two_regions(&merged_region, &regions[j]);
                    used[j] = true;
                }
            }

            merged.push(merged_region);
        }

        merged
    }

    /// Check if two text regions overlap
    fn regions_overlap(r1: &TextRegion, r2: &TextRegion) -> bool {
        let overlap_x = (r1.x.min(r2.x) + r1.width.max(r2.width))
            - (r1.x.max(r2.x).min(r1.x + r1.width).min(r2.x + r2.width));
        let overlap_y = (r1.y.min(r2.y) + r1.height.max(r2.height))
            - (r1.y.max(r2.y).min(r1.y + r1.height).min(r2.y + r2.height));

        overlap_x > 0
            && overlap_y > 0
            && (overlap_x * overlap_y) as f32 > ((r1.width * r1.height) as f32 * 0.3)
    }

    /// Merge two overlapping regions
    fn merge_two_regions(r1: &TextRegion, r2: &TextRegion) -> TextRegion {
        let x1 = r1.x.min(r2.x);
        let y1 = r1.y.min(r2.y);
        let x2 = (r1.x + r1.width).max(r2.x + r2.width);
        let y2 = (r1.y + r1.height).max(r2.y + r2.height);

        TextRegion {
            x: x1,
            y: y1,
            width: x2 - x1,
            height: y2 - y1,
            confidence: r1.confidence.max(r2.confidence) * 0.9, // Slight penalty for merging
        }
    }

    /// Calculate edge density in MSER region
    fn calculate_edge_density_in_region(
        region: &MSERRegion,
        gray_frame: &[u8],
        width: u32,
        height: u32,
    ) -> Result<f32, String> {
        let mut edge_pixels = 0;
        let mut total_pixels = 0;

        for &(x, y) in &region.pixels {
            if x > 0 && y > 0 && x < width - 1 && y < height - 1 {
                let idx = (y * width + x) as usize;
                let right_idx = (y * width + x + 1) as usize;
                let bottom_idx = ((y + 1) * width + x) as usize;

                if idx < gray_frame.len()
                    && right_idx < gray_frame.len()
                    && bottom_idx < gray_frame.len()
                {
                    let current = gray_frame[idx];
                    let right = gray_frame[right_idx];
                    let bottom = gray_frame[bottom_idx];

                    let gradient = ((current as i16 - right as i16).abs()
                        + (current as i16 - bottom as i16).abs())
                        / 2;

                    if gradient > 15 {
                        edge_pixels += 1;
                    }
                    total_pixels += 1;
                }
            }
        }

        if total_pixels > 0 {
            Ok(edge_pixels as f32 / total_pixels as f32)
        } else {
            Ok(0.0)
        }
    }

    /// Calculate stroke uniformity for text regions
    fn calculate_stroke_uniformity(
        region: &MSERRegion,
        gray_frame: &[u8],
        width: u32,
        height: u32,
    ) -> Result<f32, String> {
        let mut stroke_widths = Vec::new();

        // Sample horizontal strokes
        for &(x, y) in &region.pixels.iter().step_by(10) {
            if x < (region.bounds.x + region.bounds.width) as u32 - 5 {
                let stroke_w =
                    Self::measure_stroke_width_at_point(gray_frame, x, y, true, width, height)?;
                if stroke_w > 0.0 {
                    stroke_widths.push(stroke_w);
                }
            }
        }

        // Sample vertical strokes
        for &(x, y) in &region.pixels.iter().step_by(10) {
            if y < (region.bounds.y + region.bounds.height) as u32 - 5 {
                let stroke_w =
                    Self::measure_stroke_width_at_point(gray_frame, x, y, false, width, height)?;
                if stroke_w > 0.0 {
                    stroke_widths.push(stroke_w);
                }
            }
        }

        if stroke_widths.len() < 3 {
            return Ok(0.0);
        }

        // Calculate coefficient of variation
        let mean: f32 = stroke_widths.iter().sum::<f32>() / stroke_widths.len() as f32;
        let variance: f32 = stroke_widths
            .iter()
            .map(|&w| (w - mean).powi(2))
            .sum::<f32>()
            / stroke_widths.len() as f32;

        if mean > 0.0 {
            Ok(1.0 - (variance.sqrt() / mean))
        } else {
            Ok(0.0)
        }
    }

    /// Measure stroke width at a specific point
    fn measure_stroke_width_at_point(
        gray_frame: &[u8],
        x: u32,
        y: u32,
        horizontal: bool,
        width: u32,
        height: u32,
    ) -> Result<f32, String> {
        let (dx, dy) = if horizontal { (1, 0) } else { (0, 1) };

        let mut left_count = 0;
        let mut right_count = 0;

        // Count pixels to the left/up
        let (mut mx, mut my) = (x as i32 - dx as i32, y as i32 - dy as i32);
        while mx >= 0 && my >= 0 && mx < width as i32 && my < height as i32 {
            let idx = (my as u32 * width + mx as u32) as usize;
            if idx >= gray_frame.len() || gray_frame[idx] < 128 {
                break;
            }
            left_count += 1;
            mx -= dx as i32;
            my -= dy as i32;
        }

        // Count pixels to the right/down
        (mx, my) = ((x + dx) as i32, (y + dy) as i32);
        while mx >= 0 && my >= 0 && mx < width as i32 && my < height as i32 {
            let idx = (my as u32 * width + mx as u32) as usize;
            if idx >= gray_frame.len() || gray_frame[idx] < 128 {
                break;
            }
            right_count += 1;
            mx += dx as i32;
            my += dy as i32;
        }

        Ok((left_count + right_count + 1) as f32)
    }

    /// Calculate gradient consistency in region
    fn calculate_gradient_consistency(
        region: &MSERRegion,
        gray_frame: &[u8],
        width: u32,
        height: u32,
    ) -> Result<f32, String> {
        let mut gradients = Vec::new();

        for &(x, y) in &region.pixels.iter().step_by(5) {
            if x > 0 && y > 0 && x < width - 1 && y < height - 1 {
                let idx = (y * width + x) as usize;
                let right_idx = (y * width + x + 1) as usize;
                let bottom_idx = ((y + 1) * width + x) as usize;

                if idx < gray_frame.len()
                    && right_idx < gray_frame.len()
                    && bottom_idx < gray_frame.len()
                {
                    let gx = gray_frame[right_idx] as i16 - gray_frame[idx] as i16;
                    let gy = gray_frame[bottom_idx] as i16 - gray_frame[idx] as i16;
                    let magnitude = (gx * gx + gy * gy) as f32;
                    gradients.push(magnitude.sqrt());
                }
            }
        }

        if gradients.len() < 2 {
            return Ok(0.0);
        }

        let mean = gradients.iter().sum::<f32>() / gradients.len() as f32;
        let variance =
            gradients.iter().map(|&g| (g - mean).powi(2)).sum::<f32>() / gradients.len() as f32;

        if mean > 0.0 {
            Ok(1.0 - (variance.sqrt() / mean))
        } else {
            Ok(0.0)
        }
    }
}
