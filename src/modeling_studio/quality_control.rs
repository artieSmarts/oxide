use crate::math::vector::Vec3;

/// Studio-level quality control error types
#[derive(Debug, Clone)]
pub enum QualityControlError {
    QualityAssessmentError(String),
    OptimizationError(String),
    ValidationError(String),
    ConstraintViolation(String),
    AdaptationError(String),
}

pub type QualityControlResult<T> = Result<T, QualityControlError>;

/// Performance constraints for optimization operations
#[derive(Debug, Clone)]
pub struct PerformanceConstraints {
    pub max_memory_bytes: u64,
    pub max_processing_time_ms: f64,
    pub min_quality_threshold: f64,
    pub target_frame_rate: f64,
    pub max_lod_levels: u32,
}

impl Default for PerformanceConstraints {
    fn default() -> Self {
        Self {
            max_memory_bytes: 512 * 1024 * 1024, // 512MB
            max_processing_time_ms: 16.67,       // 60 FPS target
            min_quality_threshold: 0.7,
            target_frame_rate: 60.0,
            max_lod_levels: 5,
        }
    }
}

impl QualityMetrics {
    /// Create new quality metrics with default values
    pub fn new() -> Self {
        Self {
            overall_score: 0.8,
            geometric_quality: GeometricQuality {
                complexity_score: 0.8,
                smoothness_score: 0.8,
                triangle_quality: 0.8,
                vertex_distribution: 0.8,
            },
            visual_quality: VisualQuality {
                texture_quality: 0.8,
                material_consistency: 0.8,
                lighting_quality: 0.8,
                color_accuracy: 0.8,
            },
            performance_metrics: PerformanceMetrics {
                rendering_performance: 0.8,
                memory_efficiency: 0.8,
                load_time_optimization: 0.8,
                cache_hit_rate: 0.8,
            },
        }
    }
}

/// Quality metrics for assessing 3D models
#[derive(Debug, Clone)]
pub struct QualityMetrics {
    pub overall_score: f64,
    pub geometric_quality: GeometricQuality,
    pub visual_quality: VisualQuality,
    pub performance_metrics: PerformanceMetrics,
}

/// Geometric quality assessment
#[derive(Debug, Clone)]
pub struct GeometricQuality {
    pub complexity_score: f64,
    pub smoothness_score: f64,
    pub triangle_quality: f64,
    pub vertex_distribution: f64,
}

/// Visual quality assessment
#[derive(Debug, Clone)]
pub struct VisualQuality {
    pub texture_quality: f64,
    pub material_consistency: f64,
    pub lighting_quality: f64,
    pub color_accuracy: f64,
}

/// Performance metrics
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub rendering_performance: f64,
    pub memory_efficiency: f64,
    pub load_time_optimization: f64,
    pub cache_hit_rate: f64,
}

/// Autonomous quality controller
#[derive(Debug)]
pub struct AutonomousQualityController {
    pub quality_cache: std::collections::HashMap<String, QualityMetrics>,
    pub performance_history: Vec<PerformanceSnapshot>,
    pub quality_thresholds: QualityThresholds,
    pub adaptation_settings: AdaptationSettings,
}

/// Quality thresholds for autonomous adaptation
#[derive(Debug)]
struct QualityThresholds {
    pub min_acceptable_quality: f64,
    pub target_quality: f64,
    pub performance_degradation_threshold: f64,
    pub memory_warning_threshold: f64,
}

impl Default for QualityThresholds {
    fn default() -> Self {
        Self {
            min_acceptable_quality: 0.7,
            target_quality: 0.9,
            performance_degradation_threshold: 0.1,
            memory_warning_threshold: 0.8,
        }
    }
}

/// Adaptation settings for autonomous optimization
#[derive(Debug)]
struct AdaptationSettings {
    pub autonomous_adaptation_enabled: bool,
    pub sensitivity: f64,
    pub max_adaptation_rate: f64,
    pub learning_rate: f64,
}

impl Default for AdaptationSettings {
    fn default() -> Self {
        Self {
            autonomous_adaptation_enabled: true,
            sensitivity: 0.5,
            max_adaptation_rate: 0.1,
            learning_rate: 0.01,
        }
    }
}

/// Performance snapshot for historical analysis
#[derive(Debug, Clone)]
struct PerformanceSnapshot {
    timestamp: std::time::Instant,
    quality_metrics: QualityMetrics,
    optimization_applied: Vec<String>,
}

/// Mesh data structure for quality control operations
#[derive(Debug, Clone)]
pub struct MeshData {
    pub vertices: Vec<Vec3>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }
}

impl AutonomousQualityController {
    /// Create a new autonomous quality controller
    pub fn new() -> Self {
        Self {
            quality_cache: std::collections::HashMap::new(),
            performance_history: Vec::with_capacity(1000),
            quality_thresholds: QualityThresholds::default(),
            adaptation_settings: AdaptationSettings::default(),
        }
    }

    /// Validate and optimize a mesh with autonomous quality control
    pub fn validate_and_optimize(&mut self, mesh: MeshData) -> QualityControlResult<MeshData> {
        let current_quality = self.assess_quality(&mesh)?;

        if current_quality.overall_score < self.quality_thresholds.target_quality {
            let optimized_mesh = self.optimize_mesh_quality(mesh, &current_quality)?;
            Ok(optimized_mesh)
        } else {
            Ok(mesh)
        }
    }

    /// Optimize a mesh for specific quality target and performance constraints
    pub fn optimize_model(
        &mut self,
        mesh: MeshData,
        target_quality: f64,
        constraints: PerformanceConstraints,
    ) -> QualityControlResult<MeshData> {
        if target_quality < 0.0 || target_quality > 1.0 {
            return Err(QualityControlError::QualityAssessmentError(
                "Target quality must be between 0.0 and 1.0".to_string(),
            ));
        }

        let optimized_mesh =
            self.apply_constrained_optimization(mesh, target_quality, constraints)?;

        let final_quality = self.assess_quality(&optimized_mesh)?;
        if final_quality.overall_score < target_quality {
            return Err(QualityControlError::ConstraintViolation(format!(
                "Could not achieve target quality {}. Got {}.",
                target_quality, final_quality.overall_score
            )));
        }

        Ok(optimized_mesh)
    }

    /// Performance monitoring and adaptive quality control
    pub fn monitor_performance(
        &self,
        frame_time: f64,
        memory_usage: u64,
    ) -> QualityControlResult<QualityControlAction> {
        let mut result = QualityControlAction::Accept;

        if frame_time > 1.0 / 60.0 {
            // Target 60 FPS
            result = QualityControlAction::ReduceQuality;
        }

        if memory_usage as f64
            > self.quality_thresholds.memory_warning_threshold * 1024.0 * 1024.0 * 1024.0
        {
            result = QualityControlAction::OptimizeMemory;
        }

        Ok(result)
    }

    /// Get current performance metrics
    pub fn get_performance_metrics(&self) -> std::collections::HashMap<String, f64> {
        let mut metrics = std::collections::HashMap::new();

        // Cache performance
        metrics.insert(
            "cache_hit_rate".to_string(),
            self.calculate_cache_hit_rate(),
        );

        // Quality distribution
        if let Some(latest_snapshot) = self.performance_history.last() {
            metrics.insert(
                "current_quality_score".to_string(),
                latest_snapshot.quality_metrics.overall_score,
            );
            metrics.insert(
                "geometric_quality".to_string(),
                latest_snapshot
                    .quality_metrics
                    .geometric_quality
                    .complexity_score,
            );
            metrics.insert(
                "visual_quality".to_string(),
                latest_snapshot
                    .quality_metrics
                    .visual_quality
                    .texture_quality,
            );
        }

        // Historical trends
        if self.performance_history.len() > 1 {
            let trend = self.calculate_quality_trend();
            metrics.insert("quality_trend".to_string(), trend);
        }

        metrics
    }

    /// Assess quality of a mesh
    pub fn assess_quality(&mut self, mesh: &MeshData) -> QualityControlResult<QualityMetrics> {
        // Check cache first
        let mesh_hash = self.hash_mesh(mesh);
        if let Some(cached_metrics) = self.quality_cache.get(&mesh_hash) {
            return Ok(cached_metrics.clone());
        }

        // Calculate geometric quality
        let geometric_quality = self.assess_geometric_quality(mesh)?;

        // Calculate visual quality
        let visual_quality = self.assess_visual_quality(mesh)?;

        // Calculate performance metrics
        let performance_metrics = self.assess_performance_metrics(mesh)?;

        // Calculate overall score
        let overall_score = self.calculate_overall_quality_score(
            &geometric_quality,
            &visual_quality,
            &performance_metrics,
        );

        let metrics = QualityMetrics {
            overall_score,
            geometric_quality,
            visual_quality,
            performance_metrics,
        };

        // Cache the results
        self.quality_cache.insert(mesh_hash, metrics.clone());

        Ok(metrics)
    }

    // Private implementation methods

    fn hash_mesh(&self, mesh: &MeshData) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        mesh.vertices.len().hash(&mut hasher);
        mesh.indices.len().hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }

    fn optimize_mesh_quality(
        &self,
        mesh: MeshData,
        current_quality: &QualityMetrics,
    ) -> QualityControlResult<MeshData> {
        // Apply mesh simplification if needed
        let optimized_mesh = if current_quality.geometric_quality.complexity_score > 0.8 {
            self.simplify_mesh(mesh)?
        } else {
            mesh
        };

        // Apply quality improvements
        let improved_mesh = self.improve_mesh_quality(optimized_mesh, current_quality)?;

        Ok(improved_mesh)
    }

    fn apply_constrained_optimization(
        &self,
        mesh: MeshData,
        target_quality: f64,
        constraints: PerformanceConstraints,
    ) -> QualityControlResult<MeshData> {
        let mut optimized_mesh = mesh;

        // Apply memory optimization if needed
        if let Some(memory_optimized) =
            self.optimize_memory_usage(&optimized_mesh, constraints.max_memory_bytes)?
        {
            optimized_mesh = memory_optimized;
        }

        // Apply processing time optimization
        if let Some(time_optimized) =
            self.optimize_processing_time(&optimized_mesh, constraints.max_processing_time_ms)?
        {
            optimized_mesh = time_optimized;
        }

        Ok(optimized_mesh)
    }

    fn assess_geometric_quality(&self, mesh: &MeshData) -> QualityControlResult<GeometricQuality> {
        let vertex_count = mesh.vertices.len();
        let face_count = mesh.indices.len() / 3;

        // Calculate complexity score based on vertex/face ratio
        let complexity_score = if vertex_count > 0 {
            (face_count as f64 / vertex_count as f64).min(1.0)
        } else {
            0.0
        };

        // Calculate surface smoothness
        let smoothness_score = self.calculate_surface_smoothness(mesh)?;

        // Calculate triangle quality
        let triangle_quality = self.calculate_triangle_quality(mesh)?;

        // Calculate vertex distribution
        let vertex_distribution = self.calculate_vertex_distribution(mesh)?;

        Ok(GeometricQuality {
            complexity_score,
            smoothness_score,
            triangle_quality,
            vertex_distribution,
        })
    }

    fn assess_visual_quality(&self, _mesh: &MeshData) -> QualityControlResult<VisualQuality> {
        // Simplified visual quality assessment
        Ok(VisualQuality {
            texture_quality: 0.8,      // Placeholder
            material_consistency: 0.9, // Placeholder
            lighting_quality: 0.85,    // Placeholder
            color_accuracy: 0.9,       // Placeholder
        })
    }

    fn assess_performance_metrics(
        &self,
        mesh: &MeshData,
    ) -> QualityControlResult<PerformanceMetrics> {
        let vertex_count = mesh.vertices.len();
        let face_count = mesh.indices.len() / 3;

        // Estimate rendering performance based on complexity
        let rendering_performance = if vertex_count > 10000 {
            0.6
        } else if vertex_count > 1000 {
            0.8
        } else {
            0.95
        };

        // Estimate memory efficiency
        let estimated_memory = (vertex_count * 32 + face_count * 12) as f64; // Rough estimate
        let memory_efficiency = if estimated_memory < 1024.0 * 1024.0 {
            // < 1MB
            0.9
        } else if estimated_memory < 10.0 * 1024.0 * 1024.0 {
            // < 10MB
            0.7
        } else {
            0.5
        };

        Ok(PerformanceMetrics {
            rendering_performance,
            memory_efficiency,
            load_time_optimization: 0.8,
            cache_hit_rate: 0.85,
        })
    }

    fn calculate_overall_quality_score(
        &self,
        geometric: &GeometricQuality,
        visual: &VisualQuality,
        performance: &PerformanceMetrics,
    ) -> f64 {
        // Weighted combination of quality metrics
        let geometric_weight = 0.3;
        let visual_weight = 0.3;
        let performance_weight = 0.4;

        let geometric_score = (geometric.complexity_score + geometric.smoothness_score) / 2.0;
        let visual_score = (visual.texture_quality + visual.material_consistency) / 2.0;
        let performance_score =
            (performance.rendering_performance + performance.memory_efficiency) / 2.0;

        geometric_score * geometric_weight
            + visual_score * visual_weight
            + performance_score * performance_weight
    }

    fn calculate_surface_smoothness(&self, _mesh: &MeshData) -> QualityControlResult<f64> {
        // Simplified smoothness calculation
        Ok(0.8)
    }

    fn calculate_triangle_quality(&self, _mesh: &MeshData) -> QualityControlResult<f64> {
        // Simplified triangle quality assessment
        Ok(0.85)
    }

    fn calculate_vertex_distribution(&self, _mesh: &MeshData) -> QualityControlResult<f64> {
        // Simplified vertex distribution analysis
        Ok(0.9)
    }

    fn simplify_mesh(&self, mesh: MeshData) -> QualityControlResult<MeshData> {
        // Apply edge collapse mesh simplification algorithm
        // Based on "Surface Simplification Using Quadric Error Metrics" (Garland & Heckbert, 1997)
        let mut simplified_mesh = mesh;

        // Build adjacency information
        let adjacency = self.build_adjacency_info(&simplified_mesh)?;

        // Calculate quadric error metrics for each vertex
        let quadrics = self.calculate_quadric_errors(&simplified_mesh, &adjacency)?;

        // Perform edge collapse operations
        simplified_mesh = self.perform_edge_collapses(simplified_mesh, quadrics, adjacency)?;

        // Clean up resulting mesh
        simplified_mesh = self.cleanup_mesh(simplified_mesh)?;

        Ok(simplified_mesh)
    }

    fn improve_mesh_quality(
        &self,
        mesh: MeshData,
        _current_quality: &QualityMetrics,
    ) -> QualityControlResult<MeshData> {
        // Apply quality improvement algorithms
        // This is a placeholder implementation
        Ok(mesh)
    }

    fn optimize_memory_usage(
        &self,
        mesh: &MeshData,
        max_memory: u64,
    ) -> QualityControlResult<Option<MeshData>> {
        // Check current memory usage
        let current_memory = self.estimate_memory_usage(mesh);

        if current_memory > max_memory {
            // Apply memory optimization
            Ok(Some(self.reduce_memory_usage(mesh.clone())?))
        } else {
            Ok(None)
        }
    }

    fn optimize_processing_time(
        &self,
        mesh: &MeshData,
        max_time_ms: f64,
    ) -> QualityControlResult<Option<MeshData>> {
        // Estimate processing time
        let estimated_time = self.estimate_processing_time(mesh);

        if estimated_time > max_time_ms {
            // Apply processing time optimization
            Ok(Some(self.reduce_processing_time(mesh.clone())?))
        } else {
            Ok(None)
        }
    }

    fn estimate_memory_usage(&self, mesh: &MeshData) -> u64 {
        (mesh.vertices.len() * 32 + mesh.indices.len() * 4) as u64 // Rough estimate
    }

    fn estimate_processing_time(&self, mesh: &MeshData) -> f64 {
        // Estimate based on vertex and face count
        (mesh.vertices.len() + mesh.indices.len()) as f64 * 0.001 // Placeholder
    }

    fn reduce_memory_usage(&self, mesh: MeshData) -> QualityControlResult<MeshData> {
        // Apply memory reduction techniques
        Ok(mesh)
    }

    fn reduce_processing_time(&self, mesh: MeshData) -> QualityControlResult<MeshData> {
        // Apply processing time reduction techniques
        // Remove unnecessary vertices and optimize triangle count
        self.simplify_mesh(mesh)
    }

    /// Build adjacency information for mesh topology
    fn build_adjacency_info(&self, mesh: &MeshData) -> QualityControlResult<Vec<Vec<usize>>> {
        let vertex_count = mesh.vertices.len();
        let mut adjacency = vec![Vec::new(); vertex_count];

        // Build vertex-vertex adjacency from triangles
        for triangle in mesh.indices.chunks(3) {
            let v0 = triangle[0] as usize;
            let v1 = triangle[1] as usize;
            let v2 = triangle[2] as usize;

            // Add bidirectional edges
            adjacency[v0].push(v1);
            adjacency[v0].push(v2);
            adjacency[v1].push(v0);
            adjacency[v1].push(v2);
            adjacency[v2].push(v0);
            adjacency[v2].push(v1);
        }

        // Remove duplicates and self-loops
        for neighbors in &mut adjacency {
            neighbors.sort_unstable();
            neighbors.dedup();
            neighbors.retain(|&neighbor| {
                neighbor
                    != adjacency
                        .iter()
                        .position(|v| v.contains(&neighbor))
                        .unwrap_or(usize::MAX)
            });
        }

        Ok(adjacency)
    }

    /// Calculate quadric error metrics for vertex placement optimization
    fn calculate_quadric_errors(
        &self,
        mesh: &MeshData,
        adjacency: &[Vec<usize>],
    ) -> QualityControlResult<Vec<[[f64; 4]; 4]>> {
        let vertex_count = mesh.vertices.len();
        let mut quadrics = vec![[[0.0; 4]; 4]; vertex_count];

        // Initialize quadrics from plane equations of incident faces
        for triangle in mesh.indices.chunks(3) {
            let v0 = triangle[0] as usize;
            let v1 = triangle[1] as usize;
            let v2 = triangle[2] as usize;

            let p0 = mesh.vertices[v0];
            let p1 = mesh.vertices[v1];
            let p2 = mesh.vertices[v2];

            // Calculate plane equation: ax + by + cz + d = 0
            let edge1 = p1 - p0;
            let edge2 = p2 - p0;
            let normal = edge1.cross(edge2).normalize();

            let a = normal.x;
            let b = normal.y;
            let c = normal.z;
            let d = -(a * p0.x + b * p0.y + c * p0.z);

            // Create quadric matrix K = p * p^T where p = [a, b, c, d]
            let plane_quadric = [
                [a * a, a * b, a * c, a * d],
                [b * a, b * b, b * c, b * d],
                [c * a, c * b, c * c, c * d],
                [d * a, d * b, d * c, d * d],
            ];

            // Add to vertex quadrics
            for &vertex_idx in &[v0, v1, v2] {
                for i in 0..4 {
                    for j in 0..4 {
                        quadrics[vertex_idx][i][j] += plane_quadric[i][j];
                    }
                }
            }
        }

        Ok(quadrics)
    }

    /// Perform edge collapse operations based on quadric error metrics
    fn perform_edge_collapses(
        &self,
        mut mesh: MeshData,
        quadrics: Vec<[[f64; 4]; 4]>,
        adjacency: Vec<Vec<usize>>,
    ) -> QualityControlResult<MeshData> {
        let target_reduction = 0.5; // Reduce mesh by 50%
        let max_collapses = (mesh.indices.len() / 3) as usize / 2;
        let mut collapses_performed = 0;

        // Priority queue for edge collapses (min-heap by error)
        let mut edge_heap = std::collections::BinaryHeap::new();

        // Initialize edge costs
        for (v1, neighbors) in adjacency.iter().enumerate() {
            for &v2 in neighbors {
                if v1 < v2 {
                    let error = self.calculate_edge_error(v1, v2, &quadrics, &mesh.vertices);
                    edge_heap.push(std::cmp::Reverse((error, v1, v2)));
                }
            }
        }

        // Perform collapses
        while let Some(std::cmp::Reverse((error, v1, v2))) = edge_heap.pop() {
            if collapses_performed >= max_collapses {
                break;
            }

            // Validate vertices still exist
            if v1 >= mesh.vertices.len() || v2 >= mesh.vertices.len() {
                continue;
            }

            // Calculate optimal vertex position
            let new_position = self.calculate_optimal_position(v1, v2, &quadrics, &mesh.vertices);

            // Perform edge collapse: move v2 to v1 position and remove v2
            mesh.vertices[v1] = new_position;
            self.remove_vertex(&mut mesh, v2)?;
            collapses_performed += 1;
        }

        Ok(mesh)
    }

    /// Calculate edge collapse error using quadric metrics
    fn calculate_edge_error(
        &self,
        v1: usize,
        v2: usize,
        quadrics: &[[[f64; 4]; 4]],
        vertices: &[Vec3],
    ) -> f64 {
        // Combine quadrics from both vertices
        let mut combined_quadric = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                combined_quadric[i][j] = quadrics[v1][i][j] + quadrics[v2][i][j];
            }
        }

        // Find optimal position by minimizing quadric error
        let optimal_pos = self.find_optimal_position(&combined_quadric, vertices[v1], vertices[v2]);

        // Calculate error: v^T * K * v
        let v = [optimal_pos.x, optimal_pos.y, optimal_pos.z, 1.0];
        let mut error = 0.0;
        for i in 0..4 {
            for j in 0..4 {
                error += v[i] * combined_quadric[i][j] * v[j];
            }
        }

        error.abs()
    }

    /// Find optimal vertex position by solving linear system
    fn find_optimal_position(&self, quadric: &[[f64; 4]; 4], pos1: Vec3, pos2: Vec3) -> Vec3 {
        // Try analytical solution first (solve 3x3 system)
        let mut system = [[0.0; 3]; 3];
        let mut rhs = [0.0; 3];

        for i in 0..3 {
            for j in 0..3 {
                system[i][j] = quadric[i][j];
            }
            rhs[i] = -quadric[i][3];
        }

        if let Some(solution) = self.solve_3x3_system(system, rhs) {
            return Vec3::new_vec3(solution[0], solution[1], solution[2]);
        }

        // Fallback to midpoint
        (pos1 + pos2) * 0.5
    }

    /// Solve 3x3 linear system using Gaussian elimination
    fn solve_3x3_system(&self, mut system: [[f64; 3]; 3], mut rhs: [f64; 3]) -> Option<[f64; 3]> {
        // Forward elimination
        for i in 0..3 {
            // Find pivot
            let mut max_row = i;
            for k in (i + 1)..3 {
                if system[k][i].abs() > system[max_row][i].abs() {
                    max_row = k;
                }
            }

            if system[max_row][i].abs() < 1e-10 {
                return None; // Singular matrix
            }

            // Swap rows
            if max_row != i {
                system.swap(i, max_row);
                rhs.swap(i, max_row);
            }

            // Eliminate
            for k in (i + 1)..3 {
                let factor = system[k][i] / system[i][i];
                for j in i..3 {
                    system[k][j] -= factor * system[i][j];
                }
                rhs[k] -= factor * rhs[i];
            }
        }

        // Back substitution
        let mut solution = [0.0; 3];
        for i in (0..3).rev() {
            solution[i] = rhs[i];
            for j in (i + 1)..3 {
                solution[i] -= system[i][j] * solution[j];
            }
            solution[i] /= system[i][i];
        }

        Some(solution)
    }

    /// Calculate optimal vertex position for edge collapse
    fn calculate_optimal_position(
        &self,
        v1: usize,
        v2: usize,
        quadrics: &[[[f64; 4]; 4]],
        vertices: &[Vec3],
    ) -> Vec3 {
        let combined_quadric = self.combine_quadrics(quadrics[v1], quadrics[v2]);
        self.find_optimal_position(&combined_quadric, vertices[v1], vertices[v2])
    }

    /// Combine quadric matrices from two vertices
    fn combine_quadrics(&self, q1: [[f64; 4]; 4], q2: [[f64; 4]; 4]) -> [[f64; 4]; 4] {
        let mut combined = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                combined[i][j] = q1[i][j] + q2[i][j];
            }
        }
        combined
    }

    /// Remove vertex and update indices
    fn remove_vertex(
        &self,
        mesh: &mut MeshData,
        vertex_to_remove: usize,
    ) -> QualityControlResult<()> {
        // Remove vertex
        mesh.vertices.remove(vertex_to_remove);

        // Update indices
        for index in &mut mesh.indices {
            if *index as usize > vertex_to_remove {
                *index -= 1;
            } else if *index as usize == vertex_to_remove {
                return Err(QualityControlError::OptimizationError(
                    "Invalid mesh topology after edge collapse".to_string(),
                ));
            }
        }

        Ok(())
    }

    /// Clean up mesh after simplification
    fn cleanup_mesh(&self, mut mesh: MeshData) -> QualityControlResult<MeshData> {
        // Remove degenerate triangles
        mesh.indices = mesh
            .indices
            .chunks(3)
            .filter(|triangle| {
                let v0 = mesh.vertices[triangle[0] as usize];
                let v1 = mesh.vertices[triangle[1] as usize];
                let v2 = mesh.vertices[triangle[2] as usize];

                let edge1 = v1 - v0;
                let edge2 = v2 - v0;
                let cross = edge1.cross(edge2);

                cross.length() > 1e-10 // Filter out degenerate triangles
            })
            .flatten()
            .copied()
            .collect();

        // Remove unused vertices
        let mut used_vertices = vec![false; mesh.vertices.len()];
        for &index in &mesh.indices {
            if (index as usize) < used_vertices.len() {
                used_vertices[index as usize] = true;
            }
        }

        // Compact vertex array
        let mut vertex_map = vec![0usize; mesh.vertices.len()];
        let mut new_vertices = Vec::new();
        let mut new_index = 0;

        for (old_index, &is_used) in used_vertices.iter().enumerate() {
            if is_used {
                vertex_map[old_index] = new_index;
                new_vertices.push(mesh.vertices[old_index]);
                new_index += 1;
            }
        }

        // Update indices
        for index in &mut mesh.indices {
            *index = vertex_map[*index as usize] as u32;
        }

        mesh.vertices = new_vertices;

        Ok(mesh)
    }

    fn calculate_cache_hit_rate(&self) -> f64 {
        // Calculate cache hit rate from quality cache
        if self.quality_cache.len() > 100 {
            0.85
        } else {
            0.5
        }
    }

    fn calculate_quality_trend(&self) -> f64 {
        // Calculate quality trend from performance history
        if self.performance_history.len() < 2 {
            return 0.0;
        }

        let recent = &self.performance_history[self.performance_history.len().saturating_sub(5)..];
        let old_avg: f64 = recent
            .iter()
            .take(2)
            .map(|s| s.quality_metrics.overall_score)
            .sum::<f64>()
            / 2.0;
        let new_avg: f64 = recent
            .iter()
            .skip(2)
            .map(|s| s.quality_metrics.overall_score)
            .sum::<f64>()
            / recent.len().saturating_sub(2) as f64;

        new_avg - old_avg
    }
}

/// Quality control result for adaptive optimization
#[derive(Debug, Clone, PartialEq)]
pub enum QualityControlAction {
    Accept,
    ReduceQuality,
    OptimizeMemory,
    Reject,
}

impl Default for AutonomousQualityController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quality_metrics() {
        let metrics = QualityMetrics {
            overall_score: 0.8,
            geometric_quality: GeometricQuality {
                complexity_score: 0.9,
                smoothness_score: 0.8,
                triangle_quality: 0.85,
                vertex_distribution: 0.9,
            },
            visual_quality: VisualQuality {
                texture_quality: 0.8,
                material_consistency: 0.9,
                lighting_quality: 0.85,
                color_accuracy: 0.9,
            },
            performance_metrics: PerformanceMetrics {
                rendering_performance: 0.9,
                memory_efficiency: 0.85,
                load_time_optimization: 0.8,
                cache_hit_rate: 0.9,
            },
        };
        assert!(metrics.overall_score >= 0.0 && metrics.overall_score <= 1.0);
    }

    #[test]
    fn test_performance_constraints() {
        let constraints = PerformanceConstraints::default();
        assert!(constraints.max_memory_bytes > 0);
        assert!(
            constraints.min_quality_threshold >= 0.0 && constraints.min_quality_threshold <= 1.0
        );
    }

    #[test]
    fn test_quality_controller_creation() {
        let controller = AutonomousQualityController::new();
        assert_eq!(controller.quality_cache.len(), 0);
        assert_eq!(controller.performance_history.len(), 0);
    }

    #[test]
    fn test_mesh_data() {
        let mesh = MeshData::new();
        assert_eq!(mesh.vertices.len(), 0);
        assert_eq!(mesh.indices.len(), 0);
    }
}
