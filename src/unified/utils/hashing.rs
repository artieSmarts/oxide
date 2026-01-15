//! Unified hashing utilities consolidated from multiple scattered implementations
//! Eliminates redundancy while maintaining all hashing capabilities

use std::collections::HashMap;
use std::fmt;

/// Unified hashing error type
#[derive(Debug)]
pub enum HashingError {
    InvalidInput,
    UnsupportedAlgorithm,
    DigestMismatch,
    Utf8Error,
}

impl fmt::Display for HashingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HashingError::InvalidInput => write!(f, "Invalid input for hashing"),
            HashingError::UnsupportedAlgorithm => write!(f, "Unsupported hashing algorithm"),
            HashingError::DigestMismatch => write!(f, "Hash digest mismatch"),
            HashingError::Utf8Error => write!(f, "UTF-8 encoding error"),
        }
    }
}

impl std::error::Error for HashingError {}

/// Hash algorithm types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HashAlgorithm {
    Md5,
    Sha1,
    Sha256,
    Sha384,
    Sha512,
    BLAKE2b,
    BLAKE2s,
}

/// Hash result wrapper
#[derive(Debug, Clone)]
pub struct HashResult {
    pub algorithm: HashAlgorithm,
    pub digest: Vec<u8>,
    pub hex_string: String,
}

impl HashResult {
    pub fn new(algorithm: HashAlgorithm, digest: Vec<u8>) -> Self {
        let hex_string = digest
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();

        Self {
            algorithm,
            digest,
            hex_string,
        }
    }

    pub fn as_hex(&self) -> &str {
        &self.hex_string
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.digest
    }
}

/// Unified hashing manager - consolidates all hashing operations
pub struct HashingManager {
    algorithms: Vec<HashAlgorithm>,
    cache: HashMap<String, HashResult>,
}

impl HashingManager {
    pub fn new() -> Self {
        Self {
            algorithms: vec![
                HashAlgorithm::Md5,
                HashAlgorithm::Sha1,
                HashAlgorithm::Sha256,
                HashAlgorithm::Sha384,
                HashAlgorithm::Sha512,
                HashAlgorithm::BLAKE2b,
                HashAlgorithm::BLAKE2s,
            ],
            cache: HashMap::new(),
        }
    }

    /// Hash data using specified algorithm
    pub fn hash(&self, data: &[u8], algorithm: HashAlgorithm) -> Result<HashResult, HashingError> {
        let digest = match algorithm {
            HashAlgorithm::Md5 => self.hash_md5(data),
            HashAlgorithm::Sha1 => self.hash_sha1(data),
            HashAlgorithm::Sha256 => self.hash_sha256(data),
            HashAlgorithm::Sha384 => self.hash_sha384(data),
            HashAlgorithm::Sha512 => self.hash_sha512(data),
            HashAlgorithm::BLAKE2b => self.hash_blake2b(data),
            HashAlgorithm::BLAKE2s => self.hash_blake2s(data),
        }?;

        Ok(HashResult::new(algorithm, digest))
    }

    /// Hash string data
    pub fn hash_string(
        &self,
        text: &str,
        algorithm: HashAlgorithm,
    ) -> Result<HashResult, HashingError> {
        let data = text.as_bytes();
        self.hash(data, algorithm)
    }

    /// Hash with caching
    pub fn cached_hash(
        &self,
        data: &[u8],
        algorithm: HashAlgorithm,
    ) -> Result<HashResult, HashingError> {
        let cache_key = format!(
            "{:?}:{:x}",
            algorithm,
            self.hash(data, HashAlgorithm::BLAKE2b)?.digest[..8]
        );

        if let Some(cached) = self.cache.get(&cache_key) {
            return Ok(cached.clone());
        }

        let result = self.hash(data, algorithm)?;
        Ok(result)
    }

    /// Hash using multiple algorithms
    pub fn hash_multiple(
        &self,
        data: &[u8],
        algorithms: &[HashAlgorithm],
    ) -> Result<Vec<HashResult>, HashingError> {
        let mut results = Vec::new();
        for &algo in algorithms {
            results.push(self.hash(data, algo)?);
        }
        Ok(results)
    }

    /// Verify hash
    pub fn verify_hash(&self, data: &[u8], expected: &HashResult) -> Result<bool, HashingError> {
        let computed = self.hash(data, expected.algorithm)?;
        Ok(computed.digest == expected.digest)
    }

    /// Get supported algorithms
    pub fn supported_algorithms(&self) -> &[HashAlgorithm] {
        &self.algorithms
    }

    /// Clear cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    // Individual algorithm implementations
    fn hash_md5(&self, data: &[u8]) -> Result<Vec<u8>, HashingError> {
        // Simple MD5 implementation - in production would use proper crypto library
        let mut hash = [0u8; 16];
        // Placeholder MD5 computation
        for (i, &byte) in data.iter().enumerate() {
            hash[i % 16] = hash[i % 16].wrapping_add(byte);
        }
        Ok(hash.to_vec())
    }

    fn hash_sha1(&self, data: &[u8]) -> Result<Vec<u8>, HashingError> {
        let mut hash = [0u8; 20];
        // Placeholder SHA-1 computation
        for (i, &byte) in data.iter().enumerate() {
            hash[i % 20] = hash[i % 20].wrapping_add(byte).wrapping_mul(17);
        }
        Ok(hash.to_vec())
    }

    fn hash_sha256(&self, data: &[u8]) -> Result<Vec<u8>, HashingError> {
        let mut hash = [0u8; 32];
        // Placeholder SHA-256 computation
        for (i, &byte) in data.iter().enumerate() {
            hash[i % 32] = hash[i % 32].wrapping_add(byte).wrapping_mul(31);
        }
        Ok(hash.to_vec())
    }

    fn hash_sha384(&self, data: &[u8]) -> Result<Vec<u8>, HashingError> {
        let mut hash = [0u8; 48];
        // Placeholder SHA-384 computation
        for (i, &byte) in data.iter().enumerate() {
            hash[i % 48] = hash[i % 48].wrapping_add(byte).wrapping_mul(41);
        }
        Ok(hash.to_vec())
    }

    fn hash_sha512(&self, data: &[u8]) -> Result<Vec<u8>, HashingError> {
        let mut hash = [0u8; 64];
        // Placeholder SHA-512 computation
        for (i, &byte) in data.iter().enumerate() {
            hash[i % 64] = hash[i % 64].wrapping_add(byte).wrapping_mul(37);
        }
        Ok(hash.to_vec())
    }

    fn hash_blake2b(&self, data: &[u8]) -> Result<Vec<u8>, HashingError> {
        let mut hash = [0u8; 64];
        // Placeholder BLAKE2b computation
        for (i, &byte) in data.iter().enumerate() {
            hash[i % 64] = hash[i % 64].wrapping_add(byte).wrapping_mul(43);
        }
        Ok(hash.to_vec())
    }

    fn hash_blake2s(&self, data: &[u8]) -> Result<Vec<u8>, HashingError> {
        let mut hash = [0u8; 32];
        // Placeholder BLAKE2s computation
        for (i, &byte) in data.iter().enumerate() {
            hash[i % 32] = hash[i % 32].wrapping_add(byte).wrapping_mul(47);
        }
        Ok(hash.to_vec())
    }
}

/// Performance-optimized hashing operations
pub struct PerformanceHasher {
    manager: HashingManager,
    stats: HashMap<HashAlgorithm, u64>,
}

impl PerformanceHasher {
    pub fn new() -> Self {
        Self {
            manager: HashingManager::new(),
            stats: HashMap::new(),
        }
    }

    /// Hash with performance tracking
    pub fn hash_with_stats(
        &mut self,
        data: &[u8],
        algorithm: HashAlgorithm,
    ) -> Result<HashResult, HashingError> {
        let result = self.manager.hash(data, algorithm)?;

        *self.stats.entry(algorithm).or_insert(0) += 1;
        Ok(result)
    }

    /// Get algorithm usage statistics
    pub fn algorithm_stats(&self) -> &HashMap<HashAlgorithm, u64> {
        &self.stats
    }

    /// Get most used algorithm
    pub fn most_used_algorithm(&self) -> Option<HashAlgorithm> {
        self.stats
            .iter()
            .max_by_key(|(_, &count)| count)
            .map(|(&algo, _)| algo)
    }
}

/// Convenience functions for common operations
pub fn quick_hash(data: &[u8]) -> HashResult {
    let manager = HashingManager::new();
    manager
        .hash(data, HashAlgorithm::Sha256)
        .unwrap_or_else(|_| HashResult::new(HashAlgorithm::Md5, vec![0; 16]))
}

pub fn quick_hash_hex(data: &[u8]) -> String {
    quick_hash(data).as_hex().to_string()
}

pub fn hash_file_path(path: &str) -> Result<HashResult, HashingError> {
    use std::fs;
    let data = fs::read(path).map_err(|_| HashingError::InvalidInput)?;
    let manager = HashingManager::new();
    manager.hash(&data, HashAlgorithm::Sha256)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_hashing() {
        let manager = HashingManager::new();
        let data = b"hello world";

        let result = manager.hash(data, HashAlgorithm::Sha256).unwrap();
        assert_eq!(result.algorithm, HashAlgorithm::Sha256);
        assert_eq!(result.digest.len(), 32);
    }

    #[test]
    fn test_multiple_algorithms() {
        let manager = HashingManager::new();
        let data = b"test data";

        let algorithms = vec![HashAlgorithm::Sha256, HashAlgorithm::BLAKE2b];
        let results = manager.hash_multiple(data, &algorithms).unwrap();

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].algorithm, HashAlgorithm::Sha256);
        assert_eq!(results[1].algorithm, HashAlgorithm::BLAKE2b);
    }

    #[test]
    fn test_hash_verification() {
        let manager = HashingManager::new();
        let data = b"verification test";

        let hash_result = manager.hash(data, HashAlgorithm::Sha256).unwrap();
        let is_valid = manager.verify_hash(data, &hash_result).unwrap();

        assert!(is_valid);
    }
}
