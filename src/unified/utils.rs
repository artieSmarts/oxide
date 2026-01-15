//! Oxide Utils Module
//!
//! Unified utilities for serialization, hashing, error handling, and logging.
//! Consolidates all utility functions across the Oxide ecosystem.

pub mod serialization;

pub use crate::utils::hashing::{HashingConfig, HashingManager, HashingMetrics};

/// Macro to create a HashMap from a list of key-value pairs
#[macro_export]
macro_rules! hashmap {
    ($( $key: expr => $val: expr ),* $(,)?) => {{
         let mut map = std::collections::HashMap::new();
         $( map.insert($key, $val); )*
         map
    }}
}

// Re-export utility components
pub use serialization::SerializationConfig;
pub use serialization::SerializationManager;

/// Unified utilities manager
/// Provides a single interface for all utility functions
pub struct UnifiedUtils {
    /// Serialization manager
    pub serialization: serialization::SerializationManager,

    /// Hashing manager
    pub hashing: HashingManager,

    /// Error handler
    pub error_handler: ErrorHandler,

    /// Logger
    pub logger: Logger,
}

impl UnifiedUtils {
    pub fn new() -> Self {
        println!("🛠️ Oxide Utils: Initializing unified utilities");

        Self {
            serialization: SerializationManager::new(SerializationConfig::default()),
            hashing: HashingManager::new(),
            error_handler: ErrorHandler::new(),
            logger: Logger::new(),
        }
    }

    pub fn with_config(config: &UtilsConfig) -> Self {
        println!("🛠️ Oxide Utils: Initializing with custom configuration");

        Self {
            serialization: SerializationManager::with_config(&config.serialization),
            hashing: HashingManager::with_config(&config.hashing),
            error_handler: ErrorHandler::with_config(&config.error_handler),
            logger: Logger::with_config(&config.logger),
        }
    }

    /// Initialize all utility systems
    pub async fn initialize(&mut self) -> Result<(), crate::error_unified::OxideError> {
        println!("🛠️ Oxide Utils: Initializing utility systems");

        self.serialization.initialize().await?;
        self.hashing.initialize().await?;
        self.error_handler.initialize().await?;
        self.logger.initialize().await?;

        println!("✅ Oxide Utils: All utility systems initialized");
        Ok(())
    }

    /// Shutdown utility systems
    pub async fn shutdown(&mut self) -> Result<(), crate::error_unified::OxideError> {
        println!("🔄 Oxide Utils: Shutting down utility systems");

        self.logger.shutdown().await?;
        self.error_handler.shutdown().await?;
        self.hashing.shutdown().await?;
        self.serialization.shutdown().await?;

        println!("✅ Oxide Utils: All utility systems shutdown");
        Ok(())
    }

    /// Get utils health status
    pub async fn health_check(&self) -> Result<ComponentHealth, crate::error_unified::OxideError> {
        let serialization_health = self.serialization.health_check().await?;
        let hashing_health = self.hashing.health_check().await?;
        let error_handler_health = self.error_handler.health_check().await?;
        let logger_health = self.logger.health_check().await?;

        let all_healthy = serialization_health.is_healthy
            && hashing_health.is_healthy
            && error_handler_health.is_healthy
            && logger_health.is_healthy;

        Ok(ComponentHealth {
            component_name: "UnifiedUtils".to_string(),
            is_healthy: all_healthy,
            last_check: std::time::Instant::now(),
            status_message: if all_healthy {
                "All utility systems operational".to_string()
            } else {
                "Some utility systems degraded".to_string()
            },
            metrics: UtilsMetrics {
                serialization_ops: 0,
                hashing_ops: 0,
                error_rate: 0.0,
                log_entries: 0,
            },
        })
    }

    /// Update configuration
    pub fn update_config(
        &mut self,
        config: UtilsConfig,
    ) -> Result<(), crate::error_unified::OxideError> {
        self.serialization.update_config(config.serialization)?;
        self.hashing.update_config(config.hashing)?;
        self.error_handler.update_config(config.error_handler)?;
        self.logger.update_config(config.logger)?;
        Ok(())
    }
}

/// Configuration for unified utilities
#[derive(Debug, Clone)]
pub struct UtilsConfig {
    pub serialization: serialization::SerializationConfig,
    pub hashing: HashingConfig,
    pub error_handler: ErrorHandlerConfig,
    pub logger: LoggerConfig,
}

impl Default for UtilsConfig {
    fn default() -> Self {
        Self {
            serialization: serialization::SerializationConfig::default(),
            hashing: HashingConfig::default(),
            error_handler: ErrorHandlerConfig::default(),
            logger: LoggerConfig::default(),
        }
    }
}

/// Error handling system
pub struct ErrorHandler {
    config: ErrorHandlerConfig,
    error_stats: std::sync::Arc<std::sync::Mutex<ErrorStatistics>>,
}

impl ErrorHandler {
    pub fn new() -> Self {
        Self {
            config: ErrorHandlerConfig::default(),
            error_stats: std::sync::Arc::new(std::sync::Mutex::new(ErrorStatistics::new())),
        }
    }

    pub fn with_config(config: &ErrorHandlerConfig) -> Self {
        Self {
            config: config.clone(),
            error_stats: std::sync::Arc::new(std::sync::Mutex::new(ErrorStatistics::new())),
        }
    }

    pub async fn initialize(&mut self) -> Result<(), crate::error_unified::OxideError> {
        println!("🚨 Error Handler: Initializing");
        println!("✅ Error Handler: Initialized");
        Ok(())
    }

    pub async fn shutdown(&self) -> Result<(), crate::error_unified::OxideError> {
        println!("🚨 Error Handler: Shutting down");
        Ok(())
    }

    pub fn update_config(
        &mut self,
        config: ErrorHandlerConfig,
    ) -> Result<(), crate::error_unified::OxideError> {
        self.config = config;
        Ok(())
    }

    /// Handle an error
    pub fn handle_error(&self, error: crate::error_unified::OxideError) {
        let mut stats = self.error_stats.lock().unwrap();
        stats.total_errors += 1;
        stats.last_error = Some(error.clone());

        if self.config.enable_logging {
            println!("🚨 Error handled: {}", error);
        }
    }

    /// Get error statistics
    pub fn get_stats(&self) -> ErrorStatistics {
        let stats = self.error_stats.lock().unwrap();
        stats.clone()
    }

    pub async fn health_check(&self) -> Result<ComponentHealth, crate::error_unified::OxideError> {
        let stats = self.error_stats.lock().unwrap();

        Ok(ComponentHealth {
            component_name: "ErrorHandler".to_string(),
            is_healthy: true, // Error handler is always healthy by design
            last_check: std::time::Instant::now(),
            status_message: format!("Handled {} errors", stats.total_errors),
            metrics: ErrorHandlerMetrics {
                total_errors: stats.total_errors,
                error_rate: 0.0, // Would calculate actual rate
            },
        })
    }
}

/// Logging system
pub struct Logger {
    config: LoggerConfig,
    log_buffer: std::sync::Arc<std::sync::Mutex<Vec<LogEntry>>>,
}

impl Logger {
    pub fn new() -> Self {
        Self {
            config: LoggerConfig::default(),
            log_buffer: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    pub fn with_config(config: &LoggerConfig) -> Self {
        Self {
            config: config.clone(),
            log_buffer: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    pub async fn initialize(&mut self) -> Result<(), crate::error_unified::OxideError> {
        println!("📝 Logger: Initializing");
        println!("✅ Logger: Initialized");
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<(), crate::error_unified::OxideError> {
        println!("📝 Logger: Shutting down");

        // Flush remaining logs
        let mut buffer = self.log_buffer.lock().unwrap();
        buffer.clear();

        Ok(())
    }

    pub fn update_config(
        &mut self,
        config: LoggerConfig,
    ) -> Result<(), crate::error_unified::OxideError> {
        self.config = config;
        Ok(())
    }

    /// Log a message
    pub fn log(&self, level: LogLevel, message: &str) {
        if self.should_log(level) {
            let entry = LogEntry {
                timestamp: std::time::SystemTime::now(),
                level,
                message: message.to_string(),
            };

            let mut buffer = self.log_buffer.lock().unwrap();
            buffer.push(entry.clone());

            // Print to console if enabled
            if self.config.print_to_console {
                println!("[{}] {}", level, message);
            }

            // Keep buffer size in check
            if buffer.len() > self.config.max_buffer_size {
                buffer.remove(0);
            }
        }
    }

    /// Get recent log entries
    pub fn get_recent_logs(&self, count: usize) -> Vec<LogEntry> {
        let buffer = self.log_buffer.lock().unwrap();
        buffer.iter().rev().take(count).cloned().collect()
    }

    fn should_log(&self, level: LogLevel) -> bool {
        match self.config.log_level {
            LogLevel::Debug => true,
            LogLevel::Info => level != LogLevel::Debug,
            LogLevel::Warning => level == LogLevel::Warning || level == LogLevel::Error,
            LogLevel::Error => level == LogLevel::Error,
            LogLevel::Off => false,
        }
    }

    pub async fn health_check(&self) -> Result<ComponentHealth, crate::error_unified::OxideError> {
        let buffer = self.log_buffer.lock().unwrap();

        Ok(ComponentHealth {
            component_name: "Logger".to_string(),
            is_healthy: true,
            last_check: std::time::Instant::now(),
            status_message: format!("Logged {} entries", buffer.len()),
            metrics: LoggerMetrics {
                total_entries: buffer.len(),
                log_level: self.config.log_level,
            },
        })
    }
}

// ============================================================================
// CONFIGURATION STRUCTURES
// ============================================================================

/// Error handler configuration
#[derive(Debug, Clone)]
pub struct ErrorHandlerConfig {
    pub enable_logging: bool,
    pub max_errors_to_track: usize,
    pub enable_error_reporting: bool,
}

impl Default for ErrorHandlerConfig {
    fn default() -> Self {
        Self {
            enable_logging: true,
            max_errors_to_track: 1000,
            enable_error_reporting: false,
        }
    }
}

/// Logger configuration
#[derive(Debug, Clone)]
pub struct LoggerConfig {
    pub log_level: LogLevel,
    pub print_to_console: bool,
    pub max_buffer_size: usize,
    pub enable_file_logging: bool,
    pub log_file_path: String,
}

impl Default for LoggerConfig {
    fn default() -> Self {
        Self {
            log_level: LogLevel::Info,
            print_to_console: true,
            max_buffer_size: 10000,
            enable_file_logging: false,
            log_file_path: "oxide.log".to_string(),
        }
    }
}

// ============================================================================
// STATE AND METRICS STRUCTURES
// ============================================================================

/// Component health status
#[derive(Debug, Clone)]
pub struct ComponentHealth {
    pub component_name: String,
    pub is_healthy: bool,
    pub last_check: std::time::Instant,
    pub status_message: String,
    pub metrics: UtilsMetrics,
}

/// Unified utilities metrics
#[derive(Debug, Clone)]
pub struct UtilsMetrics {
    pub serialization_ops: u64,
    pub hashing_ops: u64,
    pub error_rate: f64,
    pub log_entries: usize,
}

/// Error handler metrics
#[derive(Debug, Clone)]
pub struct ErrorHandlerMetrics {
    pub total_errors: u64,
    pub error_rate: f64,
}

/// Logger metrics
#[derive(Debug, Clone)]
pub struct LoggerMetrics {
    pub total_entries: usize,
    pub log_level: LogLevel,
}

/// Error statistics
#[derive(Debug, Clone)]
pub struct ErrorStatistics {
    pub total_errors: u64,
    pub last_error: Option<crate::error_unified::OxideError>,
}

impl ErrorStatistics {
    fn new() -> Self {
        Self {
            total_errors: 0,
            last_error: None,
        }
    }
}

/// Log entry
#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: std::time::SystemTime,
    pub level: LogLevel,
    pub message: String,
}

/// Log levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
    Off,
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warning => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
            LogLevel::Off => write!(f, "OFF"),
        }
    }
}
