//! Health Monitor for AI Microservices
//!
//! Comprehensive health monitoring and alerting for AI service mesh.

use crate::custom_serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::custom_log::trace as tracing_{error, info, warn};

/// Health check result
#[derive(Debug, Clone)]
pub struct HealthCheckResult {
    pub service_id: String,
    pub is_healthy: bool,
    pub response_time: Duration,
    pub timestamp: Instant,
    pub error_message: Option<String>,
    pub metrics: ServiceHealthMetrics,
}

/// Service health metrics
#[derive(Debug, Clone, Default)]
pub struct ServiceHealthMetrics {
    pub cpu_usage: f64,
    pub memory_usage: f64,
    pub active_connections: u32,
    pub request_rate: f64,
    pub error_rate: f64,
    pub availability: f64,
}

/// Health alert configuration
#[derive(Debug, Clone)]
pub struct HealthAlertConfig {
    pub critical_threshold: f64, // Below this triggers critical alert
    pub warning_threshold: f64,  // Below this triggers warning alert
}
