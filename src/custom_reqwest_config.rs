//! Runtime configuration management for HTTP client
//! Provides centralized configuration with hot-reloading and validation

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, RwLock};
use std::time::Duration;

/// Network configuration settings
#[derive(Debug, Clone)]
pub struct NetworkConfig {
    pub timeout_ms: u64,
    pub pool_size: usize,
    pub retry_strategy: String,
    pub adaptive_enabled: bool,
    pub load_balancing: String,
}

/// Compression configuration settings
#[derive(Debug, Clone)]
pub struct CompressionConfig {
    pub enabled: bool,
    pub algorithm: String,
    pub level: u8,
    pub threshold_bytes: usize,
}

/// Cache configuration settings
#[derive(Debug, Clone)]
pub struct CacheConfig {
    pub enabled: bool,
    pub max_size_mb: usize,
    pub ttl_seconds: u32,
    pub eviction_policy: String,
}

/// Machine learning configuration settings
#[derive(Debug, Clone)]
pub struct MLConfig {
    pub adaptive_learning: bool,
    pub feature_engineering: bool,
    pub batch_size: usize,
    pub learning_rate: f64,
}

/// Security configuration settings
#[derive(Debug, Clone)]
pub struct SecurityConfig {
    pub encryption_enabled: bool,
    pub certificate_validation: bool,
    pub rate_limiting: bool,
    pub max_requests_per_second: u32,
}

/// Complete runtime configuration
#[derive(Debug, Clone)]
pub struct RuntimeConfiguration {
    pub network: NetworkConfig,
    pub compression: CompressionConfig,
    pub cache: CacheConfig,
    pub ml: MLConfig,
    pub security: SecurityConfig,
    pub updated_at: u64,
    pub version: String,
}

impl RuntimeConfiguration {
    /// Create default configuration
    pub fn default() -> Self {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            network: NetworkConfig {
                timeout_ms: 5000,
                pool_size: 4,
                retry_strategy: "moderate".to_string(),
                adaptive_enabled: true,
                load_balancing: "oxide_ai".to_string(),
            },
            compression: CompressionConfig {
                enabled: true,
                algorithm: "oxide_lz4".to_string(),
                level: 6,
                threshold_bytes: 1024,
            },
            cache: CacheConfig {
                enabled: true,
                max_size_mb: 256,
                ttl_seconds: 300,
                eviction_policy: "oxide_lru".to_string(),
            },
            ml: MLConfig {
                adaptive_learning: true,
                feature_engineering: true,
                batch_size: 32,
                learning_rate: 0.001,
            },
            security: SecurityConfig {
                encryption_enabled: true,
                certificate_validation: true,
                rate_limiting: true,
                max_requests_per_second: 1000,
            },
            updated_at: timestamp,
            version: "1.0.0".to_string(),
        }
    }

    /// Validate configuration integrity
    pub fn validate(&self) -> Result<(), ConfigValidationError> {
        if self.network.timeout_ms == 0 {
            return Err(ConfigValidationError::InvalidNetwork(
                "timeout_ms cannot be 0",
            ));
        }

        if self.network.pool_size == 0 {
            return Err(ConfigValidationError::InvalidNetwork(
                "pool_size cannot be 0",
            ));
        }

        if self.cache.max_size_mb == 0 {
            return Err(ConfigValidationError::InvalidCache(
                "max_size_mb cannot be 0",
            ));
        }

        if !matches!(self.compression.level, 1..=9) {
            return Err(ConfigValidationError::InvalidCompression(
                "compression level must be between 1 and 9".to_string(),
            ));
        }

        Ok(())
    }

    /// Update configuration with new values
    pub fn update(
        &mut self,
        new_config: RuntimeConfiguration,
    ) -> Result<(), ConfigValidationError> {
        new_config.validate()?;
        *self = new_config;
        self.updated_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Ok(())
    }

    /// Get network configuration
    pub fn network_config(&self) -> &NetworkConfig {
        &self.network
    }

    /// Get compression configuration
    pub fn compression_config(&self) -> &CompressionConfig {
        &self.compression
    }

    /// Get cache configuration
    pub fn cache_config(&self) -> &CacheConfig {
        &self.cache
    }

    /// Get ML configuration
    pub fn ml_config(&self) -> &MLConfig {
        &self.ml
    }

    /// Get security configuration
    pub fn security_config(&self) -> &SecurityConfig {
        &self.security
    }
}

/// Configuration validation error
#[derive(Debug)]
pub enum ConfigValidationError {
    InvalidNetwork(String),
    InvalidCompression(String),
    InvalidCache(String),
    InvalidML(String),
    InvalidSecurity(String),
}

impl fmt::Display for ConfigValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigValidationError::InvalidNetwork(msg) => {
                write!(f, "Invalid network config: {}", msg)
            }
            ConfigValidationError::InvalidCompression(msg) => {
                write!(f, "Invalid compression config: {}", msg)
            }
            ConfigValidationError::InvalidCache(msg) => write!(f, "Invalid cache config: {}", msg),
            ConfigValidationError::InvalidML(msg) => write!(f, "Invalid ML config: {}", msg),
            ConfigValidationError::InvalidSecurity(msg) => {
                write!(f, "Invalid security config: {}", msg)
            }
        }
    }
}

impl std::error::Error for ConfigValidationError {}

/// Configuration manager with thread-safe access
pub struct ConfigManager {
    config: Arc<RwLock<RuntimeConfiguration>>,
}

impl ConfigManager {
    /// Create new configuration manager
    pub fn new() -> Self {
        Self {
            config: Arc::new(RwLock::new(RuntimeConfiguration::default())),
        }
    }

    /// Get current configuration (read-only)
    pub fn get_config(&self) -> std::sync::RwLockReadGuard<'_, RuntimeConfiguration> {
        self.config.read().unwrap()
    }

    /// Update configuration
    pub fn update_config(
        &self,
        new_config: RuntimeConfiguration,
    ) -> Result<(), ConfigValidationError> {
        let mut config = self.config.write().unwrap();
        config.update(new_config)
    }

    /// Reset to default configuration
    pub fn reset_to_default(&self) -> Result<(), ConfigValidationError> {
        let mut config = self.config.write().unwrap();
        *config = RuntimeConfiguration::default();
        Ok(())
    }
}

impl Default for ConfigManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Global configuration instance
#[cfg(feature = "global-config")]
static CONFIG_MANAGER: std::sync::LazyLock<ConfigManager> =
    std::sync::LazyLock::new(|| ConfigManager::new());

/// Get global configuration manager
#[cfg(feature = "global-config")]
pub fn global_config() -> &'static ConfigManager {
    &CONFIG_MANAGER
}

/// Convenience function to get current configuration
#[cfg(feature = "global-config")]
pub fn get_global_config() -> std::sync::RwLockReadGuard<'static, RuntimeConfiguration> {
    global_config().get_config()
}

/// Create a new configuration manager (always available)
pub fn create_config_manager() -> ConfigManager {
    ConfigManager::new()
}
