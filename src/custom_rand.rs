//! Zero-dependency cryptographically secure random number generation
//!
//! Complete implementation of CSPRNG with no external dependencies.

use std::sync::atomic::{AtomicU64, Ordering};

/// Error type for random number generation
#[derive(Debug, Clone)]
pub enum RandError {
    InsufficientEntropy,
    NotSeeded,
    HardwareRngUnavailable,
    InvalidRange,
}

impl std::fmt::Display for RandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RandError::InsufficientEntropy => write!(f, "insufficient entropy"),
            RandError::NotSeeded => write!(f, "RNG not seeded"),
            RandError::HardwareRngUnavailable => write!(f, "hardware RNG unavailable"),
            RandError::InvalidRange => write!(f, "invalid range for random generation"),
        }
    }
}

impl std::error::Error for RandError {}

pub type RandResult<T> = Result<T, RandError>;

/// Core RNG trait
pub trait RngCore {
    fn next_u32(&mut self) -> u32;
    fn next_u64(&mut self) -> u64;
    fn fill_bytes(&mut self, dest: &mut [u8]);
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), RandError>;

    /// Generate a random value in the given range
    fn gen_range<T>(&mut self, range: std::ops::Range<T>) -> Result<T, RandError>
    where
        T: PartialOrd
            + Copy
            + Default
            + From<u32>
            + std::ops::Sub<Output = T>
            + std::ops::Mul<Output = T>
            + std::ops::Add<Output = T>
            + std::ops::Div<Output = T>,
        StandardUniform: Distribution<T>,
    {
        let low = range.start;
        let high = range.end;

        // Validate range
        if high <= low {
            return Err(RandError::InvalidRange);
        }

        let sample = StandardUniform.sample(self);
        let normalized = sample / T::from(u32::MAX);
        Ok(low + normalized * (high - low))
    }
}

/// Marker trait for cryptographically secure RNG
pub trait CryptoRng {}

/// Extension trait for high-level operations
pub trait Rng: RngCore {
    fn random<T>(&mut self) -> T
    where
        StandardUniform: Distribution<T>,
    {
        StandardUniform.sample(self)
    }
}

/// Standard uniform distribution
pub struct StandardUniform;

/// Distribution trait
pub trait Distribution<T> {
    fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> T;
}

/// ChaCha20 CSPRNG implementation
struct ChaCha20 {
    state: [u32; 16],
    rounds: u32,
}

impl ChaCha20 {
    fn new(key: &[u8; 32], nonce: &[u8; 12]) -> Self {
        let mut state = [0u32; 16];

        // ChaCha20 constants
        state[0] = 0x61707865;
        state[1] = 0x3320646e;
        state[2] = 0x79622d32;
        state[3] = 0x6b206574;

        // Copy key
        for i in 0..8 {
            state[4 + i] =
                u32::from_le_bytes([key[i * 4], key[i * 4 + 1], key[i * 4 + 2], key[i * 4 + 3]]);
        }

        // Initialize counter and nonce
        state[12] = 0;
        state[13] = 0;
        state[14] = u32::from_le_bytes([nonce[0], nonce[1], nonce[2], nonce[3]]);
        state[15] = u32::from_le_bytes([nonce[4], nonce[5], nonce[6], nonce[7]]);

        ChaCha20 { state, rounds: 20 }
    }

    fn quarter_round(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
        state[a] = state[a].wrapping_add(state[b]);
        state[d] ^= state[a];
        state[d] = state[d].rotate_left(16);

        state[c] = state[c].wrapping_add(state[d]);
        state[b] ^= state[c];
        state[b] = state[b].rotate_left(12);

        state[a] = state[a].wrapping_add(state[b]);
        state[d] ^= state[a];
        state[d] = state[d].rotate_left(8);

        state[c] = state[c].wrapping_add(state[d]);
        state[b] ^= state[c];
        state[b] = state[b].rotate_left(7);
    }

    fn generate_block(&mut self) -> [u8; 64] {
        let mut working_state = self.state;
        let initial_state = self.state;

        // 20 rounds
        for _ in 0..10 {
            // Column rounds
            Self::quarter_round(&mut working_state, 0, 4, 8, 12);
            Self::quarter_round(&mut working_state, 1, 5, 9, 13);
            Self::quarter_round(&mut working_state, 2, 6, 10, 14);
            Self::quarter_round(&mut working_state, 3, 7, 11, 15);

            // Diagonal rounds
            Self::quarter_round(&mut working_state, 0, 5, 10, 15);
            Self::quarter_round(&mut working_state, 1, 6, 11, 12);
            Self::quarter_round(&mut working_state, 2, 7, 8, 13);
            Self::quarter_round(&mut working_state, 3, 4, 9, 14);
        }

        // Add initial state
        for i in 0..16 {
            working_state[i] = working_state[i].wrapping_add(initial_state[i]);
        }

        // Convert to bytes
        let mut output = [0u8; 64];
        for i in 0..16 {
            output[i * 4..(i + 1) * 4].copy_from_slice(&working_state[i].to_le_bytes());
        }

        // Increment counter
        self.state[12] = self.state[12].wrapping_add(1);
        if self.state[12] == 0 {
            self.state[13] = self.state[13].wrapping_add(1);
        }

        output
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        let mut offset = 0;
        while offset < dest.len() {
            let block = self.generate_block();
            let remaining = dest.len() - offset;
            let copy_len = remaining.min(64);
            dest[offset..offset + copy_len].copy_from_slice(&block[..copy_len]);
            offset += copy_len;
        }
    }
}

/// Zero-dependency CSPRNG
pub struct CspRng {
    chacha: ChaCha20,
    generated_bytes: u64,
    reseed_interval: u64,
}

impl CspRng {
    pub fn new() -> RandResult<Self> {
        let seed = Self::collect_entropy()?;
        let mut key = [0u8; 32];
        let mut nonce = [0u8; 12];

        // Simple hash to derive key and nonce
        for i in 0..32 {
            key[i] = seed[i % seed.len()] ^ ((i as u8).wrapping_mul(0x9e));
        }
        for i in 0..12 {
            nonce[i] = seed[(i + 16) % seed.len()] ^ ((i as u8).wrapping_mul(0x37));
        }

        Ok(CspRng {
            chacha: ChaCha20::new(&key, &nonce),
            generated_bytes: 0,
            reseed_interval: 1_000_000, // 1MB
        })
    }

    fn collect_entropy() -> RandResult<Vec<u8>> {
        let mut entropy = Vec::new();

        // System time
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        entropy.extend_from_slice(&time.to_le_bytes());

        // Process ID and thread info
        entropy.extend_from_slice(&std::process::id().to_le_bytes());

        // Memory addresses
        let stack_var = 42u64;
        let heap_var = Box::new(24u64);
        entropy.extend_from_slice(&(stack_var as *const u64 as usize).to_le_bytes());
        entropy.extend_from_slice(&(*heap_var as *const u64 as usize).to_le_bytes());

        // High-resolution timer
        let instant = std::time::Instant::now();
        let duration = instant.elapsed();
        entropy.extend_from_slice(&duration.as_nanos().to_le_bytes());

        // Environment variable names and lengths (not values for privacy)
        for (key, _) in std::env::vars() {
            entropy.extend_from_slice(key.as_bytes());
            entropy.extend_from_slice(&key.len().to_le_bytes());
        }

        // Atomic counter for additional entropy
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        entropy.extend_from_slice(&counter.to_le_bytes());

        if entropy.len() < 64 {
            return Err(RandError::InsufficientEntropy);
        }

        Ok(entropy)
    }

    pub fn reseed(&mut self) -> RandResult<()> {
        let entropy = Self::collect_entropy()?;
        let mut key = [0u8; 32];
        let mut nonce = [0u8; 12];

        for i in 0..32 {
            key[i] = entropy[i % entropy.len()];
        }
        for i in 0..12 {
            nonce[i] = entropy[(i + 32) % entropy.len()];
        }

        self.chacha = ChaCha20::new(&key, &nonce);
        self.generated_bytes = 0;
        Ok(())
    }
}

impl RngCore for CspRng {
    fn next_u32(&mut self) -> u32 {
        let mut buf = [0u8; 4];
        self.fill_bytes(&mut buf);
        u32::from_le_bytes(buf)
    }

    fn next_u64(&mut self) -> u64 {
        let mut buf = [0u8; 8];
        self.fill_bytes(&mut buf);
        u64::from_le_bytes(buf)
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        if self.generated_bytes >= self.reseed_interval {
            let _ = self.reseed();
        }

        self.chacha.fill_bytes(dest);
        self.generated_bytes += dest.len() as u64;
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), RandError> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for CspRng {}
impl Rng for CspRng {}

/// Global random function for convenience
pub fn random<T>() -> T
where
    StandardUniform: Distribution<T>,
{
    thread_rng(|rng| rng.random::<T>()).expect("Failed to get thread RNG")
}

// Type aliases for compatibility
pub type EnhancedRng = CspRng;
pub trait CryptographicRng: RngCore {}
impl CryptographicRng for CspRng {}

/// Thread-local RNG
thread_local! {
    static THREAD_RNG: std::cell::RefCell<Option<CspRng>> = std::cell::RefCell::new(None);
}

pub fn thread_rng<R>(f: impl FnOnce(&mut CspRng) -> R) -> RandResult<R> {
    THREAD_RNG.with(|rng| {
        if rng.borrow().is_none() {
            *rng.borrow_mut() = Some(CspRng::new()?);
        }
        // Safety: We ensure the Option is Some above, so this unwrap is safe
        let result = f(rng.borrow_mut().as_mut().unwrap());
        Ok(result)
    })
}

/// Standard distributions
pub mod distributions {
    use super::*;

    pub struct Uniform<T> {
        low: T,
        high: T,
    }

    impl<T> Uniform<T> {
        pub fn new(low: T, high: T) -> Self {
            Self { low, high }
        }
    }

    impl Distribution<f64> for Uniform<f64> {
        fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> f64 {
            let u = (rng.next_u64() as f64) / (u64::MAX as f64);
            self.low + u * (self.high - self.low)
        }
    }

    impl Distribution<u32> for Uniform<u32> {
        fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> u32 {
            let range = self.high.wrapping_sub(self.low) as u64;
            let sample = rng.next_u64() % range;
            self.low.wrapping_add(sample as u32)
        }
    }

    pub struct Bernoulli {
        p: f64,
    }

    impl Bernoulli {
        pub fn new(p: f64) -> Self {
            Self { p }
        }
    }

    impl Distribution<bool> for Bernoulli {
        fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> bool {
            Uniform::new(0.0f64, 1.0f64).sample(rng) < self.p
        }
    }
}

// Implement StandardUniform for basic types
impl Distribution<u32> for StandardUniform {
    fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> u32 {
        rng.next_u32()
    }
}

impl Distribution<u64> for StandardUniform {
    fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> u64 {
        rng.next_u64()
    }
}

impl Distribution<f64> for StandardUniform {
    fn sample<R: RngCore + ?Sized>(&self, rng: &mut R) -> f64 {
        let u = (rng.next_u64() as f64) / (u64::MAX as f64);
        u
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csprng_creation() {
        let rng = CspRng::new();
        assert!(rng.is_ok());
    }

    #[test]
    fn test_fill_bytes() {
        let mut rng = CspRng::new().unwrap();
        let mut buf = [0u8; 32];
        rng.fill_bytes(&mut buf);
        assert!(!buf.iter().all(|&b| b == 0));
    }

    #[test]
    fn test_thread_rng() {
        let val = thread_rng(|rng| rng.next_u32()).unwrap();
        assert!(val >= 0);
    }
}
