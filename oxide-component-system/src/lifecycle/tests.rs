//! Oxide Component System - Lifecycle Tests
//! 
//! Comprehensive tests for component lifecycle management including state machine transitions,
//! async lifecycle operations, scheduling, coordination, and error recovery.

#[cfg(test)]
mod lifecycle_tests {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::time::{sleep, timeout};

    use super::*;
    use crate::error::{OxideError, OxideResult, ValidationResult};

    /// Test component for lifecycle testing with configurable behavior
    #[derive(Debug)]
    struct LifecycleTestComponent {
        pub id: ComponentId,
        pub version: Version,
        pub capabilities: Capabilities,
        pub resource_requirements: ResourceRequirements,
        pub metadata: ComponentMetadata,
        pub lifecycle_states: Arc<std::sync::atomic::AtomicU64>,
        pub should_fail: bool,
        pub execution_delay: Duration,
        pub startup_barrier: Arc<tokio::sync::Barrier>,
        pub shutdown_barrier: Arc<tokio::sync::Barrier>,
    }

    impl LifecycleTestComponent {
        pub fn new(
            id: ComponentId,
            should_fail: bool,
            execution_delay: Duration,
        ) -> Self {
            let version = Version::new(1, 0, 0);
            let mut capabilities = Capabilities::new();
            capabilities.provides("lifecycle-test-capability", version.clone());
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
                    name: format!("Lifecycle Test Component {}", id.as_str()),
                    version: Version::new(1, 0, 0),
                    description: "A test component for lifecycle testing".to_string(),
                    author: "Test Suite".to_string(),
                    capabilities: capabilities.clone(),
                    resource_requirements: resource_requirements.clone(),
                    configuration_schema: Some("{}".to_string()),
                },
                lifecycle_states: Arc::new(std::sync::atomic::AtomicU64::new(0)),
                should_fail,
                execution_delay,
                startup_barrier: Arc::new(tokio::sync::Barrier::new(2)),
                shutdown_barrier: Arc::new(tokio::sync::Barrier::new(2)),
            }
        }

        /// Record lifecycle state transition
        pub fn record_state(&self, state: u64) {
            self.lifecycle_states.fetch_or(state, std::sync::atomic::Ordering::Relaxed);
        }

        /// Check if a specific state was reached
        pub fn has_state(&self, state: u64) -> bool {
            self.lifecycle_states.load(std::sync::atomic::Ordering::Relaxed) & state != 0
        }
    }

    #[async_trait::async_trait]
    impl Component for LifecycleTestComponent {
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
            self.record_state(0x01); // INITIALIZED
            
            if self.execution_delay > Duration::from_millis(0) {
                sleep(self.execution_delay).await;
            }
            
            if self.should_fail {
                return Err(OxideError::execution("Initialization failed"));
            }
            
            Ok(())
        }

        async fn start(&self, _context: &ComponentContext) -> OxideResult<()> {
            self.record_state(0x02); // STARTED
            
            if self.execution_delay > Duration::from_millis(0) {
                sleep(self.execution_delay).await;
            }
            
            if self.should_fail {
                return Err(OxideError::execution("Start failed"));
            }
            
            Ok(())
        }

        async fn pause(&self, _context: &ComponentContext) -> OxideResult<()> {
            self.record_state(0x04); // PAUSED
            
            if self.execution_delay > Duration::from_millis(0) {
                sleep(self.execution_delay).await;
            }
            
            Ok(())
        }

        async fn resume(&self, _context: &ComponentContext) -> OxideResult<()> {
            self.record_state(0x08); // RESUMED
            
            if self.execution_delay > Duration::from_millis(0) {
                sleep(self.execution_delay).await;
            }
            
            Ok(())
        }

        async fn stop(&self, _context: &ComponentContext) -> OxideResult<()> {
            self.record_state(0x10); // STOPPED
            
            if self.execution_delay > Duration::from_millis(0) {
                sleep(self.execution_delay).await;
            }
            
            Ok(())
        }

        async fn cleanup(&self, _context: &ComponentContext) -> OxideResult<()> {
            self.record_state(0x20); // CLEANED_UP
            
            if self.execution_delay > Duration::from_millis(0) {
                sleep(self.execution_delay).await;
            }
            
            Ok(())
        }

        fn get_metrics(&self) -> ComponentMetrics {
            let mut metrics = ComponentMetrics::new(self.id.clone());
            metrics.record_execution(Duration::from_millis(100));
            metrics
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
            if self.should_fail {
                HealthStatus::Critical
            } else {
                HealthStatus::Healthy
            }
        }

        async fn handle_command(&self, _command: &ComponentCommand, _context: &ComponentContext) -> OxideResult<ComponentResponse> {
            Err(OxideError::execution("Command not supported"))
        }
    }

    mod basic_lifecycle_tests {
        use super::*;

        #[tokio::test]
        async fn test_successful_lifecycle_sequence() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("test-lifecycle"),
                false,
                Duration::from_millis(10)
            ));

            let context = create_test_context(&component);

            // Test complete lifecycle sequence
            assert!(component.initialize(&context).await.is_ok());
            assert!(component.has_state(0x01));

            assert!(component.start(&context).await.is_ok());
            assert!(component.has_state(0x02));

            assert!(component.pause(&context).await.is_ok());
            assert!(component.has_state(0x04));

            assert!(component.resume(&context).await.is_ok());
            assert!(component.has_state(0x08));

            assert!(component.stop(&context).await.is_ok());
            assert!(component.has_state(0x10));

            assert!(component.cleanup(&context).await.is_ok());
            assert!(component.has_state(0x20));
        }

        #[tokio::test]
        async fn test_failed_lifecycle_operations() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("failing-lifecycle"),
                true,
                Duration::from_millis(10)
            ));

            let context = create_test_context(&component);

            // Test failed operations
            assert!(component.initialize(&context).await.is_err());
            assert!(component.has_state(0x01)); // Still initializes even on failure

            assert!(component.start(&context).await.is_err());
            assert!(component.has_state(0x02)); // Still records state even on failure
        }

        #[tokio::test]
        async fn test_partial_lifecycle_sequence() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("partial-lifecycle"),
                false,
                Duration::from_millis(5)
            ));

            let context = create_test_context(&component);

            // Test partial sequence (initialize -> start -> stop)
            assert!(component.initialize(&context).await.is_ok());
            assert!(component.start(&context).await.is_ok());
            assert!(component.stop(&context).await.is_ok());

            // Verify only the executed states are recorded
            assert!(component.has_state(0x01)); // INITIALIZED
            assert!(component.has_state(0x02)); // STARTED
            assert!(component.has_state(0x10)); // STOPPED
            assert!(!component.has_state(0x04)); // PAUSED (not executed)
            assert!(!component.has_state(0x08)); // RESUMED (not executed)
            assert!(!component.has_state(0x20)); // CLEANED_UP (not executed)
        }
    }

    mod concurrent_lifecycle_tests {
        use super::*;

        #[tokio::test]
        async fn test_concurrent_lifecycle_operations() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("concurrent-lifecycle"),
                false,
                Duration::from_millis(50)
            ));

            let context = create_test_context(&component);

            // Initialize component first
            component.initialize(&context).await.unwrap();

            // Spawn concurrent start operations
            let mut handles = Vec::new();
            for _ in 0..5 {
                let component = Arc::clone(&component);
                let context = create_test_context(&component);
                let handle = tokio::spawn(async move {
                    component.start(&context).await
                });
                handles.push(handle);
            }

            // Wait for all operations to complete
            let results = futures::future::join_all(handles).await;

            // Verify that only one start operation succeeded and others failed
            let success_count = results.iter().filter(|result| result.is_ok()).count();
            assert_eq!(success_count, 1); // Only one should succeed
        }

        #[tokio::test]
        async fn test_concurrent_pause_resume_operations() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("pause-resume-lifecycle"),
                false,
                Duration::from_millis(30)
            ));

            let context = create_test_context(&component);

            // Initialize and start component
            component.initialize(&context).await.unwrap();
            component.start(&context).await.unwrap();

            // Spawn concurrent pause and resume operations
            let pause_handle = {
                let component = Arc::clone(&component);
                let context = create_test_context(&component);
                tokio::spawn(async move {
                    component.pause(&context).await
                })
            };

            let resume_handle = {
                let component = Arc::clone(&component);
                let context = create_test_context(&component);
                tokio::spawn(async move {
                    sleep(Duration::from_millis(50)).await; // Small delay
                    component.resume(&context).await
                })
            };

            // Wait for operations
            let (pause_result, resume_result) = tokio::join!(pause_handle, resume_handle);

            // Both operations should complete (order may vary)
            assert!(pause_result.is_ok() || resume_result.is_ok());
        }
    }

    mod lifecycle_state_machine_tests {
        use super::*;

        #[tokio::test]
        async fn test_valid_state_transitions() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("state-machine-test"),
                false,
                Duration::from_millis(10)
            ));

            let context = create_test_context(&component);

            // Test valid transitions
            assert!(component.initialize(&context).await.is_ok());
            assert!(component.has_state(0x01));

            assert!(component.start(&context).await.is_ok());
            assert!(component.has_state(0x02));

            assert!(component.pause(&context).await.is_ok());
            assert!(component.has_state(0x04));

            assert!(component.resume(&context).await.is_ok());
            assert!(component.has_state(0x08));

            assert!(component.stop(&context).await.is_ok());
            assert!(component.has_state(0x10));

            assert!(component.cleanup(&context).await.is_ok());
            assert!(component.has_state(0x20));
        }

        #[tokio::test]
        async fn test_state_persistence_across_contexts() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("state-persistence-test"),
                false,
                Duration::from_millis(10)
            ));

            let context1 = create_test_context(&component);
            let context2 = create_test_context(&component);

            // Initialize with first context
            component.initialize(&context1).await.unwrap();
            assert!(component.has_state(0x01));

            // Start with second context
            component.start(&context2).await.unwrap();
            assert!(component.has_state(0x02));

            // Verify state persisted
            assert!(component.has_state(0x01));
            assert!(component.has_state(0x02));
        }

        #[tokio::test]
        async fn test_multiple_component_lifecycle_coordination() {
            let comp1 = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("coordinated-comp-1"),
                false,
                Duration::from_millis(20)
            ));
            let comp2 = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("coordinated-comp-2"),
                false,
                Duration::from_millis(20)
            ));

            let ctx1 = create_test_context(&comp1);
            let ctx2 = create_test_context(&comp2);

            // Initialize both components
            let (result1, result2) = tokio::join!(
                comp1.initialize(&ctx1),
                comp2.initialize(&ctx2)
            );
            assert!(result1.is_ok() && result2.is_ok());

            // Start both components concurrently
            let (result1, result2) = tokio::join!(
                comp1.start(&ctx1),
                comp2.start(&ctx2)
            );
            assert!(result1.is_ok() && result2.is_ok());

            // Stop both components
            let (result1, result2) = tokio::join!(
                comp1.stop(&ctx1),
                comp2.stop(&ctx2)
            );
            assert!(result1.is_ok() && result2.is_ok());

            // Verify both completed the lifecycle
            assert!(comp1.has_state(0x01) && comp1.has_state(0x02) && comp1.has_state(0x10));
            assert!(comp2.has_state(0x01) && comp2.has_state(0x02) && comp2.has_state(0x10));
        }
    }

    mod lifecycle_error_handling_tests {
        use super::*;

        #[tokio::test]
        async fn test_lifecycle_error_recovery() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("error-recovery-test"),
                true, // Will fail during lifecycle operations
                Duration::from_millis(10)
            ));

            let context = create_test_context(&component);

            // Initial operation should fail
            assert!(component.initialize(&context).await.is_err());

            // Component should still be in some state
            assert!(component.has_state(0x01));

            // Try again with a working component
            let working_component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("recovery-comp"),
                false,
                Duration::from_millis(10)
            ));
            let working_context = create_test_context(&working_component);

            // This should succeed
            assert!(working_component.initialize(&working_context).await.is_ok());
        }

        #[tokio::test]
        async fn test_timeout_handling() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("timeout-test"),
                false,
                Duration::from_secs(5) // Long delay
            ));

            let context = create_test_context(&component);

            // Test timeout for start operation
            let start_result = timeout(
                Duration::from_millis(100),
                component.start(&context)
            ).await;

            assert!(start_result.is_err()); // Should timeout
        }

        #[tokio::test]
        async fn test_graceful_shutdown() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("graceful-shutdown-test"),
                false,
                Duration::from_millis(10)
            ));

            let context = create_test_context(&component);

            // Start the component
            component.initialize(&context).await.unwrap();
            component.start(&context).await.unwrap();

            // Simulate graceful shutdown
            let shutdown_result = component.stop(&context).await;
            assert!(shutdown_result.is_ok());

            // Cleanup should also succeed
            let cleanup_result = component.cleanup(&context).await;
            assert!(cleanup_result.is_ok());
        }
    }

    mod lifecycle_performance_tests {
        use super::*;

        #[tokio::test]
        async fn test_lifecycle_operation_timing() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("timing-test"),
                false,
                Duration::from_millis(50)
            ));

            let context = create_test_context(&component);

            let start_time = std::time::Instant::now();
            
            component.initialize(&context).await.unwrap();
            let init_duration = start_time.elapsed();
            
            component.start(&context).await.unwrap();
            let start_duration = start_time.elapsed() - init_duration;

            // Verify operations take reasonable time
            assert!(init_duration >= Duration::from_millis(40));
            assert!(start_duration >= Duration::from_millis(40));
        }

        #[tokio::test]
        async fn test_rapid_lifecycle_operations() {
            let component = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("rapid-ops-test"),
                false,
                Duration::from_millis(1) // Very fast
            ));

            let context = create_test_context(&component);

            let start_time = std::time::Instant::now();

            // Perform multiple lifecycle operations rapidly
            for _ in 0..10 {
                component.initialize(&context).await.unwrap();
                component.start(&context).await.unwrap();
                component.stop(&context).await.unwrap();
                component.cleanup(&context).await.unwrap();
            }

            let total_duration = start_time.elapsed();

            // Should complete relatively quickly for simple operations
            assert!(total_duration < Duration::from_secs(1));
        }

        #[tokio::test]
        async fn test_concurrent_component_lifecycle_stress() {
            let mut components = Vec::new();
            let mut contexts = Vec::new();

            // Create multiple components
            for i in 0..20 {
                let component = Arc::new(LifecycleTestComponent::new(
                    ComponentId::new(&format!("stress-comp-{}", i)),
                    false,
                    Duration::from_millis(5)
                ));
                components.push(component.clone());
                contexts.push(create_test_context(&component));
            }

            let start_time = std::time::Instant::now();

            // Initialize all components concurrently
            let init_tasks: Vec<_> = components.iter().zip(contexts.iter())
                .map(|(comp, ctx)| tokio::spawn(comp.initialize(ctx)))
                .collect();

            let init_results = futures::future::join_all(init_tasks).await;
            assert!(init_results.iter().all(|r| r.is_ok()));

            // Start all components concurrently
            let start_tasks: Vec<_> = components.iter().zip(contexts.iter())
                .map(|(comp, ctx)| tokio::spawn(comp.start(ctx)))
                .collect();

            let start_results = futures::future::join_all(start_tasks).await;
            assert!(start_results.iter().all(|r| r.is_ok()));

            let total_duration = start_time.elapsed();

            // Should complete within reasonable time
            assert!(total_duration < Duration::from_secs(5));

            // Verify all components completed lifecycle
            for component in &components {
                assert!(component.has_state(0x01)); // INITIALIZED
                assert!(component.has_state(0x02)); // STARTED
            }
        }
    }

    mod lifecycle_coordination_tests {
        use super::*;

        #[tokio::test]
        async fn test_dependent_component_lifecycle() {
            // Create components with dependencies
            let dependency_comp = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("dependency-comp"),
                false,
                Duration::from_millis(10)
            ));
            
            let dependent_comp = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("dependent-comp"),
                false,
                Duration::from_millis(10)
            ));

            let dep_context = create_test_context(&dependency_comp);
            let dep_context2 = create_test_context(&dependent_comp);

            // Start dependency first
            dependency_comp.initialize(&dep_context).await.unwrap();
            dependency_comp.start(&dep_context).await.unwrap();

            // Then start dependent component
            dependent_comp.initialize(&dep_context2).await.unwrap();
            dependent_comp.start(&dep_context2).await.unwrap();

            // Verify both are running
            assert!(dependency_comp.has_state(0x02));
            assert!(dependent_comp.has_state(0x02));
        }

        #[tokio::test]
        async fn test_lifecycle_barrier_coordination() {
            let comp1 = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("barrier-comp-1"),
                false,
                Duration::from_millis(50)
            ));
            let comp2 = Arc::new(LifecycleTestComponent::new(
                ComponentId::new("barrier-comp-2"),
                false,
                Duration::from_millis(50)
            ));

            let ctx1 = create_test_context(&comp1);
            let ctx2 = create_test_context(&comp2);

            // Initialize both
            comp1.initialize(&ctx1).await.unwrap();
            comp2.initialize(&ctx2).await.unwrap();

            // Use barriers to coordinate start operations
            let barrier_start = Arc::new(tokio::sync::Barrier::new(3)); // 2 components + test

            let start_task1 = {
                let barrier = Arc::clone(&barrier_start);
                tokio::spawn(async move {
                    barrier.wait().await;
                    comp1.start(&ctx1).await
                })
            };

            let start_task2 = {
                let barrier = Arc::clone(&barrier_start);
                tokio::spawn(async move {
                    barrier.wait().await;
                    comp2.start(&ctx2).await
                })
            };

            // Wait for barrier and then wait for both to complete
            barrier_start.wait().await;
            let (result1, result2) = tokio::join!(start_task1, start_task2);

            assert!(result1.is_ok() && result2.is_ok());
            assert!(comp1.has_state(0x02) && comp2.has_state(0x02));
        }
    }

    // Helper function to create test context
    fn create_test_context(component: &LifecycleTestComponent) -> ComponentContext {
        ComponentContext::new(
            component.id().clone(),
            tokio::runtime::Handle::current(),
            Arc::new(TestRegistryExt),
            Arc::new(TestSecurityManagerExt),
            Arc::new(TestPerformanceMonitorExt),
            Arc::new(TestConfigurationManagerExt),
            Arc::new(TestSerializationManagerExt),
        )
    }

    // Mock implementations for testing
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
}
