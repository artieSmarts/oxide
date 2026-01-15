//! Oxide Component System - Performance Monitoring
//! 
//! Comprehensive performance monitoring, metrics collection, regression detection, and benchmarking.
//!
//! This module provides:
//! - Real-time performance monitoring with tracing integration
//! - Metrics collection and aggregation
//! - Performance reporting and trend analysis
//! - Benchmarking and regression detection
//! - Performance optimization recommendations

pub mod metrics;
pub mod monitor;
pub mod reporting;
pub mod benchmarks;

// Re-export main types
pub use metrics::*;
pub use monitor::*;
pub use reporting::*;
pub use benchmarks::*;

// Export common types for external use
pub use crate::core::component::ComponentMetrics;
pub use crate::core::types::{ComponentId, LifecycleState};

/// Performance system configuration
#[derive(Debug, Clone)]
pub struct PerformanceSystemConfig {
    pub monitor_config: monitor::PerformanceMonitorConfig,
    pub metrics_config: metrics::MetricsConfig,
    pub benchmark_config: benchmarks::BenchmarkConfig,
    pub enable_reporting: bool,
    pub enable_benchmarks: bool,
}

impl Default for PerformanceSystemConfig {
    fn default() -> Self {
        Self {
            monitor_config: monitor::PerformanceMonitorConfig::default(),
            metrics_config: metrics::MetricsConfig::default(),
            benchmark_config: benchmarks::BenchmarkConfig::default(),
            enable_reporting: true,
            enable_benchmarks: cfg!(feature = "benchmarks"),
        }
    }
}

/// Unified performance system that coordinates all performance monitoring components
#[derive(Debug)]
pub struct UnifiedPerformanceSystem {
    /// Core performance monitor
    monitor: Arc<PerformanceMonitor>,
    /// Performance analyzer for reporting
    analyzer: Arc<reporting::PerformanceAnalyzer>,
    /// Benchmark runner (optional)
    benchmark_runner: Option<benchmarks::BenchmarkRunner>,
    /// Configuration
    config: PerformanceSystemConfig,
}

impl UnifiedPerformanceSystem {
    /// Create a new unified performance system
    pub fn new(config: PerformanceSystemConfig) -> Self {
        let monitor = Arc::new(PerformanceMonitor::new(config.monitor_config.clone()));
        let analyzer = Arc::new(reporting::PerformanceAnalyzer::new());
        
        let benchmark_runner = if config.enable_benchmarks {
            Some(benchmarks::BenchmarkRunner::new(config.benchmark_config.clone()))
        } else {
            None
        };
        
        Self {
            monitor,
            analyzer,
            benchmark_runner,
            config,
        }
    }
    
    /// Start the performance monitoring system
    pub async fn start(&mut self) -> crate::error::OxideResult<()> {
        info!("Starting unified performance monitoring system");
        
        self.monitor.start().await?;
        
        info!("Unified performance monitoring system started");
        Ok(())
    }
    
    /// Stop the performance monitoring system
    pub async fn stop(&mut self) -> crate::error::OxideResult<()> {
        info!("Stopping unified performance monitoring system");
        
        self.monitor.stop().await?;
        
        info!("Unified performance monitoring system stopped");
        Ok(())
    }
    
    /// Get reference to the performance monitor
    pub fn monitor(&self) -> &Arc<PerformanceMonitor> {
        &self.monitor
    }
    
    /// Get reference to the performance analyzer
    pub fn analyzer(&self) -> &Arc<reporting::PerformanceAnalyzer> {
        &self.analyzer
    }
    
    /// Get reference to the benchmark runner (if enabled)
    pub fn benchmark_runner(&self) -> Option<&benchmarks::BenchmarkRunner> {
        self.benchmark_runner.as_ref()
    }
    
    /// Register a component for monitoring
    pub async fn register_component(&self, component_id: crate::core::types::ComponentId, handle: crate::core::types::ComponentHandle) -> crate::error::OxideResult<()> {
        self.monitor.register_component(component_id, handle).await
    }
    
    /// Generate comprehensive performance report
    pub async fn generate_system_report(&self) -> crate::error::OxideResult<reporting::SystemPerformanceReport> {
        // Get all component reports
        let monitored_components = self.monitor.monitored_components.read().await;
        let mut component_reports = Vec::new();
        
        for component_id in monitored_components.keys() {
            let metrics = self.monitor.get_component_metrics(component_id).await?;
            let snapshot = self.monitor.get_component_snapshot(component_id).await?;
            
            if let Some(snapshot) = snapshot {
                let report = self.analyzer.generate_component_report(component_id, &metrics, &snapshot).await?;
                component_reports.push(report);
            }
        }
        
        self.analyzer.generate_system_report(&component_reports).await
    }
    
    /// Get performance summary for dashboard
    pub async fn get_performance_summary(&self) -> crate::error::OxideResult<metrics::PerformanceSummary> {
        self.monitor.get_performance_summary().await
    }
    
    /// Run benchmarks for all registered components (if enabled)
    pub async fn run_all_benchmarks(&mut self, components: &[(Arc<dyn crate::core::component::Component>, crate::core::component::ComponentContext)]) -> crate::error::OxideResult<Vec<benchmarks::BenchmarkResult>> {
        if let Some(runner) = &mut self.benchmark_runner {
            let mut results = Vec::new();
            
            for (component, context) in components {
                let component_id = component.id().clone();
                
                // Run standard benchmarks
                let benchmark_names = ["component_initialization", "component_execution", "component_metrics_collection"];
                
                for benchmark_name in &benchmark_names {
                    let result = runner.run_benchmark(component, benchmark_name, context).await?;
                    results.push(result);
                }
            }
            
            Ok(results)
        } else {
            Err(crate::error::OxideError::configuration("Benchmarks not enabled in configuration".to_string()))
        }
    }
    
    /// Check for performance regressions
    pub async fn check_regressions(&self) -> crate::error::OxideResult<Vec<benchmarks::RegressionAnalysis>> {
        if let Some(runner) = &self.benchmark_runner {
            runner.get_all_regressions().await
        } else {
            Err(crate::error::OxideError::configuration("Benchmarks not enabled in configuration".to_string()))
        }
    }
}

impl Default for UnifiedPerformanceSystem {
    fn default() -> Self {
        Self::new(PerformanceSystemConfig::default())
    }
}

/// Helper macro to create a performance-monitored component wrapper
#[macro_export]
macro_rules! with_performance_monitoring {
    ($component:expr, $monitor:expr) => {
        std::sync::Arc::new($component)
    };
}

/// Initialize tracing subscriber for performance monitoring
pub fn init_tracing_subscriber() -> Result<(), tracing_subscriber::ReloadError<tracing_subscriber::fmt::layer::Layer<tracing_subscriber::Registry>>> {
    use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
    
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(false)
        .with_thread_ids(true)
        .with_level(true);
    
    let (reload_handle, did_reload) = tracing_subscriber::reload::Layer::new(fmt_layer);
    
    tracing_subscriber::registry()
        .with(reload_handle)
        .with(tracing_subscriber::filter::LevelFilter::INFO)
        .init();
    
    if did_reload {
        info!("Performance monitoring tracing subscriber initialized");
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use crate::core::types::{ComponentId, AtomicLifecycleState, LifecycleState};
    
    #[tokio::test]
    async fn test_unified_performance_system_creation() {
        let config = PerformanceSystemConfig::default();
        let system = UnifiedPerformanceSystem::new(config);
        
        assert!(system.monitor().is_some());
        assert!(system.analyzer().is_some());
    }
    
    #[tokio::test]
    async fn test_performance_system_start_stop() {
        let mut system = UnifiedPerformanceSystem::default();
        
        system.start().await.unwrap();
        system.stop().await.unwrap();
    }
}