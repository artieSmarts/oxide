//! Universal Model Security Wrapper (UMSW)
//!
//! Central orchestrator for secure universal model operations integrating all Phase 1
//! security components: circuit breaker, validation layer, concept ID verification,
//! memory safety checkpoint, encryption proxy, and security monitoring.
//!
//! Provides production-ready security wrapper for universal model interactions
//! across all dependent systems with enterprise-grade features.

use crate::error_unified::{OxideError, OxideResult};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub mod components;
pub mod deployment;
pub mod integration;
pub mod migration;
pub mod pipeline;
pub mod testing;

pub use crate::custom_hex;
pub use components::*;
pub use deployment::*;
pub use integration::*;
pub use migration::*;
pub use pipeline::*;
pub use testing::*;

/// Universal Model Security Wrapper - Main Interface
///
/// Provides secure access to universal model functionality while isolating
/// critical vulnerabilities through comprehensive security layers.
pub struct UniversalModelSecurityWrapper {
    /// Input validation layer for comprehensive security checks
    input_validator: Arc<InputValidationLayer>,

    /// Circuit breaker manager for failure isolation
    circuit_breaker: Arc<CircuitBreakerManager>,

    /// Concept ID verification service for secure ID generation
    concept_id_service: Arc<ConceptIdVerificationService>,

    /// Memory safety checkpoint for bounds and overflow protection
    memory_safety: Arc<MemorySafetyCheckpoint>,

    /// Security monitoring and metrics collection
    monitoring: Arc<SecurityMonitoring>,

    /// Configuration for all security components
    config: SecurityWrapperConfig,

    /// Processing pipeline for security operations
    security_pipeline: Arc<SecurityProcessingPipeline>,

    /// Migration support for legacy systems
    migration_support: Arc<MigrationCompatibilityLayer>,
}

/// Security wrapper configuration
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub struct SecurityWrapperConfig {
    /// Input validation configuration
    pub validation: ValidationConfig,

    /// Circuit breaker configuration
    pub circuit_breaker: CircuitBreakerConfig,

    /// Concept ID service configuration
    pub concept_id: ConceptIdConfig,

    /// Memory safety configuration
    pub memory_safety: MemorySafetyConfig,

    /// Security monitoring configuration
    pub monitoring: SecurityMonitoringConfig,

    /// Processing pipeline configuration
    pub pipeline: ProcessingPipelineConfig,

    /// Migration and compatibility settings
    pub migration: MigrationConfig,

    /// Enterprise deployment settings
    pub deployment: DeploymentConfig,
}

impl Default for SecurityWrapperConfig {
    fn default() -> Self {
        Self {
            validation: ValidationConfig::default(),
            circuit_breaker: CircuitBreakerConfig::default(),
            concept_id: ConceptIdConfig::default(),
            memory_safety: MemorySafetyConfig::default(),
            monitoring: SecurityMonitoringConfig::default(),
            pipeline: ProcessingPipelineConfig::default(),
            migration: MigrationConfig::default(),
            deployment: DeploymentConfig::default(),
        }
    }
}

/// Security wrapper result types
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub enum SecurityWrapperResult<T> {
    /// Successful operation with result
    Success(T),
    /// Operation failed with security error
    SecurityError(OxideError),
    /// Operation blocked by circuit breaker
    CircuitBreakerOpen(String),
    /// Operation failed validation
    ValidationFailed(String),
    /// Legacy mode operation
    LegacyMode(T),
}

/// Security event types
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub enum SecurityEvent {
    OperationStarted {
        operation_id: String,
        operation_type: OperationType,
    },
    OperationCompleted {
        operation_id: String,
        duration_ms: f64,
    },
    OperationFailed {
        operation_id: String,
        error: String,
        severity: SecuritySeverity,
    },
    ValidationPassed {
        operation_id: String,
        validation_type: ValidationType,
    },
    ValidationFailed {
        operation_id: String,
        validation_type: ValidationType,
        reason: String,
    },
    CircuitBreakerTriggered {
        component: String,
        reason: String,
    },
    SecurityIncident {
        incident_type: SecurityIncidentType,
        details: String,
        severity: SecuritySeverity,
    },
}

/// Security severity levels
#[Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize]
pub enum SecuritySeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Operation types
#[Debug, Clone, serde::Serialize, serde:: Deserialize]
pub enum OperationType {
    ConceptCreation,
    ConceptRetrieval,
    ConceptUpdate,
    ConceptDeletion,
    ConceptValidation,
    IdGeneration,
    Encryption,
    Decryption,
}

/// Validation types
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub enum ValidationType {
    InputValidation,
    ConceptValidation,
    IdValidation,
    SecurityValidation,
    IntegrityValidation,
}

/// Security incident types
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub enum SecurityIncidentType {
    UnauthorizedAccess,
    MaliciousInput,
    SystemCompromise,
    DataBreach,
    ConfigurationError,
    PerformanceAnomaly,
}

impl UniversalModelSecurityWrapper {
    /// Create new security wrapper with default configuration
    pub fn new() -> OxideResult<Self> {
        let config = SecurityWrapperConfig::default();
        Self::with_config(config)
    }

    /// Create security wrapper with custom configuration
    pub fn with_config(config: SecurityWrapperConfig) -> OxideResult<Self> {
        tracing::info!("Initializing Universal Model Security Wrapper with custom configuration");

        // Initialize input validation layer
        let input_validator = Arc::new(InputValidationLayer::new(config.validation.clone())?);

        // Initialize circuit breaker manager
        let circuit_breaker = Arc::new(CircuitBreakerManager::new(config.circuit_breaker.clone())?);

        // Initialize concept ID verification service
        let concept_id_service = Arc::new(ConceptIdVerificationService::new(
            config.concept_id.clone(),
        )?);

        // Initialize memory safety checkpoint
        let memory_safety = Arc::new(MemorySafetyCheckpoint::new(config.memory_safety.clone())?);

        // Initialize security monitoring
        let monitoring = Arc::new(SecurityMonitoring::new(config.monitoring.clone())?);

        // Initialize security processing pipeline
        let security_pipeline = Arc::new(SecurityProcessingPipeline::new(
            input_validator.clone(),
            circuit_breaker.clone(),
            concept_id_service.clone(),
            memory_safety.clone(),
            config.pipeline.clone(),
        )?);

        // Initialize migration and compatibility layer
        let migration_support =
            Arc::new(MigrationCompatibilityLayer::new(config.migration.clone())?);

        let wrapper = Self {
            input_validator,
            circuit_breaker,
            concept_id_service,
            memory_safety,
            monitoring,
            config,
            security_pipeline,
            migration_support,
        };

        // Record initialization event
        wrapper.monitoring.record_security_event(
            SecurityEvent::OperationCompleted {
                operation_id: "wrapper_initialization".to_string(),
                duration_ms: 0.0,
            },
            SecuritySeverity::Low,
        );

        tracing::info!("Universal Model Security Wrapper initialized successfully");
        Ok(wrapper)
    }

    /// Secure concept generation with comprehensive validation
    pub async fn generate_secure_concept(
        &self,
        concept_data: SecureConceptRequest,
    ) -> SecurityWrapperResult<SecureConceptResponse> {
        let operation_id = self.generate_operation_id();
        let start_time = Instant::now();

        // Record operation start
        self.monitoring.record_security_event(
            SecurityEvent::OperationStarted {
                operation_id: operation_id.clone(),
                operation_type: OperationType::ConceptCreation,
            },
            SecuritySeverity::Low,
        );

        // Process through security pipeline
        match self
            .security_pipeline
            .process_concept_creation(operation_id.clone(), concept_data)
            .await
        {
            Ok(response) => {
                let duration = start_time.elapsed().as_secs_f64() * 1000.0;

                // Record successful completion
                self.monitoring.record_security_event(
                    SecurityEvent::OperationCompleted {
                        operation_id,
                        duration_ms: duration,
                    },
                    SecuritySeverity::Low,
                );

                SecurityWrapperResult::Success(response)
            }
            Err(error) => {
                let duration = start_time.elapsed().as_secs_f64() * 1000.0;

                // Record failure
                self.monitoring.record_security_event(
                    SecurityEvent::OperationFailed {
                        operation_id,
                        error: error.to_string(),
                        severity: SecuritySeverity::High,
                    },
                    SecuritySeverity::High,
                );

                SecurityWrapperResult::SecurityError(error)
            }
        }
    }

    /// Secure concept retrieval with integrity verification
    pub async fn retrieve_secure_concept(
        &self,
        concept_id: &str,
        access_context: AccessContext,
    ) -> SecurityWrapperResult<SecureConceptResponse> {
        let operation_id = self.generate_operation_id();
        let start_time = Instant::now();

        // Record operation start
        self.monitoring.record_security_event(
            SecurityEvent::OperationStarted {
                operation_id: operation_id.clone(),
                operation_type: OperationType::ConceptRetrieval,
            },
            SecuritySeverity::Low,
        );

        // Process through security pipeline
        match self
            .security_pipeline
            .process_concept_retrieval(operation_id.clone(), concept_id, access_context)
            .await
        {
            Ok(response) => {
                let duration = start_time.elapsed().as_secs_f64() * 1000.0;

                // Record successful completion
                self.monitoring.record_security_event(
                    SecurityEvent::OperationCompleted {
                        operation_id,
                        duration_ms: duration,
                    },
                    SecuritySeverity::Low,
                );

                SecurityWrapperResult::Success(response)
            }
            Err(error) => {
                let duration = start_time.elapsed().as_secs_f64() * 1000.0;

                // Record failure
                self.monitoring.record_security_event(
                    SecurityEvent::OperationFailed {
                        operation_id,
                        error: error.to_string(),
                        severity: SecuritySeverity::High,
                    },
                    SecuritySeverity::High,
                );

                SecurityWrapperResult::SecurityError(error)
            }
        }
    }

    /// Generate secure concept ID with collision detection
    pub async fn generate_secure_concept_id(
        &self,
        metadata: &ConceptMetadata,
    ) -> SecurityWrapperResult<ConceptIdResult> {
        let operation_id = self.generate_operation_id();
        let start_time = Instant::now();

        // Record operation start
        self.monitoring.record_security_event(
            SecurityEvent::OperationStarted {
                operation_id: operation_id.clone(),
                operation_type: OperationType::IdGeneration,
            },
            SecuritySeverity::Low,
        );

        // Execute through circuit breaker protection
        match self
            .circuit_breaker
            .execute_with_protection(operation_id.clone(), || async {
                self.concept_id_service.generate_secure_id(metadata)
            })
            .await
        {
            Ok(result) => {
                let duration = start_time.elapsed().as_secs_f64() * 1000.0;

                // Record successful completion
                self.monitoring.record_security_event(
                    SecurityEvent::OperationCompleted {
                        operation_id,
                        duration_ms: duration,
                    },
                    SecuritySeverity::Low,
                );

                SecurityWrapperResult::Success(result)
            }
            Err(error) => {
                let duration = start_time.elapsed().as_secs_f64() * 1000.0;

                // Record failure
                self.monitoring.record_security_event(
                    SecurityEvent::OperationFailed {
                        operation_id,
                        error: error.to_string(),
                        severity: SecuritySeverity::High,
                    },
                    SecuritySeverity::High,
                );

                SecurityWrapperResult::SecurityError(error)
            }
        }
    }

    /// Get comprehensive security metrics and health status
    pub async fn get_security_metrics(&self) -> OxideResult<SecurityMetrics> {
        let circuit_breaker_stats = self.circuit_breaker.get_all_status().await;
        let concept_id_stats = self.concept_id_service.get_stats();
        let memory_safety_stats = self.memory_safety.get_stats();
        let monitoring_stats = self.monitoring.get_comprehensive_metrics().await?;

        Ok(SecurityMetrics {
            circuit_breaker: circuit_breaker_stats,
            concept_id: concept_id_stats,
            memory_safety: memory_safety_stats,
            monitoring: monitoring_stats,
            timestamp: SystemTime::now(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        })
    }

    /// Emergency circuit breaker activation
    pub async fn emergency_shutdown(&self) -> OxideResult<()> {
        tracing::warn!("Emergency shutdown activated for Universal Model Security Wrapper");

        // Activate emergency shutdown in circuit breaker
        self.circuit_breaker
            .emergency_shutdown_all("Emergency shutdown activated".to_string())
            .await?;

        // Record security incident
        self.monitoring.record_security_event(
            SecurityEvent::SecurityIncident {
                incident_type: SecurityIncidentType::SystemCompromise,
                details: "Emergency shutdown activated".to_string(),
                severity: SecuritySeverity::Critical,
            },
            SecuritySeverity::Critical,
        );

        Ok(())
    }

    /// Health check for monitoring and load balancing
    pub async fn health_check(&self) -> OxideResult<HealthCheckResult> {
        let start_time = Instant::now();

        // Check if wrapper is responsive
        match self.get_security_metrics().await {
            Ok(_) => {
                let response_time = start_time.elapsed();
                Ok(HealthCheckResult {
                    status: HealthStatus::Healthy,
                    response_time,
                    details: "All security components operational".to_string(),
                    timestamp: SystemTime::now(),
                })
            }
            Err(e) => Ok(HealthCheckResult {
                status: HealthStatus::Unhealthy,
                response_time: start_time.elapsed(),
                details: format!("Health check failed: {}", e),
                timestamp: SystemTime::now(),
            }),
        }
    }

    /// Comprehensive health check for deep monitoring
    pub async fn deep_health_check(&self) -> OxideResult<ComprehensiveHealthCheck> {
        let checks = vec![
            self.check_circuit_breaker_state().await?,
            self.check_input_validation().await?,
            self.check_id_generation().await?,
            self.check_memory_safety().await?,
            self.check_monitoring_system().await?,
        ];

        let overall_status = checks
            .iter()
            .map(|check| check.status)
            .max()
            .unwrap_or(HealthStatus::Unhealthy);

        Ok(ComprehensiveHealthCheck {
            overall_status,
            component_checks: checks,
            timestamp: SystemTime::now(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        })
    }

    /// Legacy mode support for backward compatibility
    pub async fn execute_legacy_operation<T>(
        &self,
        operation: LegacyOperation,
    ) -> SecurityWrapperResult<T> {
        let operation_id = self.generate_operation_id();

        // Process through migration support layer
        match self
            .migration_support
            .process_legacy_operation(operation_id, operation)
            .await
        {
            Ok(result) => SecurityWrapperResult::LegacyMode(result),
            Err(error) => SecurityWrapperResult::SecurityError(error),
        }
    }

    /// Generate unique operation ID
    fn generate_operation_id(&self) -> String {
        format!(
            "umsw_{}_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            std::process::id()
        )
    }

    /// Internal health check methods
    async fn check_circuit_breaker_state(&self) -> OxideResult<ComponentHealthCheck> {
        let status = self.circuit_breaker.get_all_status().await;
        let healthy = !status.values().any(|(state, _)| {
            matches!(state, CircuitBreakerState::Open)
                || matches!(state, CircuitBreakerState::Shutdown)
        });

        Ok(ComponentHealthCheck {
            component_name: "CircuitBreakerManager".to_string(),
            status: if healthy {
                HealthStatus::Healthy
            } else {
                HealthStatus::Unhealthy
            },
            details: format!("{} components tracked", status.len()),
            timestamp: SystemTime::now(),
        })
    }

    async fn check_input_validation(&self) -> OxideResult<ComponentHealthCheck> {
        let stats = self.input_validator.get_performance_stats();
        let healthy = stats.total_validations > 0 && stats.avg_validation_time_ms < 10.0;

        Ok(ComponentHealthCheck {
            component_name: "InputValidationLayer".to_string(),
            status: if healthy {
                HealthStatus::Healthy
            } else {
                HealthStatus::Degraded
            },
            details: format!(
                "{} validations performed, avg time: {:.2}ms",
                stats.total_validations, stats.avg_validation_time_ms
            ),
            timestamp: SystemTime::now(),
        })
    }

    async fn check_id_generation(&self) -> OxideResult<ComponentHealthCheck> {
        let stats = self.concept_id_service.get_stats();
        let healthy = stats.total_ids_generated > 0;

        Ok(ComponentHealthCheck {
            component_name: "ConceptIdVerificationService".to_string(),
            status: if healthy {
                HealthStatus::Healthy
            } else {
                HealthStatus::Unhealthy
            },
            details: format!("{} IDs generated", stats.total_ids_generated),
            timestamp: SystemTime::now(),
        })
    }

    async fn check_memory_safety(&self) -> OxideResult<ComponentHealthCheck> {
        let stats = self.memory_safety.get_stats();
        let healthy = stats.violations_detected == 0;

        Ok(ComponentHealthCheck {
            component_name: "MemorySafetyCheckpoint".to_string(),
            status: if healthy {
                HealthStatus::Healthy
            } else {
                HealthStatus::Unhealthy
            },
            details: format!(
                "{} operations, {} violations",
                stats.total_operations, stats.violations_detected
            ),
            timestamp: SystemTime::now(),
        })
    }

    async fn check_monitoring_system(&self) -> OxideResult<ComponentHealthCheck> {
        let metrics = self.monitoring.get_comprehensive_metrics().await?;
        let healthy = metrics.total_events > 0;

        Ok(ComponentHealthCheck {
            component_name: "SecurityMonitoring".to_string(),
            status: if healthy {
                HealthStatus::Healthy
            } else {
                HealthStatus::Degraded
            },
            details: format!("{} events monitored", metrics.total_events),
            timestamp: SystemTime::now(),
        })
    }
}

/// Health status types
#[Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

/// Health check result
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub struct HealthCheckResult {
    pub status: HealthStatus,
    pub response_time: Duration,
    pub details: String,
    pub timestamp: SystemTime,
}

/// Comprehensive health check result
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub struct ComprehensiveHealthCheck {
    pub overall_status: HealthStatus,
    pub component_checks: Vec<ComponentHealthCheck>,
    pub timestamp: SystemTime,
    pub version: String,
}

/// Component health check result
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub struct ComponentHealthCheck {
    pub component_name: String,
    pub status: HealthStatus,
    pub details: String,
    pub timestamp: SystemTime,
}

/// Security metrics collection
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub struct SecurityMetrics {
    pub circuit_breaker: HashMap<String, (CircuitBreakerState, CircuitBreakerStats)>,
    pub concept_id: ConceptIdStats,
    pub memory_safety: MemorySafetyStats,
    pub monitoring: MonitoringMetrics,
    pub timestamp: SystemTime,
    pub version: String,
}

/// Legacy operation types
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub enum LegacyOperation {
    GenerateSimpleId(String),
    ValidateInput(String),
    ProcessBuffer(Vec<u8>),
}

/// Access context for concept operations
#[Debug, Clone, serde::Serialize, serde::Deserialize]
pub struct AccessContext {
    pub user_id: Option<String>,
    pub permissions: Vec<String>,
    pub session_id: Option<String>,
    pub timestamp: SystemTime,
}

impl Default for AccessContext {
    fn default() -> Self {
        Self {
            user_id: None,
            permissions: Vec::new(),
            session_id: None,
            timestamp: SystemTime::now(),
        }
    }
}

/// Monitoring metrics
#[Debug, Clone, Default, serde::Serialize, serde::Deserialize]
pub struct MonitoringMetrics {
    pub total_events: u64,
    pub security_events: u64,
    pub performance_events: u64,
    pub error_events: u64,
    pub avg_event_processing_time_ms: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom_tokio as tokio;

    #[test]
    async fn test_wrapper_initialization() {
        let wrapper = UniversalModelSecurityWrapper::new();
        assert!(wrapper.is_ok());

        let wrapper = wrapper.unwrap();
        let health_check = wrapper.health_check().await;
        assert!(health_check.is_ok());

        let result = health_check.unwrap();
        assert_eq!(result.status, HealthStatus::Healthy);
    }

    #[test]
    async fn test_secure_concept_creation() {
        let wrapper = UniversalModelSecurityWrapper::new().unwrap();

        let concept_data = SecureConceptRequest {
            concept_type: ConceptType::Basic,
            knowledge_fields: HashMap::new(),
            privacy_classification: PrivacyLevel::Medium,
            metadata: ConceptMetadata::new(
                "Test Concept".to_string(),
                "A test concept".to_string(),
            ),
            validation_signature: ValidationSignature::new(),
        };

        let result = wrapper.generate_secure_concept(concept_data).await;
        assert!(matches!(result, SecurityWrapperResult::Success(_)));
    }

    #[test]
    async fn test_emergency_shutdown() {
        let wrapper = UniversalModelSecurityWrapper::new().unwrap();

        let result = wrapper.emergency_shutdown().await;
        assert!(result.is_ok());

        // Health check should fail after emergency shutdown
        let health_check = wrapper.health_check().await;
        assert!(health_check.is_ok());

        let result = health_check.unwrap();
        assert_eq!(result.status, HealthStatus::Unhealthy);
    }
}
