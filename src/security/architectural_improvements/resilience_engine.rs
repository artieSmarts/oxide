//! Resilience Engine - Modular Architecture
//!
//! This file has been refactored into a modular architecture to reduce bloat
//! and improve maintainability. All functionality has been moved to focused
//! modules that work together efficiently.
//!
//! **REFACTORED ARCHITECTURE:**
//!
//! This module now serves as the main entry point that composes the following
//! refactored modules:
//! - `resilience_types.rs` - Shared types and enums
//! - `chaos_engineering.rs` - Chaos engineering orchestrator
//! - `automated_failover.rs` - Automated failover management
//! - `disaster_recovery.rs` - Disaster recovery coordination
//! - `self_healing_complete.rs` - Self-healing infrastructure
//! - `resilience_engine_refactored.rs` - Main orchestrator

// Std imports for types defined in this file
use std::collections::HashMap;
use std::time::{Duration, SystemTime};

// Re-export all the modular components
pub use super::automated_failover::*;
pub use super::chaos_engineering::*;
pub use super::disaster_recovery::*;
pub use super::resilience_engine_refactored::*;
pub use super::resilience_types::*;
pub use super::self_healing_complete::*;

// Legacy compatibility re-exports
pub use super::resilience_engine_refactored::ResilienceEngine;

// Additional result types that may be used by other modules
#[derive(Debug, Clone)]
pub struct FailoverResult {
    pub result_id: String,
    pub component_id: String,
    pub success: bool,
    pub failover_time: SystemTime,
    pub details: String,
}

// Additional healing result type
#[derive(Debug, Clone)]
pub struct HealingResult {
    pub result_id: String,
    pub component_id: String,
    pub healing_actions: Vec<HealingAction>,
    pub success: bool,
    pub completion_time: SystemTime,
    pub effectiveness_score: f64,
}

// System health report type
#[derive(Debug, Clone)]
pub struct SystemHealthReport {
    pub report_id: String,
    pub timestamp: SystemTime,
    pub overall_health: InfrastructureHealthStatus,
    pub component_reports: HashMap<String, ComponentHealthReport>,
    pub performance_metrics: HashMap<String, f64>,
}

// Resilience metrics type
#[derive(Debug, Clone)]
pub struct ResilienceMetrics {
    pub total_experiments: u64,
    pub successful_failovers: u64,
    pub disaster_recoveries: u64,
    pub healing_operations: u64,
    pub system_uptime: Duration,
    pub last_updated: SystemTime,
}
