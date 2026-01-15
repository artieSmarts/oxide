//! Oxide Component System - Metrics Collection and Storage
//! 
//! This module provides comprehensive metrics collection, storage, and aggregation
//! for performance monitoring.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{debug, error, info, instrument, warn};

use crate::core::types::ComponentId;
use crate::error::{OxideError, OxideResult};

/// Individual metric data point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricPoint {
    pub timestamp: u64,
    pub component_id: ComponentId,
    pub name: String,
    pub value: f64,
    pub tags: HashMap<String, String>,
}

/// Metric type and aggregation method
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
    Timer,
}

/// Rolling window statistics for metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollingStats {
    pub window_size: usize,
    pub values: VecDeque<f64>,
    pub sum: f64,
    pub min: f64,
    pub max: f64,
    pub count: usize,
}

impl RollingStats {
    /// Create new rolling statistics with specified window size
    pub fn new(window_size: usize) -> Self {
        Self {
            window_size,
            values: VecDeque::with_capacity(window_size),
            sum: 0.0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
            count: 0,
        }
    }
    
    /// Add a new value to the statistics
    pub fn add_value(&mut self, value: f64) {
        self.sum += value;
        self.min = self.min.min(value);
        self.max = self.max.max(value);
        self.count += 1;
        
        self.values.push_back(value);
        
        // Remove oldest value if window is full
        if self.values.len() > self.window_size {
            if let Some(old_value) = self.values.pop_front() {
                self.sum -= old_value;
                self.count -= 1;
                
                // Recalculate min/max if needed
                if old_value == self.min || old_value == self.max {
                    self.recalculate_extremes();
                }
            }
        }
    }
    
    /// Recalculate min and max values
    fn recalculate_extremes(&mut self) {
        self.min = f64::INFINITY;
        self.max = f64::NEG_INFINITY;
        
        for &value in &self.values {
            self.min = self.min.min(value);
            self.max = self.max.max(value);
        }
    }
    
    /// Get the average value
    pub fn average(&self) -> f64 {
        if self.count == 0 { 0.0 } else { self.sum / self.count as f64 }
    }
    
    /// Get the 50th percentile (median)
    pub fn percentile_50(&self) -> f64 {
        self.percentile(50.0)
    }
    
    /// Get the 95th percentile
    pub fn percentile_95(&self) -> f64 {
        self.percentile(95.0)
    }
    
    /// Get the 99th percentile
    pub fn percentile_99(&self) -> f64 {
        self.percentile(99.0)
    }
    
    /// Calculate percentile
    pub fn percentile(&self, p: f64) -> f64 {
        if self.values.is_empty() {
            return 0.0;
        }
        
        let mut sorted_values: Vec<f64> = self.values.iter().copied().collect();
        sorted_values.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let index = ((p / 100.0) * (sorted_values.len() as f64 - 1.0)).round() as usize;
        sorted_values.get(index).copied().unwrap_or(0.0)
    }
    
    /// Check if the window is full
    pub fn is_full(&self) -> bool {
        self.values.len() >= self.window_size
    }
}

/// Aggregated metrics for a component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedMetrics {
    pub component_id: ComponentId,
    pub metric_name: String,
    pub metric_type: MetricType,
    pub rolling_stats: RollingStats,
    pub last_update: u64,
    pub total_count: u64,
    pub error_count: u64,
}

/// Performance thresholds for alerting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceThreshold {
    pub metric_name: String,
    pub warning_threshold: Option<f64>,
    pub critical_threshold: Option<f64>,
    pub comparison: ThresholdComparison,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ThresholdComparison {
    GreaterThan,
    LessThan,
    EqualTo,
}

/// Performance alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceAlert {
    pub component_id: ComponentId,
    pub metric_name: String,
    pub alert_level: AlertLevel,
    pub value: f64,
    pub threshold: f64,
    pub timestamp: u64,
    pub message: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum AlertLevel {
    Warning,
    Critical,
}

/// Metrics storage and aggregation manager
#[derive(Debug)]
pub struct MetricsStore {
    /// Raw metric points storage
    raw_metrics: Arc<DashMap<(ComponentId, String), VecDeque<MetricPoint>>>,
    /// Aggregated metrics storage
    aggregated_metrics: Arc<DashMap<(ComponentId, String), AggregatedMetrics>>,
    /// Performance thresholds
    thresholds: Arc<RwLock<HashMap<(ComponentId, String), PerformanceThreshold>>>,
    /// Rolling statistics windows
    rolling_stats: Arc<DashMap<(ComponentId, String), RollingStats>>,
    /// Current alerts
    active_alerts: Arc<DashMap<String, PerformanceAlert>>,
    /// Configuration
    config: MetricsConfig,
}

/// Configuration for metrics collection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub retention_period: Duration,
    pub aggregation_interval: Duration,
    pub rolling_window_size: usize,
    pub max_raw_metrics_per_component: usize,
    pub alert_cooldown: Duration,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            retention_period: Duration::from_secs(24 * 60 * 60), // 24 hours
            aggregation_interval: Duration::from_secs(60), // 1 minute
            rolling_window_size: 100,
            max_raw_metrics_per_component: 1000,
            alert_cooldown: Duration::from_secs(300), // 5 minutes
        }
    }
}

impl MetricsStore {
    /// Create a new metrics store
    pub fn new(config: MetricsConfig) -> Self {
        Self {
            raw_metrics: Arc::new(DashMap::new()),
            aggregated_metrics: Arc::new(DashMap::new()),
            thresholds: Arc::new(RwLock::new(HashMap::new())),
            rolling_stats: Arc::new(DashMap::new()),
            active_alerts: Arc::new(DashMap::new()),
            config,
        }
    }
    
    /// Record a metric point
    #[instrument(skip(self))]
    pub async fn record_metric(&self, component_id: &ComponentId, name: &str, value: f64, tags: Option<HashMap<String, String>>) -> OxideResult<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| OxideError::execution(format!("System time error: {}", e)))?
            .as_secs();
        
        let metric_point = MetricPoint {
            timestamp: now,
            component_id: component_id.clone(),
            name: name.to_string(),
            value,
            tags: tags.unwrap_or_default(),
        };
        
        // Store raw metric
        let key = (component_id.clone(), name.to_string());
        let mut raw_metrics_vec = self.raw_metrics.entry(key.clone()).or_insert_with(VecDeque::new);
        let raw_vec = raw_metrics_vec.value();
        
        raw_vec.push_back(metric_point.clone());
        
        // Limit raw metrics storage
        if raw_vec.len() > self.config.max_raw_metrics_per_component {
            raw_vec.pop_front();
        }
        
        // Update rolling statistics
        let mut rolling_stats = self.rolling_stats.entry(key.clone()).or_insert_with(|| RollingStats::new(self.config.rolling_window_size));
        rolling_stats.value_mut().add_value(value);
        
        // Update aggregated metrics
        self.update_aggregated_metrics(&key, &metric_point, rolling_stats.value()).await?;
        
        // Check thresholds and generate alerts
        self.check_thresholds(&key, value, now).await?;
        
        debug!("Recorded metric: {} = {} for component {}", name, value, component_id);
        Ok(())
    }
    
    /// Update aggregated metrics
    async fn update_aggregated_metrics(&self, key: &(ComponentId, String), point: &MetricPoint, stats: &RollingStats) -> OxideResult<()> {
        let metric_type = self.determine_metric_type(&point.name);
        
        let aggregated = AggregatedMetrics {
            component_id: key.0.clone(),
            metric_name: key.1.clone(),
            metric_type,
            rolling_stats: stats.clone(),
            last_update: point.timestamp,
            total_count: 1, // This would be cumulative in a real implementation
            error_count: 0, // This would track error metrics
        };
        
        self.aggregated_metrics.insert(key.clone(), aggregated);
        Ok(())
    }
    
    /// Determine metric type from name
    fn determine_metric_type(&self, name: &str) -> MetricType {
        if name.contains("_count") || name.contains("requests") || name.contains("executions") {
            MetricType::Counter
        } else if name.contains("_duration") || name.contains("_time") || name.contains("latency") {
            MetricType::Timer
        } else if name.contains("_histogram") {
            MetricType::Histogram
        } else {
            MetricType::Gauge
        }
    }
    
    /// Check performance thresholds
    async fn check_thresholds(&self, key: &(ComponentId, String), value: f64, timestamp: u64) -> OxideResult<()> {
        let thresholds_guard = self.thresholds.read().await;
        if let Some(threshold) = thresholds_guard.get(key) {
            let alert_level = match threshold.comparison {
                ThresholdComparison::GreaterThan => {
                    if let Some(critical) = threshold.critical_threshold {
                        if value > critical {
                            Some(AlertLevel::Critical)
                        } else if let Some(warning) = threshold.warning_threshold {
                            if value > warning {
                                Some(AlertLevel::Warning)
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                ThresholdComparison::LessThan => {
                    if let Some(critical) = threshold.critical_threshold {
                        if value < critical {
                            Some(AlertLevel::Critical)
                        } else if let Some(warning) = threshold.warning_threshold {
                            if value < warning {
                                Some(AlertLevel::Warning)
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                ThresholdComparison::EqualTo => {
                    if let Some(critical) = threshold.critical_threshold {
                        if (value - critical).abs() < f64::EPSILON {
                            Some(AlertLevel::Critical)
                        } else if let Some(warning) = threshold.warning_threshold {
                            if (value - warning).abs() < f64::EPSILON {
                                Some(AlertLevel::Warning)
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
            };
            
            if let Some(alert_level) = alert_level {
                self.generate_alert(key, value, timestamp, alert_level, threshold).await?;
            }
        }
        Ok(())
    }
    
    /// Generate a performance alert
    async fn generate_alert(&self, key: &(ComponentId, String), value: f64, timestamp: u64, level: AlertLevel, threshold: &PerformanceThreshold) -> OxideResult<()> {
        let alert_key = format!("{}:{}", key.0, key.1);
        
        // Check if alert already exists (cooldown period)
        if let Some(existing_alert) = self.active_alerts.get(&alert_key) {
            if timestamp - existing_alert.timestamp < self.config.alert_cooldown.as_secs() {
                return Ok(());
            }
        }
        
        let message = match level {
            AlertLevel::Warning => {
                format!("Performance warning for {}: {} = {} (threshold: {})", 
                    key.0, key.1, value, threshold.warning_threshold.unwrap_or(0.0))
            }
            AlertLevel::Critical => {
                format!("Performance critical for {}: {} = {} (threshold: {})", 
                    key.0, key.1, value, threshold.critical_threshold.unwrap_or(0.0))
            }
        };
        
        let alert = PerformanceAlert {
            component_id: key.0.clone(),
            metric_name: key.1.clone(),
            alert_level: level,
            value,
            threshold: match level {
                AlertLevel::Warning => threshold.warning_threshold.unwrap_or(0.0),
                AlertLevel::Critical => threshold.critical_threshold.unwrap_or(0.0),
            },
            timestamp,
            message,
        };
        
        self.active_alerts.insert(alert_key, alert.clone());
        
        match level {
            AlertLevel::Warning => warn!("{}", message),
            AlertLevel::Critical => error!("{}", message),
        }
        
        Ok(())
    }
    
    /// Get aggregated metrics for a component
    pub async fn get_component_metrics(&self, component_id: &ComponentId) -> OxideResult<Vec<AggregatedMetrics>> {
        let mut metrics = Vec::new();
        
        for entry in self.aggregated_metrics.iter() {
            if entry.key().0 == *component_id {
                metrics.push(entry.value().clone());
            }
        }
        
        Ok(metrics)
    }
    
    /// Get metrics for a specific component and metric name
    pub async fn get_metric(&self, component_id: &ComponentId, metric_name: &str) -> OxideResult<Option<AggregatedMetrics>> {
        let key = (component_id.clone(), metric_name.to_string());
        Ok(self.aggregated_metrics.get(&key).map(|entry| entry.value().clone()))
    }
    
    /// Get all active alerts
    pub async fn get_active_alerts(&self) -> OxideResult<Vec<PerformanceAlert>> {
        let mut alerts = Vec::new();
        
        for entry in self.active_alerts.iter() {
            alerts.push(entry.value().clone());
        }
        
        Ok(alerts)
    }
    
    /// Clear resolved alerts
    pub async fn clear_resolved_alerts(&self) -> OxideResult<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| OxideError::execution(format!("System time error: {}", e)))?
            .as_secs();
        
        let mut keys_to_remove = Vec::new();
        
        for entry in self.active_alerts.iter() {
            let alert = entry.value();
            if now - alert.timestamp > self.config.alert_cooldown.as_secs() {
                keys_to_remove.push(entry.key().clone());
            }
        }
        
        for key in keys_to_remove {
            self.active_alerts.remove(&key);
        }
        
        Ok(())
    }
    
    /// Set performance threshold for a metric
    pub async fn set_threshold(&self, component_id: &ComponentId, metric_name: &str, threshold: PerformanceThreshold) -> OxideResult<()> {
        let mut thresholds = self.thresholds.write().await;
        thresholds.insert((component_id.clone(), metric_name.to_string()), threshold);
        Ok(())
    }
    
    /// Get performance summary for dashboard
    pub async fn get_performance_summary(&self) -> OxideResult<PerformanceSummary> {
        let mut total_components = 0;
        let mut total_metrics = 0;
        let mut active_alerts_count = 0;
        let mut performance_score = 100.0;
        
        // Count components and metrics
        for entry in self.aggregated_metrics.iter() {
            total_components += 1;
            total_metrics += 1;
            
            let stats = &entry.value().rolling_stats;
            if stats.error_count as f64 > 0.0 {
                let error_rate = stats.error_count as f64 / stats.count as f64;
                performance_score -= error_rate * 10.0; // Reduce score based on error rate
            }
        }
        
        active_alerts_count = self.active_alerts.len();
        
        // Adjust performance score based on alerts
        performance_score -= active_alerts_count as f64 * 5.0;
        performance_score = performance_score.max(0.0);
        
        Ok(PerformanceSummary {
            total_components,
            total_metrics,
            active_alerts: active_alerts_count,
            performance_score,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| OxideError::execution(format!("System time error: {}", e)))?
                .as_secs(),
        })
    }
}

/// Performance summary for dashboard display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceSummary {
    pub total_components: usize,
    pub total_metrics: usize,
    pub active_alerts: usize,
    pub performance_score: f64,
    pub timestamp: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_metrics_recording() {
        let store = MetricsStore::new(MetricsConfig::default());
        let component_id = ComponentId::new("test-component");
        
        store.record_metric(&component_id, "test_metric", 42.0, None).await.unwrap();
        
        let metrics = store.get_component_metrics(&component_id).await.unwrap();
        assert_eq!(metrics.len(), 1);
        assert_eq!(metrics[0].metric_name, "test_metric");
        assert_eq!(metrics[0].rolling_stats.average(), 42.0);
    }
    
    #[test]
    fn test_rolling_stats() {
        let mut stats = RollingStats::new(3);
        
        stats.add_value(10.0);
        assert_eq!(stats.average(), 10.0);
        assert_eq!(stats.min, 10.0);
        assert_eq!(stats.max, 10.0);
        
        stats.add_value(20.0);
        assert_eq!(stats.average(), 15.0);
        assert_eq!(stats.min, 10.0);
        assert_eq!(stats.max, 20.0);
        
        stats.add_value(30.0);
        assert_eq!(stats.average(), 20.0);
        assert_eq!(stats.min, 10.0);
        assert_eq!(stats.max, 30.0);
        
        stats.add_value(40.0); // Should evict 10.0
        assert_eq!(stats.average(), 30.0);
        assert_eq!(stats.min, 20.0);
        assert_eq!(stats.max, 40.0);
    }
}