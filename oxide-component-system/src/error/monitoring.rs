//! Oxide Component System - Error Monitoring and Alerting
//! 
//! This module provides comprehensive error monitoring, alerting, trend analysis,
//! and integration with the performance monitoring system.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use tokio::time::{interval, timeout};
use tracing::{debug, error, info, warn, instrument};
use serde::{Deserialize, Serialize};

use super::{OxideError, ErrorContext, ErrorCorrelationId, SecuritySeverity};
use super::context::helpers;
use super::recovery::RecoveryStats;

/// Configuration for error monitoring and alerting
#[derive(Debug, Clone)]
pub struct ErrorMonitoringConfig {
    /// Alert threshold for error rate (errors per minute)
    pub error_rate_threshold: f64,
    /// Alert threshold for critical security errors
    pub security_alert_threshold: usize,
    /// Time window for error rate calculation
    pub error_rate_window: Duration,
    /// Maximum alerts per hour
    pub max_alerts_per_hour: usize,
    /// Enable error trend analysis
    pub enable_trend_analysis: bool,
    /// Enable external alerting (webhooks, etc.)
    pub enable_external_alerting: bool,
    /// Alert cooldown period
    pub alert_cooldown: Duration,
    /// Components to monitor specifically
    pub monitored_components: Vec<String>,
    /// Error categories that trigger immediate alerts
    pub critical_error_categories: Vec<String>,
}

impl Default for ErrorMonitoringConfig {
    fn default() -> Self {
        Self {
            error_rate_threshold: 10.0, // 10 errors per minute
            security_alert_threshold: 1, // Any security error
            error_rate_window: Duration::from_secs(60),
            max_alerts_per_hour: 100,
            enable_trend_analysis: true,
            enable_external_alerting: false,
            alert_cooldown: Duration::from_secs(300), // 5 minutes
            monitored_components: Vec::new(),
            critical_error_categories: vec!["security".to_string(), "lifecycle".to_string()],
        }
    }
}

/// Error event for monitoring and analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEvent {
    pub timestamp: SystemTime,
    pub correlation_id: ErrorCorrelationId,
    pub component_id: String,
    pub error_type: String,
    pub error_category: String,
    pub severity: SecuritySeverity,
    pub message: String,
    pub context: Option<ErrorContext>,
    pub recovery_attempted: bool,
    pub recovery_successful: bool,
    pub processing_time: Duration,
}

/// Error statistics and metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorStats {
    pub total_errors: usize,
    pub errors_by_category: HashMap<String, usize>,
    pub errors_by_component: HashMap<String, usize>,
    pub errors_by_severity: HashMap<String, usize>,
    pub recent_error_rate: f64, // errors per minute
    pub trend_direction: TrendDirection,
    pub uptime: Duration,
    pub last_error_time: Option<SystemTime>,
    pub most_frequent_error: Option<String>,
}

/// Trend direction for error analysis
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrendDirection {
    Increasing,
    Decreasing,
    Stable,
}

/// Alert configuration and state
#[derive(Debug, Clone)]
pub struct AlertConfig {
    pub enabled: bool,
    pub email_recipients: Vec<String>,
    pub webhook_urls: Vec<String>,
    pub slack_webhook: Option<String>,
    pub pagerduty_integration: Option<String>,
}

/// Alert state tracking
#[derive(Debug, Clone)]
pub struct AlertState {
    pub last_alert_time: Option<SystemTime>,
    pub alerts_sent_count: usize,
    pub active_alerts: HashMap<String, Alert>,
}

/// Individual alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: String,
    pub alert_type: AlertType,
    pub severity: SecuritySeverity,
    pub title: String,
    pub message: String,
    pub component_id: Option<String>,
    pub timestamp: SystemTime,
    pub acknowledged: bool,
    pub resolved: bool,
}

/// Types of alerts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertType {
    ErrorRateExceeded,
    SecurityViolation,
    ComponentFailure,
    PerformanceRegression,
    SystemHealth,
    Custom(String),
}

/// Error monitoring and alerting system
#[derive(Debug)]
pub struct ErrorMonitoringSystem {
    config: ErrorMonitoringConfig,
    alert_config: AlertConfig,
    error_events: Arc<dashmap::DashMap<String, VecDeque<ErrorEvent>>>, // component_id -> events
    error_stats: Arc<std::sync::Mutex<ErrorStats>>,
    alert_state: Arc<std::sync::Mutex<AlertState>>,
    trend_analyzer: Arc<ErrorTrendAnalyzer>,
    external_integrations: Arc<ExternalIntegrations>,
}

impl ErrorMonitoringSystem {
    /// Create a new error monitoring system
    pub fn new(config: ErrorMonitoringConfig, alert_config: AlertConfig) -> Self {
        Self {
            config,
            alert_config,
            error_events: Arc::new(dashmap::DashMap::new()),
            error_stats: Arc::new(std::sync::Mutex::new(ErrorStats::new())),
            alert_state: Arc::new(std::sync::Mutex::new(AlertState::new())),
            trend_analyzer: Arc::new(ErrorTrendAnalyzer::new()),
            external_integrations: Arc::new(ExternalIntegrations::new()),
        }
    }
    
    /// Start the error monitoring system
    pub async fn start(&self) -> Result<(), OxideError> {
        info!("Starting error monitoring system");
        
        // Start background tasks
        self.start_error_analysis_task().await;
        self.start_alerting_task().await;
        self.start_cleanup_task().await;
        
        info!("Error monitoring system started successfully");
        Ok(())
    }
    
    /// Record an error event
    #[instrument(skip(self))]
    pub async fn record_error(&self, error: OxideError, context: Option<ErrorContext>, processing_time: Duration) {
        let error_event = ErrorEvent {
            timestamp: SystemTime::now(),
            correlation_id: context.as_ref().map(|ctx| ctx.correlation_id.clone())
                .unwrap_or_else(|| ErrorCorrelationId::new()),
            component_id: context.as_ref()
                .map(|ctx| ctx.component_id.clone())
                .unwrap_or_else(|| "unknown".to_string()),
            error_type: format!("{:?}", std::mem::discriminant(&error)),
            error_category: error.category().to_string(),
            severity: self.map_severity(&error),
            message: error.to_string(),
            context,
            recovery_attempted: false, // Will be updated by recovery system
            recovery_successful: false, // Will be updated by recovery system
            processing_time,
        };
        
        // Store the error event
        self.store_error_event(&error_event).await;
        
        // Update statistics
        self.update_error_stats(&error_event).await;
        
        // Check for immediate alerts
        self.check_immediate_alerts(&error_event).await;
        
        // Log the error
        error.log();
    }
    
    /// Record error with recovery information
    #[instrument(skip(self))]
    pub async fn record_error_with_recovery(
        &self,
        error: OxideError,
        context: Option<ErrorContext>,
        processing_time: Duration,
        recovery_attempted: bool,
        recovery_successful: bool,
    ) {
        let mut error_event = ErrorEvent {
            timestamp: SystemTime::now(),
            correlation_id: context.as_ref().map(|ctx| ctx.correlation_id.clone())
                .unwrap_or_else(|| ErrorCorrelationId::new()),
            component_id: context.as_ref()
                .map(|ctx| ctx.component_id.clone())
                .unwrap_or_else(|| "unknown".to_string()),
            error_type: format!("{:?}", std::mem::discriminant(&error)),
            error_category: error.category().to_string(),
            severity: self.map_severity(&error),
            message: error.to_string(),
            context,
            recovery_attempted,
            recovery_successful,
            processing_time,
        };
        
        // Store the error event
        self.store_error_event(&error_event).await;
        
        // Update statistics
        self.update_error_stats(&error_event).await;
        
        // Check for alerts
        self.check_alerts(&error_event).await;
        
        // Log the error
        error.log();
    }
    
    /// Get current error statistics
    pub fn get_error_stats(&self) -> ErrorStats {
        self.error_stats.lock().unwrap().clone()
    }
    
    /// Get error events for a component
    pub async fn get_component_errors(&self, component_id: &str, limit: usize) -> Vec<ErrorEvent> {
        if let Some(events) = self.error_events.get(component_id) {
            let events_ref = events.value();
            events_ref.iter()
                .rev()
                .take(limit)
                .cloned()
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Get error trends
    pub async fn get_error_trends(&self, duration: Duration) -> ErrorTrends {
        let now = SystemTime::now();
        let cutoff_time = now - duration;
        
        let mut all_events = Vec::new();
        
        for entry in self.error_events.iter() {
            for event in entry.value().iter() {
                if event.timestamp > cutoff_time {
                    all_events.push(event.clone());
                }
            }
        }
        
        self.trend_analyzer.analyze_trends(&all_events, duration).await
    }
    
    /// Acknowledge an alert
    pub async fn acknowledge_alert(&self, alert_id: &str, acknowledged_by: &str) -> Result<(), OxideError> {
        let mut alert_state = self.alert_state.lock().unwrap();
        
        for alert in alert_state.active_alerts.values_mut() {
            if alert.id == alert_id {
                alert.acknowledged = true;
                info!("Alert {} acknowledged by {}", alert_id, acknowledged_by);
                return Ok(());
            }
        }
        
        Err(OxideError::configuration(format!("Alert {} not found", alert_id)))
    }
    
    /// Resolve an alert
    pub async fn resolve_alert(&self, alert_id: &str, resolved_by: &str) -> Result<(), OxideError> {
        let mut alert_state = self.alert_state.lock().unwrap();
        
        for alert in alert_state.active_alerts.values_mut() {
            if alert.id == alert_id {
                alert.resolved = true;
                info!("Alert {} resolved by {}", alert_id, resolved_by);
                return Ok(());
            }
        }
        
        Err(OxideError::configuration(format!("Alert {} not found", alert_id)))
    }
    
    /// Get active alerts
    pub fn get_active_alerts(&self) -> Vec<Alert> {
        self.alert_state.lock().unwrap()
            .active_alerts.values()
            .filter(|alert| !alert.resolved)
            .cloned()
            .collect()
    }
    
    /// Internal methods
    
    async fn store_error_event(&self, event: &ErrorEvent) {
        let component_id = &event.component_id;
        
        if let Some(mut events) = self.error_events.get_mut(component_id) {
            events.value_mut().push_back(event.clone());
            
            // Keep only recent events (last 24 hours)
            let cutoff = SystemTime::now() - Duration::from_secs(24 * 60 * 60);
            while let Some(oldest_event) = events.value_mut().front() {
                if oldest_event.timestamp < cutoff {
                    events.value_mut().pop_front();
                } else {
                    break;
                }
            }
        } else {
            // Create new entry for this component
            let mut events = VecDeque::new();
            events.push_back(event.clone());
            self.error_events.insert(component_id.clone(), events);
        }
    }
    
    async fn update_error_stats(&self, event: &ErrorEvent) {
        let mut stats = self.error_stats.lock().unwrap();
        
        stats.total_errors += 1;
        stats.last_error_time = Some(event.timestamp);
        
        // Update category counts
        *stats.errors_by_category
            .entry(event.error_category.clone())
            .or_insert(0) += 1;
        
        // Update component counts
        *stats.errors_by_component
            .entry(event.component_id.clone())
            .or_insert(0) += 1;
        
        // Update severity counts
        let severity_str = format!("{:?}", event.severity);
        *stats.errors_by_severity
            .entry(severity_str)
            .or_insert(0) += 1;
        
        // Calculate recent error rate
        let recent_errors = self.count_recent_errors(Duration::from_secs(60)).await;
        stats.recent_error_rate = recent_errors as f64;
        
        // Update most frequent error
        stats.most_frequent_error = Some(self.find_most_frequent_error().await);
        
        // Update trend
        stats.trend_direction = self.calculate_trend_direction().await;
    }
    
    async fn check_immediate_alerts(&self, event: &ErrorEvent) {
        // Check for security violations
        if event.severity == SecuritySeverity::Critical || event.severity == SecuritySeverity::High {
            self.trigger_security_alert(event).await;
        }
        
        // Check for critical error categories
        if self.config.critical_error_categories.contains(&event.error_category) {
            self.trigger_critical_alert(event).await;
        }
    }
    
    async fn check_alerts(&self, event: &ErrorEvent) {
        self.check_error_rate_alerts().await;
        self.check_component_failure_alerts(event).await;
        self.check_recovery_failure_alerts(event).await;
    }
    
    async fn check_error_rate_alerts(&self) {
        let stats = self.error_stats.lock().unwrap();
        let rate = stats.recent_error_rate;
        drop(stats);
        
        if rate > self.config.error_rate_threshold {
            self.trigger_error_rate_alert(rate).await;
        }
    }
    
    async fn check_component_failure_alerts(&self, event: &ErrorEvent) {
        // Check if component is failing repeatedly
        let component_errors = self.count_component_errors(&event.component_id, Duration::from_secs(300)).await;
        
        if component_errors > 10 { // More than 10 errors in 5 minutes
            self.trigger_component_failure_alert(&event.component_id, component_errors).await;
        }
    }
    
    async fn check_recovery_failure_alerts(&self, event: &ErrorEvent) {
        if event.recovery_attempted && !event.recovery_successful {
            // Check for repeated recovery failures
            let recovery_failures = self.count_recovery_failures(&event.component_id, Duration::from_secs(600)).await;
            
            if recovery_failures > 5 { // More than 5 recovery failures in 10 minutes
                self.trigger_recovery_failure_alert(&event.component_id, recovery_failures).await;
            }
        }
    }
    
    async fn trigger_security_alert(&self, event: &ErrorEvent) {
        let alert = Alert {
            id: format!("security_{}_{}", event.component_id, SystemTime::now().elapsed().unwrap_or_default().as_secs()),
            alert_type: AlertType::SecurityViolation,
            severity: event.severity,
            title: format!("Security violation in {}", event.component_id),
            message: event.message.clone(),
            component_id: Some(event.component_id.clone()),
            timestamp: SystemTime::now(),
            acknowledged: false,
            resolved: false,
        };
        
        self.send_alert(alert).await;
    }
    
    async fn trigger_critical_alert(&self, event: &ErrorEvent) {
        let alert = Alert {
            id: format!("critical_{}_{}", event.error_category, SystemTime::now().elapsed().unwrap_or_default().as_secs()),
            alert_type: AlertType::ComponentFailure,
            severity: SecuritySeverity::High,
            title: format!("Critical error in {}: {}", event.error_category, event.component_id),
            message: event.message.clone(),
            component_id: Some(event.component_id.clone()),
            timestamp: SystemTime::now(),
            acknowledged: false,
            resolved: false,
        };
        
        self.send_alert(alert).await;
    }
    
    async fn trigger_error_rate_alert(&self, rate: f64) {
        let alert = Alert {
            id: format!("error_rate_{}", SystemTime::now().elapsed().unwrap_or_default().as_secs()),
            alert_type: AlertType::ErrorRateExceeded,
            severity: SecuritySeverity::Medium,
            title: format!("High error rate detected: {:.2} errors/minute", rate),
            message: format!("Current error rate ({:.2}) exceeds threshold ({:.2})", rate, self.config.error_rate_threshold),
            component_id: None,
            timestamp: SystemTime::now(),
            acknowledged: false,
            resolved: false,
        };
        
        self.send_alert(alert).await;
    }
    
    async fn trigger_component_failure_alert(&self, component_id: &str, error_count: usize) {
        let alert = Alert {
            id: format!("component_failure_{}", component_id),
            alert_type: AlertType::ComponentFailure,
            severity: SecuritySeverity::High,
            title: format!("Component {} failing repeatedly", component_id),
            message: format!("Component {} has {} errors in the last 5 minutes", component_id, error_count),
            component_id: Some(component_id.to_string()),
            timestamp: SystemTime::now(),
            acknowledged: false,
            resolved: false,
        };
        
        self.send_alert(alert).await;
    }
    
    async fn trigger_recovery_failure_alert(&self, component_id: &str, failure_count: usize) {
        let alert = Alert {
            id: format!("recovery_failure_{}", component_id),
            alert_type: AlertType::SystemHealth,
            severity: SecuritySeverity::Medium,
            title: format!("Recovery failures for component {}", component_id),
            message: format!("Component {} has {} recovery failures in the last 10 minutes", component_id, failure_count),
            component_id: Some(component_id.to_string()),
            timestamp: SystemTime::now(),
            acknowledged: false,
            resolved: false,
        };
        
        self.send_alert(alert).await;
    }
    
    async fn send_alert(&self, alert: Alert) {
        // Check cooldown
        {
            let mut alert_state = self.alert_state.lock().unwrap();
            if let Some(last_alert) = alert_state.last_alert_time {
                if SystemTime::now().duration_since(last_alert).unwrap_or_default() < self.config.alert_cooldown {
                    debug!("Alert {} suppressed due to cooldown", alert.id);
                    return;
                }
            }
            
            if alert_state.alerts_sent_count >= self.config.max_alerts_per_hour {
                debug!("Alert {} suppressed due to rate limit", alert.id);
                return;
            }
        }
        
        // Store the alert
        {
            let mut alert_state = self.alert_state.lock().unwrap();
            alert_state.active_alerts.insert(alert.id.clone(), alert.clone());
            alert_state.last_alert_time = Some(SystemTime::now());
            alert_state.alerts_sent_count += 1;
        }
        
        // Send to external integrations if enabled
        if self.config.enable_external_alerting {
            self.external_integrations.send_alert(&alert).await;
        }
        
        // Log the alert
        match alert.severity {
            SecuritySeverity::Critical => error!("CRITICAL ALERT: {}", alert.title),
            SecuritySeverity::High => error!("HIGH ALERT: {}", alert.title),
            SecuritySeverity::Medium => warn!("MEDIUM ALERT: {}", alert.title),
            SecuritySeverity::Low => info!("LOW ALERT: {}", alert.title),
        }
    }
    
    async fn count_recent_errors(&self, window: Duration) -> usize {
        let cutoff = SystemTime::now() - window;
        let mut count = 0;
        
        for entry in self.error_events.iter() {
            for event in entry.value().iter() {
                if event.timestamp > cutoff {
                    count += 1;
                }
            }
        }
        
        count
    }
    
    async fn count_component_errors(&self, component_id: &str, window: Duration) -> usize {
        let cutoff = SystemTime::now() - window;
        
        if let Some(events) = self.error_events.get(component_id) {
            events.value().iter()
                .filter(|event| event.timestamp > cutoff)
                .count()
        } else {
            0
        }
    }
    
    async fn count_recovery_failures(&self, component_id: &str, window: Duration) -> usize {
        let cutoff = SystemTime::now() - window;
        
        if let Some(events) = self.error_events.get(component_id) {
            events.value().iter()
                .filter(|event| event.timestamp > cutoff && event.recovery_attempted && !event.recovery_successful)
                .count()
        } else {
            0
        }
    }
    
    async fn find_most_frequent_error(&self) -> String {
        let mut error_counts = HashMap::new();
        
        for entry in self.error_events.iter() {
            for event in entry.value().iter() {
                *error_counts.entry(event.message.clone()).or_insert(0) += 1;
            }
        }
        
        error_counts.into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(error, _)| error)
            .unwrap_or_else(|| "No errors".to_string())
    }
    
    async fn calculate_trend_direction(&self) -> TrendDirection {
        // Simple trend calculation based on recent error rates
        let recent_1min = self.count_recent_errors(Duration::from_secs(60)).await;
        let recent_5min = self.count_recent_errors(Duration::from_secs(300)).await;
        
        let rate_1min = recent_1min as f64;
        let rate_5min = recent_5min as f64 / 5.0; // Average per minute
        
        if rate_1min > rate_5min * 1.5 {
            TrendDirection::Increasing
        } else if rate_1min < rate_5min * 0.5 {
            TrendDirection::Decreasing
        } else {
            TrendDirection::Stable
        }
    }
    
    fn map_severity(&self, error: &OxideError) -> SecuritySeverity {
        match error {
            OxideError::Security { severity, .. } => *severity,
            OxideError::PerformanceRegression { .. } => SecuritySeverity::High,
            OxideError::ResourceLimitExceeded { .. } => SecuritySeverity::High,
            OxideError::Lifecycle { .. } => SecuritySeverity::Medium,
            OxideError::Configuration { .. } | OxideError::Io { .. } => SecuritySeverity::Medium,
            _ => SecuritySeverity::Low,
        }
    }
    
    async fn start_error_analysis_task(&self) {
        let error_events = Arc::clone(&self.error_events);
        let trend_analyzer = Arc::clone(&self.trend_analyzer);
        
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(60)); // Analyze every minute
            
            loop {
                interval.tick().await;
                
                // Collect recent events for analysis
                let cutoff = SystemTime::now() - Duration::from_secs(300); // Last 5 minutes
                let mut recent_events = Vec::new();
                
                for entry in error_events.iter() {
                    for event in entry.value().iter() {
                        if event.timestamp > cutoff {
                            recent_events.push(event.clone());
                        }
                    }
                }
                
                // Perform trend analysis
                trend_analyzer.analyze_patterns(&recent_events).await;
            }
        });
    }
    
    async fn start_alerting_task(&self) {
        let alert_state = Arc::clone(&self.alert_state);
        let config = self.config.clone();
        
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(30)); // Check every 30 seconds
            
            loop {
                interval.tick().await;
                
                // Clean up old alerts
                let mut state = alert_state.lock().unwrap();
                let cutoff = SystemTime::now() - Duration::from_secs(3600); // 1 hour
                
                let to_remove: Vec<String> = state.active_alerts
                    .iter()
                    .filter(|(_, alert)| alert.timestamp < cutoff && alert.resolved)
                    .map(|(id, _)| id.clone())
                    .collect();
                
                for id in to_remove {
                    state.active_alerts.remove(&id);
                }
                
                // Reset hourly counter
                state.alerts_sent_count = 0;
            }
        });
    }
    
    async fn start_cleanup_task(&self) {
        let error_events = Arc::clone(&self.error_events);
        
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(3600)); // Clean up every hour
            
            loop {
                interval.tick().await;
                
                let cutoff = SystemTime::now() - Duration::from_secs(24 * 3600); // 24 hours
                
                for mut entry in error_events.iter_mut() {
                    let events = entry.value_mut();
                    
                    while let Some(event) = events.front() {
                        if event.timestamp < cutoff {
                            events.pop_front();
                        } else {
                            break;
                        }
                    }
                }
            }
        });
    }
}

/// Error trend analysis
#[derive(Debug)]
pub struct ErrorTrendAnalyzer {
    // Add analysis state here
}

impl ErrorTrendAnalyzer {
    pub fn new() -> Self {
        Self {}
    }
    
    pub async fn analyze_trends(&self, events: &[ErrorEvent], duration: Duration) -> ErrorTrends {
        // Implementation for trend analysis
        ErrorTrends {
            total_events: events.len(),
            trend_direction: TrendDirection::Stable,
            error_rate: events.len() as f64 / duration.as_secs() * 60.0,
            peak_error_time: None,
            patterns: Vec::new(),
        }
    }
    
    pub async fn analyze_patterns(&self, events: &[ErrorEvent]) {
        // Analyze error patterns and correlations
        debug!("Analyzing {} error events for patterns", events.len());
    }
}

/// Error trends report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorTrends {
    pub total_events: usize,
    pub trend_direction: TrendDirection,
    pub error_rate: f64, // errors per minute
    pub peak_error_time: Option<SystemTime>,
    pub patterns: Vec<ErrorPattern>,
}

/// Error pattern identified in analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPattern {
    pub pattern_type: String,
    pub description: String,
    pub frequency: usize,
    pub components: Vec<String>,
}

/// External integrations for alerting
#[derive(Debug)]
pub struct ExternalIntegrations {
    // Add external integration state here
}

impl ExternalIntegrations {
    pub fn new() -> Self {
        Self {}
    }
    
    pub async fn send_alert(&self, alert: &Alert) {
        // Send alert to external systems (webhooks, email, etc.)
        debug!("Sending alert to external systems: {}", alert.title);
    }
}

impl ErrorStats {
    pub fn new() -> Self {
        Self {
            total_errors: 0,
            errors_by_category: HashMap::new(),
            errors_by_component: HashMap::new(),
            errors_by_severity: HashMap::new(),
            recent_error_rate: 0.0,
            trend_direction: TrendDirection::Stable,
            uptime: Duration::from_secs(0),
            last_error_time: None,
            most_frequent_error: None,
        }
    }
}

impl AlertState {
    pub fn new() -> Self {
        Self {
            last_alert_time: None,
            alerts_sent_count: 0,
            active_alerts: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    
    #[tokio::test]
    async fn test_error_monitoring_system_creation() {
        let config = ErrorMonitoringConfig::default();
        let alert_config = AlertConfig::default();
        let system = ErrorMonitoringSystem::new(config, alert_config);
        
        assert_eq!(system.get_active_alerts().len(), 0);
    }
    
    #[tokio::test]
    async fn test_error_recording() {
        let config = ErrorMonitoringConfig::default();
        let alert_config = AlertConfig::default();
        let system = ErrorMonitoringSystem::new(config, alert_config);
        
        let error = OxideError::validation("Test validation error");
        let context = helpers::create_validation_error_context(
            "test-component".to_string(),
            "test-validation".to_string(),
            None,
        );
        
        system.record_error(error, Some(context), Duration::from_millis(100)).await;
        
        let stats = system.get_error_stats();
        assert_eq!(stats.total_errors, 1);
        assert_eq!(stats.errors_by_category.get("operation").copied().unwrap_or(0), 1);
    }
    
    #[tokio::test]
    async fn test_error_rate_alerting() {
        let mut config = ErrorMonitoringConfig::default();
        config.error_rate_threshold = 1.0; // Very low threshold
        let alert_config = AlertConfig::default();
        let system = ErrorMonitoringSystem::new(config, alert_config);
        
        // Record multiple errors quickly
        for i in 0..5 {
            let error = OxideError::validation(format!("Test error {}", i));
            let context = helpers::create_validation_error_context(
                "test-component".to_string(),
                format!("test-validation-{}", i),
                None,
            );
            
            system.record_error(error, Some(context), Duration::from_millis(10)).await;
        }
        
        let alerts = system.get_active_alerts();
        assert!(!alerts.is_empty());
        
        // Should have error rate alert
        let error_rate_alerts: Vec<_> = alerts.into_iter()
            .filter(|alert| matches!(alert.alert_type, AlertType::ErrorRateExceeded))
            .collect();
        
        assert!(!error_rate_alerts.is_empty());
    }
}