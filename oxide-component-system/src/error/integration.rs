//! Oxide Component System - Error and Performance Integration
//! 
//! This module provides seamless integration between the error handling system
//! and the existing performance monitoring infrastructure.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use tracing::{debug, error, info, instrument, span, warn, Level};
use serde::{Deserialize, Serialize};

use super::{OxideError, ErrorContext, ErrorCorrelationId, SecuritySeverity};
use super::monitoring::{ErrorEvent, ErrorMonitoringSystem, ErrorStats, Alert};
use super::recovery::{ErrorRecoveryManager, RecoveryStats};
use super::diagnostics::{DiagnosticSystem, ErrorSnapshot};
use super::context::helpers;

use crate::core::types::{ComponentId, ComponentHandle};
use crate::performance::monitor::{PerformanceMonitor, PerformanceMonitorConfig};
use crate::performance::metrics::{MetricsStore, MetricsConfig, PerformanceAlert, PerformanceSummary};

/// Unified error and performance monitoring configuration
#[derive(Debug, Clone)]
pub struct UnifiedMonitoringConfig {
    pub performance_config: PerformanceMonitorConfig,
    pub error_monitoring_config: super::monitoring::ErrorMonitoringConfig,
    pub enable_cross_correlation: bool,
    pub enable_performance_error_correlation: bool,
    pub shared_tracing_enabled: bool,
    pub correlation_window: Duration,
    pub enable_predictive_alerting: bool,
}

impl Default for UnifiedMonitoringConfig {
    fn default() -> Self {
        Self {
            performance_config: PerformanceMonitorConfig::default(),
            error_monitoring_config: super::monitoring::ErrorMonitoringConfig::default(),
            enable_cross_correlation: true,
            enable_performance_error_correlation: true,
            shared_tracing_enabled: true,
            correlation_window: Duration::from_secs(300), // 5 minutes
            enable_predictive_alerting: true,
        }
    }
}

/// Unified monitoring system that combines error handling and performance monitoring
#[derive(Debug)]
pub struct UnifiedMonitoringSystem {
    /// Performance monitoring component
    performance_monitor: Arc<PerformanceMonitor>,
    /// Error monitoring component
    error_monitoring: Arc<ErrorMonitoringSystem>,
    /// Error recovery manager
    recovery_manager: Arc<std::sync::Mutex<ErrorRecoveryManager>>,
    /// Diagnostic system
    diagnostic_system: Arc<DiagnosticSystem>,
    /// Configuration
    config: UnifiedMonitoringConfig,
    /// Cross-correlation engine
    correlation_engine: Arc<CrossCorrelationEngine>,
    /// Predictive alerting system
    predictive_alerts: Arc<PredictiveAlertingSystem>,
}

impl UnifiedMonitoringSystem {
    /// Create a new unified monitoring system
    pub fn new(config: UnifiedMonitoringConfig) -> Self {
        let performance_monitor = Arc::new(PerformanceMonitor::new(config.performance_config.clone()));
        let error_monitoring = Arc::new(ErrorMonitoringSystem::new(
            config.error_monitoring_config.clone(),
            super::monitoring::AlertConfig::default()
        ));
        let recovery_manager = Arc::new(std::sync::Mutex::new(ErrorRecoveryManager::new(
            super::recovery::RecoveryConfig::default()
        )));
        let diagnostic_system = Arc::new(DiagnosticSystem::new(
            super::diagnostics::DebugConfig::default()
        ));
        
        let correlation_engine = Arc::new(CrossCorrelationEngine::new(config.correlation_window));
        let predictive_alerts = Arc::new(PredictiveAlertingSystem::new());
        
        Self {
            performance_monitor,
            error_monitoring,
            recovery_manager,
            diagnostic_system,
            config,
            correlation_engine,
            predictive_alerts,
        }
    }
    
    /// Start the unified monitoring system
    pub async fn start(&self) -> Result<(), OxideError> {
        info!("Starting unified error and performance monitoring system");
        
        // Start performance monitoring
        self.performance_monitor.start().await?;
        
        // Start error monitoring
        self.error_monitoring.start().await?;
        
        // Start correlation engine
        if self.config.enable_cross_correlation {
            self.start_correlation_engine().await;
        }
        
        info!("Unified monitoring system started successfully");
        Ok(())
    }
    
    /// Stop the unified monitoring system
    pub async fn stop(&mut self) -> Result<(), OxideError> {
        info!("Stopping unified error and performance monitoring system");
        
        // Stop performance monitoring
        self.performance_monitor.stop().await?;
        
        info!("Unified monitoring system stopped");
        Ok(())
    }
    
    /// Record an error with automatic performance correlation
    #[instrument(skip(self))]
    pub async fn record_error_with_correlation(
        &self,
        error: OxideError,
        context: Option<ErrorContext>,
        processing_time: Duration,
    ) {
        let component_id = context.as_ref()
            .map(|ctx| ctx.component_id.clone())
            .unwrap_or_else(|| "unknown".to_string());
        let correlation_id = context.as_ref()
            .map(|ctx| ctx.correlation_id.clone())
            .unwrap_or_else(|| ErrorCorrelationId::new());
        
        // Record error in error monitoring system
        self.error_monitoring.record_error(error.clone(), context.clone(), processing_time).await;
        
        // Record error in performance monitoring
        if let Ok(component_id_obj) = ComponentId::new(&component_id) {
            let error_type = format!("{:?}", std::mem::discriminant(&error));
            self.performance_monitor.record_component_error(&component_id_obj, &error_type).await;
        }
        
        // Capture error snapshot for diagnostics
        if let Some(ref ctx) = context {
            let system_state = self.capture_system_state().await;
            let performance_metrics = self.capture_performance_metrics(&component_id).await;
            
            let _ = self.diagnostic_system.capture_error_snapshot(
                &error,
                ctx,
                system_state,
                Some(performance_metrics),
            ).await;
        }
        
        // Cross-correlate with performance metrics
        if self.config.enable_performance_error_correlation {
            self.cross_correlate_error_performance(&component_id, &correlation_id, &error).await;
        }
        
        // Check for predictive alerts
        if self.config.enable_predictive_alerting {
            self.check_predictive_alerts(&component_id, &error).await;
        }
    }
    
    /// Record component execution with error tracking
    #[instrument(skip(self))]
    pub async fn record_execution_with_error_tracking(
        &self,
        component_id: &ComponentId,
        operation: &str,
        execution_fn: impl std::future::Future<Output = Result<(), OxideError>>,
    ) -> Result<(), OxideError> {
        let start_time = Instant::now();
        
        // Start performance tracking
        self.performance_monitor.record_execution_start(component_id).await;
        
        // Create error context
        let context = helpers::create_component_error_context(
            component_id.to_string(),
            operation.to_string(),
            start_time,
        );
        
        // Execute operation with error tracking
        let result = execution_fn.await;
        
        let execution_time = start_time.elapsed();
        
        // Record execution completion
        self.performance_monitor.record_execution_complete(component_id, execution_time).await;
        
        // Handle result and errors
        match result {
            Ok(()) => {
                debug!("Component {} operation {} completed successfully", component_id, operation);
                Ok(())
            }
            Err(error) => {
                // Record error with full context
                self.record_error_with_correlation(error, Some(context), execution_time).await;
                
                // Attempt recovery if configured
                let recovery_result = self.attempt_error_recovery(component_id, &error).await;
                
                match recovery_result {
                    Ok(()) => {
                        info!("Error recovered for component {} operation {}", component_id, operation);
                        Ok(())
                    }
                    Err(recovery_error) => {
                        error!("Error recovery failed for component {} operation {}: {}", component_id, operation, recovery_error);
                        Err(recovery_error)
                    }
                }
            }
        }
    }
    
    /// Get unified performance and error statistics
    pub async fn get_unified_stats(&self) -> UnifiedMonitoringStats {
        let performance_summary = self.performance_monitor.get_performance_summary().await
            .unwrap_or_else(|_| PerformanceSummary {
                total_components: 0,
                total_metrics: 0,
                active_alerts: 0,
                performance_score: 100.0,
                timestamp: SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
            });
        
        let error_stats = self.error_monitoring.get_error_stats();
        let recovery_stats = self.recovery_manager.lock().unwrap().get_recovery_stats();
        
        UnifiedMonitoringStats {
            performance_summary,
            error_stats,
            recovery_stats,
            cross_correlations: self.correlation_engine.get_correlation_count().await,
            predictive_alerts: self.predictive_alerts.get_active_alert_count().await,
            timestamp: SystemTime::now(),
        }
    }
    
    /// Get component-specific unified metrics
    pub async fn get_component_unified_metrics(&self, component_id: &ComponentId) -> ComponentUnifiedMetrics {
        let performance_metrics = self.performance_monitor.get_component_metrics(component_id).await
            .unwrap_or_default();
        let error_history = self.error_monitoring.get_component_errors(&component_id.to_string(), 100).await;
        let recent_errors = error_history.into_iter()
            .take(10)
            .collect();
        
        ComponentUnifiedMetrics {
            component_id: component_id.clone(),
            performance_metrics,
            recent_errors,
            error_rate: self.calculate_component_error_rate(component_id).await,
            performance_score: self.calculate_component_performance_score(component_id).await,
        }
    }
    
    /// Generate comprehensive system health report
    pub async fn generate_health_report(&self) -> SystemHealthReport {
        let unified_stats = self.get_unified_stats().await;
        let performance_summary = &unified_stats.performance_summary;
        let error_stats = &unified_stats.error_stats;
        
        // Calculate overall health score
        let health_score = self.calculate_overall_health_score(performance_summary, error_stats).await;
        
        // Identify critical issues
        let critical_issues = self.identify_critical_issues().await;
        
        // Generate recommendations
        let recommendations = self.generate_health_recommendations(&critical_issues).await;
        
        SystemHealthReport {
            timestamp: SystemTime::now(),
            health_score,
            performance_summary: performance_summary.clone(),
            error_statistics: error_stats.clone(),
            critical_issues,
            recommendations,
            system_uptime: self.performance_monitor.get_uptime(),
        }
    }
    
    /// Internal helper methods
    
    async fn start_correlation_engine(&self) {
        let correlation_engine = Arc::clone(&self.correlation_engine);
        let performance_monitor = Arc::clone(&self.performance_monitor);
        let error_monitoring = Arc::clone(&self.error_monitoring);
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(30));
            
            loop {
                interval.tick().await;
                
                // Collect recent performance metrics
                let recent_performance = correlation_engine.collect_recent_performance(&performance_monitor).await;
                
                // Collect recent errors
                let recent_errors = correlation_engine.collect_recent_errors(&error_monitoring).await;
                
                // Perform cross-correlation analysis
                correlation_engine.analyze_correlations(&recent_performance, &recent_errors).await;
            }
        });
    }
    
    async fn cross_correlate_error_performance(&self, component_id: &str, correlation_id: &ErrorCorrelationId, error: &OxideError) {
        // Look for performance issues that might have caused the error
        if let Ok(component_id_obj) = ComponentId::new(component_id) {
            let performance_snapshot = self.performance_monitor.get_component_snapshot(&component_id_obj).await;
            
            if let Ok(Some(snapshot)) = performance_snapshot {
                // Check if performance degradation preceded the error
                if let Some(cpu_usage) = snapshot.cpu_usage {
                    if cpu_usage > 80.0 {
                        warn!("High CPU usage ({:.1}%) detected before error in component {}", cpu_usage, component_id);
                    }
                }
                
                if let Some(memory_usage) = snapshot.memory_usage {
                    if memory_usage > 100 * 1024 * 1024 { // 100MB
                        warn!("High memory usage ({:.1}MB) detected before error in component {}", memory_usage as f64 / 1024.0 / 1024.0, component_id);
                    }
                }
                
                // Record cross-correlation event
                self.correlation_engine.record_correlation_event(
                    component_id,
                    correlation_id,
                    "performance_degradation",
                    format!("Error occurred with performance metrics: CPU {:.1}%, Memory {:.1}MB", 
                        cpu_usage.unwrap_or(0.0), 
                        memory_usage.unwrap_or(0) as f64 / 1024.0 / 1024.0
                    )
                ).await;
            }
        }
    }
    
    async fn check_predictive_alerts(&self, component_id: &str, error: &OxideError) {
        // Analyze error patterns to predict future issues
        let error_pattern = self.analyze_error_pattern(component_id, error).await;
        
        if let Some(pattern) = error_pattern {
            if pattern.frequency > 5 {
                let predictive_alert = format!(
                    "Predictive alert: Component {} showing error pattern '{}' with frequency {}. Consider proactive maintenance.",
                    component_id, pattern.pattern_type, pattern.frequency
                );
                
                warn!("{}", predictive_alert);
                
                self.predictive_alerts.record_predictive_alert(component_id, pattern).await;
            }
        }
    }
    
    async fn attempt_error_recovery(&self, component_id: &ComponentId, error: &OxideError) -> Result<(), OxideError> {
        let recovery_manager = self.recovery_manager.lock().unwrap();
        let component_id_str = component_id.to_string();
        
        // Define recovery operation
        let recovery_operation = async {
            // Simple recovery: just wait a bit and retry
            tokio::time::sleep(Duration::from_millis(100)).await;
            Ok(())
        };
        
        // Attempt recovery using the recovery manager
        recovery_manager.recover_from_error(&component_id_str, error.clone(), recovery_operation).await
    }
    
    async fn capture_system_state(&self) -> super::diagnostics::SystemStateSnapshot {
        let active_components = self.performance_monitor.get_monitoring_stats().await
            .map(|stats| stats.monitored_components)
            .unwrap_or(0);
        
        super::diagnostics::SystemStateSnapshot {
            active_components: vec![], // Would be populated with actual component IDs
            memory_usage_mb: None, // Would be populated with actual system metrics
            cpu_usage_percent: None,
            system_load: None,
            uptime: self.performance_monitor.get_uptime(),
            registry_state: super::diagnostics::RegistryState {
                total_components: active_components,
                active_components,
                registered_types: vec![],
                dependency_graph: HashMap::new(),
            },
        }
    }
    
    async fn capture_performance_metrics(&self, component_id: &str) -> super::diagnostics::PerformanceSnapshot {
        if let Ok(component_id_obj) = ComponentId::new(component_id) {
            let performance_metrics = self.performance_monitor.get_component_metrics(&component_id_obj).await
                .unwrap_or_default();
            
            super::diagnostics::PerformanceSnapshot {
                component_performance: HashMap::new(), // Would be populated with actual metrics
                overall_metrics: super::diagnostics::OverallMetrics {
                    total_requests_per_minute: 0.0,
                    average_response_time_ms: 0.0,
                    error_rate_percent: 0.0,
                    throughput_per_second: 0.0,
                },
            }
        } else {
            super::diagnostics::PerformanceSnapshot {
                component_performance: HashMap::new(),
                overall_metrics: super::diagnostics::OverallMetrics {
                    total_requests_per_minute: 0.0,
                    average_response_time_ms: 0.0,
                    error_rate_percent: 0.0,
                    throughput_per_second: 0.0,
                },
            }
        }
    }
    
    async fn calculate_component_error_rate(&self, component_id: &ComponentId) -> f64 {
        let error_history = self.error_monitoring.get_component_errors(&component_id.to_string(), 1000).await;
        let recent_errors = error_history.into_iter()
            .filter(|error| {
                let now = SystemTime::now();
                let hour_ago = now - Duration::from_secs(3600);
                error.timestamp > hour_ago
            })
            .count();
        
        recent_errors as f64 // Errors per hour
    }
    
    async fn calculate_component_performance_score(&self, component_id: &ComponentId) -> f64 {
        let performance_metrics = self.performance_monitor.get_component_metrics(component_id).await
            .unwrap_or_default();
        
        if performance_metrics.is_empty() {
            return 100.0;
        }
        
        // Calculate score based on execution times and error rates
        let mut total_score = 0.0;
        let mut metric_count = 0;
        
        for metric in performance_metrics {
            let avg_time = metric.rolling_stats.average();
            let error_rate = if metric.total_count > 0 {
                metric.error_count as f64 / metric.total_count as f64 * 100.0
            } else {
                0.0
            };
            
            // Score decreases with higher execution times and error rates
            let metric_score = (100.0 - (avg_time / 1000.0)) * (1.0 - error_rate / 100.0);
            total_score += metric_score.max(0.0);
            metric_count += 1;
        }
        
        if metric_count > 0 {
            total_score / metric_count as f64
        } else {
            100.0
        }
    }
    
    async fn analyze_error_pattern(&self, component_id: &str, error: &OxideError) -> Option<ErrorPattern> {
        let error_history = self.error_monitoring.get_component_errors(component_id, 100).await;
        let error_type = format!("{:?}", std::mem::discriminant(error));
        
        let matching_errors: Vec<_> = error_history.into_iter()
            .filter(|e| e.error_type == error_type)
            .collect();
        
        if matching_errors.len() > 1 {
            Some(ErrorPattern {
                pattern_id: format!("{}_{}", component_id, error_type),
                pattern_type: error_type,
                frequency: matching_errors.len(),
                affected_components: vec![component_id.to_string()],
                typical_context: HashMap::new(),
                suggested_fixes: vec!["Review component configuration".to_string()],
            })
        } else {
            None
        }
    }
    
    async fn calculate_overall_health_score(&self, performance: &PerformanceSummary, errors: &ErrorStats) -> f64 {
        let performance_score = performance.performance_score;
        let error_penalty = (errors.total_errors as f64 / 100.0).min(50.0); // Max 50 point penalty
        let error_rate_penalty = errors.recent_error_rate * 5.0; // 5 points per error per minute
        
        (performance_score - error_penalty - error_rate_penalty).max(0.0)
    }
    
    async fn identify_critical_issues(&self) -> Vec<CriticalIssue> {
        let mut issues = Vec::new();
        
        let unified_stats = self.get_unified_stats().await;
        
        // Check for high error rate
        if unified_stats.error_stats.recent_error_rate > 10.0 {
            issues.push(CriticalIssue {
                issue_type: "High Error Rate".to_string(),
                severity: "High".to_string(),
                description: format!("Error rate is {:.2} errors/minute", unified_stats.error_stats.recent_error_rate),
                affected_components: vec![],
                recommended_actions: vec!["Investigate recent errors".to_string(), "Check system resources".to_string()],
            });
        }
        
        // Check for performance degradation
        if unified_stats.performance_summary.performance_score < 70.0 {
            issues.push(CriticalIssue {
                issue_type: "Performance Degradation".to_string(),
                severity: "Medium".to_string(),
                description: format!("Overall performance score is {:.1}", unified_stats.performance_summary.performance_score),
                affected_components: vec![],
                recommended_actions: vec!["Review performance metrics".to_string(), "Optimize slow components".to_string()],
            });
        }
        
        issues
    }
    
    async fn generate_health_recommendations(&self, issues: &[CriticalIssue]) -> Vec<String> {
        let mut recommendations = Vec::new();
        
        for issue in issues {
            match issue.issue_type.as_str() {
                "High Error Rate" => {
                    recommendations.push("Implement error rate monitoring and alerting".to_string());
                    recommendations.push("Review error handling and recovery strategies".to_string());
                }
                "Performance Degradation" => {
                    recommendations.push("Analyze performance bottlenecks".to_string());
                    recommendations.push("Consider scaling resources".to_string());
                }
                _ => {}
            }
        }
        
        if recommendations.is_empty() {
            recommendations.push("System health is good. Continue monitoring.".to_string());
        }
        
        recommendations
    }
}

/// Cross-correlation engine for linking errors and performance issues
#[derive(Debug)]
pub struct CrossCorrelationEngine {
    correlation_window: Duration,
    correlation_events: Arc<dashmap::DashMap<String, CorrelationEvent>>,
}

impl CrossCorrelationEngine {
    pub fn new(correlation_window: Duration) -> Self {
        Self {
            correlation_window,
            correlation_events: Arc::new(dashmap::DashMap::new()),
        }
    }
    
    pub async fn record_correlation_event(&self, component_id: &str, correlation_id: &ErrorCorrelationId, correlation_type: &str, description: String) {
        let event = CorrelationEvent {
            timestamp: SystemTime::now(),
            component_id: component_id.to_string(),
            correlation_id: correlation_id.clone(),
            correlation_type: correlation_type.to_string(),
            description,
        };
        
        self.correlation_events.insert(correlation_id.as_str().to_string(), event);
    }
    
    pub async fn get_correlation_count(&self) -> usize {
        self.correlation_events.len()
    }
    
    pub async fn collect_recent_performance(&self, performance_monitor: &Arc<PerformanceMonitor>) -> Vec<PerformanceCorrelationData> {
        // Implementation would collect recent performance data for correlation
        Vec::new()
    }
    
    pub async fn collect_recent_errors(&self, error_monitoring: &Arc<ErrorMonitoringSystem>) -> Vec<ErrorCorrelationData> {
        // Implementation would collect recent error data for correlation
        Vec::new()
    }
    
    pub async fn analyze_correlations(&self, performance_data: &[PerformanceCorrelationData], error_data: &[ErrorCorrelationData]) {
        // Implementation would perform correlation analysis
        debug!("Analyzing correlations between {} performance data points and {} error data points", 
            performance_data.len(), error_data.len());
    }
}

/// Predictive alerting system
#[derive(Debug)]
pub struct PredictiveAlertingSystem {
    predictive_alerts: Arc<dashmap::DashMap<String, PredictiveAlert>>,
}

impl PredictiveAlertingSystem {
    pub fn new() -> Self {
        Self {
            predictive_alerts: Arc::new(dashmap::DashMap::new()),
        }
    }
    
    pub async fn record_predictive_alert(&self, component_id: &str, pattern: ErrorPattern) {
        let alert = PredictiveAlert {
            component_id: component_id.to_string(),
            pattern,
            confidence: 0.8, // Would be calculated based on pattern analysis
            predicted_occurrence: SystemTime::now() + Duration::from_secs(3600),
        };
        
        self.predictive_alerts.insert(component_id.to_string(), alert);
    }
    
    pub async fn get_active_alert_count(&self) -> usize {
        self.predictive_alerts.len()
    }
}

/// Supporting data structures

#[derive(Debug, Clone)]
pub struct UnifiedMonitoringStats {
    pub performance_summary: PerformanceSummary,
    pub error_stats: ErrorStats,
    pub recovery_stats: RecoveryStats,
    pub cross_correlations: usize,
    pub predictive_alerts: usize,
    pub timestamp: SystemTime,
}

#[derive(Debug, Clone)]
pub struct ComponentUnifiedMetrics {
    pub component_id: ComponentId,
    pub performance_metrics: Vec<crate::performance::metrics::AggregatedMetrics>,
    pub recent_errors: Vec<ErrorEvent>,
    pub error_rate: f64,
    pub performance_score: f64,
}

#[derive(Debug, Clone)]
pub struct SystemHealthReport {
    pub timestamp: SystemTime,
    pub health_score: f64,
    pub performance_summary: PerformanceSummary,
    pub error_statistics: ErrorStats,
    pub critical_issues: Vec<CriticalIssue>,
    pub recommendations: Vec<String>,
    pub system_uptime: Duration,
}

#[derive(Debug, Clone)]
pub struct CriticalIssue {
    pub issue_type: String,
    pub severity: String,
    pub description: String,
    pub affected_components: Vec<String>,
    pub recommended_actions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CorrelationEvent {
    pub timestamp: SystemTime,
    pub component_id: String,
    pub correlation_id: ErrorCorrelationId,
    pub correlation_type: String,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct PerformanceCorrelationData {
    pub component_id: String,
    pub timestamp: SystemTime,
    pub metric_name: String,
    pub value: f64,
}

#[derive(Debug, Clone)]
pub struct ErrorCorrelationData {
    pub component_id: String,
    pub timestamp: SystemTime,
    pub error_type: String,
    pub severity: SecuritySeverity,
}

#[derive(Debug, Clone)]
pub struct PredictiveAlert {
    pub component_id: String,
    pub pattern: ErrorPattern,
    pub confidence: f64,
    pub predicted_occurrence: SystemTime,
}

#[derive(Debug, Clone)]
pub struct ErrorPattern {
    pub pattern_id: String,
    pub pattern_type: String,
    pub frequency: usize,
    pub affected_components: Vec<String>,
    pub typical_context: HashMap<String, String>,
    pub suggested_fixes: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    
    #[tokio::test]
    async fn test_unified_monitoring_creation() {
        let config = UnifiedMonitoringConfig::default();
        let system = UnifiedMonitoringSystem::new(config);
        
        assert!(system.performance_monitor.is_some());
        assert!(system.error_monitoring.is_some());
    }
    
    #[tokio::test]
    async fn test_error_performance_correlation() {
        let config = UnifiedMonitoringConfig::default();
        let system = UnifiedMonitoringSystem::new(config);
        
        let error = OxideError::validation("Test error");
        let context = ErrorContext::new("test-component".to_string(), "test-operation".to_string());
        
        system.record_error_with_correlation(error, Some(context), Duration::from_millis(100)).await;
        
        let stats = system.get_unified_stats().await;
        assert!(stats.error_stats.total_errors > 0);
    }
}