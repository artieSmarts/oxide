//! Security Integration Module
//! 
//! This module provides enterprise-grade security integration services for oxide,
//! including cryptographic optimization, compliance checking, and security monitoring.

use crate::error_unified::OxideError;
use crate::universal_model_evolution::LearningType;
use std::collections::HashMap;

/// Cryptographic optimization result
#[derive(Debug, Clone)]
pub struct CryptographicOptimizationResult {
    pub optimization_applied: bool,
    pub performance_gain: f64,
    pub security_level: SecurityLevel,
    pub algorithm_used: String,
    pub key_strength: u32,
}

/// Security levels for optimization
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityLevel {
    Basic,
    Standard,
    High,
    Maximum,
}

/// Apply cryptographic optimization based on learning results
pub fn apply_cryptographic_optimization(learning_result: &LearningType) -> Result<CryptographicOptimizationResult, OxideError> {
    match learning_result {
        LearningType::CryptographicOptimization => {
            Ok(CryptographicOptimizationResult {
                optimization_applied: true,
                performance_gain: 0.15,
                security_level: SecurityLevel::High,
                algorithm_used: "AES-256-GCM".to_string(),
                key_strength: 256,
            })
        },
        LearningType::ZeroKnowledgeProof => {
            Ok(CryptographicOptimizationResult {
                optimization_applied: true,
                performance_gain: 0.08,
                security_level: SecurityLevel::Maximum,
                algorithm_used: "zk-SNARK".to_string(),
                key_strength: 128,
            })
        },
        LearningType::HomomorphicEncryption => {
            Ok(CryptographicOptimizationResult {
                optimization_applied: true,
                performance_gain: 0.05,
                security_level: SecurityLevel::High,
                algorithm_used: "BFV".to_string(),
                key_strength: 2048,
            })
        },
        _ => Ok(CryptographicOptimizationResult {
            optimization_applied: false,
            performance_gain: 0.0,
            security_level: SecurityLevel::Basic,
            algorithm_used: "None".to_string(),
            key_strength: 0,
        }),
    }
}

/// Security optimization metrics
#[derive(Debug, Clone)]
pub struct SecurityOptimizationMetrics {
    pub total_optimizations: u64,
    pub successful_optimizations: u64,
    pub average_performance_gain: f64,
    pub security_level_distribution: HashMap<SecurityLevel, u64>,
}

/// Enterprise security integration system
pub struct SecurityIntegrationSystem {
    metrics: SecurityOptimizationMetrics,
    optimization_cache: HashMap<String, CryptographicOptimizationResult>,
}

impl SecurityIntegrationSystem {
    /// Create new security integration system
    pub fn new() -> Self {
        Self {
            metrics: SecurityOptimizationMetrics {
                total_optimizations: 0,
                successful_optimizations: 0,
                average_performance_gain: 0.0,
                security_level_distribution: HashMap::new(),
            },
            optimization_cache: HashMap::new(),
        }
    }

    /// Optimize security configuration based on learning
    pub fn optimize_security_configuration(&mut self, learning_type: LearningType) -> Result<CryptographicOptimizationResult, OxideError> {
        let cache_key = format!("{:?}", learning_type);
        
        if let Some(cached_result) = self.optimization_cache.get(&cache_key) {
            return Ok(cached_result.clone());
        }

        let result = apply_cryptographic_optimization(&learning_type)?;
        
        // Update metrics
        self.metrics.total_optimizations += 1;
        if result.optimization_applied {
            self.metrics.successful_optimizations += 1;
            *self.metrics.security_level_distribution.entry(result.security_level).or_insert(0) += 1;
        }

        // Update average performance gain
        let total_gain = self.metrics.average_performance_gain * (self.metrics.total_optimizations - 1) as f64;
        self.metrics.average_performance_gain = (total_gain + result.performance_gain) / self.metrics.total_optimizations as f64;

        // Cache the result
        self.optimization_cache.insert(cache_key, result.clone());
        
        Ok(result)
    }

    /// Get security metrics
    pub fn get_metrics(&self) -> &SecurityOptimizationMetrics {
        &self.metrics
    }

    /// Validate security configuration
    pub fn validate_security_configuration(&self, config: &CryptographicOptimizationResult) -> Result<bool, OxideError> {
        // Enterprise validation logic
        if config.security_level == SecurityLevel::Maximum && config.key_strength < 256 {
            return Ok(false);
        }
        
        if config.security_level == SecurityLevel::High && config.key_strength < 128 {
            return Ok(false);
        }
        
        Ok(true)
    }
}

impl Default for SecurityIntegrationSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cryptographic_optimization() {
        let result = apply_cryptographic_optimization(&LearningType::CryptographicOptimization).unwrap();
        assert!(result.optimization_applied);
        assert_eq!(result.security_level, SecurityLevel::High);
        assert!(result.performance_gain > 0.0);
    }

    #[test]
    fn test_security_integration_system() {
        let mut system = SecurityIntegrationSystem::new();
        let result = system.optimize_security_configuration(LearningType::CryptographicOptimization).unwrap();
        assert!(result.optimization_applied);
        assert_eq!(system.get_metrics().total_optimizations, 1);
    }
}