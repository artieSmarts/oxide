//! # First-Time Setup Orchestrator
//!
//! Main orchestrator for the first-time setup experience using modular components.

use std::sync::Arc;

use crate::conversational_ai::{ConversationalAI, NarrativeStyle, UserPreferences};
use crate::custom_tokio::sync::RwLock;
use crate::gui_launcher::{GuiEvent, GuiLauncher};
use crate::privacy_enforcement::{PrivacyLevel, privacy_types::PrivacyController};
use crate::sensors::ContextData;

use crate::ui_framework::{BuildCtx, Widget};

use crate::setup::configuration::SetupConfigurationManager;
use crate::setup::data_structures::SetupData;
use crate::setup::ui_components::SetupInterface;

/// First-time setup orchestrator - simplified and modular
pub struct FirstTimeSetup {
    /// Setup data
    data: SetupData,
    /// Conversational AI for guided setup
    conversational_ai: Arc<RwLock<ConversationalAI>>,
    /// Privacy controller
    privacy_controller: PrivacyController,
    /// Configuration manager
    config_manager: SetupConfigurationManager,
    /// Setup UI components
    setup_ui: Option<SetupUI>,
    /// Current session ID for AI interaction
    session_id: Option<String>,
}

/// Simplified UI wrapper
pub struct SetupUI {
    /// Main UI framework instance
    ui: crate::ui_framework::Ui<SetupData>,
    /// Current step widget
    current_widget: Box<dyn Widget<SetupData>>,
    /// Setup completion callback
    on_complete: Option<Box<dyn Fn() + Send + Sync>>,
}

impl FirstTimeSetup {
    /// Create new first-time setup experience
    pub fn new() -> Self {
        let privacy_controller = PrivacyController::new(PrivacyLevel::High);
        let config_manager = SetupConfigurationManager::new();

        Self {
            data: SetupData::default(),
            conversational_ai: Arc::new(RwLock::new(ConversationalAI::new())),
            privacy_controller,
            config_manager,
            setup_ui: None,
            session_id: None,
        }
    }

    /// Start the setup process
    pub async fn start_setup(&mut self, gui_launcher: &mut GuiLauncher) -> Result<(), String> {
        // Initialize conversational AI session for guided setup
        let mut ai_lock = self.conversational_ai.write().await;
        self.session_id = Some(ai_lock.start_session(
            "setup_user".to_string(),
            "first_time_setup".to_string(),
            NarrativeStyle::Casual,
        )?);
        drop(ai_lock);

        // Create setup UI
        self.create_setup_ui(gui_launcher).await?;

        // Send welcome message through AI
        self.send_ai_guidance("welcome").await?;

        Ok(())
    }

    /// Create setup UI components
    async fn create_setup_ui(&mut self, gui_launcher: &mut GuiLauncher) -> Result<(), String> {
        // Note: initialize_ui() is called by GuiLauncher::new(), so we don't need to call it here
        // The GUI launcher should already have an initialized UI

        // Create UI with the initialized renderer from GUI launcher
        if let Some(ref gui_ui) = gui_launcher.ui {
            let renderer = gui_ui.get_renderer().clone();

            // Create a simple setup interface using our modular components
            let setup_widget = SetupInterface::create_interface();

            let ui = crate::ui_framework::Ui::new(setup_widget, renderer);

            // Create a simple welcome widget
            let welcome_widget = SetupInterface::create_step_widget(&self.data.current_step);

            let setup_ui = SetupUI {
                ui,
                current_widget: welcome_widget,
                on_complete: Some(Box::new(|| {
                    println!("Setup completed!");
                })),
            };

            self.setup_ui = Some(setup_ui);
        } else {
            return Err("GUI launcher UI not initialized".to_string());
        }

        Ok(())
    }

    /// Send AI guidance for current step
    async fn send_ai_guidance(&self, step: &str) -> Result<(), String> {
        if let Some(session_id) = &self.session_id {
            let mut ai_lock = self.conversational_ai.write().await;

            let guidance_message = match step {
                "welcome" => {
                    "I'm here to guide you through the setup process. Let's start with privacy settings."
                }
                "privacy" => {
                    "Privacy is fundamental to Oxide. Choose the level that feels right for you."
                }
                "personalization" => {
                    "Now let's personalize your experience. What's your name and preferred communication style?"
                }
                "ai_intro" => {
                    "Great! Now let me show you how I can help you explore knowledge in engaging ways."
                }
                "config" => {
                    "Almost done! Let's configure your final settings for the best experience."
                }
                "complete" => "Perfect! Your setup is complete. Welcome to Oxide!",
                _ => "Let's continue with the setup process.",
            };

            let context = ContextData::default();
            let _response = ai_lock
                .process_input(session_id, guidance_message, &context)
                .await?;
        }

        Ok(())
    }

    /// Update setup data
    pub fn update_data(&mut self, new_data: SetupData) {
        self.data = new_data;
    }

    /// Get current setup data
    pub fn get_data(&self) -> &SetupData {
        &self.data
    }

    /// Check if setup is complete
    pub fn is_complete(&self) -> bool {
        self.data.setup_complete
    }

    /// Complete the setup process
    pub async fn complete_setup(&mut self, gui_launcher: &mut GuiLauncher) -> Result<(), String> {
        // Save configuration using our config manager
        self.config_manager.save_configuration(&self.data).await?;

        // Update GUI launcher state
        gui_launcher.push_event(GuiEvent::FirstTimeSetupCompleted);

        // Generate final AI welcome message
        self.send_ai_guidance("complete").await?;

        Ok(())
    }

    /// Generate user preferences from setup data
    pub fn generate_user_preferences(&self) -> UserPreferences {
        self.config_manager.generate_user_preferences(&self.data)
    }

    /// Get the next setup step
    pub fn get_next_step(step: &super::SetupStep) -> super::SetupStep {
        match step {
            super::SetupStep::Welcome => super::SetupStep::PrivacySetup,
            super::SetupStep::PrivacySetup => super::SetupStep::Personalization,
            super::SetupStep::Personalization => super::SetupStep::AiIntroduction,
            super::SetupStep::AiIntroduction => super::SetupStep::FinalConfiguration,
            super::SetupStep::FinalConfiguration => super::SetupStep::Complete,
            super::SetupStep::Complete => super::SetupStep::Complete,
        }
    }

    /// Get the previous setup step
    pub fn get_previous_step(step: &super::SetupStep) -> super::SetupStep {
        match step {
            super::SetupStep::Welcome => super::SetupStep::Welcome,
            super::SetupStep::PrivacySetup => super::SetupStep::Welcome,
            super::SetupStep::Personalization => super::SetupStep::PrivacySetup,
            super::SetupStep::AiIntroduction => super::SetupStep::Personalization,
            super::SetupStep::FinalConfiguration => super::SetupStep::AiIntroduction,
            super::SetupStep::Complete => super::SetupStep::FinalConfiguration,
        }
    }
}

impl Default for FirstTimeSetup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_setup_data_creation() {
        let data = SetupData::default();
        assert_eq!(data.current_step, SetupStep::Welcome);
        assert_eq!(data.privacy_level, PrivacyLevel::High);
        assert!(!data.setup_complete);
    }

    #[test]
    fn test_step_progression() {
        let mut data = SetupData::default();

        assert_eq!(data.current_step, SetupStep::Welcome);

        data.current_step = super::FirstTimeSetup::get_next_step(&data.current_step);
        assert_eq!(data.current_step, SetupStep::PrivacySetup);

        data.current_step = super::FirstTimeSetup::get_next_step(&data.current_step);
        assert_eq!(data.current_step, SetupStep::Personalization);

        // Test backward navigation
        data.current_step = super::FirstTimeSetup::get_previous_step(&data.current_step);
        assert_eq!(data.current_step, SetupStep::PrivacySetup);
    }
}
