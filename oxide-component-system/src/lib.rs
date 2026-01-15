//! Oxide Component System - Main Library
//! 
//! A comprehensive component system with error handling, registry, lifecycle management,
//! serialization, security, and performance monitoring.

#![warn(missing_docs)]
#![warn(unused_imports)]
#![warn(unused_variables)]

use std::sync::{Arc, Mutex};
use tracing::{info, instrument};

// Core modules
pub mod error;
pub mod core;
pub mod registry;
pub mod lifecycle;
pub mod serialization;
pub mod security;
pub mod performance;
pub mod config;

// Re-export all important types
pub use error::*;
pub use core::*;
pub use registry::*;
pub use lifecycle::*;
pub use serialization::*;
pub use security::*;
pub use performance::*;
pub use config::*;

/// System statistics and metrics
#[derive(Debug, Default)]
pub struct SystemStats {
    pub component_count: usize,
    pub registry_size: usize,
    pub performance_metrics: PerformanceStats,
    pub security_stats: SecurityStats,
}

/// Enhanced performance statistics
#[derive(Debug, Default)]
pub struct PerformanceStats {
    pub avg_response_time_ms: f64,
    pub total_operations: u64,
    pub active_components: usize,
    pub performance_score: f64,
    pub active_alerts: usize,
    pub monitored_components: usize,
    pub uptime_seconds: u64,
}

#[derive(Debug, Default)]
pub struct SecurityStats {
    pub violations_detected: u32,
    pub capabilities_checked: u64,
    pub isolation_violations: u32,
}

/// Health status for the system
#[derive(Debug, Clone)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Critical,
}

/// System health summary
#[derive(Debug, Clone)]
pub struct SystemHealth {
    pub score: f64,
    pub status: HealthStatus,
    pub component_count: usize,
    pub active_components: usize,
}

// Main OxideComponentSystem struct
#[derive(Debug)]
pub struct OxideComponentSystem {
    registry: crate::registry::Registry,
    lifecycle_manager: crate::lifecycle::LifecycleManager,
    performance_system: Arc<Mutex<Option<crate::performance::UnifiedPerformanceSystem>>>,
    security_manager: crate::security::SecurityManager,
    config_manager: crate::config::ConfigManager,
    system_start_time: std::time::Instant,
}

impl OxideComponentSystem {
    /// Create a new component system instance with default configuration
    pub async fn new() -> crate::error::OxideResult<Self> {
        let config = crate::performance::PerformanceSystemConfig::default();
        Self::new_with_config(config).await
    }
    
    /// Create a new component system instance with custom performance configuration
    pub async fn new_with_config(performance_config: crate::performance::PerformanceSystemConfig) -> crate::error::OxideResult<Self> {
        let registry = crate::registry::Registry::new();
        let lifecycle_manager = crate::lifecycle::LifecycleManager::new();
        let performance_system = Arc::new(Mutex::new(Some(crate::performance::UnifiedPerformanceSystem::new(performance_config))));
        let security_manager = crate::security::SecurityManager::new();
        let config_manager = crate::config::ConfigManager::new();
        
        Ok(Self {
            registry,
            lifecycle_manager,
            performance_system,
            security_manager,
            config_manager,
            system_start_time: std::time::Instant::now(),
        })
    }
    
    /// Initialize the component system with configuration
    pub async fn initialize(&mut self, config: &serde_yaml::Value) -> crate::error::OxideResult<()> {
        self.config_manager.validate_config(config)?;
        
        // Start the performance monitoring system
        if let Some(perf_system) = &mut *self.performance_system.lock().await {
            perf_system.start().await?;
        }
        
        info!("Oxide Component System initialized with performance monitoring");
        Ok(())
    }
    
    /// Get system statistics
    pub async fn get_stats(&self) -> crate::error::OxideResult<SystemStats> {
        let performance_metrics = if let Some(perf_system) = &*self.performance_system.lock().await {
            if let Ok(summary) = perf_system.get_performance_summary().await {
                PerformanceStats {
                    avg_response_time_ms: 0.0, // Would be calculated from actual metrics
                    total_operations: summary.total_metrics as u64,
                    active_components: summary.total_components,
                    performance_score: summary.performance_score,
                    active_alerts: summary.active_alerts as usize,
                    monitored_components: summary.total_components,
                    uptime_seconds: self.system_start_time.elapsed().as_secs(),
                }
            } else {
                PerformanceStats::default()
            }
        } else {
            PerformanceStats::default()
        };
        
        Ok(SystemStats {
            component_count: self.registry.get_component_count(),
            registry_size: self.registry.get_registry_size(),
            performance_metrics,
            security_stats: self.security_manager.get_stats(),
        })
    }
    
    /// Get system health
    pub async fn get_health(&self) -> crate::error::OxideResult<SystemHealth> {
        let stats = self.get_stats().await?;
        let perf_score = stats.performance_metrics.performance_score;
        let security_score = 100.0 - (stats.security_stats.violations_detected as f64 * 10.0);
        
        // Combine performance and security scores
        let combined_score = (perf_score + security_score) / 2.0;
        
        let status = if combined_score >= 90.0 {
            HealthStatus::Healthy
        } else if combined_score >= 70.0 {
            HealthStatus::Degraded
        } else if combined_score >= 50.0 {
            HealthStatus::Unhealthy
        } else {
            HealthStatus::Critical
        };
        
        Ok(SystemHealth {
            score: combined_score.max(0.0),
            status,
            component_count: stats.component_count,
            active_components: stats.performance_metrics.active_components,
        })
    }
    
    /// Shutdown the component system gracefully
    pub async fn shutdown(mut self) -> crate::error::OxideResult<()> {
        info!("Shutting down Oxide Component System");
        
        // Stop performance monitoring
        if let Some(perf_system) = &mut *self.performance_system.lock().await {
            perf_system.stop().await?;
        }
        
        // Shutdown lifecycle manager
        self.lifecycle_manager.shutdown().await?;
        
        info!("Oxide Component System shutdown complete");
        Ok(())
    }
    
    /// Get access to the component registry
    pub fn registry(&self) -> &crate::registry::Registry {
        &self.registry
    }
    
    /// Get access to the lifecycle manager
    pub fn lifecycle_manager(&self) -> &crate::lifecycle::LifecycleManager {
        &self.lifecycle_manager
    }
    
    /// Get access to the performance monitor (for advanced usage)
    pub async fn performance_monitor(&self) -> crate::error::OxideResult<Arc<crate::performance::PerformanceMonitor>> {
        if let Some(perf_system) = &*self.performance_system.lock().await {
            Ok(perf_system.monitor().clone())
        } else {
            Err(crate::error::OxideError::configuration("Performance system not initialized".to_string()))
        }
    }
    
    /// Get access to the unified performance system (for advanced usage)
    pub async fn performance_system(&self) -> crate::error::OxideResult<Arc<crate::performance::UnifiedPerformanceSystem>> {
        if let Some(perf_system) = &*self.performance_system.lock().await {
            Ok(perf_system.monitor().clone())
        } else {
            Err(crate::error::OxideError::configuration("Performance system not initialized".to_string()))
        }
    }
    
    /// Generate comprehensive performance report
    pub async fn generate_performance_report(&self) -> crate::error::OxideResult<crate::performance::SystemPerformanceReport> {
        if let Some(perf_system) = &*self.performance_system.lock().await {
            perf_system.generate_system_report().await
        } else {
            Err(crate::error::OxideError::configuration("Performance system not initialized".to_string()))
        }
    }
    
    /// Run performance benchmarks for all components
    pub async fn run_benchmarks(&self, components: &[(std::sync::Arc<dyn crate::core::component::Component>, crate::core::component::ComponentContext)]) -> crate::error::OxideResult<Vec<crate::performance::BenchmarkResult>> {
        if let Some(perf_system) = &mut *self.performance_system.lock().await {
            perf_system.run_all_benchmarks(components).await
        } else {
            Err(crate::error::OxideError::configuration("Performance system not initialized".to_string()))
        }
    }
    
    /// Check for performance regressions
    pub async fn check_performance_regressions(&self) -> crate::error::OxideResult<Vec<crate::performance::RegressionAnalysis>> {
        if let Some(perf_system) = &*self.performance_system.lock().await {
            perf_system.check_regressions().await
        } else {
            Err(crate::error::OxideError::configuration("Performance system not initialized".to_string()))
        }
    }
    
    /// Get access to the security manager
    pub fn security_manager(&self) -> &crate::security::SecurityManager {
        &self.security_manager
    }
    
    /// Get access to the configuration manager
    pub fn config_manager(&self) -> &crate::config::ConfigManager {
        &self.config_manager
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_system_creation() {
        let system = OxideComponentSystem::new().await.unwrap();
        let stats = system.get_stats();
        
        assert_eq!(stats.component_count, 0);
        assert_eq!(stats.registry_size, 0);
    }
    
    #[tokio::test]
    async fn test_system_health() {
        let system = OxideComponentSystem::new().await.unwrap();
        let health = system.get_health();
        
        assert_eq!(health.status, HealthStatus::Healthy);
        assert_eq!(health.component_count, 0);
        assert_eq!(health.active_components, 0);
    }
}