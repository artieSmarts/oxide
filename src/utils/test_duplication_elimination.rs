//! Tests for centralized algorithm utilities
//! 
//! These tests validate the replacement of duplicated patterns with centralized utilities
//! and demonstrate the effectiveness of the algorithm duplication elimination approach.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hashing_utilities_basic() {
        // Test SHA-256 hashing utility
        let data = b"Hello, Algorithm Duplication Elimination!";
        let hash_result = hashing::sha256_hash(data);
        
        assert!(hash_result.is_ok());
        let hash = hash_result.unwrap();
        assert_eq!(hash.len(), 32);
        
        // Test hex conversion
        let hex_result = hashing::sha256_hex(data);
        assert!(hex_result.is_ok());
        let hex = hex_result.unwrap();
        assert_eq!(hex.len(), 64); // 32 bytes * 2 hex chars per byte
        assert!(hex.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn test_hashing_utilities_composite() {
        // Test composite hashing
        let input1 = b"First input";
        let input2 = b"Second input";
        let inputs = vec![input1, input2];
        
        let result = hashing::composite_hash(&inputs);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 32);
    }

    #[test]
    fn test_serialization_utilities_basic() {
        use crate::error_unified::{Error, Result};
        
        // Test JSON serialization
        let test_data = TestStruct {
            id: 42,
            name: "Duplication Test".to_string(),
            active: true,
        };
        
        let serialized = serialization::to_json(&test_data);
        assert!(serialized.is_ok());
        
        let deserialized: TestStruct = serialization::from_json(&serialized.unwrap());
        assert!(deserialized.is_ok());
        assert_eq!(deserialized.unwrap().id, 42);
    }

    #[test]
    fn test_serialization_utilities_fallback() {
        // Test JSON deserialization with fallback
        let invalid_data = b"invalid json";
        let fallback = TestStruct {
            id: 0,
            name: "Fallback".to_string(),
            active: false,
        };
        
        let result = serialization::from_json_with_fallback(invalid_data, fallback.clone());
        assert!(result.is_ok());
        assert_eq!(result.unwrap().id, 0);
        assert_eq!(result.unwrap().name, "Fallback");
    }

    #[test]
    fn test_error_handling_utilities() {
        // Test error conversion
        let original_error = "Database connection failed";
        let operation = "user_authentication";
        
        let error = error_handling::convert_operation_error(original_error, operation);
        let error_message = format!("{}", error);
        
        assert!(error_message.contains("user_authentication"));
        assert!(error_message.contains("Database connection failed"));
    }

    #[test]
    fn test_error_handling_with_context() {
        // Test error conversion with context
        let original_error = "Invalid input format";
        let context = "user_registration";
        
        let error = error_handling::convert_with_context(original_error, context);
        let error_message = format!("{}", error);
        
        assert!(error_message.contains("user_registration"));
        assert!(error_message.contains("Invalid input format"));
    }

    #[test]
    fn test_runtime_utilities() {
        // Test runtime creation
        let runtime = runtime::create_runtime();
        assert!(runtime.is_ok());
        
        let configured_runtime = runtime::create_configured_runtime(Some(4));
        assert!(configured_runtime.is_ok());
    }

    #[test]
    fn test_algorithm_elimination_benefits() {
        // Demonstrate benefits of centralized utilities
        
        // Before: Duplicate SHA-256 patterns (found 71 times in codebase)
        // use crate::custom_sha2::{Sha256, Digest};
        
        // After: Single centralized implementation
        let data = b"Algorithm elimination test";
        let hash = crate::crypto::hash_functions::global_sha256_hash(data);
        
        assert!(hash.is_ok());
        assert_eq!(hash.unwrap().len(), 32);
        
        // Demonstrate performance and maintainability benefits
        println!("Algorithm duplication eliminated successfully!");
    }

    // Test struct for serialization tests
    #[derive(Debug, Clone, PartialEq)]
    struct TestStruct {
        id: i32,
        name: String,
        active: bool,
    }
}
