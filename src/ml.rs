use ndarray::{Array1, Array2, Axis, s};
use rayon::prelude::*;
use std::collections::HashMap;
use ndarray_linalg::Solve;
use num_traits::cast;

pub trait Classifier<T> {
    fn fit(&mut self, x: &Array2<T>, y: &Array1<usize>) -> Result<(), String>;
    fn predict(&self, x: &Array2<T>) -> Result<Array1<usize>, String>;
}

#[derive(Debug, Clone)]
pub struct GaussianNaiveBayes<T> {
    pub means: Vec<Array1<T>>,
    pub variances: Vec<Array1<T>>,
    pub priors: Vec<T>,
    pub classes: Vec<usize>,
}

impl<T> GaussianNaiveBayes<T>
where
    T: ndarray::ScalarOperand + num_traits::Float + Send + Sync + std::ops::AddAssign + std::ops::SubAssign + std::ops::MulAssign + std::ops::DivAssign + std::iter::Sum,
{
    pub fn new() -> Self {
        GaussianNaiveBayes {
            means: Vec::new(),
            variances: Vec::new(),
            priors: Vec::new(),
            classes: Vec::new(),
        }
    }
}

impl<T> Classifier<T> for GaussianNaiveBayes<T>
where
    T: ndarray::ScalarOperand + num_traits::Float + Send + Sync + std::ops::AddAssign + std::ops::SubAssign + std::ops::MulAssign + std::ops::DivAssign + std::iter::Sum + From<f32>,
{
    fn fit(&mut self, x: &Array2<T>, y: &Array1<usize>) -> Result<(), String> {
        println!("Debug: Starting fit with {} samples", x.nrows());
        let n_samples = x.nrows();
        let n_features = x.ncols();

        // Collect samples per class
        let mut class_samples: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, &label) in y.iter().enumerate() {
            class_samples.entry(label).or_insert(Vec::new()).push(i);
        }

        self.classes = class_samples.keys().cloned().collect();
        let n_classes = self.classes.len();

        self.means = vec![Array1::zeros(n_features); n_classes];
        self.variances = vec![Array1::zeros(n_features); n_classes];
        self.priors = vec![T::zero(); n_classes];

        // Parallel computation per class
        let results: Vec<_> = self.classes.par_iter().enumerate().map(|(class_idx, &class)| {
            let indices = &class_samples[&class];
            let class_size = indices.len() as f32;
            let prior = class_size / n_samples as f32;

            // Compute means in parallel
            let mut mean = Array1::zeros(n_features);
            for &i in indices {
                mean += &x.row(i);
            }
            mean /= cast::<f32, T>(class_size).unwrap();

            // Compute variances in parallel
            let mut var = Array1::zeros(n_features);
            for &i in indices {
                let diff = &x.row(i) - &mean;
                var += &diff.mapv(|x| x * x);
            }
            var /= cast::<f32, T>(class_size).unwrap();

            // Smooth variances
            let epsilon = cast(1e-9).unwrap();
            var.mapv_inplace(|v| if v < epsilon { epsilon } else { v });

            (class_idx, mean, var, cast(prior).unwrap())
        }).collect();

        for (class_idx, mean, var, prior) in results {
            self.means[class_idx] = mean;
            self.variances[class_idx] = var;
            self.priors[class_idx] = prior;
        }

        println!("Debug: Fit completed successfully, classes: {:?}", self.classes);
        Ok(())
    }

    fn predict(&self, x: &Array2<T>) -> Result<Array1<usize>, String> {
        let n_samples = x.nrows();
        println!("Debug: Predicting for {} samples", n_samples);
        let mut predictions = Array1::zeros(n_samples);

        for i in 0..n_samples {
            let sample = x.row(i);
            let mut max_prob = T::neg_infinity();
            let mut best_class = 0;

            for (class_idx, &class) in self.classes.iter().enumerate() {
                let mut log_prob = self.priors[class_idx].ln();
                let mean = &self.means[class_idx];
                let var = &self.variances[class_idx];

                for f in 0..sample.len() {
                    let diff = sample[f] - mean[f];
                    let log_gauss = -cast::<f64, T>(0.5).unwrap() * (cast::<f64, T>(2.0 * std::f64::consts::PI).unwrap() * var[f]).ln() - diff * diff / (cast::<f64, T>(2.0).unwrap() * var[f]);
                    log_prob += log_gauss;
                }

                if log_prob > max_prob {
                    max_prob = log_prob;
                    best_class = class;
                }
            }

            predictions[i] = best_class;
        }

        println!("Debug: Prediction completed, results: {:?}", predictions);
        Ok(predictions)
    }
}