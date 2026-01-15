//! Model Evaluation Module
//!
//! Provides various metrics and evaluation tools for machine learning models

/// Model evaluation trait
pub trait ModelEvaluator {
    /// Evaluate model and return metrics
    fn evaluate(&self, y_true: &[usize], y_pred: &[usize]) -> Result<Metrics, String>;
}

/// Evaluation metrics
#[derive(Debug, Clone)]
pub struct Metrics {
    /// Accuracy score
    pub accuracy: f64,
    /// Precision for each class
    pub precision: Vec<f64>,
    /// Recall for each class
    pub recall: Vec<f64>,
    /// F1 score for each class
    pub f1_score: Vec<f64>,
    /// Confusion matrix
    pub confusion_matrix: Vec<Vec<usize>>,
    /// Number of classes
    pub n_classes: usize,
}

impl Metrics {
    /// Create new metrics
    pub fn new(n_classes: usize) -> Self {
        Metrics {
            accuracy: 0.0,
            precision: vec![0.0; n_classes],
            recall: vec![0.0; n_classes],
            f1_score: vec![0.0; n_classes],
            confusion_matrix: vec![vec![0; n_classes]; n_classes],
            n_classes,
        }
    }

    /// Calculate macro average precision
    pub fn macro_precision(&self) -> f64 {
        self.precision.iter().sum::<f64>() / self.n_classes as f64
    }

    /// Calculate macro average recall
    pub fn macro_recall(&self) -> f64 {
        self.recall.iter().sum::<f64>() / self.n_classes as f64
    }

    /// Calculate macro average F1 score
    pub fn macro_f1(&self) -> f64 {
        self.f1_score.iter().sum::<f64>() / self.n_classes as f64
    }

    /// Calculate weighted average precision
    pub fn weighted_precision(&self) -> f64 {
        let total_samples: usize = self
            .confusion_matrix
            .iter()
            .map(|row| row.iter().sum())
            .sum();
        let mut weighted_sum = 0.0;

        for class in 0..self.n_classes {
            let class_samples: usize = self.confusion_matrix.iter().map(|row| row[class]).sum();
            let weight = class_samples as f64 / total_samples as f64;
            weighted_sum += self.precision[class] * weight;
        }

        weighted_sum
    }

    /// Calculate weighted average recall
    pub fn weighted_recall(&self) -> f64 {
        let total_samples: usize = self
            .confusion_matrix
            .iter()
            .map(|row| row.iter().sum())
            .sum();
        let mut weighted_sum = 0.0;

        for class in 0..self.n_classes {
            let class_samples: usize = self.confusion_matrix.iter().map(|row| row[class]).sum();
            let weight = class_samples as f64 / total_samples as f64;
            weighted_sum += self.recall[class] * weight;
        }

        weighted_sum
    }

    /// Calculate weighted average F1 score
    pub fn weighted_f1(&self) -> f64 {
        let total_samples: usize = self
            .confusion_matrix
            .iter()
            .map(|row| row.iter().sum())
            .sum();
        let mut weighted_sum = 0.0;

        for class in 0..self.n_classes {
            let class_samples: usize = self.confusion_matrix.iter().map(|row| row[class]).sum();
            let weight = class_samples as f64 / total_samples as f64;
            weighted_sum += self.f1_score[class] * weight;
        }

        weighted_sum
    }
}

/// Basic model evaluator
pub struct BasicEvaluator;

impl ModelEvaluator for BasicEvaluator {
    fn evaluate(&self, y_true: &[usize], y_pred: &[usize]) -> Result<Metrics, String> {
        if y_true.is_empty() || y_pred.is_empty() {
            return Err("True and predicted labels cannot be empty".to_string());
        }

        if y_true.len() != y_pred.len() {
            return Err("True and predicted labels must have the same length".to_string());
        }

        // Find number of classes
        let all_labels: Vec<usize> = y_true.iter().chain(y_pred.iter()).copied().collect();
        let n_classes = *all_labels.iter().max().unwrap_or(&0) + 1;

        let mut metrics = Metrics::new(n_classes);

        // Build confusion matrix
        for (&true_label, &pred_label) in y_true.iter().zip(y_pred.iter()) {
            metrics.confusion_matrix[true_label][pred_label] += 1;
        }

        // Calculate accuracy
        let correct_predictions: usize =
            (0..n_classes).map(|i| metrics.confusion_matrix[i][i]).sum();
        metrics.accuracy = correct_predictions as f64 / y_true.len() as f64;

        // Calculate precision, recall, and F1 for each class
        for class in 0..n_classes {
            let true_positive = metrics.confusion_matrix[class][class];
            let false_positive: usize = (0..n_classes)
                .filter(|&i| i != class)
                .map(|i| metrics.confusion_matrix[i][class])
                .sum();
            let false_negative: usize = (0..n_classes)
                .filter(|&i| i != class)
                .map(|i| metrics.confusion_matrix[class][i])
                .sum();

            // Precision = TP / (TP + FP)
            let precision = if true_positive + false_positive > 0 {
                true_positive as f64 / (true_positive + false_positive) as f64
            } else {
                0.0
            };

            // Recall = TP / (TP + FN)
            let recall = if true_positive + false_negative > 0 {
                true_positive as f64 / (true_positive + false_negative) as f64
            } else {
                0.0
            };

            // F1 = 2 * (precision * recall) / (precision + recall)
            let f1 = if precision + recall > 0.0 {
                2.0 * precision * recall / (precision + recall)
            } else {
                0.0
            };

            metrics.precision[class] = precision;
            metrics.recall[class] = recall;
            metrics.f1_score[class] = f1;
        }

        Ok(metrics)
    }
}

/// Cross-validation
pub struct CrossValidation {
    /// Number of folds
    k: usize,
    /// Shuffle data before splitting
    shuffle: bool,
}

impl CrossValidation {
    /// Create new cross-validation
    pub fn new(k: usize) -> Self {
        CrossValidation { k, shuffle: true }
    }

    /// Set whether to shuffle data
    pub fn with_shuffle(mut self, shuffle: bool) -> Self {
        self.shuffle = shuffle;
        self
    }

    /// Perform k-fold cross-validation
    pub fn evaluate_classifier<C>(
        &self,
        classifier: &mut C,
        X: &[Vec<f64>],
        y: &[usize],
    ) -> Result<Vec<Metrics>, String>
    where
        C: crate::ml::Classifier,
    {
        if X.is_empty() || y.is_empty() {
            return Err("Input data cannot be empty".to_string());
        }

        if X.len() != y.len() {
            return Err("X and y must have the same length".to_string());
        }

        if X.len() < self.k {
            return Err("Number of samples must be greater than number of folds".to_string());
        }

        let n_samples = X.len();
        let fold_size = n_samples / self.k;

        // Create indices for each fold
        let mut indices: Vec<usize> = (0..n_samples).collect();

        if self.shuffle {
            // Shuffle indices using Fisher-Yates shuffle
            for i in (1..n_samples).rev() {
                let j = (rand::random::<f64>() * (i + 1) as f64) as usize;
                indices.swap(i, j);
            }
        }

        let mut all_metrics = Vec::new();
        let evaluator = BasicEvaluator;

        for fold in 0..self.k {
            // Split indices into train and test
            let test_start = fold * fold_size;
            let test_end = if fold == self.k - 1 {
                n_samples
            } else {
                test_start + fold_size
            };

            let test_indices = &indices[test_start..test_end];
            let mut train_indices = Vec::new();

            for (i, &idx) in indices.iter().enumerate() {
                if i < test_start || i >= test_end {
                    train_indices.push(idx);
                }
            }

            // Split data
            let train_X: Vec<Vec<f64>> = train_indices.iter().map(|&i| X[i].clone()).collect();
            let train_y: Vec<usize> = train_indices.iter().map(|&i| y[i]).collect();
            let test_X: Vec<Vec<f64>> = test_indices.iter().map(|&i| X[i].clone()).collect();
            let test_y: Vec<usize> = test_indices.iter().map(|&i| y[i]).collect();

            // Train and evaluate
            classifier.fit(&train_X, &train_y)?;

            let test_pred: Vec<usize> = test_X
                .iter()
                .map(|x| classifier.predict(x).unwrap_or(0))
                .collect();

            let metrics = evaluator.evaluate(&test_y, &test_pred)?;
            all_metrics.push(metrics);
        }

        Ok(all_metrics)
    }

    /// Calculate average metrics across folds
    pub fn average_metrics(metrics: &[Metrics]) -> Metrics {
        if metrics.is_empty() {
            return Metrics::new(0);
        }

        let n_classes = metrics[0].n_classes;
        let mut avg_metrics = Metrics::new(n_classes);

        let n_folds = metrics.len() as f64;

        // Average accuracy
        avg_metrics.accuracy = metrics.iter().map(|m| m.accuracy).sum::<f64>() / n_folds;

        // Average precision, recall, and F1 for each class
        for class in 0..n_classes {
            avg_metrics.precision[class] =
                metrics.iter().map(|m| m.precision[class]).sum::<f64>() / n_folds;

            avg_metrics.recall[class] =
                metrics.iter().map(|m| m.recall[class]).sum::<f64>() / n_folds;

            avg_metrics.f1_score[class] =
                metrics.iter().map(|m| m.f1_score[class]).sum::<f64>() / n_folds;
        }

        // Sum confusion matrices
        for metrics in metrics {
            for i in 0..n_classes {
                for j in 0..n_classes {
                    avg_metrics.confusion_matrix[i][j] += metrics.confusion_matrix[i][j];
                }
            }
        }

        avg_metrics
    }
}

impl Default for CrossValidation {
    fn default() -> Self {
        Self::new(5)
    }
}

impl Default for BasicEvaluator {
    fn default() -> Self {
        Self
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
