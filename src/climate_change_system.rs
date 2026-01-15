//! Climate Change Impact Modeling and Adaptation System
//! Predictive climate impact modeling with ecosystem adaptation strategies

use crate::custom_serde::{Deserialize, Serialize};
use crate::ecological_ecosystem_advocacy::{
    SpeciesProfile, GeographicCoordinate, EcologicalRole, ConservationStatus,
    SeasonalPattern, MigrationPattern
};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::custom_tokio::mpsc;

/// Climate change impact modeling and adaptation system
pub struct ClimateChangeSystem {
    /// Climate models and projections
    pub climate_models: Vec<ClimateModel>,
    /// Impact assessment algorithms
    pub impact_algorithms: Vec<ImpactAlgorithm>,
    /// Adaptation strategies
    pub adaptation_strategies: HashMap<String, AdaptationStrategy>,
    /// Current climate state
    pub current_climate_state: ClimateState,
    /// Historical climate data
    pub climate_history: Vec<ClimateSnapshot>,
    /// Species vulnerability assessments
    pub species_vulnerability: HashMap<String, SpeciesVulnerability>,
    /// Ecosystem resilience metrics
    pub ecosystem_resilience: HashMap<String, ResilienceMetrics>,
    /// Predictive scenarios
    pub future_scenarios: Vec<ClimateScenario>,
    /// Event sender for climate events
    pub event_sender: Option<mpsc::Sender<ClimateEvent>>,
}

/// Climate model for projections
#[derive(Debug, Clone)]
pub struct ClimateModel {
    pub model_name: String,
    pub model_type: ClimateModelType,
    pub spatial_resolution_km: f64,
    pub temporal_resolution_hours: u32,
    pub projection_years: u32,
    pub confidence_interval: f64,
    pub accuracy_score: f64,
    pub ensemble_members: Vec<String>,
    pub last_calibration: u64,
    pub variables_predicted: Vec<ClimateVariable>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClimateModelType {
    GeneralCirculationModel,
    RegionalClimateModel,
    StatisticalDownscaling,
    MachineLearning,
    HybridEnsemble,
    ExtremeEventModel,
    PaleoclimateReconstruction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClimateVariable {
    Temperature,
    Precipitation,
    Humidity,
    WindSpeed,
    SeaLevel,
    SeaSurfaceTemperature,
    OceanAcidification,
    IceCover,
    SnowPack,
    SoilMoisture,
    ExtremeHeatDays,
    DroughtIndex,
    WildfireRisk,
}

/// Impact assessment algorithms
#[derive(Debug, Clone)]
pub struct ImpactAlgorithm {
    pub algorithm_name: String,
    pub impact_type: ImpactType,
    pub methodology: Methodology,
    pub data_requirements: Vec<ClimateVariable>,
    pub output_metrics: Vec<ImpactMetric>,
    pub spatial_scale: SpatialScale,
    pub temporal_scale: TemporalScale,
    pub uncertainty_range: (f64, f64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImpactType {
    SpeciesRangeShift,
    PhenologyChange,
    ExtinctionRisk,
    HabitatSuitability,
    MigrationTimingChange,
    ReproductiveSuccess,
    FoodWebDisruption,
    EcosystemServiceLoss,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Methodology {
    SpeciesDistributionModel,
    ProcessBasedModel,
    StatisticalCorrelation,
    MachineLearningPrediction,
    ExpertElicitation,
    ThresholdAnalysis,
    RiskAssessmentFramework,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpatialScale {
    Local,      // < 10 km
    Regional,    // 10-1000 km
    Continental, // 1000-10000 km
    Global,      // > 10000 km
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemporalScale {
    Daily,
    Weekly,
    Monthly,
    Seasonal,
    Annual,
    Decadal,
}

#[derive(Debug, Clone)]
pub struct ImpactMetric {
    pub metric_name: String,
    pub unit: String,
    pub threshold_value: f64,
    pub category: MetricCategory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetricCategory {
    Biodiversity,
    EcosystemFunction,
    HumanWellbeing,
    EconomicValue,
    CulturalSignificance,
    ConservationPriority,
}

/// Adaptation strategies
#[derive(Debug, Clone)]
pub struct AdaptationStrategy {
    pub strategy_id: String,
    pub strategy_name: String,
    pub strategy_type: AdaptationType,
    pub target_scale: SpatialScale,
    pub implementation_timeline_years: u32,
    pub cost_estimate: f64,
    pub effectiveness_score: f64,
    pub co_benefits: Vec<String>,
    pub potential_maladaptations: Vec<String>,
    pub monitoring_requirements: Vec<MonitoringRequirement>,
    pub governance_needs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdaptationType {
    Structural,      // Physical infrastructure
    Institutional,    // Policy and governance
    Behavioral,       // Human behavior changes
    Technological,    // Technical solutions
    EcosystemBased,   // Nature-based solutions
    Financial,        // Insurance and funding
    Informational,    // Knowledge and awareness
}

#[derive(Debug, Clone)]
pub struct MonitoringRequirement {
    pub parameter: String,
    pub frequency: String,
    pub method: String,
    pub data_quality_standard: String,
}

/// Current climate state
#[derive(Debug, Clone)]
pub struct ClimateState {
    pub location: GeographicCoordinate,
    pub timestamp: u64,
    pub temperature_celsius: f64,
    pub precipitation_mm_per_year: f64,
    pub humidity_percent: f64,
    pub wind_speed_kmh: f64,
    pub seasonal_patterns: HashMap<Season, ClimateSeason>,
    pub extreme_events: Vec<ExtremeEvent>,
    pub trends: HashMap<ClimateVariable, ClimateTrend>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

#[derive(Debug, Clone)]
pub struct ClimateSeason {
    pub average_temperature: f64,
    pub precipitation_total: f64,
    pub length_days: u32,
    pub variability_index: f64,
    pub extreme_events_count: u32,
}

#[derive(Debug, Clone)]
pub struct ExtremeEvent {
    pub event_type: ExtremeEventType,
    pub severity: EventSeverity,
    pub start_date: u64,
    pub end_date: u64,
    pub affected_area_km2: f64,
    pub return_period_years: f64,
    pub climate_signature: HashMap<String, f64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtremeEventType {
    HeatWave,
    ColdSnap,
    Drought,
    Flood,
    Wildfire,
    Storm,
    Hurricane,
    Tornado,
    Blizzard,
    IceStorm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventSeverity {
    Minor,
    Moderate,
    Severe,
    Extreme,
    Catastrophic,
}

#[derive(Debug, Clone)]
pub struct ClimateTrend {
    pub trend_direction: TrendDirection,
    pub magnitude_per_decade: f64,
    pub confidence_level: f64,
    pub statistical_significance: f64,
    pub data_period_years: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrendDirection {
    Increasing,
    Decreasing,
    Stable,
    Variable,
}

/// Historical climate snapshots
#[derive(Debug, Clone)]
pub struct ClimateSnapshot {
    pub timestamp: u64,
    pub location: GeographicCoordinate,
    pub variables: HashMap<ClimateVariable, f64>,
    pub quality_score: f64,
    pub source: DataSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataSource {
    WeatherStation,
    Satellite,
    ModelOutput,
    Reanalysis,
    ProxyData,
    CitizenScience,
}

/// Species vulnerability assessments
#[derive(Debug, Clone)]
pub struct SpeciesVulnerability {
    pub species_id: String,
    pub overall_vulnerability_score: f64,
    pub climate_sensitivity: ClimateSensitivity,
    pub adaptive_capacity: AdaptiveCapacity,
    pub exposure_assessment: ExposureAssessment,
    pub vulnerability_factors: HashMap<VulnerabilityFactor, f64>,
    pub time_horizon_years: u32,
    pub adaptation_options: Vec<SpeciesAdaptationOption>,
}

#[derive(Debug, Clone)]
pub struct ClimateSensitivity {
    pub temperature_tolerance: (f64, f64),
    pub precipitation_requirements: (f64, f64),
    pub phenological_triggers: Vec<PhenologicalTrigger>,
    pub physiological_limits: PhysiologicalLimits,
    pub habitat_specificity: f64,
}

#[derive(Debug, Clone)]
pub struct PhenologicalTrigger {
    pub trigger_name: String,
    pub trigger_value: f64,
    pub required_unit: String,
    pub timing_importance: TimingImportance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimingImportance {
    Critical,
    Important,
    Moderate,
    Minor,
}

#[derive(Debug, Clone)]
pub struct PhysiologicalLimits {
    pub maximum_temperature: f64,
    pub minimum_temperature: f64,
    pub maximum_drought_days: u32,
    pub minimum_humidity: f64,
    pub salinity_tolerance: f64,
    pub oxygen_requirements: f64,
}

#[derive(Debug, Clone)]
pub struct AdaptiveCapacity {
    pub dispersal_ability: DispersalAbility,
    pub reproductive_rate: f64,
    pub phenotypic_plasticity: f64,
    pub genetic_diversity: f64,
    pub behavioral_flexibility: f64,
    pub habitat_generalism: f64,
    pub evolutionary_potential: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispersalAbility {
    None,
    Limited,
    Moderate,
    High,
    VeryHigh,
    Global,
}

#[derive(Debug, Clone)]
pub struct ExposureAssessment {
    pub geographic_range_size: f64,
    pub range_fragmentation: f64,
    pub climate_velocity_exposure: f64,
    pub extreme_event_frequency: f64,
    pub habitat_connectivity: f64,
    pub protected_area_coverage: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum VulnerabilityFactor {
    ThermalStress,
    WaterScarcity,
    HabitatLoss,
    FoodWebDisruption,
    PhenologicalMismatch,
    ExtremeEvents,
    DiseasePressure,
    CompetitionIncrease,
}

#[derive(Debug, Clone)]
pub struct SpeciesAdaptationOption {
    pub option_name: String,
    pub adaptation_type: AdaptationType,
    pub feasibility_score: f64,
    pub time_to_effectiveness_years: u32,
    pub cost_factor: f64,
    pub success_probability: f64,
    pub co_benefits: Vec<String>,
    pub potential_implementation_barriers: Vec<String>,
}

/// Ecosystem resilience metrics
#[derive(Debug, Clone)]
pub struct ResilienceMetrics {
    pub ecosystem_id: String,
    pub resilience_capacity: f64,
    pub resistance_level: f64,
    pub recovery_rate: f64,
    pub transformation_potential: f64,
    pub diversity_contribution: f64,
    pub functional_redundancy: f64,
    pub spatial_heterogeneity: f64,
    pub temporal_stability: f64,
}

/// Future climate scenarios
#[derive(Debug, Clone)]
pub struct ClimateScenario {
    pub scenario_name: String,
    pub emission_pathway: EmissionPathway,
    pub time_horizon_years: u32,
    pub confidence_level: f64,
    pub climate_projections: HashMap<ClimateVariable, ClimateProjection>,
    pub ecosystem_impacts: HashMap<String, EcosystemImpact>,
    pub adaptation_needs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmissionPathway {
    RCP26,      // Representative Concentration Pathway 2.6
    RCP45,      // Representative Concentration Pathway 4.5
    RCP60,      // Representative Concentration Pathway 6.0
    RCP85,      // Representative Concentration Pathway 8.5
    SSP126,      // Shared Socioeconomic Pathway 1-2.6
    SSP245,      // Shared Socioeconomic Pathway 2-4.5
    SSP370,      // Shared Socioeconomic Pathway 3-7.0
    SSP585,      // Shared Socioeconomic Pathway 5-8.5
}

#[derive(Debug, Clone)]
pub struct ClimateProjection {
    pub baseline_value: f64,
    pub projected_value: f64,
    pub change_magnitude: f64,
    pub uncertainty_range: (f64, f64),
    pub trend_acceleration: f64,
    pub extreme_event_frequency_change: f64,
}

#[derive(Debug, Clone)]
pub struct EcosystemImpact {
    pub impact_type: ImpactType,
    pub severity: ImpactSeverity,
    pub probability: f64,
    pub affected_area_km2: f64,
    pub affected_species: Vec<String>,
    pub ecosystem_services_affected: Vec<String>,
    pub economic_value_loss: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImpactSeverity {
    Minimal = 0,
    Low = 1,
    Moderate = 2,
    High = 3,
    Severe = 4,
    Catastrophic = 5,
}

/// Climate events
#[derive(Debug, Clone)]
pub enum ClimateEvent {
    ModelUpdated(ClimateModel),
    ImpactAssessmentCompleted(String, SpeciesVulnerability),
    ScenarioGenerated(ClimateScenario),
    AdaptationTriggered(String, AdaptationStrategy),
    ExtremeEventDetected(ExtremeEvent),
    TrendShift(ClimateVariable, ClimateTrend),
    VulnerabilityThresholdExceeded(String, VulnerabilityFactor),
    EcosystemResilienceChanged(String, ResilienceMetrics),
}

impl ClimateChangeSystem {
    /// Create new climate change impact system
    pub fn new() -> Self {
        let mut system = ClimateChangeSystem {
            climate_models: Vec::new(),
            impact_algorithms: Vec::new(),
            adaptation_strategies: HashMap::new(),
            current_climate_state: ClimateState::default(),
            climate_history: Vec::new(),
            species_vulnerability: HashMap::new(),
            ecosystem_resilience: HashMap::new(),
            future_scenarios: Vec::new(),
            event_sender: None,
        };

        // Initialize default climate models
        system.initialize_climate_models();
        // Initialize impact algorithms
        system.initialize_impact_algorithms();
        // Initialize adaptation strategies
        system.initialize_adaptation_strategies();

        system
    }

    /// Initialize climate models
    fn initialize_climate_models(&mut self) {
        self.climate_models = vec![
            ClimateModel {
                model_name: "CMIP6_Global_Model".to_string(),
                model_type: ClimateModelType::GeneralCirculationModel,
                spatial_resolution_km: 100.0,
                temporal_resolution_hours: 6,
                projection_years: 100,
                confidence_interval: 0.95,
                accuracy_score: 0.87,
                ensemble_members: vec![
                    "GFDL_ESM4".to_string(),
                    "IPSL_CM6A".to_string(),
                    "MRI_ESM2_0".to_string(),
                    "UKESM1".to_string(),
                ],
                last_calibration: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                variables_predicted: vec![
                    ClimateVariable::Temperature,
                    ClimateVariable::Precipitation,
                    ClimateVariable::ExtremeHeatDays,
                    ClimateVariable::DroughtIndex,
                    ClimateVariable::SeaLevel,
                ],
            },
            ClimateModel {
                model_name: "Regional_Downscale_Model".to_string(),
                model_type: ClimateModelType::RegionalClimateModel,
                spatial_resolution_km: 10.0,
                temporal_resolution_hours: 1,
                projection_years: 50,
                confidence_interval: 0.9,
                accuracy_score: 0.82,
                ensemble_members: vec![
                    "Regional_Ensemble_01".to_string(),
                    "Regional_Ensemble_02".to_string(),
                ],
                last_calibration: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                variables_predicted: vec![
                    ClimateVariable::Temperature,
                    ClimateVariable::Precipitation,
                    ClimateVariable::WildfireRisk,
                    ClimateVariable::SoilMoisture,
                ],
            },
        ];
    }

    /// Initialize impact algorithms
    fn initialize_impact_algorithms(&mut self) {
        self.impact_algorithms = vec![
            ImpactAlgorithm {
                algorithm_name: "Species_Distribution_Modeler".to_string(),
                impact_type: ImpactType::SpeciesRangeShift,
                methodology: Methodology::SpeciesDistributionModel,
                data_requirements: vec![
                    ClimateVariable::Temperature,
                    ClimateVariable::Precipitation,
                    ClimateVariable::SoilMoisture,
                ],
                output_metrics: vec![
                    ImpactMetric {
                        metric_name: "range_shift_distance".to_string(),
                        unit: "km".to_string(),
                        threshold_value: 100.0,
                        category: MetricCategory::ConservationPriority,
                    },
                    ImpactMetric {
                        metric_name: "habitat_suitability_change".to_string(),
                        unit: "percentage".to_string(),
                        threshold_value: -20.0,
                        category: MetricCategory::EcosystemFunction,
                    },
                ],
                spatial_scale: SpatialScale::Regional,
                temporal_scale: TemporalScale::Decadal,
                uncertainty_range: (0.15, 0.35),
            },
            ImpactAlgorithm {
                algorithm_name: "Extinction_Risk_Assessor".to_string(),
                impact_type: ImpactType::ExtinctionRisk,
                methodology: Methodology::RiskAssessmentFramework,
                data_requirements: vec![
                    ClimateVariable::Temperature,
                    ClimateVariable::ExtremeHeatDays,
                    ClimateVariable::DroughtIndex,
                ],
                output_metrics: vec![
                    ImpactMetric {
                        metric_name: "extinction_probability".to_string(),
                        unit: "probability".to_string(),
                        threshold_value: 0.1,
                        category: MetricCategory::ConservationPriority,
                    },
                    ImpactMetric {
                        metric_name: "time_to_extinction".to_string(),
                        unit: "years".to_string(),
                        threshold_value: 50.0,
                        category: MetricCategory::Biodiversity,
                    },
                ],
                spatial_scale: SpatialScale::Global,
                temporal_scale: TemporalScale::Annual,
                uncertainty_range: (0.2, 0.4),
            },
        ];
    }

    /// Initialize adaptation strategies
    fn initialize_adaptation_strategies(&mut self) {
        // Assisted migration strategy
        let assisted_migration = AdaptationStrategy {
            strategy_id: "assisted_migration_001".to_string(),
            strategy_name: "Assisted Species Migration".to_string(),
            strategy_type: AdaptationType::EcosystemBased,
            target_scale: SpatialScale::Regional,
            implementation_timeline_years: 10,
            cost_estimate: 1000000.0,
            effectiveness_score: 0.75,
            co_benefits: vec![
                "Genetic diversity maintenance".to_string(),
                "Ecosystem connectivity".to_string(),
            ],
            potential_maladaptations: vec![
                "Disease introduction".to_string(),
                "Genetic mixing issues".to_string(),
            ],
            monitoring_requirements: vec![
                MonitoringRequirement {
                    parameter: "Survival rates".to_string(),
                    frequency: "Annual".to_string(),
                    method: "Field surveys".to_string(),
                    data_quality_standard: "High confidence".to_string(),
                },
            ],
            governance_needs: vec![
                "Permitting framework".to_string(),
                "Stakeholder engagement".to_string(),
            ],
        };

        // Habitat corridor creation
        let habitat_corridors = AdaptationStrategy {
            strategy_id: "habitat_corridors_001".to_string(),
            strategy_name: "Climate Corridor Creation".to_string(),
            strategy_type: AdaptationType::EcosystemBased,
            target_scale: SpatialScale::Regional,
            implementation_timeline_years: 15,
            cost_estimate: 5000000.0,
            effectiveness_score: 0.82,
            co_benefits: vec![
                "Species movement facilitation".to_string(),
                "Ecosystem resilience".to_string(),
                "Recreational value".to_string(),
            ],
            potential_maladaptations: vec![
                "Invasive species pathways".to_string(),
                "Habitat fragmentation during construction".to_string(),
            ],
            monitoring_requirements: vec![
                MonitoringRequirement {
                    parameter: "Species movement".to_string(),
                    frequency: "Continuous".to_string(),
                    method: "GPS tracking + eDNA".to_string(),
                    data_quality_standard: "Real-time".to_string(),
                },
            ],
            governance_needs: vec![
                "Land use planning".to_string(),
                "Cross-jurisdiction coordination".to_string(),
            ],
        };

        // Ex situ conservation
        let ex_situ_conservation = AdaptationStrategy {
            strategy_id: "ex_situ_conservation_001".to_string(),
            strategy_name: "Ex Situ Conservation".to_string(),
            strategy_type: AdaptationType::Structural,
            target_scale: SpatialScale::Local,
            implementation_timeline_years: 5,
            cost_estimate: 2000000.0,
            effectiveness_score: 0.68,
            co_benefits: vec![
                "Genetic material preservation".to_string(),
                "Research opportunities".to_string(),
                "Public education".to_string(),
            ],
            potential_maladaptations: vec![
                "Domestication effects".to_string(),
                "Habitat dependency loss".to_string(),
            ],
            monitoring_requirements: vec![
                MonitoringRequirement {
                    parameter: "Genetic diversity".to_string(),
                    frequency: "Quarterly".to_string(),
                    method: "Genetic analysis".to_string(),
                    data_quality_standard: "Laboratory grade".to_string(),
                },
            ],
            governance_needs: vec![
                "CITES compliance".to_string(),
                "Biosecurity protocols".to_string(),
            ],
        };

        self.adaptation_strategies.insert(
            assisted_migration.strategy_id.clone(),
            assisted_migration,
        );
        self.adaptation_strategies.insert(
            habitat_corridors.strategy_id.clone(),
            habitat_corridors,
        );
        self.adaptation_strategies.insert(
            ex_situ_conservation.strategy_id.clone(),
            ex_situ_conservation,
        );
    }

    /// Set event sender
    pub fn set_event_sender(&mut self, sender: mpsc::Sender<ClimateEvent>) {
        self.event_sender = Some(sender);
    }

    /// Send event
    fn send_event(&self, event: ClimateEvent) {
        if let Some(sender) = &self.event_sender {
            let _ = sender.try_send(event);
        }
    }

    /// Assess species vulnerability to climate change
    pub async fn assess_species_vulnerability(
        &mut self,
        species: &SpeciesProfile,
        location: &GeographicCoordinate,
        time_horizon_years: u32,
    ) -> SpeciesVulnerability {
        // Calculate climate sensitivity
        let climate_sensitivity = self.calculate_climate_sensitivity(species);
        
        // Assess adaptive capacity
        let adaptive_capacity = self.calculate_adaptive_capacity(species);
        
        // Evaluate exposure to climate change
        let exposure = self.assess_exposure(location, time_horizon_years);
        
        // Combine into overall vulnerability score
        let overall_vulnerability = self.calculate_overall_vulnerability(
            &climate_sensitivity,
            &adaptive_capacity,
            &exposure,
        );
        
        // Calculate vulnerability factors
        let vulnerability_factors = self.calculate_vulnerability_factors(
            species,
            &climate_sensitivity,
            &adaptive_capacity,
            &exposure,
        );
        
        // Generate adaptation options
        let adaptation_options = self.generate_species_adaptation_options(
            species,
            &vulnerability_factors,
        );
        
        let vulnerability = SpeciesVulnerability {
            species_id: species.id.clone(),
            overall_vulnerability_score: overall_vulnerability,
            climate_sensitivity,
            adaptive_capacity,
            exposure_assessment: exposure,
            vulnerability_factors,
            time_horizon_years,
            adaptation_options,
        };
        
        self.species_vulnerability.insert(
            species.id.clone(),
            vulnerability.clone(),
        );
        
        self.send_event(ClimateEvent::ImpactAssessmentCompleted(
            species.id.clone(),
            vulnerability.clone(),
        ));
        
        vulnerability
    }

    /// Calculate climate sensitivity
    fn calculate_climate_sensitivity(&self, species: &SpeciesProfile) -> ClimateSensitivity {
        // Determine physiological limits based on species characteristics
        let temperature_tolerance = match species.name.to_lowercase().as_str() {
            _ if species.name.contains("Polar") => (-30.0, 10.0),
            _ if species.name.contains("Tropical") => (15.0, 40.0),
            _ if species.name.contains("Desert") => (5.0, 50.0),
            _ => (0.0, 35.0), // Generalist
        };
        
        let precipitation_requirements = match species.ecological_role {
            EcologicalRole::Producer => (400.0, 2000.0),
            EcologicalRole::Decomposer => (600.0, 1500.0),
            EcologicalRole::PrimaryConsumer => (300.0, 1800.0),
            EcologicalRole::SecondaryConsumer => (200.0, 1200.0),
            _ => (500.0, 1500.0),
        };
        
        let phenological_triggers = vec![
            PhenologicalTrigger {
                trigger_name: "spring_budding".to_string(),
                trigger_value: 10.0,
                required_unit: "degrees_celsius".to_string(),
                timing_importance: TimingImportance::Critical,
            },
            PhenologicalTrigger {
                trigger_name: "rainfall_trigger".to_string(),
                trigger_value: 25.0,
                required_unit: "mm".to_string(),
                timing_importance: TimingImportance::Important,
            },
        ];
        
        let physiological_limits = PhysiologicalLimits {
            maximum_temperature: temperature_tolerance.1,
            minimum_temperature: temperature_tolerance.0,
            maximum_drought_days: match species.name.to_lowercase().as_str() {
                _ if species.name.contains("Desert") => 180,
                _ if species.name.contains("Tropical") => 30,
                _ => 90,
            },
            minimum_humidity: 20.0,
            salinity_tolerance: 35.0,
            oxygen_requirements: 21.0, // Atmospheric oxygen
        };
        
        let habitat_specificity = match species.conservation_status {
            ConservationStatus::CriticallyEndangered => 0.9,
            ConservationStatus::Endangered => 0.8,
            ConservationStatus::Vulnerable => 0.6,
            ConservationStatus::NearThreatened => 0.4,
            _ => 0.3,
        };
        
        ClimateSensitivity {
            temperature_tolerance,
            precipitation_requirements,
            phenological_triggers,
            physiological_limits,
            habitat_specificity,
        }
    }

    /// Calculate adaptive capacity
    fn calculate_adaptive_capacity(&self, species: &SpeciesProfile) -> AdaptiveCapacity {
        let dispersal_ability = match species.name.to_lowercase().as_str() {
            _ if species.name.contains("Bird") => DispersalAbility::VeryHigh,
            _ if species.name.contains("Mammal") => DispersalAbility::High,
            _ if species.name.contains("Plant") => DispersalAbility::Limited,
            _ if species.name.contains("Reptile") => DispersalAbility::Moderate,
            _ => DispersalAbility::Moderate,
        };
        
        AdaptiveCapacity {
            dispersal_ability,
            reproductive_rate: species.reproduction_rate,
            phenotypic_plasticity: 0.5, // Placeholder
            genetic_diversity: species.rarity_score * 2.0,
            behavioral_flexibility: 0.6, // Placeholder
            habitat_generalism: 1.0 - species.rarity_score / 10.0,
            evolutionary_potential: species.reproduction_rate * 0.1,
        }
    }

    /// Assess exposure to climate change
    fn assess_exposure(&self, location: &GeographicCoordinate, time_horizon_years: u32) -> ExposureAssessment {
        // Simplified exposure assessment
        let geographic_range_size = 1000.0; // Placeholder
        let range_fragmentation = 0.3; // Placeholder
        let climate_velocity_exposure = time_horizon_years as f64 * 0.5; // km/year climate velocity
        let extreme_event_frequency = 0.1; // Events per year
        let habitat_connectivity = 0.7; // Placeholder
        let protected_area_coverage = 0.4; // Placeholder
        
        ExposureAssessment {
            geographic_range_size,
            range_fragmentation,
            climate_velocity_exposure,
            extreme_event_frequency,
            habitat_connectivity,
            protected_area_coverage,
        }
    }

    /// Calculate overall vulnerability
    fn calculate_overall_vulnerability(
        &self,
        climate_sensitivity: &ClimateSensitivity,
        adaptive_capacity: &AdaptiveCapacity,
        exposure: &ExposureAssessment,
    ) -> f64 {
        let sensitivity_score = (climate_sensitivity.temperature_tolerance.1 - climate_sensitivity.temperature_tolerance.0) / 100.0;
        let exposure_score = exposure.climate_velocity_exposure / 100.0;
        let adaptive_score = match adaptive_capacity.dispersal_ability {
            DispersalAbility::VeryHigh => 0.9,
            DispersalAbility::High => 0.7,
            DispersalAbility::Moderate => 0.5,
            DispersalAbility::Limited => 0.3,
            DispersalAbility::None => 0.1,
            DispersalAbility::Global => 1.0,
        };
        
        // Standard vulnerability formula: (Sensitivity × Exposure) - Adaptive Capacity
        (sensitivity_score * exposure_score) - adaptive_score
    }

    /// Calculate vulnerability factors
    fn calculate_vulnerability_factors(
        &self,
        species: &SpeciesProfile,
        climate_sensitivity: &ClimateSensitivity,
        adaptive_capacity: &AdaptiveCapacity,
        exposure: &ExposureAssessment,
    ) -> HashMap<VulnerabilityFactor, f64> {
        let mut factors = HashMap::new();
        
        // Thermal stress
        factors.insert(
            VulnerabilityFactor::ThermalStress,
            (climate_sensitivity.temperature_tolerance.1 - climate_sensitivity.temperature_tolerance.0) / 50.0,
        );
        
        // Water scarcity
        factors.insert(
            VulnerabilityFactor::WaterScarcity,
            exposure.climate_velocity_exposure * 0.01,
        );
        
        // Habitat loss
        factors.insert(
            VulnerabilityFactor::HabitatLoss,
            exposure.range_fragmentation,
        );
        
        // Food web disruption
        factors.insert(
            VulnerabilityFactor::FoodWebDisruption,
            species.interdependence_score * 0.5,
        );
        
        // Phenological mismatch
        factors.insert(
            VulnerabilityFactor::PhenologicalMismatch,
            climate_sensitivity.phenological_triggers.len() as f64 * 0.1,
        );
        
        factors
    }

    /// Generate species adaptation options
    fn generate_species_adaptation_options(
        &self,
        species: &SpeciesProfile,
        vulnerability_factors: &HashMap<VulnerabilityFactor, f64>,
    ) -> Vec<SpeciesAdaptationOption> {
        let mut options = Vec::new();
        
        // Assisted migration option
        if let Some(&thermal_stress) = vulnerability_factors.get(&VulnerabilityFactor::ThermalStress) {
            if thermal_stress > 0.5 {
                options.push(SpeciesAdaptationOption {
                    option_name: "Assisted range shift".to_string(),
                    adaptation_type: AdaptationType::EcosystemBased,
                    feasibility_score: 0.7,
                    time_to_effectiveness_years: 15,
                    cost_factor: 0.8,
                    success_probability: 0.6,
                    co_benefits: vec!["Species survival".to_string()],
                    potential_implementation_barriers: vec!["Political opposition".to_string()],
                });
            }
        }
        
        // Habitat protection option
        options.push(SpeciesAdaptationOption {
            option_name: "Enhanced habitat protection".to_string(),
            adaptation_type: AdaptationType::Institutional,
            feasibility_score: 0.85,
            time_to_effectiveness_years: 5,
            cost_factor: 0.4,
            success_probability: 0.8,
            co_benefits: vec!["Biodiversity conservation".to_string()],
            potential_implementation_barriers: vec!["Funding constraints".to_string()],
        });
        
        options
    }
}

// Default implementations
impl Default for ClimateState {
    fn default() -> Self {
        ClimateState {
            location: GeographicCoordinate { latitude: 0.0, longitude: 0.0, altitude: None },
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            temperature_celsius: 15.0,
            precipitation_mm_per_year: 1000.0,
            humidity_percent: 60.0,
            wind_speed_kmh: 10.0,
            seasonal_patterns: HashMap::new(),
            extreme_events: Vec::new(),
            trends: HashMap::new(),
        }
    }
}