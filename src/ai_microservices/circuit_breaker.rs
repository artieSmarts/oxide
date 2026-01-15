//! Circuit Breaker Implementation for AI Microservices
//!
//! Provides fault isolation and resilience for AI service calls.

use crate::custom_serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::custom_log::trace as tracing_{error, info, warn};

/// Circuit breaker states
#[derive(Debug, Clone, PartialEq)]
pub enum CircuitState {
    /// Circuit breaker is closed - requests flow normally
    Closed,
    /// Circuit breaker is open - requests are rejected
    Open,
    /// Circuit breaker is half-open - testing if service has recovered
    HalfOpen,
}

/// Circuit breaker configuration
#[derive(Debug, Clone)]
pub struct CircuitConfig {
    /// Number of consecutive failures before opening circuit
    pub failure_threshold: u32,
    /// Timeout duration before trying half-open state
    pub timeout: Duration,
    /// Success threshold for half-open to closed transition
    pub success_threshold: u32,
}

/// Circuit breaker metrics
#[derive(Debug, Clone, Default)]
pub struct CircuitMetrics {
    pub total_requests: u64,
    pub successful_requests: u64,
    pub failed_requests: u64,
    pub circuit_state_changes: u64,
    pub last_state_change: Option<Instant>,
}

/// Circuit breaker implementation for AI services
#[derive(Debug)]
pub struct CircuitBreaker {
    /// Service name this circuit breaker protects
    service_name: String,
    /// Current circuit state
    state: CircuitState,
    /// Configuration parameters
    config: CircuitConfig,
    /// Failure tracking
    consecutive_failures: u32,
    /// Success tracking for half-open state
    consecutive_successes: u32,
    /// Timestamp of last state change
    last_state_change: Instant,
    /// Metrics tracking
    metrics: CircuitMetrics,
}

impl CircuitBreaker {
    /// Create new circuit breaker
    pub fn new(service_name: &str, failure_threshold: u32, timeout: Duration) -> Self {
        Self {
            service_name: service_name.to_string(),
            state: CircuitState::Closed,
            config: CircuitConfig {
                failure_threshold,
                timeout,
                success_threshold: 3, // Default success threshold
            },
            consecutive_failures: 0,
            consecutive_successes: 0,
            last_state_change: Instant::now(),
            metrics: CircuitMetrics::default(),
        }
    }

    /// Check if a request can be made through the circuit breaker
    pub fn can_request(&self) -> bool {
        match self.state {
            CircuitState::Closed => true,
            CircuitState::Open => {
                // Check if timeout has elapsed and we should try half-open
                self.last_state_change.elapsed() >= self.config.timeout
            }
            CircuitState::HalfOpen => true,
        }
    }

    /// Record a successful request
    pub fn record_success(&mut self) {
        self.metrics.total_requests += 1;
        self.metrics.successful_requests += 1;

        match self.state {
            CircuitState::Closed => {
                // Reset failure count on success
                self.consecutive_failures = 0;
                info!(
                    "Circuit breaker for {}: success recorded (closed state)",
                    self.service_name
                );
            }
            CircuitState::HalfOpen => {
                self.consecutive_successes += 1;

                if self.consecutive_successes >= self.config.success_threshold {
                    self.transition_to_closed();
                } else {
                    info!(
                        "Circuit breaker for {}: success recorded in half-open state ({}/{})",
                        self.service_name,
                        self.consecutive_successes,
                        self.config.success_threshold
                    );
                }
            }
            CircuitState::Open => {
                // This shouldn't happen if can_request() is checked first
                warn!(
                    "Circuit breaker for {}: success recorded in open state",
                    self.service_name
                );
            }
        }
    }

    /// Record a failed request
    pub fn record_failure(&mut self) {
        self.metrics.total_requests += 1;
        self.metrics.failed_requests += 1;

        match self.state {
            CircuitState::Closed => {
                self.consecutive_failures += 1;

                if self.consecutive_failures >= self.config.failure_threshold {
                    self.transition_to_open();
                } else {
                    info!(
                        "Circuit breaker for {}: failure recorded ({}/{})",
                        self.service_name, self.consecutive_failures, self.config.failure_threshold
                    );
                }
            }
            CircuitState::HalfOpen => {
                // Any failure in half-open state opens the circuit
                self.transition_to_open();
                error!(
                    "Circuit breaker for {}: failure in half-open state, transitioning to open",
                    self.service_name
                );
            }
            CircuitState::Open => {
                info!(
                    "Circuit breaker for {}: failure recorded (already open)",
                    self.service_name
                );
            }
        }
    }

    /// Transition circuit to open state
    fn transition_to_open(&mut self) {
        self.state = CircuitState::Open;
        self.last_state_change = Instant::now();
        self.metrics.circuit_state_changes += 1;
        self.metrics.last_state_change = Some(self.last_state_change);

        error!(
            "Circuit breaker for {}: transitioned to OPEN state after {} consecutive failures",
            self.service_name, self.consecutive_failures
        );
    }

    /// Transition circuit to closed state
    fn transition_to_closed(&mut self) {
        self.state = CircuitState::Closed;
        self.last_state_change = Instant::now();
        self.metrics.circuit_state_changes += 1;
        self.metrics.last_state_change = Some(self.last_state_change);
        self.consecutive_failures = 0;
        self.consecutive_successes = 0;

        info!(
            "Circuit breaker for {}: transitioned to CLOSED state after {} consecutive successes",
            self.service_name, self.consecutive_successes
        );
    }

    /// Transition circuit to half-open state
    fn transition_to_half_open(&mut self) {
        self.state = CircuitState::HalfOpen;
        self.last_state_change = Instant::now();
        self.metrics.circuit_state_changes += 1;
        self.metrics.last_state_change = Some(self.last_state_change);
        self.consecutive_successes = 0;

        info!(
            "Circuit breaker for {}: transitioned to HALF-OPEN state",
            self.service_name
        );
    }

    /// Get current circuit state
    pub fn get_state(&self) -> &CircuitState {
        &self.state
    }

    /// Get circuit breaker metrics
    pub fn get_metrics(&self) -> &CircuitMetrics {
        &self.metrics
    }

    /// Get circuit breaker statistics
    pub fn get_stats(&self) -> crate::custom_serde_json::Value {
        let success_rate = if self.metrics.total_requests > 0 {
            self.metrics.successful_requests as f64 / self.metrics.total_requests as f64
        } else {
            0.0
        };

        crate::json!({
            "service_name": self.service_name,
            "state": format!("{:?}", self.state),
            "consecutive_failures": self.consecutive_failures,
            "consecutive_successes": self.consecutive_successes,
            "last_state_change_seconds_ago": self.last_state_change.elapsed().as_secs(),
            "metrics": {
                "total_requests": self.metrics.total_requests,
                "successful_requests": self.metrics.successful_requests,
                "failed_requests": self.metrics.failed_requests,
                "success_rate": success_rate,
                "circuit_state_changes": self.metrics.circuit_state_changes,
            },
            "config": {
                "failure_threshold": self.config.failure_threshold,
                "timeout_seconds": self.config.timeout.as_secs(),
                "success_threshold": self.config.success_threshold,
            }
        })
    }

    /// Force transition to specific state (for testing/admin purposes)
    pub fn force_state(&mut self, new_state: CircuitState) {
        self.state = new_state;
        self.last_state_change = Instant::now();
        self.metrics.circuit_state_changes += 1;
        self.metrics.last_state_change = Some(self.last_state_change);

        match new_state {
            CircuitState::Closed => {
                self.consecutive_failures = 0;
                self.consecutive_successes = 0;
            }
            CircuitState::Open => {
                self.consecutive_successes = 0;
            }
            CircuitState::HalfOpen => {
                self.consecutive_failures = 0;
                self.consecutive_successes = 0;
            }
        }

        info!(
            "Circuit breaker for {}: manually transitioned to {:?}",
            self.service_name, new_state
        );
    }

    /// Check if circuit should transition from open to half-open
    pub fn should_attempt_reset(&self) -> bool {
        match self.state {
            CircuitState::Open => self.last_state_change.elapsed() >= self.config.timeout,
            _ => false,
        }
    }

    /// Attempt to reset circuit if timeout has elapsed
    pub fn attempt_reset(&mut self) -> bool {
        if self.should_attempt_reset() {
            self.transition_to_half_open();
            true
        } else {
            false
        }
    }

    /// Reset all metrics and state
    pub fn reset(&mut self) {
        self.state = CircuitState::Closed;
        self.consecutive_failures = 0;
        self.consecutive_successes = 0;
        self.last_state_change = Instant::now();
        self.metrics = CircuitMetrics::default();

        info!(
            "Circuit breaker for {}: reset to initial state",
            self.service_name
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circuit_breaker_initial_state() {
        let cb = CircuitBreaker::new("test_service", 3, Duration::from_secs(30));
        assert_eq!(*cb.get_state(), CircuitState::Closed);
        assert!(cb.can_request());
    }

    #[test]
    fn test_circuit_breaker_failure_threshold() {
        let mut cb = CircuitBreaker::new("test_service", 2, Duration::from_secs(30));

        // Initially can request
        assert!(cb.can_request());

        // Record failures
        cb.record_failure();
        assert_eq!(*cb.get_state(), CircuitState::Closed);
        assert!(cb.can_request());

        cb.record_failure();
        assert_eq!(*cb.get_state(), CircuitState::Open);
        assert!(!cb.can_request());
    }

    #[test]
    fn test_circuit_breaker_half_open_recovery() {
        let mut cb = CircuitBreaker::new("test_service", 2, Duration::from_secs(30));

        // Open the circuit
        cb.record_failure();
        cb.record_failure();
        assert_eq!(*cb.get_state(), CircuitState::Open);

        // Wait for timeout
        std::thread::sleep(Duration::from_millis(100));

        // Should attempt reset
        assert!(cb.should_attempt_reset());
        let reset_performed = cb.attempt_reset();
        assert!(reset_performed);
        assert_eq!(*cb.get_state(), CircuitState::HalfOpen);

        // Success should close circuit
        cb.record_success();
        cb.record_success();
        cb.record_success();
        assert_eq!(*cb.get_state(), CircuitState::Closed);
    }

    #[test]
    fn test_circuit_breaker_metrics() {
        let mut cb = CircuitBreaker::new("test_service", 3, Duration::from_secs(30));

        cb.record_success();
        cb.record_failure();
        cb.record_success();

        let metrics = cb.get_metrics();
        assert_eq!(metrics.total_requests, 3);
        assert_eq!(metrics.successful_requests, 2);
        assert_eq!(metrics.failed_requests, 1);
    }

    #[test]
    fn test_circuit_breaker_force_state() {
        let mut cb = CircuitBreaker::new("test_service", 3, Duration::from_secs(30));

        cb.force_state(CircuitState::Open);
        assert_eq!(*cb.get_state(), CircuitState::Open);

        cb.force_state(CircuitState::HalfOpen);
        assert_eq!(*cb.get_state(), CircuitState::HalfOpen);

        cb.force_state(CircuitState::Closed);
        assert_eq!(*cb.get_state(), CircuitState::Closed);
    }
}
