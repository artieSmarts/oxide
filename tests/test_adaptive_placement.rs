use oxide::adaptive_segment_placement_engine::{
    AdaptivePlacementConfig, AdaptiveSegmentPlacementEngine, PlacementRequestContext,
};
use oxide::data_pattern_analysis::DataPatternAnalyzer;
use oxide::decentralized_omni_modal::DataSegment;
use oxide::distributed_consensus::ResearchRaft;
use oxide::intelligent_segment_distribution::DistributionStrategy;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[test]
fn test_adaptive_placement_engine_creation() {
    let config = AdaptivePlacementConfig::default();
    let distribution_strategy = DistributionStrategy::UsageThreshold {
        threshold_multiplier: 1.15,
        decay_factor: 0.95,
        rebalance_interval: Duration::from_secs(300),
    };
    let pattern_analyzer = Arc::new(DataPatternAnalyzer::new());

    let node_id = "test_node".to_string();
    let peers = vec!["peer1".to_string(), "peer2".to_string()];
    let consensus_engine = Arc::new(Mutex::new(ResearchRaft::new(node_id, peers)));

    let engine = AdaptiveSegmentPlacementEngine::new(
        distribution_strategy,
        consensus_engine,
        pattern_analyzer,
        config,
    );

    assert!(engine.distribution_engine.lock().is_ok());
}

#[test]
fn test_process_segment_placement_no_consensus() {
    let config = AdaptivePlacementConfig::default();
    let distribution_strategy = DistributionStrategy::UsageThreshold {
        threshold_multiplier: 1.15,
        decay_factor: 0.95,
        rebalance_interval: Duration::from_secs(300),
    };
    let pattern_analyzer = Arc::new(DataPatternAnalyzer::new());

    let node_id = "test_node".to_string();
    let peers = vec!["peer1".to_string(), "peer2".to_string()];
    let consensus_engine = Arc::new(Mutex::new(ResearchRaft::new(node_id, peers)));

    let engine = AdaptiveSegmentPlacementEngine::new(
        distribution_strategy,
        consensus_engine,
        pattern_analyzer,
        config,
    );

    let segment = DataSegment::default();
    let context = PlacementRequestContext {
        requester_id: "test_user".to_string(),
        domain_change: false,
        segment_value_score: 0.5,
        priority_level: 1,
    };

    // Should skip consensus and succeed
    let result = engine.process_segment_placement(segment, context);
    assert!(result.is_ok());
}
