//! Data Preprocessing Module
//!
//! Provides various preprocessing utilities for machine learning

/// Feature extraction trait
pub trait FeatureExtractor {
    /// Extract features from raw data
    fn extract(&self, data: &[f64]) -> Vec<f64>;
}

/// Data normalizer trait
pub trait Normalizer {
    /// Fit normalizer to data
    fn fit(&mut self, X: &[Vec<f64>]) -> Result<(), String>;

    /// Transform data using fitted parameters
    fn transform(&self, X: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String>;

    /// Fit and transform in one step
    fn fit_transform(&mut self, X: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
        self.fit(X)?;
        self.transform(X)
    }
}

/// Standard Scaler (Z-score normalization)
pub struct StandardScaler {
    /// Feature means
    means: Vec<f64>,
    /// Feature standard deviations
    stds: Vec<f64>,
    /// Fitted flag
    fitted: bool,
}

impl StandardScaler {
    /// Create new standard scaler
    pub fn new() -> Self {
        StandardScaler {
            means: Vec::new(),
            stds: Vec::new(),
            fitted: false,
        }
    }
}

impl Normalizer for StandardScaler {
    fn fit(&mut self, X: &[Vec<f64>]) -> Result<(), String> {
        if X.is_empty() {
            return Err("Input data cannot be empty".to_string());
        }

        let n_features = X[0].len();
        self.means = vec![0.0; n_features];
        self.stds = vec![0.0; n_features];

        // Calculate means
        for j in 0..n_features {
            let sum: f64 = X.iter().map(|x| x[j]).sum();
            self.means[j] = sum / X.len() as f64;
        }

        // Calculate standard deviations
        for j in 0..n_features {
            let sum_squared_diff: f64 = X.iter().map(|x| (x[j] - self.means[j]).powi(2)).sum();
            let variance = sum_squared_diff / X.len() as f64;
            self.stds[j] = variance.sqrt();

            // Avoid division by zero
            if self.stds[j] < 1e-8 {
                self.stds[j] = 1.0;
            }
        }

        self.fitted = true;
        Ok(())
    }

    fn transform(&self, X: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
        if !self.fitted {
            return Err("Scaler must be fitted before transform".to_string());
        }

        if X.is_empty() {
            return Ok(Vec::new());
        }

        if X[0].len() != self.means.len() {
            return Err("Input feature dimension mismatch".to_string());
        }

        let mut transformed = Vec::new();

        for x in X {
            let mut transformed_x = Vec::new();
            for (j, &value) in x.iter().enumerate() {
                let normalized = (value - self.means[j]) / self.stds[j];
                transformed_x.push(normalized);
            }
            transformed.push(transformed_x);
        }

        Ok(transformed)
    }
}

impl Default for StandardScaler {
    fn default() -> Self {
        Self::new()
    }
}

/// Min-Max Scaler (scales to [0, 1])
pub struct MinMaxScaler {
    /// Feature minimums
    mins: Vec<f64>,
    /// Feature maximums
    maxs: Vec<f64>,
    /// Fitted flag
    fitted: bool,
}

impl MinMaxScaler {
    /// Create new min-max scaler
    pub fn new() -> Self {
        MinMaxScaler {
            mins: Vec::new(),
            maxs: Vec::new(),
            fitted: false,
        }
    }
}

impl Normalizer for MinMaxScaler {
    fn fit(&mut self, X: &[Vec<f64>]) -> Result<(), String> {
        if X.is_empty() {
            return Err("Input data cannot be empty".to_string());
        }

        let n_features = X[0].len();
        self.mins = vec![f64::INFINITY; n_features];
        self.maxs = vec![f64::NEG_INFINITY; n_features];

        // Find minimums and maximums
        for x in X {
            for (j, &value) in x.iter().enumerate() {
                self.mins[j] = self.mins[j].min(value);
                self.maxs[j] = self.maxs[j].max(value);
            }
        }

        self.fitted = true;
        Ok(())
    }

    fn transform(&self, X: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
        if !self.fitted {
            return Err("Scaler must be fitted before transform".to_string());
        }

        if X.is_empty() {
            return Ok(Vec::new());
        }

        if X[0].len() != self.mins.len() {
            return Err("Input feature dimension mismatch".to_string());
        }

        let mut transformed = Vec::new();

        for x in X {
            let mut transformed_x = Vec::new();
            for (j, &value) in x.iter().enumerate() {
                let range = self.maxs[j] - self.mins[j];
                let normalized = if range.abs() < 1e-8 {
                    0.0
                } else {
                    (value - self.mins[j]) / range
                };
                transformed_x.push(normalized);
            }
            transformed.push(transformed_x);
        }

        Ok(transformed)
    }
}

impl Default for MinMaxScaler {
    fn default() -> Self {
        Self::new()
    }
}

/// Polynomial feature extractor
pub struct PolynomialFeatures {
    /// Degree of polynomial
    degree: usize,
    /// Include bias term
    include_bias: bool,
}

impl PolynomialFeatures {
    /// Create new polynomial feature extractor
    pub fn new(degree: usize) -> Self {
        PolynomialFeatures {
            degree,
            include_bias: true,
        }
    }

    /// Set whether to include bias term
    pub fn with_bias(mut self, include_bias: bool) -> Self {
        self.include_bias = include_bias;
        self
    }
}

impl FeatureExtractor for PolynomialFeatures {
    fn extract(&self, x: &[f64]) -> Vec<f64> {
        let mut features = Vec::new();

        if self.include_bias {
            features.push(1.0); // Bias term
        }

        // Add original features
        features.extend_from_slice(x);

        // Add polynomial features
        for degree in 2..=self.degree {
            for i in 0..x.len() {
                for j in i..x.len() {
                    let poly_feature = x[i].powi(degree as i32) * x[j].powi((degree - i) as i32);
                    features.push(poly_feature);
                }
            }
        }

        features
    }
}

impl Default for PolynomialFeatures {
    fn default() -> Self {
        Self::new(2)
    }
}
