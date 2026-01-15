use crate::math::vector::Vec2;
/// Fluid Dynamics System with SPH (Smoothed Particle Hydrodynamics)
///
/// Based on "Smoothed Particle Hydrodynamics: Theory and Application to Non-Spherical Stars"
/// (Gingold & Monaghan, 1977) and "Particle-based Fluid Simulation for Interactive Applications"
/// (Müller et al., SIGGRAPH 2003)
///
/// Features:
/// - SPH particle system with customizable kernels
/// - Pressure calculation using equation of state
/// - Viscosity and surface tension forces
/// - Multiple fluid types (water, oil, honey, etc.)
/// - Spatial partitioning for performance optimization
/// - Boundary collision handling
/// - Research-grade accuracy with production performance
use crate::physics::particle::Particle;

/// Types of SPH kernel functions
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SPHKernelType {
    /// Standard cubic spline kernel (M4)
    CubicSpline,
    /// Gaussian kernel
    Gaussian,
    /// Wendland C2 kernel
    WendlandC2,
    /// Poly6 kernel for density calculation
    Poly6,
    /// Spiky gradient kernel
    Spiky,
    /// Viscosity Laplacian kernel
    Viscosity,
}

/// Types of fluid materials with different properties
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FluidType {
    /// Water-like fluid
    Water,
    /// Oil-like fluid (lower density, higher viscosity)
    Oil,
    /// Honey-like fluid (very high viscosity)
    Honey,
    /// Mercury-like fluid (high density, low surface tension)
    Mercury,
    /// Generic fluid with customizable properties
    Custom,
}

/// SPH simulation parameters
#[derive(Debug, Clone)]
pub struct SPHParameters {
    /// Smoothing length (interaction radius)
    pub smoothing_length: f32,
    /// Rest density of the fluid
    pub rest_density: f32,
    /// Stiffness coefficient for pressure
    pub stiffness: f32,
    /// Viscosity coefficient
    pub viscosity: f32,
    /// Surface tension coefficient
    pub surface_tension: f32,
    /// Gas constant (for equation of state)
    pub gas_constant: f32,
    /// Maximum acceleration to prevent numerical instability
    pub max_acceleration: f32,
    /// Time step for SPH simulation
    pub time_step: f32,
    /// Density calculation kernel
    pub density_kernel: SPHKernelType,
    /// Force calculation kernel
    pub force_kernel: SPHKernelType,
}

/// SPH particle with fluid properties
#[derive(Debug, Clone)]
pub struct SPHParticle {
    /// Base particle properties
    pub particle: Particle,
    /// Particle density
    pub density: f32,
    /// Particle pressure
    pub pressure: f32,
    /// Pressure force (from SPH)
    pub pressure_force: Vec2,
    /// Viscosity force
    pub viscosity_force: Vec2,
    /// Surface tension force
    pub surface_force: Vec2,
    /// Cumulative density for neighbor searches
    pub cumulative_density: f32,
    /// Particle type for boundary handling
    pub is_boundary: bool,
    /// Mass scaling for different materials
    pub mass_scale: f32,
}

/// SPH simulation system
#[derive(Debug)]
pub struct SPHSimulation {
    /// SPH particles
    pub particles: Vec<SPHParticle>,
    /// Simulation parameters
    pub parameters: SPHParameters,
    /// Fluid type properties
    pub fluid_type: FluidType,
    /// Spatial grid for neighbor searches
    pub spatial_grid: SpatialGrid,
    /// Performance metrics
    pub metrics: SPHMetrics,
}

/// Spatial grid for efficient neighbor searches
#[derive(Debug)]
pub struct SpatialGrid {
    /// Grid cell size (typically smoothing length)
    pub cell_size: f32,
    /// Grid dimensions
    pub width: usize,
    pub height: usize,
    /// Grid cells containing particle indices
    pub cells: Vec<Vec<usize>>,
    /// Grid bounds
    pub min_bounds: Vec2,
    pub max_bounds: Vec2,
}

/// Performance metrics for SPH simulation
#[derive(Debug, Clone, Default)]
pub struct SPHMetrics {
    pub neighbor_search_time_us: f32,
    pub density_calculation_time_us: f32,
    pub force_calculation_time_us: f32,
    pub integration_time_us: f32,
    pub total_particles: usize,
    pub avg_neighbors_per_particle: f32,
    pub max_neighbors_per_particle: usize,
    pub simulation_stability_score: f32,
}

/// Boundary conditions for SPH simulation
#[derive(Debug, Clone, Copy)]
pub enum BoundaryType {
    /// Fixed wall boundary
    Wall,
    /// Periodic boundary (wrap-around)
    Periodic,
    /// Open boundary (particles can escape)
    Open,
    /// Moving boundary with velocity
    Moving {
        velocity: Vec2,
        boundary_normal: Vec2,
    },
}

/// Fluid domain with boundaries
#[derive(Debug)]
pub struct FluidDomain {
    /// Domain bounds
    pub min_bounds: Vec2,
    pub max_bounds: Vec2,
    /// Boundary conditions for each side
    pub left_boundary: BoundaryType,
    pub right_boundary: BoundaryType,
    pub bottom_boundary: BoundaryType,
    pub top_boundary: BoundaryType,
    /// Domain geometry (obstacles, etc.)
    pub obstacles: Vec<Obstacle>,
}

/// Obstacle in the fluid domain
#[derive(Debug, Clone)]
pub struct Obstacle {
    /// Obstacle shape
    pub shape: ObstacleShape,
    /// Whether the obstacle is solid
    pub is_solid: bool,
    /// Obstacle velocity (for moving obstacles)
    pub velocity: Vec2,
}

/// Different obstacle shapes
#[derive(Debug, Clone)]
pub enum ObstacleShape {
    /// Circular obstacle
    Circle { center: Vec2, radius: f32 },
    /// Rectangular obstacle
    Rectangle {
        center: Vec2,
        width: f32,
        height: f32,
        rotation: f32,
    },
    /// Line segment obstacle
    LineSegment {
        start: Vec2,
        end: Vec2,
        thickness: f32,
    },
}

impl SPHSimulation {
    /// Create new SPH simulation
    pub fn new(fluid_type: FluidType, parameters: SPHParameters) -> Self {
        let spatial_grid = SpatialGrid::new(parameters.smoothing_length);

        Self {
            particles: Vec::new(),
            parameters,
            fluid_type,
            spatial_grid,
            metrics: SPHMetrics::default(),
        }
    }

    /// Create SPH simulation with default water properties
    pub fn create_water_system(width: f32, height: f32, particle_spacing: f32) -> Self {
        let params = SPHParameters {
            smoothing_length: particle_spacing * 2.0,
            rest_density: 1000.0, // Water density in kg/m³
            stiffness: 200.0,
            viscosity: 0.1,
            surface_tension: 0.0728, // Water surface tension
            gas_constant: 2000.0,
            max_acceleration: 100.0,
            time_step: 0.001,
            density_kernel: SPHKernelType::Poly6,
            force_kernel: SPHKernelType::Spiky,
        };

        let mut simulation = SPHSimulation::new(FluidType::Water, params);
        simulation.initialize_particles(width, height, particle_spacing);
        simulation
    }

    /// Initialize particles in a grid pattern
    pub fn initialize_particles(&mut self, width: f32, height: f32, spacing: f32) {
        let cols = (width / spacing) as usize;
        let rows = (height / spacing) as usize;
        let margin = spacing * 2.0;

        for row in 0..rows {
            for col in 0..cols {
                let x = margin + col as f32 * spacing;
                let y = margin + row as f32 * spacing;

                let particle = Particle::new(
                    Vec2::from_xy(x, y),
                    Vec2::zero(),
                    1.0,
                    spacing * 0.5,
                    0.99,
                    (row * cols + col) as u64,
                );

                let sph_particle = SPHParticle {
                    particle,
                    density: self.parameters.rest_density,
                    pressure: 0.0,
                    pressure_force: Vec2::zero(),
                    viscosity_force: Vec2::zero(),
                    surface_force: Vec2::zero(),
                    cumulative_density: 0.0,
                    is_boundary: false,
                    mass_scale: self.get_mass_scale(),
                };

                self.particles.push(sph_particle);
            }
        }
    }

    /// Get mass scaling factor based on fluid type
    fn get_mass_scale(&self) -> f32 {
        match self.fluid_type {
            FluidType::Water => 1.0,
            FluidType::Oil => 0.8,
            FluidType::Honey => 1.4,
            FluidType::Mercury => 13.6,
            FluidType::Custom => 1.0,
        }
    }

    /// Update SPH simulation for one time step
    pub fn update(&mut self, external_forces: &[Vec2]) {
        let start_time = std::time::Instant::now();

        // Build spatial grid
        self.build_spatial_grid();

        // Calculate densities
        self.calculate_densities();

        // Calculate pressures
        self.calculate_pressures();

        // Calculate forces
        self.calculate_forces(external_forces);

        // Integrate particles
        self.integrate_particles();

        // Handle boundaries
        self.handle_boundaries();

        // Update metrics
        let update_time = start_time.elapsed().as_micros() as f32;
        self.update_metrics(update_time);
    }

    /// Build spatial grid for neighbor searches
    fn build_spatial_grid(&mut self) {
        let grid_start = std::time::Instant::now();

        // Clear existing grid
        self.spatial_grid.clear();

        // Insert particles into grid
        for (i, particle) in self.particles.iter().enumerate() {
            self.spatial_grid
                .insert_particle(i, &particle.particle.position);
        }

        let grid_time = grid_start.elapsed().as_micros() as f32;
        self.metrics.neighbor_search_time_us = grid_time;
    }

    /// Calculate densities using SPH kernel
    fn calculate_densities(&mut self) {
        let density_start = std::time::Instant::now();

        for i in 0..self.particles.len() {
            let mut density = 0.0;
            let particle_pos = self.particles[i].particle.position;

            // Get neighboring particles
            let neighbors = self
                .spatial_grid
                .get_neighbors(&particle_pos, self.parameters.smoothing_length);

            for &j in &neighbors {
                if i != j {
                    let r = self.particles[j].particle.position - particle_pos;
                    let distance = r.length();

                    if distance < self.parameters.smoothing_length {
                        density += self.kernel_density(distance);
                    }
                }
            }

            // Add self-contribution
            density += self.kernel_density(0.0);

            self.particles[i].density = density;
            self.particles[i].cumulative_density = density;
        }

        let density_time = density_start.elapsed().as_micros() as f32;
        self.metrics.density_calculation_time_us = density_time;
    }

    /// Calculate pressures using equation of state
    fn calculate_pressures(&mut self) {
        for particle in &mut self.particles {
            let density_ratio =
                particle.density / particle.mass_scale / self.parameters.rest_density;
            let pressure = self.parameters.stiffness * (density_ratio.powf(7.0) - 1.0);
            particle.pressure = pressure.max(0.0); // No negative pressure
        }
    }

    /// Calculate forces using SPH
    fn calculate_forces(&mut self, external_forces: &[Vec2]) {
        let force_start = std::time::Instant::now();

        // Reset forces
        for particle in &mut self.particles {
            particle.pressure_force = Vec2::zero();
            particle.viscosity_force = Vec2::zero();
            particle.surface_force = Vec2::zero();
        }

        // Collect particle data first to avoid borrow conflicts
        let particle_data: Vec<_> = self
            .particles
            .iter()
            .map(|p| {
                (
                    p.particle.position,
                    p.particle.velocity,
                    p.density,
                    p.pressure,
                    p.mass_scale,
                )
            })
            .collect();

        // Calculate pairwise forces using collected data
        for i in 0..self.particles.len() {
            let particle_pos_i = particle_data[i].0;
            let neighbors = self
                .spatial_grid
                .get_neighbors(&particle_pos_i, self.parameters.smoothing_length);

            for &j in &neighbors {
                if i != j {
                    let particle_pos_j = particle_data[j].0;
                    let particle_vel_j = particle_data[j].1;
                    let particle_density_j = particle_data[j].2;
                    let particle_pressure_j = particle_data[j].3;
                    let particle_mass_scale_j = particle_data[j].4;

                    let r = particle_pos_j - particle_pos_i;
                    let distance = r.length();

                    if distance > 1e-6 && distance < self.parameters.smoothing_length {
                        let normalized_r = r / distance;

                        // Create temporary SPHParticle references for force calculations
                        let temp_particle_i = SPHParticle {
                            particle: Particle {
                                position: particle_pos_i,
                                velocity: particle_data[i].1,
                                mass: 1.0,
                                radius: 1.0,
                                damping: 1.0,
                                restitution: 1.0,
                                friction: 1.0,
                                particle_id: 0,
                                physics_flags: crate::physics::particle::PhysicsFlags {
                                    gpu_processing: false,
                                    npu_prediction: false,
                                    simd_optimization: true,
                                    spatial_partitioning: true,
                                },
                            },
                            density: particle_data[i].2,
                            pressure: particle_data[i].3,
                            pressure_force: Vec2::zero(),
                            viscosity_force: Vec2::zero(),
                            surface_force: Vec2::zero(),
                            cumulative_density: 0.0,
                            is_boundary: false,
                            mass_scale: particle_data[i].4,
                        };

                        let temp_particle_j = SPHParticle {
                            particle: Particle {
                                position: particle_pos_j,
                                velocity: particle_vel_j,
                                mass: 1.0,
                                radius: 1.0,
                                damping: 1.0,
                                restitution: 1.0,
                                friction: 1.0,
                                particle_id: 0,
                                physics_flags: crate::physics::particle::PhysicsFlags {
                                    gpu_processing: false,
                                    npu_prediction: false,
                                    simd_optimization: true,
                                    spatial_partitioning: true,
                                },
                            },
                            density: particle_density_j,
                            pressure: particle_pressure_j,
                            pressure_force: Vec2::zero(),
                            viscosity_force: Vec2::zero(),
                            surface_force: Vec2::zero(),
                            cumulative_density: 0.0,
                            is_boundary: false,
                            mass_scale: particle_mass_scale_j,
                        };

                        // Pressure force
                        let pressure_force = self.calculate_pressure_force(
                            &temp_particle_i,
                            &temp_particle_j,
                            distance,
                            normalized_r,
                        );

                        // Viscosity force
                        let viscosity_force = self.calculate_viscosity_force(
                            &temp_particle_i,
                            &temp_particle_j,
                            distance,
                            normalized_r,
                        );

                        // Surface tension force
                        let surface_force = self.calculate_surface_force(
                            &temp_particle_i,
                            &temp_particle_j,
                            distance,
                            normalized_r,
                        );

                        // Accumulate forces (symmetric) - now safe since we have separate mutable access
                        self.particles[i].pressure_force += pressure_force;
                        self.particles[j].pressure_force -= pressure_force;

                        self.particles[i].viscosity_force += viscosity_force;
                        self.particles[j].viscosity_force -= viscosity_force;

                        self.particles[i].surface_force += surface_force;
                        self.particles[j].surface_force -= surface_force;
                    }
                }
            }
        }

        let force_time = force_start.elapsed().as_micros() as f32;
        self.metrics.force_calculation_time_us = force_time;
    }

    /// Calculate pressure force between two particles
    fn calculate_pressure_force(
        &self,
        p1: &SPHParticle,
        p2: &SPHParticle,
        distance: f32,
        direction: Vec2,
    ) -> Vec2 {
        let avg_pressure = (p1.pressure + p2.pressure) * 0.5;
        let grad_kernel = self.kernel_gradient(distance);

        -direction * grad_kernel * avg_pressure
    }

    /// Calculate viscosity force between two particles
    fn calculate_viscosity_force(
        &self,
        p1: &SPHParticle,
        p2: &SPHParticle,
        distance: f32,
        direction: Vec2,
    ) -> Vec2 {
        let vel_diff = p2.particle.velocity - p1.particle.velocity;
        let laplacian_kernel = self.kernel_laplacian(distance);

        vel_diff * laplacian_kernel * self.parameters.viscosity
    }

    /// Calculate surface tension force between two particles
    fn calculate_surface_force(
        &self,
        p1: &SPHParticle,
        p2: &SPHParticle,
        distance: f32,
        direction: Vec2,
    ) -> Vec2 {
        let density_ratio1 = p1.density / p1.mass_scale / self.parameters.rest_density;
        let density_ratio2 = p2.density / p2.mass_scale / self.parameters.rest_density;

        let color_field = (density_ratio1 - 1.0).abs() + (density_ratio2 - 1.0).abs();

        if color_field < 0.1 {
            // Near surface
            let grad_kernel = self.kernel_gradient(distance);
            -direction * grad_kernel * color_field * self.parameters.surface_tension
        } else {
            Vec2::zero()
        }
    }

    /// SPH kernel for density calculation
    fn kernel_density(&self, distance: f32) -> f32 {
        match self.parameters.density_kernel {
            SPHKernelType::Poly6 => self.poly6_kernel(distance),
            SPHKernelType::Gaussian => self.gaussian_kernel(distance),
            SPHKernelType::CubicSpline => self.cubic_spline_kernel(distance),
            SPHKernelType::WendlandC2 => self.wendland_c2_kernel(distance),
            _ => self.poly6_kernel(distance),
        }
    }

    /// SPH gradient kernel for force calculation
    fn kernel_gradient(&self, distance: f32) -> f32 {
        match self.parameters.force_kernel {
            SPHKernelType::Spiky => self.spiky_gradient_kernel(distance),
            SPHKernelType::WendlandC2 => self.wendland_c2_gradient_kernel(distance),
            _ => self.spiky_gradient_kernel(distance),
        }
    }

    /// SPH Laplacian kernel for viscosity
    fn kernel_laplacian(&self, distance: f32) -> f32 {
        match self.parameters.force_kernel {
            SPHKernelType::Viscosity => self.viscosity_laplacian_kernel(distance),
            _ => self.viscosity_laplacian_kernel(distance),
        }
    }

    /// Poly6 kernel (density calculation)
    fn poly6_kernel(&self, distance: f32) -> f32 {
        if distance >= self.parameters.smoothing_length {
            return 0.0;
        }

        let h = self.parameters.smoothing_length;
        let q = distance / h;
        let coefficient = 315.0 / (64.0 * std::f32::consts::PI * h.powi(9));
        coefficient * (h.powi(2) - distance.powi(2)).powi(3)
    }

    /// Spiky gradient kernel (pressure force)
    fn spiky_gradient_kernel(&self, distance: f32) -> f32 {
        if distance >= self.parameters.smoothing_length || distance <= 1e-6 {
            return 0.0;
        }

        let h = self.parameters.smoothing_length;
        let coefficient = -45.0 / (std::f32::consts::PI * h.powi(6));
        coefficient * (h - distance).powi(2)
    }

    /// Viscosity Laplacian kernel
    fn viscosity_laplacian_kernel(&self, distance: f32) -> f32 {
        if distance >= self.parameters.smoothing_length {
            return 0.0;
        }

        let h = self.parameters.smoothing_length;
        let coefficient = 45.0 / (std::f32::consts::PI * h.powi(6));
        coefficient * (h - distance)
    }

    /// Gaussian kernel
    fn gaussian_kernel(&self, distance: f32) -> f32 {
        let h = self.parameters.smoothing_length;
        let coefficient = 1.0 / (h.powi(2) * std::f32::consts::PI);
        coefficient * (-distance.powi(2) / (2.0 * h.powi(2))).exp()
    }

    /// Cubic spline kernel
    fn cubic_spline_kernel(&self, distance: f32) -> f32 {
        let h = self.parameters.smoothing_length;
        let q = distance / h;

        if q >= 2.0 {
            0.0
        } else if q >= 1.0 {
            let coefficient = 1.0 / (4.0 * std::f32::consts::PI * h.powi(3));
            coefficient * (2.0 - q).powi(3)
        } else {
            let coefficient = 1.0 / (4.0 * std::f32::consts::PI * h.powi(3));
            coefficient * (1.0 + 1.5 * q * q * (1.5 - q))
        }
    }

    /// Wendland C2 kernel
    fn wendland_c2_kernel(&self, distance: f32) -> f32 {
        let h = self.parameters.smoothing_length;
        let q = distance / h;

        if q >= 1.0 {
            return 0.0;
        }

        let coefficient = 21.0 / (2.0 * std::f32::consts::PI * h.powi(3));
        coefficient * (1.0 - q).powi(4) * (1.0 + 4.0 * q)
    }

    /// Wendland C2 gradient kernel
    fn wendland_c2_gradient_kernel(&self, distance: f32) -> f32 {
        let h = self.parameters.smoothing_length;
        let q = distance / h;

        if q >= 1.0 || distance <= 1e-6 {
            return 0.0;
        }

        let coefficient = -105.0 / (2.0 * std::f32::consts::PI * h.powi(4));
        coefficient * (1.0 - q).powi(3)
    }

    /// Integrate particle positions using Verlet integration
    fn integrate_particles(&mut self) {
        let integration_start = std::time::Instant::now();

        let dt = self.parameters.time_step;
        let dt2 = dt * dt;

        for particle in &mut self.particles {
            // Calculate total acceleration
            let mut acceleration =
                particle.pressure_force + particle.viscosity_force + particle.surface_force;

            // Apply maximum acceleration limit
            let acc_magnitude = acceleration.length();
            if acc_magnitude > self.parameters.max_acceleration {
                acceleration = acceleration * (self.parameters.max_acceleration / acc_magnitude);
            }

            // Verlet integration: new_pos = current_pos + (current_pos - previous_pos) + acceleration * dt²
            let current_pos = particle.particle.position;
            let previous_pos = particle.particle.position - particle.particle.velocity * dt; // approximation
            let new_pos = current_pos + (current_pos - previous_pos) + acceleration * dt2;

            // Update velocity
            particle.particle.velocity = new_pos - current_pos;
            particle.particle.position = new_pos;
        }

        let integration_time = integration_start.elapsed().as_micros() as f32;
        self.metrics.integration_time_us = integration_time;
    }

    /// Handle boundary conditions
    fn handle_boundaries(&mut self) {
        for particle in &mut self.particles {
            // Apply simple boundary handling (can be enhanced with proper collision detection)
            if particle.particle.position.x() < 0.0 {
                particle.particle.position.set_x(0.0);
                particle
                    .particle
                    .velocity
                    .set_x(-particle.particle.velocity.x() * 0.5); // Damp reflection
            }

            if particle.particle.position.x() > self.spatial_grid.max_bounds.x() {
                particle
                    .particle
                    .position
                    .set_x(self.spatial_grid.max_bounds.x());
                particle
                    .particle
                    .velocity
                    .set_x(-particle.particle.velocity.x() * 0.5);
            }

            if particle.particle.position.y() < 0.0 {
                particle.particle.position.set_y(0.0);
                particle
                    .particle
                    .velocity
                    .set_y(-particle.particle.velocity.y() * 0.5);
            }

            if particle.particle.position.y() > self.spatial_grid.max_bounds.y() {
                particle
                    .particle
                    .position
                    .set_y(self.spatial_grid.max_bounds.y());
                particle
                    .particle
                    .velocity
                    .set_y(-particle.particle.velocity.y() * 0.5);
            }
        }
    }

    /// Update performance metrics
    fn update_metrics(&mut self, total_time: f32) {
        self.metrics.total_particles = self.particles.len();

        // Calculate average neighbors
        let mut total_neighbors = 0;
        let mut max_neighbors = 0;

        for particle in &self.particles {
            let neighbors = self.spatial_grid.get_neighbors(
                &particle.particle.position,
                self.parameters.smoothing_length,
            );
            total_neighbors += neighbors.len() - 1; // Exclude self
            max_neighbors = max_neighbors.max(neighbors.len() - 1);
        }

        if !self.particles.is_empty() {
            self.metrics.avg_neighbors_per_particle =
                total_neighbors as f32 / self.particles.len() as f32;
            self.metrics.max_neighbors_per_particle = max_neighbors;
        }

        // Calculate stability score based on density variation
        let mut density_variation = 0.0;
        let target_density = self.parameters.rest_density;

        for particle in &self.particles {
            density_variation += ((particle.density - target_density) / target_density).abs();
        }

        if !self.particles.is_empty() {
            let avg_variation = density_variation / self.particles.len() as f32;
            self.metrics.simulation_stability_score = (1.0 - avg_variation.min(1.0)).max(0.0);
        }
    }

    /// Get SPH particles for rendering or collision detection
    pub fn get_particles(&self) -> Vec<&Particle> {
        self.particles.iter().map(|p| &p.particle).collect()
    }

    /// Add external force to all particles
    pub fn apply_external_force(&mut self, force: Vec2) {
        for particle in &mut self.particles {
            particle.particle.velocity += force * self.parameters.time_step;
        }
    }

    /// Get simulation metrics
    pub fn get_metrics(&self) -> &SPHMetrics {
        &self.metrics
    }

    /// Reset simulation to initial state
    pub fn reset(&mut self) {
        for particle in &mut self.particles {
            particle.particle.velocity = Vec2::zero();
            particle.density = self.parameters.rest_density;
            particle.pressure = 0.0;
            particle.pressure_force = Vec2::zero();
            particle.viscosity_force = Vec2::zero();
            particle.surface_force = Vec2::zero();
        }
    }
}

impl SpatialGrid {
    /// Create new spatial grid
    pub fn new(cell_size: f32) -> Self {
        let width = 100; // Default grid size
        let height = 100;

        Self {
            cell_size,
            width,
            height,
            cells: vec![Vec::new(); width * height],
            min_bounds: Vec2::zero(),
            max_bounds: Vec2::from_xy(width as f32 * cell_size, height as f32 * cell_size),
        }
    }

    /// Clear the spatial grid
    pub fn clear(&mut self) {
        for cell in &mut self.cells {
            cell.clear();
        }
    }

    /// Insert particle into spatial grid
    pub fn insert_particle(&mut self, particle_index: usize, position: &Vec2) {
        let (col, row) = self.get_grid_coords(position);
        if col < self.width && row < self.height {
            let cell_index = row * self.width + col;
            self.cells[cell_index].push(particle_index);
        }
    }

    /// Get neighboring particles within search radius
    pub fn get_neighbors(&self, position: &Vec2, search_radius: f32) -> Vec<usize> {
        let mut neighbors = Vec::new();
        let (center_col, center_row) = self.get_grid_coords(position);

        let search_cols = (search_radius / self.cell_size).ceil() as i32;
        let search_rows = (search_radius / self.cell_size).ceil() as i32;

        for row in (center_row as i32 - search_rows)..=(center_row as i32 + search_rows) {
            for col in (center_col as i32 - search_cols)..=(center_col as i32 + search_cols) {
                if col >= 0 && col < self.width as i32 && row >= 0 && row < self.height as i32 {
                    let cell_index = row as usize * self.width + col as usize;
                    neighbors.extend(&self.cells[cell_index]);
                }
            }
        }

        neighbors
    }

    /// Convert world position to grid coordinates
    fn get_grid_coords(&self, position: &Vec2) -> (usize, usize) {
        let col = (position.x() / self.cell_size).floor() as usize;
        let row = (position.y() / self.cell_size).floor() as usize;
        (col.min(self.width - 1), row.min(self.height - 1))
    }
}

impl FluidDomain {
    /// Create new fluid domain
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            min_bounds: Vec2::zero(),
            max_bounds: Vec2::from_xy(width, height),
            left_boundary: BoundaryType::Wall,
            right_boundary: BoundaryType::Wall,
            bottom_boundary: BoundaryType::Wall,
            top_boundary: BoundaryType::Open,
            obstacles: Vec::new(),
        }
    }

    /// Add obstacle to the domain
    pub fn add_obstacle(&mut self, obstacle: Obstacle) {
        self.obstacles.push(obstacle);
    }

    /// Check if point is inside domain
    pub fn is_inside_domain(&self, position: &Vec2) -> bool {
        position.x() >= self.min_bounds.x()
            && position.x() <= self.max_bounds.x()
            && position.y() >= self.min_bounds.y()
            && position.y() <= self.max_bounds.y()
    }

    /// Check if position collides with obstacles
    pub fn check_obstacle_collision(&self, position: &Vec2, radius: f32) -> bool {
        for obstacle in &self.obstacles {
            match &obstacle.shape {
                ObstacleShape::Circle {
                    center,
                    radius: obs_radius,
                } => {
                    let distance = (position - center).length();
                    if distance < radius + obs_radius {
                        return true;
                    }
                }
                ObstacleShape::Rectangle {
                    center,
                    width,
                    height,
                    ..
                } => {
                    let half_width = width / 2.0;
                    let half_height = height / 2.0;
                    if position.x() >= center.x() - half_width - radius
                        && position.x() <= center.x() + half_width + radius
                        && position.y() >= center.y() - half_height - radius
                        && position.y() <= center.y() + half_height + radius
                    {
                        return true;
                    }
                }
                ObstacleShape::LineSegment {
                    start,
                    end,
                    thickness: _,
                } => {
                    let normal = calculate_line_segment_normal(start, end, position);
                    // For collision detection, we just need to return true if collision occurs
                    let distance = calculate_point_to_line_distance(position, start, end);
                    if distance <= radius {
                        return true;
                    }
                }
            }
        }
        false
    }
}

/// Calculate normal vector for line segment
fn calculate_line_segment_normal(start: &Vec2, end: &Vec2, collision_point: &Vec2) -> Vec2 {
    // Calculate direction vector
    let direction = Vec2::new(end.x() - start.x(), end.y() - start.y());

    // Calculate perpendicular (normal) vector
    let mut normal = Vec2::new(-direction.y(), direction.x());

    // Ensure normal points away from collision point
    let to_collision = Vec2::new(
        collision_point.x() - start.x(),
        collision_point.y() - start.y(),
    );
    if normal.dot(&to_collision) < 0.0 {
        normal = normal.negate();
    }
    normal
}

/// Calculate the shortest distance from a point to a line segment
fn calculate_point_to_line_distance(point: &Vec2, start: &Vec2, end: &Vec2) -> f32 {
    let line_vec = Vec2::new(end.x() - start.x(), end.y() - start.y());
    let point_vec = Vec2::new(point.x() - start.x(), point.y() - start.y());

    let line_length_squared = line_vec.dot(&line_vec);

    // Handle degenerate line segment (start == end)
    if line_length_squared == 0.0 {
        return point_vec.length();
    }

    // Project point onto line and find closest point
    let t = (point_vec.dot(&line_vec) / line_length_squared)
        .max(0.0_f64)
        .min(1.0_f64);
    let closest_point = Vec2::new(start.x() + t * line_vec.x(), start.y() + t * line_vec.y());

    (point - &closest_point).length()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::vector::Vec2;

    #[test]
    fn test_sph_simulation_creation() {
        let params = SPHParameters {
            smoothing_length: 2.0,
            rest_density: 1000.0,
            stiffness: 200.0,
            viscosity: 0.1,
            surface_tension: 0.0728,
            gas_constant: 2000.0,
            max_acceleration: 100.0,
            time_step: 0.001,
            density_kernel: SPHKernelType::Poly6,
            force_kernel: SPHKernelType::Spiky,
        };

        let simulation = SPHSimulation::new(FluidType::Water, params);
        assert_eq!(simulation.fluid_type, FluidType::Water);
        assert_eq!(simulation.particles.len(), 0);
    }

    #[test]
    fn test_water_system_initialization() {
        let simulation = SPHSimulation::create_water_system(10.0, 10.0, 1.0);
        assert_eq!(simulation.fluid_type, FluidType::Water);
        assert!(!simulation.particles.is_empty());
        assert_eq!(simulation.particles.len(), 64); // 8x8 grid
    }

    #[test]
    fn test_spatial_grid_creation() {
        let grid = SpatialGrid::new(2.0);
        assert_eq!(grid.cell_size, 2.0);
        assert_eq!(grid.width, 100);
        assert_eq!(grid.height, 100);
    }

    #[test]
    fn test_poly6_kernel() {
        let params = SPHParameters {
            smoothing_length: 2.0,
            rest_density: 1000.0,
            stiffness: 200.0,
            viscosity: 0.1,
            surface_tension: 0.0728,
            gas_constant: 2000.0,
            max_acceleration: 100.0,
            time_step: 0.001,
            density_kernel: SPHKernelType::Poly6,
            force_kernel: SPHKernelType::Spiky,
        };

        let simulation = SPHSimulation::new(FluidType::Water, params);

        // Test kernel values
        assert!(simulation.kernel_density(0.0) > 0.0);
        assert!(simulation.kernel_density(1.0) > 0.0);
        assert_eq!(simulation.kernel_density(2.0), 0.0); // At smoothing length
        assert_eq!(simulation.kernel_density(3.0), 0.0); // Beyond smoothing length
    }

    #[test]
    fn test_fluid_domain() {
        let mut domain = FluidDomain::new(100.0, 100.0);

        // Test inside domain
        let position = Vec2::from_xy(50.0, 50.0);
        assert!(domain.is_inside_domain(&position));

        // Test outside domain
        let position = Vec2::from_xy(150.0, 150.0);
        assert!(!domain.is_inside_domain(&position));

        // Add obstacle
        let obstacle = Obstacle {
            shape: ObstacleShape::Circle {
                center: Vec2::from_xy(50.0, 50.0),
                radius: 10.0,
            },
            is_solid: true,
            velocity: Vec2::zero(),
        };
        domain.add_obstacle(obstacle);
        assert_eq!(domain.obstacles.len(), 1);
    }

    #[test]
    fn test_sph_particle_properties() {
        let particle = SPHParticle {
            particle: Particle::new(Vec2::zero(), Vec2::zero(), 1.0, 1.0, 1.0, 0),
            density: 1000.0,
            pressure: 0.0,
            pressure_force: Vec2::zero(),
            viscosity_force: Vec2::zero(),
            surface_force: Vec2::zero(),
            cumulative_density: 1000.0,
            is_boundary: false,
            mass_scale: 1.0,
        };

        assert_eq!(particle.density, 1000.0);
        assert_eq!(particle.pressure, 0.0);
        assert_eq!(particle.is_boundary, false);
    }
}
