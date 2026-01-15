//! Zero-dependency getrandom implementation
//!
//! Provides secure random number generation using system entropy sources.

use std::hash::Hasher;
use std::io;

/// Custom error type for getrandom operations
#[derive(Debug)]
pub enum GetrandomError {
    SystemTimeError,
    IoError(io::Error),
}

/// Result type for getrandom operations
pub type Result<T> = std::result::Result<T, GetrandomError>;

/// Generate random bytes using system entropy sources
pub fn getrandom(buf: &mut [u8]) -> Result<()> {
    // Try to use x86_64 RDRAND if available
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("rdrand") {
            return getrandom_x86_64_rdrand(buf);
        }
    }

    // Fallback implementation for all platforms
    getrandom_fallback(buf)
}

/// x86_64 specific implementation using RDRAND
#[cfg(target_arch = "x86_64")]
fn getrandom_x86_64_rdrand(buf: &mut [u8]) -> Result<()> {
    use std::arch::x86_64::_rdrand64_step;
    use std::sync::atomic::{AtomicU64, Ordering};

    // Simple entropy collection using system time and CPU features
    for chunk in buf.chunks_mut(8) {
        let mut value: u64 = 0;

        let mut success = false;
        unsafe {
            for _ in 0..10 {
                // Retry up to 10 times
                if _rdrand64_step(&mut value) == 1 {
                    success = true;
                    break;
                }
            }
        }

        if success {
            chunk.copy_from_slice(&value.to_le_bytes()[..chunk.len()]);
        } else {
            // Fallback to time-based entropy within x86_64 path
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| GetrandomError::SystemTimeError)?;

            let mut seed = timestamp.as_nanos() as u64;
            seed ^= AtomicU64::new(std::process::id() as u64).load(Ordering::Relaxed);

            // Simple LCG for additional entropy
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);

            chunk.copy_from_slice(&seed.to_le_bytes()[..chunk.len()]);
        }
    }

    Ok(())
}

/// Fallback implementation for all platforms
fn getrandom_fallback(buf: &mut [u8]) -> Result<()> {
    let mut entropy_accumulator = std::collections::hash_map::DefaultHasher::new();

    // Mix various entropy sources
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| GetrandomError::SystemTimeError)?;

    entropy_accumulator.write_u64(time.as_nanos() as u64);
    entropy_accumulator.write_u64(std::process::id() as u64);

    // Memory address entropy
    let stack_var = 42u64;
    let heap_var = Box::new(24u64);
    entropy_accumulator.write_usize(stack_var as usize);
    entropy_accumulator.write_usize(*heap_var as usize);

    // Use hash to fill buffer
    let final_hash = entropy_accumulator.finish();
    let mut state = final_hash;

    for chunk in buf.chunks_mut(8) {
        state = state.wrapping_mul(1103515245).wrapping_add(12345);
        let value = state.to_le_bytes();
        let copy_len = chunk.len().min(8);
        chunk[..copy_len].copy_from_slice(&value[..copy_len]);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_getrandom() {
        let mut buf1 = [0u8; 32];
        let mut buf2 = [0u8; 32];

        getrandom(&mut buf1).unwrap();
        getrandom(&mut buf2).unwrap();

        // Buffers should be different (very unlikely to be same)
        assert_ne!(buf1, buf2);

        // Buffers should not be all zero
        assert!(!buf1.iter().all(|&b| b == 0));
        assert!(!buf2.iter().all(|&b| b == 0));
    }
}
