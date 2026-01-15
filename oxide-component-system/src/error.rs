//! Oxide Component System - Core Error Types
//! 
//! This module defines all error types used throughout the component system,
//! providing comprehensive error handling and debugging capabilities with
//! tracing integration and structured logging.

use std::fmt;
use std::time::{Duration, Instant};
use thiserror::Error;
use tracing::{debug, error, info, warn};
use serde::{Deserialize, Serialize};

pub mod context;
pub use context::*;

/// Main error type for the Oxide Component System with enhanced context tracking
#[derive(Error, Debug)]
pub enum OxideError {
    #[error("Component {component_id} already exists")]
    ComponentExists { 
        component_id: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component {component_id} not found")]
    ComponentNotFound { 
        component_id: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component validation failed: {message}")]
    Validation { 
        message: String,
        context: Option<ErrorContext>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component loading failed: {message}")]
    Loading { 
        message: String,
        context: Option<ErrorContext>,
        duration: Option<Duration>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component execution failed: {message}")]
    Execution { 
        message: String,
        context: Option<ErrorContext>,
        operation_duration: Option<Duration>,
        performance_metrics: Option<ErrorPerformanceMetrics>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Security violation: {message}")]
    Security { 
        message: String,
        context: Option<ErrorContext>,
        severity: SecuritySeverity,
        violation_type: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Performance constraint violation: {message}")]
    Performance { 
        message: String,
        context: Option<ErrorContext>,
        threshold_exceeded: Option<f64>,
        actual_value: Option<f64>,
        constraint_type: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Serialization error: {message}")]
    Serialization { 
        message: String,
        context: Option<ErrorContext>,
        data_type: Option<String>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Deserialization error: {message}")]
    Deserialization { 
        message: String,
        context: Option<ErrorContext>,
        data_type: Option<String>,
        source_format: Option<String>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Configuration error: {message}")]
    Configuration { 
        message: String,
        context: Option<ErrorContext>,
        config_path: Option<String>,
        parameter_name: Option<String>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Resource limit exceeded: {resource_type} (limit: {limit})")]
    ResourceLimitExceeded { 
        resource_type: String,
        limit: usize,
        context: Option<ErrorContext>,
        current_usage: Option<usize>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Dependency resolution failed for component {component_id}: {message}")]
    DependencyResolution { 
        component_id: String,
        message: String,
        context: Option<ErrorContext>,
        missing_dependencies: Vec<String>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("IO error: {message}")]
    Io { 
        message: String,
        context: Option<ErrorContext>,
        io_error_kind: Option<std::io::ErrorKind>,
        file_path: Option<String>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Invalid component specification: {message}")]
    InvalidSpecification { 
        message: String,
        context: Option<ErrorContext>,
        specification_type: Option<String>,
        validation_errors: Vec<String>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component interface mismatch: expected {expected}, found {found}")]
    InterfaceMismatch { 
        expected: String,
        found: String,
        context: Option<ErrorContext>,
        interface_type: Option<String>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Capability requirement not met: {capability}")]
    CapabilityNotMet { 
        capability: String,
        context: Option<ErrorContext>,
        available_capabilities: Vec<String>,
        required_capabilities: Vec<String>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Performance regression detected: {component_id} exceeds target by {variance}%")]
    PerformanceRegression { 
        component_id: String,
        variance: f64,
        context: Option<ErrorContext>,
        target_value: Option<f64>,
        actual_value: Option<f64>,
        regression_threshold: Option<f64>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component lifecycle error: {message}")]
    Lifecycle { 
        message: String,
        context: Option<ErrorContext>,
        current_state: Option<String>,
        target_state: Option<String>,
        transition_type: Option<String>,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
}

/// Security severity levels for security-related errors
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecuritySeverity {
    Low,
    Medium,
    High,
    Critical,
}

impl fmt::Display for SecuritySeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SecuritySeverity::Low => write!(f, "Low"),
            SecuritySeverity::Medium => write!(f, "Medium"),
            SecuritySeverity::High => write!(f, "High"),
            SecuritySeverity::Critical => write!(f, "Critical"),
        }
    }
}

impl OxideError {
    /// Create a new validation error with optional context
    pub fn validation<T: fmt::Display>(message: T) -> Self {
        Self::Validation {
            message: message.to_string(),
            context: None,
            source: None,
        }
    }
    
    /// Create a new validation error with error context
    pub fn validation_with_context<T: fmt::Display>(message: T, context: ErrorContext) -> Self {
        Self::Validation {
            message: message.to_string(),
            context: Some(context),
            source: None,
        }
    }
    
    /// Create a new component not found error
    pub fn not_found<T: fmt::Display>(component_id: T) -> Self {
        Self::ComponentNotFound {
            component_id: component_id.to_string(),
            source: None,
        }
    }
    
    /// Create a new component exists error
    pub fn exists<T: fmt::Display>(component_id: T) -> Self {
        Self::ComponentExists {
            component_id: component_id.to_string(),
            source: None,
        }
    }
    
    /// Create a new loading error with duration tracking
    pub fn loading<T: fmt::Display>(message: T) -> Self {
        Self::Loading {
            message: message.to_string(),
            context: None,
            duration: None,
            source: None,
        }
    }
    
    /// Create a new loading error with context and timing
    pub fn loading_with_timing<T: fmt::Display>(message: T, duration: Duration, context: ErrorContext) -> Self {
        Self::Loading {
            message: message.to_string(),
            context: Some(context),
            duration: Some(duration),
            source: None,
        }
    }
    
    /// Create a new execution error
    pub fn execution<T: fmt::Display>(message: T) -> Self {
        Self::Execution {
            message: message.to_string(),
            context: None,
            operation_duration: None,
            performance_metrics: None,
            source: None,
        }
    }
    
    /// Create a new execution error with performance context
    pub fn execution_with_metrics<T: fmt::Display>(
        message: T,
        operation_duration: Duration,
        performance_metrics: ErrorPerformanceMetrics,
        context: ErrorContext,
    ) -> Self {
        Self::Execution {
            message: message.to_string(),
            context: Some(context),
            operation_duration: Some(operation_duration),
            performance_metrics: Some(performance_metrics),
            source: None,
        }
    }
    
    /// Create a new security error with severity
    pub fn security<T: fmt::Display>(message: T, severity: SecuritySeverity) -> Self {
        Self::Security {
            message: message.to_string(),
            context: None,
            severity,
            violation_type: "unknown".to_string(),
            source: None,
        }
    }
    
    /// Create a new security error with full context
    pub fn security_with_context<T: fmt::Display>(
        message: T,
        severity: SecuritySeverity,
        violation_type: String,
        context: ErrorContext,
    ) -> Self {
        Self::Security {
            message: message.to_string(),
            context: Some(context),
            severity,
            violation_type,
            source: None,
        }
    }
    
    /// Create a new performance error
    pub fn performance<T: fmt::Display>(message: T) -> Self {
        Self::Performance {
            message: message.to_string(),
            context: None,
            threshold_exceeded: None,
            actual_value: None,
            constraint_type: "unknown".to_string(),
            source: None,
        }
    }
    
    /// Create a new performance error with metrics
    pub fn performance_with_metrics<T: fmt::Display>(
        message: T,
        threshold_exceeded: f64,
        actual_value: f64,
        constraint_type: String,
        context: ErrorContext,
    ) -> Self {
        Self::Performance {
            message: message.to_string(),
            context: Some(context),
            threshold_exceeded: Some(threshold_exceeded),
            actual_value: Some(actual_value),
            constraint_type,
            source: None,
        }
    }
    
    /// Create a new serialization error
    pub fn serialization<T: fmt::Display>(message: T) -> Self {
        Self::Serialization {
            message: message.to_string(),
            context: None,
            data_type: None,
            source: None,
        }
    }
    
    /// Create a new serialization error with type information
    pub fn serialization_with_type<T: fmt::Display>(message: T, data_type: String) -> Self {
        Self::Serialization {
            message: message.to_string(),
            context: None,
            data_type: Some(data_type),
            source: None,
        }
    }
    
    /// Create a new deserialization error
    pub fn deserialization<T: fmt::Display>(message: T) -> Self {
        Self::Deserialization {
            message: message.to_string(),
            context: None,
            data_type: None,
            source_format: None,
            source: None,
        }
    }
    
    /// Create a new deserialization error with format information
    pub fn deserialization_with_format<T: fmt::Display>(message: T, source_format: String) -> Self {
        Self::Deserialization {
            message: message.to_string(),
            context: None,
            data_type: None,
            source_format: Some(source_format),
            source: None,
        }
    }
    
    /// Create a new configuration error
    pub fn configuration<T: fmt::Display>(message: T) -> Self {
        Self::Configuration {
            message: message.to_string(),
            context: None,
            config_path: None,
            parameter_name: None,
            source: None,
        }
    }
    
    /// Create a new configuration error with path information
    pub fn configuration_with_path<T: fmt::Display>(message: T, config_path: String) -> Self {
        Self::Configuration {
            message: message.to_string(),
            context: None,
            config_path: Some(config_path),
            parameter_name: None,
            source: None,
        }
    }
    
    /// Create a new IO error
    pub fn io<T: fmt::Display>(message: T) -> Self {
        Self::Io {
            message: message.to_string(),
            context: None,
            io_error_kind: None,
            file_path: None,
            source: None,
        }
    }
    
    /// Create a new IO error with kind and path
    pub fn io_with_details<T: fmt::Display>(message: T, kind: std::io::ErrorKind, file_path: String) -> Self {
        Self::Io {
            message: message.to_string(),
            context: None,
            io_error_kind: Some(kind),
            file_path: Some(file_path),
            source: None,
        }
    }
    
    /// Create a new invalid specification error
    pub fn invalid_specification<T: fmt::Display>(message: T) -> Self {
        Self::InvalidSpecification {
            message: message.to_string(),
            context: None,
            specification_type: None,
            validation_errors: Vec::new(),
            source: None,
        }
    }
    
    /// Create a new interface mismatch error
    pub fn interface_mismatch<T: fmt::Display>(expected: T, found: T) -> Self {
        Self::InterfaceMismatch {
            expected: expected.to_string(),
            found: found.to_string(),
            context: None,
            interface_type: None,
            source: None,
        }
    }
    
    /// Create a new capability not met error
    pub fn capability_not_met<T: fmt::Display>(capability: T) -> Self {
        Self::CapabilityNotMet {
            capability: capability.to_string(),
            context: None,
            available_capabilities: Vec::new(),
            required_capabilities: Vec::new(),
            source: None,
        }
    }
    
    /// Create a new performance regression error
    pub fn performance_regression<T: fmt::Display>(component_id: T, variance: f64) -> Self {
        Self::PerformanceRegression {
            component_id: component_id.to_string(),
            variance,
            context: None,
            target_value: None,
            actual_value: None,
            regression_threshold: None,
            source: None,
        }
    }
    
    /// Create a new lifecycle error
    pub fn lifecycle<T: fmt::Display>(message: T) -> Self {
        Self::Lifecycle {
            message: message.to_string(),
            context: None,
            current_state: None,
            target_state: None,
            transition_type: None,
            source: None,
        }
    }
    
    /// Log the error with structured tracing
    pub fn log(&self) {
        match self {
            OxideError::ComponentExists { component_id, .. } => {
                error!(component_exists = true, component_id = %component_id, "Component already exists");
            }
            OxideError::ComponentNotFound { component_id, .. } => {
                error!(component_not_found = true, component_id = %component_id, "Component not found");
            }
            OxideError::Validation { message, context, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(validation_error = true, message = %message, "Validation error");
                }
            }
            OxideError::Loading { message, context, duration, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(loading_error = true, message = %message, operation_duration_ms = ?duration, "Loading error");
                }
            }
            OxideError::Execution { message, context, operation_duration, performance_metrics, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(execution_error = true, message = %message, operation_duration_ms = ?operation_duration, performance_metrics = ?performance_metrics, "Execution error");
                }
            }
            OxideError::Security { message, context, severity, violation_type, .. } => {
                let level = match severity {
                    SecuritySeverity::Low => tracing::Level::WARN,
                    SecuritySeverity::Medium => tracing::Level::ERROR,
                    SecuritySeverity::High => tracing::Level::ERROR,
                    SecuritySeverity::Critical => tracing::Level::ERROR,
                };
                
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    tracing::event!(level, security_violation = true, message = %message, severity = ?severity, violation_type = %violation_type, "Security violation");
                }
            }
            OxideError::Performance { message, context, threshold_exceeded, actual_value, constraint_type, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(performance_error = true, message = %message, threshold_exceeded = ?threshold_exceeded, actual_value = ?actual_value, constraint_type = %constraint_type, "Performance constraint violation");
                }
            }
            OxideError::Serialization { message, context, data_type, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(serialization_error = true, message = %message, data_type = ?data_type, "Serialization error");
                }
            }
            OxideError::Deserialization { message, context, data_type, source_format, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(deserialization_error = true, message = %message, data_type = ?data_type, source_format = ?source_format, "Deserialization error");
                }
            }
            OxideError::Configuration { message, context, config_path, parameter_name, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(configuration_error = true, message = %message, config_path = ?config_path, parameter_name = ?parameter_name, "Configuration error");
                }
            }
            OxideError::ResourceLimitExceeded { resource_type, limit, context, current_usage, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(&format!("Resource limit exceeded for {} (limit: {}, current: {:?})", resource_type, limit, current_usage));
                } else {
                    error!(resource_limit_exceeded = true, resource_type = %resource_type, limit = %limit, current_usage = ?current_usage, "Resource limit exceeded");
                }
            }
            OxideError::DependencyResolution { component_id, message, context, missing_dependencies, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(dependency_resolution_error = true, component_id = %component_id, message = %message, missing_dependencies = ?missing_dependencies, "Dependency resolution failed");
                }
            }
            OxideError::Io { message, context, io_error_kind, file_path, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(io_error = true, message = %message, io_error_kind = ?io_error_kind, file_path = ?file_path, "IO error");
                }
            }
            OxideError::InvalidSpecification { message, context, specification_type, validation_errors, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(invalid_specification = true, message = %message, specification_type = ?specification_type, validation_errors = ?validation_errors, "Invalid component specification");
                }
            }
            OxideError::InterfaceMismatch { expected, found, context, interface_type, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(&format!("Interface mismatch: expected {}, found {}", expected, found));
                } else {
                    error!(interface_mismatch = true, expected = %expected, found = %found, interface_type = ?interface_type, "Component interface mismatch");
                }
            }
            OxideError::CapabilityNotMet { capability, context, available_capabilities, required_capabilities, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(&format!("Capability requirement not met: {}", capability));
                } else {
                    error!(capability_not_met = true, capability = %capability, available_capabilities = ?available_capabilities, required_capabilities = ?required_capabilities, "Capability requirement not met");
                }
            }
            OxideError::PerformanceRegression { component_id, variance, context, target_value, actual_value, regression_threshold, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(&format!("Performance regression detected: {} exceeds target by {}%", component_id, variance));
                } else {
                    error!(performance_regression = true, component_id = %component_id, variance = %variance, target_value = ?target_value, actual_value = ?actual_value, regression_threshold = ?regression_threshold, "Performance regression detected");
                }
            }
            OxideError::Lifecycle { message, context, current_state, target_state, transition_type, .. } => {
                if let Some(ref ctx) = context {
                    ctx.log_error(message);
                } else {
                    error!(lifecycle_error = true, message = %message, current_state = ?current_state, target_state = ?target_state, transition_type = ?transition_type, "Component lifecycle error");
                }
            }
        }
    }
    
    /// Get the error severity level for monitoring
    pub fn severity_level(&self) -> tracing::Level {
        match self {
            OxideError::ComponentExists { .. } | OxideError::ComponentNotFound { .. } => tracing::Level::WARN,
            OxideError::Validation { .. } | OxideError::Loading { .. } | OxideError::Execution { .. } => tracing::Level::ERROR,
            OxideError::Security { severity, .. } => match severity {
                SecuritySeverity::Low => tracing::Level::WARN,
                SecuritySeverity::Medium | SecuritySeverity::High | SecuritySeverity::Critical => tracing::Level::ERROR,
            },
            OxideError::Performance { .. } | OxideError::PerformanceRegression { .. } => tracing::Level::WARN,
            OxideError::Serialization { .. } | OxideError::Deserialization { .. } => tracing::Level::ERROR,
            OxideError::Configuration { .. } | OxideError::Io { .. } | OxideError::InvalidSpecification { .. } => tracing::Level::ERROR,
            OxideError::InterfaceMismatch { .. } | OxideError::CapabilityNotMet { .. } => tracing::Level::WARN,
            OxideError::ResourceLimitExceeded { .. } | OxideError::DependencyResolution { .. } => tracing::Level::ERROR,
            OxideError::Lifecycle { .. } => tracing::Level::ERROR,
        }
    }
    
    /// Get error category for filtering and monitoring
    pub fn category(&self) -> &'static str {
        match self {
            OxideError::ComponentExists { .. } | OxideError::ComponentNotFound { .. } => "component",
            OxideError::Validation { .. } | OxideError::Loading { .. } | OxideError::Execution { .. } => "operation",
            OxideError::Security { .. } => "security",
            OxideError::Performance { .. } | OxideError::PerformanceRegression { .. } => "performance",
            OxideError::Serialization { .. } | OxideError::Deserialization { .. } => "serialization",
            OxideError::Configuration { .. } => "configuration",
            OxideError::Io { .. } => "io",
            OxideError::InvalidSpecification { .. } | OxideError::InterfaceMismatch { .. } | OxideError::CapabilityNotMet { .. } => "specification",
            OxideError::ResourceLimitExceeded { .. } | OxideError::DependencyResolution { .. } => "resource",
            OxideError::Lifecycle { .. } => "lifecycle",
        }
    }
    
    /// Check if error should trigger alerting
    pub fn should_alert(&self) -> bool {
        match self {
            OxideError::Security { severity: SecuritySeverity::High | SecuritySeverity::Critical, .. } => true,
            OxideError::PerformanceRegression { .. } => true,
            OxideError::ResourceLimitExceeded { .. } => true,
            OxideError::Lifecycle { .. } => true,
            _ => false,
        }
    }
    
    /// Add a source error to the error chain
    pub fn with_source(mut self, source: Box<dyn std::error::Error + Send + Sync>) -> Self {
        match &mut self {
            OxideError::ComponentExists { source: src, .. } => *src = Some(source),
            OxideError::ComponentNotFound { source: src, .. } => *src = Some(source),
            OxideError::Validation { source: src, .. } => *src = Some(source),
            OxideError::Loading { source: src, .. } => *src = Some(source),
            OxideError::Execution { source: src, .. } => *src = Some(source),
            OxideError::Security { source: src, .. } => *src = Some(source),
            OxideError::Performance { source: src, .. } => *src = Some(source),
            OxideError::Serialization { source: src, .. } => *src = Some(source),
            OxideError::Deserialization { source: src, .. } => *src = Some(source),
            OxideError::Configuration { source: src, .. } => *src = Some(source),
            OxideError::ResourceLimitExceeded { source: src, .. } => *src = Some(source),
            OxideError::DependencyResolution { source: src, .. } => *src = Some(source),
            OxideError::Io { source: src, .. } => *src = Some(source),
            OxideError::InvalidSpecification { source: src, .. } => *src = Some(source),
            OxideError::InterfaceMismatch { source: src, .. } => *src = Some(source),
            OxideError::CapabilityNotMet { source: src, .. } => *src = Some(source),
            OxideError::PerformanceRegression { source: src, .. } => *src = Some(source),
            OxideError::Lifecycle { source: src, .. } => *src = Some(source),
        }
        self
    }
}

/// Result type for component operations
pub type OxideResult<T> = Result<T, OxideError>;

/// Validation result type
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

impl ValidationResult {
    /// Create a valid validation result with no warnings or errors
    pub fn valid() -> Self {
        Self {
            is_valid: true,
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }
    
    /// Create an invalid validation result with errors
    pub fn invalid(errors: Vec<String>) -> Self {
        Self {
            is_valid: false,
            warnings: Vec::new(),
            errors,
        }
    }
    
    /// Add a warning to the validation result
    pub fn with_warning<T: Into<String>>(mut self, warning: T) -> Self {
        self.warnings.push(warning.into());
        self
    }
    
    /// Add an error to the validation result
    pub fn with_error<T: Into<String>>(mut self, error: T) -> Self {
        self.errors.push(error.into());
        self.is_valid = false;
        self
    }
    
    /// Check if the validation result has any warnings
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }
    
    /// Check if the validation result has any errors
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_validation_result_valid() {
        let result = ValidationResult::valid();
        assert!(result.is_valid);
        assert!(!result.has_warnings());
        assert!(!result.has_errors());
    }
    
    #[test]
    fn test_validation_result_invalid() {
        let result = ValidationResult::invalid(vec!["error1".to_string()]);
        assert!(!result.is_valid);
        assert!(!result.has_warnings());
        assert!(result.has_errors());
    }
    
    #[test]
    fn test_validation_result_with_warning() {
        let result = ValidationResult::valid().with_warning("test warning");
        assert!(result.is_valid);
        assert!(result.has_warnings());
        assert!(!result.has_errors());
    }
    
    #[test]
    fn test_validation_result_with_error() {
        let result = ValidationResult::valid().with_error("test error");
        assert!(!result.is_valid);
        assert!(!result.has_warnings());
        assert!(result.has_errors());
    }
    
    #[test]
    fn test_oxide_error_creation() {
        let error = OxideError::validation("test validation error");
        assert!(matches!(error, OxideError::Validation { .. }));
        
        let error = OxideError::not_found("test-component");
        assert!(matches!(error, OxideError::ComponentNotFound { .. }));
    }
}