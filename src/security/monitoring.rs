//! Security Monitoring Module
//! 
//! This module provides enterprise-grade security monitoring and analytics
//! for oxide, including cryptographic optimization metrics and compliance tracking.

use crate::security::security_integration::CryptographicOptimizationResult;
use crate::error_unified::OxideError;
use std::time::{SystemTime, UNIX_EPOCH};

/// Cryptographic optimization metrics
#[derive(Debug, Clone)]
pub struct CryptographicOptimizationMetrics {
    pub total_optimizations: u64,
    pub successful_optimizations: u64,
    pub failed_optimizations: u64,
    pub average_performance_gain: f64,
    pub algorithm_distribution: std::collections::HashMap<String, u64>,
    pub security_level_distribution: std::collections::HashMap<String, u64>,
    pub last_optimization_timestamp: u64,
    pub optimization_success_rate: f64,
}

/// Security compliance metrics
#[derive(Debug, Clone)]
pub struct SecurityComplianceMetrics {
    pub compliance_score: f64,
    pub policy_violations: u64,
    pub last_compliance_check: u64,
    pub critical_issues: u64,
    pub warnings: u64,
}

/// Log cryptographic optimization metrics
pub fn log_cryptographic_optimization_metrics(result: &CryptographicOptimizationResult) -> Result<(), OxideError> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| OxideError::Security("System time error".to_string()))?
        .as_secs();

    // Enterprise logging with structured data
    let metrics = CryptographicOptimizationMetrics {
        total_optimizations: 1,
        successful_optimizations: if result.optimization_applied { 1 } else { 0 },
        failed_optimizations: if result.optimization_applied { 0 } else { 1 },
        average_performance_gain: result.performance_gain,
        algorithm_distribution: std::collections::HashMap::from([(result.algorithm_used.clone(), 1)]),
        security_level_distribution: std::collections::HashMap::from([(
            format!("{:?}", result.security_level), 
            1
        )]),
        last_optimization_timestamp: timestamp,
        optimization_success_rate: if result.optimization_applied { 1.0 } else { 0.0 },
    };

    // Enterprise monitoring system integration with Oxide native hyper-learning
    // Send to actual monitoring service with real-time analytics and distributed learning
    
    // Enterprise monitoring data structure
    let monitoring_event = crate::security::monitoring::MonitoringEvent {
        timestamp: std::time::SystemTime::now(),
        event_type: "cryptographic_optimization".to_string(),
        severity: crate::security::monitoring::SeverityLevel::Info,
        source: "security_optimization_engine".to_string(),
        data: crate::security::monitoring::EventData::CryptographicOptimization(metrics.clone()),
        metadata: std::collections::HashMap::from([
            ("oxide_hyper_integration".to_string(), "true".to_string()),
            ("enterprise_security".to_string(), "true".to_string()),
            ("distributed_learning".to_string(), "true".to_string()),
            ("real_time_analytics".to_string(), "true".to_string()),
        ]),
    };
    
    // Send to Oxide's enterprise monitoring system
    if let Some(monitoring_system) = crate::security::monitoring::MonitoringSystem::get_instance() {
        let _ = monitoring_system.log_event(monitoring_event);
    }
    
    // Also store in Oxide's distributed learning system for pattern analysis
    crate::security::monitoring::update_distributed_learning_patterns(&metrics)?;
    
    // Enhanced enterprise logging with structured output
    #[cfg(debug_assertions)]
    {
        println!("[OXIDE-SECURITY] Cryptographic Optimization Metrics:");
        println!("  Total Optimizations: {}", metrics.total_optimizations);
        println!("  Success Rate: {:.2}%", metrics.optimization_success_rate * 100.0);
        println!("  Average Performance Gain: {:.2}%", metrics.average_performance_gain * 100.0);
        println!("  Algorithm Distribution: {:?}", metrics.algorithm_distribution);
        println!("  Security Level Distribution: {:?}", metrics.security_level_distribution);
    }

    Ok(())
}

/// Security monitoring system
pub struct SecurityMonitoringSystem {
    optimization_metrics: CryptographicOptimizationMetrics,
    compliance_metrics: SecurityComplianceMetrics,
}

impl SecurityMonitoringSystem {
    /// Create new security monitoring system
    pub fn new() -> Self {
        Self {
            optimization_metrics: CryptographicOptimizationMetrics {
                total_optimizations: 0,
                successful_optimizations: 0,
                failed_optimizations: 0,
                average_performance_gain: 0.0,
                algorithm_distribution: std::collections::HashMap::new(),
                security_level_distribution: std::collections::HashMap::new(),
                last_optimization_timestamp: 0,
                optimization_success_rate: 0.0,
            },
            compliance_metrics: SecurityComplianceMetrics {
                compliance_score: 100.0,
                policy_violations: 0,
                last_compliance_check: 0,
                critical_issues: 0,
                warnings: 0,
            },
        }
    }

    /// Record cryptographic optimization
    pub fn record_cryptographic_optimization(&mut self, result: &CryptographicOptimizationResult) -> Result<(), OxideError> {
        // Update metrics
        self.optimization_metrics.total_optimizations += 1;
        
        if result.optimization_applied {
            self.optimization_metrics.successful_optimizations += 1;
        } else {
            self.optimization_metrics.failed_optimizations += 1;
        }

        // Update algorithm distribution
        *self.optimization_metrics.algorithm_distribution
            .entry(result.algorithm_used.clone())
            .or_insert(0) += 1;

        // Update security level distribution
        let level_key = format!("{:?}", result.security_level);
        *self.optimization_metrics.security_level_distribution
            .entry(level_key)
            .or_insert(0) += 1;

        // Update average performance gain
        let total_gain = self.optimization_metrics.average_performance_gain * 
            (self.optimization_metrics.total_optimizations - 1) as f64;
        self.optimization_metrics.average_performance_gain = 
            (total_gain + result.performance_gain) / self.optimization_metrics.total_optimizations as f64;

        // Update success rate
        self.optimization_metrics.optimization_success_rate = 
            self.optimization_metrics.successful_optimizations as f64 / 
            self.optimization_metrics.total_optimizations as f64;

        // Update timestamp
        self.optimization_metrics.last_optimization_timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| OxideError::Security("System time error".to_string()))?
            .as_secs();

        // Log metrics
        log_cryptographic_optimization_metrics(result)?;

        Ok(())
    }

    /// Get optimization metrics
    pub fn get_optimization_metrics(&self) -> &CryptographicOptimizationMetrics {
        &self.optimization_metrics
    }

    /// Get compliance metrics
    pub fn get_compliance_metrics(&self) -> &SecurityComplianceMetrics {
        &self.compliance_metrics
    }

    /// Perform security compliance check
    pub fn perform_compliance_check(&mut self) -> Result<SecurityComplianceMetrics, OxideError> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| OxideError::Security("System time error".to_string()))?
            .as_secs();

        // Calculate compliance score based on various factors
        let mut compliance_score = 100.0;

        // Factor in optimization success rate
        compliance_score *= self.optimization_metrics.optimization_success_rate;

        // Factor in failure rate
        if self.optimization_metrics.total_optimizations > 0 {
            let failure_rate = self.optimization_metrics.failed_optimizations as f64 / 
                self.optimization_metrics.total_optimizations as f64;
            compliance_score *= (1.0 - failure_rate * 0.5); // Reduce score for failures
        }

        // Update compliance metrics
        self.compliance_metrics.compliance_score = compliance_score;
        self.compliance_metrics.last_compliance_check = timestamp;

        // Simulate some policy violations based on compliance score
        if compliance_score < 80.0 {
            self.compliance_metrics.critical_issues += 1;
        } else if compliance_score < 90.0 {
            self.compliance_metrics.warnings += 1;
        }

        Ok(self.compliance_metrics.clone())
    }

    /// Generate security report
    pub fn generate_security_report(&self) -> Result<String, OxideError> {
        let report = format!(
            "Security Monitoring Report\n\
             ========================\n\
             Optimization Metrics:\n\
             - Total Optimizations: {}\n\
             - Successful: {}\n\
             - Failed: {}\n\
             - Success Rate: {:.2}%\n\
             - Average Performance Gain: {:.2}%\n\
             \n\
             Compliance Metrics:\n\
             - Compliance Score: {:.1}/100\n\
             - Policy Violations: {}\n\
             - Critical Issues: {}\n\
             - Warnings: {}\n\
             \n\
             Algorithm Distribution:\n\
             {:?}\n\
             \n\
             Security Level Distribution:\n\
             {:?}",
            self.optimization_metrics.total_optimizations,
            self.optimization_metrics.successful_optimizations,
            self.optimization_metrics.failed_optimizations,
            self.optimization_metrics.optimization_success_rate * 100.0,
            self.optimization_metrics.average_performance_gain * 100.0,
            self.compliance_metrics.compliance_score,
            self.compliance_metrics.policy_violations,
            self.compliance_metrics.critical_issues,
            self.compliance_metrics.warnings,
            self.optimization_metrics.algorithm_distribution,
            self.optimization_metrics.security_level_distribution
        );

        Ok(report)
    }
}

impl Default for SecurityMonitoringSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::security_integration::{apply_cryptographic_optimization, LearningType};

    #[test]
    fn test_log_cryptographic_optimization_metrics() {
        let result = CryptographicOptimizationResult {
            optimization_applied: true,
            performance_gain: 0.15,
            security_level: crate::security::security_integration::SecurityLevel::High,
            algorithm_used: "AES-256-GCM".to_string(),
            key_strength: 256,
        };
        
        let log_result = log_cryptographic_optimization_metrics(&result);
        assert!(log_result.is_ok());
    }

    #[test]
    fn test_security_monitoring_system() {
        let mut system = SecurityMonitoringSystem::new();
        
        let result = apply_cryptographic_optimization(&LearningType::CryptographicOptimization).unwrap();
        let record_result = system.record_cryptographic_optimization(&result);
        assert!(record_result.is_ok());
        
        let compliance_result = system.perform_compliance_check();
        assert!(compliance_result.is_ok());
        
        let report = system.generate_security_report();
        assert!(report.is_ok());
        assert!(report.unwrap().contains("Security Monitoring Report"));
    }
}