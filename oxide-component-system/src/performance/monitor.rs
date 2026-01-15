//! Oxide Component System - Performance Monitor
//! 
//! This module provides the main performance monitoring interface with tracing integration.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use async_trait::async_trait;
use tokio::sync::RwLock;
use tracing::{debug, error, info, instrument, span, warn, Level};

use crate::core::types::{ComponentId, ComponentHandle, LifecycleState};
use crate::error::{OxideError, OxideResult};
use crate::core::component::{ComponentMetrics, PerformanceMonitorExt};
use crate::performance::metrics::{MetricsStore, MetricsConfig, PerformanceAlert, PerformanceSummary, AggregatedMetrics};

/// Performance monitoring configuration
#[derive(Debug, Clone)]
pub struct PerformanceMonitorConfig {
    pub enable_real_time_monitoring: bool,
    pub monitoring_interval: Duration,
    pub memory_tracking_enabled: bool,
    pub cpu_tracking_enabled: bool,
    pub auto_threshold_detection: bool,
    pub alert_cooldown: Duration,
    pub metrics_retention_period: Duration,
}

impl Default for PerformanceMonitorConfig {
    fn default() -> Self {
        Self {
            enable_real_time_monitoring: true,
            monitoring_interval: Duration::from_secs(10),
            memory_tracking_enabled: true,
            cpu_tracking_enabled: true,
            auto_threshold_detection: true,
            alert_cooldown: Duration::from_secs(300),
            metrics_retention_period: Duration::from_secs(24 * 60 * 60),
        }
    }
}

/// Component performance snapshot
#[derive(Debug, Clone)]
pub struct ComponentPerformanceSnapshot {
    pub component_id: ComponentId,
    pub timestamp: u64,
    pub cpu_usage: Option<f32>,
    pub memory_usage: Option<u64>,
    pub execution_time: Duration,
    pub active_threads: usize,
    pub error_count: u64,
    pub throughput: f64,
}

/// Real-time performance monitor
#[derive(Debug)]
pub struct PerformanceMonitor {
    /// Metrics storage and aggregation
    metrics_store: Arc<MetricsStore>,
    /// Currently monitored components
    monitored_components: Arc<RwLock<HashMap<ComponentId, ComponentHandle>>>,
    /// Configuration
    config: PerformanceMonitorConfig,
    /// Monitoring task handle
    monitoring_task: Option<tokio::task::JoinHandle<()>>,
    /// Start time for uptime tracking
    start_time: Instant,
    /// Component execution trackers
    execution_trackers: Arc<RwLock<HashMap<ComponentId, ComponentExecutionTracker>>>,
}

/// Component execution tracking
#[derive(Debug)]
struct ComponentExecutionTracker {
    component_id: ComponentId,
    start_time: Instant,
    execution_count: u64,
    total_execution_time: Duration,
    last_error_time: Option<Instant>,
    error_count: u64,
}

impl ComponentExecutionTracker {
    fn new(component_id: ComponentId) -> Self {
        Self {
            component_id,
            start_time: Instant::now(),
            execution_count: 0,
            total_execution_time: Duration::from_secs(0),
            last_error_time: None,
            error_count: 0,
        }
    }
    
    fn start_execution(&mut self) {
        self.start_time = Instant::now();
    }
    
    fn finish_execution(&mut self) {
        let duration = self.start_time.elapsed();
        self.execution_count += 1;
        self.total_execution_time += duration;
    }
    
    fn record_error(&mut self) {
        self.error_count += 1;
        self.last_error_time = Some(Instant::now());
    }
    
    fn get_metrics(&self) -> ComponentMetrics {
        let uptime = self.start_time.elapsed();
        let avg_execution_time = if self.execution_count > 0 {
            Duration::from_nanos(self.total_execution_time.as_nanos() as u64 / self.execution_count)
        } else {
            Duration::from_secs(0)
        };
        
        ComponentMetrics {
            component_id: self.component_id.clone(),
            uptime,
            execution_count: self.execution_count,
            error_count: self.error_count,
            average_execution_time: avg_execution_time,
            memory_usage_bytes: 0, // Will be populated by system monitoring
            cpu_usage_percent: 0.0, // Will be populated by system monitoring
            custom_metrics: HashMap::new(),
        }
    }
}

impl PerformanceMonitor {
    /// Create a new performance monitor
    pub fn new(config: PerformanceMonitorConfig) -> Self {
        let metrics_config = MetricsConfig {
            retention_period: config.metrics_retention_period,
            aggregation_interval: Duration::from_secs(60),
            rolling_window_size: 100,
            max_raw_metrics_per_component: 1000,
            alert_cooldown: config.alert_cooldown,
        };
        
        Self {
            metrics_store: Arc::new(MetricsStore::new(metrics_config)),
            monitored_components: Arc::new(RwLock::new(HashMap::new())),
            config,
            monitoring_task: None,
            start_time: Instant::now(),
            execution_trackers: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Start the performance monitoring system
    pub async fn start(&mut self) -> OxideResult<()> {
        info!("Starting performance monitoring system");
        
        if self.config.enable_real_time_monitoring {
            self.start_monitoring_task().await?;
        }
        
        info!("Performance monitoring system started");
        Ok(())
    }
    
    /// Stop the performance monitoring system
    pub async fn stop(&mut self) -> OxideResult<()> {
        info!("Stopping performance monitoring system");
        
        if let Some(task) = self.monitoring_task.take() {
            task.abort();
            let _ = task.await;
        }
        
        info!("Performance monitoring system stopped");
        Ok(())
    }
    
    /// Start the real-time monitoring task
    async fn start_monitoring_task(&mut self) -> OxideResult<()> {
        let metrics_store = self.metrics_store.clone();
        let monitored_components = self.monitored_components.clone();
        let config = self.config.clone();
        
        let task = tokio::spawn(async move {
            let mut interval = tokio::time::interval(config.monitoring_interval);
            
            loop {
                interval.tick().await;
                
                // Collect performance data for all monitored components
                let components = monitored_components.read().await;
                
                for (component_id, handle) in components.iter() {
                    if let Ok(snapshot) = collect_component_snapshot(component_id, &config).await {
                        // Record metrics
                        if let Err(e) = record_performance_metrics(&metrics_store, component_id, &snapshot).await {
                            error!("Failed to record performance metrics for {}: {}", component_id, e);
                        }
                    }
                }
                
                // Clear resolved alerts
                if let Err(e) = metrics_store.clear_resolved_alerts().await {
                    error!("Failed to clear resolved alerts: {}", e);
                }
            }
        });
        
        self.monitoring_task = Some(task);
        Ok(())
    }
    
    /// Register a component for monitoring
    pub async fn register_component(&self, component_id: ComponentId, handle: ComponentHandle) -> OxideResult<()> {
        let mut tracked_components = self.monitored_components.write().await;
        let mut execution_trackers = self.execution_trackers.write().await;
        
        tracked_components.insert(component_id.clone(), handle);
        execution_trackers.insert(component_id, ComponentExecutionTracker::new(component_id));
        
        info!("Component registered for performance monitoring");
        Ok(())
    }
    
    /// Unregister a component from monitoring
    pub async fn unregister_component(&self, component_id: &ComponentId) -> OxideResult<()> {
        let mut tracked_components = self.monitored_components.write().await;
        let mut execution_trackers = self.execution_trackers.write().await;
        
        tracked_components.remove(component_id);
        execution_trackers.remove(component_id);
        
        info!("Component unregistered from performance monitoring");
        Ok(())
    }
    
    /// Record component execution start
    #[instrument(skip(self))]
    pub async fn record_execution_start(&self, component_id: &ComponentId) -> OxideResult<()> {
        let mut execution_trackers = self.execution_trackers.write().await;
        if let Some(tracker) = execution_trackers.get_mut(component_id) {
            tracker.start_execution();
        }
        
        debug!("Started execution tracking for component {}", component_id);
        Ok(())
    }
    
    /// Record component execution completion
    #[instrument(skip(self))]
    pub async fn record_execution_complete(&self, component_id: &ComponentId, duration: Duration) -> OxideResult<()> {
        let mut execution_trackers = self.execution_trackers.write().await;
        if let Some(tracker) = execution_trackers.get_mut(component_id) {
            tracker.finish_execution();
            
            // Record execution time metric
            let mut tags = HashMap::new();
            tags.insert("component_id".to_string(), component_id.to_string());
            tags.insert("metric_type".to_string(), "execution_time".to_string());
            
            self.metrics_store.record_metric(
                component_id,
                "execution_duration_ms",
                duration.as_millis() as f64,
                Some(tags)
            ).await?;
        }
        
        debug!("Completed execution tracking for component {} ({}ms)", component_id, duration.as_millis());
        Ok(())
    }
    
    /// Record component error
    #[instrument(skip(self))]
    pub async fn record_component_error(&self, component_id: &ComponentId, error_type: &str) -> OxideResult<()> {
        let mut execution_trackers = self.execution_trackers.write().await;
        if let Some(tracker) = execution_trackers.get_mut(component_id) {
            tracker.record_error();
            
            // Record error metric
            let mut tags = HashMap::new();
            tags.insert("component_id".to_string(), component_id.to_string());
            tags.insert("error_type".to_string(), error_type.to_string());
            
            self.metrics_store.record_metric(
                component_id,
                "error_count",
                1.0,
                Some(tags)
            ).await?;
        }
        
        warn!("Recorded error for component {}: {}", component_id, error_type);
        Ok(())
    }
    
    /// Record a custom metric
    #[instrument(skip(self))]
    pub async fn record_metric(&self, component_id: &ComponentId, name: &str, value: f64, tags: Option<HashMap<String, String>>) -> OxideResult<()> {
        self.metrics_store.record_metric(component_id, name, value, tags).await?;
        debug!("Recorded metric {} = {} for component {}", name, value, component_id);
        Ok(())
    }
    
    /// Get component metrics
    pub async fn get_component_metrics(&self, component_id: &ComponentId) -> OxideResult<Vec<AggregatedMetrics>> {
        self.metrics_store.get_component_metrics(component_id).await
    }
    
    /// Get specific metric for component
    pub async fn get_component_metric(&self, component_id: &ComponentId, metric_name: &str) -> OxideResult<Option<AggregatedMetrics>> {
        self.metrics_store.get_metric(component_id, metric_name).await
    }
    
    /// Get all active alerts
    pub async fn get_active_alerts(&self) -> OxideResult<Vec<PerformanceAlert>> {
        self.metrics_store.get_active_alerts().await
    }
    
    /// Get performance summary
    pub async fn get_performance_summary(&self) -> OxideResult<PerformanceSummary> {
        self.metrics_store.get_performance_summary().await
    }
    
    /// Get component performance snapshot
    pub async fn get_component_snapshot(&self, component_id: &ComponentId) -> OxideResult<Option<ComponentPerformanceSnapshot>> {
        let execution_trackers = self.execution_trackers.read().await;
        
        if let Some(tracker) = execution_trackers.get(component_id) {
            let snapshot = collect_component_snapshot(component_id, &self.config).await?;
            Ok(Some(snapshot))
        } else {
            Ok(None)
        }
    }
    
    /// Get system uptime
    pub fn get_uptime(&self) -> Duration {
        self.start_time.elapsed()
    }
    
    /// Get monitoring statistics
    pub async fn get_monitoring_stats(&self) -> OxideResult<MonitoringStats> {
        let tracked_components = self.monitored_components.read().await;
        let execution_trackers = self.execution_trackers.read().await;
        
        let total_executions: u64 = execution_trackers.values().map(|t| t.execution_count).sum();
        let total_errors: u64 = execution_trackers.values().map(|t| t.error_count).sum();
        let avg_execution_time = if total_executions > 0 {
            let total_time: Duration = execution_trackers.values().map(|t| t.total_execution_time).sum();
            Duration::from_nanos(total_time.as_nanos() as u64 / total_executions)
        } else {
            Duration::from_secs(0)
        };
        
        Ok(MonitoringStats {
            monitored_components: tracked_components.len(),
            total_executions,
            total_errors,
            average_execution_time: avg_execution_time,
            uptime: self.get_uptime(),
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        })
    }
}

/// System monitoring statistics
#[derive(Debug, Clone)]
pub struct MonitoringStats {
    pub monitored_components: usize,
    pub total_executions: u64,
    pub total_errors: u64,
    pub average_execution_time: Duration,
    pub uptime: Duration,
    pub timestamp: u64,
}

/// Collect performance snapshot for a component
async fn collect_component_snapshot(component_id: &ComponentId, config: &PerformanceMonitorConfig) -> OxideResult<ComponentPerformanceSnapshot> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| OxideError::execution(format!("System time error: {}", e)))?
        .as_secs();
    
    let mut cpu_usage = None;
    let mut memory_usage = None;
    
    if config.cpu_tracking_enabled {
        // In a real implementation, this would collect actual CPU usage
        // For now, we'll use placeholder values
        cpu_usage = Some(25.0); // Placeholder CPU usage percentage
    }
    
    if config.memory_tracking_enabled {
        // In a real implementation, this would collect actual memory usage
        // For now, we'll use placeholder values
        memory_usage = Some(1024 * 1024 * 50); // 50MB placeholder
    }
    
    Ok(ComponentPerformanceSnapshot {
        component_id: component_id.clone(),
        timestamp: now,
        cpu_usage,
        memory_usage,
        execution_time: Duration::from_millis(10), // Placeholder
        active_threads: 1, // Placeholder
        error_count: 0, // Would be tracked separately
        throughput: 100.0, // Placeholder
    })
}

/// Record performance metrics to the metrics store
async fn record_performance_metrics(metrics_store: &MetricsStore, component_id: &ComponentId, snapshot: &ComponentPerformanceSnapshot) -> OxideResult<()> {
    let mut tags = HashMap::new();
    tags.insert("component_id".to_string(), component_id.to_string());
    tags.insert("source".to_string(), "monitoring_task".to_string());
    
    // Record CPU usage if available
    if let Some(cpu_usage) = snapshot.cpu_usage {
        metrics_store.record_metric(
            component_id,
            "cpu_usage_percent",
            cpu_usage as f64,
            Some(tags.clone())
        ).await?;
    }
    
    // Record memory usage if available
    if let Some(memory_usage) = snapshot.memory_usage {
        metrics_store.record_metric(
            component_id,
            "memory_usage_bytes",
            memory_usage as f64,
            Some(tags.clone())
        ).await?;
    }
    
    // Record execution time
    metrics_store.record_metric(
        component_id,
        "execution_time_ms",
        snapshot.execution_time.as_millis() as f64,
        Some(tags.clone())
    ).await?;
    
    // Record active threads
    metrics_store.record_metric(
        component_id,
        "active_threads",
        snapshot.active_threads as f64,
        Some(tags.clone())
    ).await?;
    
    // Record throughput
    metrics_store.record_metric(
        component_id,
        "throughput_ops_per_sec",
        snapshot.throughput,
        Some(tags)
    ).await?;
    
    Ok(())
}

#[async_trait]
impl PerformanceMonitorExt for Arc<PerformanceMonitor> {
    async fn record_metric(&self, component_id: &ComponentId, name: &str, value: f64) {
        if let Err(e) = PerformanceMonitor::record_metric(self, component_id, name, value, None).await {
            error!("Failed to record metric for component {}: {}", component_id, e);
        }
    }
}

impl Default for PerformanceMonitor {
    fn default() -> Self {
        Self::new(PerformanceMonitorConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use crate::core::types::{AtomicLifecycleState, LifecycleState};
    
    #[tokio::test]
    async fn test_performance_monitor_creation() {
        let monitor = PerformanceMonitor::default();
        let stats = monitor.get_monitoring_stats().await.unwrap();
        
        assert_eq!(stats.monitored_components, 0);
        assert_eq!(stats.total_executions, 0);
    }
    
    #[tokio::test]
    async fn test_component_registration() {
        let monitor = Arc::new(PerformanceMonitor::default());
        let component_id = ComponentId::new("test-component");
        let state = Arc::new(AtomicLifecycleState::new(LifecycleState::Running));
        let handle = ComponentHandle::new(component_id.clone(), state);
        
        monitor.register_component(component_id.clone(), handle.clone()).await.unwrap();
        
        let stats = monitor.get_monitoring_stats().await.unwrap();
        assert_eq!(stats.monitored_components, 1);
    }
    
    #[tokio::test]
    async fn test_execution_tracking() {
        let monitor = Arc::new(PerformanceMonitor::default());
        let component_id = ComponentId::new("test-component");
        let state = Arc::new(AtomicLifecycleState::new(LifecycleState::Running));
        let handle = ComponentHandle::new(component_id.clone(), state);
        
        monitor.register_component(component_id.clone(), handle).await.unwrap();
        
        // Record execution start and complete
        monitor.record_execution_start(&component_id).await.unwrap();
        tokio::time::sleep(Duration::from_millis(10)).await;
        monitor.record_execution_complete(&component_id, Duration::from_millis(10)).await.unwrap();
        
        // Check metrics were recorded
        let metrics = monitor.get_component_metrics(&component_id).await.unwrap();
        assert!(!metrics.is_empty());
    }
}