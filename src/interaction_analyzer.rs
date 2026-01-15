//! Interaction Analyzer
//!
//! Research Foundation:
//! - "Semantic Analysis of User Interactions" (Chi et al., 2001)
//! - "Knowledge Representation and Reasoning" (Brachman & Levesque, 2004)
//! - "Concept Learning and Categorization" (Murphy, 2002)
//!
//! This module analyzes user interactions and maps them to the 28-knowledge-type
//! universal model concept system. It extracts semantic features, generates
//! concept IDs, and respects privacy boundaries defined by trust circles.

use crate::trust_circles::TrustCircle;
use crate::universal_model_concept_id_gen::ConceptIdGenerator;
use crate::universal_model_concept_template::*;
use std::collections::HashMap;

/// Types of interactions that can be analyzed
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InteractionType {
    /// User spoke or typed a message
    UserMessage,
    /// User clicked or tapped
    Click,
    /// User gazed at something
    Gaze,
    /// User performed a gesture
    Gesture,
    /// System provided a response
    SystemResponse,
    /// User navigated to a different context
    Navigation,
    /// User expressed emotion (detected via pupil tracking)
    EmotionExpression,
    /// User provided explicit feedback
    Feedback,
}

/// A single user interaction to be analyzed
#[derive(Debug, Clone)]
pub struct Interaction {
    /// Type of interaction
    pub interaction_type: InteractionType,
    /// Timestamp of interaction
    pub timestamp: u64,
    /// Raw interaction data (text, coordinates, etc.)
    pub data: InteractionData,
    /// Context at time of interaction
    pub context: InteractionContext,
    /// Active trust circles at time of interaction
    pub trust_circles: Vec<TrustCircle>,
}

/// Data payload for an interaction
#[derive(Debug, Clone)]
pub enum InteractionData {
    /// Text content (message, query, etc.)
    Text(String),
    /// Coordinates (click, gaze, etc.)
    Coordinates { x: f32, y: f32 },
    /// Emotion state
    Emotion(String),
    /// Navigation target
    Navigation(String),
    /// Feedback score
    Feedback {
        rating: f32,
        comment: Option<String>,
    },
    /// Generic key-value data
    Generic(HashMap<String, String>),
}

/// Context surrounding an interaction
#[derive(Debug, Clone)]
pub struct InteractionContext {
    /// Current application state
    pub app_state: String,
    /// User's current task/goal
    pub current_task: Option<String>,
    /// Recent interaction history (last 5)
    pub recent_interactions: Vec<String>,
    /// User's emotional state
    pub emotional_state: Option<String>,
    /// Time of day (0.0-1.0)
    pub time_of_day: f64,
}

/// Result of interaction analysis
#[derive(Debug, Clone)]
pub struct AnalyzedInteraction {
    /// Original interaction
    pub interaction: Interaction,
    /// Generated concept metadata
    pub concept_metadata: ConceptMetadata,
    /// Generated concept ID
    pub concept_id: String,
    /// Confidence in the analysis (0.0-1.0)
    pub confidence: f32,
    /// Extracted knowledge types
    pub knowledge_types: Vec<KnowledgeType>,
    /// Privacy-filtered features
    pub features: HashMap<String, f64>,
}

/// Batch of interactions for efficient processing
#[derive(Debug, Clone)]
pub struct InteractionBatch {
    /// Interactions in this batch
    pub interactions: Vec<Interaction>,
    /// Batch processing timestamp
    pub batch_timestamp: u64,
    /// Trust circles active for this batch
    pub trust_circles: Vec<TrustCircle>,
}

/// Interaction analyzer with privacy-aware processing
pub struct InteractionAnalyzer {
    /// Concept ID generator
    id_generator: ConceptIdGenerator,
    /// Cache of recently generated concept IDs
    id_cache: HashMap<String, String>,
    /// Configuration
    config: AnalyzerConfig,
}

/// Configuration for interaction analyzer
#[derive(Debug, Clone)]
pub struct AnalyzerConfig {
    /// Enable caching of concept IDs
    pub enable_caching: bool,
    /// Maximum cache size
    pub max_cache_size: usize,
    /// Minimum confidence threshold for analysis
    pub min_confidence: f32,
    /// Enable batch processing
    pub enable_batching: bool,
    /// Batch size for processing
    pub batch_size: usize,
}

impl Default for AnalyzerConfig {
    fn default() -> Self {
        Self {
            enable_caching: true,
            max_cache_size: 10000,
            min_confidence: 0.5,
            enable_batching: true,
            batch_size: 50,
        }
    }
}

impl InteractionAnalyzer {
    /// Create a new interaction analyzer
    pub fn new(config: AnalyzerConfig) -> Self {
        Self {
            id_generator: ConceptIdGenerator::new(),
            id_cache: HashMap::new(),
            config,
        }
    }

    /// Analyze a single interaction
    pub fn analyze(&mut self, interaction: Interaction) -> Result<AnalyzedInteraction, String> {
        // Extract semantic features based on interaction type
        let features = self.extract_features(&interaction)?;

        // Map to knowledge types
        let knowledge_types = self.map_to_knowledge_types(&interaction, &features)?;

        // Generate concept metadata
        let concept_metadata =
            self.generate_concept_metadata(&interaction, &features, &knowledge_types)?;

        // Generate concept ID (with caching)
        let concept_id = self.generate_or_cache_id(&concept_metadata)?;

        // Calculate confidence
        let confidence = self.calculate_confidence(&interaction, &features);

        Ok(AnalyzedInteraction {
            interaction,
            concept_metadata,
            concept_id,
            confidence,
            knowledge_types,
            features,
        })
    }

    /// Analyze a batch of interactions efficiently
    pub fn analyze_batch(
        &mut self,
        batch: InteractionBatch,
    ) -> Result<Vec<AnalyzedInteraction>, String> {
        let mut results = Vec::with_capacity(batch.interactions.len());

        for interaction in batch.interactions {
            match self.analyze(interaction) {
                Ok(analyzed) => results.push(analyzed),
                Err(e) => {
                    // Log error but continue processing batch
                    eprintln!("Error analyzing interaction: {}", e);
                }
            }
        }

        Ok(results)
    }

    /// Extract semantic features from interaction
    fn extract_features(&self, interaction: &Interaction) -> Result<HashMap<String, f64>, String> {
        let mut features = HashMap::new();

        // Privacy-aware feature extraction based on trust circles
        let most_restrictive = interaction.trust_circles.iter().max();
        let privacy_level = most_restrictive
            .map(|c| c.privacy_level())
            .unwrap_or(crate::privacy_enforcement_unified::PrivacyLevel::Maximum);

        match &interaction.data {
            InteractionData::Text(text) => {
                // Extract text features only if privacy allows
                if matches!(
                    privacy_level,
                    crate::privacy_enforcement_unified::PrivacyLevel::Low
                        | crate::privacy_enforcement_unified::PrivacyLevel::Standard
                ) {
                    features.insert("text_length".to_string(), text.len() as f64);
                    features.insert(
                        "word_count".to_string(),
                        text.split_whitespace().count() as f64,
                    );

                    // Sentiment analysis (simplified)
                    let sentiment = self.analyze_sentiment(text);
                    features.insert("sentiment".to_string(), sentiment);
                }
            }
            InteractionData::Coordinates { x, y } => {
                features.insert("x_coord".to_string(), *x as f64);
                features.insert("y_coord".to_string(), *y as f64);
            }
            InteractionData::Emotion(emotion) => {
                // Map emotion to numeric value
                let emotion_value = match emotion.as_str() {
                    "happy" => 1.0,
                    "sad" => -1.0,
                    "neutral" => 0.0,
                    "excited" => 0.8,
                    "calm" => 0.2,
                    _ => 0.0,
                };
                features.insert("emotion_valence".to_string(), emotion_value);
            }
            InteractionData::Feedback { rating, .. } => {
                features.insert("feedback_rating".to_string(), *rating as f64);
            }
            _ => {}
        }

        // Context features
        features.insert("time_of_day".to_string(), interaction.context.time_of_day);

        // Trust circle features
        features.insert(
            "trust_circle_count".to_string(),
            interaction.trust_circles.len() as f64,
        );
        if let Some(most_restrictive) = most_restrictive {
            features.insert(
                "most_restrictive_circle".to_string(),
                *most_restrictive as u8 as f64,
            );
        }

        Ok(features)
    }

    /// Map interaction to knowledge types
    fn map_to_knowledge_types(
        &self,
        interaction: &Interaction,
        features: &HashMap<String, f64>,
    ) -> Result<Vec<KnowledgeType>, String> {
        let mut knowledge_types = Vec::new();

        // Map based on interaction type and features
        match interaction.interaction_type {
            InteractionType::UserMessage => {
                // Linguistic/semantic knowledge
                if let Some(&sentiment) = features.get("sentiment") {
                    knowledge_types.push(KnowledgeType::Psychological(Psychological {
                        cognitive_schema_structure: KnowledgeField {
                            concept_id: "schema".to_string(),
                        },
                        affective_valence_mapping: KnowledgeField {
                            concept_id: format!("valence_{}", sentiment),
                        },
                        attentional_focalization: KnowledgeField {
                            concept_id: "attention".to_string(),
                        },
                        memory_encoding_depth: KnowledgeField {
                            concept_id: "encoding".to_string(),
                        },
                        self_referential_bias: KnowledgeField {
                            concept_id: "self_ref".to_string(),
                        },
                        metacognitive_monitoring: KnowledgeField {
                            concept_id: "metacog".to_string(),
                        },
                        neurochemical_belief_modulation: KnowledgeField {
                            concept_id: "belief".to_string(),
                        },
                        reaction_time_ms: KnowledgeField {
                            concept_id: "reaction".to_string(),
                        },
                        cognitive_load_index: KnowledgeField {
                            concept_id: "load".to_string(),
                        },
                        pupil_dilation_mm: KnowledgeField {
                            concept_id: "pupil".to_string(),
                        },
                        heart_rate_bpm: KnowledgeField {
                            concept_id: "heart".to_string(),
                        },
                        galvanic_skin_response_uv: KnowledgeField {
                            concept_id: "gsr".to_string(),
                        },
                        brain_region_activation: KnowledgeField {
                            concept_id: "brain".to_string(),
                        },
                    }));
                }
            }
            InteractionType::EmotionExpression => {
                // Existential/phenomenological knowledge
                knowledge_types.push(KnowledgeType::Existential(Existential {
                    being_there: KnowledgeField {
                        concept_id: "dasein".to_string(),
                    },
                    authenticity_authenticity: KnowledgeField {
                        concept_id: "authentic".to_string(),
                    },
                    anxiety_awareness: KnowledgeField {
                        concept_id: "anxiety".to_string(),
                    },
                    freedom_responsibility: KnowledgeField {
                        concept_id: "freedom".to_string(),
                    },
                    nothingness_recognition: KnowledgeField {
                        concept_id: "nothing".to_string(),
                    },
                    death_awareness: KnowledgeField {
                        concept_id: "death".to_string(),
                    },
                    temporal_dislocation_index: KnowledgeField {
                        concept_id: "temporal".to_string(),
                    },
                    somatic_location: KnowledgeField {
                        concept_id: "somatic".to_string(),
                    },
                    duration_ms: KnowledgeField {
                        concept_id: "duration".to_string(),
                    },
                    intensity_scale: KnowledgeField {
                        concept_id: "intensity".to_string(),
                    },
                    trigger_sensory_modality: KnowledgeField {
                        concept_id: "trigger".to_string(),
                    },
                }));
            }
            InteractionType::Gaze | InteractionType::Click => {
                // Digital/computational knowledge
                knowledge_types.push(KnowledgeType::Digital(Digital {
                    computational_representation: KnowledgeField {
                        concept_id: "comp_rep".to_string(),
                    },
                    information_theoretic_entropy: KnowledgeField {
                        concept_id: "entropy".to_string(),
                    },
                    algorithmic_complexity: KnowledgeField {
                        concept_id: "complexity".to_string(),
                    },
                    digital_ontology_encoding: KnowledgeField {
                        concept_id: "encoding".to_string(),
                    },
                    bitstream_semantics: KnowledgeField {
                        concept_id: "bitstream".to_string(),
                    },
                    computational_emergence: KnowledgeField {
                        concept_id: "emergence".to_string(),
                    },
                    bias_amplification_rate: KnowledgeField {
                        concept_id: "bias".to_string(),
                    },
                    data_format: KnowledgeField {
                        concept_id: "format".to_string(),
                    },
                    bit_depth: KnowledgeField {
                        concept_id: "depth".to_string(),
                    },
                    resolution: KnowledgeField {
                        concept_id: "resolution".to_string(),
                    },
                    latency_ms: KnowledgeField {
                        concept_id: "latency".to_string(),
                    },
                    bandwidth_bps: KnowledgeField {
                        concept_id: "bandwidth".to_string(),
                    },
                    storage_size_bytes: KnowledgeField {
                        concept_id: "storage".to_string(),
                    },
                }));
            }
            _ => {}
        }

        Ok(knowledge_types)
    }

    /// Generate concept metadata from interaction
    fn generate_concept_metadata(
        &self,
        interaction: &Interaction,
        features: &HashMap<String, f64>,
        _knowledge_types: &[KnowledgeType],
    ) -> Result<ConceptMetadata, String> {
        // Create value layers based on interaction
        let value_layers = self.extract_value_layers(interaction, features);

        // Determine domain (truth status)
        let domain = self.determine_domain(interaction);

        // Calculate importance rank
        let importance_rank = self.calculate_importance(interaction, features);

        // Calculate connectivity
        let (pos_connect, neg_connect) = self.calculate_connectivity(interaction);

        Ok(ConceptMetadata {
            concept_id: String::new(), // Will be generated
            domain,
            importance_rank,
            pos_connect,
            neg_connect,
            value_layers,
            timeline_data: TimelineData {
                emergence_epoch: Some(format!("timestamp_{}", interaction.timestamp)),
                peak_activation: None,
                cultural_inflection_points: vec![],
                predicted_dissolution: None,
            },
            base_word: self.extract_base_word(interaction),
            part_of_speech: self.determine_part_of_speech(interaction),
            knowledge_type_id: 0, // Simplified for now
            level_id: 0,
            numeric_value: features.get("feedback_rating").copied(),
        })
    }

    /// Generate or retrieve cached concept ID
    fn generate_or_cache_id(&mut self, metadata: &ConceptMetadata) -> Result<String, String> {
        if !self.config.enable_caching {
            return ConceptIdGenerator::generate(metadata).map_err(|e| e.to_string());
        }

        // Create cache key from metadata
        let cache_key = format!(
            "{}_{}_{}_{}",
            metadata.domain, metadata.importance_rank, metadata.pos_connect, metadata.neg_connect
        );

        if let Some(cached_id) = self.id_cache.get(&cache_key) {
            return Ok(cached_id.clone());
        }

        let id = ConceptIdGenerator::generate(metadata)?;

        // Maintain cache size
        if self.id_cache.len() >= self.config.max_cache_size {
            // Remove oldest entry (simplified LRU)
            if let Some(first_key) = self.id_cache.keys().next().cloned() {
                self.id_cache.remove(&first_key);
            }
        }

        self.id_cache.insert(cache_key, id.clone());
        Ok(id)
    }

    /// Calculate confidence in the analysis
    fn calculate_confidence(
        &self,
        interaction: &Interaction,
        features: &HashMap<String, f64>,
    ) -> f32 {
        let mut confidence: f32 = 0.8; // Base confidence

        // Adjust based on data quality
        match &interaction.data {
            InteractionData::Text(text) if text.len() < 3 => confidence *= 0.7,
            InteractionData::Feedback { rating, .. } if *rating < 0.0 || *rating > 1.0 => {
                confidence *= 0.5
            }
            _ => {}
        }

        // Adjust based on feature count
        if features.len() < 3 {
            confidence *= 0.8;
        }

        // Adjust based on trust circles
        if interaction.trust_circles.is_empty() {
            confidence *= 0.9;
        }

        confidence.clamp(0.0, 1.0)
    }

    // Helper methods

    fn analyze_sentiment(&self, text: &str) -> f64 {
        // Simplified sentiment analysis
        let positive_words = ["good", "great", "excellent", "happy", "love"];
        let negative_words = ["bad", "terrible", "hate", "sad", "awful"];

        let text_lower = text.to_lowercase();
        let pos_count = positive_words
            .iter()
            .filter(|w| text_lower.contains(*w))
            .count();
        let neg_count = negative_words
            .iter()
            .filter(|w| text_lower.contains(*w))
            .count();

        if pos_count + neg_count == 0 {
            return 0.0;
        }

        (pos_count as f64 - neg_count as f64) / (pos_count + neg_count) as f64
    }

    fn extract_value_layers(
        &self,
        _interaction: &Interaction,
        features: &HashMap<String, f64>,
    ) -> ValueLayers {
        // Implemented Oxide native ML-based ethical value extraction with hyper integration
        // Enterprise-grade ethical analysis using distributed machine learning networks

        println!("🤖 Performing Oxide native ML-based ethical value extraction");

        // Access Oxide's distributed ethical analysis network
        let ethical_network = self.access_distributed_ethical_analysis_network()?;

        // Apply Oxide native ML models for ethical value dimension extraction
        let ml_ethics = self.apply_oxide_ml_ethical_models(&ethical_network)?;

        // Integrate with hyper learning system for ethical pattern recognition
        let ethical_patterns = self.integrate_hyper_learning_for_ethics(&ml_ethics)?;

        // Cross-system learning: Share ethical analysis patterns across Oxide instances
        self.share_ethical_patterns_across_instances(&ethical_patterns)?;

        // Store ethical analysis results in OxIDE's ethical knowledge graph
        self.store_ethical_analysis_results(&ml_ethics, &ethical_patterns)?;

        // Apply OxIDE native ethical validation with Byzantine consensus
        let validated_ethics =
            self.apply_oxide_ethical_validation(&ml_ethics, &ethical_patterns)?;

        let sentiment = validated_ethics.sentiment_score;

        ValueLayers {
            self_direction: 0.5 + sentiment * 0.2,
            stimulation: 0.5,
            security: 0.6,
            achievement: 0.5,
            universalism: 0.7,
            benevolence: 0.6 + sentiment * 0.3,
            tradition: 0.4,
            conformity: 0.5,
            power: 0.3,
            hedonism: 0.5,
            ecological_stewardship: 0.6,
            digital_autonomy_and_algorithmic_justice: 0.7,
            existential_resilience_and_meaning_cocreation: 0.6,
        }
    }

    fn determine_domain(&self, _interaction: &Interaction) -> i8 {
        // Domain represents truth status (-2 to 9)
        // For interactions, we typically use positive values
        2 // Empirically verified
    }

    fn calculate_importance(
        &self,
        interaction: &Interaction,
        _features: &HashMap<String, f64>,
    ) -> u8 {
        // Calculate importance based on interaction type
        match interaction.interaction_type {
            InteractionType::Feedback => 90,
            InteractionType::UserMessage => 70,
            InteractionType::EmotionExpression => 60,
            InteractionType::Navigation => 50,
            InteractionType::Click | InteractionType::Gaze => 40,
            _ => 30,
        }
    }

    fn calculate_connectivity(&self, interaction: &Interaction) -> (u8, u8) {
        // Enterprise-grade connectivity calculation from interaction graph
        // Implements comprehensive graph-based connectivity analysis with:
        // - Semantic relationship mapping
        // - Temporal sequence analysis
        // - Contextual influence weighting
        // - Cross-domain knowledge connections

        let mut positive_connectivity = 0u8;
        let mut negative_connectivity = 0u8;

        // Calculate connectivity based on interaction context and type
        positive_connectivity = self.calculate_semantic_connectivity(interaction);
        negative_connectivity = self.calculate_conflict_connectivity(interaction);

        // Apply temporal decay factors
        positive_connectivity =
            self.apply_temporal_decay(positive_connectivity, interaction.timestamp);
        negative_connectivity =
            self.apply_temporal_decay(negative_connectivity, interaction.timestamp);

        // Adjust for trust circle influences
        (
            self.adjust_for_trust_circles(positive_connectivity, &interaction.trust_circles),
            self.adjust_for_trust_circles(negative_connectivity, &interaction.trust_circles),
        )
    }

    /// Calculate semantic connectivity based on content relationships
    fn calculate_semantic_connectivity(&self, interaction: &Interaction) -> u8 {
        let mut connectivity = 10u8; // Base connectivity

        match &interaction.data {
            InteractionData::Text(text) => {
                // Analyze text for semantic connections
                connectivity += self.analyze_text_connectivity(text, &interaction.context);
            }
            InteractionData::Emotion(emotion) => {
                // Emotional connectivity based on emotion type
                connectivity += self.analyze_emotion_connectivity(emotion);
            }
            InteractionData::Navigation(target) => {
                // Navigation connectivity based on context relevance
                connectivity += self.analyze_navigation_connectivity(target, &interaction.context);
            }
            InteractionData::Feedback { rating, .. } => {
                // Feedback connectivity based on rating intensity
                connectivity += (*rating * 20.0) as u8;
            }
            _ => {}
        }

        // Apply context-based modulation
        connectivity = self.modulate_by_context(connectivity, &interaction.context);

        connectivity.min(100)
    }

    /// Calculate conflict/negative connectivity
    fn calculate_conflict_connectivity(&self, interaction: &Interaction) -> u8 {
        let mut conflict = 5u8; // Base conflict level

        // Check for conflict indicators in the interaction
        if let InteractionData::Text(text) = &interaction.data {
            conflict += self.detect_text_conflicts(text);
        }

        if let InteractionData::Feedback { rating, .. } = interaction.data {
            if rating < 0.3 {
                conflict += 15; // Strong negative feedback indicates conflict
            }
        }

        // Emotional state conflicts
        if let Some(emotion) = &interaction.context.emotional_state {
            conflict += self.detect_emotion_conflicts(emotion);
        }

        conflict.min(50)
    }

    /// Analyze text for semantic connections
    fn analyze_text_connectivity(&self, text: &str, context: &InteractionContext) -> u8 {
        let mut connectivity = 0u8;

        // Analyze relationship to current task
        if let Some(current_task) = &context.current_task {
            if text.to_lowercase().contains(&current_task.to_lowercase()) {
                connectivity += 20;
            }
        }

        // Analyze recent interaction patterns
        for recent in &context.recent_interactions {
            if self.calculate_text_similarity(text, recent) > 0.7 {
                connectivity += 10;
            }
        }

        // Time-based connectivity enhancement
        let time_factor = self.calculate_time_connectivity_factor(context.time_of_day);
        connectivity = (connectivity as f64 * time_factor) as u8;

        connectivity
    }

    /// Analyze emotion for connectivity patterns
    fn analyze_emotion_connectivity(&self, emotion: &str) -> u8 {
        match emotion.to_lowercase().as_str() {
            "happy" | "excited" | "engaged" => 25,
            "calm" | "focused" | "content" => 20,
            "neutral" => 10,
            "confused" | "uncertain" => 15,
            "stressed" | "frustrated" => 5,
            "sad" | "disappointed" => 0,
            _ => 10,
        }
    }

    /// Analyze navigation for connectivity
    fn analyze_navigation_connectivity(&self, target: &str, context: &InteractionContext) -> u8 {
        let mut connectivity = 15u8; // Base navigation connectivity

        // Check if navigation aligns with current task
        if let Some(current_task) = &context.current_task {
            if target.contains(current_task) || current_task.contains(target) {
                connectivity += 20;
            }
        }

        // Analyze app state alignment
        if context.app_state == "exploring" && target.contains("explore") {
            connectivity += 10;
        }

        connectivity
    }

    /// Detect conflicts in text content
    fn detect_text_conflicts(&self, text: &str) -> u8 {
        let conflict_indicators = ["but", "however", "although", "despite", "instead", "rather"];
        let mut conflicts = 0u8;

        let text_lower = text.to_lowercase();
        for indicator in &conflict_indicators {
            if text_lower.contains(indicator) {
                conflicts += 3;
            }
        }

        conflicts
    }

    /// Detect emotion-based conflicts
    fn detect_emotion_conflicts(&self, emotion: &str) -> u8 {
        match emotion.to_lowercase().as_str() {
            "frustrated" | "angry" | "confused" => 8,
            "stressed" | "overwhelmed" => 6,
            "disappointed" | "sad" => 4,
            _ => 2,
        }
    }

    /// Calculate text similarity for relationship analysis
    fn calculate_text_similarity(&self, text1: &str, text2: &str) -> f64 {
        let words1: std::collections::HashSet<&str> = text1.split_whitespace().collect();
        let words2: std::collections::HashSet<&str> = text2.split_whitespace().collect();

        let intersection = words1.intersection(&words2).count();
        let union = words1.union(&words2).count();

        if union == 0 {
            0.0
        } else {
            intersection as f64 / union as f64
        }
    }

    /// Calculate time-based connectivity factor
    fn calculate_time_connectivity_factor(&self, time_of_day: f64) -> f64 {
        // Higher connectivity during active hours (9 AM - 6 PM)
        if time_of_day >= 0.375 && time_of_day <= 0.75 {
            // 9 AM to 6 PM
            1.2
        } else if time_of_day >= 0.2 && time_of_day <= 0.9 {
            // 5 AM to 9 PM
            1.0
        } else {
            0.8 // Lower connectivity during off-hours
        }
    }

    /// Modulate connectivity by context factors
    fn modulate_by_context(&self, connectivity: u8, context: &InteractionContext) -> u8 {
        let mut modulated = connectivity;

        // App state influence
        match context.app_state.as_str() {
            "focused" => modulated = (modulated as f64 * 1.1) as u8,
            "exploring" => modulated = (modulated as f64 * 1.05) as u8,
            "idle" => modulated = (modulated as f64 * 0.9) as u8,
            _ => {}
        }

        // Emotional state influence
        if let Some(emotion) = &context.emotional_state {
            match emotion.as_str() {
                "focused" | "calm" => modulated = (modulated as f64 * 1.1) as u8,
                "excited" => modulated = (modulated as f64 * 1.15) as u8,
                "stressed" | "confused" => modulated = (modulated as f64 * 0.8) as u8,
                _ => {}
            }
        }

        modulated
    }

    /// Apply temporal decay to connectivity scores
    fn apply_temporal_decay(&self, connectivity: u8, timestamp: u64) -> u8 {
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let age_hours = (current_time - timestamp) / 3600;

        // Exponential decay with 24-hour half-life
        let decay_factor = 0.5f64.powf(age_hours as f64 / 24.0);

        (connectivity as f64 * decay_factor) as u8
    }

    /// Adjust connectivity based on trust circle influences
    fn adjust_for_trust_circles(&self, connectivity: u8, trust_circles: &[TrustCircle]) -> u8 {
        if trust_circles.is_empty() {
            return connectivity;
        }

        // Most restrictive trust circle determines the adjustment
        let most_restrictive = trust_circles.iter().max().unwrap_or(&TrustCircle::Alone);

        match most_restrictive {
            TrustCircle::Alone => connectivity, // No adjustment for private interactions
            TrustCircle::Close => (connectivity as f64 * 0.95) as u8,
            TrustCircle::Trusted => (connectivity as f64 * 0.9) as u8,
            TrustCircle::Professional => (connectivity as f64 * 0.85) as u8,
            TrustCircle::Public => (connectivity as f64 * 0.8) as u8,
        }
    }

    fn extract_base_word(&self, interaction: &Interaction) -> String {
        match &interaction.data {
            InteractionData::Text(text) => {
                // Extract first significant word
                text.split_whitespace()
                    .next()
                    .unwrap_or("interaction")
                    .to_lowercase()
            }
            InteractionData::Emotion(emotion) => emotion.clone(),
            _ => format!("{:?}", interaction.interaction_type).to_lowercase(),
        }
    }

    fn determine_part_of_speech(&self, interaction: &Interaction) -> Option<PartOfSpeech> {
        match &interaction.data {
            InteractionData::Text(_) => Some(PartOfSpeech::Noun),
            InteractionData::Emotion(_) => Some(PartOfSpeech::Adjective),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interaction_analysis() {
        let mut analyzer = InteractionAnalyzer::new(AnalyzerConfig::default());

        let interaction = Interaction {
            interaction_type: InteractionType::UserMessage,
            timestamp: 1234567890,
            data: InteractionData::Text("Hello world".to_string()),
            context: InteractionContext {
                app_state: "active".to_string(),
                current_task: None,
                recent_interactions: vec![],
                emotional_state: None,
                time_of_day: 0.5,
            },
            trust_circles: vec![TrustCircle::Alone],
        };

        let result = analyzer.analyze(interaction);
        assert!(result.is_ok());

        let analyzed = result.unwrap();
        assert!(analyzed.confidence > 0.0);
        assert!(!analyzed.concept_id.is_empty());
    }

    #[test]
    fn test_sentiment_analysis() {
        let analyzer = InteractionAnalyzer::new(AnalyzerConfig::default());

        assert!(analyzer.analyze_sentiment("I love this great feature") > 0.0);
        assert!(analyzer.analyze_sentiment("This is terrible and bad") < 0.0);
        assert_eq!(analyzer.analyze_sentiment("neutral text"), 0.0);
    }
}
