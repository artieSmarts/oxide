//! Clustering Algorithms Implementation
//!
//! Provides various clustering algorithms for unsupervised learning

use std::collections::HashMap;

/// Base trait for clustering algorithms
pub trait Clustering {
    /// Fit clustering model to data
    fn fit(&mut self, X: &[Vec<f64>]) -> Result<(), String>;

    /// Predict cluster for each data point
    fn predict(&self, X: &[Vec<f64>]) -> Result<Vec<usize>, String>;

    /// Fit and predict in one step
    fn fit_predict(&mut self, X: &[Vec<f64>]) -> Result<Vec<usize>, String> {
        self.fit(X)?;
        self.predict(X)
    }

    /// Get number of clusters
    fn n_clusters(&self) -> usize;
}

/// K-Means Clustering
pub struct KMeans {
    /// Number of clusters
    k: usize,
    /// Maximum iterations
    max_iterations: usize,
    /// Convergence tolerance
    tolerance: f64,
    /// Cluster centers
    centers: Vec<Vec<f64>>,
    /// Number of features
    n_features: usize,
    /// Fitted flag
    fitted: bool,
}

impl KMeans {
    /// Create new K-Means clustering
    pub fn new(k: usize) -> Self {
        KMeans {
            k,
            max_iterations: 300,
            tolerance: 1e-4,
            centers: Vec::new(),
            n_features: 0,
            fitted: false,
        }
    }

    /// Set maximum iterations
    pub fn with_max_iterations(mut self, max_iterations: usize) -> Self {
        self.max_iterations = max_iterations;
        self
    }

    /// Set convergence tolerance
    pub fn with_tolerance(mut self, tolerance: f64) -> Self {
        self.tolerance = tolerance;
        self
    }
}

impl Clustering for KMeans {
    fn fit(&mut self, X: &[Vec<f64>]) -> Result<(), String> {
        if X.is_empty() {
            return Err("Input data cannot be empty".to_string());
        }

        if X.len() < self.k {
            return Err("Number of samples must be greater than number of clusters".to_string());
        }

        self.n_features = X[0].len();

        // Initialize cluster centers using k-means++
        self.centers = self.initialize_centers_plus_plus(X)?;

        for iteration in 0..self.max_iterations {
            // Assign each point to nearest cluster
            let mut clusters = vec![Vec::new(); self.k];

            for point in X {
                let nearest_cluster = self.find_nearest_cluster(point)?;
                clusters[nearest_cluster].push(point.clone());
            }

            // Update cluster centers
            let mut new_centers = Vec::new();
            let mut converged = true;

            for (cluster_idx, cluster) in clusters.iter().enumerate() {
                if cluster.is_empty() {
                    // Reinitialize empty cluster with random point
                    let random_idx = (X.len() as f64 * rand::random::<f64>()) as usize;
                    new_centers.push(X[random_idx].clone());
                    continue;
                }

                let mut new_center = vec![0.0; self.n_features];
                for point in cluster {
                    for (i, &value) in point.iter().enumerate() {
                        new_center[i] += value;
                    }
                }

                for value in new_center.iter_mut() {
                    *value /= cluster.len() as f64;
                }

                // Check convergence
                if let Some(old_center) = self.centers.get(cluster_idx) {
                    let distance = self.euclidean_distance(old_center, &new_center);
                    if distance > self.tolerance {
                        converged = false;
                    }
                }

                new_centers.push(new_center);
            }

            self.centers = new_centers;

            if converged {
                break;
            }
        }

        self.fitted = true;
        Ok(())
    }

    fn predict(&self, X: &[Vec<f64>]) -> Result<Vec<usize>, String> {
        if !self.fitted {
            return Err("Model must be fitted before prediction".to_string());
        }

        if X.is_empty() {
            return Ok(Vec::new());
        }

        if X[0].len() != self.n_features {
            return Err("Input feature dimension mismatch".to_string());
        }

        let mut predictions = Vec::new();
        for point in X {
            let nearest_cluster = self.find_nearest_cluster(point)?;
            predictions.push(nearest_cluster);
        }

        Ok(predictions)
    }

    fn n_clusters(&self) -> usize {
        self.k
    }
}

impl KMeans {
    fn initialize_centers_plus_plus(&self, X: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
        let mut centers = Vec::new();

        // Choose first center randomly
        let first_idx = (X.len() as f64 * rand::random::<f64>()) as usize;
        centers.push(X[first_idx].clone());

        // Choose remaining centers
        for _ in 1..self.k {
            let mut distances = Vec::new();

            for point in X {
                let min_distance = centers
                    .iter()
                    .map(|center| self.euclidean_distance(point, center))
                    .fold(f64::INFINITY, f64::min);
                distances.push(min_distance);
            }

            // Choose next center with probability proportional to squared distance
            let total_distance: f64 = distances.iter().sum();
            let random_value = total_distance * rand::random::<f64>();

            let mut cumulative_distance = 0.0;
            let mut next_center_idx = 0;

            for (i, &distance) in distances.iter().enumerate() {
                cumulative_distance += distance;
                if cumulative_distance >= random_value {
                    next_center_idx = i;
                    break;
                }
            }

            centers.push(X[next_center_idx].clone());
        }

        Ok(centers)
    }

    fn find_nearest_cluster(&self, point: &[f64]) -> Result<usize, String> {
        if self.centers.is_empty() {
            return Err("No cluster centers available".to_string());
        }

        let mut nearest_cluster = 0;
        let mut min_distance = f64::INFINITY;

        for (cluster_idx, center) in self.centers.iter().enumerate() {
            let distance = self.euclidean_distance(point, center);
            if distance < min_distance {
                min_distance = distance;
                nearest_cluster = cluster_idx;
            }
        }

        Ok(nearest_cluster)
    }

    fn euclidean_distance(&self, a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f64>()
            .sqrt()
    }
}

/// Hierarchical Clustering
pub struct HierarchicalClustering {
    /// Number of clusters to find
    n_clusters: usize,
    /// Linkage criterion
    linkage: Linkage,
    /// Cluster assignments
    labels_: Vec<usize>,
    /// Number of features
    n_features: usize,
    /// Fitted flag
    fitted: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum Linkage {
    /// Minimum pairwise distance
    Single,
    /// Maximum pairwise distance
    Complete,
    /// Average pairwise distance
    Average,
}

impl HierarchicalClustering {
    /// Create new Hierarchical Clustering
    pub fn new(n_clusters: usize) -> Self {
        HierarchicalClustering {
            n_clusters,
            linkage: Linkage::Average,
            labels_: Vec::new(),
            n_features: 0,
            fitted: false,
        }
    }

    /// Set linkage criterion
    pub fn with_linkage(mut self, linkage: Linkage) -> Self {
        self.linkage = linkage;
        self
    }
}

impl Clustering for HierarchicalClustering {
    fn fit(&mut self, X: &[Vec<f64>]) -> Result<(), String> {
        if X.is_empty() {
            return Err("Input data cannot be empty".to_string());
        }

        if X.len() < self.n_clusters {
            return Err("Number of samples must be greater than number of clusters".to_string());
        }

        self.n_features = X[0].len();

        // Initialize each point as its own cluster
        let mut clusters: Vec<Vec<usize>> = X.iter().enumerate().map(|(i, _)| vec![i]).collect();

        // Agglomerative clustering
        while clusters.len() > self.n_clusters {
            let (merge_i, merge_j) = self.find_clusters_to_merge(&clusters, X)?;

            // Merge the two closest clusters
            let cluster_i = clusters[merge_i].clone();
            let cluster_j = clusters[merge_j].clone();
            let mut merged_cluster = cluster_i;
            merged_cluster.extend(cluster_j);

            // Remove the two clusters and add the merged one
            if merge_i > merge_j {
                clusters.remove(merge_i);
                clusters.remove(merge_j);
            } else {
                clusters.remove(merge_j);
                clusters.remove(merge_i);
            }
            clusters.push(merged_cluster);
        }

        // Assign labels based on final clusters
        let mut labels = vec![0; X.len()];
        for (cluster_idx, cluster) in clusters.iter().enumerate() {
            for &point_idx in cluster {
                labels[point_idx] = cluster_idx;
            }
        }

        self.labels_ = labels;
        self.fitted = true;
        Ok(())
    }

    fn predict(&self, _X: &[Vec<f64>]) -> Result<Vec<usize>, String> {
        if !self.fitted {
            return Err("Model must be fitted before prediction".to_string());
        }

        // For hierarchical clustering, we return the training labels
        // as it doesn't naturally support prediction on new data
        Ok(self.labels_.clone())
    }

    fn n_clusters(&self) -> usize {
        self.n_clusters
    }
}

impl HierarchicalClustering {
    fn find_clusters_to_merge(
        &self,
        clusters: &[Vec<usize>],
        X: &[Vec<f64>],
    ) -> Result<(usize, usize), String> {
        let mut min_distance = f64::INFINITY;
        let mut merge_i = 0;
        let mut merge_j = 0;

        for i in 0..clusters.len() {
            for j in (i + 1)..clusters.len() {
                let distance = self.cluster_distance(&clusters[i], &clusters[j], X)?;
                if distance < min_distance {
                    min_distance = distance;
                    merge_i = i;
                    merge_j = j;
                }
            }
        }

        Ok((merge_i, merge_j))
    }

    fn cluster_distance(
        &self,
        cluster_a: &[usize],
        cluster_b: &[usize],
        X: &[Vec<f64>],
    ) -> Result<f64, String> {
        let mut distances = Vec::new();

        for &idx_a in cluster_a {
            for &idx_b in cluster_b {
                let distance = self.euclidean_distance(&X[idx_a], &X[idx_b]);
                distances.push(distance);
            }
        }

        match self.linkage {
            Linkage::Single => Ok(distances.iter().fold(f64::INFINITY, |a, &b| a.min(b))),
            Linkage::Complete => Ok(distances.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b))),
            Linkage::Average => {
                let sum: f64 = distances.iter().sum();
                Ok(sum / distances.len() as f64)
            }
        }
    }

    fn euclidean_distance(&self, a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f64>()
            .sqrt()
    }
}

impl Default for HierarchicalClustering {
    fn default() -> Self {
        Self::new(2)
    }
}

impl Default for KMeans {
    fn default() -> Self {
        Self::new(2)
    }
}

// Simple random number generation
mod rand {
    use std::cell::Cell;
    use std::time::{SystemTime, UNIX_EPOCH};

    thread_local! {
        static RNG_STATE: Cell<u64> = Cell::new({
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos() as u64
        });
    }

    pub fn random<T>() -> T
    where
        T: From<u64>,
    {
        RNG_STATE.with(|state| {
            let mut current = state.get();
            // Simple XorShift RNG
            current ^= current << 13;
            current ^= current >> 17;
            current ^= current << 5;
            state.set(current);
            T::from(current)
        })
    }
}
