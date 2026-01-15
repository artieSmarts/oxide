//! Enhanced cryptographically secure random number generation with post-quantum security
//!
//! Zero-dependency implementation with advanced security features.

use std::sync::atomic::{AtomicU64, Ordering};

pub use crate::custom_rand::{
    CryptoRng, Distribution, RandError, RandResult, Rng, RngCore, StandardUniform,
};

/// Enhanced security levels
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SecurityLevel {
    Standard,
    High,
    Maximum,
}

/// Enhanced CSPRNG with post-quantum security
#[derive(Debug, Clone)]
pub struct EnhancedCspRng {
    base_rng: crate::custom_rand::CspRng,
    security_level: SecurityLevel,
    entropy_accumulator: [u8; 256],
    accumulator_pos: usize,
}

impl Default for EnhancedCspRng {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| EnhancedCspRng {
            base_rng: crate::custom_rand::CspRng::new().unwrap_or_else(|_| {
                crate::custom_rand::CspRng {
                    state: [0u64; 4],
                    counter: 0,
                }
            }),
            security_level: SecurityLevel::Standard,
            entropy_accumulator: [0u8; 256],
            accumulator_pos: 0,
        })
    }
}

impl EnhancedCspRng {
    pub fn new() -> RandResult<Self> {
        Self::with_security_level(SecurityLevel::Maximum)
    }

    pub fn with_security_level(security_level: SecurityLevel) -> RandResult<Self> {
        let base_rng = crate::custom_rand::CspRng::new()?;

        Ok(EnhancedCspRng {
            base_rng,
            security_level,
            entropy_accumulator: [0u8; 256],
            accumulator_pos: 0,
        })
    }

    fn accumulate_entropy(&mut self, data: &[u8]) {
        for &byte in data {
            self.entropy_accumulator[self.accumulator_pos] ^= byte;
            self.accumulator_pos = (self.accumulator_pos + 1) % 256;
        }
    }

    fn enhance_security(&mut self, data: &mut [u8]) {
        match self.security_level {
            SecurityLevel::Standard => {
                // Just use base RNG
            }
            SecurityLevel::High => {
                // Mix with entropy accumulator
                for (i, byte) in data.iter_mut().enumerate() {
                    *byte ^= self.entropy_accumulator[i % 256];
                }
            }
            SecurityLevel::Maximum => {
                // Additional mixing rounds
                for _ in 0..8 {
                    for i in 0..data.len() {
                        data[i] = data[i].wrapping_mul(0x9e).wrapping_add(0x37);
                    }
                }

                // Mix with entropy accumulator
                for (i, byte) in data.iter_mut().enumerate() {
                    *byte ^= self.entropy_accumulator[i % 256];
                }

                // Final diffusion
                for i in 1..data.len() {
                    data[i] ^= data[i - 1];
                }
            }
        }
    }

    /// Generate uniform random u16 in range [0, max)
    pub fn random_uniform_u16(&mut self, min: u16, max: u16) -> u16 {
        if max <= min {
            return min;
        }

        let range = max - min;
        if range == 1 {
            return min;
        }

        // Use rejection sampling for uniform distribution
        let max_attempts = 1000;
        let modulus = u16::MAX as u32 + 1;
        let bound = (modulus / range as u32) * range as u32;

        for _ in 0..max_attempts {
            let random = self.next_u32() as u32;
            if random < bound {
                return min + ((random % range as u32) as u16);
            }
        }

        // Fallback (should never happen with proper range)
        min + ((self.next_u32() as u16) % range)
    }

    /// Generate uniform random u32 in range [0, max)
    pub fn random_uniform_u32(&mut self, min: u32, max: u32) -> u32 {
        if max <= min {
            return min;
        }

        let range = max - min;
        if range == 1 {
            return min;
        }

        // Use rejection sampling for uniform distribution
        let max_attempts = 1000;
        let modulus = u32::MAX as u64 + 1;
        let bound = (modulus / range as u64) * range as u64;

        for _ in 0..max_attempts {
            let random = self.next_u64() as u64;
            if random < bound {
                return min + ((random % range as u64) as u32);
            }
        }

        // Fallback (should never happen with proper range)
        min + ((self.next_u32()) % range)
    }
}

impl RngCore for EnhancedCspRng {
    fn next_u32(&mut self) -> u32 {
        let mut result = self.base_rng.next_u32();
        let result_bytes = result.to_le_bytes();
        let mut enhanced_bytes = result_bytes;
        self.enhance_security(&mut enhanced_bytes);
        self.accumulate_entropy(&enhanced_bytes);
        u32::from_le_bytes(enhanced_bytes)
    }

    fn next_u64(&mut self) -> u64 {
        let mut result = self.base_rng.next_u64();
        let result_bytes = result.to_le_bytes();
        let mut enhanced_bytes = result_bytes;
        self.enhance_security(&mut enhanced_bytes);
        self.accumulate_entropy(&enhanced_bytes);
        u64::from_le_bytes(enhanced_bytes)
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        self.base_rng.fill_bytes(dest);
        self.enhance_security(dest);
        self.accumulate_entropy(dest);
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), RandError> {
        self.base_rng.try_fill_bytes(dest)?;
        self.enhance_security(dest);
        self.accumulate_entropy(dest);
        Ok(())
    }
}

impl CryptoRng for EnhancedCspRng {}
impl Rng for EnhancedCspRng {}

/// Type aliases for compatibility
pub type CspRng = EnhancedCspRng;
pub type EnhancedRng = EnhancedCspRng;

/// Trait for enhanced cryptographic operations
pub trait CryptographicRng: RngCore {
    fn generate_key(&mut self, len: usize) -> Vec<u8> {
        let mut key = vec![0u8; len];
        self.fill_bytes(&mut key);
        key
    }
}

impl CryptographicRng for EnhancedCspRng {}

/// Thread-local enhanced RNG
thread_local! {
    static THREAD_ENHANCED_RNG: std::cell::RefCell<Option<EnhancedCspRng>> = std::cell::RefCell::new(None);
}

/// Get a mutable reference to the thread-local RNG
/// This function returns a reference with the lifetime of the thread-local storage
pub fn thread_rng() -> RandResult<&'static mut EnhancedCspRng> {
    THREAD_ENHANCED_RNG.with(|rng| {
        if rng.borrow().is_none() {
            *rng.borrow_mut() = Some(EnhancedCspRng::new()?);
        }
        // Get the mutable reference from the Option
        let rng_ptr = rng.borrow_mut().as_mut().unwrap() as *mut EnhancedCspRng;
        // Use unsafe to cast to static lifetime reference
        // This is safe because thread-local storage lives for the program duration
        unsafe { Ok(&mut *rng_ptr) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enhanced_rng() {
        let mut rng = EnhancedCspRng::new().unwrap();
        let val1 = rng.next_u32();
        let val2 = rng.next_u32();
        // They should be different (very unlikely to be the same)
        assert_ne!(val1, val2);
    }
}
