//! Oxide Component System - Performance Reporting and Analysis
//! 
//! This module provides comprehensive performance reporting, trend analysis,
//! and optimization recommendations.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use crate::core::types::ComponentId;
use crate::error::{OxideError, OxideResult};
use crate::performance::metrics::{AggregatedMetrics, PerformanceAlert, RollingStats};
use crate::performance::monitor::ComponentPerformanceSnapshot;

/// Performance trend analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceTrend {
    pub component_id: ComponentId,
    pub metric_name: String,
    pub trend_direction: TrendDirection,
    pub trend_strength: f64, // 0.0 to 1.0
    pub estimated_change_rate: f64,
    pub confidence_interval: (f64, f64),
    pub analysis_period: Duration,
}

/// Trend direction enumeration
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum TrendDirection {
    Improving,
    Stable,
    Degrading,
}

/// Performance bottleneck identification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceBottleneck {
    pub component_id: ComponentId,
    pub bottleneck_type: BottleneckType,
    pub severity: BottleneckSeverity,
    pub affected_metrics: Vec<String>,
    pub estimated_impact: f64, // Performance impact percentage
    pub recommendations: Vec<String>,
    pub detection_timestamp: u64,
}

/// Types of performance bottlenecks
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum BottleneckType {
    CpuIntensive,
    MemoryIntensive,
    IOBound,
    NetworkBound,
    DatabaseQuery,
    LockContention,
    ThreadStarvation,
}

/// Severity levels for bottlenecks
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum BottleneckSeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Performance optimization recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationRecommendation {
    pub component_id: ComponentId,
    pub recommendation_type: RecommendationType,
    pub title: String,
    pub description: String,
    pub expected_improvement: f64, // Estimated improvement percentage
    pub implementation_effort: ImplementationEffort,
    pub priority: RecommendationPriority,
    pub estimated_time_to_implement: Duration,
}

/// Types of optimization recommendations
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum RecommendationType {
    CodeOptimization,
    ResourceScaling,
    Caching,
    DatabaseOptimization,
    ArchitectureChange,
    ConfigurationTuning,
    MemoryManagement,
    AsyncOptimization,
}

/// Implementation effort assessment
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ImplementationEffort {
    Low,
    Medium,
    High,
    VeryHigh,
}

/// Priority levels for recommendations
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum RecommendationPriority {
    Low,
    Medium,
    High,
    Critical,
}

/// Performance report for a component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentPerformanceReport {
    pub component_id: ComponentId,
    pub report_period: Duration,
    pub generated_at: u64,
    pub overall_health_score: f64, // 0.0 to 100.0
    pub key_metrics: HashMap<String, AggregatedMetrics>,
    pub trends: Vec<PerformanceTrend>,
    pub bottlenecks: Vec<PerformanceBottleneck>,
    pub recommendations: Vec<OptimizationRecommendation>,
    pub resource_utilization: ResourceUtilizationReport,
    pub reliability_metrics: ReliabilityReport,
}

/// Resource utilization report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUtilizationReport {
    pub avg_cpu_usage: f32,
    pub peak_cpu_usage: f32,
    pub avg_memory_usage: u64,
    pub peak_memory_usage: u64,
    pub avg_network_io: f64,
    pub peak_network_io: f64,
    pub avg_disk_io: f64,
    pub peak_disk_io: f64,
}

/// Reliability and stability metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReliabilityReport {
    pub uptime_percentage: f64,
    pub mean_time_between_failures: Duration,
    pub mean_time_to_recovery: Duration,
    pub error_rate: f64,
    pub error_burst_pattern: ErrorBurstPattern,
}

/// Error burst pattern analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorBurstPattern {
    pub has_error_bursts: bool,
    pub burst_frequency: f64, // bursts per hour
    pub average_burst_size: f64,
    pub burst_duration: Duration,
}

/// System-wide performance report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemPerformanceReport {
    pub generated_at: u64,
    pub report_period: Duration,
    pub system_health_score: f64,
    pub component_reports: Vec<ComponentPerformanceReport>,
    pub global_trends: Vec<PerformanceTrend>,
    pub system_bottlenecks: Vec<PerformanceBottleneck>,
    pub system_recommendations: Vec<OptimizationRecommendation>,
    pub resource_utilization_summary: SystemResourceSummary,
}

/// System resource utilization summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemResourceSummary {
    pub total_components: usize,
    pub active_components: usize,
    pub system_cpu_usage: f32,
    pub system_memory_usage: u64,
    pub network_utilization: f64,
    pub disk_utilization: f64,
    pub performance_score: f64,
}

/// Performance analyzer for generating reports and insights
#[derive(Debug)]
pub struct PerformanceAnalyzer {
    /// Historical metrics storage
    historical_metrics: Arc<RwLock<HashMap<(ComponentId, String), VecDeque<AggregatedMetrics>>>>,
    /// Trend analysis window
    trend_window_size: usize,
    /// Bottleneck detection thresholds
    bottleneck_thresholds: BottleneckThresholds,
}

/// Configuration for bottleneck detection
#[derive(Debug, Clone)]
pub struct BottleneckThresholds {
    pub cpu_high_threshold: f32,
    pub cpu_critical_threshold: f32,
    pub memory_high_threshold: u64,
    pub memory_critical_threshold: u64,
    pub error_rate_warning: f64,
    pub error_rate_critical: f64,
    pub response_time_warning: Duration,
    pub response_time_critical: Duration,
}

impl Default for BottleneckThresholds {
    fn default() -> Self {
        Self {
            cpu_high_threshold: 70.0,
            cpu_critical_threshold: 90.0,
            memory_high_threshold: 1024 * 1024 * 1024, // 1GB
            memory_critical_threshold: 2 * 1024 * 1024 * 1024, // 2GB
            error_rate_warning: 5.0,
            error_rate_critical: 15.0,
            response_time_warning: Duration::from_millis(100),
            response_time_critical: Duration::from_millis(500),
        }
    }
}

impl PerformanceAnalyzer {
    /// Create a new performance analyzer
    pub fn new() -> Self {
        Self {
            historical_metrics: Arc::new(RwLock::new(HashMap::new())),
            trend_window_size: 100,
            bottleneck_thresholds: BottleneckThresholds::default(),
        }
    }
    
    /// Create with custom configuration
    pub fn new_with_config(trend_window_size: usize, bottleneck_thresholds: BottleneckThresholds) -> Self {
        Self {
            historical_metrics: Arc::new(RwLock::new(HashMap::new())),
            trend_window_size,
            bottleneck_thresholds,
        }
    }
    
    /// Store historical metric data
    pub async fn store_metric(&self, component_id: &ComponentId, metric_name: &str, metric: AggregatedMetrics) -> OxideResult<()> {
        let mut historical = self.historical_metrics.write().await;
        let key = (component_id.clone(), metric_name.to_string());
        
        let metrics_queue = historical.entry(key).or_insert_with(|| VecDeque::with_capacity(self.trend_window_size));
        metrics_queue.push_back(metric);
        
        // Maintain window size
        while metrics_queue.len() > self.trend_window_size {
            metrics_queue.pop_front();
        }
        
        debug!("Stored historical metric for {}:{}", component_id, metric_name);
        Ok(())
    }
    
    /// Analyze performance trends for a component
    pub async fn analyze_trends(&self, component_id: &ComponentId, metric_name: &str) -> OxideResult<Vec<PerformanceTrend>> {
        let historical = self.historical_metrics.read().await;
        let key = (component_id.clone(), metric_name.to_string());
        
        let metrics_queue = match historical.get(&key) {
            Some(queue) => queue,
            None => return Ok(Vec::new()),
        };
        
        let mut trends = Vec::new();
        
        // Analyze different time windows
        for window_size in [10, 25, 50] {
            if metrics_queue.len() >= window_size {
                let trend = self.calculate_trend(metrics_queue, window_size)?;
                if trend.trend_strength > 0.1 { // Only include significant trends
                    trends.push(trend);
                }
            }
        }
        
        Ok(trends)
    }
    
    /// Calculate trend from historical data
    fn calculate_trend(&self, metrics_queue: &VecDeque<AggregatedMetrics>, window_size: usize) -> OxideResult<PerformanceTrend> {
        let recent_metrics: Vec<_> = metrics_queue.iter().rev().take(window_size).collect();
        
        // Calculate linear regression for trend analysis
        let n = recent_metrics.len() as f64;
        let sum_x: f64 = (0..n).map(|i| i as f64).sum();
        let sum_y: f64 = recent_metrics.iter().map(|m| m.rolling_stats.average()).sum();
        let sum_xy: f64 = recent_metrics.iter().enumerate().map(|(i, m)| i as f64 * m.rolling_stats.average()).sum();
        let sum_x2: f64 = (0..n).map(|i| (i as f64).powi(2)).sum();
        
        // Calculate slope (trend direction and strength)
        let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x * sum_x);
        let intercept = (sum_y - slope * sum_x) / n;
        
        // Calculate R-squared for trend strength
        let mean_y = sum_y / n;
        let ss_total: f64 = recent_metrics.iter().map(|m| {
            let y = m.rolling_stats.average();
            (y - mean_y).powi(2)
        }).sum();
        
        let ss_res: f64 = recent_metrics.iter().enumerate().map(|(i, m)| {
            let y = m.rolling_stats.average();
            let predicted = slope * i as f64 + intercept;
            (y - predicted).powi(2)
        }).sum();
        
        let r_squared = 1.0 - (ss_res / ss_total);
        
        // Determine trend direction
        let trend_direction = if slope > 0.01 {
            TrendDirection::Degrading
        } else if slope < -0.01 {
            TrendDirection::Improving
        } else {
            TrendDirection::Stable
        };
        
        // Calculate confidence interval
        let standard_error = (ss_res / (n - 2.0)).sqrt();
        let confidence_interval = (intercept - 1.96 * standard_error, intercept + 1.96 * standard_error);
        
        Ok(PerformanceTrend {
            component_id: recent_metrics[0].component_id.clone(),
            metric_name: recent_metrics[0].metric_name.clone(),
            trend_direction,
            trend_strength: r_squared,
            estimated_change_rate: slope,
            confidence_interval,
            analysis_period: Duration::from_secs(recent_metrics.len() as u64 * 60), // Assuming 1-minute intervals
        })
    }
    
    /// Detect performance bottlenecks
    pub async fn detect_bottlenecks(&self, component_id: &ComponentId, metrics: &[AggregatedMetrics]) -> OxideResult<Vec<PerformanceBottleneck>> {
        let mut bottlenecks = Vec::new();
        
        for metric in metrics {
            let bottleneck = self.analyze_metric_for_bottleneck(component_id, metric).await?;
            if let Some(bottleneck) = bottleneck {
                bottlenecks.push(bottleneck);
            }
        }
        
        Ok(bottlenecks)
    }
    
    /// Analyze a single metric for bottlenecks
    async fn analyze_metric_for_bottleneck(&self, component_id: &ComponentId, metric: &AggregatedMetrics) -> OxideResult<Option<PerformanceBottleneck>> {
        let stats = &metric.rolling_stats;
        
        // Detect CPU-intensive bottlenecks
        if metric.metric_name.contains("cpu") || metric.metric_name.contains("execution") {
            if stats.average() > self.bottleneck_thresholds.cpu_critical_threshold as f64 {
                return Ok(Some(PerformanceBottleneck {
                    component_id: component_id.clone(),
                    bottleneck_type: BottleneckType::CpuIntensive,
                    severity: BottleneckSeverity::Critical,
                    affected_metrics: vec![metric.metric_name.clone()],
                    estimated_impact: 50.0,
                    recommendations: vec![
                        "Consider optimizing CPU-intensive operations".to_string(),
                        "Implement caching for repeated computations".to_string(),
                        "Profile code to identify hotspots".to_string(),
                    ],
                    detection_timestamp: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                }));
            } else if stats.average() > self.bottleneck_thresholds.cpu_high_threshold as f64 {
                return Ok(Some(PerformanceBottleneck {
                    component_id: component_id.clone(),
                    bottleneck_type: BottleneckType::CpuIntensive,
                    severity: BottleneckSeverity::High,
                    affected_metrics: vec![metric.metric_name.clone()],
                    estimated_impact: 25.0,
                    recommendations: vec![
                        "Monitor CPU usage patterns".to_string(),
                        "Consider algorithmic optimizations".to_string(),
                    ],
                    detection_timestamp: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                }));
            }
        }
        
        // Detect memory-intensive bottlenecks
        if metric.metric_name.contains("memory") {
            if stats.average() > self.bottleneck_thresholds.memory_critical_threshold as f64 {
                return Ok(Some(PerformanceBottleneck {
                    component_id: component_id.clone(),
                    bottleneck_type: BottleneckType::MemoryIntensive,
                    severity: BottleneckSeverity::Critical,
                    affected_metrics: vec![metric.metric_name.clone()],
                    estimated_impact: 40.0,
                    recommendations: vec![
                        "Implement memory pooling".to_string(),
                        "Review memory allocation patterns".to_string(),
                        "Consider data structure optimizations".to_string(),
                    ],
                    detection_timestamp: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                }));
            }
        }
        
        // Detect error rate bottlenecks
        if metric.metric_name.contains("error") {
            let error_rate = stats.average();
            if error_rate > self.bottleneck_thresholds.error_rate_critical {
                return Ok(Some(PerformanceBottleneck {
                    component_id: component_id.clone(),
                    bottleneck_type: BottleneckType::ThreadStarvation, // Errors often indicate resource issues
                    severity: BottleneckSeverity::Critical,
                    affected_metrics: vec![metric.metric_name.clone()],
                    estimated_impact: 60.0,
                    recommendations: vec![
                        "Investigate root cause of errors".to_string(),
                        "Implement better error handling".to_string(),
                        "Add circuit breaker patterns".to_string(),
                    ],
                    detection_timestamp: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                }));
            }
        }
        
        Ok(None)
    }
    
    /// Generate optimization recommendations
    pub async fn generate_recommendations(&self, component_id: &ComponentId, metrics: &[AggregatedMetrics], bottlenecks: &[PerformanceBottleneck]) -> OxideResult<Vec<OptimizationRecommendation>> {
        let mut recommendations = Vec::new();
        
        // Generate recommendations based on bottlenecks
        for bottleneck in bottlenecks {
            let recommendation = match bottleneck.bottleneck_type {
                BottleneckType::CpuIntensive => OptimizationRecommendation {
                    component_id: component_id.clone(),
                    recommendation_type: RecommendationType::CodeOptimization,
                    title: "Optimize CPU-intensive operations".to_string(),
                    description: format!("Component {} shows high CPU usage. Consider optimizing algorithms and implementing caching.", component_id),
                    expected_improvement: bottleneck.estimated_impact,
                    implementation_effort: ImplementationEffort::Medium,
                    priority: RecommendationPriority::High,
                    estimated_time_to_implement: Duration::from_hours(8),
                },
                BottleneckType::MemoryIntensive => OptimizationRecommendation {
                    component_id: component_id.clone(),
                    recommendation_type: RecommendationType::MemoryManagement,
                    title: "Optimize memory usage".to_string(),
                    description: format!("Component {} shows high memory usage. Consider memory pooling and data structure optimizations.", component_id),
                    expected_improvement: bottleneck.estimated_impact,
                    implementation_effort: ImplementationEffort::Medium,
                    priority: RecommendationPriority::High,
                    estimated_time_to_implement: Duration::from_hours(6),
                },
                BottleneckType::ThreadStarvation => OptimizationRecommendation {
                    component_id: component_id.clone(),
                    recommendation_type: RecommendationType::AsyncOptimization,
                    title: "Improve async operation handling".to_string(),
                    description: "Component shows signs of thread starvation. Review async patterns and resource allocation.".to_string(),
                    expected_improvement: bottleneck.estimated_impact,
                    implementation_effort: ImplementationEffort::High,
                    priority: RecommendationPriority::Critical,
                    estimated_time_to_implement: Duration::from_hours(12),
                },
                _ => OptimizationRecommendation {
                    component_id: component_id.clone(),
                    recommendation_type: RecommendationType::ConfigurationTuning,
                    title: "Performance tuning needed".to_string(),
                    description: "Component shows performance degradation requiring configuration optimization.".to_string(),
                    expected_improvement: bottleneck.estimated_impact,
                    implementation_effort: ImplementationEffort::Low,
                    priority: RecommendationPriority::Medium,
                    estimated_time_to_implement: Duration::from_hours(2),
                }
            };
            
            recommendations.push(recommendation);
        }
        
        // Add general recommendations based on metrics analysis
        for metric in metrics {
            if metric.metric_name.contains("execution_time") && metric.rolling_stats.percentile_95() > 1000.0 {
                recommendations.push(OptimizationRecommendation {
                    component_id: component_id.clone(),
                    recommendation_type: RecommendationType::Caching,
                    title: "Implement caching for slow operations".to_string(),
                    description: "High execution time percentiles suggest caching could improve performance.".to_string(),
                    expected_improvement: 30.0,
                    implementation_effort: ImplementationEffort::Low,
                    priority: RecommendationPriority::Medium,
                    estimated_time_to_implement: Duration::from_hours(4),
                });
            }
        }
        
        // Remove duplicate recommendations
        recommendations.sort_by(|a, b| b.priority.cmp(&a.priority));
        recommendations.dedup_by(|a, b| a.title == b.title);
        
        Ok(recommendations)
    }
    
    /// Generate comprehensive performance report for a component
    pub async fn generate_component_report(&self, component_id: &ComponentId, metrics: &[AggregatedMetrics], snapshot: &ComponentPerformanceSnapshot) -> OxideResult<ComponentPerformanceReport> {
        let report_period = Duration::from_secs(3600); // 1 hour default
        
        // Analyze trends
        let mut all_trends = Vec::new();
        for metric in metrics {
            let trends = self.analyze_trends(component_id, &metric.metric_name).await?;
            all_trends.extend(trends);
        }
        
        // Detect bottlenecks
        let bottlenecks = self.detect_bottlenecks(component_id, metrics).await?;
        
        // Generate recommendations
        let recommendations = self.generate_recommendations(component_id, metrics, &bottlenecks).await?;
        
        // Calculate overall health score
        let health_score = self.calculate_health_score(metrics, &bottlenecks);
        
        // Generate resource utilization report
        let resource_utilization = self.generate_resource_utilization_report(metrics, snapshot);
        
        // Generate reliability report
        let reliability_metrics = self.generate_reliability_report(metrics);
        
        // Store metrics for historical analysis
        for metric in metrics {
            self.store_metric(component_id, &metric.metric_name, metric.clone()).await?;
        }
        
        Ok(ComponentPerformanceReport {
            component_id: component_id.clone(),
            report_period,
            generated_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            overall_health_score: health_score,
            key_metrics: metrics.iter().map(|m| (m.metric_name.clone(), m.clone())).collect(),
            trends: all_trends,
            bottlenecks,
            recommendations,
            resource_utilization,
            reliability_metrics,
        })
    }
    
    /// Calculate overall health score for a component
    fn calculate_health_score(&self, metrics: &[AggregatedMetrics], bottlenecks: &[PerformanceBottleneck]) -> f64 {
        let mut score = 100.0;
        
        // Deduct points for bottlenecks
        for bottleneck in bottlenecks {
            score -= match bottleneck.severity {
                BottleneckSeverity::Low => 5.0,
                BottleneckSeverity::Medium => 15.0,
                BottleneckSeverity::High => 30.0,
                BottleneckSeverity::Critical => 50.0,
            };
        }
        
        // Deduct points for poor metrics
        for metric in metrics {
            if metric.metric_name.contains("error") {
                score -= metric.rolling_stats.average() * 2.0;
            }
            
            if metric.metric_name.contains("execution_time") {
                let avg_time = metric.rolling_stats.average();
                if avg_time > 1000.0 { // > 1 second
                    score -= 20.0;
                } else if avg_time > 500.0 { // > 500ms
                    score -= 10.0;
                }
            }
        }
        
        score.max(0.0).min(100.0)
    }
    
    /// Generate resource utilization report
    fn generate_resource_utilization_report(&self, metrics: &[AggregatedMetrics], snapshot: &ComponentPerformanceSnapshot) -> ResourceUtilizationReport {
        ResourceUtilizationReport {
            avg_cpu_usage: snapshot.cpu_usage.unwrap_or(0.0),
            peak_cpu_usage: snapshot.cpu_usage.unwrap_or(0.0),
            avg_memory_usage: snapshot.memory_usage.unwrap_or(0),
            peak_memory_usage: snapshot.memory_usage.unwrap_or(0),
            avg_network_io: 0.0, // Would be calculated from historical data
            peak_network_io: 0.0,
            avg_disk_io: 0.0, // Would be calculated from historical data
            peak_disk_io: 0.0,
        }
    }
    
    /// Generate reliability report
    fn generate_reliability_report(&self, metrics: &[AggregatedMetrics]) -> ReliabilityReport {
        let error_metric = metrics.iter().find(|m| m.metric_name.contains("error"));
        
        let error_rate = error_metric.map(|m| m.rolling_stats.average()).unwrap_or(0.0);
        let uptime_percentage = (100.0 - error_rate).max(0.0);
        
        ReliabilityReport {
            uptime_percentage,
            mean_time_between_failures: Duration::from_secs(3600), // Placeholder
            mean_time_to_recovery: Duration::from_secs(300), // Placeholder
            error_rate,
            error_burst_pattern: ErrorBurstPattern {
                has_error_bursts: error_rate > 10.0,
                burst_frequency: error_rate / 60.0, // Errors per minute
                average_burst_size: if error_rate > 10.0 { 5.0 } else { 1.0 },
                burst_duration: Duration::from_secs(60),
            },
        }
    }
    
    /// Generate system-wide performance report
    pub async fn generate_system_report(&self, component_reports: &[ComponentPerformanceReport]) -> OxideResult<SystemPerformanceReport> {
        let system_health_score = if component_reports.is_empty() {
            100.0
        } else {
            component_reports.iter().map(|r| r.overall_health_score).sum::<f64>() / component_reports.len() as f64
        };
        
        // Collect global trends
        let mut global_trends = Vec::new();
        for report in component_reports {
            global_trends.extend(report.trends.clone());
        }
        
        // Collect system bottlenecks
        let mut system_bottlenecks = Vec::new();
        for report in component_reports {
            system_bottlenecks.extend(report.bottlenecks.clone());
        }
        
        // Generate system recommendations
        let mut system_recommendations = Vec::new();
        for report in component_reports {
            for recommendation in &report.recommendations {
                if recommendation.priority >= RecommendationPriority::High {
                    system_recommendations.push(recommendation.clone());
                }
            }
        }
        
        // Generate resource utilization summary
        let resource_summary = self.generate_system_resource_summary(component_reports);
        
        Ok(SystemPerformanceReport {
            generated_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            report_period: Duration::from_secs(3600),
            system_health_score,
            component_reports: component_reports.to_vec(),
            global_trends,
            system_bottlenecks,
            system_recommendations,
            resource_utilization_summary: resource_summary,
        })
    }
    
    /// Generate system resource summary
    fn generate_system_resource_summary(&self, component_reports: &[ComponentPerformanceReport]) -> SystemResourceSummary {
        let total_components = component_reports.len();
        let active_components = component_reports.iter().filter(|r| r.overall_health_score > 50.0).count();
        
        let avg_cpu = if total_components > 0 {
            component_reports.iter()
                .map(|r| r.resource_utilization.avg_cpu_usage)
                .sum::<f32>() / total_components as f32
        } else {
            0.0
        };
        
        let total_memory = component_reports.iter()
            .map(|r| r.resource_utilization.avg_memory_usage)
            .sum::<u64>();
        
        SystemResourceSummary {
            total_components,
            active_components,
            system_cpu_usage: avg_cpu,
            system_memory_usage: total_memory,
            network_utilization: 0.0, // Would be calculated from actual network metrics
            disk_utilization: 0.0, // Would be calculated from actual disk metrics
            performance_score: if total_components > 0 {
                component_reports.iter().map(|r| r.overall_health_score).sum::<f64>() / total_components as f64
            } else {
                100.0
            },
        }
    }
}

impl Default for PerformanceAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::ComponentId;
    
    #[tokio::test]
    async fn test_performance_analyzer_creation() {
        let analyzer = PerformanceAnalyzer::default();
        assert_eq!(analyzer.trend_window_size, 100);
    }
    
    #[tokio::test]
    async fn test_health_score_calculation() {
        let analyzer = PerformanceAnalyzer::default();
        let component_id = ComponentId::new("test-component");
        
        let metrics = vec![
            AggregatedMetrics {
                component_id: component_id.clone(),
                metric_name: "execution_time".to_string(),
                metric_type: crate::performance::metrics::MetricType::Timer,
                rolling_stats: RollingStats::new(10),
                last_update: 0,
                total_count: 100,
                error_count: 5,
            }
        ];
        
        let bottlenecks = vec![
            PerformanceBottleneck {
                component_id: component_id.clone(),
                bottleneck_type: BottleneckType::CpuIntensive,
                severity: BottleneckSeverity::High,
                affected_metrics: vec!["execution_time".to_string()],
                estimated_impact: 25.0,
                recommendations: vec![],
                detection_timestamp: 0,
            }
        ];
        
        let score = analyzer.calculate_health_score(&metrics, &bottlenecks);
        assert!(score < 100.0);
        assert!(score >= 0.0);
    }
}