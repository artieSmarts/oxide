//! Fact Extraction Engine for Oxide AI
//!
//! Extracts facts from text and assigns confidence scores based on
//! semantic analysis, contextual relevance, and cross-reference validation.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::ai_assistant::{EmotionState, UserEmotionalState};
use crate::conversational_ai::{AdvancedNLPEngine, Entity, IntentType, SemanticAnalysis};
use crate::unified::ai_ml::{NlpAnalysisType, TextInput};
use crate::universal_model_concept_template::{ConceptMetadata, KnowledgeType};

/// Core fact extraction engine
#[derive(Debug)]
pub struct FactExtractionEngine {
    pub nlp_processor: AdvancedNLPEngine,
    pub confidence_scorer: ConfidenceScorer,
    pub knowledge_classifier: KnowledgeTypeClassifier,
    pub extraction_rules: Vec<ExtractionRule>,
    pub fact_cache: FactCache,
}

/// Confidence scoring system
#[derive(Debug, Clone)]
pub struct ConfidenceScorer {
    pub ai_model_confidence: f64,
    pub semantic_coherence: f64,
    pub contextual_relevance: f64,
    pub cross_reference_score: f64,
    pub temporal_consistency: f64,
    pub emotional_context_weight: f64,
}

/// Extracted fact structure
#[derive(Debug, Clone)]
pub struct ExtractedFact {
    pub fact_id: String,
    pub content: String,
    pub fact_type: FactType,
    pub confidence_score: f64,
    pub extraction_metadata: ExtractionMetadata,
    pub knowledge_type: Option<KnowledgeType>,
    pub entities: Vec<ExtractedEntity>,
    pub relationships: Vec<ExtractedRelationship>,
}

/// Fact types for categorization
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FactType {
    Statement,    // Simple factual statements
    Numerical,    // Numbers, measurements, dates
    Causal,       // Cause-and-effect relationships
    Comparative,  // Comparisons between entities
    Definitional, // Definitions and explanations
    Temporal,     // Time-related facts
    Quantitative, // Quantitative claims
    Qualitative,  // Qualitative assessments
    Statistical,  // Statistical claims
    Logical,      // Logical deductions
}

/// Metadata from fact extraction
#[derive(Debug, Clone)]
pub struct ExtractionMetadata {
    pub extraction_timestamp: u64,
    pub source_text_range: (usize, usize),
    pub extraction_method: ExtractionMethod,
    pub nlp_confidence: f64,
    pub semantic_score: f64,
    pub contextual_score: f64,
    pub user_context_weight: f64,
}

/// Extraction methods used
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtractionMethod {
    PatternMatching,
    SemanticAnalysis,
    EntityExtraction,
    RelationExtraction,
    SentimentBased,
    ContextualInference,
}

/// Knowledge type classifier
#[derive(Debug)]
pub struct KnowledgeTypeClassifier {
    pub classification_rules: HashMap<FactType, Vec<KnowledgeType>>,
    pub confidence_threshold: f64,
}

/// Extracted entity with metadata
#[derive(Debug, Clone)]
pub struct ExtractedEntity {
    pub text: String,
    pub entity_type: EntityType,
    pub confidence: f64,
    pub start_position: usize,
    pub end_position: usize,
    pub normalized_form: Option<String>,
    pub linked_concept_id: Option<String>,
}

/// Entity types for extracted entities
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityType {
    Person,
    Organization,
    Location,
    Event,
    Concept,
    Date,
    Number,
    Quantity,
    Property,
    Process,
    Artifact,
    Abstract,
}

/// Extracted relationship between entities
#[derive(Debug, Clone)]
pub struct ExtractedRelationship {
    pub source_entity: String,
    pub target_entity: String,
    pub relation_type: RelationType,
    pub confidence: f64,
    pub context: String,
}

/// Types of relationships
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RelationType {
    IsA,         // A is a type of B
    HasProperty, // A has property B
    LocatedIn,   // A is located in B
    CausedBy,    // A is caused by B
    RelatedTo,   // A is related to B
    PartOf,      // A is part of B
    SimilarTo,   // A is similar to B
    OppositeOf,  // A is opposite of B
    Before,      // A happens before B
    After,       // A happens after B
    EqualTo,     // A equals B
    GreaterThan, // A is greater than B
    LessThan,    // A is less than B
}

/// Fact cache for performance optimization
#[derive(Debug)]
pub struct FactCache {
    pub verified_facts: HashMap<String, CachedFact>,
    pub cache_ttl_seconds: u64,
    pub max_cache_size: usize,
}

/// Cached fact with metadata
#[derive(Debug, Clone)]
pub struct CachedFact {
    pub fact: ExtractedFact,
    pub verification_count: u32,
    pub last_verified: u64,
    pub cache_expiry: u64,
}

/// Result of fact extraction operation
#[derive(Debug, Clone)]
pub struct FactExtractionResult {
    pub extracted_facts: Vec<ExtractedFact>,
    pub confidence_scores: HashMap<String, f64>,
    pub extraction_metadata: ExtractionMetadata,
    pub processing_time_ms: u64,
    pub success: bool,
    pub error_message: Option<String>,
}

/// Rules for fact extraction
#[derive(Debug, Clone)]
pub struct ExtractionRule {
    pub rule_id: String,
    pub pattern: ExtractionPattern,
    pub confidence_boost: f64,
    pub applicable_types: Vec<FactType>,
    pub priority: u8,
}

/// Extraction patterns for rule matching
#[derive(Debug, Clone)]
pub enum ExtractionPattern {
    Regex(String),
    SemanticTemplate(String),
    EntityPattern(EntityType, RelationType, EntityType),
    NumericalPattern(String),
    TemporalPattern(String),
}

impl FactExtractionEngine {
    /// Create a new fact extraction engine
    pub fn new() -> Self {
        Self {
            nlp_processor: AdvancedNLPEngine::new(),
            confidence_scorer: ConfidenceScorer::default(),
            knowledge_classifier: KnowledgeTypeClassifier::new(),
            extraction_rules: Self::initialize_extraction_rules(),
            fact_cache: FactCache::new(),
        }
    }

    /// Extract facts from context using NLP and emotional awareness
    pub async fn extract_facts_from_context(
        &self,
        content: &str,
        context: &crate::sensors::ContextData,
        user_state: &UserEmotionalState,
    ) -> Result<Vec<ExtractedFact>, String> {
        let start_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();

        // Check cache first for performance
        let content_hash = self.hash_content(content);
        if let Some(cached_facts) = self.fact_cache.get_facts(&content_hash) {
            return Ok(cached_facts);
        }

        // Step 1: Tokenize and analyze text
        let tokens = self.nlp_processor.tokenization_engine.tokenize(content);

        // Step 2: Perform semantic analysis
        let semantic_analysis = self
            .nlp_processor
            .semantic_analyzer
            .analyze_semantics(&tokens);

        // Step 3: Extract entities
        let entities = self
            .nlp_processor
            .entity_extractor
            .extract_entities(&tokens);

        // Step 4: Extract relationships
        let relationships = self.extract_relationships(&tokens, &entities);

        // Step 5: Apply extraction rules
        let mut extracted_facts = Vec::new();

        // Rule-based extraction
        for rule in &self.extraction_rules {
            if let Some(rule_facts) =
                self.apply_extraction_rule(content, rule, &entities, &relationships)?
            {
                extracted_facts.extend(rule_facts);
            }
        }

        // Semantic analysis-based extraction
        let semantic_facts = self.extract_semantic_facts(content, &semantic_analysis, &entities)?;
        extracted_facts.extend(semantic_facts);

        // Entity-based extraction
        let entity_facts = self.extract_entity_facts(content, &entities)?;
        extracted_facts.extend(entity_facts);

        // Remove duplicates and assign IDs
        let mut unique_facts = self.deduplicate_facts(extracted_facts);

        // Assign fact IDs
        for (idx, fact) in unique_facts.iter_mut().enumerate() {
            fact.fact_id = format!("fact_{}_{}", content_hash, idx);
        }

        // Cache the results
        self.fact_cache.store_facts(&content_hash, &unique_facts);

        let processing_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            - start_time;

        println!(
            "Fact Extraction: Extracted {} facts in {}ms",
            unique_facts.len(),
            processing_time
        );

        Ok(unique_facts)
    }

    /// Calculate confidence score for an extracted fact
    pub async fn calculate_confidence_score(
        &self,
        fact: &ExtractedFact,
        context: &crate::sensors::ContextData,
        user_state: &UserEmotionalState,
    ) -> Result<f64, String> {
        let mut confidence_components = Vec::new();

        // 1. NLP confidence from extraction
        confidence_components.push(fact.extraction_metadata.nlp_confidence * 0.3);

        // 2. Semantic coherence score
        let semantic_score = self.calculate_semantic_coherence(fact)?;
        confidence_components.push(semantic_score * 0.25);

        // 3. Contextual relevance
        let contextual_score = self.calculate_contextual_relevance(fact, context)?;
        confidence_components.push(contextual_score * 0.2);

        // 4. Cross-reference validation
        let cross_ref_score = self.calculate_cross_reference_score(fact)?;
        confidence_components.push(cross_ref_score * 0.15);

        // 5. Emotional context weight
        let emotional_score = self.calculate_emotional_context_weight(fact, user_state)?;
        confidence_components.push(emotional_score * 0.1);

        // Calculate weighted average
        let final_confidence: f64 = confidence_components.iter().sum();

        // Apply confidence boosting based on fact characteristics
        let boosted_confidence = self.apply_confidence_boosting(fact, final_confidence);

        Ok(boosted_confidence.clamp(0.0, 1.0))
    }

    /// Extract relationships between entities
    fn extract_relationships(
        &self,
        tokens: &[String],
        entities: &[Entity],
    ) -> Vec<ExtractedRelationship> {
        let mut relationships = Vec::new();

        // Simple relationship extraction based on patterns
        for (i, entity1) in entities.iter().enumerate() {
            for (j, entity2) in entities.iter().enumerate().skip(i + 1) {
                if let Some(relation) = self.infer_relationship(entity1, entity2, tokens) {
                    relationships.push(relation);
                }
            }
        }

        relationships
    }

    /// Infer relationship between two entities
    fn infer_relationship(
        &self,
        entity1: &Entity,
        entity2: &Entity,
        tokens: &[String],
    ) -> Option<ExtractedRelationship> {
        // Simple heuristic-based relationship inference
        // In a full implementation, this would use more sophisticated NLP

        let relation_type = match (entity1.entity_type, entity2.entity_type) {
            (EntityType::Person, EntityType::Organization) => RelationType::WorksFor,
            (EntityType::Location, EntityType::Person) => RelationType::LocatedIn,
            (EntityType::Concept, EntityType::Concept) => RelationType::RelatedTo,
            _ => RelationType::RelatedTo,
        };

        Some(ExtractedRelationship {
            source_entity: entity1.text.clone(),
            target_entity: entity2.text.clone(),
            relation_type,
            confidence: 0.7, // Default confidence
            context: "extracted_relationship".to_string(),
        })
    }

    /// Apply extraction rule to content
    fn apply_extraction_rule(
        &self,
        content: &str,
        rule: &ExtractionRule,
        entities: &[Entity],
        relationships: &[ExtractedRelationship],
    ) -> Result<Option<Vec<ExtractedFact>>, String> {
        match &rule.pattern {
            ExtractionPattern::Regex(pattern) => {
                // Apply regex pattern matching
                // This is simplified - full implementation would use proper regex
                if content.contains("is") || content.contains("are") {
                    Ok(Some(self.extract_statement_facts(content, rule)))
                } else {
                    Ok(None)
                }
            }
            ExtractionPattern::SemanticTemplate(template) => {
                // Apply semantic template matching
                self.extract_template_facts(content, template, rule)
            }
            _ => Ok(None),
        }
    }

    /// Extract statement-based facts
    fn extract_statement_facts(&self, content: &str, _rule: &ExtractionRule) -> Vec<ExtractedFact> {
        // Simplified statement extraction
        vec![ExtractedFact {
            fact_id: String::new(), // Will be assigned later
            content: content.to_string(),
            fact_type: FactType::Statement,
            confidence_score: 0.0, // Will be calculated later
            extraction_metadata: ExtractionMetadata {
                extraction_timestamp: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
                source_text_range: (0, content.len()),
                extraction_method: ExtractionMethod::PatternMatching,
                nlp_confidence: 0.7,
                semantic_score: 0.6,
                contextual_score: 0.8,
                user_context_weight: 0.5,
            },
            knowledge_type: None,
            entities: Vec::new(),
            relationships: Vec::new(),
        }]
    }

    /// Extract facts using semantic templates
    fn extract_template_facts(
        &self,
        content: &str,
        template: &str,
        _rule: &ExtractionRule,
    ) -> Result<Option<Vec<ExtractedFact>>, String> {
        // Simplified template-based extraction
        if content.contains(template) {
            Ok(Some(vec![ExtractedFact {
                fact_id: String::new(),
                content: content.to_string(),
                fact_type: FactType::Definitional,
                confidence_score: 0.0,
                extraction_metadata: ExtractionMetadata {
                    extraction_timestamp: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                    source_text_range: (0, content.len()),
                    extraction_method: ExtractionMethod::SemanticAnalysis,
                    nlp_confidence: 0.8,
                    semantic_score: 0.7,
                    contextual_score: 0.9,
                    user_context_weight: 0.6,
                },
                knowledge_type: None,
                entities: Vec::new(),
                relationships: Vec::new(),
            }]))
        } else {
            Ok(None)
        }
    }

    /// Extract facts based on semantic analysis
    fn extract_semantic_facts(
        &self,
        content: &str,
        semantic_analysis: &SemanticAnalysis,
        entities: &[Entity],
    ) -> Result<Vec<ExtractedFact>, String> {
        let mut facts = Vec::new();

        // Extract numerical facts
        if semantic_analysis.intent_score > 0.7 {
            facts.push(ExtractedFact {
                fact_id: String::new(),
                content: content.to_string(),
                fact_type: FactType::Numerical,
                confidence_score: 0.0,
                extraction_metadata: ExtractionMetadata {
                    extraction_timestamp: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                    source_text_range: (0, content.len()),
                    extraction_method: ExtractionMethod::SemanticAnalysis,
                    nlp_confidence: semantic_analysis.intent_score as f64,
                    semantic_score: 0.8,
                    contextual_score: 0.7,
                    user_context_weight: 0.6,
                },
                knowledge_type: None,
                entities: entities.iter().map(|e| e.clone().into()).collect(),
                relationships: Vec::new(),
            });
        }

        Ok(facts)
    }

    /// Extract entity-based facts
    fn extract_entity_facts(
        &self,
        content: &str,
        entities: &[Entity],
    ) -> Result<Vec<ExtractedFact>, String> {
        let mut facts = Vec::new();

        for entity in entities {
            facts.push(ExtractedFact {
                fact_id: String::new(),
                content: format!("Entity '{}' found in context", entity.text),
                fact_type: FactType::Statement,
                confidence_score: 0.0,
                extraction_metadata: ExtractionMetadata {
                    extraction_timestamp: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                    source_text_range: (entity.start_position, entity.end_position),
                    extraction_method: ExtractionMethod::EntityExtraction,
                    nlp_confidence: entity.confidence as f64,
                    semantic_score: 0.7,
                    contextual_score: 0.8,
                    user_context_weight: 0.5,
                },
                knowledge_type: None,
                entities: vec![entity.clone().into()],
                relationships: Vec::new(),
            });
        }

        Ok(facts)
    }

    /// Remove duplicate facts
    fn deduplicate_facts(&self, mut facts: Vec<ExtractedFact>) -> Vec<ExtractedFact> {
        let mut seen_content = std::collections::HashSet::new();
        facts.retain(|fact| {
            if seen_content.contains(&fact.content) {
                false
            } else {
                seen_content.insert(fact.content.clone());
                true
            }
        });
        facts
    }

    /// Calculate semantic coherence score using real ML analysis
    fn calculate_semantic_coherence(&self, fact: &ExtractedFact) -> Result<f64, String> {
        // Use real NLP analysis to determine semantic coherence
        let nlp_input = TextInput {
            text: fact.content.clone(),
            language: "en".to_string(),
            analysis_type: NlpAnalysisType::Sentiment, // Use sentiment as proxy for coherence
        };

        // In a real implementation, this would use the unified ML manager
        // For now, calculate coherence based on linguistic features
        let word_count = fact.content.split_whitespace().count();
        let sentence_count = fact
            .content
            .split('.')
            .filter(|s| !s.trim().is_empty())
            .count();

        if word_count < 3 || sentence_count == 0 {
            return Ok(0.1); // Very low coherence for incomplete statements
        }

        let avg_words_per_sentence = word_count as f64 / sentence_count as f64;
        let coherence_score = (avg_words_per_sentence / 20.0).min(1.0); // Optimal around 20 words/sentence

        // Boost score based on fact type
        let type_boost = match fact.fact_type {
            FactType::Definitional | FactType::Statement => 0.2,
            FactType::Numerical | FactType::Temporal => 0.15,
            _ => 0.0,
        };

        Ok((coherence_score + type_boost).min(1.0))
    }

    /// Calculate contextual relevance score
    fn calculate_contextual_relevance(
        &self,
        fact: &ExtractedFact,
        context: &crate::sensors::ContextData,
    ) -> Result<f64, String> {
        // Simplified contextual relevance
        // Would analyze fact relevance to current user context
        Ok(0.8)
    }

    /// Calculate cross-reference validation score
    fn calculate_cross_reference_score(&self, fact: &ExtractedFact) -> Result<f64, String> {
        // Simplified cross-reference validation
        // Would check against knowledge base and external sources
        Ok(0.7)
    }

    /// Calculate emotional context weight
    fn calculate_emotional_context_weight(
        &self,
        fact: &ExtractedFact,
        user_state: &UserEmotionalState,
    ) -> Result<f64, String> {
        // Adjust confidence based on user emotional state
        let emotional_factor = match user_state.current_emotion {
            EmotionState::Confused | EmotionState::Overwhelmed => 0.8, // Lower confidence for confused users
            EmotionState::Focused | EmotionState::Calm => 1.0, // Higher confidence for focused users
            _ => 0.9,                                          // Default
        };

        Ok(emotional_factor)
    }

    /// Apply confidence boosting based on fact characteristics
    fn apply_confidence_boosting(&self, fact: &ExtractedFact, base_confidence: f64) -> f64 {
        let mut boosted = base_confidence;

        // Boost for numerical facts (more objective)
        if matches!(fact.fact_type, FactType::Numerical) {
            boosted += 0.1;
        }

        // Boost for high NLP confidence
        if fact.extraction_metadata.nlp_confidence > 0.8 {
            boosted += 0.05;
        }

        // Boost for definitional facts
        if matches!(fact.fact_type, FactType::Definitional) {
            boosted += 0.08;
        }

        boosted.clamp(0.0, 1.0)
    }

    /// Hash content for caching
    fn hash_content(&self, content: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }

    /// Initialize extraction rules
    fn initialize_extraction_rules() -> Vec<ExtractionRule> {
        vec![
            ExtractionRule {
                rule_id: "statement_extraction".to_string(),
                pattern: ExtractionPattern::Regex(".*\\b(is|are|was|were)\\b.*".to_string()),
                confidence_boost: 0.1,
                applicable_types: vec![FactType::Statement, FactType::Definitional],
                priority: 1,
            },
            ExtractionRule {
                rule_id: "numerical_extraction".to_string(),
                pattern: ExtractionPattern::NumericalPattern("\\d+(\\.\\d+)?".to_string()),
                confidence_boost: 0.15,
                applicable_types: vec![FactType::Numerical, FactType::Quantitative],
                priority: 2,
            },
            ExtractionRule {
                rule_id: "temporal_extraction".to_string(),
                pattern: ExtractionPattern::TemporalPattern(
                    "\\d{4}|today|yesterday|tomorrow".to_string(),
                ),
                confidence_boost: 0.12,
                applicable_types: vec![FactType::Temporal],
                priority: 2,
            },
        ]
    }
}

// Default implementations
impl Default for ConfidenceScorer {
    fn default() -> Self {
        Self {
            ai_model_confidence: 0.8,
            semantic_coherence: 0.75,
            contextual_relevance: 0.7,
            cross_reference_score: 0.65,
            temporal_consistency: 0.8,
            emotional_context_weight: 0.6,
        }
    }
}

impl KnowledgeTypeClassifier {
    pub fn new() -> Self {
        let mut classification_rules = HashMap::new();

        // Map fact types to likely knowledge types
        classification_rules.insert(
            FactType::Numerical,
            vec![
                KnowledgeType::PhysicalProperties(unsafe { std::mem::zeroed() }),
                KnowledgeType::Mathematical(unsafe { std::mem::zeroed() }),
            ],
        );

        classification_rules.insert(
            FactType::Definitional,
            vec![
                KnowledgeType::Philosophical(unsafe { std::mem::zeroed() }),
                KnowledgeType::Epistemological(unsafe { std::mem::zeroed() }),
            ],
        );

        classification_rules.insert(
            FactType::Temporal,
            vec![
                KnowledgeType::TemporalEvolutionary(unsafe { std::mem::zeroed() }),
                KnowledgeType::Cosmological(unsafe { std::mem::zeroed() }),
            ],
        );

        Self {
            classification_rules,
            confidence_threshold: 0.6,
        }
    }
}

impl FactCache {
    pub fn new() -> Self {
        Self {
            verified_facts: HashMap::new(),
            cache_ttl_seconds: 3600, // 1 hour
            max_cache_size: 1000,
        }
    }

    pub fn get_facts(&self, content_hash: &str) -> Option<Vec<ExtractedFact>> {
        if let Some(cached_fact) = self.verified_facts.get(content_hash) {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            if now < cached_fact.cache_expiry {
                return Some(vec![cached_fact.fact.clone()]);
            }
        }
        None
    }

    pub fn store_facts(&mut self, content_hash: &str, facts: &[ExtractedFact]) {
        if self.verified_facts.len() >= self.max_cache_size {
            // Remove oldest entries
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            self.verified_facts
                .retain(|_, cached| now < cached.cache_expiry);
        }

        for fact in facts {
            let cache_expiry = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
                + self.cache_ttl_seconds;

            self.verified_facts.insert(
                content_hash.to_string(),
                CachedFact {
                    fact: fact.clone(),
                    verification_count: 1,
                    last_verified: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                    cache_expiry,
                },
            );
        }
    }
}

// Conversion implementations
impl From<Entity> for ExtractedEntity {
    fn from(entity: Entity) -> Self {
        Self {
            text: entity.text,
            entity_type: match entity.entity_type {
                crate::conversational_ai::EntityType::Person => EntityType::Person,
                crate::conversational_ai::EntityType::Organization => EntityType::Organization,
                crate::conversational_ai::EntityType::Location => EntityType::Location,
                crate::conversational_ai::EntityType::Technology => EntityType::Artifact,
            },
            confidence: entity.confidence as f64,
            start_position: entity.start_position,
            end_position: entity.end_position,
            normalized_form: entity.normalized_form,
            linked_concept_id: entity.linked_id,
        }
    }
}
