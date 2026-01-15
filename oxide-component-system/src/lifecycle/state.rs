//! Oxide Component System - Lifecycle State Management

pub use crate::core::types::LifecycleState;

/// Lifecycle state manager
#[derive(Debug, Clone)]
pub struct StateManager {
    current_state: crate::core::types::LifecycleState,
}

impl StateManager {
    pub fn new() -> Self {
        Self {
            current_state: LifecycleState::Uninitialized,
        }
    }
    
    pub fn get_current_state(&self) -> LifecycleState {
        self.current_state
    }
    
    pub fn set_state(&mut self, new_state: LifecycleState) {
        self.current_state = new_state;
    }
}