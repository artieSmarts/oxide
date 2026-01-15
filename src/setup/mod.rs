//! # Setup Module
//!
//! Modular first-time setup system for Oxide browser.

pub mod configuration;
pub mod data_structures;
pub mod first_time_setup;
pub mod ui_components;

// Re-export commonly used types
pub use data_structures::{
    PrivacyConfiguration, SearchDepth, SearchPreferences, SetupCompletionRecord, SetupConfig,
    SetupConfigurationRecord, SetupData, SetupMetadata, SetupStep, SystemPreferences, UserProfile,
};

pub use configuration::SetupConfigurationManager;
pub use ui_components::{SetupInterface, SetupUI, StepNavigation};
