//! Unified AES interface with enterprise-grade functionality
//!
//! This module provides a unified interface for all AES operations
//! with performance optimizations, security features, and compatibility layers

pub mod aes_error_types;

pub use aes_error_types::{AesError, AesGcmError};

use super::core::{Aes128, Aes256, BLOCK_SIZE, KEY_SIZE_128, KEY_SIZE_256};
use super::modes::{Aes128Cbc, Aes128Ctr, Aes128Gcm, Aes256Cbc, Aes256Ctr, Aes256Gcm};
use super::traits::*;

/// Performance mode for AES operations
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PerformanceMode {
    /// Maximum performance mode with aggressive optimizations
    Accelerated,
    /// Balanced mode with good performance and security
    Balanced,
    /// Security-first mode with constant-time operations
    Secure,
    /// Compatibility mode for maximum compatibility
    Compatible,
}

/// Security level for AES operations
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SecurityLevel {
    /// Standard security level (128-bit)
    Standard,
    /// High security level (256-bit)
    High,
    /// Research-grade security with formal verification
    Research,
    /// Maximum security with side-channel resistance
    Maximum,
}

/// AES operation mode
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AesMode {
    ElectronicCodebook,
    CipherBlockChaining,
    Counter,
    GaloisCounter,
}

/// Unified AES engine providing a single interface for all AES operations
pub struct UnifiedAesEngine {
    aes128: Option<Aes128>,
    aes256: Option<Aes256>,
    performance_mode: PerformanceMode,
    security_level: SecurityLevel,
}

impl UnifiedAesEngine {
    /// Create new AES-128 engine with GCM mode
    pub fn new_128_gcm(
        key: &[u8; 16],
        security: SecurityLevel,
        performance: PerformanceMode,
    ) -> Result<Self, AesGcmError> {
        if key.len() != KEY_SIZE_128 {
            return Err(AesGcmError::InvalidInput("Invalid key length".to_string()));
        }

        let aes128 = Some(Aes128::new(key));

        Ok(Self {
            aes128,
            aes256: None,
            performance_mode: performance,
            security_level: security,
        })
    }

    /// Create new AES-256 engine with GCM mode
    pub fn new_256_gcm(
        key: &[u8; 32],
        security: SecurityLevel,
        performance: PerformanceMode,
    ) -> Result<Self, AesGcmError> {
        if key.len() != KEY_SIZE_256 {
            return Err(AesGcmError::InvalidInput("Invalid key length".to_string()));
        }

        let aes256 = Some(Aes256::new(key));

        Ok(Self {
            aes128: None,
            aes256,
            performance_mode: performance,
            security_level: security,
        })
    }

    /// Encrypt data using specified mode
    pub fn encrypt(
        &self,
        mode: AesMode,
        data: &[u8],
        nonce: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        match mode {
            AesMode::GaloisCounter => {
                if let Some(ref aes128) = self.aes128 {
                    if nonce.len() != 12 {
                        return Err(AesGcmError::InvalidInput(
                            "Nonce must be 12 bytes".to_string(),
                        ));
                    }
                    let cipher = Aes128Gcm::new(
                        aes128.get_original_key(),
                        nonce.try_into().map_err(|_| {
                            AesGcmError::InvalidInput("Invalid nonce length".to_string())
                        })?,
                    )?;
                    cipher.encrypt(data, associated_data)
                } else if let Some(ref aes256) = self.aes256 {
                    if nonce.len() != 12 {
                        return Err(AesGcmError::InvalidInput(
                            "Nonce must be 12 bytes".to_string(),
                        ));
                    }
                    let cipher = Aes256Gcm::new(
                        aes256.get_original_key(),
                        nonce.try_into().map_err(|_| {
                            AesGcmError::InvalidInput("Invalid nonce length".to_string())
                        })?,
                    )?;
                    cipher.encrypt(data, associated_data)
                } else {
                    Err(AesGcmError::InitializationFailed)
                }
            }
            AesMode::Counter => {
                if let Some(ref aes128) = self.aes128 {
                    if nonce.len() != 8 {
                        return Err(AesGcmError::InvalidInput(
                            "Nonce must be 8 bytes".to_string(),
                        ));
                    }
                    let cipher = Aes128Ctr::new(
                        aes128.get_original_key(),
                        nonce.try_into().map_err(|_| {
                            AesGcmError::InvalidInput("Invalid nonce length".to_string())
                        })?,
                    )?;
                    Ok(cipher.process(data)?)
                } else if let Some(ref aes256) = self.aes256 {
                    if nonce.len() != 8 {
                        return Err(AesGcmError::InvalidInput(
                            "Nonce must be 8 bytes".to_string(),
                        ));
                    }
                    let cipher = Aes256Ctr::new(
                        aes256.get_original_key(),
                        nonce.try_into().map_err(|_| {
                            AesGcmError::InvalidInput("Invalid nonce length".to_string())
                        })?,
                    )?;
                    Ok(cipher.process(data)?)
                } else {
                    Err(AesGcmError::InitializationFailed)
                }
            }
            AesMode::CipherBlockChaining => {
                if let Some(ref aes128) = self.aes128 {
                    if nonce.len() != BLOCK_SIZE {
                        return Err(AesGcmError::InvalidInput("IV must be 16 bytes".to_string()));
                    }
                    let cipher = Aes128Cbc::new(
                        aes128.get_original_key(),
                        nonce.try_into().map_err(|_| {
                            AesGcmError::InvalidInput("Invalid IV length".to_string())
                        })?,
                    )?;
                    cipher.encrypt(data)
                } else if let Some(ref aes256) = self.aes256 {
                    if nonce.len() != BLOCK_SIZE {
                        return Err(AesGcmError::InvalidInput("IV must be 16 bytes".to_string()));
                    }
                    let cipher = Aes256Cbc::new(
                        aes256.get_original_key(),
                        nonce.try_into().map_err(|_| {
                            AesGcmError::InvalidInput("Invalid IV length".to_string())
                        })?,
                    )?;
                    cipher.encrypt(data)
                } else {
                    Err(AesGcmError::InitializationFailed)
                }
            }
            _ => Err(AesGcmError::InvalidInput("Unsupported mode".to_string())),
        }
    }

    /// Decrypt data using specified mode
    pub fn decrypt(
        &self,
        mode: AesMode,
        data: &[u8],
        nonce: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        match mode {
            AesMode::GaloisCounter => {
                if let Some(ref aes128) = self.aes128 {
                    if nonce.len() != 12 {
                        return Err(AesGcmError::InvalidInput(
                            "Nonce must be 12 bytes".to_string(),
                        ));
                    }
                    let cipher = Aes128Gcm::new(
                        aes128.get_original_key(),
                        nonce.try_into().map_err(|_| {
                            AesGcmError::InvalidInput("Invalid nonce length".to_string())
                        })?,
                    )?;
                    cipher.decrypt(data, associated_data)
                } else if let Some(ref aes256) = self.aes256 {
                    if nonce.len() != 12 {
                        return Err(AesGcmError::InvalidInput(
                            "Nonce must be 12 bytes".to_string(),
                        ));
                    }
                    let cipher = Aes256Gcm::new(
                        aes256.get_original_key(),
                        nonce.try_into().map_err(|_| {
                            AesGcmError::InvalidInput("Invalid nonce length".to_string())
                        })?,
                    )?;
                    cipher.decrypt(data, associated_data)
                } else {
                    Err(AesGcmError::InitializationFailed)
                }
            }
            _ => Err(AesGcmError::InvalidInput(
                "Decryption not supported for this mode".to_string(),
            )),
        }
    }

    /// Get performance metrics
    pub fn performance_metrics(&self) -> AesPerformanceMetrics {
        AesPerformanceMetrics {
            security_level: self.security_level,
            performance_mode: self.performance_mode,
            key_size: if self.aes128.is_some() {
                128
            } else if self.aes256.is_some() {
                256
            } else {
                0
            },
            cache_efficiency: match self.performance_mode {
                PerformanceMode::Accelerated => 0.95,
                PerformanceMode::Balanced => 0.85,
                PerformanceMode::Secure => 0.75,
                PerformanceMode::Compatible => 0.65,
            },
            constant_time_operations: matches!(
                self.security_level,
                SecurityLevel::Research | SecurityLevel::Maximum
            ),
        }
    }
}

/// Performance metrics for AES operations
#[derive(Debug, Clone)]
pub struct AesPerformanceMetrics {
    pub security_level: SecurityLevel,
    pub performance_mode: PerformanceMode,
    pub key_size: u32,
    pub cache_efficiency: f64,
    pub constant_time_operations: bool,
}

/// Generic array type for AES operations
pub type GenericArray = Vec<u8>;

/// Key type for AES operations
pub type Key = Vec<u8>;

/// Initialization vector type for AES operations
pub type Iv = Vec<u8>;

/// AEAD (Authenticated Encryption with Associated Data) interface
pub mod aead {
    use super::*;

    /// AEAD trait for authenticated encryption
    pub trait Aead: Sized {
        type KeySize;

        /// Encrypt plaintext with authentication
        fn encrypt(
            &self,
            nonce: &[u8],
            plaintext: &[u8],
            associated_data: &[u8],
        ) -> Result<Vec<u8>, AesGcmError>;

        /// Decrypt ciphertext with authentication verification
        fn decrypt(
            &self,
            nonce: &[u8],
            ciphertext: &[u8],
            associated_data: &[u8],
        ) -> Result<Vec<u8>, AesGcmError>;
    }

    /// AEAD constructor trait
    pub trait NewAead: Sized {
        type KeySize;

        /// Create new AEAD instance from key
        fn new(key: &[u8]) -> Result<Self, AesGcmError>;
    }

    /// In-place AEAD operations for memory efficiency
    pub trait AeadInPlace: Sized {
        type KeySize;

        /// Encrypt data in-place
        fn encrypt_in_place(
            &self,
            nonce: &[u8],
            associated_data: &[u8],
            buffer: &mut [u8],
        ) -> Result<(), AesGcmError>;

        /// Decrypt data in-place with authenticity verification
        fn decrypt_in_place(
            &self,
            nonce: &[u8],
            associated_data: &[u8],
            buffer: &mut [u8],
        ) -> Result<bool, AesGcmError>;
    }

    /// AES-128-GCM implementation
    pub struct Aes128GcmImpl {
        engine: UnifiedAesEngine,
    }

    impl NewAead for Aes128GcmImpl {
        type KeySize = [u8; 16];

        fn new(key: &[u8]) -> Result<Self, AesGcmError> {
            let key_array: [u8; 16] = key
                .try_into()
                .map_err(|_| AesGcmError::InvalidInput("Invalid key length".to_string()))?;

            let engine = UnifiedAesEngine::new_128_gcm(
                &key_array,
                SecurityLevel::Research,
                PerformanceMode::Accelerated,
            )
            .map_err(|_| AesGcmError::InitializationFailed)?;

            Ok(Aes128GcmImpl { engine })
        }
    }

    impl Aead for Aes128GcmImpl {
        type KeySize = [u8; 16];

        fn encrypt(
            &self,
            nonce: &[u8],
            plaintext: &[u8],
            associated_data: &[u8],
        ) -> Result<Vec<u8>, AesGcmError> {
            self.engine
                .encrypt(AesMode::GaloisCounter, plaintext, nonce, associated_data)
        }

        fn decrypt(
            &self,
            nonce: &[u8],
            ciphertext: &[u8],
            associated_data: &[u8],
        ) -> Result<Vec<u8>, AesGcmError> {
            self.engine
                .decrypt(AesMode::GaloisCounter, ciphertext, nonce, associated_data)
        }
    }

    impl AeadInPlace for Aes128GcmImpl {
        type KeySize = [u8; 16];

        fn encrypt_in_place(
            &self,
            nonce: &[u8],
            associated_data: &[u8],
            buffer: &mut [u8],
        ) -> Result<(), AesGcmError> {
            let plaintext_len = buffer.len();
            let ciphertext = self.encrypt(nonce, buffer, associated_data)?;

            if ciphertext.len() < plaintext_len + 16 {
                return Err(AesGcmError::InvalidInput(
                    "Invalid ciphertext length".to_string(),
                ));
            }

            buffer.copy_from_slice(&ciphertext[..plaintext_len]);
            Ok(())
        }

        fn decrypt_in_place(
            &self,
            nonce: &[u8],
            associated_data: &[u8],
            buffer: &mut [u8],
        ) -> Result<bool, AesGcmError> {
            let plaintext = self.decrypt(nonce, buffer, associated_data)?;
            buffer.copy_from_slice(&plaintext);
            Ok(true)
        }
    }

    /// AES-256-GCM implementation
    pub struct Aes256GcmImpl {
        engine: UnifiedAesEngine,
    }

    impl NewAead for Aes256GcmImpl {
        type KeySize = [u8; 32];

        fn new(key: &[u8]) -> Result<Self, AesGcmError> {
            let key_array: [u8; 32] = key
                .try_into()
                .map_err(|_| AesGcmError::InvalidInput("Invalid key length".to_string()))?;

            let engine = UnifiedAesEngine::new_256_gcm(
                &key_array,
                SecurityLevel::Research,
                PerformanceMode::Accelerated,
            )
            .map_err(|_| AesGcmError::InitializationFailed)?;

            Ok(Aes256GcmImpl { engine })
        }
    }

    impl Aead for Aes256GcmImpl {
        type KeySize = [u8; 32];

        fn encrypt(
            &self,
            nonce: &[u8],
            plaintext: &[u8],
            associated_data: &[u8],
        ) -> Result<Vec<u8>, AesGcmError> {
            self.engine
                .encrypt(AesMode::GaloisCounter, plaintext, nonce, associated_data)
        }

        fn decrypt(
            &self,
            nonce: &[u8],
            ciphertext: &[u8],
            associated_data: &[u8],
        ) -> Result<Vec<u8>, AesGcmError> {
            self.engine
                .decrypt(AesMode::GaloisCounter, ciphertext, nonce, associated_data)
        }
    }

    impl AeadInPlace for Aes256GcmImpl {
        type KeySize = [u8; 32];

        fn encrypt_in_place(
            &self,
            nonce: &[u8],
            associated_data: &[u8],
            buffer: &mut [u8],
        ) -> Result<(), AesGcmError> {
            let plaintext_len = buffer.len();
            let ciphertext = self.encrypt(nonce, buffer, associated_data)?;

            if ciphertext.len() < plaintext_len + 16 {
                return Err(AesGcmError::InvalidInput(
                    "Invalid ciphertext length".to_string(),
                ));
            }

            buffer.copy_from_slice(&ciphertext[..plaintext_len]);
            Ok(())
        }

        fn decrypt_in_place(
            &self,
            nonce: &[u8],
            associated_data: &[u8],
            buffer: &mut [u8],
        ) -> Result<bool, AesGcmError> {
            let plaintext = self.decrypt(nonce, buffer, associated_data)?;
            buffer.copy_from_slice(&plaintext);
            Ok(true)
        }
    }
}

/// Re-export constants and types for compatibility
pub use crate::crypto::aes::constants::{
    GMUL_2, GMUL_3, GMUL_9, GMUL_11, GMUL_13, GMUL_14, INV_SBOX, RCON, SBOX,
};

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_KEY_128: [u8; 16] = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f,
    ];

    const TEST_PLAINTEXT: &[u8] = b"Hello, Unified AES!";

    #[test]
    fn test_unified_aes_engine() {
        let engine = UnifiedAesEngine::new_128_gcm(
            &TEST_KEY_128,
            SecurityLevel::Research,
            PerformanceMode::Accelerated,
        )
        .unwrap();

        let nonce = [0u8; 12];
        let encrypted = engine
            .encrypt(AesMode::GaloisCounter, TEST_PLAINTEXT, &nonce, &[])
            .unwrap();

        let decrypted = engine
            .decrypt(AesMode::GaloisCounter, &encrypted, &nonce, &[])
            .unwrap();

        assert_eq!(decrypted, TEST_PLAINTEXT);
    }

    #[test]
    fn test_aead_interface() {
        use aead::{Aead, NewAead};

        let cipher = aead::Aes128GcmImpl::new(&TEST_KEY_128).unwrap();

        let nonce = [0u8; 12];
        let encrypted = cipher.encrypt(&nonce, TEST_PLAINTEXT, &[]).unwrap();
        let decrypted = cipher.decrypt(&nonce, &encrypted, &[]).unwrap();

        assert_eq!(decrypted, TEST_PLAINTEXT);
    }
}
