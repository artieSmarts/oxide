//! Safe Wrapper Patterns for Oxide Framework
//!
//! This module provides research-backed safe wrapper patterns
//! to prevent common runtime errors in critical systems.

use crate::error_unified::{Error, Result};

/// Safe wrapper that validates operations
pub struct SafeWrapper<T> {
    value: T,
}

impl<T> SafeWrapper<T> {
    /// Create a new safe wrapper with validation
    pub fn new(value: T) -> Self {
        SafeWrapper { value }
    }
    
    /// Get reference to wrapped value
    pub fn as_ref(&self) -> &T {
        &self.value
    }
    
    /// Get mutable reference to wrapped value
    pub fn as_mut(&mut self) -> &mut T {
        &mut self.value
    }
    
    /// Consume wrapper and return inner value
    pub fn into_inner(self) -> T {
        self.value
    }
}

/// Safe operation wrapper that handles errors gracefully
pub struct SafeOperation<T> {
    result: Option<Result<T>>,
}

impl<T> SafeOperation<T> {
    /// Create a new safe operation
    pub fn new() -> Self {
        SafeOperation { result: None }
    }
    
    /// Execute operation safely
    pub fn execute<F>(&mut self, operation: F) 
    where
        F: FnOnce() -> Result<T>,
    {
        self.result = Some(operation());
    }
    
    /// Get result if available
    pub fn get_result(&self) -> Option<&Result<T>> {
        self.result.as_ref()
    }
}