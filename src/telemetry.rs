//! Telemetry module for system monitoring and metrics collection

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Telemetry data point
#[derive(Debug, Clone)]
pub struct TelemetryPoint {
    pub timestamp: u64,
    pub metric_name: String,
    pub value: f64,
    pub tags: HashMap<String, String>,
}

/// Telemetry manager for collecting and managing system metrics
pub struct TelemetryManager {
    data_points: Vec<TelemetryPoint>,
    active_metrics: HashMap<String, f64>,
}

impl TelemetryManager {
    /// Create a new telemetry manager
    pub fn new() -> Self {
        Self {
            data_points: Vec::new(),
            active_metrics: HashMap::new(),
        }
    }

    /// Record a metric value
    pub fn record_metric(&mut self, name: &str, value: f64) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        self.active_metrics.insert(name.to_string(), value);
        self.data_points.push(TelemetryPoint {
            timestamp,
            metric_name: name.to_string(),
            value,
            tags: HashMap::new(),
        });
    }

    /// Get current value of a metric
    pub fn get_metric(&self, name: &str) -> Option<f64> {
        self.active_metrics.get(name).copied()
    }

    /// Get all recorded data points
    pub fn get_data_points(&self) -> &[TelemetryPoint] {
        &self.data_points
    }

    /// Clear all recorded data
    pub fn clear(&mut self) {
        self.data_points.clear();
        self.active_metrics.clear();
    }
}

impl Default for TelemetryManager {
    fn default() -> Self {
        Self::new()
    }
}
