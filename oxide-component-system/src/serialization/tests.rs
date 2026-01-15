//! Oxide Component System - Serialization Tests
//! 
//! Comprehensive tests for serialization functionality including JSON, YAML, MessagePack,
//! version compatibility, migration, and data integrity validation.

#[cfg(test)]
mod serialization_tests {
    use std::collections::HashMap;
    use std::time::Duration;

    use super::*;
    use crate::error::{OxideError, OxideResult, ValidationResult};

    /// Test data structure for serialization testing
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct TestComponentData {
        pub id: String,
        pub name: String,
        pub version: Version,
        pub capabilities: Vec<String>,
        pub configuration: HashMap<String, serde_json::Value>,
        pub metadata: TestMetadata,
    }

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct TestMetadata {
        pub author: String,
        pub description: String,
        pub created_at: String,
        pub tags: Vec<String>,
    }

    /// Complex nested data structure for testing deep serialization
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct ComplexTestData {
        pub component: TestComponentData,
        pub dependencies: Vec<DependencyInfo>,
        pub performance_profile: PerformanceProfile,
        pub security_context: SecurityContext,
    }

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct DependencyInfo {
        pub dependency_id: String,
        pub version: Version,
        pub required_capabilities: Vec<String>,
    }

    mod json_serialization_tests {
        use super::*;

        #[test]
        fn test_basic_json_serialization() {
            let data = TestComponentData {
                id: "test-component".to_string(),
                name: "Test Component".to_string(),
                version: Version::new(1, 0, 0),
                capabilities: vec!["network".to_string(), "storage".to_string()],
                configuration: {
                    let mut config = HashMap::new();
                    config.insert("port".to_string(), serde_json::Value::Number(8080.into()));
                    config.insert("debug".to_string(), serde_json::Value::Bool(true));
                    config
                },
                metadata: TestMetadata {
                    author: "Test Author".to_string(),
                    description: "A test component".to_string(),
                    created_at: "2023-01-01T00:00:00Z".to_string(),
                    tags: vec!["test".to_string(), "component".to_string()],
                },
            };

            // Serialize to JSON
            let serialized = serde_json::to_string(&data).unwrap();
            
            // Deserialize from JSON
            let deserialized: TestComponentData = serde_json::from_str(&serialized).unwrap();
            
            // Verify round-trip integrity
            assert_eq!(data, deserialized);
            assert_eq!(deserialized.id, "test-component");
            assert_eq!(deserialized.capabilities.len(), 2);
        }

        #[test]
        fn test_json_with_version_serialization() {
            let data = TestComponentData {
                id: "versioned-component".to_string(),
                name: "Versioned Component".to_string(),
                version: Version::new_with_pre(2, 1, 3, "beta.1"),
                capabilities: vec!["api".to_string()],
                configuration: HashMap::new(),
                metadata: TestMetadata {
                    author: "Test Author".to_string(),
                    description: "Versioned component test".to_string(),
                    created_at: "2023-01-01T00:00:00Z".to_string(),
                    tags: vec!["versioning".to_string()],
                },
            };

            let serialized = serde_json::to_string(&data).unwrap();
            let deserialized: TestComponentData = serde_json::from_str(&serialized).unwrap();

            assert_eq!(data.version, deserialized.version);
            assert_eq!(deserialized.version.major, 2);
            assert_eq!(deserialized.version.minor, 1);
            assert_eq!(deserialized.version.patch, 3);
            assert_eq!(deserialized.version.pre, Some("beta.1".to_string()));
        }

        #[test]
        fn test_json_error_handling() {
            // Test with invalid JSON
            let invalid_json = "{ invalid json content";
            let result: Result<TestComponentData, _> = serde_json::from_str(invalid_json);
            assert!(result.is_err());

            // Test with missing required fields
            let incomplete_json = r#"{"id": "test", "name": "Test"}"#;
            let result: Result<TestComponentData, _> = serde_json::from_str(incomplete_json);
            assert!(result.is_err());
        }

        #[test]
        fn test_json_complex_data_structure() {
            let complex_data = create_complex_test_data();

            let serialized = serde_json::to_string(&complex_data).unwrap();
            let deserialized: ComplexTestData = serde_json::from_str(&serialized).unwrap();

            assert_eq!(complex_data, deserialized);
            assert_eq!(deserialized.dependencies.len(), 2);
            assert_eq!(deserialized.performance_profile.average_execution_time.as_millis(), 100);
        }

        #[test]
        fn test_json_performance_profile_serialization() {
            let performance_profile = PerformanceProfile {
                average_execution_time: Duration::from_millis(250),
                memory_usage: 1024 * 1024,
                cpu_usage: 75.5,
                throughput: 1000.0,
                error_rate: 2.5,
            };

            let serialized = serde_json::to_string(&performance_profile).unwrap();
            let deserialized: PerformanceProfile = serde_json::from_str(&serialized).unwrap();

            assert_eq!(performance_profile, deserialized);
            assert_eq!(deserialized.average_execution_time.as_millis(), 250);
            assert_eq!(deserialized.memory_usage, 1024 * 1024);
        }
    }

    mod yaml_serialization_tests {
        use super::*;

        #[test]
        fn test_basic_yaml_serialization() {
            let data = TestComponentData {
                id: "yaml-test-component".to_string(),
                name: "YAML Test Component".to_string(),
                version: Version::new(1, 2, 3),
                capabilities: vec!["yaml-processing".to_string()],
                configuration: {
                    let mut config = HashMap::new();
                    config.insert("format".to_string(), serde_json::Value::String("yaml".to_string()));
                    config.insert("indent_size".to_string(), serde_json::Value::Number(2.into()));
                    config
                },
                metadata: TestMetadata {
                    author: "YAML Tester".to_string(),
                    description: "Testing YAML serialization".to_string(),
                    created_at: "2023-01-01T00:00:00Z".to_string(),
                    tags: vec!["yaml".to_string(), "serialization".to_string()],
                },
            };

            // Serialize to YAML
            let yaml_content = serde_yaml::to_string(&data).unwrap();
            
            // Deserialize from YAML
            let deserialized: TestComponentData = serde_yaml::from_str(&yaml_content).unwrap();
            
            // Verify round-trip integrity
            assert_eq!(data, deserialized);
            assert_eq!(deserialized.version, Version::new(1, 2, 3));
        }

        #[test]
        fn test_yaml_configuration_loading() {
            let yaml_config = r#"
id: "config-test-component"
name: "Configuration Test Component"
version:
  major: 1
  minor: 0
  patch: 0
capabilities: ["config", "validation"]
configuration:
  database_url: "postgresql://localhost/test"
  max_connections: 100
  timeout: 30
  features:
    caching: true
    compression: false
metadata:
  author: "Config Tester"
  description: "Testing configuration loading from YAML"
  created_at: "2023-01-01T00:00:00Z"
  tags: ["config", "yaml", "database"]
"#;

            let deserialized: TestComponentData = serde_yaml::from_str(yaml_config).unwrap();
            
            assert_eq!(deserialized.id, "config-test-component");
            assert_eq!(deserialized.capabilities.len(), 2);
            assert!(deserialized.configuration.contains_key("database_url"));
            assert!(deserialized.configuration.contains_key("features"));
        }

        #[test]
        fn test_yaml_error_handling() {
            // Test with invalid YAML
            let invalid_yaml = "invalid: yaml: content: [ unclosed";
            let result: Result<TestComponentData, _> = serde_yaml::from_str(invalid_yaml);
            assert!(result.is_err());

            // Test with missing required fields
            let incomplete_yaml = r#"
id: "incomplete"
name: "Incomplete Component
"#;
            let result: Result<TestComponentData, _> = serde_yaml::from_str(incomplete_yaml);
            assert!(result.is_err());
        }

        #[test]
        fn test_yaml_version_handling() {
            let yaml_with_version = r#"
id: "version-test"
name: "Version Test"
version:
  major: 2
  minor: 5
  patch: 1
  pre: "rc.2"
capabilities: ["versioning"]
configuration: {}
metadata:
  author: "Version Tester"
  description: "Testing version handling in YAML"
  created_at: "2023-01-01T00:00:00Z"
  tags: []
"#;

            let deserialized: TestComponentData = serde_yaml::from_str(yaml_with_version).unwrap();
            
            assert_eq!(deserialized.version.major, 2);
            assert_eq!(deserialized.version.minor, 5);
            assert_eq!(deserialized.version.patch, 1);
            assert_eq!(deserialized.version.pre, Some("rc.2".to_string()));
        }
    }

    mod messagepack_serialization_tests {
        use super::*;

        #[test]
        fn test_basic_messagepack_serialization() {
            let data = TestComponentData {
                id: "msgpack-test-component".to_string(),
                name: "MessagePack Test Component".to_string(),
                version: Version::new(1, 0, 0),
                capabilities: vec!["binary-serialization".to_string()],
                configuration: HashMap::new(),
                metadata: TestMetadata {
                    author: "MessagePack Tester".to_string(),
                    description: "Testing MessagePack serialization".to_string(),
                    created_at: "2023-01-01T00:00:00Z".to_string(),
                    tags: vec!["messagepack".to_string(), "binary".to_string()],
                },
            };

            // Serialize to MessagePack
            let serialized = rmp_serde::to_vec(&data).unwrap();
            
            // Deserialize from MessagePack
            let deserialized: TestComponentData = rmp_serde::from_slice(&serialized).unwrap();
            
            // Verify round-trip integrity
            assert_eq!(data, deserialized);
            assert_eq!(deserialized.id, "msgpack-test-component");
        }

        #[test]
        fn test_messagepack_binary_efficiency() {
            let data = create_complex_test_data();

            // Serialize with JSON
            let json_serialized = serde_json::to_string(&data).unwrap();
            let json_size = json_serialized.len();

            // Serialize with MessagePack
            let msgpack_serialized = rmp_serde::to_vec(&data).unwrap();
            let msgpack_size = msgpack_serialized.len();

            // MessagePack should be more compact
            assert!(msgpack_size < json_size);
            
            // Verify MessagePack round-trip
            let deserialized: ComplexTestData = rmp_serde::from_slice(&msgpack_serialized).unwrap();
            assert_eq!(data, deserialized);
        }

        #[test]
        fn test_messagepack_error_handling() {
            // Test with invalid MessagePack data
            let invalid_data = vec![0xFF, 0xFE, 0xFD]; // Invalid MessagePack
            let result: Result<TestComponentData, _> = rmp_serde::from_slice(&invalid_data);
            assert!(result.is_err());

            // Test with corrupted data
            let mut corrupted_data = rmp_serde::to_vec(&create_basic_test_data()).unwrap();
            corrupted_data.push(0xFF); // Corrupt the last byte
            let result: Result<TestComponentData, _> = rmp_serde::from_slice(&corrupted_data);
            assert!(result.is_err());
        }

        #[test]
        fn test_messagepack_nested_structures() {
            let complex_data = ComplexTestData {
                component: create_basic_test_data(),
                dependencies: vec![
                    DependencyInfo {
                        dependency_id: "dep1".to_string(),
                        version: Version::new(1, 0, 0),
                        required_capabilities: vec!["logging".to_string()],
                    },
                    DependencyInfo {
                        dependency_id: "dep2".to_string(),
                        version: Version::new(2, 0, 0),
                        required_capabilities: vec!["database".to_string(), "cache".to_string()],
                    },
                ],
                performance_profile: PerformanceProfile {
                    average_execution_time: Duration::from_millis(150),
                    memory_usage: 2 * 1024 * 1024,
                    cpu_usage: 60.0,
                    throughput: 500.0,
                    error_rate: 1.0,
                },
                security_context: SecurityContext {
                    component_id: ComponentId::new("security-test"),
                    permissions: Permissions {
                        can_access_network: true,
                        can_access_filesystem: false,
                        can_create_processes: false,
                        can_modify_system_state: false,
                        custom_permissions: HashMap::new(),
                    },
                    resource_limits: ResourceLimits {
                        max_memory: 1024 * 1024 * 1024,
                        max_cpu_percent: 80.0,
                        max_file_descriptors: 256,
                        max_network_connections: 50,
                    },
                    isolation_level: IsolationLevel::Thread,
                    audit_trail: Arc::new(std::sync::Mutex::new(Vec::new())),
                },
            };

            let serialized = rmp_serde::to_vec(&complex_data).unwrap();
            let deserialized: ComplexTestData = rmp_serde::from_slice(&serialized).unwrap();

            assert_eq!(complex_data, deserialized);
            assert_eq!(deserialized.dependencies.len(), 2);
            assert!(deserialized.security_context.permissions.can_access_network);
        }
    }

    mod version_compatibility_tests {
        use super::*;

        #[test]
        fn test_version_serialization_compatibility() {
            // Test different version formats
            let versions = vec![
                Version::new(1, 0, 0),
                Version::new(2, 1, 3),
                Version::new_with_pre(1, 5, 0, "alpha"),
                Version::new_with_pre(2, 0, 0, "beta.2"),
            ];

            for version in versions {
                // Test JSON serialization
                let json_serialized = serde_json::to_string(&version).unwrap();
                let json_deserialized: Version = serde_json::from_str(&json_serialized).unwrap();
                assert_eq!(version, json_deserialized);

                // Test YAML serialization
                let yaml_serialized = serde_yaml::to_string(&version).unwrap();
                let yaml_deserialized: Version = serde_yaml::from_str(&yaml_serialized).unwrap();
                assert_eq!(version, yaml_deserialized);

                // Test MessagePack serialization
                let msgpack_serialized = rmp_serde::to_vec(&version).unwrap();
                let msgpack_deserialized: Version = rmp_serde::from_slice(&msgpack_serialized).unwrap();
                assert_eq!(version, msgpack_deserialized);
            }
        }

        #[test]
        fn test_version_migration_scenarios() {
            // Test migrating from old version format to new
            let old_format_data = r#"{"major": 1, "minor": 2, "patch": 3}"#;
            let new_format_data = r#"{"major": 1, "minor": 2, "patch": 3, "pre": null}"#;

            // Both should deserialize to the same Version
            let old_version: Version = serde_json::from_str(old_format_data).unwrap();
            let new_version: Version = serde_json::from_str(new_format_data).unwrap();

            assert_eq!(old_version, new_version);
            assert_eq!(old_version.major, 1);
            assert_eq!(old_version.minor, 2);
            assert_eq!(old_version.patch, 3);
            assert_eq!(old_version.pre, None);
        }

        #[test]
        fn test_capability_version_handling() {
            let capabilities = Capabilities::new();
            let version = Version::new(1, 0, 0);

            // Test that capabilities with versions serialize correctly
            let mut test_capabilities = Capabilities::new();
            test_capabilities.provides("api", Version::new(1, 0, 0));
            test_capabilities.provides("database", Version::new(2, 1, 0));
            test_capabilities.requires("logging", Version::new(1, 0, 0));

            // Serialize and deserialize capabilities
            let serialized = serde_json::to_string(&test_capabilities).unwrap();
            let deserialized: Capabilities = serde_json::from_str(&serialized).unwrap();

            assert_eq!(test_capabilities.provides.len(), deserialized.provides.len());
            assert_eq!(test_capabilities.requires.len(), deserialized.requires.len());
        }
    }

    mod format_interoperability_tests {
        use super::*;

        #[test]
        fn test_cross_format_compatibility() {
            let original_data = create_complex_test_data();

            // Serialize in each format
            let json_data = serde_json::to_string(&original_data).unwrap();
            let yaml_data = serde_yaml::to_string(&original_data).unwrap();
            let msgpack_data = rmp_serde::to_vec(&original_data).unwrap();

            // Cross-format deserialization
            let from_json: ComplexTestData = serde_json::from_str(&json_data).unwrap();
            let from_yaml: ComplexTestData = serde_yaml::from_str(&yaml_data).unwrap();
            let from_msgpack: ComplexTestData = rmp_serde::from_slice(&msgpack_data).unwrap();

            // All should produce the same result
            assert_eq!(original_data, from_json);
            assert_eq!(original_data, from_yaml);
            assert_eq!(original_data, from_msgpack);
        }

        #[test]
        fn test_data_integrity_across_formats() {
            let test_cases = vec![
                create_basic_test_data(),
                create_complex_test_data(),
            ];

            for original_data in test_cases {
                // Test JSON -> YAML -> JSON round-trip
                let json_serialized = serde_json::to_string(&original_data).unwrap();
                let intermediate_yaml: TestComponentData = serde_yaml::from_str(&serde_yaml::to_string(&serde_json::from_str::<TestComponentData>(&json_serialized).unwrap()).unwrap()).unwrap();
                let final_json: TestComponentData = serde_json::from_str(&serde_json::to_string(&intermediate_yaml).unwrap()).unwrap();

                assert_eq!(original_data, final_json);

                // Test JSON -> MessagePack -> JSON round-trip
                let msgpack_serialized = rmp_serde::to_vec(&original_data).unwrap();
                let from_msgpack: TestComponentData = rmp_serde::from_slice(&msgpack_serialized).unwrap();
                let back_to_json: TestComponentData = serde_json::from_str(&serde_json::to_string(&from_msgpack).unwrap()).unwrap();

                assert_eq!(original_data, back_to_json);
            }
        }
    }

    mod serialization_performance_tests {
        use super::*;

        #[test]
        fn test_serialization_speed() {
            let data = create_complex_test_data();

            // Test JSON serialization speed
            let start = std::time::Instant::now();
            for _ in 0..1000 {
                let _ = serde_json::to_string(&data).unwrap();
            }
            let json_duration = start.elapsed();

            // Test MessagePack serialization speed
            let start = std::time::Instant::now();
            for _ in 0..1000 {
                let _ = rmp_serde::to_vec(&data).unwrap();
            }
            let msgpack_duration = start.elapsed();

            // MessagePack should generally be faster for binary data
            println!("JSON: {:?}, MessagePack: {:?}", json_duration, msgpack_duration);
        }

        #[test]
        fn test_deserialization_speed() {
            let data = create_complex_test_data();
            let json_data = serde_json::to_string(&data).unwrap();
            let msgpack_data = rmp_serde::to_vec(&data).unwrap();

            // Test JSON deserialization speed
            let start = std::time::Instant::now();
            for _ in 0..1000 {
                let _ = serde_json::from_str::<ComplexTestData>(&json_data).unwrap();
            }
            let json_duration = start.elapsed();

            // Test MessagePack deserialization speed
            let start = std::time::Instant::now();
            for _ in 0..1000 {
                let _ = rmp_serde::from_slice::<ComplexTestData>(&msgpack_data).unwrap();
            }
            let msgpack_duration = start.elapsed();

            println!("JSON deserialization: {:?}, MessagePack deserialization: {:?}", json_duration, msgpack_duration);
        }

        #[test]
        fn test_large_data_structure_serialization() {
            // Create a large data structure
            let mut large_data = create_complex_test_data();
            for i in 0..1000 {
                large_data.dependencies.push(DependencyInfo {
                    dependency_id: format!("large-dep-{}", i),
                    version: Version::new(1, 0, 0),
                    required_capabilities: vec!["capability".to_string()],
                });
            }

            // Test serialization of large data
            let start = std::time::Instant::now();
            let serialized = serde_json::to_string(&large_data).unwrap();
            let serialization_time = start.elapsed();

            let start = std::time::Instant::now();
            let _ = serde_json::from_str::<ComplexTestData>(&serialized).unwrap();
            let deserialization_time = start.elapsed();

            println!("Large data serialization: {:?}, deserialization: {:?}", serialization_time, deserialization_time);
            assert!(serialization_time < Duration::from_secs(1));
            assert!(deserialization_time < Duration::from_secs(1));
        }
    }

    mod error_handling_tests {
        use super::*;

        #[test]
        fn test_malformed_data_handling() {
            let malformed_cases = vec![
                ("", "empty string"),
                ("{", "incomplete JSON"),
                ("[]", "empty array"),
                ("null", "null value"),
                ("\"string\"", "string instead of object"),
                ("123", "number instead of object"),
            ];

            for (malformed_data, description) in malformed_cases {
                let json_result: Result<TestComponentData, _> = serde_json::from_str(malformed_data);
                let yaml_result: Result<TestComponentData, _> = serde_yaml::from_str(malformed_data);
                let msgpack_result: Result<TestComponentData, _> = rmp_serde::from_slice(malformed_data.as_bytes());

                assert!(json_result.is_err(), "JSON should fail for {}", description);
                assert!(yaml_result.is_err(), "YAML should fail for {}", description);
                assert!(msgpack_result.is_err(), "MessagePack should fail for {}", description);
            }
        }

        #[test]
        fn test_corruption_detection() {
            let original_data = create_basic_test_data();
            
            // Create valid serialized data
            let mut serialized = rmp_serde::to_vec(&original_data).unwrap();
            
            // Corrupt the data in various ways
            let corruption_tests = vec![
                { let mut data = serialized.clone(); data.push(0xFF); data }, // Add extra byte
                { let mut data = serialized.clone(); data.pop(); data }, // Remove last byte
                { let mut data = serialized.clone(); data[0] = 0xFF; data }, // Corrupt first byte
                { let mut data = serialized.clone(); data[serialized.len() / 2] = 0xFF; data }, // Corrupt middle byte
            ];

            for (i, corrupted_data) in corruption_tests.into_iter().enumerate() {
                let result: Result<TestComponentData, _> = rmp_serde::from_slice(&corrupted_data);
                assert!(result.is_err(), "Corruption test {} should detect error", i);
            }
        }
    }

    // Helper functions to create test data
    fn create_basic_test_data() -> TestComponentData {
        TestComponentData {
            id: "basic-test-component".to_string(),
            name: "Basic Test Component".to_string(),
            version: Version::new(1, 0, 0),
            capabilities: vec!["basic".to_string()],
            configuration: HashMap::new(),
            metadata: TestMetadata {
                author: "Test Suite".to_string(),
                description: "Basic test component".to_string(),
                created_at: "2023-01-01T00:00:00Z".to_string(),
                tags: vec!["test".to_string()],
            },
        }
    }

    fn create_complex_test_data() -> ComplexTestData {
        ComplexTestData {
            component: create_basic_test_data(),
            dependencies: vec![
                DependencyInfo {
                    dependency_id: "logger".to_string(),
                    version: Version::new(1, 0, 0),
                    required_capabilities: vec!["logging".to_string()],
                },
            ],
            performance_profile: PerformanceProfile {
                average_execution_time: Duration::from_millis(100),
                memory_usage: 1024 * 1024,
                cpu_usage: 50.0,
                throughput: 100.0,
                error_rate: 0.0,
            },
            security_context: SecurityContext {
                component_id: ComponentId::new("complex-test"),
                permissions: Permissions::default(),
                resource_limits: ResourceLimits {
                    max_memory: 512 * 1024 * 1024,
                    max_cpu_percent: 75.0,
                    max_file_descriptors: 128,
                    max_network_connections: 10,
                },
                isolation_level: IsolationLevel::Thread,
                audit_trail: Arc::new(std::sync::Mutex::new(Vec::new())),
            },
        }
    }
}
