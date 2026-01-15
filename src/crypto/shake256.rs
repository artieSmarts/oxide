//! SHAKE256 cryptographic hash function implementation
//! Part of the SHA-3 family

use std::convert::AsRef;

/// SHAKE256 extendable output function
#[derive(Debug, Clone)]
pub struct Shake256 {
    state: sha3::KeccakState,
}

impl Shake256 {
    /// Create a new SHAKE256 instance
    pub fn new() -> Self {
        Self {
            state: sha3::Keccak::new_shake(256),
        }
    }

    /// Update the hash with new data
    pub fn update(&mut self, data: &[u8]) {
        self.state.update(data);
    }

    /// Finalize and return the hash as a byte array
    pub fn finalize(mut self) -> [u8; 32] {
        let mut output = [0u8; 32];
        self.state.squeeze(&mut output);
        output
    }

    /// Finalize and return the hash with specified output length
    pub fn finalize_xof(mut self, output: &mut [u8]) {
        self.state.squeeze(output);
    }
}

/// SHAKE256 output for flexible output length
pub fn shake256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Shake256::new();
    hasher.update(data);
    hasher.finalize()
}

/// SHAKE256 output with custom length
pub fn shake256_output(data: &[u8], output_len: usize) -> Vec<u8> {
    let mut hasher = Shake256::new();
    hasher.update(data);
    let mut output = vec![0u8; output_len];
    hasher.finalize_xof(&mut output);
    output
}

/// SHAKE256 trait for extendable output functions
pub trait Shake256Hasher {
    fn update(&mut self, data: &[u8]);
    fn finalize(self) -> [u8; 32];
    fn finalize_xof(self, output: &mut [u8]);
}

impl Shake256Hasher for Shake256 {
    fn update(&mut self, data: &[u8]) {
        self.update(data);
    }

    fn finalize(self) -> [u8; 32] {
        self.finalize()
    }

    fn finalize_xof(self, output: &mut [u8]) {
        self.finalize_xof(output);
    }
}

/// SHAKE256 hasher for use in std::hash::Hasher
#[derive(Debug, Clone)]
pub struct Shake256Hasher {
    inner: Shake256,
}

impl Shake256Hasher {
    pub fn new() -> Self {
        Self {
            inner: Shake256::new(),
        }
    }
}

impl std::hash::Hasher for Shake256Hasher {
    fn finish(&self) -> u64 {
        let hash = self.inner.clone().finalize();
        u64::from_le_bytes([
            hash[0], hash[1], hash[2], hash[3],
            hash[4], hash[5], hash[6], hash[7],
        ])
    }

    fn write(&mut self, bytes: &[u8]) {
        self.inner.update(bytes);
    }
}

impl Default for Shake256Hasher {
    fn default() -> Self {
        Self::new()
    }
}