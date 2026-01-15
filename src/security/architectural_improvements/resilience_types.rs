//! Shared types and enums for the resilience engine
//!
//! This module contains all the common types, enums, and structs
//! used across the various resilience components.

use crate::custom_serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// Health Status Levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Critical,
    Unknown,
}

/// Impact Levels for Chaos Experiments
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImpactLevel {
    Minimal,
    Minor,
    Moderate,
    Major,
    Severe,
}

/// Priority Levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Priority {
    Low,
    Normal,
    High,
    Critical,
}

/// Severity Levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

/// Certainty Levels for Analysis
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CertaintyLevel {
    Low,
    Medium,
    High,
    VeryHigh,
}

/// Experiment Types for Chaos Engineering
#[derive(Debug, Clone)]
pub enum ExperimentType {
    NetworkLatency,
    CpuStress,
    MemoryPressure,
    DiskIoStress,
    ServiceShutdown,
    DatabaseFailure,
    NetworkPartition,
    ResourceExhaustion,
    ConfigurationCorruption,
    DataCorruption,
}

/// Experiment Intensities
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExperimentIntensity {
    Low,
    Medium,
    High,
    Extreme,
}

/// Experiment Frequencies
#[derive(Debug, Clone)]
pub enum ExperimentFrequency {
    Continuous,
    Periodic(Duration),
    Scheduled(Vec<SystemTime>),
    Random,
}

/// Target Scopes for Experiments
#[derive(Debug, Clone)]
pub enum TargetScope {
    Component(String),
    Service(String),
    Zone(String),
    Region(String),
    Global,
}

/// Safety Actions
#[derive(Debug, Clone)]
pub enum SafetyAction {
    StopExperiment,
    ReduceIntensity,
    Notify,
    AutoHeal,
}

/// Constraint Types
#[derive(Debug, Clone)]
pub enum ConstraintType {
    ErrorRate,
    Latency,
    Throughput,
    ResourceUsage,
    UserImpact,
}

/// Safety Constraints
#[derive(Debug, Clone)]
pub struct SafetyConstraint {
    pub constraint_type: ConstraintType,
    pub threshold: f64,
    pub action: SafetyAction,
}

/// Blast Radius for Experiments
#[derive(Debug, Clone)]
pub struct BlastRadius {
    pub affected_components: Vec<String>,
    pub impact_level: ImpactLevel,
    pub estimated_duration: Duration,
    pub recovery_time: Duration,
}

/// Experiment Parameters
#[derive(Debug, Clone)]
pub struct ExperimentParameters {
    pub intensity: ExperimentIntensity,
    pub duration_seconds: u64,
    pub frequency: ExperimentFrequency,
    pub target_scope: TargetScope,
    pub safety_constraints: Vec<SafetyConstraint>,
}

/// Rollback Actions
#[derive(Debug, Clone)]
pub enum RollbackAction {
    StopService,
    RestartService,
    RestoreConfig,
    RevertChanges,
    ScaleDown,
    SwitchTraffic,
}

/// Verification Types
#[derive(Debug, Clone)]
pub enum VerificationType {
    HealthCheck,
    MetricCheck,
    UserTest,
    AutomatedTest,
}

/// Disaster Types
#[derive(Debug, Clone)]
pub enum DisasterType {
    NaturalDisaster,
    CyberAttack,
    SystemFailure,
    HumanError,
    SupplyChain,
    Pandemic,
}

/// Recovery Action Types
#[derive(Debug, Clone)]
pub enum RecoveryActionType {
    StartService,
    StopService,
    RestoreData,
    ScaleResources,
    UpdateConfiguration,
    SwitchTraffic,
}

/// Backoff Strategies
#[derive(Debug, Clone)]
pub enum BackoffStrategy {
    Fixed,
    Exponential,
    Linear,
}

/// Validation Criteria Types
#[derive(Debug, Clone)]
pub enum ValidationCriteriaType {
    Availability,
    Performance,
    Integrity,
    Functionality,
}

/// Communication Types
#[derive(Debug, Clone)]
pub enum CommunicationType {
    Internal,
    External,
    Customer,
    Regulatory,
    Media,
}

/// Communication Frequencies
#[derive(Debug, Clone)]
pub enum CommunicationFrequency {
    Once,
    Periodic(Duration),
    Continuous,
}

/// Storage Location Types
#[derive(Debug, Clone)]
pub enum StorageLocationType {
    Local,
    Network,
    Cloud,
    Tape,
    Optical,
}

/// Deletion Policies
#[derive(Debug, Clone)]
pub enum DeletionPolicy {
    Immediate,
    Scheduled,
    ManualApproval,
    LegalHold,
}

/// Script Types
#[derive(Debug, Clone)]
pub enum ScriptType {
    Shell,
    Python,
    PowerShell,
    Ansible,
    Custom,
}

/// Safety Check Types
#[derive(Debug, Clone)]
pub enum SafetyCheckType {
    PreExecution,
    PostExecution,
    Continuous,
}

/// Enforcement Modes
#[derive(Debug, Clone)]
pub enum EnforcementMode {
    Hard,
    Soft,
    Advisory,
}

/// Recovery Issue Types
#[derive(Debug, Clone)]
pub enum RecoveryIssueType {
    ExecutionFailure,
    ResourceUnavailability,
    DependencyFailure,
    ValidationFailure,
}

/// Validation Detail Results
#[derive(Debug, Clone)]
pub enum ValidationDetailResult {
    Pass,
    Fail,
    Warning,
    NotApplicable,
}

/// Coordination Types
#[derive(Debug, Clone)]
pub enum CoordinationType {
    Sequential,
    Parallel,
    Conditional,
    EventDriven,
}

/// Dependency Types
#[derive(Debug, Clone)]
pub enum DependencyType {
    FinishToStart,
    StartToStart,
    FinishToFinish,
    StartToFinish,
}

/// Recovery Communication Types
#[derive(Debug, Clone)]
pub enum RecoveryCommunicationType {
    EmergencyAlert,
    StatusUpdate,
    Coordination,
    Escalation,
}

/// Communication Status
#[derive(Debug, Clone)]
pub enum CommunicationStatus {
    Sent,
    Delivered,
    Read,
    Failed,
}

/// Recovery Phases
#[derive(Debug, Clone)]
pub enum RecoveryPhase {
    Assessment,
    Containment,
    Recovery,
    Validation,
    PostRecovery,
}

/// Step Status
#[derive(Debug, Clone)]
pub enum StepStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Skipped,
}

/// Recovery Session Status
#[derive(Debug, Clone)]
pub enum RecoverySessionStatus {
    Successful,
    PartialSuccess,
    Failed,
    Cancelled,
}

/// Lesson Categories
#[derive(Debug, Clone)]
pub enum LessonCategory {
    Process,
    Technology,
    People,
    Communication,
    Planning,
}

/// Healing Action Types
#[derive(Debug, Clone)]
pub enum HealingActionType {
    Restart,
    Scale,
    Reconfigure,
    Isolate,
    Migrate,
    Repair,
}

/// Healing Trigger Types
#[derive(Debug, Clone)]
pub enum HealingTriggerType {
    HealthScore,
    ErrorRate,
    PerformanceDegradation,
    ResourceExhaustion,
}

/// Healing Step Types
#[derive(Debug, Clone)]
pub enum HealingStepType {
    Check,
    Repair,
    Restart,
    Reconfigure,
    Replace,
}

/// Infrastructure Health Status
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InfrastructureHealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Critical,
}

/// Component Issue Types
#[derive(Debug, Clone)]
pub enum ComponentIssueType {
    Performance,
    Availability,
    ResourceUsage,
    Configuration,
    Security,
}

/// Recommendation Action Types
#[derive(Debug, Clone)]
pub enum RecommendationActionType {
    Investigate,
    Repair,
    Scale,
    Replace,
    Reconfigure,
}

/// Conflict Types
#[derive(Debug, Clone)]
pub enum ConflictType {
    ResourceContention,
    DependencyConflict,
    PriorityConflict,
    SafetyConflict,
}

/// Failure Pattern Types
#[derive(Debug, Clone)]
pub enum FailurePatternType {
    Recurring,
    Intermittent,
    Progressive,
    Sudden,
    Cascade,
}

/// Adaptation Trigger Types
#[derive(Debug, Clone)]
pub enum AdaptationTriggerType {
    SuccessRate,
    RecoveryTime,
    EffectivenessScore,
    FailureRate,
}

/// Adaptation Action Types
#[derive(Debug, Clone)]
pub enum AdaptationActionType {
    ModifyProcedure,
    ChangePriority,
    UpdateParameters,
    AddValidation,
}

/// Redundancy Types
#[derive(Debug, Clone)]
pub enum RedundancyType {
    ActiveActive,
    ActivePassive,
    NPlus1,
    NPlus2,
    Geographic,
}

/// Redundancy Levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RedundancyLevel {
    Minimal,
    Standard,
    High,
    Maximum,
}

/// Switching Mechanisms
#[derive(Debug, Clone)]
pub enum SwitchingMechanism {
    Automatic,
    Manual,
    SemiAutomatic,
    LoadBalanced,
}

/// Synchronization Strategies
#[derive(Debug, Clone)]
pub enum SynchronizationStrategy {
    RealTime,
    NearRealTime,
    Periodic,
    EventDriven,
}

/// Backup Types
#[derive(Debug, Clone)]
pub enum BackupType {
    Full,
    Incremental,
    Differential,
    Snapshot,
}

/// Backup Frequencies
#[derive(Debug, Clone)]
pub enum BackupFrequency {
    Continuous,
    Hourly,
    Daily,
    Weekly,
    Monthly,
}

/// Schedule Frequencies
#[derive(Debug, Clone)]
pub enum ScheduleFrequency {
    Once,
    Daily,
    Weekly,
    Monthly,
    Custom(Duration),
}

/// Schedule Types
#[derive(Debug, Clone)]
pub enum ScheduleType {
    Continuous,
    Periodic,
    EventDriven,
    Manual,
}

/// Data Source Types
#[derive(Debug, Clone)]
pub enum DataSourceType {
    Database,
    FileSystem,
    Application,
    Configuration,
}

/// Backup Scopes
#[derive(Debug, Clone)]
pub enum BackupScope {
    Full,
    Partial,
    Selective,
}

/// Storage Target Types
#[derive(Debug, Clone)]
pub enum StorageTargetType {
    Local,
    Network,
    Cloud,
    Tape,
}

/// Backup Strategies
#[derive(Debug, Clone)]
pub enum BackupStrategy {
    FullOnly,
    IncrementalOnly,
    DifferentialOnly,
    Hybrid,
}

/// Replication Modes
#[derive(Debug, Clone)]
pub enum ReplicationMode {
    Synchronous,
    Asynchronous,
    SemiSynchronous,
}

/// Consistency Levels
#[derive(Debug, Clone)]
pub enum ConsistencyLevel {
    Strong,
    Eventual,
    Causal,
    ReadYourWrites,
}

/// Replication Engine Types
#[derive(Debug, Clone)]
pub enum ReplicationEngineType {
    Database,
    File,
    Object,
    Block,
}

/// Consistency Status
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsistencyStatus {
    Consistent,
    Inconsistent,
    Degraded,
    Unknown,
}

/// Inconsistency Types
#[derive(Debug, Clone)]
pub enum InconsistencyType {
    Missing,
    Duplicate,
    Corrupted,
    Outdated,
}

/// Backup Conflict Types
#[derive(Debug, Clone)]
pub enum BackupConflictType {
    ResourceContention,
    ScheduleOverlap,
    StorageSpace,
    NetworkBandwidth,
}

/// Contention Levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentionLevel {
    Low,
    Medium,
    High,
    Severe,
}

/// Backup Phases
#[derive(Debug, Clone)]
pub enum BackupPhase {
    Initialization,
    DataCollection,
    Compression,
    Transfer,
    Verification,
    Completion,
}

/// Consistency Engine Types
#[derive(Debug, Clone)]
pub enum ConsistencyEngineType {
    TwoPhaseCommit,
    ThreePhaseCommit,
    Paxos,
    Raft,
    VectorClocks,
}

/// Curve Types
#[derive(Debug, Clone)]
pub enum CurveType {
    Linear,
    Exponential,
    Polynomial,
    Sigmoid,
}

/// Failover Trigger Types
#[derive(Debug, Clone)]
pub enum FailoverTriggerType {
    HealthCheckFailure,
    PerformanceDegradation,
    ErrorRate,
    ManualTrigger,
    Predictive,
}

/// Rollback Strategies
#[derive(Debug, Clone)]
pub enum RollbackStrategy {
    Automatic,
    Manual,
    SemiAutomatic,
    Never,
}

/// Resolution Strategies
#[derive(Debug, Clone)]
pub enum ResolutionStrategy {
    FirstComeFirstServed,
    PriorityBased,
    ResourceBased,
    RoundRobin,
}

/// Scheduling Action
#[derive(Debug, Clone)]
pub enum SchedulingAction {
    Allow,
    Deny,
    Reschedule,
    Prioritize,
}

/// Alert Channel Types
#[derive(Debug, Clone)]
pub enum AlertChannelType {
    Email,
    Sms,
    Slack,
    Webhook,
    PagerDuty,
}

/// Alert Action
#[derive(Debug, Clone)]
pub enum AlertAction {
    SendAlert,
    ExecuteScript,
    WebhookCall,
    Escalate,
}

/// Alert Severity Levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertSeverity {
    Info,
    Warning,
    Error,
    Critical,
}

/// Alert Status
#[derive(Debug, Clone)]
pub enum AlertStatus {
    Active,
    Acknowledged,
    Resolved,
    Suppressed,
}

/// Escalation Action
#[derive(Debug, Clone)]
pub enum EscalationAction {
    Notify,
    AutoFailover,
    PageAdmin,
    ExecuteScript,
}

/// Comparison Operator
#[derive(Debug, Clone)]
pub enum ComparisonOperator {
    Equal,
    NotEqual,
    GreaterThan,
    LessThan,
    GreaterEqual,
    LessEqual,
}

/// Recovery Step Types
#[derive(Debug, Clone)]
pub enum RecoveryStepType {
    Assessment,
    Containment,
    Recovery,
    Validation,
    Communication,
}

/// Trigger Types
#[derive(Debug, Clone)]
pub enum TriggerType {
    MetricThreshold,
    TimeBased,
    Manual,
    Automatic,
}

/// Criteria Types
#[derive(Debug, Clone)]
pub enum CriteriaType {
    Availability,
    Performance,
    Integrity,
    Latency,
    ErrorRate,
}

/// Outcome Types
#[derive(Debug, Clone)]
pub enum OutcomeType {
    SystemResilience,
    FailoverActivation,
    RecoverySpeed,
    DataIntegrity,
    ServiceAvailability,
}

/// Outcome Results
#[derive(Debug, Clone)]
pub enum OutcomeResult {
    Success,
    PartialSuccess,
    Failure,
    Unexpected,
}

#[derive(Debug, Clone)]
pub struct HealingAction {
    pub action_id: String,
    pub action_type: HealingActionType,
    pub target_component: String,
    pub parameters: HashMap<String, String>,
    pub priority: HealingPriority,
}

#[derive(Debug, Clone)]
pub struct HealingRecommendation {
    pub recommendation_id: String,
    pub recommended_actions: Vec<HealingAction>,
    pub confidence_score: f64,
    pub estimated_recovery_time: Duration,
}

#[derive(Debug, Clone)]
pub struct HealingResult {
    pub result_id: String,
    pub component_id: String,
    pub healing_actions: Vec<HealingAction>,
    pub success: bool,
    pub completion_time: SystemTime,
    pub effectiveness_score: f64,
}

#[derive(Debug, Clone)]
pub struct HealingValidationResult {
    pub score: f64,
    pub success: bool,
    pub details: String,
    pub action_success_rate: f64,
    pub post_healing_health: HealthStatus,
}

pub type HealingPriority = Priority;

/// Anomaly Types
#[derive(Debug, Clone)]
pub enum AnomalyType {
    PerformanceDegradation,
    ServiceFailure,
    DataInconsistency,
    SecurityBreach,
    ResourceExhaustion,
}

/// Anomaly Severity Levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnomalySeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Health Issue Types
#[derive(Debug, Clone)]
pub enum HealthIssueType {
    Performance,
    Availability,
    ResourceUsage,
    Configuration,
    Security,
}

/// Health Issue Severity Levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealthIssueSeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Message Types
#[derive(Debug, Clone)]
pub enum MessageType {
    Alert,
    Status,
    Update,
    Request,
    Confirmation,
}

/// Variable Types
#[derive(Debug, Clone)]
pub enum VariableType {
    String,
    Number,
    Boolean,
    DateTime,
}

/// Isolation Level
#[derive(Debug, Clone)]
pub enum IsolationLevel {
    None,
    Partial,
    Full,
}

/// Resilience Configuration
#[derive(Debug, Clone)]
pub struct ResilienceConfig {
    pub max_failures: u32,
    pub failure_window: Duration,
    pub recovery_timeout: Duration,
    pub circuit_breaker_threshold: u32,
    pub enable_adaptive_throttling: bool,
    pub enable_market_based_adaptation: bool,
}

impl Default for ResilienceConfig {
    fn default() -> Self {
        ResilienceConfig {
            max_failures: 5,
            failure_window: Duration::from_secs(60),
            recovery_timeout: Duration::from_secs(300),
            circuit_breaker_threshold: 10,
            enable_adaptive_throttling: true,
            enable_market_based_adaptation: true,
        }
    }
}

/// Resource Requirements
#[derive(Debug, Clone)]
pub struct ResourceRequirements {
    pub cpu_cores: u32,
    pub memory_mb: u64,
    pub storage_mb: u64,
    pub network_bandwidth_mbps: u64,
    pub gpu_required: bool,
}

/// Validation Step
#[derive(Debug, Clone)]
pub struct ValidationStep {
    pub step_id: String,
    pub step_name: String,
    pub step_type: String,
    pub parameters: HashMap<String, String>,
    pub expected_result: String,
    pub timeout: Duration,
}

/// Anomaly Scoring System Trait
pub trait AnomalyScoringSystem: Send + Sync {
    fn score_anomaly(&self, anomaly_type: &str, severity: u8) -> f64;
    fn update_baseline(&mut self, key: &str, value: f64);
    fn get_score(&self) -> f64;
}

/// Rollback Procedure
#[derive(Debug, Clone)]
pub struct RollbackProcedure {
    pub procedure_id: String,
    pub procedure_name: String,
    pub steps: Vec<RollbackStep>,
    pub rollback_timeout: Duration,
    pub requires_confirmation: bool,
}

#[derive(Debug, Clone)]
pub struct RollbackStep {
    pub step_order: u32,
    pub step_action: String,
    pub step_parameters: HashMap<String, String>,
    pub step_timeout: Duration,
    pub step_on_failure: String,
}

/// Resource Allocation
#[derive(Debug, Clone)]
pub struct ResourceAllocation {
    pub allocation_id: String,
    pub resource_type: String,
    pub allocated_amount: u64,
    pub allocated_at: SystemTime,
    pub expires_at: Option<SystemTime>,
    pub allocation_priority: Priority,
}

/// Recovery Issue Severity
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryIssueSeverity {
    Minor,
    Moderate,
    Major,
    Critical,
}

/// Recommendation Priority
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecommendationPriority {
    Low,
    Medium,
    High,
    Critical,
}

/// Validation Rule Type
#[derive(Debug, Clone)]
pub enum ValidationRuleType {
    Schema,
    Range,
    Pattern,
    Custom,
}

/// Rule Condition
#[derive(Debug, Clone)]
pub struct RuleCondition {
    pub condition_id: String,
    pub condition_type: String,
    pub field_name: String,
    pub operator: String,
    pub value: String,
}

/// Rule Action
#[derive(Debug, Clone)]
pub enum RuleAction {
    Allow,
    Deny,
    Log,
    Quarantine,
    Alert,
}

/// Communication Priority
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommunicationPriority {
    Background,
    Normal,
    Expedited,
    Critical,
}

/// System Health Monitor
#[derive(Debug, Clone)]
pub struct SystemHealthMonitor {
    pub monitor_id: String,
    pub monitored_systems: Vec<String>,
    pub check_interval: Duration,
    pub health_checks: Vec<HealthCheck>,
}

#[derive(Debug, Clone)]
pub struct HealthCheck {
    pub check_id: String,
    pub check_name: String,
    pub check_type: String,
    pub check_parameters: HashMap<String, String>,
}
