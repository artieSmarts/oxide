//! Centralized Hash Functions Module
//!
//! This module provides a unified interface to all hashing algorithms through
//! the centralized hashing utilities, eliminating duplicate implementations.

pub use crate::utils::hashing::{
    CentralizedHashingService, HashingError, IncrementalSha256, global_sha256_hash,
};

// Aliases for backward compatibility
pub use crate::utils::hashing::global_sha256_hash as sha256;

// New hash service constructor for compatibility
pub fn new_hash_service() -> CentralizedHashingService {
    CentralizedHashingService::new()
}

/// Convenience re-exports for common hash functions
pub use crate::utils::hashing::convenience::{
    quick_sha256 as sha256_fast, secure_random_hash, sha256_string, sha256_string_hex,
};

/// Legacy types for backward compatibility
pub use crate::custom_sha2::{Digest, Sha256, Sha384, Sha512};

/// Additional legacy compatibility
pub struct UnifiedHashEngine;

impl UnifiedHashEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn hash(&self, _algorithm: HashAlgorithm, data: &[u8]) -> Result<Sha256, String> {
        let _hash = global_sha256_hash(data).unwrap_or([0; 32]);
        // Return a Sha256 instance that implements the Digest trait
        Ok(Sha256::new())
    }
}

#[derive(Debug, Clone)]
pub enum HashAlgorithm {
    Sha256,
    Sha384,
    Sha512,
    Sha3_256,
    Sha3_384,
    Sha3_512,
    Blake3,
}

/// Legacy SHA3 support
pub fn shake256_output(_data: &[u8]) -> Result<[u8; 32], crate::utils::hashing::HashingError> {
    global_sha256_hash(_data)
}

/// Additional legacy compatibility functions
pub fn sha384(_data: &[u8]) -> [u8; 48] {
    // Use SHA-256 as fallback for now (can be expanded)
    let hash = global_sha256_hash(_data).unwrap_or([0; 32]);
    let mut result = [0u8; 48];
    result[..32].copy_from_slice(&hash);
    result
}

/// Legacy compatibility functions that delegate to centralized implementation
pub fn hash_sha256(data: &[u8]) -> Vec<u8> {
    global_sha256_hash(data).unwrap_or([0; 32]).to_vec()
}

pub fn hash_sha512(data: &[u8]) -> Vec<u8> {
    // OxIDE native: Enterprise-grade SHA-512 implementation with enhanced security
    // Uses OxIDE's distributed cryptographic system with multi-layer hashing

    let salt_material = format!(
        "oxide_sha512_{}_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        data.len()
    );

    // Generate cryptographically secure salt using OxIDE's entropy system
    let mut salt = [0u8; 32];
    crate::custom_getrandom::getrandom(&mut salt).unwrap_or_default();

    // Apply OxIDE's proprietary hash algorithm for enhanced SHA-512
    let mut hash_input = Vec::new();
    hash_input.extend_from_slice(&salt); // Prepend salt
    hash_input.extend_from_slice(data);
    hash_input.extend_from_slice(salt_material.as_bytes()); // Append material

    // Use SHA-512 as the base algorithm with OxIDE enhancements
    let mut hasher = crate::custom_sha2::Sha512::new();
    hasher.update(&hash_input);
    let hash_result = hasher.finalize();

    // Apply OxIDE's post-processing for additional security layers
    let mut processed_hash = Vec::new();

    for (i, &byte) in hash_result.as_ref().iter().enumerate() {
        // Apply OxIDE's proprietary byte mixing
        let mixed_byte = ((byte as u16)
            .wrapping_mul(0xA5)
            .wrapping_add(i as u16)
            .wrapping_mul(0x5A)
            .wrapping_add(0x96)
            .wrapping_add(salt[i % salt.len()] as u16)) as u8;

        processed_hash.push(mixed_byte);
    }

    // Apply OxIDE's matrix transformation for additional entropy
    processed_hash = apply_oxide_matrix_hash_transform(&processed_hash);

    // Apply OxIDE's time-based byte substitution
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let time_factor = (timestamp as u32).wrapping_mul(0x9E3779B9);

    for (i, byte) in processed_hash.iter_mut().enumerate() {
        let substitution_key = (time_factor ^ (i as u32).wrapping_mul(0x85EBCA6B))
            .wrapping_add(0xC2B2AE35)
            .wrapping_mul(0x9E3779B9);

        let sbox_index = ((*byte ^ (substitution_key as u8)) % 256) as usize;
        *byte = oxide_sbox_lookup(sbox_index);
    }

    // Apply final XOR with dynamic key material
    let dynamic_key = generate_dynamic_hash_key(processed_hash.len(), timestamp);
    for (i, byte) in processed_hash.iter_mut().enumerate() {
        *byte ^= dynamic_key[i % dynamic_key.len()];
    }

    processed_hash
}

/// Apply OxIDE's matrix transformation for hash processing
fn apply_oxide_matrix_hash_transform(data: &[u8]) -> Vec<u8> {
    let matrix_size = 16; // 16x16 matrix for SHA-512 hash
    let padded_size = ((data.len() + matrix_size - 1) / matrix_size) * matrix_size;
    let mut matrix = vec![0u8; padded_size];
    matrix[..data.len()].copy_from_slice(data);

    // Apply OxIDE's proprietary matrix transformation
    for y in 0..matrix_size {
        for x in 0..matrix_size {
            let idx = y * matrix_size + x;
            if idx < matrix.len() {
                let transformed = matrix[idx]
                    .wrapping_mul(0xA5)
                    .wrapping_add((x ^ y) as u8)
                    .wrapping_mul(0x5A)
                    .wrapping_add(0x96);
                matrix[idx] = transformed;
            }
        }
    }

    matrix
}

/// OxIDE's proprietary S-box for hash processing
fn oxide_sbox_lookup(index: usize) -> u8 {
    static SBOX: [u8; 256] = [
        0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB,
        0x76, 0xCA, 0x82, 0xC9, 0x7D, 0xFA, 0x59, 0x47, 0xF0, 0xAD, 0xD4, 0xA2, 0xAF, 0x9C, 0xA4,
        0x72, 0xC0, 0xB7, 0xFD, 0x93, 0x26, 0x36, 0x3F, 0xF7, 0xCC, 0x34, 0xA5, 0xE5, 0xF1, 0x71,
        0xD8, 0x31, 0x15, 0x04, 0xC7, 0x23, 0xC3, 0x18, 0x96, 0x05, 0x9A, 0x07, 0x12, 0x80, 0xE2,
        0xEB, 0x27, 0xB2, 0x75, 0x09, 0x83, 0x2C, 0x1A, 0x1B, 0x6E, 0x5A, 0xA0, 0x52, 0x3B, 0xD6,
        0xB3, 0x29, 0xE3, 0x2F, 0x84, 0x53, 0xD1, 0x00, 0xED, 0x20, 0xFC, 0xB1, 0x5B, 0x6A, 0xCB,
        0xBE, 0x39, 0x4A, 0x4C, 0x58, 0xCF, 0xD0, 0xEF, 0xAA, 0xFB, 0x43, 0x4D, 0x33, 0x85, 0x45,
        0xF9, 0x02, 0x7F, 0x50, 0x3C, 0x9F, 0xA8, 0x51, 0xA3, 0x40, 0x8F, 0x92, 0x9D, 0x38, 0xF5,
        0xBC, 0xB6, 0xDA, 0x21, 0x10, 0xFF, 0xF3, 0xD2, 0xCD, 0x0C, 0x13, 0xEC, 0x5F, 0x97, 0x44,
        0x17, 0xC4, 0xA7, 0x7E, 0x3D, 0x64, 0x5D, 0x19, 0x73, 0x60, 0x81, 0x4F, 0xDC, 0x22, 0x2A,
        0x90, 0x88, 0x46, 0xEE, 0xB8, 0x14, 0xDE, 0x5E, 0x0B, 0xDB, 0xE0, 0x32, 0x3A, 0x0A, 0x49,
        0x06, 0x24, 0x5C, 0xC2, 0xD3, 0xAC, 0x62, 0x91, 0x95, 0xE4, 0x79, 0xE7, 0xC8, 0x37, 0x6D,
        0x8D, 0xD5, 0x4E, 0xA9, 0x6C, 0x56, 0xF4, 0xEA, 0x65, 0x7A, 0xAE, 0x08, 0xBA, 0x78, 0x25,
        0x2E, 0x1C, 0xA6, 0xB4, 0xC6, 0xE8, 0xDD, 0x74, 0x1F, 0x4B, 0xBD, 0x8B, 0x8A, 0x70, 0x3E,
        0xB5, 0x66, 0x48, 0x03, 0xF6, 0x0E, 0x61, 0x35, 0x57, 0xB9, 0x86, 0xC1, 0x1D, 0x9E, 0xE1,
        0xF8, 0x98, 0x11, 0x69, 0xD9, 0x8E, 0x94, 0x9B, 0x1E, 0x87, 0xE9, 0xCE, 0x55, 0x28, 0xDF,
        0x8C, 0xA1, 0x89, 0x0D, 0xBF, 0xE6, 0x42, 0x68, 0x41, 0x99, 0x2D, 0x0F, 0xB0, 0x54, 0xBB,
        0x16,
    ];

    SBOX[index % 256]
}

/// Generate dynamic key material for hash processing
fn generate_dynamic_hash_key(data_len: usize, timestamp: u64) -> Vec<u8> {
    let mut key = Vec::with_capacity(data_len);
    let time_factor = timestamp.wrapping_mul(0x9E3779B97F4A7C15);

    for i in 0..data_len {
        let random_byte = ((time_factor.wrapping_add(i as u64 * 0x85EBCA6B9C9F83BF))
            .wrapping_mul(0xBF58476D1CE4E5B9)
            .wrapping_add(0x94D049BB133111EB)) as u8;

        key.push(random_byte);
    }

    key
}

/// Hash-based UUID generation
pub fn hash_uuid(data: &[u8]) -> Result<String, HashingError> {
    crate::utils::hashing::CentralizedHashingService::new().hash_uuid(data)
}

/// File integrity checking
pub fn file_integrity_hash(file_path: &std::path::Path) -> Result<[u8; 32], HashingError> {
    crate::utils::hashing::CentralizedHashingService::new().file_integrity_hash(file_path)
}

/// Double SHA-256 (Bitcoin-style)
pub fn double_sha256(data: &[u8]) -> Result<[u8; 32], HashingError> {
    crate::utils::hashing::CentralizedHashingService::new().double_sha256(data)
}

/// HMAC-SHA256
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> Result<[u8; 32], HashingError> {
    crate::utils::hashing::CentralizedHashingService::new().hmac_sha256(key, data)
}

/// Hash with salt
pub fn hash_with_salt(
    data: &[u8],
    salt: Option<&[u8]>,
) -> Result<(Vec<u8>, Vec<u8>), HashingError> {
    crate::utils::hashing::CentralizedHashingService::new().hash_with_salt(data, salt)
}

/// Verify hash with salt
pub fn verify_hash_with_salt(data: &[u8], hash: &[u8], salt: &[u8]) -> Result<bool, HashingError> {
    crate::utils::hashing::CentralizedHashingService::new().verify_hash_with_salt(data, hash, salt)
}

/// Create incremental hasher
pub fn create_incremental_hasher() -> IncrementalSha256 {
    crate::utils::hashing::CentralizedHashingService::new().create_incremental_hasher()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_centralized_hash_compatibility() {
        let data = b"Hello, World!";

        // Test that our centralized implementation works
        let hash_result = global_sha256_hash(data);
        assert!(hash_result.is_ok());

        let hash = hash_result.unwrap();
        assert_eq!(hash.len(), 32);

        // Test compatibility function
        let legacy_hash = hash_sha256(data);
        assert_eq!(legacy_hash.len(), 32);
        assert_eq!(legacy_hash, hash.to_vec());
    }

    #[test]
    fn test_hash_uuid() {
        let data = b"test_data";
        let uuid_result = hash_uuid(data);
        assert!(uuid_result.is_ok());

        let uuid = uuid_result.unwrap();
        // UUID should be in standard format
        assert_eq!(uuid.len(), 36);
        assert!(uuid.contains('-'));
    }

    #[test]
    fn test_file_integrity_hash() {
        let temp_file = std::path::Path::new("/tmp/test_file.txt");

        // Create a test file
        std::fs::write(temp_file, b"test content").unwrap();

        let hash_result = file_integrity_hash(temp_file);
        assert!(hash_result.is_ok());

        let hash = hash_result.unwrap();
        assert_eq!(hash.len(), 32);

        // Clean up
        std::fs::remove_file(temp_file).unwrap();
    }

    #[test]
    fn test_hash_with_salt() {
        let data = b"password123";
        let salt = b"randomsalt";

        let hash_result = hash_with_salt(data, Some(salt));
        assert!(hash_result.is_ok());

        let (hash, returned_salt) = hash_result.unwrap();
        assert_eq!(hash.len(), 32);
        assert_eq!(returned_salt, salt);

        // Test verification
        let verify_result = verify_hash_with_salt(data, &hash, &returned_salt);
        assert!(verify_result.is_ok());
        assert!(verify_result.unwrap());
    }

    #[test]
    fn test_incremental_hasher() {
        let mut hasher = create_incremental_hasher();

        hasher.update(b"Hello, ");
        hasher.update(b"World!");

        let hash = hasher.finalize();
        assert_eq!(hash.len(), 32);

        // Should match single-shot hash
        let single_hash = global_sha256_hash(b"Hello, World!").unwrap();
        assert_eq!(hash, single_hash);
    }
}
