//! AES trait definitions for unified interface
//!
//! This module contains all trait definitions used throughout the AES implementation

use super::unified::aes_error_types::{AesError, AesGcmError};

/// Block encryption trait
pub trait BlockEncrypt {
    /// Encrypt a single block
    fn encrypt_block(&self, input: &[u8; 16], output: &mut [u8; 16]);
}

/// Block decryption trait
pub trait BlockDecrypt {
    /// Decrypt a single block
    fn decrypt_block(&self, input: &[u8; 16], output: &mut [u8; 16]);
}

/// Combined block cipher trait
pub trait BlockCipher: BlockEncrypt + BlockDecrypt {}

impl<T: BlockEncrypt + BlockDecrypt> BlockCipher for T {}

/// Key initialization trait
pub trait KeyInit: Sized {
    type KeySize;

    /// Create new instance from key bytes
    fn new_from_slice(key: &[u8]) -> Result<Self, AesError>;
}

/// Stream cipher trait
pub trait StreamCipher {
    /// Encrypt/decrypt data stream
    fn process(&self, data: &[u8]) -> Result<Vec<u8>, AesError>;
}

/// CBC cipher trait
pub trait CbcCipher {
    /// Encrypt data using CBC mode
    fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, AesError>;

    /// Decrypt data using CBC mode
    fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, AesError>;
}

/// CTR cipher trait
pub trait CtrCipher {
    /// Process data using CTR mode
    fn process(&self, data: &[u8]) -> Result<Vec<u8>, AesError>;

    /// Get current counter value
    fn counter(&self) -> &[u8; 16];
}
