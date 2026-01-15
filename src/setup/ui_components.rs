//! # Setup UI Components
//!
//! UI components and widgets for the first-time setup experience.

use crate::conversational_ai::NarrativeStyle;
use crate::privacy_enforcement::PrivacyLevel;
use crate::setup::data_structures::{SetupData, SetupStep};
use crate::setup::first_time_setup::FirstTimeSetup;
use crate::ui_framework::{BuildCtx, Button, Data, Flex, Label, Lens, TextBox, Widget};

/// UI components for the setup process
pub struct SetupUI {
    /// Main UI framework instance
    pub ui: crate::ui_framework::Ui<SetupData>,
    /// Current step widget
    pub current_widget: Box<dyn Widget<SetupData>>,
    /// Setup completion callback
    pub on_complete: Option<Box<dyn Fn() + Send + Sync>>,
}

/// Setup interface widget factory
pub struct SetupInterface;

impl SetupInterface {
    /// Create main setup interface widget
    pub fn create_interface() -> impl Widget<SetupData> {
        Flex::column()
            .with_child(
                // Header
                Label::new(|data: &SetupData| match data.current_step {
                    SetupStep::Welcome => "Welcome to Oxide!".to_string(),
                    SetupStep::PrivacySetup => "Privacy & Security Setup".to_string(),
                    SetupStep::Personalization => "Personalization".to_string(),
                    SetupStep::AiIntroduction => "Meet Your AI Assistant".to_string(),
                    SetupStep::FinalConfiguration => "Final Configuration".to_string(),
                    SetupStep::Complete => "Setup Complete!".to_string(),
                })
            )
            .with_spacer(20.0)
            .with_child(
                // Current step content
                Flex::column()
                    .with_child(Label::new(|data: &SetupData| {
                        match data.current_step {
                            SetupStep::Welcome => "Welcome! Let's get you set up with Oxide, your conversational AI companion for exploring knowledge and making meaningful connections.".to_string(),
                            SetupStep::PrivacySetup => "Your privacy is our priority. Let's configure your privacy settings to ensure your data stays secure.".to_string(),
                            SetupStep::Personalization => "Help us personalize your experience by sharing your interests and preferences.".to_string(),
                            SetupStep::AiIntroduction => "Meet your AI assistant! Let's introduce you to how Oxide works.".to_string(),
                            SetupStep::FinalConfiguration => "Almost done! Let's configure your final settings.".to_string(),
                            SetupStep::Complete => "Perfect! Your setup is complete. Welcome to Oxide!".to_string(),
                        }
                    }))
            )
            .with_spacer(20.0)
            .with_child(
                // Step-specific widgets container
                Flex::column().with_child(Label::new(|_| "Step content will be here".to_string()))
            )
            .with_spacer(20.0)
            .with_child(
                // Navigation buttons
                Flex::row()
                    .with_child(Button::new("Back").on_click(|ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                        data.current_step = FirstTimeSetup::get_previous_step(&data.current_step);
                        ctx.data_changed = true;
                    }))
                    .with_spacer(20.0)
                    .with_child(Button::new("Next").on_click(|ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                        data.current_step = FirstTimeSetup::get_next_step(&data.current_step);
                        ctx.data_changed = true;
                    }))
            )
    }

    /// Create widget for current setup step
    pub fn create_step_widget(step: &SetupStep) -> Box<dyn Widget<SetupData>> {
        match step {
            SetupStep::Welcome => Box::new(Self::create_welcome_step()),
            SetupStep::PrivacySetup => Box::new(Self::create_privacy_step()),
            SetupStep::Personalization => Box::new(Self::create_personalization_step()),
            SetupStep::AiIntroduction => Box::new(Self::create_ai_introduction_step()),
            SetupStep::FinalConfiguration => Box::new(Self::create_configuration_step()),
            SetupStep::Complete => Box::new(Self::create_completion_step()),
        }
    }

    /// Create welcome step widget
    pub fn create_welcome_step() -> impl Widget<SetupData> {
        Flex::column()
            .with_child(
                Label::new(|_: &SetupData| {
                    "🌟 Welcome to Oxide! 🌟\n\n\
                     Oxide is your conversational AI companion that helps you explore knowledge, \
                     discover meaningful connections, and engage in rich, narrative-driven conversations.\n\n\
                     Let's get you set up in just a few simple steps.".to_string()
                })
            )
            .with_spacer(30.0)
            .with_child(
                Button::new("Get Started")
                    .on_click(|ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                        data.current_step = SetupStep::PrivacySetup;
                        ctx.data_changed = true;
                    })
            )
    }

    /// Create privacy setup step widget
    pub fn create_privacy_step() -> impl Widget<SetupData> {
        Flex::column()
            .with_child(Label::new(|_: &SetupData| {
                "Choose your privacy level:".to_string()
            }))
            .with_spacer(15.0)
            .with_child(
                Flex::column()
                    .with_child(
                        Button::new(
                            "🔒 Maximum Privacy",
                        )
                        .on_click(
                            |ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.privacy_level = PrivacyLevel::Maximum;
                                data.config_options.analytics_enabled = false;
                                ctx.data_changed = true;
                            },
                        ),
                    )
                    .with_spacer(10.0)
                    .with_child(
                        Button::new(
                            "🔐 High Privacy (Recommended)",
                        )
                        .on_click(
                            |ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.privacy_level = PrivacyLevel::High;
                                data.config_options.analytics_enabled = false;
                                ctx.data_changed = true;
                            },
                        ),
                    )
                    .with_spacer(10.0)
                    .with_child(
                        Button::new(
                            "🛡️ Standard Privacy",
                        )
                        .on_click(
                            |ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.privacy_level = PrivacyLevel::Standard;
                                data.config_options.analytics_enabled = true;
                                ctx.data_changed = true;
                            },
                        ),
                    ),
            )
            .with_spacer(20.0)
            .with_child(Label::new(|data: &SetupData| match data.privacy_level {
                PrivacyLevel::Maximum => {
                    "Maximum: No data collection, enhanced security features enabled.".to_string()
                }
                PrivacyLevel::High => {
                    "High: Minimal anonymous analytics, strong privacy protections.".to_string()
                }
                PrivacyLevel::Standard => {
                    "Standard: Balanced privacy with helpful analytics.".to_string()
                }
                PrivacyLevel::Low => "Low: More analytics for enhanced features.".to_string(),
                PrivacyLevel::Medium => {
                    "Medium: Moderate privacy with enhanced analytics.".to_string()
                }
                PrivacyLevel::Basic => {
                    "Basic: Standard privacy settings with full analytics.".to_string()
                }
                PrivacyLevel::None => {
                    "None: All features enabled, minimal privacy restrictions.".to_string()
                }
            }))
    }

    /// Create personalization step widget
    pub fn create_personalization_step() -> impl Widget<SetupData> {
        Flex::column()
            .with_child(Label::new(|_: &SetupData| {
                "What should we call you?".to_string()
            }))
            .with_spacer(10.0)
            .with_child(
                TextBox::new()
                    .with_placeholder("Enter your name")
                    .lens(Lens::new(
                        |data: &SetupData| data.user_name.clone(),
                        |data: &mut SetupData, name: String| {
                            data.user_name = name;
                        },
                    )),
            )
            .with_spacer(20.0)
            .with_child(Label::new(|_: &SetupData| {
                "Choose your preferred conversation style:".to_string()
            }))
            .with_spacer(15.0)
            .with_child(
                Flex::row()
                    .with_child(
                        Button::new("💬 Casual")
                            .on_click(|ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.narrative_style = NarrativeStyle::Casual;
                                ctx.data_changed = true;
                            }),
                    )
                    .with_spacer(10.0)
                    .with_child(
                        Button::new("📚 Academic")
                            .on_click(|ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.narrative_style = NarrativeStyle::Academic;
                                ctx.data_changed = true;
                            }),
                    )
                    .with_spacer(10.0)
                    .with_child(
                        Button::new(
                            "📖 Storyteller",
                        )
                        .on_click(
                            |ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.narrative_style = NarrativeStyle::Storyteller;
                                ctx.data_changed = true;
                            },
                        ),
                    ),
            )
            .with_spacer(10.0)
            .with_child(
                Flex::row()
                    .with_child(
                        Button::new("⚙️ Technical")
                            .on_click(|ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.narrative_style = NarrativeStyle::Technical;
                                ctx.data_changed = true;
                            }),
                    )
                    .with_spacer(10.0)
                    .with_child(
                        Button::new(
                            "🎭 Philosophical",
                        )
                        .on_click(
                            |ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.narrative_style = NarrativeStyle::Philosophical;
                                ctx.data_changed = true;
                            },
                        ),
                    )
                    .with_spacer(10.0)
                    .with_child(
                        Button::new("😊 Humorous")
                            .on_click(|ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.narrative_style = NarrativeStyle::Humorous;
                                ctx.data_changed = true;
                            }),
                    ),
            )
    }

    /// Create AI introduction step widget
    pub fn create_ai_introduction_step() -> impl Widget<SetupData> {
        Flex::column()
            .with_child(
                Label::new(|_: &SetupData| {
                    "🤖 Meet Your AI Assistant\n\n\
                     I'm excited to be your guide through the world of knowledge! I can help you:\n\n\
                     • Explore topics through engaging stories\n\
                     • Discover meaningful connections between ideas\n\
                     • Adapt my communication style to your preferences\n\
                     • Provide privacy-focused, contextual assistance\n\n\
                     Would you like me to demonstrate how I work?".to_string()
                })
            )
            .with_spacer(20.0)
            .with_child(
                Button::new("Show me how it works!")
                    .on_click(|ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                        // Trigger AI demonstration
                        ctx.data_changed = true;
                    })
            )
    }

    /// Create final configuration step widget
    pub fn create_configuration_step() -> impl Widget<SetupData> {
        Flex::column()
            .with_child(Label::new(|_: &SetupData| {
                "Final Configuration:".to_string()
            }))
            .with_spacer(15.0)
            .with_child(
                Flex::column()
                    .with_child(
                        Button::new(
                            "Hardware Acceleration",
                        )
                        .on_click(
                            |ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.config_options.hardware_acceleration =
                                    !data.config_options.hardware_acceleration;
                                ctx.data_changed = true;
                            },
                        ),
                    )
                    .with_spacer(10.0)
                    .with_child(
                        Button::new(
                            "Auto-launch on startup",
                        )
                        .on_click(
                            |ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.config_options.auto_launch = !data.config_options.auto_launch;
                                ctx.data_changed = true;
                            },
                        ),
                    )
                    .with_spacer(10.0)
                    .with_child(
                        Button::new(
                            "Cross-domain connections",
                        )
                        .on_click(
                            |ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                                data.config_options.search_preferences.cross_domain_enabled =
                                    !data.config_options.search_preferences.cross_domain_enabled;
                                ctx.data_changed = true;
                            },
                        ),
                    ),
            )
    }

    /// Create completion step widget
    pub fn create_completion_step() -> impl Widget<SetupData> {
        Flex::column()
            .with_child(
                Label::new(|data: &SetupData| {
                    format!("🎉 Setup Complete, {}!\n\n\
                             Welcome to Oxide! Your conversational AI companion is ready to help you \
                             explore knowledge and discover meaningful connections.\n\n\
                             Privacy Level: {:?}\n\
                             Narrative Style: {:?}\n\
                             Ready to start your journey!", data.user_name, data.privacy_level, data.narrative_style)
                })
            )
            .with_spacer(30.0)
            .with_child(
                Button::new("Start Using Oxide!")
                    .on_click(|ctx: &mut BuildCtx<SetupData>, data: &mut SetupData| {
                        data.setup_complete = true;
                        ctx.data_changed = true;
                    })
            )
    }

    /// Get previous step in setup sequence
    pub fn get_previous_step(current: &SetupStep) -> SetupStep {
        match current {
            SetupStep::Welcome => SetupStep::Welcome,
            SetupStep::PrivacySetup => SetupStep::Welcome,
            SetupStep::Personalization => SetupStep::PrivacySetup,
            SetupStep::AiIntroduction => SetupStep::Personalization,
            SetupStep::FinalConfiguration => SetupStep::AiIntroduction,
            SetupStep::Complete => SetupStep::FinalConfiguration,
        }
    }

    /// Get next step in setup sequence
    pub fn get_next_step(current: &SetupStep) -> SetupStep {
        match current {
            SetupStep::Welcome => SetupStep::PrivacySetup,
            SetupStep::PrivacySetup => SetupStep::Personalization,
            SetupStep::Personalization => SetupStep::AiIntroduction,
            SetupStep::AiIntroduction => SetupStep::FinalConfiguration,
            SetupStep::FinalConfiguration => SetupStep::Complete,
            SetupStep::Complete => SetupStep::Complete,
        }
    }
}

/// Helper functions for step navigation
pub struct StepNavigation;

impl StepNavigation {
    /// Navigate to the next step
    pub fn go_to_next_step(data: &mut SetupData) {
        data.current_step = SetupInterface::get_next_step(&data.current_step);
    }

    /// Navigate to the previous step
    pub fn go_to_previous_step(data: &mut SetupData) {
        data.current_step = SetupInterface::get_previous_step(&data.current_step);
    }

    /// Check if we can go to the next step
    pub fn can_go_next(current_step: &SetupStep) -> bool {
        !matches!(current_step, SetupStep::Complete)
    }

    /// Check if we can go to the previous step
    pub fn can_go_previous(current_step: &SetupStep) -> bool {
        !matches!(current_step, SetupStep::Welcome)
    }
}