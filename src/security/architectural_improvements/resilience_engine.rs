//! Resilience Engine - Modular Architecture
//!
//! This file has been refactored into a modular architecture to reduce bloat
//! and improve maintainability. All functionality has been moved to focused
//! modules that work together efficiently.
//!
//! **REFACTORED ARCHITECTURE:**
//!
//! This module now serves as the main entry point that composes the following
//! refactored modules:
//! - `resilience_types.rs` - Shared types and enums
//! - `chaos_engineering.rs` - Chaos engineering orchestrator
//! - `automated_failover.rs` - Automated failover management
//! - `disaster_recovery.rs` - Disaster recovery coordination
//! - `self_healing_complete.rs` - Self-healing infrastructure
//! - `resilience_engine_refactored.rs` - Main orchestrator

// Std imports for types defined in this file
use std::collections::HashMap;
use std::time::{Duration, SystemTime};

// Re-export specific types from modular components (avoiding glob imports)
// The canonical source for shared types is resilience_types.rs

// Re-export types from resilience_types (canonical source)
pub use super::resilience_types::{
    AdaptationActionType,
    AdaptationTriggerType,
    AnomalySeverity,
    AnomalyType,
    BackoffStrategy,
    BlastRadius,
    CertaintyLevel,
    CommunicationFrequency,
    CommunicationPriority,
    CommunicationStatus,
    CommunicationType,
    ComponentIssueType,
    ConflictPolicy,
    ConflictResolutionStrategy,
    ConflictResolver,
    ConflictType,
    ConstraintType,
    CoordinationType,
    DeletionPolicy,
    DependencyType,
    DisasterType,
    EnforcementAction,
    EnforcementLevel,
    EnforcementMode,
    ExperimentFrequency,
    ExperimentIntensity,
    ExperimentParameters,
    ExperimentType,
    FailoverManager,
    FailoverState,
    FailoverStrategy,
    FailoverType,
    FailurePatternType,
    HealingAction,
    HealingActionType,
    HealingStepType,
    HealingTriggerType,
    HealthCheck,
    HealthIssueSeverity,
    HealthIssueType,
    HealthStatus,
    ImpactLevel,
    InfrastructureHealthStatus,
    IsolationLevel,
    LessonCategory,
    MessageType,
    OptimizationStrategy,
    OrchestratorState,
    Priority,
    RecommendationActionType,
    RecommendationPriority,
    ReconciliationEngine,
    ReconciliationPolicy,
    RecoveryActionType,
    RecoveryCommunicationType,
    RecoveryIssueSeverity,
    RecoveryIssueType,
    RecoveryOrchestrator,
    RecoveryPhase,
    RecoveryPlan,
    RecoverySessionStatus,
    RecoveryStep,
    RecoveryTask,
    RecoveryTaskStatus,
    RedundancyLevel,
    RedundancyType,
    // Explicitly alias duplicate types to canonical versions
    ResilienceConfig,
    ResourceAllocation,
    ResourceOptimizationEngine,
    ResourceRequirements,
    ResourceUtilization,
    RollbackAction,
    RollbackProcedure,
    RollbackStep,
    RuleAction,
    RuleCondition,
    SafetyAction,
    SafetyCheckType,
    SafetyConstraint,
    ScriptType,
    Severity,
    SizeThreshold,
    StateDifference,
    StateReconciliation,
    StepStatus,
    StorageLocationType,
    SwitchingMechanism,
    SyncManager,
    SyncState,
    SyncStrategy,
    SystemHealthMonitor,
    TargetScope,
    ValidationCriteria,
    ValidationCriteriaType,
    ValidationDetailResult,
    ValidationRuleType,
    ValidationStep,
    VariableType,
    VerificationType,
    ViolationAction,
};

// Re-export key structs (not types)
pub use super::automated_failover::AutomatedFailoverManager;
pub use super::chaos_engineering::ChaosEngineeringOrchestrator;
pub use super::disaster_recovery::DisasterRecoveryCoordinator;
pub use super::resilience_engine_refactored::{ComponentHealthReport, ResilienceEngine};
pub use super::self_healing_complete::SelfHealingInfrastructureManager;

// Additional result types that may be used by other modules
#[derive(Debug, Clone)]
pub struct FailoverResult {
    pub result_id: String,
    pub component_id: String,
    pub success: bool,
    pub failover_time: SystemTime,
    pub details: String,
}

// Additional healing result type
#[derive(Debug, Clone)]
pub struct HealingResult {
    pub result_id: String,
    pub component_id: String,
    pub healing_actions: Vec<HealingAction>,
    pub success: bool,
    pub completion_time: SystemTime,
    pub effectiveness_score: f64,
}

// System health report type
#[derive(Debug, Clone)]
pub struct SystemHealthReport {
    pub report_id: String,
    pub timestamp: SystemTime,
    pub overall_health: InfrastructureHealthStatus,
    pub component_reports: HashMap<String, ComponentHealthReport>,
    pub performance_metrics: HashMap<String, f64>,
}

// Resilience metrics type
#[derive(Debug, Clone)]
pub struct ResilienceMetrics {
    pub total_experiments: u64,
    pub successful_failovers: u64,
    pub disaster_recoveries: u64,
    pub healing_operations: u64,
    pub system_uptime: Duration,
    pub last_updated: SystemTime,
}
