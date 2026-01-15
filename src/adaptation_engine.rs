//! Adaptation Decision Engine
//! Makes adaptive decisions for the user-adaptive GUI based on context, behavior, and user profiles

use crate::behavior_analyzer::{
    BehaviorAnalyzer, BehaviorPattern, InteractionEvent, InteractionType, PerformanceMetrics,
};
use crate::custom_ndarray::{Array1, Array2};
use crate::ml::classifier::RandomForest;
use crate::ml::{Classifier, GaussianNaiveBayes};
use crate::privacy_enforcement::{PrivacyContext, PrivacyEnforcementLayer, PrivacyLevel};
use crate::sensors::{ContextData, ContextSensors};
use crate::user_feedback::{FeedbackType, PreferenceSetting, UserFeedbackSystem};
use crate::user_profile_store::{ProfileStats, UserProfile, UserProfileStore};
use std::collections::HashMap;

/// Adaptation decision
#[derive(Debug, Clone)]
pub struct AdaptationDecision {
    pub decision_id: String,
    pub target_element: String,
    pub adaptation_type: AdaptationType,
    pub confidence: f64,
    pub reasoning: Vec<String>,
    pub context_snapshot: ContextData,
    pub expected_impact: AdaptationImpact,
    pub timestamp: u64,
    pub priority: AdaptationPriority,
}

#[derive(Debug, Clone)]
pub enum AdaptationType {
    // Layout adaptations
    Resize { width: f64, height: f64 },
    Reposition { x: f64, y: f64 },
    Reorder { new_index: usize },
    Hide,
    Show,

    // Visual adaptations
    ChangeColor { color: String },
    ChangeFontSize { size: f64 },
    ChangeContrast { level: f64 },

    // Behavioral adaptations
    AutoFill { value: String },
    SuggestAction { action: String },

    // Content adaptations
    SimplifyContent,
    HighlightImportant,
    PersonalizeContent,

    // Interaction adaptations
    ChangeInteractionMode { mode: String },
    AddShortcut { key_combination: String },
    EnableGesture { gesture: String },
}

#[derive(Debug, Clone)]
pub struct AdaptationImpact {
    pub usability_improvement: f64,      // -1 to 1
    pub accessibility_improvement: f64,  // -1 to 1
    pub efficiency_gain: f64,            // percentage
    pub user_satisfaction_estimate: f64, // -1 to 1
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdaptationPriority {
    Low,
    Medium,
    High,
    Critical,
}

/// Adaptation decision engine
pub struct AdaptationEngine {
    pub context_sensors: ContextSensors,
    pub behavior_analyzer: BehaviorAnalyzer,
    pub profile_store: UserProfileStore,
    pub feedback_system: UserFeedbackSystem,
    pub decision_model: Option<RandomForest>,
    pub impact_predictor: Option<GaussianNaiveBayes>,
    pub adaptation_history: Vec<AdaptationDecision>,
    pub active_adaptations: HashMap<String, AdaptationDecision>,
    pub user_id: String,
    pub adaptation_threshold: f64, // Minimum confidence for adaptation
    pub max_simultaneous_adaptations: usize,
}

impl AdaptationEngine {
    pub async unsafe fn new(user_id: &str, privacy_level: PrivacyLevel) -> Result<Self, String> {
        let context_sensors = ContextSensors::new();
        let behavior_analyzer = BehaviorAnalyzer::new();
        let mut profile_store = unsafe { UserProfileStore::new(privacy_level.clone()) }?;
        let feedback_system =
            unsafe { UserFeedbackSystem::new(crate::privacy_enforcement::PrivacyLevel::Standard) }?;
        let user_id = user_id.to_string();

        // Initialize profile if it doesn't exist
        let privacy_context = PrivacyContext::new(privacy_level.clone(), 1.0, 1e-5, 1.0)
            .map_err(|e| e.to_string())?;

        // Initialize profile if it doesn't exist
        if let Ok(None) = profile_store.get_profile(&user_id, &privacy_context) {
            let new_profile = crate::user_profile_store::UserProfile {
                user_id: user_id.clone(),
                preferences: std::collections::HashMap::new(),
                behavior_patterns: Vec::new(),
                adaptation_history: Vec::new(),
                context_sensitivity: std::collections::HashMap::new(),
                last_updated: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                version: 1,
            };
            profile_store.store_profile(new_profile)?;
        }

        Ok(AdaptationEngine {
            context_sensors,
            behavior_analyzer,
            profile_store,
            feedback_system,
            decision_model: None,
            impact_predictor: None,
            adaptation_history: Vec::new(),
            active_adaptations: HashMap::new(),
            user_id,
            adaptation_threshold: 0.6,
            max_simultaneous_adaptations: 3,
        })
    }

    /// Initialize ML models for decision making
    pub unsafe fn init_decision_models(&mut self) -> Result<(), String> {
        self.decision_model = Some(RandomForest::new());
        self.impact_predictor = Some(GaussianNaiveBayes::new());
        self.behavior_analyzer.init_models()?;
        Ok(())
    }

    /// Record a user interaction for analysis
    pub async unsafe fn record_interaction(&mut self, event: InteractionEvent) {
        unsafe {
            self.behavior_analyzer.record_interaction(event);
        }
    }

    /// Make adaptation decisions based on current context
    pub async unsafe fn make_adaptation_decisions(
        &mut self,
    ) -> Result<Vec<AdaptationDecision>, String> {
        let context = self.context_sensors.get_current_context().clone();
        let behavior_patterns = self.behavior_analyzer.get_patterns_for_context(&context);

        let privacy_context = PrivacyContext::new(
            crate::privacy_enforcement::PrivacyLevel::Standard,
            1.0,
            1e-5,
            1.0,
        )
        .map_err(|e| e.to_string())?;
        let profile = self
            .profile_store
            .get_profile(&self.user_id, &privacy_context)?
            .ok_or("Profile not found")?;

        let mut decisions = Vec::new();

        // Analyze layout adaptations
        decisions.extend(
            self._analyze_layout_adaptations(&context, &behavior_patterns)
                .await?,
        );

        // Analyze visual adaptations
        decisions.extend(
            self._analyze_visual_adaptations(&context, &behavior_patterns)
                .await?,
        );

        // Analyze interaction adaptations
        decisions.extend(
            self._analyze_interaction_adaptations(&context, &behavior_patterns)
                .await?,
        );

        // Analyze content adaptations
        decisions.extend(
            self._analyze_content_adaptations(&context, &behavior_patterns)
                .await?,
        );

        // Filter and prioritize decisions
        self._filter_and_prioritize_decisions(&mut decisions, &profile);

        // Apply adaptation limits
        self._apply_adaptation_limits(&mut decisions);

        // Store decisions in history
        for decision in &decisions {
            self.adaptation_history.push(decision.clone());
            self.active_adaptations
                .insert(decision.decision_id.clone(), decision.clone());
        }

        Ok(decisions)
    }

    /// Analyze layout adaptations based on usage patterns
    async unsafe fn _analyze_layout_adaptations(
        &mut self,
        context: &ContextData,
        patterns: &[BehaviorPattern],
    ) -> Result<Vec<AdaptationDecision>, String> {
        let mut decisions = Vec::new();

        // Find frequently used elements that might benefit from repositioning
        for pattern in patterns {
            if let BehaviorPattern {
                pattern_type: crate::behavior_analyzer::PatternType::UsageFrequency,
                ..
            } = pattern
            {
                if pattern.confidence > 0.7 {
                    for element in &pattern.affected_elements {
                        let preference =
                            self.behavior_analyzer.predict_preference(element, context);

                        if preference > 0.8 {
                            // High preference - make element more prominent
                            let decision = AdaptationDecision {
                                decision_id: format!(
                                    "layout_{}_{}",
                                    element.replace(" ", "_"),
                                    std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .unwrap()
                                        .as_nanos()
                                ),
                                target_element: element.clone(),
                                adaptation_type: AdaptationType::Resize {
                                    width: 1.2,
                                    height: 1.2,
                                }, // 20% larger
                                confidence: pattern.confidence,
                                reasoning: vec![
                                    format!(
                                        "High usage frequency: {:.2}%",
                                        pattern.frequency * 100.0
                                    ),
                                    format!("Strong user preference: {:.2}", preference),
                                    "Increasing element size for better accessibility".to_string(),
                                ],
                                context_snapshot: context.clone(),
                                expected_impact: AdaptationImpact {
                                    usability_improvement: 0.3,
                                    accessibility_improvement: 0.4,
                                    efficiency_gain: 15.0,
                                    user_satisfaction_estimate: 0.2,
                                },
                                timestamp: std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap()
                                    .as_secs(),
                                priority: AdaptationPriority::Medium,
                            };
                            decisions.push(decision);
                        }
                    }
                }
            }
        }

        // Analyze sequential patterns for element positioning
        for pattern in patterns {
            if let BehaviorPattern {
                pattern_type: crate::behavior_analyzer::PatternType::Sequential,
                ..
            } = pattern
            {
                if pattern.confidence > 0.6 && pattern.affected_elements.len() >= 2 {
                    let from_element = &pattern.affected_elements[0];
                    let to_element = &pattern.affected_elements[1];

                    let decision = AdaptationDecision {
                        decision_id: format!(
                            "layout_seq_{}_{}",
                            from_element.replace(" ", "_"),
                            std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_nanos()
                        ),
                        target_element: from_element.clone(),
                        adaptation_type: AdaptationType::Reposition { x: 0.0, y: 0.0 }, // Position near related element
                        confidence: pattern.confidence,
                        reasoning: vec![
                            format!(
                                "Sequential usage pattern: {} -> {}",
                                from_element, to_element
                            ),
                            "Repositioning for improved workflow efficiency".to_string(),
                        ],
                        context_snapshot: context.clone(),
                        expected_impact: AdaptationImpact {
                            usability_improvement: 0.4,
                            accessibility_improvement: 0.1,
                            efficiency_gain: 25.0,
                            user_satisfaction_estimate: 0.3,
                        },
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_secs(),
                        priority: AdaptationPriority::High,
                    };
                    decisions.push(decision);
                }
            }
        }

        Ok(decisions)
    }

    /// Analyze visual adaptations based on context
    async unsafe fn _analyze_visual_adaptations(
        &mut self,
        context: &ContextData,
        patterns: &[BehaviorPattern],
    ) -> Result<Vec<AdaptationDecision>, String> {
        let mut decisions = Vec::new();

        // Lighting-based adaptations
        if context.ambient_light < 0.3 {
            // Low light - increase contrast and font size
            let decision = AdaptationDecision {
                decision_id: format!(
                    "visual_light_{}",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos()
                ),
                target_element: "all_text".to_string(),
                adaptation_type: AdaptationType::ChangeFontSize { size: 1.25 },
                confidence: 0.8,
                reasoning: vec![
                    format!("Low ambient light: {:.2}", context.ambient_light),
                    "Increasing font size for better readability".to_string(),
                ],
                context_snapshot: context.clone(),
                expected_impact: AdaptationImpact {
                    usability_improvement: 0.5,
                    accessibility_improvement: 0.6,
                    efficiency_gain: 10.0,
                    user_satisfaction_estimate: 0.4,
                },
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                priority: AdaptationPriority::High,
            };
            decisions.push(decision);
        }

        // Activity-based adaptations
        if context.user_activity.motion_level > 0.7 {
            // High activity - simplify interface
            let decision = AdaptationDecision {
                decision_id: format!(
                    "visual_activity_{}",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos()
                ),
                target_element: "complex_elements".to_string(),
                adaptation_type: AdaptationType::SimplifyContent,
                confidence: 0.7,
                reasoning: vec![
                    format!(
                        "High user activity: {:.2}",
                        context.user_activity.motion_level
                    ),
                    "Simplifying content for mobile/ active usage".to_string(),
                ],
                context_snapshot: context.clone(),
                expected_impact: AdaptationImpact {
                    usability_improvement: 0.3,
                    accessibility_improvement: 0.2,
                    efficiency_gain: 20.0,
                    user_satisfaction_estimate: 0.25,
                },
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                priority: AdaptationPriority::Medium,
            };
            decisions.push(decision);
        }

        Ok(decisions)
    }

    /// Analyze interaction adaptations
    async unsafe fn _analyze_interaction_adaptations(
        &mut self,
        context: &ContextData,
        patterns: &[BehaviorPattern],
    ) -> Result<Vec<AdaptationDecision>, String> {
        let mut decisions = Vec::new();

        // Pattern-based shortcut suggestions
        for pattern in patterns {
            if pattern.frequency > 0.1 && pattern.confidence > 0.7 {
                for element in &pattern.affected_elements {
                    let decision = AdaptationDecision {
                        decision_id: format!(
                            "interaction_shortcut_{}_{}",
                            element.replace(" ", "_"),
                            std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_nanos()
                        ),
                        target_element: element.clone(),
                        adaptation_type: AdaptationType::AddShortcut {
                            key_combination: "Ctrl+Shift+1".to_string(),
                        }, // Placeholder
                        confidence: pattern.confidence,
                        reasoning: vec![
                            format!("Frequent usage pattern for: {}", element),
                            "Adding keyboard shortcut for efficiency".to_string(),
                        ],
                        context_snapshot: context.clone(),
                        expected_impact: AdaptationImpact {
                            usability_improvement: 0.4,
                            accessibility_improvement: 0.3,
                            efficiency_gain: 30.0,
                            user_satisfaction_estimate: 0.35,
                        },
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_secs(),
                        priority: AdaptationPriority::Medium,
                    };
                    decisions.push(decision);
                }
            }
        }

        // Time-based interaction mode changes
        let hour = (context.timestamp / 3600) % 24;
        if hour >= 22 || hour <= 6 {
            // Night time - enable voice interactions
            let decision = AdaptationDecision {
                decision_id: format!(
                    "interaction_night_{}",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos()
                ),
                target_element: "voice_input".to_string(),
                adaptation_type: AdaptationType::ChangeInteractionMode {
                    mode: "voice".to_string(),
                },
                confidence: 0.75,
                reasoning: vec![
                    format!("Night time usage: {}:00", hour),
                    "Enabling voice interaction for convenience".to_string(),
                ],
                context_snapshot: context.clone(),
                expected_impact: AdaptationImpact {
                    usability_improvement: 0.5,
                    accessibility_improvement: 0.4,
                    efficiency_gain: 25.0,
                    user_satisfaction_estimate: 0.45,
                },
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                priority: AdaptationPriority::High,
            };
            decisions.push(decision);
        }

        Ok(decisions)
    }

    /// Analyze content adaptations
    async unsafe fn _analyze_content_adaptations(
        &mut self,
        context: &ContextData,
        patterns: &[BehaviorPattern],
    ) -> Result<Vec<AdaptationDecision>, String> {
        let mut decisions = Vec::new();

        // Attention-based content highlighting
        if let Some(attention) = &context.user_attention {
            if attention.engagement_score < 0.5 {
                let decision = AdaptationDecision {
                    decision_id: format!(
                        "content_attention_{}",
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_nanos()
                    ),
                    target_element: "important_content".to_string(),
                    adaptation_type: AdaptationType::HighlightImportant,
                    confidence: 0.7,
                    reasoning: vec![
                        format!("Low engagement score: {:.2}", attention.engagement_score),
                        "Highlighting important content to improve focus".to_string(),
                    ],
                    context_snapshot: context.clone(),
                    expected_impact: AdaptationImpact {
                        usability_improvement: 0.4,
                        accessibility_improvement: 0.3,
                        efficiency_gain: 18.0,
                        user_satisfaction_estimate: 0.3,
                    },
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                    priority: AdaptationPriority::Medium,
                };
                decisions.push(decision);
            }
        }

        // Performance-based content simplification
        let performance = self.behavior_analyzer.analyze_performance();
        if performance.slow_interaction_rate > 0.2 {
            let decision = AdaptationDecision {
                decision_id: format!(
                    "content_performance_{}",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos()
                ),
                target_element: "complex_content".to_string(),
                adaptation_type: AdaptationType::SimplifyContent,
                confidence: 0.8,
                reasoning: vec![
                    format!(
                        "High slow interaction rate: {:.1}%",
                        performance.slow_interaction_rate * 100.0
                    ),
                    "Simplifying content to reduce cognitive load".to_string(),
                ],
                context_snapshot: context.clone(),
                expected_impact: AdaptationImpact {
                    usability_improvement: 0.5,
                    accessibility_improvement: 0.4,
                    efficiency_gain: 35.0,
                    user_satisfaction_estimate: 0.4,
                },
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                priority: AdaptationPriority::High,
            };
            decisions.push(decision);
        }

        Ok(decisions)
    }

    /// Filter and prioritize adaptation decisions
    unsafe fn _filter_and_prioritize_decisions(
        &self,
        decisions: &mut Vec<AdaptationDecision>,
        profile: &UserProfile,
    ) {
        // Remove low-confidence decisions
        decisions.retain(|d| d.confidence >= self.adaptation_threshold);

        // Adjust priorities based on profile stats
        for decision in decisions.iter_mut() {
            // Increase priority for new users
            if profile.adaptation_history.len() < 10 {
                if decision.priority == AdaptationPriority::Medium {
                    decision.priority = AdaptationPriority::High;
                }
                decision
                    .reasoning
                    .push("Increased priority for new user adaptation".to_string());
            }

            // Decrease priority if adaptation success rate is low
            // Placeholder: assume success rate is high for now as we don't track failures explicitly yet
            if false {
                // profile.adaptation_success_rate < 0.7
                if decision.priority == AdaptationPriority::High {
                    decision.priority = AdaptationPriority::Medium;
                }
                decision
                    .reasoning
                    .push("Reduced priority due to low adaptation success history".to_string());
            }
        }

        // Sort by priority (highest first) then confidence
        decisions.sort_by(|a, b| {
            b.priority.cmp(&a.priority).then(
                b.confidence
                    .partial_cmp(&a.confidence)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
        });
    }

    /// Apply limits on simultaneous adaptations
    unsafe fn _apply_adaptation_limits(&self, decisions: &mut Vec<AdaptationDecision>) {
        let current_adaptations = self.active_adaptations.len();

        if current_adaptations >= self.max_simultaneous_adaptations {
            // Keep only the highest priority decisions
            decisions.truncate(0);
            return;
        }

        let available_slots = self.max_simultaneous_adaptations - current_adaptations;
        if decisions.len() > available_slots {
            decisions.truncate(available_slots);
        }
    }

    /// Apply an adaptation decision
    pub async unsafe fn apply_adaptation(
        &mut self,
        decision: &AdaptationDecision,
    ) -> Result<(), String> {
        // Record the application
        let context = PrivacyContext::new(
            crate::privacy_enforcement::PrivacyLevel::Standard,
            1.0,
            1e-5,
            1.0,
        )
        .map_err(|e| e.to_string())?;

        self.profile_store.add_behavior_pattern(
            &self.user_id,
            crate::user_profile_store::UserBehaviorPattern {
                pattern_id: format!("adaptation_{}", decision.decision_id),
                feature: decision.target_element.clone(),
                frequency: decision.confidence,
                confidence: decision.confidence,
                context_conditions: HashMap::new(), // Could be filled from context
                last_observed: decision.timestamp,
            },
            &context,
        )?;

        Ok(())
    }

    /// Revert an adaptation decision
    pub async unsafe fn revert_adaptation(&mut self, decision_id: &str) -> Result<(), String> {
        if let Some(decision) = self.active_adaptations.remove(decision_id) {
            // Record the reversion
            let context = PrivacyContext::new(
                crate::privacy_enforcement::PrivacyLevel::Standard,
                1.0,
                1e-5,
                1.0,
            )
            .map_err(|e| e.to_string())?;

            self.profile_store.add_behavior_pattern(
                &self.user_id,
                crate::user_profile_store::UserBehaviorPattern {
                    pattern_id: format!("revert_{}", decision_id),
                    feature: decision.target_element,
                    frequency: 0.0, // Mark as reverted
                    confidence: 0.0,
                    context_conditions: HashMap::new(),
                    last_observed: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                },
                &context,
            )?;
        }

        Ok(())
    }

    /// Get current adaptation recommendations
    pub async unsafe fn get_adaptation_recommendations(&mut self) -> Result<Vec<String>, String> {
        let context = self.context_sensors.get_current_context().clone();
        Ok(self
            .behavior_analyzer
            .get_adaptation_recommendations(&context))
    }

    /// Get adaptation statistics
    pub unsafe fn get_adaptation_stats(&self) -> AdaptationStats {
        let total_decisions = self.adaptation_history.len();
        let active_decisions = self.active_adaptations.len();
        let avg_confidence = if total_decisions > 0 {
            self.adaptation_history
                .iter()
                .map(|d| d.confidence)
                .sum::<f64>()
                / total_decisions as f64
        } else {
            0.0
        };

        let priority_distribution =
            self.adaptation_history
                .iter()
                .fold(HashMap::new(), |mut acc, d| {
                    let count = acc.entry(format!("{:?}", d.priority)).or_insert(0);
                    *count += 1;
                    acc
                });

        AdaptationStats {
            total_decisions,
            active_decisions,
            average_confidence: avg_confidence,
            priority_distribution,
            adaptation_types: self._get_adaptation_type_distribution(),
        }
    }

    unsafe fn _get_adaptation_type_distribution(&self) -> HashMap<String, usize> {
        self.adaptation_history
            .iter()
            .fold(HashMap::new(), |mut acc, d| {
                let type_name = match &d.adaptation_type {
                    AdaptationType::Resize { .. } => "Resize",
                    AdaptationType::Reposition { .. } => "Reposition",
                    AdaptationType::Reorder { .. } => "Reorder",
                    AdaptationType::Hide => "Hide",
                    AdaptationType::Show => "Show",
                    AdaptationType::ChangeColor { .. } => "ChangeColor",
                    AdaptationType::ChangeFontSize { .. } => "ChangeFontSize",
                    AdaptationType::ChangeContrast { .. } => "ChangeContrast",
                    AdaptationType::AutoFill { .. } => "AutoFill",
                    AdaptationType::SuggestAction { .. } => "SuggestAction",
                    AdaptationType::SimplifyContent => "SimplifyContent",
                    AdaptationType::HighlightImportant => "HighlightImportant",
                    AdaptationType::PersonalizeContent => "PersonalizeContent",
                    AdaptationType::ChangeInteractionMode { .. } => "ChangeInteractionMode",
                    AdaptationType::AddShortcut { .. } => "AddShortcut",
                    AdaptationType::EnableGesture { .. } => "EnableGesture",
                };
                let count = acc.entry(type_name.to_string()).or_insert(0);
                *count += 1;
                acc
            })
    }

    /// Get privacy metrics for the adaptation engine
    pub unsafe fn get_privacy_metrics(&self) -> crate::privacy_enforcement::PrivacyMetrics {
        self.profile_store.get_privacy_metrics()
    }
}

/// Adaptation statistics
#[derive(Debug, Clone)]
pub struct AdaptationStats {
    pub total_decisions: usize,
    pub active_decisions: usize,
    pub average_confidence: f64,
    pub priority_distribution: HashMap<String, usize>,
    pub adaptation_types: HashMap<String, usize>,
}
