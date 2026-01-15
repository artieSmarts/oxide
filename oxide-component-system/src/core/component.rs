//! Oxide Component System - Component Trait
//! 
//! This module defines the core Component trait that all components must implement.

use async_trait::async_trait;
use std::sync::Arc;

use crate::core::types::*;
use crate::error::{OxideError, OxideResult, ValidationResult};

/// Component trait that all components must implement
#[async_trait]
pub trait Component: Send + Sync + 'static {
    /// Get the unique component identifier
    fn id(&self) -> &ComponentId;
    
    /// Get the component version
    fn version(&self) -> &Version;
    
    /// Get the component capabilities
    fn capabilities(&self) -> &Capabilities;
    
    /// Get the resource requirements
    fn resource_requirements(&self) -> &ResourceRequirements;
    
    /// Get component metadata
    fn metadata(&self) -> &ComponentMetadata;
    
    /// Initialize the component
    /// 
    /// This is called once when the component is first loaded
    async fn initialize(&self, context: &ComponentContext) -> OxideResult<()>;
    
    /// Start the component
    /// 
    /// This is called after initialization to begin normal operation
    async fn start(&self, context: &ComponentContext) -> OxideResult<()>;
    
    /// Pause the component
    /// 
    /// This temporarily suspends component operation
    async fn pause(&self, context: &ComponentContext) -> OxideResult<()>;
    
    /// Resume the component from paused state
    /// 
    /// This resumes operation after a pause
    async fn resume(&self, context: &ComponentContext) -> OxideResult<()>;
    
    /// Stop the component
    /// 
    /// This gracefully shuts down the component
    async fn stop(&self, context: &ComponentContext) -> OxideResult<()>;
    
    /// Cleanup component resources
    /// 
    /// This is called during final cleanup and should release all resources
    async fn cleanup(&self, context: &ComponentContext) -> OxideResult<()>;
    
    /// Get performance metrics for this component
    fn get_metrics(&self) -> ComponentMetrics;
    
    /// Validate the component configuration
    fn validate_configuration(&self, config: &ComponentConfig) -> OxideResult<ValidationResult>;
    
    /// Validate security requirements
    fn validate_security(&self) -> OxideResult<ValidationResult>;
    
    /// Check if the component can handle a specific capability request
    fn can_handle_capability(&self, capability: &str) -> bool {
        self.capabilities().provides.contains_key(capability)
    }
    
    /// Get the current health status of the component
    fn health_status(&self) -> HealthStatus {
        HealthStatus::Healthy
    }
    
    /// Handle component-specific commands
    async fn handle_command(&self, command: &ComponentCommand, context: &ComponentContext) -> OxideResult<ComponentResponse> {
        Err(OxideError::execution(format!("Command '{}' not supported by component {}", command.name, self.id())))
    }
}

/// Component execution context
/// 
/// This provides components with access to system services and other components
#[derive(Clone)]
pub struct ComponentContext {
    pub component_id: ComponentId,
    pub runtime_handle: tokio::runtime::Handle,
    pub registry: Arc<dyn ComponentRegistryExt>,
    pub security_manager: Arc<dyn SecurityManagerExt>,
    pub performance_monitor: Arc<dyn PerformanceMonitorExt>,
    pub configuration_manager: Arc<dyn ConfigurationManagerExt>,
    pub serialization_manager: Arc<dyn SerializationManagerExt>,
}

impl ComponentContext {
    /// Create a new component context
    pub fn new(
        component_id: ComponentId,
        runtime_handle: tokio::runtime::Handle,
        registry: Arc<dyn ComponentRegistryExt>,
        security_manager: Arc<dyn SecurityManagerExt>,
        performance_monitor: Arc<dyn PerformanceMonitorExt>,
        configuration_manager: Arc<dyn ConfigurationManagerExt>,
        serialization_manager: Arc<dyn SerializationManagerExt>,
    ) -> Self {
        Self {
            component_id,
            runtime_handle,
            registry,
            security_manager,
            performance_monitor,
            configuration_manager,
            serialization_manager,
        }
    }
    
    /// Get a reference to another component
    pub async fn get_component(&self, id: &ComponentId) -> OxideResult<Arc<dyn Component>> {
        self.registry.get_component(id).await
    }
    
    /// Get all components that provide a specific capability
    pub async fn find_components_by_capability(&self, capability: &str) -> OxideResult<Vec<Arc<dyn Component>>> {
        self.registry.find_by_capability(capability).await
    }
    
    /// Check if this component has access to a capability
    pub async fn has_capability(&self, capability: &str) -> OxideResult<bool> {
        self.security_manager.check_capability(&self.component_id, capability).await
    }
    
    /// Get configuration for this component
    pub async fn get_configuration(&self) -> OxideResult<ComponentConfig> {
        self.configuration_manager.get_component_config(&self.component_id).await
    }
    
    /// Record a performance metric
    pub async fn record_metric(&self, name: &str, value: f64) {
        self.performance_monitor.record_metric(&self.component_id, name, value).await;
    }
    
    /// Serialize data using the configured serialization format
    pub async fn serialize<T>(&self, data: &T) -> OxideResult<Vec<u8>>
    where
        T: serde::Serialize,
    {
        self.serialization_manager.serialize(data).await
    }
    
    /// Deserialize data using the configured serialization format
    pub async fn deserialize<T>(&self, data: &[u8]) -> OxideResult<T>
    where
        T: serde::de::DeserializeOwned,
    {
        self.serialization_manager.deserialize(data).await
    }
}

/// Extension traits for system services (to avoid circular dependencies)
#[async_trait]
pub trait ComponentRegistryExt: Send + Sync {
    async fn get_component(&self, id: &ComponentId) -> OxideResult<Arc<dyn Component>>;
    async fn find_by_capability(&self, capability: &str) -> OxideResult<Vec<Arc<dyn Component>>>;
}

#[async_trait]
pub trait SecurityManagerExt: Send + Sync {
    async fn check_capability(&self, component_id: &ComponentId, capability: &str) -> OxideResult<bool>;
}

#[async_trait]
pub trait PerformanceMonitorExt: Send + Sync {
    async fn record_metric(&self, component_id: &ComponentId, name: &str, value: f64);
}

#[async_trait]
pub trait ConfigurationManagerExt: Send + Sync {
    async fn get_component_config(&self, component_id: &ComponentId) -> OxideResult<ComponentConfig>;
}

#[async_trait]
pub trait SerializationManagerExt: Send + Sync {
    async fn serialize<T>(&self, data: &T) -> OxideResult<Vec<u8>>
    where
        T: serde::Serialize;
    async fn deserialize<T>(&self, data: &[u8]) -> OxideResult<T>
    where
        T: serde::de::DeserializeOwned;
}

/// Health status of a component
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    /// Component is functioning normally
    Healthy,
    /// Component has minor issues but is operational
    Degraded,
    /// Component has significant issues affecting functionality
    Unhealthy,
    /// Component is in a critical failure state
    Critical,
}

/// Component metrics collected during execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentMetrics {
    pub component_id: ComponentId,
    pub uptime: std::time::Duration,
    pub execution_count: u64,
    pub error_count: u64,
    pub average_execution_time: std::time::Duration,
    pub memory_usage_bytes: u64,
    pub cpu_usage_percent: f32,
    pub custom_metrics: std::collections::HashMap<String, f64>,
}

impl Default for ComponentMetrics {
    fn default() -> Self {
        Self {
            component_id: ComponentId::new("unknown"),
            uptime: std::time::Duration::from_secs(0),
            execution_count: 0,
            error_count: 0,
            average_execution_time: std::time::Duration::from_secs(0),
            memory_usage_bytes: 0,
            cpu_usage_percent: 0.0,
            custom_metrics: std::collections::HashMap::new(),
        }
    }
}

impl ComponentMetrics {
    /// Create new empty metrics for a component
    pub fn new(component_id: ComponentId) -> Self {
        Self {
            component_id,
            ..Default::default()
        }
    }
    
    /// Record an execution
    pub fn record_execution(&mut self, duration: std::time::Duration) {
        self.execution_count += 1;
        self.uptime = self.uptime.saturating_add(duration);
        
        // Update average execution time using running average
        let total_time = self.average_execution_time.as_nanos() as u64 * (self.execution_count - 1);
        let new_total = total_time + duration.as_nanos() as u64;
        self.average_execution_time = std::time::Duration::from_nanos(new_total / self.execution_count);
    }
    
    /// Record an error
    pub fn record_error(&mut self) {
        self.error_count += 1;
    }
    
    /// Record memory usage
    pub fn record_memory_usage(&mut self, bytes: u64) {
        self.memory_usage_bytes = bytes;
    }
    
    /// Record CPU usage
    pub fn record_cpu_usage(&mut self, percent: f32) {
        self.cpu_usage_percent = percent;
    }
    
    /// Record a custom metric
    pub fn record_custom_metric(&mut self, name: String, value: f64) {
        self.custom_metrics.insert(name, value);
    }
    
    /// Get the error rate as a percentage
    pub fn error_rate(&self) -> f64 {
        if self.execution_count == 0 {
            0.0
        } else {
            (self.error_count as f64 / self.execution_count as f64) * 100.0
        }
    }
    
    /// Check if the component appears healthy based on metrics
    pub fn is_healthy(&self) -> bool {
        self.error_rate() < 10.0 && // Less than 10% error rate
        self.cpu_usage_percent < 95.0 && // Less than 95% CPU
        self.memory_usage_bytes < 1024 * 1024 * 1024 // Less than 1GB (adjust as needed)
    }
}

/// Component configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentConfig {
    pub component_id: ComponentId,
    pub settings: std::collections::HashMap<String, serde_json::Value>,
    pub enabled: bool,
    pub auto_start: bool,
    pub health_check_interval: Option<std::time::Duration>,
}

/// Component command for external control
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentCommand {
    pub name: String,
    pub parameters: std::collections::HashMap<String, serde_json::Value>,
}

/// Component response to commands
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentResponse {
    pub success: bool,
    pub data: Option<serde_json::Value>,
    pub message: String,
}

impl ComponentResponse {
    /// Create a successful response
    pub fn success<T: serde::Serialize>(data: T) -> Self {
        Self {
            success: true,
            data: Some(serde_json::to_value(data).unwrap()),
            message: "Command completed successfully".to_string(),
        }
    }
    
    /// Create a failed response
    pub fn failure<T: std::fmt::Display>(message: T) -> Self {
        Self {
            success: false,
            data: None,
            message: message.to_string(),
        }
    }
}

/// Helper macro to implement basic Component trait methods
#[macro_export]
macro_rules! impl_component_base {
    ($component:ty) => {
        impl $component {
            /// Get the component ID
            pub fn id(&self) -> &ComponentId {
                &self.id
            }
            
            /// Get the component version
            pub fn version(&self) -> &Version {
                &self.version
            }
            
            /// Get the component capabilities
            pub fn capabilities(&self) -> &Capabilities {
                &self.capabilities
            }
            
            /// Get the resource requirements
            pub fn resource_requirements(&self) -> &ResourceRequirements {
                &self.resource_requirements
            }
            
            /// Get component metadata
            pub fn metadata(&self) -> &ComponentMetadata {
                &self.metadata
            }
            
            /// Default validation that always passes
            pub fn validate_configuration(&self, _config: &ComponentConfig) -> OxideResult<ValidationResult> {
                Ok(ValidationResult::valid())
            }
            
            /// Default security validation that always passes
            pub fn validate_security(&self) -> OxideResult<ValidationResult> {
                Ok(ValidationResult::valid())
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    struct TestComponent {
        id: ComponentId,
        version: Version,
        capabilities: Capabilities,
        resource_requirements: ResourceRequirements,
        metadata: ComponentMetadata,
    }
    
    impl TestComponent {
        pub fn new(id: ComponentId) -> Self {
            let version = Version::new(1, 0, 0);
            let mut capabilities = Capabilities::new();
            capabilities.provides("test-capability", version.clone());
            
            Self {
                id: id.clone(),
                version,
                capabilities,
                resource_requirements: ResourceRequirements::default(),
                metadata: ComponentMetadata {
                    id,
                    name: "Test Component".to_string(),
                    version: Version::new(1, 0, 0),
                    description: "A test component".to_string(),
                    author: "Test Author".to_string(),
                    capabilities: Capabilities::new(),
                    resource_requirements: ResourceRequirements::default(),
                    configuration_schema: None,
                },
            }
        }
    }
    
    #[async_trait]
    impl Component for TestComponent {
        fn id(&self) -> &ComponentId {
            &self.id
        }
        
        fn version(&self) -> &Version {
            &self.version
        }
        
        fn capabilities(&self) -> &Capabilities {
            &self.capabilities
        }
        
        fn resource_requirements(&self) -> &ResourceRequirements {
            &self.resource_requirements
        }
        
        fn metadata(&self) -> &ComponentMetadata {
            &self.metadata
        }
        
        async fn initialize(&self, _context: &ComponentContext) -> OxideResult<()> {
            Ok(())
        }
        
        async fn start(&self, _context: &ComponentContext) -> OxideResult<()> {
            Ok(())
        }
        
        async fn pause(&self, _context: &ComponentContext) -> OxideResult<()> {
            Ok(())
        }
        
        async fn resume(&self, _context: &ComponentContext) -> OxideResult<()> {
            Ok(())
        }
        
        async fn stop(&self, _context: &ComponentContext) -> OxideResult<()> {
            Ok(())
        }
        
        async fn cleanup(&self, _context: &ComponentContext) -> OxideResult<()> {
            Ok(())
        }
        
        fn get_metrics(&self) -> ComponentMetrics {
            ComponentMetrics::new(self.id.clone())
        }
        
        fn validate_configuration(&self, _config: &ComponentConfig) -> OxideResult<ValidationResult> {
            Ok(ValidationResult::valid())
        }
        
        fn validate_security(&self) -> OxideResult<ValidationResult> {
            Ok(ValidationResult::valid())
        }
    }
    
    #[test]
    fn test_component_metrics() {
        let mut metrics = ComponentMetrics::new(ComponentId::new("test"));
        
        assert_eq!(metrics.error_rate(), 0.0);
        assert!(metrics.is_healthy());
        
        metrics.record_execution(std::time::Duration::from_millis(100));
        metrics.record_error();
        metrics.record_cpu_usage(50.0);
        
        assert_eq!(metrics.execution_count, 1);
        assert_eq!(metrics.error_count, 1);
        assert_eq!(metrics.error_rate(), 100.0);
        assert!(!metrics.is_healthy());
    }
    
    #[test]
    fn test_component_response() {
        let success = ComponentResponse::success("test data");
        assert!(success.success);
        assert!(success.data.is_some());
        
        let failure = ComponentResponse::failure("test error");
        assert!(!failure.success);
        assert!(failure.data.is_none());
    }
}