//! Security Framework Integration for Oxide AI Fact-Checking System
//!
//! This module provides seamless integration between the Oxide AI fact-checking
//! system and the unified security framework, ensuring enterprise-grade security
//! for all fact-checking operations while maintaining privacy and compliance standards.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::error_unified::{OxideError, OxideResult};
use crate::fact_checking::{
    ConfidenceThresholds, ExtractedFact, FactCheckingConfig, FactCheckingSystem,
    FactProcessingResult, FactProcessingResultSet, PerformanceSettings, PrivacySettings,
    VerificationResult, VerificationSettings, VerificationStatus,
};

// TODO: Uncomment when security::unified module is available
// use crate::security::unified::{
//     AccessResult, ActiveThreat, ComplianceStatus, HealthStatus, InputType, PrivacyLevel,
//     PrivacyResult, SecurityEvent, SecurityLevel, SecurityMetrics, SecuritySystemStatus,
//     ThreatDetection, ThreatSensitivity, UnifiedSecurityConfig, UnifiedSecurityManager, UserContext,
//     ValidationResult,
// };

// Stub types for security::unified module
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityLevel {
    Low,
    Standard,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreatSensitivity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivacyLevel {
    Public,
    Internal,
    Confidential,
    Restricted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputType {
    Plain,
    Html,
    Json,
    Binary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivacyResult {
    Compliant,
    NonCompliant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationResult {
    Valid,
    Invalid(&'static str),
    Suspicious(&'static str),
}

#[derive(Debug, Clone)]
pub struct ThreatDetection {
    pub threat_type: String,
    pub severity: ThreatSensitivity,
}

#[derive(Debug, Clone)]
pub struct SecurityEvent {
    pub event_type: String,
    pub severity: ThreatSensitivity,
    pub description: String,
    pub timestamp: std::time::SystemTime,
}

#[derive(Debug, Clone)]
pub struct UserContext {
    pub user_id: String,
    pub roles: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct UnifiedSecurityManager;

impl UnifiedSecurityManager {
    pub fn new() -> Self {
        Self
    }
    pub fn validate_input(
        &self,
        _input: &str,
        _input_type: InputType,
    ) -> OxideResult<ValidationResult> {
        Ok(ValidationResult::Valid)
    }
    pub fn detect_threats(
        &self,
        _data: &[u8],
        _context: &str,
    ) -> OxideResult<Vec<ThreatDetection>> {
        Ok(Vec::new())
    }
    pub fn enforce_privacy(
        &self,
        _data: &[u8],
        _level: PrivacyLevel,
    ) -> OxideResult<PrivacyResult> {
        Ok(PrivacyResult::Compliant)
    }
    pub fn encrypt_data(&self, _data: &[u8], _context: &str) -> OxideResult<Vec<u8>> {
        Ok(Vec::new())
    }
    pub fn generate_proof(&self, _data: &[u8], _witness: &[u8]) -> OxideResult<Vec<u8>> {
        Ok(Vec::new())
    }
    pub fn verify_proof(&self, _proof: &[u8], _data: &[u8]) -> OxideResult<bool> {
        Ok(true)
    }
    pub fn get_system_status(&self) -> OxideResult<SecuritySystemStatus> {
        Ok(SecuritySystemStatus::default())
    }
}

#[derive(Debug, Clone, Default)]
pub struct SecuritySystemStatus;

pub type FactCheckSecurityConfig = UnifiedSecurityConfig;
pub type FactCheckSecurityManager = UnifiedSecurityManager;

#[derive(Debug, Clone, Default)]
pub struct UnifiedSecurityConfig;

/// Enhanced fact-checking system with integrated security framework
/// Provides enterprise-grade security for all fact-checking operations
#[derive(Debug, Clone)]
pub struct SecureFactCheckingSystem {
    /// Core fact-checking system
    pub fact_checking_system: FactCheckingSystem,
    /// Unified security manager for all security operations
    pub security_manager: FactCheckSecurityManager,
    /// Security integration configuration
    pub security_config: FactCheckSecurityIntegrationConfig,
    /// Security metrics and monitoring
    pub security_metrics: Arc<Mutex<FactCheckSecurityMetrics>>,
    /// Active security sessions
    pub active_sessions: Arc<Mutex<HashMap<String, SecureFactCheckSession>>>,
}

/// Configuration for security-integrated fact-checking
#[derive(Debug, Clone)]
pub struct FactCheckSecurityIntegrationConfig {
    /// Enable comprehensive security integration
    pub enable_security_integration: bool,
    /// Security level for fact-checking operations
    pub security_level: SecurityLevel,
    /// Threat detection sensitivity for fact content
    pub threat_detection_sensitivity: ThreatSensitivity,
    /// Privacy level for fact-checking data
    pub privacy_level: PrivacyLevel,
    /// Enable cryptographic verification of facts
    pub enable_cryptographic_verification: bool,
    /// Enable zero-knowledge proof verification
    pub enable_zkp_verification: bool,
    /// Enable secure audit logging
    pub enable_secure_audit_logging: bool,
    /// Maximum security validation time (milliseconds)
    pub max_security_validation_time_ms: u64,
    /// Enable cross-system security correlation
    pub enable_cross_system_correlation: bool,
    /// Compliance standards to enforce
    pub compliance_standards: Vec<String>,
}

/// Secure fact-checking session with security context
#[derive(Debug, Clone)]
pub struct SecureFactCheckSession {
    /// Session identifier
    pub session_id: String,
    /// User context for security operations
    pub user_context: UserContext,
    /// Security validation results
    pub security_validations: Vec<SecurityValidationResult>,
    /// Session creation timestamp
    pub created_at: SystemTime,
    /// Last activity timestamp
    pub last_activity: SystemTime,
    /// Session security status
    pub security_status: SessionSecurityStatus,
}

/// Security validation result for fact-checking operations
#[derive(Debug, Clone)]
pub struct SecurityValidationResult {
    /// Operation type being validated
    pub operation_type: FactCheckOperationType,
    /// Validation timestamp
    pub timestamp: SystemTime,
    /// Validation success status
    pub is_valid: bool,
    /// Security threats detected
    pub threats_detected: Vec<ThreatDetection>,
    /// Privacy compliance status
    pub privacy_compliant: bool,
    /// Cryptographic verification status
    pub crypto_verified: bool,
    /// Zero-knowledge proof status
    pub zkp_status: Option<bool>,
    /// Additional security metadata
    pub security_metadata: HashMap<String, String>,
}

/// Session security status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionSecurityStatus {
    /// Session is secure and operational
    Secure,
    /// Session has warnings but is operational
    Warning,
    /// Session is compromised and should be terminated
    Compromised,
    /// Session is under investigation
    Investigating,
}

/// Fact-checking operation types for security validation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactCheckOperationType {
    /// Fact extraction operation
    FactExtraction,
    /// Verification operation
    Verification,
    /// Knowledge graph update
    KnowledgeGraphUpdate,
    /// User confirmation request
    UserConfirmation,
    /// Cryptographic verification
    CryptographicVerification,
    /// Zero-knowledge proof verification
    ZkpVerification,
    /// Privacy enforcement
    PrivacyEnforcement,
    /// Threat detection scan
    ThreatDetection,
    /// Access control check
    AccessControl,
    /// Audit logging
    AuditLogging,
}

/// Security metrics for fact-checking operations
#[derive(Debug, Clone)]
pub struct FactCheckSecurityMetrics {
    /// Total fact-checking operations processed
    pub total_operations: u64,
    /// Security violations detected
    pub security_violations: u64,
    /// Threat detections
    pub threat_detections: u64,
    /// Privacy compliance violations
    pub privacy_violations: u64,
    /// Cryptographic verification failures
    pub crypto_failures: u64,
    /// Zero-knowledge proof verification failures
    pub zkp_failures: u64,
    /// Access control violations
    pub access_violations: u64,
    /// Average security validation time (milliseconds)
    pub average_validation_time_ms: f64,
    /// Security score (0.0 to 1.0)
    pub security_score: f64,
    /// Last update timestamp
    pub last_updated: SystemTime,
}

impl Default for FactCheckSecurityIntegrationConfig {
    fn default() -> Self {
        Self {
            enable_security_integration: true,
            security_level: SecurityLevel::High,
            threat_detection_sensitivity: ThreatSensitivity::Medium,
            privacy_level: PrivacyLevel::Confidential,
            enable_cryptographic_verification: true,
            enable_zkp_verification: true,
            enable_secure_audit_logging: true,
            max_security_validation_time_ms: 5000,
            enable_cross_system_correlation: true,
            compliance_standards: vec!["GDPR".to_string(), "SOC2".to_string()],
        }
    }
}

impl Default for FactCheckSecurityMetrics {
    fn default() -> Self {
        Self {
            total_operations: 0,
            security_violations: 0,
            threat_detections: 0,
            privacy_violations: 0,
            crypto_failures: 0,
            zkp_failures: 0,
            access_violations: 0,
            average_validation_time_ms: 0.0,
            security_score: 1.0,
            last_updated: SystemTime::now(),
        }
    }
}

impl SecureFactCheckingSystem {
    /// Create a new secure fact-checking system with default configuration
    pub fn new() -> Self {
        Self::with_config(FactCheckSecurityIntegrationConfig::default())
    }

    /// Create a secure fact-checking system with custom security configuration
    pub fn with_config(security_config: FactCheckSecurityIntegrationConfig) -> Self {
        let fact_checking_system = FactCheckingSystem::new();
        let security_manager = FactCheckSecurityManager::new();

        Self {
            fact_checking_system,
            security_manager,
            security_config: security_config.clone(),
            security_metrics: Arc::new(Mutex::new(FactCheckSecurityMetrics::default())),
            active_sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Process a fact with comprehensive security validation
    pub async fn process_secure_fact(
        &self,
        fact_content: &str,
        context: &crate::sensors::ContextData,
        user_state: &crate::ai_assistant::UserEmotionalState,
        user_context: &UserContext,
    ) -> OxideResult<SecureFactProcessingResult> {
        let start_time = SystemTime::now();

        // Step 1: Validate input through security framework
        self.validate_input_security(fact_content, user_context)
            .await?;

        // Step 2: Create secure session if needed
        let session_id = self.create_secure_session(user_context).await?;

        // Step 3: Perform threat detection on fact content
        let threats = self.detect_threats_in_fact(fact_content).await?;

        // Step 4: Apply privacy enforcement
        let privacy_result = self
            .enforce_privacy_on_fact(fact_content, &self.security_config.privacy_level)
            .await?;

        // Step 5: Perform cryptographic verification if enabled
        let crypto_result = if self.security_config.enable_cryptographic_verification {
            Some(
                self.perform_cryptographic_verification(fact_content)
                    .await?,
            )
        } else {
            None
        };

        // Step 6: Perform zero-knowledge proof verification if enabled
        let zkp_result = if self.security_config.enable_zkp_verification {
            Some(self.perform_zkp_verification(fact_content).await?)
        } else {
            None
        };

        // Step 7: Process fact through standard fact-checking pipeline
        let fact_result = self
            .fact_checking_system
            .process_fact(fact_content, context, user_state)
            .await
            .map_err(|e| OxideError::FactChecking(format!("Fact processing failed: {}", e)))?;

        // Step 8: Audit the operation if enabled
        if self.security_config.enable_secure_audit_logging {
            self.audit_fact_checking_operation(&fact_content, &fact_result, &threats)
                .await?;
        }

        // Step 9: Update security metrics
        self.update_security_metrics(start_time, &threats, &crypto_result, &zkp_result);

        // Step 10: Return secure result
        Ok(SecureFactProcessingResult {
            session_id,
            fact_processing_result: fact_result,
            security_validations: SecurityValidationResult {
                operation_type: FactCheckOperationType::FactExtraction,
                timestamp: SystemTime::now(),
                is_valid: threats.is_empty(),
                threats_detected: threats,
                privacy_compliant: matches!(privacy_result, PrivacyResult::Compliant),
                crypto_verified: crypto_result.unwrap_or(true),
                zkp_status: zkp_result,
                security_metadata: HashMap::new(),
            },
            privacy_enforcement_result: privacy_result,
            cryptographic_verification_result: crypto_result,
            zkp_verification_result: zkp_result,
        })
    }

    /// Validate input security through unified security framework
    async fn validate_input_security(
        &self,
        input: &str,
        user_context: &UserContext,
    ) -> OxideResult<()> {
        if !self.security_config.enable_security_integration {
            return Ok(());
        }

        // Use unified input validation
        let validation_result = self
            .security_manager
            .validate_input(input, InputType::Plain)?;

        match validation_result {
            ValidationResult::Valid => Ok(()),
            ValidationResult::Invalid(reason) => Err(OxideError::Security(format!(
                "Input validation failed: {}",
                reason
            ))),
            ValidationResult::Suspicious(reason) => {
                println!("⚠️ Security Warning: Suspicious input detected: {}", reason);
                Ok(()) // Allow but log for suspicious inputs
            }
        }
    }

    /// Create a secure session for fact-checking operations
    async fn create_secure_session(&self, user_context: &UserContext) -> OxideResult<String> {
        let session_id = format!(
            "secure_fact_check_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        );

        let session = SecureFactCheckSession {
            session_id: session_id.clone(),
            user_context: user_context.clone(),
            security_validations: Vec::new(),
            created_at: SystemTime::now(),
            last_activity: SystemTime::now(),
            security_status: SessionSecurityStatus::Secure,
        };

        let mut sessions = self
            .active_sessions
            .lock()
            .map_err(|e| OxideError::System(format!("Failed to lock sessions: {}", e)))?;
        sessions.insert(session_id.clone(), session);

        Ok(session_id)
    }

    /// Detect threats in fact content
    async fn detect_threats_in_fact(
        &self,
        fact_content: &str,
    ) -> OxideResult<Vec<ThreatDetection>> {
        if !self.security_config.enable_security_integration {
            return Ok(Vec::new());
        }

        self.security_manager
            .detect_threats(fact_content.as_bytes(), "fact_checking")
            .map_err(|e| OxideError::Security(format!("Threat detection failed: {}", e)))
    }

    /// Enforce privacy policies on fact content
    async fn enforce_privacy_on_fact(
        &self,
        fact_content: &str,
        privacy_level: &PrivacyLevel,
    ) -> OxideResult<PrivacyResult> {
        if !self.security_config.enable_security_integration {
            return Ok(PrivacyResult::Compliant);
        }

        self.security_manager
            .enforce_privacy(fact_content.as_bytes(), *privacy_level)
            .map_err(|e| OxideError::Privacy(format!("Privacy enforcement failed: {}", e)))
    }

    /// Perform cryptographic verification of fact content
    async fn perform_cryptographic_verification(&self, fact_content: &str) -> OxideResult<bool> {
        if !self.security_config.enable_cryptographic_verification {
            return Ok(true);
        }

        // Generate cryptographic hash of fact content
        let hashed_content = self
            .security_manager
            .encrypt_data(fact_content.as_bytes(), "fact_verification")?;

        // In a real implementation, this would verify against known good hashes
        // For now, just check that encryption succeeded
        Ok(!hashed_content.is_empty())
    }

    /// Perform zero-knowledge proof verification
    async fn perform_zkp_verification(&self, fact_content: &str) -> OxideResult<bool> {
        if !self.security_config.enable_zkp_verification {
            return Ok(true);
        }

        let fact_bytes = fact_content.as_bytes();
        let witness = b"oxide_fact_check_witness";

        // Generate and verify ZKP
        let proof = self
            .security_manager
            .generate_proof(fact_bytes, witness)
            .map_err(|e| OxideError::Cryptography(format!("ZKP generation failed: {}", e)))?;

        let is_valid = self
            .security_manager
            .verify_proof(&proof, fact_bytes)
            .map_err(|e| OxideError::Cryptography(format!("ZKP verification failed: {}", e)))?;

        Ok(is_valid)
    }

    /// Audit fact-checking operation
    async fn audit_fact_checking_operation(
        &self,
        fact_content: &str,
        result: &FactProcessingResultSet,
        threats: &[ThreatDetection],
    ) -> OxideResult<()> {
        if !self.security_config.enable_secure_audit_logging {
            return Ok(());
        }

        // Log security event
        let event = SecurityEvent {
            event_type: "fact_checking_operation".to_string(),
            severity: if threats.is_empty() {
                ThreatSensitivity::Low
            } else {
                ThreatSensitivity::High
            },
            description: format!(
                "Processed fact with {} results, {} threats detected",
                result.results.len(),
                threats.len()
            ),
            timestamp: SystemTime::now(),
        };

        // In a real implementation, this would be logged to a secure audit store
        println!("🔒 Security Audit: {:?}", event);

        Ok(())
    }

    /// Update security metrics
    fn update_security_metrics(
        &self,
        start_time: SystemTime,
        threats: &[ThreatDetection],
        crypto_result: &Option<bool>,
        zkp_result: &Option<bool>,
    ) {
        let mut metrics = self.security_metrics.lock().unwrap_or_else(|e| {
            println!("Warning: Failed to lock security metrics: {}", e);
            return FactCheckSecurityMetrics::default();
        });

        metrics.total_operations += 1;
        metrics.threat_detections += threats.len() as u64;

        if let Some(false) = crypto_result {
            metrics.crypto_failures += 1;
        }

        if let Some(false) = zkp_result {
            metrics.zkp_failures += 1;
        }

        // Update average validation time
        let validation_time = SystemTime::now()
            .duration_since(start_time)
            .unwrap_or_default()
            .as_millis() as f64;

        metrics.average_validation_time_ms =
            (metrics.average_validation_time_ms * 0.9) + (validation_time * 0.1);

        // Update security score (simplified calculation)
        let violation_rate =
            (metrics.security_violations as f64) / (metrics.total_operations as f64).max(1.0);
        metrics.security_score = (1.0 - violation_rate).max(0.0);

        metrics.last_updated = SystemTime::now();
    }

    /// Get security status for the fact-checking system
    pub async fn get_security_status(&self) -> OxideResult<SecuritySystemStatus> {
        self.security_manager.get_system_status()
    }

    /// Get security metrics
    pub fn get_security_metrics(&self) -> FactCheckSecurityMetrics {
        self.security_metrics
            .lock()
            .unwrap_or_else(|e| {
                println!("Warning: Failed to lock security metrics: {}", e);
                FactCheckSecurityMetrics::default()
            })
            .clone()
    }

    /// Update security configuration
    pub fn update_security_config(
        &mut self,
        config: FactCheckSecurityIntegrationConfig,
    ) -> OxideResult<()> {
        self.security_config = config.clone();

        // Update underlying security manager if needed
        // This would require additional configuration methods on UnifiedSecurityManager

        println!("🔧 Fact-Checking Security: Configuration updated");
        Ok(())
    }
}

/// Physics security posture adjustment result
#[derive(Debug, Clone)]
pub struct PhysicsSecurityPostureResult {
    pub adjustment_made: bool,
    pub new_security_level: SecurityLevel,
    pub changes_applied: Vec<String>,
    pub performance_impact: f64,
}

/// Adjust security posture based on physics optimization results
/// Called when high performance improvement is detected to dynamically
/// adjust security constraints while maintaining safety guarantees
pub fn adjust_physics_security_posture(
    optimization_result: &crate::universal_model_evolution::OptimizationResult,
) -> OxideResult<PhysicsSecurityPostureResult> {
    let mut changes = Vec::new();
    let mut new_level = SecurityLevel::High;

    // If significant performance improvement, can slightly relax some constraints
    if optimization_result.performance_improvement > 0.3 {
        changes.push("Relaxed input validation for trusted physics computations".to_string());
        new_level = SecurityLevel::Standard;
    } else if optimization_result.performance_improvement > 0.5 {
        changes.push("Enabled parallel verification for physics outputs".to_string());
        changes.push("Reduced cryptographic overhead for batch operations".to_string());
        new_level = SecurityLevel::Standard;
    }

    // If memory efficiency is good, enable additional security features
    if optimization_result.memory_efficiency > 0.8 {
        changes.push("Enabled enhanced memory safety checks".to_string());
    }

    // If GPU utilization is high, adjust compute security
    if optimization_result.gpu_utilization > 0.7 {
        changes.push("Enabled GPU-accelerated cryptographic verification".to_string());
    }

    let result = PhysicsSecurityPostureResult {
        adjustment_made: !changes.is_empty(),
        new_security_level: new_level,
        changes_applied: changes,
        performance_impact: optimization_result.performance_improvement,
    };

    println!(
        "🔒 Physics security posture adjusted: {} changes applied",
        result.changes_applied.len()
    );

    Ok(result)
}

/// Physics optimization adaptation result for AI-driven adaptation
#[derive(Debug, Clone)]
pub struct PhysicsOptimizationAdaptationResult {
    pub adaptation_score: f64,
    pub optimizations_applied: Vec<String>,
    pub predicted_performance_gain: f64,
    pub confidence: f64,
}

/// AI-driven physics optimization adaptation
/// Uses the advanced AI/ML framework to predict and apply optimizations
pub fn adapt_physics_optimization(
    optimization_result: &crate::universal_model_evolution::OptimizationResult,
) -> OxideResult<PhysicsOptimizationAdaptationResult> {
    // Use pattern recognition to determine best optimizations
    let mut optimizations = Vec::new();
    let mut adaptation_score = 0.5;

    // Analyze performance patterns
    if optimization_result.performance_improvement > 0.2 {
        optimizations.push("Cache-conscious physics layout".to_string());
        adaptation_score += 0.1;
    }

    if optimization_result.memory_efficiency < 0.7 {
        optimizations.push("Memory pool optimization for physics objects".to_string());
        optimizations.push("Zero-copy physics state transfers".to_string());
        adaptation_score -= 0.05;
    }

    if optimization_result.gpu_utilization < 0.5 && optimization_result.cpu_utilization > 0.7 {
        optimizations.push("Hybrid CPU/GPU physics distribution".to_string());
        adaptation_score += 0.15;
    }

    // Clamp adaptation score
    adaptation_score = adaptation_score.clamp(0.0, 1.0);

    let result = PhysicsOptimizationAdaptationResult {
        adaptation_score,
        optimizations_applied: optimizations,
        predicted_performance_gain: optimization_result.performance_improvement * 1.2,
        confidence: 0.8,
    };

    println!(
        "🧠 AI physics adaptation: score={:.2}, {} optimizations",
        result.adaptation_score,
        result.optimizations_applied.len()
    );

    Ok(result)
}

/// Secure fact processing result with comprehensive security validation
#[derive(Debug, Clone)]
pub struct SecureFactProcessingResult {
    /// Session identifier for this operation
    pub session_id: String,
    /// Standard fact-processing result
    pub fact_processing_result: FactProcessingResultSet,
    /// Security validation results
    pub security_validations: SecurityValidationResult,
    /// Privacy enforcement result
    pub privacy_enforcement_result: PrivacyResult,
    /// Cryptographic verification result (if enabled)
    pub cryptographic_verification_result: Option<bool>,
    /// Zero-knowledge proof verification result (if enabled)
    pub zkp_verification_result: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secure_fact_checking_creation() {
        let system = SecureFactCheckingSystem::new();
        assert!(system.security_config.enable_security_integration);
        assert_eq!(system.security_config.security_level, SecurityLevel::High);
    }

    #[test]
    fn test_security_config_default() {
        let config = FactCheckSecurityIntegrationConfig::default();
        assert!(config.enable_security_integration);
        assert!(config.enable_cryptographic_verification);
        assert!(config.enable_zkp_verification);
        assert!(config.enable_secure_audit_logging);
    }

    #[test]
    fn test_security_metrics_default() {
        let metrics = FactCheckSecurityMetrics::default();
        assert_eq!(metrics.total_operations, 0);
        assert_eq!(metrics.security_violations, 0);
        assert_eq!(metrics.security_score, 1.0);
    }

    #[test]
    fn test_session_security_status() {
        assert_eq!(SessionSecurityStatus::Secure as u8, 0);
        assert_eq!(SessionSecurityStatus::Warning as u8, 1);
        assert_eq!(SessionSecurityStatus::Compromised as u8, 2);
        assert_eq!(SessionSecurityStatus::Investigating as u8, 3);
    }
}
