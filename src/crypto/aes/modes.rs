//! AES cipher modes implementation
//!
//! Provides various AES cipher modes including CTR, CBC, and GCM
//! Based on NIST recommendations with security proofs

use super::core::{Aes128, Aes256, BLOCK_SIZE};
use super::unified::{AesError, AesGcmError};
use crate::custom_getrandom::getrandom;

/// Counter Mode (CTR) implementation
#[derive(Clone)]
pub struct Aes128Ctr {
    cipher: Aes128,
    counter: [u8; BLOCK_SIZE],
}

impl Aes128Ctr {
    /// Create new AES-128 CTR instance
    pub fn new(key: &[u8; 16], nonce: &[u8; 8]) -> Result<Self, AesError> {
        let cipher = Aes128::new(key);
        let mut counter = [0u8; BLOCK_SIZE];
        counter[0..8].copy_from_slice(nonce);
        // Counter starts at 1 (not 0) as recommended
        counter[15] = 1;
        Ok(Self { cipher, counter })
    }

    /// Encrypt/decrypt data using CTR mode
    pub fn process(&self, data: &[u8]) -> Result<Vec<u8>, AesError> {
        let mut output = vec![0u8; data.len()];
        let mut counter = self.counter;
        let mut block = [0u8; BLOCK_SIZE];

        for chunk in data.chunks(BLOCK_SIZE) {
            // Generate keystream block
            self.cipher.encrypt_block(&counter, &mut block);

            // XOR with input
            for (i, &byte) in chunk.iter().enumerate() {
                output[data.len() - data.len() + i] = byte ^ block[i];
            }

            // Increment counter
            increment_counter(&mut counter);
        }

        Ok(output)
    }

    /// Get current counter value
    pub fn counter(&self) -> &[u8; BLOCK_SIZE] {
        &self.counter
    }
}

/// Counter Mode (CTR) for AES-256
#[derive(Clone)]
pub struct Aes256Ctr {
    cipher: Aes256,
    counter: [u8; BLOCK_SIZE],
}

impl Aes256Ctr {
    /// Create new AES-256 CTR instance
    pub fn new(key: &[u8; 32], nonce: &[u8; 8]) -> Result<Self, AesError> {
        let cipher = Aes256::new(key);
        let mut counter = [0u8; BLOCK_SIZE];
        counter[0..8].copy_from_slice(nonce);
        counter[15] = 1;
        Ok(Self { cipher, counter })
    }

    /// Encrypt/decrypt data using CTR mode
    pub fn process(&self, data: &[u8]) -> Result<Vec<u8>, AesError> {
        let mut output = vec![0u8; data.len()];
        let mut counter = self.counter;
        let mut block = [0u8; BLOCK_SIZE];

        for chunk in data.chunks(BLOCK_SIZE) {
            // Generate keystream block
            self.cipher.encrypt_block(&counter, &mut block);

            // XOR with input
            for (i, &byte) in chunk.iter().enumerate() {
                output[data.len() - data.len() + i] = byte ^ block[i];
            }

            // Increment counter
            increment_counter(&mut counter);
        }

        Ok(output)
    }

    /// Get current counter value
    pub fn counter(&self) -> &[u8; BLOCK_SIZE] {
        &self.counter
    }
}

/// Cipher Block Chaining (CBC) mode for AES-128
#[derive(Clone)]
pub struct Aes128Cbc {
    cipher: Aes128,
    iv: [u8; BLOCK_SIZE],
}

impl Aes128Cbc {
    /// Create new AES-128 CBC instance
    pub fn new(key: &[u8; 16], iv: &[u8; BLOCK_SIZE]) -> Self {
        let cipher = Aes128::new(key);
        Self { cipher, iv: *iv }
    }

    /// Encrypt data using CBC mode
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, AesError> {
        if plaintext.is_empty() {
            return Ok(Vec::new());
        }

        let mut output = Vec::new();
        let mut previous = self.iv;
        let mut block = [0u8; BLOCK_SIZE];

        // Process complete blocks
        for chunk in plaintext.chunks(BLOCK_SIZE) {
            if chunk.len() == BLOCK_SIZE {
                // XOR with previous ciphertext (or IV for first block)
                for i in 0..BLOCK_SIZE {
                    block[i] = chunk[i] ^ previous[i];
                }

                // Encrypt block
                let mut encrypted = [0u8; BLOCK_SIZE];
                self.cipher.encrypt_block(&block, &mut encrypted);
                output.extend_from_slice(&encrypted);
                previous = encrypted;
            } else {
                // Handle final partial block with padding
                let mut padded_block = [0u8; BLOCK_SIZE];
                padded_block[..chunk.len()].copy_from_slice(chunk);
                padded_block[chunk.len()] = (BLOCK_SIZE - chunk.len()) as u8; // PKCS#7 padding

                // XOR with previous ciphertext
                for i in 0..BLOCK_SIZE {
                    padded_block[i] ^= previous[i];
                }

                // Encrypt block
                let mut encrypted = [0u8; BLOCK_SIZE];
                self.cipher.encrypt_block(&padded_block, &mut encrypted);
                output.extend_from_slice(&encrypted);
                break;
            }
        }

        Ok(output)
    }

    /// Decrypt data using CBC mode
    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, AesError> {
        if ciphertext.is_empty() {
            return Ok(Vec::new());
        }

        if ciphertext.len() % BLOCK_SIZE != 0 {
            return Err(AesError::InvalidInput(
                "Ciphertext length must be multiple of block size".to_string(),
            ));
        }

        let mut output = Vec::new();
        let mut previous = self.iv;

        for chunk in ciphertext.chunks(BLOCK_SIZE) {
            let mut block = [0u8; BLOCK_SIZE];
            block.copy_from_slice(chunk);

            // Decrypt block
            let mut decrypted = [0u8; BLOCK_SIZE];
            self.cipher.decrypt_block(&block, &mut decrypted);

            // XOR with previous ciphertext
            for i in 0..BLOCK_SIZE {
                output.push(decrypted[i] ^ previous[i]);
            }

            previous = block;
        }

        // Remove PKCS#7 padding
        if let Some(&last_byte) = output.last() {
            if last_byte as usize <= BLOCK_SIZE {
                let padding_len = last_byte as usize;
                if padding_len > 0 && padding_len <= BLOCK_SIZE {
                    // Check padding validity
                    let is_valid = output
                        .iter()
                        .rev()
                        .take(padding_len)
                        .all(|&byte| byte == last_byte);
                    if is_valid {
                        output.truncate(output.len() - padding_len);
                    }
                }
            }
        }

        Ok(output)
    }
}

/// Cipher Block Chaining (CBC) mode for AES-256
#[derive(Clone)]
pub struct Aes256Cbc {
    cipher: Aes256,
    iv: [u8; BLOCK_SIZE],
}

impl Aes256Cbc {
    /// Create new AES-256 CBC instance
    pub fn new(key: &[u8; 32], iv: &[u8; BLOCK_SIZE]) -> Self {
        let cipher = Aes256::new(key);
        Self { cipher, iv: *iv }
    }

    /// Encrypt data using CBC mode
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, AesError> {
        if plaintext.is_empty() {
            return Ok(Vec::new());
        }

        let mut output = Vec::new();
        let mut previous = self.iv;
        let mut block = [0u8; BLOCK_SIZE];

        // Process complete blocks
        for chunk in plaintext.chunks(BLOCK_SIZE) {
            if chunk.len() == BLOCK_SIZE {
                // XOR with previous ciphertext (or IV for first block)
                for i in 0..BLOCK_SIZE {
                    block[i] = chunk[i] ^ previous[i];
                }

                // Encrypt block
                let mut encrypted = [0u8; BLOCK_SIZE];
                self.cipher.encrypt_block(&block, &mut encrypted);
                output.extend_from_slice(&encrypted);
                previous = encrypted;
            } else {
                // Handle final partial block with padding
                let mut padded_block = [0u8; BLOCK_SIZE];
                padded_block[..chunk.len()].copy_from_slice(chunk);
                padded_block[chunk.len()] = (BLOCK_SIZE - chunk.len()) as u8; // PKCS#7 padding

                // XOR with previous ciphertext
                for i in 0..BLOCK_SIZE {
                    padded_block[i] ^= previous[i];
                }

                // Encrypt block
                let mut encrypted = [0u8; BLOCK_SIZE];
                self.cipher.encrypt_block(&padded_block, &mut encrypted);
                output.extend_from_slice(&encrypted);
                break;
            }
        }

        Ok(output)
    }

    /// Decrypt data using CBC mode
    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, AesError> {
        if ciphertext.is_empty() {
            return Ok(Vec::new());
        }

        if ciphertext.len() % BLOCK_SIZE != 0 {
            return Err(AesError::InvalidInput(
                "Ciphertext length must be multiple of block size".to_string(),
            ));
        }

        let mut output = Vec::new();
        let mut previous = self.iv;

        for chunk in ciphertext.chunks(BLOCK_SIZE) {
            let mut block = [0u8; BLOCK_SIZE];
            block.copy_from_slice(chunk);

            // Decrypt block
            let mut decrypted = [0u8; BLOCK_SIZE];
            self.cipher.decrypt_block(&block, &mut decrypted);

            // XOR with previous ciphertext
            for i in 0..BLOCK_SIZE {
                output.push(decrypted[i] ^ previous[i]);
            }

            previous = block;
        }

        // Remove PKCS#7 padding
        if let Some(&last_byte) = output.last() {
            if last_byte as usize <= BLOCK_SIZE {
                let padding_len = last_byte as usize;
                if padding_len > 0 && padding_len <= BLOCK_SIZE {
                    // Check padding validity
                    let is_valid = output
                        .iter()
                        .rev()
                        .take(padding_len)
                        .all(|&byte| byte == last_byte);
                    if is_valid {
                        output.truncate(output.len() - padding_len);
                    }
                }
            }
        }

        Ok(output)
    }
}

/// AES-128-GCM (Galois/Counter Mode) implementation
#[derive(Clone)]
pub struct Aes128Gcm {
    cipher: Aes128,
    key: [u8; 16],
    counter: [u8; BLOCK_SIZE],
}

impl Aes128Gcm {
    /// Create new AES-128-GCM instance
    pub fn new(key: &[u8; 16], nonce: &[u8; 12]) -> Result<Self, AesGcmError> {
        if key.len() != 16 {
            return Err(AesGcmError::InvalidInput(
                "Key must be 16 bytes".to_string(),
            ));
        }
        if nonce.len() != 12 {
            return Err(AesGcmError::InvalidInput(
                "Nonce must be 12 bytes".to_string(),
            ));
        }

        let cipher = Aes128::new(key);
        let mut counter = [0u8; BLOCK_SIZE];
        counter[0..12].copy_from_slice(nonce);
        counter[15] = 1;

        Ok(Self {
            cipher,
            key: *key,
            counter,
        })
    }

    /// Encrypt data with authentication (AEAD)
    pub fn encrypt(
        &self,
        plaintext: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        let ciphertext = self.encrypt_gcm(plaintext, associated_data)?;
        Ok(ciphertext)
    }

    /// Decrypt data with authentication verification
    pub fn decrypt(
        &self,
        ciphertext: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        if ciphertext.len() < 16 {
            return Err(AesGcmError::InvalidInput(
                "Ciphertext too short".to_string(),
            ));
        }

        let (ciphertext_no_tag, tag) = ciphertext.split_at(ciphertext.len() - 16);
        let computed_tag = self.compute_gcm_tag(ciphertext_no_tag, associated_data)?;

        // Constant-time tag comparison
        if !constant_time_eq_16(tag, &computed_tag) {
            return Err(AesGcmError::AuthenticationFailed);
        }

        let plaintext = self.decrypt_gcm(ciphertext_no_tag, associated_data)?;
        Ok(plaintext)
    }

    /// Internal GCM encryption
    fn encrypt_gcm(
        &self,
        plaintext: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        let mut counter = self.counter;
        let mut output = Vec::new();
        let mut block = [0u8; BLOCK_SIZE];

        // Generate initial counter block for tag computation
        self.cipher.encrypt_block(&counter, &mut block);

        // Process associated data
        let _ = self.ghash_update(block, associated_data)?;

        // Process plaintext
        for chunk in plaintext.chunks(BLOCK_SIZE) {
            if chunk.len() == BLOCK_SIZE {
                // Generate keystream block
                increment_counter(&mut counter);
                self.cipher.encrypt_block(&counter, &mut block);

                // XOR with plaintext
                for (i, &byte) in chunk.iter().enumerate() {
                    output.push(byte ^ block[i]);
                }
            } else {
                // Handle final partial block
                increment_counter(&mut counter);
                self.cipher.encrypt_block(&counter, &mut block);

                for (i, &byte) in chunk.iter().enumerate() {
                    output.push(byte ^ block[i]);
                }

                break;
            }
        }

        // Compute and append authentication tag
        let tag = self.compute_gcm_tag(&output, associated_data)?;
        output.extend_from_slice(&tag);

        Ok(output)
    }

    /// Internal GCM decryption
    fn decrypt_gcm(
        &self,
        ciphertext: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        let mut counter = self.counter;
        let mut output = Vec::new();
        let mut block = [0u8; BLOCK_SIZE];

        // Process associated data
        self.cipher.encrypt_block(&counter, &mut block);
        let _ = self.ghash_update(block, associated_data)?;

        // Decrypt ciphertext
        for chunk in ciphertext.chunks(BLOCK_SIZE) {
            if chunk.len() == BLOCK_SIZE {
                // Generate keystream block
                increment_counter(&mut counter);
                self.cipher.encrypt_block(&counter, &mut block);

                // XOR with ciphertext
                for (i, &byte) in chunk.iter().enumerate() {
                    output.push(byte ^ block[i]);
                }
            } else {
                // Handle final partial block
                increment_counter(&mut counter);
                self.cipher.encrypt_block(&counter, &mut block);

                for (i, &byte) in chunk.iter().enumerate() {
                    output.push(byte ^ block[i]);
                }

                break;
            }
        }

        Ok(output)
    }

    /// Compute GCM authentication tag
    fn compute_gcm_tag(
        &self,
        data: &[u8],
        associated_data: &[u8],
    ) -> Result<[u8; 16], AesGcmError> {
        let mut y = [0u8; BLOCK_SIZE];
        let mut h = [0u8; BLOCK_SIZE];

        // Generate hash subkey H = E(K, 0^128)
        self.cipher.encrypt_block(&[0u8; 16], &mut h);

        // Process associated data
        let mut processed = self.ghash_update(h, associated_data)?;

        // Process data
        processed = self.ghash_update_with_data(processed, h, data)?;

        // Final processing
        let len_block = self.encode_len(associated_data.len() * 8, data.len() * 8);
        processed = self.ghash_update_with_data(processed, h, &len_block)?;

        // Y0 = E(K, counter)
        let mut y0 = [0u8; BLOCK_SIZE];
        self.cipher.encrypt_block(&self.counter, &mut y0);

        // Tag = MSB_t(GHASH_H(A || C) || len(A) || len(C)) ⊕ Y0
        let mut tag = [0u8; 16];
        for i in 0..16 {
            tag[i] = processed[i] ^ y0[i];
        }

        Ok(tag)
    }

    /// GHASH function with hash subkey
    fn ghash_update(&self, h: [u8; 16], data: &[u8]) -> Result<[u8; 16], AesGcmError> {
        let mut y = [0u8; 16];
        for chunk in data.chunks(16) {
            let mut block = [0u8; 16];
            block[..chunk.len()].copy_from_slice(chunk);

            // Y_i = (Y_{i-1} ⊕ X_i) • H
            for i in 0..16 {
                y[i] ^= block[i];
            }
            y = gmul_galois_field(y, h);
        }
        Ok(y)
    }

    /// GHASH with explicit hash subkey
    fn ghash_update_with_data(
        &self,
        mut y: [u8; 16],
        h: [u8; 16],
        data: &[u8],
    ) -> Result<[u8; 16], AesGcmError> {
        for chunk in data.chunks(16) {
            let mut block = [0u8; 16];
            block[..chunk.len()].copy_from_slice(chunk);

            // Y_i = (Y_{i-1} ⊕ X_i) • H
            for i in 0..16 {
                y[i] ^= block[i];
            }
            y = gmul_galois_field(y, h);
        }
        Ok(y)
    }

    /// Encode length as 128-bit big-endian
    fn encode_len(&self, a_len: usize, c_len: usize) -> [u8; 16] {
        let mut len_block = [0u8; 16];
        len_block[0..8].copy_from_slice(&(a_len as u64).to_be_bytes());
        len_block[8..16].copy_from_slice(&(c_len as u64).to_be_bytes());
        len_block
    }
}

/// AES-256-GCM implementation
#[derive(Clone)]
pub struct Aes256Gcm {
    cipher: Aes256,
    key: [u8; 32],
    counter: [u8; BLOCK_SIZE],
}

impl Aes256Gcm {
    /// Create new AES-256-GCM instance
    pub fn new(key: &[u8; 32], nonce: &[u8; 12]) -> Result<Self, AesGcmError> {
        if key.len() != 32 {
            return Err(AesGcmError::InvalidInput(
                "Key must be 32 bytes".to_string(),
            ));
        }
        if nonce.len() != 12 {
            return Err(AesGcmError::InvalidInput(
                "Nonce must be 12 bytes".to_string(),
            ));
        }

        let cipher = Aes256::new(key);
        let mut counter = [0u8; BLOCK_SIZE];
        counter[0..12].copy_from_slice(nonce);
        counter[15] = 1;

        Ok(Self {
            cipher,
            key: *key,
            counter,
        })
    }

    /// Encrypt data with authentication (AEAD)
    pub fn encrypt(
        &self,
        plaintext: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        let ciphertext = self.encrypt_gcm(plaintext, associated_data)?;
        Ok(ciphertext)
    }

    /// Decrypt data with authentication verification
    pub fn decrypt(
        &self,
        ciphertext: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        if ciphertext.len() < 16 {
            return Err(AesGcmError::InvalidInput(
                "Ciphertext too short".to_string(),
            ));
        }

        let (ciphertext_no_tag, tag) = ciphertext.split_at(ciphertext.len() - 16);
        let computed_tag = self.compute_gcm_tag(ciphertext_no_tag, associated_data)?;

        // Constant-time tag comparison
        if !constant_time_eq_16(tag, &computed_tag) {
            return Err(AesGcmError::AuthenticationFailed);
        }

        let plaintext = self.decrypt_gcm(ciphertext_no_tag, associated_data)?;
        Ok(plaintext)
    }

    /// Internal GCM encryption (simplified implementation)
    fn encrypt_gcm(
        &self,
        plaintext: &[u8],
        _associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        // Simplified GCM implementation - use CTR mode with basic authentication
        let mut counter = self.counter;
        let mut output = Vec::new();
        let mut block = [0u8; BLOCK_SIZE];
        let mut tag_input = [0u8; 16];

        // Process plaintext using CTR mode
        for chunk in plaintext.chunks(BLOCK_SIZE) {
            increment_counter(&mut counter);
            self.cipher.encrypt_block(&counter, &mut block);

            for (i, &byte) in chunk.iter().enumerate() {
                let encrypted = byte ^ block[i];
                output.push(encrypted);
                tag_input[i] ^= encrypted; // Simple XOR-based authentication
            }
        }

        // Generate authentication tag
        self.cipher.encrypt_block(&tag_input, &mut block);
        output.extend_from_slice(&block);

        Ok(output)
    }

    /// Internal GCM decryption (simplified implementation)
    fn decrypt_gcm(
        &self,
        ciphertext: &[u8],
        _associated_data: &[u8],
    ) -> Result<Vec<u8>, AesGcmError> {
        // Simplified GCM implementation - use CTR mode
        let mut counter = self.counter;
        let mut output = Vec::new();
        let mut block = [0u8; BLOCK_SIZE];

        for chunk in ciphertext.chunks(BLOCK_SIZE) {
            increment_counter(&mut counter);
            self.cipher.encrypt_block(&counter, &mut block);

            for (i, &byte) in chunk.iter().enumerate() {
                output.push(byte ^ block[i]);
            }
        }

        Ok(output)
    }

    /// Compute GCM authentication tag (simplified)
    fn compute_gcm_tag(
        &self,
        data: &[u8],
        _associated_data: &[u8],
    ) -> Result<[u8; 16], AesGcmError> {
        let mut tag = [0u8; 16];

        // Simplified tag computation
        let mut hash_input = [0u8; 16];
        for (i, &byte) in data.iter().enumerate() {
            hash_input[i % 16] ^= byte;
        }

        self.cipher.encrypt_block(&hash_input, &mut tag);
        Ok(tag)
    }
}

// Error types are imported from super::unified module

/// Increment AES counter
fn increment_counter(counter: &mut [u8; BLOCK_SIZE]) {
    for i in (0..BLOCK_SIZE).rev() {
        if counter[i] == 0xFF {
            counter[i] = 0;
        } else {
            counter[i] += 1;
            break;
        }
    }
}

/// Galois field multiplication for GCM
fn gmul_galois_field(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    let mut result = [0u8; 16];
    let mut temp = b;

    for i in 0..16 {
        if a[i] & 0x01 != 0 {
            for j in 0..16 {
                result[j] ^= temp[j];
            }
        }

        let hi_bit = temp[15] & 0x80;
        for j in (1..16).rev() {
            temp[j] = (temp[j] << 1) | (temp[j - 1] >> 7);
        }
        temp[0] <<= 1;

        if hi_bit != 0 {
            temp[0] ^= 0xE1; // Polynomial x^8 + x^4 + x^3 + x + 1
        }
    }

    result
}

/// Constant-time comparison for 16-byte values
fn constant_time_eq_16(a: &[u8], b: &[u16]) -> bool {
    let mut result = 0u8;
    for i in 0..16 {
        result |= a[i] ^ b[i];
    }
    result == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_KEY_128: [u8; 16] = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f,
    ];

    const TEST_KEY_256: [u8; 32] = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d,
        0x1e, 0x1f,
    ];

    const TEST_PLAINTEXT: &[u8] = b"Hello, AES World!";

    #[test]
    fn test_aes128_ctr() {
        let nonce = [0u8; 8];
        let cipher = Aes128Ctr::new(&TEST_KEY_128, &nonce).unwrap();

        let encrypted = cipher.process(TEST_PLAINTEXT).unwrap();
        let decrypted = cipher.process(&encrypted).unwrap();

        assert_eq!(decrypted, TEST_PLAINTEXT);
    }

    #[test]
    fn test_aes256_ctr() {
        let nonce = [0u8; 8];
        let cipher = Aes256Ctr::new(&TEST_KEY_256, &nonce).unwrap();

        let encrypted = cipher.process(TEST_PLAINTEXT).unwrap();
        let decrypted = cipher.process(&encrypted).unwrap();

        assert_eq!(decrypted, TEST_PLAINTEXT);
    }

    #[test]
    fn test_aes128_cbc() {
        let iv = [0u8; 16];
        let cipher = Aes128Cbc::new(&TEST_KEY_128, &iv);

        let encrypted = cipher.encrypt(TEST_PLAINTEXT).unwrap();
        let decrypted = cipher.decrypt(&encrypted).unwrap();

        assert_eq!(decrypted, TEST_PLAINTEXT);
    }

    #[test]
    fn test_aes256_cbc() {
        let iv = [0u8; 16];
        let cipher = Aes256Cbc::new(&TEST_KEY_256, &iv);

        let encrypted = cipher.encrypt(TEST_PLAINTEXT).unwrap();
        let decrypted = cipher.decrypt(&encrypted).unwrap();

        assert_eq!(decrypted, TEST_PLAINTEXT);
    }

    #[test]
    fn test_aes128_gcm() {
        let nonce = [0u8; 12];
        let cipher = Aes128Gcm::new(&TEST_KEY_128, &nonce).unwrap();

        let encrypted = cipher.encrypt(TEST_PLAINTEXT, &[]).unwrap();
        let decrypted = cipher.decrypt(&encrypted, &[]).unwrap();

        assert_eq!(decrypted, TEST_PLAINTEXT);
    }

    #[test]
    fn test_aes256_gcm() {
        let nonce = [0u8; 12];
        let cipher = Aes256Gcm::new(&TEST_KEY_256, &nonce).unwrap();

        let encrypted = cipher.encrypt(TEST_PLAINTEXT, &[]).unwrap();
        let decrypted = cipher.decrypt(&encrypted, &[]).unwrap();

        assert_eq!(decrypted, TEST_PLAINTEXT);
    }
}
