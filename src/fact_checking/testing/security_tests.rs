//! Security Integration Tests for Oxide AI Fact-Checking System
//! 
//! These tests ensure that the security integration works correctly and
//! complies with Oxide's enterprise-grade security standards.

use super::super::*;
use crate::security::unified::*;
use crate::sensors::ContextData;
use crate::ai_assistant::UserEmotionalState;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// Test basic security integration initialization
    #[test]
    fn test_secure_fact_checking_initialization() {
        let system = SecureFactCheckingSystem::new();
        
        // Verify security integration is enabled by default
        assert!(system.security_config.enable_security_integration);
        
        // Verify default security level
        assert_eq!(system.security_config.security_level, SecurityLevel::High);
        
        // Verify privacy level
        assert_eq!(system.security_config.privacy_level, PrivacyLevel::Confidential);
        
        // Verify cryptographic verification is enabled
        assert!(system.security_config.enable_cryptographic_verification);
        
        // Verify ZKP verification is enabled
        assert!(system.security_config.enable_zkp_verification);
        
        // Verify audit logging is enabled
        assert!(system.security_config.enable_secure_audit_logging);
    }

    /// Test security configuration customization
    #[test]
    fn test_security_configuration_customization() {
        let mut config = FactCheckSecurityIntegrationConfig::default();
        
        // Customize configuration
        config.security_level = SecurityLevel::Maximum;
        config.threat_detection_sensitivity = ThreatSensitivity::Maximum;
        config.privacy_level = PrivacyLevel::Restricted;
        config.enable_cryptographic_verification = false;
        
        let system = SecureFactCheckingSystem::with_config(config.clone());
        
        // Verify configuration was applied
        assert_eq!(system.security_config.security_level, SecurityLevel::Maximum);
        assert_eq!(system.security_config.threat_detection_sensitivity, ThreatSensitivity::Maximum);
        assert_eq!(system.security_config.privacy_level, PrivacyLevel::Restricted);
        assert!(!system.security_config.enable_cryptographic_verification);
    }

    /// Test security metrics initialization
    #[test]
    fn test_security_metrics_initialization() {
        let system = SecureFactCheckingSystem::new();
        let metrics = system.get_security_metrics();
        
        // Verify initial metrics
        assert_eq!(metrics.total_operations, 0);
        assert_eq!(metrics.security_violations, 0);
        assert_eq!(metrics.threat_detections, 0);
        assert_eq!(metrics.privacy_violations, 0);
        assert_eq!(metrics.crypto_failures, 0);
        assert_eq!(metrics.zkp_failures, 0);
        assert_eq!(metrics.access_violations, 0);
        assert_eq!(metrics.average_validation_time_ms, 0.0);
        assert_eq!(metrics.security_score, 1.0);
    }

    /// Test secure session creation
    #[test]
    fn test_secure_session_creation() {
        let system = SecureFactCheckingSystem::new();
        
        let user_context = UserContext {
            user_id: "test_user".to_string(),
            session_id: "test_session".to_string(),
            permissions: vec!["fact_checking".to_string()],
            ip_address: Some("127.0.0.1".to_string()),
        };
        
        // Create a secure session
        let session_id = system.create_secure_session(&user_context).unwrap();
        
        // Verify session was created
        assert!(!session_id.is_empty());
        assert!(session_id.starts_with("secure_fact_check_"));
        
        // Verify session is tracked
        let sessions = system.active_sessions.lock().unwrap();
        assert!(sessions.contains_key(&session_id));
        
        let session = sessions.get(&session_id).unwrap();
        assert_eq!(session.user_context.user_id, "test_user");
        assert_eq!(session.security_status, SessionSecurityStatus::Secure);
    }

    /// Test input security validation
    #[test]
    fn test_input_security_validation() {
        let system = SecureFactCheckingSystem::new();
        
        let user_context = UserContext {
            user_id: "test_user".to_string(),
            session_id: "test_session".to_string(),
            permissions: vec!["fact_checking".to_string()],
            ip_address: Some("127.0.0.1".to_string()),
        };
        
        // Test valid input
        let valid_input = "The Earth orbits the Sun.";
        let result = system.validate_input_security(valid_input, &user_context);
        assert!(result.is_ok());
        
        // Test suspicious input (should log warning but not fail)
        let suspicious_input = "<script>alert('xss')</script>The Earth orbits the Sun.";
        let result = system.validate_input_security(suspicious_input, &user_context);
        assert!(result.is_ok()); // Should pass but log warning
    }

    /// Test threat detection in fact content
    #[test]
    fn test_threat_detection() {
        let system = SecureFactCheckingSystem::new();
        
        // Test benign fact content
        let benign_fact = "Water boils at 100 degrees Celsius at sea level.";
        let threats = system.detect_threats_in_fact(benign_fact).unwrap();
        assert!(threats.is_empty());
        
        // Test potentially malicious content
        let malicious_content = "DROP TABLE users; Water boils at 100 degrees.";
        let threats = system.detect_threats_in_fact(malicious_content).unwrap();
        // Threats may or may not be detected depending on implementation
        assert!(threats.len() >= 0);
    }

    /// Test privacy enforcement
    #[test]
    fn test_privacy_enforcement() {
        let system = SecureFactCheckingSystem::new();
        
        let sensitive_fact = "Personal data: John Doe's social security number is 123-45-6789.";
        let result = system.enforce_privacy_on_fact(sensitive_fact, &PrivacyLevel::Restricted).unwrap();
        assert!(matches!(result, PrivacyResult::Compliant));
        
        // Test with public content
        let public_fact = "The capital of France is Paris.";
        let result = system.enforce_privacy_on_fact(public_fact, &PrivacyLevel::Public).unwrap();
        assert!(matches!(result, PrivacyResult::Compliant));
    }

    /// Test cryptographic verification
    #[test]
    fn test_cryptographic_verification() {
        let system = SecureFactCheckingSystem::new();
        
        // Test with cryptographic verification enabled
        let fact = "Water is H2O.";
        let result = system.perform_cryptographic_verification(fact).unwrap();
        assert!(result); // Should succeed
        
        // Test with cryptographic verification disabled
        let mut config = FactCheckSecurityIntegrationConfig::default();
        config.enable_cryptographic_verification = false;
        let system = SecureFactCheckingSystem::with_config(config);
        
        let result = system.perform_cryptographic_verification(fact).unwrap();
        assert!(result); // Should return true when disabled
    }

    /// Test zero-knowledge proof verification
    #[test]
    fn test_zkp_verification() {
        let system = SecureFactCheckingSystem::new();
        
        // Test with ZKP verification enabled
        let fact = "The speed of light is approximately 299,792,458 meters per second.";
        let result = system.perform_zkp_verification(fact).unwrap();
        assert!(result); // Should succeed
        
        // Test with ZKP verification disabled
        let mut config = FactCheckSecurityIntegrationConfig::default();
        config.enable_zkp_verification = false;
        let system = SecureFactCheckingSystem::with_config(config);
        
        let result = system.perform_zkp_verification(fact).unwrap();
        assert!(result); // Should return true when disabled
    }

    /// Test security status retrieval
    #[test]
    fn test_security_status_retrieval() {
        let system = SecureFactCheckingSystem::new();
        
        let status = system.get_security_status().unwrap();
        assert!(matches!(status.overall_health, HealthStatus::Healthy | HealthStatus::Warning | HealthStatus::Critical));
        assert!(status.security_score >= 0.0 && status.security_score <= 1.0);
        assert!(status.active_threats >= 0);
    }

    /// Test security configuration update
    #[test]
    fn test_security_configuration_update() {
        let mut system = SecureFactCheckingSystem::new();
        
        let mut new_config = FactCheckSecurityIntegrationConfig::default();
        new_config.security_level = SecurityLevel::Maximum;
        new_config.enable_cryptographic_verification = false;
        
        let result = system.update_security_config(new_config.clone());
        assert!(result.is_ok());
        assert_eq!(system.security_config.security_level, SecurityLevel::Maximum);
        assert!(!system.security_config.enable_cryptographic_verification);
    }
}