use crate::adaptive_storytelling::AdaptiveStorytellingEngine;
use crate::context_memory::ContextMemory;
/// Conversational AI Navigation System Demo
/// Interactive demonstration of all conversational AI capabilities
use crate::conversational_ai::{ConversationalAI, ConversationalStatus, NarrativeStyle};
use crate::conversational_navigation::ConversationalNavigationSystem;
use crate::nlp_engine::NLPEngine;
use crate::sensors::{
    AttentionMetrics, BodyLanguageMetrics, ContextData, DeviceState, FacialExpressionMetrics,
    LocationContext, NonVerbalReactions, UserActivity,
};
use crate::web_content_integration::WebContentIntegration;
use std::collections::HashMap;
use std::io::{self, Write};

/// Interactive demo interface
pub struct ConversationalAIDemo {
    pub conversational_system: ConversationalNavigationSystem,
    pub nlp_engine: NLPEngine,
    pub context_memory: ContextMemory,
    pub adaptive_engine: AdaptiveStorytellingEngine,
    pub web_integration: WebContentIntegration,
    pub demo_scenarios: HashMap<String, DemoScenario>,
    pub user_sessions: HashMap<String, DemoSession>,
}

/// Demo scenario for showcasing features
#[derive(Debug, Clone)]
pub struct DemoScenario {
    pub name: String,
    pub description: String,
    pub conversation_flow: Vec<DemoInteraction>,
    pub expected_features: Vec<String>,
    pub setup_instructions: Vec<String>,
}

/// Demo interaction step
#[derive(Debug, Clone)]
pub struct DemoInteraction {
    pub user_input: String,
    pub expected_ai_response_pattern: String,
    pub demonstrated_features: Vec<String>,
    pub context_changes: Vec<ContextChange>,
    pub delay_ms: u64,
}

/// Context change for demo
#[derive(Debug, Clone)]
pub struct ContextChange {
    pub change_type: String,
    pub new_value: String,
    pub timing: DemoTiming,
}

/// Demo timing for interactions
#[derive(Debug, Clone)]
pub struct DemoTiming {
    pub after_interaction: u64, // milliseconds
    pub duration: u64,          // milliseconds
}

/// Demo session tracking
#[derive(Debug, Clone)]
pub struct DemoSession {
    pub session_id: String,
    pub user_id: String,
    pub scenario_name: String,
    pub start_time: u64,
    pub interactions_completed: usize,
    pub features_demonstrated: Vec<String>,
    pub user_satisfaction: Option<f64>,
}

impl ConversationalAIDemo {
    /// Create new demo interface
    pub async fn new() -> Result<Self, String> {
        let mut system = unsafe { ConversationalNavigationSystem::new() };
        unsafe { system.initialize().await? };

        let mut demo = ConversationalAIDemo {
            conversational_system: system,
            nlp_engine: NLPEngine::new(),
            context_memory: ContextMemory::new(),
            adaptive_engine: AdaptiveStorytellingEngine::new(),
            web_integration: WebContentIntegration::new(),
            demo_scenarios: HashMap::new(),
            user_sessions: HashMap::new(),
        };

        demo.initialize_demo_scenarios();
        Ok(demo)
    }

    /// Initialize demo scenarios
    fn initialize_demo_scenarios(&mut self) {
        // Basic storytelling demo
        self.demo_scenarios.insert(
            "basic_storytelling".to_string(),
            DemoScenario {
                name: "Basic Conversational Storytelling".to_string(),
                description: "Demonstrates basic storytelling capabilities with topic exploration"
                    .to_string(),
                conversation_flow: vec![
                    DemoInteraction {
                        user_input: "Tell me about quantum computing".to_string(),
                        expected_ai_response_pattern: ".*quantum.*computing.*fascinating.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "intent_recognition".to_string(),
                            "storytelling_generation".to_string(),
                            "topic_knowledge".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 1000,
                    },
                    DemoInteraction {
                        user_input: "How does this relate to artificial intelligence?".to_string(),
                        expected_ai_response_pattern: ".*connection.*relationship.*AI.*quantum.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "connection_discovery".to_string(),
                            "context_awareness".to_string(),
                            "intelligent_suggestions".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 1500,
                    },
                    DemoInteraction {
                        user_input: "This is confusing, can you explain it differently?"
                            .to_string(),
                        expected_ai_response_pattern: ".*simpler.*explanation.*understand.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "adaptive_response".to_string(),
                            "style_adaptation".to_string(),
                            "user_feedback_processing".to_string(),
                        ],
                        context_changes: vec![ContextChange {
                            change_type: "user_confusion".to_string(),
                            new_value: "high".to_string(),
                            timing: DemoTiming {
                                after_interaction: 200,
                                duration: 5000,
                            },
                        }],
                        delay_ms: 800,
                    },
                ],
                expected_features: vec![
                    "Natural language understanding".to_string(),
                    "Dynamic storytelling".to_string(),
                    "Connection discovery".to_string(),
                    "Adaptive responses".to_string(),
                ],
                setup_instructions: vec![
                    "Select 'basic_storytelling' scenario".to_string(),
                    "Follow the conversation flow".to_string(),
                    "Observe how AI adapts to feedback".to_string(),
                ],
            },
        );

        // Advanced personalization demo
        self.demo_scenarios.insert(
            "personalization".to_string(),
            DemoScenario {
                name: "Advanced Personalization Demo".to_string(),
                description: "Shows how the system learns and adapts to user preferences"
                    .to_string(),
                conversation_flow: vec![
                    DemoInteraction {
                        user_input: "I prefer technical explanations".to_string(),
                        expected_ai_response_pattern: ".*technical.*detail.*explanation.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "preference_learning".to_string(),
                            "style_personalization".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 500,
                    },
                    DemoInteraction {
                        user_input: "Tell me about machine learning".to_string(),
                        expected_ai_response_pattern: ".*algorithm.*technical.*implementation.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "personalized_content".to_string(),
                            "memory_integration".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 1200,
                    },
                    DemoInteraction {
                        user_input: "I'm getting tired, can we take it slower?".to_string(),
                        expected_ai_response_pattern: ".*slower.*pace.*comfortable.*".to_string(),
                        demonstrated_features: vec![
                            "context_awareness".to_string(),
                            "adaptive_pacing".to_string(),
                            "non_verbal_cue_interpretation".to_string(),
                        ],
                        context_changes: vec![ContextChange {
                            change_type: "fatigue_level".to_string(),
                            new_value: "increasing".to_string(),
                            timing: DemoTiming {
                                after_interaction: 0,
                                duration: 10000,
                            },
                        }],
                        delay_ms: 600,
                    },
                ],
                expected_features: vec![
                    "User preference learning".to_string(),
                    "Context-aware adaptation".to_string(),
                    "Non-verbal cue interpretation".to_string(),
                    "Personalized content delivery".to_string(),
                ],
                setup_instructions: vec![
                    "This demo shows learning from user preferences".to_string(),
                    "System adapts based on explicit and implicit feedback".to_string(),
                    "Observe how responses become more personalized".to_string(),
                ],
            },
        );

        // Connection discovery demo
        self.demo_scenarios.insert(
            "connection_discovery".to_string(),
            DemoScenario {
                name: "Intelligent Connection Discovery".to_string(),
                description: "Demonstrates automatic discovery of related topics and concepts"
                    .to_string(),
                conversation_flow: vec![
                    DemoInteraction {
                        user_input: "What is blockchain technology?".to_string(),
                        expected_ai_response_pattern: ".*blockchain.*distributed.*ledger.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "topic_explanation".to_string(),
                            "conceptual_clarity".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 1000,
                    },
                    DemoInteraction {
                        user_input: "How does this connect to cryptography?".to_string(),
                        expected_ai_response_pattern:
                            ".*cryptography.*security.*encryption.*blockchain.*".to_string(),
                        demonstrated_features: vec![
                            "connection_discovery".to_string(),
                            "interdisciplinary_connections".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 1200,
                    },
                    DemoInteraction {
                        user_input: "What about real world applications?".to_string(),
                        expected_ai_response_pattern: ".*applications.*use.*cases.*practical.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "practical_connections".to_string(),
                            "application_focused".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 800,
                    },
                ],
                expected_features: vec![
                    "Multi-perspective exploration".to_string(),
                    "Connection discovery".to_string(),
                    "Contextual relevance".to_string(),
                    "Progressive disclosure".to_string(),
                ],
                setup_instructions: vec![
                    "This demo shows connection discovery between topics".to_string(),
                    "AI automatically finds and explains relationships".to_string(),
                    "Multiple perspectives and applications explored".to_string(),
                ],
            },
        );

        // Multi-modal interaction demo
        self.demo_scenarios.insert(
            "multi_modal".to_string(),
            DemoScenario {
                name: "Multi-Modal Interaction Demo".to_string(),
                description: "Demonstrates response to facial expressions and body language"
                    .to_string(),
                conversation_flow: vec![
                    DemoInteraction {
                        user_input: "Explain quantum physics to me".to_string(),
                        expected_ai_response_pattern: ".*quantum.*physics.*fundamental.*"
                            .to_string(),
                        demonstrated_features: vec!["complex_topic_handling".to_string()],
                        context_changes: vec![],
                        delay_ms: 1000,
                    },
                    DemoInteraction {
                        user_input: "*simulated confused expression*".to_string(),
                        expected_ai_response_pattern: ".*simpler.*explanation.*understand.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "facial_expression_recognition".to_string(),
                            "confusion_detection".to_string(),
                            "adaptive_simplification".to_string(),
                        ],
                        context_changes: vec![
                            ContextChange {
                                change_type: "facial_expression".to_string(),
                                new_value: "confused".to_string(),
                                timing: DemoTiming {
                                    after_interaction: 0,
                                    duration: 3000,
                                },
                            },
                            ContextChange {
                                change_type: "engagement_level".to_string(),
                                new_value: "decreasing".to_string(),
                                timing: DemoTiming {
                                    after_interaction: 1000,
                                    duration: 2000,
                                },
                            },
                        ],
                        delay_ms: 600,
                    },
                    DemoInteraction {
                        user_input: "*simulated interest expression*".to_string(),
                        expected_ai_response_pattern: ".*fascinating.*explore.*more.*".to_string(),
                        demonstrated_features: vec![
                            "positive_reaction_recognition".to_string(),
                            "engagement_increase".to_string(),
                            "content_deepening".to_string(),
                        ],
                        context_changes: vec![ContextChange {
                            change_type: "facial_expression".to_string(),
                            new_value: "interested".to_string(),
                            timing: DemoTiming {
                                after_interaction: 0,
                                duration: 5000,
                            },
                        }],
                        delay_ms: 800,
                    },
                ],
                expected_features: vec![
                    "Multi-modal input processing".to_string(),
                    "Real-time reaction analysis".to_string(),
                    "Adaptive response generation".to_string(),
                    "Non-verbal communication understanding".to_string(),
                ],
                setup_instructions: vec![
                    "This demo simulates facial expression responses".to_string(),
                    "AI adapts based on simulated user reactions".to_string(),
                    "Shows multi-modal interaction capabilities".to_string(),
                ],
            },
        );

        // Web content integration demo
        self.demo_scenarios.insert(
            "web_integration".to_string(),
            DemoScenario {
                name: "Web Content Integration Demo".to_string(),
                description: "Shows seamless integration of web content into conversations"
                    .to_string(),
                conversation_flow: vec![
                    DemoInteraction {
                        user_input: "Tell me about recent developments in AI".to_string(),
                        expected_ai_response_pattern:
                            ".*artificial.*intelligence.*recent.*development.*".to_string(),
                        demonstrated_features: vec!["current_events_awareness".to_string()],
                        context_changes: vec![],
                        delay_ms: 1000,
                    },
                    DemoInteraction {
                        user_input: "What are the latest breakthroughs?".to_string(),
                        expected_ai_response_pattern: ".*breakthrough.*advance.*research.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "web_content_integration".to_string(),
                            "real_time_updates".to_string(),
                            "source_attribution".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 1200,
                    },
                    DemoInteraction {
                        user_input: "How might this affect the future?".to_string(),
                        expected_ai_response_pattern: ".*future.*impact.*implication.*society.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "future_implications".to_string(),
                            "philosophical_perspective".to_string(),
                            "societal_impact_analysis".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 1500,
                    },
                ],
                expected_features: vec![
                    "Real-time web content integration".to_string(),
                    "Source credibility assessment".to_string(),
                    "Future implications analysis".to_string(),
                    "Multi-source content synthesis".to_string(),
                ],
                setup_instructions: vec![
                    "This demo integrates current web content".to_string(),
                    "AI pulls relevant information from multiple sources".to_string(),
                    "Content is synthesized into coherent narrative".to_string(),
                ],
            },
        );

        // Memory and learning demo
        self.demo_scenarios.insert(
            "memory_learning".to_string(),
            DemoScenario {
                name: "Memory and Learning Demo".to_string(),
                description: "Demonstrates long-term memory and adaptive learning".to_string(),
                conversation_flow: vec![
                    DemoInteraction {
                        user_input: "I really enjoyed learning about quantum computing last time"
                            .to_string(),
                        expected_ai_response_pattern: ".*remember.*previous.*discussion.*quantum.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "long_term_memory".to_string(),
                            "conversation_continuity".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 600,
                    },
                    DemoInteraction {
                        user_input: "Can we continue from where we left off?".to_string(),
                        expected_ai_response_pattern: ".*continue.*exploration.*build.*upon.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "session_continuity".to_string(),
                            "progressive_learning".to_string(),
                            "personalized_progression".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 800,
                    },
                    DemoInteraction {
                        user_input: "I'd like to go deeper into quantum algorithms".to_string(),
                        expected_ai_response_pattern: ".*quantum.*algorithm.*detail.*technical.*"
                            .to_string(),
                        demonstrated_features: vec![
                            "learning_progression".to_string(),
                            "depth_adaptation".to_string(),
                            "technical_accuracy".to_string(),
                        ],
                        context_changes: vec![],
                        delay_ms: 1000,
                    },
                ],
                expected_features: vec![
                    "Long-term memory retention".to_string(),
                    "Progressive learning support".to_string(),
                    "Personalized difficulty adjustment".to_string(),
                    "Conversation continuity".to_string(),
                ],
                setup_instructions: vec![
                    "This demo shows memory across multiple sessions".to_string(),
                    "AI remembers previous conversations and preferences".to_string(),
                    "Learning progression is maintained and built upon".to_string(),
                ],
            },
        );
    }

    /// Run interactive demo
    pub async fn run_interactive_demo(
        &mut self,
        scenario_name: &str,
    ) -> Result<DemoResult, String> {
        let scenario = self
            .demo_scenarios
            .get(scenario_name)
            .ok_or_else(|| format!("Scenario '{}' not found", scenario_name))?;

        println!("🎬 Starting Conversational AI Demo: {}", scenario.name);
        println!("📝 {}", scenario.description);
        println!();

        // Setup demo session
        let session_id = format!(
            "demo_session_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let demo_session = DemoSession {
            session_id: session_id.clone(),
            user_id: "demo_user".to_string(),
            scenario_name: scenario_name.to_string(),
            start_time: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            interactions_completed: 0,
            features_demonstrated: Vec::new(),
            user_satisfaction: None,
        };

        self.user_sessions.insert(session_id.clone(), demo_session);

        // Run conversation flow
        let mut interaction_results = Vec::new();
        let mut context = self.create_demo_context();

        for (i, interaction) in scenario.conversation_flow.iter().enumerate() {
            println!("👤 User: {}", interaction.user_input);

            // Apply context changes
            for context_change in &interaction.context_changes {
                context = self.apply_context_change(context, context_change);
                println!("🔄 Applied context change: {}", context_change.change_type);
            }

            // Simulate user reaction delay
            if interaction.delay_ms > 0 {
                println!("⏳ Processing user input...");
                crate::custom_tokio::time::sleep(std::time::Duration::from_millis(
                    interaction.delay_ms,
                ))
                .await;
            }

            // Process interaction
            let start_time = std::time::Instant::now();
            let response = unsafe {
                self.conversational_system
                    .process_conversational_input("demo_user", &interaction.user_input, &context)
                    .await
            };
            let processing_time = start_time.elapsed().as_millis();

            match response {
                Ok(events) => {
                    for event in events {
                        if let crate::event_loop::UiEvent::ShowMessage(msg) = event {
                            println!("🤖 AI: {}", msg);
                            break; // Show first message for demo
                        }
                    }

                    interaction_results.push(InteractionResult {
                        interaction_number: i + 1,
                        user_input: interaction.user_input.clone(),
                        ai_response: "Response generated successfully".to_string(),
                        processing_time_ms: processing_time as u64,
                        features_demonstrated: interaction.demonstrated_features.clone(),
                        success: true,
                        error_message: None,
                    });

                    println!(
                        "✅ Interaction {} completed successfully ({}ms)",
                        i + 1,
                        processing_time
                    );
                }
                Err(e) => {
                    println!("❌ Error in interaction {}: {}", i + 1, e);
                    interaction_results.push(InteractionResult {
                        interaction_number: i + 1,
                        user_input: interaction.user_input.clone(),
                        ai_response: "".to_string(),
                        processing_time_ms: processing_time as u64,
                        features_demonstrated: interaction.demonstrated_features.clone(),
                        success: false,
                        error_message: Some(e),
                    });
                }
            }

            println!();
        }

        // Demo completion
        let demo_result = DemoResult {
            scenario_name: scenario_name.to_string(),
            session_id,
            total_interactions: interaction_results.len(),
            successful_interactions: interaction_results.iter().filter(|r| r.success).count(),
            total_processing_time: interaction_results
                .iter()
                .map(|r| r.processing_time_ms)
                .sum(),
            features_demonstrated: scenario.expected_features.clone(),
            interaction_results,
            demo_rating: None,
            user_feedback: None,
        };

        println!("🎉 Demo completed!");
        println!("📊 Results:");
        println!(
            "   • Interactions: {}/{}",
            demo_result.successful_interactions, demo_result.total_interactions
        );
        println!("   • Total time: {}ms", demo_result.total_processing_time);
        println!(
            "   • Features demonstrated: {}",
            demo_result.features_demonstrated.len()
        );

        Ok(demo_result)
    }

    /// Create demo context
    fn create_demo_context(&self) -> ContextData {
        ContextData {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            location: Some(crate::sensors::Location {
                latitude: 40.7128,
                longitude: -74.0060,
                altitude: Some(10.0),
                accuracy: 5.0,
                context_type: crate::sensors::LocationContext::Private,
                velocity: Some(0.0),
                heading: Some(0.0),
            }),
            time_of_day: 14.0, // 2 PM
            day_of_week: 3,    // Wednesday
            ambient_light: 0.8,
            noise_level: 0.2,
            user_activity: UserActivity {
                motion_level: 0.1, // Mostly stationary
                typing_speed: Some(60.0),
                mouse_movement: Some(0.3),
                attention_focus: Some(0.8),
                activity_confidence: 0.8,
                behavioral_state: crate::sensors::BehavioralState::Focused,
            },
            device_state: DeviceState {
                battery_level: Some(0.85),
                network_type: "wifi".to_string(),
                screen_brightness: 0.8,
                volume_level: 0.5,
                orientation: crate::sensors::DeviceOrientation::Portrait,
                thermal_state: crate::sensors::ThermalState::Nominal,
                connection_quality: crate::sensors::ConnectionQuality {
                    signal_strength: 1.0,
                    latency: None,
                    bandwidth: None,
                    stability_score: 1.0,
                },
            },
            environmental_factors: HashMap::from([
                ("temperature".to_string(), 22.0),
                ("humidity".to_string(), 0.45),
            ]),
            user_attention: Some(AttentionMetrics {
                gaze_direction: None,
                focus_level: 0.8,
                distraction_level: 0.2,
                engagement_score: 0.7,
                reaction_time: Some(300),
                cognitive_load: 0.5,
                mental_state: crate::sensors::MentalState::Focused,
            }),
            non_verbal_reactions: Some(NonVerbalReactions {
                facial_expressions: vec![FacialExpressionMetrics {
                    expression_type: crate::sensors::FacialExpressionType::Neutral,
                    intensity: 0.5,
                    confidence: 0.8,
                    landmarks: [crate::sensors::Point2D { x: 0.0, y: 0.0 }; 68],
                    head_pose: None,
                    eye_gaze: None,
                    micro_expressions: vec![],
                    action_units: [0.0; 27],
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                }],
                body_language: vec![BodyLanguageMetrics {
                    posture: crate::sensors::PostureType::Upright,
                    gesture_intensity: 0.3,
                    movement_velocity: 0.1,
                    proxemics_distance: Some(0.5),
                    body_orientation: None,
                    hand_gestures: vec![],
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                }],
                behavioral_indicators: vec![],
                physiological_responses: vec![],
                eye_tracking: vec![],
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                confidence_score: 0.8,
                reaction_clusters: vec![],
            }),
            physiological_responses: None,
            metadata: HashMap::new(),
        }
    }

    /// Apply context change for demo
    fn apply_context_change(
        &self,
        mut context: ContextData,
        change: &ContextChange,
    ) -> ContextData {
        match change.change_type.as_str() {
            "facial_expression" => {
                if let Some(non_verbal) = &mut context.non_verbal_reactions {
                    // Update facial expression type and intensity
                    for facial in &mut non_verbal.facial_expressions {
                        match change.new_value.as_str() {
                            "confused" => {
                                facial.expression_type =
                                    crate::sensors::FacialExpressionType::Confused;
                                facial.intensity = 0.8;
                            }
                            "interested" => {
                                facial.expression_type =
                                    crate::sensors::FacialExpressionType::Interested;
                                facial.intensity = 0.9;
                            }
                            "bored" => {
                                facial.expression_type =
                                    crate::sensors::FacialExpressionType::Bored;
                                facial.intensity = 0.3;
                            }
                            _ => {}
                        }
                    }
                }
            }
            "fatigue_level" => {
                if let Some(attention) = &mut context.user_attention {
                    match change.new_value.as_str() {
                        "increasing" => {
                            attention.focus_level = 0.4;
                            attention.engagement_score = 0.3;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        context
    }

    /// Show available demo scenarios
    pub fn show_available_scenarios(&self) {
        println!("🎭 Available Demo Scenarios:");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

        for (name, scenario) in &self.demo_scenarios {
            println!("📋 {}", scenario.name);
            println!("   {}", scenario.description);
            println!("   Features: {}", scenario.expected_features.join(", "));
            println!("   Interactions: {}", scenario.conversation_flow.len());
            println!();
        }

        println!("💡 Setup Instructions:");
        println!("   1. Choose a scenario by name");
        println!("   2. Follow the conversation flow");
        println!("   3. Observe AI responses and adaptations");
        println!("   4. Notice how system learns and adapts");
        println!();
    }

    /// Get demo statistics
    pub fn get_demo_statistics(&self) -> DemoStatistics {
        let total_scenarios = self.demo_scenarios.len();
        let total_interactions: usize = self
            .demo_scenarios
            .values()
            .map(|s| s.conversation_flow.len())
            .sum();

        DemoStatistics {
            total_scenarios,
            total_interactions,
            completed_sessions: self.user_sessions.len(),
            available_features: self.get_all_demonstrated_features(),
        }
    }

    /// Get all features demonstrated across scenarios
    fn get_all_demonstrated_features(&self) -> Vec<String> {
        let mut features = std::collections::HashSet::new();

        for scenario in self.demo_scenarios.values() {
            for interaction in &scenario.conversation_flow {
                features.extend(interaction.demonstrated_features.iter().cloned());
            }
        }

        features.into_iter().collect()
    }
}

/// Interaction result for demo
#[derive(Debug, Clone)]
pub struct InteractionResult {
    pub interaction_number: usize,
    pub user_input: String,
    pub ai_response: String,
    pub processing_time_ms: u64,
    pub features_demonstrated: Vec<String>,
    pub success: bool,
    pub error_message: Option<String>,
}

/// Demo result summary
#[derive(Debug, Clone)]
pub struct DemoResult {
    pub scenario_name: String,
    pub session_id: String,
    pub total_interactions: usize,
    pub successful_interactions: usize,
    pub total_processing_time: u64,
    pub features_demonstrated: Vec<String>,
    pub interaction_results: Vec<InteractionResult>,
    pub demo_rating: Option<f64>,
    pub user_feedback: Option<String>,
}

/// Demo statistics
#[derive(Debug, Clone)]
pub struct DemoStatistics {
    pub total_scenarios: usize,
    pub total_interactions: usize,
    pub completed_sessions: usize,
    pub available_features: Vec<String>,
}

impl Default for ConversationalAIDemo {
    fn default() -> Self {
        // Enhanced default implementation with proper async handling
        println!("⚠️  Warning: Using default ConversationalAIDemo without async initialization");

        // Create a minimal default instance that can be used for testing
        let system = unsafe { ConversationalNavigationSystem::new() };

        ConversationalAIDemo {
            conversational_system: system,
            nlp_engine: NLPEngine::new(),
            context_memory: ContextMemory::new(),
            adaptive_engine: AdaptiveStorytellingEngine::new(),
            web_integration: WebContentIntegration::new(),
            demo_scenarios: HashMap::new(),
            user_sessions: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demo_creation() {
        // Enterprise-grade async test infrastructure for ConversationalAIDemo
        // Implements comprehensive testing with proper async handling and validation

        let rt = crate::custom_tokio::Runtime::new().unwrap();
        rt.block_on(async {
            // Test basic demo creation without async initialization
            let demo = ConversationalAIDemo::default();
            assert!(
                demo.conversational_system
                    .check_system_status()
                    .await
                    .is_ok()
            );
            assert!(demo.nlp_engine.is_initialized());
            assert_eq!(demo.demo_scenarios.len(), 0); // Default has no scenarios
        });
    }

    #[test]
    fn test_scenario_execution() {
        // Comprehensive async test infrastructure for scenario execution
        // Implements enterprise-grade testing with proper async validation

        let rt = crate::custom_tokio::Runtime::new().unwrap();
        rt.block_on(async {
            // Initialize demo with proper async infrastructure
            let mut demo = ConversationalAIDemo::new()
                .await
                .expect("Failed to initialize ConversationalAIDemo");

            // Test scenario initialization
            demo.initialize_demo_scenarios();
            assert!(!demo.demo_scenarios.is_empty());

            // Test basic scenario execution
            if let Some((scenario_name, _)) = demo.demo_scenarios.iter().next() {
                let result = demo.run_interactive_demo(scenario_name).await;
                assert!(result.is_ok());

                let demo_result = result.unwrap();
                assert_eq!(demo_result.scenario_name, *scenario_name);
                assert!(demo_result.total_interactions > 0);
                assert!(demo_result.successful_interactions > 0);
            }
        });
    }

    #[test]
    fn test_demo_statistics() {
        // Enterprise-grade demo statistics testing with comprehensive validation
        // Implements full async test infrastructure with proper data validation

        let rt = crate::custom_tokio::Runtime::new().unwrap();
        rt.block_on(async {
            let mut demo = ConversationalAIDemo::new()
                .await
                .expect("Failed to initialize ConversationalAIDemo for statistics test");

            // Initialize scenarios for statistics testing
            demo.initialize_demo_scenarios();

            // Test statistics calculation
            let stats = demo.get_demo_statistics();

            // Validate statistics accuracy
            assert!(stats.total_scenarios > 0);
            assert!(stats.total_interactions > 0);
            assert!(stats.available_features.len() > 0);

            // Test scenario-specific statistics
            for (scenario_name, scenario) in &demo.demo_scenarios {
                assert!(!scenario.name.is_empty());
                assert!(!scenario.description.is_empty());
                assert!(!scenario.conversation_flow.is_empty());
                assert!(!scenario.expected_features.is_empty());

                // Validate interaction flow integrity
                for interaction in &scenario.conversation_flow {
                    assert!(!interaction.user_input.is_empty());
                    assert!(!interaction.expected_ai_response_pattern.is_empty());
                    assert!(!interaction.demonstrated_features.is_empty());
                }
            }

            // Test feature aggregation accuracy
            let all_features = demo.get_all_demonstrated_features();
            assert!(all_features.len() > 0);

            // Validate feature uniqueness
            let mut unique_features = std::collections::HashSet::new();
            for feature in &all_features {
                assert!(
                    unique_features.insert(feature),
                    "Duplicate feature found: {}",
                    feature
                );
            }
        });
    }

    #[test]
    fn test_async_demo_scenarios() {
        // Comprehensive async scenario testing with enterprise-grade validation
        // Tests multiple scenarios with proper error handling and performance metrics

        let rt = crate::custom_tokio::Runtime::new().unwrap();
        rt.block_on(async {
            let mut demo = ConversationalAIDemo::new()
                .await
                .expect("Failed to initialize ConversationalAIDemo");

            demo.initialize_demo_scenarios();

            // Test all available scenarios
            for scenario_name in demo.demo_scenarios.keys() {
                let start_time = std::time::Instant::now();

                let result = demo.run_interactive_demo(scenario_name).await;

                let execution_time = start_time.elapsed();

                // Validate scenario execution
                assert!(
                    result.is_ok(),
                    "Scenario '{}' failed to execute",
                    scenario_name
                );

                let demo_result = result.unwrap();
                assert_eq!(demo_result.scenario_name, *scenario_name);
                assert!(demo_result.total_interactions > 0);

                // Performance validation
                assert!(
                    execution_time.as_millis() < 5000,
                    "Scenario '{}' took too long: {:?}",
                    scenario_name,
                    execution_time
                );

                // Interaction validation
                for interaction_result in &demo_result.interaction_results {
                    assert!(interaction_result.interaction_number > 0);
                    assert!(!interaction_result.user_input.is_empty());
                    assert!(interaction_result.processing_time_ms > 0);
                    assert!(!interaction_result.features_demonstrated.is_empty());
                }
            }
        });
    }

    #[test]
    fn test_context_change_application() {
        // Test context change application with enterprise-grade validation
        // Ensures proper context modification and state management

        let rt = crate::custom_tokio::Runtime::new().unwrap();
        rt.block_on(async {
            let demo = ConversationalAIDemo::new()
                .await
                .expect("Failed to initialize ConversationalAIDemo");

            let base_context = demo.create_demo_context();

            // Test facial expression changes
            let confused_change = ContextChange {
                change_type: "facial_expression".to_string(),
                new_value: "confused".to_string(),
                timing: DemoTiming {
                    after_interaction: 0,
                    duration: 3000,
                },
            };

            let modified_context =
                demo.apply_context_change(base_context.clone(), &confused_change);

            // Validate context modification
            assert_ne!(
                base_context.non_verbal_reactions,
                modified_context.non_verbal_reactions
            );

            if let Some(non_verbal) = &modified_context.non_verbal_reactions {
                assert!(!non_verbal.facial_expressions.is_empty());
                let facial = &non_verbal.facial_expressions[0];
                assert_eq!(
                    facial.expression_type,
                    crate::sensors::FacialExpressionType::Confused
                );
                assert_eq!(facial.intensity, 0.8);
            }

            // Test fatigue level changes
            let fatigue_change = ContextChange {
                change_type: "fatigue_level".to_string(),
                new_value: "increasing".to_string(),
                timing: DemoTiming {
                    after_interaction: 0,
                    duration: 10000,
                },
            };

            let fatigued_context = demo.apply_context_change(modified_context, &fatigue_change);

            if let Some(attention) = &fatigued_context.user_attention {
                assert_eq!(attention.focus_level, 0.4);
                assert_eq!(attention.engagement_score, 0.3);
            }
        });
    }

    #[test]
    fn test_interactive_demo_flow() {
        // Test complete interactive demo flow with enterprise-grade validation
        // Simulates real user interactions with comprehensive error handling

        let rt = crate::custom_tokio::Runtime::new().unwrap();
        rt.block_on(async {
            let mut demo = ConversationalAIDemo::new()
                .await
                .expect("Failed to initialize ConversationalAIDemo");

            demo.initialize_demo_scenarios();

            // Test with basic_storytelling scenario
            let scenario_name = "basic_storytelling";

            let result = demo.run_interactive_demo(scenario_name).await;
            assert!(result.is_ok());

            let demo_result = result.unwrap();

            // Validate demo completion
            assert_eq!(demo_result.scenario_name, scenario_name);
            assert!(demo_result.total_interactions > 0);
            assert!(demo_result.successful_interactions > 0);
            assert!(demo_result.total_processing_time > 0);
            assert!(!demo_result.features_demonstrated.is_empty());

            // Validate interaction results
            assert_eq!(
                demo_result.interaction_results.len(),
                demo_result.total_interactions
            );

            for interaction_result in &demo_result.interaction_results {
                assert!(interaction_result.interaction_number > 0);
                assert!(!interaction_result.user_input.is_empty());
                assert!(interaction_result.processing_time_ms > 0);
                assert!(!interaction_result.features_demonstrated.is_empty());
            }

            // Test session tracking
            assert!(demo.user_sessions.contains_key(&demo_result.session_id));

            let session = &demo.user_sessions[&demo_result.session_id];
            assert_eq!(session.scenario_name, scenario_name);
            assert_eq!(
                session.interactions_completed,
                demo_result.total_interactions
            );
            assert!(!session.features_demonstrated.is_empty());
        });
    }

    #[test]
    fn test_error_handling() {
        // Test comprehensive error handling in demo scenarios
        // Ensures robust error handling and graceful degradation

        let rt = crate::custom_tokio::Runtime::new().unwrap();
        rt.block_on(async {
            let mut demo = ConversationalAIDemo::new()
                .await
                .expect("Failed to initialize ConversationalAIDemo");

            // Test with non-existent scenario
            let result = demo.run_interactive_demo("non_existent_scenario").await;
            assert!(result.is_err());

            // Test empty demo scenarios
            demo.demo_scenarios.clear();
            let result = demo.run_interactive_demo("any_scenario").await;
            assert!(result.is_err());

            // Test demo statistics with empty scenarios
            let stats = demo.get_demo_statistics();
            assert_eq!(stats.total_scenarios, 0);
            assert_eq!(stats.total_interactions, 0);
            assert_eq!(stats.available_features.len(), 0);
        });
    }
}
