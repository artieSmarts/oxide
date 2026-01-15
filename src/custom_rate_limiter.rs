use crate::error_handling::{OxideError, OxideResult};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Type alias for request data
type RequestData = Vec<(Instant, u64)>;

/// Rate limiting algorithms
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Algorithm {
    TokenBucket,
    SlidingWindow,
}

/// Configuration for rate limiter
#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    pub algorithm: Algorithm,
    pub max_requests: u64,
    pub window_duration: Duration,
    pub burst_size: Option<u64>, // For token bucket burst handling
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            algorithm: Algorithm::TokenBucket,
            max_requests: 100,
            window_duration: Duration::from_secs(60),
            burst_size: Some(20),
        }
    }
}

/// Rate limit storage backend trait for distributed deployments
pub trait RateLimitStore: Send + Sync {
    fn get(&self, key: &str) -> OxideResult<Vec<(Instant, u64)>>;
    fn set(&self, key: &str, requests: Vec<(Instant, u64)>) -> OxideResult<()>;
    fn cleanup_expired(&self, key: &str, window_duration: Duration) -> OxideResult<()>;
}

/// In-memory storage backend
#[derive(Debug, Clone)]
pub struct MemoryStore {
    data: Arc<Mutex<std::collections::HashMap<String, RequestData>>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            data: Arc::new(Mutex::new(std::collections::HashMap::new())),
        }
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimitStore for MemoryStore {
    fn get(&self, key: &str) -> OxideResult<Vec<(Instant, u64)>> {
        let data = self
            .data
            .lock()
            .map_err(|_| OxideError::Recoverable("MemoryStore lock poisoned".to_string()))?;
        Ok(data.get(key).cloned().unwrap_or_default())
    }

    fn set(&self, key: &str, requests: Vec<(Instant, u64)>) -> OxideResult<()> {
        let mut data = self
            .data
            .lock()
            .map_err(|_| OxideError::Recoverable("MemoryStore lock poisoned".to_string()))?;
        data.insert(key.to_string(), requests);
        Ok(())
    }

    fn cleanup_expired(&self, key: &str, window_duration: Duration) -> OxideResult<()> {
        let mut data = self
            .data
            .lock()
            .map_err(|_| OxideError::Recoverable("MemoryStore lock poisoned".to_string()))?;
        if let Some(requests) = data.get_mut(key) {
            let now = Instant::now();
            requests.retain(|(time, _)| now.duration_since(*time) <= window_duration);
        }
        Ok(())
    }
}

/// Token bucket implementation for burst handling
#[derive(Debug)]
struct TokenBucket {
    tokens: f64,
    capacity: f64,
    refill_rate: f64, // tokens per second
    last_refill: Instant,
}

impl TokenBucket {
    fn new(capacity: u64, refill_rate: f64) -> Self {
        Self {
            tokens: capacity as f64,
            capacity: capacity as f64,
            refill_rate,
            last_refill: Instant::now(),
        }
    }

    fn allow_request(&mut self) -> bool {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill).as_secs_f64();
        self.last_refill = now;

        // Refill tokens based on elapsed time
        self.tokens = (self.tokens + elapsed * self.refill_rate).min(self.capacity);

        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// Sliding window implementation for precise rate limiting
#[derive(Debug)]
struct SlidingWindow {
    requests: VecDeque<Instant>,
    max_requests: usize,
    window_duration: Duration,
}

impl SlidingWindow {
    fn new(max_requests: usize, window_duration: Duration) -> Self {
        Self {
            requests: VecDeque::with_capacity(max_requests),
            max_requests,
            window_duration,
        }
    }

    fn allow_request(&mut self) -> bool {
        let now = Instant::now();
        let window_start = now - self.window_duration;

        // Remove expired requests from the front
        while self
            .requests
            .front()
            .map_or(false, |&time| time < window_start)
        {
            self.requests.pop_front();
        }

        if self.requests.len() < self.max_requests {
            self.requests.push_back(now);
            true
        } else {
            false
        }
    }
}

/// Main rate limiter struct
#[derive(Debug)]
pub struct RateLimiter<T: RateLimitStore> {
    config: RateLimitConfig,
    store: T,
    token_bucket_cache: Mutex<std::collections::HashMap<String, TokenBucket>>,
    sliding_window_cache: Mutex<std::collections::HashMap<String, SlidingWindow>>,
}

impl<T: RateLimitStore> RateLimiter<T> {
    pub fn new(config: RateLimitConfig, store: T) -> Self {
        Self {
            config,
            store,
            token_bucket_cache: Mutex::new(std::collections::HashMap::new()),
            sliding_window_cache: Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Check if request is allowed for the given key (e.g., user ID, IP address)
    pub fn check_rate(&self, key: &str) -> Result<(), RateLimitError> {
        match self.config.algorithm {
            Algorithm::TokenBucket => self.check_token_bucket(key),
            Algorithm::SlidingWindow => self.check_sliding_window(key),
        }
    }

    fn check_token_bucket(&self, key: &str) -> Result<(), RateLimitError> {
        let mut cache = self.token_bucket_cache.lock().map_err(|_| {
            RateLimitError::Internal("Token bucket cache lock poisoned".to_string())
        })?;

        let bucket = cache.entry(key.to_string()).or_insert_with(|| {
            let capacity = self.config.burst_size.unwrap_or(self.config.max_requests);
            let refill_rate =
                self.config.max_requests as f64 / self.config.window_duration.as_secs_f64();
            TokenBucket::new(capacity, refill_rate)
        });

        if bucket.allow_request() {
            Ok(())
        } else {
            Err(RateLimitError::RateLimitExceeded {
                retry_after: self.config.window_duration,
            })
        }
    }

    fn check_sliding_window(&self, key: &str) -> Result<(), RateLimitError> {
        let mut cache = self.sliding_window_cache.lock().map_err(|_| {
            RateLimitError::Internal("Sliding window cache lock poisoned".to_string())
        })?;

        let window = cache.entry(key.to_string()).or_insert_with(|| {
            SlidingWindow::new(
                self.config.max_requests as usize,
                self.config.window_duration,
            )
        });

        if window.allow_request() {
            Ok(())
        } else {
            Err(RateLimitError::RateLimitExceeded {
                retry_after: self.config.window_duration,
            })
        }
    }

    /// Get current request count for a key (for monitoring/debugging)
    pub fn get_request_count(&self, key: &str) -> OxideResult<u64> {
        match self.config.algorithm {
            Algorithm::TokenBucket => {
                // For token bucket, we can't easily get exact count, return estimated
                Ok(self.config.max_requests.saturating_sub(1))
            }
            Algorithm::SlidingWindow => {
                let cache = self.sliding_window_cache.lock().map_err(|_| {
                    OxideError::Recoverable("Sliding window cache lock poisoned".to_string())
                })?;
                if let Some(window) = cache.get(key) {
                    Ok(window.requests.len() as u64)
                } else {
                    Ok(0)
                }
            }
        }
    }

    /// Clear rate limit data for a key (useful for testing or admin operations)
    pub fn clear_key(&self, key: &str) -> OxideResult<()> {
        let mut tb_cache = self
            .token_bucket_cache
            .lock()
            .map_err(|_| OxideError::Recoverable("Token bucket cache lock poisoned".to_string()))?;
        tb_cache.remove(key);

        let mut sw_cache = self.sliding_window_cache.lock().map_err(|_| {
            OxideError::Recoverable("Sliding window cache lock poisoned".to_string())
        })?;
        sw_cache.remove(key);

        self.store.set(key, Vec::new())
    }
}

/// Rate limit error types
#[derive(Debug, Clone)]
pub enum RateLimitError {
    RateLimitExceeded { retry_after: Duration },
    Internal(String),
}

impl std::fmt::Display for RateLimitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RateLimitError::RateLimitExceeded { retry_after } => {
                write!(f, "Rate limit exceeded. Retry after {:?}", retry_after)
            }
            RateLimitError::Internal(msg) => write!(f, "Internal rate limiter error: {}", msg),
        }
    }
}

impl std::error::Error for RateLimitError {}

/// Convenient type alias for memory-backed rate limiter
pub type MemoryRateLimiter = RateLimiter<MemoryStore>;

/// Create a new memory-backed rate limiter with default config
pub fn new_memory_rate_limiter() -> MemoryRateLimiter {
    RateLimiter::new(RateLimitConfig::default(), MemoryStore::new())
}

/// Create a new memory-backed rate limiter with custom config
pub fn new_memory_rate_limiter_with_config(config: RateLimitConfig) -> MemoryRateLimiter {
    RateLimiter::new(config, MemoryStore::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_token_bucket_basic() {
        let config = RateLimitConfig {
            algorithm: Algorithm::TokenBucket,
            max_requests: 10,
            window_duration: Duration::from_secs(1),
            burst_size: Some(5),
        };
        let limiter = new_memory_rate_limiter_with_config(config);

        // Should allow requests up to burst size
        for _ in 0..5 {
            assert!(limiter.check_rate("test").is_ok());
        }

        // Should deny further requests
        assert!(limiter.check_rate("test").is_err());
    }

    #[test]
    fn test_sliding_window_basic() {
        let config = RateLimitConfig {
            algorithm: Algorithm::SlidingWindow,
            max_requests: 3,
            window_duration: Duration::from_secs(1),
            burst_size: None,
        };
        let limiter = new_memory_rate_limiter_with_config(config);

        // Should allow up to max_requests
        for _ in 0..3 {
            assert!(limiter.check_rate("test").is_ok());
        }

        // Should deny further requests
        assert!(limiter.check_rate("test").is_err());

        // Wait for window to slide
        thread::sleep(Duration::from_secs(2));

        // Should allow again
        assert!(limiter.check_rate("test").is_ok());
    }

    #[test]
    fn test_different_keys() {
        let limiter = new_memory_rate_limiter();

        // Different keys should be independent
        assert!(limiter.check_rate("user1").is_ok());
        assert!(limiter.check_rate("user1").is_ok());
        assert!(limiter.check_rate("user2").is_ok());
        assert!(limiter.check_rate("user2").is_ok());
    }
}
