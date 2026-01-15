//! Oxide Component System - Error Context and Correlation Infrastructure
//! 
//! This module provides comprehensive error context tracking, correlation IDs,
//! and integration with the tracing infrastructure for observability.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use uuid::Uuid;
use tracing::{Instrument, Span, debug, error, info, trace, warn};
use serde::{Deserialize, Serialize};

/// Unique identifier for correlating errors across component boundaries
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ErrorCorrelationId(String);

impl ErrorCorrelationId {
    /// Create a new random correlation ID
    pub fn new() -> Self {
        Self(format!("err_{}", Uuid::new_v4()))
    }
    
    /// Create a correlation ID from a string
    pub fn from_string<T: Into<String>>(id: T) -> Self {
        Self(id.into())
    }
    
    /// Get the correlation ID as a string
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for ErrorCorrelationId {
    fn default() -> Self {
        Self::new()
    }
}

/// Performance metrics captured at the time of an error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPerformanceMetrics {
    pub component_id: String,
    pub operation_duration: Duration,
    pub memory_usage_mb: Option<f64>,
    pub cpu_usage_percent: Option<f64>,
    pub active_components: usize,
    pub system_load: Option<f64>,
}

impl ErrorPerformanceMetrics {
    /// Create new performance metrics
    pub fn new(
        component_id: String,
        operation_duration: Duration,
    ) -> Self {
        Self {
            component_id,
            operation_duration,
            memory_usage_mb: None,
            cpu_usage_percent: None,
            active_components: 0,
            system_load: None,
        }
    }
    
    /// Add memory usage information
    pub fn with_memory_usage(mut self, usage_mb: f64) -> Self {
        self.memory_usage_mb = Some(usage_mb);
        self
    }
    
    /// Add CPU usage information
    pub fn with_cpu_usage(mut self, usage_percent: f64) -> Self {
        self.cpu_usage_percent = Some(usage_percent);
        self
    }
    
    /// Add active component count
    pub fn with_active_components(mut self, count: usize) -> Self {
        self.active_components = count;
        self
    }
    
    /// Add system load information
    pub fn with_system_load(mut self, load: f64) -> Self {
        self.system_load = Some(load);
        self
    }
}

/// Comprehensive error context for observability and debugging
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorContext {
    pub correlation_id: ErrorCorrelationId,
    pub timestamp: SystemTime,
    pub component_id: String,
    pub operation: String,
    pub parent_correlation_id: Option<ErrorCorrelationId>,
    pub span_id: String,
    pub trace_id: String,
    pub performance_metrics: Option<ErrorPerformanceMetrics>,
    pub additional_fields: HashMap<String, String>,
    pub error_chain: Vec<String>,
    pub recovery_suggestions: Vec<String>,
}

impl ErrorContext {
    /// Create a new error context
    pub fn new(
        component_id: String,
        operation: String,
    ) -> Self {
        let now = SystemTime::now();
        let correlation_id = ErrorCorrelationId::new();
        
        Self {
            correlation_id,
            timestamp: now,
            component_id,
            operation,
            parent_correlation_id: None,
            span_id: format!("span_{}", Uuid::new_v4()),
            trace_id: format!("trace_{}", Uuid::new_v4()),
            performance_metrics: None,
            additional_fields: HashMap::new(),
            error_chain: Vec::new(),
            recovery_suggestions: Vec::new(),
        }
    }
    
    /// Create an error context with a parent correlation ID
    pub fn with_parent(
        component_id: String,
        operation: String,
        parent_correlation_id: ErrorCorrelationId,
    ) -> Self {
        let mut context = Self::new(component_id, operation);
        context.parent_correlation_id = Some(parent_correlation_id);
        context
    }
    
    /// Add performance metrics to the context
    pub fn with_performance_metrics(mut self, metrics: ErrorPerformanceMetrics) -> Self {
        self.performance_metrics = Some(metrics);
        self
    }
    
    /// Add an additional field to the context
    pub fn with_field<K: Into<String>, V: Into<String>>(mut self, key: K, value: V) -> Self {
        self.additional_fields.insert(key.into(), value.into());
        self
    }
    
    /// Add an error to the error chain
    pub fn with_error_in_chain(mut self, error: String) -> Self {
        self.error_chain.push(error);
        self
    }
    
    /// Add a recovery suggestion
    pub fn with_recovery_suggestion(mut self, suggestion: String) -> Self {
        self.recovery_suggestions.push(suggestion);
        self
    }
    
    /// Log the error context using tracing
    pub fn log_error(&self, error_message: &str) {
        let mut fields = vec![
            ("correlation_id", self.correlation_id.as_str()),
            ("component_id", &self.component_id),
            ("operation", &self.operation),
            ("timestamp", &format!("{:?}", self.timestamp)),
            ("error_message", error_message),
        ];
        
        if let Some(ref metrics) = self.performance_metrics {
            fields.push(("operation_duration_ms", &metrics.operation_duration.as_millis().to_string()));
            if let Some(mem) = metrics.memory_usage_mb {
                fields.push(("memory_usage_mb", &mem.to_string()));
            }
            if let Some(cpu) = metrics.cpu_usage_percent {
                fields.push(("cpu_usage_percent", &cpu.to_string()));
            }
            fields.push(("active_components", &metrics.active_components.to_string()));
        }
        
        // Add additional fields
        for (key, value) in &self.additional_fields {
            fields.push((key, value));
        }
        
        error!(
            error_context = true,
            correlation_id = %self.correlation_id.as_str(),
            component_id = %self.component_id,
            operation = %self.operation,
            timestamp = ?self.timestamp,
            error_message = %error_message,
            performance_metrics = ?self.performance_metrics,
            additional_fields = ?self.additional_fields,
            error_chain = ?self.error_chain,
            recovery_suggestions = ?self.recovery_suggestions,
            "Error occurred in component system"
        );
    }
    
    /// Log warning with context
    pub fn log_warning(&self, warning_message: &str) {
        warn!(
            warning_context = true,
            correlation_id = %self.correlation_id.as_str(),
            component_id = %self.component_id,
            operation = %self.operation,
            warning_message = %warning_message,
            "Warning occurred in component system"
        );
    }
    
    /// Log debug information with context
    pub fn log_debug(&self, debug_message: &str) {
        debug!(
            debug_context = true,
            correlation_id = %self.correlation_id.as_str(),
            component_id = %self.component_id,
            operation = %self.operation,
            debug_message = %debug_message,
            "Debug information in component system"
        );
    }
    
    /// Log info with context
    pub fn log_info(&self, info_message: &str) {
        info!(
            info_context = true,
            correlation_id = %self.correlation_id.as_str(),
            component_id = %self.component_id,
            operation = %self.operation,
            info_message = %info_message,
            "Info event in component system"
        );
    }
}

/// Error context manager for managing correlation and context propagation
#[derive(Debug)]
pub struct ErrorContextManager {
    current_correlation_id: Arc<std::sync::atomic::AtomicUsize>,
    context_cache: Arc<dashmap::DashMap<ErrorCorrelationId, ErrorContext>>,
}

impl ErrorContextManager {
    /// Create a new error context manager
    pub fn new() -> Self {
        Self {
            current_correlation_id: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            context_cache: Arc::new(dashmap::DashMap::new()),
        }
    }
    
    /// Create a new error context for an operation
    pub fn create_context(
        &self,
        component_id: String,
        operation: String,
    ) -> ErrorContext {
        let context = ErrorContext::new(component_id, operation);
        
        // Cache the context for later retrieval
        self.context_cache.insert(
            context.correlation_id.clone(),
            context.clone(),
        );
        
        context
    }
    
    /// Create a child error context with parent correlation
    pub fn create_child_context(
        &self,
        component_id: String,
        operation: String,
        parent_correlation_id: ErrorCorrelationId,
    ) -> ErrorContext {
        let context = ErrorContext::with_parent(component_id, operation, parent_correlation_id);
        
        // Cache the context
        self.context_cache.insert(
            context.correlation_id.clone(),
            context.clone(),
        );
        
        context
    }
    
    /// Retrieve a cached error context
    pub fn get_context(&self, correlation_id: &ErrorCorrelationId) -> Option<ErrorContext> {
        self.context_cache.get(correlation_id).map(|entry| entry.clone())
    }
    
    /// Clean up old contexts (call periodically)
    pub fn cleanup_old_contexts(&self, max_age: Duration) {
        let now = SystemTime::now();
        let to_remove: Vec<ErrorCorrelationId> = self.context_cache
            .iter()
            .filter(|entry| {
                now.duration_since(entry.timestamp()).unwrap_or(Duration::from_secs(0)) > max_age
            })
            .map(|entry| entry.correlation_id().clone())
            .collect();
        
        for correlation_id in to_remove {
            self.context_cache.remove(&correlation_id);
        }
    }
    
    /// Generate a new correlation ID for external tracing correlation
    pub fn generate_correlation_id(&self) -> ErrorCorrelationId {
        ErrorCorrelationId::new()
    }
}

/// Helper functions for common error context patterns
pub mod helpers {
    use super::*;
    
    /// Create error context with common performance metrics
    pub fn create_component_error_context(
        component_id: String,
        operation: String,
        operation_start: Instant,
    ) -> ErrorContext {
        let duration = operation_start.elapsed();
        
        let metrics = ErrorPerformanceMetrics::new(
            component_id.clone(),
            duration,
        );
        
        ErrorContext::new(component_id, operation)
            .with_performance_metrics(metrics)
    }
    
    /// Create error context for validation errors
    pub fn create_validation_error_context(
        component_id: String,
        validation_type: String,
        parent_id: Option<ErrorCorrelationId>,
    ) -> ErrorContext {
        let mut context = if let Some(parent) = parent_id {
            ErrorContext::with_parent(component_id, format!("validation_{}", validation_type), parent)
        } else {
            ErrorContext::new(component_id, format!("validation_{}", validation_type))
        };
        
        context = context.with_recovery_suggestion("Check component configuration and input parameters".to_string());
        context = context.with_recovery_suggestion("Verify component requirements are met".to_string());
        
        context
    }
    
    /// Create error context for lifecycle errors
    pub fn create_lifecycle_error_context(
        component_id: String,
        lifecycle_state: String,
        target_state: Option<String>,
    ) -> ErrorContext {
        let mut context = ErrorContext::new(component_id, format!("lifecycle_{}", lifecycle_state));
        
        if let Some(target) = target_state {
            context = context.with_field("target_state", target);
        }
        
        context = context.with_recovery_suggestion("Check component dependencies are available".to_string());
        context = context.with_recovery_suggestion("Verify system resources are sufficient".to_string());
        
        context
    }
    
    /// Create error context for performance errors
    pub fn create_performance_error_context(
        component_id: String,
        operation: String,
        threshold_exceeded: f64,
        actual_value: f64,
    ) -> ErrorContext {
        let mut context = ErrorContext::new(component_id, format!("performance_{}", operation));
        
        context = context
            .with_field("threshold_exceeded", threshold_exceeded.to_string())
            .with_field("actual_value", actual_value.to_string())
            .with_recovery_suggestion("Consider optimizing component performance".to_string())
            .with_recovery_suggestion("Review resource allocation and usage".to_string());
        
        context
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    
    #[test]
    fn test_error_correlation_id() {
        let id1 = ErrorCorrelationId::new();
        let id2 = ErrorCorrelationId::new();
        
        assert_ne!(id1, id2);
        assert!(id1.as_str().starts_with("err_"));
    }
    
    #[test]
    fn test_error_context_creation() {
        let context = ErrorContext::new("test-component".to_string(), "test-operation".to_string());
        
        assert_eq!(context.component_id, "test-component");
        assert_eq!(context.operation, "test-operation");
        assert!(context.correlation_id.as_str().starts_with("err_"));
    }
    
    #[test]
    fn test_error_context_with_performance_metrics() {
        let duration = Duration::from_millis(100);
        let metrics = ErrorPerformanceMetrics::new("test-component".to_string(), duration)
            .with_memory_usage(50.0)
            .with_cpu_usage_percent(25.0);
        
        let context = ErrorContext::new("test-component".to_string(), "test-operation".to_string())
            .with_performance_metrics(metrics);
        
        assert!(context.performance_metrics.is_some());
        let metrics = context.performance_metrics.unwrap();
        assert_eq!(metrics.memory_usage_mb, Some(50.0));
        assert_eq!(metrics.cpu_usage_percent, Some(25.0));
    }
    
    #[test]
    fn test_error_context_manager() {
        let manager = ErrorContextManager::new();
        
        let context = manager.create_context(
            "test-component".to_string(),
            "test-operation".to_string()
        );
        
        let retrieved = manager.get_context(&context.correlation_id);
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().component_id, "test-component");
    }
    
    #[test]
    fn test_helper_functions() {
        let start = Instant::now();
        std::thread::sleep(Duration::from_millis(10));
        
        let context = helpers::create_component_error_context(
            "test-component".to_string(),
            "test-operation".to_string(),
            start,
        );
        
        assert_eq!(context.component_id, "test-component");
        assert_eq!(context.operation, "test-operation");
        assert!(context.performance_metrics.is_some());
        assert!(context.performance_metrics.unwrap().operation_duration > Duration::from_millis(9));
    }
}