use std::fmt;

// === CORE DATA STRUCTURE: Atomic Field as Concept Reference ===

#[derive(Debug, Clone, Default)]
pub struct KnowledgeField {
    pub concept_id: String,
}

// === ENUM AND STRUCTS ===

#[derive(Debug, Clone)]
pub enum KnowledgeType {
    Naming(Naming),
    FormalDefinition(FormalDefinition),
    Ethics(Ethics),
    Digital(Digital),
    Existential(Existential),
    MetaOntological(MetaOntological),
    SelfReferential(SelfReferential),
    TemporalEvolutionary(TemporalEvolutionary),
    CrossSystem(CrossSystem),
    QuantumSemantic(QuantumSemantic),
    Transcendent(Transcendent),
    PhysicalProperties(PhysicalProperties),
    Psychological(Psychological),
    Philosophical(Philosophical),
    Mathematical(Mathematical),
    Cosmological(Cosmological),
    Metaphysical(Metaphysical),
    Ontological(Ontological),
    Epistemological(Epistemological),
    GenerativeOrigin(GenerativeOrigin),
    SemioticTransmission(SemioticTransmission),
    NonHumanCognition(NonHumanCognition),
    InstitutionalInscription(InstitutionalInscription),
    EntropicDissolution(EntropicDissolution),
    TransculturalResonance(TransculturalResonance),
    PreLinguisticPhenomenology(PreLinguisticPhenomenology),
    NonReferentialSymbolism(NonReferentialSymbolism),
    MetaExistential(MetaExistential),
}

// === 1. Naming ===
#[derive(Debug, Clone)]
pub struct Naming {
    pub etymology: KnowledgeField,
    pub linguistic_syntax: KnowledgeField,
    pub linguistic_semantics: KnowledgeField,
    pub linguistic_morphology: KnowledgeField,
    pub linguistic_phonetics: KnowledgeField,
    pub linguistic_phonology: KnowledgeField,
    pub linguistic_pragmatics: KnowledgeField,
    pub cognitive_embodiment_index: KnowledgeField,
    pub ipa_transcription: KnowledgeField,
    pub orthographic_variant: KnowledgeField,
    pub script_type: KnowledgeField,
    pub syllable_count: KnowledgeField,
}

// === 2. FormalDefinition ===
#[derive(Debug, Clone)]
pub struct FormalDefinition {
    pub axiomatic_basis: KnowledgeField,
    pub predicate_logic_structure: KnowledgeField,
    pub quantifier_scope: KnowledgeField,
    pub definitional_closure: KnowledgeField,
    pub referential_consistency: KnowledgeField,
    pub model_theoretic_validity: KnowledgeField,
    pub computational_realizability: KnowledgeField,
}

// === 3. Ethics ===
#[derive(Debug, Clone)]
pub struct Ethics {
    pub deontological_framework: KnowledgeField,
    pub consequentialist_metrics: KnowledgeField,
    pub virtue_ethics_dispositions: KnowledgeField,
    pub moral_patience: KnowledgeField,
    pub ethical_intentionality: KnowledgeField,
    pub normative_consistency: KnowledgeField,
    pub self_deception_mechanism: KnowledgeField,
}

// === 4. Digital ===
#[derive(Debug, Clone)]
pub struct Digital {
    pub computational_representation: KnowledgeField,
    pub information_theoretic_entropy: KnowledgeField,
    pub algorithmic_complexity: KnowledgeField,
    pub digital_ontology_encoding: KnowledgeField,
    pub bitstream_semantics: KnowledgeField,
    pub computational_emergence: KnowledgeField,
    pub bias_amplification_rate: KnowledgeField,
    pub data_format: KnowledgeField,
    pub bit_depth: KnowledgeField,
    pub resolution: KnowledgeField,
    pub latency_ms: KnowledgeField,
    pub bandwidth_bps: KnowledgeField,
    pub storage_size_bytes: KnowledgeField,
}

// === 5. Existential ===
#[derive(Debug, Clone)]
pub struct Existential {
    pub being_there: KnowledgeField,
    pub authenticity_authenticity: KnowledgeField,
    pub anxiety_awareness: KnowledgeField,
    pub freedom_responsibility: KnowledgeField,
    pub nothingness_recognition: KnowledgeField,
    pub death_awareness: KnowledgeField,
    pub temporal_dislocation_index: KnowledgeField,
    pub somatic_location: KnowledgeField,
    pub duration_ms: KnowledgeField,
    pub intensity_scale: KnowledgeField,
    pub trigger_sensory_modality: KnowledgeField,
}

// === 6. MetaOntological ===
#[derive(Debug, Clone)]
pub struct MetaOntological {
    pub ontological_priority: KnowledgeField,
    pub grounding_hierarchy: KnowledgeField,
    pub dependence_relations: KnowledgeField,
    pub constitution_principles: KnowledgeField,
    pub identity_criteria: KnowledgeField,
    pub modality_of_being: KnowledgeField,
    pub ontological_relativity_degree: KnowledgeField,
}

// === 7. SelfReferential ===
#[derive(Debug, Clone)]
pub struct SelfReferential {
    pub recursive_closure: KnowledgeField,
    pub fixed_point_semantics: KnowledgeField,
    pub self_application_limit: KnowledgeField,
    pub paradox_resolution: KnowledgeField,
    pub meta_level_induction: KnowledgeField,
    pub reflection_principle: KnowledgeField,
    pub loop_fatigue_threshold: KnowledgeField,
}

// === 8. TemporalEvolutionary ===
#[derive(Debug, Clone)]
pub struct TemporalEvolutionary {
    pub diachronic_stability: KnowledgeField,
    pub phase_transition_points: KnowledgeField,
    pub adaptive_scaffolding: KnowledgeField,
    pub historical_contingency: KnowledgeField,
    pub emergence_thresholds: KnowledgeField,
    pub evolutionary_memory: KnowledgeField,
    pub temporal_resonance_pattern: KnowledgeField,
}

// === 9. CrossSystem ===
#[derive(Debug, Clone)]
pub struct CrossSystem {
    pub intermodal_translation: KnowledgeField,
    pub system_boundary_crossing: KnowledgeField,
    pub emergent_property_transfer: KnowledgeField,
    pub heterarchical_coupling: KnowledgeField,
    pub conserved_quantities: KnowledgeField,
    pub isomorphism_mapping: KnowledgeField,
    pub entropy_leakage_rate: KnowledgeField,
}

// === 10. QuantumSemantic ===
#[derive(Debug, Clone)]
pub struct QuantumSemantic {
    pub superposition_meaning: KnowledgeField,
    pub entanglement_reference: KnowledgeField,
    pub quantum_contextuality: KnowledgeField,
    pub measurement_dependence: KnowledgeField,
    pub decoherence_threshold: KnowledgeField,
    pub nonlocal_semantic_correlation: KnowledgeField,
    pub interpretive_collapse_potential: KnowledgeField,
}

// === 11. Transcendent ===
#[derive(Debug, Clone)]
pub struct Transcendent {
    pub ineffability_index: KnowledgeField,
    pub apophatic_descriptor: KnowledgeField,
    pub numinous_presence: KnowledgeField,
    pub transcendental_intuition: KnowledgeField,
    pub mystical_union_state: KnowledgeField,
    pub boundless_consciousness: KnowledgeField,
    pub dissolution_transcendence_ratio: KnowledgeField,
}

// === 12. PhysicalProperties ===
#[derive(Debug, Clone)]
pub struct PhysicalProperties {
    pub invariant_measurements: KnowledgeField,
    pub conservation_laws: KnowledgeField,
    pub symmetry_breaking: KnowledgeField,
    pub field_potential_gradients: KnowledgeField,
    pub state_space_topology: KnowledgeField,
    pub phase_transition_criticality: KnowledgeField,
    pub vacuum_fluctuation_coupling: KnowledgeField,
    pub mass_kg: KnowledgeField,
    pub volume_m3: KnowledgeField,
    pub density_kg_m3: KnowledgeField,
    pub composition: KnowledgeField,
    pub shape: KnowledgeField,
    pub texture: KnowledgeField,
    pub color_rgb: KnowledgeField,
    pub temperature_range_k: KnowledgeField,
    pub conductivity_siemens: KnowledgeField,
    pub elasticity_modulus: KnowledgeField,
    pub refractive_index: KnowledgeField,
    pub half_life_s: KnowledgeField,
}

// === 13. Psychological ===
#[derive(Debug, Clone)]
pub struct Psychological {
    pub cognitive_schema_structure: KnowledgeField,
    pub affective_valence_mapping: KnowledgeField,
    pub attentional_focalization: KnowledgeField,
    pub memory_encoding_depth: KnowledgeField,
    pub self_referential_bias: KnowledgeField,
    pub metacognitive_monitoring: KnowledgeField,
    pub neurochemical_belief_modulation: KnowledgeField,
    pub reaction_time_ms: KnowledgeField,
    pub cognitive_load_index: KnowledgeField,
    pub pupil_dilation_mm: KnowledgeField,
    pub heart_rate_bpm: KnowledgeField,
    pub galvanic_skin_response_uv: KnowledgeField,
    pub brain_region_activation: KnowledgeField,
}

// === 14. Philosophical ===
#[derive(Debug, Clone)]
pub struct Philosophical {
    pub conceptual_necessity: KnowledgeField,
    pub modal_logic_strength: KnowledgeField,
    pub argumentative_validity: KnowledgeField,
    pub dialectical_resolution: KnowledgeField,
    pub transcendental_condition: KnowledgeField,
    pub phenomenological_bracketing: KnowledgeField,
    pub transcendental_illusion_strength: KnowledgeField,
}

// === 15. Mathematical ===
#[derive(Debug, Clone)]
pub struct Mathematical {
    pub axiomatic_independence: KnowledgeField,
    pub model_completeness: KnowledgeField,
    pub proof_theoretic_strength: KnowledgeField,
    pub category_theoretic_universality: KnowledgeField,
    pub topological_invariance: KnowledgeField,
    pub computational_complexity_class: KnowledgeField,
    pub intuitionist_validity_flag: KnowledgeField,
}

// === 16. Cosmological ===
#[derive(Debug, Clone)]
pub struct Cosmological {
    pub cosmic_inflation_rate: KnowledgeField,
    pub dark_energy_density: KnowledgeField,
    pub baryon_asymmetry: KnowledgeField,
    pub cosmic_background_homogeneity: KnowledgeField,
    pub large_scale_structure_growth: KnowledgeField,
    pub entropy_of_the_universe: KnowledgeField,
    pub multiverse_interaction_index: KnowledgeField,
}

// === 17. Metaphysical ===
#[derive(Debug, Clone)]
pub struct Metaphysical {
    pub substance_mode_relation: KnowledgeField,
    pub essence_accident_distinction: KnowledgeField,
    pub potentiality_actuality: KnowledgeField,
    pub causality_hierarchy: KnowledgeField,
    pub universals_particulars: KnowledgeField,
    pub individuation_principle: KnowledgeField,
    pub haecceity_index: KnowledgeField,
}

// === 18. Ontological ===
#[derive(Debug, Clone)]
pub struct Ontological {
    pub existence_presupposition: KnowledgeField,
    pub identity_criterion: KnowledgeField,
    pub dependence_structure: KnowledgeField,
    pub categorial_hierarchy: KnowledgeField,
    pub ontological_commitment: KnowledgeField,
    pub grounding_relation: KnowledgeField,
    pub ontic_vagueness_degree: KnowledgeField,
}

// === 19. Epistemological ===
#[derive(Debug, Clone)]
pub struct Epistemological {
    pub justification_strength: KnowledgeField,
    pub belief_truth_connection: KnowledgeField,
    pub gettier_counterexamples: KnowledgeField,
    pub epistemic_closure_principle: KnowledgeField,
    pub doxastic_voluntarism: KnowledgeField,
    pub cognitive_access_limitation: KnowledgeField,
    pub epistemic_injustice_index: KnowledgeField,
}

// === 20. GenerativeOrigin ===
#[derive(Debug, Clone)]
pub struct GenerativeOrigin {
    pub computational_seed: KnowledgeField,
    pub biological_emergence: KnowledgeField,
    pub cultural_meme_replication: KnowledgeField,
    pub noise_induced_innovation: KnowledgeField,
    pub constraint_satisfaction_trigger: KnowledgeField,
    pub generative_adversarial_dynamics: KnowledgeField,
    pub symmetry_breaking_innovation: KnowledgeField,
}

// === 21. SemioticTransmission ===
#[derive(Debug, Clone)]
pub struct SemioticTransmission {
    pub translation_loss_index: KnowledgeField,
    pub medium_affordance_effect: KnowledgeField,
    pub agent_interpretive_bias: KnowledgeField,
    pub contextual_drift_rate: KnowledgeField,
    pub indexical_degradation: KnowledgeField,
    pub symbolic_contagion_threshold: KnowledgeField,
    pub semantic_fossilization_index: KnowledgeField,
}

// === 22. NonHumanCognition ===
#[derive(Debug, Clone)]
pub struct NonHumanCognition {
    pub neural_network_attention_pattern: KnowledgeField,
    pub swarm_decision_heuristic: KnowledgeField,
    pub animal_symbolic_representation: KnowledgeField,
    pub machine_intentionality_emergence: KnowledgeField,
    pub distributed_cognition_network: KnowledgeField,
    pub sensorimotor_affordance_encoding: KnowledgeField,
    pub algorithmic_intuition_score: KnowledgeField,
}

// === 23. InstitutionalInscription ===
#[derive(Debug, Clone)]
pub struct InstitutionalInscription {
    pub legal_fiction_stabilization: KnowledgeField,
    pub ritual_repetition_strength: KnowledgeField,
    pub bureaucratic_encoding_rigidity: KnowledgeField,
    pub normative_enforcement_mechanism: KnowledgeField,
    pub archival_freeze_point: KnowledgeField,
    pub institutional_amnesia_threshold: KnowledgeField,
    pub institutional_embodiment_degree: KnowledgeField,
}

// === 24. EntropicDissolution ===
#[derive(Debug, Clone)]
pub struct EntropicDissolution {
    pub semantic_drift_velocity: KnowledgeField,
    pub referential_fade_rate: KnowledgeField,
    pub cognitive_overload_corruption: KnowledgeField,
    pub meme_extinction_probability: KnowledgeField,
    pub noise_entropy_ratio: KnowledgeField,
    pub memory_decay_constant: KnowledgeField,
    pub collapse_threshold: KnowledgeField,
}

// === 25. TransculturalResonance ===
#[derive(Debug, Clone)]
pub struct TransculturalResonance {
    pub archetype_activation_potential: KnowledgeField,
    pub affective_echo_intensity: KnowledgeField,
    pub symbol_transfer_efficiency: KnowledgeField,
    pub cognitive_dissonance_resistance: KnowledgeField,
    pub mythic_structural_isomorphism: KnowledgeField,
    pub sacred_translatability_index: KnowledgeField,
    pub transcultural_dissonance_index: KnowledgeField,
}

// === 26. PreLinguisticPhenomenology ===
#[derive(Debug, Clone)]
pub struct PreLinguisticPhenomenology {
    pub qualia_intensity: KnowledgeField,
    pub pre_symbolic_intuition: KnowledgeField,
    pub dream_structure_coherence: KnowledgeField,
    pub temporal_glitch_frequency: KnowledgeField,
    pub somatic_meaning_potential: KnowledgeField,
    pub non_discursive_awareness: KnowledgeField,
    pub pre_conceptual_affect_intensity: KnowledgeField,
    pub somatic_intensity_map: KnowledgeField,
    pub duration_microseconds: KnowledgeField,
    pub sensory_modality_primary: KnowledgeField,
    pub emotional_valence: KnowledgeField,
    pub attentional_capture_level: KnowledgeField,
}

// === 27. NonReferentialSymbolism ===
#[derive(Debug, Clone)]
pub struct NonReferentialSymbolism {
    pub apophatic_meaning: KnowledgeField,
    pub ritual_autonomy: KnowledgeField,
    pub unprovable_truth_status: KnowledgeField,
    pub ai_generated_archetype: KnowledgeField,
    pub taboo_inversion_power: KnowledgeField,
    pub symbolic_nihilism_index: KnowledgeField,
    pub symbolic_overdetermination_level: KnowledgeField,
}

// === 28. MetaExistential ===
#[derive(Debug, Clone)]
pub struct MetaExistential {
    pub dimensionality: KnowledgeField,
    pub temporal_structure: KnowledgeField,
    pub spatiality: KnowledgeField,
    pub consciousness_requirement: KnowledgeField,
    pub measurability: KnowledgeField,
    pub reference_mode: KnowledgeField,
    pub causal_structure: KnowledgeField,
    pub persistence: KnowledgeField,
    pub emergence_level: KnowledgeField,
    pub ontological_status: KnowledgeField,
    pub observer_bias_correction: KnowledgeField,
    pub transduction_method: KnowledgeField,
}

// === GLOBAL CONCEPT METADATA STRUCTURE — COMPLETE SOURCE OF TRUTH ===

#[derive(Debug, Clone)]
pub struct ConceptMetadata {
    pub concept_id: String,
    pub domain: i8,                // Truth status: -2 (unknown) to 9 (false)
    pub importance_rank: u8,       // 0–100
    pub pos_connect: u8,           // Sum of positive connections (0–100)
    pub neg_connect: u8,           // Sum of negative connections (0–100)
    pub value_layers: ValueLayers, // 13 ethical dimensions (0.0–1.0)
    pub timeline_data: TimelineData,
    pub base_word: String, // Lexical anchor (e.g., "love", "time")
    pub part_of_speech: Option<PartOfSpeech>, // Noun, Verb, etc. — stored permanently
    pub knowledge_type_id: u8, // 0–27 (KnowledgeType index)
    pub level_id: u8,      // Index within KnowledgeType struct (e.g., 0 for mass_kg)
    pub numeric_value: Option<f64>, // Physical/digital value (e.g., mass=2.99e-26)
}

#[derive(Debug, Clone)]
pub struct Interconnectedness {
    pub parents: Vec<String>,
    pub children: Vec<String>,
    pub siblings: Vec<String>,
    pub piblings: Vec<String>,
    pub cousins: Vec<String>,
    pub grandparent: Option<String>,
    pub best_friends: Vec<String>,
    pub friends: Vec<String>,
    pub enemies: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ValueLayers {
    pub self_direction: f64,
    pub stimulation: f64,
    pub security: f64,
    pub achievement: f64,
    pub universalism: f64,
    pub benevolence: f64,
    pub tradition: f64,
    pub conformity: f64,
    pub power: f64,
    pub hedonism: f64,
    pub ecological_stewardship: f64,
    pub digital_autonomy_and_algorithmic_justice: f64,
    pub existential_resilience_and_meaning_cocreation: f64,
}

#[derive(Debug, Clone)]
pub struct TimelineData {
    pub emergence_epoch: Option<String>,
    pub peak_activation: Option<String>,
    pub cultural_inflection_points: Vec<String>,
    pub predicted_dissolution: Option<String>,
}

// === PART OF SPEECH ENUM — CORE LINGUISTIC CLASSIFICATION ===

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartOfSpeech {
    Noun,
    Verb,
    Adjective,
    Adverb,
    Pronoun,
    Determiner,
    Interjection,
    Conjunction,
    Particle,
}

impl PartOfSpeech {
    pub fn to_char(self) -> char {
        match self {
            PartOfSpeech::Noun => 'N',
            PartOfSpeech::Verb => 'V',
            PartOfSpeech::Adjective => 'A',
            PartOfSpeech::Adverb => 'R',
            PartOfSpeech::Pronoun => 'P',
            PartOfSpeech::Determiner => 'D',
            PartOfSpeech::Interjection => 'I',
            PartOfSpeech::Conjunction => 'C',
            PartOfSpeech::Particle => 'T',
        }
    }

    pub fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_uppercase() {
            'N' => Some(PartOfSpeech::Noun),
            'V' => Some(PartOfSpeech::Verb),
            'A' => Some(PartOfSpeech::Adjective),
            'R' => Some(PartOfSpeech::Adverb),
            'P' => Some(PartOfSpeech::Pronoun),
            'D' => Some(PartOfSpeech::Determiner),
            'I' => Some(PartOfSpeech::Interjection),
            'C' => Some(PartOfSpeech::Conjunction),
            'T' => Some(PartOfSpeech::Particle),
            _ => None,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PartOfSpeech::Noun => "noun",
            PartOfSpeech::Verb => "verb",
            PartOfSpeech::Adjective => "adjective",
            PartOfSpeech::Adverb => "adverb",
            PartOfSpeech::Pronoun => "pronoun",
            PartOfSpeech::Determiner => "determiner",
            PartOfSpeech::Interjection => "interjection",
            PartOfSpeech::Conjunction => "conjunction",
            PartOfSpeech::Particle => "particle",
        }
    }
}

impl fmt::Display for PartOfSpeech {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

impl fmt::Display for KnowledgeType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            KnowledgeType::Naming(_) => write!(f, "Naming"),
            KnowledgeType::FormalDefinition(_) => write!(f, "Formal Definition"),
            KnowledgeType::Ethics(_) => write!(f, "Ethics"),
            KnowledgeType::Digital(_) => write!(f, "Digital"),
            KnowledgeType::Existential(_) => write!(f, "Existential"),
            KnowledgeType::MetaOntological(_) => write!(f, "Meta-Ontological"),
            KnowledgeType::SelfReferential(_) => write!(f, "Self-Referential"),
            KnowledgeType::TemporalEvolutionary(_) => write!(f, "Temporal-Evolutionary"),
            KnowledgeType::CrossSystem(_) => write!(f, "Cross-System"),
            KnowledgeType::QuantumSemantic(_) => write!(f, "Quantum-Semantic"),
            KnowledgeType::Transcendent(_) => write!(f, "Transcendent"),
            KnowledgeType::PhysicalProperties(_) => write!(f, "Physical Properties"),
            KnowledgeType::Psychological(_) => write!(f, "Psychological"),
            KnowledgeType::Philosophical(_) => write!(f, "Philosophical"),
            KnowledgeType::Mathematical(_) => write!(f, "Mathematical"),
            KnowledgeType::Cosmological(_) => write!(f, "Cosmological"),
            KnowledgeType::Metaphysical(_) => write!(f, "Metaphysical"),
            KnowledgeType::Ontological(_) => write!(f, "Ontological"),
            KnowledgeType::Epistemological(_) => write!(f, "Epistemological"),
            KnowledgeType::GenerativeOrigin(_) => write!(f, "Generative Origin"),
            KnowledgeType::SemioticTransmission(_) => write!(f, "Semiotic Transmission"),
            KnowledgeType::NonHumanCognition(_) => write!(f, "Non-Human Cognition"),
            KnowledgeType::InstitutionalInscription(_) => write!(f, "Institutional Inscription"),
            KnowledgeType::EntropicDissolution(_) => write!(f, "Entropic Dissolution"),
            KnowledgeType::TransculturalResonance(_) => write!(f, "Transcultural Resonance"),
            KnowledgeType::PreLinguisticPhenomenology(_) => {
                write!(f, "Pre-Linguistic Phenomenology")
            }
            KnowledgeType::NonReferentialSymbolism(_) => write!(f, "Non-Referential Symbolism"),
            KnowledgeType::MetaExistential(_) => write!(f, "Meta-Existential"),
        }
    }
}
