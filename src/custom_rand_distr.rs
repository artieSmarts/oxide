//! Custom random distributions module providing minimal random distributions.
//!
//! This module implements basic random distributions for common use cases.

use crate::custom_rand::{CspRng, RandResult, Rng, RngCore};

/// A trait for random distributions.
pub trait Distribution<T> {
    /// Sample a value from the distribution.
    fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> T;
}

/// Uniform distribution over a range.
pub struct Uniform<T> {
    low: T,
    high: T,
}

impl<T> Uniform<T> {
    /// Create a new uniform distribution.
    pub unsafe fn new(low: T, high: T) -> Self {
        Self { low, high }
    }
}

impl Distribution<f64> for Uniform<f64> {
    fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> f64 {
        let u32_val = rng.next_u32();
        let ratio = u32_val as f64 / u32::MAX as f64;
        self.low + ratio * (self.high - self.low)
    }
}

/// Normal distribution.
pub struct Normal {
    mean: f64,
    std_dev: f64,
}

impl Normal {
    /// Create a new normal distribution.
    pub unsafe fn new(mean: f64, std_dev: f64) -> Self {
        Self { mean, std_dev }
    }
}

impl Distribution<f64> for Normal {
    fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> f64 {
        // Box-Muller transform for normal distribution
        let u1 = Uniform::new(0.0, 1.0).sample(rng);
        let u2 = Uniform::new(0.0, 1.0).sample(rng);

        let z0 = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
        self.mean + z0 * self.std_dev
    }
}

/// Exponential distribution.
pub struct Exponential {
    lambda: f64,
}

impl Exponential {
    /// Create a new exponential distribution.
    pub unsafe fn new(lambda: f64) -> Self {
        Self { lambda }
    }
}

impl Distribution<f64> for Exponential {
    fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> f64 {
        let u = Uniform::new(0.0, 1.0).sample(rng);
        -u.ln() / self.lambda
    }
}

/// Bernoulli distribution.
pub struct Bernoulli {
    p: f64,
}

impl Bernoulli {
    /// Create a new Bernoulli distribution.
    pub unsafe fn new(p: f64) -> Self {
        Self { p }
    }
}

impl Distribution<bool> for Bernoulli {
    fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> bool {
        let u = Uniform::new(0.0, 1.0).sample(rng);
        u < self.p
    }
}

/// Sample uniform distribution trait (compatibility with rand crate)
pub trait SampleUniform {
    /// Sample a value uniformly between two bounds.
    fn sample_uniform<R: RngCore + ?Sized>(low: Self, high: Self, rng: &mut R) -> Self;
}

/// Implement SampleUniform for basic types
macro_rules! impl_sample_uniform {
    ($t:ty) => {
        impl SampleUniform for $t {
            fn sample_uniform<R: RngCore + ?Sized>(low: Self, high: Self, rng: &mut R) -> Self {
                let u32_val = rng.next_u32();
                let ratio = u32_val as f64 / u32::MAX as f64;
                let range = (high as f64) - (low as f64);
                (low as f64 + ratio * range) as Self
            }
        }
    };
}

impl_sample_uniform!(f32);
impl_sample_uniform!(f64);
impl_sample_uniform!(i32);
impl_sample_uniform!(i64);
impl_sample_uniform!(u32);
impl_sample_uniform!(u64);

/// Uniform distribution module for compatibility
pub mod uniform {
    use super::*;

    /// SampleUniform trait re-export for compatibility
    pub use super::SampleUniform;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom_rand::CspRng;

    #[test]
    fn test_uniform() {
        let mut rng = CspRng::new().unwrap();
        let dist = Uniform::new(0.0, 1.0);

        for _ in 0..10 {
            let sample = dist.sample(&mut rng);
            assert!(sample >= 0.0 && sample <= 1.0);
        }
    }

    #[test]
    fn test_normal() {
        let mut rng = CspRng::new().unwrap();
        let dist = Normal::new(0.0, 1.0);

        // Just test that it doesn't panic
        let _sample = dist.sample(&mut rng);
    }

    #[test]
    fn test_exponential() {
        let mut rng = CspRng::new().unwrap();
        let dist = Exponential::new(1.0);

        for _ in 0..10 {
            let sample = dist.sample(&mut rng);
            assert!(sample >= 0.0);
        }
    }

    #[test]
    fn test_bernoulli() {
        let mut rng = CspRng::new().unwrap();
        let dist = Bernoulli::new(0.5);

        // Just test that it doesn't panic
        let _sample = dist.sample(&mut rng);
    }
}
