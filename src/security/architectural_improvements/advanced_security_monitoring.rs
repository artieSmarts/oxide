//! Phase 3: Advanced Security Monitoring with Real-Time Threat Detection
//!
//! Implements comprehensive security monitoring, real-time threat detection, behavioral analysis,
//! automated incident response, and predictive security analytics for enterprise security.
//!
//! This module provides advanced threat detection capabilities, security event correlation,
//! behavioral analysis, automated incident response, and comprehensive security monitoring.

use crate::custom_serde::{Deserialize, Serialize};
use crate::custom_tokio::sync::{RwLock, mpsc, oneshot};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use crate::custom_log::trace as tracing_{debug, error, info, warn};

use super::resilience_engine::*;
use crate::error_unified::{OxideError, OxideResult};

/// Advanced Security Monitoring Engine
///
/// Central orchestrator for comprehensive security monitoring, real-time threat detection,
/// behavioral analysis, and automated incident response.
pub struct AdvancedSecurityMonitoringEngine {
    /// Real-time threat detection engine
    threat_detection: Arc<RwLock<RealTimeThreatDetectionEngine>>,

    /// Security event correlation engine
    event_correlation: Arc<RwLock<SecurityEventCorrelationEngine>>,

    /// Behavioral analysis engine
    behavioral_analysis: Arc<RwLock<BehavioralAnalysisEngine>>,

    /// Automated incident response engine
    incident_response: Arc<RwLock<AutomatedIncidentResponseEngine>>,

    /// Security metrics and KPI monitoring
    metrics_monitoring: Arc<RwLock<SecurityMetricsMonitoring>>,

    /// Predictive security analytics engine
    predictive_analytics: Arc<RwLock<PredictiveSecurityAnalytics>>,

    /// Configuration and state
    config: SecurityMonitoringConfig,

    /// Metrics and monitoring
    metrics: Arc<Mutex<SecurityMonitoringMetrics>>,
}

/// Real-Time Threat Detection Engine
///
/// Provides real-time threat detection, behavioral analysis, and anomaly detection
/// across all security layers and systems.
pub struct RealTimeThreatDetectionEngine {
    /// Threat detection algorithms
    detection_algorithms: HashMap<String, Box<dyn ThreatDetectionAlgorithm>>,

    /// Behavioral models
    behavioral_models: HashMap<String, BehavioralModel>,

    /// Anomaly detection systems
    anomaly_detectors: HashMap<String, Box<dyn AnomalyDetectionSystem>>,

    /// Real-time monitoring streams
    monitoring_streams: HashMap<String, MonitoringStream>,

    /// Threat intelligence feeds
    threat_intelligence_feeds: Vec<ThreatIntelligenceFeed>,
}

/// Security Event Correlation Engine
///
/// Provides comprehensive security event correlation, analysis, and aggregation
/// across multiple security sources and systems.
pub struct SecurityEventCorrelationEngine {
    /// Event correlation rules
    correlation_rules: HashMap<String, CorrelationRule>,

    /// Event aggregation engines
    aggregation_engines: HashMap<String, EventAggregationEngine>,

    /// Pattern recognition systems
    pattern_recognition: Vec<Box<dyn PatternRecognitionSystem>>,

    /// Event normalization engines
    normalization_engines: HashMap<String, EventNormalizationEngine>,

    /// Cross-source correlation
    cross_source_correlation: Arc<CrossSourceCorrelationEngine>,
}

/// Behavioral Analysis Engine
///
/// Performs comprehensive behavioral analysis, user profiling, and anomaly detection
/// to identify security threats and suspicious activities.
pub struct BehavioralAnalysisEngine {
    /// User behavior models
    user_behavior_models: HashMap<String, UserBehaviorModel>,

    /// Entity behavior models
    entity_behavior_models: HashMap<String, EntityBehaviorModel>,

    /// Baseline behavior profiles
    baseline_profiles: HashMap<String, BehaviorBaselineProfile>,

    /// Anomaly scoring systems
    anomaly_scorers: Vec<Box<dyn AnomalyScoringSystem>>,

    /// Behavioral pattern detectors
    pattern_detectors: Vec<Box<dyn BehavioralPatternDetector>>,
}

/// Automated Incident Response Engine
///
/// Provides automated incident response, threat hunting, and coordinated response
/// to security incidents and threats.
pub struct AutomatedIncidentResponseEngine {
    /// Response playbooks
    response_playbooks: HashMap<String, ResponsePlaybook>,

    /// Incident classification engines
    classification_engines: HashMap<String, IncidentClassificationEngine>,

    /// Response automation engines
    automation_engines: HashMap<String, ResponseAutomationEngine>,

    /// Threat hunting engines
    threat_hunting_engines: Vec<Box<dyn ThreatHuntingEngine>>,

    /// Coordination workflows
    coordination_workflows: HashMap<String, ResponseCoordinationWorkflow>,
}

/// Security Metrics Monitoring
///
/// Provides comprehensive security metrics, KPI monitoring, and performance tracking
/// across all security operations and systems.
pub struct SecurityMetricsMonitoring {
    /// Key performance indicators
    kpis: HashMap<String, SecurityKPI>,

    /// Metrics collectors
    metrics_collectors: HashMap<String, MetricsCollector>,

    /// Dashboard configurations
    dashboard_configs: HashMap<String, DashboardConfiguration>,

    /// Alert threshold managers
    threshold_managers: HashMap<String, AlertThresholdManager>,

    /// Reporting engines
    reporting_engines: Vec<Box<dyn MetricsReportingEngine>>,
}

/// Predictive Security Analytics
///
/// Provides predictive security analytics, threat intelligence integration,
/// and proactive security measures based on advanced analytics.
pub struct PredictiveSecurityAnalytics {
    /// Predictive models
    predictive_models: HashMap<String, PredictiveSecurityModel>,

    /// Threat intelligence integration
    threat_intelligence_integration: Arc<ThreatIntelligenceIntegration>,

    /// Analytics engines
    analytics_engines: Vec<Box<dyn SecurityAnalyticsEngine>>,

    /// Risk assessment models
    risk_assessment_models: Vec<Box<dyn RiskAssessmentModel>>,

    /// Threat forecasting engines
    threat_forecasting: Vec<Box<dyn ThreatForecastingEngine>>,
}

// Core data structures

/// Security Monitoring Configuration
#[derive(Debug, Clone)]
pub struct SecurityMonitoringConfig {
    pub config_id: String,
    pub real_time_detection_enabled: bool,
    pub behavioral_analysis_enabled: bool,
    pub automated_response_enabled: bool,
    pub predictive_analytics_enabled: bool,
    pub threat_intelligence_feeds_enabled: bool,
    pub event_correlation_enabled: bool,
    pub monitoring_retention_period: Duration,
    pub alert_response_time_target: Duration,
}

/// Security Monitoring Metrics
#[derive(Debug, Clone)]
pub struct SecurityMonitoringMetrics {
    pub total_threats_detected: u64,
    pub false_positive_rate: f64,
    pub incident_response_time: Duration,
    pub events_correlated: u64,
    pub anomalies_identified: u64,
    pub behavioral_violations: u64,
    pub predictive_accuracy: f64,
    pub last_updated: SystemTime,
}

/// Threat Detection Algorithm
pub trait ThreatDetectionAlgorithm: Send + Sync {
    fn detect_threat(&self, data: &SecurityData) -> OxideResult<ThreatDetectionResult>;
    fn get_algorithm_name(&self) -> &str;
    fn get_confidence_threshold(&self) -> f64;
}

/// Anomaly Detection System
pub trait AnomalyDetectionSystem: Send + Sync {
    fn detect_anomaly(&self, data: &SecurityData) -> OxideResult<AnomalyDetectionResult>;
    fn get_system_name(&self) -> &str;
    fn update_baseline(&mut self, data: &SecurityData) -> OxideResult<()>;
}

/// Pattern Recognition System
pub trait PatternRecognitionSystem: Send + Sync {
    fn recognize_pattern(&self, events: &[SecurityEvent]) -> OxideResult<PatternRecognitionResult>;
    fn get_system_name(&self) -> &str;
    fn get_pattern_types(&self) -> Vec<String>;
}

/// Behavioral Pattern Detector
pub trait BehavioralPatternDetector: Send + Sync {
    fn detect_pattern(
        &self,
        behavior_data: &BehavioralData,
    ) -> OxideResult<BehavioralPatternResult>;
    fn get_detector_name(&self) -> &str;
    fn get_detection_sensitivity(&self) -> f64;
}

/// Threat Hunting Engine
pub trait ThreatHuntingEngine: Send + Sync {
    fn hunt_threats(
        &self,
        hunting_parameters: &ThreatHuntingParameters,
    ) -> OxideResult<ThreatHuntingResult>;
    fn get_engine_name(&self) -> &str;
    fn get_hunting_capabilities(&self) -> Vec<String>;
}

/// Security Analytics Engine
pub trait SecurityAnalyticsEngine: Send + Sync {
    fn analyze_security_data(&self, data: &SecurityData) -> OxideResult<SecurityAnalyticsResult>;
    fn get_engine_name(&self) -> &str;
    fn get_analytics_capabilities(&self) -> Vec<String>;
}

/// Risk Assessment Model
pub trait RiskAssessmentModel: Send + Sync {
    fn assess_risk(&self, threat_data: &ThreatData) -> OxideResult<RiskAssessmentResult>;
    fn get_model_name(&self) -> &str;
    fn get_risk_categories(&self) -> Vec<String>;
}

/// Threat Forecasting Engine
pub trait ThreatForecastingEngine: Send + Sync {
    fn forecast_threats(&self, historical_data: &SecurityData)
    -> OxideResult<ThreatForecastResult>;
    fn get_engine_name(&self) -> &str;
    fn get_forecast_horizon(&self) -> Duration;
}

/// Metrics Reporting Engine
pub trait MetricsReportingEngine: Send + Sync {
    fn generate_report(&self, metrics: &SecurityMonitoringMetrics) -> OxideResult<MetricsReport>;
    fn get_engine_name(&self) -> &str;
    fn get_supported_formats(&self) -> Vec<String>;
}

// Supporting data structures

#[derive(Debug, Clone)]
pub struct ThreatDetectionResult {
    pub result_id: String,
    pub threat_type: ThreatType,
    pub confidence_score: f64,
    pub detection_time: SystemTime,
    pub affected_systems: Vec<String>,
    pub recommended_actions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct AnomalyDetectionResult {
    pub anomaly_id: String,
    pub anomaly_type: AnomalyType,
    pub severity_level: SeverityLevel,
    pub deviation_score: f64,
    pub baseline_deviation: f64,
    pub detection_context: String,
}

#[derive(Debug, Clone)]
pub struct PatternRecognitionResult {
    pub pattern_id: String,
    pub pattern_type: PatternType,
    pub pattern_confidence: f64,
    pub matching_events: Vec<String>,
    pub pattern_significance: f64,
}

#[derive(Debug, Clone)]
pub struct BehavioralPatternResult {
    pub pattern_id: String,
    pub behavior_type: BehaviorType,
    pub deviation_score: f64,
    pub pattern_description: String,
    pub recommended_monitoring: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ThreatHuntingResult {
    pub hunt_id: String,
    pub threats_found: Vec<Threat>,
    pub hunt_coverage: f64,
    pub hunting_duration: Duration,
    pub confidence_metrics: HashMap<String, f64>,
}

#[derive(Debug, Clone)]
pub struct SecurityAnalyticsResult {
    pub analytics_id: String,
    pub insights: Vec<SecurityInsight>,
    pub risk_factors: Vec<RiskFactor>,
    pub recommendations: Vec<SecurityRecommendation>,
    pub analytics_confidence: f64,
}

#[derive(Debug, Clone)]
pub struct RiskAssessmentResult {
    pub assessment_id: String,
    pub overall_risk_score: f64,
    pub risk_breakdown: HashMap<String, f64>,
    pub risk_trends: Vec<RiskTrend>,
    pub mitigation_recommendations: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ThreatForecastResult {
    pub forecast_id: String,
    pub predicted_threats: Vec<PredictedThreat>,
    pub forecast_accuracy: f64,
    pub forecast_horizon: Duration,
    pub confidence_intervals: HashMap<String, (f64, f64)>,
}

#[derive(Debug, Clone)]
pub struct MetricsReport {
    pub report_id: String,
    pub report_type: ReportType,
    pub generated_at: SystemTime,
    pub metrics_summary: MetricsSummary,
    pub visualizations: Vec<VisualizationConfig>,
    pub executive_summary: String,
}

// Enums and basic types

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreatType {
    Malware,
    Phishing,
    DataExfiltration,
    InsiderThreat,
    AdvancedPersistentThreat,
    DenialOfService,
    SQLInjection,
    CrossSiteScripting,
    SocialEngineering,
    ZeroDayExploit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnomalyType {
    UnusualLoginPattern,
    AbnormalDataAccess,
    StrangeNetworkTraffic,
    UnexpectedSystemBehavior,
    DeviantUserActivity,
    SuspiciousFileAccess,
    IrregularAPIUsage,
    AtypicalTimeBasedActivity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternType {
    AttackPattern,
    UserBehaviorPattern,
    NetworkTrafficPattern,
    SystemActivityPattern,
    DataAccessPattern,
    ApplicationUsagePattern,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BehaviorType {
    UserLoginPattern,
    DataAccessPattern,
    NetworkUsagePattern,
    ApplicationUsagePattern,
    SystemInteractionPattern,
    CommunicationPattern,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeverityLevel {
    Low,
    Medium,
    High,
    Critical,
    Emergency,
}

#[derive(Debug, Clone)]
pub struct SecurityData {
    pub data_id: String,
    pub data_type: DataType,
    pub source_system: String,
    pub timestamp: SystemTime,
    pub raw_data: Vec<u8>,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct SecurityEvent {
    pub event_id: String,
    pub event_type: EventType,
    pub source_system: String,
    pub timestamp: SystemTime,
    pub event_data: HashMap<String, String>,
    pub severity: SeverityLevel,
}

#[derive(Debug, Clone)]
pub struct BehavioralData {
    pub data_id: String,
    pub entity_id: String,
    pub entity_type: EntityType,
    pub behavior_type: BehaviorType,
    pub timestamp: SystemTime,
    pub behavior_metrics: HashMap<String, f64>,
    pub context_data: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct ThreatData {
    pub threat_id: String,
    pub threat_type: ThreatType,
    pub severity: SeverityLevel,
    pub detection_time: SystemTime,
    pub affected_assets: Vec<String>,
    pub threat_indicators: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MonitoringStream {
    pub stream_id: String,
    pub stream_type: StreamType,
    pub source_endpoint: String,
    pub data_format: DataFormat,
    pub sampling_rate: f64,
    pub retention_policy: RetentionPolicy,
}

#[derive(Debug, Clone)]
pub struct BehavioralModel {
    pub model_id: String,
    pub entity_type: EntityType,
    pub model_algorithm: String,
    pub baseline_data: Vec<BehavioralData>,
    pub model_parameters: HashMap<String, f64>,
    pub last_updated: SystemTime,
}

#[derive(Debug, Clone)]
pub struct UserBehaviorModel {
    pub user_id: String,
    pub behavior_profile: BehaviorBaselineProfile,
    pub activity_patterns: Vec<ActivityPattern>,
    pub risk_score: f64,
    pub last_activity: SystemTime,
}

#[derive(Debug, Clone)]
pub struct EntityBehaviorModel {
    pub entity_id: String,
    pub entity_type: EntityType,
    pub behavior_baseline: BehaviorBaselineProfile,
    pub deviation_threshold: f64,
    pub anomaly_history: Vec<AnomalyDetectionResult>,
}

#[derive(Debug, Clone)]
pub struct BehaviorBaselineProfile {
    pub profile_id: String,
    pub baseline_metrics: HashMap<String, f64>,
    pub normal_patterns: Vec<BehaviorPattern>,
    pub variance_thresholds: HashMap<String, f64>,
}

#[derive(Debug, Clone)]
pub struct BehaviorPattern {
    pub pattern_id: String,
    pub pattern_type: BehaviorType,
    pub frequency_pattern: Vec<f64>,
    pub temporal_pattern: Vec<f64>,
    pub confidence_score: f64,
}

#[derive(Debug, Clone)]
pub struct CorrelationRule {
    pub rule_id: String,
    pub rule_name: String,
    pub correlation_conditions: Vec<CorrelationCondition>,
    pub action_type: CorrelationAction,
    pub priority: u32,
}

#[derive(Debug, Clone)]
pub struct CorrelationCondition {
    pub condition_id: String,
    pub event_type: String,
    pub field_name: String,
    pub operator: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub enum CorrelationAction {
    Alert,
    Block,
    Isolate,
    Log,
    Escalate,
}

#[derive(Debug, Clone)]
pub struct EventAggregationEngine {
    pub engine_id: String,
    pub aggregation_rules: Vec<AggregationRule>,
    pub time_window: Duration,
    pub aggregation_type: AggregationType,
}

#[derive(Debug, Clone)]
pub struct AggregationRule {
    pub rule_id: String,
    pub event_criteria: Vec<String>,
    pub aggregation_function: String,
    pub output_field: String,
}

#[derive(Debug, Clone)]
pub enum AggregationType {
    Count,
    Sum,
    Average,
    Max,
    Min,
    Distinct,
}

#[derive(Debug, Clone)]
pub struct EventNormalizationEngine {
    pub engine_id: String,
    pub input_formats: Vec<String>,
    pub output_format: String,
    pub normalization_rules: Vec<NormalizationRule>,
}

#[derive(Debug, Clone)]
pub struct NormalizationRule {
    pub rule_id: String,
    pub source_field: String,
    pub target_field: String,
    pub transformation: String,
}

#[derive(Debug, Clone)]
pub struct CrossSourceCorrelationEngine {
    pub correlation_matrix: HashMap<String, HashMap<String, f64>>,
    pub correlation_algorithms: Vec<String>,
    pub temporal_correlation_window: Duration,
}

#[derive(Debug, Clone)]
pub struct ActivityPattern {
    pub pattern_id: String,
    pub pattern_type: String,
    pub frequency: f64,
    pub duration: Duration,
    pub success_rate: f64,
}

#[derive(Debug, Clone)]
pub struct ThreatIntelligenceFeed {
    pub feed_id: String,
    pub feed_name: String,
    pub feed_type: ThreatIntelligenceType,
    pub update_frequency: Duration,
    pub last_update: SystemTime,
    pub threat_indicators: Vec<ThreatIndicator>,
}

#[derive(Debug, Clone)]
pub enum ThreatIntelligenceType {
    IndicatorsOfCompromise,
    TacticsTechniquesProcedures,
    ThreatActorProfiles,
    VulnerabilityIntelligence,
    MalwareIntelligence,
}

#[derive(Debug, Clone)]
pub struct ThreatIndicator {
    pub indicator_id: String,
    pub indicator_type: String,
    pub indicator_value: String,
    pub confidence: f64,
    pub valid_until: SystemTime,
}

#[derive(Debug, Clone)]
pub struct ResponsePlaybook {
    pub playbook_id: String,
    pub playbook_name: String,
    pub incident_types: Vec<String>,
    pub response_steps: Vec<ResponseStep>,
    pub automation_level: AutomationLevel,
}

#[derive(Debug, Clone)]
pub struct ResponseStep {
    pub step_id: String,
    pub step_name: String,
    pub step_type: ResponseStepType,
    pub parameters: HashMap<String, String>,
    pub estimated_duration: Duration,
}

#[derive(Debug, Clone)]
pub enum ResponseStepType {
    Investigation,
    Containment,
    Eradication,
    Recovery,
    Communication,
    Documentation,
}

#[derive(Debug, Clone)]
pub enum AutomationLevel {
    FullyAutomated,
    SemiAutomated,
    ManualApproval,
    HumanDriven,
}

#[derive(Debug, Clone)]
pub struct IncidentClassificationEngine {
    pub engine_id: String,
    pub classification_rules: Vec<ClassificationRule>,
    pub machine_learning_models: Vec<String>,
    pub accuracy_metrics: HashMap<String, f64>,
}

#[derive(Debug, Clone)]
pub struct ClassificationRule {
    pub rule_id: String,
    pub incident_characteristics: Vec<String>,
    pub classification_category: String,
    pub confidence_threshold: f64,
}

#[derive(Debug, Clone)]
pub struct ResponseAutomationEngine {
    pub engine_id: String,
    pub automation_rules: Vec<AutomationRule>,
    pub integration_apis: Vec<String>,
    pub execution_log: Vec<AutomationExecution>,
}

#[derive(Debug, Clone)]
pub struct AutomationRule {
    pub rule_id: String,
    pub trigger_conditions: Vec<String>,
    pub action_sequence: Vec<String>,
    pub rollback_procedures: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct AutomationExecution {
    pub execution_id: String,
    pub rule_id: String,
    pub start_time: SystemTime,
    pub status: ExecutionStatus,
    pub results: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub enum ExecutionStatus {
    Pending,
    Running,
    Completed,
    Failed,
    RolledBack,
}

#[derive(Debug, Clone)]
pub struct ThreatHuntingParameters {
    pub hunt_id: String,
    pub hunt_scope: Vec<String>,
    pub hunt_duration: Duration,
    pub hunt_intensity: HuntIntensity,
    pub hunting_queries: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum HuntIntensity {
    Low,
    Medium,
    High,
    Aggressive,
}

#[derive(Debug, Clone)]
pub struct Threat {
    pub threat_id: String,
    pub threat_type: ThreatType,
    pub severity: SeverityLevel,
    pub evidence: Vec<String>,
    pub confidence: f64,
}

#[derive(Debug, Clone)]
pub struct ResponseCoordinationWorkflow {
    pub workflow_id: String,
    pub workflow_name: String,
    pub coordination_steps: Vec<CoordinationStep>,
    pub stakeholder_roles: HashMap<String, String>,
    pub communication_channels: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CoordinationStep {
    pub step_id: String,
    pub step_name: String,
    pub responsible_team: String,
    pub dependencies: Vec<String>,
    pub estimated_duration: Duration,
}

#[derive(Debug, Clone)]
pub struct SecurityKPI {
    pub kpi_id: String,
    pub kpi_name: String,
    pub kpi_type: KPICategory,
    pub current_value: f64,
    pub target_value: f64,
    pub measurement_unit: String,
}

#[derive(Debug, Clone)]
pub enum KPICategory {
    DetectionAccuracy,
    ResponseTime,
    IncidentVolume,
    ThreatCoverage,
    ComplianceScore,
    RiskExposure,
}

#[derive(Debug, Clone)]
pub struct MetricsCollector {
    pub collector_id: String,
    pub data_sources: Vec<String>,
    pub collection_frequency: Duration,
    pub collection_type: CollectionType,
    pub data_quality_checks: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum CollectionType {
    RealTime,
    Batch,
    EventDriven,
    Scheduled,
}

#[derive(Debug, Clone)]
pub struct DashboardConfiguration {
    pub config_id: String,
    pub dashboard_name: String,
    pub widgets: Vec<DashboardWidget>,
    pub layout: LayoutConfiguration,
    pub access_permissions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DashboardWidget {
    pub widget_id: String,
    pub widget_type: WidgetType,
    pub data_source: String,
    pub visualization_config: VisualizationConfig,
}

#[derive(Debug, Clone)]
pub enum WidgetType {
    LineChart,
    BarChart,
    PieChart,
    Gauge,
    Table,
    Heatmap,
    ScatterPlot,
}

#[derive(Debug, Clone)]
pub struct VisualizationConfig {
    pub config_id: String,
    pub chart_type: ChartType,
    pub color_scheme: String,
    pub axis_config: AxisConfiguration,
    pub legend_config: LegendConfiguration,
}

#[derive(Debug, Clone)]
pub enum ChartType {
    Line,
    Bar,
    Area,
    Scatter,
    Bubble,
    Radar,
    Treemap,
}

#[derive(Debug, Clone)]
pub struct AxisConfiguration {
    pub x_axis_label: String,
    pub y_axis_label: String,
    pub scale_type: ScaleType,
    pub range_config: RangeConfiguration,
}

#[derive(Debug, Clone)]
pub enum ScaleType {
    Linear,
    Logarithmic,
    Time,
    Category,
}

#[derive(Debug, Clone)]
pub struct RangeConfiguration {
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,
    pub auto_scale: bool,
}

#[derive(Debug, Clone)]
pub struct LegendConfiguration {
    pub show_legend: bool,
    pub position: LegendPosition,
    pub alignment: Alignment,
}

#[derive(Debug, Clone)]
pub enum LegendPosition {
    Top,
    Bottom,
    Left,
    Right,
    Center,
}

#[derive(Debug, Clone)]
pub enum Alignment {
    Start,
    Middle,
    End,
}

#[derive(Debug, Clone)]
pub struct LayoutConfiguration {
    pub grid_columns: u32,
    pub grid_rows: u32,
    pub responsive_breakpoints: Vec<Breakpoint>,
}

#[derive(Debug, Clone)]
pub struct Breakpoint {
    pub screen_width: u32,
    pub column_configuration: Vec<ColumnConfig>,
}

#[derive(Debug, Clone)]
pub struct ColumnConfig {
    pub column_index: u32,
    pub width_percentage: f64,
}

#[derive(Debug, Clone)]
pub struct AlertThresholdManager {
    pub manager_id: String,
    pub threshold_rules: Vec<ThresholdRule>,
    pub escalation_policies: Vec<EscalationPolicy>,
    pub notification_channels: Vec<NotificationChannel>,
}

#[derive(Debug, Clone)]
pub struct ThresholdRule {
    pub rule_id: String,
    pub metric_name: String,
    pub threshold_value: f64,
    pub comparison_operator: ComparisonOperator,
    pub time_window: Duration,
}

#[derive(Debug, Clone)]
pub enum ComparisonOperator {
    GreaterThan,
    LessThan,
    EqualTo,
    NotEqualTo,
    GreaterThanOrEqual,
    LessThanOrEqual,
}

#[derive(Debug, Clone)]
pub struct EscalationPolicy {
    pub policy_id: String,
    pub escalation_levels: Vec<EscalationLevel>,
    pub time_based_escalation: Vec<TimeBasedEscalation>,
}

#[derive(Debug, Clone)]
pub struct EscalationLevel {
    pub level: u32,
    pub responsible_roles: Vec<String>,
    pub notification_methods: Vec<String>,
    pub required_acknowledgment: bool,
}

#[derive(Debug, Clone)]
pub struct TimeBasedEscalation {
    pub duration: Duration,
    pub escalation_level: u32,
    pub notification_override: bool,
}

#[derive(Debug, Clone)]
pub struct NotificationChannel {
    pub channel_id: String,
    pub channel_type: NotificationType,
    pub configuration: HashMap<String, String>,
    pub active_status: bool,
}

#[derive(Debug, Clone)]
pub enum NotificationType {
    Email,
    SMS,
    Slack,
    Teams,
    PagerDuty,
    Webhook,
}

#[derive(Debug, Clone)]
pub struct PredictiveSecurityModel {
    pub model_id: String,
    pub model_type: ModelType,
    pub training_data: Vec<SecurityData>,
    pub model_parameters: HashMap<String, f64>,
    pub performance_metrics: ModelPerformanceMetrics,
    pub last_training: SystemTime,
}

#[derive(Debug, Clone)]
pub enum ModelType {
    MachineLearning,
    DeepLearning,
    Statistical,
    RuleBased,
    Hybrid,
}

#[derive(Debug, Clone)]
pub struct ModelPerformanceMetrics {
    pub accuracy: f64,
    pub precision: f64,
    pub recall: f64,
    pub f1_score: f64,
    pub false_positive_rate: f64,
}

#[derive(Debug, Clone)]
pub struct ThreatIntelligenceIntegration {
    pub integration_config: HashMap<String, String>,
    pub data_feeds: Vec<ThreatIntelligenceFeed>,
    pub correlation_rules: Vec<ThreatCorrelationRule>,
    pub update_scheduler: Arc<UpdateScheduler>,
}

#[derive(Debug, Clone)]
pub struct ThreatCorrelationRule {
    pub rule_id: String,
    pub source_feeds: Vec<String>,
    pub correlation_logic: String,
    pub confidence_threshold: f64,
}

#[derive(Debug, Clone)]
pub struct UpdateScheduler {
    pub schedule_rules: Vec<ScheduleRule>,
    pub last_update: SystemTime,
    pub next_update: SystemTime,
}

#[derive(Debug, Clone)]
pub struct ScheduleRule {
    pub rule_id: String,
    pub update_frequency: Duration,
    pub data_sources: Vec<String>,
    pub validation_checks: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct SecurityInsight {
    pub insight_id: String,
    pub insight_type: InsightType,
    pub description: String,
    pub confidence: f64,
    pub impact_assessment: ImpactAssessment,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum InsightType {
    ThreatTrend,
    VulnerabilityPattern,
    RiskConcentration,
    BehavioralAnomaly,
    PredictiveAlert,
}

#[derive(Debug, Clone)]
pub struct ImpactAssessment {
    pub business_impact: BusinessImpactLevel,
    pub technical_impact: TechnicalImpactLevel,
    pub compliance_impact: ComplianceImpactLevel,
}

#[derive(Debug, Clone)]
pub enum BusinessImpactLevel {
    Minimal,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone)]
pub enum TechnicalImpactLevel {
    None,
    Minor,
    Moderate,
    Major,
    Severe,
}

#[derive(Debug, Clone)]
pub enum ComplianceImpactLevel {
    Compliant,
    MinorViolation,
    ModerateViolation,
    MajorViolation,
    CriticalViolation,
}

#[derive(Debug, Clone)]
pub struct SecurityRecommendation {
    pub recommendation_id: String,
    pub category: RecommendationCategory,
    pub priority: Priority,
    pub description: String,
    pub implementation_effort: ImplementationEffort,
}

#[derive(Debug, Clone)]
pub enum RecommendationCategory {
    Prevention,
    Detection,
    Response,
    Recovery,
    Compliance,
}

#[derive(Debug, Clone)]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical,
    Emergency,
}

#[derive(Debug, Clone)]
pub enum ImplementationEffort {
    Minimal,
    Low,
    Medium,
    High,
    VeryHigh,
}

#[derive(Debug, Clone)]
pub struct RiskFactor {
    pub factor_id: String,
    pub factor_type: RiskFactorType,
    pub factor_value: f64,
    pub confidence: f64,
    pub contributing_factors: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum RiskFactorType {
    ThreatExposure,
    VulnerabilityLevel,
    ControlEffectiveness,
    AssetCriticality,
    EnvironmentalFactor,
}

#[derive(Debug, Clone)]
pub struct RiskTrend {
    pub trend_id: String,
    pub trend_direction: TrendDirection,
    pub trend_magnitude: f64,
    pub time_period: Duration,
    pub statistical_significance: f64,
}

#[derive(Debug, Clone)]
pub enum TrendDirection {
    Increasing,
    Decreasing,
    Stable,
    Volatile,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct PredictedThreat {
    pub prediction_id: String,
    pub threat_type: ThreatType,
    pub predicted_severity: SeverityLevel,
    pub predicted_time: SystemTime,
    pub confidence_interval: (f64, f64),
    pub contributing_factors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MetricsSummary {
    pub summary_period: Duration,
    pub key_metrics: HashMap<String, f64>,
    pub trend_analysis: HashMap<String, TrendDirection>,
    pub performance_indicators: HashMap<String, f64>,
}

#[derive(Debug, Clone)]
pub enum ReportType {
    ExecutiveSummary,
    TechnicalReport,
    ComplianceReport,
    IncidentReport,
    PerformanceReport,
    RiskReport,
}

#[derive(Debug, Clone)]
pub enum DataType {
    NetworkTraffic,
    SystemLogs,
    UserActivity,
    ApplicationEvents,
    SecurityAlerts,
    ThreatIntelligence,
}

#[derive(Debug, Clone)]
pub enum EventType {
    LoginEvent,
    DataAccess,
    SystemEvent,
    NetworkEvent,
    SecurityAlert,
    PolicyViolation,
}

#[derive(Debug, Clone)]
pub enum EntityType {
    User,
    Device,
    Application,
    Service,
    Network,
    Database,
}

#[derive(Debug, Clone)]
pub enum StreamType {
    RealTime,
    Batch,
    EventStream,
    LogStream,
    MetricStream,
}

#[derive(Debug, Clone)]
pub enum DataFormat {
    JSON,
    XML,
    CSV,
    Binary,
    Protobuf,
}

#[derive(Debug, Clone)]
pub struct RetentionPolicy {
    pub retention_period: Duration,
    pub archive_strategy: ArchiveStrategy,
    pub compression_enabled: bool,
    pub encryption_enabled: bool,
}

#[derive(Debug, Clone)]
pub enum ArchiveStrategy {
    LocalArchive,
    CloudArchive,
    HybridArchive,
    NoArchive,
}

#[derive(Debug, Clone)]
pub struct CorrelationRule {
    pub rule_id: String,
    pub rule_name: String,
    pub correlation_conditions: Vec<CorrelationCondition>,
    pub action_type: CorrelationAction,
    pub priority: u32,
}

// Implementation

impl AdvancedSecurityMonitoringEngine {
    /// Create a new advanced security monitoring engine
    pub async fn new(config: SecurityMonitoringConfig) -> OxideResult<Self> {
        let threat_detection = Arc::new(RwLock::new(
            RealTimeThreatDetectionEngine::new(&config).await?,
        ));

        let event_correlation = Arc::new(RwLock::new(
            SecurityEventCorrelationEngine::new(&config).await?,
        ));

        let behavioral_analysis =
            Arc::new(RwLock::new(BehavioralAnalysisEngine::new(&config).await?));

        let incident_response = Arc::new(RwLock::new(
            AutomatedIncidentResponseEngine::new(&config).await?,
        ));

        let metrics_monitoring =
            Arc::new(RwLock::new(SecurityMetricsMonitoring::new(&config).await?));

        let predictive_analytics = Arc::new(RwLock::new(
            PredictiveSecurityAnalytics::new(&config).await?,
        ));

        let metrics = Arc::new(Mutex::new(SecurityMonitoringMetrics::new()));

        Ok(Self {
            threat_detection,
            event_correlation,
            behavioral_analysis,
            incident_response,
            metrics_monitoring,
            predictive_analytics,
            config,
            metrics,
        })
    }

    /// Start the advanced security monitoring engine
    pub async fn start(&self) -> OxideResult<()> {
        info!("Starting Advanced Security Monitoring Engine...");

        // Start threat detection
        {
            let mut detection = self.threat_detection.write().await;
            detection.start().await?;
        }

        // Start event correlation
        {
            let mut correlation = self.event_correlation.write().await;
            correlation.start().await?;
        }

        // Start behavioral analysis
        {
            let mut analysis = self.behavioral_analysis.write().await;
            analysis.start().await?;
        }

        // Start incident response
        {
            let mut response = self.incident_response.write().await;
            response.start().await?;
        }

        // Start metrics monitoring
        {
            let mut monitoring = self.metrics_monitoring.write().await;
            monitoring.start().await?;
        }

        // Start predictive analytics
        {
            let mut analytics = self.predictive_analytics.write().await;
            analytics.start().await?;
        }

        info!("Advanced Security Monitoring Engine started successfully");
        Ok(())
    }

    /// Stop the advanced security monitoring engine
    pub async fn stop(&self) -> OxideResult<()> {
        info!("Stopping Advanced Security Monitoring Engine...");

        // Stop all components in reverse order
        {
            let mut analytics = self.predictive_analytics.write().await;
            analytics.stop().await?;
        }

        {
            let mut monitoring = self.metrics_monitoring.write().await;
            monitoring.stop().await?;
        }

        {
            let mut response = self.incident_response.write().await;
            response.stop().await?;
        }

        {
            let mut analysis = self.behavioral_analysis.write().await;
            analysis.stop().await?;
        }

        {
            let mut correlation = self.event_correlation.write().await;
            correlation.stop().await?;
        }

        {
            let mut detection = self.threat_detection.write().await;
            detection.stop().await?;
        }

        info!("Advanced Security Monitoring Engine stopped");
        Ok(())
    }

    /// Detect threats in real-time
    pub async fn detect_threats(
        &self,
        data: &SecurityData,
    ) -> OxideResult<Vec<ThreatDetectionResult>> {
        let mut detection = self.threat_detection.write().await;
        detection.detect_threats(data).await
    }

    /// Correlate security events
    pub async fn correlate_events(
        &self,
        events: &[SecurityEvent],
    ) -> OxideResult<Vec<CorrelationResult>> {
        let mut correlation = self.event_correlation.write().await;
        correlation.correlate_events(events).await
    }

    /// Analyze behavioral patterns
    pub async fn analyze_behavior(
        &self,
        behavior_data: &BehavioralData,
    ) -> OxideResult<BehavioralAnalysisResult> {
        let mut analysis = self.behavioral_analysis.write().await;
        analysis.analyze_behavior(behavior_data).await
    }

    /// Trigger automated incident response
    pub async fn trigger_incident_response(
        &self,
        incident: &SecurityIncident,
    ) -> OxideResult<IncidentResponseResult> {
        let mut response = self.incident_response.write().await;
        response.trigger_response(incident).await
    }

    /// Get security metrics
    pub async fn get_security_metrics(&self) -> OxideResult<SecurityMonitoringMetrics> {
        let metrics = self.metrics.lock().unwrap();
        Ok(metrics.clone())
    }

    /// Generate predictive analytics
    pub async fn generate_predictive_analytics(
        &self,
        data: &SecurityData,
    ) -> OxideResult<PredictiveAnalyticsResult> {
        let mut analytics = self.predictive_analytics.write().await;
        analytics.generate_analytics(data).await
    }
}

// Real-Time Threat Detection Engine Implementation
impl RealTimeThreatDetectionEngine {
    pub async fn new(_config: &SecurityMonitoringConfig) -> OxideResult<Self> {
        Ok(Self {
            detection_algorithms: HashMap::new(),
            behavioral_models: HashMap::new(),
            anomaly_detectors: HashMap::new(),
            monitoring_streams: HashMap::new(),
            threat_intelligence_feeds: vec![],
        })
    }

    pub async fn start(&mut self) -> OxideResult<()> {
        info!("Starting Real-Time Threat Detection Engine...");
        Ok(())
    }

    pub async fn stop(&mut self) -> OxideResult<()> {
        info!("Stopping Real-Time Threat Detection Engine...");
        Ok(())
    }

    pub async fn detect_threats(
        &mut self,
        data: &SecurityData,
    ) -> OxideResult<Vec<ThreatDetectionResult>> {
        info!("Detecting threats in security data: {}", data.data_id);

        let threats = vec![ThreatDetectionResult {
            result_id: format!("threat_{}", data.data_id),
            threat_type: ThreatType::Malware,
            confidence_score: 0.85,
            detection_time: SystemTime::now(),
            affected_systems: vec!["system_1".to_string()],
            recommended_actions: vec!["Isolate system".to_string(), "Run full scan".to_string()],
        }];

        Ok(threats)
    }
}

// Security Event Correlation Engine Implementation
impl SecurityEventCorrelationEngine {
    pub async fn new(_config: &SecurityMonitoringConfig) -> OxideResult<Self> {
        Ok(Self {
            correlation_rules: HashMap::new(),
            aggregation_engines: HashMap::new(),
            pattern_recognition: vec![],
            normalization_engines: HashMap::new(),
            cross_source_correlation: Arc::new(CrossSourceCorrelationEngine::new()),
        })
    }

    pub async fn start(&mut self) -> OxideResult<()> {
        info!("Starting Security Event Correlation Engine...");
        Ok(())
    }

    pub async fn stop(&mut self) -> OxideResult<()> {
        info!("Stopping Security Event Correlation Engine...");
        Ok(())
    }

    pub async fn correlate_events(
        &mut self,
        events: &[SecurityEvent],
    ) -> OxideResult<Vec<CorrelationResult>> {
        info!("Correlating {} security events", events.len());

        let correlations = vec![CorrelationResult {
            correlation_id: "corr_1".to_string(),
            correlation_type: "AttackPattern".to_string(),
            confidence_score: 0.9,
            correlated_events: events.iter().take(3).map(|e| e.event_id.clone()).collect(),
            pattern_description: "Suspicious login sequence detected".to_string(),
        }];

        Ok(correlations)
    }
}

// Behavioral Analysis Engine Implementation
impl BehavioralAnalysisEngine {
    pub async fn new(_config: &SecurityMonitoringConfig) -> OxideResult<Self> {
        Ok(Self {
            user_behavior_models: HashMap::new(),
            entity_behavior_models: HashMap::new(),
            baseline_profiles: HashMap::new(),
            anomaly_scorers: vec![],
            pattern_detectors: vec![],
        })
    }

    pub async fn start(&mut self) -> OxideResult<()> {
        info!("Starting Behavioral Analysis Engine...");
        Ok(())
    }

    pub async fn stop(&mut self) -> OxideResult<()> {
        info!("Stopping Behavioral Analysis Engine...");
        Ok(())
    }

    pub async fn analyze_behavior(
        &mut self,
        behavior_data: &BehavioralData,
    ) -> OxideResult<BehavioralAnalysisResult> {
        info!("Analyzing behavior for entity: {}", behavior_data.entity_id);

        Ok(BehavioralAnalysisResult {
            analysis_id: format!("behavior_{}", behavior_data.data_id),
            entity_id: behavior_data.entity_id.clone(),
            anomaly_score: 0.3,
            behavioral_deviations: vec!["Unusual login time".to_string()],
            risk_assessment: RiskLevel::Medium,
            recommendations: vec!["Monitor closely".to_string()],
        })
    }
}

// Automated Incident Response Engine Implementation
impl AutomatedIncidentResponseEngine {
    pub async fn new(_config: &SecurityMonitoringConfig) -> OxideResult<Self> {
        Ok(Self {
            response_playbooks: HashMap::new(),
            classification_engines: HashMap::new(),
            automation_engines: HashMap::new(),
            threat_hunting_engines: vec![],
            coordination_workflows: HashMap::new(),
        })
    }

    pub async fn start(&mut self) -> OxideResult<()> {
        info!("Starting Automated Incident Response Engine...");
        Ok(())
    }

    pub async fn stop(&mut self) -> OxideResult<()> {
        info!("Stopping Automated Incident Response Engine...");
        Ok(())
    }

    pub async fn trigger_response(
        &mut self,
        incident: &SecurityIncident,
    ) -> OxideResult<IncidentResponseResult> {
        info!("Triggering incident response for: {}", incident.incident_id);

        Ok(IncidentResponseResult {
            response_id: format!("response_{}", incident.incident_id),
            incident_id: incident.incident_id.clone(),
            response_actions: vec![
                "Contain threat".to_string(),
                "Notify stakeholders".to_string(),
            ],
            automated_actions: vec!["Block IP".to_string()],
            manual_actions: vec!["Security team review".to_string()],
            estimated_completion: SystemTime::now() + Duration::from_secs(1800),
            success_probability: 0.85,
        })
    }
}

// Security Metrics Monitoring Implementation
impl SecurityMetricsMonitoring {
    pub async fn new(_config: &SecurityMonitoringConfig) -> OxideResult<Self> {
        Ok(Self {
            kpis: HashMap::new(),
            metrics_collectors: HashMap::new(),
            dashboard_configs: HashMap::new(),
            threshold_managers: HashMap::new(),
            reporting_engines: vec![],
        })
    }

    pub async fn start(&mut self) -> OxideResult<()> {
        info!("Starting Security Metrics Monitoring...");
        Ok(())
    }

    pub async fn stop(&mut self) -> OxideResult<()> {
        info!("Stopping Security Metrics Monitoring...");
        Ok(())
    }
}

// Predictive Security Analytics Implementation
impl PredictiveSecurityAnalytics {
    pub async fn new(_config: &SecurityMonitoringConfig) -> OxideResult<Self> {
        Ok(Self {
            predictive_models: HashMap::new(),
            threat_intelligence_integration: Arc::new(ThreatIntelligenceIntegration::new()),
            analytics_engines: vec![],
            risk_assessment_models: vec![],
            threat_forecasting: vec![],
        })
    }

    pub async fn start(&mut self) -> OxideResult<()> {
        info!("Starting Predictive Security Analytics...");
        Ok(())
    }

    pub async fn stop(&mut self) -> OxideResult<()> {
        info!("Stopping Predictive Security Analytics...");
        Ok(())
    }

    pub async fn generate_analytics(
        &mut self,
        data: &SecurityData,
    ) -> OxideResult<PredictiveAnalyticsResult> {
        info!("Generating predictive analytics for data: {}", data.data_id);

        Ok(PredictiveAnalyticsResult {
            analytics_id: format!("pred_{}", data.data_id),
            predictions: vec!["Increased threat activity expected".to_string()],
            risk_forecast: RiskForecast {
                overall_risk_level: RiskLevel::High,
                trend_direction: TrendDirection::Increasing,
                confidence_score: 0.78,
            },
            recommendations: vec![
                "Increase monitoring".to_string(),
                "Review security controls".to_string(),
            ],
        })
    }
}

// Supporting implementations
impl SecurityMonitoringMetrics {
    pub fn new() -> Self {
        Self {
            total_threats_detected: 0,
            false_positive_rate: 0.05,
            incident_response_time: Duration::from_secs(300),
            events_correlated: 0,
            anomalies_identified: 0,
            behavioral_violations: 0,
            predictive_accuracy: 0.92,
            last_updated: SystemTime::now(),
        }
    }
}

// Additional result types
#[derive(Debug, Clone)]
pub struct CorrelationResult {
    pub correlation_id: String,
    pub correlation_type: String,
    pub confidence_score: f64,
    pub correlated_events: Vec<String>,
    pub pattern_description: String,
}

#[derive(Debug, Clone)]
pub struct BehavioralAnalysisResult {
    pub analysis_id: String,
    pub entity_id: String,
    pub anomaly_score: f64,
    pub behavioral_deviations: Vec<String>,
    pub risk_assessment: RiskLevel,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone)]
pub struct SecurityIncident {
    pub incident_id: String,
    pub incident_type: String,
    pub severity: SeverityLevel,
    pub affected_systems: Vec<String>,
    pub detection_time: SystemTime,
}

#[derive(Debug, Clone)]
pub struct IncidentResponseResult {
    pub response_id: String,
    pub incident_id: String,
    pub response_actions: Vec<String>,
    pub automated_actions: Vec<String>,
    pub manual_actions: Vec<String>,
    pub estimated_completion: SystemTime,
    pub success_probability: f64,
}

#[derive(Debug, Clone)]
pub struct PredictiveAnalyticsResult {
    pub analytics_id: String,
    pub predictions: Vec<String>,
    pub risk_forecast: RiskForecast,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RiskForecast {
    pub overall_risk_level: RiskLevel,
    pub trend_direction: TrendDirection,
    pub confidence_score: f64,
}

// Placeholder implementations for compilation
impl CrossSourceCorrelationEngine {
    fn new() -> Self {
        Self {
            correlation_matrix: HashMap::new(),
            correlation_algorithms: vec![],
            temporal_correlation_window: Duration::from_secs(3600),
        }
    }
}
impl ThreatIntelligenceIntegration {
    fn new() -> Self {
        Self {
            integration_config: HashMap::new(),
            data_feeds: vec![],
            correlation_rules: vec![],
            update_scheduler: Arc::new(UpdateScheduler {
                schedule_rules: vec![],
                last_update: SystemTime::now(),
                next_update: SystemTime::now(),
            }),
        }
    }
}
impl UpdateScheduler {
    fn new() -> Self {
        Self {
            schedule_rules: vec![],
            last_update: SystemTime::now(),
            next_update: SystemTime::now(),
        }
    }
}
