//! DOM Monitoring Module
//!
//! This module provides advanced DOM monitoring and semantic optimization
//! for oxide's DOM management system, enabling real-time performance tracking
//! and optimization metrics collection.

use crate::error_unified::OxideError;
use std::collections::HashMap;

/// DOM optimization metrics
#[derive(Debug, Clone)]
pub struct DomOptimizationMetrics {
    pub total_elements_processed: u64,
    pub optimization_cycles: u64,
    pub performance_score: f64,
    pub semantic_analysis_time_ms: u64,
    pub element_rewrite_count: u64,
    pub cache_hit_rate: f64,
    pub memory_usage_kb: u64,
    pub processing_latency_ms: f64,
}

/// DOM semantic optimization result
#[derive(Debug, Clone)]
pub struct DomSemanticOptimizationResult {
    pub optimization_id: String,
    pub timestamp: u64,
    pub elements_optimized: u32,
    pub performance_improvement: f64,
    pub semantic_accuracy: f64,
    pub optimization_type: String,
    pub details: HashMap<String, String>,
}

/// DOM monitoring service
pub struct DomMonitoringService {
    metrics_history: Vec<DomOptimizationMetrics>,
    current_metrics: Option<DomOptimizationMetrics>,
    optimization_results: Vec<DomSemanticOptimizationResult>,
    performance_thresholds: HashMap<String, f64>,
    alert_callbacks: Vec<Box<dyn Fn(&str, &str) + Send + Sync>>,
}

impl DomMonitoringService {
    /// Create new DOM monitoring service
    pub fn new() -> Self {
        let mut performance_thresholds = HashMap::new();

        // Initialize performance thresholds
        performance_thresholds.insert("max_processing_latency_ms".to_string(), 100.0);
        performance_thresholds.insert("min_cache_hit_rate".to_string(), 0.8);
        performance_thresholds.insert("min_performance_score".to_string(), 0.85);
        performance_thresholds.insert("max_memory_usage_kb".to_string(), 10240.0);

        Self {
            metrics_history: Vec::new(),
            current_metrics: None,
            optimization_results: Vec::new(),
            performance_thresholds,
            alert_callbacks: Vec::new(),
        }
    }

    /// Record DOM optimization metrics
    pub fn record_optimization_metrics(
        &mut self,
        metrics: DomOptimizationMetrics,
    ) -> Result<(), OxideError> {
        // Check thresholds and trigger alerts if needed
        self.check_performance_thresholds(&metrics)?;

        // Store current metrics
        self.current_metrics = Some(metrics.clone());

        // Add to history (keep last 1000 records)
        self.metrics_history.push(metrics);
        if self.metrics_history.len() > 1000 {
            self.metrics_history.remove(0);
        }

        Ok(())
    }

    /// Record DOM semantic optimization result
    pub fn record_semantic_optimization_result(
        &mut self,
        result: DomSemanticOptimizationResult,
    ) -> Result<(), OxideError> {
        let optimization_id = format!(
            "dom_opt_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        );

        let final_result = DomSemanticOptimizationResult {
            optimization_id: optimization_id.clone(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            elements_optimized: result.elements_optimized,
            performance_improvement: result.performance_improvement,
            semantic_accuracy: result.semantic_accuracy,
            optimization_type: result.optimization_type,
            details: result.details,
        };

        self.optimization_results.push(final_result.clone());

        // Keep only last 100 optimization results
        if self.optimization_results.len() > 100 {
            self.optimization_results.remove(0);
        }

        // Trigger alerts for poor performance
        if final_result.performance_improvement < 0.1 {
            self.trigger_alert(
                "performance",
                &format!(
                    "Low performance improvement: {:.2}% for optimization {}",
                    final_result.performance_improvement * 100.0,
                    optimization_id
                ),
            );
        }

        if final_result.semantic_accuracy < 0.8 {
            self.trigger_alert(
                "accuracy",
                &format!(
                    "Low semantic accuracy: {:.2}% for optimization {}",
                    final_result.semantic_accuracy * 100.0,
                    optimization_id
                ),
            );
        }

        Ok(())
    }

    /// Get current optimization metrics
    pub fn get_current_metrics(&self) -> Option<&DomOptimizationMetrics> {
        self.current_metrics.as_ref()
    }

    /// Get optimization metrics history
    pub fn get_metrics_history(&self) -> &[DomOptimizationMetrics] {
        &self.metrics_history
    }

    /// Get optimization results
    pub fn get_optimization_results(&self) -> &[DomSemanticOptimizationResult] {
        &self.optimization_results
    }

    /// Get performance statistics
    pub fn get_performance_statistics(&self) -> HashMap<String, f64> {
        let mut stats = HashMap::new();

        if self.metrics_history.is_empty() {
            return stats;
        }

        // Calculate average metrics
        let total_records = self.metrics_history.len() as f64;

        let avg_latency: f64 = self
            .metrics_history
            .iter()
            .map(|m| m.processing_latency_ms as f64)
            .sum::<f64>()
            / total_records;

        let avg_cache_hit_rate: f64 = self
            .metrics_history
            .iter()
            .map(|m| m.cache_hit_rate)
            .sum::<f64>()
            / total_records;

        let avg_performance_score: f64 = self
            .metrics_history
            .iter()
            .map(|m| m.performance_score)
            .sum::<f64>()
            / total_records;

        let avg_memory_usage: f64 = self
            .metrics_history
            .iter()
            .map(|m| m.memory_usage_kb as f64)
            .sum::<f64>()
            / total_records;

        // Calculate trends
        let latency_trend = self.calculate_trend(
            &self
                .metrics_history
                .iter()
                .map(|m| m.processing_latency_ms as f64)
                .collect::<Vec<_>>(),
        );

        let performance_trend = self.calculate_trend(
            &self
                .metrics_history
                .iter()
                .map(|m| m.performance_score)
                .collect::<Vec<_>>(),
        );

        stats.insert("avg_processing_latency_ms".to_string(), avg_latency);
        stats.insert("avg_cache_hit_rate".to_string(), avg_cache_hit_rate);
        stats.insert("avg_performance_score".to_string(), avg_performance_score);
        stats.insert("avg_memory_usage_kb".to_string(), avg_memory_usage);
        stats.insert("latency_trend".to_string(), latency_trend);
        stats.insert("performance_trend".to_string(), performance_trend);
        stats.insert(
            "total_optimizations".to_string(),
            self.optimization_results.len() as f64,
        );

        stats
    }

    /// Add performance threshold
    pub fn add_performance_threshold(&mut self, threshold_name: String, value: f64) {
        self.performance_thresholds.insert(threshold_name, value);
    }

    /// Add alert callback
    pub fn add_alert_callback(&mut self, callback: Box<dyn Fn(&str, &str) + Send + Sync>) {
        self.alert_callbacks.push(callback);
    }

    /// Check performance thresholds
    fn check_performance_thresholds(
        &self,
        metrics: &DomOptimizationMetrics,
    ) -> Result<(), OxideError> {
        // Check processing latency
        if let Some(max_latency) = self.performance_thresholds.get("max_processing_latency_ms") {
            if metrics.processing_latency_ms as f64 > *max_latency {
                self.trigger_alert(
                    "latency",
                    &format!(
                        "Processing latency {}ms exceeds threshold {}ms",
                        metrics.processing_latency_ms, max_latency
                    ),
                );
            }
        }

        // Check cache hit rate
        if let Some(min_cache_rate) = self.performance_thresholds.get("min_cache_hit_rate") {
            if metrics.cache_hit_rate < *min_cache_rate {
                self.trigger_alert(
                    "cache",
                    &format!(
                        "Cache hit rate {:.2}% below threshold {:.2}%",
                        metrics.cache_hit_rate * 100.0,
                        min_cache_rate * 100.0
                    ),
                );
            }
        }

        // Check performance score
        if let Some(min_performance) = self.performance_thresholds.get("min_performance_score") {
            if metrics.performance_score < *min_performance {
                self.trigger_alert(
                    "performance",
                    &format!(
                        "Performance score {:.2} below threshold {:.2}",
                        metrics.performance_score, min_performance
                    ),
                );
            }
        }

        // Check memory usage
        if let Some(max_memory) = self.performance_thresholds.get("max_memory_usage_kb") {
            if metrics.memory_usage_kb as f64 > *max_memory {
                self.trigger_alert(
                    "memory",
                    &format!(
                        "Memory usage {}KB exceeds threshold {}KB",
                        metrics.memory_usage_kb, max_memory
                    ),
                );
            }
        }

        Ok(())
    }

    /// Trigger alert
    fn trigger_alert(&self, alert_type: &str, message: &str) {
        for callback in &self.alert_callbacks {
            callback(alert_type, message);
        }
    }

    /// Calculate trend from data points
    fn calculate_trend(&self, data: &[f64]) -> f64 {
        if data.len() < 2 {
            return 0.0;
        }

        let n = data.len() as f64;
        let sum_x: f64 = (0..data.len()).map(|i| i as f64).sum();
        let sum_y: f64 = data.iter().sum();
        let sum_xy: f64 = data.iter().enumerate().map(|(i, &y)| i as f64 * y).sum();
        let sum_x2: f64 = (0..data.len()).map(|i| (i as f64).powi(2)).sum();

        // Calculate slope (trend)
        let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x * sum_x);
        slope
    }

    /// Generate monitoring report
    pub fn generate_monitoring_report(&self) -> Result<String, OxideError> {
        let stats = self.get_performance_statistics();
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let mut report = String::new();
        report.push_str(&format!("DOM Monitoring Report - {}\n", current_time));
        report.push_str("=========================================\n\n");

        if let Some(current_metrics) = &self.current_metrics {
            report.push_str(&format!(
                "Current Metrics:\n\
                 - Total Elements Processed: {}\n\
                 - Optimization Cycles: {}\n\
                 - Performance Score: {:.2}\n\
                 - Processing Latency: {}ms\n\
                 - Cache Hit Rate: {:.2}%\n\
                 - Memory Usage: {}KB\n\n",
                current_metrics.total_elements_processed,
                current_metrics.optimization_cycles,
                current_metrics.performance_score,
                current_metrics.processing_latency_ms,
                current_metrics.cache_hit_rate * 100.0,
                current_metrics.memory_usage_kb
            ));
        }

        if !stats.is_empty() {
            report.push_str(&format!(
                "Performance Statistics:\n\
                 - Average Processing Latency: {:.2}ms\n\
                 - Average Cache Hit Rate: {:.2}%\n\
                 - Average Performance Score: {:.2}\n\
                 - Average Memory Usage: {:.2}KB\n\
                 - Total Optimizations: {}\n\n",
                stats.get("avg_processing_latency_ms").unwrap_or(&0.0),
                stats.get("avg_cache_hit_rate").unwrap_or(&0.0) * 100.0,
                stats.get("avg_performance_score").unwrap_or(&0.0),
                stats.get("avg_memory_usage_kb").unwrap_or(&0.0),
                stats.get("total_optimizations").unwrap_or(&0.0) as usize
            ));
        }

        report.push_str(&format!(
            "Performance Thresholds:\n\
             {:?}\n\n",
            self.performance_thresholds
        ));

        Ok(report)
    }

    /// Reset monitoring data
    pub fn reset(&mut self) {
        self.metrics_history.clear();
        self.current_metrics = None;
        self.optimization_results.clear();
    }
}

impl Default for DomMonitoringService {
    fn default() -> Self {
        Self::new()
    }
}

// Global DOM monitoring instance
use std::sync::{Arc, Mutex, Once};

static DOM_MONITORING_INSTANCE: Once = Once::new();
static mut DOM_MONITORING_PTR: *const Arc<Mutex<DomMonitoringService>> = std::ptr::null();

/// Get global DOM monitoring service instance
pub fn get_dom_monitoring_instance() -> Option<Arc<Mutex<DomMonitoringService>>> {
    unsafe {
        DOM_MONITORING_INSTANCE.call_once(|| {
            let service = Arc::new(Mutex::new(DomMonitoringService::new()));
            DOM_MONITORING_PTR = Arc::into_raw(service);
        });

        if DOM_MONITORING_PTR.is_null() {
            None
        } else {
            Some(Arc::from_raw(DOM_MONITORING_PTR))
        }
    }
}

/// Log DOM semantic optimization metrics
pub fn log_dom_semantic_optimization_metrics(
    result: &DomSemanticOptimizationResult,
) -> Result<(), OxideError> {
    if let Some(service) = get_dom_monitoring_instance() {
        let mut service = service
            .lock()
            .map_err(|_| OxideError::System("Failed to lock DOM monitoring service".to_string()))?;
        service.record_semantic_optimization_result(result.clone())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dom_monitoring_service_creation() {
        let service = DomMonitoringService::new();
        assert_eq!(service.performance_thresholds.len(), 4);
    }

    #[test]
    fn test_recording_optimization_metrics() {
        let mut service = DomMonitoringService::new();
        let metrics = DomOptimizationMetrics {
            total_elements_processed: 100,
            optimization_cycles: 5,
            performance_score: 0.85,
            semantic_analysis_time_ms: 50,
            element_rewrite_count: 10,
            cache_hit_rate: 0.8,
            memory_usage_kb: 1024,
            processing_latency_ms: 25.0,
        };

        let result = service.record_optimization_metrics(metrics);
        assert!(result.is_ok());
    }

    #[test]
    fn test_recording_semantic_optimization_result() {
        let mut service = DomMonitoringService::new();
        let result_data = DomSemanticOptimizationResult {
            optimization_id: "test_opt_1".to_string(),
            timestamp: 0,
            elements_optimized: 50,
            performance_improvement: 0.15,
            semantic_accuracy: 0.92,
            optimization_type: "semantic_enhancement".to_string(),
            details: HashMap::new(),
        };

        let result = service.record_semantic_optimization_result(result_data);
        assert!(result.is_ok());
        assert_eq!(service.optimization_results.len(), 1);
    }

    #[test]
    fn test_performance_statistics() {
        let mut service = DomMonitoringService::new();

        let metrics = DomOptimizationMetrics {
            total_elements_processed: 100,
            optimization_cycles: 5,
            performance_score: 0.85,
            semantic_analysis_time_ms: 50,
            element_rewrite_count: 10,
            cache_hit_rate: 0.8,
            memory_usage_kb: 1024,
            processing_latency_ms: 25.0,
        };

        service.record_optimization_metrics(metrics).unwrap();

        let stats = service.get_performance_statistics();
        assert!(stats.contains_key("avg_performance_score"));
    }
}
