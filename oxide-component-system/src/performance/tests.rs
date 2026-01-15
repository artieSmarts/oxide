//! Performance monitoring tests for the oxide component system.
//!
//! This module tests the performance monitoring infrastructure including:
//! - Metrics collection and aggregation
//! - Performance tracking and alerting
//! - Benchmark integration
//! - System health monitoring

use std::collections::HashMap;
use std::time::{Duration, Instant};

use tokio::time::sleep;

use crate::core::types::{ComponentId, ComponentVersion, Capability};
use crate::error::{OxideError, OxideResult};
use crate::performance::metrics::MetricsCollector;
use crate::performance::monitoring::{PerformanceMonitor, HealthStatus, AlertLevel};
use crate::performance::reporting::{ReportGenerator, PerformanceReport};
use crate::performance::benchmarks::BenchmarkRunner;

// Mock implementations for testing
mockall::mock! {
    PerformanceMonitorExt {
        async fn start_tracking(&self, component_id: ComponentId) -> OxideResult<()>;
        async fn stop_tracking(&self, component_id: ComponentId) -> OxideResult<()>;
        async fn record_metric(&self, component_id: ComponentId, metric_name: &str, value: f64) -> OxideResult<()>;
        async fn get_current_metrics(&self, component_id: ComponentId) -> OxideResult<HashMap<String, f64>>;
        async fn get_health_status(&self, component_id: ComponentId) -> OxideResult<HealthStatus>;
        async fn set_threshold(&self, component_id: ComponentId, metric: &str, threshold: f64) -> OxideResult<()>;
        async fn get_alerts(&self) -> OxideResult<Vec<(AlertLevel, String)>>;
    }
}

mockall::mock! {
    MetricsCollectorExt {
        async fn record_execution_time(&self, component_id: ComponentId, duration: Duration) -> OxideResult<()>;
        async fn record_memory_usage(&self, component_id: ComponentId, bytes: u64) -> OxideResult<()>;
        async fn record_cpu_usage(&self, component_id: ComponentId, percentage: f64) -> OxideResult<()>;
        async fn record_custom_metric(&self, component_id: ComponentId, name: &str, value: f64) -> OxideResult<()>;
        async fn aggregate_metrics(&self, time_window: Duration) -> OxideResult<HashMap<String, f64>>;
    }
}

mockall::mock! {
    ReportGeneratorExt {
        async fn generate_performance_report(&self, component_id: ComponentId) -> OxideResult<PerformanceReport>;
        async fn generate_system_report(&self) -> OxideResult<PerformanceReport>;
        async fn export_report(&self, report: &PerformanceReport, format: &str) -> OxideResult<String>;
    }
}

mockall::mock! {
    BenchmarkRunnerExt {
        async fn run_component_benchmarks(&self, component_id: ComponentId) -> OxideResult<HashMap<String, Duration>>;
        async fn run_system_benchmarks(&self) -> OxideResult<HashMap<String, Duration>>;
        async fn compare_benchmarks(&self, baseline: &HashMap<String, Duration>, current: &HashMap<String, Duration>) -> OxideResult<HashMap<String, f64>>;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{ComponentType, Capability, ResourceRequirements};
    use crate::performance::monitoring::PerformanceMonitorExt;
    use crate::performance::metrics::MetricsCollectorExt;
    use crate::performance::reporting::ReportGeneratorExt;
    use crate::performance::benchmarks::BenchmarkRunnerExt;

    fn create_test_component_id() -> ComponentId {
        ComponentId::new("test-component", ComponentVersion::new(1, 0, 0))
    }

    fn create_test_capability() -> Capability {
        Capability::new("test.capability", ComponentVersion::new(1, 0, 0))
    }

    #[tokio::test]
    async fn test_metrics_collection_basic() {
        let mut mock_collector = MockMetricsCollectorExt::new();
        
        let component_id = create_test_component_id();
        
        mock_collector
            .expect_record_execution_time()
            .withf(move |id, duration| *id == component_id && *duration == Duration::from_millis(100))
            .times(1)
            .returning(|_, _| Ok(()));
            
        mock_collector
            .expect_record_memory_usage()
            .withf(move |id, bytes| *id == component_id && *bytes == 1024 * 1024)
            .times(1)
            .returning(|_, _| Ok(()));
            
        mock_collector
            .expect_record_cpu_usage()
            .withf(move |id, percentage| *id == component_id && (*percentage - 45.5).abs() < 0.001)
            .times(1)
            .returning(|_, _| Ok(()));
        
        // Test execution time recording
        mock_collector.record_execution_time(component_id, Duration::from_millis(100)).await.unwrap();
        
        // Test memory usage recording
        mock_collector.record_memory_usage(component_id, 1024 * 1024).await.unwrap();
        
        // Test CPU usage recording
        mock_collector.record_cpu_usage(component_id, 45.5).await.unwrap();
    }

    #[tokio::test]
    async fn test_performance_monitoring_lifecycle() {
        let mut mock_monitor = MockPerformanceMonitorExt::new();
        let component_id = create_test_component_id();
        
        // Test start tracking
        mock_monitor
            .expect_start_tracking()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| Ok(()));
            
        // Test stop tracking
        mock_monitor
            .expect_stop_tracking()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| Ok(()));
            
        // Test metric recording
        mock_monitor
            .expect_record_metric()
            .withf(move |id, name, value| *id == component_id && *name == "response_time" && (*value - 150.0).abs() < 0.001)
            .times(1)
            .returning(|_, _, _| Ok(()));
        
        // Test health status retrieval
        mock_monitor
            .expect_get_health_status()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| Ok(HealthStatus::Healthy));
        
        // Execute monitoring lifecycle
        mock_monitor.start_tracking(component_id).await.unwrap();
        mock_monitor.record_metric(component_id, "response_time", 150.0).await.unwrap();
        let health_status = mock_monitor.get_health_status(component_id).await.unwrap();
        assert_eq!(health_status, HealthStatus::Healthy);
        mock_monitor.stop_tracking(component_id).await.unwrap();
    }

    #[tokio::test]
    async fn test_performance_threshold_alerting() {
        let mut mock_monitor = MockPerformanceMonitorExt::new();
        let component_id = create_test_component_id();
        
        // Set threshold for response time
        mock_monitor
            .expect_set_threshold()
            .withf(move |id, metric, threshold| 
                *id == component_id && *metric == "response_time" && (*threshold - 200.0).abs() < 0.001)
            .times(1)
            .returning(|_, _, _| Ok(()));
        
        // Record metric that exceeds threshold
        mock_monitor
            .expect_record_metric()
            .withf(move |id, metric, value| 
                *id == component_id && *metric == "response_time" && (*value - 250.0).abs() < 0.001)
            .times(1)
            .returning(|_, _, _| Ok(()));
        
        // Get alerts (should contain threshold exceeded alert)
        mock_monitor
            .expect_get_alerts()
            .times(1)
            .returning(|| Ok(vec![
                (AlertLevel::Warning, "Response time threshold exceeded: 250.0ms > 200.0ms".to_string()),
            ]));
        
        // Set threshold
        mock_monitor.set_threshold(component_id, "response_time", 200.0).await.unwrap();
        
        // Record excessive metric
        mock_monitor.record_metric(component_id, "response_time", 250.0).await.unwrap();
        
        // Check for alerts
        let alerts = mock_monitor.get_alerts().await.unwrap();
        assert!(!alerts.is_empty());
        assert_eq!(alerts[0].0, AlertLevel::Warning);
        assert!(alerts[0].1.contains("threshold exceeded"));
    }

    #[tokio::test]
    async fn test_performance_report_generation() {
        let mut mock_generator = MockReportGeneratorExt::new();
        let component_id = create_test_component_id();
        
        // Mock component report generation
        mock_generator
            .expect_generate_performance_report()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| {
                Ok(PerformanceReport {
                    component_id,
                    timestamp: Instant::now(),
                    metrics: HashMap::from([
                        ("avg_response_time".to_string(), 120.5),
                        ("max_response_time".to_string(), 300.0),
                        ("min_response_time".to_string(), 50.0),
                        ("cpu_usage".to_string(), 65.2),
                        ("memory_usage_mb".to_string(), 128.0),
                    ]),
                    alerts: vec![],
                    recommendations: vec![
                        "Consider optimizing response time".to_string(),
                        "Monitor memory usage".to_string(),
                    ],
                })
            });
        
        // Mock system report generation
        mock_generator
            .expect_generate_system_report()
            .times(1)
            .returning(|| {
                Ok(PerformanceReport {
                    component_id: ComponentId::new("system", ComponentVersion::new(1, 0, 0)),
                    timestamp: Instant::now(),
                    metrics: HashMap::from([
                        ("total_components".to_string(), 5.0),
                        ("active_components".to_string(), 4.0),
                        ("system_cpu_usage".to_string(), 45.8),
                        ("system_memory_usage_mb".to_string(), 512.0),
                    ]),
                    alerts: vec![],
                    recommendations: vec!["System performance is optimal".to_string()],
                })
            });
        
        // Mock report export
        mock_generator
            .expect_export_report()
            .withf(move |report, format| 
                *format == "json" && report.component_id == component_id)
            .times(1)
            .returning(|report, format| {
                Ok(format!("{{\"component_id\":\"{}\",\"format\":\"{}\"}}", 
                          report.component_id.to_string(), format))
            });
        
        // Generate and export reports
        let component_report = mock_generator.generate_performance_report(component_id).await.unwrap();
        assert!(!component_report.metrics.is_empty());
        assert!(!component_report.recommendations.is_empty());
        
        let system_report = mock_generator.generate_system_report().await.unwrap();
        assert_eq!(system_report.metrics["total_components"], 5.0);
        
        let exported_report = mock_generator.export_report(&component_report, "json").await.unwrap();
        assert!(exported_report.contains("component_id"));
    }

    #[tokio::test]
    async fn test_benchmark_integration() {
        let mut mock_runner = MockBenchmarkRunnerExt::new();
        let component_id = create_test_component_id();
        
        // Mock component benchmarks
        let benchmark_results = HashMap::from([
            ("initialization".to_string(), Duration::from_millis(50)),
            ("processing".to_string(), Duration::from_millis(200)),
            ("cleanup".to_string(), Duration::from_millis(25)),
        ]);
        
        mock_runner
            .expect_run_component_benchmarks()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| Ok(benchmark_results.clone()));
        
        // Mock system benchmarks
        let system_results = HashMap::from([
            ("registry_lookup".to_string(), Duration::from_micros(10)),
            ("dependency_resolution".to_string(), Duration::from_millis(15)),
            ("lifecycle_transition".to_string(), Duration::from_millis(30)),
        ]);
        
        mock_runner
            .expect_run_system_benchmarks()
            .times(1)
            .returning(|| Ok(system_results));
        
        // Mock benchmark comparison
        let comparison_results = HashMap::from([
            ("initialization".to_string(), 0.95), // 5% faster
            ("processing".to_string(), 1.08),     // 8% slower
            ("cleanup".to_string(), 1.02),        // 2% slower
        ]);
        
        mock_runner
            .expect_compare_benchmarks()
            .times(1)
            .returning(|_, _| Ok(comparison_results.clone()));
        
        // Run benchmarks
        let component_benchmarks = mock_runner.run_component_benchmarks(component_id).await.unwrap();
        assert_eq!(component_benchmarks["initialization"], Duration::from_millis(50));
        
        let system_benchmarks = mock_runner.run_system_benchmarks().await.unwrap();
        assert_eq!(system_benchmarks["registry_lookup"], Duration::from_micros(10));
        
        // Compare benchmarks (simulate baseline vs current)
        let baseline = HashMap::from([
            ("initialization".to_string(), Duration::from_millis(52)),
            ("processing".to_string(), Duration::from_millis(185)),
            ("cleanup".to_string(), Duration::from_millis(24)),
        ]);
        
        let current = HashMap::from([
            ("initialization".to_string(), Duration::from_millis(50)),
            ("processing".to_string(), Duration::from_millis(200)),
            ("cleanup".to_string(), Duration::from_millis(25)),
        ]);
        
        let comparison = mock_runner.compare_benchmarks(&baseline, &current).await.unwrap();
        assert_eq!(comparison["initialization"], 0.95); // 5% improvement
        assert_eq!(comparison["processing"], 1.08);     // 8% regression
    }

    #[tokio::test]
    async fn test_concurrent_performance_monitoring() {
        let mut mock_monitor = MockPerformanceMonitorExt::new();
        let component_ids = vec![
            ComponentId::new("comp-1", ComponentVersion::new(1, 0, 0)),
            ComponentId::new("comp-2", ComponentVersion::new(1, 0, 0)),
            ComponentId::new("comp-3", ComponentVersion::new(1, 0, 0)),
        ];
        
        // Setup expectations for concurrent operations
        for component_id in &component_ids {
            mock_monitor
                .expect_start_tracking()
                .withf(move |id| *id == *component_id)
                .times(1)
                .returning(|_| Ok(()));
                
            mock_monitor
                .expect_record_metric()
                .withf(move |id, name, value| 
                    *id == *component_id && *name == "throughput" && (*value - 1000.0).abs() < 0.001)
                .times(1)
                .returning(|_, _, _| Ok(()));
                
            mock_monitor
                .expect_get_health_status()
                .withf(move |id| *id == *component_id)
                .times(1)
                .returning(|_| Ok(HealthStatus::Healthy));
                
            mock_monitor
                .expect_stop_tracking()
                .withf(move |id| *id == *component_id)
                .times(1)
                .returning(|_| Ok(()));
        }
        
        // Run concurrent monitoring operations
        let mut handles = vec![];
        
        for component_id in component_ids.clone() {
            let mut monitor = MockPerformanceMonitorExt::new();
            
            // Setup expectations for this specific component
            monitor
                .expect_start_tracking()
                .withf(move |id| *id == component_id)
                .returning(|_| Ok(()));
                
            monitor
                .expect_record_metric()
                .withf(move |id, name, value| 
                    *id == component_id && *name == "throughput" && (*value - 1000.0).abs() < 0.001)
                .returning(|_, _, _| Ok(()));
                
            monitor
                .expect_get_health_status()
                .withf(move |id| *id == component_id)
                .returning(|_| Ok(HealthStatus::Healthy));
                
            monitor
                .expect_stop_tracking()
                .withf(move |id| *id == component_id)
                .returning(|_| Ok(()));
            
            let handle = tokio::spawn(async move {
                monitor.start_tracking(component_id).await.unwrap();
                sleep(Duration::from_millis(10)).await;
                monitor.record_metric(component_id, "throughput", 1000.0).await.unwrap();
                let health = monitor.get_health_status(component_id).await.unwrap();
                assert_eq!(health, HealthStatus::Healthy);
                monitor.stop_tracking(component_id).await.unwrap();
            });
            
            handles.push(handle);
        }
        
        // Wait for all concurrent operations to complete
        for handle in handles {
            handle.await.unwrap();
        }
    }

    #[tokio::test]
    async fn test_performance_stress_testing() {
        let mut mock_collector = MockMetricsCollectorExt::new();
        let component_id = create_test_component_id();
        
        // Setup expectations for rapid metric recording
        mock_collector
            .expect_record_custom_metric()
            .times(1000)
            .returning(|_, _, _| Ok(()));
        
        // Simulate high-frequency metric recording
        let start_time = Instant::now();
        
        for i in 0..1000 {
            let metric_name = format!("metric_{}", i % 10);
            let metric_value = (i as f64) * 1.5;
            
            mock_collector.record_custom_metric(component_id, &metric_name, metric_value).await.unwrap();
            
            // Small delay to simulate realistic high-frequency recording
            if i % 100 == 0 {
                sleep(Duration::from_micros(1)).await;
            }
        }
        
        let elapsed = start_time.elapsed();
        
        // Verify that 1000 metrics were recorded in reasonable time (less than 1 second)
        assert!(elapsed < Duration::from_secs(1), 
               "High-frequency metric recording took too long: {:?}", elapsed);
        
        // Test metrics aggregation
        mock_collector
            .expect_aggregate_metrics()
            .withf(|window| *window == Duration::from_secs(60))
            .times(1)
            .returning(|_| {
                Ok(HashMap::from([
                    ("total_metrics".to_string(), 1000.0),
                    ("avg_metric_value".to_string(), 749.5),
                    ("peak_throughput".to_string(), 50000.0),
                ]))
            });
        
        let aggregated = mock_collector.aggregate_metrics(Duration::from_secs(60)).await.unwrap();
        assert_eq!(aggregated["total_metrics"], 1000.0);
    }

    #[test]
    fn test_health_status_determination() {
        // Test healthy status determination
        let healthy_metrics = HashMap::from([
            ("cpu_usage".to_string(), 30.0),
            ("memory_usage_mb".to_string(), 256.0),
            ("response_time_ms".to_string(), 80.0),
        ]);
        
        // Simulate health status calculation
        let is_healthy = healthy_metrics["cpu_usage"] < 80.0 
            && healthy_metrics["memory_usage_mb"] < 1024.0 
            && healthy_metrics["response_time_ms"] < 200.0;
        
        assert!(is_healthy, "Component with good metrics should be healthy");
        
        // Test degraded status determination
        let degraded_metrics = HashMap::from([
            ("cpu_usage".to_string(), 85.0),
            ("memory_usage_mb".to_string(), 512.0),
            ("response_time_ms".to_string(), 150.0),
        ]);
        
        let is_degraded = degraded_metrics["cpu_usage"] >= 80.0 
            && degraded_metrics["cpu_usage"] < 95.0
            && degraded_metrics["response_time_ms"] < 300.0;
        
        assert!(is_degraded, "Component with high CPU usage should be degraded");
        
        // Test unhealthy status determination
        let unhealthy_metrics = HashMap::from([
            ("cpu_usage".to_string(), 98.0),
            ("memory_usage_mb".to_string(), 2048.0),
            ("response_time_ms".to_string(), 500.0),
        ]);
        
        let is_unhealthy = unhealthy_metrics["cpu_usage"] >= 95.0
            || unhealthy_metrics["memory_usage_mb"] >= 2048.0
            || unhealthy_metrics["response_time_ms"] >= 500.0;
        
        assert!(is_unhealthy, "Component with critical metrics should be unhealthy");
    }

    #[tokio::test]
    async fn test_performance_monitoring_error_handling() {
        let mut mock_monitor = MockPerformanceMonitorExt::new();
        let component_id = create_test_component_id();
        
        // Test error handling for invalid component ID
        mock_monitor
            .expect_get_health_status()
            .times(1)
            .returning(|_| Err(OxideError::ComponentNotFound(component_id.clone())));
        
        let result = mock_monitor.get_health_status(component_id).await;
        assert!(result.is_err());
        
        // Test error handling for metric recording failure
        mock_monitor
            .expect_record_metric()
            .times(1)
            .returning(|_, _, _| Err(OxideError::ResourceLimitExceeded("memory".to_string())));
        
        let result = mock_monitor.record_metric(component_id, "test_metric", 42.0).await;
        assert!(result.is_err());
        
        // Test error handling for tracking start failure
        mock_monitor
            .expect_start_tracking()
            .times(1)
            .returning(|_| Err(OxideError::InvalidConfiguration("Invalid tracking configuration".to_string())));
        
        let result = mock_monitor.start_tracking(component_id).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_performance_recovery_scenarios() {
        let mut mock_monitor = MockPerformanceMonitorExt::new();
        let component_id = create_test_component_id();
        
        // Simulate recovery from degraded to healthy state
        mock_monitor
            .expect_get_health_status()
            .times(3)
            .returning(move |_| {
                // Simulate recovery sequence: Degraded -> Recovering -> Healthy
                static mut CALL_COUNT: u32 = 0;
                unsafe {
                    CALL_COUNT += 1;
                    match CALL_COUNT {
                        1 => Ok(HealthStatus::Degraded),
                        2 => Ok(HealthStatus::Recovering),
                        3 => Ok(HealthStatus::Healthy),
                        _ => Ok(HealthStatus::Healthy),
                    }
                }
            });
        
        // Check initial degraded state
        let status1 = mock_monitor.get_health_status(component_id).await.unwrap();
        assert_eq!(status1, HealthStatus::Degraded);
        
        // Check recovering state
        let status2 = mock_monitor.get_health_status(component_id).await.unwrap();
        assert_eq!(status2, HealthStatus::Recovering);
        
        // Check recovered healthy state
        let status3 = mock_monitor.get_health_status(component_id).await.unwrap();
        assert_eq!(status3, HealthStatus::Healthy);
        
        // Test threshold adjustment during recovery
        mock_monitor
            .expect_set_threshold()
            .withf(|_, metric, threshold| 
                *metric == "response_time" && *threshold == 300.0)
            .times(1)
            .returning(|_, _, _| Ok(()));
        
        mock_monitor.set_threshold(component_id, "response_time", 300.0).await.unwrap();
    }

    #[test]
    fn test_performance_data_validation() {
        // Test metric value validation
        assert!(is_valid_metric_value(0.0), "Zero should be valid");
        assert!(is_valid_metric_value(100.5), "Positive value should be valid");
        assert!(!is_valid_metric_value(f64::NAN), "NaN should be invalid");
        assert!(!is_valid_metric_value(f64::INFINITY), "Infinity should be invalid");
        assert!(!is_valid_metric_value(f64::NEG_INFINITY), "Negative infinity should be invalid");
        
        // Test component ID validation
        assert!(is_valid_component_id("test-component"), "Valid component ID should pass");
        assert!(is_valid_component_id("comp-123"), "Component ID with numbers should pass");
        assert!(!is_valid_component_id(""), "Empty component ID should fail");
        assert!(!is_valid_component_id("invalid@component#name"), "Component ID with special chars should fail");
        
        // Test threshold validation
        assert!(is_valid_threshold(0.0), "Zero threshold should be valid");
        assert!(is_valid_threshold(100.0), "Positive threshold should be valid");
        assert!(!is_valid_threshold(-10.0), "Negative threshold should be invalid");
    }
    
    fn is_valid_metric_value(value: f64) -> bool {
        !value.is_nan() && !value.is_infinite() && value >= 0.0
    }
    
    fn is_valid_component_id(id: &str) -> bool {
        !id.is_empty() && id.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    }
    
    fn is_valid_threshold(threshold: f64) -> bool {
        threshold >= 0.0 && !threshold.is_nan() && !threshold.is_infinite()
    }
}