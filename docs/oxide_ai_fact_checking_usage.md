# Oxide AI Fact-Checking System - Usage Guide

## Getting Started

### Quick Start Example

The fastest way to get started with the Oxide AI Fact-Checking System is to use the default configuration and process a simple fact:

```rust
use oxide_fact_checking::FactCheckingSystem;
use oxide_ai::sensors::ContextData;
use oxide_ai::ai_assistant::UserEmotionalState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize the fact-checking system with defaults
    let fact_checker = FactCheckingSystem::new();
    
    // Create basic context and user state
    let context = ContextData::default();
    let user_state = UserEmotionalState::default();
    
    // Process a simple fact
    let content = "The Earth orbits around the Sun in approximately 365 days.";
    
    let result = fact_checker.process_fact(content, &context, &user_state).await?;
    
    println!("Fact Processing Results:");
    println!("Total facts processed: {}", result.results.len());
    println!("Total processing time: {}ms", result.total_processing_time_ms);
    
    for processing_result in result.results {
        println!("Fact ID: {}", processing_result.fact_id);
        println!("Confidence Score: {:.2}", processing_result.confidence_score);
        println!("Verification Status: {:?}", processing_result.verification_result.verification_status);
        println!("Processing Time: {}ms", processing_result.processing_time_ms);
        println!("---");
    }
    
    Ok(())
}
```

### Basic Usage Patterns

#### 1. Simple Fact Checking

For straightforward fact verification with minimal configuration:

```rust
async fn simple_fact_check_example() -> Result<(), Box<dyn std::error::Error>> {
    let fact_checker = FactCheckingSystem::new();
    
    // Simple fact checking
    let facts = vec![
        "Water boils at 100 degrees Celsius at sea level.",
        "The speed of light is approximately 299,792,458 meters per second.",
        "Humans have 206 bones in their adult body.",
    ];
    
    let context = ContextData::default();
    let user_state = UserEmotionalState::default();
    
    for fact in facts {
        let result = fact_checker.process_fact(fact, &context, &user_state).await?;
        
        // Check if fact was automatically accepted
        if let Some(first_result) = result.results.first() {
            match first_result.verification_result.verification_status {
                VerificationStatus::Verified => {
                    println!("✅ '{}' - Verified with high confidence", fact);
                }
                VerificationStatus::PartiallyVerified => {
                    println!("⚠️ '{}' - Partially verified", fact);
                }
                VerificationStatus::RequiresConfirmation => {
                    println!("❓ '{}' - Requires user confirmation", fact);
                }
                _ => {
                    println!("❌ '{}' - Verification failed", fact);
                }
            }
        }
    }
    
    Ok(())
}
```

#### 2. Batch Processing

For processing multiple facts efficiently:

```rust
async fn batch_fact_processing() -> Result<(), Box<dyn std::error::Error>> {
    let fact_checker = FactCheckingSystem::new();
    
    let fact_batch = vec![
        "The capital of France is Paris.",
        "The human heart has four chambers.",
        "Python is a programming language created by Guido van Rossum.",
        "The Pacific Ocean is the largest ocean on Earth.",
        "Einstein developed the theory of relativity.",
    ];
    
    let context = ContextData::default();
    let user_state = UserEmotionalState::default();
    
    // Process all facts concurrently
    let mut results = Vec::new();
    
    for fact in fact_batch {
        let result = fact_checker.process_fact(fact, &context, &user_state).await?;
        results.extend(result.results);
    }
    
    // Analyze batch results
    let verified_count = results.iter()
        .filter(|r| matches!(r.verification_result.verification_status, VerificationStatus::Verified))
        .count();
    
    let partially_verified_count = results.iter()
        .filter(|r| matches!(r.verification_result.verification_status, VerificationStatus::PartiallyVerified))
        .count();
    
    let needs_confirmation_count = results.iter()
        .filter(|r| matches!(r.verification_result.verification_status, VerificationStatus::RequiresConfirmation))
        .count();
    
    println!("Batch Processing Summary:");
    println!("Total facts: {}", results.len());
    println!("Fully verified: {}", verified_count);
    println!("Partially verified: {}", partially_verified_count);
    println!("Needs confirmation: {}", needs_confirmation_count);
    
    Ok(())
}
```

#### 3. Custom Configuration

For specific use cases requiring custom settings:

```rust
async fn custom_configuration_example() -> Result<(), Box<dyn std::error::Error>> {
    let config = FactCheckingConfig {
        confidence_thresholds: ConfidenceThresholds {
            auto_accept: 0.90,      // More conservative auto-acceptance
            secondary_verify: 0.65, // Higher secondary verification threshold
            multi_source_verify: 0.35,
            user_confirmation: 0.35,
        },
        verification_settings: VerificationSettings {
            byzantine_threshold: 5,  // More validators for critical facts
            consensus_threshold: 0.75,
            max_verification_time_ms: 3000,
            parallel_verification: true,
        },
        privacy_settings: PrivacySettings {
            local_processing_only: true,
            zero_knowledge_verification: true,
            data_retention_hours: 24,
            encryption_level: EncryptionLevel::PostQuantum,
        },
        performance_settings: PerformanceSettings {
            max_concurrent_verifications: 20,
            cache_verified_facts: true,
            cache_ttl_hours: 2,
            enable_lazy_loading: true,
        },
    };
    
    let fact_checker = FactCheckingSystem::with_config(config);
    
    let context = ContextData::default();
    let user_state = UserEmotionalState::default();
    
    let result = fact_checker.process_fact(
        "The mitochondria is the powerhouse of the cell.",
        &context,
        &user_state
    ).await?;
    
    println!("Custom configuration result: {:?}", result.results.first());
    
    Ok(())
}
```

---

## Advanced Usage Patterns

### Context-Aware Processing

#### Incorporating User Context

```rust
async fn context_aware_fact_processing() -> Result<(), Box<dyn std::error::Error>> {
    let fact_checker = FactCheckingSystem::new();
    
    // Create enhanced context
    let mut context = ContextData::default();
    context.location = Some("Boston, MA".to_string());
    context.time_of_day = Some("morning".to_string());
    context.user_domain = Some("scientific".to_string());
    
    // Create user state with specific emotional indicators
    let user_state = UserEmotionalState {
        current_emotion: EmotionState::Focused,
        stress_level: 0.2,
        cognitive_load: 0.3,
        attention_focus: 0.8,
        engagement_level: 0.9,
        fatigue_level: 0.1,
    };
    
    // Process facts with enhanced context
    let facts = vec![
        "Boston is located in Massachusetts.",
        "The morning is typically considered to be from 6 AM to 12 PM.",
        "Scientific facts are verified through peer review and empirical evidence.",
    ];
    
    for fact in facts {
        let result = fact_checker.process_fact(fact, &context, &user_state).await?;
        
        if let Some(first_result) = result.results.first() {
            println!("Fact: {}", fact);
            println!("Confidence: {:.2}", first_result.confidence_score);
            println!("Processing time: {}ms", first_result.processing_time_ms);
            println!("Status: {:?}", first_result.verification_result.verification_status);
            println!("---");
        }
    }
    
    Ok(())
}
```

### Emotion-Aware Interface Usage

#### Creating Emotion-Responsive Fact Confirmations

```rust
async fn emotion_aware_confirmation_example() -> Result<(), Box<dyn std::error::Error>> {
    let emotion_aware_ai = Arc::new(EmotionAwareAI::new());
    let mut ux_system = UXFactConfirmationSystem::new(emotion_aware_ai);
    
    // Simulate different user emotional states
    let user_states = vec![
        (EmotionState::Stressed, "User is feeling overwhelmed"),
        (EmotionState::Confused, "User needs clarification"),
        (EmotionState::Engaged, "User wants detailed information"),
        (EmotionState::Calm, "User is in a relaxed state"),
    ];
    
    let verification_result = VerificationResult {
        fact_id: "fact_001".to_string(),
        confidence_scores: vec![ConfidenceScore {
            source: VerificationSource::KnowledgeGraph,
            score: 0.75,
            reasoning: "Validated against knowledge base".to_string(),
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        }],
        verification_status: VerificationStatus::PartiallyVerified,
        sources: vec![VerificationSource::KnowledgeGraph],
        consensus_achieved: true,
        requires_user_confirmation: false,
        verification_details: VerificationDetails::default(),
    };
    
    for (emotion_state, description) in user_states {
        let emotional_indicators = EmotionalIndicators {
            emotion_state,
            stress_level: match emotion_state {
                EmotionState::Stressed => 0.8,
                EmotionState::Confused => 0.6,
                EmotionState::Engaged => 0.3,
                EmotionState::Calm => 0.1,
                _ => 0.4,
            },
            ..Default::default()
        };
        
        let ux_result = ux_system.process_fact_confirmation(
            "This fact has been verified through multiple sources.",
            &verification_result,
            &emotional_indicators,
            "fact_confirmation"
        ).await?;
        
        println!("\nUser State: {}", description);
        println!("Disclosure Level: {:?}", ux_result.disclosure_level);
        println!("Recommended Timing: {:?}ms", ux_result.recommended_timing.presentation_delay_ms);
    }
    
    Ok(())
}
```

### Knowledge Graph Integration

#### Custom Knowledge Domain Integration

```rust
async fn knowledge_graph_integration_example() -> Result<(), Box<dyn std::error::Error>> {
    let kg_system = KnowledgeGraphIntegrationSystem::new();
    
    // Create a fact for integration
    let extraction_result = FactExtractionResult {
        fact_id: "quantum_physics_fact".to_string(),
        content: "Quantum entanglement allows particles to be correlated across vast distances.".to_string(),
        fact_type: FactType::Scientific,
        confidence_score: 0.85,
        extraction_metadata: ExtractionMetadata::default(),
        knowledge_type_classification: KnowledgeTypeClassification::PhysicalProperties,
        entities: vec![],
        relationships: vec![],
    };
    
    let verification_result = VerificationResult {
        fact_id: "quantum_physics_fact".to_string(),
        confidence_scores: vec![ConfidenceScore {
            source: VerificationSource::KnowledgeGraph,
            score: 0.85,
            reasoning: "Validated in physics knowledge base".to_string(),
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        }],
        verification_status: VerificationStatus::Verified,
        sources: vec![VerificationSource::KnowledgeGraph],
        consensus_achieved: true,
        requires_user_confirmation: false,
        verification_details: VerificationDetails::default(),
    };
    
    // Integrate with knowledge graph
    let integration_result = kg_system
        .integrate_fact_with_knowledge_graph(&extraction_result, &verification_result)
        .await?;
    
    println!("Knowledge Graph Integration Results:");
    println!("Fact ID: {}", integration_result.fact_id);
    println!("Integration timestamp: {}", integration_result.integration_timestamp);
    println!("Extended knowledge types: {}", integration_result.extended_knowledge_types.applied_extensions.len());
    println!("Correlations found: {}", integration_result.correlation_results.correlations_found.len());
    
    // Update knowledge graph with insights
    let insights = ValidationInsights {
        insight_id: "quantum_entanglement_validation".to_string(),
        insight_type: InsightType::ConfidencePattern,
        confidence_impact: 0.05,
        validation_improvements: vec![],
        learning_opportunities: vec![],
    };
    
    kg_system.update_knowledge_graph_with_insights(&insights).await?;
    
    Ok(())
}
```

### Custom Verification Pipeline

#### Building Specialized Verification Workflows

```rust
async fn custom_verification_pipeline() -> Result<(), Box<dyn std::error::Error>> {
    let pipeline = VerificationPipeline::new();
    
    // Create a fact requiring specialized verification
    let fact = ExtractedFact {
        fact_id: "medical_fact".to_string(),
        content: "Aspirin can help reduce the risk of heart attacks in certain patients.".to_string(),
        fact_type: FactType::Medical,
        confidence_score: 0.70,
        extraction_metadata: ExtractionMetadata::default(),
        knowledge_type: Some(KnowledgeType::Psychological), // Medical knowledge
        entities: vec![],
        relationships: vec![],
    };
    
    // Use secondary verification for medium confidence medical facts
    let verification_result = pipeline
        .verify_fact_secondary(&fact, 0.70)
        .await?;
    
    println!("Medical Fact Verification:");
    println!("Status: {:?}", verification_result.verification_status);
    println!("Confidence scores:");
    for score in &verification_result.confidence_scores {
        println!("  - {}: {:.2} ({})", 
                 format!("{:?}", score.source), 
                 score.score, 
                 score.reasoning);
    }
    
    if verification_result.requires_user_confirmation {
        println!("⚠️ This medical fact requires expert confirmation.");
        
        // In a real application, this would trigger the UX system
        // to present an appropriate confirmation interface
    }
    
    Ok(())
}
```

---

## Best Practices

### Performance Optimization

#### Efficient Batch Processing

```rust
async fn optimized_batch_processing() -> Result<(), Box<dyn std::error::Error>> {
    // Configure for high throughput
    let config = FactCheckingConfig {
        confidence_thresholds: ConfidenceThresholds {
            auto_accept: 0.85,
            secondary_verify: 0.60,
            multi_source_verify: 0.30,
            user_confirmation: 0.30,
        },
        verification_settings: VerificationSettings {
            byzantine_threshold: 3,  // Balanced for speed vs accuracy
            consensus_threshold: 0.67,
            max_verification_time_ms: 2000,
            parallel_verification: true,  // Enable parallel processing
        },
        privacy_settings: PrivacySettings {
            local_processing_only: true,
            zero_knowledge_verification: false,  // Disable for performance
            data_retention_hours: 1,  // Short retention for batch processing
            encryption_level: EncryptionLevel::AES256,  // Faster encryption
        },
        performance_settings: PerformanceSettings {
            max_concurrent_verifications: 50,  // High concurrency
            cache_verified_facts: true,
            cache_ttl_hours: 4,  // Longer cache for batch efficiency
            enable_lazy_loading: true,
        },
    };
    
    let fact_checker = FactCheckingSystem::with_config(config);
    
    // Process facts in optimal batches
    let fact_batches: Vec<Vec<&str>> = vec![
        vec!["Fact 1", "Fact 2", "Fact 3"],
        vec!["Fact 4", "Fact 5", "Fact 6"],
        vec!["Fact 7", "Fact 8", "Fact 9"],
    ];
    
    let context = ContextData::default();
    let user_state = UserEmotionalState::default();
    
    let start_time = std::time::Instant::now();
    let mut total_processed = 0;
    
    for batch in fact_batches {
        // Process each batch concurrently
        let batch_results = futures::future::join_all(
            batch.iter().map(|fact| {
                fact_checker.process_fact(fact, &context, &user_state)
            })
        ).await;
        
        for result in batch_results {
            match result {
                Ok(processing_result) => {
                    total_processed += processing_result.results.len();
                }
                Err(e) => {
                    println!("Batch processing error: {}", e);
                }
            }
        }
    }
    
    let elapsed = start_time.elapsed();
    println!("Processed {} facts in {:?}", total_processed, elapsed);
    println!("Average time per fact: {:?}", elapsed / total_processed as u32);
    
    Ok(())
}
```

#### Memory Management for Long-Running Applications

```rust
async fn memory_optimized_processing() -> Result<(), Box<dyn std::error::Error>> {
    let mut fact_checker = FactCheckingSystem::new();
    
    // Periodically clear caches to manage memory
    let processing_sessions = vec![
        ("Morning facts", vec!["Fact 1", "Fact 2", "Fact 3"]),
        ("Afternoon facts", vec!["Fact 4", "Fact 5", "Fact 6"]),
        ("Evening facts", vec!["Fact 7", "Fact 8", "Fact 9"]),
    ];
    
    let context = ContextData::default();
    let user_state = UserEmotionalState::default();
    
    for (session_name, facts) in processing_sessions {
        println!("Processing {}", session_name);
        
        for fact in facts {
            let result = fact_checker.process_fact(fact, &context, &user_state).await?;
            println!("  {}: {:?}", fact, 
                     result.results.first().map(|r| &r.verification_result.verification_status));
        }
        
        // Clear caches between sessions to manage memory
        fact_checker.extraction_engine.fact_cache.verified_facts.clear();
        fact_checker.verification_pipeline.verification_cache.verified_facts.clear();
        fact_checker.authentication_system.authentication_cache.verified_authentications.clear();
        
        println!("Cleared caches for {}", session_name);
    }
    
    Ok(())
}
```

### Security Best Practices

#### Secure Configuration

```rust
fn create_secure_config() -> FactCheckingConfig {
    // Use the most secure settings for production
    FactCheckingConfig {
        confidence_thresholds: ConfidenceThresholds {
            auto_accept: 0.95,      // Very conservative
            secondary_verify: 0.80, // High verification threshold
            multi_source_verify: 0.50, // Require multiple sources
            user_confirmation: 0.50,
        },
        verification_settings: VerificationSettings {
            byzantine_threshold: 7,  // Maximum validators
            consensus_threshold: 0.85, // High consensus requirement
            max_verification_time_ms: 5000, // Allow more time for thorough verification
            parallel_verification: true,
        },
        privacy_settings: PrivacySettings {
            local_processing_only: true,  // No external dependencies
            zero_knowledge_verification: true,  // Privacy-preserving
            data_retention_hours: 24,     // Minimal retention
            encryption_level: EncryptionLevel::PostQuantum,  // Future-proof
        },
        performance_settings: PerformanceSettings {
            max_concurrent_verifications: 10,  // Lower concurrency for security
            cache_verified_facts: true,
            cache_ttl_hours: 1,  // Short cache lifetime
            enable_lazy_loading: true,
        },
    }
}

async fn secure_fact_processing() -> Result<(), Box<dyn std::error::Error>> {
    let config = create_secure_config();
    let fact_checker = FactCheckingSystem::with_config(config);
    
    // Process sensitive facts with additional security measures
    let sensitive_facts = vec![
        "Personal medical information should be encrypted.",
        "User authentication requires multiple factors.",
        "Data privacy regulations must be followed.",
    ];
    
    let context = ContextData::default();
    let user_state = UserEmotionalState::default();
    
    for fact in sensitive_facts {
        let result = fact_checker.process_fact(fact, &context, &user_state).await?;
        
        // Log security-relevant information
        if let Some(first_result) = result.results.first() {
            println!("Secure processing result for: {}", fact);
            println!("Confidence: {:.2}", first_result.confidence_score);
            println!("Status: {:?}", first_result.verification_result.verification_status);
            
            // In production, this would log to a secure audit system
            println!("Processed with maximum security settings");
        }
    }
    
    Ok(())
}
```

### Error Handling Patterns

#### Robust Error Handling

```rust
async fn robust_error_handling() -> Result<(), Box<dyn std::error::Error>> {
    let fact_checker = FactCheckingSystem::new();
    
    let potentially_problematic_facts = vec![
        "This fact might be problematic.",  // Ambiguous content
        "",                                // Empty content
        "A".repeat(10000),                 // Very long content
        "Fact with\n\tweird\n\tformatting", // Special characters
        "12345678901234567890123456789012345678901234567890", // Long number
    ];
    
    let context = ContextData::default();
    let user_state = UserEmotionalState::default();
    
    for (index, fact) in potentially_problematic_facts.iter().enumerate() {
        println!("Processing fact {}: '{}'", index + 1, 
                 if fact.len() > 50 { &fact[..50] } else { fact });
        
        match fact_checker.process_fact(fact, &context, &user_state).await {
            Ok(result) => {
                println!("✅ Success: {} facts processed", result.results.len());
                
                for processing_result in result.results {
                    println!("  - Confidence: {:.2}, Status: {:?}", 
                             processing_result.confidence_score,
                             processing_result.verification_result.verification_status);
                }
            }
            Err(e) => {
                println!("❌ Error processing fact: {}", e);
                
                // Implement fallback logic
                match e.as_str() {
                    "Content too long" => {
                        println!("  Fallback: Processing truncated content");
                        let truncated = &fact[..1000];
                        // Retry with truncated content
                    }
                    "Invalid content format" => {
                        println!("  Fallback: Using simplified content");
                        // Retry with simplified content
                    }
                    _ => {
                        println!("  Fallback: Using default verification");
                        // Use default/fallback verification method
                    }
                }
            }
        }
        
        println!("---");
    }
    
    Ok(())
}
```

### Integration Patterns

#### Combining with Oxide AI Components

```rust
async fn oxide_integration_example() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize Oxide AI components
    let conversational_ai = Arc::new(ConversationalAI::new());
    let ai_assistant = Arc::new(AIAssistant::new());
    let emotion_aware_ai = Arc::new(EmotionAwareAI::new());
    
    // Initialize fact-checking system
    let fact_checker = FactCheckingSystem::new();
    
    // Simulate a conversation that contains facts
    let conversation_content = "The Earth orbits the Sun, and photosynthesis is how plants make food. \
                               Water boils at 100 degrees Celsius, and Einstein developed relativity.";
    
    // Process conversation through conversational AI
    let nlp_result = conversational_ai
        .process_with_fact_checking(conversation_content, &ContextData::default())
        .await?;
    
    println!("Conversation Analysis:");
    println!("Extracted intents: {:?}", nlp_result.intents);
    println!("Entities found: {}", nlp_result.entities.len());
    println!("Facts extracted: {}", nlp_result.extracted_facts.len());
    
    // Generate AI assistant response with fact-checking awareness
    let user_context = UserContext {
        sensors: ContextData::default(),
        emotional_state: UserEmotionalState {
            current_emotion: EmotionState::Curious,
            stress_level: 0.2,
            cognitive_load: 0.4,
            attention_focus: 0.8,
            engagement_level: 0.9,
            fatigue_level: 0.1,
        },
    };
    
    let response = ai_assistant
        .generate_fact_aware_response(conversation_content, &user_context)
        .await?;
    
    println!("\nAssistant Response:");
    println!("Content: {}", response.content);
    println!("Verified facts: {}", response.verified_facts.len());
    println!("Presentation strategy: {:?}", response.fact_presentation_strategy);
    
    // Process verified facts for learning
    for verified_fact in response.verified_facts {
        println!("Fact: {}", verified_fact.original_fact.content);
        println!("Verification: {:?}", verified_fact.verification_result.verification_status);
        println!("Confidence: {:.2}", verified_fact.verification_result.confidence_scores
            .first().map(|s| s.score).unwrap_or(0.0));
    }
    
    Ok(())
}
```

---

## Troubleshooting Guide

### Common Issues and Solutions

#### Issue 1: Low Confidence Scores

**Problem**: Facts consistently receive low confidence scores even when they should be highly reliable.

**Possible Causes**:
- Incorrect knowledge type classification
- Missing entity relationships
- Poor contextual information
- Inadequate confidence thresholds

**Solutions**:
```rust
// Improve context and entity information
async fn improve_confidence_scores() -> Result<(), Box<dyn std::error::Error>> {
    let fact_checker = FactCheckingSystem::new();
    
    // Enhanced context with more information
    let mut enhanced_context = ContextData::default();
    enhanced_context.user_domain = Some("scientific".to_string());
    enhanced_context.time_context = Some("2024".to_string());
    enhanced_context.knowledge_base_hints = Some(vec!["physics".to_string(), "astronomy".to_string()]);
    
    // Add entity relationships
    let mut fact = ExtractedFact {
        fact_id: "solar_system_fact".to_string(),
        content: "The Earth orbits the Sun".to_string(),
        fact_type: FactType::Astronomical,
        confidence_score: 0.0,
        extraction_metadata: ExtractionMetadata::default(),
        knowledge_type: Some(KnowledgeType::PhysicalProperties),
        entities: vec![
            ExtractedEntity {
                text: "Earth".to_string(),
                entity_type: EntityType::CelestialBody,
                confidence: 0.95,
                start_position: 0,
                end_position: 5,
                normalized_form: Some("Earth".to_string()),
                linked_concept_id: Some("concept_earth".to_string()),
            },
            ExtractedEntity {
                text: "Sun".to_string(),
                entity_type: EntityType::CelestialBody,
                confidence: 0.95,
                start_position: 18,
                end_position: 21,
                normalized_form: Some("Sun".to_string()),
                linked_concept_id: Some("concept_sun".to_string()),
            },
        ],
        relationships: vec![
            ExtractedRelationship {
                source_entity: "Earth".to_string(),
                target_entity: "Sun".to_string(),
                relation_type: RelationType::Orbits,
                confidence: 0.9,
                context: "astronomical_orbit".to_string(),
            },
        ],
    };
    
    // Calculate confidence with enhanced information
    let confidence = fact_checker.extraction_engine
        .calculate_confidence_score(&fact, &enhanced_context, &UserEmotionalState::default())
        .await?;
    
    println!("Enhanced confidence score: {:.2}", confidence);
    
    Ok(())
}
```

#### Issue 2: Slow Verification Performance

**Problem**: Fact verification takes too long, causing poor user experience.

**Possible Causes**:
- Too many verification sources
- High Byzantine threshold
- Inefficient caching
- Synchronous processing

**Solutions**:
```rust
// Optimize for performance
async fn optimize_verification_performance() -> Result<(), Box<dyn std::error::Error>> {
    let config = FactCheckingConfig {
        confidence_thresholds: ConfidenceThresholds {
            auto_accept: 0.85,  // Accept more facts automatically
            secondary_verify: 0.60,
            multi_source_verify: 0.30,
            user_confirmation: 0.30,
        },
        verification_settings: VerificationSettings {
            byzantine_threshold: 3,  // Reduce validator count
            consensus_threshold: 0.67,  // Lower consensus requirement
            max_verification_time_ms: 1000,  // Shorter timeout
            parallel_verification: true,  // Enable parallel processing
        },
        performance_settings: PerformanceSettings {
            max_concurrent_verifications: 20,  // Increase concurrency
            cache_verified_facts: true,  // Enable aggressive caching
            cache_ttl_hours: 4,  // Longer cache lifetime
            enable_lazy_loading: true,
        },
        ..Default::default()
    };
    
    let fact_checker = FactCheckingSystem::with_config(config);
    
    let start_time = std::time::Instant::now();
    let result = fact_checker.process_fact(
        "Water is H2O", 
        &ContextData::default(), 
        &UserEmotionalState::default()
    ).await?;
    let processing_time = start_time.elapsed();
    
    println!("Optimized processing time: {:?}", processing_time);
    println!("Results: {:?}", result.results.len());
    
    Ok(())
}
```

#### Issue 3: Memory Usage Growth

**Problem**: Memory usage continues to grow during extended processing sessions.

**Possible Causes**:
- Cache growth without bounds
- Memory leaks in long-lived objects
- Unbounded collection growth
- Insufficient garbage collection

**Solutions**:
```rust
// Implement memory management
async fn manage_memory_usage() -> Result<(), Box<dyn std::error::Error>> {
    let mut fact_checker = FactCheckingSystem::new();
    
    // Configure memory-conscious settings
    fact_checker.system_config.performance_settings.cache_ttl_hours = 1;  // Short cache lifetime
    fact_checker.system_config.performance_settings.max_concurrent_verifications = 5;  // Lower concurrency
    
    // Process facts with periodic cleanup
    for batch_number in 1..=10 {
        println!("Processing batch {}", batch_number);
        
        let batch_facts = vec![
            format!("Fact batch {} item 1", batch_number),
            format!("Fact batch {} item 2", batch_number),
            format!("Fact batch {} item 3", batch_number),
        ];
        
        for fact in batch_facts {
            let result = fact_checker.process_fact(
                &fact, 
                &ContextData::default(), 
                &UserEmotionalState::default()
            ).await?;
            
            println!("  Processed: {} (confidence: {:.2})", 
                     fact, 
                     result.results.first().map(|r| r.confidence_score).unwrap_or(0.0));
        }
        
        // Periodic memory cleanup
        if batch_number % 3 == 0 {
            println!("Performing memory cleanup...");
            
            // Clear all caches
            fact_checker.extraction_engine.fact_cache.verified_facts.clear();
            fact_checker.verification_pipeline.verification_cache.verified_facts.clear();
            fact_checker.authentication_system.authentication_cache.verified_authentications.clear();
            
            // Force garbage collection if available
            // In a real implementation, this would trigger proper cleanup
            
            println!("Memory cleanup completed");
        }
    }
    
    Ok(())
}
```

### Performance Monitoring

#### System Status and Metrics

```rust
async fn monitor_system_performance() -> Result<(), Box<dyn std::error::Error>> {
    let fact_checker = FactCheckingSystem::new();
    
    // Get system status
    let status = fact_checker.get_system_status();
    
    println!("Fact-Checking System Status:");
    println!("Extraction Engine Active: {}", status.extraction_engine_active);
    println!("Verification Pipeline Active: {}", status.verification_pipeline_active);
    println!("Knowledge Graph Connected: {}", status.knowledge_graph_connected);
    println!("Authentication System Active: {}", status.authentication_system_active);
    println!("UI System Active: {}", status.ui_system_active);
    
    // Get UX system metrics
    let ux_system = UXFactConfirmationSystem::new(Arc::new(EmotionAwareAI::new()));
    let ux_metrics = ux_system.get_system_metrics();
    
    println!("\nUX System Metrics:");
    println!("Emotion-Aware Processor Active: {}", ux_metrics.emotion_aware_processor_active);
    println!("Progressive Disclosure Optimized: {}", ux_metrics.progressive_disclosure_optimized);
    println!("UI Coordination Active: {}", ux_metrics.ui_coordination_active);
    println!("Workflow Engine Running: {}", ux_metrics.workflow_engine_running);
    
    // Run performance test
    let start_time = std::time::Instant::now();
    
    let test_results = futures::future::join_all(
        (0..10).map(|i| {
            fact_checker.process_fact(
                &format!("Test fact number {}", i),
                &ContextData::default(),
                &UserEmotionalState::default()
            )
        })
    ).await;
    
    let test_duration = start_time.elapsed();
    let successful_tests = test_results.iter().filter(|r| r.is_ok()).count();
    
    println!("\nPerformance Test Results:");
    println!("Tests completed: {}/10", successful_tests);
    println!("Total time: {:?}", test_duration);
    println!("Average time per test: {:?}", test_duration / 10);
    
    Ok(())
}
```

This comprehensive usage guide provides practical examples and patterns for using the Oxide AI Fact-Checking System effectively. For technical implementation details, see the [Technical Reference](./oxide_ai_fact_checking_technical_reference.md), and for testing information, see the [Testing Documentation](./oxide_ai_fact_checking_testing.md).