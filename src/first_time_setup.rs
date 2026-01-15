//! # First-Time Setup Experience
//!
//! Welcome experience for new users with initial configuration,
//! privacy setup, and conversational AI introduction.

pub use crate::setup::{
    PrivacyConfiguration, SearchDepth, SearchPreferences, SetupCompletionRecord, SetupConfig,
    SetupConfigurationManager, SetupConfigurationRecord, SetupData, SetupInterface, SetupMetadata,
    SetupStep, SetupUI, StepNavigation, SystemPreferences, UserProfile,
};

// Import FirstTimeSetup from its actual implementation location
pub use crate::setup::SetupUI as SetupInterfaceWrapper;
pub use crate::setup::first_time_setup::FirstTimeSetup;
pub use FirstTimeSetup as SetupManager;
