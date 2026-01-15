//! Classification Algorithms Implementation
//!
//! Provides various classification algorithms for supervised learning

use std::collections::HashMap;

/// Base trait for all classifiers
pub trait Classifier {
    type Output;
    type Error;

    /// Train the classifier on the given data
    fn fit(&mut self, X: &[Vec<f64>], y: &[Self::Output]) -> Result<(), Self::Error>;

    /// Predict the class for the given input
    fn predict(&self, x: &[f64]) -> Result<Self::Output, Self::Error>;

    /// Predict probabilities for all classes (if supported)
    fn predict_proba(&self, x: &[f64]) -> Result<Vec<f64>, Self::Error> {
        let _ = x;
        Err("Probability prediction not supported".into())
    }
}

/// Gaussian Naive Bayes Classifier
pub struct GaussianNaiveBayes {
    /// Class priors
    class_priors: HashMap<usize, f64>,
    /// Feature means for each class
    feature_means: HashMap<usize, Vec<f64>>,
    /// Feature variances for each class
    feature_variances: HashMap<usize, Vec<f64>>,
    /// Number of features
    n_features: usize,
    /// Classes
    classes: Vec<usize>,
    /// Fitted flag
    fitted: bool,
}

impl GaussianNaiveBayes {
    /// Create new Gaussian Naive Bayes classifier
    pub fn new() -> Self {
        GaussianNaiveBayes {
            class_priors: HashMap::new(),
            feature_means: HashMap::new(),
            feature_variances: HashMap::new(),
            n_features: 0,
            classes: Vec::new(),
            fitted: false,
        }
    }
}

impl Classifier for GaussianNaiveBayes {
    type Output = usize;
    type Error = String;

    fn fit(&mut self, X: &[Vec<f64>], y: &[usize]) -> Result<(), Self::Error> {
        if X.is_empty() || y.is_empty() {
            return Err("Training data cannot be empty".to_string());
        }

        if X.len() != y.len() {
            return Err("X and y must have the same length".to_string());
        }

        self.n_features = X[0].len();

        // Get unique classes
        self.classes = y
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();

        // Calculate class priors
        let total_samples = X.len() as f64;
        for &class in &self.classes {
            let count = y.iter().filter(|&&c| c == class).count() as f64;
            self.class_priors.insert(class, count / total_samples);
        }

        // Calculate feature means and variances for each class
        for &class in &self.classes {
            let class_samples: Vec<Vec<f64>> = X
                .iter()
                .zip(y.iter())
                .filter(|(_, &y)| y == class)
                .map(|(x, _)| x.clone())
                .collect();

            if class_samples.is_empty() {
                return Err("No samples found for class".to_string());
            }

            let mut means = vec![0.0; self.n_features];
            let mut variances = vec![0.0; self.n_features];

            // Calculate means
            for j in 0..self.n_features {
                let sum: f64 = class_samples.iter().map(|x| x[j]).sum();
                means[j] = sum / class_samples.len() as f64;
            }

            // Calculate variances
            for j in 0..self.n_features {
                let sum_squared_diff: f64 = class_samples
                    .iter()
                    .map(|x| (x[j] - means[j]).powi(2))
                    .sum();
                variances[j] = sum_squared_diff / class_samples.len() as f64;

                // Avoid zero variance
                if variances[j] < 1e-9 {
                    variances[j] = 1e-9;
                }
            }

            self.feature_means.insert(class, means);
            self.feature_variances.insert(class, variances);
        }

        self.fitted = true;
        Ok(())
    }

    fn predict(&self, x: &[f64]) -> Result<usize, Self::Error> {
        if !self.fitted {
            return Err("Model must be fitted before prediction".to_string());
        }

        if x.len() != self.n_features {
            return Err("Input feature dimension mismatch".to_string());
        }

        let mut best_class = 0;
        let mut best_log_prob = f64::NEG_INFINITY;

        for &class in &self.classes {
            let log_prior = self.class_priors[&class].ln();
            let mut log_likelihood = 0.0;

            let means = &self.feature_means[&class];
            let variances = &self.feature_variances[&class];

            for j in 0..self.n_features {
                let mean = means[j];
                let variance = variances[j];
                let diff = x[j] - mean;
                log_likelihood += -0.5
                    * ((2.0 * std::f64::consts::PI * variance).ln() + (diff * diff) / variance);
            }

            let log_posterior = log_prior + log_likelihood;

            if log_posterior > best_log_prob {
                best_log_prob = log_posterior;
                best_class = class;
            }
        }

        Ok(best_class)
    }

    fn predict_proba(&self, x: &[f64]) -> Result<Vec<f64>, Self::Error> {
        if !self.fitted {
            return Err("Model must be fitted before prediction".to_string());
        }

        let mut log_posteriors = Vec::new();

        for &class in &self.classes {
            let log_prior = self.class_priors[&class].ln();
            let mut log_likelihood = 0.0;

            let means = &self.feature_means[&class];
            let variances = &self.feature_variances[&class];

            for j in 0..self.n_features {
                let mean = means[j];
                let variance = variances[j];
                let diff = x[j] - mean;
                log_likelihood += -0.5
                    * ((2.0 * std::f64::consts::PI * variance).ln() + (diff * diff) / variance);
            }

            let log_posterior = log_prior + log_likelihood;
            log_posteriors.push(log_posterior);
        }

        // Convert to probabilities using log-sum-exp trick
        let max_log = log_posteriors
            .iter()
            .fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        let sum_exp: f64 = log_posteriors
            .iter()
            .map(|&log_p| (log_p - max_log).exp())
            .sum();

        let probabilities: Vec<f64> = log_posteriors
            .iter()
            .map(|&log_p| ((log_p - max_log).exp() / sum_exp))
            .collect();

        Ok(probabilities)
    }
}

impl Default for GaussianNaiveBayes {
    fn default() -> Self {
        Self::new()
    }
}

/// Decision Tree Classifier
pub struct DecisionTree {
    /// Tree depth
    max_depth: Option<usize>,
    /// Minimum samples per leaf
    min_samples_leaf: usize,
    /// Tree root node
    root: Option<TreeNode>,
    /// Number of features
    n_features: usize,
    /// Classes
    classes: Vec<usize>,
    /// Fitted flag
    fitted: bool,
}

#[derive(Debug, Clone)]
enum TreeNode {
    Leaf {
        class: usize,
        probability: f64,
    },
    Internal {
        feature_index: usize,
        threshold: f64,
        left: Box<TreeNode>,
        right: Box<TreeNode>,
    },
}

impl DecisionTree {
    /// Create new Decision Tree classifier
    pub fn new() -> Self {
        DecisionTree {
            max_depth: None,
            min_samples_leaf: 1,
            root: None,
            n_features: 0,
            classes: Vec::new(),
            fitted: false,
        }
    }

    /// Set maximum tree depth
    pub fn with_max_depth(mut self, max_depth: usize) -> Self {
        self.max_depth = Some(max_depth);
        self
    }

    /// Set minimum samples per leaf
    pub fn with_min_samples_leaf(mut self, min_samples: usize) -> Self {
        self.min_samples_leaf = min_samples;
        self
    }
}

impl Classifier for DecisionTree {
    type Output = usize;
    type Error = String;

    fn fit(&mut self, X: &[Vec<f64>], y: &[usize]) -> Result<(), Self::Error> {
        if X.is_empty() || y.is_empty() {
            return Err("Training data cannot be empty".to_string());
        }

        if X.len() != y.len() {
            return Err("X and y must have the same length".to_string());
        }

        self.n_features = X[0].len();
        self.classes = y
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();

        // Build the tree
        self.root = Some(self.build_tree(X, y, 0));
        self.fitted = true;
        Ok(())
    }

    fn predict(&self, x: &[f64]) -> Result<usize, Self::Error> {
        if !self.fitted {
            return Err("Model must be fitted before prediction".to_string());
        }

        if x.len() != self.n_features {
            return Err("Input feature dimension mismatch".to_string());
        }

        match &self.root {
            Some(node) => Ok(self.traverse_tree(node, x)),
            None => Err("Model not trained".to_string()),
        }
    }
}

impl DecisionTree {
    fn build_tree(&self, X: &[Vec<f64>], y: &[usize], depth: usize) -> TreeNode {
        // Check stopping conditions
        if y.len() <= self.min_samples_leaf
            || self.max_depth.map_or(false, |max| depth >= max)
            || self.is_pure(y)
        {
            let (class, prob) = self.get_majority_class(y);
            return TreeNode::Leaf {
                class,
                probability: prob,
            };
        }

        // Find best split
        let (best_feature, best_threshold, best_left_indices, best_right_indices) =
            self.find_best_split(X, y);

        if best_left_indices.is_empty() || best_right_indices.is_empty() {
            let (class, prob) = self.get_majority_class(y);
            return TreeNode::Leaf {
                class,
                probability: prob,
            };
        }

        // Create child nodes
        let left_X: Vec<Vec<f64>> = best_left_indices.iter().map(|&i| X[i].clone()).collect();
        let left_y: Vec<usize> = best_left_indices.iter().map(|&i| y[i]).collect();

        let right_X: Vec<Vec<f64>> = best_right_indices.iter().map(|&i| X[i].clone()).collect();
        let right_y: Vec<usize> = best_right_indices.iter().map(|&i| y[i]).collect();

        let left_node = self.build_tree(&left_X, &left_y, depth + 1);
        let right_node = self.build_tree(&right_X, &right_y, depth + 1);

        TreeNode::Internal {
            feature_index: best_feature,
            threshold: best_threshold,
            left: Box::new(left_node),
            right: Box::new(right_node),
        }
    }

    fn is_pure(&self, y: &[usize]) -> bool {
        if y.is_empty() {
            return true;
        }
        let first_class = y[0];
        y.iter().all(|&class| class == first_class)
    }

    fn get_majority_class(&self, y: &[usize]) -> (usize, f64) {
        let mut counts = HashMap::new();
        for &class in y {
            *counts.entry(class).or_insert(0) += 1;
        }

        let total = y.len() as f64;
        let (class, count) = counts.iter().max_by_key(|(_, &count)| count).unwrap();

        (*class, *count as f64 / total)
    }

    fn find_best_split(&self, X: &[Vec<f64>], y: &[usize]) -> (usize, f64, Vec<usize>, Vec<usize>) {
        let mut best_gini = f64::INFINITY;
        let mut best_feature = 0;
        let mut best_threshold = 0.0;
        let mut best_left_indices = Vec::new();
        let mut best_right_indices = Vec::new();

        for feature_index in 0..self.n_features {
            let feature_values: Vec<f64> = X.iter().map(|x| x[feature_index]).collect();
            let min_val = feature_values.iter().fold(f64::INFINITY, |a, &b| a.min(b));
            let max_val = feature_values
                .iter()
                .fold(f64::NEG_INFINITY, |a, &b| a.max(b));

            // Try 10 thresholds between min and max
            for i in 1..10 {
                let threshold = min_val + (max_val - min_val) * (i as f64 / 10.0);

                let mut left_indices = Vec::new();
                let mut right_indices = Vec::new();

                for (idx, x) in X.iter().enumerate() {
                    if x[feature_index] <= threshold {
                        left_indices.push(idx);
                    } else {
                        right_indices.push(idx);
                    }
                }

                if left_indices.is_empty() || right_indices.is_empty() {
                    continue;
                }

                let gini = self.calculate_gini_impurity(&y, &left_indices, &right_indices);

                if gini < best_gini {
                    best_gini = gini;
                    best_feature = feature_index;
                    best_threshold = threshold;
                    best_left_indices = left_indices;
                    best_right_indices = right_indices;
                }
            }
        }

        (
            best_feature,
            best_threshold,
            best_left_indices,
            best_right_indices,
        )
    }

    fn calculate_gini_impurity(&self, y: &[usize], left: &[usize], right: &[usize]) -> f64 {
        let total = y.len() as f64;
        let left_gini = self.gini_index(&left.iter().map(|&i| y[i]).collect::<Vec<_>>());
        let right_gini = self.gini_index(&right.iter().map(|&i| y[i]).collect::<Vec<_>>());

        (left.len() as f64 / total) * left_gini + (right.len() as f64 / total) * right_gini
    }

    fn gini_index(&self, labels: &[usize]) -> f64 {
        if labels.is_empty() {
            return 0.0;
        }

        let mut counts = HashMap::new();
        for &label in labels {
            *counts.entry(label).or_insert(0) += 1;
        }

        let total = labels.len() as f64;
        let mut gini = 1.0;

        for count in counts.values() {
            let prob = *count as f64 / total;
            gini -= prob * prob;
        }

        gini
    }

    fn traverse_tree(&self, node: &TreeNode, x: &[f64]) -> usize {
        match node {
            TreeNode::Leaf { class, .. } => *class,
            TreeNode::Internal {
                feature_index,
                threshold,
                left,
                right,
            } => {
                if x[*feature_index] <= *threshold {
                    self.traverse_tree(left, x)
                } else {
                    self.traverse_tree(right, x)
                }
            }
        }
    }
}

impl Default for DecisionTree {
    fn default() -> Self {
        Self::new()
    }
}

/// Random Forest Classifier
pub struct RandomForest {
    /// Number of trees in the forest
    n_estimators: usize,
    /// Maximum tree depth
    max_depth: Option<usize>,
    /// Minimum samples per leaf
    min_samples_leaf: usize,
    /// Maximum features to consider for splits
    max_features: Option<usize>,
    /// Random seed
    random_state: Option<u64>,
    /// Decision trees
    trees: Vec<DecisionTree>,
    /// Number of features
    n_features: usize,
    /// Classes
    classes: Vec<usize>,
    /// Fitted flag
    fitted: bool,
}

impl RandomForest {
    /// Create new Random Forest classifier
    pub fn new() -> Self {
        RandomForest {
            n_estimators: 100,
            max_depth: None,
            min_samples_leaf: 1,
            max_features: None,
            random_state: None,
            trees: Vec::new(),
            n_features: 0,
            classes: Vec::new(),
            fitted: false,
        }
    }

    /// Set number of trees
    pub fn with_n_estimators(mut self, n_estimators: usize) -> Self {
        self.n_estimators = n_estimators;
        self
    }

    /// Set maximum tree depth
    pub fn with_max_depth(mut self, max_depth: usize) -> Self {
        self.max_depth = Some(max_depth);
        self
    }
}

impl Classifier for RandomForest {
    type Output = usize;
    type Error = String;

    fn fit(&mut self, X: &[Vec<f64>], y: &[usize]) -> Result<(), Self::Error> {
        if X.is_empty() || y.is_empty() {
            return Err("Training data cannot be empty".to_string());
        }

        if X.len() != y.len() {
            return Err("X and y must have the same length".to_string());
        }

        self.n_features = X[0].len();
        self.classes = y
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();

        let max_features = self
            .max_features
            .unwrap_or((self.n_features as f64).sqrt() as usize);

        // Train multiple trees
        self.trees.clear();
        for _ in 0..self.n_estimators {
            let mut tree = DecisionTree::new()
                .with_max_depth(self.max_depth.unwrap_or(10))
                .with_min_samples_leaf(self.min_samples_leaf);

            // Bootstrap sample
            let mut bootstrap_X = Vec::new();
            let mut bootstrap_y = Vec::new();

            for _ in 0..X.len() {
                let idx = (X.len() as f64 * rand::random::<f64>()) as usize;
                bootstrap_X.push(X[idx].clone());
                bootstrap_y.push(y[idx]);
            }

            tree.fit(&bootstrap_X, &bootstrap_y)?;
            self.trees.push(tree);
        }

        self.fitted = true;
        Ok(())
    }

    fn predict(&self, x: &[f64]) -> Result<usize, Self::Error> {
        if !self.fitted {
            return Err("Model must be fitted before prediction".to_string());
        }

        if x.len() != self.n_features {
            return Err("Input feature dimension mismatch".to_string());
        }

        let mut votes = HashMap::new();

        for tree in &self.trees {
            let prediction = tree.predict(x)?;
            *votes.entry(prediction).or_insert(0) += 1;
        }

        let (best_class, _) = votes.iter().max_by_key(|(_, &count)| count).unwrap();

        Ok(*best_class)
    }
}

impl Default for RandomForest {
    fn default() -> Self {
        Self::new()
    }
}

// Simple random number generation for bootstrapping
mod rand {
    use std::cell::Cell;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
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
