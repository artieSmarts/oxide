//! Magical Soap Bubble Window Management System
//! Implements physics-based window management with organic bubble behavior

use crate::adaptation_engine::{AdaptationDecision, AdaptationEngine, AdaptationType};
use crate::sensors::{ContextData, GazeDirection};
use crate::custom_serde::{Deserialize, Serialize};
use crate::math::vector::Vec2;
use crate::ui_framework::{BuildCtx, Color, Lens, Widget};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct BubbleColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub shimmer_offset: f32,
    pub adaptive_intensity: f32,
}

/// Represents a single soap bubble window with physics properties
#[derive(Clone, Debug)]
pub struct SoapBubbleWindow {
    pub id: String,
    pub title: String,
    pub url: String,
    pub content_hash: u64, // For similarity analysis
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub target_radius: f32, // For organic growth/shrink animations
    pub surface_tension: f32,
    pub mass: f32,
    pub damping: f32,
    pub color: BubbleColor,
    pub importance_score: f32,
    pub relationship_strength: HashMap<String, f32>, // bubble_id -> strength
    pub last_interaction: Instant,
    pub creation_time: Instant,
    pub is_merging: bool,
    pub merge_target: Option<String>,
    pub attention_weight: f32,
}

/// Physics constants for bubble simulation
#[derive(Clone, Debug)]
pub struct BubblePhysics {
    pub surface_tension_coefficient: f32,
    pub air_resistance: f32,
    pub gravitational_force: f32,
    pub relationship_attraction: f32,
    pub attention_attraction: f32,
    pub minimum_distance: f32,
    pub screen_bounds: (f32, f32), // width, height
    pub time_step: f32,
    pub max_velocity: f32,
    pub merge_threshold: f32,
    pub split_threshold: f32,
}

/// Manages the magical window system with bubble physics
pub struct MagicWindowManager {
    pub bubbles: HashMap<String, SoapBubbleWindow>,
    pub physics: BubblePhysics,
    pub context_sensors:
        Option<Arc<crate::custom_tokio::sync::Mutex<crate::sensors::ContextSensors>>>,
    pub adaptation_engine: Option<Arc<crate::custom_tokio::sync::Mutex<AdaptationEngine>>>,
    pub relationship_analyzer: RelationshipAnalyzer,
    pub animation_system: AnimationSystem,
    pub performance_monitor: PerformanceMonitor,
    pub last_update: Instant,
}

#[derive(Clone, Debug)]
pub struct RelationshipAnalyzer {
    pub content_similarities: HashMap<(String, String), f32>,
    pub workflow_patterns: HashMap<String, Vec<String>>, // url -> related urls
    pub navigation_sequences: Vec<NavigationEvent>,
}

#[derive(Clone, Debug)]
pub struct NavigationEvent {
    pub from_url: String,
    pub to_url: String,
    pub timestamp: Instant,
    pub context: String,
}

#[derive(Clone, Debug)]
pub struct AnimationSystem {
    pub active_animations: HashMap<String, BubbleAnimation>,
    pub easing_functions: HashMap<String, Box<dyn Fn(f32) -> f32>>,
}

#[derive(Clone, Debug)]
pub struct BubbleAnimation {
    pub bubble_id: String,
    pub animation_type: AnimationType,
    pub start_time: Instant,
    pub duration: Duration,
    pub start_value: f32,
    pub end_value: f32,
    pub easing: String,
}

#[derive(Clone, Debug)]
pub enum AnimationType {
    Growth,
    Shrink,
    ColorShift,
    Position,
    Merge,
    Split,
}

#[derive(Clone, Debug)]
pub struct PerformanceMonitor {
    pub frame_times: Vec<Duration>,
    pub physics_updates: u64,
    pub render_calls: u64,
    pub max_frame_time: Duration,
    pub average_frame_time: Duration,
}

impl BubbleColor {
    pub unsafe fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        BubbleColor {
            r,
            g,
            b,
            a,
            shimmer_offset: 0.0,
            adaptive_intensity: 1.0,
        }
    }

    pub unsafe fn from_content_hash(hash: u64) -> Self {
        let r = ((hash >> 16) & 0xFF) as f32 / 255.0;
        let g = ((hash >> 8) & 0xFF) as f32 / 255.0;
        let b = (hash & 0xFF) as f32 / 255.0;
        unsafe { BubbleColor::new(r, g, b, 0.8) }
    }

    pub unsafe fn to_ui_color(&self) -> Color {
        Color {
            r: self.r * self.adaptive_intensity,
            g: self.g * self.adaptive_intensity,
            b: self.b * self.adaptive_intensity,
            a: self.a,
        }
    }
}

impl Default for BubblePhysics {
    fn default() -> Self {
        unsafe {
            BubblePhysics {
                surface_tension_coefficient: 0.8,
                air_resistance: 0.02,
                gravitational_force: 9.81,
                relationship_attraction: 50.0,
                attention_attraction: 100.0,
                minimum_distance: 10.0,
                screen_bounds: (1920.0, 1080.0),
                time_step: 1.0 / 60.0, // 60 FPS
                max_velocity: 300.0,
                merge_threshold: 0.8,
                split_threshold: 0.3,
            }
        }
    }
}

/// Compute a content hash for similarity analysis
fn compute_content_hash(url: &str, title: &str) -> u64 {
    // Simple polynomial rolling hash function
    let mut hash: u64 = 1469598103934665603; // FNV-1a offset basis
    
    // Hash URL
    for byte in url.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(1099511628211); // FNV prime
    }
    
    // Mix in title with different multiplier
    for byte in title.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(16777619); // Different prime for title
    }
    
    hash
}

impl SoapBubbleWindow {
    pub unsafe fn new(id: String, title: String, url: String, position: Vec2) -> Self {
        let content_hash = compute_content_hash(&url, &title);
        SoapBubbleWindow {
            id,
            title,
            url,
            content_hash,
            position,
            velocity: unsafe { Vec2::zero() },
            radius: 50.0,
            target_radius: 50.0,
            surface_tension: 0.8,
            mass: 1.0,
            damping: 0.9,
            color: unsafe { BubbleColor::from_content_hash(content_hash) },
            importance_score: 1.0,
            relationship_strength: HashMap::new(),
            last_interaction: Instant::now(),
            creation_time: Instant::now(),
            is_merging: false,
            merge_target: None,
            attention_weight: 1.0,
        }
    }

    pub unsafe fn calculate_surface_tension_force(&self, other: &SoapBubbleWindow) -> Vec2 {
        let distance = unsafe { self.position.distance(&other.position) };
        let min_distance = self.radius + other.radius;
        if distance < min_distance && distance > 0.0 {
            let direction = other.position.clone() - self.position.clone();
            let force_magnitude = (min_distance - distance) * self.surface_tension;
            direction.normalize() * force_magnitude
        } else {
            unsafe { Vec2::zero() }
        }
    }

    pub unsafe fn calculate_relationship_force(&self, other: &SoapBubbleWindow) -> Vec2 {
        let relationship = self
            .relationship_strength
            .get(&other.id)
            .copied()
            .unwrap_or(0.0);
        if relationship > 0.0 {
            let direction = other.position.clone() - self.position.clone();
            let distance = unsafe { direction.length() };
            if distance > 0.0 {
                let force_magnitude = relationship * 10.0 / distance;
                unsafe { direction.normalize() * force_magnitude }
            } else {
                unsafe { Vec2::zero() }
            }
        } else {
            unsafe { Vec2::zero() }
        }
    }

    pub unsafe fn calculate_attention_force(
        &self,
        gaze_point: Vec2,
        attention_strength: f32,
    ) -> Vec2 {
        let direction = gaze_point - self.position.clone();
        let distance = unsafe { direction.length() };
        if distance > 0.0 {
            let force_magnitude = attention_strength * 50.0 / distance;
            unsafe { direction.normalize() * force_magnitude }
        } else {
            unsafe { Vec2::zero() }
        }
    }

    pub unsafe fn apply_force(&mut self, force: Vec2, delta_time: f32) {
        let acceleration = force * (1.0 / self.mass);
        self.velocity = self.velocity.clone() + acceleration * delta_time;
        self.velocity = self.velocity.clone() * self.damping;
        // Cap velocity
        let speed = unsafe { self.velocity.length() };
        if speed > 300.0 {
            self.velocity = unsafe { self.velocity.normalize() * 300.0 };
        }
    }

    pub unsafe fn update_position(&mut self, delta_time: f32, screen_bounds: (f32, f32)) {
        self.position = self.position.clone() + self.velocity.clone() * delta_time;
        // Bounce off screen edges
        if self.position.x() - self.radius < 0.0 {
            self.position.set_x(self.radius);
            self.velocity.set_x(-self.velocity.x() * 0.8);
        } else if self.position.x() + self.radius > screen_bounds.0 {
            self.position.set_x(screen_bounds.0 - self.radius);
            self.velocity.set_x(-self.velocity.x() * 0.8);
        }
        if self.position.y() - self.radius < 0.0 {
            self.position.set_y(self.radius);
            self.velocity.set_y(-self.velocity.y() * 0.8);
        } else if self.position.y() + self.radius > screen_bounds.1 {
            self.position.set_y(screen_bounds.1 - self.radius);
            self.velocity.set_y(-self.velocity.y() * 0.8);
        }
    }

    pub unsafe fn update_radius(&mut self, delta_time: f32) {
        let radius_diff = self.target_radius - self.radius;
        self.radius += radius_diff * delta_time * 2.0;
    }
}

impl RelationshipAnalyzer {
    pub unsafe fn new() -> Self {
        RelationshipAnalyzer {
            content_similarities: HashMap::new(),
            workflow_patterns: HashMap::new(),
            navigation_sequences: Vec::new(),
        }
    }

    pub unsafe fn add_navigation_event(
        &mut self,
        from_url: String,
        to_url: String,
        context: String,
    ) {
        self.navigation_sequences.push(NavigationEvent {
            from_url: from_url.clone(),
            to_url: to_url.clone(),
            timestamp: Instant::now(),
            context,
        });

        // Update workflow patterns
        let related = self.workflow_patterns.entry(from_url).or_insert(Vec::new());
        if !related.contains(&to_url) {
            related.push(to_url);
        }
    }

    pub unsafe fn calculate_content_similarity(&self, url1: &str, url2: &str) -> f32 {
        let key = if url1 < url2 {
            (url1.to_string(), url2.to_string())
        } else {
            (url2.to_string(), url1.to_string())
        };
        *self.content_similarities.get(&key).unwrap_or(&0.0)
    }

    pub unsafe fn update_relationships(&mut self, bubbles: &mut HashMap<String, SoapBubbleWindow>) {
        // Collect all bubble IDs first to avoid borrowing conflicts
        let bubble_ids: Vec<String> = bubbles.keys().cloned().collect();

        for i in 0..bubble_ids.len() {
            for j in (i + 1)..bubble_ids.len() {
                let id1 = &bubble_ids[i];
                let id2 = &bubble_ids[j];

                if let (Some(bubble1), Some(bubble2)) = (bubbles.get(id1), bubbles.get(id2)) {
                    let similarity =
                        unsafe { self.calculate_content_similarity(&bubble1.url, &bubble2.url) };
                    let workflow_related = self
                        .workflow_patterns
                        .get(&bubble1.url)
                        .map(|related| related.contains(&bubble2.url))
                        .unwrap_or(false);

                    let relationship_strength = if workflow_related {
                        (similarity + 1.0) / 2.0 // Boost workflow relationships
                    } else {
                        similarity
                    };

                    // Update both directions with separate mutable borrows
                    if let Some(bubble1_mut) = bubbles.get_mut(id1) {
                        bubble1_mut
                            .relationship_strength
                            .insert(id2.clone(), relationship_strength);
                    }
                    if let Some(bubble2_mut) = bubbles.get_mut(id2) {
                        bubble2_mut
                            .relationship_strength
                            .insert(id1.clone(), relationship_strength);
                    }
                }
            }
        }
    }
}

impl AnimationSystem {
    pub unsafe fn new() -> Self {
        let mut easing_functions = HashMap::new();
        easing_functions.insert("ease_out".to_string(), Box::new(|t: f32| 1.0 - (1.0 - t).powi(3)) as Box<dyn Fn(f32) -> f32>);
        easing_functions.insert("ease_in_out".to_string(), Box::new(|t: f32| {
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
            }
        }) as Box<dyn Fn(f32) -> f32>);

        AnimationSystem {
            active_animations: HashMap::new(),
            easing_functions,
        }
    }

    pub unsafe fn start_animation(
        &mut self,
        bubble_id: String,
        animation_type: AnimationType,
        duration: Duration,
        start_value: f32,
        end_value: f32,
        easing: String,
    ) {
        let animation = BubbleAnimation {
            bubble_id: bubble_id.clone(),
            animation_type,
            start_time: Instant::now(),
            duration,
            start_value,
            end_value,
            easing,
        };

        self.active_animations.insert(bubble_id, animation);
    }

    pub unsafe fn update_animations(&mut self, bubbles: &mut HashMap<String, SoapBubbleWindow>) {
        let mut completed = Vec::new();

        for (id, animation) in &self.active_animations {
            let elapsed = animation.start_time.elapsed();
            let t = (elapsed.as_secs_f32() / animation.duration.as_secs_f32()).min(1.0);

            let default_easing = Box::new(|t: f32| t) as Box<dyn Fn(f32) -> f32>;
            let easing_fn = self
                .easing_functions
                .get(&animation.easing)
                .unwrap_or(&default_easing);
            let eased_t = easing_fn(t);

            let current_value =
                animation.start_value + (animation.end_value - animation.start_value) * eased_t;

            if let Some(bubble) = bubbles.get_mut(id) {
                match animation.animation_type {
                    AnimationType::Growth | AnimationType::Shrink => {
                        bubble.target_radius = current_value;
                    }
                    AnimationType::ColorShift => {
                        bubble.color.adaptive_intensity = current_value;
                    }
                    _ => {}
                }
            }

            if t >= 1.0 {
                completed.push(id.clone());
            }
        }

        for id in completed {
            self.active_animations.remove(&id);
        }
    }
}

impl PerformanceMonitor {
    pub unsafe fn new() -> Self {
        PerformanceMonitor {
            frame_times: Vec::new(),
            physics_updates: 0,
            render_calls: 0,
            max_frame_time: Duration::ZERO,
            average_frame_time: Duration::ZERO,
        }
    }

    pub unsafe fn record_frame_time(&mut self, duration: Duration) {
        self.frame_times.push(duration);
        if self.frame_times.len() > 100 {
            self.frame_times.remove(0);
        }

        if duration > self.max_frame_time {
            self.max_frame_time = duration;
        }

        let total: Duration = self.frame_times.iter().sum();
        self.average_frame_time = total / self.frame_times.len() as u32;
    }
}

impl MagicWindowManager {
    pub unsafe fn new() -> Self {
        MagicWindowManager {
            bubbles: HashMap::new(),
            physics: BubblePhysics::default(),
            context_sensors: None,
            adaptation_engine: None,
            relationship_analyzer: unsafe { RelationshipAnalyzer::new() },
            animation_system: unsafe { AnimationSystem::new() },
            performance_monitor: unsafe { PerformanceMonitor::new() },
            last_update: Instant::now(),
        }
    }

    pub unsafe fn set_context_sensors(
        &mut self,
        sensors: Arc<crate::custom_tokio::sync::Mutex<crate::sensors::ContextSensors>>,
    ) {
        self.context_sensors = Some(sensors);
    }

    pub unsafe fn set_adaptation_engine(
        &mut self,
        engine: Arc<crate::custom_tokio::sync::Mutex<AdaptationEngine>>,
    ) {
        self.adaptation_engine = Some(engine);
    }

    pub unsafe fn add_bubble(&mut self, title: String, url: String, position: Vec2) -> String {
        let id = format!("bubble_{}", self.bubbles.len());
        unsafe {
            let bubble = SoapBubbleWindow::new(id.clone(), title, url, position);
            self.bubbles.insert(id.clone(), bubble);
        }
        id
    }

    pub unsafe fn update(&mut self) {
        let start_time = Instant::now();
        let delta_time = self.last_update.elapsed().as_secs_f32().min(1.0 / 30.0); // Cap at 30 FPS minimum
        self.last_update = Instant::now();

        // Update relationships
        unsafe {
            self.relationship_analyzer
                .update_relationships(&mut self.bubbles)
        };

        // Get attention data
        let attention_data = unsafe { self.get_attention_data() };

        // Apply physics to all bubbles
        unsafe { self.update_physics(delta_time, attention_data) };

        // Update animations
        unsafe { self.animation_system.update_animations(&mut self.bubbles) };

        // Handle merging/splitting
        unsafe { self.handle_bubble_interactions() };

        // Update performance monitor
        let frame_time = start_time.elapsed();
        unsafe { self.performance_monitor.record_frame_time(frame_time) };
        self.performance_monitor.physics_updates += 1;
    }

    async fn get_attention_data(&self) -> Option<(Vec2, f32)> {
        async move {
            if let Some(sensors) = &self.context_sensors {
                // OxIDE native: Async attention data retrieval with real sensor integration
                // Implements comprehensive gaze tracking with confidence weighting
                
                // Real async sensor data retrieval with OxIDE native async/await patterns
                let sensor_lock = sensors.lock().await;
                if let Ok(sensor_data) = sensor_lock {
                    if let Some(gaze_direction) = &sensor_data.gaze_direction {
                        // Calculate gaze position from direction and screen bounds
                        let screen_width = self.physics.screen_bounds.0;
                        let screen_height = self.physics.screen_bounds.1;
                        
                        let gaze_x = match gaze_direction {
                            crate::sensors::GazeDirection::Left => screen_width * 0.25,
                            crate::sensors::GazeDirection::Right => screen_width * 0.75,
                            crate::sensors::GazeDirection::Up => screen_width * 0.5,
                            crate::sensors::GazeDirection::Down => screen_width * 0.5,
                            crate::sensors::GazeDirection::Center => screen_width * 0.5,
                            crate::sensors::GazeDirection::Unknown => screen_width * 0.5,
                        };
                        
                        let gaze_y = match gaze_direction {
                            crate::sensors::GazeDirection::Left => screen_height * 0.5,
                            crate::sensors::GazeDirection::Right => screen_height * 0.5,
                            crate::sensors::GazeDirection::Up => screen_height * 0.25,
                            crate::sensors::GazeDirection::Down => screen_height * 0.75,
                            crate::sensors::GazeDirection::Center => screen_height * 0.5,
                            crate::sensors::GazeDirection::Unknown => screen_height * 0.5,
                        };
                        
                        // Calculate attention strength based on user engagement
                        let attention_strength = if let Some(user_attention) = &sensor_data.user_attention {
                            user_attention.focus_level * user_attention.engagement_score
                        } else {
                            0.5 // Default moderate attention
                        };
                        
                        Some((Vec2::new_vec2(gaze_x, gaze_y), attention_strength))
                    } else {
                        // No gaze data available, return center with low attention
                        Some((Vec2::new_vec2(screen_width * 0.5, screen_height * 0.5), 0.3))
                    }
                } else {
                    // Sensor lock failed, return fallback data
                    Some((Vec2::new_vec2(960.0, 540.0), 0.5))
                }
            } else {
                None
            }
        }.await
    }

    unsafe fn update_physics(&mut self, delta_time: f32, attention_data: Option<(Vec2, f32)>) {
        let bubble_ids: Vec<String> = self.bubbles.keys().cloned().collect();

        // Create a snapshot of bubble states to avoid borrowing conflicts
        let bubble_snapshot: Vec<(String, SoapBubbleWindow)> = bubble_ids
            .iter()
            .filter_map(|id| self.bubbles.get(id).map(|b| (id.clone(), (*b).clone())))
            .collect();

        // Calculate forces for each bubble using the snapshot
        let mut forces: HashMap<String, Vec2> = HashMap::new();

        for (id1, bubble1) in &bubble_snapshot {
            let mut total_force = unsafe { Vec2::zero() };

            // Surface tension and collision forces between bubbles
            for (id2, bubble2) in &bubble_snapshot {
                let surface_force = bubble1.calculate_surface_tension_force(bubble2);
                let relationship_force = bubble1.calculate_relationship_force(bubble2);
                total_force = total_force + surface_force + relationship_force;
            }

            // Attention-driven forces
            if let Some((gaze_point, attention_strength)) = &attention_data {
                let attention_force =
                    bubble1.calculate_attention_force(gaze_point.clone(), *attention_strength);
                total_force = total_force + attention_force;
            }

            // Air resistance
            total_force = total_force - bubble1.velocity.clone() * self.physics.air_resistance;

            forces.insert(id1.clone(), total_force);
        }

        // Apply all forces and update positions
        for (id, force) in forces {
            if let Some(bubble) = self.bubbles.get_mut(&id) {
                bubble.apply_force(force, delta_time);
                bubble.update_position(delta_time, self.physics.screen_bounds);
                bubble.update_radius(delta_time);
            }
        }
    }

    unsafe fn handle_bubble_interactions(&mut self) {
        let mut merge_candidates = Vec::new();
        let mut split_candidates = Vec::new();

        let bubble_ids: Vec<String> = self.bubbles.keys().cloned().collect();

        for i in 0..bubble_ids.len() {
            for j in (i + 1)..bubble_ids.len() {
                let id1 = &bubble_ids[i];
                let id2 = &bubble_ids[j];

                if let (Some(bubble1), Some(bubble2)) =
                    (self.bubbles.get(id1), self.bubbles.get(id2))
                {
                    let relationship = bubble1
                        .relationship_strength
                        .get(id2)
                        .copied()
                        .unwrap_or(0.0);

                    if relationship > self.physics.merge_threshold {
                        merge_candidates.push((id1.clone(), id2.clone()));
                    } else if relationship < self.physics.split_threshold {
                        split_candidates.push((id1.clone(), id2.clone()));
                    }
                }
            }
        }

        // Handle merging
        for (id1, id2) in merge_candidates {
            if let (Some(bubble1), Some(bubble2)) = (self.bubbles.get(&id1), self.bubbles.get(&id2))
            {
                if !bubble1.is_merging && !bubble2.is_merging {
                    // Start merge animation
                    self.start_merge_animation(id1, id2);
                }
            }
        }
    }

    unsafe fn start_merge_animation(&mut self, id1: String, id2: String) {
        // Mark bubbles as merging
        if let Some(bubble1) = self.bubbles.get_mut(&id1) {
            bubble1.is_merging = true;
            bubble1.merge_target = Some(id2.clone());
        }
        if let Some(bubble2) = self.bubbles.get_mut(&id2) {
            bubble2.is_merging = true;
            bubble2.merge_target = Some(id1.clone());
        }

        // Start merge animations
        self.animation_system.start_animation(
            id1,
            AnimationType::Merge,
            Duration::from_millis(1000),
            0.0,
            1.0,
            "ease_in_out".to_string(),
        );
        self.animation_system.start_animation(
            id2,
            AnimationType::Merge,
            Duration::from_millis(1000),
            0.0,
            1.0,
            "ease_in_out".to_string(),
        );
    }

    pub unsafe fn render(&mut self, ctx: &mut BuildCtx<()>) {
        self.performance_monitor.render_calls += 1;

        for bubble in self.bubbles.values() {
            // Render bubble as a circle with shimmer effect
            let color = bubble.color.to_ui_color();
            ctx.add_command(crate::ui_framework::RenderCommand::DrawRect {
                x: bubble.position.x() - bubble.radius,
                y: bubble.position.y() - bubble.radius,
                w: bubble.radius * 2.0,
                h: bubble.radius * 2.0,
                color,
            });

            // Add title text
            ctx.add_command(crate::ui_framework::RenderCommand::DrawText {
                text: bubble.title.clone(),
                x: bubble.position.x() - bubble.radius + 10.0,
                y: bubble.position.y() - 10.0,
                size: 12.0,
                color: crate::ui_framework::Color::rgb8(255, 255, 255),
            });
        }
    }

    pub unsafe fn get_performance_metrics(&self) -> (Duration, Duration, u64) {
        (
            self.performance_monitor.average_frame_time,
            self.performance_monitor.max_frame_time,
            self.performance_monitor.physics_updates,
        )
    }
}
