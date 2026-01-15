/// Natural Language Processing Engine for Conversational AI
/// Enhanced query understanding and intent recognition
use crate::conversational_ai::{ConnectionType, Intent, NarrativeStyle};
use crate::sensors::ContextData;
use std::collections::HashMap;

/// Enhanced NLP engine for conversational understanding
pub struct NLPEngine {
    pub intent_classifier: IntentClassifier,
    pub entity_recognizer: EntityRecognizer,
    pub sentiment_analyzer: SentimentAnalyzer,
    pub topic_extractor: TopicExtractor,
    pub context_analyzer: ContextAnalyzer,
    pub conversation_patterns: ConversationPatterns,
}

/// Intent classification with confidence scoring
pub struct IntentClassifier {
    pub intent_patterns: HashMap<String, IntentPattern>,
    pub context_weights: HashMap<String, f64>,
    pub confidence_thresholds: HashMap<Intent, f64>,
}

/// Pattern for recognizing intents
#[derive(Debug, Clone)]
pub struct IntentPattern {
    pub keywords: Vec<String>,
    pub phrases: Vec<String>,
    pub context_indicators: Vec<String>,
    pub confidence_weight: f64,
    pub intent_type: Intent,
}

/// Entity recognition for extracting key information
pub struct EntityRecognizer {
    pub entity_types: HashMap<String, EntityType>,
    pub extraction_patterns: Vec<ExtractionPattern>,
    pub named_entity_recognition: NamedEntityRecognition,
}

/// Types of entities that can be extracted
#[derive(Debug, Clone)]
pub enum EntityType {
    Topic,
    Person,
    Organization,
    Location,
    Concept,
    TechnicalTerm,
    TimeExpression,
    NumericValue,
}

/// Pattern for extracting entities
#[derive(Debug, Clone)]
pub struct ExtractionPattern {
    pub pattern: String,
    pub entity_type: EntityType,
    pub confidence: f64,
    pub context_dependent: bool,
}

/// Named entity recognition system
pub struct NamedEntityRecognition {
    pub entity_database: HashMap<String, EntityInfo>,
    pub recognition_rules: Vec<RecognitionRule>,
    pub disambiguation: EntityDisambiguation,
}

/// Information about recognized entities
#[derive(Debug, Clone)]
pub struct EntityInfo {
    pub name: String,
    pub entity_type: EntityType,
    pub aliases: Vec<String>,
    pub description: String,
    pub relevance_score: f64,
}

/// Rule for recognizing named entities
#[derive(Debug, Clone)]
pub struct RecognitionRule {
    pub pattern: String,
    pub entity_type: EntityType,
    pub priority: f64,
    pub context_constraints: Vec<String>,
}

/// Entity disambiguation for handling ambiguity
pub struct EntityDisambiguation {
    pub ambiguity_rules: Vec<AmbiguityRule>,
    pub context_weights: HashMap<String, f64>,
    pub similarity_threshold: f64,
}

/// Rule for disambiguating entities
#[derive(Debug, Clone)]
pub struct AmbiguityRule {
    pub ambiguous_terms: Vec<String>,
    pub disambiguation_context: Vec<String>,
    pub resolution_strategy: ResolutionStrategy,
}

/// Strategy for resolving ambiguity
#[derive(Debug, Clone)]
pub enum ResolutionStrategy {
    ContextBased,
    FrequencyBased,
    SimilarityBased,
    UserPreference,
}

/// Sentiment analysis for emotional tone
pub struct SentimentAnalyzer {
    pub emotion_keywords: HashMap<String, f64>,
    pub intensity_modifiers: HashMap<String, f64>,
    pub negation_patterns: Vec<String>,
    pub context_emotions: HashMap<String, EmotionalContext>,
}

/// Emotional context for sentiment analysis
#[derive(Debug, Clone)]
pub struct EmotionalContext {
    pub primary_emotion: String,
    pub intensity: f64,
    pub context_keywords: Vec<String>,
    pub related_emotions: Vec<String>,
}

/// Topic extraction from conversational input
pub struct TopicExtractor {
    pub topic_keywords: HashMap<String, TopicInfo>,
    pub topic_relationships: HashMap<String, Vec<String>>,
    pub extraction_algorithms: Vec<Box<dyn TopicExtraction>>,
}

/// Information about extractable topics
#[derive(Debug, Clone)]
pub struct TopicInfo {
    pub topic_name: String,
    pub importance_score: f64,
    pub related_topics: Vec<String>,
    pub context_keywords: Vec<String>,
    pub difficulty_level: f64,
}

/// Trait for topic extraction algorithms
pub trait TopicExtraction: Send + Sync {
    fn extract_topics(&self, input: &str, context: &ContextData) -> Vec<TopicCandidate>;
    fn get_algorithm_name(&self) -> String;
}

/// Candidate topic with confidence
#[derive(Debug, Clone)]
pub struct TopicCandidate {
    pub topic: String,
    pub confidence: f64,
    pub reasoning: Vec<String>,
    pub context_relevance: f64,
}

/// Context analysis for better understanding
pub struct ContextAnalyzer {
    pub situational_patterns: Vec<SituationalPattern>,
    pub user_intent_models: HashMap<String, IntentModel>,
    pub conversational_flow: ConversationalFlow,
}

/// Pattern for recognizing situations
#[derive(Debug, Clone)]
pub struct SituationalPattern {
    pub situation_type: SituationType,
    pub indicators: Vec<String>,
    pub confidence_threshold: f64,
    pub suggested_responses: Vec<String>,
}

/// Types of conversational situations
#[derive(Debug, Clone)]
pub enum SituationType {
    Learning,
    InformationSeeking,
    ProblemSolving,
    CasualConversation,
    TechnicalDiscussion,
    PhilosophicalInquiry,
    CreativeExploration,
    DecisionMaking,
}

/// Model for user intent prediction
#[derive(Debug, Clone)]
pub struct IntentModel {
    pub user_id: String,
    pub intent_patterns: Vec<UserIntentPattern>,
    pub prediction_accuracy: f64,
    pub adaptation_rate: f64,
}

/// Pattern of user intent over time
#[derive(Debug, Clone)]
pub struct UserIntentPattern {
    pub intent_sequence: Vec<Intent>,
    pub frequency: f64,
    pub context_conditions: HashMap<String, f64>,
    pub success_rate: f64,
}

/// Conversational flow analysis
pub struct ConversationalFlow {
    pub flow_patterns: Vec<FlowPattern>,
    pub transition_probabilities: HashMap<String, f64>,
    pub engagement_metrics: EngagementMetrics,
}

/// Pattern for conversational flow
#[derive(Debug, Clone)]
pub struct FlowPattern {
    pub pattern_name: String,
    pub intent_sequence: Vec<Intent>,
    pub typical_duration: f64,
    pub success_indicators: Vec<String>,
}

/// Engagement metrics for conversation
#[derive(Debug, Clone)]
pub struct EngagementMetrics {
    pub average_response_time: f64,
    pub conversation_depth: f64,
    pub topic_exploration_breadth: f64,
    pub user_satisfaction_score: f64,
}

/// Conversation pattern analysis
pub struct ConversationPatterns {
    pub pattern_database: HashMap<String, ConversationPattern>,
    pub pattern_matcher: PatternMatcher,
    pub adaptation_engine: PatternAdaptation,
}

/// Database of conversation patterns
#[derive(Debug, Clone)]
pub struct ConversationPattern {
    pub pattern_id: String,
    pub intent_sequence: Vec<Intent>,
    pub typical_responses: Vec<String>,
    pub success_rate: f64,
    pub context_applicability: Vec<String>,
}

/// Pattern matching for conversations
pub struct PatternMatcher {
    pub matching_algorithms: Vec<Box<dyn PatternMatching>>,
    pub similarity_threshold: f64,
    pub context_sensitivity: f64,
}

/// Trait for pattern matching algorithms
pub trait PatternMatching: Send + Sync {
    fn match_pattern(&self, input: &str, patterns: &[ConversationPattern]) -> Vec<PatternMatch>;
    fn get_algorithm_name(&self) -> String;
}

/// Result of pattern matching
#[derive(Debug, Clone)]
pub struct PatternMatch {
    pub pattern_id: String,
    pub confidence: f64,
    pub matched_elements: Vec<String>,
    pub suggested_response: Option<String>,
}

/// Pattern adaptation for learning
pub struct PatternAdaptation {
    pub adaptation_rules: Vec<AdaptationRule>,
    pub learning_rate: f64,
    pub feedback_integration: FeedbackIntegration,
}

/// Rule for adapting patterns
#[derive(Debug, Clone)]
pub struct AdaptationRule {
    pub trigger_conditions: Vec<String>,
    pub adaptation_action: AdaptationAction,
    pub success_criteria: Vec<String>,
}

/// Action for pattern adaptation
#[derive(Debug, Clone)]
pub enum AdaptationAction {
    ModifyPattern(ConversationPattern),
    CreateNewPattern(String),
    UpdateWeights(HashMap<String, f64>),
    AdjustThresholds(HashMap<String, f64>),
}

/// Feedback integration for learning
pub struct FeedbackIntegration {
    pub feedback_weights: HashMap<String, f64>,
    pub learning_algorithms: Vec<Box<dyn FeedbackLearning>>,
    pub performance_metrics: PerformanceMetrics,
}

/// Trait for feedback learning algorithms
pub trait FeedbackLearning: Send + Sync {
    fn process_feedback(
        &self,
        feedback: &UserFeedback,
        current_pattern: &ConversationPattern,
    ) -> AdaptationResult;
    fn get_learning_method(&self) -> String;
}

/// User feedback for learning
#[derive(Debug, Clone)]
pub struct UserFeedback {
    pub feedback_type: FeedbackType,
    pub intensity: f64,
    pub context: ContextData,
    pub timestamp: u64,
}

/// Types of user feedback
#[derive(Debug, Clone)]
pub enum FeedbackType {
    Positive,
    Negative,
    Neutral,
    Engagement,
    Confusion,
    Satisfaction,
    Dissatisfaction,
}

/// Result of adaptation
#[derive(Debug, Clone)]
pub struct AdaptationResult {
    pub adapted_pattern: ConversationPattern,
    pub confidence_improvement: f64,
    pub reasoning: Vec<String>,
    pub suggested_changes: Vec<String>,
}

/// Performance metrics for NLP system
pub struct PerformanceMetrics {
    pub accuracy_metrics: HashMap<String, f64>,
    pub response_times: Vec<f64>,
    pub user_satisfaction_scores: Vec<f64>,
    pub adaptation_effectiveness: f64,
}

impl NLPEngine {
    /// Create new NLP engine
    pub fn new() -> Self {
        NLPEngine {
            intent_classifier: IntentClassifier::new(),
            entity_recognizer: EntityRecognizer::new(),
            sentiment_analyzer: SentimentAnalyzer::new(),
            topic_extractor: TopicExtractor::new(),
            context_analyzer: ContextAnalyzer::new(),
            conversation_patterns: ConversationPatterns::new(),
        }
    }

    /// Process natural language input
    pub async fn process_input(&self, input: &str, context: &ContextData) -> NLPResult {
        // Extract entities
        let entities = self.entity_recognizer.extract_entities(input, context);

        // Analyze sentiment
        let sentiment = self.sentiment_analyzer.analyze_sentiment(input, context);

        // Extract topics
        let topics = self.topic_extractor.extract_topics(input, context);

        // Classify intent
        let intent = self
            .intent_classifier
            .classify_intent(input, &entities, &sentiment, context);

        // Analyze context
        let situation = self
            .context_analyzer
            .analyze_situation(input, &intent, context);

        // Match conversation patterns
        let patterns = self
            .conversation_patterns
            .match_patterns(input, &intent, context);

        NLPResult {
            original_input: input.to_string(),
            classified_intent: intent,
            extracted_entities: entities,
            sentiment_analysis: sentiment,
            topic_candidates: topics,
            situational_context: situation,
            matched_patterns: patterns,
            confidence_score: self.calculate_overall_confidence(&intent, &entities, &sentiment),
            processing_metadata: ProcessingMetadata {
                processing_time_ms: 0.0, // Would measure actual time
                algorithm_versions: HashMap::new(),
                context_relevance: self.assess_context_relevance(context),
            },
        }
    }

    /// Calculate overall confidence in analysis
    fn calculate_overall_confidence(
        &self,
        intent: &Intent,
        entities: &[Entity],
        sentiment: &SentimentAnalysis,
    ) -> f64 {
        let intent_confidence = match intent {
            Intent::TellStory { .. } => 0.8,
            Intent::ExplainConcept { .. } => 0.7,
            Intent::ExploreConnections { .. } => 0.6,
            _ => 0.5,
        };

        let entity_confidence = if entities.is_empty() { 0.3 } else { 0.7 };
        let sentiment_confidence = sentiment.confidence;

        (intent_confidence + entity_confidence + sentiment_confidence) / 3.0
    }

    /// Assess relevance of current context
    fn assess_context_relevance(&self, context: &ContextData) -> f64 {
        let mut relevance = 0.5;

        // Time relevance
        if context.time_of_day > 8.0 && context.time_of_day < 22.0 {
            relevance += 0.2;
        }

        // Activity relevance
        if context.user_activity.motion_level < 1.0 {
            relevance += 0.1;
        }

        // Environmental relevance
        if context.ambient_light > 0.3 && context.noise_level < 0.7 {
            relevance += 0.1;
        }

        relevance.min(1.0).max(0.0)
    }

    /// Process input with emotional context
    pub async fn process_input_with_emotion(
        &self,
        input: &str,
        context: &ContextData,
        emotional_context: &str,
    ) -> NLPResult {
        let mut result = self.process_input(input, context).await;
        result
            .processing_metadata
            .algorithm_versions
            .insert("emotion_aware".to_string(), "1.0".to_string());
        result
    }
}

impl IntentClassifier {
    /// Create new intent classifier
    pub fn new() -> Self {
        let mut intent_patterns = HashMap::new();

        // Tell story patterns
        intent_patterns.insert(
            "tell_story".to_string(),
            IntentPattern {
                keywords: vec![
                    "tell me about".to_string(),
                    "explain".to_string(),
                    "describe".to_string(),
                ],
                phrases: vec![
                    "tell me a story about".to_string(),
                    "what is".to_string(),
                    "how does".to_string(),
                ],
                context_indicators: vec!["learning".to_string(), "curiosity".to_string()],
                confidence_weight: 0.8,
                intent_type: Intent::TellStory {
                    topic: "".to_string(),
                    depth: "medium".to_string(),
                },
            },
        );

        // Connection exploration patterns
        intent_patterns.insert(
            "explore_connections".to_string(),
            IntentPattern {
                keywords: vec![
                    "connect".to_string(),
                    "related".to_string(),
                    "similar".to_string(),
                ],
                phrases: vec![
                    "how does this relate to".to_string(),
                    "what about".to_string(),
                ],
                context_indicators: vec!["exploration".to_string(), "deepening".to_string()],
                confidence_weight: 0.7,
                intent_type: Intent::ExploreConnections {
                    topic: "".to_string(),
                    connection_type: None,
                },
            },
        );

        IntentClassifier {
            intent_patterns,
            context_weights: HashMap::new(),
            confidence_thresholds: HashMap::new(),
        }
    }

    /// Classify intent from input
    pub fn classify_intent(
        &self,
        input: &str,
        entities: &[Entity],
        sentiment: &SentimentAnalysis,
        context: &ContextData,
    ) -> Intent {
        let input_lower = input.to_lowercase();
        let mut best_match = Intent::Unknown;
        let mut best_confidence = 0.0;

        for pattern in self.intent_patterns.values() {
            let confidence = self.calculate_pattern_confidence(&input_lower, pattern, context);

            if confidence > best_confidence && confidence > 0.6 {
                best_confidence = confidence;
                best_match = pattern.intent_type.clone();
            }
        }

        // Extract specific information for matched intent
        match &best_match {
            Intent::TellStory { .. } => {
                let topic = self.extract_topic(input, entities);
                Intent::TellStory {
                    topic,
                    depth: self.determine_depth(input, sentiment),
                }
            }
            Intent::ExploreConnections { .. } => {
                let topic = self.extract_topic(input, entities);
                Intent::ExploreConnections {
                    topic,
                    connection_type: self.determine_connection_type(input, sentiment),
                }
            }
            _ => best_match,
        }
    }

    /// Calculate confidence for pattern match
    fn calculate_pattern_confidence(
        &self,
        input: &str,
        pattern: &IntentPattern,
        context: &ContextData,
    ) -> f64 {
        let mut confidence = 0.0;

        // Keyword matching
        for keyword in &pattern.keywords {
            if input.contains(keyword) {
                confidence += 0.3;
            }
        }

        // Phrase matching
        for phrase in &pattern.phrases {
            if input.contains(phrase) {
                confidence += 0.5;
            }
        }

        // Context relevance
        if context.time_of_day > 10.0 && context.time_of_day < 15.0 {
            confidence += 0.1; // Better during focused hours
        }

        confidence.min(1.0) * pattern.confidence_weight
    }

    /// Extract topic from input
    fn extract_topic(&self, input: &str, entities: &[Entity]) -> String {
        // First try to find topic entities
        for entity in entities {
            if matches!(
                entity.entity_type,
                EntityType::Topic | EntityType::Concept | EntityType::TechnicalTerm
            ) {
                return entity.text.clone();
            }
        }

        // Fallback: extract from input patterns
        let topic_patterns = ["about", "of", "on"];
        for pattern in &topic_patterns {
            if let Some(index) = input.to_lowercase().find(pattern) {
                let start = index + pattern.len();
                if start < input.len() {
                    let topic = input[start..].trim();
                    if !topic.is_empty() {
                        return topic.to_string();
                    }
                }
            }
        }

        "general".to_string()
    }

    /// Determine depth preference from input and sentiment
    fn determine_depth(&self, input: &str, sentiment: &SentimentAnalysis) -> String {
        if input.contains("detail") || input.contains("deep") || sentiment.intensity > 0.7 {
            "deep".to_string()
        } else if input.contains("brief") || input.contains("quick") {
            "brief".to_string()
        } else {
            "medium".to_string()
        }
    }

    /// Determine connection type preference
    fn determine_connection_type(
        &self,
        input: &str,
        sentiment: &SentimentAnalysis,
    ) -> Option<ConnectionType> {
        if input.contains("history") || input.contains("historical") {
            Some(ConnectionType::HistoricalContext)
        } else if input.contains("current") || input.contains("today") {
            Some(ConnectionType::CurrentEvents)
        } else if input.contains("technical") || input.contains("how") {
            Some(ConnectionType::TechnicalDetail)
        } else if input.contains("philosophy") || input.contains("meaning") {
            Some(ConnectionType::PhilosophicalAngle)
        } else {
            None
        }
    }
}

impl EntityRecognizer {
    /// Create new entity recognizer
    pub fn new() -> Self {
        let mut entity_types = HashMap::new();

        entity_types.insert("topic".to_string(), EntityType::Topic);
        entity_types.insert("concept".to_string(), EntityType::Concept);
        entity_types.insert("technical".to_string(), EntityType::TechnicalTerm);

        EntityRecognizer {
            entity_types,
            extraction_patterns: Vec::new(),
            named_entity_recognition: NamedEntityRecognition::new(),
        }
    }

    /// Extract entities from input
    pub fn extract_entities(&self, input: &str, context: &ContextData) -> Vec<Entity> {
        let mut entities = Vec::new();

        // Extract topic entities
        entities.extend(self.extract_topic_entities(input));

        // Extract technical terms
        entities.extend(self.extract_technical_terms(input));

        // Extract concepts
        entities.extend(self.extract_concepts(input));

        entities
    }

    /// Extract topic entities
    fn extract_topic_entities(&self, input: &str) -> Vec<Entity> {
        let mut entities = Vec::new();

        let topic_indicators = [
            "quantum computing",
            "artificial intelligence",
            "machine learning",
            "blockchain",
            "cryptocurrency",
        ];

        for indicator in &topic_indicators {
            if input.to_lowercase().contains(&indicator.to_lowercase()) {
                entities.push(Entity {
                    text: indicator.to_string(),
                    entity_type: EntityType::Topic,
                    confidence: 0.8,
                    position: (0, indicator.len()),
                    context_relevance: 0.9,
                });
            }
        }

        entities
    }

    /// Extract technical terms
    fn extract_technical_terms(&self, input: &str) -> Vec<Entity> {
        let mut entities = Vec::new();

        let technical_terms = [
            "algorithm",
            "neural network",
            "blockchain",
            "encryption",
            "protocol",
        ];

        for term in &technical_terms {
            if input.to_lowercase().contains(&term.to_lowercase()) {
                entities.push(Entity {
                    text: term.to_string(),
                    entity_type: EntityType::TechnicalTerm,
                    confidence: 0.7,
                    position: (0, term.len()),
                    context_relevance: 0.8,
                });
            }
        }

        entities
    }

    /// Extract concepts
    fn extract_concepts(&self, input: &str) -> Vec<Entity> {
        let mut entities = Vec::new();

        let concept_indicators = [
            "democracy",
            "freedom",
            "intelligence",
            "consciousness",
            "reality",
        ];

        for concept in &concept_indicators {
            if input.to_lowercase().contains(&concept.to_lowercase()) {
                entities.push(Entity {
                    text: concept.to_string(),
                    entity_type: EntityType::Concept,
                    confidence: 0.6,
                    position: (0, concept.len()),
                    context_relevance: 0.7,
                });
            }
        }

        entities
    }
}

impl SentimentAnalyzer {
    /// Create new sentiment analyzer
    pub fn new() -> Self {
        let mut emotion_keywords = HashMap::new();

        emotion_keywords.insert("amazing".to_string(), 0.8);
        emotion_keywords.insert("fascinating".to_string(), 0.7);
        emotion_keywords.insert("interesting".to_string(), 0.6);
        emotion_keywords.insert("confusing".to_string(), -0.5);
        emotion_keywords.insert("boring".to_string(), -0.6);

        SentimentAnalyzer {
            emotion_keywords,
            intensity_modifiers: HashMap::new(),
            negation_patterns: vec!["not".to_string(), "n't".to_string()],
            context_emotions: HashMap::new(),
        }
    }

    /// Analyze sentiment of input
    pub fn analyze_sentiment(&self, input: &str, context: &ContextData) -> SentimentAnalysis {
        let mut positive_score = 0.0;
        let mut negative_score = 0.0;
        let mut intensity = 0.5;

        let words: Vec<&str> = input.to_lowercase().split_whitespace().collect();

        for word in words {
            if let Some(score) = self.emotion_keywords.get(word) {
                if *score > 0.0 {
                    positive_score += score;
                } else {
                    negative_score += score.abs();
                }
            }

            // Check for intensity modifiers
            if word == "very" || word == "extremely" || word == "really" {
                intensity += 0.2;
            }
        }

        let overall_score = positive_score - negative_score;
        let confidence = (positive_score + negative_score).min(1.0);

        SentimentAnalysis {
            sentiment_score: overall_score,
            confidence,
            primary_emotion: self.determine_primary_emotion(overall_score),
            intensity,
            emotional_context: self.determine_emotional_context(input),
        }
    }

    /// Determine primary emotion from score
    fn determine_primary_emotion(&self, score: f64) -> String {
        if score > 0.3 {
            "positive".to_string()
        } else if score < -0.3 {
            "negative".to_string()
        } else {
            "neutral".to_string()
        }
    }

    /// Determine emotional context
    fn determine_emotional_context(&self, input: &str) -> String {
        if input.contains("curious") || input.contains("wonder") {
            "curiosity".to_string()
        } else if input.contains("confused") || input.contains("unclear") {
            "confusion".to_string()
        } else if input.contains("excited") || input.contains("amazing") {
            "excitement".to_string()
        } else {
            "general".to_string()
        }
    }
}

impl TopicExtractor {
    /// Create new topic extractor
    pub fn new() -> Self {
        let mut topic_keywords = HashMap::new();

        topic_keywords.insert(
            "quantum".to_string(),
            TopicInfo {
                topic_name: "quantum_computing".to_string(),
                importance_score: 0.9,
                related_topics: vec!["physics".to_string(), "technology".to_string()],
                context_keywords: vec!["computing".to_string(), "mechanics".to_string()],
                difficulty_level: 0.7,
            },
        );

        TopicExtractor {
            topic_keywords,
            topic_relationships: HashMap::new(),
            extraction_algorithms: Vec::new(),
        }
    }

    /// Extract topics from input
    pub fn extract_topics(&self, input: &str, context: &ContextData) -> Vec<TopicCandidate> {
        let mut candidates = Vec::new();

        for (keyword, topic_info) in &self.topic_keywords {
            if input.to_lowercase().contains(keyword) {
                candidates.push(TopicCandidate {
                    topic: topic_info.topic_name.clone(),
                    confidence: topic_info.importance_score,
                    reasoning: vec![format!("Keyword '{}' matched", keyword)],
                    context_relevance: self.calculate_context_relevance(topic_info, context),
                });
            }
        }

        candidates
    }

    /// Calculate relevance to current context
    fn calculate_context_relevance(&self, topic_info: &TopicInfo, context: &ContextData) -> f64 {
        let mut relevance = 0.5;

        // Time-based relevance
        if context.time_of_day > 14.0 && context.time_of_day < 18.0 {
            relevance += 0.2; // Better for technical topics during focused hours
        }

        // Activity-based relevance
        if context.user_activity.motion_level < 0.5 {
            relevance += 0.1; // Better when user is stationary
        }

        relevance.min(1.0).max(0.0)
    }
}

impl ContextAnalyzer {
    /// Create new context analyzer
    pub fn new() -> Self {
        ContextAnalyzer {
            situational_patterns: Vec::new(),
            user_intent_models: HashMap::new(),
            conversational_flow: ConversationalFlow::new(),
        }
    }

    /// Analyze conversational situation
    pub fn analyze_situation(
        &self,
        input: &str,
        intent: &Intent,
        context: &ContextData,
    ) -> SituationAnalysis {
        let mut situation_score = 0.0;
        let mut situation_type = SituationType::CasualConversation;

        // Analyze based on intent
        match intent {
            Intent::TellStory { .. } => {
                situation_score = 0.8;
                situation_type = SituationType::Learning;
            }
            Intent::ExplainConcept { .. } => {
                situation_score = 0.7;
                situation_type = SituationType::InformationSeeking;
            }
            Intent::ExploreConnections { .. } => {
                situation_score = 0.6;
                situation_type = SituationType::CreativeExploration;
            }
            _ => {
                situation_score = 0.4;
                situation_type = SituationType::CasualConversation;
            }
        }

        SituationAnalysis {
            detected_situation: situation_type,
            confidence: situation_score,
            reasoning: vec![format!("Intent analysis suggests {:?}", intent)],
            suggested_approach: self.suggest_approach(&situation_type, context),
        }
    }

    /// Suggest conversational approach based on situation
    fn suggest_approach(&self, situation: &SituationType, context: &ContextData) -> String {
        match situation {
            SituationType::Learning => {
                "Provide educational, structured information with clear explanations".to_string()
            }
            SituationType::InformationSeeking => {
                "Give direct, concise answers with key facts".to_string()
            }
            SituationType::CreativeExploration => {
                "Encourage discovery and make interesting connections".to_string()
            }
            SituationType::TechnicalDiscussion => {
                "Use precise terminology and provide detailed explanations".to_string()
            }
            _ => "Maintain friendly, conversational tone".to_string(),
        }
    }
}

impl ConversationPatterns {
    /// Create new conversation patterns system
    pub fn new() -> Self {
        ConversationPatterns {
            pattern_database: HashMap::new(),
            pattern_matcher: PatternMatcher::new(),
            adaptation_engine: PatternAdaptation::new(),
        }
    }

    /// Match input against conversation patterns
    pub fn match_patterns(
        &self,
        input: &str,
        intent: &Intent,
        context: &ContextData,
    ) -> Vec<PatternMatch> {
        let mut matches = Vec::new();

        // Simple pattern matching based on intent
        match intent {
            Intent::TellStory { topic, .. } => {
                matches.push(PatternMatch {
                    pattern_id: "story_telling".to_string(),
                    confidence: 0.8,
                    matched_elements: vec![topic.clone()],
                    suggested_response: Some(
                        "Let me tell you a fascinating story about this topic.".to_string(),
                    ),
                });
            }
            Intent::ExploreConnections { topic, .. } => {
                matches.push(PatternMatch {
                    pattern_id: "connection_exploration".to_string(),
                    confidence: 0.7,
                    matched_elements: vec![topic.clone()],
                    suggested_response: Some(
                        "This connects to many interesting areas. Let me show you...".to_string(),
                    ),
                });
            }
            _ => {
                matches.push(PatternMatch {
                    pattern_id: "general_conversation".to_string(),
                    confidence: 0.5,
                    matched_elements: vec!["general".to_string()],
                    suggested_response: Some("I'm here to help you explore and learn.".to_string()),
                });
            }
        }

        matches
    }
}

/// Result of NLP processing
#[derive(Debug, Clone)]
pub struct NLPResult {
    pub original_input: String,
    pub classified_intent: Intent,
    pub extracted_entities: Vec<Entity>,
    pub sentiment_analysis: SentimentAnalysis,
    pub topic_candidates: Vec<TopicCandidate>,
    pub situational_context: SituationAnalysis,
    pub matched_patterns: Vec<PatternMatch>,
    pub confidence_score: f64,
    pub processing_metadata: ProcessingMetadata,
}

/// Extracted entity with metadata
#[derive(Debug, Clone)]
pub struct Entity {
    pub text: String,
    pub entity_type: EntityType,
    pub confidence: f64,
    pub position: (usize, usize),
    pub context_relevance: f64,
}

/// Sentiment analysis result
#[derive(Debug, Clone)]
pub struct SentimentAnalysis {
    pub sentiment_score: f64,
    pub confidence: f64,
    pub primary_emotion: String,
    pub intensity: f64,
    pub emotional_context: String,
}

/// Emotion-aware NLP result combining sentiment with NLP analysis
#[derive(Debug, Clone)]
pub struct EmotionAwareNLPResult {
    pub sentiment: SentimentAnalysis,
    pub entities: Vec<Entity>,
    pub intent: Intent,
    pub confidence: f64,
    pub processing_time_ms: f64,
    pub emotional_adaptations: Vec<EmotionAdaptation>,
}

/// Emotion adaptation suggestion
#[derive(Debug, Clone)]
pub struct EmotionAdaptation {
    pub emotion: String,
    pub adaptation_type: AdaptationType,
    pub description: String,
    pub confidence: f64,
}

/// Types of emotional adaptations
#[derive(Debug, Clone)]
pub enum AdaptationType {
    ToneAdjustment(String),
    ContentModification(String),
    EmphasizeTopic(String),
    DeemphasizeTopic(String),
    AddContext(String),
    SuggestBreak,
}

/// Situation analysis result
#[derive(Debug, Clone)]
pub struct SituationAnalysis {
    pub detected_situation: SituationType,
    pub confidence: f64,
    pub reasoning: Vec<String>,
    pub suggested_approach: String,
}

/// Processing metadata
#[derive(Debug, Clone)]
pub struct ProcessingMetadata {
    pub processing_time_ms: f64,
    pub algorithm_versions: HashMap<String, String>,
    pub context_relevance: f64,
}

impl Default for NLPEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PatternMatcher {
    /// Create new pattern matcher
    pub fn new() -> Self {
        PatternMatcher {
            matching_algorithms: Vec::new(),
            similarity_threshold: 0.7,
            context_sensitivity: 0.8,
        }
    }
}

impl PatternAdaptation {
    /// Create new pattern adaptation system
    pub fn new() -> Self {
        PatternAdaptation {
            adaptation_rules: Vec::new(),
            learning_rate: 0.1,
            feedback_integration: FeedbackIntegration::new(),
        }
    }
}

impl FeedbackIntegration {
    /// Create new feedback integration
    pub fn new() -> Self {
        FeedbackIntegration {
            feedback_weights: HashMap::new(),
            learning_algorithms: Vec::new(),
            performance_metrics: PerformanceMetrics::new(),
        }
    }
}

impl PerformanceMetrics {
    /// Create new performance metrics
    pub fn new() -> Self {
        PerformanceMetrics {
            accuracy_metrics: HashMap::new(),
            response_times: Vec::new(),
            user_satisfaction_scores: Vec::new(),
            adaptation_effectiveness: 0.5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nlp_engine_creation() {
        let engine = NLPEngine::new();
        assert!(engine.intent_classifier.intent_patterns.len() > 0);
    }

    #[test]
    fn test_intent_classification() {
        let engine = NLPEngine::new();
        let context = ContextData::default();

        let intent = engine.intent_classifier.classify_intent(
            "tell me about quantum computing",
            &[],
            &SentimentAnalysis {
                sentiment_score: 0.5,
                confidence: 0.7,
                primary_emotion: "curiosity".to_string(),
                intensity: 0.6,
                emotional_context: "learning".to_string(),
            },
            &context,
        );

        // Should recognize this as a story-telling intent
        if let Intent::TellStory { topic, .. } = intent {
            assert!(topic.contains("quantum") || topic == "general");
        } else {
            panic!("Expected TellStory intent");
        }
    }

    #[test]
    fn test_entity_extraction() {
        let recognizer = EntityRecognizer::new();
        let context = ContextData::default();

        let entities = recognizer.extract_entities("What is quantum computing?", &context);

        assert!(!entities.is_empty());
        assert!(entities.iter().any(|e| e.text.contains("quantum")));
    }
}
