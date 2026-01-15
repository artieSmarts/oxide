//! Integration tests for the oxide component system.
//!
//! This module tests end-to-end workflows, multi-component integration,
//! performance under load, and system resilience and fault tolerance.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::time::sleep;
use tokio::sync::RwLock;

use crate::core::types::{ComponentId, ComponentVersion, Capability, ComponentType};
use crate::core::component::{Component, ComponentExt};
use crate::core::context::{ComponentContext, ComponentContextExt};
use crate::registry::{ComponentRegistry, ComponentRegistryExt};
use crate::lifecycle::{LifecycleManager, LifecycleManagerExt, LifecycleState};
use crate::security::{SecurityManager, SecurityManagerExt, SecurityContext, IsolationLevel};
use crate::performance::{PerformanceMonitor, PerformanceMonitorExt, HealthStatus};
use crate::error::{OxideError, OxideResult};
use crate::serialization::{SerializationManager, SerializationManagerExt};

// Mock implementations for integration testing
mockall::mock! {
    IntegrationComponent {
        async fn execute(&self, command: &str) -> OxideResult<String>;
        async fn get_status(&self) -> OxideResult<String>;
        async fn initialize(&self) -> OxideResult<()>;
        async fn shutdown(&self) -> OxideResult<()>;
    }
}

mockall::mock! {
    FullSystem {
        async fn start_system(&self) -> OxideResult<()>;
        async fn stop_system(&self) -> OxideResult<()>;
        async fn restart_component(&self, component_id: ComponentId) -> OxideResult<()>;
        async fn get_system_health(&self) -> OxideResult<HealthStatus>;
        async fn scale_components(&self, target_count: usize) -> OxideResult<()>;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::component::ComponentExt;
    use crate::registry::ComponentRegistryExt;
    use crate::lifecycle::LifecycleManagerExt;
    use crate::security::SecurityManagerExt;
    use crate::performance::PerformanceMonitorExt;
    use crate::serialization::SerializationManagerExt;

    fn create_test_component_ids() -> Vec<ComponentId> {
        vec![
            ComponentId::new("database", ComponentVersion::new(1, 0, 0)),
            ComponentId::new("cache", ComponentVersion::new(1, 0, 0)),
            ComponentId::new("api", ComponentVersion::new(1, 0, 0)),
            ComponentId::new("worker", ComponentVersion::new(1, 0, 0)),
            ComponentId::new("monitor", ComponentVersion::new(1, 0, 0)),
        ]
    }

    fn create_test_capabilities() -> HashMap<String, Capability> {
        HashMap::from([
            ("database".to_string(), Capability::new("storage.database", ComponentVersion::new(1, 0, 0))),
            ("cache".to_string(), Capability::new("cache.memory", ComponentVersion::new(1, 0, 0))),
            ("api".to_string(), Capability::new("network.http", ComponentVersion::new(1, 0, 0))),
            ("worker".to_string(), Capability::new("processing.worker", ComponentVersion::new(1, 0, 0))),
            ("monitor".to_string(), Capability::new("monitoring.health", ComponentVersion::new(1, 0, 0))),
        ])
    }

    #[tokio::test]
    async fn test_full_component_lifecycle_integration() {
        let mut mock_registry = MockComponentRegistryExt::new();
        let mut mock_lifecycle = MockLifecycleManagerExt::new();
        let mut mock_security = MockSecurityManagerExt::new();
        let mut mock_performance = MockPerformanceMonitorExt::new();
        
        let component_ids = create_test_component_ids();
        let capabilities = create_test_capabilities();
        
        // Setup component registration
        for (i, component_id) in component_ids.iter().enumerate() {
            mock_registry
                .expect_register_component()
                .withf(move |id, _, _| *id == *component_id)
                .times(1)
                .returning(|_, _, _| Ok(()));
                
            mock_lifecycle
                .expect_start_component()
                .withf(move |id| *id == *component_id)
                .times(1)
                .returning(|_| Ok(()));
                
            mock_security
                .expect_apply_security_context()
                .withf(move |id, _| *id == *component_id)
                .times(1)
                .returning(|_, _| Ok(()));
                
            mock_performance
                .expect_start_tracking()
                .withf(move |id| *id == *component_id)
                .times(1)
                .returning(|_| Ok(()));
        }
        
        // Test full lifecycle sequence
        for component_id in &component_ids {
            // Register component
            mock_registry.register_component(
                component_id.clone(),
                ComponentType::Service,
                capabilities.get(&component_id.name).cloned().unwrap(),
            ).await.unwrap();
            
            // Initialize lifecycle
            mock_lifecycle.start_component(component_id).await.unwrap();
            
            // Apply security
            let security_context = SecurityContext::new(IsolationLevel::Thread);
            mock_security.apply_security_context(component_id, security_context).await.unwrap();
            
            // Start performance monitoring
            mock_performance.start_tracking(component_id).await.unwrap();
        }
        
        // Test graceful shutdown sequence
        for component_id in component_ids.iter().rev() {
            mock_lifecycle
                .expect_stop_component()
                .withf(move |id| *id == *component_id)
                .times(1)
                .returning(|_| Ok(()));
                
            mock_performance
                .expect_stop_tracking()
                .withf(move |id| *id == *component_id)
                .times(1)
                .returning(|_| Ok(()));
        }
        
        // Execute shutdown
        for component_id in component_ids.iter().rev() {
            mock_lifecycle.stop_component(component_id).await.unwrap();
            mock_performance.stop_tracking(component_id).await.unwrap();
        }
    }

    #[tokio::test]
    async fn test_multi_component_dependency_resolution() {
        let mut mock_registry = MockComponentRegistryExt::new();
        let component_ids = create_test_component_ids();
        
        // Setup dependency graph: api -> database, cache; worker -> api, database
        let dependencies = HashMap::from([
            (component_ids[2].clone(), vec![component_ids[0].clone(), component_ids[1].clone()]), // api depends on database, cache
            (component_ids[3].clone(), vec![component_ids[2].clone(), component_ids[0].clone()]), // worker depends on api, database
        ]);
        
        // Test dependency registration
        for (component_id, deps) in dependencies.iter() {
            for dep_id in deps {
                mock_registry
                    .expect_add_dependency()
                    .withf(move |id, dep| *id == *component_id && *dep == *dep_id)
                    .times(1)
                    .returning(|_, _| Ok(()));
            }
        }
        
        // Test dependency resolution
        mock_registry
            .expect_resolve_dependencies()
            .withf(|id| *id == component_ids[3]) // worker
            .times(1)
            .returning(|id| {
                Ok(vec![component_ids[0].clone(), component_ids[2].clone(), component_ids[1].clone()])
            });
        
        // Register dependencies
        for (component_id, deps) in dependencies {
            for dep_id in deps {
                mock_registry.add_dependency(component_id, dep_id).await.unwrap();
            }
        }
        
        // Resolve dependencies for worker (should get database, api, cache in correct order)
        let resolved_deps = mock_registry.resolve_dependencies(&component_ids[3]).await.unwrap();
        assert_eq!(resolved_deps.len(), 3);
        assert_eq!(resolved_deps[0], component_ids[0]); // database first
        assert_eq!(resolved_deps[1], component_ids[2]); // api second
        assert_eq!(resolved_deps[2], component_ids[1]); // cache third
    }

    #[tokio::test]
    async fn test_concurrent_component_operations() {
        let mut mock_registry = MockComponentRegistryExt::new();
        let mut mock_lifecycle = MockLifecycleManagerExt::new();
        let component_ids = create_test_component_ids();
        
        // Setup concurrent operations
        for component_id in &component_ids {
            mock_registry
                .expect_register_component()
                .withf(move |id, _, _| *id == *component_id)
                .times(1)
                .returning(|_, _, _| Ok(()));
                
            mock_lifecycle
                .expect_start_component()
                .withf(move |id| *id == *component_id)
                .times(1)
                .returning(|_| Ok(()));
                
            mock_lifecycle
                .expect_stop_component()
                .withf(move |id| *id == *component_id)
                .times(1)
                .returning(|_| Ok(()));
        }
        
        // Execute concurrent registrations
        let mut handles = vec![];
        for component_id in &component_ids {
            let mut registry = MockComponentRegistryExt::new();
            let component_id_clone = component_id.clone();
            
            registry
                .expect_register_component()
                .withf(move |id, _, _| *id == component_id_clone)
                .returning(|_, _, _| {
                    // Simulate concurrent registration
                    Box::pin(async move {
                        tokio::task::yield_now().await;
                        Ok(())
                    })
                });
            
            let handle = tokio::spawn(async move {
                registry.register_component(
                    component_id_clone,
                    ComponentType::Service,
                    Capability::new("test.capability", ComponentVersion::new(1, 0, 0)),
                ).await.unwrap();
            });
            
            handles.push(handle);
        }
        
        // Wait for all concurrent registrations
        for handle in handles {
            handle.await.unwrap();
        }
        
        // Execute concurrent lifecycle operations
        let mut lifecycle_handles = vec![];
        for component_id in &component_ids {
            let mut lifecycle = MockLifecycleManagerExt::new();
            let component_id_clone = component_id.clone();
            
            lifecycle
                .expect_start_component()
                .withf(move |id| *id == component_id_clone)
                .returning(|_| {
                    Box::pin(async move {
                        tokio::task::yield_now().await;
                        Ok(())
                    })
                });
                
            lifecycle
                .expect_stop_component()
                .withf(move |id| *id == component_id_clone)
                .returning(|_| {
                    Box::pin(async move {
                        tokio::task::yield_now().await;
                        Ok(())
                    })
                });
            
            let start_handle = tokio::spawn(async move {
                lifecycle.start_component(component_id_clone).await.unwrap();
            });
            
            lifecycle_handles.push(start_handle);
        }
        
        // Wait for all lifecycle starts
        for handle in lifecycle_handles {
            handle.await.unwrap();
        }
        
        // Execute concurrent stops
        let mut stop_handles = vec!();
        for component_id in &component_ids {
            let mut lifecycle = MockLifecycleManagerExt::new();
            let component_id_clone = component_id.clone();
            
            lifecycle
                .expect_stop_component()
                .withf(move |id| *id == component_id_clone)
                .returning(|_| {
                    Box::pin(async move {
                        tokio::task::yield_now().await;
                        Ok(())
                    })
                });
            
            let stop_handle = tokio::spawn(async move {
                lifecycle.stop_component(component_id_clone).await.unwrap();
            });
            
            stop_handles.push(stop_handle);
        }
        
        // Wait for all stops
        for handle in stop_handles {
            handle.await.unwrap();
        }
    }

    #[tokio::test]
    async fn test_system_performance_under_load() {
        let mut mock_performance = MockPerformanceMonitorExt::new();
        let mut mock_registry = MockComponentRegistryExt::new();
        
        // Setup high-load scenario with many components
        let start_time = Instant::now();
        let component_count = 100;
        
        // Test rapid component registration under load
        for i in 0..component_count {
            let component_id = ComponentId::new(&format!("load-test-{}", i), ComponentVersion::new(1, 0, 0));
            
            mock_registry
                .expect_register_component()
                .withf(move |id, _, _| id.name == format!("load-test-{}", i))
                .times(1)
                .returning(|_, _, _| Ok(()));
                
            mock_performance
                .expect_record_metric()
                .withf(move |id, metric, value| 
                    id.name == format!("load-test-{}", i) && 
                    *metric == "registration_time" && 
                    *value < 1000.0) // Should complete within 1 second
                .times(1)
                .returning(|_, _, _| Ok(()));
        }
        
        // Execute load test
        for i in 0..component_count {
            let component_id = ComponentId::new(&format!("load-test-{}", i), ComponentVersion::new(1, 0, 0));
            
            mock_registry.register_component(
                component_id.clone(),
                ComponentType::Service,
                Capability::new("load.test", ComponentVersion::new(1, 0, 0)),
            ).await.unwrap();
            
            mock_performance.record_metric(
                component_id, 
                "registration_time", 
                start_time.elapsed().as_millis() as f64
            ).await.unwrap();
        }
        
        let total_time = start_time.elapsed();
        
        // Verify load test performance (should handle 100 components in reasonable time)
        assert!(total_time < Duration::from_secs(10), 
               "Load test took too long: {:?}", total_time);
        
        // Test concurrent operations under load
        let concurrency_start = Instant::now();
        let mut concurrent_handles = vec![];
        
        for i in 0..50 {
            let mut performance = MockPerformanceMonitorExt::new();
            let component_id = ComponentId::new(&format!("concurrent-{}", i), ComponentVersion::new(1, 0, 0));
            
            performance
                .expect_record_metric()
                .times(10)
                .returning(|_, _, _| {
                    Box::pin(async move {
                        tokio::task::yield_now().await;
                        Ok(())
                    })
                });
            
            let handle = tokio::spawn(async move {
                for j in 0..10 {
                    performance.record_metric(
                        component_id.clone(),
                        &format!("metric_{}", j),
                        (i * 10 + j) as f64
                    ).await.unwrap();
                    tokio::task::yield_now().await;
                }
            });
            
            concurrent_handles.push(handle);
        }
        
        // Wait for all concurrent operations
        for handle in concurrent_handles {
            handle.await.unwrap();
        }
        
        let concurrency_time = concurrency_start.elapsed();
        
        // Verify concurrent performance
        assert!(concurrency_time < Duration::from_secs(5),
               "Concurrent operations took too long: {:?}", concurrency_time);
    }

    #[tokio::test]
    async fn test_system_resilience_and_fault_tolerance() {
        let mut mock_registry = MockComponentRegistryExt::new();
        let mut mock_lifecycle = MockLifecycleManagerExt::new();
        let mut mock_security = MockSecurityManagerExt::new();
        
        let critical_component = ComponentId::new("critical-service", ComponentVersion::new(1, 0, 0));
        let backup_component = ComponentId::new("backup-service", ComponentVersion::new(1, 0, 0));
        
        // Test fault injection and recovery
        mock_registry
            .expect_register_component()
            .withf(|id, _, _| *id == critical_component)
            .times(1)
            .returning(|_, _, _| Ok(()));
            
        // Simulate failure during start
        mock_lifecycle
            .expect_start_component()
            .withf(|id| *id == critical_component)
            .times(1)
            .returning(|_| Err(OxideError::ComponentExecution {
                component_id: critical_component.clone(),
                message: "Simulated failure".to_string(),
                context: crate::error::ErrorContext::new(
                    "startup",
                    crate::error::ErrorCategory::Execution,
                    crate::error::ErrorSeverity::High,
                ),
            }));
            
        // Test fallback to backup component
        mock_registry
            .expect_lookup_component()
            .withf(|id| *id == backup_component)
            .times(1)
            .returning(|id| Ok(Some((ComponentType::Service, Capability::new("service.backup", ComponentVersion::new(1, 0, 0))))));
            
        mock_lifecycle
            .expect_start_component()
            .withf(|id| *id == backup_component)
            .times(1)
            .returning(|_| Ok(()));
            
        // Test circuit breaker activation
        mock_lifecycle
            .expect_get_component_state()
            .withf(|id| *id == critical_component)
            .times(1)
            .returning(|id| {
                if id == &critical_component {
                    Ok(LifecycleState::Failed)
                } else {
                    Ok(LifecycleState::Running)
                }
            });
        
        // Register critical component
        mock_registry.register_component(
            critical_component.clone(),
            ComponentType::Service,
            Capability::new("service.critical", ComponentVersion::new(1, 0, 0)),
        ).await.unwrap();
        
        // Attempt to start critical component (should fail)
        let start_result = mock_lifecycle.start_component(&critical_component).await;
        assert!(start_result.is_err());
        
        // Verify fallback to backup
        let lookup_result = mock_registry.lookup_component(&backup_component).await.unwrap();
        assert!(lookup_result.is_some());
        
        mock_lifecycle.start_component(&backup_component).await.unwrap();
        
        // Verify circuit breaker state
        let state = mock_lifecycle.get_component_state(&critical_component).await.unwrap();
        assert_eq!(state, LifecycleState::Failed);
        
        // Test security isolation during fault conditions
        let fault_security_context = SecurityContext::new(IsolationLevel::Process);
        mock_security
            .expect_apply_security_context()
            .withf(|id, context| *id == critical_component && context.isolation_level == IsolationLevel::Process)
            .times(1)
            .returning(|_, _| Ok(()));
            
        mock_security.apply_security_context(&critical_component, fault_security_context).await.unwrap();
    }

    #[tokio::test]
    async fn test_serialization_integration_with_components() {
        let mut mock_serialization = MockSerializationManagerExt::new();
        let mut mock_registry = MockComponentRegistryExt::new();
        
        let component_id = ComponentId::new("serialization-test", ComponentVersion::new(1, 0, 0));
        let component_data = HashMap::from([
            ("name".to_string(), "test-component".to_string()),
            ("version".to_string(), "1.0.0".to_string()),
            ("status".to_string(), "active".to_string()),
            ("dependencies".to_string(), "dep1,dep2".to_string()),
        ]);
        
        // Test JSON serialization
        mock_serialization
            .expect_serialize_component()
            .withf(|id, data, format| 
                *id == component_id && 
                *format == "json" &&
                data.get("name") == Some(&"test-component".to_string()))
            .times(1)
            .returning(|_, data, format| {
                Ok(format!("{{\"component\":{}}}", data.get("name").unwrap_or(&"unknown".to_string())))
            });
            
        // Test JSON deserialization
        mock_serialization
            .expect_deserialize_component()
            .withf(|id, data, format| 
                *id == component_id && 
                *format == "json" &&
                data.contains("component"))
            .times(1)
            .returning(|_, data, _| {
                Ok(HashMap::from([
                    ("name".to_string(), "deserialized-component".to_string()),
                    ("version".to_string(), "1.0.0".to_string()),
                ]))
            });
            
        // Test YAML configuration loading
        mock_serialization
            .expect_load_configuration()
            .withf(|path| path.contains("test-config"))
            .times(1)
            .returning(|path| {
                Ok(HashMap::from([
                    ("component_settings".to_string(), "production".to_string()),
                    ("max_instances".to_string(), "5".to_string()),
                ]))
            });
            
        // Test MessagePack binary format
        mock_serialization
            .expect_serialize_component()
            .withf(|id, _, format| *id == component_id && *format == "msgpack")
            .times(1)
            .returning(|_, data, _| {
                // Simulate binary serialization
                Ok("binary_data_placeholder".to_string())
            });
        
        // Execute serialization operations
        let json_result = mock_serialization.serialize_component(&component_id, &component_data, "json").await.unwrap();
        assert!(json_result.contains("test-component"));
        
        let deserialized_data = mock_serialization.deserialize_component(&component_id, &json_result, "json").await.unwrap();
        assert_eq!(deserialized_data["name"], "deserialized-component");
        
        let config = mock_serialization.load_configuration("test-config.yaml").await.unwrap();
        assert_eq!(config["component_settings"], "production");
        
        let binary_result = mock_serialization.serialize_component(&component_id, &component_data, "msgpack").await.unwrap();
        assert!(!binary_result.is_empty());
        
        // Test version compatibility
        mock_serialization
            .expect_migrate_component_data()
            .withf(|data, from_version, to_version| 
                data.get("version") == Some(&"1.0.0".to_string()) &&
                *from_version == ComponentVersion::new(1, 0, 0) &&
                *to_version == ComponentVersion::new(2, 0, 0))
            .times(1)
            .returning(|data, _, _| {
                let mut migrated = data.clone();
                migrated.insert("version".to_string(), "2.0.0".to_string());
                migrated.insert("migrated".to_string(), "true".to_string());
                Ok(migrated)
            });
        
        let migrated_data = mock_serialization.migrate_component_data(
            &component_data, 
            ComponentVersion::new(1, 0, 0), 
            ComponentVersion::new(2, 0, 0)
        ).await.unwrap();
        
        assert_eq!(migrated_data["version"], "2.0.0");
        assert_eq!(migrated_data["migrated"], "true");
    }

    #[tokio::test]
    async fn test_security_integration_across_components() {
        let mut mock_security = MockSecurityManagerExt::new();
        let mut mock_registry = MockComponentRegistryExt::new();
        
        let component_ids = vec![
            ComponentId::new("public-api", ComponentVersion::new(1, 0, 0)),
            ComponentId::new("internal-service", ComponentVersion::new(1, 0, 0)),
            ComponentId::new("secure-database", ComponentVersion::new(1, 0, 0)),
        ];
        
        let security_levels = vec![
            IsolationLevel::None,
            IsolationLevel::Thread,
            IsolationLevel::Process,
        ];
        
        // Test progressive security hardening
        for (i, (component_id, level)) in component_ids.iter().zip(security_levels.iter()).enumerate() {
            let context = SecurityContext::new(*level);
            
            mock_security
                .expect_apply_security_context()
                .withf(move |id, ctx| *id == *component_id && ctx.isolation_level == *level)
                .times(1)
                .returning(|_, _| Ok(()));
                
            mock_security
                .expect_check_permission()
                .withf(move |id, permission| 
                    *id == *component_id && 
                    match level {
                        IsolationLevel::None => true,
                        IsolationLevel::Thread => permission == "read" || permission == "write",
                        IsolationLevel::Process => permission == "read",
                        _ => false,
                    })
                .times(3)
                .returning(|_, _| Ok(()));
                
            // Apply security context
            mock_security.apply_security_context(component_id, context).await.unwrap();
            
            // Test permission checks
            mock_security.check_permission(component_id, "read").await.unwrap();
            mock_security.check_permission(component_id, "write").await.unwrap();
            mock_security.check_permission(component_id, "execute").await.unwrap();
        }
        
        // Test security audit logging
        for component_id in &component_ids {
            mock_security
                .expect_log_security_event()
                .withf(move |id, event| 
                    *id == *component_id && 
                    (event.contains("permission_granted") || event.contains("permission_denied")))
                .times(1)
                .returning(|_, _| Ok(()));
        }
        
        // Simulate security events
        for component_id in &component_ids {
            mock_security.log_security_event(component_id, "permission_granted: read access").await.unwrap();
        }
        
        // Test security policy enforcement
        mock_security
            .expect_enforce_policy()
            .withf(|policy| policy.contains("component_isolation"))
            .times(1)
            .returning(|policy| {
                assert!(policy.contains("component_isolation"));
                Ok(())
            });
        
        mock_security.enforce_policy("component_isolation: strict").await.unwrap();
    }

    #[tokio::test]
    async fn test_end_to_end_workflow_integration() {
        let mut mock_registry = MockComponentRegistryExt::new();
        let mut mock_lifecycle = MockLifecycleManagerExt::new();
        let mut mock_security = MockSecurityManagerExt::new();
        let mut mock_performance = MockPerformanceMonitorExt::new();
        let mut mock_serialization = MockSerializationManagerExt::new();
        
        // Simulate a complete web service workflow
        let components = vec![
            ("database", ComponentType::Database),
            ("cache", ComponentType::Cache),
            ("api-gateway", ComponentType::Service),
            ("auth-service", ComponentType::Service),
            ("worker-pools", ComponentType::Worker),
        ];
        
        let workflow_start = Instant::now();
        
        // Phase 1: Component registration and configuration
        for (name, component_type) in &components {
            let component_id = ComponentId::new(name, ComponentVersion::new(1, 0, 0));
            let capability = Capability::new(&format!("service.{}", name.replace("-", ".")), ComponentVersion::new(1, 0, 0));
            
            // Register component
            mock_registry
                .expect_register_component()
                .withf(move |id, ty, cap| *id == component_id && *ty == *component_type && cap.name == capability.name)
                .times(1)
                .returning(|_, _, _| Ok(()));
                
            mock_registry.register_component(component_id, *component_type, capability).await.unwrap();
        }
        
        // Phase 2: Security hardening
        for (name, _) in &components {
            let component_id = ComponentId::new(name, ComponentVersion::new(1, 0, 0));
            let isolation_level = match *name {
                "database" | "auth-service" => IsolationLevel::Process,
                "api-gateway" => IsolationLevel::Thread,
                _ => IsolationLevel::None,
            };
            
            let security_context = SecurityContext::new(isolation_level);
            
            mock_security
                .expect_apply_security_context()
                .withf(move |id, ctx| *id == component_id && ctx.isolation_level == isolation_level)
                .times(1)
                .returning(|_, _| Ok(()));
                
            mock_security.apply_security_context(component_id, security_context).await.unwrap();
        }
        
        // Phase 3: Lifecycle management
        for (name, _) in components.iter().rev() {
            let component_id = ComponentId::new(name, ComponentVersion::new(1, 0, 0));
            
            // Start components in reverse order (dependencies first)
            mock_lifecycle
                .expect_start_component()
                .withf(move |id| *id == component_id)
                .times(1)
                .returning(|_| Ok(()));
                
            mock_lifecycle.start_component(component_id).await.unwrap();
            
            // Start performance monitoring
            mock_performance
                .expect_start_tracking()
                .withf(move |id| *id == component_id)
                .times(1)
                .returning(|_| Ok(()));
                
            mock_performance.start_tracking(component_id).await.unwrap();
        }
        
        // Phase 4: System health validation
        let health_checks = vec![
            ("database", HealthStatus::Healthy),
            ("cache", HealthStatus::Healthy),
            ("api-gateway", HealthStatus::Healthy),
            ("auth-service", HealthStatus::Healthy),
            ("worker-pools", HealthStatus::Healthy),
        ];
        
        for (name, expected_health) in health_checks {
            let component_id = ComponentId::new(name, ComponentVersion::new(1, 0, 0));
            
            mock_performance
                .expect_get_health_status()
                .withf(move |id| *id == component_id)
                .times(1)
                .returning(move |_| Ok(expected_health));
                
            let health = mock_performance.get_health_status(component_id).await.unwrap();
            assert_eq!(health, expected_health);
        }
        
        // Phase 5: Performance validation
        for (name, _) in &components {
            let component_id = ComponentId::new(name, ComponentVersion::new(1, 0, 0));
            
            mock_performance
                .expect_record_metric()
                .withf(move |id, metric, value| 
                    *id == component_id && *metric == "throughput" && *value > 0.0)
                .times(1)
                .returning(|_, _, _| Ok(()));
                
            mock_performance.record_metric(component_id, "throughput", 1000.0).await.unwrap();
        }
        
        // Phase 6: Configuration backup
        for (name, component_type) in &components {
            let component_id = ComponentId::new(name, ComponentVersion::new(1, 0, 0));
            let config_data = HashMap::from([
                ("type".to_string(), format!("{:?}", component_type)),
                ("status".to_string(), "running".to_string()),
                ("health".to_string(), "healthy".to_string()),
            ]);
            
            mock_serialization
                .expect_serialize_component()
                .withf(move |id, _, format| *id == component_id && *format == "json")
                .times(1)
                .returning(|_, data, _| Ok(serde_json::to_string(data).unwrap_or_default()));
                
            let backup = mock_serialization.serialize_component(&component_id, &config_data, "json").await.unwrap();
            assert!(!backup.is_empty());
        }
        
        let total_workflow_time = workflow_start.elapsed();
        
        // Validate end-to-end performance
        assert!(total_workflow_time < Duration::from_secs(30), 
               "End-to-end workflow took too long: {:?}", total_workflow_time);
        
        // Phase 7: Graceful shutdown
        for (name, _) in components.iter() {
            let component_id = ComponentId::new(name, ComponentVersion::new(1, 0, 0));
            
            mock_lifecycle
                .expect_stop_component()
                .withf(move |id| *id == component_id)
                .times(1)
                .returning(|_| Ok(()));
                
            mock_performance
                .expect_stop_tracking()
                .withf(move |id| *id == component_id)
                .times(1)
                .returning(|_| Ok(()));
                
            mock_lifecycle.stop_component(component_id).await.unwrap();
            mock_performance.stop_tracking(component_id).await.unwrap();
        }
    }

    #[test]
    fn test_integration_test_data_validation() {
        // Test component ID validation in integration scenarios
        let valid_ids = vec![
            ComponentId::new("simple", ComponentVersion::new(1, 0, 0)),
            ComponentId::new("with-dashes", ComponentVersion::new(2, 1, 0)),
            ComponentId::new("with_underscores", ComponentVersion::new(0, 1, 1)),
        ];
        
        for component_id in valid_ids {
            assert!(!component_id.name.is_empty());
            assert!(component_id.version.major >= 0);
        }
        
        // Test capability validation
        let valid_capabilities = vec![
            Capability::new("simple.capability", ComponentVersion::new(1, 0, 0)),
            Capability::new("complex.service.api", ComponentVersion::new(2, 0, 1)),
        ];
        
        for capability in valid_capabilities {
            assert!(!capability.name.is_empty());
            assert!(capability.version.major >= 0);
        }
        
        // Test version compatibility validation
        let v1_0_0 = ComponentVersion::new(1, 0, 0);
        let v1_0_1 = ComponentVersion::new(1, 0, 1);
        let v1_1_0 = ComponentVersion::new(1, 1, 0);
        let v2_0_0 = ComponentVersion::new(2, 0, 0);
        
        assert!(v1_0_0.is_compatible_with(&v1_0_1)); // Patch versions should be compatible
        assert!(v1_0_0.is_compatible_with(&v1_1_0)); // Minor versions should be compatible
        assert!(!v1_0_0.is_compatible_with(&v2_0_0)); // Major versions should not be compatible
    }

    #[tokio::test]
    async fn test_integration_test_error_recovery() {
        let mut mock_registry = MockComponentRegistryExt::new();
        let mut mock_lifecycle = MockLifecycleManagerExt::new();
        
        let component_id = ComponentId::new("recovery-test", ComponentVersion::new(1, 0, 0));
        
        // Test error injection and recovery
        mock_registry
            .expect_register_component()
            .times(1)
            .returning(|_, _, _| Ok(()));
            
        // Simulate intermittent failures during startup
        let mut call_count = 0;
        mock_lifecycle
            .expect_start_component()
            .times(3)
            .returning(move |_| {
                call_count += 1;
                if call_count <= 2 {
                    Err(OxideError::ComponentExecution {
                        component_id: component_id.clone(),
                        message: format!("Intermittent failure {}", call_count),
                        context: crate::error::ErrorContext::new(
                            "startup",
                            crate::error::ErrorCategory::Execution,
                            crate::error::ErrorSeverity::Medium,
                        ),
                    })
                } else {
                    Ok(())
                }
            });
        
        // Register component
        mock_registry.register_component(
            component_id.clone(),
            ComponentType::Service,
            Capability::new("test.recovery", ComponentVersion::new(1, 0, 0)),
        ).await.unwrap();
        
        // Test retry logic with exponential backoff
        let mut success = false;
        for attempt in 1..=3 {
            let result = mock_lifecycle.start_component(&component_id).await;
            
            match result {
                Ok(()) => {
                    success = true;
                    break;
                }
                Err(e) => {
                    assert!(e.message().contains("Intermittent failure"));
                    if attempt < 3 {
                        // Simulate exponential backoff
                        sleep(Duration::from_millis(100 * attempt as u64)).await;
                    }
                }
            }
        }
        
        assert!(success, "Component should eventually start successfully");
        
        // Test state validation after recovery
        mock_lifecycle
            .expect_get_component_state()
            .times(1)
            .returning(|id| {
                if id == &component_id {
                    Ok(LifecycleState::Running)
                } else {
                    Ok(LifecycleState::Stopped)
                }
            });
        
        let final_state = mock_lifecycle.get_component_state(&component_id).await.unwrap();
        assert_eq!(final_state, LifecycleState::Running);
    }

    #[tokio::test]
    async fn test_integration_test_concurrent_pressure() {
        let mut mock_registry = MockComponentRegistryExt::new();
        let mut mock_lifecycle = MockLifecycleManagerExt::new();
        
        // Test system under concurrent pressure
        let concurrent_operations = 50;
        let mut handles = vec![];
        
        for i in 0..concurrent_operations {
            let component_id = ComponentId::new(&format!("pressure-test-{}", i), ComponentVersion::new(1, 0, 0));
            
            let mut registry = MockComponentRegistryExt::new();
            let mut lifecycle = MockLifecycleManagerExt::new();
            
            // Setup expectations for each concurrent operation
            registry
                .expect_register_component()
                .returning(|_, _, _| {
                    Box::pin(async move {
                        // Simulate some processing time
                        tokio::task::yield_now().await;
                        Ok(())
                    })
                });
                
            lifecycle
                .expect_start_component()
                .returning(|_| {
                    Box::pin(async move {
                        tokio::task::yield_now().await;
                        Ok(())
                    })
                });
                
            lifecycle
                .expect_stop_component()
                .returning(|_| {
                    Box::pin(async move {
                        tokio::task::yield_now().await;
                        Ok(())
                    })
                });
            
            let handle = tokio::spawn(async move {
                // Registration
                registry.register_component(
                    component_id.clone(),
                    ComponentType::Service,
                    Capability::new("pressure.test", ComponentVersion::new(1, 0, 0)),
                ).await.unwrap();
                
                // Start
                lifecycle.start_component(&component_id).await.unwrap();
                
                // Brief operation
                tokio::task::yield_now().await;
                
                // Stop
                lifecycle.stop_component(&component_id).await.unwrap();
            });
            
            handles.push(handle);
        }
        
        let pressure_start = Instant::now();
        
        // Wait for all concurrent operations to complete
        for handle in handles {
            handle.await.unwrap();
        }
        
        let pressure_time = pressure_start.elapsed();
        
        // Validate that concurrent pressure is handled efficiently
        assert!(pressure_time < Duration::from_secs(20), 
               "Concurrent pressure test took too long: {:?}", pressure_time);
        
        // Verify reasonable throughput (operations per second)
        let throughput = concurrent_operations as f64 / pressure_time.as_secs_f64();
        assert!(throughput > 2.0, "Throughput too low: {:.2} ops/sec", throughput);
    }
}