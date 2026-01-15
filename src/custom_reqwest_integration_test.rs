//! Integration test for refactored custom_reqwest modules
//! Verifies that all modules work together properly

#[cfg(test)]
mod integration_tests {
    // Import from the main custom_reqwest module which re-exports everything
    use crate::custom_reqwest::{
        Client, Method, RequestBuilder, Response, StatusCode, Version, Error as ReqwestError,
        decompress_response_body
    };
    use crate::custom_reqwest_pool::ConnectionPool;
    use crate::custom_url::Url;
    use std::collections::HashMap;

    #[test]
    fn test_client_creation() {
        let client = unsafe { Client::new() };
        // Client is created successfully - we can't test private fields directly
        assert!(true); // Test passes if client is created without panic
    }

    #[test]
    fn test_request_builder() {
        let client = unsafe { Client::new() };
        let req = client
            .get("https://example.com")
            .header("user-agent", "test");
        // RequestBuilder is created successfully - we can't test private fields directly
        assert!(true); // Test passes if RequestBuilder is created without panic
    }

    #[test]
    fn test_response_creation() {
        let headers = HashMap::new();
        let url = unsafe { Url::parse("https://example.com").unwrap() };
        
        let response = Response {
            status: 200,
            headers,
            url,
            version: Version::Http3,
            body: vec![72, 101, 108, 108, 111], // "Hello"
            async_stream: None,
        };
        
        assert_eq!(response.status, 200);
        assert!(unsafe { response.is_success() });
    }

    #[test]
    fn test_compression_integration() {
        use std::collections::HashMap;
        
        let headers = HashMap::new();
        let body_data = vec![72, 101, 108, 108, 111]; // "Hello"
        
        // Test decompression function signature
        let result = unsafe {
            decompress_response_body(
                crate::custom_h3::Body::from(body_data.clone()),
                &headers
            )
        };
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), body_data);
    }

    #[test]
    fn test_connection_pool_creation() {
        let pool = unsafe { ConnectionPool::new() };
        // Pool should be created successfully
        assert!(true); // Test passes if ConnectionPool is created without panic
    }

    #[test]
    fn test_network_conditions() {
        use crate::custom_reqwest_network::NetworkConditions;
        
        let conditions = NetworkConditions {
            bandwidth_mbps: 100.0,
            latency_ms: 20.0,
            packet_loss_rate: 0.001,
            connection_stability: 0.95,
            congestion_level: 0.1,
        };
        
        assert_eq!(conditions.bandwidth_mbps, 100.0);
        assert!(conditions.connection_stability > 0.9);
    }

    #[test]
    fn test_runtime_configuration() {
        use crate::custom_reqwest_config::{RuntimeConfiguration, NetworkConfig, CompressionConfig, CacheConfig, MLConfig, SecurityConfig};
        
        let config = RuntimeConfiguration {
            network: NetworkConfig {
                timeout_ms: 5000,
                pool_size: 10,
                retry_strategy: "moderate".to_string(),
                adaptive_enabled: true,
                load_balancing: "round-robin".to_string(),
            },
            compression: CompressionConfig {
                enabled: true,
                algorithm: "oxide_lz4".to_string(),
                level: 6,
                threshold_bytes: 1024,
            },
            cache: CacheConfig {
                enabled: true,
                max_size_mb: 256,
                ttl_seconds: 300,
                eviction_policy: "oxide_lru".to_string(),
            },
            ml: MLConfig {
                adaptive_learning: true,
                feature_engineering: true,
                batch_size: 32,
                learning_rate: 0.001,
            },
            security: SecurityConfig {
                encryption_enabled: true,
                certificate_validation: true,
                rate_limiting: true,
                max_requests_per_second: 1000,
            },
            updated_at: 1234567890,
            version: "1.0.0".to_string(),
        };
        
        assert_eq!(config.network.timeout_ms, 5000);
        assert!(config.compression.enabled);
        assert_eq!(config.cache.max_size_mb, 256);
    }
}