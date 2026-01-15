//! Formal Verification Module for Oxide Security
//! 
//! This module provides efficient formal verification capabilities including:
//! - LTL/CTL model checking
//! - Büchi automaton construction
//! - Cryptographic property verification
//! 
//! Designed for integration with the Oxide security framework.

pub mod model_checking;
pub mod buchi_automaton;
pub mod crypto_properties;
pub mod types;

// Re-export main types for easy access
pub use types::{
    VerificationError, 
    State, 
    Value, 
    TransitionSystem,
    LTLFormula,
    CTLFormula,
    VerificationResult
};

pub use model_checking::ModelChecker;
pub use buchi_automaton::BuchiAutomaton;
pub use crypto_verification::{CryptoPropertyChecker, CryptoProperty, CryptoSecurityModel};

use std::collections::{HashMap, BTreeSet, HashSet};
use crate::security::SecurityError;

/// Main verification engine that coordinates different verification methods
pub struct VerificationEngine {
    model_checker: ModelChecker,
    crypto_checker: CryptoPropertyChecker,
    cache: HashMap<String, bool>,
}

impl VerificationEngine {
    /// Create a new verification engine
    pub fn new() -> Self {
        Self {
            model_checker: ModelChecker::new(),
            crypto_checker: CryptoPropertyChecker::new(),
            cache: HashMap::new(),
        }
    }

    /// Verify a transition system against LTL properties
    pub fn verify_ltl(
        &mut self, 
        system: &TransitionSystem, 
        formula: &LTLFormula
    ) -> Result<bool, VerificationError> {
        let cache_key = format!("ltl_{:?}", formula);
        if let Some(&result) = self.cache.get(&cache_key) {
            return Ok(result);
        }

        let result = self.model_checker.verify_ltl(system, formula)?;
        self.cache.insert(cache_key, result);
        Ok(result)
    }

    /// Verify a transition system against CTL properties  
    pub fn verify_ctl(
        &mut self,
        system: &TransitionSystem,
        formula: &CTLFormula
    ) -> Result<bool, VerificationError> {
        let cache_key = format!("ctl_{:?}", formula);
        if let Some(&result) = self.cache.get(&cache_key) {
            return Ok(result);
        }

        let result = self.model_checker.verify_ctl(system, formula)?;
        self.cache.insert(cache_key, result);
        Ok(result)
    }

    /// Verify cryptographic properties of a protocol
    pub fn verify_crypto_property(
        &mut self,
        protocol: &crate::security::verification::types::CryptoProtocol,
        property: &CryptoProperty,
        model: &CryptoSecurityModel,
    ) -> VerificationResult {
        self.crypto_checker.verify_property(protocol, property, model)
    }

    /// Clear the verification cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Get cache statistics
    pub fn cache_stats(&self) -> (usize, usize) {
        (self.cache.len(), self.cache.capacity())
    }
}

impl Default for VerificationEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verification_engine_creation() {
        let engine = VerificationEngine::new();
        assert_eq!(engine.cache.len(), 0);
    }

    #[test]
    fn test_cache_functionality() {
        let mut engine = VerificationEngine::new();
        
        // Test cache stats
        let (len, cap) = engine.cache_stats();
        assert_eq!(len, 0);
        
        // Test cache clearing
        engine.clear_cache();
        assert_eq!(engine.cache.len(), 0);
    }
}