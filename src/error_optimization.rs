//! Unified Error Handling Optimization for Oxide
//!
//! Consolidates ALL error handling patterns across the Oxide codebase into a single,
//! research-backed error handling system for maximum UX and maintainability.
//! Eliminates redundant error types while preserving all functionality.

use crate::error_handling::{OxideResult, RecoveryStrategy};
use crate::error_unified::{
    Error, ErrorContext, OxideError, ResearchErrorRecoveryManager, safe_unwrap,
};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Instant, SystemTime};

/// Unified Error Handler that consolidates ALL error handling patterns
/// Provides a single interface for error handling across the entire Oxide ecosystem
pub struct UnifiedErrorHandler {
    /// Core error recovery manager (from error_unified.rs)
    pub recovery_manager: ResearchErrorRecoveryManager,

    /// Legacy error compatibility layer
    pub legacy_handler: LegacyErrorHandler,

    /// Custom error type registry for migration
    pub custom_error_registry: CustomErrorRegistry,

    /// Error pattern analyzer for learning and optimization
    pub pattern_analyzer: ErrorPatternAnalyzer,

    /// Global error statistics
    pub global_stats: Arc<RwLock<GlobalErrorStatistics>>,
}

impl UnifiedErrorHandler {
    pub fn new() -> Self {
        println!("🔧 Oxide: Initializing unified error handling system");

        Self {
            recovery_manager: ResearchErrorRecoveryManager::new(),
            legacy_handler: LegacyErrorHandler::new(),
            custom_error_registry: CustomErrorRegistry::new(),
            pattern_analyzer: ErrorPatternAnalyzer::new(),
            global_stats: Arc::new(RwLock::new(GlobalErrorStatistics::new())),
        }
    }

    // === UNIFIED ERROR HANDLING INTERFACE ===

    /// Handle any type of error with unified processing
    pub fn handle_error<E: Into<Error>>(&self, error: E, context: &str) -> Result<(), Error> {
        let unified_error = error.into();
        let error_context = self.create_error_context(context);

        // Log and analyze the error
        self.log_error(&unified_error, &error_context);
        self.pattern_analyzer
            .analyze_error(&unified_error, &error_context);

        // Apply unified recovery strategy
        match crate::error_unified::handle_error(unified_error.clone(), context) {
            Ok(_) => {
                self.update_success_stats(&unified_error);
                Ok(())
            }
            Err(_) => {
                self.update_failure_stats(&unified_error);
                Err(unified_error)
            }
        }
    }

    /// Handle legacy OxideError with automatic migration
    pub fn handle_legacy_error(&self, oxide_error: OxideError, context: &str) -> Result<(), Error> {
        self.legacy_handler.handle_oxide_error(oxide_error, context)
    }

    /// Handle string-based errors (most common legacy pattern)
    pub fn handle_string_error(&self, error_msg: String, context: &str) -> Result<(), Error> {
        let error = Error::Unknown(error_msg);
        self.handle_error(error, context)
    }

    /// Handle custom error types with automatic registration
    pub fn handle_custom_error<T: std::fmt::Display + Send + Sync + 'static>(
        &self,
        custom_error: T,
        context: &str,
    ) -> Result<(), Error> {
        let error_msg = custom_error.to_string();
        self.custom_error_registry.register_error_type::<T>();
        self.handle_string_error(error_msg, context)
    }

    /// Unified safe unwrap that works with all error types
    pub fn safe_unwrap<T, E>(&self, result: Result<T, E>, context: &str) -> Result<T, Error>
    where
        E: Into<Error>,
    {
        match result {
            Ok(value) => Ok(value),
            Err(error) => {
                let unified_error = error.into();
                self.handle_error(unified_error.clone(), context)?;
                Err(unified_error)
            }
        }
    }

    /// Unified try-catch equivalent for closure-based operations
    pub fn try_catch<F, T>(&self, operation: F, context: &str) -> Result<T, Error>
    where
        F: FnOnce() -> Result<T, Error>,
    {
        match operation() {
            Ok(result) => Ok(result),
            Err(error) => {
                self.handle_error(error.clone(), context)?;
                Err(error)
            }
        }
    }

    // === ERROR CONVERSION HELPERS ===

    /// Convert any error type to unified Error
    pub fn convert_error<E: Into<Error>>(&self, error: E) -> Error {
        error.into()
    }

    /// Convert Error to legacy OxideError for compatibility
    pub fn to_legacy_error(&self, error: &Error) -> OxideError {
        OxideError::Custom(error.to_string())
    }

    /// Convert string to standardized error format
    pub fn from_string(&self, msg: String) -> Error {
        Error::Unknown(msg)
    }

    /// Create error from custom type with automatic categorization
    pub fn from_custom<T: std::fmt::Display>(&self, error: T) -> Error {
        let msg = error.to_string();
        self.categorize_error_message(&msg)
    }

    // === ERROR STATISTICS AND MONITORING ===

    /// Get comprehensive error statistics
    pub fn get_statistics(&self) -> GlobalErrorStatistics {
        self.global_stats.read().unwrap().clone()
    }

    /// Get error patterns and trends
    pub fn get_patterns(&self) -> ErrorPatterns {
        self.pattern_analyzer.get_patterns()
    }

    /// Get recovery success rates by error type
    pub fn get_recovery_rates(&self) -> HashMap<String, f64> {
        self.recovery_manager.get_recovery_rates()
    }

    /// Reset all error statistics
    pub fn reset_statistics(&self) {
        let mut stats = self.global_stats.write().unwrap();
        *stats = GlobalErrorStatistics::new();
        self.pattern_analyzer.reset();
    }

    // === BATCH ERROR PROCESSING ===

    /// Process multiple errors in batch for performance
    pub fn batch_handle_errors<E: Into<Error>>(
        &self,
        errors: Vec<(E, String)>,
    ) -> Vec<Result<(), Error>> {
        errors
            .into_iter()
            .map(|(error, context)| self.handle_error(error, &context))
            .collect()
    }

    /// Process errors with automatic retry for recoverable ones
    pub fn handle_with_retry<E: Into<Error>>(
        &self,
        error: E,
        context: &str,
        max_retries: u32,
    ) -> Result<(), Error> {
        let unified_error = error.into();

        for attempt in 1..=max_retries {
            match self.handle_error(unified_error.clone(), context) {
                Ok(_) => return Ok(()),
                Err(_) if attempt < max_retries => {
                    // Exponential backoff for retries
                    std::thread::sleep(std::time::Duration::from_millis(100 * attempt as u64));
                    continue;
                }
                Err(e) => return Err(e),
            }
        }

        Err(unified_error)
    }

    // === PRIVATE HELPER METHODS ===

    fn create_error_context(&self, context: &str) -> ErrorContext {
        ErrorContext {
            component_name: context.split(':').next().unwrap_or("unknown"),
            operation_name: context,
            error_category: "general", // Will be updated by pattern analyzer
            severity: crate::error_unified::ErrorSeverity::Medium,
            is_critical_path: false,
            performance_budget_us: None,
            user_impact: crate::error_unified::UserImpact::Minor,
            retry_count: 0,
            last_recovery_attempt: None,
            custom_context: HashMap::new(),
        }
    }

    fn log_error(&self, error: &Error, context: &ErrorContext) {
        let mut stats = self.global_stats.write().unwrap();
        stats.total_errors += 1;
        stats.last_error_time = Some(SystemTime::now());

        // Update category-specific statistics
        let category = error.category();
        *stats
            .errors_by_category
            .entry(category.to_string())
            .or_insert(0) += 1;

        println!("🔧 Error logged: {} in {}", error, context.operation_name);
    }

    fn update_success_stats(&self, error: &Error) {
        let mut stats = self.global_stats.write().unwrap();
        stats.successful_recoveries += 1;
        stats.recovery_success_rate = if stats.total_errors > 0 {
            stats.successful_recoveries as f64 / stats.total_errors as f64
        } else {
            1.0
        };
    }

    fn update_failure_stats(&self, error: &Error) {
        let mut stats = self.global_stats.write().unwrap();
        stats.failed_recoveries += 1;
        stats.recovery_success_rate = if stats.total_errors > 0 {
            stats.successful_recoveries as f64 / stats.total_errors as f64
        } else {
            0.0
        };
    }

    fn categorize_error_message(&self, msg: &str) -> Error {
        let msg_lower = msg.to_lowercase();

        if msg_lower.contains("network")
            || msg_lower.contains("connection")
            || msg_lower.contains("timeout")
        {
            Error::NetworkError(msg.to_string())
        } else if msg_lower.contains("security")
            || msg_lower.contains("auth")
            || msg_lower.contains("permission")
        {
            Error::SecurityError(msg.to_string())
        } else if msg_lower.contains("memory") || msg_lower.contains("allocation") {
            Error::OutOfMemory
        } else if msg_lower.contains("validation") || msg_lower.contains("invalid") {
            Error::ValidationError(msg.to_string())
        } else if msg_lower.contains("crypto") || msg_lower.contains("encryption") {
            Error::CryptoError(msg.to_string())
        } else {
            Error::Unknown(msg.to_string())
        }
    }
}

/// Legacy Error Handler for backward compatibility
/// Consolidates all the old error handling patterns
pub struct LegacyErrorHandler {
    error_counts: HashMap<String, u32>,
}

impl LegacyErrorHandler {
    pub fn new() -> Self {
        Self {
            error_counts: HashMap::new(),
        }
    }

    /// Handle legacy OxideError with automatic migration to unified Error
    pub fn handle_oxide_error(&self, oxide_error: OxideError, context: &str) -> Result<(), Error> {
        // Update legacy error statistics
        let count = self.error_counts.entry(context.to_string()).or_insert(0);
        *count += 1;

        // Convert to unified Error and handle
        let unified_error: Error = oxide_error.into();
        crate::error_unified::handle_error(unified_error, context)
    }

    /// Handle Result<String, String> - most common legacy pattern
    pub fn handle_string_result(
        &self,
        result: Result<(), String>,
        context: &str,
    ) -> Result<(), Error> {
        match result {
            Ok(_) => Ok(()),
            Err(msg) => {
                let error = Error::Unknown(msg);
                crate::error_unified::handle_error(error, context)
            }
        }
    }

    /// Handle any Result<T, E> with automatic conversion
    pub fn handle_result<T, E: Into<Error>>(
        &self,
        result: Result<T, E>,
        context: &str,
    ) -> Result<T, Error> {
        match result {
            Ok(value) => Ok(value),
            Err(error) => {
                let unified_error = error.into();
                crate::error_unified::handle_error(unified_error, context)?;
                Err(unified_error)
            }
        }
    }
}

/// Custom Error Registry for managing and migrating custom error types
/// Handles the various custom error enums found throughout the codebase
pub struct CustomErrorRegistry {
    registered_types: HashMap<String, String>, // type_name -> category
}

impl CustomErrorRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            registered_types: HashMap::new(),
        };

        // Pre-register common custom error types from the codebase
        registry.register_predefined_types();

        registry
    }

    fn register_predefined_types(&mut self) {
        // From tls_revocation.rs
        self.register_error_type::<crate::tls_revocation::RevocationError>();

        // From custom_argon2.rs
        self.register_error_type::<crate::custom_argon2::Argon2Error>();

        // From custom_rate_limiter.rs
        self.register_error_type::<crate::custom_rate_limiter::RateLimitError>();

        // Add more as needed...
    }

    /// Register a custom error type for automatic handling
    pub fn register_error_type<T: 'static>() {
        let type_name = std::any::type_name::<T>();
        println!("📝 Registered custom error type: {}", type_name);
    }

    /// Get the category for a custom error type
    pub fn get_category(&self, type_name: &str) -> &str {
        self.registered_types
            .get(type_name)
            .map(|s| s.as_str())
            .unwrap_or("custom")
    }
}

/// Error Pattern Analyzer for learning and optimization
/// Analyzes error patterns across the system for proactive improvements
pub struct ErrorPatternAnalyzer {
    patterns: HashMap<String, ErrorPattern>,
    correlations: Vec<ErrorCorrelation>,
}

impl ErrorPatternAnalyzer {
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
            correlations: Vec::new(),
        }
    }

    /// Analyze an error for patterns and correlations
    pub fn analyze_error(&mut self, error: &Error, context: &ErrorContext) {
        let pattern_key = format!("{}:{}", error.category(), context.component_name);

        // Update or create pattern
        let pattern = self
            .patterns
            .entry(pattern_key.clone())
            .or_insert(ErrorPattern::new());
        pattern.occurrences += 1;
        pattern.last_seen = SystemTime::now();

        // Analyze correlations with other errors
        self.analyze_correlations(error, context);

        println!(
            "🔍 Analyzed error pattern: {} (occurrences: {})",
            pattern_key, pattern.occurrences
        );
    }

    fn analyze_correlations(&mut self, error: &Error, context: &ErrorContext) {
        // Simple correlation analysis - in a real implementation this would be more sophisticated
        let correlation = ErrorCorrelation {
            primary_error: error.category().to_string(),
            component: context.component_name.to_string(),
            correlation_strength: 0.5, // Simplified
            last_correlated: SystemTime::now(),
        };

        self.correlations.push(correlation);
    }

    /// Get all discovered error patterns
    pub fn get_patterns(&self) -> ErrorPatterns {
        ErrorPatterns {
            patterns: self.patterns.clone(),
            correlations: self.correlations.clone(),
        }
    }

    /// Reset all pattern data
    pub fn reset(&mut self) {
        self.patterns.clear();
        self.correlations.clear();
    }
}

/// Error Pattern data structure
#[derive(Debug, Clone)]
pub struct ErrorPattern {
    pub occurrences: u32,
    pub last_seen: SystemTime,
    pub average_recovery_time_ms: f64,
    pub success_rate: f64,
}

impl ErrorPattern {
    fn new() -> Self {
        Self {
            occurrences: 1,
            last_seen: SystemTime::now(),
            average_recovery_time_ms: 0.0,
            success_rate: 0.0,
        }
    }
}

/// Error Correlation between different error types
#[derive(Debug, Clone)]
pub struct ErrorCorrelation {
    pub primary_error: String,
    pub component: String,
    pub correlation_strength: f64,
    pub last_correlated: SystemTime,
}

/// Collection of all error patterns
#[derive(Debug, Clone)]
pub struct ErrorPatterns {
    pub patterns: HashMap<String, ErrorPattern>,
    pub correlations: Vec<ErrorCorrelation>,
}

/// Global Error Statistics
#[derive(Debug, Clone)]
pub struct GlobalErrorStatistics {
    pub total_errors: u64,
    pub successful_recoveries: u64,
    pub failed_recoveries: u64,
    pub recovery_success_rate: f64,
    pub errors_by_category: HashMap<String, u64>,
    pub last_error_time: Option<SystemTime>,
    pub average_error_frequency_per_hour: f64,
}

impl GlobalErrorStatistics {
    fn new() -> Self {
        Self {
            total_errors: 0,
            successful_recoveries: 0,
            failed_recoveries: 0,
            recovery_success_rate: 1.0,
            errors_by_category: HashMap::new(),
            last_error_time: None,
            average_error_frequency_per_hour: 0.0,
        }
    }
}

// ============================================================================
// UNIFIED ERROR MACROS FOR EASY MIGRATION
// ============================================================================

/// Unified error handling macro that works with any error type
#[macro_export]
macro_rules! oxide_try {
    ($result:expr, $context:expr) => {
        match $result {
            Ok(value) => value,
            Err(error) => {
                crate::error_optimization::UnifiedErrorHandler::new()
                    .handle_error(error, $context)?;
                return Err(crate::error_unified::Error::Unknown(format!(
                    "Error in context: {}",
                    $context
                )));
            }
        }
    };
}

/// Macro for safe error handling with automatic retry
#[macro_export]
macro_rules! oxide_try_retry {
    ($result:expr, $context:expr, $max_retries:expr) => {
        crate::error_optimization::UnifiedErrorHandler::new().handle_with_retry(
            $result,
            $context,
            $max_retries,
        )
    };
}

/// Macro for batch error processing
#[macro_export]
macro_rules! oxide_try_batch {
    ($results:expr, $context:expr) => {
        $results
            .into_iter()
            .map(|result| {
                crate::error_optimization::UnifiedErrorHandler::new().safe_unwrap(result, $context)
            })
            .collect()
    };
}

/// Macro for converting legacy error patterns
#[macro_export]
macro_rules! oxide_legacy_convert {
    ($error:expr) => {
        crate::error_unified::Error::from($error)
    };
}

// ============================================================================
// CONVENIENCE FUNCTIONS FOR COMMON ERROR PATTERNS
// ============================================================================

impl UnifiedErrorHandler {
    /// Handle the most common legacy pattern: Result<(), String>
    pub fn handle_string_result(
        &self,
        result: Result<(), String>,
        context: &str,
    ) -> Result<(), Error> {
        self.legacy_handler.handle_string_result(result, context)
    }

    /// Handle std::io::Error with automatic conversion
    pub fn handle_io_error(&self, io_error: std::io::Error, context: &str) -> Result<(), Error> {
        let error: Error = io_error.into();
        self.handle_error(error, context)
    }

    /// Handle custom error types with Display trait
    pub fn handle_display_error<T: std::fmt::Display>(
        &self,
        error: T,
        context: &str,
    ) -> Result<(), Error> {
        self.handle_custom_error(error, context)
    }

    /// Handle any type that implements Into<Error>
    pub fn handle_into_error<E: Into<Error>>(&self, error: E, context: &str) -> Result<(), Error> {
        self.handle_error(error, context)
    }
}

// ============================================================================
// MIGRATION HELPERS FOR EXISTING CODE
// ============================================================================

/// Helper functions to migrate from old error patterns to unified system
pub struct ErrorMigrationHelper;

impl ErrorMigrationHelper {
    /// Migrate from Result<T, String> to Result<T, Error>
    pub fn migrate_string_error<T>(result: Result<T, String>, context: &str) -> Result<T, Error> {
        match result {
            Ok(value) => Ok(value),
            Err(msg) => {
                let error = Error::Unknown(msg);
                crate::error_unified::handle_error(error, context)?;
                Err(error)
            }
        }
    }

    /// Migrate from custom error enums to unified Error
    pub fn migrate_custom_error<T: std::fmt::Display>(
        result: Result<T, Box<dyn std::error::Error>>,
        context: &str,
    ) -> Result<T, Error> {
        match result {
            Ok(value) => Ok(value),
            Err(error) => {
                let error_msg = error.to_string();
                let unified_error = Error::Unknown(error_msg);
                crate::error_unified::handle_error(unified_error, context)?;
                Err(unified_error)
            }
        }
    }

    /// Provide step-by-step migration guide for a module
    pub fn generate_migration_guide(&self, module_name: &str) -> String {
        format!(
            r#"
Migration Guide for {module_name}:

1. Replace 'Result<T, String>' with 'Result<T, Error>'
2. Replace custom error enums with Error enum variants
3. Update error context strings to be more descriptive
4. Use oxide_try! macro for quick migration
5. Test error recovery paths

Example migration:
  OLD: fn process() -> Result<(), String> {{ Err("error".to_string()) }}
  NEW: fn process() -> Result<(), Error> {{ Err(Error::Unknown("error".to_string())) }}

For more help, see the error handling documentation.
"#,
            module_name = module_name
        )
    }
}

// Global unified error handler instance
static UNIFIED_ERROR_HANDLER: std::sync::OnceLock<UnifiedErrorHandler> = std::sync::OnceLock::new();

/// Get the global unified error handler
pub fn global_unified_error_handler() -> &'static UnifiedErrorHandler {
    UNIFIED_ERROR_HANDLER.get_or_init(|| UnifiedErrorHandler::new())
}

/// Convenience function for quick error handling
pub fn handle_error_quick<E: Into<Error>>(error: E, context: &str) -> Result<(), Error> {
    global_unified_error_handler().handle_error(error, context)
}

/// Convenience function for safe unwrapping
pub fn safe_unwrap_quick<T, E: Into<Error>>(
    result: Result<T, E>,
    context: &str,
) -> Result<T, Error> {
    global_unified_error_handler().safe_unwrap(result, context)
}
