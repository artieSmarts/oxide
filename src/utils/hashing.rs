//! Centralized Hashing Module
//!
//! Consolidates all SHA-256 and hashing implementations across Oxide.
//! This eliminates duplicate hashing code while maintaining performance.

use crate::custom_sha2;
use crate::error_unified::{OxideError, OxideResult};
use crate::unified::ai_ml::ComponentHealth;
use crate::unified::utils::UtilsMetrics;

/// Hash data using SHA-256
pub fn sha256_hash(data: &[u8]) -> OxideResult<Vec<u8>> {
    let result = custom_sha2::sha256(data);
    Ok(result.to_vec())
}

/// Global SHA-256 hash function
pub fn global_sha256_hash(data: &[u8]) -> Result<[u8; 32], HashingError> {
    Ok(custom_sha2::sha256(data))
}

/// SHA-256 hash as hex string
pub fn sha256_hex(data: &[u8]) -> Result<String, HashingError> {
    let hash = global_sha256_hash(data)?;
    Ok(hash.iter().map(|b| format!("{:02x}", b)).collect())
}

/// Hashing error type
#[derive(Debug, Clone)]
pub enum HashingError {
    InvalidInput(String),
    HashComputationFailed(String),
    UnsupportedAlgorithm(String),
}

impl std::fmt::Display for HashingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HashingError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            HashingError::HashComputationFailed(msg) => {
                write!(f, "Hash computation failed: {}", msg)
            }
            HashingError::UnsupportedAlgorithm(msg) => write!(f, "Unsupported algorithm: {}", msg),
        }
    }
}

impl std::error::Error for HashingError {}

/// Centralized hashing service
pub struct CentralizedHashingService;

impl CentralizedHashingService {
    pub fn new() -> Self {
        CentralizedHashingService
    }

    /// Compute SHA-256 hash
    pub fn sha256_hash(&self, data: &[u8]) -> Result<[u8; 32], HashingError> {
        Ok(custom_sha2::sha256(data))
    }

    /// Compute SHA-256 hash and return as Vec<u8>
    pub fn sha256_hash_vec(&self, data: &[u8]) -> Result<Vec<u8>, HashingError> {
        Ok(custom_sha2::sha256(data).to_vec())
    }

    /// Streaming hash computation
    pub fn sha256_hash_streaming<R: std::io::Read>(
        &self,
        mut reader: R,
    ) -> Result<[u8; 32], HashingError> {
        let mut hasher = custom_sha2::Sha256::new();
        let mut buffer = vec![0u8; 8192];

        loop {
            let bytes_read = reader
                .read(&mut buffer)
                .map_err(|e| HashingError::HashComputationFailed(e.to_string()))?;

            if bytes_read == 0 {
                break;
            }

            hasher.update(&buffer[..bytes_read]);
        }

        Ok(hasher.finalize())
    }

    /// Double SHA-256 (Bitcoin-style)
    pub fn double_sha256(&self, data: &[u8]) -> Result<[u8; 32], HashingError> {
        let first_hash = custom_sha2::sha256(data);
        Ok(custom_sha2::sha256(&first_hash))
    }

    /// HMAC-SHA256
    pub fn hmac_sha256(&self, key: &[u8], data: &[u8]) -> Result<[u8; 32], HashingError> {
        use crate::custom_hmac;
        let result = custom_hmac::hmac_sha256(key, data)
            .map_err(|e| HashingError::HashComputationFailed(e.to_string()))?;
        Ok(result.into_bytes())
    }
}

impl Default for CentralizedHashingService {
    fn default() -> Self {
        Self::new()
    }
}

/// Incremental SHA-256 hasher
pub struct IncrementalSha256 {
    hasher: custom_sha2::Sha256,
}

impl IncrementalSha256 {
    pub fn new() -> Self {
        IncrementalSha256 {
            hasher: custom_sha2::Sha256::new(),
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    pub fn finalize(self) -> [u8; 32] {
        self.hasher.finalize()
    }

    pub fn finalize_reset(&mut self) -> [u8; 32] {
        let result = self.hasher.clone().finalize();
        *self = IncrementalSha256::new();
        result
    }
}

impl Default for IncrementalSha256 {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience functions module
pub mod convenience {
    use super::*;

    /// Quick SHA-256 hash
    pub fn quick_sha256(data: &[u8]) -> [u8; 32] {
        global_sha256_hash(data).unwrap_or([0; 32])
    }

    /// SHA-256 as hex string
    pub fn sha256_hex(data: &[u8]) -> Result<String, HashingError> {
        let hash = global_sha256_hash(data)?;
        Ok(hash.iter().map(|b| format!("{:02x}", b)).collect())
    }

    /// SHA-256 as hex string from string input
    pub fn sha256_string(s: &str) -> Result<String, HashingError> {
        sha256_hex(s.as_bytes())
    }

    /// SHA-256 as hex string from string input (alias)
    pub fn sha256_string_hex(s: &str) -> Result<String, HashingError> {
        sha256_hex(s.as_bytes())
    }

    /// Secure random hash
    pub fn secure_random_hash() -> Result<[u8; 32], HashingError> {
        use crate::custom_rand_enhanced::{EnhancedRng, thread_rng};
        let mut rng = thread_rng();
        let mut data = vec![0u8; 32];
        rng.fill_bytes(&mut data);
        global_sha256_hash(&data)
    }
}

/// Hashing configuration
#[derive(Debug, Clone, Default)]
pub struct HashingConfig {
    pub algorithm: String,
    pub output_length: usize,
    pub use_salted: bool,
    pub salt: Option<Vec<u8>>,
}

/// Hashing metrics for performance monitoring
#[derive(Debug, Clone, Default)]
pub struct HashingMetrics {
    pub total_hashes: u64,
    pub total_bytes_hashed: u64,
    pub average_hash_time_us: f64,
    pub algorithm_used: String,
}

/// Centralized hashing manager for unified access
pub struct HashingManager {
    service: CentralizedHashingService,
    config: HashingConfig,
    metrics: std::sync::Arc<std::sync::Mutex<HashingMetrics>>,
}

impl HashingManager {
    pub fn new() -> Self {
        Self {
            service: CentralizedHashingService::new(),
            config: HashingConfig::default(),
            metrics: std::sync::Arc::new(std::sync::Mutex::new(HashingMetrics::default())),
        }
    }

    pub fn with_config(config: &HashingConfig) -> Self {
        Self {
            service: CentralizedHashingService::new(),
            config: config.clone(),
            metrics: std::sync::Arc::new(std::sync::Mutex::new(HashingMetrics::default())),
        }
    }

    pub async fn initialize(&mut self) -> Result<(), crate::error_unified::OxideError> {
        Ok(())
    }

    pub async fn shutdown(&self) -> Result<(), crate::error_unified::OxideError> {
        Ok(())
    }

    pub fn update_config(
        &mut self,
        config: HashingConfig,
    ) -> Result<(), crate::error_unified::OxideError> {
        self.config = config;
        Ok(())
    }

    pub async fn health_check(&self) -> Result<ComponentHealth, OxideError> {
        let metrics = self.metrics.lock().unwrap();
        Ok(ComponentHealth {
            component_name: "HashingManager".to_string(),
            is_healthy: true,
            last_check: std::time::Instant::now(),
            status_message: format!("Hashed {} bytes", metrics.total_bytes_hashed),
            metrics: UtilsMetrics::Hashing(metrics.clone()),
        })
    }
}

/// Create a composite hash from multiple inputs
pub fn composite_hash(inputs: &[&[u8]]) -> Result<[u8; 32], HashingError> {
    let mut hasher = custom_sha2::Sha256::new();
    for &input in inputs {
        hasher.update(input);
    }
    Ok(hasher.finalize())
}
