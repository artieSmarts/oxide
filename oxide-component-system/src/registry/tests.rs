//! Oxide Component System - Registry Tests
//! 
//! Comprehensive tests for component registry functionality including registration,
//! lookup operations, concurrent access, dependency resolution, and capability-based querying.

#[cfg(test)]
mod registry_tests {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::time::{sleep, timeout};

    use super::*;
    use crate::error::{OxideError, OxideResult, ValidationResult};

    /// Mock component for registry testing
    #[derive(Debug)]
    struct RegistryTestComponent {
        pub id: ComponentId,
        pub version: Version,
        pub capabilities: Capabilities,
        pub resource_requirements: ResourceRequirements,
        pub metadata: ComponentMetadata,
        pub registration_count: std::sync::atomic::AtomicU64,
        pub lookup_count: std::sync::atomic::AtomicU64,
    }

    impl RegistryTestComponent {
        pub fn new(id: ComponentId, provides_capability: Option<&str>) -> Self {
            let version = Version::new(1, 0, 0);
            let mut capabilities = Capabilities::new();
            
            if let Some(cap) = provides_capability {
                capabilities.provides(cap, version.clone());
            }
            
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
                    name: format!("Registry Test Component {}", id.as_str()),
                    version: Version::new(1, 0, 0),
                    description: "A test component for registry testing".to_string(),
                    author: "Test Suite".to_string(),
                    capabilities: capabilities.clone(),
                    resource_requirements: resource_requirements.clone(),
                    configuration_schema: Some("{}".to_string()),
                },
                registration_count: std::sync::atomic::AtomicU64::new(0),
                lookup_count: std::sync::atomic::AtomicU64::new(0),
            }
        }
    }

    #[async_trait::async_trait]
    impl Component for RegistryTestComponent {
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

        fn can_handle_capability(&self, capability: &str) -> bool {
            self.capabilities.provides.contains_key(capability)
        }

        fn health_status(&self) -> HealthStatus {
            HealthStatus::Healthy
        }

        async fn handle_command(&self, _command: &ComponentCommand, _context: &ComponentContext) -> OxideResult<ComponentResponse> {
            Err(OxideError::execution("Command not supported"))
        }
    }

    mod basic_registration_tests {
        use super::*;

        #[tokio::test]
        async fn test_component_registration() {
            let registry = Arc::new(ComponentRegistry::new());
            let component = Arc::new(RegistryTestComponent::new(
                ComponentId::new("test-component-1"),
                Some("test-capability")
            ));

            let handle = registry.register(Arc::clone(&component)).await.unwrap();
            assert_eq!(handle.id().as_str(), "test-component-1");

            // Verify component can be retrieved
            let retrieved = registry.get(handle.id()).await.unwrap();
            assert_eq!(retrieved.id(), component.id());
        }

        #[tokio::test]
        async fn test_duplicate_registration() {
            let registry = Arc::new(ComponentRegistry::new());
            let component = Arc::new(RegistryTestComponent::new(
                ComponentId::new("duplicate-component"),
                Some("capability")
            ));

            // First registration should succeed
            registry.register(Arc::clone(&component)).await.unwrap();

            // Second registration should fail
            let result = registry.register(component).await;
            assert!(matches!(result, Err(OxideError::ComponentExists { .. })));
        }

        #[tokio::test]
        async fn test_nonexistent_component_lookup() {
            let registry = Arc::new(ComponentRegistry::new());

            let result = registry.get(&ComponentId::new("nonexistent")).await;
            assert!(matches!(result, Err(OxideError::ComponentNotFound { .. })));
        }

        #[tokio::test]
        async fn test_component_unregistration() {
            let registry = Arc::new(ComponentRegistry::new());
            let component = Arc::new(RegistryTestComponent::new(
                ComponentId::new("unregister-test"),
                Some("capability")
            ));

            let handle = registry.register(Arc::clone(&component)).await.unwrap();

            // Verify component exists
            assert!(registry.get(handle.id()).await.is_ok());

            // Unregister component
            registry.unregister(handle.id()).await.unwrap();

            // Verify component no longer exists
            let result = registry.get(handle.id()).await;
            assert!(matches!(result, Err(OxideError::ComponentNotFound { .. })));
        }

        #[tokio::test]
        async fn test_list_all_components() {
            let registry = Arc::new(ComponentRegistry::new());

            // Initially empty
            let components = registry.list().await;
            assert!(components.is_empty());

            // Register multiple components
            let comp1 = Arc::new(RegistryTestComponent::new(ComponentId::new("comp1"), Some("cap1")));
            let comp2 = Arc::new(RegistryTestComponent::new(ComponentId::new("comp2"), Some("cap2")));
            let comp3 = Arc::new(RegistryTestComponent::new(ComponentId::new("comp3"), None));

            registry.register(Arc::clone(&comp1)).await.unwrap();
            registry.register(Arc::clone(&comp2)).await.unwrap();
            registry.register(Arc::clone(&comp3)).await.unwrap();

            // Verify all components are listed
            let components = registry.list().await;
            assert_eq!(components.len(), 3);

            let ids: Vec<String> = components.iter().map(|id| id.as_str().to_string()).collect();
            assert!(ids.contains(&"comp1".to_string()));
            assert!(ids.contains(&"comp2".to_string()));
            assert!(ids.contains(&"comp3".to_string()));
        }
    }

    mod capability_based_tests {
        use super::*;

        #[tokio::test]
        async fn test_capability_lookup() {
            let registry = Arc::new(ComponentRegistry::new());

            // Register components with different capabilities
            let network_comp = Arc::new(RegistryTestComponent::new(
                ComponentId::new("network-component"),
                Some("network")
            ));
            let storage_comp = Arc::new(RegistryTestComponent::new(
                ComponentId::new("storage-component"),
                Some("storage")
            ));
            let multi_comp = Arc::new(RegistryTestComponent::new(
                ComponentId::new("multi-component"),
                Some("network")
            ));

            registry.register(Arc::clone(&network_comp)).await.unwrap();
            registry.register(Arc::clone(&storage_comp)).await.unwrap();
            registry.register(Arc::clone(&multi_comp)).await.unwrap();

            // Find components by capability
            let network_components = registry.find_by_capability("network").await.unwrap();
            assert_eq!(network_components.len(), 2);

            let storage_components = registry.find_by_capability("storage").await.unwrap();
            assert_eq!(storage_components.len(), 1);

            let nonexistent_components = registry.find_by_capability("nonexistent").await;
            assert!(matches!(nonexistent_components, Err(_)));
        }

        #[tokio::test]
        async fn test_capability_indexing() {
            let registry = Arc::new(ComponentRegistry::new());

            // Register components
            let comp1 = Arc::new(RegistryTestComponent::new(
                ComponentId::new("comp1"),
                Some("capability1")
            ));
            let comp2 = Arc::new(RegistryTestComponent::new(
                ComponentId::new("comp2"),
                Some("capability2")
            ));

            registry.register(Arc::clone(&comp1)).await.unwrap();
            registry.register(Arc::clone(&comp2)).await.unwrap();

            // Verify capability index is populated
            let stats = registry.get_stats();
            assert_eq!(stats.capability_count, 2);
        }

        #[tokio::test]
        async fn test_capability_removal_on_unregister() {
            let registry = Arc::new(ComponentRegistry::new());

            let comp = Arc::new(RegistryTestComponent::new(
                ComponentId::new("test-comp"),
                Some("test-capability")
            ));

            registry.register(Arc::clone(&comp)).await.unwrap();

            // Verify capability exists
            let components = registry.find_by_capability("test-capability").await.unwrap();
            assert_eq!(components.len(), 1);

            // Unregister component
            registry.unregister(comp.id()).await.unwrap();

            // Verify capability is removed
            let result = registry.find_by_capability("test-capability").await;
            assert!(matches!(result, Err(_)));
        }
    }

    mod version_compatibility_tests {
        use super::*;

        #[tokio::test]
        async fn test_version_compatible_lookup() {
            let registry = Arc::new(ComponentRegistry::new());

            // Create components with different versions
            let v10_comp = Arc::new(create_versioned_component("comp1", 1, 0, 0));
            let v11_comp = Arc::new(create_versioned_component("comp2", 1, 1, 0));
            let v20_comp = Arc::new(create_versioned_component("comp3", 2, 0, 0));

            registry.register(Arc::clone(&v10_comp)).await.unwrap();
            registry.register(Arc::clone(&v11_comp)).await.unwrap();
            registry.register(Arc::clone(&v20_comp)).await.unwrap();

            // Find components compatible with version 1.0.0
            let compatible = registry.find_by_version(&Version::new(1, 0, 0)).await.unwrap();
            assert_eq!(compatible.len(), 2); // v1.0.0 and v1.1.0 should be compatible

            // Find components compatible with version 2.0.0
            let compatible_v2 = registry.find_by_version(&Version::new(2, 0, 0)).await.unwrap();
            assert_eq!(compatible_v2.len(), 1); // Only v2.0.0 should be compatible

            // Find components compatible with version 1.5.0 (between v1.1.0 and v2.0.0)
            let compatible_v15 = registry.find_by_version(&Version::new(1, 5, 0)).await.unwrap();
            assert_eq!(compatible_v15.len(), 1); // Only v1.1.0 should be compatible
        }

        #[tokio::test]
        async fn test_compatibility_checking() {
            let registry = Arc::new(ComponentRegistry::new());

            let comp1 = Arc::new(create_versioned_component("comp1", 1, 0, 0));
            let comp2 = Arc::new(create_versioned_component("comp2", 1, 1, 0));
            let comp3 = Arc::new(create_versioned_component("comp3", 2, 0, 0));

            registry.register(Arc::clone(&comp1)).await.unwrap();
            registry.register(Arc::clone(&comp2)).await.unwrap();
            registry.register(Arc::clone(&comp3)).await.unwrap();

            // Test compatibility matrix
            assert!(registry.are_compatible(comp1.id(), comp2.id()));
            assert!(registry.are_compatible(comp2.id(), comp1.id()));
            assert!(!registry.are_compatible(comp1.id(), comp3.id()));
            assert!(!registry.are_compatible(comp3.id(), comp1.id()));
            assert!(!registry.are_compatible(comp2.id(), comp3.id()));
        }

        fn create_versioned_component(id: &str, major: u32, minor: u32, patch: u32) -> RegistryTestComponent {
            let mut component = RegistryTestComponent::new(
                ComponentId::new(id),
                Some(&format!("capability-{}", id))
            );
            component.version = Version::new(major, minor, patch);
            component.metadata.version = Version::new(major, minor, patch);
            component
        }
    }

    mod dependency_resolution_tests {
        use super::*;

        #[tokio::test]
        async fn test_simple_dependency_resolution() {
            let registry = Arc::new(ComponentRegistry::new());

            // Create components with dependencies
            let logging_comp = Arc::new(create_dependency_component("logging", vec![], vec![("logging", Version::new(1, 0, 0))]));
            let app_comp = Arc::new(create_dependency_component("app", vec![("logging", Version::new(1, 0, 0))], vec![]));

            registry.register(Arc::clone(&logging_comp)).await.unwrap();
            registry.register(Arc::clone(&app_comp)).await.unwrap();

            // Resolve dependencies for app component
            let dependencies = registry.resolve_dependencies(app_comp.id()).await.unwrap();
            assert_eq!(dependencies.len(), 1);
            assert_eq!(dependencies[0].as_str(), "logging");
        }

        #[tokio::test]
        async fn test_transitive_dependency_resolution() {
            let registry = Arc::new(ComponentRegistry::new());

            // Create components with transitive dependencies
            let logging_comp = Arc::new(create_dependency_component("logging", vec![], vec![("logging", Version::new(1, 0, 0))]));
            let database_comp = Arc::new(create_dependency_component("database", vec![("logging", Version::new(1, 0, 0))], vec![("database", Version::new(1, 0, 0))]));
            let app_comp = Arc::new(create_dependency_component("app", vec![("database", Version::new(1, 0, 0))], vec![]));

            registry.register(Arc::clone(&logging_comp)).await.unwrap();
            registry.register(Arc::clone(&database_comp)).await.unwrap();
            registry.register(Arc::clone(&app_comp)).await.unwrap();

            // Resolve dependencies for app component
            let dependencies = registry.resolve_dependencies(app_comp.id()).await.unwrap();
            assert_eq!(dependencies.len(), 1);
            assert_eq!(dependencies[0].as_str(), "database");
        }

        #[tokio::test]
        async fn test_missing_dependency_resolution() {
            let registry = Arc::new(ComponentRegistry::new());

            // Create component with unsatisfied dependency
            let app_comp = Arc::new(create_dependency_component("app", vec![("missing-service", Version::new(1, 0, 0))], vec![]));

            registry.register(Arc::clone(&app_comp)).await.unwrap();

            // Resolve dependencies should return empty list when provider not found
            let dependencies = registry.resolve_dependencies(app_comp.id()).await.unwrap();
            assert_eq!(dependencies.len(), 0);
        }

        #[tokio::test]
        async fn test_nonexistent_component_dependency_resolution() {
            let registry = Arc::new(ComponentRegistry::new());

            let result = registry.resolve_dependencies(&ComponentId::new("nonexistent")).await;
            assert!(matches!(result, Err(OxideError::ComponentNotFound { .. })));
        }

        fn create_dependency_component(
            id: &str,
            provides: Vec<(&str, Version)>,
            requires: Vec<(&str, Version)>
        ) -> RegistryTestComponent {
            let mut component = RegistryTestComponent::new(
                ComponentId::new(id),
                None
            );

            // Add provides capabilities
            for (cap_name, version) in provides {
                component.capabilities.provides(cap_name, version);
                component.metadata.capabilities.provides.insert(cap_name.to_string(), version);
            }

            // Add requires capabilities
            for (cap_name, version) in requires {
                component.capabilities.requires(cap_name, version);
                component.metadata.capabilities.requires.insert(cap_name.to_string(), version);
            }

            component
        }
    }

    mod concurrent_access_tests {
        use super::*;
        use std::sync::atomic::{AtomicU64, Ordering};

        #[tokio::test]
        async fn test_concurrent_registrations() {
            let registry = Arc::new(ComponentRegistry::new());
            let success_count = Arc::new(AtomicU64::new(0));
            let failure_count = Arc::new(AtomicU64::new(0));

            // Spawn multiple concurrent registration tasks
            let mut handles = Vec::new();
            for i in 0..100 {
                let registry = Arc::clone(&registry);
                let success_count = Arc::clone(&success_count);
                let failure_count = Arc::clone(&failure_count);
                
                let handle = tokio::spawn(async move {
                    let component = Arc::new(RegistryTestComponent::new(
                        ComponentId::new(&format!("concurrent-comp-{}", i)),
                        Some("capability")
                    ));

                    match registry.register(component).await {
                        Ok(_) => success_count.fetch_add(1, Ordering::Relaxed),
                        Err(_) => failure_count.fetch_add(1, Ordering::Relaxed),
                    }
                });
                handles.push(handle);
            }

            // Wait for all tasks to complete
            for handle in handles {
                handle.await.unwrap();
            }

            // Verify all registrations succeeded
            assert_eq!(success_count.load(Ordering::Relaxed), 100);
            assert_eq!(failure_count.load(Ordering::Relaxed), 0);

            // Verify all components are registered
            let components = registry.list().await;
            assert_eq!(components.len(), 100);
        }

        #[tokio::test]
        async fn test_concurrent_lookups() {
            let registry = Arc::new(ComponentRegistry::new());

            // Pre-register some components
            for i in 0..10 {
                let component = Arc::new(RegistryTestComponent::new(
                    ComponentId::new(&format!("lookup-comp-{}", i)),
                    Some("capability")
                ));
                registry.register(component).await.unwrap();
            }

            // Spawn multiple concurrent lookup tasks
            let mut handles = Vec::new();
            for _ in 0..50 {
                let registry = Arc::clone(&registry);
                let handle = tokio::spawn(async move {
                    for i in 0..10 {
                        let component_id = ComponentId::new(&format!("lookup-comp-{}", i));
                        let _ = registry.get(&component_id).await;
                    }
                });
                handles.push(handle);
            }

            // Wait for all tasks to complete
            for handle in handles {
                handle.await.unwrap();
            }

            // Verify registry is still functional
            let components = registry.list().await;
            assert_eq!(components.len(), 10);
        }

        #[tokio::test]
        async fn test_concurrent_mixed_operations() {
            let registry = Arc::new(ComponentRegistry::new());
            let start_time = std::time::Instant::now();

            // Spawn mixed operations
            let mut handles = Vec::new();

            // Registration tasks
            for i in 0..20 {
                let registry = Arc::clone(&registry);
                let handle = tokio::spawn(async move {
                    let component = Arc::new(RegistryTestComponent::new(
                        ComponentId::new(&format!("mixed-comp-{}", i)),
                        Some("capability")
                    ));
                    registry.register(component).await
                });
                handles.push(handle);
            }

            // Lookup tasks
            for i in 0..10 {
                let registry = Arc::clone(&registry);
                let handle = tokio::spawn(async move {
                    let component_id = ComponentId::new(&format!("mixed-comp-{}", i));
                    registry.get(&component_id).await
                });
                handles.push(handle);
            }

            // Unregistration tasks
            for i in 0..5 {
                let registry = Arc::clone(&registry);
                let handle = tokio::spawn(async move {
                    let component_id = ComponentId::new(&format!("mixed-comp-{}", i));
                    registry.unregister(&component_id).await
                });
                handles.push(handle);
            }

            // Wait for all tasks to complete
            for handle in handles {
                handle.await.unwrap();
            }

            let elapsed = start_time.elapsed();
            assert!(elapsed < Duration::from_secs(10)); // Should complete in reasonable time

            // Verify final state
            let components = registry.list().await;
            assert_eq!(components.len(), 15); // 20 registered - 5 unregistered = 15 remaining
        }
    }

    mod registry_statistics_tests {
        use super::*;

        #[tokio::test]
        async fn test_registration_statistics() {
            let registry = Arc::new(ComponentRegistry::new());
            
            // Initially empty
            let stats = registry.get_stats();
            assert_eq!(stats.total_components, 0);
            assert_eq!(stats.registration_count, 0);
            assert_eq!(stats.lookup_count, 0);
            assert_eq!(stats.lookup_errors, 0);

            // Register components
            let comp1 = Arc::new(RegistryTestComponent::new(ComponentId::new("stat-comp1"), Some("cap1")));
            let comp2 = Arc::new(RegistryTestComponent::new(ComponentId::new("stat-comp2"), Some("cap2")));

            registry.register(Arc::clone(&comp1)).await.unwrap();
            registry.register(Arc::clone(&comp2)).await.unwrap();

            let stats = registry.get_stats();
            assert_eq!(stats.total_components, 2);
            assert_eq!(stats.registration_count, 2);
        }

        #[tokio::test]
        async fn test_lookup_statistics() {
            let registry = Arc::new(ComponentRegistry::new());

            let comp = Arc::new(RegistryTestComponent::new(ComponentId::new("stats-comp"), Some("capability")));
            registry.register(Arc::clone(&comp)).await.unwrap();

            // Perform successful lookups
            registry.get(comp.id()).await.unwrap();
            registry.get(comp.id()).await.unwrap();

            // Perform failed lookups
            registry.get(&ComponentId::new("nonexistent")).await.unwrap_err();
            registry.get(&ComponentId::new("missing")).await.unwrap_err();

            let stats = registry.get_stats();
            assert_eq!(stats.lookup_count, 4); // 2 successful + 2 failed
            assert_eq!(stats.lookup_errors, 2); // 2 failed lookups
        }

        #[tokio::test]
        async fn test_capability_statistics() {
            let registry = Arc::new(ComponentRegistry::new());

            let comp1 = Arc::new(RegistryTestComponent::new(ComponentId::new("cap-comp1"), Some("network")));
            let comp2 = Arc::new(RegistryTestComponent::new(ComponentId::new("cap-comp2"), Some("storage")));
            let comp3 = Arc::new(RegistryTestComponent::new(ComponentId::new("cap-comp3"), Some("network")));

            registry.register(Arc::clone(&comp1)).await.unwrap();
            registry.register(Arc::clone(&comp2)).await.unwrap();
            registry.register(Arc::clone(&comp3)).await.unwrap();

            let stats = registry.get_stats();
            assert_eq!(stats.capability_count, 2); // "network" and "storage"
        }
    }

    mod performance_profile_tests {
        use super::*;

        #[tokio::test]
        async fn test_performance_profile_creation() {
            let registry = Arc::new(ComponentRegistry::new());
            let comp = Arc::new(RegistryTestComponent::new(ComponentId::new("perf-comp"), Some("capability")));

            registry.register(Arc::clone(&comp)).await.unwrap();

            // Get component entry to check performance profile
            if let Some(entry) = registry.components.get(comp.id()) {
                let profile = &entry.performance_profile;
                assert_eq!(profile.average_execution_time, Duration::from_millis(0));
                assert_eq!(profile.memory_usage, 0);
                assert_eq!(profile.cpu_usage, 0.0);
                assert_eq!(profile.throughput, 0.0);
                assert_eq!(profile.error_rate, 0.0);
            }
        }

        #[tokio::test]
        async fn test_security_context_creation() {
            let registry = Arc::new(ComponentRegistry::new());
            let comp = Arc::new(RegistryTestComponent::new(ComponentId::new("security-comp"), Some("capability")));

            registry.register(Arc::clone(&comp)).await.unwrap();

            // Get component entry to check security context
            if let Some(entry) = registry.components.get(comp.id()) {
                let security_context = &entry.security_context;
                assert_eq!(security_context.component_id, comp.id().clone());
                assert_eq!(security_context.isolation_level, IsolationLevel::Thread);
                assert_eq!(security_context.resource_limits.max_memory, 1024 * 1024 * 1024); // 1GB
                assert_eq!(security_context.resource_limits.max_cpu_percent, 50.0);
            }
        }
    }
}
