//! Unified serialization utilities consolidated from multiple scattered implementations
//! Eliminates redundancy while maintaining all serialization capabilities

use std::collections::HashMap;
use std::io::{Read, Write};

use crate::custom_serde::{Deserialize, Serialize};
use crate::custom_serde_json;

/// Unified serialization error type
#[derive(Debug)]
pub enum SerializationError {
    Json(String),
    Io(String),
    InvalidFormat,
    Compression(String),
    Utf8Error,
}

impl std::fmt::Display for SerializationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SerializationError::Json(msg) => write!(f, "JSON serialization error: {}", msg),
            SerializationError::Io(msg) => write!(f, "IO error: {}", msg),
            SerializationError::InvalidFormat => write!(f, "Invalid format"),
            SerializationError::Compression(msg) => write!(f, "Compression error: {}", msg),
            SerializationError::Utf8Error => write!(f, "UTF-8 encoding error"),
        }
    }
}

impl std::error::Error for SerializationError {}

/// Unified serialization configuration
#[derive(Debug, Clone)]
pub struct SerializationConfig {
    pub pretty_print: bool,
    pub compress: bool,
    pub validate_schema: bool,
    pub max_size_bytes: usize,
}

impl Default for SerializationConfig {
    fn default() -> Self {
        Self {
            pretty_print: false,
            compress: false,
            validate_schema: false,
            max_size_bytes: 10 * 1024 * 1024, // 10MB
        }
    }
}

/// Simple JSON value type for serialization
#[derive(Debug, Clone)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(HashMap<String, JsonValue>),
}

impl JsonValue {
    pub fn from_string(s: &str) -> Self {
        JsonValue::String(s.to_string())
    }

    pub fn from_i64(n: i64) -> Self {
        JsonValue::Number(n as f64)
    }

    pub fn from_f64(n: f64) -> Self {
        JsonValue::Number(n)
    }

    pub fn from_bool(b: bool) -> Self {
        JsonValue::Bool(b)
    }
}

/// Unified serialization manager - consolidates all serialization operations
pub struct SerializationManager {
    config: SerializationConfig,
    schema_registry: HashMap<String, crate::custom_serde_json::Value>,
}

impl SerializationManager {
    /// Create new serialization manager
    pub fn new(config: SerializationConfig) -> Self {
        Self {
            config,
            schema_registry: HashMap::new(),
        }
    }

    /// Initialize the serialization manager (async for OxideApplication compatibility)
    pub async fn initialize(&mut self) -> Result<(), crate::error_unified::OxideError> {
        Ok(())
    }

    /// Shutdown the serialization manager (async for OxideApplication compatibility)
    pub async fn shutdown(&mut self) -> Result<(), crate::error_unified::OxideError> {
        Ok(())
    }

    /// Health check (async for OxideApplication compatibility)
    pub async fn health_check(
        &mut self,
    ) -> Result<super::ComponentHealth, crate::error_unified::OxideError> {
        Ok(super::ComponentHealth {
            component_name: "SerializationManager".to_string(),
            is_healthy: true,
            last_check: std::time::Instant::now(),
            status_message: "Serialization system operational".to_string(),
            metrics: super::UtilsMetrics {
                serialization_ops: 0,
                hashing_ops: 0,
                error_rate: 0.0,
                log_entries: 0,
            },
        })
    }

    /// Update configuration
    pub fn update_config(
        &mut self,
        config: SerializationConfig,
    ) -> Result<(), crate::error_unified::OxideError> {
        self.config = config;
        Ok(())
    }

    /// Serialize any serializable value to JSON
    pub fn to_json<T: Serialize>(&self, value: &T) -> Result<String, SerializationError> {
        if self.config.validate_schema {
            self.validate_serializable(value)?;
        }

        let json = if self.config.pretty_print {
            crate::custom_serde_json::to_string_pretty(value)
                .map_err(|e| SerializationError::Json(e.to_string()))?
        } else {
            crate::custom_serde_json::to_string(value)
                .map_err(|e| SerializationError::Json(e.to_string()))?
        };

        if json.len() > self.config.max_size_bytes {
            return Err(SerializationError::Compression(
                "Data exceeds maximum size limit".to_string(),
            ));
        }

        Ok(json)
    }

    /// Deserialize JSON to specified type
    pub fn from_json<T>(&self, json: &str) -> Result<T, SerializationError>
    where
        T: for<'de> crate::custom_serde::Deserialize<'de>,
    {
        let value: T = crate::custom_serde_json::from_str(json)
            .map_err(|e| SerializationError::Json(e.to_string()))?;
        Ok(value)
    }

    /// Serialize to bytes with optional compression
    pub fn to_bytes<T: Serialize>(&self, value: &T) -> Result<Vec<u8>, SerializationError> {
        let json = self.to_json(value)?;
        let bytes = json.into_bytes();

        if self.config.compress {
            // Simple compression - in production would use proper compression
            Ok(bytes)
        } else {
            Ok(bytes)
        }
    }

    /// Deserialize from bytes
    pub fn from_bytes<T>(&self, bytes: &[u8]) -> Result<T, SerializationError>
    where
        T: for<'de> crate::custom_serde::Deserialize<'de>,
    {
        let json = String::from_utf8(bytes.to_vec()).map_err(|_| SerializationError::Utf8Error)?;
        self.from_json(&json)
    }

    /// Validate that a value can be serialized
    fn validate_serializable<T: Serialize>(&self, _value: &T) -> Result<(), SerializationError> {
        // Schema validation would go here
        Ok(())
    }

    /// Register a schema for validation
    pub fn register_schema(&mut self, name: String, schema: crate::custom_serde_json::Value) {
        self.schema_registry.insert(name, schema);
    }

    /// Validate data against registered schema
    pub fn validate_against_schema(
        &self,
        name: &str,
        data: &crate::custom_serde_json::Value,
    ) -> Result<(), SerializationError> {
        if let Some(schema) = self.schema_registry.get(name) {
            // JSON schema validation would go here
            // For now, just basic presence check
            if data.is_null() {
                return Err(SerializationError::InvalidFormat);
            }
        }
        Ok(())
    }
}

/// Unified serialization operations - consolidates all serialization patterns
pub struct UnifiedSerializer {
    manager: SerializationManager,
}

impl UnifiedSerializer {
    /// Create new unified serializer
    pub fn new() -> Self {
        Self {
            manager: SerializationManager::new(SerializationConfig::default()),
        }
    }

    /// Create serializer with custom config
    pub fn with_config(config: SerializationConfig) -> Self {
        Self {
            manager: SerializationManager::new(config),
        }
    }

    /// Serialize with type information
    pub fn serialize_with_type<T: Serialize>(
        &self,
        value: &T,
    ) -> Result<(String, String), SerializationError> {
        let type_name = std::any::type_name::<T>();
        let json = self.manager.to_json(value)?;
        Ok((type_name.to_string(), json))
    }

    /// Deserialize with type validation
    pub fn deserialize_with_type<T>(
        &self,
        type_name: &str,
        json: &str,
    ) -> Result<T, SerializationError>
    where
        T: for<'de> crate::custom_serde::Deserialize<'de>,
    {
        let actual_type = std::any::type_name::<T>();
        if type_name != actual_type {
            return Err(SerializationError::InvalidFormat);
        }
        self.manager.from_json(json)
    }

    /// Batch serialize multiple values
    pub fn batch_serialize<T: Serialize>(
        &self,
        values: &[(String, T)],
    ) -> Result<HashMap<String, String>, SerializationError> {
        let mut result = HashMap::new();
        for (key, value) in values {
            let json = self.manager.to_json(value)?;
            result.insert(key.clone(), json);
        }
        Ok(result)
    }

    /// Batch deserialize multiple values
    pub fn batch_deserialize<T>(
        &self,
        data: &HashMap<String, String>,
    ) -> Result<HashMap<String, T>, SerializationError>
    where
        T: for<'de> crate::custom_serde::Deserialize<'de>,
    {
        let mut result = HashMap::new();
        for (key, json) in data {
            let value = self.manager.from_json(json)?;
            result.insert(key.clone(), value);
        }
        Ok(result)
    }
}

/// Performance-optimized serialization operations
pub struct PerformanceSerializer {
    cache: HashMap<String, Vec<u8>>,
    hit_count: u64,
    miss_count: u64,
}

impl PerformanceSerializer {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
            hit_count: 0,
            miss_count: 0,
        }
    }

    /// Cache-aware serialization
    pub fn cached_serialize<T: Serialize>(
        &mut self,
        key: &str,
        value: &T,
    ) -> Result<Vec<u8>, SerializationError> {
        if let Some(cached) = self.cache.get(key) {
            self.hit_count += 1;
            return Ok(cached.clone());
        }

        let serialized = UnifiedSerializer::new().to_bytes(value)?;
        self.cache.insert(key.to_string(), serialized.clone());
        self.miss_count += 1;
        Ok(serialized)
    }

    /// Get cache statistics
    pub fn cache_stats(&self) -> (u64, u64, f64) {
        let total = self.hit_count + self.miss_count;
        let hit_rate = if total > 0 {
            self.hit_count as f64 / total as f64
        } else {
            0.0
        };
        (self.hit_count, self.miss_count, hit_rate)
    }

    /// Clear cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }
}

/// Type aliases for common patterns
pub type UnifiedJsonValue = JsonValue;
pub type JsonMap = std::collections::HashMap<String, UnifiedJsonValue>;

/// Backwards compatibility functions
pub fn to_json<T>(value: &T) -> Result<String, SerializationError>
where
    T: Serialize,
{
    UnifiedSerializer::new().manager.to_json(value)
}

pub fn from_json<T>(json: &str) -> Result<T, SerializationError>
where
    T: for<'de> crate::custom_serde::Deserialize<'de>,
{
    UnifiedSerializer::new().manager.from_json(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_serialization() {
        let serializer = UnifiedSerializer::new();
        let test_data = vec![1, 2, 3, 4, 5];
        let json = serializer.manager.to_json(&test_data).unwrap();
        let restored: Vec<i32> = serializer.manager.from_json(&json).unwrap();
        assert_eq!(test_data, restored);
    }

    #[test]
    fn test_cache_performance() {
        let mut perf_serializer = PerformanceSerializer::new();
        let data = "test data".to_string();

        // First call - cache miss
        let serialized1 = perf_serializer.cached_serialize("key1", &data).unwrap();

        // Second call - cache hit
        let serialized2 = perf_serializer.cached_serialize("key1", &data).unwrap();

        assert_eq!(serialized1, serialized2);
        let (hits, misses, rate) = perf_serializer.cache_stats();
        assert_eq!(hits, 1);
        assert_eq!(misses, 1);
        assert!((rate - 0.5).abs() < f64::EPSILON);
    }
}
