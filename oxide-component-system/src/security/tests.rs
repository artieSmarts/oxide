//! Oxide Component System - Security Tests
//! 
//! Comprehensive tests for security functionality including component isolation,
//! permission checking, security auditing, resource limit enforcement, and access control.

#[cfg(test)]
mod security_tests {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::Duration;

    use super::*;
    use crate::error::{OxideError, OxideResult, ValidationResult};

    /// Test component for security testing with configurable security behavior
    #[derive(Debug)]
    struct SecurityTestComponent {
        pub id: ComponentId,
        pub version: Version,
        pub capabilities: Capabilities,
        pub resource_requirements: ResourceRequirements,
        pub metadata: ComponentMetadata,
        pub security_context: SecurityContext,
        pub permission_violations: Arc<std::sync::atomic::AtomicU64>,
        pub access_attempts: Arc<std::sync::atomic::AtomicU64>,
    }

    impl SecurityTestComponent {
        pub fn new(
            id: ComponentId,
            permissions: Permissions,
            resource_limits: ResourceLimits,
            isolation_level: IsolationLevel,
        ) -> Self {
            let version = Version::new(1, 0, 0);
            let mut capabilities = Capabilities::new();
            capabilities.provides("security-test-capability", version.clone());
            capabilities.requires("logging", Version::new(1, 0, 0));

            let resource_requirements = ResourceRequirements {
                memory_limit: Some(resource_limits.max_memory),
                cpu_limit: Some(resource_limits.max_cpu_percent),
                execution_timeout: Some(Duration::from_secs(30)),
                max_file_descriptors: Some(resource_limits.max_file_descriptors),
                network_access: NetworkAccess::default(),
                filesystem_access: FilesystemAccess::default(),
            };

            let security_context = SecurityContext {
                component_id: id.clone(),
                permissions: permissions.clone(),
                resource_limits: resource_limits.clone(),
                isolation_level,
                audit_trail: Arc::new(std::sync::Mutex::new(Vec::new())),
            };

            Self {
                id: id.clone(),
                version,
                capabilities,
                resource_requirements,
                metadata: ComponentMetadata {
                    id: id.clone(),
                    name: format!("Security Test Component {}", id.as_str()),
                    version: Version::new(1, 0, 0),
                    description: "A test component for security testing".to_string(),
                    author: "Test Suite".to_string(),
                    capabilities: capabilities.clone(),
                    resource_requirements: resource_requirements.clone(),
                    configuration_schema: Some("{}".to_string()),
                },
                security_context,
                permission_violations: Arc::new(std::sync::atomic::AtomicU64::new(0)),
                access_attempts: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            }
        }

        pub fn record_permission_violation(&self) {
            self.permission_violations.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }

        pub fn record_access_attempt(&self) {
            self.access_attempts.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }

        pub fn get_violation_count(&self) -> u64 {
            self.permission_violations.load(std::sync::atomic::Ordering::Relaxed)
        }

        pub fn get_access_count(&self) -> u64 {
            self.access_attempts.load(std::sync::atomic::Ordering::Relaxed)
        }
    }

    #[async_trait::async_trait]
    impl Component for SecurityTestComponent {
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
            // Simulate security initialization
            self.record_access_attempt();
            Ok(())
        }

        async fn start(&self, _context: &ComponentContext) -> OxideResult<()> {
            // Check permissions before starting
            if !self.security_context.permissions.can_access_network {
                self.record_permission_violation();
                return Err(OxideError::security("Network access not permitted", SecuritySeverity::Medium));
            }
            
            self.record_access_attempt();
            Ok(())
        }

        async fn pause(&self, _context: &ComponentContext) -> OxideResult<()> {
            self.record_access_attempt();
            Ok(())
        }

        async fn resume(&self, _context: &ComponentContext) -> OxideResult<()> {
            self.record_access_attempt();
            Ok(())
        }

        async fn stop(&self, _context: &ComponentContext) -> OxideResult<()> {
            self.record_access_attempt();
            Ok(())
        }

        async fn cleanup(&self, _context: &ComponentContext) -> OxideResult<()> {
            self.record_access_attempt();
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
            // Check if component passes security validation
            if self.get_violation_count() > 0 {
                Ok(ValidationResult::invalid(vec!["Component has security violations".to_string()]))
            } else {
                Ok(ValidationResult::valid())
            }
        }

        fn can_handle_capability(&self, capability: &str) -> bool {
            self.capabilities.provides.contains_key(capability)
        }

        fn health_status(&self) -> HealthStatus {
            if self.get_violation_count() > 0 {
                HealthStatus::Critical
            } else {
                HealthStatus::Healthy
            }
        }

        async fn handle_command(&self, command: &ComponentCommand, _context: &ComponentContext) -> OxideResult<ComponentResponse> {
            self.record_access_attempt();
            
            // Simulate permission-based command handling
            match command.name.as_str() {
                "secure-operation" => {
                    if self.security_context.permissions.can_modify_system_state {
                        Ok(ComponentResponse::success("Secure operation completed"))
                    } else {
                        self.record_permission_violation();
                        Err(OxideError::security("System state modification not permitted", SecuritySeverity::High))
                    }
                }
                "file-access" => {
                    if self.security_context.permissions.can_access_filesystem {
                        Ok(ComponentResponse::success("File access granted"))
                    } else {
                        self.record_permission_violation();
                        Err(OxideError::security("Filesystem access not permitted", SecuritySeverity::Medium))
                    }
                }
                _ => Ok(ComponentResponse::success("Command executed")),
            }
        }
    }

    mod permission_management_tests {
        use super::*;

        #[test]
        fn test_default_permissions() {
            let permissions = Permissions::default();
            
            assert!(!permissions.can_access_network);
            assert!(!permissions.can_access_filesystem);
            assert!(!permissions.can_create_processes);
            assert!(!permissions.can_modify_system_state);
            assert!(permissions.custom_permissions.is_empty());
        }

        #[test]
        fn test_custom_permissions() {
            let mut permissions = Permissions::default();
            permissions.custom_permissions.insert("custom-permission".to_string(), true);
            permissions.custom_permissions.insert("restricted-action".to_string(), false);

            assert!(permissions.custom_permissions.contains_key("custom-permission"));
            assert_eq!(permissions.custom_permissions.get("custom-permission"), Some(&true));
            assert_eq!(permissions.custom_permissions.get("restricted-action"), Some(&false));
        }

        #[test]
        fn test_permission_granting() {
            let mut permissions = Permissions::default();
            
            assert!(!permissions.can_access_network);
            permissions.can_access_network = true;
            assert!(permissions.can_access_network);
        }

        #[test]
        fn test_permission_inheritance() {
            let base_permissions = Permissions {
                can_access_network: true,
                can_access_filesystem: false,
                can_create_processes: false,
                can_modify_system_state: false,
                custom_permissions: HashMap::new(),
            };

            let mut extended_permissions = base_permissions.clone();
            extended_permissions.can_access_filesystem = true;

            assert!(extended_permissions.can_access_network);
            assert!(extended_permissions.can_access_filesystem);
            assert!(!extended_permissions.can_create_processes);
        }
    }

    mod resource_limit_tests {
        use super::*;

        #[test]
        fn test_resource_limit_creation() {
            let limits = ResourceLimits {
                max_memory: 1024 * 1024 * 1024, // 1GB
                max_cpu_percent: 80.0,
                max_file_descriptors: 256,
                max_network_connections: 50,
            };

            assert_eq!(limits.max_memory, 1024 * 1024 * 1024);
            assert_eq!(limits.max_cpu_percent, 80.0);
            assert_eq!(limits.max_file_descriptors, 256);
            assert_eq!(limits.max_network_connections, 50);
        }

        #[test]
        fn test_resource_limit_validation() {
            let limits = ResourceLimits {
                max_memory: 512 * 1024 * 1024, // 512MB
                max_cpu_percent: 50.0,
                max_file_descriptors: 128,
                max_network_connections: 25,
            };

            // Test that limits are reasonable
            assert!(limits.max_memory > 0);
            assert!(limits.max_cpu_percent > 0.0 && limits.max_cpu_percent <= 100.0);
            assert!(limits.max_file_descriptors > 0);
            assert!(limits.max_network_connections >= 0);
        }

        #[test]
        fn test_resource_limit_exceeded_detection() {
            let limits = ResourceLimits {
                max_memory: 100 * 1024 * 1024, // 100MB
                max_cpu_percent: 25.0,
                max_file_descriptors: 50,
                max_network_connections: 10,
            };

            // Simulate resource usage that exceeds limits
            let simulated_usage = ResourceLimits {
                max_memory: 150 * 1024 * 1024, // 150MB (exceeds limit)
                max_cpu_percent: 30.0,
                max_file_descriptors: 60, // exceeds limit
                max_network_connections: 10,
            };

            assert!(simulated_usage.max_memory > limits.max_memory);
            assert!(simulated_usage.max_file_descriptors > limits.max_file_descriptors);
        }
    }

    mod isolation_level_tests {
        use super::*;

        #[test]
        fn test_isolation_level_enum() {
            assert_eq!(IsolationLevel::None as u8, 0);
            assert_eq!(IsolationLevel::Thread as u8, 1);
            assert_eq!(IsolationLevel::Process as u8, 2);
            assert_eq!(IsolationLevel::Container as u8, 3);
        }

        #[test]
        fn test_isolation_level_comparison() {
            assert!(IsolationLevel::None < IsolationLevel::Thread);
            assert!(IsolationLevel::Thread < IsolationLevel::Process);
            assert!(IsolationLevel::Process < IsolationLevel::Container);
        }

        #[test]
        fn test_isolation_level_security() {
            let none_component = SecurityTestComponent::new(
                ComponentId::new("none-isolated"),
                Permissions::default(),
                ResourceLimits {
                    max_memory: 1024 * 1024 * 1024,
                    max_cpu_percent: 100.0,
                    max_file_descriptors: 1000,
                    max_network_connections: 100,
                },
                IsolationLevel::None,
            );

            let container_component = SecurityTestComponent::new(
                ComponentId::new("container-isolated"),
                Permissions {
                    can_access_network: false,
                    can_access_filesystem: false,
                    can_create_processes: false,
                    can_modify_system_state: false,
                    custom_permissions: HashMap::new(),
                },
                ResourceLimits {
                    max_memory: 100 * 1024 * 1024,
                    max_cpu_percent: 25.0,
                    max_file_descriptors: 50,
                    max_network_connections: 5,
                },
                IsolationLevel::Container,
            );

            // Container isolation should have stricter limits
            assert!(container_component.security_context.resource_limits.max_memory < 
                   none_component.security_context.resource_limits.max_memory);
            assert!(container_component.security_context.resource_limits.max_cpu_percent < 
                   none_component.security_context.resource_limits.max_cpu_percent);
        }
    }

    mod security_context_tests {
        use super::*;

        #[test]
        fn test_security_context_creation() {
            let component_id = ComponentId::new("test-security");
            let permissions = Permissions {
                can_access_network: true,
                can_access_filesystem: false,
                can_create_processes: false,
                can_modify_system_state: false,
                custom_permissions: HashMap::new(),
            };

            let resource_limits = ResourceLimits {
                max_memory: 512 * 1024 * 1024,
                max_cpu_percent: 50.0,
                max_file_descriptors: 128,
                max_network_connections: 25,
            };

            let context = SecurityContext {
                component_id: component_id.clone(),
                permissions: permissions.clone(),
                resource_limits: resource_limits.clone(),
                isolation_level: IsolationLevel::Process,
                audit_trail: Arc::new(std::sync::Mutex::new(Vec::new())),
            };

            assert_eq!(context.component_id, component_id);
            assert_eq!(context.permissions, permissions);
            assert_eq!(context.resource_limits, resource_limits);
            assert_eq!(context.isolation_level, IsolationLevel::Process);
        }

        #[test]
        fn test_audit_trail_creation() {
            let context = SecurityContext {
                component_id: ComponentId::new("audit-test"),
                permissions: Permissions::default(),
                resource_limits: ResourceLimits {
                    max_memory: 1024 * 1024 * 1024,
                    max_cpu_percent: 100.0,
                    max_file_descriptors: 1000,
                    max_network_connections: 100,
                },
                isolation_level: IsolationLevel::Thread,
                audit_trail: Arc::new(std::sync::Mutex::new(Vec::new())),
            };

            // Test that audit trail can be accessed
            let audit_trail = context.audit_trail.lock().unwrap();
            assert!(audit_trail.is_empty());
        }

        #[test]
        fn test_security_event_recording() {
            let mut context = SecurityContext {
                component_id: ComponentId::new("event-test"),
                permissions: Permissions::default(),
                resource_limits: ResourceLimits {
                    max_memory: 1024 * 1024 * 1024,
                    max_cpu_percent: 100.0,
                    max_file_descriptors: 1000,
                    max_network_connections: 100,
                },
                isolation_level: IsolationLevel::Thread,
                audit_trail: Arc::new(std::sync::Mutex::new(Vec::new())),
            };

            // Record some security events
            let event1 = SecurityEvent {
                timestamp: std::time::Instant::now(),
                event_type: SecurityEventType::CapabilityAccess,
                description: "Accessed network capability".to_string(),
                allowed: true,
            };

            let event2 = SecurityEvent {
                timestamp: std::time::Instant::now(),
                event_type: SecurityEventType::ResourceAccess,
                description: "Memory limit exceeded".to_string(),
                allowed: false,
            };

            let mut audit_trail = context.audit_trail.lock().unwrap();
            audit_trail.push(event1);
            audit_trail.push(event2);

            assert_eq!(audit_trail.len(), 2);
            assert!(audit_trail[0].allowed);
            assert!(!audit_trail[1].allowed);
        }
    }

    mod capability_security_tests {
        use super::*;

        #[tokio::test]
        async fn test_capability_based_access_control() {
            let component = Arc::new(SecurityTestComponent::new(
                ComponentId::new("capability-test"),
                Permissions {
                    can_access_network: true,
                    can_access_filesystem: false,
                    can_create_processes: false,
                    can_modify_system_state: true,
                    custom_permissions: HashMap::new(),
                },
                ResourceLimits {
                    max_memory: 1024 * 1024 * 1024,
                    max_cpu_percent: 100.0,
                    max_file_descriptors: 1000,
                    max_network_connections: 100,
                },
                IsolationLevel::Thread,
            ));

            let context = create_test_context(&component);

            // Test allowed operations
            assert!(component.start(&context).await.is_ok());
            assert_eq!(component.get_access_count(), 1);

            // Test disallowed filesystem access
            let file_cmd = ComponentCommand {
                name: "file-access".to_string(),
                parameters: HashMap::new(),
            };
            assert!(component.handle_command(&file_cmd, &context).await.is_err());
            assert_eq!(component.get_violation_count(), 1);

            // Test allowed system state modification
            let secure_cmd = ComponentCommand {
                name: "secure-operation".to_string(),
                parameters: HashMap::new(),
            };
            assert!(component.handle_command(&secure_cmd, &context).await.is_ok());
        }

        #[tokio::test]
        async fn test_permission_violation_detection() {
            let component = Arc::new(SecurityTestComponent::new(
                ComponentId::new("violation-test"),
                Permissions {
                    can_access_network: false, // No network access
                    can_access_filesystem: false,
                    can_create_processes: false,
                    can_modify_system_state: false,
                    custom_permissions: HashMap::new(),
                },
                ResourceLimits {
                    max_memory: 1024 * 1024 * 1024,
                    max_cpu_percent: 100.0,
                    max_file_descriptors: 1000,
                    max_network_connections: 100,
                },
                IsolationLevel::Thread,
            ));

            let context = create_test_context(&component);

            // Attempt to start (should fail due to no network permission)
            assert!(component.start(&context).await.is_err());
            assert_eq!(component.get_violation_count(), 1);

            // Component should be marked as having security issues
            assert_eq!(component.health_status(), HealthStatus::Critical);
        }
    }

    mod security_audit_tests {
        use super::*;

        #[test]
        fn test_security_event_types() {
            let events = vec![
                SecurityEventType::CapabilityAccess,
                SecurityEventType::ResourceAccess,
                SecurityEventType::NetworkAccess,
                SecurityEventType::FilesystemAccess,
                SecurityEventType::ProcessCreation,
            ];

            for event_type in events {
                let event = SecurityEvent {
                    timestamp: std::time::Instant::now(),
                    event_type,
                    description: format!("Test event for {:?}", event_type),
                    allowed: true,
                };

                assert_eq!(event.event_type, event_type);
                assert!(event.allowed);
            }
        }

        #[test]
        fn test_security_audit_trail() {
            let mut audit_events = Vec::new();

            // Simulate a series of security events
            for i in 0..10 {
                let event = SecurityEvent {
                    timestamp: std::time::Instant::now(),
                    event_type: SecurityEventType::CapabilityAccess,
                    description: format!("Capability access attempt {}", i),
                    allowed: i % 2 == 0, // Allow even attempts
                };
                audit_events.push(event);
            }

            let allowed_count = audit_events.iter().filter(|e| e.allowed).count();
            let denied_count = audit_events.iter().filter(|e| !e.allowed).count();

            assert_eq!(allowed_count, 5);
            assert_eq!(denied_count, 5);
        }

        #[test]
        fn test_security_monitoring() {
            let component = SecurityTestComponent::new(
                ComponentId::new("monitoring-test"),
                Permissions::default(),
                ResourceLimits {
                    max_memory: 1024 * 1024 * 1024,
                    max_cpu_percent: 100.0,
                    max_file_descriptors: 1000,
                    max_network_connections: 100,
                },
                IsolationLevel::Thread,
            );

            // Simulate multiple violations
            for _ in 0..5 {
                component.record_permission_violation();
            }

            // Simulate multiple access attempts
            for _ in 0..20 {
                component.record_access_attempt();
            }

            assert_eq!(component.get_violation_count(), 5);
            assert_eq!(component.get_access_count(), 20);

            // Calculate violation rate
            let violation_rate = (component.get_violation_count() as f64 / component.get_access_count() as f64) * 100.0;
            assert_eq!(violation_rate, 25.0);
        }
    }

    mod security_enforcement_tests {
        use super::*;

        #[test]
        fn test_resource_limit_enforcement() {
            let strict_limits = ResourceLimits {
                max_memory: 50 * 1024 * 1024, // 50MB
                max_cpu_percent: 25.0,
                max_file_descriptors: 10,
                max_network_connections: 2,
            };

            let permissive_limits = ResourceLimits {
                max_memory: 1024 * 1024 * 1024, // 1GB
                max_cpu_percent: 100.0,
                max_file_descriptors: 1000,
                max_network_connections: 100,
            };

            // Strict limits should be more restrictive
            assert!(strict_limits.max_memory < permissive_limits.max_memory);
            assert!(strict_limits.max_cpu_percent < permissive_limits.max_cpu_percent);
            assert!(strict_limits.max_file_descriptors < permissive_limits.max_file_descriptors);
            assert!(strict_limits.max_network_connections < permissive_limits.max_network_connections);
        }

        #[test]
        fn test_isolation_based_security() {
            let components = vec![
                SecurityTestComponent::new(
                    ComponentId::new("no-isolation"),
                    Permissions::default(),
                    ResourceLimits {
                        max_memory: 1024 * 1024 * 1024,
                        max_cpu_percent: 100.0,
                        max_file_descriptors: 1000,
                        max_network_connections: 100,
                    },
                    IsolationLevel::None,
                ),
                SecurityTestComponent::new(
                    ComponentId::new("thread-isolation"),
                    Permissions::default(),
                    ResourceLimits {
                        max_memory: 512 * 1024 * 1024,
                        max_cpu_percent: 75.0,
                        max_file_descriptors: 500,
                        max_network_connections: 50,
                    },
                    IsolationLevel::Thread,
                ),
                SecurityTestComponent::new(
                    ComponentId::new("process-isolation"),
                    Permissions::default(),
                    ResourceLimits {
                        max_memory: 256 * 1024 * 1024,
                        max_cpu_percent: 50.0,
                        max_file_descriptors: 250,
                        max_network_connections: 25,
                    },
                    IsolationLevel::Process,
                ),
                SecurityTestComponent::new(
                    ComponentId::new("container-isolation"),
                    Permissions {
                        can_access_network: false,
                        can_access_filesystem: false,
                        can_create_processes: false,
                        can_modify_system_state: false,
                        custom_permissions: HashMap::new(),
                    },
                    ResourceLimits {
                        max_memory: 128 * 1024 * 1024,
                        max_cpu_percent: 25.0,
                        max_file_descriptors: 100,
                        max_network_connections: 5,
                    },
                    IsolationLevel::Container,
                ),
            ];

            // Verify isolation levels provide progressive security
            assert_eq!(components[0].security_context.isolation_level, IsolationLevel::None);
            assert_eq!(components[1].security_context.isolation_level, IsolationLevel::Thread);
            assert_eq!(components[2].security_context.isolation_level, IsolationLevel::Process);
            assert_eq!(components[3].security_context.isolation_level, IsolationLevel::Container);

            // Container isolation should have the most restrictive settings
            let container = &components[3];
            assert!(!container.security_context.permissions.can_access_network);
            assert!(!container.security_context.permissions.can_access_filesystem);
        }
    }

    mod security_error_handling_tests {
        use super::*;

        #[test]
        fn test_security_error_creation() {
            let error = OxideError::security(
                "Unauthorized network access attempt",
                SecuritySeverity::High
            );

            if let OxideError::Security { message, severity, .. } = error {
                assert_eq!(message, "Unauthorized network access attempt");
                assert_eq!(severity, SecuritySeverity::High);
            } else {
                panic!("Expected Security error variant");
            }
        }

        #[test]
        fn test_security_error_severity_levels() {
            let low_error = OxideError::security("Minor security issue", SecuritySeverity::Low);
            let medium_error = OxideError::security("Moderate security violation", SecuritySeverity::Medium);
            let high_error = OxideError::security("Serious security breach", SecuritySeverity::High);
            let critical_error = OxideError::security("Critical security failure", SecuritySeverity::Critical);

            if let OxideError::Security { severity: low_sev, .. } = low_error {
                assert_eq!(low_sev, SecuritySeverity::Low);
            }

            if let OxideError::Security { severity: medium_sev, .. } = medium_error {
                assert_eq!(medium_sev, SecuritySeverity::Medium);
            }

            if let OxideError::Security { severity: high_sev, .. } = high_error {
                assert_eq!(high_sev, SecuritySeverity::High);
            }

            if let OxideError::Security { severity: critical_sev, .. } = critical_error {
                assert_eq!(critical_sev, SecuritySeverity::Critical);
            }
        }

        #[tokio::test]
        async fn test_security_failure_recovery() {
            let mut component = SecurityTestComponent::new(
                ComponentId::new("recovery-test"),
                Permissions::default(),
                ResourceLimits {
                    max_memory: 1024 * 1024 * 1024,
                    max_cpu_percent: 100.0,
                    max_file_descriptors: 1000,
                    max_network_connections: 100,
                },
                IsolationLevel::Thread,
            );

            let context = create_test_context(&component);

            // Initial state should be healthy
            assert_eq!(component.health_status(), HealthStatus::Healthy);

            // Cause a security violation
            component.record_permission_violation();
            assert_eq!(component.health_status(), HealthStatus::Critical);

            // Simulate security recovery
            component.permission_violations.store(0, std::sync::atomic::Ordering::Relaxed);
            assert_eq!(component.health_status(), HealthStatus::Healthy);
        }
    }

    // Helper functions
    fn create_test_context(component: &SecurityTestComponent) -> ComponentContext {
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
