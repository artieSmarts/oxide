//! Oxide Component System - Benchmarks and Regression Detection
//! 
//! This module provides performance benchmarking and regression detection capabilities
//! using the criterion crate for statistical analysis.

use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn};

#[cfg(feature = "benchmarks")]
use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};

use crate::core::types::ComponentId;
use crate::error::{OxideError, OxideResult};
use crate::core::component::{Component, ComponentContext};
use crate::performance::monitor::{ComponentPerformanceSnapshot, MonitoringStats};

/// Benchmark result for performance regression detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub component_id: ComponentId,
    pub benchmark_name: String,
    pub execution_time: Duration,
    pub iterations: u64,
    pub average_time_per_iteration: Duration,
    pub min_time: Duration,
    pub max_time: Duration,
    pub standard_deviation: f64,
    pub throughput: f64, // operations per second
    pub timestamp: u64,
    pub environment_info: EnvironmentInfo,
}

/// System environment information for benchmark context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentInfo {
    pub cpu_count: usize,
    pub memory_total: u64,
    pub rust_version: String,
    pub target_arch: String,
    pub target_os: String,
}

/// Performance regression detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegressionAnalysis {
    pub component_id: ComponentId,
    pub benchmark_name: String,
    pub regression_detected: bool,
    pub severity: RegressionSeverity,
    pub current_result: BenchmarkResult,
    pub baseline_result: Option<BenchmarkResult>,
    pub regression_percentage: f64,
    pub confidence_level: f64,
    pub analysis_period: Duration,
    pub recommendations: Vec<String>,
    pub timestamp: u64,
}

/// Severity levels for performance regressions
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum RegressionSeverity {
    None,
    Minor,    // 5-15% regression
    Moderate, // 15-30% regression
    Severe,   // 30-50% regression
    Critical, // >50% regression
}

/// Historical benchmark data for trend analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkHistory {
    pub component_id: ComponentId,
    pub benchmark_name: String,
    pub results: Vec<BenchmarkResult>,
    pub baseline_established: bool,
    pub last_update: u64,
}

/// Benchmark configuration
#[derive(Debug, Clone)]
pub struct BenchmarkConfig {
    pub warmup_iterations: u64,
    pub measurement_iterations: u64,
    pub confidence_level: f64,
    pub regression_threshold: f64, // Percentage threshold for regression detection
    pub history_retention_days: u64,
    pub auto_baseline_update: bool,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            warmup_iterations: 10,
            measurement_iterations: 100,
            confidence_level: 0.95,
            regression_threshold: 15.0, // 15% regression threshold
            history_retention_days: 30,
            auto_baseline_update: false,
        }
    }
}

/// Benchmark runner for component performance testing
#[derive(Debug)]
pub struct BenchmarkRunner {
    config: BenchmarkConfig,
    history: HashMap<(ComponentId, String), BenchmarkHistory>,
    current_baselines: HashMap<(ComponentId, String), BenchmarkResult>,
}

impl BenchmarkRunner {
    /// Create a new benchmark runner
    pub fn new(config: BenchmarkConfig) -> Self {
        Self {
            config,
            history: HashMap::new(),
            current_baselines: HashMap::new(),
        }
    }
    
    /// Run a benchmark for a component
    pub async fn run_benchmark<C: Component>(&mut self, component: &C, benchmark_name: &str, context: &ComponentContext) -> OxideResult<BenchmarkResult> {
        let component_id = component.id().clone();
        info!("Running benchmark '{}' for component {}", benchmark_name, component_id);
        
        // Get environment info
        let env_info = self.get_environment_info();
        
        // Create context for component execution
        let mut test_context = context.clone();
        
        // Warmup phase
        debug!("Starting warmup phase for benchmark '{}'", benchmark_name);
        for _ in 0..self.config.warmup_iterations {
            self.execute_benchmark_operation(component, benchmark_name, &mut test_context).await?;
        }
        
        // Measurement phase
        debug!("Starting measurement phase for benchmark '{}'", benchmark_name);
        let mut execution_times = Vec::with_capacity(self.config.measurement_iterations as usize);
        
        for _ in 0..self.config.measurement_iterations {
            let start_time = Instant::now();
            self.execute_benchmark_operation(component, benchmark_name, &mut test_context).await?;
            let execution_time = start_time.elapsed();
            execution_times.push(execution_time);
        }
        
        // Calculate statistics
        let total_time: Duration = execution_times.iter().sum();
        let iterations = self.config.measurement_iterations;
        let average_time = Duration::from_nanos(total_time.as_nanos() as u64 / iterations);
        let min_time = execution_times.iter().min().copied().unwrap_or_default();
        let max_time = execution_times.iter().max().copied().unwrap_or_default();
        
        // Calculate standard deviation
        let mean_nanos = average_time.as_nanos() as f64;
        let variance = execution_times.iter()
            .map(|t| {
                let diff = t.as_nanos() as f64 - mean_nanos;
                diff * diff
            })
            .sum::<f64>() / execution_times.len() as f64;
        let std_dev = variance.sqrt();
        
        // Calculate throughput (operations per second)
        let throughput = if average_time.as_secs() > 0 {
            1.0 / average_time.as_secs_f64()
        } else {
            f64::INFINITY
        };
        
        let result = BenchmarkResult {
            component_id,
            benchmark_name: benchmark_name.to_string(),
            execution_time: total_time,
            iterations,
            average_time_per_iteration: average_time,
            min_time,
            max_time,
            standard_deviation: std_dev,
            throughput,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            environment_info: env_info,
        };
        
        // Store in history
        self.store_benchmark_result(result.clone()).await?;
        
        // Check for regressions
        let regression_analysis = self.detect_regression(&result).await?;
        
        if regression_analysis.regression_detected {
            warn!("Performance regression detected in benchmark '{}' for component {}: {}%", 
                benchmark_name, component_id, regression_analysis.regression_percentage);
        } else {
            debug!("No performance regression detected in benchmark '{}' for component {}", 
                benchmark_name, component_id);
        }
        
        Ok(result)
    }
    
    /// Execute a specific benchmark operation
    async fn execute_benchmark_operation<C: Component>(
        &self, 
        component: &C, 
        benchmark_name: &str, 
        context: &ComponentContext
    ) -> OxideResult<()> {
        match benchmark_name {
            "component_initialization" => {
                // Benchmark component initialization
                let temp_component_id = crate::core::types::ComponentId::new(format!("bench-{}-{}", component.id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()));
                let _ = component.initialize(context).await;
            }
            "component_execution" => {
                // Benchmark component execution
                let _ = component.start(context).await;
                let _ = component.stop(context).await;
            }
            "component_metrics_collection" => {
                // Benchmark metrics collection
                let _ = component.get_metrics();
            }
            "component_health_check" => {
                // Benchmark health check
                let _ = component.health_status();
            }
            "component_validation" => {
                // Benchmark validation operations
                let config = crate::core::component::ComponentConfig {
                    component_id: component.id().clone(),
                    settings: HashMap::new(),
                    enabled: true,
                    auto_start: false,
                    health_check_interval: None,
                };
                let _ = component.validate_configuration(&config);
            }
            _ => {
                // Generic component operation benchmark
                let _ = component.get_metrics();
                let _ = component.health_status();
            }
        }
        
        Ok(())
    }
    
    /// Store benchmark result in history
    async fn store_benchmark_result(&mut self, result: BenchmarkResult) -> OxideResult<()> {
        let key = (result.component_id.clone(), result.benchmark_name.clone());
        let history_entry = self.history.entry(key.clone()).or_insert(BenchmarkHistory {
            component_id: result.component_id.clone(),
            benchmark_name: result.benchmark_name.clone(),
            results: Vec::new(),
            baseline_established: false,
            last_update: 0,
        });
        
        history_entry.results.push(result.clone());
        history_entry.last_update = result.timestamp;
        
        // Maintain history size (keep last 100 results per benchmark)
        if history_entry.results.len() > 100 {
            history_entry.results.remove(0);
        }
        
        // Update baseline if needed
        if self.config.auto_baseline_update || !history_entry.baseline_established {
            self.update_baseline(&key, &result).await?;
            history_entry.baseline_established = true;
        }
        
        Ok(())
    }
    
    /// Update baseline for a benchmark
    async fn update_baseline(&mut self, key: &(ComponentId, String), result: &BenchmarkResult) -> OxideResult<()> {
        // Use the median of recent results as baseline
        let history = self.history.get(key);
        if let Some(history_entry) = history {
            let recent_results = &history_entry.results;
            if recent_results.len() >= 10 {
                let mut times: Vec<Duration> = recent_results.iter()
                    .take(10) // Last 10 results
                    .map(|r| r.average_time_per_iteration)
                    .collect();
                
                times.sort();
                let median_index = times.len() / 2;
                let baseline_time = times[median_index];
                
                let baseline = BenchmarkResult {
                    component_id: result.component_id.clone(),
                    benchmark_name: result.benchmark_name.clone(),
                    execution_time: baseline_time * result.iterations,
                    iterations: result.iterations,
                    average_time_per_iteration: baseline_time,
                    min_time: *times.first().unwrap_or(&Duration::from_secs(0)),
                    max_time: *times.last().unwrap_or(&Duration::from_secs(0)),
                    standard_deviation: 0.0, // Would calculate from baseline data
                    throughput: if baseline_time.as_secs() > 0 {
                        1.0 / baseline_time.as_secs_f64()
                    } else {
                        f64::INFINITY
                    },
                    timestamp: result.timestamp,
                    environment_info: result.environment_info.clone(),
                };
                
                self.current_baselines.insert(key.clone(), baseline);
            }
        }
        
        Ok(())
    }
    
    /// Detect performance regression
    async fn detect_regression(&self, current_result: &BenchmarkResult) -> OxideResult<RegressionAnalysis> {
        let key = (current_result.component_id.clone(), current_result.benchmark_name.clone());
        let baseline_result = self.current_baselines.get(&key);
        
        let mut regression_detected = false;
        let mut severity = RegressionSeverity::None;
        let mut regression_percentage = 0.0;
        let mut confidence_level = 0.0;
        
        if let Some(baseline) = baseline_result {
            // Calculate regression percentage
            let baseline_time = baseline.average_time_per_iteration.as_secs_f64();
            let current_time = current_result.average_time_per_iteration.as_secs_f64();
            
            if baseline_time > 0.0 {
                regression_percentage = ((current_time - baseline_time) / baseline_time) * 100.0;
                
                // Determine severity
                if regression_percentage > self.config.regression_threshold {
                    regression_detected = true;
                    severity = if regression_percentage > 50.0 {
                        RegressionSeverity::Critical
                    } else if regression_percentage > 30.0 {
                        RegressionSeverity::Severe
                    } else if regression_percentage > 15.0 {
                        RegressionSeverity::Moderate
                    } else {
                        RegressionSeverity::Minor
                    };
                }
                
                // Calculate confidence level based on standard deviation
                let combined_std_dev = (current_result.standard_deviation + baseline.standard_deviation) / 2.0;
                if combined_std_dev > 0.0 {
                    confidence_level = (1.0 - (combined_std_dev / current_time)).clamp(0.0, 1.0);
                } else {
                    confidence_level = 1.0;
                }
            }
        }
        
        // Generate recommendations
        let mut recommendations = Vec::new();
        if regression_detected {
            recommendations.push("Review recent code changes".to_string());
            recommendations.push("Profile component execution".to_string());
            if severity >= RegressionSeverity::Moderate {
                recommendations.push("Consider performance optimization".to_string());
                recommendations.push("Implement performance monitoring".to_string());
            }
            if severity >= RegressionSeverity::Severe {
                recommendations.push("Immediate performance investigation required".to_string());
                recommendations.push("Consider rollback to previous version".to_string());
            }
        }
        
        Ok(RegressionAnalysis {
            component_id: current_result.component_id.clone(),
            benchmark_name: current_result.benchmark_name.clone(),
            regression_detected,
            severity,
            current_result: current_result.clone(),
            baseline_result: baseline_result.cloned(),
            regression_percentage,
            confidence_level,
            analysis_period: Duration::from_secs(86400), // 24 hours
            recommendations,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        })
    }
    
    /// Get environment information
    fn get_environment_info(&self) -> EnvironmentInfo {
        EnvironmentInfo {
            cpu_count: num_cpus::get(),
            memory_total: self.get_total_memory(),
            rust_version: env!("CARGO_PKG_VERSION").to_string(),
            target_arch: env!("TARGET_ARCH").to_string(),
            target_os: env!("TARGET_OS").to_string(),
        }
    }
    
    /// Get total system memory (placeholder implementation)
    fn get_total_memory(&self) -> u64 {
        // In a real implementation, this would query system memory
        // For now, return a placeholder value
        8 * 1024 * 1024 * 1024 // 8GB
    }
    
    /// Get benchmark history for a component and benchmark
    pub async fn get_benchmark_history(&self, component_id: &ComponentId, benchmark_name: &str) -> OxideResult<Option<BenchmarkHistory>> {
        let key = (component_id.clone(), benchmark_name.to_string());
        Ok(self.history.get(&key).cloned())
    }
    
    /// Get current baseline for a benchmark
    pub async fn get_baseline(&self, component_id: &ComponentId, benchmark_name: &str) -> OxideResult<Option<BenchmarkResult>> {
        let key = (component_id.clone(), benchmark_name.to_string());
        Ok(self.current_baselines.get(&key).cloned())
    }
    
    /// Set manual baseline for a benchmark
    pub async fn set_baseline(&mut self, component_id: &ComponentId, benchmark_name: &str, baseline: BenchmarkResult) -> OxideResult<()> {
        let key = (component_id.clone(), benchmark_name.to_string());
        self.current_baselines.insert(key, baseline);
        
        // Update history baseline flag
        if let Some(history) = self.history.get_mut(&key) {
            history.baseline_established = true;
        }
        
        Ok(())
    }
    
    /// Get all regression analyses
    pub async fn get_all_regressions(&self) -> OxideResult<Vec<RegressionAnalysis>> {
        let mut regressions = Vec::new();
        
        for (key, baseline) in &self.current_baselines {
            // Create a mock current result for regression detection
            let current_result = baseline.clone();
            let regression_analysis = self.detect_regression(&current_result).await?;
            if regression_analysis.regression_detected {
                regressions.push(regression_analysis);
            }
        }
        
        Ok(regressions)
    }
    
    /// Clear benchmark history
    pub async fn clear_history(&mut self) -> OxideResult<()> {
        self.history.clear();
        self.current_baselines.clear();
        Ok(())
    }
    
    /// Get benchmark statistics
    pub async fn get_statistics(&self) -> OxideResult<BenchmarkStatistics> {
        let mut total_benchmarks = 0;
        let mut benchmarks_with_baseline = 0;
        let mut total_regressions = 0;
        
        for (key, history) in &self.history {
            total_benchmarks += 1;
            if history.baseline_established {
                benchmarks_with_baseline += 1;
            }
        }
        
        // Count regressions (simplified)
        for (_, baseline) in &self.current_baselines {
            if let Some(history) = self.history.get(&((baseline.component_id.clone()), baseline.benchmark_name.clone())) {
                if history.results.len() > 1 {
                    let recent_result = history.results.last().unwrap();
                    let regression_analysis = self.detect_regression(recent_result).await?;
                    if regression_analysis.regression_detected {
                        total_regressions += 1;
                    }
                }
            }
        }
        
        Ok(BenchmarkStatistics {
            total_benchmarks,
            benchmarks_with_baseline,
            total_regressions,
            history_size: self.history.len(),
        })
    }
}

/// Benchmark statistics summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkStatistics {
    pub total_benchmarks: usize,
    pub benchmarks_with_baseline: usize,
    pub total_regressions: usize,
    pub history_size: usize,
}

#[cfg(feature = "benchmarks")]
/// Criterion-based benchmarks for oxide components
pub fn run_criterion_benchmarks() {
    let criterion = Criterion::default()
        .configure_from_args()
        .sample_size(100);
    
    // Component initialization benchmark
    criterion.bench_function("component_init", |b| {
        b.iter(|| {
            // This would be replaced with actual component initialization
            black_box(std::thread::sleep(Duration::from_micros(100)));
        });
    });
    
    // Component execution benchmark
    criterion.bench_function("component_execution", |b| {
        b.iter(|| {
            // This would be replaced with actual component execution
            black_box(std::thread::sleep(Duration::from_micros(50)));
        });
    });
}

#[cfg(feature = "benchmarks")]
criterion_group!(benches, run_criterion_benchmarks);
#[cfg(feature = "benchmarks")]
criterion_main!(benches);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{ComponentId, LifecycleState};
    use std::sync::Arc;
    
    #[tokio::test]
    async fn test_benchmark_runner_creation() {
        let config = BenchmarkConfig::default();
        let runner = BenchmarkRunner::new(config);
        
        assert_eq!(runner.config.warmup_iterations, 10);
        assert_eq!(runner.config.measurement_iterations, 100);
    }
    
    #[tokio::test]
    async fn test_benchmark_result_storage() {
        let mut runner = BenchmarkRunner::new(BenchmarkConfig::default());
        let component_id = ComponentId::new("test-component");
        
        let result = BenchmarkResult {
            component_id: component_id.clone(),
            benchmark_name: "test_benchmark".to_string(),
            execution_time: Duration::from_millis(100),
            iterations: 10,
            average_time_per_iteration: Duration::from_millis(10),
            min_time: Duration::from_millis(8),
            max_time: Duration::from_millis(12),
            standard_deviation: 1.5,
            throughput: 100.0,
            timestamp: 0,
            environment_info: EnvironmentInfo {
                cpu_count: 4,
                memory_total: 8_000_000_000,
                rust_version: "1.0".to_string(),
                target_arch: "x86_64".to_string(),
                target_os: "linux".to_string(),
            },
        };
        
        runner.store_benchmark_result(result.clone()).await.unwrap();
        
        let history = runner.get_benchmark_history(&component_id, "test_benchmark").await.unwrap();
        assert!(history.is_some());
        assert_eq!(history.unwrap().results.len(), 1);
    }
    
    #[tokio::test]
    async fn test_regression_detection() {
        let mut runner = BenchmarkRunner::new(BenchmarkConfig::default());
        let component_id = ComponentId::new("test-component");
        
        // Create baseline result
        let baseline = BenchmarkResult {
            component_id: component_id.clone(),
            benchmark_name: "test_benchmark".to_string(),
            execution_time: Duration::from_millis(100),
            iterations: 10,
            average_time_per_iteration: Duration::from_millis(10),
            min_time: Duration::from_millis(8),
            max_time: Duration::from_millis(12),
            standard_deviation: 1.0,
            throughput: 100.0,
            timestamp: 0,
            environment_info: EnvironmentInfo {
                cpu_count: 4,
                memory_total: 8_000_000_000,
                rust_version: "1.0".to_string(),
                target_arch: "x86_64".to_string(),
                target_os: "linux".to_string(),
            },
        };
        
        runner.set_baseline(&component_id, "test_benchmark", baseline).await.unwrap();
        
        // Create current result with 20% regression
        let current = BenchmarkResult {
            component_id: component_id.clone(),
            benchmark_name: "test_benchmark".to_string(),
            execution_time: Duration::from_millis(120),
            iterations: 10,
            average_time_per_iteration: Duration::from_millis(12),
            min_time: Duration::from_millis(10),
            max_time: Duration::from_millis(14),
            standard_deviation: 1.2,
            throughput: 83.33,
            timestamp: 1,
            environment_info: baseline.environment_info.clone(),
        };
        
        let regression_analysis = runner.detect_regression(&current).await.unwrap();
        assert!(regression_analysis.regression_detected);
        assert_eq!(regression_analysis.severity, RegressionSeverity::Moderate);
        assert!(regression_analysis.regression_percentage > 15.0);
    }
}