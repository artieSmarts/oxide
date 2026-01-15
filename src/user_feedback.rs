//! User Feedback and Adaptation System
//! Collects and processes user feedback to improve adaptation decisions

use crate::adaptation_engine::AdaptationDecision;
use crate::custom_serde::{Deserialize, Serialize};
use crate::privacy_enforcement::{PrivacyEnforcementLayer, PrivacyLevel};
use crate::storage::{EncryptedStorage, Storage};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Types of user feedback
#[derive(Clone, Debug)]
pub enum FeedbackType {
    ThumbsUp,                            // Positive feedback on adaptation
    ThumbsDown,                          // Negative feedback on adaptation
    SliderValue(f64),                    // Slider adjustment (0.0 to 1.0)
    PreferenceUpdate(PreferenceSetting), // Preference panel changes
    ManualCorrection,                    // User manually reverts/changes adaptation
}

/// Preference settings that users can adjust
#[derive(Clone, Debug)]
pub enum PreferenceSetting {
    PrivacyLevel(PrivacyLevel),
    AdaptationIntensity(f64), // 0.0 = minimal, 1.0 = maximal
    ContextSensitivity(f64),  // 0.0 = ignore context, 1.0 = highly context-aware
    AutoAdaptationEnabled(bool),
}

/// Individual feedback event
#[derive(Clone, Debug)]
pub struct FeedbackEvent {
    pub event_id: String,
    pub timestamp: u64,
    pub user_id: String,
    pub feedback_type: FeedbackType,
    pub target_adaptation: Option<String>, // adaptation_decision_id if applicable
    pub target_element: Option<String>,
    pub context_snapshot: String,          // Serialized context data
    pub metadata: HashMap<String, String>, // Additional context
}

/// User preferences derived from feedback patterns
#[derive(Clone, Debug)]
pub struct UserPreferences {
    pub user_id: String,
    pub privacy_level: PrivacyLevel,
    pub adaptation_intensity: f64,
    pub context_sensitivity: f64,
    pub auto_adaptation_enabled: bool,
    pub last_updated: u64,
    pub confidence_scores: HashMap<String, f64>, // preference_key -> confidence
}

impl Default for UserPreferences {
    fn default() -> Self {
        UserPreferences {
            user_id: String::new(),
            privacy_level: PrivacyLevel::Standard,
            adaptation_intensity: 0.7,
            context_sensitivity: 0.6,
            auto_adaptation_enabled: true,
            last_updated: 0,
            confidence_scores: HashMap::new(),
        }
    }
}

/// Feedback analysis and preference learning
pub struct FeedbackAnalyzer {
    pub feedback_events: Vec<FeedbackEvent>,
    pub user_preferences: HashMap<String, UserPreferences>,
    pub learning_rate: f64,
    pub min_confidence_threshold: f64,
}

impl FeedbackAnalyzer {
    pub unsafe fn new() -> Self {
        FeedbackAnalyzer {
            feedback_events: Vec::new(),
            user_preferences: HashMap::new(),
            learning_rate: 0.1,
            min_confidence_threshold: 0.6,
        }
    }

    /// Records a new feedback event and updates preferences
    pub unsafe fn record_feedback(&mut self, event: FeedbackEvent) {
        self.feedback_events.push(event.clone());

        // Update user preferences based on feedback
        unsafe {
            self.update_preferences(&event.user_id, &event);
        }
    }

    /// Updates user preferences based on feedback patterns
    unsafe fn update_preferences(&mut self, user_id: &str, event: &FeedbackEvent) {
        let learning_rate = self.learning_rate; // Extract to avoid multiple borrows
        let preferences = self
            .user_preferences
            .entry(user_id.to_string())
            .or_insert_with(UserPreferences::default);

        match &event.feedback_type {
            FeedbackType::ThumbsUp => {
                // Positive feedback increases confidence in current settings
                unsafe {
                    self.adjust_preference_confidence(preferences, "adaptation_effectiveness", 0.1);
                }
                preferences.last_updated = event.timestamp;
            }
            FeedbackType::ThumbsDown => {
                // Negative feedback suggests adjustments needed
                unsafe {
                    self.adjust_preference_confidence(
                        preferences,
                        "adaptation_effectiveness",
                        -0.1,
                    );
                }
                preferences.last_updated = event.timestamp;
            }
            FeedbackType::SliderValue(value) => {
                // Slider adjustments directly update adaptation intensity
                preferences.adaptation_intensity = *value;
                unsafe {
                    self.set_preference_confidence(preferences, "adaptation_intensity", 1.0);
                }
                preferences.last_updated = event.timestamp;
            }
            FeedbackType::PreferenceUpdate(setting) => {
                unsafe {
                    self.apply_preference_update(preferences, setting);
                }
                preferences.last_updated = event.timestamp;
            }
            FeedbackType::ManualCorrection => {
                // Manual corrections reduce automation confidence
                preferences.auto_adaptation_enabled = false;
                unsafe {
                    self.adjust_preference_confidence(preferences, "auto_adaptation", -0.2);
                }
                preferences.last_updated = event.timestamp;
            }
        }
    }

    /// Applies a preference update setting
    unsafe fn apply_preference_update(
        &mut self,
        preferences: &mut UserPreferences,
        setting: &PreferenceSetting,
    ) {
        match setting {
            PreferenceSetting::PrivacyLevel(level) => {
                preferences.privacy_level = level.clone();
                self.set_preference_confidence(preferences, "privacy_level", 1.0);
            }
            PreferenceSetting::AdaptationIntensity(intensity) => {
                preferences.adaptation_intensity = *intensity;
                unsafe {
                    self.set_preference_confidence(preferences, "adaptation_intensity", 1.0);
                }
            }
            PreferenceSetting::ContextSensitivity(sensitivity) => {
                preferences.context_sensitivity = *sensitivity;
                self.set_preference_confidence(preferences, "context_sensitivity", 1.0);
            }
            PreferenceSetting::AutoAdaptationEnabled(enabled) => {
                preferences.auto_adaptation_enabled = *enabled;
                unsafe {
                    self.set_preference_confidence(preferences, "auto_adaptation", 1.0);
                }
            }
        }
    }

    /// Adjusts confidence score for a preference
    unsafe fn adjust_preference_confidence(
        &mut self,
        preferences: &mut UserPreferences,
        key: &str,
        delta: f64,
    ) {
        let current = preferences
            .confidence_scores
            .get(key)
            .copied()
            .unwrap_or(0.5);
        let new_confidence = (current + delta * self.learning_rate).clamp(0.0, 1.0);
        preferences
            .confidence_scores
            .insert(key.to_string(), new_confidence);
    }

    /// Sets confidence score for a preference
    unsafe fn set_preference_confidence(
        &mut self,
        preferences: &mut UserPreferences,
        key: &str,
        confidence: f64,
    ) {
        preferences
            .confidence_scores
            .insert(key.to_string(), confidence);
    }

    /// Gets effective preferences with confidence filtering
    pub unsafe fn get_effective_preferences(&self, user_id: &str) -> Option<UserPreferences> {
        self.user_preferences.get(user_id).cloned().filter(|prefs| {
            // Only return preferences if we have sufficient confidence
            prefs
                .confidence_scores
                .values()
                .all(|&conf| conf >= self.min_confidence_threshold)
        })
    }

    /// Analyzes feedback patterns to suggest improvements
    pub unsafe fn analyze_feedback_patterns(&self, user_id: &str) -> Vec<String> {
        let mut suggestions = Vec::new();

        if let Some(prefs) = self.user_preferences.get(user_id) {
            // Check for patterns that suggest adjustments
            if prefs.adaptation_intensity < 0.3 {
                suggestions.push(
                    "Consider increasing adaptation intensity for better personalization"
                        .to_string(),
                );
            }

            if !prefs.auto_adaptation_enabled {
                suggestions.push("Manual corrections detected - consider enabling auto-adaptation with supervision".to_string());
            }

            if prefs.context_sensitivity > 0.8 {
                suggestions.push(
                    "High context sensitivity may cause over-adaptation - consider balancing"
                        .to_string(),
                );
            }
        }

        suggestions
    }
}

/// Feedback collection interface
pub struct FeedbackCollector {
    pub analyzer: FeedbackAnalyzer,
    pub storage: EncryptedStorage,
    pub max_events: usize,
}

/// User Feedback System - main entry point for feedback management
pub struct UserFeedbackSystem {
    pub collector: FeedbackCollector,
}

impl UserFeedbackSystem {
    pub unsafe fn new(
        privacy_level: crate::privacy_enforcement::PrivacyLevel,
    ) -> Result<Self, String> {
        // Initialize with appropriate storage based on privacy level
        let storage = crate::storage::EncryptedStorage::new()?;
        let collector = FeedbackCollector::new(storage);
        Ok(UserFeedbackSystem { collector })
    }

    pub unsafe fn collect_feedback(&mut self, event: FeedbackEvent) -> Result<(), String> {
        self.collector.collect_feedback(event)
    }

    pub unsafe fn get_feedback_stats(
        &self,
        user_id: &str,
    ) -> std::collections::HashMap<String, u64> {
        unsafe { self.collector.get_feedback_stats(user_id) }
    }
}

impl FeedbackCollector {
    pub unsafe fn new(storage: EncryptedStorage) -> Self {
        FeedbackCollector {
            analyzer: FeedbackAnalyzer::new(),
            storage,
            max_events: 10000,
        }
    }

    /// Collects feedback from various sources
    pub unsafe fn collect_feedback(&mut self, event: FeedbackEvent) -> Result<(), String> {
        // Validate feedback event
        if event.user_id.is_empty() {
            return Err("User ID cannot be empty".to_string());
        }

        // Store feedback event
        let event_data = String::from_utf8(
            crate::custom_serde_json::to_vec(&event)
                .map_err(|e| format!("Serialization error: {}", e))?,
        )
        .map_err(|e| format!("UTF-8 error: {}", e))?;

        let key = format!("feedback_{}_{}", event.user_id, event.event_id);
        self.storage.store(&key, event_data.as_bytes())?;

        // Update analyzer
        self.analyzer.record_feedback(event);

        // Maintain event limit
        while self.analyzer.feedback_events.len() > self.max_events {
            self.analyzer.feedback_events.remove(0);
        }

        Ok(())
    }

    /// Gets feedback statistics for a user
    pub unsafe fn get_feedback_stats(&self, user_id: &str) -> HashMap<String, u64> {
        let user_events: Vec<_> = self
            .analyzer
            .feedback_events
            .iter()
            .filter(|e| e.user_id == user_id)
            .collect();

        let mut stats = HashMap::new();
        stats.insert("total_events".to_string(), user_events.len() as u64);
        stats.insert(
            "thumbs_up".to_string(),
            user_events
                .iter()
                .filter(|e| matches!(e.feedback_type, FeedbackType::ThumbsUp))
                .count() as u64,
        );
        stats.insert(
            "thumbs_down".to_string(),
            user_events
                .iter()
                .filter(|e| matches!(e.feedback_type, FeedbackType::ThumbsDown))
                .count() as u64,
        );

        stats
    }
}
