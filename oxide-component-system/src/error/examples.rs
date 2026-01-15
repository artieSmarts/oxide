//! Oxide Component System - Error Handling Examples
//! 
//! This module provides comprehensive examples and tests demonstrating the
//! error handling and logging integration system.

use std::time::Duration;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use super::{OxideError, ErrorContext, ErrorCorrelationId, SecuritySeverity};
use super::integration::{UnifiedMonitoringSystem, UnifiedMonitoringConfig};
use super::monitoring::{ErrorMonitoringSystem, ErrorMonitoringConfig, AlertConfig};
use super::recovery::{ErrorRecoveryManager, RecoveryConfig, RecoveryStrategy};
use super::diagnostics::{DiagnosticSystem, DebugConfig, SystemStateSnapshot, RegistryState, SearchCriteria, ReportType};
use super::context::helpers;

use crate::core::types::{ComponentId, LifecycleState};
use crate::performance::monitor::PerformanceMonitorConfig;

/// Example demonstrating basic error handling with tracing integration
pub async fn basic_error_handling_example() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing subscriber for demonstration
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::filter::LevelFilter::INFO)
        .init();
    
    println!("=== Basic Error Handling Example ===");
    
    // Create error with context
    let context = ErrorContext::new(
        "example-component".to_string(),
        "example-operation".to_string(),
    )
    .with_field("operation_type", "demo")
    .with_field("user_id", "user123");
    
    // Create and log an error
    let error = OxideError::validation("Invalid input parameters");
    error.log();
    
    println!("✓ Basic error handling completed");
    Ok(())
}

/// Example demonstrating error recovery patterns
pub async fn error_recovery_example() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Error Recovery Example ===");
    
    // Create recovery manager with configuration
    let mut recovery_config = RecoveryConfig::default();
    recovery_config.max_retry_attempts = 3;
    recovery_config.preferred_strategy = RecoveryStrategy::ExponentialBackoff;
    
    let mut recovery_manager = ErrorRecoveryManager::new(recovery_config);
    
    // Add circuit breaker for a component
    recovery_manager.add_circuit_breaker(
        "database-component".to_string(),
        RecoveryStrategy::CircuitBreaker,
    );
    
    // Simulate a failing operation with recovery
    let component_id = "database-component";
    let initial_error = OxideError::io("Database connection failed");
    
    let recovery_result = recovery_manager.recover_from_error(
        component_id,
        initial_error.clone(),
        async {
            // Simulate operation retry
            println!("Attempting database connection retry...");
            tokio::time::sleep(Duration::from_millis(100)).await;
            
            // Simulate eventual success
            Ok("Database connection restored")
        }
    ).await;
    
    match recovery_result {
        Ok(result) => println!("✓ Recovery successful: {}", result),
        Err(e) => println!("✗ Recovery failed: {}", e),
    }
    
    println!("✓ Error recovery example completed");
    Ok(())
}

/// Example demonstrating comprehensive monitoring and alerting
pub async fn monitoring_alerting_example() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Monitoring and Alerting Example ===");
    
    // Create error monitoring configuration
    let mut monitoring_config = ErrorMonitoringConfig::default();
    monitoring_config.error_rate_threshold = 2.0; // Low threshold for demo
    monitoring_config.security_alert_threshold = 1;
    
    let alert_config = AlertConfig {
        enabled: true,
        email_recipients: vec!["admin@example.com".to_string()],
        webhook_urls: vec![],
        slack_webhook: None,
        pagerduty_integration: None,
    };
    
    let monitoring_system = ErrorMonitoringSystem::new(monitoring_config, alert_config);
    
    // Start monitoring
    monitoring_system.start().await?;
    
    // Simulate multiple errors to trigger alerts
    for i in 0..5 {
        let error = OxideError::execution(format!("Execution failed attempt {}", i + 1));
        let context = helpers::create_component_error_context(
            "api-component".to_string(),
            format!("api_call_{}", i),
            std::time::Instant::now(),
        );
        
        monitoring_system.record_error(error, Some(context), Duration::from_millis(50)).await;
        
        // Small delay between errors
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    
    // Check active alerts
    let alerts = monitoring_system.get_active_alerts();
    println!("Generated {} alerts", alerts.len());
    
    for alert in alerts {
        println!("Alert: {} - {}", alert.title, alert.message);
    }
    
    // Get error statistics
    let stats = monitoring_system.get_error_stats();
    println!("Total errors: {}", stats.total_errors);
    println!("Recent error rate: {:.2} errors/minute", stats.recent_error_rate);
    
    println!("✓ Monitoring and alerting example completed");
    Ok(())
}

/// Example demonstrating diagnostic and debugging capabilities
pub async fn diagnostics_example() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Diagnostics and Debugging Example ===");
    
    // Create diagnostic system
    let mut debug_config = DebugConfig::default();
    debug_config.debug_output_dir = "./oxide-debug-example".to_string();
    debug_config.enable_error_replay = true;
    debug_config.enable_error_export = true;
    
    let diagnostic_system = DiagnosticSystem::new(debug_config);
    
    // Capture error snapshots
    for i in 0..3 {
        let error = OxideError::performance(format!("Performance threshold exceeded #{}", i + 1));
        let context = ErrorContext::new(
            "performance-component".to_string(),
            format!("performance_check_{}", i),
        )
        .with_field("threshold", "100ms")
        .with_field("actual_value", format!("{}ms", 150 + i * 10));
        
        let system_state = super::diagnostics::SystemStateSnapshot {
            active_components: vec!["performance-component".to_string()],
            memory_usage_mb: Some(100.0 + i as f64 * 10.0),
            cpu_usage_percent: Some(50.0 + i as f64 * 5.0),
            system_load: Some(0.5 + i as f64 * 0.1),
            uptime: Duration::from_secs(3600 + i as u64 * 60),
            registry_state: super::diagnostics::RegistryState {
                total_components: 1,
                active_components: 1,
                registered_types: vec!["performance-component".to_string()],
                dependency_graph: std::collections::HashMap::new(),
            },
        };
        
        let snapshot_id = diagnostic_system.capture_error_snapshot(
            &error,
            &context,
            system_state,
            None,
        ).await?;
        
        println!("Captured error snapshot: {}", snapshot_id);
    }
    
    // Generate debug reports
    let summary_report = diagnostic_system.generate_debug_report(
        super::diagnostics::ReportType::Summary
    ).await?;
    println!("Generated summary report: {}", summary_report);
    
    // Search errors
    let search_criteria = super::diagnostics::SearchCriteria {
        component_id: Some("performance-component".to_string()),
        error_type: None,
        error_category: None,
        time_range: None,
    };
    
    let matching_errors = diagnostic_system.search_errors(search_criteria).await;
    println!("Found {} matching errors", matching_errors.len());
    
    println!("✓ Diagnostics example completed");
    Ok(())
}

/// Example demonstrating unified monitoring system
pub async fn unified_monitoring_example() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Unified Monitoring System Example ===");
    
    // Create unified monitoring configuration
    let mut unified_config = UnifiedMonitoringConfig::default();
    unified_config.enable_cross_correlation = true;
    unified_config.enable_performance_error_correlation = true;
    unified_config.enable_predictive_alerting = true;
    
    let unified_system = UnifiedMonitoringSystem::new(unified_config);
    
    // Start the unified system
    unified_system.start().await?;
    
    // Simulate component operations with error tracking
    let component_id = ComponentId::new("example-service")?;
    
    // Successful operation
    let success_operation = unified_system.record_execution_with_error_tracking(
        &component_id,
        "process_request",
        async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            Ok(())
        }
    ).await;
    
    match success_operation {
        Ok(()) => println!("✓ Successful operation completed"),
        Err(e) => println!("✗ Successful operation failed: {}", e),
    }
    
    // Failing operation with recovery
    let failure_operation = unified_system.record_execution_with_error_tracking(
        &component_id,
        "risky_operation",
        async {
            tokio::time::sleep(Duration::from_millis(100)).await;
            Err(OxideError::execution("Simulated operation failure"))
        }
    ).await;
    
    match failure_operation {
        Ok(()) => println!("✓ Failed operation recovered"),
        Err(e) => println!("✗ Failed operation: {}", e),
    }
    
    // Get unified statistics
    let unified_stats = unified_system.get_unified_stats().await;
    println!("Performance score: {:.1}", unified_stats.performance_summary.performance_score);
    println!("Total errors: {}", unified_stats.error_stats.total_errors);
    println!("Recent error rate: {:.2} errors/minute", unified_stats.error_stats.recent_error_rate);
    
    // Generate health report
    let health_report = unified_system.generate_health_report().await;
    println!("System health score: {:.1}", health_report.health_score);
    println!("Critical issues: {}", health_report.critical_issues.len());
    
    for issue in &health_report.critical_issues {
        println!("- {}: {}", issue.issue_type, issue.description);
    }
    
    println!("✓ Unified monitoring example completed");
    Ok(())
}

/// Example demonstrating error correlation patterns
pub async fn error_correlation_example() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Error Correlation Example ===");
    
    // Create error monitoring system
    let monitoring_system = Arc::new(ErrorMonitoringSystem::new(
        ErrorMonitoringConfig::default(),
        AlertConfig::default()
    ));
    
    monitoring_system.start().await?;
    
    // Simulate cascading errors
    let components = vec!["load-balancer", "api-server", "database"];
    
    for (i, component) in components.iter().enumerate() {
        let error = OxideError::execution(format!("Component {} experiencing issues", component));
        let context = ErrorContext::new(
            component.to_string(),
            "process_request".to_string(),
        )
        .with_field("request_id", format!("req_{}", i))
        .with_field("upstream_component", if i > 0 { components[i-1] } else { "none" });
        
        monitoring_system.record_error(error, Some(context), Duration::from_millis(10 + i * 5)).await;
        
        // Simulate propagation delay
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    
    // Analyze error correlations
    let error_trends = monitoring_system.get_error_trends(Duration::from_secs(300)).await;
    println!("Error trend direction: {:?}", error_trends.trend_direction);
    println!("Average error rate: {:.2} errors/minute", error_trends.error_rate);
    
    // Get component-specific error history
    for component in &components {
        let component_errors = monitoring_system.get_component_error_history(component, 10).await;
        println!("Component {}: {} recent errors", component, component_errors.len());
    }
    
    println!("✓ Error correlation example completed");
    Ok(())
}

/// Performance benchmark example
pub async fn performance_benchmark_example() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Performance Benchmark Example ===");
    
    let unified_config = UnifiedMonitoringConfig::default();
    let unified_system = Arc::new(UnifiedMonitoringSystem::new(unified_config));
    unified_system.start().await?;
    
    let component_id = ComponentId::new("benchmark-component")?;
    
    // Benchmark error handling performance
    let iterations = 1000;
    let start_time = std::time::Instant::now();
    
    for i in 0..iterations {
        let error = OxideError::validation(format!("Validation error {}", i));
        let context = ErrorContext::new(
            "benchmark-component".to_string(),
            format!("benchmark_operation_{}", i % 10),
        )
        .with_field("iteration", i.to_string());
        
        unified_system.record_error_with_correlation(
            error,
            Some(context),
            Duration::from_micros(10),
        ).await;
        
        // Simulate some successful operations
        if i % 10 == 0 {
            let _ = unified_system.record_execution_with_error_tracking(
                &component_id,
                "benchmark_operation",
                async { Ok(()) }
            ).await;
        }
    }
    
    let elapsed = start_time.elapsed();
    let throughput = iterations as f64 / elapsed.as_secs_f64();
    
    println!("Processed {} errors in {:.2} seconds", iterations, elapsed.as_secs_f64());
    println!("Throughput: {:.0} errors/second", throughput);
    
    // Get final statistics
    let stats = unified_system.get_unified_stats().await;
    println!("Final error count: {}", stats.error_stats.total_errors);
    println!("Performance score: {:.1}", stats.performance_summary.performance_score);
    
    println!("✓ Performance benchmark example completed");
    Ok(())
}

/// Example showing integration with existing component lifecycle
pub async fn component_lifecycle_integration_example() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Component Lifecycle Integration Example ===");
    
    let unified_config = UnifiedMonitoringConfig::default();
    let unified_system = Arc::new(UnifiedMonitoringSystem::new(unified_config));
    unified_system.start().await?;
    
    let component_id = ComponentId::new("lifecycle-component")?;
    
    // Simulate component lifecycle with error handling
    
    // Initialization phase
    println!("Component initializing...");
    let init_result = unified_system.record_execution_with_error_tracking(
        &component_id,
        "initialize",
        async {
            tokio::time::sleep(Duration::from_millis(100)).await;
            // Simulate potential initialization error
            if std::env::var("SIMULATE_INIT_ERROR").is_ok() {
                Err(OxideError::configuration("Configuration loading failed"))
            } else {
                Ok(())
            }
        }
    ).await;
    
    match init_result {
        Ok(()) => println!("✓ Component initialized successfully"),
        Err(e) => println!("✗ Component initialization failed: {}", e),
    }
    
    // Operational phase
    println!("Component operational...");
    for i in 0..5 {
        let operation_result = unified_system.record_execution_with_error_tracking(
            &component_id,
            &format!("process_batch_{}", i),
            async {
                tokio::time::sleep(Duration::from_millis(50)).await;
                
                // Simulate occasional errors
                if i == 2 {
                    Err(OxideError::execution("Batch processing failed"))
                } else {
                    Ok(())
                }
            }
        ).await;
        
        match operation_result {
            Ok(()) => println!("✓ Batch {} processed", i),
            Err(e) => println!("✗ Batch {} failed: {}", i, e),
        }
    }
    
    // Cleanup phase
    println!("Component shutting down...");
    let shutdown_result = unified_system.record_execution_with_error_tracking(
        &component_id,
        "shutdown",
        async {
            tokio::time::sleep(Duration::from_millis(200)).await;
            Ok(())
        }
    ).await;
    
    match shutdown_result {
        Ok(()) => println!("✓ Component shutdown successfully"),
        Err(e) => println!("✗ Component shutdown failed: {}", e),
    }
    
    // Generate final health report
    let health_report = unified_system.generate_health_report().await;
    println!("Final system health: {:.1}/100", health_report.health_score);
    
    println!("✓ Component lifecycle integration example completed");
    Ok(())
}

/// Main function to run all examples
pub async fn run_all_examples() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Running Oxide Component System Error Handling Examples\n");
    
    // Run examples sequentially
    basic_error_handling_example().await?;
    println!();
    
    error_recovery_example().await?;
    println!();
    
    monitoring_alerting_example().await?;
    println!();
    
    diagnostics_example().await?;
    println!();
    
    unified_monitoring_example().await?;
    println!();
    
    error_correlation_example().await?;
    println!();
    
    performance_benchmark_example().await?;
    println!();
    
    component_lifecycle_integration_example().await?;
    println!();
    
    println!("🎉 All examples completed successfully!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    
    #[tokio::test]
    async fn test_basic_error_handling() {
        let result = basic_error_handling_example().await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_error_recovery() {
        let result = error_recovery_example().await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_monitoring_system() {
        let result = monitoring_alerting_example().await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_diagnostic_system() {
        let result = diagnostics_example().await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_unified_monitoring() {
        let result = unified_monitoring_example().await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_error_correlation() {
        let result = error_correlation_example().await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_performance_benchmark() {
        let result = performance_benchmark_example().await;
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_component_lifecycle() {
        let result = component_lifecycle_integration_example().await;
        assert!(result.is_ok());
    }
}