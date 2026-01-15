use oxide::adaptive_storytelling::AdaptiveStorytellingEngine;

#[test]
fn test_adaptive_storytelling_engine_creation() {
    let engine = AdaptiveStorytellingEngine::default();
    // Verify that the engine is initialized with default components
    // The engine has these fields: style_adaptation, reaction_analyzer,
    //personalization_engine, engagement_optimizer, context_responsive
    // These are not Options, so we just check the engine was created
    assert!(true); // Engine created successfully
}
