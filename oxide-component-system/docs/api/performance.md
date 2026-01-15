# Performance Module API

The Performance module provides comprehensive performance monitoring, metrics collection, benchmarking, and regression detection for the Oxide Component System.

## UnifiedPerformanceSystem

The main performance monitoring system that coordinates all performance-related components.

```rust
#[derive(Debug)]
pub struct UnifiedPerformanceSystem {
    /// Core performance monitor
    monitor: Arc<PerformanceMonitor>,
    /// Performance analyzer for reporting
    analyzer: Arc<PerformanceAnalyzer>,
    /// Benchmark runner (optional)
    benchmark_runner: Option<BenchmarkRunner>,
    /// Configuration
    config: PerformanceSystemConfig,
}
```

### System Creation

```rust
impl UnifiedPerformanceSystem {
    /// Create a new unified performance system
    pub fn new(config: PerformanceSystemConfig) -> Self;
    
    /// Start the performance monitoring system
    pub async fn start(&mut self) -> OxideResult<()>;
    
    /// Stop the performance monitoring system
    pub async fn stop(&mut self) -> OxideResult<()>;
}
```

**Example:**
```rust
let config = PerformanceSystemConfig::default();
let mut system = UnifiedPerformanceSystem::new(config);

system.start().await?;
```

## PerformanceSystemConfig

Configuration for the performance monitoring system.

```rust
#[derive(Debug, Clone)]
pub struct PerformanceSystemConfig {
    pub monitor_config: PerformanceMonitorConfig,
    pub metrics_config: MetricsConfig,
    pub benchmark_config: BenchmarkConfig,
    pub enable_reporting: bool,
    pub enable_benchmarks: bool,
}

impl Default for PerformanceSystemConfig {
    fn default() -> Self {
        Self {
            monitor_config: PerformanceMonitorConfig::default(),
            metrics_config: MetricsConfig::default(),
            benchmark_config: BenchmarkConfig::default(),
            enable_reporting: true,
            enable_benchmarks: cfg!(feature = "benchmarks"),
        }
    }
}
```

## Metrics Collection

### MetricsStore

Core metrics storage and aggregation system.

```rust
#[derive(Debug)]
pub struct MetricsStore {
    /// Raw metric points storage
    raw_metrics: Arc<DashMap<(ComponentId, String), VecDeque<MetricPoint>>>,
    /// Aggregated metrics storage
    aggregated_metrics: Arc<DashMap<(ComponentId, String), AggregatedMetrics>>,
    /// Performance thresholds
    thresholds: Arc<RwLock<HashMap<(ComponentId, String), PerformanceThreshold>>>,
    /// Rolling statistics windows
    rolling_stats: Arc<DashMap<(ComponentId, String), RollingStats>>,
    /// Current alerts
    active_alerts: Arc<DashMap<String, PerformanceAlert>>,
    /// Configuration
    config: MetricsConfig,
}
```

### Recording Metrics

```rust
impl MetricsStore {
    /// Record a metric point
    pub async fn record_metric(
        &self, 
        component_id: &ComponentId, 
        name: &str, 
        value: f64, 
        tags: Option<HashMap<String, String>>
    ) -> OxideResult<()>;
}
```

**Example:**
```rust
let store = MetricsStore::new(MetricsConfig::default());
let component_id = ComponentId::new("my-component");

// Record a simple metric
store.record_metric(&component_id, "request_count", 1.0, None).await?;

// Record a metric with tags
let mut tags = HashMap::new();
tags.insert("endpoint".to_string(), "/api/users".to_string());
tags.insert("method".to_string(), "GET".to_string());

store.record_metric(&component_id, "response_time_ms", 45.2, Some(tags)).await?;
```

### Metrics Configuration

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub retention_period: Duration,
    pub aggregation_interval: Duration,
    pub rolling_window_size: usize,
    pub max_raw_metrics_per_component: usize,
    pub alert_cooldown: Duration,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            retention_period: Duration::from_secs(24 * 60 * 60), // 24 hours
            aggregation_interval: Duration::from_secs(60), // 1 minute
            rolling_window_size: 100,
            max_raw_metrics_per_component: 1000,
            alert_cooldown: Duration::from_secs(300), // 5 minutes
        }
    }
}
```

## Metric Types and Data Structures

### MetricPoint

Individual metric data point.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricPoint {
    pub timestamp: u64,
    pub component_id: ComponentId,
    pub name: String,
    pub value: f64,
    pub tags: HashMap<String, String>,
}
```

### MetricType

Type of metric for aggregation purposes.

```rust
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum MetricType {
    Counter,     // Monotonically increasing values
    Gauge,       // Point-in-time values
    Histogram,   // Distribution of values
    Timer,       // Duration measurements
}
```

### RollingStats

Rolling window statistics for metrics.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollingStats {
    pub window_size: usize,
    pub values: VecDeque<f64>,
    pub sum: f64,
    pub min: f64,
    pub max: f64,
    pub count: usize,
}

impl RollingStats {
    /// Create new rolling statistics with specified window size
    pub fn new(window_size: usize) -> Self;
    
    /// Add a new value to the statistics
    pub fn add_value(&mut self, value: f64);
    
    /// Get the average value
    pub fn average(&self) -> f64;
    
    /// Get the 50th percentile (median)
    pub fn percentile_50(&self) -> f64;
    
    /// Get the 95th percentile
    pub fn percentile_95(&self) -> f64;
    
    /// Get the 99th percentile
    pub fn percentile_99(&self) -> f64;
    
    /// Calculate percentile
    pub fn percentile(&self, p: f64) -> f64;
}
```

**Example:**
```rust
let mut stats = RollingStats::new(100); // 100-sample window

stats.add_value(10.0);
stats.add_value(20.0);
stats.add_value(30.0);

println!("Average: {:.2}", stats.average());
println!("95th percentile: {:.2}", stats.percentile_95());
```

## Performance Monitoring

### PerformanceMonitor

Real-time performance monitoring with tracing integration.

```rust
pub struct PerformanceMonitor {
    metrics_store: Arc<MetricsStore>,
    component_metrics: Arc<DashMap<ComponentId, ComponentMetricsSnapshot>>,
    monitoring_tasks: Arc<Mutex<Vec<JoinHandle<()>>>>,
    config: PerformanceMonitorConfig,
}
```

### PerformanceMonitorConfig

```rust
#[derive(Debug, Clone)]
pub struct PerformanceMonitorConfig {
    pub collection_interval: Duration,
    pub enable_tracing: bool,
    pub enable_alerting: bool,
    pub max_components_monitored: usize,
    pub enable_historical_tracking: bool,
}
```

## Benchmarking

### BenchmarkRunner

Automated benchmarking and regression detection.

```rust
pub struct BenchmarkRunner {
    results_store: Arc<BenchmarkResultsStore>,
    regression_detector: Arc<RegressionDetector>,
    config: BenchmarkConfig,
}
```

### Running Benchmarks

```rust
impl UnifiedPerformanceSystem {
    /// Run benchmarks for all registered components (if enabled)
    pub async fn run_all_benchmarks(
        &mut self, 
        components: &[(Arc<dyn Component>, ComponentContext)]
    ) -> OxideResult<Vec<BenchmarkResult>>;
}
```

**Example:**
```rust
// Run benchmarks for components
let components = vec![
    (Arc::new(my_component), context),
    (Arc::new(another_component), another_context),
];

let results = system.run_all_benchmarks(&components).await?;

for result in results {
    println!("Benchmark '{}': {:.2} ns/op", result.name, result.duration_ns_per_op);
}
```

## Performance Alerts

### PerformanceThreshold

Threshold configuration for performance alerts.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceThreshold {
    pub metric_name: String,
    pub warning_threshold: Option<f64>,
    pub critical_threshold: Option<f64>,
    pub comparison: ThresholdComparison,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ThresholdComparison {
    GreaterThan,
    LessThan,
    EqualTo,
}
```

### PerformanceAlert

Alert generated when thresholds are exceeded.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceAlert {
    pub component_id: ComponentId,
    pub metric_name: String,
    pub alert_level: AlertLevel,
    pub value: f64,
    pub threshold: f64,
    pub timestamp: u64,
    pub message: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum AlertLevel {
    Warning,
    Critical,
}
```

### Setting Thresholds

```rust
impl MetricsStore {
    /// Set performance threshold for a metric
    pub async fn set_threshold(
        &self, 
        component_id: &ComponentId, 
        metric_name: &str, 
        threshold: PerformanceThreshold
    ) -> OxideResult<()>;
}
```

**Example:**
```rust
// Set threshold for response time
let threshold = PerformanceThreshold {
    metric_name: "response_time_ms".to_string(),
    warning_threshold: Some(100.0),
    critical_threshold: Some(500.0),
    comparison: ThresholdComparison::GreaterThan,
};

store.set_threshold(&component_id, "response_time_ms", threshold).await?;
```

## Performance Reporting

### PerformanceAnalyzer

Analysis and reporting of performance data.

```rust
pub struct PerformanceAnalyzer {
    historical_data: Arc<DashMap<ComponentId, Vec<PerformanceSnapshot>>>,
    trend_analyzer: Arc<TrendAnalyzer>,
}
```

### Generating Reports

```rust
impl UnifiedPerformanceSystem {
    /// Generate comprehensive performance report
    pub async fn generate_system_report(&self) -> OxideResult<SystemPerformanceReport>;
    
    /// Get performance summary for dashboard
    pub async fn get_performance_summary(&self) -> OxideResult<PerformanceSummary>;
}
```

**Example:**
```rust
// Generate comprehensive report
let report = system.generate_system_report().await?;

println!("Overall performance score: {:.2}", report.overall_score);
println!("Components monitored: {}", report.component_reports.len());

// Get dashboard summary
let summary = system.get_performance_summary().await?;
println!("Active alerts: {}", summary.active_alerts);
```

## Regression Detection

### Checking for Regressions

```rust
impl UnifiedPerformanceSystem {
    /// Check for performance regressions
    pub async fn check_regressions(&self) -> OxideResult<Vec<RegressionAnalysis>>;
}
```

**Example:**
```rust
let regressions = system.check_regressions().await?;

for regression in regressions {
    if regression.regression_detected {
        println!("Performance regression detected in {}: {:.2}% degradation", 
                 regression.component_id, regression.regression_percentage);
    }
}
```

## Performance Summary

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceSummary {
    pub total_components: usize,
    pub total_metrics: usize,
    pub active_alerts: usize,
    pub performance_score: f64,
    pub timestamp: u64,
}
```

## Complete Usage Example

```rust
use oxide_components::*;
use std::collections::HashMap;

#[tokio::main]
async fn main() -> OxideResult<()> {
    // Create performance system
    let config = PerformanceSystemConfig {
        monitor_config: PerformanceMonitorConfig::default(),
        metrics_config: MetricsConfig {
            retention_period: Duration::from_secs(3600), // 1 hour
            rolling_window_size: 50,
            ..Default::default()
        },
        benchmark_config: BenchmarkConfig::default(),
        enable_reporting: true,
        enable_benchmarks: true,
    };

    let mut system = UnifiedPerformanceSystem::new(config);
    system.start().await?;

    // Record performance metrics
    let component_id = ComponentId::new("data-processor");
    
    // Record various metrics
    system.monitor().record_metric(&component_id, "requests_per_second", 150.0, None).await?;
    system.monitor().record_metric(&component_id, "response_time_ms", 45.5, None).await?;
    system.monitor().record_metric(&component_id, "memory_usage_mb", 256.0, None).await?;
    system.monitor().record_metric(&component_id, "cpu_usage_percent", 35.2, None).await?;

    // Set performance thresholds
    let response_time_threshold = PerformanceThreshold {
        metric_name: "response_time_ms".to_string(),
        warning_threshold: Some(100.0),
        critical_threshold: Some(500.0),
        comparison: ThresholdComparison::GreaterThan,
    };

    system.metrics_store().set_threshold(&component_id, "response_time_ms", response_time_threshold).await?;

    // Get current metrics
    let metrics = system.metrics_store().get_component_metrics(&component_id).await?;
    
    for metric in metrics {
        println!("Metric: {} = {:.2} (avg over {} samples)", 
                 metric.metric_name, 
                 metric.rolling_stats.average(),
                 metric.rolling_stats.count);
    }

    // Get performance summary
    let summary = system.get_performance_summary().await?;
    println!("Performance score: {:.2}/100", summary.performance_score);
    println!("Active alerts: {}", summary.active_alerts);

    // Check for regressions
    let regressions = system.check_regressions().await?;
    for regression in regressions {
        if regression.regression_detected {
            println!("Regression detected: {}% degradation", regression.regression_percentage);
        }
    }

    system.stop().await?;
    Ok(())
}
```

## Best Practices

### 1. Metric Naming Conventions
Use consistent, descriptive metric names:

```rust
// Good: Descriptive with units
store.record_metric(&component_id, "response_time_ms", 45.0, None).await?;
store.record_metric(&component_id, "requests_per_second", 150.0, None).await?;

// Bad: Unclear names
store.record_metric(&component_id, "time", 45.0, None).await?;
store.record_metric(&component_id, "count", 150.0, None).await?;
```

### 2. Tag Usage
Use tags for dimensional metrics:

```rust
let mut tags = HashMap::new();
tags.insert("method".to_string(), "GET".to_string());
tags.insert("endpoint".to_string(), "/api/users".to_string());
tags.insert("status".to_string(), "200".to_string());

store.record_metric(&component_id, "request_duration_ms", 45.0, Some(tags)).await?;
```

### 3. Threshold Configuration
Set appropriate thresholds based on historical data:

```rust
// Use percentiles for latency metrics
let p95_threshold = PerformanceThreshold {
    metric_name: "response_time_p95_ms".to_string(),
    warning_threshold: Some(200.0),
    critical_threshold: Some(500.0),
    comparison: ThresholdComparison::GreaterThan,
};
```

### 4. Alert Management
Implement alert cooldown periods to avoid alert fatigue:

```rust
// Configure alert cooldown to prevent spam
let config = MetricsConfig {
    alert_cooldown: Duration::from_secs(300), // 5 minutes
    ..Default::default()
};
```

### 5. Performance Budget
Monitor performance budgets and set alerts:

```rust
// Monitor if approaching performance budget
if response_time > performance_budget * 0.8 {
    // Trigger warning
    store.record_metric(&component_id, "budget_usage_percent", 
                       (response_time / performance_budget) * 100.0, None).await?;
}
```

---

*Next: [Security Module API](security.md)*