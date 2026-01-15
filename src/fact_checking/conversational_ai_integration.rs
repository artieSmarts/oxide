//! Fact-Checking Integration with Conversational AI System
//! 
//! This module provides seamless integration between the Oxide AI fact-checking
//! system and the conversational AI system, enabling real-time fact verification
//! during conversations while maintaining the emotion-aware UX and privacy standards.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::fact_checking::{
    FactCheckingSystem, FactCheckingConfig, FactProcessingResult, FactProcessingResultSet,
};
use crate::conversational_ai::{ConversationalAI, ConversationalSession, NarrativeStyle, Intent, ConversationTurn};
use crate::ai_assistant::{UserEmotionalState, EmotionState};
use crate::sensors::ContextData;

/// Enhanced conversational AI with integrated fact-checking capabilities
/// Provides real-time fact verification during conversations while maintaining
/// emotion-aware UX and privacy standards
#[derive(Debug, Clone)]
pub struct ConversationalAIWithFactChecking {
    /// Core conversational AI system
    pub conversational_ai: ConversationalAI,
    /// Fact-checking system integration
    pub fact_checking_system: FactCheckingSystem,
    /// Integration configuration
    pub integration_config: FactCheckIntegrationConfig,
    /// Active integrated sessions
    pub active_sessions: HashMap<String, IntegratedSession>,
    /// Performance metrics
    pub performance_metrics: IntegrationMetrics,
}

/// Configuration for fact-checking integration
#[derive(Debug, Clone)]
pub struct FactCheckIntegrationConfig {
    /// Enable real-time fact checking during conversations
    pub real_time_fact_checking: bool,
    /// Confidence threshold for automatic fact verification
    pub fact_check_confidence_threshold: f64,
    /// Maximum time to wait for fact verification (milliseconds)
    pub max_fact_check_time_ms: u64,
    /// Enable emotion-aware fact presentation
    pub emotion_aware_fact_presentation: bool,
    /// Enable privacy-preserving fact verification
    pub privacy_preserving_verification: bool,
    /// Cache verified facts for performance
    pub cache_verified_facts: bool,
}

/// Integrated conversational session with fact-checking
#[derive(Debug, Clone)]
pub struct IntegratedSession {
    /// Base conversational session
    pub conversational_session: ConversationalSession,
    /// Fact-checking results for this session
    pub fact_check_results: Vec<SessionFactCheckResult>,
    /// User emotional state during fact checking
    pub emotional_state_during_facts: Vec<EmotionalFactContext>,
    /// Session statistics
    pub session_stats: SessionStatistics,
}

/// Fact-checking result within a session context
#[derive(Debug, Clone)]
pub struct SessionFactCheckResult {
    /// Original fact that was checked
    pub original_fact: String,
    /// Fact-checking result
    pub fact_check_result: FactProcessingResult,
    /// Context when fact was presented
    pub presentation_context: FactPresentationContext,
    /// User reaction to fact verification
    pub user_reaction: Option<UserFactReaction>,
    /// Timestamp of fact check
    pub timestamp: u64,
}

/// Context for how facts are presented to users
#[derive(Debug, Clone)]
pub struct FactPresentationContext {
    /// Narrative style when fact was presented
    pub narrative_style: NarrativeStyle,
    /// Conversation turn when fact was mentioned
    pub conversation_turn: usize,
    /// Emotional state when fact was presented
    pub emotional_state: EmotionState,
    /// Confidence level of fact presentation
    pub presentation_confidence: f64,
}

/// User reaction to fact verification
#[derive(Debug, Clone)]
pub struct UserFactReaction {
    /// User's acceptance of the fact verification
    pub acceptance_level: f64, // 0.0 = rejected, 1.0 = fully accepted
    /// User's surprise or confidence in the verification
    pub surprise_level: f64,
    /// Whether user sought additional verification
    pub requested_additional_verification: bool,
    /// User's emotional response to verification
    pub emotional_response: EmotionState,
}

/// Emotional context for fact processing
#[derive(Debug, Clone)]
pub struct EmotionalFactContext {
    /// User's emotional state
    pub user_emotion: EmotionState,
    /// Emotional intensity (0.0 to 1.0)
    pub emotional_intensity: f64,
    /// Cognitive load during fact processing
    pub cognitive_load: f64,
    /// Stress level affecting fact processing
    pub stress_level: f64,
}

/// Statistics for integrated sessions
#[derive(Debug, Clone)]
pub struct SessionStatistics {
    /// Total facts checked in session
    pub total_facts_checked: u32,
    /// Facts verified successfully
    pub facts_verified: u32,
    /// Facts requiring user confirmation
    pub facts_requiring_confirmation: u32,
    /// Average fact-checking confidence
    pub average_confidence: f64,
    /// Session engagement score
    pub engagement_score: f64,
    /// User satisfaction with fact-checking
    pub user_satisfaction: f64,
}

/// Performance metrics for the integration system
#[derive(Debug, Clone)]
pub struct IntegrationMetrics {
    /// Total fact checks performed
    pub total_fact_checks: u64,
    /// Average fact-checking response time (milliseconds)
    pub average_response_time_ms: f64,
    /// Fact-checking accuracy rate
    pub accuracy_rate: f64,
    /// User acceptance rate
    pub user_acceptance_rate: f64,
    /// System throughput (facts per minute)
    pub throughput_facts_per_minute: f64,
}

impl Default for FactCheckIntegrationConfig {
    fn default() -> Self {
        Self {
            real_time_fact_checking: true,
            fact_check_confidence_threshold: 0.7,
            max_fact_check_time_ms: 2000,
            emotion_aware_fact_presentation: true,
            privacy_preserving_verification: true,
            cache_verified_facts: true,
        }
    }
}

impl Default for IntegrationMetrics {
    fn default() -> Self {
        Self {
            total_fact_checks: 0,
            average_response_time_ms: 0.0,
            accuracy_rate: 0.0,
            user_acceptance_rate: 0.0,
            throughput_facts_per_minute: 0.0,
        }
    }
}

impl ConversationalAIWithFactChecking {
    /// Create a new integrated conversational AI system
    pub fn new() -> Self {
        let conversational_ai = ConversationalAI::new();
        let fact_checking_system = FactCheckingSystem::new();
        
        Self {
            conversational_ai,
            fact_checking_system,
            integration_config: FactCheckIntegrationConfig::default(),
            active_sessions: HashMap::new(),
            performance_metrics: IntegrationMetrics::default(),
        }
    }
    
    /// Create integrated system with custom configuration
    pub fn with_config(config: FactCheckIntegrationConfig) -> Self {
        let conversational_ai = ConversationalAI::new();
        let fact_checking_system = FactCheckingSystem::new();
        
        Self {
            conversational_ai,
            fact_checking_system,
            integration_config: config,
            active_sessions: HashMap::new(),
            performance_metrics: IntegrationMetrics::default(),
        }
    }
    
    /// Start a new integrated conversational session
    pub fn start_integrated_session(
        &mut self,
        user_id: String,
        topic: String,
        style: NarrativeStyle,
    ) -> Result<String, String> {
        // Start base conversational session
        let session_id = self.conversational_ai.start_session(user_id.clone(), topic.clone(), style.clone())?;
        
        // Create integrated session with fact-checking capabilities
        let conversational_session = self.conversational_ai.active_sessions.get(&session_id)
            .cloned()
            .ok_or_else(|| "Failed to retrieve conversational session".to_string())?;
            
        let integrated_session = IntegratedSession {
            conversational_session,
            fact_check_results: Vec::new(),
            emotional_state_during_facts: Vec::new(),
            session_stats: SessionStatistics {
                total_facts_checked: 0,
                facts_verified: 0,
                facts_requiring_confirmation: 0,
                average_confidence: 0.0,
                engagement_score: 0.0,
                user_satisfaction: 0.0,
            },
        };
        
        self.active_sessions.insert(session_id.clone(), integrated_session);
        
        println!(
            "🔗 Integrated Session: Started integrated session {} for user {} on topic {}",
            session_id, user_id, topic
        );
        
        Ok(session_id)
    }
    
    /// Process user input with integrated fact-checking
    pub async fn process_input_with_fact_check(
        &mut self,
        session_id: &str,
        user_input: &str,
        context: &ContextData,
    ) -> Result<String, String> {
        let start_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
            
        // Get the integrated session
        let integrated_session = self.active_sessions.get_mut(session_id)
            .ok_or_else(|| "Integrated session not found".to_string())?;
            
        // Extract emotional context for fact processing
        let emotional_context = self.extract_emotional_context(&integrated_session.conversational_session, context);
        
        // Process input through conversational AI
        let conversational_response = self.conversational_ai.process_input(session_id, user_input, context).await?;
        
        // Perform fact-checking if enabled and input contains potential facts
        if self.integration_config.real_time_fact_checking {
            let fact_check_response = self.perform_realtime_fact_check(
                &conversational_response,
                &emotional_context,
                context,
                &mut integrated_session.session_stats,
            ).await?;
            
            // Update session with fact-check results
            self.update_session_with_fact_check(
                session_id,
                &fact_check_response,
                &emotional_context,
            )?;
            
            // Return enhanced response with fact-checking results
            let enhanced_response = self.enhance_response_with_fact_check(
                conversational_response,
                fact_check_response,
                &emotional_context,
            )?;
            
            // Update performance metrics
            self.update_performance_metrics(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() - start_time,
            );
            
            Ok(enhanced_response)
        } else {
            // Return conversational response without fact-checking
            Ok(conversational_response)
        }
    }
    
    /// Perform real-time fact-checking on conversational response
    async fn perform_realtime_fact_check(
        &self,
        response: &str,
        emotional_context: &EmotionalFactContext,
        context: &ContextData,
        session_stats: &mut SessionStatistics,
    ) -> Result<Vec<SessionFactCheckResult>, String> {
        let mut fact_check_results = Vec::new();
        
        // Extract potential facts from the response
        let potential_facts = self.extract_potential_facts(response);
        
        for fact in potential_facts {
            let fact_start_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
                
            // Create context for fact checking
            let fact_context = ContextData {
                ..context.clone()
            };
            
            // Perform fact checking with emotion-aware processing
            let user_emotional_state = UserEmotionalState {
                current_emotion: emotional_context.user_emotion.clone(),
                emotional_history: Vec::new(),
                stress_level: emotional_context.stress_level,
                engagement_level: 1.0 - emotional_context.cognitive_load,
                cognitive_load: emotional_context.cognitive_load,
                fatigue_indicators: Vec::new(),
                attention_patterns: Vec::new(),
            };
            
            match self.fact_checking_system.process_fact(
                &fact,
                &fact_context,
                &user_emotional_state,
            ).await {
                Ok(fact_processing_result) => {
                    let fact_check_result = SessionFactCheckResult {
                        original_fact: fact.clone(),
                        fact_check_result: fact_processing_result,
                        presentation_context: FactPresentationContext {
                            narrative_style: NarrativeStyle::Technical, // Would be extracted from session
                            conversation_turn: session_stats.total_facts_checked as usize,
                            emotional_state: emotional_context.user_emotion.clone(),
                            presentation_confidence: 0.8,
                        },
                        user_reaction: None, // Will be updated when user responds
                        timestamp: fact_start_time,
                    };
                    
                    fact_check_results.push(fact_check_result);
                    
                    // Update session statistics
                    session_stats.total_facts_checked += 1;
                    session_stats.average_confidence = 
                        (session_stats.average_confidence * (session_stats.total_facts_checked - 1) as f64 +
                         fact_processing_result.confidence_score) / session_stats.total_facts_checked as f64;
                }
                Err(e) => {
                    println!("⚠️ Fact Check Error: Failed to verify fact '{}': {}", fact, e);
                    // Continue processing other facts
                }
            }
        }
        
        Ok(fact_check_results)
    }
    
    /// Extract potential factual claims from conversational response
    fn extract_potential_facts(&self, response: &str) -> Vec<String> {
        let mut potential_facts = Vec::new();
        
        // Simple pattern matching for factual statements
        // In a real implementation, this would use more sophisticated NLP
        let sentences: Vec<&str> = response.split('.').collect();
        
        for sentence in sentences {
            let sentence = sentence.trim();
            if sentence.is_empty() {
                continue;
            }
            
            // Look for factual indicators
            let has_factual_indicators = sentence.contains("is") ||
                                        sentence.contains("are") ||
                                        sentence.contains("was") ||
                                        sentence.contains("were") ||
                                        sentence.contains("fact") ||
                                        sentence.contains("research") ||
                                        sentence.contains("study") ||
                                        sentence.contains("according to");
                                        
            if has_factual_indicators && sentence.len() > 20 && sentence.len() < 200 {
                potential_facts.push(sentence.to_string());
            }
        }
        
        potential_facts
    }
    
    /// Extract emotional context for fact processing
    fn extract_emotional_context(
        &self,
        session: &ConversationalSession,
        context: &ContextData,
    ) -> EmotionalFactContext {
        // Analyze recent conversation turns for emotional state
        let recent_emotions: Vec<_> = session.conversation_history
            .iter()
            .rev()
            .take(5)
            .filter_map(|turn| {
                // Extract emotion from conversation turn context
                // This would be more sophisticated in a real implementation
                Some(EmotionState::Neutral)
            })
            .collect();
            
        let primary_emotion = if !recent_emotions.is_empty() {
            recent_emotions[0].clone()
        } else {
            EmotionState::Neutral
        };
        
        EmotionalFactContext {
            user_emotion: primary_emotion,
            emotional_intensity: 0.5, // Would be calculated from behavior analysis
            cognitive_load: 0.3, // Would be calculated from interaction patterns
            stress_level: 0.2, // Would be calculated from various indicators
        }
    }
    
    /// Update session with fact-checking results
    fn update_session_with_fact_check(
        &mut self,
        session_id: &str,
        fact_check_results: &[SessionFactCheckResult],
        emotional_context: &EmotionalFactContext,
    ) -> Result<(), String> {
        let integrated_session = self.active_sessions.get_mut(session_id)
            .ok_or_else(|| "Integrated session not found".to_string())?;
            
        // Add fact-check results to session
        integrated_session.fact_check_results.extend_from_slice(fact_check_results);
        
        // Add emotional context
        integrated_session.emotional_state_during_facts.push(emotional_context.clone());
        
        // Update session statistics
        for result in fact_check_results {
            if result.fact_check_result.verification_result.verification_status.is_verified() {
                integrated_session.session_stats.facts_verified += 1;
            } else if result.fact_check_result.verification_result.requires_user_confirmation {
                integrated_session.session_stats.facts_requiring_confirmation += 1;
            }
        }
        
        Ok(())
    }
    
    /// Enhance conversational response with fact-checking information
    fn enhance_response_with_fact_check(
        &self,
        conversational_response: String,
        fact_check_results: Vec<SessionFactCheckResult>,
        emotional_context: &EmotionalFactContext,
    ) -> Result<String, String> {
        if fact_check_results.is_empty() {
            return Ok(conversational_response);
        }
        
        let mut enhanced_response = conversational_response;
        
        // Add fact-checking annotations based on emotional state and confidence
        for result in fact_check_results {
            let annotation = self.generate_fact_annotation(&result, emotional_context)?;
            enhanced_response.push_str(&annotation);
        }
        
        Ok(enhanced_response)
    }
    
    /// Generate fact-checking annotation for user
    fn generate_fact_annotation(
        &self,
        fact_result: &SessionFactCheckResult,
        emotional_context: &EmotionalFactContext,
    ) -> Result<String, String> {
        let confidence = fact_result.fact_check_result.confidence_score;
        let is_verified = fact_result.fact_check_result.verification_result.verification_status.is_verified();
        
        // Adapt annotation style based on user emotional state
        match emotional_context.user_emotion {
            EmotionState::Stressed | EmotionState::Anxious => {
                // Calm, reassuring style for stressed users
                if is_verified && confidence > 0.8 {
                    Ok(" [Verified with high confidence]".to_string())
                } else if confidence > 0.6 {
                    Ok(" [Fact-checked]".to_string())
                } else {
                    Ok(" [Requires verification]".to_string())
                }
            }
            EmotionState::Curious | EmotionState::Engaged => {
                // Detailed style for curious users
                if is_verified {
                    Ok(format!(" [Fact verified: {:.1}% confidence]", confidence * 100.0))
                } else if fact_result.fact_check_result.verification_result.requires_user_confirmation {
                    Ok(" [User verification recommended]".to_string())
                } else {
                    Ok(" [Verification in progress]".to_string())
                }
            }
            _ => {
                // Standard style for other emotional states
                if is_verified {
                    Ok(" [✓ Verified]".to_string())
                } else if confidence > 0.7 {
                    Ok(" [High confidence]".to_string())
                } else {
                    Ok(" [Low confidence]".to_string())
                }
            }
        }
    }
    
    /// Update performance metrics
    fn update_performance_metrics(&mut self, response_time_ms: u64) {
        self.performance_metrics.total_fact_checks += 1;
        
        // Update average response time
        let current_avg = self.performance_metrics.average_response_time_ms;
        let new_avg = (current_avg * 0.9) + (response_time_ms as f64 * 0.1);
        self.performance_metrics.average_response_time_ms = new_avg;
        
        // Update throughput (simplified calculation)
        self.performance_metrics.throughput_facts_per_minute = 
            60000.0 / self.performance_metrics.average_response_time_ms.max(1.0);
    }
    
    /// Get integration status for a session
    pub fn get_session_status(&self, session_id: &str) -> Result<IntegrationStatus, String> {
        let integrated_session = self.active_sessions.get(session_id)
            .ok_or_else(|| "Integrated session not found".to_string())?;
            
        Ok(IntegrationStatus {
            session_id: session_id.to_string(),
            conversational_active: true,
            fact_checking_active: self.integration_config.real_time_fact_checking,
            total_facts_checked: integrated_session.session_stats.total_facts_checked,
            verified_facts: integrated_session.session_stats.facts_verified,
            session_engagement: integrated_session.session_stats.engagement_score,
            average_confidence: integrated_session.session_stats.average_confidence,
        })
    }
    
    /// End an integrated session
    pub fn end_integrated_session(&mut self, session_id: &str) -> Result<SessionSummary, String> {
        let integrated_session = self.active_sessions.remove(session_id)
            .ok_or_else(|| "Integrated session not found".to_string())?;
            
        let summary = SessionSummary {
            session_id: session_id.to_string(),
            total_interactions: integrated_session.conversational_session.conversation_history.len(),
            facts_checked: integrated_session.session_stats.total_facts_checked,
            facts_verified: integrated_session.session_stats.facts_verified,
            average_confidence: integrated_session.session_stats.average_confidence,
            user_satisfaction: integrated_session.session_stats.user_satisfaction,
            session_duration: integrated_session.conversational_session.engagement_metrics.session_duration,
        };
        
        // End the underlying conversational session
        let _ = self.conversational_ai.end_session(session_id);
        
        println!(
            "🔗 Integrated Session: Ended session {}. Facts checked: {}, verified: {}",
            session_id, summary.facts_checked, summary.facts_verified
        );
        
        Ok(summary)
    }
    
    /// Get overall integration metrics
    pub fn get_integration_metrics(&self) -> &IntegrationMetrics {
        &self.performance_metrics
    }
}

/// Status information for an integrated session
#[derive(Debug, Clone)]
pub struct IntegrationStatus {
    pub session_id: String,
    pub conversational_active: bool,
    pub fact_checking_active: bool,
    pub total_facts_checked: u32,
    pub verified_facts: u32,
    pub session_engagement: f64,
    pub average_confidence: f64,
}

/// Summary of an integrated session
#[derive(Debug, Clone)]
pub struct SessionSummary {
    pub session_id: String,
    pub total_interactions: usize,
    pub facts_checked: u32,
    pub facts_verified: u32,
    pub average_confidence: f64,
    pub user_satisfaction: f64,
    pub session_duration: u64,
}

// Extension trait for VerificationStatus
trait VerificationStatusExt {
    fn is_verified(&self) -> bool;
}

impl VerificationStatusExt for crate::fact_checking::VerificationStatus {
    fn is_verified(&self) -> bool {
        matches!(self, crate::fact_checking::VerificationStatus::Verified)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_integrated_system_creation() {
        let system = ConversationalAIWithFactChecking::new();
        assert_eq!(system.active_sessions.len(), 0);
        assert!(system.integration_config.real_time_fact_checking);
    }

    #[test]
    fn test_session_start() {
        let mut system = ConversationalAIWithFactChecking::new();
        let result = system.start_integrated_session(
            "test_user".to_string(),
            "technology".to_string(),
            NarrativeStyle::Casual,
        );
        
        assert!(result.is_ok());
        let session_id = result.unwrap();
        assert_eq!(system.active_sessions.len(), 1);
        assert!(system.active_sessions.contains_key(&session_id));
    }

    #[test]
    fn test_fact_extraction() {
        let system = ConversationalAIWithFactChecking::new();
        let response = "AI is a branch of computer science. It involves machine learning algorithms.";
        
        let facts = system.extract_potential_facts(response);
        assert!(!facts.is_empty());
        assert!(facts.iter().any(|f| f.contains("AI")));
    }
}
