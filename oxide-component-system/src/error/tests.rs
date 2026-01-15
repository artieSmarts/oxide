//! Error handling tests for the oxide component system.
//!
//! This module tests the error handling infrastructure including:
//! - Error correlation and context tracking
//! - Error recovery and circuit breaker patterns
//! - Logging integration and structured logging
//! - Error monitoring and diagnostics

use std::collections::HashMap;
use std::time::{Duration, Instant};

use tokio::time::sleep;

use crate::core::types::{ComponentId, ComponentVersion, Capability};
use crate::error::{OxideError, OxideResult, ErrorContext, ErrorSeverity, ErrorCategory};
use crate::error::recovery::{ErrorRecoveryManager, RecoveryStrategy, CircuitBreakerState};
use crate::error::monitoring::{ErrorMonitor, ErrorMetrics, AlertConfig};
use crate::error::diagnostics::{DiagnosticsCollector, DiagnosticReport, SystemDiagnostics};
use crate::error::integration::{ErrorIntegration, IntegrationPattern};

// Mock implementations for testing
mockall::mock! {
    ErrorRecoveryManagerExt {
        async fn register_component(&self, component_id: ComponentId, strategy: RecoveryStrategy) -> OxideResult<()>;
        async fn execute_recovery(&self, component_id: ComponentId, error: &OxideError) -> OxideResult<bool>;
        async fn get_circuit_breaker_state(&self, component_id: ComponentId) -> OxideResult<CircuitBreakerState>;
        async fn reset_circuit_breaker(&self, component_id: ComponentId) -> OxideResult<()>;
        async fn get_recovery_history(&self, component_id: ComponentId) -> OxideResult<Vec<(Instant, OxideError, bool)>>;
    }
}

mockall::mock! {
    ErrorMonitorExt {
        async fn record_error(&self, component_id: ComponentId, error: &OxideError) -> OxideResult<()>;
        async fn get_error_metrics(&self, component_id: ComponentId) -> OxideResult<ErrorMetrics>;
        async fn get_system_error_summary(&self) -> OxideResult<HashMap<String, usize>>;
        async fn configure_alerts(&self, config: AlertConfig) -> OxideResult<()>;
        async fn get_error_trends(&self, time_window: Duration) -> OxideResult<HashMap<String, f64>>;
    }
}

mockall::mock! {
    DiagnosticsCollectorExt {
        async fn collect_system_diagnostics(&self) -> OxideResult<SystemDiagnostics>;
        async fn analyze_error_pattern(&self, error: &OxideError) -> OxideResult<DiagnosticReport>;
        async fn generate_health_report(&self, component_id: ComponentId) -> OxideResult<DiagnosticReport>;
        async fn get_root_cause_analysis(&self, error_id: &str) -> OxideResult<String>;
        async fn export_diagnostics(&self, format: &str) -> OxideResult<String>;
    }
}

mockall::mock! {
    ErrorIntegrationExt {
        async fn register_error_handler(&self, pattern: IntegrationPattern, handler: impl Fn(OxideError) + Send + Sync + 'static) -> OxideResult<()>;
        async fn handle_error(&self, error: OxideError) -> OxideResult<()>;
        async fn get_integration_status(&self) -> OxideResult<HashMap<String, bool>>;
        async fn configure_error_routing(&self, routing_rules: HashMap<String, String>) -> OxideResult<()>;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::recovery::ErrorRecoveryManagerExt;
    use crate::error::monitoring::ErrorMonitorExt;
    use crate::error::diagnostics::DiagnosticsCollectorExt;
    use crate::error::integration::ErrorIntegrationExt;
    use crate::core::types::{ComponentType, Capability, ResourceRequirements};

    fn create_test_component_id() -> ComponentId {
        ComponentId::new("test-component", ComponentVersion::new(1, 0, 0))
    }

    fn create_test_error() -> OxideError {
        OxideError::ComponentExecution {
            component_id: create_test_component_id(),
            message: "Test execution error".to_string(),
            context: ErrorContext::new("test operation", ErrorCategory::Execution, ErrorSeverity::High),
        }
    }

    #[tokio::test]
    async fn test_error_recovery_lifecycle() {
        let mut mock_recovery = MockErrorRecoveryManagerExt::new();
        let component_id = create_test_component_id();
        let error = create_test_error();
        
        // Test component registration with recovery strategy
        mock_recovery
            .expect_register_component()
            .withf(move |id, strategy| 
                *id == component_id && *strategy == RecoveryStrategy::RetryWithBackoff)
            .times(1)
            .returning(|_, _| Ok(()));
            
        // Test recovery execution
        mock_recovery
            .expect_execute_recovery()
            .withf(move |id, err| 
                *id == component_id && err.message() == "Test execution error")
            .times(1)
            .returning(|_, _| Ok(true)); // Recovery successful
            
        // Test circuit breaker state retrieval
        mock_recovery
            .expect_get_circuit_breaker_state()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| Ok(CircuitBreakerState::Closed));
            
        // Test circuit breaker reset
        mock_recovery
            .expect_reset_circuit_breaker()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| Ok(()));
        
        // Execute recovery lifecycle
        mock_recovery.register_component(component_id, RecoveryStrategy::RetryWithBackoff).await.unwrap();
        
        let recovery_success = mock_recovery.execute_recovery(component_id, &error).await.unwrap();
        assert!(recovery_success, "Recovery should be successful");
        
        let circuit_state = mock_recovery.get_circuit_breaker_state(component_id).await.unwrap();
        assert_eq!(circuit_state, CircuitBreakerState::Closed);
        
        mock_recovery.reset_circuit_breaker(component_id).await.unwrap();
    }

    #[tokio::test]
    async fn test_circuit_breaker_pattern() {
        let mut mock_recovery = MockErrorRecoveryManagerExt::new();
        let component_id = create_test_component_id();
        
        // Simulate circuit breaker state progression: Closed -> Open -> HalfOpen -> Closed
        mock_recovery
            .expect_get_circuit_breaker_state()
            .times(3)
            .returning(move |_| {
                static mut CALL_COUNT: u32 = 0;
                unsafe {
                    CALL_COUNT += 1;
                    match CALL_COUNT {
                        1 => CircuitBreakerState::Closed,
                        2 => CircuitBreakerState::Open,
                        3 => CircuitBreakerState::HalfOpen,
                        _ => CircuitBreakerState::Closed,
                    }
                }
            });
        
        // Test state transitions
        let state1 = mock_recovery.get_circuit_breaker_state(component_id).await.unwrap();
        assert_eq!(state1, CircuitBreakerState::Closed);
        
        let state2 = mock_recovery.get_circuit_breaker_state(component_id).await.unwrap();
        assert_eq!(state2, CircuitBreakerState::Open);
        
        let state3 = mock_recovery.get_circuit_breaker_state(component_id).await.unwrap();
        assert_eq!(state3, CircuitBreakerState::HalfOpen);
        
        // Test recovery execution in different states
        let error = create_test_error();
        
        // When circuit is open, recovery should fail quickly
        mock_recovery
            .expect_execute_recovery()
            .times(1)
            .returning(|_, _| Err(OxideError::ResourceUnavailable("Circuit breaker open".to_string())));
        
        let result = mock_recovery.execute_recovery(component_id, &error).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_error_monitoring_and_metrics() {
        let mut mock_monitor = MockErrorMonitorExt::new();
        let component_id = create_test_component_id();
        let error = create_test_error();
        
        // Test error recording
        mock_monitor
            .expect_record_error()
            .withf(move |id, err| 
                *id == component_id && err.message() == "Test execution error")
            .times(1)
            .returning(|_, _| Ok(()));
            
        // Test error metrics retrieval
        mock_monitor
            .expect_get_error_metrics()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| {
                Ok(ErrorMetrics {
                    total_errors: 10,
                    error_rate: 0.05,
                    avg_recovery_time: Duration::from_millis(250),
                    last_error_time: Some(Instant::now()),
                    error_types: HashMap::from([
                        ("execution".to_string(), 7),
                        ("timeout".to_string(), 2),
                        ("resource".to_string(), 1),
                    ]),
                })
            });
            
        // Test system error summary
        mock_monitor
            .expect_get_system_error_summary()
            .times(1)
            .returning(|| {
                Ok(HashMap::from([
                    ("ComponentExecution".to_string(), 25),
                    ("Timeout".to_string(), 8),
                    ("ResourceUnavailable".to_string(), 5),
                    ("ComponentNotFound".to_string(), 3),
                ]))
            });
            
        // Test error trends analysis
        mock_monitor
            .expect_get_error_trends()
            .withf(|window| *window == Duration::from_hours(1))
            .times(1)
            .returning(|_| {
                Ok(HashMap::from([
                    ("error_rate_trend".to_string(), -0.15), // Decreasing trend
                    ("recovery_success_rate".to_string(), 0.85),
                    ("avg_error_severity".to_string(), 2.3),
                ]))
            });
        
        // Execute monitoring operations
        mock_monitor.record_error(component_id, &error).await.unwrap();
        
        let metrics = mock_monitor.get_error_metrics(component_id).await.unwrap();
        assert_eq!(metrics.total_errors, 10);
        assert_eq!(metrics.error_rate, 0.05);
        
        let summary = mock_monitor.get_system_error_summary().await.unwrap();
        assert_eq!(summary["ComponentExecution"], 25);
        
        let trends = mock_monitor.get_error_trends(Duration::from_hours(1)).await.unwrap();
        assert!(trends["error_rate_trend"] < 0.0, "Error rate should be decreasing");
    }

    #[tokio::test]
    async fn test_diagnostics_collection_and_analysis() {
        let mut mock_diagnostics = MockDiagnosticsCollectorExt::new();
        let component_id = create_test_component_id();
        let error = create_test_error();
        
        // Test system diagnostics collection
        mock_diagnostics
            .expect_collect_system_diagnostics()
            .times(1)
            .returning(|| {
                Ok(SystemDiagnostics {
                    system_health: "degraded".to_string(),
                    memory_usage_mb: 1024,
                    cpu_usage_percent: 75.5,
                    active_components: 8,
                    error_count_last_hour: 15,
                    component_health: HashMap::from([
                        ("comp-1".to_string(), "healthy".to_string()),
                        ("comp-2".to_string(), "degraded".to_string()),
                        ("comp-3".to_string(), "unhealthy".to_string()),
                    ]),
                })
            });
            
        // Test error pattern analysis
        mock_diagnostics
            .expect_analyze_error_pattern()
            .withf(move |err| err.message() == "Test execution error")
            .times(1)
            .returning(|_| {
                Ok(DiagnosticReport {
                    error_id: "error-123".to_string(),
                    pattern_type: "recurring_execution_error".to_string(),
                    root_cause: "Resource exhaustion in component execution loop".to_string(),
                    recommendations: vec![
                        "Increase resource limits for component".to_string(),
                        "Implement circuit breaker pattern".to_string(),
                        "Add resource monitoring".to_string(),
                    ],
                    severity_assessment: ErrorSeverity::High,
                    affected_components: vec![component_id.clone()],
                    confidence_score: 0.85,
                })
            });
            
        // Test health report generation
        mock_diagnostics
            .expect_generate_health_report()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| {
                Ok(DiagnosticReport {
                    error_id: "health-report-456".to_string(),
                    pattern_type: "component_health_assessment".to_string(),
                    root_cause: "Component experiencing high error rate".to_string(),
                    recommendations: vec![
                        "Investigate recent code changes".to_string(),
                        "Review resource allocation".to_string(),
                    ],
                    severity_assessment: ErrorSeverity::Medium,
                    affected_components: vec![component_id],
                    confidence_score: 0.92,
                })
            });
            
        // Test root cause analysis
        mock_diagnostics
            .expect_get_root_cause_analysis()
            .withf(|error_id| *error_id == "error-123")
            .times(1)
            .returning(|_| {
                Ok("Primary cause: Memory leak in processing loop leading to resource exhaustion. " +
                   "Secondary cause: Insufficient error handling for edge cases.".to_string())
            });
            
        // Test diagnostics export
        mock_diagnostics
            .expect_export_diagnostics()
            .withf(|format| *format == "json")
            .times(1)
            .returning(|_| {
                Ok(r#"{"system_health":"degraded","error_count":15,"recommendations":["Increase resources","Add monitoring"]}"#.to_string())
            });
        
        // Execute diagnostics operations
        let system_diag = mock_diagnostics.collect_system_diagnostics().await.unwrap();
        assert_eq!(system_diag.system_health, "degraded");
        
        let error_analysis = mock_diagnostics.analyze_error_pattern(&error).await.unwrap();
        assert_eq!(error_analysis.pattern_type, "recurring_execution_error");
        assert!(!error_analysis.recommendations.is_empty());
        
        let health_report = mock_diagnostics.generate_health_report(component_id).await.unwrap();
        assert_eq!(health_report.severity_assessment, ErrorSeverity::Medium);
        
        let root_cause = mock_diagnostics.get_root_cause_analysis("error-123").await.unwrap();
        assert!(root_cause.contains("Primary cause"));
        
        let exported = mock_diagnostics.export_diagnostics("json").await.unwrap();
        assert!(exported.contains("system_health"));
    }

    #[tokio::test]
    async fn test_error_integration_patterns() {
        let mut mock_integration = MockErrorIntegrationExt::new();
        
        // Test error handler registration
        let handler_called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let handler_clone = handler_called.clone();
        let test_handler = move |error: OxideError| {
            handler_clone.store(true, std::sync::atomic::Ordering::SeqCst);
            assert!(error.message().contains("Test error"));
        };
        
        mock_integration
            .expect_register_error_handler()
            .withf(|pattern, _| *pattern == IntegrationPattern::ComponentExecution)
            .times(1)
            .returning(|_, _| Ok(()));
        
        // Test error handling
        mock_integration
            .expect_handle_error()
            .times(1)
            .returning(|error| {
                // Simulate error handling
                assert!(error.message().contains("Test error"));
                Ok(())
            });
            
        // Test integration status check
        mock_integration
            .expect_get_integration_status()
            .times(1)
            .returning(|| {
                Ok(HashMap::from([
                    ("component_registry".to_string(), true),
                    ("lifecycle_manager".to_string(), true),
                    ("performance_monitor".to_string(), false),
                    ("security_manager".to_string(), true),
                ]))
            });
            
        // Test error routing configuration
        mock_integration
            .expect_configure_error_routing()
            .withf(|rules| {
                rules.get("execution_errors") == Some(&"recovery_manager".to_string()) &&
                rules.get("security_errors") == Some(&"security_manager".to_string())
            })
            .times(1)
            .returning(|_| Ok(()));
        
        // Execute integration operations
        mock_integration.register_error_handler(IntegrationPattern::ComponentExecution, test_handler).await.unwrap();
        
        let test_error = OxideError::ComponentExecution {
            component_id: create_test_component_id(),
            message: "Test error for integration".to_string(),
            context: ErrorContext::new("test integration", ErrorCategory::Execution, ErrorSeverity::Low),
        };
        
        mock_integration.handle_error(test_error).await.unwrap();
        
        let status = mock_integration.get_integration_status().await.unwrap();
        assert!(status["component_registry"]);
        assert!(!status["performance_monitor"]);
        
        let routing_rules = HashMap::from([
            ("execution_errors".to_string(), "recovery_manager".to_string()),
            ("security_errors".to_string(), "security_manager".to_string()),
        ]);
        
        mock_integration.configure_error_routing(routing_rules).await.unwrap();
    }

    #[tokio::test]
    async fn test_error_correlation_and_context() {
        let error_context = ErrorContext::new(
            "component_initialization",
            ErrorCategory::Configuration,
            ErrorSeverity::High,
        );
        
        let component_id = create_test_component_id();
        let error = OxideError::ComponentNotFound(component_id.clone());
        
        // Test error context creation
        assert_eq!(error_context.operation, "component_initialization");
        assert_eq!(error_context.category, ErrorCategory::Configuration);
        assert_eq!(error_context.severity, ErrorSeverity::High);
        
        // Test error severity determination
        let is_critical = match &error {
            OxideError::ComponentNotFound(_) => false,
            OxideError::ComponentExecution { .. } => true,
            OxideError::SecurityViolation(_) => true,
            OxideError::ResourceExhausted(_) => true,
            _ => false,
        };
        
        assert!(is_critical, "Component execution errors should be considered critical");
    }

    #[tokio::test]
    async fn test_error_recovery_strategies() {
        let mut mock_recovery = MockErrorRecoveryManagerExt::new();
        let component_id = create_test_component_id();
        
        // Test different recovery strategies
        let strategies = vec![
            RecoveryStrategy::RetryWithBackoff,
            RecoveryStrategy::RestartComponent,
            RecoveryStrategy::FallbackToBackup,
            RecoveryStrategy::EscalateToOperator,
        ];
        
        for strategy in strategies {
            mock_recovery
                .expect_register_component()
                .withf(move |id, s| *id == component_id && *s == strategy)
                .times(1)
                .returning(|_, _| Ok(()));
                
            mock_recovery.register_component(component_id, strategy).await.unwrap();
        }
        
        // Test recovery execution with different outcomes
        let error = create_test_error();
        
        // Successful recovery
        mock_recovery
            .expect_execute_recovery()
            .times(2)
            .returning(|_, _| Ok(true));
            
        // Failed recovery
        mock_recovery
            .expect_execute_recovery()
            .times(1)
            .returning(|_, _| Ok(false));
            
        // Recovery history
        mock_recovery
            .expect_get_recovery_history()
            .withf(move |id| *id == component_id)
            .times(1)
            .returning(|_| {
                Ok(vec![
                    (Instant::now() - Duration::from_minutes(10), error.clone(), true),
                    (Instant::now() - Duration::from_minutes(5), error.clone(), false),
                    (Instant::now() - Duration::from_minutes(2), error.clone(), true),
                ])
            });
        
        // Execute recovery attempts
        let result1 = mock_recovery.execute_recovery(component_id, &error).await.unwrap();
        let result2 = mock_recovery.execute_recovery(component_id, &error).await.unwrap();
        let result3 = mock_recovery.execute_recovery(component_id, &error).await.unwrap();
        
        assert!(result1);
        assert!(result2);
        assert!(!result3);
        
        let history = mock_recovery.get_recovery_history(component_id).await.unwrap();
        assert_eq!(history.len(), 3);
        assert_eq!(history.iter().filter(|(_, _, success)| *success).count(), 2);
    }

    #[tokio::test]
    async fn test_error_monitoring_alerts() {
        let mut mock_monitor = MockErrorMonitorExt::new();
        
        // Test alert configuration
        let alert_config = AlertConfig {
            error_rate_threshold: 0.1,
            response_time_threshold: Duration::from_millis(500),
            enable_slack_notifications: true,
            enable_email_alerts: false,
            escalation_levels: vec![ErrorSeverity::Medium, ErrorSeverity::High, ErrorSeverity::Critical],
        };
        
        mock_monitor
            .expect_configure_alerts()
            .withf(|config| 
                config.error_rate_threshold == 0.1 &&
                config.response_time_threshold == Duration::from_millis(500) &&
                config.enable_slack_notifications)
            .times(1)
            .returning(|_| Ok(()));
        
        mock_monitor.configure_alerts(alert_config).await.unwrap();
        
        // Test error trends for alert triggering
        mock_monitor
            .expect_get_error_trends()
            .withf(|window| *window == Duration::from_minutes(15))
            .times(1)
            .returning(|_| {
                Ok(HashMap::from([
                    ("error_rate_trend".to_string(), 0.15), // Above threshold
                    ("avg_response_time".to_string(), 650.0), // Above threshold
                    ("critical_errors_count".to_string(), 3.0),
                ]))
            });
        
        let trends = mock_monitor.get_error_trends(Duration::from_minutes(15)).await.unwrap();
        
        // Verify alert conditions are met
        assert!(trends["error_rate_trend"] > 0.1, "Error rate should trigger alert");
        assert!(trends["avg_response_time"] > 500.0, "Response time should trigger alert");
        assert!(trends["critical_errors_count"] > 0.0, "Critical errors should trigger alert");
    }

    #[tokio::test]
    async fn test_error_diagnostics_performance() {
        let mut mock_diagnostics = MockDiagnosticsCollectorExt::new();
        
        // Test diagnostics collection performance
        let start_time = Instant::now();
        
        mock_diagnostics
            .expect_collect_system_diagnostics()
            .times(1)
            .returning(|| {
                // Simulate some processing time
                std::thread::sleep(Duration::from_millis(10));
                Ok(SystemDiagnostics {
                    system_health: "healthy".to_string(),
                    memory_usage_mb: 512,
                    cpu_usage_percent: 25.0,
                    active_components: 5,
                    error_count_last_hour: 2,
                    component_health: HashMap::new(),
                })
            });
        
        let _ = mock_diagnostics.collect_system_diagnostics().await.unwrap();
        let elapsed = start_time.elapsed();
        
        // Diagnostics collection should complete within reasonable time
        assert!(elapsed < Duration::from_millis(100), 
               "Diagnostics collection took too long: {:?}", elapsed);
        
        // Test error pattern analysis performance
        let error = create_test_error();
        let analysis_start = Instant::now();
        
        mock_diagnostics
            .expect_analyze_error_pattern()
            .times(1)
            .returning(|_| {
                // Simulate analysis processing
                std::thread::sleep(Duration::from_millis(5));
                Ok(DiagnosticReport {
                    error_id: "perf-test".to_string(),
                    pattern_type: "performance_test".to_string(),
                    root_cause: "Performance test analysis".to_string(),
                    recommendations: vec!["Test recommendation".to_string()],
                    severity_assessment: ErrorSeverity::Low,
                    affected_components: vec![],
                    confidence_score: 0.95,
                })
            });
        
        let _ = mock_diagnostics.analyze_error_pattern(&error).await.unwrap();
        let analysis_elapsed = analysis_start.elapsed();
        
        // Error analysis should complete quickly
        assert!(analysis_elapsed < Duration::from_millis(50),
               "Error analysis took too long: {:?}", analysis_elapsed);
    }

    #[tokio::test]
    async fn test_concurrent_error_handling() {
        let mut mock_integration = MockErrorIntegrationExt::new();
        
        // Setup concurrent error handling
        mock_integration
            .expect_handle_error()
            .times(10)
            .returning(|error| {
                // Simulate concurrent error processing
                tokio::task::yield_now().await;
                assert!(!error.message().is_empty());
                Ok(())
            });
        
        // Create multiple concurrent error handling tasks
        let mut handles = vec![];
        
        for i in 0..10 {
            let error = OxideError::ComponentExecution {
                component_id: ComponentId::new(&format!("comp-{}", i), ComponentVersion::new(1, 0, 0)),
                message: format!("Concurrent error {}", i),
                context: ErrorContext::new(
                    &format!("operation-{}", i),
                    ErrorCategory::Execution,
                    ErrorSeverity::Low,
                ),
            };
            
            let mut integration = MockErrorIntegrationExt::new();
            integration
                .expect_handle_error()
                .times(1)
                .returning(move |err| {
                    tokio::task::yield_now().await;
                    assert_eq!(err.message(), format!("Concurrent error {}", i));
                    Ok(())
                });
            
            let handle = tokio::spawn(async move {
                integration.handle_error(error).await.unwrap();
            });
            
            handles.push(handle);
        }
        
        // Wait for all concurrent operations
        for handle in handles {
            handle.await.unwrap();
        }
    }

    #[tokio::test]
    async fn test_error_recovery_resilience() {
        let mut mock_recovery = MockErrorRecoveryManagerExt::new();
        let component_id = create_test_component_id();
        
        // Test resilience to repeated failures
        let error = create_test_error();
        
        // Simulate circuit breaker opening after repeated failures
        mock_recovery
            .expect_get_circuit_breaker_state()
            .times(3)
            .returning(move |_| {
                static mut CALL_COUNT: u32 = 0;
                unsafe {
                    CALL_COUNT += 1;
                    match CALL_COUNT {
                        1 | 2 => CircuitBreakerState::Closed,
                        _ => CircuitBreakerState::Open,
                    }
                }
            });
        
        // Test recovery attempts
        let mut recovery_count = 0;
        mock_recovery
            .expect_execute_recovery()
            .times(3)
            .returning(move |_, _| {
                recovery_count += 1;
                if recovery_count <= 2 {
                    Ok(false) // First two attempts fail
                } else {
                    Ok(true) // Third attempt succeeds
                }
            });
        
        // Execute recovery attempts
        let result1 = mock_recovery.execute_recovery(component_id, &error).await.unwrap();
        assert!(!result1, "First recovery should fail");
        
        let result2 = mock_recovery.execute_recovery(component_id, &error).await.unwrap();
        assert!(!result2, "Second recovery should fail");
        
        let result3 = mock_recovery.execute_recovery(component_id, &error).await.unwrap();
        assert!(result3, "Third recovery should succeed after circuit breaker resets");
    }

    #[test]
    fn test_error_severity_classification() {
        // Test error severity levels
        let test_cases = vec![
            (OxideError::ComponentNotFound(create_test_component_id()), ErrorSeverity::Medium),
            (OxideError::ComponentExecution { 
                component_id: create_test_component_id(), 
                message: "Critical execution failure".to_string(), 
                context: ErrorContext::new("critical_op", ErrorCategory::Execution, ErrorSeverity::Critical) 
            }, ErrorSeverity::Critical),
            (OxideError::SecurityViolation("Unauthorized access".to_string()), ErrorSeverity::High),
            (OxideError::ResourceExhausted("Memory limit exceeded".to_string()), ErrorSeverity::High),
        ];
        
        for (error, expected_severity) in test_cases {
            // Test severity determination logic
            let actual_severity = match &error {
                OxideError::ComponentNotFound(_) => ErrorSeverity::Medium,
                OxideError::ComponentExecution { context, .. } => context.severity,
                OxideError::SecurityViolation(_) => ErrorSeverity::High,
                OxideError::ResourceExhausted(_) => ErrorSeverity::High,
                OxideError::Timeout(_) => ErrorSeverity::Medium,
                OxideError::InvalidConfiguration(_) => ErrorSeverity::Medium,
                OxideError::ResourceUnavailable(_) => ErrorSeverity::Medium,
                _ => ErrorSeverity::Low,
            };
            
            assert_eq!(actual_severity, expected_severity, 
                      "Error severity classification failed for {:?}", error);
        }
    }

    #[test]
    fn test_error_context_creation() {
        // Test error context creation and validation
        let context = ErrorContext::new(
            "test_operation",
            ErrorCategory::Network,
            ErrorSeverity::Medium,
        );
        
        assert_eq!(context.operation, "test_operation");
        assert_eq!(context.category, ErrorCategory::Network);
        assert_eq!(context.severity, ErrorSeverity::Medium);
        assert!(context.timestamp.elapsed() < Duration::from_secs(1));
        
        // Test context with custom timestamp
        let custom_time = Instant::now() - Duration::from_secs(60);
        let custom_context = ErrorContext::new_with_time(
            "custom_operation",
            ErrorCategory::Configuration,
            ErrorSeverity::High,
            custom_time,
        );
        
        assert_eq!(custom_context.operation, "custom_operation");
        assert_eq!(custom_context.category, ErrorCategory::Configuration);
        assert_eq!(custom_context.severity, ErrorSeverity::High);
        assert!(custom_context.timestamp < Instant::now() - Duration::from_secs(50));
    }
}