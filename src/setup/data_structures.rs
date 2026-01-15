//! # Setup Data Structures
//!
//! Core data structures for the first-time setup experience.

use crate::conversational_ai::NarrativeStyle;
use crate::privacy_enforcement::PrivacyLevel;

/// Setup data structure containing all user configuration
#[derive(Debug, Clone, PartialEq)]
pub struct SetupData {
    /// Current setup step
    pub current_step: SetupStep,
    /// User's name
    pub user_name: String,
    /// Selected privacy level
    pub privacy_level: PrivacyLevel,
    /// Preferred narrative style
    pub narrative_style: NarrativeStyle,
    /// User's interests
    pub interests: Vec<String>,
    /// Setup completion status
    pub setup_complete: bool,
    /// Configuration options
    pub config_options: SetupConfig,
}

impl crate::ui_framework::Data for SetupData {}

/// Setup configuration options
#[derive(Debug, Clone, PartialEq)]
pub struct SetupConfig {
    /// Enable hardware acceleration
    pub hardware_acceleration: bool,
    /// Enable analytics (privacy-respecting)
    pub analytics_enabled: bool,
    /// Auto-launch on startup
    pub auto_launch: bool,
    /// Default search preferences
    pub search_preferences: SearchPreferences,
}

/// Search preferences for setup
#[derive(Debug, Clone, PartialEq)]
pub struct SearchPreferences {
    /// Preferred search depth
    pub search_depth: SearchDepth,
    /// Connection sensitivity
    pub connection_sensitivity: f64,
    /// Enable cross-domain connections
    pub cross_domain_enabled: bool,
}

/// Search depth levels
#[derive(Debug, Clone, PartialEq)]
pub enum SearchDepth {
    Quick,    // Fast, surface-level results
    Balanced, // Moderate depth
    Deep,     // Comprehensive exploration
}

/// Steps in the first-time setup process
#[derive(Debug, Clone, PartialEq)]
pub enum SetupStep {
    Welcome,
    PrivacySetup,
    Personalization,
    AiIntroduction,
    FinalConfiguration,
    Complete,
}

/// Setup metadata
#[derive(Debug, Clone)]
pub struct SetupMetadata {
    pub setup_timestamp: u64,
    pub setup_version: String,
    pub platform: String,
    pub architecture: String,
}

/// Complete setup configuration record
#[derive(Debug, Clone)]
pub struct SetupConfigurationRecord {
    pub user_profile: UserProfile,
    pub privacy_settings: PrivacyConfiguration,
    pub system_preferences: SystemPreferences,
    pub setup_metadata: SetupMetadata,
}

impl SetupConfigurationRecord {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"user_profile":{{"name":"{}","interests":{:?},"narrative_style":"{:?}"}},"privacy_settings":{{"privacy_level":"{:?}","analytics_enabled":{}}},"system_preferences":{{"hardware_acceleration":{},"auto_launch":{},"search_depth":"{:?}","connection_sensitivity":{},"cross_domain_enabled":{}}},"setup_metadata":{{"setup_timestamp":{},"setup_version":"{}","platform":"{}","architecture":"{}"}}}}"#,
            self.user_profile.name,
            self.user_profile.interests,
            self.user_profile.narrative_style,
            self.privacy_settings.privacy_level,
            self.privacy_settings.analytics_enabled,
            self.system_preferences.hardware_acceleration,
            self.system_preferences.auto_launch,
            self.system_preferences.search_depth,
            self.system_preferences.connection_sensitivity,
            self.system_preferences.cross_domain_enabled,
            self.setup_metadata.setup_timestamp,
            self.setup_metadata.setup_version,
            self.setup_metadata.platform,
            self.setup_metadata.architecture,
        )
    }
}

/// User profile information
#[derive(Debug, Clone)]
pub struct UserProfile {
    pub name: String,
    pub interests: Vec<String>,
    pub narrative_style: NarrativeStyle,
}

/// Privacy configuration
#[derive(Debug, Clone)]
pub struct PrivacyConfiguration {
    pub privacy_level: PrivacyLevel,
    pub analytics_enabled: bool,
}

/// System preferences
#[derive(Debug, Clone)]
pub struct SystemPreferences {
    pub hardware_acceleration: bool,
    pub auto_launch: bool,
    pub search_depth: SearchDepth,
    pub connection_sensitivity: f64,
    pub cross_domain_enabled: bool,
}

/// Setup completion record
#[derive(Debug, Clone)]
pub struct SetupCompletionRecord {
    pub completion_timestamp: u64,
    pub setup_version: String,
    pub completion_status: String,
    pub user_id: String,
}

impl SetupCompletionRecord {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"completion_timestamp":{},"setup_version":"{}","completion_status":"{}","user_id":"{}"}}"#,
            self.completion_timestamp, self.setup_version, self.completion_status, self.user_id,
        )
    }
}

impl Default for SetupData {
    fn default() -> Self {
        Self {
            current_step: SetupStep::Welcome,
            user_name: String::new(),
            privacy_level: PrivacyLevel::High,
            narrative_style: NarrativeStyle::Casual,
            interests: Vec::new(),
            setup_complete: false,
            config_options: SetupConfig {
                hardware_acceleration: true,
                analytics_enabled: false,
                auto_launch: false,
                search_preferences: SearchPreferences {
                    search_depth: SearchDepth::Balanced,
                    connection_sensitivity: 0.6,
                    cross_domain_enabled: true,
                },
            },
        }
    }
}
