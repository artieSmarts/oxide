use criterion::{Criterion, black_box, criterion_group, criterion_main};
use ndarray::{Array1, Array2};
use oxide::ml::{Classifier, GaussianNaiveBayes};

#[cfg(not(feature = "custom_ml"))]
use linfa::prelude::*;
#[cfg(not(feature = "custom_ml"))]
use linfa_bayes::GaussianNb;

fn generate_test_data(n_samples: usize, n_features: usize) -> (Array2<f32>, Array1<usize>) {
    let mut features = Array2::zeros((n_samples, n_features));
    let mut targets = Array1::zeros(n_samples);

    // Simple synthetic data: class 0 has lower values, class 1 higher
    for i in 0..n_samples {
        for j in 0..n_features {
            features[[i, j]] = if i % 2 == 0 {
                (j as f32) * 0.1
            } else {
                (j as f32) * 0.1 + 1.0
            };
        }
        targets[i] = if i % 2 == 0 { 0 } else { 1 };
    }

    (features, targets)
}

#[cfg(feature = "custom_ml")]
fn bench_custom_fit(c: &mut Criterion) {
    let (features, targets) = generate_test_data(10000, 10);

    c.bench_function("custom_ml_fit", |b| {
        b.iter(|| {
            let mut model = GaussianNaiveBayes::new();
            black_box(model.fit(&features, &targets).unwrap());
        })
    });
}

#[cfg(feature = "custom_ml")]
fn bench_custom_predict(c: &mut Criterion) {
    let (features, targets) = generate_test_data(10000, 10);
    let mut model = GaussianNaiveBayes::new();
    model.fit(&features, &targets).unwrap();

    c.bench_function("custom_ml_predict", |b| {
        b.iter(|| {
            black_box(model.predict(&features).unwrap());
        })
    });
}

#[cfg(not(feature = "custom_ml"))]
fn bench_linfa_fit(c: &mut Criterion) {
    let (features, targets) = generate_test_data(10000, 10);

    c.bench_function("linfa_fit", |b| {
        b.iter(|| {
            let dataset = Dataset::new(features.clone(), targets.clone());
            black_box(GaussianNb::params().fit(&dataset).unwrap());
        })
    });
}

#[cfg(not(feature = "custom_ml"))]
fn bench_linfa_predict(c: &mut Criterion) {
    let (features, targets) = generate_test_data(10000, 10);
    let dataset = Dataset::new(features.clone(), targets.clone());
    let model = GaussianNb::params().fit(&dataset).unwrap();

    c.bench_function("linfa_predict", |b| {
        b.iter(|| {
            black_box(model.predict(&features));
        })
    });
}

#[cfg(feature = "custom_ml")]
criterion_group!(custom_benches, bench_custom_fit, bench_custom_predict);

#[cfg(not(feature = "custom_ml"))]
criterion_group!(linfa_benches, bench_linfa_fit, bench_linfa_predict);

#[cfg(feature = "custom_ml")]
criterion_main!(custom_benches);

#[cfg(not(feature = "custom_ml"))]
criterion_main!(linfa_benches);
