//! Oxide Component System - Debug and Diagnostic Tools
//! 
//! This module provides comprehensive debugging, diagnostic, error replay,
//! and analysis tools for troubleshooting component system issues.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::io::{AsyncWriteExt, AsyncReadExt};
use tracing::{debug, error, info, warn};
use serde::{Deserialize, Serialize};

use super::{OxideError, ErrorContext, ErrorCorrelationId};
use super::monitoring::{ErrorEvent, ErrorStats, ErrorTrends, Alert};
use super::context::helpers;

/// Configuration for debug and diagnostic tools
#[derive(Debug, Clone)]
pub struct DebugConfig {
    /// Enable error replay functionality
    pub enable_error_replay: bool,
    /// Enable error export for external monitoring
    pub enable_error_export: bool,
    /// Maximum number of errors to keep for analysis
    pub max_error_history: usize,
    /// Enable correlation analysis
    pub enable_correlation_analysis: bool,
    /// Debug output directory
    pub debug_output_dir: String,
    /// Enable automatic error snapshots
    pub enable_auto_snapshots: bool,
    /// Snapshot interval
    pub snapshot_interval: Duration,
}

impl Default for DebugConfig {
    fn default() -> Self {
        Self {
            enable_error_replay: true,
            enable_error_export: true,
            max_error_history: 10000,
            enable_correlation_analysis: true,
            debug_output_dir: "oxide-debug".to_string(),
            enable_auto_snapshots: true,
            snapshot_interval: Duration::from_secs(300), // 5 minutes
        }
    }
}

/// Error snapshot for debugging
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorSnapshot {
    pub timestamp: SystemTime,
    pub correlation_id: ErrorCorrelationId,
    pub component_id: String,
    pub operation: String,
    pub error_details: ErrorDetails,
    pub system_state: SystemStateSnapshot,
    pub performance_metrics: Option<PerformanceSnapshot>,
    pub trace_context: TraceContext,
}

/// Detailed error information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDetails {
    pub error_type: String,
    pub error_message: String,
    pub error_category: String,
    pub severity: String,
    pub stack_trace: Option<String>,
    pub source_location: Option<String>,
    pub additional_context: HashMap<String, String>,
}

/// System state at time of error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStateSnapshot {
    pub active_components: Vec<String>,
    pub memory_usage_mb: Option<f64>,
    pub cpu_usage_percent: Option<f64>,
    pub system_load: Option<f64>,
    pub uptime: Duration,
    pub registry_state: RegistryState,
}

/// Registry state snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryState {
    pub total_components: usize,
    pub active_components: usize,
    pub registered_types: Vec<String>,
    pub dependency_graph: HashMap<String, Vec<String>>,
}

/// Performance snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceSnapshot {
    pub component_performance: HashMap<String, ComponentPerformance>,
    pub overall_metrics: OverallMetrics,
}

/// Component performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentPerformance {
    pub execution_time_ms: f64,
    pub memory_usage_mb: f64,
    pub success_rate: f64,
    pub error_count: usize,
}

/// Overall system performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverallMetrics {
    pub total_requests_per_minute: f64,
    pub average_response_time_ms: f64,
    pub error_rate_percent: f64,
    pub throughput_per_second: f64,
}

/// Trace context for debugging
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceContext {
    pub trace_id: String,
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub trace_flags: u8,
}

/// Error correlation analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationAnalysis {
    pub correlation_groups: Vec<CorrelationGroup>,
    pub common_patterns: Vec<ErrorPattern>,
    pub chain_analysis: Vec<ErrorChain>,
    pub time_correlations: Vec<TimeCorrelation>,
}

/// Group of correlated errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationGroup {
    pub group_id: String,
    pub correlation_reason: String,
    pub error_count: usize,
    pub involved_components: Vec<String>,
    pub time_span: Duration,
    pub severity_distribution: HashMap<String, usize>,
}

/// Error pattern identified in analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPattern {
    pub pattern_id: String,
    pub pattern_type: String,
    pub frequency: usize,
    pub affected_components: Vec<String>,
    pub typical_context: HashMap<String, String>,
    pub suggested_fixes: Vec<String>,
}

/// Chain of related errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorChain {
    pub chain_id: String,
    pub start_time: SystemTime,
    pub end_time: Option<SystemTime>,
    pub errors_in_chain: Vec<String>, // correlation IDs
    pub chain_length: usize,
    pub chain_type: ChainType,
}

/// Types of error chains
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChainType {
    Cascading,    // Errors that trigger other errors
    Parallel,     // Errors occurring simultaneously
    Sequential,   // Errors occurring in sequence
    Retry,        // Retry-induced error chains
}

/// Time-based error correlations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeCorrelation {
    pub correlation_time: SystemTime,
    pub window_duration: Duration,
    pub correlated_errors: Vec<String>,
    pub correlation_strength: f64, // 0.0 to 1.0
}

/// Debug and diagnostic system
#[derive(Debug)]
pub struct DiagnosticSystem {
    config: DebugConfig,
    error_snapshots: Arc<dashmap::DashMap<String, ErrorSnapshot>>, // correlation_id -> snapshot
    replay_controller: Arc<std::sync::Mutex<ErrorReplayController>>,
    export_manager: Arc<ErrorExportManager>,
    correlation_analyzer: Arc<CorrelationAnalyzer>,
}

impl DiagnosticSystem {
    /// Create a new diagnostic system
    pub fn new(config: DebugConfig) -> Self {
        // Create debug output directory
        if let Err(e) = fs::create_dir_all(&config.debug_output_dir) {
            warn!("Failed to create debug output directory: {}", e);
        }
        
        Self {
            config,
            error_snapshots: Arc::new(dashmap::DashMap::new()),
            replay_controller: Arc::new(std::sync::Mutex::new(ErrorReplayController::new())),
            export_manager: Arc::new(ErrorExportManager::new(config.clone())),
            correlation_analyzer: Arc::new(CorrelationAnalyzer::new()),
        }
    }
    
    /// Capture error snapshot for debugging
    pub async fn capture_error_snapshot(
        &self,
        error: &OxideError,
        context: &ErrorContext,
        system_state: SystemStateSnapshot,
        performance_metrics: Option<PerformanceSnapshot>,
    ) -> Result<String, OxideError> {
        let correlation_id = context.correlation_id.clone();
        let snapshot_id = format!("snapshot_{}_{}", 
            correlation_id.as_str(), 
            SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs()
        );
        
        let snapshot = ErrorSnapshot {
            timestamp: SystemTime::now(),
            correlation_id: correlation_id.clone(),
            component_id: context.component_id.clone(),
            operation: context.operation.clone(),
            error_details: ErrorDetails {
                error_type: format!("{:?}", std::mem::discriminant(error)),
                error_message: error.to_string(),
                error_category: error.category().to_string(),
                severity: format!("{:?}", error.severity_level()),
                stack_trace: self.capture_stack_trace(),
                source_location: self.capture_source_location(),
                additional_context: context.additional_fields.clone(),
            },
            system_state,
            performance_metrics,
            trace_context: TraceContext {
                trace_id: context.trace_id.clone(),
                span_id: context.span_id.clone(),
                parent_span_id: context.parent_correlation_id.as_ref().map(|id| id.as_str().to_string()),
                trace_flags: 0,
            },
        };
        
        // Store snapshot
        self.error_snapshots.insert(snapshot_id.clone(), snapshot);
        
        // Clean up old snapshots if needed
        self.cleanup_old_snapshots().await;
        
        debug!("Captured error snapshot: {}", snapshot_id);
        Ok(snapshot_id)
    }
    
    /// Replay an error for debugging
    pub async fn replay_error(
        &self,
        correlation_id: &ErrorCorrelationId,
        replay_options: ReplayOptions,
    ) -> Result<ReplayResult, OxideError> {
        let replay_controller = self.replay_controller.lock().unwrap();
        
        // Find the error snapshot
        let snapshot = self.find_snapshot_by_correlation_id(correlation_id)
            .ok_or_else(|| OxideError::configuration(format!("No snapshot found for correlation ID: {}", correlation_id.as_str())))?;
        
        debug!("Replaying error with correlation ID: {}", correlation_id.as_str());
        
        // Execute replay
        let replay_result = replay_controller.replay_error(&snapshot, replay_options).await?;
        
        // Log replay results
        info!("Error replay completed: {} -> {}", correlation_id.as_str(), replay_result.success);
        
        Ok(replay_result)
    }
    
    /// Export errors for external monitoring
    pub async fn export_errors(
        &self,
        format: ExportFormat,
        time_range: TimeRange,
        output_path: &str,
    ) -> Result<ExportResult, OxideError> {
        let export_manager = self.export_manager.clone();
        
        // Collect errors in time range
        let errors = self.collect_errors_in_range(time_range).await;
        
        // Export in specified format
        let result = export_manager.export_errors(errors, format, output_path).await?;
        
        debug!("Exported {} errors to {}", result.error_count, output_path);
        Ok(result)
    }
    
    /// Perform correlation analysis
    pub async fn analyze_error_correlations(&self) -> Result<CorrelationAnalysis, OxideError> {
        if !self.config.enable_correlation_analysis {
            return Err(OxideError::configuration("Correlation analysis is disabled".to_string()));
        }
        
        let correlation_analyzer = self.correlation_analyzer.clone();
        
        // Collect all error snapshots
        let snapshots = self.get_all_snapshots().await;
        
        // Perform analysis
        let analysis = correlation_analyzer.analyze_correlations(snapshots).await?;
        
        debug!("Correlation analysis completed: {} groups, {} patterns", 
            analysis.correlation_groups.len(), 
            analysis.common_patterns.len()
        );
        
        Ok(analysis)
    }
    
    /// Generate debug report
    pub async fn generate_debug_report(&self, report_type: ReportType) -> Result<String, OxideError> {
        let report_id = format!("debug_report_{}", 
            SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs()
        );
        
        let report_path = format!("{}/{}", self.config.debug_output_dir, report_id);
        
        let report = match report_type {
            ReportType::Summary => self.generate_summary_report().await?,
            ReportType::Detailed => self.generate_detailed_report().await?,
            ReportType::Correlation => self.generate_correlation_report().await?,
            ReportType::Performance => self.generate_performance_report().await?,
        };
        
        // Write report to file
        let mut file = tokio::fs::File::create(&report_path).await?;
        file.write_all(report.as_bytes()).await?;
        
        info!("Generated debug report: {}", report_path);
        Ok(report_path)
    }
    
    /// Get error history for a component
    pub async fn get_component_error_history(
        &self,
        component_id: &str,
        limit: usize,
    ) -> Vec<ErrorSnapshot> {
        self.error_snapshots.iter()
            .filter(|entry| entry.value().component_id == component_id)
            .take(limit)
            .map(|entry| entry.value().clone())
            .collect()
    }
    
    /// Search errors by criteria
    pub async fn search_errors(&self, criteria: SearchCriteria) -> Vec<ErrorSnapshot> {
        self.error_snapshots.iter()
            .filter(|entry| Self::matches_criteria(entry.value(), &criteria))
            .map(|entry| entry.value().clone())
            .collect()
    }
    
    /// Internal helper methods
    
    fn capture_stack_trace(&self) -> Option<String> {
        // Capture current stack trace
        let stack_trace = std::backtrace::Backtrace::capture();
        Some(format!("{:?}", stack_trace))
    }
    
    fn capture_source_location(&self) -> Option<String> {
        // This would capture the source location where the error occurred
        // For now, return a placeholder
        Some("unknown:0:0".to_string())
    }
    
    fn find_snapshot_by_correlation_id(&self, correlation_id: &ErrorCorrelationId) -> Option<ErrorSnapshot> {
        self.error_snapshots.iter()
            .find(|entry| entry.value().correlation_id == *correlation_id)
            .map(|entry| entry.value().clone())
    }
    
    async fn cleanup_old_snapshots(&self) {
        if self.error_snapshots.len() > self.config.max_error_history {
            let to_remove = self.error_snapshots.len() - self.config.max_error_history;
            
            let mut keys_to_remove = Vec::new();
            for entry in self.error_snapshots.iter().take(to_remove) {
                keys_to_remove.push(entry.key().clone());
            }
            
            for key in keys_to_remove {
                self.error_snapshots.remove(&key);
            }
            
            debug!("Cleaned up {} old error snapshots", to_remove);
        }
    }
    
    async fn collect_errors_in_range(&self, time_range: TimeRange) -> Vec<ErrorSnapshot> {
        self.error_snapshots.iter()
            .filter(|entry| {
                let timestamp = entry.value().timestamp;
                timestamp >= time_range.start && timestamp <= time_range.end
            })
            .map(|entry| entry.value().clone())
            .collect()
    }
    
    fn matches_criteria(snapshot: &ErrorSnapshot, criteria: &SearchCriteria) -> bool {
        // Implement matching logic based on criteria
        if let Some(ref component_id) = criteria.component_id {
            if snapshot.component_id != *component_id {
                return false;
            }
        }
        
        if let Some(ref error_type) = criteria.error_type {
            if snapshot.error_details.error_type != *error_type {
                return false;
            }
        }
        
        if let Some(ref category) = criteria.error_category {
        }
        
_category {
            if snapshot.error_details.error_category != *category {
                return false;
            }
        }
        
        if let Some(time_range) = &criteria.time_range {
            if snapshot.timestamp < time_range.start || snapshot.timestamp > time_range.end {
                return false;
            }
        }
        
        true
    }
    
    async fn generate_summary_report(&self) -> Result<String, OxideError> {
        let stats = self.calculate_summary_stats().await;
        let report = format!(
            "=== Oxide Component System Debug Summary ===\n\
             Generated: {:?}\n\
             Total Snapshots: {}\n\
             Active Components: {}\n\
             Recent Error Rate: {:.2}/min\n\
             Most Common Error: {}\n\
             System Uptime: {:?}\n",
            SystemTime::now(),
            stats.total_snapshots,
            stats.active_components,
            stats.recent_error_rate,
            stats.most_common_error,
            stats.system_uptime
        );
        Ok(report)
    }
    
    async fn generate_detailed_report(&self) -> Result<String, OxideError> {
        let mut report = String::new();
        report.push_str("=== Oxide Component System Detailed Debug Report ===\n\n");
        
        // Add component summaries
        for entry in self.error_snapshots.iter() {
            let snapshot = entry.value();
            report.push_str(&format!(
                "Component: {}\n\
                 Operation: {}\n\
                 Error: {}\n\
                 Time: {:?}\n\
                 Context: {:?}\n\n",
                snapshot.component_id,
                snapshot.operation,
                snapshot.error_details.error_message,
                snapshot.timestamp,
                snapshot.error_details.additional_context
            ));
        }
        
        Ok(report)
    }
    
    async fn generate_correlation_report(&self) -> Result<String, OxideError> {
        let analysis = self.analyze_error_correlations().await?;
        let mut report = String::new();
        report.push_str("=== Error Correlation Analysis ===\n\n");
        
        report.push_str(&format!(
            "Correlation Groups: {}\n\
             Common Patterns: {}\n\
             Error Chains: {}\n\n",
            analysis.correlation_groups.len(),
            analysis.common_patterns.len(),
            analysis.chain_analysis.len()
        ));
        
        // Add detailed correlation information
        for group in &analysis.correlation_groups {
            report.push_str(&format!(
                "Group {}: {} errors across {} components\n",
                group.group_id, group.error_count, group.involved_components.len()
            ));
        }
        
        Ok(report)
    }
    
    async fn generate_performance_report(&self) -> Result<String, OxideError> {
        let mut report = String::new();
        report.push_str("=== Performance Impact Analysis ===\n\n");
        
        for entry in self.error_snapshots.iter() {
            let snapshot = entry.value();
            if let Some(ref metrics) = snapshot.performance_metrics {
                report.push_str(&format!(
                    "Component: {}\n\
                     Execution Time: {:.2}ms\n\
                     Memory Usage: {:.2}MB\n\
                     Error Rate: {:.2}%\n\n",
                    snapshot.component_id,
                    metrics.overall_metrics.average_response_time_ms,
                    snapshot.system_state.memory_usage_mb.unwrap_or(0.0),
                    metrics.overall_metrics.error_rate_percent
                ));
            }
        }
        
        Ok(report)
    }
    
    async fn calculate_summary_stats(&self) -> SummaryStats {
        let total_snapshots = self.error_snapshots.len();
        let active_components = self.error_snapshots.iter()
            .map(|entry| &entry.value().component_id)
            .collect::<std::collections::HashSet<_>>()
            .len();
        
        SummaryStats {
            total_snapshots,
            active_components,
            recent_error_rate: 0.0, // Calculate based on recent snapshots
            most_common_error: "Unknown".to_string(),
            system_uptime: Duration::from_secs(0),
        }
    }
    
    async fn get_all_snapshots(&self) -> Vec<ErrorSnapshot> {
        self.error_snapshots.iter()
            .map(|entry| entry.value().clone())
            .collect()
    }
}

/// Error replay controller
#[derive(Debug)]
pub struct ErrorReplayController {
    replay_count: std::sync::atomic::AtomicUsize,
}

impl ErrorReplayController {
    pub fn new() -> Self {
        Self {
            replay_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }
    
    pub async fn replay_error(
        &self,
        snapshot: &ErrorSnapshot,
        options: ReplayOptions,
    ) -> Result<ReplayResult, OxideError> {
        self.replay_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        
        // Simulate error replay
        let success = !options.fail_replay;
        
        Ok(ReplayResult {
            correlation_id: snapshot.correlation_id.clone(),
            replay_time: SystemTime::now(),
            success,
            execution_time: Duration::from_millis(10),
            replay_count: self.replay_count.load(std::sync::atomic::Ordering::SeqCst),
        })
    }
}

/// Error export manager
#[derive(Debug)]
pub struct ErrorExportManager {
    config: DebugConfig,
}

impl ErrorExportManager {
    pub fn new(config: DebugConfig) -> Self {
        Self { config }
    }
    
    pub async fn export_errors(
        &self,
        errors: Vec<ErrorSnapshot>,
        format: ExportFormat,
        output_path: &str,
    ) -> Result<ExportResult, OxideError> {
        match format {
            ExportFormat::Json => self.export_as_json(errors, output_path).await,
            ExportFormat::Csv => self.export_as_csv(errors, output_path).await,
            ExportFormat::Yaml => self.export_as_yaml(errors, output_path).await,
        }
    }
    
    async fn export_as_json(
        &self,
        errors: Vec<ErrorSnapshot>,
        output_path: &str,
    ) -> Result<ExportResult, OxideError> {
        let json_data = serde_json::to_string_pretty(&errors)
            .map_err(|e| OxideError::serialization(format!("Failed to serialize errors: {}", e)))?;
        
        tokio::fs::write(output_path, json_data).await
            .map_err(|e| OxideError::io(format!("Failed to write export file: {}", e)))?;
        
        Ok(ExportResult {
            error_count: errors.len(),
            export_time: SystemTime::now(),
            format: ExportFormat::Json,
            file_path: output_path.to_string(),
        })
    }
    
    async fn export_as_csv(
        &self,
        errors: Vec<ErrorSnapshot>,
        output_path: &str,
    ) -> Result<ExportResult, OxideError> {
        let mut csv_data = String::new();
        csv_data.push_str("timestamp,component_id,operation,error_type,error_message,severity\n");
        
        for error in errors {
            csv_data.push_str(&format!(
                "{},{},{},{},{},{}\n",
                chrono::DateTime::from(error.timestamp).format("%Y-%m-%d %H:%M:%S"),
                error.component_id,
                error.operation,
                error.error_details.error_type,
                error.error_details.error_message.replace(',', ";"), // Escape commas
                error.error_details.severity
            ));
        }
        
        tokio::fs::write(output_path, csv_data).await
            .map_err(|e| OxideError::io(format!("Failed to write export file: {}", e)))?;
        
        Ok(ExportResult {
            error_count: errors.len(),
            export_time: SystemTime::now(),
            format: ExportFormat::Csv,
            file_path: output_path.to_string(),
        })
    }
    
    async fn export_as_yaml(
        &self,
        errors: Vec<ErrorSnapshot>,
        output_path: &str,
    ) -> Result<ExportResult, OxideError> {
        let yaml_data = serde_yaml::to_string(&errors)
            .map_err(|e| OxideError::serialization(format!("Failed to serialize errors: {}", e)))?;
        
        tokio::fs::write(output_path, yaml_data).await
            .map_err(|e| OxideError::io(format!("Failed to write export file: {}", e)))?;
        
        Ok(ExportResult {
            error_count: errors.len(),
            export_time: SystemTime::now(),
            format: ExportFormat::Yaml,
            file_path: output_path.to_string(),
        })
    }
}

/// Correlation analyzer
#[derive(Debug)]
pub struct CorrelationAnalyzer {
    // Add analysis state here
}

impl CorrelationAnalyzer {
    pub fn new() -> Self {
        Self {}
    }
    
    pub async fn analyze_correlations(
        &self,
        snapshots: Vec<ErrorSnapshot>,
    ) -> Result<CorrelationAnalysis, OxideError> {
        // Simple correlation analysis implementation
        let correlation_groups = self.find_correlation_groups(&snapshots).await?;
        let common_patterns = self.identify_common_patterns(&snapshots).await?;
        let chain_analysis = self.analyze_error_chains(&snapshots).await?;
        let time_correlations = self.find_time_correlations(&snapshots).await?;
        
        Ok(CorrelationAnalysis {
            correlation_groups,
            common_patterns,
            chain_analysis,
            time_correlations,
        })
    }
    
    async fn find_correlation_groups(&self, snapshots: &[ErrorSnapshot]) -> Result<Vec<CorrelationGroup>, OxideError> {
        let mut groups = Vec::new();
        
        // Group errors by component and time window
        let mut component_errors: HashMap<String, Vec<&ErrorSnapshot>> = HashMap::new();
        
        for snapshot in snapshots {
            component_errors
                .entry(snapshot.component_id.clone())
                .or_insert_with(Vec::new)
                .push(snapshot);
        }
        
        for (component_id, errors) in component_errors {
            if errors.len() > 1 {
                groups.push(CorrelationGroup {
                    group_id: format!("component_{}", component_id),
                    correlation_reason: format!("Multiple errors in component {}", component_id),
                    error_count: errors.len(),
                    involved_components: vec![component_id],
                    time_span: self.calculate_time_span(errors),
                    severity_distribution: self.calculate_severity_distribution(errors),
                });
            }
        }
        
        Ok(groups)
    }
    
    async fn identify_common_patterns(&self, snapshots: &[ErrorSnapshot]) -> Result<Vec<ErrorPattern>, OxideError> {
        let mut patterns = Vec::new();
        
        // Find common error types
        let mut error_type_counts: HashMap<String, usize> = HashMap::new();
        
        for snapshot in snapshots {
            *error_type_counts
                .entry(snapshot.error_details.error_type.clone())
                .or_insert(0) += 1;
        }
        
        for (error_type, count) in error_type_counts {
            if count > 1 {
                patterns.push(ErrorPattern {
                    pattern_id: format!("pattern_{}", error_type),
                    pattern_type: "repeated_error_type".to_string(),
                    frequency: count,
                    affected_components: self.get_affected_components(snapshots, &error_type),
                    typical_context: HashMap::new(),
                    suggested_fixes: vec!["Review error handling logic".to_string()],
                });
            }
        }
        
        Ok(patterns)
    }
    
    async fn analyze_error_chains(&self, snapshots: &[ErrorSnapshot]) -> Result<Vec<ErrorChain>, OxideError> {
        let mut chains = Vec::new();
        
        // Simple chain detection based on time proximity
        let sorted_snapshots = self.sort_by_timestamp(snapshots);
        
        let mut current_chain = Vec::new();
        let chain_time_threshold = Duration::from_secs(30); // 30 seconds
        
        for snapshot in &sorted_snapshots {
            if current_chain.is_empty() {
                current_chain.push(snapshot.correlation_id.as_str().to_string());
            } else {
                let last_error_time = self.get_error_time(&sorted_snapshots, current_chain.last().unwrap())?;
                let time_diff = snapshot.timestamp.duration_since(last_error_time).unwrap_or_default();
                
                if time_diff <= chain_time_threshold {
                    current_chain.push(snapshot.correlation_id.as_str().to_string());
                } else {
                    if current_chain.len() > 1 {
                        chains.push(self.create_error_chain(&current_chain, &sorted_snapshots)?);
                    }
                    current_chain.clear();
                    current_chain.push(snapshot.correlation_id.as_str().to_string());
                }
            }
        }
        
        // Add the last chain if it has more than one error
        if current_chain.len() > 1 {
            chains.push(self.create_error_chain(&current_chain, &sorted_snapshots)?);
        }
        
        Ok(chains)
    }
    
    async fn find_time_correlations(&self, snapshots: &[ErrorSnapshot]) -> Result<Vec<TimeCorrelation>, OxideError> {
        let mut correlations = Vec::new();
        
        // Look for errors occurring within the same time window
        let correlation_window = Duration::from_secs(5); // 5 seconds
        
        for (i, snapshot) in snapshots.iter().enumerate() {
            let mut correlated_ids = Vec::new();
            
            for (j, other_snapshot) in snapshots.iter().enumerate() {
                if i != j {
                    let time_diff = snapshot.timestamp.duration_since(other_snapshot.timestamp)
                        .unwrap_or_default()
                        .abs();
                    
                    if time_diff <= correlation_window {
                        correlated_ids.push(other_snapshot.correlation_id.as_str().to_string());
                    }
                }
            }
            
            if !correlated_ids.is_empty() {
                correlations.push(TimeCorrelation {
                    correlation_time: snapshot.timestamp,
                    window_duration: correlation_window,
                    correlated_errors: correlated_ids,
                    correlation_strength: self.calculate_correlation_strength(correlated_ids.len(), snapshots.len()),
                });
            }
        }
        
        Ok(correlations)
    }
    
    // Helper methods for analysis
    
    fn calculate_time_span(&self, errors: &[&ErrorSnapshot]) -> Duration {
        if errors.len() < 2 {
            return Duration::from_secs(0);
        }
        
        let times: Vec<_> = errors.iter().map(|e| e.timestamp).collect();
        let min_time = times.iter().min().copied().unwrap_or(SystemTime::UNIX_EPOCH);
        let max_time = times.iter().max().copied().unwrap_or(SystemTime::UNIX_EPOCH);
        
        max_time.duration_since(min_time).unwrap_or_default()
    }
    
    fn calculate_severity_distribution(&self, errors: &[&ErrorSnapshot]) -> HashMap<String, usize> {
        let mut distribution = HashMap::new();
        
        for error in errors {
            *distribution
                .entry(error.error_details.severity.clone())
                .or_insert(0) += 1;
        }
        
        distribution
    }
    
    fn get_affected_components(&self, snapshots: &[ErrorSnapshot], error_type: &str) -> Vec<String> {
        snapshots.iter()
            .filter(|s| s.error_details.error_type == error_type)
            .map(|s| s.component_id.clone())
            .collect()
    }
    
    fn sort_by_timestamp(&self, snapshots: &[ErrorSnapshot]) -> Vec<&ErrorSnapshot> {
        let mut sorted = snapshots.to_vec();
        sorted.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        sorted
    }
    
    fn get_error_time(&self, snapshots: &[ErrorSnapshot], correlation_id: &str) -> Result<SystemTime, OxideError> {
        snapshots.iter()
            .find(|s| s.correlation_id.as_str() == correlation_id)
            .map(|s| s.timestamp)
            .ok_or_else(|| OxideError::configuration(format!("Error not found: {}", correlation_id)))
    }
    
    fn create_error_chain(&self, correlation_ids: &[String], snapshots: &[&ErrorSnapshot]) -> Result<ErrorChain, OxideError> {
        let chain_errors = correlation_ids
            .iter()
            .map(|id| self.find_snapshot_by_correlation_id(snapshots, id))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| OxideError::configuration("Invalid correlation ID in chain".to_string()))?;
        
        let start_time = chain_errors.iter().map(|s| s.timestamp).min().unwrap_or(SystemTime::UNIX_EPOCH);
        let end_time = chain_errors.iter().map(|s| s.timestamp).max().unwrap_or(SystemTime::UNIX_EPOCH);
        
        Ok(ErrorChain {
            chain_id: format!("chain_{}", start_time.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs()),
            start_time,
            end_time: Some(end_time),
            errors_in_chain: correlation_ids.to_vec(),
            chain_length: correlation_ids.len(),
            chain_type: ChainType::Sequential,
        })
    }
    
    fn find_snapshot_by_correlation_id(&self, snapshots: &[ErrorSnapshot], correlation_id: &str) -> Option<&ErrorSnapshot> {
        snapshots.iter().find(|s| s.correlation_id.as_str() == correlation_id)
    }
    
    fn calculate_correlation_strength(&self, correlated_count: usize, total_count: usize) -> f64 {
        if total_count == 0 {
            0.0
        } else {
            correlated_count as f64 / total_count as f64
        }
    }
}

// Supporting types and enums

#[derive(Debug, Clone)]
pub struct ReplayOptions {
    pub fail_replay: bool,
    pub record_replay: bool,
    pub max_replay_time: Duration,
}

impl Default for ReplayOptions {
    fn default() -> Self {
        Self {
            fail_replay: false,
            record_replay: true,
            max_replay_time: Duration::from_secs(30),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReplayResult {
    pub correlation_id: ErrorCorrelationId,
    pub replay_time: SystemTime,
    pub success: bool,
    pub execution_time: Duration,
    pub replay_count: usize,
}

#[derive(Debug, Clone)]
pub struct ExportResult {
    pub error_count: usize,
    pub export_time: SystemTime,
    pub format: ExportFormat,
    pub file_path: String,
}

#[derive(Debug, Clone)]
pub enum ExportFormat {
    Json,
    Csv,
    Yaml,
}

#[derive(Debug, Clone)]
pub struct TimeRange {
    pub start: SystemTime,
    pub end: SystemTime,
}

#[derive(Debug, Clone)]
pub struct SearchCriteria {
    pub component_id: Option<String>,
    pub error_type: Option<String>,
    pub error_category: Option<String>,
    pub time_range: Option<TimeRange>,
}

#[derive(Debug, Clone)]
pub enum ReportType {
    Summary,
    Detailed,
    Correlation,
    Performance,
}

#[derive(Debug, Clone)]
struct SummaryStats {
    total_snapshots: usize,
    active_components: usize,
    recent_error_rate: f64,
    most_common_error: String,
    system_uptime: Duration,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_diagnostic_system_creation() {
        let config = DebugConfig::default();
        let system = DiagnosticSystem::new(config);
        
        assert_eq!(system.error_snapshots.len(), 0);
    }
    
    #[tokio::test]
    async fn test_error_snapshot_capture() {
        let config = DebugConfig::default();
        let system = DiagnosticSystem::new(config);
        
        let error = OxideError::validation("Test error");
        let context = ErrorContext::new("test-component".to_string(), "test-operation".to_string());
        let system_state = SystemStateSnapshot {
            active_components: vec!["test-component".to_string()],
            memory_usage_mb: Some(100.0),
            cpu_usage_percent: Some(25.0),
            system_load: Some(0.5),
            uptime: Duration::from_secs(3600),
            registry_state: RegistryState {
                total_components: 1,
                active_components: 1,
                registered_types: vec!["test".to_string()],
                dependency_graph: HashMap::new(),
            },
        };
        
        let snapshot_id = system.capture_error_snapshot(&error, &context, system_state, None).await.unwrap();
        
        assert!(!snapshot_id.is_empty());
        assert_eq!(system.error_snapshots.len(), 1);
    }
    
    #[tokio::test]
    async fn test_error_export() {
        let mut config = DebugConfig::default();
        config.debug_output_dir = tempfile::tempdir().unwrap().path().to_str().unwrap().to_string();
        let system = DiagnosticSystem::new(config);
        
        let time_range = TimeRange {
            start: SystemTime::now() - Duration::from_secs(3600),
            end: SystemTime::now(),
        };
        
        let result = system.export_errors(ExportFormat::Json, time_range, "test_export.json").await.unwrap();
        
        assert_eq!(result.error_count, 0);
        assert_eq!(result.format, ExportFormat::Json);
    }
}