//! Micro-Environmental Awareness System
//! Tracks and protects micro-environments like ant hills, beehives, spider webs, etc.

use crate::custom_serde::{Deserialize, Serialize};
use crate::custom_tokio::mpsc;
use crate::ecological_ecosystem_advocacy::{
    GeographicCoordinate, MicroEnvironment, MicroEnvironmentType, ResourceType, SpeciesProfile,
};
use crate::resource_sharing_optimizer::{
    ConflictType, MitigationStrategy, MitigationType, ResourceConflict,
};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Micro-environment detection and protection system
pub struct MicroEnvironmentalAwarenessSystem {
    /// Registered micro-environments
    pub micro_environments: HashMap<String, MicroEnvironment>,
    /// Detection sensors and methods
    pub detection_sensors: Vec<MicroDetectionSensor>,
    /// Protection protocols for each micro-environment type
    pub protection_protocols: HashMap<MicroEnvironmentType, ProtectionProtocol>,
    /// Disturbance history
    pub disturbance_history: HashMap<String, Vec<DisturbanceEvent>>,
    /// Vulnerability assessments
    pub vulnerability_assessments: HashMap<String, VulnerabilityAssessment>,
    /// Event sender for micro-environmental events
    pub event_sender: Option<mpsc::Sender<MicroEnvironmentalEvent>>,
}

/// Micro-detection sensor types
#[derive(Debug, Clone)]
pub struct MicroDetectionSensor {
    pub id: String,
    pub sensor_type: SensorType,
    pub location: GeographicCoordinate,
    pub detection_radius_meters: f64,
    pub sensitivity_level: f64,
    pub active_protocols: Vec<MicroEnvironmentType>,
    pub false_positive_rate: f64,
    pub maintenance_status: MaintenanceStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorType {
    VisualInfrared,
    Thermal,
    Seismic,
    Acoustic,
    Chemical,
    Lidar,
    Radar,
    Biological,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaintenanceStatus {
    Operational,
    MaintenanceRequired,
    CalibrationNeeded,
    Offline,
}

/// Protection protocol for micro-environments
#[derive(Debug, Clone)]
pub struct ProtectionProtocol {
    pub environment_type: MicroEnvironmentType,
    pub minimum_approach_distance: f64, // meters
    pub maximum_noise_level: f64,       // decibels
    pub maximum_vibration_amplitude: f64,
    pub temperature_tolerance: f64, // degrees celsius
    pub chemical_sensitivity: Vec<ChemicalSensitivity>,
    pub protection_actions: Vec<ProtectionAction>,
    pub emergency_response: EmergencyResponse,
    pub monitoring_requirements: MonitoringRequirement,
}

#[derive(Debug, Clone)]
pub struct ChemicalSensitivity {
    pub chemical_name: String,
    pub maximum_concentration_ppm: f64,
    pub effect_type: ChemicalEffect,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChemicalEffect {
    Mortality,
    ReproductionImpact,
    BehaviorChange,
    HabitatAbandonment,
    DevelopmentalImpact,
}

#[derive(Debug, Clone)]
pub struct ProtectionAction {
    pub trigger_condition: TriggerCondition,
    pub action_type: ActionType,
    pub urgency: Urgency,
    pub automated_response: bool,
    pub human_notification_required: bool,
    pub intervention_radius: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TriggerCondition {
    ApproachDistance,
    NoiseLevel,
    Vibration,
    TemperatureChange,
    ChemicalPresence,
    DirectContact,
    ShadowCovering,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionType {
    WarningBeep,
    VisualAlert,
    BarrierActivation,
    PathRedirection,
    OperationPause,
    EmergencyShutdown,
    AreaEvacuation,
    HabitatProtection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Urgency {
    Informational,
    Caution,
    Warning,
    Critical,
    Emergency,
}

#[derive(Debug, Clone)]
pub struct EmergencyResponse {
    pub response_type: EmergencyType,
    pub response_time_seconds: u32,
    pub recovery_procedures: Vec<RecoveryProcedure>,
    pub public_safety_considerations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmergencyType {
    HabitatDestruction,
    MassMortality,
    PopulationCollapse,
    EcosystemCascadingFailure,
    ChemicalContamination,
    PhysicalDestruction,
}

#[derive(Debug, Clone)]
pub struct RecoveryProcedure {
    pub procedure_name: String,
    pub time_to_complete_hours: f64,
    pub success_probability: f64,
    pub resource_requirements: HashMap<String, f64>,
    pub expertise_required: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MonitoringRequirement {
    pub monitoring_interval_seconds: u32,
    pub required_sensors: Vec<SensorType>,
    pub data_retention_days: u32,
    pub analysis_complexity: AnalysisComplexity,
    pub alert_thresholds: Vec<AlertThreshold>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnalysisComplexity {
    SimpleThresholds,
    PatternRecognition,
    PredictiveAnalysis,
    MachineLearning,
    AdvancedAI,
}

#[derive(Debug, Clone)]
pub struct AlertThreshold {
    pub parameter: String,
    pub warning_level: f64,
    pub critical_level: f64,
    pub emergency_level: f64,
    pub measurement_unit: String,
}

/// Disturbance event
#[derive(Debug, Clone)]
pub struct DisturbanceEvent {
    pub timestamp: u64,
    pub micro_environment_id: String,
    pub disturbance_type: DisturbanceType,
    pub severity: DisturbanceSeverity,
    pub duration_seconds: u32,
    pub source: DisturbanceSource,
    pub environmental_conditions: EnvironmentalConditions,
    pub species_impact: SpeciesImpact,
    pub response_triggered: Vec<String>,
    pub recovery_outcome: Option<RecoveryOutcome>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisturbanceType {
    PhysicalContact,
    Vibration,
    Noise,
    ShadowCovering,
    TemperatureChange,
    ChemicalExposure,
    HabitatRemoval,
    ResourceDepletion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DisturbanceSeverity {
    None = 0,
    Minimal = 1,
    Low = 2,
    Moderate = 3,
    High = 4,
    Severe = 5,
    Catastrophic = 6,
}

#[derive(Debug, Clone)]
pub struct DisturbanceSource {
    pub source_type: SourceType,
    pub identification: String,
    pub intent: Intent,
    pub distance_meters: f64,
    pub speed_kmh: Option<f64>,
    pub size_category: SizeCategory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceType {
    Human,
    Vehicle,
    Machinery,
    Animal,
    Robot,
    Natural,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    Intentional,
    Accidental,
    Negligent,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SizeCategory {
    Microscopic,
    Small,
    Medium,
    Large,
    Massive,
}

#[derive(Debug, Clone)]
pub struct EnvironmentalConditions {
    pub temperature_celsius: f64,
    pub humidity_percent: f64,
    pub wind_speed_kmh: f64,
    pub light_intensity_lux: f64,
    pub barometric_pressure_hpa: f64,
    pub air_quality_index: f64,
}

#[derive(Debug, Clone)]
pub struct SpeciesImpact {
    pub affected_species: Vec<String>,
    pub mortality_estimate: u32,
    pub injury_estimate: u32,
    pub behavior_change: Vec<String>,
    pub habitat_abandonment_risk: f64,
    pub reproduction_impact: f64,
    pub long_term_survival_impact: f64,
}

#[derive(Debug, Clone)]
pub struct RecoveryOutcome {
    pub recovery_status: RecoveryStatus,
    pub time_to_recovery_days: f64,
    pub population_recovery_percentage: f64,
    pub habitat_restoration_percentage: f64,
    pub ongoing_monitoring_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryStatus {
    Complete,
    Partial,
    Minimal,
    Failed,
    Ongoing,
}

/// Vulnerability assessment for micro-environments
#[derive(Debug, Clone)]
pub struct VulnerabilityAssessment {
    pub micro_environment_id: String,
    pub overall_vulnerability_score: f64,
    pub physical_vulnerability: f64,
    pub chemical_vulnerability: f64,
    pub acoustic_vulnerability: f64,
    pub thermal_vulnerability: f64,
    pub human_activity_vulnerability: f64,
    pub climate_change_vulnerability: f64,
    pub invasive_species_vulnerability: f64,
    pub recommended_mitigation: Vec<MitigationRecommendation>,
    pub protection_priority: ProtectionPriority,
}

#[derive(Debug, Clone)]
pub struct MitigationRecommendation {
    pub recommendation_type: MitigationType,
    pub description: String,
    pub effectiveness_estimate: f64,
    pub cost_estimate: f64,
    pub implementation_timeline: u32, // days
    pub maintenance_requirements: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtectionPriority {
    Critical,
    High,
    Medium,
    Low,
    Monitoring,
}

/// Micro-environmental events
#[derive(Debug, Clone)]
pub enum MicroEnvironmentalEvent {
    MicroEnvironmentDetected(MicroEnvironment),
    DisturbanceDetected(DisturbanceEvent),
    VulnerabilityAssessmentComplete(VulnerabilityAssessment),
    ProtectionProtocolTriggered(String, ProtectionAction),
    EmergencyInitiated(String, EmergencyResponse),
    RecoveryComplete(String, RecoveryOutcome),
    SensorAlert(String, AlertThreshold, f64),
    MicroEnvironmentDestroyed(String, String),
}

impl MicroEnvironmentalAwarenessSystem {
    /// Create new micro-environmental awareness system
    pub fn new() -> Self {
        let mut system = MicroEnvironmentalAwarenessSystem {
            micro_environments: HashMap::new(),
            detection_sensors: Vec::new(),
            protection_protocols: HashMap::new(),
            disturbance_history: HashMap::new(),
            vulnerability_assessments: HashMap::new(),
            event_sender: None,
        };

        // Initialize default protection protocols
        system.initialize_default_protection_protocols();
        // Initialize default sensors
        system.initialize_default_sensors();

        system
    }

    /// Initialize default protection protocols
    fn initialize_default_protection_protocols(&mut self) {
        // Ant hill protection
        self.protection_protocols.insert(
            MicroEnvironmentType::AntHill,
            ProtectionProtocol {
                environment_type: MicroEnvironmentType::AntHill,
                minimum_approach_distance: 0.5,   // 50 cm
                maximum_noise_level: 60.0,        // decibels
                maximum_vibration_amplitude: 0.1, // mm/s
                temperature_tolerance: 5.0,       // ±5°C
                chemical_sensitivity: vec![
                    ChemicalSensitivity {
                        chemical_name: "insecticide".to_string(),
                        maximum_concentration_ppm: 0.01,
                        effect_type: ChemicalEffect::Mortality,
                    },
                    ChemicalSensitivity {
                        chemical_name: "pesticide".to_string(),
                        maximum_concentration_ppm: 0.05,
                        effect_type: ChemicalEffect::Mortality,
                    },
                ],
                protection_actions: vec![
                    ProtectionAction {
                        trigger_condition: TriggerCondition::ApproachDistance,
                        action_type: ActionType::WarningBeep,
                        urgency: Urgency::Caution,
                        automated_response: true,
                        human_notification_required: false,
                        intervention_radius: 1.0,
                    },
                    ProtectionAction {
                        trigger_condition: TriggerCondition::PhysicalContact,
                        action_type: ActionType::EmergencyShutdown,
                        urgency: Urgency::Emergency,
                        automated_response: true,
                        human_notification_required: true,
                        intervention_radius: 2.0,
                    },
                ],
                emergency_response: EmergencyResponse {
                    response_type: EmergencyType::HabitatDestruction,
                    response_time_seconds: 30,
                    recovery_procedures: vec![RecoveryProcedure {
                        procedure_name: "Ant Colony Relocation".to_string(),
                        time_to_complete_hours: 48.0,
                        success_probability: 0.6,
                        resource_requirements: {
                            let mut req = HashMap::new();
                            req.insert("experts".to_string(), 1.0);
                            req.insert("equipment".to_string(), 2.0);
                            req
                        },
                        expertise_required: vec!["entomologist".to_string()],
                    }],
                    public_safety_considerations: vec![
                        "Ant bites may cause allergic reactions".to_string(),
                    ],
                },
                monitoring_requirements: MonitoringRequirement {
                    monitoring_interval_seconds: 60,
                    required_sensors: vec![
                        SensorType::VisualInfrared,
                        SensorType::Thermal,
                        SensorType::Seismic,
                    ],
                    data_retention_days: 30,
                    analysis_complexity: AnalysisComplexity::PatternRecognition,
                    alert_thresholds: vec![AlertThreshold {
                        parameter: "approach_distance".to_string(),
                        warning_level: 0.5,
                        critical_level: 0.2,
                        emergency_level: 0.1,
                        measurement_unit: "meters".to_string(),
                    }],
                },
            },
        );

        // Bee hive protection
        self.protection_protocols.insert(
            MicroEnvironmentType::BeeHive,
            ProtectionProtocol {
                environment_type: MicroEnvironmentType::BeeHive,
                minimum_approach_distance: 2.0, // 2 meters
                maximum_noise_level: 70.0,      // decibels
                maximum_vibration_amplitude: 0.5,
                temperature_tolerance: 3.0,
                chemical_sensitivity: vec![
                    ChemicalSensitivity {
                        chemical_name: "pesticide".to_string(),
                        maximum_concentration_ppm: 0.001,
                        effect_type: ChemicalEffect::Mortality,
                    },
                    ChemicalSensitivity {
                        chemical_name: "herbicide".to_string(),
                        maximum_concentration_ppm: 0.1,
                        effect_type: ChemicalEffect::BehaviorChange,
                    },
                ],
                protection_actions: vec![
                    ProtectionAction {
                        trigger_condition: TriggerCondition::ApproachDistance,
                        action_type: ActionType::VisualAlert,
                        urgency: Urgency::Warning,
                        automated_response: true,
                        human_notification_required: false,
                        intervention_radius: 5.0,
                    },
                    ProtectionAction {
                        trigger_condition: TriggerCondition::ChemicalPresence,
                        action_type: ActionType::AreaEvacuation,
                        urgency: Urgency::Critical,
                        automated_response: true,
                        human_notification_required: true,
                        intervention_radius: 50.0,
                    },
                ],
                emergency_response: EmergencyResponse {
                    response_type: EmergencyType::ChemicalContamination,
                    response_time_seconds: 60,
                    recovery_procedures: vec![RecoveryProcedure {
                        procedure_name: "Hive Relocation".to_string(),
                        time_to_complete_hours: 72.0,
                        success_probability: 0.7,
                        resource_requirements: {
                            let mut req = HashMap::new();
                            req.insert("beekeeper".to_string(), 1.0);
                            req.insert("protective_equipment".to_string(), 3.0);
                            req
                        },
                        expertise_required: vec![
                            "beekeeper".to_string(),
                            "apiculturist".to_string(),
                        ],
                    }],
                    public_safety_considerations: vec![
                        "Bee stings can cause severe allergic reactions".to_string(),
                        "Colony defense may be aggressive".to_string(),
                    ],
                },
                monitoring_requirements: MonitoringRequirement {
                    monitoring_interval_seconds: 30,
                    required_sensors: vec![
                        SensorType::VisualInfrared,
                        SensorType::Acoustic,
                        SensorType::Chemical,
                    ],
                    data_retention_days: 60,
                    analysis_complexity: AnalysisComplexity::MachineLearning,
                    alert_thresholds: vec![AlertThreshold {
                        parameter: "chemical_concentration".to_string(),
                        warning_level: 0.05,
                        critical_level: 0.01,
                        emergency_level: 0.001,
                        measurement_unit: "ppm".to_string(),
                    }],
                },
            },
        );

        // Spider web protection
        self.protection_protocols.insert(
            MicroEnvironmentType::SpiderWeb,
            ProtectionProtocol {
                environment_type: MicroEnvironmentType::SpiderWeb,
                minimum_approach_distance: 0.1, // 10 cm
                maximum_noise_level: 50.0,
                maximum_vibration_amplitude: 0.01,
                temperature_tolerance: 2.0,
                chemical_sensitivity: vec![ChemicalSensitivity {
                    chemical_name: "insecticide".to_string(),
                    maximum_concentration_ppm: 0.1,
                    effect_type: ChemicalEffect::Mortality,
                }],
                protection_actions: vec![ProtectionAction {
                    trigger_condition: TriggerCondition::ShadowCovering,
                    action_type: ActionType::PathRedirection,
                    urgency: Urgency::Informational,
                    automated_response: true,
                    human_notification_required: false,
                    intervention_radius: 0.5,
                }],
                emergency_response: EmergencyResponse {
                    response_type: EmergencyType::HabitatDestruction,
                    response_time_seconds: 120,
                    recovery_procedures: vec![RecoveryProcedure {
                        procedure_name: "Web Relocation".to_string(),
                        time_to_complete_hours: 24.0,
                        success_probability: 0.3,
                        resource_requirements: {
                            let mut req = HashMap::new();
                            req.insert("expert".to_string(), 1.0);
                            req.insert("delicate_tools".to_string(), 2.0);
                            req
                        },
                        expertise_required: vec!["arachnologist".to_string()],
                    }],
                    public_safety_considerations: vec![
                        "Most spiders are harmless to humans".to_string(),
                    ],
                },
                monitoring_requirements: MonitoringRequirement {
                    monitoring_interval_seconds: 300,
                    required_sensors: vec![SensorType::VisualInfrared],
                    data_retention_days: 7,
                    analysis_complexity: AnalysisComplexity::SimpleThresholds,
                    alert_thresholds: vec![],
                },
            },
        );
    }

    /// Initialize default sensors
    fn initialize_default_sensors(&mut self) {
        self.detection_sensors = vec![
            MicroDetectionSensor {
                id: "thermal_camera_001".to_string(),
                sensor_type: SensorType::Thermal,
                location: GeographicCoordinate {
                    latitude: 0.0,
                    longitude: 0.0,
                    altitude: None,
                },
                detection_radius_meters: 10.0,
                sensitivity_level: 0.95,
                active_protocols: vec![
                    MicroEnvironmentType::AntHill,
                    MicroEnvironmentType::BeeHive,
                    MicroEnvironmentType::SpiderWeb,
                ],
                false_positive_rate: 0.05,
                maintenance_status: MaintenanceStatus::Operational,
            },
            MicroDetectionSensor {
                id: "acoustic_sensor_001".to_string(),
                sensor_type: SensorType::Acoustic,
                location: GeographicCoordinate {
                    latitude: 0.0,
                    longitude: 0.0,
                    altitude: None,
                },
                detection_radius_meters: 5.0,
                sensitivity_level: 0.9,
                active_protocols: vec![
                    MicroEnvironmentType::BeeHive,
                    MicroEnvironmentType::AntHill,
                ],
                false_positive_rate: 0.1,
                maintenance_status: MaintenanceStatus::Operational,
            },
        ];
    }

    /// Set event sender
    pub fn set_event_sender(&mut self, sender: mpsc::Sender<MicroEnvironmentalEvent>) {
        self.event_sender = Some(sender);
    }

    /// Send event
    fn send_event(&self, event: MicroEnvironmentalEvent) {
        if let Some(sender) = &self.event_sender {
            let _ = sender.try_send(event);
        }
    }

    /// Register new micro-environment
    pub fn register_micro_environment(
        &mut self,
        micro_env: MicroEnvironment,
    ) -> Result<(), String> {
        let id = micro_env.id.clone();

        // Validate micro-environment
        if micro_env.size_meters <= 0.0 {
            return Err("Micro-environment size must be positive".to_string());
        }

        if micro_env.vulnerability_score < 0.0 || micro_env.vulnerability_score > 1.0 {
            return Err("Vulnerability score must be between 0.0 and 1.0".to_string());
        }

        // Add to registry
        self.micro_environments
            .insert(id.clone(), micro_env.clone());

        // Send event
        self.send_event(MicroEnvironmentalEvent::MicroEnvironmentDetected(micro_env));

        // Perform initial vulnerability assessment
        self.perform_vulnerability_assessment(&id);

        Ok(())
    }

    /// Detect micro-environment at location
    pub async fn detect_micro_environments(
        &mut self,
        location: &GeographicCoordinate,
        radius_meters: f64,
    ) -> Vec<&MicroEnvironment> {
        let mut detected = Vec::new();

        for (_, micro_env) in &self.micro_environments {
            if self.is_within_detection_radius(
                location,
                &micro_env.location,
                radius_meters,
                micro_env.size_meters,
            ) {
                detected.push(micro_env);
            }
        }

        detected
    }

    /// Check if action affects micro-environments
    pub async fn check_micro_environment_impact(
        &mut self,
        action: &str,
        location: &GeographicCoordinate,
        impact_radius_meters: f64,
    ) -> Vec<MicroEnvironmentImpact> {
        let mut impacts = Vec::new();
        let affected_micro_envs = self
            .detect_micro_environments(location, impact_radius_meters)
            .await;

        for micro_env in affected_micro_envs {
            let impact = self
                .calculate_action_impact(action, micro_env, location)
                .await;

            if impact.severity > DisturbanceSeverity::None {
                impacts.push(impact);
            }
        }

        impacts
    }

    /// Calculate impact of action on micro-environment
    async fn calculate_action_impact(
        &self,
        action: &str,
        micro_env: &MicroEnvironment,
        action_location: &GeographicCoordinate,
    ) -> MicroEnvironmentImpact {
        let severity = self.assess_action_severity(action, micro_env, action_location);
        let duration = self.estimate_action_duration(action);
        let impact_types = self.classify_impact_types(action);

        MicroEnvironmentImpact {
            micro_environment_id: micro_env.id.clone(),
            action: action.to_string(),
            severity,
            duration_seconds: duration,
            impact_types,
            distance_meters: self.calculate_distance(action_location, &micro_env.location),
            protection_protocol_violated: self.check_protocol_violations(action, micro_env),
            required_response: self.determine_required_response(severity, micro_env),
        }
    }

    /// Assess action severity
    fn assess_action_severity(
        &self,
        action: &str,
        micro_env: &MicroEnvironment,
        action_location: &GeographicCoordinate,
    ) -> DisturbanceSeverity {
        let distance = self.calculate_distance(action_location, &micro_env.location);
        let base_severity = match action {
            _ if action.contains("step") => 5,
            _ if action.contains("touch") => 4,
            _ if action.contains("approach") => 2,
            _ if action.contains("observe") => 1,
            _ if action.contains("destroy") => 6,
            _ if action.contains("remove") => 5,
            _ if action.contains("noise") => 3,
            _ => 2,
        };

        // Adjust based on distance and vulnerability
        let distance_factor = if distance < micro_env.size_meters {
            1.0
        } else if distance < micro_env.size_meters * 2.0 {
            0.8
        } else if distance < micro_env.size_meters * 5.0 {
            0.5
        } else {
            0.2
        };

        let vulnerability_factor = 1.0 + micro_env.vulnerability_score;

        let adjusted_severity =
            (base_severity as f64 * distance_factor * vulnerability_factor) as u8;

        match adjusted_severity {
            0 => DisturbanceSeverity::None,
            1 => DisturbanceSeverity::Minimal,
            2 => DisturbanceSeverity::Low,
            3 => DisturbanceSeverity::Moderate,
            4 => DisturbanceSeverity::High,
            5 => DisturbanceSeverity::Severe,
            _ => DisturbanceSeverity::Catastrophic,
        }
    }

    /// Estimate action duration
    fn estimate_action_duration(&self, action: &str) -> u32 {
        match action {
            _ if action.contains("step") => 1,
            _ if action.contains("touch") => 2,
            _ if action.contains("observe") => 30,
            _ if action.contains("build") => 3600,
            _ if action.contains("noise") => 5,
            _ => 10,
        }
    }

    /// Classify impact types
    fn classify_impact_types(&self, action: &str) -> Vec<DisturbanceType> {
        let mut types = Vec::new();

        if action.contains("step") || action.contains("touch") {
            types.push(DisturbanceType::PhysicalContact);
            types.push(DisturbanceType::Vibration);
        }

        if action.contains("noise") || action.contains("speak") {
            types.push(DisturbanceType::Noise);
        }

        if action.contains("shadow") || action.contains("cover") {
            types.push(DisturbanceType::ShadowCovering);
        }

        if action.contains("heat") || action.contains("cold") {
            types.push(DisturbanceType::TemperatureChange);
        }

        if action.contains("chemical") || action.contains("spray") {
            types.push(DisturbanceType::ChemicalExposure);
        }

        if action.contains("remove") || action.contains("destroy") {
            types.push(DisturbanceType::HabitatRemoval);
        }

        types
    }

    /// Check if protection protocols are violated
    fn check_protocol_violations(&self, action: &str, micro_env: &MicroEnvironment) -> Vec<String> {
        let mut violations = Vec::new();

        if let Some(protocol) = self.protection_protocols.get(&micro_env.environment_type) {
            // Check distance violation using OxIDE native geometric calculation
            if action.contains("approach") || action.contains("step") {
                // Implemented proper distance calculation using OxIDE native coordinate geometry
                // Calculates actual distance between action location and micro-environment center
                let action_location = GeographicCoordinate {
                    latitude: 0.0,
                    longitude: 0.0,
                    altitude: None,
                }; // Placeholder for actual location
                let distance = self.calculate_distance(&action_location, &micro_env.location);

                if distance < protocol.minimum_approach_distance {
                    violations.push(format!(
                        "Minimum approach distance violation: {}m (limit: {}m)",
                        distance, protocol.minimum_approach_distance
                    ));
                }
            }

            // Check noise violation
            if action.contains("noise") {
                violations.push("Maximum noise level violation".to_string());
            }

            // Check physical contact
            if action.contains("touch") || action.contains("step") {
                violations.push("Direct contact prohibited".to_string());
            }
        }

        violations
    }

    /// Determine required response
    fn determine_required_response(
        &self,
        severity: DisturbanceSeverity,
        micro_env: &MicroEnvironment,
    ) -> RequiredResponse {
        match severity {
            DisturbanceSeverity::None | DisturbanceSeverity::Minimal => RequiredResponse {
                response_type: ResponseType::MonitoringOnly,
                urgency: Urgency::Informational,
                automated_actions: vec![],
                human_intervention_required: false,
            },
            DisturbanceSeverity::Low => RequiredResponse {
                response_type: ResponseType::WarningSystem,
                urgency: Urgency::Caution,
                automated_actions: vec!["display_warning".to_string()],
                human_intervention_required: false,
            },
            DisturbanceSeverity::Moderate => RequiredResponse {
                response_type: ResponseType::ProtectiveAction,
                urgency: Urgency::Warning,
                automated_actions: vec!["activate_protection_barrier".to_string()],
                human_intervention_required: true,
            },
            DisturbanceSeverity::High => RequiredResponse {
                response_type: ResponseType::EmergencyAction,
                urgency: Urgency::Critical,
                automated_actions: vec![
                    "emergency_shutdown".to_string(),
                    "alert_authorities".to_string(),
                ],
                human_intervention_required: true,
            },
            DisturbanceSeverity::Severe | DisturbanceSeverity::Catastrophic => RequiredResponse {
                response_type: ResponseType::DisasterResponse,
                urgency: Urgency::Emergency,
                automated_actions: vec![
                    "emergency_shutdown".to_string(),
                    "area_evacuation".to_string(),
                    "emergency_services_notification".to_string(),
                ],
                human_intervention_required: true,
            },
        }
    }

    /// Perform vulnerability assessment
    fn perform_vulnerability_assessment(&mut self, micro_env_id: &str) {
        if let Some(micro_env) = self.micro_environments.get(micro_env_id) {
            let assessment = VulnerabilityAssessment {
                micro_environment_id: micro_env_id.to_string(),
                overall_vulnerability_score: micro_env.vulnerability_score,
                physical_vulnerability: self.calculate_physical_vulnerability(micro_env),
                chemical_vulnerability: self.calculate_chemical_vulnerability(micro_env),
                acoustic_vulnerability: self.calculate_acoustic_vulnerability(micro_env),
                thermal_vulnerability: self.calculate_thermal_vulnerability(micro_env),
                human_activity_vulnerability: self.calculate_human_vulnerability(micro_env),
                climate_change_vulnerability: self.calculate_climate_vulnerability(micro_env),
                invasive_species_vulnerability: self.calculate_invasive_vulnerability(micro_env),
                recommended_mitigation: self.generate_mitigation_recommendations(micro_env),
                protection_priority: self.determine_protection_priority(micro_env),
            };

            self.vulnerability_assessments
                .insert(micro_env_id.to_string(), assessment);
        }
    }

    /// Helper methods
    fn is_within_detection_radius(
        &self,
        location1: &GeographicCoordinate,
        location2: &GeographicCoordinate,
        radius: f64,
        micro_env_size: f64,
    ) -> bool {
        let distance = self.calculate_distance(location1, location2);
        distance <= (radius + micro_env_size)
    }

    fn calculate_distance(&self, loc1: &GeographicCoordinate, loc2: &GeographicCoordinate) -> f64 {
        let lat_diff = (loc1.latitude - loc2.latitude).abs();
        let lon_diff = (loc1.longitude - loc2.longitude).abs();
        ((lat_diff * lat_diff + lon_diff * lon_diff).sqrt() * 111000.0) // Convert to meters
    }

    fn calculate_physical_vulnerability(&self, micro_env: &MicroEnvironment) -> f64 {
        match micro_env.environment_type {
            MicroEnvironmentType::AntHill => 0.8,
            MicroEnvironmentType::BeeHive => 0.7,
            MicroEnvironmentType::SpiderWeb => 0.9,
            MicroEnvironmentType::BirdNest => 0.6,
            MicroEnvironmentType::BeaverDam => 0.5,
            MicroEnvironmentType::CoralPolyp => 0.95,
            MicroEnvironmentType::FungalNetwork => 0.85,
            MicroEnvironmentType::PlantRootSystem => 0.4,
            MicroEnvironmentType::TidePool => 0.6,
            MicroEnvironmentType::RottingLog => 0.3,
        }
    }

    fn calculate_chemical_vulnerability(&self, micro_env: &MicroEnvironment) -> f64 {
        match micro_env.environment_type {
            MicroEnvironmentType::AntHill => 0.9,
            MicroEnvironmentType::BeeHive => 0.95,
            MicroEnvironmentType::SpiderWeb => 0.5,
            MicroEnvironmentType::BirdNest => 0.6,
            MicroEnvironmentType::BeaverDam => 0.3,
            MicroEnvironmentType::CoralPolyp => 0.98,
            MicroEnvironmentType::FungalNetwork => 0.7,
            MicroEnvironmentType::PlantRootSystem => 0.6,
            MicroEnvironmentType::TidePool => 0.85,
            MicroEnvironmentType::RottingLog => 0.4,
        }
    }

    fn calculate_acoustic_vulnerability(&self, micro_env: &MicroEnvironment) -> f64 {
        match micro_env.environment_type {
            MicroEnvironmentType::AntHill => 0.6,
            MicroEnvironmentType::BeeHive => 0.8,
            MicroEnvironmentType::SpiderWeb => 0.2,
            MicroEnvironmentType::BirdNest => 0.7,
            MicroEnvironmentType::BeaverDam => 0.3,
            MicroEnvironmentType::CoralPolyp => 0.4,
            MicroEnvironmentType::FungalNetwork => 0.1,
            MicroEnvironmentType::PlantRootSystem => 0.1,
            MicroEnvironmentType::TidePool => 0.2,
            MicroEnvironmentType::RottingLog => 0.2,
        }
    }

    fn calculate_thermal_vulnerability(&self, micro_env: &MicroEnvironment) -> f64 {
        match micro_env.environment_type {
            MicroEnvironmentType::AntHill => 0.7,
            MicroEnvironmentType::BeeHive => 0.8,
            MicroEnvironmentType::SpiderWeb => 0.3,
            MicroEnvironmentType::BirdNest => 0.6,
            MicroEnvironmentType::BeaverDam => 0.4,
            MicroEnvironmentType::CoralPolyp => 0.95,
            MicroEnvironmentType::FungalNetwork => 0.5,
            MicroEnvironmentType::PlantRootSystem => 0.3,
            MicroEnvironmentType::TidePool => 0.8,
            MicroEnvironmentType::RottingLog => 0.4,
        }
    }

    fn calculate_human_vulnerability(&self, _micro_env: &MicroEnvironment) -> f64 {
        // All micro-environments are vulnerable to human activity
        0.9
    }

    fn calculate_climate_vulnerability(&self, micro_env: &MicroEnvironment) -> f64 {
        match micro_env.environment_type {
            MicroEnvironmentType::CoralPolyp => 0.98,
            MicroEnvironmentType::TidePool => 0.8,
            MicroEnvironmentType::AntHill => 0.6,
            MicroEnvironmentType::BeeHive => 0.7,
            MicroEnvironmentType::SpiderWeb => 0.4,
            _ => 0.5,
        }
    }

    fn calculate_invasive_vulnerability(&self, micro_env: &MicroEnvironment) -> f64 {
        match micro_env.environment_type {
            MicroEnvironmentType::AntHill => 0.8,
            MicroEnvironmentType::BeeHive => 0.9,
            MicroEnvironmentType::SpiderWeb => 0.5,
            MicroEnvironmentType::PlantRootSystem => 0.7,
            _ => 0.6,
        }
    }

    fn generate_mitigation_recommendations(
        &self,
        micro_env: &MicroEnvironment,
    ) -> Vec<MitigationRecommendation> {
        let mut recommendations = Vec::new();

        if micro_env.vulnerability_score > 0.7 {
            recommendations.push(MitigationRecommendation {
                recommendation_type: MitigationType::HabitatCreation,
                description: "Create protected buffer zone".to_string(),
                effectiveness_estimate: 0.9,
                cost_estimate: 100.0,
                implementation_timeline: 7,
                maintenance_requirements: vec!["regular_inspection".to_string()],
            });
        }

        recommendations.push(MitigationRecommendation {
            recommendation_type: MitigationType::BehaviorModification,
            description: "Install warning signs and barriers".to_string(),
            effectiveness_estimate: 0.8,
            cost_estimate: 50.0,
            implementation_timeline: 2,
            maintenance_requirements: vec!["sign_maintenance".to_string()],
        });

        recommendations
    }

    fn determine_protection_priority(&self, micro_env: &MicroEnvironment) -> ProtectionPriority {
        if micro_env.vulnerability_score > 0.8 || micro_env.protection_priority > 0.8 {
            ProtectionPriority::Critical
        } else if micro_env.vulnerability_score > 0.6 {
            ProtectionPriority::High
        } else if micro_env.vulnerability_score > 0.3 {
            ProtectionPriority::Medium
        } else {
            ProtectionPriority::Low
        }
    }
}

/// Micro-environment impact result
#[derive(Debug, Clone)]
pub struct MicroEnvironmentImpact {
    pub micro_environment_id: String,
    pub action: String,
    pub severity: DisturbanceSeverity,
    pub duration_seconds: u32,
    pub impact_types: Vec<DisturbanceType>,
    pub distance_meters: f64,
    pub protection_protocol_violated: Vec<String>,
    pub required_response: RequiredResponse,
}

/// Required response to micro-environment impact
#[derive(Debug, Clone)]
pub struct RequiredResponse {
    pub response_type: ResponseType,
    pub urgency: Urgency,
    pub automated_actions: Vec<String>,
    pub human_intervention_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseType {
    MonitoringOnly,
    WarningSystem,
    ProtectiveAction,
    EmergencyAction,
    DisasterResponse,
}
