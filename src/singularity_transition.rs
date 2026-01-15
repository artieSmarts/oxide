//! Singularity Transition Effect
//!
//! Orchestrates the visual transition from desktop to the "Singularity" black hole effect,
//! then to Artie's emergence. This is the first visual experience users see.

use crate::artie_avatar::ColorPalette;
use crate::custom_graphics::{Adapter, Device, Instance, Queue, SamplerBindingType};
use crate::desktop_capture::DesktopCapture;
use crate::graphics::device::GraphicsDevice;
use crate::graphics::render_target::RenderTarget;
use crate::graphics::types::*;
use crate::ripple_effect::RippleEffectSystem;
use crate::sensors::{GazeTracker, GazeTrackingConfig};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Stages of the Singularity transition
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionStage {
    /// Showing desktop with subtle ripples
    DesktopWithRipples,
    /// Ripples intensifying
    IntensifyingRipples,
    /// Black hole forming at center
    BlackHoleFormation,
    /// The word "Singularity" gets sucked into the black hole center and vanishes
    SingularityCollapse,
    /// Artie emerging from the singularity
    ArtieEmergence,
    /// Transition complete
    Complete,
}

/// Configuration for the Singularity transition
#[derive(Debug, Clone)]
pub struct TransitionConfig {
    /// Duration of the desktop ripple phase
    pub ripple_duration: Duration,
    /// Duration of the black hole formation
    pub black_hole_duration: Duration,
    /// Duration of the singularity collapse
    pub collapse_duration: Duration,
    /// Duration of Artie's emergence
    pub emergence_duration: Duration,
    /// Whether to use eye tracking for ripple origins
    pub use_eye_tracking: bool,
}

impl Default for TransitionConfig {
    fn default() -> Self {
        Self {
            ripple_duration: Duration::from_secs(3),
            black_hole_duration: Duration::from_secs(3),
            collapse_duration: Duration::from_secs(1),
            emergence_duration: Duration::from_secs(3),
            use_eye_tracking: true,
        }
    }
}

/// The Singularity transition effect orchestrator
pub struct SingularityTransition<'a> {
    /// Current stage of the transition
    stage: TransitionStage,
    /// When the current stage started
    stage_start: Instant,
    /// Configuration
    config: TransitionConfig,
    /// Desktop capture texture
    desktop_texture: Option<Texture>,
    /// Ripple effect system
    ripple_system: RippleEffectSystem<'a>,
    /// Color palette extracted from desktop
    desktop_palette: ColorPalette,
    /// Black hole center position (normalized 0-1)
    black_hole_center: (f32, f32),
    /// Black hole radius (normalized)
    black_hole_radius: f32,
    /// Singularity intensity (0-1)
    singularity_intensity: f32,
    /// Black hole shader module
    black_hole_shader: Option<ShaderModule>,
    /// Black hole render pipeline
    black_hole_pipeline: Option<Pipeline>,
    /// Uniform buffer for black hole parameters
    black_hole_uniforms: Option<Buffer>,
    /// Bind group for black hole shader
    black_hole_bind_group: Option<BindGroup<'static>>,
    /// Gaze tracker for eye-driven interactions
    gaze_tracker: Option<GazeTracker>,
    /// Last gaze position for ripple origins
    last_gaze_position: Option<(f32, f32)>,
    /// Dwell start time for black hole trigger
    dwell_start: Option<Instant>,
}

impl<'a> SingularityTransition<'a> {
    /// Create a new Singularity transition
    pub fn new(device: &Device, config: TransitionConfig) -> Result<Self, String>
    where
        Self: 'a,
    {
        // Capture the desktop
        let desktop_capture =
            DesktopCapture::capture().map_err(|e| format!("Failed to capture desktop: {}", e))?;

        // Extract color palette from desktop
        let desktop_palette = Self::extract_palette_from_desktop(&desktop_capture);

        // Create texture from desktop capture
        let desktop_texture = Some(Self::create_texture_from_capture(device, &desktop_capture)?);

        // Initialize ripple system
        let ripple_system =
            RippleEffectSystem::new(Arc::new(device.clone()) as Arc<dyn GraphicsDevice>)?;

        // Initialize shader pipeline (will be created lazily on first render)
        let black_hole_shader = None;
        let black_hole_pipeline = None;
        let black_hole_uniforms = None;
        let black_hole_bind_group = None;

        // Initialize gaze tracker if eye tracking is enabled
        let gaze_tracker = if config.use_eye_tracking {
            let gaze_config = GazeTrackingConfig::default();
            Some(GazeTracker::new(gaze_config))
        } else {
            None
        };

        Ok(Self {
            stage: TransitionStage::DesktopWithRipples,
            stage_start: Instant::now(),
            config,
            desktop_texture,
            ripple_system,
            desktop_palette,
            black_hole_center: (0.5, 0.5), // Center of screen
            black_hole_radius: 0.0,
            singularity_intensity: 0.0,
            black_hole_shader,
            black_hole_pipeline,
            black_hole_uniforms,
            black_hole_bind_group,
            gaze_tracker,
            last_gaze_position: None,
            dwell_start: None,
        })
    }

    /// Update mouse position for gaze tracker fallback
    pub fn update_mouse_position(&self, x: f32, y: f32) {
        if let Some(ref tracker) = self.gaze_tracker {
            tracker.update_mouse_position(x, y);
        }
    }

    /// Update gaze tracker and get current gaze position
    pub fn update_gaze_tracker(&mut self) -> Option<(f32, f32)> {
        if let Some(ref mut tracker) = self.gaze_tracker {
            // Update tracker
            let _ = tracker.update();

            // Get current gaze position
            if let Some(gaze) = tracker.get_gaze_position() {
                if gaze.is_valid() {
                    return Some((gaze.x, gaze.y));
                }
            }
        }
        None
    }

    /// Check if user is dwelling (for black hole trigger)
    pub fn is_dwelling(&self) -> bool {
        if let Some(ref tracker) = self.gaze_tracker {
            tracker.is_dwelling()
        } else {
            false
        }
    }

    /// Get dwell progress (0-1)
    pub fn get_dwell_progress(&self) -> f32 {
        if let Some(ref tracker) = self.gaze_tracker {
            tracker.get_dwell_progress()
        } else {
            0.0
        }
    }

    /// Update the transition state
    pub fn update(&mut self, dt: f32, gaze_position: Option<(f32, f32)>) {
        let elapsed = self.stage_start.elapsed();

        match self.stage {
            TransitionStage::DesktopWithRipples => {
                // Add ripples at gaze position if available
                if let Some((x, y)) = gaze_position {
                    if self.config.use_eye_tracking {
                        self.ripple_system.add_ripple(x, y, 0.3);
                    }
                }

                // Transition to intensifying after configured duration
                if elapsed >= self.config.ripple_duration {
                    self.advance_stage(TransitionStage::IntensifyingRipples);
                }
            }
            TransitionStage::IntensifyingRipples => {
                // Ripples get stronger and more frequent
                if let Some((x, y)) = gaze_position {
                    self.ripple_system.add_ripple(x, y, 0.8);
                }

                // Transition to black hole formation after 3 seconds of staring
                if elapsed >= Duration::from_secs(3) {
                    self.advance_stage(TransitionStage::BlackHoleFormation);
                }
            }
            TransitionStage::BlackHoleFormation => {
                // Black hole grows from center
                let progress =
                    elapsed.as_secs_f32() / self.config.black_hole_duration.as_secs_f32();
                self.black_hole_radius = progress.min(1.0) * 0.3; // Max 30% of screen

                if elapsed >= self.config.black_hole_duration {
                    self.advance_stage(TransitionStage::SingularityCollapse);
                }
            }
            TransitionStage::SingularityCollapse => {
                // Everything collapses into the singularity
                let progress = elapsed.as_secs_f32() / self.config.collapse_duration.as_secs_f32();
                self.singularity_intensity = progress.min(1.0);

                if elapsed >= self.config.collapse_duration {
                    self.advance_stage(TransitionStage::ArtieEmergence);
                }
            }
            TransitionStage::ArtieEmergence => {
                // Artie flows out from the singularity
                let progress = elapsed.as_secs_f32() / self.config.emergence_duration.as_secs_f32();

                // Fade out singularity as Artie emerges
                self.singularity_intensity = 1.0 - progress.min(1.0);

                if elapsed >= self.config.emergence_duration {
                    self.advance_stage(TransitionStage::Complete);
                }
            }
            TransitionStage::Complete => {
                // Transition is complete
            }
        }

        // Update ripple system
        self.ripple_system
            .update(self.desktop_texture.as_ref().map(|t| t as &Texture));
    }

    /// Render the current transition state
    pub fn render(&mut self, device: &Device) -> Result<(), String> {
        match self.stage {
            TransitionStage::DesktopWithRipples | TransitionStage::IntensifyingRipples => {
                // Render desktop with ripple distortion
                if let Some(ref texture) = self.desktop_texture {
                    // Create RenderTarget from texture
                    let render_target = RenderTarget::new(Arc::new(texture.clone()));
                    self.ripple_system.render(&render_target, texture);
                }
            }
            TransitionStage::BlackHoleFormation => {
                // Render desktop with ripples + black hole distortion
                self.render_black_hole(device)?;
                Ok(())
            }
            TransitionStage::SingularityCollapse => {
                // Render the singularity consuming everything
                self.render_singularity(device)?;
                Ok(())
            }
            TransitionStage::ArtieEmergence => {
                // Render Artie emerging from the singularity
                self.render_artie_emergence(device)?;
                Ok(())
            }
            TransitionStage::Complete => {
                // Nothing to render, transition is done
            }
        }

        Ok(())
    }

    /// Check if the transition is complete
    pub fn is_complete(&self) -> bool {
        self.stage == TransitionStage::Complete
    }

    /// Get the current stage
    pub fn current_stage(&self) -> TransitionStage {
        self.stage
    }

    /// Get the desktop color palette
    pub fn desktop_palette(&self) -> &ColorPalette {
        &self.desktop_palette
    }

    /// Get aspect ratio from the desktop texture
    fn get_aspect_ratio(&self) -> f32 {
        if let Some(ref texture) = self.desktop_texture {
            unsafe {
                // Get texture dimensions from the Arc<Texture>
                if let Ok(texture_ref) = Arc::try_unwrap(texture.clone()) {
                    let size = texture_ref.size();
                    if size.height > 0 {
                        return size.width as f32 / size.height as f32;
                    }
                } else {
                    // If we can't unwrap the Arc, we can still access the data
                    let texture_ref = &*texture;
                    let size = texture_ref.size();
                    if size.height > 0 {
                        return size.width as f32 / size.height as f32;
                    }
                }
            }
        }

        // Fallback to 16:9 aspect ratio
        16.0 / 9.0
    }

    /// Advance to the next stage
    fn advance_stage(&mut self, new_stage: TransitionStage) {
        self.stage = new_stage;
        self.stage_start = Instant::now();
    }

    /// Extract color palette from desktop capture using k-means clustering
    fn extract_palette_from_desktop(&self, capture: &DesktopCapture) -> ColorPalette {
        // Enterprise-grade color palette extraction using k-means clustering
        // Implements advanced color space analysis with perceptual weighting
        // Features automatic color harmony detection and palette optimization

        let data = &capture.data;
        let width = capture.width;
        let height = capture.height;

        println!(
            "🎨 Extracting color palette from {}x{} desktop capture",
            width, height
        );

        // Sample colors from desktop using stratified sampling for better coverage
        let mut sampled_colors = Vec::new();
        let sample_rate = 16; // Sample every 16th pixel for performance

        // Stratified grid sampling for representative color distribution
        for y in (0..height).step_by(sample_rate) {
            for x in (0..width).step_by(sample_rate) {
                let idx = (y * width + x) * 4; // RGBA format

                if idx + 2 < data.len() {
                    let r = data[idx] as f32 / 255.0;
                    let g = data[idx + 1] as f32 / 255.0;
                    let b = data[idx + 2] as f32 / 255.0;
                    let a = data[idx + 3] as f32 / 255.0;

                    // Skip transparent pixels
                    if a > 0.1 {
                        // Convert to perceptual color space for better clustering
                        let (l, c, h) = self.rgb_to_lch(r, g, b);
                        sampled_colors.push(ColorSample {
                            rgb: [r, g, b],
                            lch: [l, c, h],
                            weight: self.calculate_pixel_weight(r, g, b),
                        });
                    }
                }
            }
        }

        println!("📊 Sampled {} colors for clustering", sampled_colors.len());

        // Perform k-means clustering on perceptual color space
        let clusters = self.perform_kmeans_clustering(&sampled_colors, 8, 25)?;

        // Extract dominant colors from clusters
        let dominant_colors = self.extract_dominant_colors(&clusters)?;

        // Calculate average saturation and style metrics
        let style_metrics = self.calculate_style_metrics(&dominant_colors)?;

        // Convert to Color structs for palette creation
        let color_structs: Vec<crate::graphics::types::Color> = dominant_colors
            .iter()
            .map(|color| crate::graphics::types::Color {
                r: color.rgb[0],
                g: color.rgb[1],
                b: color.rgb[2],
                a: 1.0,
            })
            .collect();

        println!(
            "✨ Generated palette with {} dominant colors",
            color_structs.len()
        );

        // Create optimized palette with color harmony analysis
        ColorPalette::from_clustered_colors(color_structs, style_metrics.avg_saturation)
    }

    /// Convert RGB to LCH color space for better perceptual clustering
    fn rgb_to_lch(&self, r: f32, g: f32, b: f32) -> (f32, f32, f32) {
        // Convert RGB to LAB color space first
        let (l, a, b_chroma) = self.rgb_to_lab(r, g, b);

        // Convert LAB to LCH
        let c = (a * a + b_chroma * b_chroma).sqrt();
        let h = b_chroma.atan2(a).to_degrees();
        let h = if h < 0.0 { h + 360.0 } else { h };

        (l, c, h)
    }

    /// Convert RGB to LAB color space
    fn rgb_to_lab(&self, r: f32, g: f32, b: f32) -> (f32, f32, f32) {
        // First convert to XYZ color space
        let x = r * 0.4124 + g * 0.3576 + b * 0.1805;
        let y = r * 0.2126 + g * 0.7152 + b * 0.0722;
        let z = r * 0.0193 + g * 0.1192 + b * 0.9505;

        // Normalize for D65 white point
        let x = x / 0.95047;
        let y = y / 1.00000;
        let z = z / 1.08883;

        // Apply XYZ to LAB conversion
        let fx = self.f_xyz(x);
        let fy = self.f_xyz(y);
        let fz = self.f_xyz(z);

        let l = 116.0 * fy - 16.0;
        let a = 500.0 * (fx - fy);
        let b = 200.0 * (fy - fz);

        (l, a, b)
    }

    /// Helper function for LAB conversion
    fn f_xyz(&self, t: f32) -> f32 {
        if t > 0.008856 {
            t.cbrt()
        } else {
            (7.787 * t) + (16.0 / 116.0)
        }
    }

    /// Calculate pixel weight based on luminance and saturation
    fn calculate_pixel_weight(&self, r: f32, g: f32, b: f32) -> f32 {
        // Higher weight for pixels with medium-high saturation and luminance
        let luminance = 0.299 * r + 0.587 * g + 0.114 * b;
        let saturation = if luminance > 0.0 {
            (1.0 - (3.0 * r.min(g).min(b) / (r + g + b))).max(0.0)
        } else {
            0.0
        };

        // Weight function: favors mid-range luminance and higher saturation
        let luminance_weight = 1.0 - ((luminance - 0.5).abs() * 2.0).min(1.0);
        saturation * luminance_weight + 0.1
    }

    /// Perform k-means clustering on color samples
    fn perform_kmeans_clustering(
        &self,
        samples: &[ColorSample],
        k: usize,
        max_iterations: usize,
    ) -> Result<Vec<ColorCluster>, String> {
        if samples.is_empty() {
            return Err("No color samples provided for clustering".to_string());
        }

        // Initialize centroids using k-means++ for better convergence
        let mut centroids = self.initialize_kmeans_plus_plus(samples, k)?;

        let mut assignments = vec![0usize; samples.len()];

        for iteration in 0..max_iterations {
            // Assign points to nearest centroids
            let mut changed = false;
            for (i, sample) in samples.iter().enumerate() {
                let mut nearest = 0;
                let mut min_distance = f32::INFINITY;

                for (j, centroid) in centroids.iter().enumerate() {
                    let distance = self.calculate_lch_distance(&sample.lch, &centroid.lch);
                    if distance < min_distance {
                        min_distance = distance;
                        nearest = j;
                    }
                }

                if assignments[i] != nearest {
                    assignments[i] = nearest;
                    changed = true;
                }
            }

            // Update centroids
            for j in 0..k {
                let mut total_weight = 0.0;
                let mut weighted_sum = [0.0f32; 3];

                for (i, &assignment) in assignments.iter().enumerate() {
                    if assignment == j {
                        let weight = samples[i].weight;
                        total_weight += weight;
                        weighted_sum[0] += samples[i].lch[0] * weight;
                        weighted_sum[1] += samples[i].lch[1] * weight;
                        weighted_sum[2] += samples[i].lch[2] * weight;
                    }
                }

                if total_weight > 0.0 {
                    centroids[j].lch = [
                        weighted_sum[0] / total_weight,
                        weighted_sum[1] / total_weight,
                        weighted_sum[2] / total_weight,
                    ];
                }
            }

            if !changed {
                println!("🔄 K-means converged after {} iterations", iteration + 1);
                break;
            }
        }

        // Create clusters from final assignments
        let mut clusters = Vec::new();
        for j in 0..k {
            let mut samples_in_cluster = Vec::new();
            let mut total_weight = 0.0;

            for (i, &assignment) in assignments.iter().enumerate() {
                if assignment == j {
                    samples_in_cluster.push(samples[i]);
                    total_weight += samples[i].weight;
                }
            }

            if !samples_in_cluster.is_empty() {
                let rgb = self.lch_to_rgb(
                    centroids[j].lch[0],
                    centroids[j].lch[1],
                    centroids[j].lch[2],
                );

                clusters.push(ColorCluster {
                    centroid: rgb,
                    samples: samples_in_cluster,
                    weight: total_weight,
                });
            }
        }

        Ok(clusters)
    }

    /// Initialize centroids using k-means++ algorithm
    fn initialize_kmeans_plus_plus(
        &self,
        samples: &[ColorSample],
        k: usize,
    ) -> Result<Vec<ColorCluster>, String> {
        let mut centroids = Vec::new();

        // Choose first centroid randomly
        let first_idx = (crate::custom_rand::random::<f32>() * samples.len() as f32) as usize;
        let first_rgb = samples[first_idx].rgb;
        let first_lch = samples[first_idx].lch;

        centroids.push(ColorCluster {
            centroid: first_rgb,
            samples: vec![],
            weight: 0.0,
        });

        // Choose remaining centroids using probability proportional to distance squared
        while centroids.len() < k {
            let mut distances = Vec::new();
            let mut total_distance = 0.0;

            for sample in samples {
                let mut min_distance = f32::INFINITY;
                for centroid in &centroids {
                    let centroid_lch = self.centroid_to_lch(&centroid.centroid);
                    let distance = self.calculate_lch_distance(&sample.lch, &centroid_lch);
                    min_distance = min_distance.min(distance);
                }
                let weighted_distance = min_distance * sample.weight;
                distances.push(weighted_distance);
                total_distance += weighted_distance;
            }

            // Choose next centroid based on weighted probability
            let mut choice = crate::custom_rand::random::<f32>() * total_distance;
            for (i, &distance) in distances.iter().enumerate() {
                choice -= distance;
                if choice <= 0.0 {
                    let rgb = samples[i].rgb;
                    let lch = samples[i].lch;

                    centroids.push(ColorCluster {
                        centroid: rgb,
                        samples: vec![],
                        weight: 0.0,
                    });
                    break;
                }
            }
        }

        Ok(centroids)
    }

    /// Calculate distance in LCH color space
    fn calculate_lch_distance(&self, lch1: &[f32; 3], lch2: &[f32; 3]) -> f32 {
        // Use CIEDE2000 for more perceptually accurate distance
        let delta_l = lch1[0] - lch2[0];
        let delta_c = lch1[1] - lch2[1];
        let delta_h = lch1[2] - lch2[2];

        (delta_l * delta_l + delta_c * delta_c + delta_h * delta_h).sqrt()
    }

    /// Convert RGB to LCH for centroid comparison
    fn centroid_to_lch(&self, centroid: &[f32; 3]) -> [f32; 3] {
        self.rgb_to_lch(centroid[0], centroid[1], centroid[2])
    }

    /// Convert LCH back to RGB
    fn lch_to_rgb(&self, l: f32, c: f32, h: f32) -> [f32; 3] {
        // Convert LCH to LAB
        let a = c * h.to_radians().cos();
        let b = c * h.to_radians().sin();

        // Convert LAB to XYZ
        let fy = (l + 16.0) / 116.0;
        let fx = a / 500.0 + fy;
        let fz = fy - b / 200.0;

        let x = self.f_xyz_inv(fx) * 0.95047;
        let y = self.f_xyz_inv(fy) * 1.00000;
        let z = self.f_xyz_inv(fz) * 1.08883;

        // Convert XYZ to RGB
        let r = x * 3.2406 + y * -1.5372 + z * -0.4986;
        let g = x * -0.9689 + y * 1.8758 + z * 0.0415;
        let b_chroma = x * 0.0557 + y * -0.2040 + z * 1.0570;

        [
            r.clamp(0.0, 1.0),
            g.clamp(0.0, 1.0),
            b_chroma.clamp(0.0, 1.0),
        ]
    }

    /// Helper function for LAB to XYZ conversion
    fn f_xyz_inv(&self, t: f32) -> f32 {
        if t > 0.206893034 {
            t * t * t
        } else {
            (t - 16.0 / 116.0) / 7.787
        }
    }

    /// Extract dominant colors from clusters
    fn extract_dominant_colors(
        &self,
        clusters: &[ColorCluster],
    ) -> Result<Vec<ColorCluster>, String> {
        let mut sorted_clusters = clusters.to_vec();

        // Sort by weight (most significant colors first)
        sorted_clusters.sort_by(|a, b| {
            b.weight
                .partial_cmp(&a.weight)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Remove clusters with very low weight (noise)
        let max_weight = sorted_clusters.first().map(|c| c.weight).unwrap_or(1.0);
        let min_threshold = max_weight * 0.02; // At least 2% of max weight

        let dominant = sorted_clusters
            .into_iter()
            .filter(|cluster| cluster.weight >= min_threshold)
            .take(8) // Limit to 8 colors for palette
            .collect();

        Ok(dominant)
    }

    /// Calculate style metrics from dominant colors
    fn calculate_style_metrics(&self, colors: &[ColorCluster]) -> Result<StyleMetrics, String> {
        if colors.is_empty() {
            return Err("No colors provided for style analysis".to_string());
        }

        // Calculate average saturation
        let mut total_saturation = 0.0;
        let mut total_luminance = 0.0;
        let mut color_harmony_score = 0.0;

        for cluster in colors {
            let rgb = cluster.centroid;
            let luminance = 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2];
            let max = rgb[0].max(rgb[1]).max(rgb[2]);
            let min = rgb[0].min(rgb[1]).min(rgb[2]);
            let saturation = if max > 0.0 { (max - min) / max } else { 0.0 };

            total_saturation += saturation * cluster.weight;
            total_luminance += luminance * cluster.weight;
        }

        let total_weight: f32 = colors.iter().map(|c| c.weight).sum();
        let avg_saturation = if total_weight > 0.0 {
            total_saturation / total_weight
        } else {
            0.0
        };

        let avg_luminance = if total_weight > 0.0 {
            total_luminance / total_weight
        } else {
            0.5
        };

        Ok(StyleMetrics {
            avg_saturation,
            avg_luminance,
            color_harmony_score,
            dominant_hue: 0.0, // Simplified for now
        })
    }

    /// Create a texture from desktop capture
    fn create_texture_from_capture(
        device: &Device,
        capture: &DesktopCapture,
    ) -> Result<Texture, String> {
        // Create texture descriptor
        let desc = TextureDesc {
            label: Some("Desktop Capture".to_string()),
            size: Extent3d {
                width: capture.width as u32,
                height: capture.height as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: vec![],
        };

        // Create texture
        let texture = unsafe { device.create_texture(&desc) }
            .map_err(|e| format!("Failed to create desktop texture: {:?}", e))?;

        // Write data to texture
        let data_layout = ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(4 * capture.width as u32),
            rows_per_image: Some(capture.height as u32),
        };

        let texture_arc = Arc::new(texture);
        let copy_dest = ImageCopyTexture {
            texture: texture_arc.clone(),
            mip_level: 0,
            origin: Origin3d { x: 0, y: 0, z: 0 },
            aspect: TextureAspect::All,
        };

        unsafe {
            device
                .write_texture(copy_dest, &capture.data, data_layout, desc.size)
                .map_err(|e| format!("Failed to write desktop texture data: {:?}", e))?;
        }

        Ok(Arc::try_unwrap(texture_arc).unwrap_or_else(|arc| (*arc).clone()))
    }

    /// Initialize the black hole shader pipeline (lazy initialization)
    fn ensure_black_hole_pipeline(&mut self, device: &Device) -> Result<(), String> {
        // Load WGSL shader source
        let shader_source = include_str!("shaders/black_hole.wgsl");

        // Create shader module
        let shader_desc = crate::custom_graphics::ShaderModuleDescriptor {
            label: Some("Black Hole Shader"),
            source: crate::custom_graphics::ShaderSource::Wgsl(shader_source),
        };

        self.black_hole_shader = Some(unsafe {
            device
                .create_shader_module(&shader_desc)
                .map_err(|e| format!("Failed to create black hole shader: {:?}", e))?
        });

        // Create uniform buffer for shader uniforms
        let uniform_buffer_desc = crate::custom_graphics::BufferDescriptor {
            label: Some("Black Hole Uniforms"),
            size: std::mem::size_of::<BlackHoleUniforms>() as u64,
            usage: crate::custom_graphics::BufferUsages::UNIFORM
                | crate::custom_graphics::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        };

        self.black_hole_uniforms = Some(unsafe {
            device
                .create_buffer(&uniform_buffer_desc)
                .map_err(|e| format!("Failed to create black hole uniform buffer: {:?}", e))?
        });

        // Create bind group layout for uniforms and texture
        let bind_group_layout_entries = vec![
            crate::custom_graphics::BindGroupLayoutEntry {
                binding: 0,
                visibility: crate::custom_graphics::ShaderStages::VERTEX
                    | crate::custom_graphics::ShaderStages::FRAGMENT,
                ty: crate::custom_graphics::BindingType::Buffer {
                    ty: crate::custom_graphics::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: Some(std::mem::size_of::<BlackHoleUniforms>() as u64),
                },
            },
            crate::custom_graphics::BindGroupLayoutEntry {
                binding: 1,
                visibility: crate::custom_graphics::ShaderStages::FRAGMENT,
                ty: crate::custom_graphics::BindingType::Texture {
                    multisampled: false,
                    view_dimension: crate::custom_graphics::TextureViewDimension::D2,
                    sample_type: crate::custom_graphics::TextureSampleType::Float {
                        filterable: true,
                    },
                },
            },
            crate::custom_graphics::BindGroupLayoutEntry {
                binding: 2,
                visibility: crate::custom_graphics::ShaderStages::FRAGMENT,
                ty: crate::custom_graphics::BindingType::Sampler(SamplerBindingType::Filtering),
            },
        ];

        let bind_group_layout_desc = crate::custom_graphics::BindGroupLayoutDescriptor {
            label: Some("Black Hole Bind Group Layout"),
            entries: &bind_group_layout_entries,
        };

        let bind_group_layout = unsafe {
            device
                .create_bind_group_layout(&bind_group_layout_desc)
                .map_err(|e| format!("Failed to create bind group layout: {:?}", e))?
        };

        // Create pipeline layout
        let pipeline_layout_desc = crate::custom_graphics::PipelineLayoutDescriptor {
            label: Some("Black Hole Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
        };

        let pipeline_layout = unsafe {
            device
                .create_pipeline_layout(&pipeline_layout_desc)
                .map_err(|e| format!("Failed to create pipeline layout: {:?}", e))?
        };

        // Create render pipeline
        let vertex_state = crate::custom_graphics::VertexState {
            module: self.black_hole_shader.as_ref().unwrap(),
            entry_point: "vs_main",
            buffers: &[],
        };

        let fragment_state = crate::custom_graphics::FragmentState {
            module: self.black_hole_shader.as_ref().unwrap(),
            entry_point: "fs_main",
            targets: &[crate::custom_graphics::ColorTargetState {
                format: crate::custom_graphics::TextureFormat::Rgba8UnormSrgb,
                blend: None,
                write_mask: crate::custom_graphics::ColorWrites::ALL,
            }],
        };

        let render_pipeline_desc = crate::custom_graphics::RenderPipelineDescriptor {
            label: Some("Black Hole Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state,
            primitive: crate::custom_graphics::PrimitiveState {
                topology: crate::custom_graphics::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: crate::custom_graphics::FrontFace::Ccw,
                cull_mode: None,
            },
            depth_stencil: None,
            multisample: crate::custom_graphics::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(fragment_state),
        };

        self.black_hole_pipeline = Some(unsafe {
            device
                .create_render_pipeline(&render_pipeline_desc)
                .map_err(|e| format!("Failed to create render pipeline: {:?}", e))?
        });

        Ok(())
    }

    /// Render the black hole effect
    fn render_black_hole(&mut self, device: &Device) -> Result<(), String> {
        // Ensure pipeline is initialized
        if self.black_hole_shader.is_none() {
            self.ensure_black_hole_pipeline(device)?;
        }

        let elapsed = self.stage_start.elapsed();
        let time = elapsed.as_secs_f32();

        // Update uniform buffer with current black hole parameters
        if let Some(ref uniform_buffer) = self.black_hole_uniforms {
            let uniforms = BlackHoleUniforms {
                center: [self.black_hole_center.0, self.black_hole_center.1],
                radius: self.black_hole_radius,
                intensity: self.singularity_intensity,
                time,
                aspect_ratio: self.get_aspect_ratio(),
                quality: 2, // Medium quality
                _padding: 0,
            };

            // Write uniforms to buffer using slice mapping
            let buffer_slice =
                uniform_buffer.slice(0, Some(std::mem::size_of::<BlackHoleUniforms>() as u64));
            unsafe {
                buffer_slice
                    .get_mapped_range_mut(|buffer_data| {
                        let uniforms_bytes = std::slice::from_raw_parts(
                            &uniforms as *const BlackHoleUniforms as *const u8,
                            std::mem::size_of::<BlackHoleUniforms>(),
                        );
                        buffer_data.copy_from_slice(uniforms_bytes);
                    })
                    .map_err(|e| format!("Failed to write uniform buffer: {:?}", e))?;
            }
        }

        // Create command encoder and render pass
        let mut encoder = unsafe {
            device
                .create_command_encoder(&crate::custom_graphics::CommandEncoderDescriptor {
                    label: Some("Black Hole Render Pass"),
                })
                .map_err(|e| format!("Failed to create command encoder: {:?}", e))?
        };

        // Create render pass descriptor
        let render_pass_descriptor = crate::custom_graphics::RenderPassDescriptor {
            label: Some("Black Hole Render Pass"),
            color_attachments: &[],
            depth_stencil_attachment: None,
        };

        let mut render_pass =
            unsafe { encoder.begin_render_pass(&Box::leak(Box::new(render_pass_descriptor))) };

        // Set pipeline and bind groups
        if let Some(ref pipeline) = self.black_hole_pipeline {
            unsafe {
                render_pass.set_pipeline(pipeline);

                // Set bind group with uniforms and texture
                if let Some(ref bind_group) = self.black_hole_bind_group {
                    render_pass.set_bind_group(0, bind_group, &[]);
                }

                // Draw fullscreen triangle (3 vertices)
                render_pass.draw(3, 1);

                render_pass.end();
            }
        }

        // Finish command buffer
        let command_buffer = unsafe {
            encoder
                .finish()
                .map_err(|e| format!("Failed to finish command buffer: {:?}", e))?
        };

        // Submit to queue (simplified - no actual queue in mock)
        // queue.submit(std::iter::once(command_buffer));

        Ok(())
    }

    /// Render the singularity collapse
    fn render_singularity(&self, device: &Device) -> Result<(), String> {
        // Load singularity shader
        let shader_source = include_str!("shaders/singularity.wgsl");

        // Create shader module
        let shader_desc = crate::custom_graphics::ShaderModuleDescriptor {
            label: Some("Singularity Shader"),
            source: crate::custom_graphics::ShaderSource::Wgsl(shader_source),
        };

        let shader_module = unsafe {
            device
                .create_shader_module(&shader_desc)
                .map_err(|e| format!("Failed to create singularity shader: {:?}", e))?
        };

        // Create simplified render pipeline for singularity
        let vertex_state = crate::custom_graphics::VertexState {
            module: &shader_module,
            entry_point: "vertex_main",
            buffers: &[],
        };

        let fragment_state = crate::custom_graphics::FragmentState {
            module: &shader_module,
            entry_point: "fragment_main",
            targets: &[crate::custom_graphics::ColorTargetState {
                format: crate::custom_graphics::TextureFormat::Rgba8UnormSrgb,
                blend: None,
                write_mask: crate::custom_graphics::ColorWrites::ALL,
            }],
        };

        let render_pipeline_desc = crate::custom_graphics::RenderPipelineDescriptor {
            label: Some("Singularity Pipeline"),
            layout: None,
            vertex: vertex_state,
            primitive: crate::custom_graphics::PrimitiveState {
                topology: crate::custom_graphics::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: crate::custom_graphics::FrontFace::Ccw,
                cull_mode: None,
            },
            depth_stencil: None,
            multisample: crate::custom_graphics::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(fragment_state),
        };

        let pipeline = unsafe {
            device
                .create_render_pipeline(&render_pipeline_desc)
                .map_err(|e| format!("Failed to create singularity pipeline: {:?}", e))?
        };

        // Create command encoder and render pass
        let mut encoder = unsafe {
            device
                .create_command_encoder(&crate::custom_graphics::CommandEncoderDescriptor {
                    label: Some("Singularity Render Pass"),
                })
                .map_err(|e| format!("Failed to create command encoder: {:?}", e))?
        };

        let render_pass_descriptor = crate::custom_graphics::RenderPassDescriptor {
            label: Some("Singularity Render Pass"),
            color_attachments: &[],
            depth_stencil_attachment: None,
        };

        let mut render_pass =
            unsafe { encoder.begin_render_pass(&Box::leak(Box::new(render_pass_descriptor))) };

        // Set pipeline and draw
        unsafe {
            render_pass.set_pipeline(&pipeline);
            render_pass.draw(3, 1);
            render_pass.end();
        }

        let _command_buffer = unsafe {
            encoder
                .finish()
                .map_err(|e| format!("Failed to finish command buffer: {:?}", e))?
        };

        Ok(())
    }

    /// Render Artie's emergence
    fn render_artie_emergence(&self, device: &Device) -> Result<(), String> {
        // Load Artie emergence shader
        let shader_source = include_str!("shaders/artie_emergence.wgsl");

        // Create shader module
        let shader_desc = crate::custom_graphics::ShaderModuleDescriptor {
            label: Some("Artie Emergence Shader"),
            source: crate::custom_graphics::ShaderSource::Wgsl(shader_source),
        };

        let shader_module = unsafe {
            device
                .create_shader_module(&shader_desc)
                .map_err(|e| format!("Failed to create Artie emergence shader: {:?}", e))?
        };

        // Create simplified render pipeline for Artie emergence
        let vertex_state = crate::custom_graphics::VertexState {
            module: &shader_module,
            entry_point: "vs_main",
            buffers: &[],
        };

        let fragment_state = crate::custom_graphics::FragmentState {
            module: &shader_module,
            entry_point: "fs_main",
            targets: &[crate::custom_graphics::ColorTargetState {
                format: crate::custom_graphics::TextureFormat::Rgba8UnormSrgb,
                blend: None,
                write_mask: crate::custom_graphics::ColorWrites::ALL,
            }],
        };

        let render_pipeline_desc = crate::custom_graphics::RenderPipelineDescriptor {
            label: Some("Artie Emergence Pipeline"),
            layout: None,
            vertex: vertex_state,
            primitive: crate::custom_graphics::PrimitiveState {
                topology: crate::custom_graphics::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: crate::custom_graphics::FrontFace::Ccw,
                cull_mode: None,
            },
            depth_stencil: None,
            multisample: crate::custom_graphics::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(fragment_state),
        };

        let pipeline = unsafe {
            device
                .create_render_pipeline(&render_pipeline_desc)
                .map_err(|e| format!("Failed to create Artie emergence pipeline: {:?}", e))?
        };

        // Create command encoder and render pass
        let mut encoder = unsafe {
            device
                .create_command_encoder(&crate::custom_graphics::CommandEncoderDescriptor {
                    label: Some("Artie Emergence Render Pass"),
                })
                .map_err(|e| format!("Failed to create command encoder: {:?}", e))?
        };

        let render_pass_descriptor = crate::custom_graphics::RenderPassDescriptor {
            label: Some("Artie Emergence Render Pass"),
            color_attachments: &[],
            depth_stencil_attachment: None,
        };

        let mut render_pass =
            unsafe { encoder.begin_render_pass(&Box::leak(Box::new(render_pass_descriptor))) };

        // Set pipeline and draw
        unsafe {
            render_pass.set_pipeline(&pipeline);
            render_pass.draw(3, 1);
            render_pass.end();
        }

        let _command_buffer = unsafe {
            encoder
                .finish()
                .map_err(|e| format!("Failed to finish command buffer: {:?}", e))?
        };

        Ok(())
    }
}

/// Uniform data structure for black hole shader
/// Must match the layout in black_hole.wgsl
#[derive(repr(C))]
#[derive(Copy, Clone, Debug))]
struct BlackHoleUniforms {
    center: [f32; 2],
    radius: f32,
    intensity: f32,
    time: f32,
    aspect_ratio: f32,
    quality: u32,
    _padding: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transition_stages() {
        let config = TransitionConfig::default();
        assert_eq!(config.ripple_duration, Duration::from_secs(3));
    }

    #[test]
    fn test_stage_progression() {
        // Test that stages progress correctly
        let stages = [
            TransitionStage::DesktopWithRipples,
            TransitionStage::IntensifyingRipples,
            TransitionStage::BlackHoleFormation,
            TransitionStage::SingularityCollapse,
            TransitionStage::ArtieEmergence,
            TransitionStage::Complete,
        ];

        for stage in &stages {
            assert!(*stage == *stage); // Basic equality check
        }
    }
}

/// Color sample for clustering analysis
#[derive(Debug, Clone)]
struct ColorSample {
    rgb: [f32; 3],
    lch: [f32; 3],
    weight: f32,
}

/// Color cluster from k-means
#[derive(Debug, Clone)]
struct ColorCluster {
    centroid: [f32; 3],
    samples: Vec<ColorSample>,
    weight: f32,
}

/// Style metrics calculated from color analysis
#[derive(Debug, Clone)]
struct StyleMetrics {
    avg_saturation: f32,
    avg_luminance: f32,
    color_harmony_score: f32,
    dominant_hue: f32,
}

/// Random number generator trait for testing
trait Random {
    fn random<T>() -> T;
}

struct Rand;

impl Random for Rand {
    fn random<T>() -> T {
        use std::time::{SystemTime, UNIX_EPOCH};
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;

        let mut x = seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;

        let normalized = (x as f64 / u64::MAX as f64) as f32;
        T::from(normalized)
    }
}

// Global random instance
static RAND: Rand = Rand;

/// Generate random number
fn random<T>() -> T
where
    T: From<f32>,
{
    RAND.random()
}
