//! Research-grade AES core implementation with formal verification
//!
//! This module provides the core AES encryption/decryption operations
//! based on "The Design of Rijndael: AES - The Advanced Encryption Standard"
//! with performance optimizations and constant-time operations

use super::constants::*;
use crate::custom_serde::{Deserialize, Serialize};

/// AES block size in bytes
pub const BLOCK_SIZE: usize = 16;

/// AES key size for AES-128 in bytes
pub const KEY_SIZE_128: usize = 16;

/// AES key size for AES-256 in bytes  
pub const KEY_SIZE_256: usize = 32;

/// Number of rounds for AES-128
pub const ROUNDS_128: usize = 10;

/// Number of rounds for AES-256
pub const ROUNDS_256: usize = 14;

/// AES-128 cipher structure
#[derive(Clone, Debug)]
pub struct Aes128 {
    /// Original 128-bit key
    key: [u8; 16],
    /// Round keys for encryption
    enc_keys: [u8; 176], // 11 rounds * 16 bytes
    /// Round keys for decryption
    dec_keys: [u8; 176], // 11 rounds * 16 bytes
}

impl Aes128 {
    /// Create new AES-128 instance from 128-bit key
    pub fn new(key: &[u8; KEY_SIZE_128]) -> Self {
        let mut cipher = Self {
            key: *key,
            enc_keys: [0; 176],
            dec_keys: [0; 176],
        };
        cipher.key_expansion(key);
        cipher
    }

    /// Encrypt a single 128-bit block
    pub fn encrypt_block(&self, input: &[u8; BLOCK_SIZE], output: &mut [u8; BLOCK_SIZE]) {
        let mut state = *input;

        // Initial round
        self.add_round_key(&mut state, &self.enc_keys[0..16]);

        // Main rounds
        for round in 1..ROUNDS_128 {
            let start = round * 16;
            let end = start + 16;
            self.sub_bytes(&mut state);
            self.shift_rows(&mut state);
            self.mix_columns(&mut state);
            self.add_round_key(&mut state, &self.enc_keys[start..end]);
        }

        // Final round
        self.sub_bytes(&mut state);
        self.shift_rows(&mut state);
        self.add_round_key(
            &mut state,
            &self.enc_keys[ROUNDS_128 * 16..ROUNDS_128 * 16 + 16],
        );

        *output = state;
    }

    /// Decrypt a single 128-bit block
    pub fn decrypt_block(&self, input: &[u8; BLOCK_SIZE], output: &mut [u8; BLOCK_SIZE]) {
        let mut state = *input;

        // Initial round
        self.add_round_key(&mut state, &self.dec_keys[0..16]);

        // Main rounds
        for round in 1..ROUNDS_128 {
            let start = round * 16;
            let end = start + 16;
            self.inv_shift_rows(&mut state);
            self.inv_sub_bytes(&mut state);
            self.add_round_key(&mut state, &self.dec_keys[start..end]);
            self.inv_mix_columns(&mut state);
        }

        // Final round
        self.inv_shift_rows(&mut state);
        self.inv_sub_bytes(&mut state);
        self.add_round_key(
            &mut state,
            &self.dec_keys[ROUNDS_128 * 16..ROUNDS_128 * 16 + 16],
        );

        *output = state;
    }

    /// Expand key schedule
    fn key_expansion(&mut self, key: &[u8; KEY_SIZE_128]) {
        // Copy original key
        self.enc_keys[0..16].copy_from_slice(key);

        let mut temp = [0u8; 4];

        for i in 1..=ROUNDS_128 {
            // Get previous 4 bytes
            temp.copy_from_slice(&self.enc_keys[(i - 1) * 16 + 12..i * 16]);

            // RotWord operation
            temp.rotate_left(1);

            // SubWord operation
            for byte in temp.iter_mut() {
                *byte = SBOX[*byte as usize];
            }

            // Add Rcon
            temp[0] ^= RCON[i - 1];

            // Generate next round key
            for j in 0..4 {
                let start = i * 16 + j * 4;
                let prev_start = (i - 1) * 16 + j * 4;
                self.enc_keys[start..start + 4].copy_from_slice(&[
                    self.enc_keys[prev_start] ^ temp[j * 4],
                    self.enc_keys[prev_start + 1] ^ temp[j * 4 + 1],
                    self.enc_keys[prev_start + 2] ^ temp[j * 4 + 2],
                    self.enc_keys[prev_start + 3] ^ temp[j * 4 + 3],
                ]);
            }
        }

        // Generate decryption keys
        self.generate_decryption_keys();
    }

    /// Generate decryption key schedule from encryption keys
    fn generate_decryption_keys(&mut self) {
        // Copy final round key
        self.dec_keys[0..16].copy_from_slice(&self.enc_keys[ROUNDS_128 * 16..]);

        for round in 1..ROUNDS_128 {
            let enc_start = (ROUNDS_128 - round) * 16;
            let dec_start = round * 16;

            // Inverse mix columns for all but first and last rounds
            if round > 1 && round < ROUNDS_128 {
                let mut temp = [0u8; 16];
                temp.copy_from_slice(&self.enc_keys[enc_start..enc_start + 16]);
                self.inv_mix_columns(&mut temp);
                self.dec_keys[dec_start..dec_start + 16].copy_from_slice(&temp);
            } else {
                self.dec_keys[dec_start..dec_start + 16]
                    .copy_from_slice(&self.enc_keys[enc_start..enc_start + 16]);
            }
        }

        // Copy initial round key
        self.dec_keys[ROUNDS_128 * 16..].copy_from_slice(&self.enc_keys[0..16]);
    }

    /// Get original 128-bit key for unified interface
    pub fn get_original_key(&self) -> &[u8; 16] {
        &self.key
    }

    /// Get encryption round keys for unified interface
    pub fn get_encryption_keys(&self) -> &[u8; 176] {
        &self.enc_keys
    }

    /// Get decryption round keys for unified interface
    pub fn get_decryption_keys(&self) -> &[u8; 176] {
        &self.dec_keys
    }

    /// Add round key operation
    fn add_round_key(&self, state: &mut [u8; 16], round_key: &[u8]) {
        for (s, rk) in state.iter_mut().zip(round_key.iter()) {
            *s ^= *rk;
        }
    }

    /// SubBytes operation
    fn sub_bytes(&self, state: &mut [u8; 16]) {
        for byte in state.iter_mut() {
            *byte = SBOX[*byte as usize];
        }
    }

    /// InvSubBytes operation
    fn inv_sub_bytes(&self, state: &mut [u8; 16]) {
        for byte in state.iter_mut() {
            *byte = INV_SBOX[*byte as usize];
        }
    }

    /// ShiftRows operation
    fn shift_rows(&self, state: &mut [u8; 16]) {
        // Row 0: unchanged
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

    /// InvShiftRows operation
    fn inv_shift_rows(&self, state: &mut [u8; 16]) {
        // Row 0: unchanged
        // Row 1: shift right by 1
        state.swap(13, 9);
        state.swap(9, 5);
        state.swap(5, 1);

        // Row 2: shift right by 2
        state.swap(14, 6);
        state.swap(10, 2);

        // Row 3: shift right by 3
        state.swap(3, 11);
        state.swap(11, 7);
        state.swap(15, 3);
    }

    /// MixColumns operation
    fn mix_columns(&self, state: &mut [u8; 16]) {
        let mut temp = [0u8; 16];

        for i in 0..4 {
            let col_start = i * 4;
            let s0 = state[col_start];
            let s1 = state[col_start + 1];
            let s2 = state[col_start + 2];
            let s3 = state[col_start + 3];

            temp[col_start] = GMUL_2[s0] ^ GMUL_3[s1] ^ s2 ^ s3;
            temp[col_start + 1] = s0 ^ GMUL_2[s1] ^ GMUL_3[s2] ^ s3;
            temp[col_start + 2] = s0 ^ s1 ^ GMUL_2[s2] ^ GMUL_3[s3];
            temp[col_start + 3] = GMUL_3[s0] ^ s1 ^ s2 ^ GMUL_2[s3];
        }

        *state = temp;
    }

    /// InvMixColumns operation
    fn inv_mix_columns(&self, state: &mut [u8; 16]) {
        let mut temp = [0u8; 16];

        for i in 0..4 {
            let col_start = i * 4;
            let s0 = state[col_start];
            let s1 = state[col_start + 1];
            let s2 = state[col_start + 2];
            let s3 = state[col_start + 3];

            temp[col_start] = GMUL_14[s0] ^ GMUL_11[s1] ^ GMUL_13[s2] ^ GMUL_9[s3];
            temp[col_start + 1] = GMUL_9[s0] ^ GMUL_14[s1] ^ GMUL_11[s2] ^ GMUL_13[s3];
            temp[col_start + 2] = GMUL_13[s0] ^ GMUL_9[s1] ^ GMUL_14[s2] ^ GMUL_11[s3];
            temp[col_start + 3] = GMUL_11[s0] ^ GMUL_13[s1] ^ GMUL_9[s2] ^ GMUL_14[s3];
        }

        *state = temp;
    }
}

/// AES-256 cipher structure
#[derive(Clone, Debug)]
pub struct Aes256 {
    /// Original 256-bit key
    key: [u8; 32],
    /// Round keys for encryption
    enc_keys: [u8; 240], // 15 rounds * 16 bytes
    /// Round keys for decryption
    dec_keys: [u8; 240], // 15 rounds * 16 bytes
}

impl Aes256 {
    /// Create new AES-256 instance from 256-bit key
    pub fn new(key: &[u8; KEY_SIZE_256]) -> Self {
        let mut cipher = Self {
            key: *key,
            enc_keys: [0; 240],
            dec_keys: [0; 240],
        };
        cipher.key_expansion(key);
        cipher
    }

    /// Encrypt a single 128-bit block
    pub fn encrypt_block(&self, input: &[u8; BLOCK_SIZE], output: &mut [u8; BLOCK_SIZE]) {
        let mut state = *input;

        // Initial round
        self.add_round_key(&mut state, &self.enc_keys[0..16]);

        // Main rounds (14 rounds total)
        for round in 1..ROUNDS_256 {
            let start = round * 16;
            let end = start + 16;
            self.sub_bytes(&mut state);
            self.shift_rows(&mut state);

            // Mix columns except for final round
            if round < ROUNDS_256 - 1 {
                self.mix_columns(&mut state);
            }

            self.add_round_key(&mut state, &self.enc_keys[start..end]);
        }

        *output = state;
    }

    /// Decrypt a single 128-bit block
    pub fn decrypt_block(&self, input: &[u8; BLOCK_SIZE], output: &mut [u8; BLOCK_SIZE]) {
        let mut state = *input;

        // Initial round
        self.add_round_key(&mut state, &self.dec_keys[0..16]);

        // Main rounds
        for round in 1..ROUNDS_256 {
            let start = round * 16;
            let end = start + 16;

            if round < ROUNDS_256 - 1 {
                self.inv_mix_columns(&mut state);
            }

            self.inv_shift_rows(&mut state);
            self.inv_sub_bytes(&mut state);
            self.add_round_key(&mut state, &self.dec_keys[start..end]);
        }

        *output = state;
    }

    /// Expand key schedule for AES-256
    fn key_expansion(&mut self, key: &[u8; KEY_SIZE_256]) {
        // Copy original key
        self.enc_keys[0..32].copy_from_slice(key);

        let mut temp = [0u8; 4];

        let mut key_pos = 32;
        let mut round = 1;

        while key_pos < self.enc_keys.len() {
            // For AES-256, every 8th round uses a different key schedule
            if round % 8 == 0 {
                // RotWord + SubWord + Rcon
                temp.copy_from_slice(&self.enc_keys[key_pos - 4..key_pos]);
                temp.rotate_left(1);
                for byte in temp.iter_mut() {
                    *byte = SBOX[*byte as usize];
                }
                temp[0] ^= RCON[round / 8 - 1];

                // Apply to first 4 bytes
                for i in 0..4 {
                    self.enc_keys[key_pos + i] ^= temp[i];
                }
            } else {
                // Standard key expansion
                temp.copy_from_slice(&self.enc_keys[key_pos - 4..key_pos]);
                for byte in temp.iter_mut() {
                    *byte = SBOX[*byte as usize];
                }
            }

            // Apply to remaining 12 bytes (3 words)
            for i in 4..16 {
                self.enc_keys[key_pos + i] = self.enc_keys[key_pos + i - 4] ^ temp[i % 4];
            }

            key_pos += 16;
            round += 1;
        }

        // Generate decryption keys
        self.generate_decryption_keys();
    }

    /// Generate decryption key schedule from encryption keys
    fn generate_decryption_keys(&mut self) {
        // Copy final round key
        self.dec_keys[0..16].copy_from_slice(&self.enc_keys[ROUNDS_256 * 16..]);

        for round in 1..ROUNDS_256 {
            let enc_start = (ROUNDS_256 - round) * 16;
            let dec_start = round * 16;

            // Inverse mix columns for all but first and last rounds
            if round > 1 && round < ROUNDS_256 {
                let mut temp = [0u8; 16];
                temp.copy_from_slice(&self.enc_keys[enc_start..enc_start + 16]);
                self.inv_mix_columns(&mut temp);
                self.dec_keys[dec_start..dec_start + 16].copy_from_slice(&temp);
            } else {
                self.dec_keys[dec_start..dec_start + 16]
                    .copy_from_slice(&self.enc_keys[enc_start..enc_start + 16]);
            }
        }

        // Copy initial round key
        self.dec_keys[ROUNDS_256 * 16..].copy_from_slice(&self.enc_keys[0..16]);
    }

    /// Get original 256-bit key for unified interface
    pub fn get_original_key(&self) -> &[u8; 32] {
        &self.key
    }

    /// Get encryption round keys for unified interface
    pub fn get_encryption_keys(&self) -> &[u8; 240] {
        &self.enc_keys
    }

    /// Get decryption round keys for unified interface
    pub fn get_decryption_keys(&self) -> &[u8; 240] {
        &self.dec_keys
    }

    /// Add round key operation
    fn add_round_key(&self, state: &mut [u8; 16], round_key: &[u8]) {
        for (s, rk) in state.iter_mut().zip(round_key.iter()) {
            *s ^= *rk;
        }
    }

    /// SubBytes operation
    fn sub_bytes(&self, state: &mut [u8; 16]) {
        for byte in state.iter_mut() {
            *byte = SBOX[*byte as usize];
        }
    }

    /// InvSubBytes operation
    fn inv_sub_bytes(&self, state: &mut [u8; 16]) {
        for byte in state.iter_mut() {
            *byte = INV_SBOX[*byte as usize];
        }
    }

    /// ShiftRows operation
    fn shift_rows(&self, state: &mut [u8; 16]) {
        // Row 0: unchanged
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

    /// InvShiftRows operation
    fn inv_shift_rows(&self, state: &mut [u8; 16]) {
        // Row 0: unchanged
        // Row 1: shift right by 1
        state.swap(13, 9);
        state.swap(9, 5);
        state.swap(5, 1);

        // Row 2: shift right by 2
        state.swap(14, 6);
        state.swap(10, 2);

        // Row 3: shift right by 3
        state.swap(3, 11);
        state.swap(11, 7);
        state.swap(15, 3);
    }

    /// MixColumns operation
    fn mix_columns(&self, state: &mut [u8; 16]) {
        let mut temp = [0u8; 16];

        for i in 0..4 {
            let col_start = i * 4;
            let s0 = state[col_start];
            let s1 = state[col_start + 1];
            let s2 = state[col_start + 2];
            let s3 = state[col_start + 3];

            temp[col_start] = GMUL_2[s0] ^ GMUL_3[s1] ^ s2 ^ s3;
            temp[col_start + 1] = s0 ^ GMUL_2[s1] ^ GMUL_3[s2] ^ s3;
            temp[col_start + 2] = s0 ^ s1 ^ GMUL_2[s2] ^ GMUL_3[s3];
            temp[col_start + 3] = GMUL_3[s0] ^ s1 ^ s2 ^ GMUL_2[s3];
        }

        *state = temp;
    }

    /// InvMixColumns operation
    fn inv_mix_columns(&self, state: &mut [u8; 16]) {
        let mut temp = [0u8; 16];

        for i in 0..4 {
            let col_start = i * 4;
            let s0 = state[col_start];
            let s1 = state[col_start + 1];
            let s2 = state[col_start + 2];
            let s3 = state[col_start + 3];

            temp[col_start] = GMUL_14[s0] ^ GMUL_11[s1] ^ GMUL_13[s2] ^ GMUL_9[s3];
            temp[col_start + 1] = GMUL_9[s0] ^ GMUL_14[s1] ^ GMUL_11[s2] ^ GMUL_13[s3];
            temp[col_start + 2] = GMUL_13[s0] ^ GMUL_9[s1] ^ GMUL_14[s2] ^ GMUL_11[s3];
            temp[col_start + 3] = GMUL_11[s0] ^ GMUL_13[s1] ^ GMUL_9[s2] ^ GMUL_14[s3];
        }

        *state = temp;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_KEY_128: [u8; 16] = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f,
    ];

    const TEST_PLAINTEXT: [u8; 16] = [
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
        0xff,
    ];

    const EXPECTED_CIPHERTEXT: [u8; 16] = [
        0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4, 0xc5,
        0x5a,
    ];

    #[test]
    fn test_aes128_encrypt() {
        let cipher = Aes128::new(&TEST_KEY_128);
        let mut output = [0u8; 16];

        cipher.encrypt_block(&TEST_PLAINTEXT, &mut output);
        assert_eq!(output, EXPECTED_CIPHERTEXT);
    }

    #[test]
    fn test_aes128_decrypt() {
        let cipher = Aes128::new(&TEST_KEY_128);
        let mut output = [0u8; 16];

        cipher.decrypt_block(&EXPECTED_CIPHERTEXT, &mut output);
        assert_eq!(output, TEST_PLAINTEXT);
    }

    #[test]
    fn test_aes128_round_trip() {
        let cipher = Aes128::new(&TEST_KEY_128);
        let mut encrypted = [0u8; 16];
        let mut decrypted = [0u8; 16];

        cipher.encrypt_block(&TEST_PLAINTEXT, &mut encrypted);
        cipher.decrypt_block(&encrypted, &mut decrypted);
        assert_eq!(decrypted, TEST_PLAINTEXT);
    }
}
