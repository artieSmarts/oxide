//! Emergency Circuit Breaker for Universal Model Security
//! Provides automatic failure detection and recovery strategies

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use crate::error_unified::OxideError;

/// Circuit breaker states
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CircuitBreakerState {
    /// Normal operation state
    Closed,
    /// Circuit is open, blocking requests
    Open,
    /// Testing recovery with limited requests
    HalfOpen,
    /// Emergency shutdown state
    Shutdown,
}

/// Circuit breaker configuration
#[derive(Debug, Clone)]
pub struct CircuitBreakerConfig {
    pub failure_threshold: u32,
    pub recovery_timeout: Duration,
    pub half_open_max_calls: u32,
    pub success_threshold: u32,
    pub monitoring_window: Duration,
    pub emergency_shutdown_timeout: Duration,
}

impl Default for CircuitBreakerConfig {
    fn default() -> Self {
        Self {
            failure_threshold: 5,
            recovery_timeout: Duration::from_secs(60),
            half_open_max_calls: 3,
            success_threshold: 3,
            monitoring_window: Duration::from_secs(300),
            emergency_shutdown_timeout: Duration::from_secs(30),
        }
    }
}

/// Circuit breaker event types
#[derive(Debug, Clone)]
pub enum CircuitBreakerEvent {
    StateTransition {
        from: CircuitBreakerState,
        to: CircuitBreakerState,
        timestamp: u64,
        reason: String,
    },
    Failure {
        error_type: String,
        component: String,
        timestamp: u64,
    },
    Recovery {
        component: String,
        timestamp: u64,
    },
    EmergencyShutdown {
        component: String,
        timestamp: u64,
        reason: String,
    },
}

/// Circuit breaker statistics
#[derive(Debug, Clone, Default)]
pub struct CircuitBreakerStats {
    pub total_requests: u64,
    pub successful_requests: u64,
    pub failed_requests: u64,
    pub state_transitions: u64,
    pub emergency_shutdowns: u64,
    pub last_failure_time: Option<u64>,
    pub last_success_time: Option<u64>,
    pub consecutive_failures: u32,
    pub consecutive_successes: u32,
}

/// Emergency circuit breaker for universal model components
pub struct EmergencyCircuitBreaker {
    state: Arc<RwLock<CircuitBreakerState>>,
    config: CircuitBreakerConfig,
    stats: Arc<Mutex<CircuitBreakerStats>>,
    event_history: Arc<Mutex<Vec<CircuitBreakerEvent>>>,
    component_id: String,
    last_state_change: Arc<Mutex<Instant>>,
    failure_callbacks: Arc<Mutex<HashMap<String, Box<dyn Fn() + Send + Sync>>>>,
    recovery_callbacks: Arc<Mutex<HashMap<String, Box<dyn Fn() + Send + Sync>>>>,
}

impl EmergencyCircuitBreaker {
    /// Create a new emergency circuit breaker
    pub fn new(component_id: String, config: CircuitBreakerConfig) -> Self {
        Self {
            state: Arc::new(RwLock::new(CircuitBreakerState::Closed)),
            config,
            stats: Arc::new(Mutex::new(CircuitBreakerStats::default())),
            event_history: Arc::new(Mutex::new(Vec::new())),
            component_id,
            last_state_change: Arc::new(Mutex::new(Instant::now())),
            failure_callbacks: Arc::new(Mutex::new(HashMap::new())),
            recovery_callbacks: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Execute a function through the circuit breaker
    pub async fn execute<F, T>(&self, operation: F) -> Result<T, OxideError>
    where
        F: std::future::Future<Output = Result<T, OxideError>>,
    {
        let state = self.get_state();
        
        // Check if circuit is open or shutdown
        match state {
            CircuitBreakerState::Open => {
                if self.should_attempt_recovery() {
                    self.transition_to_half_open().await?;
                } else {
                    return Err(OxideError::Security(format!(
                        "Circuit breaker is OPEN for component: {}",
                        self.component_id
                    )));
                }
            }
            CircuitBreakerState::Shutdown => {
                return Err(OxideError::Security(format!(
                    "Circuit breaker is SHUTDOWN for component: {}",
                    self.component_id
                )));
            }
            _ => {}
        }

        // Execute the operation
        let result = operation.await;
        
        match &result {
            Ok(_) => self.record_success().await,
            Err(error) => self.record_failure(error.to_string()).await,
        }

        result
    }

    /// Emergency shutdown of the circuit breaker
    pub async fn emergency_shutdown(&self, reason: String) -> Result<(), OxideError> {
        let mut state = self.state.write().unwrap();
        let old_state = state.clone();
        *state = CircuitBreakerState::Shutdown;

        self.record_event(CircuitBreakerEvent::EmergencyShutdown {
            component: self.component_id.clone(),
            timestamp: self.get_timestamp(),
            reason: reason.clone(),
        });

        // Update stats
        {
            let mut stats = self.stats.lock().unwrap();
            stats.emergency_shutdowns += 1;
        }

        // Update state change time
        {
            let mut last_change = self.last_state_change.lock().unwrap();
            *last_change = Instant::now();
        }

        Ok(())
    }

    /// Manual reset to closed state
    pub async fn manual_reset(&self) -> Result<(), OxideError> {
        self.transition_to_closed("Manual reset".to_string()).await
    }

    /// Get current state
    pub fn get_state(&self) -> CircuitBreakerState {
        self.state.read().unwrap().clone()
    }

    /// Get statistics
    pub fn get_stats(&self) -> CircuitBreakerStats {
        self.stats.lock().unwrap().clone()
    }

    /// Get recent events
    pub fn get_recent_events(&self, limit: usize) -> Vec<CircuitBreakerEvent> {
        let events = self.event_history.lock().unwrap();
        events.iter()
            .rev()
            .take(limit)
            .cloned()
            .collect()
    }

    /// Register a failure callback
    pub fn register_failure_callback<F>(&self, name: String, callback: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        let mut callbacks = self.failure_callbacks.lock().unwrap();
        callbacks.insert(name, Box::new(callback));
    }

    /// Register a recovery callback
    pub fn register_recovery_callback<F>(&self, name: String, callback: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        let mut callbacks = self.recovery_callbacks.lock().unwrap();
        callbacks.insert(name, Box::new(callback));
    }

    /// Check if recovery should be attempted
    fn should_attempt_recovery(&self) -> bool {
        let last_change = self.last_state_change.lock().unwrap();
        last_change.elapsed() >= self.config.recovery_timeout
    }

    /// Record a successful operation
    async fn record_success(&self) {
        let timestamp = self.get_timestamp();
        
        // Update stats
        {
            let mut stats = self.stats.lock().unwrap();
            stats.total_requests += 1;
            stats.successful_requests += 1;
            stats.last_success_time = Some(timestamp);
            stats.consecutive_successes += 1;
            stats.consecutive_failures = 0;
        }

        // Check state transitions
        let current_state = self.get_state();
        if current_state == CircuitBreakerState::HalfOpen {
            let stats = self.get_stats();
            if stats.consecutive_successes >= self.config.success_threshold {
                let _ = self.transition_to_closed("Recovery successful".to_string()).await;
            }
        }
    }

    /// Record a failed operation
    async fn record_failure(&self, error_type: String) {
        let timestamp = self.get_timestamp();
        
        // Update stats
        {
            let mut stats = self.stats.lock().unwrap();
            stats.total_requests += 1;
            stats.failed_requests += 1;
            stats.last_failure_time = Some(timestamp);
            stats.consecutive_failures += 1;
            stats.consecutive_successes = 0;
        }

        // Record failure event
        self.record_event(CircuitBreakerEvent::Failure {
            error_type,
            component: self.component_id.clone(),
            timestamp,
        });

        // Check if we need to open the circuit
        let current_state = self.get_state();
        if current_state == CircuitBreakerState::Closed || current_state == CircuitBreakerState::HalfOpen {
            let stats = self.get_stats();
            if stats.consecutive_failures >= self.config.failure_threshold {
                let _ = self.transition_to_open("Failure threshold exceeded".to_string()).await;
            }
        }
    }

    /// Transition to closed state
    async fn transition_to_closed(&self, reason: String) -> Result<(), OxideError> {
        let mut state = self.state.write().unwrap();
        let old_state = state.clone();
        *state = CircuitBreakerState::Closed;

        self.record_event(CircuitBreakerEvent::StateTransition {
            from: old_state,
            to: CircuitBreakerState::Closed,
            timestamp: self.get_timestamp(),
            reason,
        });

        // Update stats
        {
            let mut stats = self.stats.lock().unwrap();
            stats.state_transitions += 1;
        }

        // Update state change time
        {
            let mut last_change = self.last_state_change.lock().unwrap();
            *last_change = Instant::now();
        }

        // Execute recovery callbacks
        self.execute_recovery_callbacks().await;

        Ok(())
    }

    /// Transition to open state
    async fn transition_to_open(&self, reason: String) -> Result<(), OxideError> {
        let mut state = self.state.write().unwrap();
        let old_state = state.clone();
        *state = CircuitBreakerState::Open;

        self.record_event(CircuitBreakerEvent::StateTransition {
            from: old_state,
            to: CircuitBreakerState::Open,
            timestamp: self.get_timestamp(),
            reason,
        });

        // Update stats
        {
            let mut stats = self.stats.lock().unwrap();
            stats.state_transitions += 1;
        }

        // Update state change time
        {
            let mut last_change = self.last_state_change.lock().unwrap();
            *last_change = Instant::now();
        }

        // Execute failure callbacks
        self.execute_failure_callbacks().await;

        Ok(())
    }

    /// Transition to half-open state
    async fn transition_to_half_open(&self) -> Result<(), OxideError> {
        let mut state = self.state.write().unwrap();
        let old_state = state.clone();
        *state = CircuitBreakerState::HalfOpen;

        self.record_event(CircuitBreakerEvent::StateTransition {
            from: old_state,
            to: CircuitBreakerState::HalfOpen,
            timestamp: self.get_timestamp(),
            reason: "Recovery timeout reached".to_string(),
        });

        // Update stats
        {
            let mut stats = self.stats.lock().unwrap();
            stats.state_transitions += 1;
        }

        // Update state change time
        {
            let mut last_change = self.last_state_change.lock().unwrap();
            *last_change = Instant::now();
        }

        Ok(())
    }

    /// Record an event
    fn record_event(&self, event: CircuitBreakerEvent) {
        let mut events = self.event_history.lock().unwrap();
        events.push(event);
        
        // Keep only recent events (last 1000)
        if events.len() > 1000 {
            events.drain(0..events.len() - 1000);
        }
    }

    /// Get current timestamp
    fn get_timestamp(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    /// Execute failure callbacks
    async fn execute_failure_callbacks(&self) {
        let callbacks = self.failure_callbacks.lock().unwrap();
        for callback in callbacks.values() {
            callback();
        }
    }

    /// Execute recovery callbacks
    async fn execute_recovery_callbacks(&self) {
        let callbacks = self.recovery_callbacks.lock().unwrap();
        for callback in callbacks.values() {
            callback();
        }
    }
}

/// Circuit breaker manager for multiple components
pub struct CircuitBreakerManager {
    breakers: Arc<Mutex<HashMap<String, Arc<EmergencyCircuitBreaker>>>>,
    global_config: CircuitBreakerConfig,
}

impl CircuitBreakerManager {
    /// Create a new circuit breaker manager
    pub fn new(global_config: CircuitBreakerConfig) -> Self {
        Self {
            breakers: Arc::new(Mutex::new(HashMap::new())),
            global_config,
        }
    }

    /// Get or create a circuit breaker for a component
    pub fn get_or_create(&self, component_id: &str) -> Arc<EmergencyCircuitBreaker> {
        let mut breakers = self.breakers.lock().unwrap();
        
        if let Some(breaker) = breakers.get(component_id) {
            return Arc::clone(breaker);
        }

        let breaker = Arc::new(EmergencyCircuitBreaker::new(
            component_id.to_string(),
            self.global_config.clone(),
        ));
        
        breakers.insert(component_id.to_string(), Arc::clone(&breaker));
        breaker
    }

    /// Emergency shutdown all circuit breakers
    pub async fn emergency_shutdown_all(&self, reason: String) -> Result<(), OxideError> {
        let breakers = self.breakers.lock().unwrap();
        
        for (_, breaker) in breakers.iter() {
            let _ = breaker.emergency_shutdown(reason.clone()).await;
        }

        Ok(())
    }

    /// Get status of all circuit breakers
    pub fn get_all_status(&self) -> HashMap<String, (CircuitBreakerState, CircuitBreakerStats)> {
        let breakers = self.breakers.lock().unwrap();
        let mut status = HashMap::new();
        
        for (component_id, breaker) in breakers.iter() {
            status.insert(
                component_id.clone(),
                (breaker.get_state(), breaker.get_stats()),
            );
        }
        
        status
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    async fn test_circuit_breaker_state_transitions() {
        let config = CircuitBreakerConfig {
            failure_threshold: 2,
            recovery_timeout: Duration::from_millis(100),
            half_open_max_calls: 1,
            success_threshold: 1,
            monitoring_window: Duration::from_secs(1),
            emergency_shutdown_timeout: Duration::from_secs(30),
        };

        let breaker = EmergencyCircuitBreaker::new("test_component".to_string(), config);

        // Initial state should be Closed
        assert_eq!(breaker.get_state(), CircuitBreakerState::Closed);

        // Record failures to trigger state transition
        for i in 0..3 {
            let _ = breaker.record_failure(format!("failure_{}", i)).await;
        }

        // Should be Open after hitting failure threshold
        assert_eq!(breaker.get_state(), CircuitBreakerState::Open);
    }

    #[test]
    fn test_circuit_breaker_emergency_shutdown() {
        let config = CircuitBreakerConfig::default();
        let breaker = EmergencyCircuitBreaker::new("test_component".to_string(), config);

        // Test emergency shutdown
        let rt = crate::custom_tokio::Runtime::new().unwrap();
        rt.block_on(async {
            let result = breaker.emergency_shutdown("Test shutdown".to_string()).await;
            assert!(result.is_ok());
            assert_eq!(breaker.get_state(), CircuitBreakerState::Shutdown);
        });
    }
}