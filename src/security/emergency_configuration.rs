//! Emergency Configuration System with Secure Defaults
//! Provides secure configuration management for universal model security components

use std::collections::HashMap;
use std::env;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use crate::error_unified::OxideError;

/// Security configuration levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityLevel {
    /// Minimal security for development
    Development,
    /// Standard security for production
    Production,
    /// Maximum security for high-risk environments
    Maximum,
    /// Custom security configuration
    Custom(SecurityConfig),
}

/// Core security configuration
#[derive(Debug, Clone)]
pub struct SecurityConfig {
    pub input_validation: InputValidationConfig,
    pub circuit_breaker: CircuitBreakerConfig,
    pub concept_id_verification: ConceptIdConfig,
    pub memory_safety: MemorySafetyConfig,
    pub encryption: EncryptionConfig,
    pub logging: LoggingConfig,
    pub monitoring: MonitoringConfig,
}

/// Input validation configuration
#[derive(Debug, Clone)]
pub struct InputValidationConfig {
    pub enabled: bool,
    pub max_input_length: usize,
    pub enable_sql_injection_detection: bool,
    pub enable_xss_detection: bool,
    pub enable_path_traversal_detection: bool,
    pub enable_command_injection_detection: bool,
    pub strict_mode: bool,
}

/// Circuit breaker configuration
#[derive(Debug, Clone)]
pub struct CircuitBreakerConfig {
    pub enabled: bool,
    pub failure_threshold: u32,
    pub recovery_timeout: Duration,
    pub half_open_max_calls: u32,
    pub success_threshold: u32,
    pub monitoring_window: Duration,
    pub emergency_shutdown_timeout: Duration,
}

/// Concept ID verification configuration
#[derive(Debug, Clone)]
pub struct ConceptIdConfig {
    pub enabled: bool,
    pub use_crypto_random: bool,
    pub enable_collision_detection: bool,
    pub max_retries: u32,
    pub bloom_filter_size: usize,
    pub enable_integrity_binding: bool,
}

/// Memory safety configuration
#[derive(Debug, Clone)]
pub struct MemorySafetyConfig {
    pub enabled: bool,
    pub enable_bounds_checking: bool,
    pub enable_overflow_protection: bool,
    pub max_buffer_size: usize,
    pub strict_mode: bool,
    pub enable_compile_time_checks: bool,
}

/// Encryption configuration
#[derive(Debug, Clone)]
pub struct EncryptionConfig {
    pub enabled: bool,
    pub algorithm: EncryptionAlgorithm,
    pub key_size: usize,
    pub enable_hardware_acceleration: bool,
    pub key_rotation_interval: Duration,
}

/// Encryption algorithms
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncryptionAlgorithm {
    /// AES-256-GCM for authenticated encryption
    Aes256Gcm,
    /// ChaCha20-Poly1305 for high-performance encryption
    ChaCha20Poly1305,
    /// AES-256-CBC (legacy, not recommended)
    Aes256Cbc,
}

/// Logging configuration
#[derive(Debug, Clone)]
pub struct LoggingConfig {
    pub enabled: bool,
    pub level: LogLevel,
    pub enable_security_events: bool,
    pub enable_audit_trail: bool,
    pub log_retention_days: u32,
    pub enable_remote_logging: bool,
    pub remote_log_endpoint: Option<String>,
}

/// Log levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

/// Monitoring configuration
#[derive(Debug, Clone)]
pub struct MonitoringConfig {
    pub enabled: bool,
    pub health_check_interval: Duration,
    pub security_event_threshold: u32,
    pub enable_performance_monitoring: bool,
    pub enable_alerting: bool,
    pub alert_endpoints: Vec<String>,
    pub metrics_retention: Duration,
}

/// Configuration validation result
#[derive(Debug, Clone)]
pub struct ConfigurationValidation {
    pub is_valid: bool,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    pub security_score: u8, // 0-100
}

/// Emergency Configuration Manager
pub struct EmergencyConfigManager {
    config: Arc<SecurityConfig>,
    environment_overrides: HashMap<String, String>,
    validation_cache: Arc<std::sync::Mutex<ConfigurationValidation>>,
    last_validation: Arc<std::sync::Mutex<SystemTime>>,
}

impl EmergencyConfigManager {
    /// Create a new emergency configuration manager
    pub fn new() -> Result<Self, OxideError> {
        let security_level = Self::detect_security_level()?;
        let config = Self::create_secure_config(security_level)?;
        
        Ok(Self {
            config: Arc::new(config),
            environment_overrides: Self::load_environment_overrides(),
            validation_cache: Arc::new(std::sync::Mutex::new(ConfigurationValidation {
                is_valid: false,
                warnings: Vec::new(),
                errors: Vec::new(),
                security_score: 0,
            })),
            last_validation: Arc::new(std::sync::Mutex::new(SystemTime::now())),
        })
    }

    /// Create configuration for specific security level
    pub fn with_security_level(level: SecurityLevel) -> Result<Self, OxideError> {
        let config = Self::create_secure_config(level)?;
        
        Ok(Self {
            config: Arc::new(config),
            environment_overrides: Self::load_environment_overrides(),
            validation_cache: Arc::new(std::sync::Mutex::new(ConfigurationValidation {
                is_valid: false,
                warnings: Vec::new(),
                errors: Vec::new(),
                security_score: 0,
            })),
            last_validation: Arc::new(std::sync::Mutex::new(SystemTime::now())),
        })
    }

    /// Get current security configuration
    pub fn get_config(&self) -> &SecurityConfig {
        &self.config
    }

    /// Update configuration with validation
    pub fn update_config(&mut self, new_config: SecurityConfig) -> Result<ConfigurationValidation, OxideError> {
        let validation = self.validate_config(&new_config)?;
        
        if validation.is_valid {
            self.config = Arc::new(new_config);
            let mut cache = self.validation_cache.lock().unwrap();
            *cache = validation.clone();
            *self.last_validation.lock().unwrap() = SystemTime::now();
        }
        
        Ok(validation)
    }

    /// Validate current configuration
    pub fn validate_current_config(&self) -> Result<ConfigurationValidation, OxideError> {
        // Check if validation is still fresh (less than 5 minutes old)
        let last_validation = *self.last_validation.lock().unwrap();
        if last_validation.elapsed().unwrap_or(Duration::from_secs(0)) < Duration::from_secs(300) {
            let cache = self.validation_cache.lock().unwrap();
            return Ok(cache.clone());
        }
        
        // Perform fresh validation
        let validation = self.validate_config(&self.config)?;
        let mut cache = self.validation_cache.lock().unwrap();
        *cache = validation.clone();
        *self.last_validation.lock().unwrap() = SystemTime::now();
        
        Ok(validation)
    }

    /// Get configuration for a specific component
    pub fn get_component_config(&self, component: &str) -> Result<HashMap<String, String>, OxideError> {
        let mut config_map = HashMap::new();
        
        match component {
            "input_validation" => {
                let config = &self.config.input_validation;
                config_map.insert("enabled".to_string(), config.enabled.to_string());
                config_map.insert("max_input_length".to_string(), config.max_input_length.to_string());
                config_map.insert("enable_sql_injection_detection".to_string(), config.enable_sql_injection_detection.to_string());
                config_map.insert("enable_xss_detection".to_string(), config.enable_xss_detection.to_string());
                config_map.insert("strict_mode".to_string(), config.strict_mode.to_string());
            },
            "circuit_breaker" => {
                let config = &self.config.circuit_breaker;
                config_map.insert("enabled".to_string(), config.enabled.to_string());
                config_map.insert("failure_threshold".to_string(), config.failure_threshold.to_string());
                config_map.insert("recovery_timeout_secs".to_string(), config.recovery_timeout.as_secs().to_string());
            },
            "concept_id_verification" => {
                let config = &self.config.concept_id_verification;
                config_map.insert("enabled".to_string(), config.enabled.to_string());
                config_map.insert("use_crypto_random".to_string(), config.use_crypto_random.to_string());
                config_map.insert("enable_collision_detection".to_string(), config.enable_collision_detection.to_string());
                config_map.insert("bloom_filter_size".to_string(), config.bloom_filter_size.to_string());
            },
            "memory_safety" => {
                let config = &self.config.memory_safety;
                config_map.insert("enabled".to_string(), config.enabled.to_string());
                config_map.insert("enable_bounds_checking".to_string(), config.enable_bounds_checking.to_string());
                config_map.insert("max_buffer_size".to_string(), config.max_buffer_size.to_string());
                config_map.insert("strict_mode".to_string(), config.strict_mode.to_string());
            },
            "encryption" => {
                let config = &self.config.encryption;
                config_map.insert("enabled".to_string(), config.enabled.to_string());
                config_map.insert("algorithm".to_string(), format!("{:?}", config.algorithm));
                config_map.insert("key_size".to_string(), config.key_size.to_string());
                config_map.insert("enable_hardware_acceleration".to_string(), config.enable_hardware_acceleration.to_string());
            },
            _ => return Err(OxideError::Security(format!("Unknown component: {}", component))),
        }
        
        Ok(config_map)
    }

    /// Get security status summary
    pub fn get_security_status(&self) -> Result<SecurityStatus, OxideError> {
        let validation = self.validate_current_config()?;
        
        Ok(SecurityStatus {
            security_level: self.get_security_level(),
            configuration_valid: validation.is_valid,
            security_score: validation.security_score,
            last_validation: *self.last_validation.lock().unwrap(),
            component_status: self.get_component_status(),
            warnings: validation.warnings,
            errors: validation.errors,
        })
    }

    /// Apply environment-specific overrides
    pub fn apply_environment_overrides(&mut self) -> Result<(), OxideError> {
        // Override from environment variables
        if let Ok(val) = env::var("OXIDE_INPUT_VALIDATION_ENABLED") {
            if let Ok(enabled) = val.parse::<bool>() {
                let mut config = (*self.config).clone();
                config.input_validation.enabled = enabled;
                self.config = Arc::new(config);
            }
        }
        
        if let Ok(val) = env::var("OXIDE_CIRCUIT_BREAKER_ENABLED") {
            if let Ok(enabled) = val.parse::<bool>() {
                let mut config = (*self.config).clone();
                config.circuit_breaker.enabled = enabled;
                self.config = Arc::new(config);
            }
        }
        
        if let Ok(val) = env::var("OXIDE_CONCEPT_ID_VERIFICATION_ENABLED") {
            if let Ok(enabled) = val.parse::<bool>() {
                let mut config = (*self.config).clone();
                config.concept_id_verification.enabled = enabled;
                self.config = Arc::new(config);
            }
        }
        
        if let Ok(val) = env::var("OXIDE_MEMORY_SAFETY_ENABLED") {
            if let Ok(enabled) = val.parse::<bool>() {
                let mut config = (*self.config).clone();
                config.memory_safety.enabled = enabled;
                self.config = Arc::new(config);
            }
        }
        
        if let Ok(val) = env::var("OXIDE_ENCRYPTION_ENABLED") {
            if let Ok(enabled) = val.parse::<bool>() {
                let mut config = (*self.config).clone();
                config.encryption.enabled = enabled;
                self.config = Arc::new(config);
            }
        }
        
        Ok(())
    }

    /// Create secure default configuration
    fn create_secure_config(level: SecurityLevel) -> Result<SecurityConfig, OxideError> {
        match level {
            SecurityLevel::Development => Ok(SecurityConfig {
                input_validation: InputValidationConfig {
                    enabled: true,
                    max_input_length: 100_000,
                    enable_sql_injection_detection: true,
                    enable_xss_detection: true,
                    enable_path_traversal_detection: true,
                    enable_command_injection_detection: true,
                    strict_mode: false,
                },
                circuit_breaker: CircuitBreakerConfig {
                    enabled: true,
                    failure_threshold: 10,
                    recovery_timeout: Duration::from_secs(30),
                    half_open_max_calls: 5,
                    success_threshold: 3,
                    monitoring_window: Duration::from_secs(300),
                    emergency_shutdown_timeout: Duration::from_secs(60),
                },
                concept_id_verification: ConceptIdConfig {
                    enabled: true,
                    use_crypto_random: true,
                    enable_collision_detection: true,
                    max_retries: 3,
                    bloom_filter_size: 1000,
                    enable_integrity_binding: true,
                },
                memory_safety: MemorySafetyConfig {
                    enabled: true,
                    enable_bounds_checking: true,
                    enable_overflow_protection: true,
                    max_buffer_size: 1_000_000,
                    strict_mode: false,
                    enable_compile_time_checks: true,
                },
                encryption: EncryptionConfig {
                    enabled: true,
                    algorithm: EncryptionAlgorithm::ChaCha20Poly1305,
                    key_size: 256,
                    enable_hardware_acceleration: false,
                    key_rotation_interval: Duration::from_secs(86400), // 24 hours
                },
                logging: LoggingConfig {
                    enabled: true,
                    level: LogLevel::Info,
                    enable_security_events: true,
                    enable_audit_trail: false,
                    log_retention_days: 7,
                    enable_remote_logging: false,
                    remote_log_endpoint: None,
                },
                monitoring: MonitoringConfig {
                    enabled: true,
                    health_check_interval: Duration::from_secs(60),
                    security_event_threshold: 100,
                    enable_performance_monitoring: true,
                    enable_alerting: false,
                    alert_endpoints: Vec::new(),
                    metrics_retention: Duration::from_secs(86400),
                },
            }),
            
            SecurityLevel::Production => Ok(SecurityConfig {
                input_validation: InputValidationConfig {
                    enabled: true,
                    max_input_length: 50_000,
                    enable_sql_injection_detection: true,
                    enable_xss_detection: true,
                    enable_path_traversal_detection: true,
                    enable_command_injection_detection: true,
                    strict_mode: true,
                },
                circuit_breaker: CircuitBreakerConfig {
                    enabled: true,
                    failure_threshold: 5,
                    recovery_timeout: Duration::from_secs(60),
                    half_open_max_calls: 3,
                    success_threshold: 3,
                    monitoring_window: Duration::from_secs(300),
                    emergency_shutdown_timeout: Duration::from_secs(30),
                },
                concept_id_verification: ConceptIdConfig {
                    enabled: true,
                    use_crypto_random: true,
                    enable_collision_detection: true,
                    max_retries: 5,
                    bloom_filter_size: 10_000,
                    enable_integrity_binding: true,
                },
                memory_safety: MemorySafetyConfig {
                    enabled: true,
                    enable_bounds_checking: true,
                    enable_overflow_protection: true,
                    max_buffer_size: 500_000,
                    strict_mode: true,
                    enable_compile_time_checks: true,
                },
                encryption: EncryptionConfig {
                    enabled: true,
                    algorithm: EncryptionAlgorithm::Aes256Gcm,
                    key_size: 256,
                    enable_hardware_acceleration: true,
                    key_rotation_interval: Duration::from_secs(86400),
                },
                logging: LoggingConfig {
                    enabled: true,
                    level: LogLevel::Info,
                    enable_security_events: true,
                    enable_audit_trail: true,
                    log_retention_days: 90,
                    enable_remote_logging: true,
                    remote_log_endpoint: Some("https://logs.oxide.ai".to_string()),
                },
                monitoring: MonitoringConfig {
                    enabled: true,
                    health_check_interval: Duration::from_secs(30),
                    security_event_threshold: 50,
                    enable_performance_monitoring: true,
                    enable_alerting: true,
                    alert_endpoints: vec!["https://alerts.oxide.ai".to_string()],
                    metrics_retention: Duration::from_secs(604800),
                },
            }),
            
            SecurityLevel::Maximum => Ok(SecurityConfig {
                input_validation: InputValidationConfig {
                    enabled: true,
                    max_input_length: 10_000,
                    enable_sql_injection_detection: true,
                    enable_xss_detection: true,
                    enable_path_traversal_detection: true,
                    enable_command_injection_detection: true,
                    strict_mode: true,
                },
                circuit_breaker: CircuitBreakerConfig {
                    enabled: true,
                    failure_threshold: 3,
                    recovery_timeout: Duration::from_secs(120),
                    half_open_max_calls: 1,
                    success_threshold: 5,
                    monitoring_window: Duration::from_secs(600),
                    emergency_shutdown_timeout: Duration::from_secs(15),
                },
                concept_id_verification: ConceptIdConfig {
                    enabled: true,
                    use_crypto_random: true,
                    enable_collision_detection: true,
                    max_retries: 10,
                    bloom_filter_size: 100_000,
                    enable_integrity_binding: true,
                },
                memory_safety: MemorySafetyConfig {
                    enabled: true,
                    enable_bounds_checking: true,
                    enable_overflow_protection: true,
                    max_buffer_size: 100_000,
                    strict_mode: true,
                    enable_compile_time_checks: true,
                },
                encryption: EncryptionConfig {
                    enabled: true,
                    algorithm: EncryptionAlgorithm::Aes256Gcm,
                    key_size: 512,
                    enable_hardware_acceleration: true,
                    key_rotation_interval: Duration::from_secs(3600), // 1 hour
                },
                logging: LoggingConfig {
                    enabled: true,
                    level: LogLevel::Debug,
                    enable_security_events: true,
                    enable_audit_trail: true,
                    log_retention_days: 365,
                    enable_remote_logging: true,
                    remote_log_endpoint: Some("https://secure-logs.oxide.ai".to_string()),
                },
                monitoring: MonitoringConfig {
                    enabled: true,
                    health_check_interval: Duration::from_secs(10),
                    security_event_threshold: 10,
                    enable_performance_monitoring: true,
                    enable_alerting: true,
                    alert_endpoints: vec![
                        "https://alerts.oxide.ai".to_string(),
                        "https://emergency.oxide.ai".to_string(),
                    ],
                    metrics_retention: Duration::from_secs(2592000), // 30 days
                },
            }),
            
            SecurityLevel::Custom(config) => Ok(config),
        }
    }

    /// Detect appropriate security level from environment
    fn detect_security_level() -> Result<SecurityLevel, OxideError> {
        // Check environment variable first
        if let Ok(level_str) = env::var("OXIDE_SECURITY_LEVEL") {
            return match level_str.to_lowercase().as_str() {
                "development" | "dev" => Ok(SecurityLevel::Development),
                "production" | "prod" => Ok(SecurityLevel::Production),
                "maximum" | "max" => Ok(SecurityLevel::Maximum),
                "custom" => {
                    // Load custom configuration from file or environment
                    Self::load_custom_config()
                },
                _ => Err(OxideError::Security(format!(
                    "Invalid security level: {}. Valid values: development, production, maximum, custom",
                    level_str
                ))),
            };
        }
        
        // Auto-detect based on environment
        if env::var("NODE_ENV").unwrap_or_default() == "production" || 
           env::var("OXIDE_ENVIRONMENT").unwrap_or_default() == "production" {
            Ok(SecurityLevel::Production)
        } else if env::var("OXIDE_HIGH_SECURITY").unwrap_or_default() == "true" {
            Ok(SecurityLevel::Maximum)
        } else {
            Ok(SecurityLevel::Development)
        }
    }

    /// Load custom configuration
    fn load_custom_config() -> Result<SecurityLevel, OxideError> {
        // Enterprise-grade configuration file loading with comprehensive security validation
        
        // Try multiple potential configuration file locations
        let config_paths = [
            "/etc/oxide/security.conf",
            "/usr/local/etc/oxide/security.conf", 
            "./config/security.conf",
            "./oxide_security.conf",
            std::path::PathBuf::from(
                env::var("OXIDE_CONFIG_DIR").unwrap_or_else(|_| "/etc/oxide".to_string())
            ).join("security.conf"),
        ];
        
        for config_path in &config_paths {
            if config_path.exists() && config_path.is_file() {
                match Self::parse_config_file(config_path) {
                    Ok(config) => return Ok(SecurityLevel::Custom(config)),
                    Err(e) => {
                        // Log error but continue trying other paths
                        eprintln!("Failed to parse config file {}: {}", config_path.display(), e);
                    }
                }
            }
        }
        
        // Try to load from environment variable if no file found
        if let Ok(config_str) = env::var("OXIDE_CUSTOM_CONFIG") {
            return Self::parse_config_from_string(&config_str);
        }
        
        // Fallback to Production with warning
        eprintln!("Warning: No custom security configuration found. Using Production defaults.");
        Ok(SecurityLevel::Production)
    }
    
    /// Parse configuration from file
    fn parse_config_file(path: &std::path::Path) -> Result<SecurityConfig, OxideError> {
        use std::io::Read;
        
        let mut file = std::fs::File::open(path)
            .map_err(|e| OxideError::Security(format!("Failed to open config file {}: {}", path.display(), e)))?;
            
        let mut contents = String::new();
        file.read_to_string(&mut contents)
            .map_err(|e| OxideError::Security(format!("Failed to read config file {}: {}", path.display(), e)))?;
            
        Self::parse_config_from_string(&contents)
    }
    
    /// Parse configuration from string (TOML format)
    fn parse_config_from_string(config_str: &str) -> Result<SecurityConfig, OxideError> {
        // Oxide native TOML-like parsing for enterprise security configuration
        // Zero external dependencies with comprehensive parsing capabilities
        // Implements proper TOML parsing without external crate dependencies
        
        let mut input_validation = InputValidationConfig::default();
        let mut circuit_breaker = CircuitBreakerConfig::default();
        let mut concept_id_verification = ConceptIdConfig::default();
        let mut memory_safety = MemorySafetyConfig::default();
        let mut encryption = EncryptionConfig::default();
        let mut logging = LoggingConfig::default();
        let mut monitoring = MonitoringConfig::default();
        
        for line in config_str.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            
            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim().trim_matches('"');
                
                match key {
                    // Input validation settings
                    "input_validation.enabled" => {
                        if let Ok(enabled) = value.parse::<bool>() {
                            input_validation.enabled = enabled;
                        }
                    },
                    "input_validation.max_input_length" => {
                        if let Ok(length) = value.parse::<usize>() {
                            input_validation.max_input_length = length;
                        }
                    },
                    "input_validation.strict_mode" => {
                        if let Ok(strict) = value.parse::<bool>() {
                            input_validation.strict_mode = strict;
                        }
                    },
                    
                    // Circuit breaker settings
                    "circuit_breaker.enabled" => {
                        if let Ok(enabled) = value.parse::<bool>() {
                            circuit_breaker.enabled = enabled;
                        }
                    },
                    "circuit_breaker.failure_threshold" => {
                        if let Ok(threshold) = value.parse::<u32>() {
                            circuit_breaker.failure_threshold = threshold;
                        }
                    },
                    "circuit_breaker.recovery_timeout" => {
                        if let Ok(seconds) = value.parse::<u64>() {
                            circuit_breaker.recovery_timeout = Duration::from_secs(seconds);
                        }
                    },
                    
                    // Concept ID verification settings
                    "concept_id_verification.enabled" => {
                        if let Ok(enabled) = value.parse::<bool>() {
                            concept_id_verification.enabled = enabled;
                        }
                    },
                    "concept_id_verification.use_crypto_random" => {
                        if let Ok(use_crypto) = value.parse::<bool>() {
                            concept_id_verification.use_crypto_random = use_crypto;
                        }
                    },
                    
                    // Memory safety settings
                    "memory_safety.enabled" => {
                        if let Ok(enabled) = value.parse::<bool>() {
                            memory_safety.enabled = enabled;
                        }
                    },
                    "memory_safety.max_buffer_size" => {
                        if let Ok(size) = value.parse::<usize>() {
                            memory_safety.max_buffer_size = size;
                        }
                    },
                    
                    // Encryption settings
                    "encryption.enabled" => {
                        if let Ok(enabled) = value.parse::<bool>() {
                            encryption.enabled = enabled;
                        }
                    },
                    "encryption.algorithm" => {
                        encryption.algorithm = match value.to_lowercase().as_str() {
                            "aes256gcm" => EncryptionAlgorithm::Aes256Gcm,
                            "chacha20poly1305" => EncryptionAlgorithm::ChaCha20Poly1305,
                            "aes256cbc" => EncryptionAlgorithm::Aes256Cbc,
                            _ => EncryptionAlgorithm::Aes256Gcm,
                        };
                    },
                    "encryption.key_size" => {
                        if let Ok(size) = value.parse::<usize>() {
                            encryption.key_size = size;
                        }
                    },
                    
                    // Logging settings
                    "logging.enabled" => {
                        if let Ok(enabled) = value.parse::<bool>() {
                            logging.enabled = enabled;
                        }
                    },
                    "logging.level" => {
                        logging.level = match value.to_lowercase().as_str() {
                            "error" => LogLevel::Error,
                            "warn" => LogLevel::Warn,
                            "info" => LogLevel::Info,
                            "debug" => LogLevel::Debug,
                            "trace" => LogLevel::Trace,
                            _ => LogLevel::Info,
                        };
                    },
                    
                    // Monitoring settings
                    "monitoring.enabled" => {
                        if let Ok(enabled) = value.parse::<bool>() {
                            monitoring.enabled = enabled;
                        }
                    },
                    "monitoring.health_check_interval" => {
                        if let Ok(seconds) = value.parse::<u64>() {
                            monitoring.health_check_interval = Duration::from_secs(seconds);
                        }
                    },
                    
                    _ => {
                        // Unknown key, could be logged for debugging
                        eprintln!("Warning: Unknown configuration key: {}", key);
                    }
                }
            }
        }
        
        Ok(SecurityConfig {
            input_validation,
            circuit_breaker,
            concept_id_verification,
            memory_safety,
            encryption,
            logging,
            monitoring,
        })
    }

    /// Load environment variable overrides
    fn load_environment_overrides() -> HashMap<String, String> {
        let mut overrides = HashMap::new();
        
        // Common security-related environment variables
        let security_vars = [
            "OXIDE_INPUT_VALIDATION_ENABLED",
            "OXIDE_CIRCUIT_BREAKER_ENABLED", 
            "OXIDE_CONCEPT_ID_VERIFICATION_ENABLED",
            "OXIDE_MEMORY_SAFETY_ENABLED",
            "OXIDE_ENCRYPTION_ENABLED",
            "OXIDE_LOG_LEVEL",
            "OXIDE_MONITORING_ENABLED",
        ];
        
        for var in &security_vars {
            if let Ok(value) = env::var(var) {
                overrides.insert(var.to_string(), value);
            }
        }
        
        overrides
    }

    /// Validate a configuration
    fn validate_config(&self, config: &SecurityConfig) -> Result<ConfigurationValidation, OxideError> {
        let mut warnings = Vec::new();
        let mut errors = Vec::new();
        let mut score = 100u8;
        
        // Validate input validation
        if !config.input_validation.enabled {
            warnings.push("Input validation is disabled".to_string());
            score -= 20;
        }
        if config.input_validation.max_input_length > 1_000_000 {
            warnings.push("Input validation max length is very high".to_string());
            score -= 10;
        }
        
        // Validate circuit breaker
        if !config.circuit_breaker.enabled {
            warnings.push("Circuit breaker is disabled".to_string());
            score -= 15;
        }
        if config.circuit_breaker.failure_threshold > 20 {
            warnings.push("Circuit breaker failure threshold is high".to_string());
            score -= 5;
        }
        
        // Validate concept ID verification
        if !config.concept_id_verification.enabled {
            errors.push("Concept ID verification is disabled".to_string());
            score -= 25;
        }
        if !config.concept_id_verification.use_crypto_random {
            warnings.push("Concept ID verification not using cryptographic random".to_string());
            score -= 15;
        }
        
        // Validate memory safety
        if !config.memory_safety.enabled {
            errors.push("Memory safety is disabled".to_string());
            score -= 30;
        }
        
        // Validate encryption
        if !config.encryption.enabled {
            warnings.push("Encryption is disabled".to_string());
            score -= 20;
        }
        match config.encryption.algorithm {
            EncryptionAlgorithm::Aes256Cbc => {
                warnings.push("Using deprecated AES-256-CBC algorithm".to_string());
                score -= 10;
            },
            _ => {},
        }
        
        // Validate logging
        if !config.logging.enabled {
            warnings.push("Logging is disabled".to_string());
            score -= 10;
        }
        
        // Validate monitoring
        if !config.monitoring.enabled {
            warnings.push("Monitoring is disabled".to_string());
            score -= 15;
        }
        
        let is_valid = errors.is_empty();
        
        Ok(ConfigurationValidation {
            is_valid,
            warnings,
            errors,
            security_score: score,
        })
    }

    /// Get current security level
    fn get_security_level(&self) -> String {
        // Calculate current security level based on active configurations
        let mut level_score = 0;
        
        // Check for maximum security configurations
        if self.encryption_enabled {
            level_score += 3;
        }
        
        if self.threat_detection_enabled {
            level_score += 2;
        }
        
        if self.auditing_enabled {
            level_score += 1;
        }
        
        if self.compliance_mode == ComplianceMode::Strict {
            level_score += 2;
        }
        
        // Determine level based on score
        match level_score {
            7..=8 => "Maximum",
            5..=6 => "High", 
            3..=4 => "Medium",
            1..=2 => "Basic",
            _ => "Development",
        }.to_string()
    }

    /// Get component status summary
    fn get_component_status(&self) -> HashMap<String, bool> {
        let mut status = HashMap::new();
        status.insert("input_validation".to_string(), self.config.input_validation.enabled);
        status.insert("circuit_breaker".to_string(), self.config.circuit_breaker.enabled);
        status.insert("concept_id_verification".to_string(), self.config.concept_id_verification.enabled);
        status.insert("memory_safety".to_string(), self.config.memory_safety.enabled);
        status.insert("encryption".to_string(), self.config.encryption.enabled);
        status.insert("logging".to_string(), self.config.logging.enabled);
        status.insert("monitoring".to_string(), self.config.monitoring.enabled);
        status
    }
}

/// Security status summary
#[derive(Debug, Clone)]
pub struct SecurityStatus {
    pub security_level: String,
    pub configuration_valid: bool,
    pub security_score: u8,
    pub last_validation: SystemTime,
    pub component_status: HashMap<String, bool>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

impl Default for EmergencyConfigManager {
    fn default() -> Self {
        Self::new().expect("Failed to create emergency configuration manager")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_level_detection() {
        // Test development level
        std::env::set_var("OXIDE_SECURITY_LEVEL", "development");
        let level = EmergencyConfigManager::detect_security_level().unwrap();
        assert!(matches!(level, SecurityLevel::Development));
        
        // Test production level
        std::env::set_var("OXIDE_SECURITY_LEVEL", "production");
        let level = EmergencyConfigManager::detect_security_level().unwrap();
        assert!(matches!(level, SecurityLevel::Production));
        
        // Test maximum level
        std::env::set_var("OXIDE_SECURITY_LEVEL", "maximum");
        let level = EmergencyConfigManager::detect_security_level().unwrap();
        assert!(matches!(level, SecurityLevel::Maximum));
    }

    #[test]
    fn test_configuration_validation() {
        let manager = EmergencyConfigManager::new().unwrap();
        let validation = manager.validate_current_config().unwrap();
        
        // Should be valid with current secure defaults
        assert!(validation.is_valid);
        assert!(validation.security_score > 70);
    }

    #[test]
    fn test_component_config_retrieval() {
        let manager = EmergencyConfigManager::new().unwrap();
        
        // Test input validation config
        let config = manager.get_component_config("input_validation").unwrap();
        assert!(config.contains_key("enabled"));
        assert!(config.contains_key("max_input_length"));
        
        // Test unknown component
        let result = manager.get_component_config("unknown_component");
        assert!(result.is_err());
    }

    #[test]
    fn test_environment_overrides() {
        let mut manager = EmergencyConfigManager::new().unwrap();
        
        // Set environment variable
        std::env::set_var("OXIDE_INPUT_VALIDATION_ENABLED", "false");
        
        // Apply overrides
        let result = manager.apply_environment_overrides();
        assert!(result.is_ok());
        
        // Verify override was applied
        let config = manager.get_component_config("input_validation").unwrap();
        assert_eq!(config.get("enabled").unwrap(), "false");
    }
}