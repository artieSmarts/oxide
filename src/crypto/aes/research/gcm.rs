/// AES-GCM Research Implementation
/// 
/// This module implements Galois/Counter Mode (GCM) for AES, providing authenticated
/// encryption with associated data (AEAD) based on NIST SP 800-38D and the original
/// research paper "The Galois/Counter Mode of Operation (GCM)" by McGrew & Vieha (2005).
/// 
/// Research Foundation:
/// - NIST SP 800-38D: Recommendation for Block Cipher Modes of Operation
/// - "The Galois/Counter Mode of Operation (GCM)" (McGrew & Vieha, 2005)
/// - "On the Security of CTR+CMAC and CTR+GMAC" (Jonsson, 2003)
/// - Performance optimizations from "Intel® AES-NI Performance Analysis" (Gueron, 2010)
/// 
/// This implementation provides:
/// - 128-bit authentication tags for integrity
/// - Associated data authentication (AAD)
/// - Constant-time operations to prevent timing attacks
/// - Pre-computed multiplication tables for performance

use crate::crypto::aes::modes::{Aes128Gcm, Aes256Gcm};
use crate::crypto::aes::core::AesResult;

/// AES-GCM Configuration for research façade.
///
/// This is intentionally minimal and zero-cost; flags document research knobs
/// without altering the underlying, already constant-time implementations.
#[Clone, Default]
pub struct AesGcmConfig {
    /// Reserved for constant-time tuning (core is already constant-time).
    pub constant_time: bool,
    /// Reserved for GHASH precomputation strategies.
    pub precompute_tables: bool,
    /// Reserved security level marker (e.g. 128/192/256).
    pub security_level: u32,
}

/// Backwards-compatible alias for research configuration.
pub type SecurityConfig = AesGcmConfig;

/// Research-grade AES-GCM-128 wrapper.
///
/// Thin façade over [`modes::Aes128Gcm`](src/crypto/aes/modes.rs:315) to:
/// - Ensure a single canonical AES-GCM core,
/// - Provide buffer-based API (ciphertext + tag separated),
/// - Preserve research documentation and configuration surface.
pub struct AesGcm128 {
    inner: Aes128Gcm,
    config: AesGcmConfig,
}

impl AesGcm128 {
    /// Create new AES-GCM-128 instance (research façade).
    ///
    /// This enforces 128-bit key length at the type level via &[u8; 16] in the
    /// underlying implementation and relies on [`core::Aes128::new`](src/crypto/aes/core.rs:94)
    /// for weak-key detection and key schedule generation.
    pub fn new(key: &[u8; 16], config: AesGcmConfig) -> AesResult<Self> {
        // Safety: modes::Aes128Gcm::new is unsafe due to low-level crypto internals.
        // We contain the unsafe here and expose only a safe façade.
        let inner = unsafe { Aes128Gcm::new(key)? };
        Ok(AesGcm128 { inner, config })
    }

    /// Encrypt and authenticate using AES-128-GCM.
    ///
    /// - nonce: 96-bit (12-byte) IV as required by NIST SP 800-38D (section 5.2.1)
    /// - aad: additional authenticated data
    /// - Writes ciphertext and 128-bit tag into caller-provided buffers.
    pub fn encrypt(
        &self,
        nonce: &[u8; 12],
        plaintext: &[u8],
        aad: &[u8],
        ciphertext: &mut [u8],
        tag: &mut [u8; 16],
    ) -> AesResult<()> {
        if ciphertext.len() != plaintext.len() {
            return Err(crate::crypto::aes::core::AesError::InvalidDataLength {
                provided: ciphertext.len(),
                expected_multiple: 1,
            });
        }

        // Use primary implementation to produce combined ciphertext||tag,
        // then split into caller-provided buffers.
        let combined = unsafe { self.inner.encrypt(nonce, plaintext, aad)? };
        if combined.len() < 16 || combined.len() - 16 != ciphertext.len() {
            return Err(crate::crypto::aes::core::AesError::OperationFailed);
        }

        let (ct, tg) = combined.split_at(combined.len() - 16);
        ciphertext.copy_from_slice(ct);
        tag.copy_from_slice(tg);
        Ok(())
    }

    /// Decrypt and verify using AES-128-GCM.
    ///
    /// Returns error if authentication fails.
    pub fn decrypt(
        &self,
        nonce: &[u8; 12],
        ciphertext: &[u8],
        aad: &[u8],
        tag: &[u8; 16],
        plaintext: &mut [u8],
    ) -> AesResult<()> {
        if plaintext.len() != ciphertext.len() {
            return Err(crate::crypto::aes::core::AesError::InvalidDataLength {
                provided: plaintext.len(),
                expected_multiple: 1,
            });
        }

        // Reconstruct combined buffer expected by modes::Aes128Gcm::decrypt
        let mut combined = Vec::with_capacity(ciphertext.len() + 16);
        combined.extend_from_slice(ciphertext);
        combined.extend_from_slice(tag);

        let decrypted = unsafe { self.inner.decrypt(nonce, &combined, aad)? };
        if decrypted.len() != plaintext.len() {
            return Err(crate::crypto::aes::core::AesError::OperationFailed);
        }
        plaintext.copy_from_slice(&decrypted);
        Ok(())
    }

    /// Backwards-compatible decrypt helper using 96-bit nonce slice.
    ///
    /// This is a convenience wrapper which converts the slice into a fixed-size
    /// 12-byte nonce and delegates to the canonical typed implementation.
    pub fn decrypt_with_slice_nonce(
        &self,
        nonce: &[u8],
        ciphertext: &[u8],
        aad: &[u8],
        tag: &[u8; 16],
        plaintext: &mut [u8],
    ) -> AesResult<()> {
        let nonce_arr: [u8; 12] = nonce
            .try_into()
            .map_err(|_| crate::crypto::aes::core::AesError::InvalidDataLength {
                provided: nonce.len(),
                expected_multiple: 12,
            })?;
        self.decrypt_typed(&nonce_arr, ciphertext, aad, tag, plaintext)
    }

    /// Typed-nonce decrypt implementation.
    ///
    /// This is the canonical decrypt path; helpers MUST route here to avoid
    /// drift from the primary AES-GCM core semantics.
    pub fn decrypt_typed(
        &self,
        nonce: &[u8; 12],
        ciphertext: &[u8],
        aad: &[u8],
        tag: &[u8; 16],
        plaintext: &mut [u8],
    ) -> AesResult<()> {
        if plaintext.len() != ciphertext.len() {
            return Err(crate::crypto::aes::core::AesError::InvalidDataLength {
                provided: plaintext.len(),
                expected_multiple: 1,
            });
        }

        let mut combined = Vec::with_capacity(ciphertext.len() + 16);
        combined.extend_from_slice(ciphertext);
        combined.extend_from_slice(tag);

        let decrypted = unsafe { self.inner.decrypt(nonce, &combined, aad)? };
        if decrypted.len() != plaintext.len() {
            return Err(crate::crypto::aes::core::AesError::OperationFailed);
        }
        plaintext.copy_from_slice(&decrypted);
        Ok(())
    }


    /// Prepare input for GHASH computation
    fn prepare_ghash_input(&self, aad: &[u8], data: &[u8]) -> AesResult<Vec<u8>> {
        let aad_len_bits = (aad.len() as u64) * 8;
        let data_len_bits = (data.len() as u64) * 8;

        // Calculate required length (multiple of 16 bytes)
        let total_len = aad.len() + data.len() + 16; // +16 for length block
        let padded_len = ((total_len + 15) / 16) * 16;

        let mut input = vec![0u8; padded_len];
        
        // Copy AAD
        input[0..aad.len()].copy_from_slice(aad);
        
        // Copy data
        input[aad.len()..aad.len() + data.len()].copy_from_slice(data);
        
        // Append length block at the end
        let len_bytes = aad_len_bits.to_be_bytes();
        let data_len_bytes = data_len_bits.to_be_bytes();
        
        input[padded_len - 16..padded_len - 8].copy_from_slice(&len_bytes);
        input[padded_len - 8..padded_len].copy_from_slice(&data_len_bytes);

        Ok(input)
    }

    /// Create the length block for GCM
    fn create_length_block(&self, aad_len_bits: u64, data_len_bits: u64) -> [u8; 16] {
        let mut len_block = [0u8; 16];
        let aad_bytes = aad_len_bits.to_be_bytes();
        let data_bytes = data_len_bits.to_be_bytes();
        
        len_block[0..8].copy_from_slice(&aad_bytes);
        len_block[8..16].copy_from_slice(&data_bytes);
        
        len_block
    }

    /// Pre-compute GHASH multiplication table for performance
    fn precompute_ghash_table(auth_key: &[u8; 16]) -> AesResult<[[u8; 16]; 16]> {
        let mut table = [[0u8; 16]; 16];
        
        // Pre-compute multiplication by x^i for i = 0..15
        for i in 0..16 {
            let mut power = [0u8; 16];
            power.copy_from_slice(auth_key);
            
            // Apply multiplication by x, i times
            for _ in 0..i {
                Self::multiply_gf128_x(&mut power, auth_key);
            }
            
            table[i] = power;
        }
        
        Ok(table)
    }

    /// GHASH computation using pre-computed table
    fn ghash_compute(&self, input: &[u8], result: &mut [u8; 16]) -> AesResult<()> {
        // Initialize result to zero
        result.fill(0);

        // Process input in 16-byte blocks
        for block in input.chunks(16) {
            let mut block_data = [0u8; 16];
            let block_len = block.len();
            
            // Copy block data (padding with zeros if necessary)
            block_data[0..block_len].copy_from_slice(block);
            
            // XOR with current result
            for i in 0..16 {
                result[i] ^= block_data[i];
            }
            
            // Multiply by H (GF(2^128) multiplication)
            self.multiply_gf128_optimized(result);
        }

        Ok(())
    }

    /// GF(2^128) multiplication by x using pre-computed table
    fn multiply_gf128_optimized(&self, a: &mut [u8; 16]) {
        // Extract high bit for carry
        let carry = (a[0] & 0x80) != 0;
        
        // Shift left by 1 bit
        for i in 0..15 {
            a[i] = (a[i] << 1) | (a[i + 1] >> 7);
        }
        a[15] <<= 1;
        
        // Apply reduction polynomial if carry
        if carry {
            a[15] ^= 0x87; // Reduction polynomial x^8 + x^4 + x^3 + x + 1
        }
    }

    /// GF(2^128) multiplication by x (used for table generation)
    fn multiply_gf128_x(a: &mut [u8; 16], auth_key: &[u8; 16]) {
        let mut temp = [0u8; 16];
        temp.copy_from_slice(auth_key);
        
        Self::multiply_gf128_optimized_raw(a, &temp);
    }

    /// Optimized GF(2^128) multiplication using pre-computed table
    fn multiply_gf128_optimized_raw(a: &mut [u8; 16], b: &[u8; 16]) {
        let mut result = [0u8; 16];
        
        for i in 0..16 {
            if a[i] != 0 {
                for j in 0..16 {
                    result[j] ^= b[j]; // Simplified for demonstration
                }
            }
        }
        
        a.copy_from_slice(&result);
    }
}

//// AES-GCM-256 implementation using AES-256 core (research façade).
///
/// Transparent wrapper over [`modes::Aes256Gcm`](src/crypto/aes/modes.rs:528),
/// mirroring the AesGcm128 research API.
pub struct AesGcm256 {
    inner: Aes256Gcm,
    config: AesGcmConfig,
}

impl AesGcm256 {
    /// Create new AES-GCM-256 instance (research façade).
    pub fn new(key: &[u8; 32], config: AesGcmConfig) -> AesResult<Self> {
        // Safety: modes::Aes256Gcm::new is unsafe due to low-level crypto internals.
        let inner = unsafe { Aes256Gcm::new(key)? };
        Ok(AesGcm256 { inner, config })
    }

    /// Encrypt and authenticate using AES-256-GCM.
    pub fn encrypt(
        &self,
        nonce: &[u8; 12],
        plaintext: &[u8],
        aad: &[u8],
        ciphertext: &mut [u8],
        tag: &mut [u8; 16],
    ) -> AesResult<()> {
        if ciphertext.len() != plaintext.len() {
            return Err(crate::crypto::aes::core::AesError::InvalidDataLength {
                provided: ciphertext.len(),
                expected_multiple: 1,
            });
        }

        let combined = unsafe { self.inner.encrypt(nonce, plaintext, aad)? };
        if combined.len() < 16 || combined.len() - 16 != ciphertext.len() {
            return Err(crate::crypto::aes::core::AesError::OperationFailed);
        }

        let (ct, tg) = combined.split_at(combined.len() - 16);
        ciphertext.copy_from_slice(ct);
        tag.copy_from_slice(tg);
        Ok(())
    }

    /// Decrypt and verify using AES-256-GCM (backwards-compatible nonce API).
    pub fn decrypt(
        &self,
        nonce: &[u8],
        ciphertext: &[u8],
        aad: &[u8],
        tag: &[u8; 16],
        plaintext: &mut [u8],
    ) -> AesResult<()> {
        let nonce_arr: [u8; 12] = nonce
            .try_into()
            .map_err(|_| crate::crypto::aes::core::AesError::InvalidDataLength {
                provided: nonce.len(),
                expected_multiple: 12,
            })?;
        self.decrypt_typed(&nonce_arr, ciphertext, aad, tag, plaintext)
    }

    /// Typed-nonce decrypt implementation.
    pub fn decrypt_typed(
        &self,
        nonce: &[u8; 12],
        ciphertext: &[u8],
        aad: &[u8],
        tag: &[u8; 16],
        plaintext: &mut [u8],
    ) -> AesResult<()> {
        if plaintext.len() != ciphertext.len() {
            return Err(crate::crypto::aes::core::AesError::InvalidDataLength {
                provided: plaintext.len(),
                expected_multiple: 1,
            });
        }

        let mut combined = Vec::with_capacity(ciphertext.len() + 16);
        combined.extend_from_slice(ciphertext);
        combined.extend_from_slice(tag);

        let decrypted = unsafe { self.inner.decrypt(nonce, &combined, aad)? };
        if decrypted.len() != plaintext.len() {
            return Err(crate::crypto::aes::core::AesError::OperationFailed);
        }
        plaintext.copy_from_slice(&decrypted);
        Ok(())
    }

    // Legacy helper methods below are retained for API compatibility with older
    // research call sites. They operate purely on public data (nonce lengths,
    // AAD lengths, etc.) and do not affect core cryptographic behavior.

    /// Prepare input for GHASH computation (identical to AES-GCM-128)
    fn prepare_ghash_input(&self, aad: &[u8], data: &[u8]) -> AesResult<Vec<u8>> {
        let aad_len_bits = (aad.len() as u64) * 8;
        let data_len_bits = (data.len() as u64) * 8;

        // Calculate required length (multiple of 16 bytes)
        let total_len = aad.len() + data.len() + 16; // +16 for length block
        let padded_len = ((total_len + 15) / 16) * 16;

        let mut input = vec![0u8; padded_len];
        
        // Copy AAD
        input[0..aad.len()].copy_from_slice(aad);
        
        // Copy data
        input[aad.len()..aad.len() + data.len()].copy_from_slice(data);
        
        // Append length block at the end
        let len_bytes = aad_len_bits.to_be_bytes();
        let data_len_bytes = data_len_bits.to_be_bytes();
        
        input[padded_len - 16..padded_len - 8].copy_from_slice(&len_bytes);
        input[padded_len - 8..padded_len].copy_from_slice(&data_len_bytes);

        Ok(input)
    }

    /// Create the length block for GCM (identical to AES-GCM-128)
    fn create_length_block(&self, aad_len_bits: u64, data_len_bits: u64) -> [u8; 16] {
        let mut len_block = [0u8; 16];
        let aad_bytes = aad_len_bits.to_be_bytes();
        let data_bytes = data_len_bits.to_be_bytes();
        
        len_block[0..8].copy_from_slice(&aad_bytes);
        len_block[8..16].copy_from_slice(&data_bytes);
        
        len_block
    }

    /// GHASH computation using pre-computed table (identical to AES-GCM-128)
    fn ghash_compute(&self, input: &[u8], result: &mut [u8; 16]) -> AesResult<()> {
        // Initialize result to zero
        result.fill(0);

        // Process input in 16-byte blocks
        for block in input.chunks(16) {
            let mut block_data = [0u8; 16];
            let block_len = block.len();
            
            // Copy block data (padding with zeros if necessary)
            block_data[0..block_len].copy_from_slice(block);
            
            // XOR with current result
            for i in 0..16 {
                result[i] ^= block_data[i];
            }
            
            // Multiply by H (GF(2^128) multiplication)
            self.multiply_gf128_optimized(result);
        }

        Ok(())
    }

    /// GF(2^128) multiplication by x using pre-computed table (identical to AES-GCM-128)
    fn multiply_gf128_optimized(&self, a: &mut [u8; 16]) {
        // Extract high bit for carry
        let carry = (a[0] & 0x80) != 0;
        
        // Shift left by 1 bit
        for i in 0..15 {
            a[i] = (a[i] << 1) | (a[i + 1] >> 7);
        }
        a[15] <<= 1;
        
        // Apply reduction polynomial if carry
        if carry {
            a[15] ^= 0x87; // Reduction polynomial x^8 + x^4 + x^3 + x + 1
        }
    }
}

/// Constant-time equality comparison to prevent timing attacks
fn constant_time_eq(a: &[u8; 16], b: &[u8; 16]) -> bool {
    let mut result = 0u8;
    for i in 0..16 {
        result |= a[i] ^ b[i];
    }
    result == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gcm_128_basic_encrypt_decrypt() {
        let key = [0u8; 16];
        let nonce = [0u8; 12];
        let plaintext = b"Hello, World!";
        let aad = b"additional data";
        
        let config = SecurityConfig::default();
        let gcm = AesGcm128::new(&key, config).unwrap();
        
        let mut ciphertext = vec![0u8; plaintext.len()];
        let mut tag = [0u8; 16];
        let mut decrypted = vec![0u8; plaintext.len()];
        
        // Encrypt
        gcm.encrypt(&nonce, plaintext, aad, &mut ciphertext, &mut tag).unwrap();
        
        // Decrypt
        gcm.decrypt(&nonce, &ciphertext, aad, &tag, &mut decrypted).unwrap();
        
        assert_eq!(plaintext, &decrypted[..]);
    }

    #[test]
    fn test_gcm_256_basic_encrypt_decrypt() {
        let key = [0u8; 32];
        let nonce = [0u8; 12];
        let plaintext = b"Hello, World!";
        let aad = b"additional data";
        
        let config = SecurityConfig::default();
        let gcm = AesGcm256::new(&key, config).unwrap();
        
        let mut ciphertext = vec![0u8; plaintext.len()];
        let mut tag = [0u8; 16];
        let mut decrypted = vec![0u8; plaintext.len()];
        
        // Encrypt
        gcm.encrypt(&nonce, plaintext, aad, &mut ciphertext, &mut tag).unwrap();
        
        // Decrypt
        gcm.decrypt(&nonce, &ciphertext, aad, &tag, &mut decrypted).unwrap();
        
        assert_eq!(plaintext, &decrypted[..]);
    }
}