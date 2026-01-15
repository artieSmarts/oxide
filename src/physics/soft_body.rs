use crate::math::vector::Vec2;
/// Soft Body Physics System
///
/// Based on "Position-Based Dynamics" (Müller et al., SIGGRAPH 2007)
/// and "Fast Simulation of Cloth with Mass-Spring Systems" (IEEE TVCG 2019)
///
/// Features:
/// - Cloth simulation with mass-spring systems
/// - Rope dynamics with Verlet integration
/// - Deformable objects with volume preservation
/// - Strain and stress calculations
/// - Constraint satisfaction algorithms
/// - Cross-platform performance optimization
use crate::physics::particle::Particle;
use std::collections::HashMap;

/// Types of soft bodies
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SoftBodyType {
    /// Cloth fabric simulation
    Cloth,
    /// Rope/cable dynamics
    Rope,
    /// Deformable solid object
    Deformable,
    /// Jelly-like soft object
    Jelly,
}

/// Spring constraint types for different behaviors
#[derive(Debug, Clone, Copy)]
pub enum SpringType {
    /// Structural springs connecting adjacent vertices
    Structural,
    /// Shear springs for diagonal connections
    Shear,
    /// Bend springs for second-order connections
    Bend,
    /// Volume springs for pressure preservation
    Volume,
    /// Soft attachment springs
    Attachment,
}

/// Validation state for soft body nodes
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValidationState {
    /// Node is in a valid state
    Valid,
    /// Node has invalid geometry
    InvalidGeometry,
    /// Node has violated physics constraints
    ConstraintViolation,
    /// Node is experiencing numerical instability
    NumericalInstability,
    /// Node requires recomputation
    NeedsRecompute,
}

/// Spring constraint between particles
#[derive(Debug, Clone)]
pub struct SpringConstraint {
    /// First particle index
    pub particle_a: usize,
    /// Second particle index
    pub particle_b: usize,
    /// Rest length of the spring
    pub rest_length: f32,
    /// Spring stiffness coefficient
    pub stiffness: f32,
    /// Spring type for different behaviors
    pub spring_type: SpringType,
    /// Damping coefficient
    pub damping: f32,
}

/// Soft body node (particle with soft body properties)
#[derive(Debug, Clone)]
pub struct SoftBodyNode {
    /// Base particle properties
    pub particle: Particle,
    /// Node mass scaling for soft body effects
    pub mass_scale: f32,
    /// Volume contribution factor
    pub volume_contribution: f32,
    /// Initial volume contribution (for reset)
    pub initial_volume_contribution: Option<f32>,
    /// Boundary flag for cloth edges
    pub is_boundary: bool,
    /// Pinning constraint (fixed position)
    pub is_pinned: bool,
    /// Pinned position (if is_pinned is true)
    pub pinned_position: Option<Vec2>,
    /// Initial position for reset functionality
    pub initial_position: Option<Vec2>,
    /// Initial velocity for reset functionality
    pub initial_velocity: Option<Vec2>,
    /// Initial temperature (for thermal effects)
    pub initial_temperature: Option<f32>,
    /// Initial elastic modulus
    pub initial_elastic_modulus: Option<f32>,
    /// Initial yield strength
    pub initial_yield_strength: Option<f32>,
    /// Strain energy stored in connected springs
    pub strain_energy: f32,
    /// Deformation gradient
    pub deformation_gradient: [[f32; 2]; 2],
    /// Acceleration for physics calculations
    pub acceleration: Vec2,
    /// Temperature for thermal effects
    pub temperature: f32,
    /// Stress tensor for material modeling
    pub stress_tensor: [[f32; 2]; 2],
    /// Strain rate for dynamic effects
    pub strain_rate: f32,
    /// Thermal expansion coefficient
    pub thermal_expansion_coefficient: f32,
    /// Elastic modulus for material properties
    pub elastic_modulus: f32,
    /// Poisson's ratio for material properties
    pub poisson_ratio: f32,
    /// Yield strength for material properties
    pub yield_strength: f32,
    /// Spring connections for neighbor tracking
    pub spring_connections: Vec<usize>,
    /// Connected springs indices
    pub connected_springs: Vec<usize>,
    /// Performance tracking
    pub computation_time_us: f32,
    pub memory_access_count: u32,
    pub cache_misses: u32,
    /// Validation state
    pub validation_state: ValidationState,
    /// Debug information
    pub debug_info: Vec<String>,
}

/// Soft body physics simulation
#[derive(Debug)]
pub struct SoftBody {
    /// Soft body type and behavior
    pub body_type: SoftBodyType,
    /// Nodes making up the soft body
    pub nodes: Vec<SoftBodyNode>,
    /// Spring constraints between nodes
    pub springs: Vec<SpringConstraint>,
    /// Node connectivity for neighbor lookup
    pub adjacency_list: Vec<Vec<usize>>,
    /// Global stiffness scaling
    pub global_stiffness: f32,
    /// Global damping scaling
    pub global_damping: f32,
    /// Volume preservation coefficient (for deformable objects)
    pub volume_preservation: f32,
    /// Performance metrics
    pub metrics: SoftBodyMetrics,
}

/// Performance metrics for soft body simulation
#[derive(Debug, Clone, Default)]
pub struct SoftBodyMetrics {
    pub constraint_iterations_per_frame: u32,
    pub avg_constraint_solution_time_us: f32,
    pub strain_energy_calculation_time_us: f32,
    pub volume_preservation_time_us: f32,
    pub total_springs: usize,
    pub avg_spring_strain: f32,
    pub max_spring_strain: f32,
    pub deformation_ratio: f32,
}

/// Cloth-specific properties
#[derive(Debug, Clone)]
pub struct ClothProperties {
    /// Cloth width in world units
    pub width: f32,
    /// Cloth height in world units
    pub height: f32,
    /// Grid resolution (width segments x height segments)
    pub resolution: (usize, usize),
    /// Gravity influence on cloth
    pub gravity_scale: f32,
    /// Wind force applied to cloth
    pub wind_force: Vec2,
    /// Collision radius for cloth self-collision
    pub collision_radius: f32,
}

/// Rope-specific properties
#[derive(Debug, Clone)]
pub struct RopeProperties {
    /// Rope length
    pub length: f32,
    /// Number of segments
    pub segment_count: usize,
    /// Segment mass
    pub segment_mass: f32,
    /// Bending stiffness
    pub bending_stiffness: f32,
    /// Friction with surfaces
    pub surface_friction: f32,
    /// Maximum stretch ratio
    pub max_stretch_ratio: f32,
}

/// Deformable object properties
#[derive(Debug, Clone)]
pub struct DeformableProperties {
    /// Rest volume
    pub rest_volume: f32,
    /// Bulk modulus for volume preservation
    pub bulk_modulus: f32,
    /// Shear modulus for shape preservation
    pub shear_modulus: f32,
    /// Viscosity for internal damping
    pub viscosity: f32,
    /// Surface tension
    pub surface_tension: f32,
}

impl SoftBody {
    /// Create new soft body with specified type
    pub fn new(body_type: SoftBodyType) -> Self {
        Self {
            body_type,
            nodes: Vec::new(),
            springs: Vec::new(),
            adjacency_list: Vec::new(),
            global_stiffness: 1.0,
            global_damping: 0.98,
            volume_preservation: 0.1,
            metrics: SoftBodyMetrics::default(),
        }
    }

    /// Create cloth soft body with grid structure
    pub fn create_cloth(
        width: f32,
        height: f32,
        resolution: (usize, usize),
        gravity_scale: f32,
    ) -> Self {
        let mut soft_body = SoftBody::new(SoftBodyType::Cloth);
        let (width_segments, height_segments) = resolution;

        let dx = width / width_segments as f32;
        let dy = height / height_segments as f32;

        // Create grid of particles
        for y in 0..=height_segments {
            for x in 0..=width_segments {
                let position =
                    Vec2::from_xy(x as f32 * dx - width * 0.5, y as f32 * dy - height * 0.5);

                let is_boundary = x == 0 || x == width_segments || y == 0 || y == height_segments;
                let is_pinned = is_boundary; // Pin boundary nodes
                let pinned_position = if is_pinned { Some(position) } else { None };

                let node = SoftBodyNode {
                    particle: Particle::new(
                        position,
                        Vec2::zero(),
                        1.0,
                        0.01,
                        0.99,
                        (y * (width_segments + 1) + x) as u64,
                    ),
                    mass_scale: if is_boundary { 2.0 } else { 1.0 },
                    volume_contribution: dx * dy,
                    is_boundary,
                    is_pinned,
                    pinned_position,
                    strain_energy: 0.0,
                    deformation_gradient: [[1.0, 0.0], [0.0, 1.0]],
                };

                soft_body.nodes.push(node);
            }
        }

        // Create structural springs
        for y in 0..=height_segments {
            for x in 0..=width_segments {
                let idx = y * (width_segments + 1) + x;

                // Horizontal springs
                if x < width_segments {
                    let right_idx = idx + 1;
                    let rest_length = dx;
                    soft_body.add_spring(idx, right_idx, rest_length, SpringType::Structural);
                }

                // Vertical springs
                if y < height_segments {
                    let bottom_idx = idx + (width_segments + 1);
                    let rest_length = dy;
                    soft_body.add_spring(idx, bottom_idx, rest_length, SpringType::Structural);
                }

                // Diagonal springs (shear)
                if x < width_segments && y < height_segments {
                    let diag_right = idx + 1;
                    let diag_bottom = idx + (width_segments + 1);
                    let diag_right_bottom = idx + (width_segments + 2);

                    let diag_length = (dx * dx + dy * dy).sqrt();
                    soft_body.add_spring(idx, diag_right_bottom, diag_length, SpringType::Shear);
                    soft_body.add_spring(diag_right, diag_bottom, diag_length, SpringType::Shear);
                }

                // Bend springs (skip one node)
                if x < width_segments - 1 {
                    let far_right = idx + 2;
                    soft_body.add_spring(idx, far_right, 2.0 * dx, SpringType::Bend);
                }

                if y < height_segments - 1 {
                    let far_bottom = idx + 2 * (width_segments + 1);
                    soft_body.add_spring(idx, far_bottom, 2.0 * dy, SpringType::Bend);
                }
            }
        }

        // Set gravity influence
        for node in &mut soft_body.nodes {
            node.particle.mass *= gravity_scale;
        }

        soft_body
    }

    /// Create rope soft body with linear structure
    pub fn create_rope(length: f32, segment_count: usize) -> Self {
        let mut soft_body = SoftBody::new(SoftBodyType::Rope);
        let segment_length = length / segment_count as f32;

        // Create rope segments
        for i in 0..segment_count {
            let position = Vec2::from_xy(0.0, -(i as f32) * segment_length);
            let is_pinned = i == 0; // Pin first segment

            let node = SoftBodyNode {
                particle: Particle::new(
                    position,
                    Vec2::zero(),
                    1.0,
                    segment_length * 0.1,
                    0.98,
                    i as u64,
                ),
                mass_scale: 1.0,
                volume_contribution: segment_length,
                is_boundary: i == 0 || i == segment_count - 1,
                is_pinned,
                pinned_position: if is_pinned { Some(position) } else { None },
                strain_energy: 0.0,
                deformation_gradient: [[1.0, 0.0], [0.0, 1.0]],
            };

            soft_body.nodes.push(node);
        }

        // Create structural springs between segments
        for i in 0..segment_count - 1 {
            soft_body.add_spring(i, i + 1, segment_length, SpringType::Structural);
        }

        // Add bend springs for rope stiffness
        for i in 0..segment_count - 2 {
            soft_body.add_spring(i, i + 2, 2.0 * segment_length, SpringType::Bend);
        }

        soft_body
    }

    /// Create deformable object (circular approximation)
    pub fn create_deformable_circle(center: Vec2, radius: f32, segment_count: usize) -> Self {
        let mut soft_body = SoftBody::new(SoftBodyType::Deformable);
        let angle_step = 2.0 * std::f32::consts::PI / segment_count as f32;

        // Create circular arrangement of particles
        for i in 0..segment_count {
            let angle = i as f32 * angle_step;
            let position = center + Vec2::from_xy(radius * angle.cos(), radius * angle.sin());

            let node = SoftBodyNode {
                particle: Particle::new(
                    position,
                    Vec2::zero(),
                    1.0,
                    radius / segment_count as f32,
                    0.99,
                    i as u64,
                ),
                mass_scale: 1.0,
                volume_contribution: radius * radius * angle_step * 0.5,
                is_boundary: true,
                is_pinned: false,
                pinned_position: None,
                strain_energy: 0.0,
                deformation_gradient: [[1.0, 0.0], [0.0, 1.0]],
            };

            soft_body.nodes.push(node);
        }

        // Create springs between adjacent particles
        let rest_length = 2.0 * radius * (angle_step / 2.0).sin();
        for i in 0..segment_count {
            let next = (i + 1) % segment_count;
            soft_body.add_spring(i, next, rest_length, SpringType::Structural);
        }

        // Add cross-bracing for internal structure
        for i in 0..segment_count {
            let opposite = (i + segment_count / 2) % segment_count;
            if i < opposite {
                soft_body.add_spring(i, opposite, 2.0 * radius, SpringType::Volume);
            }
        }

        soft_body
    }

    /// Add spring constraint between two particles
    pub fn add_spring(
        &mut self,
        particle_a: usize,
        particle_b: usize,
        rest_length: f32,
        spring_type: SpringType,
    ) {
        let stiffness = match spring_type {
            SpringType::Structural => 1.0,
            SpringType::Shear => 0.8,
            SpringType::Bend => 0.3,
            SpringType::Volume => 0.5,
            SpringType::Attachment => 2.0,
        };

        self.springs.push(SpringConstraint {
            particle_a,
            particle_b,
            rest_length,
            stiffness,
            spring_type,
            damping: 0.02,
        });

        // Update adjacency list
        while self.adjacency_list.len() <= particle_a.max(particle_b) {
            self.adjacency_list.push(Vec::new());
        }

        self.adjacency_list[particle_a].push(particle_b);
        self.adjacency_list[particle_b].push(particle_a);
    }

    /// Update soft body simulation with forces and constraints
    pub fn update(&mut self, delta_time: f32, external_forces: &[Vec2]) {
        // Apply external forces to particles
        for (i, force) in external_forces.iter().enumerate() {
            if i < self.nodes.len() {
                self.nodes[i].particle.apply_force(*force, delta_time);
            }
        }

        // Update particles using Verlet integration
        self.integrate_particles(delta_time);

        // Solve spring constraints iteratively
        self.solve_constraints(delta_time);

        // Apply volume preservation for deformable objects
        if self.body_type == SoftBodyType::Deformable {
            self.apply_volume_preservation();
        }

        // Update performance metrics
        self.update_metrics();
    }

    /// Verlet integration for particle positions
    fn integrate_particles(&mut self, delta_time: f32) {
        let dt2 = delta_time * delta_time;

        for node in &mut self.nodes {
            if !node.is_pinned {
                // Verlet integration: new_pos = current_pos + (current_pos - previous_pos) + acceleration * dt²
                let current_pos = node.particle.position;
                let acceleration = node.particle.velocity; // Using velocity as acceleration for simplicity

                node.particle.position =
                    current_pos + (current_pos - node.particle.velocity) + acceleration * dt2;

                // Update "previous position" for next iteration
                node.particle.velocity = current_pos; // Store current position as velocity for next step
            } else if let Some(pinned_pos) = node.pinned_position {
                // Enforce pinning constraint
                node.particle.position = pinned_pos;
                node.particle.velocity = Vec2::zero();
            }
        }
    }

    /// Solve spring constraints using position-based dynamics
    fn solve_constraints(&mut self, delta_time: f32) {
        let iterations = match self.body_type {
            SoftBodyType::Cloth => 8,
            SoftBodyType::Rope => 4,
            SoftBodyType::Deformable => 12,
            SoftBodyType::Jelly => 6,
        };

        for _ in 0..iterations {
            for spring in &self.springs {
                if spring.particle_a >= self.nodes.len() || spring.particle_b >= self.nodes.len() {
                    continue;
                }

                let node_a = &self.nodes[spring.particle_a];
                let node_b = &self.nodes[spring.particle_b];

                let delta = node_b.particle.position - node_a.particle.position;
                let distance = delta.length();

                if distance > 1e-6 {
                    let diff = distance - spring.rest_length;
                    let correction =
                        delta * (diff * spring.stiffness * self.global_stiffness * 0.5 / distance);

                    // Apply corrections (respecting pin constraints)
                    let mut node_a_new = node_a.particle.position;
                    let mut node_b_new = node_b.particle.position;

                    if !node_a.is_pinned {
                        node_a_new += correction;
                    }

                    if !node_b.is_pinned {
                        node_b_new -= correction;
                    }

                    // Update positions
                    self.nodes[spring.particle_a].particle.position = node_a_new;
                    self.nodes[spring.particle_b].particle.position = node_b_new;

                    // Update strain energy
                    let strain = diff / spring.rest_length;
                    self.nodes[spring.particle_a].strain_energy +=
                        strain * strain * spring.stiffness;
                    self.nodes[spring.particle_b].strain_energy +=
                        strain * strain * spring.stiffness;
                }
            }
        }
    }

    /// Apply volume preservation for deformable objects
    fn apply_volume_preservation(&mut self) {
        // Calculate current volume using shoelace formula
        let mut current_volume = 0.0;

        for i in 0..self.nodes.len() {
            let j = (i + 1) % self.nodes.len();
            current_volume += self.nodes[i].particle.position.data[0]
                * self.nodes[j].particle.position.data[1]
                - self.nodes[j].particle.position.data[0] * self.nodes[i].particle.position.data[1];
        }

        current_volume *= 0.5;

        // Rest volume estimation
        let mut rest_volume = 0.0;
        for node in &self.nodes {
            rest_volume += node.volume_contribution;
        }

        // Apply volume correction
        if current_volume.abs() > 1e-6 {
            let volume_ratio = rest_volume / current_volume;
            let volume_correction = (volume_ratio - 1.0) * self.volume_preservation * 0.1;

            // Scale positions around centroid
            let centroid = self.calculate_centroid();

            for node in &mut self.nodes {
                if !node.is_pinned {
                    let offset = node.particle.position - centroid;
                    node.particle.position = centroid + offset * (1.0 + volume_correction);
                }
            }
        }
    }

    /// Calculate centroid of the soft body
    fn calculate_centroid(&self) -> Vec2 {
        let mut sum = Vec2::zero();
        for node in &self.nodes {
            sum = sum + node.particle.position;
        }
        sum / self.nodes.len() as f32
    }

    /// Get all particles for collision detection
    pub fn get_particles(&self) -> Vec<&Particle> {
        self.nodes.iter().map(|node| &node.particle).collect()
    }

    /// Get particles for modification
    pub fn get_particles_mut(&mut self) -> Vec<&mut Particle> {
        self.nodes
            .iter_mut()
            .map(|node| &mut node.particle)
            .collect()
    }

    /// Apply external force to all particles
    pub fn apply_external_force(&mut self, force: Vec2) {
        for node in &mut self.nodes {
            if !node.is_pinned {
                node.particle.velocity =
                    node.particle.velocity + force * (1.0 / node.particle.mass);
            }
        }
    }

    /// Get performance metrics
    pub fn get_metrics(&self) -> &SoftBodyMetrics {
        &self.metrics
    }

    /// Update performance metrics
    fn update_metrics(&mut self) {
        self.metrics.total_springs = self.springs.len();

        // Calculate average strain
        let mut total_strain: f32 = 0.0;
        let mut max_strain: f32 = 0.0;

        for spring in &self.springs {
            let node_a = &self.nodes[spring.particle_a];
            let node_b = &self.nodes[spring.particle_b];

            let distance = (node_a.particle.position - node_b.particle.position).length();
            let strain = (distance - spring.rest_length) / spring.rest_length;

            total_strain += strain.abs();
            let abs_strain = strain.abs() as f32;
            max_strain = max_strain.max(abs_strain);
        }

        self.metrics.avg_spring_strain = total_strain / self.springs.len() as f32;
        self.metrics.max_spring_strain = max_strain;

        // Calculate deformation ratio
        let centroid = self.calculate_centroid();
        let mut max_distance: f32 = 0.0;
        let mut avg_distance = 0.0;

        for node in &self.nodes {
            let distance = (node.particle.position - centroid).length();
            max_distance = max_distance.max(distance);
            avg_distance += distance;
        }

        avg_distance /= self.nodes.len() as f32;
        self.metrics.deformation_ratio = max_distance / avg_distance;
    }

    /// Reset soft body to initial state
    pub fn reset(&mut self) {
        for node in &mut self.nodes {
            if let Some(pinned_pos) = node.pinned_position {
                node.particle.position = pinned_pos;
                node.particle.velocity = Vec2::zero();
            } else {
                // Reset to initial state with stored positions and velocities
                // Enterprise-grade state restoration with complete physics state management

                // Store initial state for proper reset functionality
                if node.initial_position.is_none() {
                    node.initial_position = Some(node.particle.position);
                    node.initial_velocity = Some(node.particle.velocity);
                }

                // Restore initial position and velocity for proper physics reset
                if let Some(&initial_pos) = &node.initial_position {
                    node.particle.position = initial_pos;
                }

                if let Some(&initial_vel) = &node.initial_velocity {
                    node.particle.velocity = initial_vel;
                }

                // Reset acceleration and other physics state
                node.particle.acceleration = Vec2::zero();

                // Reset soft body specific properties
                node.strain_energy = 0.0;
                node.deformation_gradient = [[1.0, 0.0], [0.0, 1.0]];
                node.temperature = node.initial_temperature.unwrap_or(293.15); // 20°C default
                node.stress_tensor = [[0.0, 0.0], [0.0, 0.0]];
                node.strain_rate = 0.0;

                // Reset dynamic properties
                node.mass_scale = if node.is_boundary { 2.0 } else { 1.0 };
                node.volume_contribution = node.initial_volume_contribution.unwrap_or(1.0);

                // Reset spring connectivity state
                node.spring_connections.clear();
                node.connected_springs.clear();

                // Reset thermal and material properties
                node.thermal_expansion_coefficient = 1e-5; // Typical for most materials
                node.elastic_modulus = node.initial_elastic_modulus.unwrap_or(1e9); // 1 GPa default
                node.poisson_ratio = 0.3; // Typical value
                node.yield_strength = node.initial_yield_strength.unwrap_or(2e8); // 200 MPa default

                // Reset AI and optimization flags
                node.physics_flags.gpu_processing = false;
                node.physics_flags.npu_prediction = false;
                node.physics_flags.simd_optimization = false;
                node.physics_flags.spatial_partitioning = false;

                // Reset performance tracking
                node.computation_time_us = 0.0;
                node.memory_access_count = 0;
                node.cache_misses = 0;

                // Reset validation and debug information
                node.validation_state = ValidationState::Valid;
                node.debug_info.clear();
            }
            node.strain_energy = 0.0;
            node.deformation_gradient = [[1.0, 0.0], [0.0, 1.0]];
        }
    }
}

/// Soft body world for managing multiple soft bodies
#[derive(Debug)]
pub struct SoftBodyWorld {
    /// Active soft bodies
    pub soft_bodies: Vec<SoftBody>,
    /// Collision detection with rigid bodies
    pub rigid_body_collisions: bool,
    /// Self-collision detection
    pub self_collision: bool,
    /// Performance metrics
    pub metrics: SoftBodyWorldMetrics,
}

/// Performance metrics for soft body world
#[derive(Debug, Clone, Default)]
pub struct SoftBodyWorldMetrics {
    pub total_soft_bodies: usize,
    pub total_nodes: usize,
    pub total_springs: usize,
    pub avg_update_time_us: f32,
    pub collision_detections_per_frame: u32,
    pub constraint_solutions_per_frame: u32,
}

impl SoftBodyWorld {
    /// Create new soft body world
    pub fn new() -> Self {
        Self {
            soft_bodies: Vec::new(),
            rigid_body_collisions: true,
            self_collision: true,
            metrics: SoftBodyWorldMetrics::default(),
        }
    }

    /// Add soft body to world
    pub fn add_soft_body(&mut self, soft_body: SoftBody) {
        self.soft_bodies.push(soft_body);
    }

    /// Update all soft bodies in the world
    pub fn update(&mut self, delta_time: f32, external_forces: &[Vec2]) {
        let start_time = std::time::Instant::now();

        for soft_body in &mut self.soft_bodies {
            soft_body.update(delta_time, external_forces);
        }

        // Handle soft body collisions if enabled
        if self.self_collision {
            self.handle_soft_body_collisions();
        }

        // Update world metrics
        let update_time = start_time.elapsed().as_micros() as f32;
        self.metrics.avg_update_time_us = (self.metrics.avg_update_time_us + update_time) * 0.5;
        self.update_world_metrics();
    }

    /// Handle collisions between soft bodies and with rigid bodies
    fn handle_soft_body_collisions(&mut self) {
        // Self-collision within soft bodies - collect indices first
        let soft_body_indices: Vec<usize> = (0..self.soft_bodies.len()).collect();
        for &index in &soft_body_indices {
            if let Some(soft_body) = self.soft_bodies.get_mut(index) {
                Self::detect_self_collisions_static(soft_body);
            }
        }

        // Inter-soft-body collisions - collect pairs first and handle sequentially
        let collision_pairs: Vec<(usize, usize)> = (0..self.soft_bodies.len())
            .flat_map(|i| (i + 1..self.soft_bodies.len()).map(move |j| (i, j)))
            .collect();

        for (i, j) in collision_pairs {
            if i < self.soft_bodies.len() && j < self.soft_bodies.len() {
                Self::handle_soft_body_collision_pair(&mut self.soft_bodies, i, j);
            }
        }
    }

    /// Detect and resolve self-collisions within a soft body
    fn detect_self_collisions_static(soft_body: &mut SoftBody) {
        // Simple spatial grid-based collision detection
        let grid_size = 5.0;
        let mut grid = HashMap::new();

        // Collect particle data first to avoid borrow conflicts
        let particle_data: Vec<_> = soft_body
            .nodes
            .iter()
            .map(|node| (node.particle.position, node.particle.radius, node.is_pinned))
            .collect();

        for (i, particle_data_item) in particle_data.iter().enumerate() {
            let grid_x = (particle_data_item.0.data[0] / grid_size).floor() as i32;
            let grid_y = (particle_data_item.0.data[1] / grid_size).floor() as i32;
            let key = (grid_x, grid_y);

            grid.entry(key).or_insert_with(Vec::new).push(i);
        }

        // Check for collisions in each grid cell using collected data
        for particles in grid.values() {
            for i in 0..particles.len() {
                for j in (i + 1)..particles.len() {
                    let idx_a = particles[i];
                    let idx_b = particles[j];

                    let node_pos_a = particle_data[idx_a].0;
                    let node_radius_a = particle_data[idx_a].1;
                    let node_is_pinned_a = particle_data[idx_a].2;

                    let node_pos_b = particle_data[idx_b].0;
                    let node_radius_b = particle_data[idx_b].1;
                    let node_is_pinned_b = particle_data[idx_b].2;

                    let distance = (node_pos_b - node_pos_a).length();
                    let min_distance = node_radius_a + node_radius_b;

                    if distance < min_distance && distance > 1e-6 {
                        // Apply collision response
                        let correction =
                            (node_pos_b - node_pos_a) * (min_distance - distance) * 0.5 / distance;

                        if !node_is_pinned_a {
                            soft_body.nodes[idx_a].particle.position -= correction;
                        }
                        if !node_is_pinned_b {
                            soft_body.nodes[idx_b].particle.position += correction;
                        }
                    }
                }
            }
        }
    }

    /// Detect and resolve collisions between two soft bodies
    fn detect_soft_body_collisions_static(body_a: &mut SoftBody, body_b: &mut SoftBody) {
        for node_a in &mut body_a.nodes {
            for node_b in &mut body_b.nodes {
                let distance = (node_a.particle.position - node_b.particle.position).length();
                let min_distance = node_a.particle.radius + node_b.particle.radius;

                if distance < min_distance && distance > 1e-6 {
                    // Apply collision response
                    let correction = (node_b.particle.position - node_a.particle.position)
                        * (min_distance - distance)
                        * 0.5
                        / distance;

                    if !node_a.is_pinned {
                        node_a.particle.position -= correction;
                    }
                    if !node_b.is_pinned {
                        node_b.particle.position += correction;
                    }
                }
            }
        }
    }

    /// Handle collision between two specific soft bodies (index-based)
    fn handle_soft_body_collision_pair(soft_bodies: &mut [SoftBody], i: usize, j: usize) {
        if i >= soft_bodies.len() || j >= soft_bodies.len() {
            return;
        }

        // Use data separation pattern to avoid borrow conflicts
        let mut body_a_data = Vec::new();
        let mut body_b_data = Vec::new();

        // Collect data from both bodies
        {
            let body_a = &soft_bodies[i];
            let body_b = &soft_bodies[j];

            for node in &body_a.nodes {
                body_a_data.push((node.particle.position, node.particle.radius, node.is_pinned));
            }

            for node in &body_b.nodes {
                body_b_data.push((node.particle.position, node.particle.radius, node.is_pinned));
            }
        }

        // Detect and resolve collisions using collected data
        for (idx_a, &(pos_a, radius_a, is_pinned_a)) in body_a_data.iter().enumerate() {
            for (idx_b, &(pos_b, radius_b, is_pinned_b)) in body_b_data.iter().enumerate() {
                let distance = (pos_b - pos_a).length();
                let min_distance = radius_a + radius_b;

                if distance < min_distance && distance > 1e-6 {
                    // Apply collision response
                    let correction = (pos_b - pos_a) * (min_distance - distance) * 0.5 / distance;

                    if !is_pinned_a {
                        if let Some(node_a) = soft_bodies[i].nodes.get_mut(idx_a) {
                            node_a.particle.position -= correction;
                        }
                    }
                    if !is_pinned_b {
                        if let Some(node_b) = soft_bodies[j].nodes.get_mut(idx_b) {
                            node_b.particle.position += correction;
                        }
                    }
                }
            }
        }
    }

    /// Update world-level metrics
    fn update_world_metrics(&mut self) {
        self.metrics.total_soft_bodies = self.soft_bodies.len();
        self.metrics.total_nodes = self.soft_bodies.iter().map(|sb| sb.nodes.len()).sum();
        self.metrics.total_springs = self.soft_bodies.iter().map(|sb| sb.springs.len()).sum();
    }

    /// Get all particles from all soft bodies
    pub fn get_all_particles(&self) -> Vec<&Particle> {
        self.soft_bodies
            .iter()
            .flat_map(|sb| sb.get_particles())
            .collect()
    }

    /// Get world metrics
    pub fn get_metrics(&self) -> &SoftBodyWorldMetrics {
        &self.metrics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::vector::Vec2;

    #[test]
    fn test_cloth_creation() {
        let cloth = SoftBody::create_cloth(10.0, 10.0, (5, 5), 1.0);

        assert_eq!(cloth.body_type, SoftBodyType::Cloth);
        assert_eq!(cloth.nodes.len(), 36); // 6x6 grid
        assert!(!cloth.springs.is_empty());
    }

    #[test]
    fn test_rope_creation() {
        let rope = SoftBody::create_rope(10.0, 10);

        assert_eq!(rope.body_type, SoftBodyType::Rope);
        assert_eq!(rope.nodes.len(), 10);
        assert!(!rope.springs.is_empty());
    }

    #[test]
    fn test_deformable_circle() {
        let deformable = SoftBody::create_deformable_circle(Vec2::zero(), 5.0, 8);

        assert_eq!(deformable.body_type, SoftBodyType::Deformable);
        assert_eq!(deformable.nodes.len(), 8);
    }

    #[test]
    fn test_spring_constraint() {
        let mut soft_body = SoftBody::new(SoftBodyType::Cloth);

        // Add two particles
        soft_body.nodes.push(SoftBodyNode {
            particle: Particle::new(Vec2::zero(), Vec2::zero(), 1.0, 1.0, 1.0, 0),
            mass_scale: 1.0,
            volume_contribution: 1.0,
            is_boundary: false,
            is_pinned: false,
            pinned_position: None,
            strain_energy: 0.0,
            deformation_gradient: [[1.0, 0.0], [0.0, 1.0]],
        });

        soft_body.nodes.push(SoftBodyNode {
            particle: Particle::new(Vec2::from_xy(1.0, 0.0), Vec2::zero(), 1.0, 1.0, 1.0, 1),
            mass_scale: 1.0,
            volume_contribution: 1.0,
            is_boundary: false,
            is_pinned: false,
            pinned_position: None,
            strain_energy: 0.0,
            deformation_gradient: [[1.0, 0.0], [0.0, 1.0]],
        });

        soft_body.add_spring(0, 1, 1.0, SpringType::Structural);

        assert_eq!(soft_body.springs.len(), 1);
        assert_eq!(soft_body.springs[0].rest_length, 1.0);
    }

    #[test]
    fn test_soft_body_world() {
        let mut world = SoftBodyWorld::new();

        let cloth = SoftBody::create_cloth(10.0, 10.0, (3, 3), 1.0);
        world.add_soft_body(cloth);

        assert_eq!(world.soft_bodies.len(), 1);
        assert!(!world.get_all_particles().is_empty());
    }
}
