//! Oxide Component System - Error Recovery and Resilience
//! 
//! This module provides comprehensive error recovery strategies, circuit breaker patterns,
//! automatic retry logic, and graceful degradation mechanisms.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use tokio::time::{sleep, timeout};
use tracing::{debug, error, info, warn};
use serde::{Deserialize, Serialize};

use super::{OxideError, ErrorContext, ErrorCorrelationId};

/// Configuration for error recovery strategies
#[derive(Debug, Clone)]
pub struct RecoveryConfig {
    /// Maximum number of retry attempts
    pub max_retry_attempts: usize,
    /// Initial retry delay
    pub initial_retry_delay: Duration,
    /// Maximum retry delay
    pub max_retry_delay: Duration,
    /// Backoff multiplier for exponential backoff
    pub backoff_multiplier: f32,
    /// Circuit breaker failure threshold
    pub circuit_breaker_threshold: usize,
    /// Circuit breaker timeout duration
    pub circuit_breaker_timeout: Duration,
    /// Enable graceful degradation
    pub enable_graceful_degradation: bool,
    /// Recovery strategy preference
    pub preferred_strategy: RecoveryStrategy,
}

impl Default for RecoveryConfig {
    fn default() -> Self {
        Self {
            max_retry_attempts: 3,
            initial_retry_delay: Duration::from_millis(100),
            max_retry_delay: Duration::from_secs(30),
            backoff_multiplier: 2.0,
            circuit_breaker_threshold: 5,
            circuit_breaker_timeout: Duration::from_secs(60),
            enable_graceful_degradation: true,
            preferred_strategy: RecoveryStrategy::ExponentialBackoff,
        }
    }
}

/// Recovery strategies available for different error types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecoveryStrategy {
    /// No recovery - let the error propagate
    None,
    /// Immediate retry without delay
    ImmediateRetry,
    /// Exponential backoff retry
    ExponentialBackoff,
    /// Linear backoff retry
    LinearBackoff,
    /// Circuit breaker pattern
    CircuitBreaker,
    /// Graceful degradation
    GracefulDegradation,
    /// Fallback to alternative component
    Fallback,
    /// Retry with jitter
    RetryWithJitter,
}

impl RecoveryStrategy {
    /// Check if this strategy requires retries
    pub fn requires_retry(&self) -> bool {
        matches!(self, 
            RecoveryStrategy::ImmediateRetry | 
            RecoveryStrategy::ExponentialBackoff | 
            RecoveryStrategy::LinearBackoff | 
            RecoveryStrategy::RetryWithJitter
        )
    }
}

/// Circuit breaker state for fault tolerance
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CircuitBreakerState {
    /// Circuit breaker is closed (normal operation)
    Closed,
    /// Circuit breaker is open (failing fast)
    Open,
    /// Circuit breaker is half-open (testing recovery)
    HalfOpen,
}

impl CircuitBreakerState {
    /// Check if the circuit breaker allows requests
    pub fn allows_requests(&self) -> bool {
        matches!(self, CircuitBreakerState::Closed | CircuitBreakerState::HalfOpen)
    }
    
    /// Get the next state transition
    pub fn next_state(&self, success: bool) -> Self {
        match self {
            CircuitBreakerState::Closed => {
                if success { CircuitBreakerState::Closed } else { CircuitBreakerState::Closed }
            }
            CircuitBreakerState::Open => CircuitBreakerState::HalfOpen,
            CircuitBreakerState::HalfOpen => {
                if success { CircuitBreakerState::Closed } else { CircuitBreakerState::Open }
            }
        }
    }
}

/// Circuit breaker for fault tolerance
#[derive(Debug)]
pub struct CircuitBreaker {
    state: CircuitBreakerState,
    failure_count: usize,
    last_failure_time: Option<SystemTime>,
    config: RecoveryConfig,
}

impl CircuitBreaker {
    /// Create a new circuit breaker
    pub fn new(config: RecoveryConfig) -> Self {
        Self {
            state: CircuitBreakerState::Closed,
            failure_count: 0,
            last_failure_time: None,
            config,
        }
    }
    
    /// Check if requests are allowed
    pub fn allows_request(&mut self) -> bool {
        let now = SystemTime::now();
        
        match self.state {
            CircuitBreakerState::Open => {
                // Check if timeout has elapsed
                if let Some(last_failure) = self.last_failure_time {
                    if now.duration_since(last_failure).unwrap_or_default() >= self.config.circuit_breaker_timeout {
                        self.state = CircuitBreakerState::HalfOpen;
                        debug!("Circuit breaker transitioning to half-open state");
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            CircuitBreakerState::Closed | CircuitBreakerState::HalfOpen => true,
        }
    }
    
    /// Record a success
    pub fn record_success(&mut self) {
        self.failure_count = 0;
        if self.state != CircuitBreakerState::Closed {
            debug!("Circuit breaker recording success, transitioning to closed");
        }
        self.state = CircuitBreakerState::Closed;
    }
    
    /// Record a failure
    pub fn record_failure(&mut self) {
        self.failure_count += 1;
        self.last_failure_time = Some(SystemTime::now());
        
        if self.failure_count >= self.config.circuit_breaker_threshold && self.state == CircuitBreakerState::Closed {
            self.state = CircuitBreakerState::Open;
            warn!("Circuit breaker opening due to {} failures", self.failure_count);
        } else if self.state == CircuitBreakerState::HalfOpen {
            self.state = CircuitBreakerState::Open;
            debug!("Circuit breaker re-opening after failure in half-open state");
        }
    }
    
    /// Get current state
    pub fn state(&self) -> &CircuitBreakerState {
        &self.state
    }
    
    /// Get failure count
    pub fn failure_count(&self) -> usize {
        self.failure_count
    }
}

/// Retry configuration and state
#[derive(Debug)]
pub struct RetryState {
    attempt_count: usize,
    next_delay: Duration,
    start_time: Instant,
}

impl RetryState {
    /// Create a new retry state
    pub fn new(initial_delay: Duration) -> Self {
        Self {
            attempt_count: 0,
            next_delay: initial_delay,
            start_time: Instant::now(),
        }
    }
    
    /// Check if we can retry
    pub fn can_retry(&self, max_attempts: usize, max_duration: Duration) -> bool {
        self.attempt_count < max_attempts && 
        self.start_time.elapsed() < max_duration
    }
    
    /// Get the next delay duration
    pub fn next_delay(&self) -> Duration {
        self.next_delay
    }
    
    /// Increment attempt count and calculate next delay
    pub fn increment(&mut self, multiplier: f32, max_delay: Duration) {
        self.attempt_count += 1;
        self.next_delay = std::cmp::min(
            Duration::from_secs_f32(self.next_delay.as_secs_f32() * multiplier),
            max_delay
        );
    }
    
    /// Get current attempt count
    pub fn attempt_count(&self) -> usize {
        self.attempt_count
    }
}

/// Error recovery manager
#[derive(Debug)]
pub struct ErrorRecoveryManager {
    config: RecoveryConfig,
    circuit_breakers: HashMap<String, Arc<std::sync::Mutex<CircuitBreaker>>>,
    retry_states: HashMap<String, RetryState>,
    recovery_strategies: HashMap<String, RecoveryStrategy>,
}

impl ErrorRecoveryManager {
    /// Create a new error recovery manager
    pub fn new(config: RecoveryConfig) -> Self {
        Self {
            config,
            circuit_breakers: HashMap::new(),
            retry_states: HashMap::new(),
            recovery_strategies: HashMap::new(),
        }
    }
    
    /// Add a circuit breaker for a component
    pub fn add_circuit_breaker(&mut self, component_id: String, strategy: RecoveryStrategy) {
        let breaker = Arc::new(std::sync::Mutex::new(CircuitBreaker::new(self.config.clone())));
        self.circuit_breakers.insert(component_id, breaker);
        self.recovery_strategies.insert(component_id, strategy);
    }
    
    /// Attempt to recover from an error
    pub async fn recover_from_error<F, T>(
        &mut self,
        component_id: &str,
        error: OxideError,
        operation: F,
    ) -> Result<T, OxideError>
    where
        F: std::future::Future<Output = Result<T, OxideError>>,
    {
        let strategy = self.recovery_strategies.get(component_id)
            .unwrap_or(&self.config.preferred_strategy);
        
        match strategy {
            RecoveryStrategy::None => Err(error),
            RecoveryStrategy::ImmediateRetry => self.immediate_retry(component_id, error, operation).await,
            RecoveryStrategy::ExponentialBackoff => self.exponential_backoff_retry(component_id, error, operation).await,
            RecoveryStrategy::LinearBackoff => self.linear_backoff_retry(component_id, error, operation).await,
            RecoveryStrategy::RetryWithJitter => self.retry_with_jitter(component_id, error, operation).await,
            RecoveryStrategy::CircuitBreaker => self.circuit_breaker_recovery(component_id, error, operation).await,
            RecoveryStrategy::GracefulDegradation => self.graceful_degradation(component_id, error).await,
            RecoveryStrategy::Fallback => self.fallback_recovery(component_id, error).await,
        }
    }
    
    /// Immediate retry strategy
    async fn immediate_retry<F, T>(
        &mut self,
        component_id: &str,
        error: OxideError,
        mut operation: F,
    ) -> Result<T, OxideError>
    where
        F: std::future::Future<Output = Result<T, OxideError>>,
    {
        let retry_state = self.retry_states.entry(component_id.to_string())
            .or_insert_with(|| RetryState::new(self.config.initial_retry_delay));
        
        // Attempt the operation immediately
        match operation.await {
            Ok(result) => {
                retry_state.attempt_count = 0; // Reset on success
                Ok(result)
            }
            Err(e) => {
                if retry_state.can_retry(self.config.max_retry_attempts, Duration::from_secs(60)) {
                    retry_state.increment(1.0, self.config.max_retry_delay);
                    warn!("Immediate retry failed for component {}, attempting retry #{}", component_id, retry_state.attempt_count);
                    operation.await
                } else {
                    Err(e)
                }
            }
        }
    }
    
    /// Exponential backoff retry strategy
    async fn exponential_backoff_retry<F, T>(
        &mut self,
        component_id: &str,
        error: OxideError,
        mut operation: F,
    ) -> Result<T, OxideError>
    where
        F: std::future::Future<Output = Result<T, OxideError>>,
    {
        let retry_state = self.retry_states.entry(component_id.to_string())
            .or_insert_with(|| RetryState::new(self.config.initial_retry_delay));
        
        // Attempt the operation with exponential backoff
        loop {
            match operation.await {
                Ok(result) => {
                    retry_state.attempt_count = 0; // Reset on success
                    return Ok(result);
                }
                Err(e) => {
                    if !retry_state.can_retry(self.config.max_retry_attempts, Duration::from_secs(300)) {
                        return Err(e);
                    }
                    
                    let delay = retry_state.next_delay();
                    debug!("Exponential backoff retry for component {} after {}ms", component_id, delay.as_millis());
                    sleep(delay).await;
                    
                    retry_state.increment(self.config.backoff_multiplier, self.config.max_retry_delay);
                }
            }
        }
    }
    
    /// Linear backoff retry strategy
    async fn linear_backoff_retry<F, T>(
        &mut self,
        component_id: &str,
        error: OxideError,
        mut operation: F,
    ) -> Result<T, OxideError>
    where
        F: std::future::Future<Output = Result<T, OxideError>>,
    {
        let retry_state = self.retry_states.entry(component_id.to_string())
            .or_insert_with(|| RetryState::new(self.config.initial_retry_delay));
        
        loop {
            match operation.await {
                Ok(result) => {
                    retry_state.attempt_count = 0;
                    return Ok(result);
                }
                Err(e) => {
                    if !retry_state.can_retry(self.config.max_retry_attempts, Duration::from_secs(300)) {
                        return Err(e);
                    }
                    
                    let delay = retry_state.next_delay();
                    debug!("Linear backoff retry for component {} after {}ms", component_id, delay.as_millis());
                    sleep(delay).await;
                    
                    // Linear increment (add initial delay each time)
                    retry_state.attempt_count += 1;
                    retry_state.next_delay = std::cmp::min(
                        Duration::from_secs(retry_state.attempt_count as u64 * self.config.initial_retry_delay.as_secs()),
                        self.config.max_retry_delay
                    );
                }
            }
        }
    }
    
    /// Retry with jitter strategy
    async fn retry_with_jitter<F, T>(
        &mut self,
        component_id: &str,
        error: OxideError,
        mut operation: F,
    ) -> Result<T, OxideError>
    where
        F: std::future::Future<Output = Result<T, OxideError>>,
    {
        let retry_state = self.retry_states.entry(component_id.to_string())
            .or_insert_with(|| RetryState::new(self.config.initial_retry_delay));
        
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        loop {
            match operation.await {
                Ok(result) => {
                    retry_state.attempt_count = 0;
                    return Ok(result);
                }
                Err(e) => {
                    if !retry_state.can_retry(self.config.max_retry_attempts, Duration::from_secs(300)) {
                        return Err(e);
                    }
                    
                    // Add jitter (±25% of base delay)
                    let jitter = (rng.gen::<f32>() - 0.5) * 0.5;
                    let base_delay = retry_state.next_delay();
                    let jittered_delay = Duration::from_secs_f32(base_delay.as_secs_f32() * (1.0 + jitter));
                    let base_delay = retry_state.next_delay();
                    let jittered_delay = Duration::from_secs_f32(base_delay.as_secs_f32() * (1.0 + jitter));
                    
                    debug!("Retry with jitter for component {} after {}ms", component_id, jittered_delay.as_millis());
                    sleep(jittered_delay).await;
                    
                    retry_state.increment(self.config.backoff_multiplier, self.config.max_retry_delay);
                }
            }
        }
    }
    
    /// Circuit breaker recovery strategy
    async fn circuit_breaker_recovery<F, T>(
        &mut self,
        component_id: &str,
        error: OxideError,
        mut operation: F,
    ) -> Result<T, OxideError>
    where
        F: std::future::Future<Output = Result<T, OxideError>>,
    {
        let breaker = self.circuit_breakers.get(component_id)
            .ok_or_else(|| OxideError::configuration(format!("No circuit breaker found for component {}", component_id)))?;
        
        let mut breaker_guard = breaker.lock().unwrap();
        
        if !breaker_guard.allows_request() {
            warn!("Circuit breaker is open for component {}, failing fast", component_id);
            return Err(OxideError::configuration(format!("Circuit breaker open for component {}", component_id)));
        }
        
        // Attempt the operation with timeout
        let timeout_duration = Duration::from_secs(30);
        match timeout(timeout_duration, operation).await {
            Ok(result) => match result {
                Ok(value) => {
                    breaker_guard.record_success();
                    Ok(value)
                }
                Err(e) => {
                    breaker_guard.record_failure();
                    Err(e)
                }
            },
            Err(_) => {
                breaker_guard.record_failure();
                Err(OxideError::execution("Operation timed out during circuit breaker recovery"))
            }
        }
    }
    
    /// Graceful degradation strategy
    async fn graceful_degradation<F, T>(
        &mut self,
        component_id: &str,
        error: OxideError,
    ) -> Result<T, OxideError>
    where
        F: std::future::Future<Output = Result<T, OxideError>>,
    {
        if !self.config.enable_graceful_degradation {
            return Err(error);
        }
        
        warn!("Attempting graceful degradation for component {} due to error: {}", component_id, error);
        
        // For now, return a default or cached result
        // In a real implementation, this would depend on the component type
        Err(OxideError::execution(format!(
            "Component {} is degraded and cannot fulfill the request",
            component_id
        )))
    }
    
    /// Fallback strategy
    async fn fallback_recovery<F, T>(
        &mut self,
        component_id: &str,
        error: OxideError,
    ) -> Result<T, OxideError>
    where
        F: std::future::Future<Output = Result<T, OxideError>>,
    {
        warn!("Attempting fallback recovery for component {} due to error: {}", component_id, error);
        
        // In a real implementation, this would attempt to use an alternative component
        // For now, just return the error
        Err(OxideError::execution(format!(
            "Fallback not available for component {}",
            component_id
        )))
    }
    
    /// Get circuit breaker state for a component
    pub fn get_circuit_breaker_state(&self, component_id: &str) -> Option<&Arc<std::sync::Mutex<CircuitBreaker>>> {
        self.circuit_breakers.get(component_id)
    }
    
    /// Reset circuit breaker for a component
    pub fn reset_circuit_breaker(&mut self, component_id: &str) -> Result<(), OxideError> {
        if let Some(breaker) = self.circuit_breakers.get_mut(component_id) {
            let mut guard = breaker.lock().unwrap();
            guard.state = CircuitBreakerState::Closed;
            guard.failure_count = 0;
            guard.last_failure_time = None;
            info!("Circuit breaker reset for component {}", component_id);
            Ok(())
        } else {
            Err(OxideError::configuration(format!("No circuit breaker found for component {}", component_id)))
        }
    }
    
    /// Clear retry state for a component
    pub fn clear_retry_state(&mut self, component_id: &str) {
        self.retry_states.remove(component_id);
        info!("Retry state cleared for component {}", component_id);
    }
    
    /// Get recovery statistics
    pub fn get_recovery_stats(&self) -> RecoveryStats {
        let mut total_failures = 0;
        let mut open_circuits = 0;
        
        for breaker in self.circuit_breakers.values() {
            let guard = breaker.lock().unwrap();
            total_failures += guard.failure_count();
            if matches!(guard.state(), CircuitBreakerState::Open) {
                open_circuits += 1;
            }
        }
        
        RecoveryStats {
            total_components: self.circuit_breakers.len(),
            open_circuits,
            total_failures,
            active_retry_states: self.retry_states.len(),
        }
    }
}

/// Recovery statistics for monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryStats {
    pub total_components: usize,
    pub open_circuits: usize,
    pub total_failures: usize,
    pub active_retry_states: usize,
}

impl RecoveryStats {
    /// Calculate circuit breaker health percentage
    pub fn circuit_breaker_health(&self) -> f32 {
        if self.total_components == 0 {
            1.0
        } else {
            (self.total_components - self.open_circuits) as f32 / self.total_components as f32
        }
    }
}

/// Helper macro for creating recovery-aware operations
#[macro_export]
macro_rules! with_error_recovery {
    ($recovery:expr, $component_id:expr, $operation:expr) => {
        $recovery.recover_from_error($component_id, $operation).await
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    
    #[tokio::test]
    async fn test_circuit_breaker_creation() {
        let config = RecoveryConfig::default();
        let mut breaker = CircuitBreaker::new(config);
        
        assert!(breaker.allows_request());
        assert_eq!(breaker.state(), &CircuitBreakerState::Closed);
    }
    
    #[tokio::test]
    async fn test_circuit_breaker_failure_threshold() {
        let mut config = RecoveryConfig::default();
        config.circuit_breaker_threshold = 3;
        let mut breaker = CircuitBreaker::new(config);
        
        assert!(breaker.allows_request());
        
        // Record failures
        for _ in 0..3 {
            breaker.record_failure();
        }
        
        assert_eq!(breaker.state(), &CircuitBreakerState::Open);
        assert!(!breaker.allows_request());
    }
    
    #[tokio::test]
    async fn test_recovery_manager_immediate_retry() {
        let mut config = RecoveryConfig::default();
        config.preferred_strategy = RecoveryStrategy::ImmediateRetry;
        let mut manager = ErrorRecoveryManager::new(config);
        
        manager.add_circuit_breaker("test-component".to_string(), RecoveryStrategy::ImmediateRetry);
        
        let attempt_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let attempt_count_clone = Arc::clone(&attempt_count);
        
        let operation = async move {
            attempt_count_clone.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if attempt_count_clone.load(std::sync::atomic::Ordering::SeqCst) < 2 {
                Err(OxideError::execution("Temporary failure"))
            } else {
                Ok("success")
            }
        };
        
        let result = manager.recover_from_error("test-component", OxideError::execution("Initial error"), operation).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "success");
    }
    
    #[tokio::test]
    async fn test_recovery_manager_max_retries() {
        let mut config = RecoveryConfig::default();
        config.max_retry_attempts = 2;
        config.preferred_strategy = RecoveryStrategy::ImmediateRetry;
        let mut manager = ErrorRecoveryManager::new(config);
        
        manager.add_circuit_breaker("test-component".to_string(), RecoveryStrategy::ImmediateRetry);
        
        let operation = async move {
            Err(OxideError::execution("Persistent failure"))
        };
        
        let result = manager.recover_from_error("test-component", OxideError::execution("Initial error"), operation).await;
        assert!(result.is_err());
    }
}