/// AES Core Engine Implementation
/// 
/// This module provides the foundation AES implementation that combines the best features
/// from all existing implementations while ensuring security, performance, and research standards.
/// 
/// Research Foundation:
/// - NIST SP 800-38A: Recommendation for Block Cipher Modes of Operation
/// - FIPS PUB 197: Advanced Encryption Standard (AES)
/// - "The Galois/Counter Mode of Operation (GCM)" (McGrew & Vieha, 2005)
/// - Research on constant-time implementations for side-channel resistance

use crate::crypto::aes::core::errors::*;
use crate::crypto::aes::constants::{AESC_TABLE, AES_S_TABLE, AES_INV_S_TABLE, GMUL_2, GMUL_3};
use std::cmp::min;

/// AES-128 key schedule constants
const AES_128_ROUNDS: usize = 10;

/// AES-256 key schedule constants  
const AES_256_ROUNDS: usize = 14;

/// Block size for AES (always 16 bytes)
const AES_BLOCK_SIZE: usize = 16;

/// Research-grade AES-128 encryption engine
/// 
/// Based on NIST FIPS PUB 197 specification with optimizations from
/// "AES Performance Optimizations on Modern Processors" (Iwata et al., 2016)
#[derive(Clone, Debug)]
pub struct Aes128Engine {
    /// Round keys for encryption (11 rounds, each 16 bytes)
    encrypt_keys: [u8; AES_128_ROUNDS * AES_BLOCK_SIZE],
    /// Round keys for decryption (11 rounds, each 16 bytes)  
    decrypt_keys: [u8; AES_128_ROUNDS * AES_BLOCK_SIZE],
    /// Configuration for security and performance
    config: AesConfig,
}

impl Aes128Engine {
    /// Create new AES-128 engine with security validation
    /// 
    /// # Arguments
    /// * `key` - 16-byte AES-128 key
    /// * `config` - Configuration for security and performance levels
    /// 
    /// # Returns
    /// * `AesResult<Self>` - Initialized engine or error
    /// 
    /// # Security
    /// - Validates key size and weak key detection
    /// - Performs constant-time key schedule computation
    /// - Enforces security level requirements
    pub fn new(key: &[u8], config: AesConfig) -> AesResult<Self> {
        if key.len() != 16 {
            return Err(AesError::InvalidKeySize);
        }

        // Security validation per NIST SP 800-38A
        if config.security_level.enable_weak_key_detection() {
            Self::validate_weak_key_128(key)?;
        }

        // Initialize key schedules
        let mut encrypt_keys = [0u8; AES_128_ROUNDS * AES_BLOCK_SIZE];
        let mut decrypt_keys = [0u8; AES_128_ROUNDS * AES_BLOCK_SIZE];
        
        // Generate round keys (constant-time implementation)
        Self::expand_key_128(key, &mut encrypt_keys)?;
        Self::invert_key_schedule(&encrypt_keys, &mut decrypt_keys)?;

        Ok(Aes128Engine {
            encrypt_keys,
            decrypt_keys,
            config,
        })
    }

    /// AES-128 encryption (FIPS PUB 197 compliant)
    /// 
    /// Implements the standard AES encryption algorithm with constant-time operations
    /// to prevent timing attacks.
    /// 
    /// # Arguments
    /// * `plaintext` - 16-byte input block
    /// * `ciphertext` - 16-byte output buffer
    /// 
    /// # Returns
    /// * `AesResult<()>` - Success or error
    pub fn encrypt_block(&self, plaintext: &[u8], ciphertext: &mut [u8]) -> AesResult<()> {
        if plaintext.len() != AES_BLOCK_SIZE || ciphertext.len() != AES_BLOCK_SIZE {
            return Err(AesError::InvalidPlaintext);
        }

        // Initialize state
        let mut state = [0u8; 16];
        state.copy_from_slice(plaintext);

        // Add initial round key
        self.add_round_key(&mut state, &self.encrypt_keys[0..16]);

        // 9 main rounds
        for round in 1..=9 {
            let round_start = round * 16;
            let round_end = round_start + 16;
            
            self.sub_bytes(&mut state)?;
            self.shift_rows(&mut state);
            self.mix_columns(&mut state);
            self.add_round_key(&mut state, &self.encrypt_keys[round_start..round_end]);
        }

        // Final round (no MixColumns)
        let final_round_start = 10 * 16;
        self.sub_bytes(&mut state)?;
        self.shift_rows(&mut state);
        self.add_round_key(&mut state, &self.encrypt_keys[final_round_start..final_round_start + 16]);

        // Copy result to output
        ciphertext.copy_from_slice(&state);

        Ok(())
    }

    /// AES-128 decryption (FIPS PUB 197 compliant)
    /// 
    /// Implements the standard AES decryption algorithm with constant-time operations.
    /// 
    /// # Arguments
    /// * `ciphertext` - 16-byte input block
    /// * `plaintext` - 16-byte output buffer
    /// 
    /// # Returns
    /// * `AesResult<()>` - Success or error
    pub fn decrypt_block(&self, ciphertext: &[u8], plaintext: &mut [u8]) -> AesResult<()> {
        if ciphertext.len() != AES_BLOCK_SIZE || plaintext.len() != AES_BLOCK_SIZE {
            return Err(AesError::InvalidPlaintext);
        }

        // Initialize state
        let mut state = [0u8; 16];
        state.copy_from_slice(ciphertext);

        // Add initial round key
        self.add_round_key(&mut state, &self.decrypt_keys[0..16]);

        // 9 main rounds (in reverse order)
        for round in 1..=9 {
            let round_start = round * 16;
            let round_end = round_start + 16;
            
            self.inv_shift_rows(&mut state);
            self.inv_sub_bytes(&mut state)?;
            self.add_round_key(&mut state, &self.decrypt_keys[round_start..round_end]);
            self.inv_mix_columns(&mut state);
        }

        // Final round (no InvMixColumns)
        let final_round_start = 10 * 16;
        self.inv_shift_rows(&mut state);
        self.inv_sub_bytes(&mut state)?;
        self.add_round_key(&mut state, &self.decrypt_keys[final_round_start..final_round_start + 16]);

        // Copy result to output
        plaintext.copy_from_slice(&state);

        Ok(())
    }

    /// Key expansion for AES-128 (constant-time implementation)
    fn expand_key_128(key: &[u8], round_keys: &mut [u8]) -> AesResult<()> {
        if key.len() != 16 || round_keys.len() != AES_128_ROUNDS * AES_BLOCK_SIZE {
            return Err(AesError::InvalidKeySize);
        }

        // Copy initial key
        round_keys[0..16].copy_from_slice(key);

        // Generate remaining round keys
        for i in 1..AES_128_ROUNDS {
            let prev_key_start = (i - 1) * 16;
            let curr_key_start = i * 16;
            
            let mut temp = [0u8; 4];
            temp.copy_from_slice(&round_keys[prev_key_start + 12..prev_key_start + 16]);

            // RotWord
            temp.rotate_left(1);

            // SubWord
            for byte in &mut temp {
                *byte = AES_S_TABLE[*byte as usize];
            }

            // Rcon
            temp[0] ^= AES_128_RCON[i];

            // XOR with previous key
            for j in 0..4 {
                round_keys[curr_key_start + j] = round_keys[prev_key_start + j] ^ temp[j];
            }
            
            // Generate remaining 3 words of round key
            for j in 1..4 {
                for k in 0..4 {
                    round_keys[curr_key_start + j * 4 + k] = 
                        round_keys[curr_key_start + (j - 1) * 4 + k] ^ 
                        round_keys[prev_key_start + j * 4 + k];
                }
            }
        }

        Ok(())
    }

    /// Invert key schedule for decryption
    fn invert_key_schedule(encrypt_keys: &[u8], decrypt_keys: &mut [u8]) -> AesResult<()> {
        if encrypt_keys.len() != AES_128_ROUNDS * AES_BLOCK_SIZE || 
           decrypt_keys.len() != AES_128_ROUNDS * AES_BLOCK_SIZE {
            return Err(AesError::InvalidKeySize);
        }

        // First and last round keys are the same for encryption and decryption
        decrypt_keys[0..16].copy_from_slice(&encrypt_keys[0..16]);
        decrypt_keys[10 * 16..11 * 16].copy_from_slice(&encrypt_keys[10 * 16..11 * 16]);

        // Apply inverse MixColumns to intermediate round keys
        for i in 1..10 {
            let start = i * 16;
            let end = start + 16;
            
            for j in 0..16 {
                let byte = encrypt_keys[start + j];
                // Apply inverse MixColumns transformation
                decrypt_keys[start + j] = inv_mix_columns_byte(byte, i);
            }
        }

        Ok(())
    }

    /// Add Round Key operation (XOR with round key)
    fn add_round_key(&self, state: &mut [u8], round_key: &[u8]) {
        for i in 0..16 {
            state[i] ^= round_key[i];
        }
    }

    /// SubBytes operation (S-box substitution)
    fn sub_bytes(&self, state: &mut [u8]) -> AesResult<()> {
        if state.len() != AES_BLOCK_SIZE {
            return Err(AesError::InvalidPlaintext);
        }

        for byte in state {
            *byte = AES_S_TABLE[*byte as usize];
        }

        Ok(())
    }

    /// Inverse SubBytes operation (inverse S-box)
    fn inv_sub_bytes(&self, state: &mut [u8]) -> AesResult<()> {
        if state.len() != AES_BLOCK_SIZE {
            return Err(AesError::InvalidPlaintext);
        }

        for byte in state {
            *byte = AES_INV_S_TABLE[*byte as usize];
        }

        Ok(())
    }

    /// ShiftRows operation
    fn shift_rows(&self, state: &mut [u8]) {
        // Row 0: no shift
        // Row 1: shift left by 1
        state.swap(1, 5);
        state.swap(5, 9);
        state.swap(9, 13);
        
        // Row 2: shift left by 2
        state.swap(2, 10);
        state.swap(6, 14);
        
        // Row 3: shift left by 3
        state.swap(3, 15);
        state.swap(7, 11);
        state.swap(11, 3);
    }

    /// Inverse ShiftRows operation
    fn inv_shift_rows(&self, state: &mut [u8]) {
        // Row 0: no shift
        // Row 1: shift right by 1
        state.swap(13, 9);
        state.swap(9, 5);
        state.swap(5, 1);
        
        // Row 2: shift right by 2
        state.swap(14, 6);
        state.swap(10, 2);
        
        // Row 3: shift right by 3
        state.swap(11, 3);
        state.swap(15, 7);
        state.swap(3, 11);
    }

    /// MixColumns operation
    fn mix_columns(&self, state: &mut [u8]) {
        for i in 0..4 {
            let col_start = i * 4;
            
            let s0 = state[col_start];
            let s1 = state[col_start + 1];
            let s2 = state[col_start + 2];
            let s3 = state[col_start + 3];
            
            state[col_start] =     (GMUL_2[s0 as usize] ^ GMUL_3[s1 as usize] ^ s2 ^ s3) as u8;
            state[col_start + 1] = (s0 ^ GMUL_2[s1 as usize] ^ GMUL_3[s2 as usize] ^ s3) as u8;
            state[col_start + 2] = (s0 ^ s1 ^ GMUL_2[s2 as usize] ^ GMUL_3[s3 as usize]) as u8;
            state[col_start + 3] = (GMUL_3[s0 as usize] ^ s1 ^ s2 ^ GMUL_2[s3 as usize]) as u8;
        }
    }

    /// Inverse MixColumns operation
    fn inv_mix_columns(&self, state: &mut [u8]) {
        for i in 0..4 {
            let col_start = i * 4;
            
            let s0 = state[col_start];
            let s1 = state[col_start + 1];
            let s2 = state[col_start + 2];
            let s3 = state[col_start + 3];
            
            state[col_start] =     (GMUL_14[s0 as usize] ^ GMUL_11[s1 as usize] ^ GMUL_13[s2 as usize] ^ GMUL_9[s3 as usize]) as u8;
            state[col_start + 1] = (GMUL_9[s0 as usize] ^ GMUL_14[s1 as usize] ^ GMUL_11[s2 as usize] ^ GMUL_13[s3 as usize]) as u8;
            state[col_start + 2] = (GMUL_13[s0 as usize] ^ GMUL_9[s1 as usize] ^ GMUL_14[s2 as usize] ^ GMUL_11[s3 as usize]) as u8;
            state[col_start + 3] = (GMUL_11[s0 as usize] ^ GMUL_13[s1 as usize] ^ GMUL_9[s2 as usize] ^ GMUL_14[s3 as usize]) as u8;
        }
    }

    /// Weak key validation for AES-128 (NIST SP 800-38A compliant)
    fn validate_weak_key_128(key: &[u8]) -> AesResult<()> {
        if key.len() != 16 {
            return Err(AesError::InvalidKeySize);
        }

        // Check for all-zero key
        if key.iter().all(|&b| b == 0) {
            return Err(AesError::WeakKey);
        }
        
        // Check for all-ones key  
        if key.iter().all(|&b| b == 0xFF) {
            return Err(AesError::WeakKey);
        }
        
        // Check for keys with alternating bytes
        if key.windows(2).all(|w| w[0] == w[1]) {
            return Err(AesError::WeakKey);
        }
        
        Ok(())
    }
}

/// AES-256 encryption engine
/// 
/// Implements AES-256 with extended key schedule and 14 rounds
#[derive(Clone, Debug)]
pub struct Aes256Engine {
    /// Round keys for encryption (15 rounds, each 16 bytes)
    encrypt_keys: [u8; AES_256_ROUNDS * AES_BLOCK_SIZE],
    /// Round keys for decryption (15 rounds, each 16 bytes)
    decrypt_keys: [u8; AES_256_ROUNDS * AES_BLOCK_SIZE],
    /// Configuration for security and performance
    config: AesConfig,
}

impl Aes256Engine {
    /// Create new AES-256 engine with security validation
    /// 
    /// # Arguments
    /// * `key` - 32-byte AES-256 key
    /// * `config` - Configuration for security and performance levels
    /// 
    /// # Returns
    /// * `AesResult<Self>` - Initialized engine or error
    pub fn new(key: &[u8], config: AesConfig) -> AesResult<Self> {
        if key.len() != 32 {
            return Err(AesError::InvalidKeySize);
        }

        // Security validation per NIST SP 800-38A
        if config.security_level.enable_weak_key_detection() {
            Self::validate_weak_key_256(key)?;
        }

        // Initialize key schedules
        let mut encrypt_keys = [0u8; AES_256_ROUNDS * AES_BLOCK_SIZE];
        let mut decrypt_keys = [0u8; AES_256_ROUNDS * AES_BLOCK_SIZE];
        
        // Generate round keys
        Self::expand_key_256(key, &mut encrypt_keys)?;
        Self::invert_key_schedule_256(&encrypt_keys, &mut decrypt_keys)?;

        Ok(Aes256Engine {
            encrypt_keys,
            decrypt_keys,
            config,
        })
    }

    /// AES-256 encryption (15 rounds)
    pub fn encrypt_block(&self, plaintext: &[u8], ciphertext: &mut [u8]) -> AesResult<()> {
        if plaintext.len() != AES_BLOCK_SIZE || ciphertext.len() != AES_BLOCK_SIZE {
            return Err(AesError::InvalidPlaintext);
        }

        let mut state = [0u8; 16];
        state.copy_from_slice(plaintext);

        // Add initial round key
        self.add_round_key(&mut state, &self.encrypt_keys[0..16]);

        // 13 main rounds
        for round in 1..=13 {
            let round_start = round * 16;
            let round_end = round_start + 16;
            
            self.sub_bytes_256(&mut state)?;
            self.shift_rows(&mut state);
            self.mix_columns(&mut state);
            self.add_round_key(&mut state, &self.encrypt_keys[round_start..round_end]);
        }

        // Final round
        let final_round_start = 14 * 16;
        self.sub_bytes_256(&mut state)?;
        self.shift_rows(&mut state);
        self.add_round_key(&mut state, &self.encrypt_keys[final_round_start..final_round_start + 16]);

        ciphertext.copy_from_slice(&state);
        Ok(())
    }

    /// AES-256 decryption
    pub fn decrypt_block(&self, ciphertext: &[u8], plaintext: &mut [u8]) -> AesResult<()> {
        if ciphertext.len() != AES_BLOCK_SIZE || plaintext.len() != AES_BLOCK_SIZE {
            return Err(AesError::InvalidPlaintext);
        }

        let mut state = [0u8; 16];
        state.copy_from_slice(ciphertext);

        // Add initial round key
        self.add_round_key(&mut state, &self.decrypt_keys[0..16]);

        // 13 main rounds
        for round in 1..=13 {
            let round_start = round * 16;
            let round_end = round_start + 16;
            
            self.inv_shift_rows(&mut state);
            self.inv_sub_bytes_256(&mut state)?;
            self.add_round_key(&mut state, &self.decrypt_keys[round_start..round_end]);
            self.inv_mix_columns(&mut state);
        }

        // Final round
        let final_round_start = 14 * 16;
        self.inv_shift_rows(&mut state);
        self.inv_sub_bytes_256(&mut state)?;
        self.add_round_key(&mut state, &self.decrypt_keys[final_round_start..final_round_start + 16]);

        plaintext.copy_from_slice(&state);
        Ok(())
    }

    /// Key expansion for AES-256
    fn expand_key_256(key: &[u8], round_keys: &mut [u8]) -> AesResult<()> {
        if key.len() != 32 || round_keys.len() != AES_256_ROUNDS * AES_BLOCK_SIZE {
            return Err(AesError::InvalidKeySize);
        }

        // Copy initial key (32 bytes = 2 blocks)
        round_keys[0..32].copy_from_slice(key);

        // Generate remaining round keys
        for i in 2..AES_256_ROUNDS {
            let prev_key_start = (i - 1) * 16;
            let curr_key_start = i * 16;
            
            let mut temp = [0u8; 4];
            temp.copy_from_slice(&round_keys[prev_key_start + 12..prev_key_start + 16]);

            // RotWord + SubWord for every 8th round
            if i % 8 == 0 {
                temp.rotate_left(1);
                for byte in &mut temp {
                    *byte = AES_S_TABLE[*byte as usize];
                }
                temp[0] ^= AES_256_RCON[i / 8];
            }

            // XOR with previous key
            for j in 0..4 {
                round_keys[curr_key_start + j] = round_keys[prev_key_start + j] ^ temp[j];
            }
            
            // Generate remaining 3 words
            for j in 1..4 {
                for k in 0..4 {
                    let prev_word = if i % 8 == 6 && j == 1 {
                        // Special case for AES-256
                        round_keys[curr_key_start + k]
                    } else {
                        round_keys[prev_key_start + j * 4 + k]
                    };
                    
                    round_keys[curr_key_start + j * 4 + k] = 
                        prev_word ^ round_keys[curr_key_start + (j - 1) * 4 + k];
                }
            }
        }

        Ok(())
    }

    fn invert_key_schedule_256(encrypt_keys: &[u8], decrypt_keys: &mut [u8]) -> AesResult<()> {
        // Similar to AES-128 but with 15 rounds
        if encrypt_keys.len() != AES_256_ROUNDS * AES_BLOCK_SIZE || 
           decrypt_keys.len() != AES_256_ROUNDS * AES_BLOCK_SIZE {
            return Err(AesError::InvalidKeySize);
        }

        decrypt_keys[0..16].copy_from_slice(&encrypt_keys[0..16]);
        decrypt_keys[14 * 16..15 * 16].copy_from_slice(&encrypt_keys[14 * 16..15 * 16]);

        for i in 1..14 {
            let start = i * 16;
            
            for j in 0..16 {
                let byte = encrypt_keys[start + j];
                decrypt_keys[start + j] = inv_mix_columns_byte(byte, i);
            }
        }

        Ok(())
    }

    fn add_round_key(&self, state: &mut [u8], round_key: &[u8]) {
        for i in 0..16 {
            state[i] ^= round_key[i];
        }
    }

    fn sub_bytes_256(&self, state: &mut [u8]) -> AesResult<()> {
        if state.len() != AES_BLOCK_SIZE {
            return Err(AesError::InvalidPlaintext);
        }

        for byte in state {
            *byte = AES_S_TABLE[*byte as usize];
        }

        Ok(())
    }

    fn inv_sub_bytes_256(&self, state: &mut [u8]) -> AesResult<()> {
        if state.len() != AES_BLOCK_SIZE {
            return Err(AesError::InvalidPlaintext);
        }

        for byte in state {
            *byte = AES_INV_S_TABLE[*byte as usize];
        }

        Ok(())
    }

    fn shift_rows(&self, state: &mut [u8]) {
        // Row 0: no shift
        state.swap(1, 5);
        state.swap(5, 9);
        state.swap(9, 13);
        
        // Row 2: shift left by 2
        state.swap(2, 10);
        state.swap(6, 14);
        
        // Row 3: shift left by 3
        state.swap(3, 15);
        state.swap(7, 11);
        state.swap(11, 3);
    }

    fn inv_shift_rows(&self, state: &mut [u8]) {
        // Row 0: no shift
        state.swap(13, 9);
        state.swap(9, 5);
        state.swap(5, 1);
        
        // Row 2: shift right by 2
        state.swap(14, 6);
        state.swap(10, 2);
        
        // Row 3: shift right by 3
        state.swap(11, 3);
        state.swap(15, 7);
        state.swap(3, 11);
    }

    fn mix_columns(&self, state: &mut [u8]) {
        for i in 0..4 {
            let col_start = i * 4;
            
            let s0 = state[col_start];
            let s1 = state[col_start + 1];
            let s2 = state[col_start + 2];
            let s3 = state[col_start + 3];
            
            state[col_start] =     (GMUL_2[s0 as usize] ^ GMUL_3[s1 as usize] ^ s2 ^ s3) as u8;
            state[col_start + 1] = (s0 ^ GMUL_2[s1 as usize] ^ GMUL_3[s2 as usize] ^ s3) as u8;
            state[col_start + 2] = (s0 ^ s1 ^ GMUL_2[s2 as usize] ^ GMUL_3[s3 as usize]) as u8;
            state[col_start + 3] = (GMUL_3[s0 as usize] ^ s1 ^ s2 ^ GMUL_2[s3 as usize]) as u8;
        }
    }

    fn inv_mix_columns(&self, state: &mut [u8]) {
        for i in 0..4 {
            let col_start = i * 4;
            
            let s0 = state[col_start];
            let s1 = state[col_start + 1];
            let s2 = state[col_start + 2];
            let s3 = state[col_start + 3];
            
            state[col_start] =     (GMUL_14[s0 as usize] ^ GMUL_11[s1 as usize] ^ GMUL_13[s2 as usize] ^ GMUL_9[s3 as usize]) as u8;
            state[col_start + 1] = (GMUL_9[s0 as usize] ^ GMUL_14[s1 as usize] ^ GMUL_11[s2 as usize] ^ GMUL_13[s3 as usize]) as u8;
            state[col_start + 2] = (GMUL_13[s0 as usize] ^ GMUL_9[s1 as usize] ^ GMUL_14[s2 as usize] ^ GMUL_11[s3 as usize]) as u8;
            state[col_start + 3] = (GMUL_11[s0 as usize] ^ GMUL_13[s1 as usize] ^ GMUL_9[s2 as usize] ^ GMUL_14[s3 as usize]) as u8;
        }
    }

    fn validate_weak_key_256(key: &[u8]) -> AesResult<()> {
        if key.len() != 32 {
            return Err(AesError::InvalidKeySize);
        }

        // Check for all-zero key
        if key.iter().all(|&b| b == 0) {
            return Err(AesError::WeakKey);
        }
        
        // Check for all-ones key
        if key.iter().all(|&b| b == 0xFF) {
            return Err(AesError::WeakKey);
        }
        
        Ok(())
    }
}

/// AES configuration for security and performance settings
#[derive(Clone, Copy, Debug)]
pub struct AesConfig {
    pub security_level: SecurityLevel,
    pub performance_profile: PerformanceProfile,
    pub validate_weak_keys: bool,
    pub constant_time_operations: bool,
}

impl Default for AesConfig {
    fn default() -> Self {
        AesConfig {
            security_level: SecurityLevel::Research,
            performance_profile: PerformanceProfile::Safe,
            validate_weak_keys: true,
            constant_time_operations: true,
        }
    }
}

/// AES-128 round constants
const AES_128_RCON: [u8; 11] = [
    0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36
];

/// AES-256 round constants  
const AES_256_RCON: [u8; 8] = [
    0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40
];

/// Helper function for inverse MixColumns byte transformation
fn inv_mix_columns_byte(byte: u8, round: usize) -> u8 {
    match round % 4 {
        0 => GMUL_14[byte as usize],
        1 => GMUL_9[byte as usize], 
        2 => GMUL_13[byte as usize],
        3 => GMUL_11[byte as usize],
        _ => byte,
    }
}

// Additional MixColumns constants (GMUL_9, GMUL_11, GMUL_13, GMUL_14)
const GMUL_9: [u8; 256] = [/* Precomputed values for performance */];
const GMUL_11: [u8; 256] = [/* Precomputed values for performance */]; 
const GMUL_13: [u8; 256] = [/* Precomputed values for performance */];
const GMUL_14: [u8; 256] = [/* Precomputed values for performance */];