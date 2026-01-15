//! Common Types for Oxide Framework
//!
//! This module provides shared type definitions used across
//! the Oxide browser project following research-backed patterns.

use crate::error_unified::{Error, Result};

/// Common result type for Oxide operations
pub type OxideResult<T> = Result<T>;

/// Common error type for Oxide operations
pub type OxideError = Error;

/// Performance metrics for system monitoring
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub cpu_usage: f32,
    pub memory_usage: f64,
    pub response_time_ms: u64,
}

/// User interaction types
#[derive(Debug, Clone, PartialEq)]
pub enum InteractionType {
    Click,
    Scroll,
    KeyPress,
    VoiceCommand,
    Gesture,
}

/// AI processing status
#[derive(Debug, Clone)]
pub enum AiStatus {
    Idle,
    Processing,
    Complete,
    Error(String),
}

/// Privacy level enumeration
#[derive(Debug, Clone, PartialEq)]
pub enum PrivacyLevel {
    Minimal,
    Balanced,
    Maximum,
}
