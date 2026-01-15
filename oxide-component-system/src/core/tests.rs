//! Oxide Component System - Core Module Tests
//! 
//! Comprehensive tests for core component functionality including trait implementations,
//! lifecycle methods, component types, IDs, versions, capabilities, context, and error handling.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::{sleep, timeout};

use super::*;
use crate::error::{OxideError, OxideResult, ValidationResult};

/// Test component that simulates various lifecycle states and behaviors
#[derive(Debug)]
struct MockTestComponent {
    pub id: ComponentId,
    pub version: Version,
    pub capabilities: Capabilities,
    pub resource_requirements: ResourceRequirements,
    pub metadata: ComponentMetadata,
    pub initialize_count: std::sync::atomic::AtomicU64,
    pub start_count: std::sync::atomic::AtomicU64,
    pub pause_count: std::sync::atomic::AtomicU64,
    pub resume_count: std::sync::atomic::AtomicU64,
    pub stop_count: std::sync::atomic::AtomicU64,
    pub cleanup_count: std::sync::atomic::AtomicU64,
    pub should_fail: bool,
    pub execution_delay: Duration,
}

impl MockTestComponent {
    pub fn new(id: ComponentId, should_fail: bool) -> Self {
        let version = Version::new(1, 0, 0);
        let mut capabilities = Capabilities::new();
        capabilities.provides("test-capability", version.clone());
        capabilities.requires("logging", Version::new(1, 0, 0));

        let resource_requirements = ResourceRequirements {
            memory_limit: Some(1024 * 1024),
            cpu_limit: Some(50.0),
            execution_timeout: Some(Duration::from_secs(30)),
            max_file_descriptors: Some(100),
            network_access: NetworkAccess::default(),
            filesystem_access: FilesystemAccess::default(),
        };

        Self {
            id: id.clone(),
            version,
            capabilities,
            resource_requirements,
            metadata: ComponentMetadata {
                id: id.clone(),
                name: "Mock Test Component".to_string(),
                version: Version::new(1, 0, 0),
                description: "A mock component for testing".to_string(),
                author: "Test Suite".to_string(),
                capabilities: capabilities.clone(),
                resource_requirements: resource_requirements.clone(),
                configuration_schema: Some("{}".to_string()),
            },
            initialize_count: std::sync::atomic::AtomicU64::new(0),
            start_count: std::sync::atomic::AtomicU64::new(0),
            pause_count: std::sync::atomic::AtomicU64::new(0),
            resume_count: std::sync::atomic::AtomicU64::new(0),
            stop_count: std::sync::atomic::AtomicU64::new(0),
            cleanup_count: std::sync::atomic::AtomicU64::new(0),
            should_fail,
            execution_delay: Duration::from_millis(10),
        }
    }
}

#[async_trait::async_trait]
impl Component for MockTestComponent {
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
        self.initialize_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        if self.should_fail {
            return Err(OxideError::execution("Initialization failed"));
        }
        
        if self.execution_delay > Duration::from_millis(0) {
            sleep(self.execution_delay).await;
        }
        
        Ok(())
    }

    async fn start(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.start_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        if self.should_fail {
            return Err(OxideError::execution("Start failed"));
        }
        
        if self.execution_delay > Duration::from_millis(0) {
            sleep(self.execution_delay).await;
        }
        
        Ok(())
    }

    async fn pause(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.pause_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        if self.execution_delay > Duration::from_millis(0) {
            sleep(self.execution_delay).await;
        }
        
        Ok(())
    }

    async fn resume(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.resume_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        if self.execution_delay > Duration::from_millis(0) {
            sleep(self.execution_delay).await;
        }
        
        Ok(())
    }

    async fn stop(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.stop_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        if self.execution_delay > Duration::from_millis(0) {
            sleep(self.execution_delay).await;
        }
        
        Ok(())
    }

    async fn cleanup(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.cleanup_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        if self.execution_delay > Duration::from_millis(0) {
            sleep(self.execution_delay).await;
        }
        
        Ok(())
    }

    fn get_metrics(&self) -> ComponentMetrics {
        let mut metrics = ComponentMetrics::new(self.id.clone());
        metrics.record_execution(Duration::from_millis(100));
        metrics.record_cpu_usage(25.0);
        metrics.record_memory_usage(1024 * 1024);
        metrics.record_custom_metric("test_metric".to_string(), 42.0);
        metrics
    }

    fn validate_configuration(&self, config: &ComponentConfig) -> OxideResult<ValidationResult> {
        let mut result = ValidationResult::valid();
        
        if !config.enabled {
            result.errors.push("Component must be enabled".to_string());
        }
        
        if result.errors.is_empty() {
            Ok(ValidationResult::valid())
        } else {
            Ok(result)
        }
    }

    fn validate_security(&self) -> OxideResult<ValidationResult> {
        // Always pass security validation for testing
        Ok(ValidationResult::valid())
    }

    fn can_handle_capability(&self, capability: &str) -> bool {
        self.capabilities.provides.contains_key(capability)
    }

    fn health_status(&self) -> HealthStatus {
        if self.should_fail {
            HealthStatus::Critical
        } else {
            HealthStatus::Healthy
        }
    }

    async fn handle_command(&self, command: &ComponentCommand, _context: &ComponentContext) -> OxideResult<ComponentResponse> {
        match command.name.as_str() {
            "ping" => Ok(ComponentResponse::success("pong")),
            "status" => Ok(ComponentResponse::success(format!("Component {} is {}", self.id, self.health_status()))),
            "fail" if self.should_fail => Err(OxideError::execution("Command failed")),
            _ => Err(OxideError::execution(format!("Unknown command: {}", command.name))),
        }
    }
}

// Mock implementations for testing ComponentContext
struct TestRegistryExt;
    
#[async_trait::async_trait]
impl ComponentRegistryExt for TestRegistryExt {
    async fn get_component(&self, _id: &ComponentId) -> OxideResult<Arc<dyn Component>> {
        Err(OxideError::not_found("test"))
    }
    
    async fn find_by_capability(&self, _capability: &str) -> OxideResult<Vec<Arc<dyn Component>>> {
        Ok(Vec::new())
    }
}

struct TestSecurityManagerExt;
    
#[async_trait::async_trait]
impl SecurityManagerExt for TestSecurityManagerExt {
    async fn check_capability(&self, _component_id: &ComponentId, _capability: &str) -> OxideResult<bool> {
        Ok(true)
    }
}

struct TestPerformanceMonitorExt;
    
#[async_trait::async_trait]
impl PerformanceMonitorExt for TestPerformanceMonitorExt {
    async fn record_metric(&self, _component_id: &ComponentId, _name: &str, _value: f64) {
        // Mock implementation
    }
}

struct TestConfigurationManagerExt;
    
#[async_trait::async_trait]
impl ConfigurationManagerExt for TestConfigurationManagerExt {
    async fn get_component_config(&self, _component_id: &ComponentId) -> OxideResult<ComponentConfig> {
        Ok(ComponentConfig {
            component_id: ComponentId::new("test"),
            settings: HashMap::new(),
            enabled: true,
            auto_start: false,
            health_check_interval: None,
        })
    }
}

struct TestSerializationManagerExt;
    
#[async_trait::async_trait]
impl SerializationManagerExt for TestSerializationManagerExt {
    async fn serialize<T>(&self, _data: &T) -> OxideResult<Vec<u8>>
    where
        T: serde::Serialize,
    {
        Ok(Vec::new())
    }
    
    async fn deserialize<T>(&self, _data: &[u8]) -> OxideResult<T>
    where
        T: serde::de::DeserializeOwned,
    {
        Err(OxideError::deserialization("test".to_string()))
    }
}

mod component_id_tests {
    use super::*;

    #[test]
    fn test_component_id_creation() {
        let id = ComponentId::new("test-component");
        assert_eq!(id.as_str(), "test-component");
        assert_eq!(id.to_string(), "test-component");
    }

    #[test]
    fn test_component_id_display() {
        let id = ComponentId::new("complex-component-123");
        let formatted = format!("{}", id);
        assert_eq!(formatted, "complex-component-123");
    }

    #[test]
    fn test_component_id_hash_and_eq() {
        let id1 = ComponentId::new("test");
        let id2 = ComponentId::new("test");
        let id3 = ComponentId::new("different");

        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
        
        // Test HashMap usage
        let mut map = HashMap::new();
        map.insert(id1.clone(), "value1");
        map.insert(id2.clone(), "value2"); // Should overwrite value1
        map.insert(id3.clone(), "value3");

        assert_eq!(map.len(), 2);
        assert_eq!(map.get(&ComponentId::new("test")), Some(&"value2"));
    }
}

mod version_tests {
    use super::*;

    #[test]
    fn test_version_creation() {
        let version = Version::new(1, 2, 3);
        assert_eq!(version.major, 1);
        assert_eq!(version.minor, 2);
        assert_eq!(version.patch, 3);
        assert_eq!(version.pre, None);
    }

    #[test]
    fn test_version_with_pre_release() {
        let version = Version::new_with_pre(1, 0, 0, "alpha.1");
        assert_eq!(version.major, 1);
        assert_eq!(version.pre, Some("alpha.1".to_string()));
    }

    #[test]
    fn test_version_display() {
        let version = Version::new(1, 2, 3);
        assert_eq!(version.to_string(), "1.2.3");

        let version_with_pre = Version::new_with_pre(1, 0, 0, "beta");
        assert_eq!(version_with_pre.to_string(), "1.0.0-beta");
    }

    #[test]
    fn test_version_compatibility() {
        let v1 = Version::new(1, 0, 0);
        let v2 = Version::new(1, 1, 0);
        let v3 = Version::new(1, 0, 1);
        let v4 = Version::new(2, 0, 0);

        assert!(v1.is_compatible_with(&v1));
        assert!(v2.is_compatible_with(&v1)); // Minor version forward compatibility
        assert!(v3.is_compatible_with(&v1)); // Patch version compatibility
        assert!(!v4.is_compatible_with(&v1)); // Major version incompatibility
    }

    #[test]
    fn test_version_ordering() {
        let v1 = Version::new(1, 0, 0);
        let v2 = Version::new(1, 0, 1);
        let v3 = Version::new(1, 1, 0);
        let v4 = Version::new(2, 0, 0);

        assert!(v1 < v2);
        assert!(v2 < v3);
        assert!(v3 < v4);

        // Pre-release versions
        let pre = Version::new_with_pre(1, 0, 0, "alpha");
        let release = Version::new(1, 0, 0);
        
        assert!(pre < release);
    }
}

mod capabilities_tests {
    use super::*;

    #[test]
    fn test_capabilities_creation() {
        let caps = Capabilities::new();
        assert!(caps.provides.is_empty());
        assert!(caps.requires.is_empty());
    }

    #[test]
    fn test_capabilities_add_provides() {
        let mut caps = Capabilities::new();
        caps.provides("network", Version::new(1, 0, 0));
        caps.provides("storage", Version::new(2, 0, 0));

        assert_eq!(caps.provides.len(), 2);
        assert!(caps.provides.contains_key("network"));
        assert!(caps.provides.contains_key("storage"));
    }

    #[test]
    fn test_capabilities_add_requires() {
        let mut caps = Capabilities::new();
        caps.requires("logging", Version::new(1, 0, 0));
        caps.requires("security", Version::new(1, 0, 0));

        assert_eq!(caps.requires.len(), 2);
        assert!(caps.requires.contains_key("logging"));
        assert!(caps.requires.contains_key("security"));
    }

    #[test]
    fn test_capability_checking() {
        let mut caps = Capabilities::new();
        caps.provides("network", Version::new(1, 0, 0));

        assert!(caps.provides_capability("network", &Version::new(1, 0, 0)));
        assert!(caps.provides_capability("network", &Version::new(1, 1, 0))); // Forward compatible
        assert!(!caps.provides_capability("network", &Version::new(2, 0, 0))); // Major version mismatch
        assert!(!caps.provides_capability("nonexistent", &Version::new(1, 0, 0)));
    }

    #[test]
    fn test_requirements_checking() {
        let mut caps = Capabilities::new();
        caps.requires("logging", Version::new(1, 0, 0));
        caps.requires("security", Version::new(1, 0, 0));

        let mut available = Capabilities::new();
        available.provides("logging", Version::new(1, 0, 0));
        available.provides("security", Version::new(1, 0, 0));

        assert!(caps.has_requirements(&available));

        // Missing requirement
        available.provides("logging", Version::new(1, 0, 0));
        assert!(!caps.has_requirements(&available));
    }
}

mod lifecycle_state_tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn test_atomic_lifecycle_state_creation() {
        let state = Arc::new(AtomicLifecycleState::new(LifecycleState::Uninitialized));
        assert_eq!(state.get(), LifecycleState::Uninitialized);
    }

    #[test]
    fn test_atomic_lifecycle_state_transition() {
        let state = Arc::new(AtomicLifecycleState::new(LifecycleState::Uninitialized));
        
        state.set(LifecycleState::Initialized);
        assert_eq!(state.get(), LifecycleState::Initialized);
        
        assert!(state.transition(LifecycleState::Initialized, LifecycleState::Starting));
        assert_eq!(state.get(), LifecycleState::Starting);
        
        // Invalid transition should fail
        assert!(!state.transition(LifecycleState::Uninitialized, LifecycleState::Running));
        assert_eq!(state.get(), LifecycleState::Starting); // Should remain unchanged
    }

    #[test]
    fn test_component_handle() {
        let state = Arc::new(AtomicLifecycleState::new(LifecycleState::Running));
        let handle = ComponentHandle::new(ComponentId::new("test"), state);

        assert_eq!(handle.id().as_str(), "test");
        assert_eq!(handle.state(), LifecycleState::Running);
        assert!(handle.is_running());
        assert!(handle.can_accept_commands());

        // Test with stopped component
        let stopped_state = Arc::new(AtomicLifecycleState::new(LifecycleState::Stopped));
        let stopped_handle = ComponentHandle::new(ComponentId::new("stopped"), stopped_state);
        
        assert!(!stopped_handle.is_running());
        assert!(stopped_handle.can_accept_commands());

        // Test with cleanup component
        let cleanup_state = Arc::new(AtomicLifecycleState::new(LifecycleState::Cleanup));
        let cleanup_handle = ComponentHandle::new(ComponentId::new("cleanup"), cleanup_state);
        
        assert!(!cleanup_handle.can_accept_commands());
    }
}

mod component_metrics_tests {
    use super::*;

    #[test]
    fn test_component_metrics_creation() {
        let metrics = ComponentMetrics::new(ComponentId::new("test"));
        
        assert_eq!(metrics.component_id.as_str(), "test");
        assert_eq!(metrics.execution_count, 0);
        assert_eq!(metrics.error_count, 0);
        assert_eq!(metrics.error_rate(), 0.0);
        assert!(metrics.is_healthy());
    }

    #[test]
    fn test_execution_recording() {
        let mut metrics = ComponentMetrics::new(ComponentId::new("test"));
        
        metrics.record_execution(Duration::from_millis(100));
        assert_eq!(metrics.execution_count, 1);
        assert_eq!(metrics.average_execution_time, Duration::from_millis(100));
        
        metrics.record_execution(Duration::from_millis(200));
        assert_eq!(metrics.execution_count, 2);
        assert_eq!(metrics.average_execution_time, Duration::from_millis(150)); // Average of 100 and 200
    }

    #[test]
    fn test_error_recording() {
        let mut metrics = ComponentMetrics::new(ComponentId::new("test"));
        
        metrics.record_execution(Duration::from_millis(100));
        metrics.record_error();
        metrics.record_execution(Duration::from_millis(100));
        
        assert_eq!(metrics.execution_count, 2);
        assert_eq!(metrics.error_count, 1);
        assert_eq!(metrics.error_rate(), 50.0);
        assert!(metrics.is_healthy()); // Still under 10% error rate threshold
    }

    #[test]
    fn test_resource_usage_recording() {
        let mut metrics = ComponentMetrics::new(ComponentId::new("test"));
        
        metrics.record_memory_usage(512 * 1024 * 1024); // 512MB
        metrics.record_cpu_usage(75.0);
        
        assert_eq!(metrics.memory_usage_bytes, 512 * 1024 * 1024);
        assert_eq!(metrics.cpu_usage_percent, 75.0);
    }

    #[test]
    fn test_custom_metrics() {
        let mut metrics = ComponentMetrics::new(ComponentId::new("test"));
        
        metrics.record_custom_metric("throughput".to_string(), 1000.0);
        metrics.record_custom_metric("latency".to_string(), 50.0);
        
        assert_eq!(metrics.custom_metrics.get("throughput"), Some(&1000.0));
        assert_eq!(metrics.custom_metrics.get("latency"), Some(&50.0));
    }

    #[test]
    fn test_health_status_determination() {
        let mut metrics = ComponentMetrics::new(ComponentId::new("test"));
        
        // Healthy component
        assert!(metrics.is_healthy());
        
        // High error rate
        for _ in 0..20 {
            metrics.record_execution(Duration::from_millis(10));
            metrics.record_error();
        }
        assert_eq!(metrics.error_rate(), 100.0);
        assert!(!metrics.is_healthy());
        
        // High CPU usage
        let mut high_cpu_metrics = ComponentMetrics::new(ComponentId::new("high-cpu"));
        high_cpu_metrics.record_cpu_usage(96.0);
        assert!(!high_cpu_metrics.is_healthy());
        
        // High memory usage
        let mut high_mem_metrics = ComponentMetrics::new(ComponentId::new("high-mem"));
        high_mem_metrics.record_memory_usage(2 * 1024 * 1024 * 1024); // 2GB
        assert!(!high_mem_metrics.is_healthy());
    }
}

mod component_response_tests {
    use super::*;

    #[test]
    fn test_successful_response() {
        let response = ComponentResponse::success("test data");
        
        assert!(response.success);
        assert!(response.data.is_some());
        assert_eq!(response.message, "Command completed successfully");
        
        let data_str = serde_json::to_string(&response.data).unwrap();
        assert_eq!(data_str, "\"test data\"");
    }

    #[test]
    fn test_failed_response() {
        let response = ComponentResponse::failure("Something went wrong");
        
        assert!(!response.success);
        assert!(response.data.is_none());
        assert_eq!(response.message, "Something went wrong");
    }

    #[test]
    fn test_response_serialization() {
        let success_response = ComponentResponse::success(vec![1, 2, 3]);
        let failure_response = ComponentResponse::failure("error message");

        // Test that responses can be serialized
        let success_json = serde_json::to_string(&success_response).unwrap();
        let failure_json = serde_json::to_string(&failure_response).unwrap();

        assert!(success_json.contains("\"success\":true"));
        assert!(failure_json.contains("\"success\":false"));
    }
}

mod component_trait_tests {
    use super::*;

    #[tokio::test]
    async fn test_successful_lifecycle() {
        let component = Arc::new(MockTestComponent::new(ComponentId::new("test"), false));
        
        // Create a mock context (simplified for testing)
        let context = ComponentContext::new(
            component.id().clone(),
            tokio::runtime::Handle::current(),
            Arc::new(TestRegistryExt),
            Arc::new(TestSecurityManagerExt),
            Arc::new(TestPerformanceMonitorExt),
            Arc::new(TestConfigurationManagerExt),
            Arc::new(TestSerializationManagerExt),
        );

        // Test successful lifecycle execution
        assert!(component.initialize(&context).await.is_ok());
        assert_eq!(component.initialize_count.load(std::sync::atomic::Ordering::Relaxed), 1);

        assert!(component.start(&context).await.is_ok());
        assert_eq!(component.start_count.load(std::sync::atomic::Ordering::Relaxed), 1);

        assert!(component.pause(&context).await.is_ok());
        assert_eq!(component.pause_count.load(std::sync::atomic::Ordering::Relaxed), 1);

        assert!(component.resume(&context).await.is_ok());
        assert_eq!(component.resume_count.load(std::sync::atomic::Ordering::Relaxed), 1);

        assert!(component.stop(&context).await.is_ok());
        assert_eq!(component.stop_count.load(std::sync::atomic::Ordering::Relaxed), 1);

        assert!(component.cleanup(&context).await.is_ok());
        assert_eq!(component.cleanup_count.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    #[tokio::test]
    async fn test_failed_lifecycle() {
        let component = Arc::new(MockTestComponent::new(ComponentId::new("test"), true));
        
        let context = ComponentContext::new(
            component.id().clone(),
            tokio::runtime::Handle::current(),
            Arc::new(TestRegistryExt),
            Arc::new(TestSecurityManagerExt),
            Arc::new(TestPerformanceMonitorExt),
            Arc::new(TestConfigurationManagerExt),
            Arc::new(TestSerializationManagerExt),
        );

        // Test lifecycle failure
        assert!(component.initialize(&context).await.is_err());
        assert!(component.start(&context).await.is_err());
    }

    #[tokio::test]
    async fn test_command_handling() {
        let component = Arc::new(MockTestComponent::new(ComponentId::new("test"), false));
        
        let context = ComponentContext::new(
            component.id().clone(),
            tokio::runtime::Handle::current(),
            Arc::new(TestRegistryExt),
            Arc::new(TestSecurityManagerExt),
            Arc::new(TestPerformanceMonitorExt),
            Arc::new(TestConfigurationManagerExt),
            Arc::new(TestSerializationManagerExt),
        );

        // Test ping command
        let ping_cmd = ComponentCommand {
            name: "ping".to_string(),
            parameters: HashMap::new(),
        };
        let response = component.handle_command(&ping_cmd, &context).await.unwrap();
        assert!(response.success);
        assert_eq!(response.data, Some(serde_json::Value::String("pong".to_string())));

        // Test status command
        let status_cmd = ComponentCommand {
            name: "status".to_string(),
            parameters: HashMap::new(),
        };
        let response = component.handle_command(&status_cmd, &context).await.unwrap();
        assert!(response.success);

        // Test unknown command
        let unknown_cmd = ComponentCommand {
            name: "unknown".to_string(),
            parameters: HashMap::new(),
        };
        assert!(component.handle_command(&unknown_cmd, &context).await.is_err());
    }

    #[test]
    fn test_capability_checking() {
        let component = Arc::new(MockTestComponent::new(ComponentId::new("test"), false));
        
        assert!(component.can_handle_capability("test-capability"));
        assert!(!component.can_handle_capability("nonexistent-capability"));
    }

    #[test]
    fn test_health_status() {
        let healthy_component = Arc::new(MockTestComponent::new(ComponentId::new("healthy"), false));
        let failing_component = Arc::new(MockTestComponent::new(ComponentId::new("failing"), true));
        
        assert_eq!(healthy_component.health_status(), HealthStatus::Healthy);
        assert_eq!(failing_component.health_status(), HealthStatus::Critical);
    }

    #[test]
    fn test_metrics_collection() {
        let component = Arc::new(MockTestComponent::new(ComponentId::new("test"), false));
        let metrics = component.get_metrics();
        
        assert_eq!(metrics.component_id.as_str(), "test");
        assert_eq!(metrics.execution_count, 1);
        assert_eq!(metrics.cpu_usage_percent, 25.0);
        assert_eq!(metrics.memory_usage_bytes, 1024 * 1024);
        assert_eq!(metrics.custom_metrics.get("test_metric"), Some(&42.0));
    }

    #[test]
    fn test_configuration_validation() {
        let component = Arc::new(MockTestComponent::new(ComponentId::new("test"), false));
        
        // Valid configuration
        let valid_config = ComponentConfig {
            component_id: ComponentId::new("test"),
            settings: HashMap::new(),
            enabled: true,
            auto_start: false,
            health_check_interval: None,
        };
        let result = component.validate_configuration(&valid_config).unwrap();
        assert!(result.is_valid);

        // Invalid configuration
        let invalid_config = ComponentConfig {
            component_id: ComponentId::new("test"),
            settings: HashMap::new(),
            enabled: false, // Component must be enabled
            auto_start: false,
            health_check_interval: None,
        };
        let result = component.validate_configuration(&invalid_config).unwrap();
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }
}

mod resource_requirements_tests {
    use super::*;

    #[test]
    fn test_resource_requirements_creation() {
        let reqs = ResourceRequirements::default();
        
        assert_eq!(reqs.memory_limit, None);
        assert_eq!(reqs.cpu_limit, None);
        assert_eq!(reqs.execution_timeout, None);
        assert_eq!(reqs.max_file_descriptors, None);
        assert!(!reqs.network_access.outbound_allowed);
        assert!(!reqs.network_access.inbound_allowed);
        assert!(reqs.allowed_paths.is_empty());
        assert!(reqs.allowed_readonly_paths.is_empty());
    }

    #[test]
    fn test_network_access_configuration() {
        let mut network = NetworkAccess::default();
        assert!(!network.outbound_allowed);
        assert!(!network.inbound_allowed);
        
        network.outbound_allowed = true;
        network.inbound_allowed = true;
        network.allowed_ports = vec![80, 443];
        network.allowed_hosts = vec!["example.com".to_string()];
        
        assert!(network.outbound_allowed);
        assert!(network.inbound_allowed);
        assert_eq!(network.allowed_ports, vec![80, 443]);
        assert_eq!(network.allowed_hosts, vec!["example.com".to_string()]);
    }

    #[test]
    fn test_filesystem_access_configuration() {
        let mut filesystem = FilesystemAccess::default();
        assert!(filesystem.allowed_paths.is_empty());
        assert!(filesystem.readonly_paths.is_empty());
        assert!(!filesystem.temp_path_allowed);
        assert!(!filesystem.network_paths_allowed);
        
        filesystem.allowed_paths = vec!["/tmp".to_string()];
        filesystem.readonly_paths = vec!["/etc".to_string()];
        filesystem.temp_path_allowed = true;
        
        assert_eq!(filesystem.allowed_paths, vec!["/tmp".to_string()]);
        assert_eq!(filesystem.readonly_paths, vec!["/etc".to_string()]);
        assert!(filesystem.temp_path_allowed);
    }
}

mod component_metadata_tests {
    use super::*;

    #[test]
    fn test_component_metadata_creation() {
        let id = ComponentId::new("test-component");
        let version = Version::new(1, 0, 0);
        let capabilities = Capabilities::new();
        let resource_requirements = ResourceRequirements::default();
        
        let metadata = ComponentMetadata {
            id: id.clone(),
            name: "Test Component".to_string(),
            version: version.clone(),
            description: "A test component".to_string(),
            author: "Test Author".to_string(),
            capabilities: capabilities.clone(),
            resource_requirements: resource_requirements.clone(),
            configuration_schema: Some("{}".to_string()),
        };
        
        assert_eq!(metadata.id, id);
        assert_eq!(metadata.name, "Test Component");
        assert_eq!(metadata.version, version);
        assert_eq!(metadata.description, "A test component");
        assert_eq!(metadata.author, "Test Author");
        assert_eq!(metadata.capabilities, capabilities);
        assert_eq!(metadata.resource_requirements, resource_requirements);
        assert_eq!(metadata.configuration_schema, Some("{}".to_string()));
    }
}
