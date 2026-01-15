//! Serialization Manager
//! 
//! This module provides the serialization manager implementation.

use crate::error::{OxideError, OxideResult};
use serde::{Serialize, Deserialize};

/// Serialization manager for handling different serialization formats
#[derive(Debug)]
pub struct SerializationManager {
    default_format: SerializationFormat,
}

impl Default for SerializationManager {
    fn default() -> Self {
        Self::new(SerializationFormat::Json)
    }
}

impl SerializationManager {
    /// Create a new serialization manager
    pub fn new(default_format: SerializationFormat) -> Self {
        Self { default_format }
    }
    
    /// Serialize data using the default format
    pub async fn serialize<T>(&self, data: &T) -> OxideResult<Vec<u8>>
    where
        T: Serialize,
    {
        match self.default_format {
            SerializationFormat::Json => {
                let serialized = serde_json::to_vec(data)
                    .map_err(|e| OxideError::execution(format!("JSON serialization failed: {}", e)))?;
                Ok(serialized)
            }
            SerializationFormat::Yaml => {
                let serialized = serde_yaml::to_string(data)
                    .map_err(|e| OxideError::execution(format!("YAML serialization failed: {}", e)))?;
                Ok(serialized.into_bytes())
            }
            SerializationFormat::MessagePack => {
                let serialized = rmp_serde::to_vec(data)
                    .map_err(|e| OxideError::execution(format!("MessagePack serialization failed: {}", e)))?;
                Ok(serialized)
            }
        }
    }
    
    /// Deserialize data using the default format
    pub async fn deserialize<T>(&self, data: &[u8]) -> OxideResult<T>
    where
        T: DeserializeOwned,
    {
        match self.default_format {
            SerializationFormat::Json => {
                let deserialized = serde_json::from_slice(data)
                    .map_err(|e| OxideError::execution(format!("JSON deserialization failed: {}", e)))?;
                Ok(deserialized)
            }
            SerializationFormat::Yaml => {
                let deserialized = serde_yaml::from_str(std::str::from_utf8(data)
                    .map_err(|e| OxideError::execution(format!("YAML data conversion failed: {}", e)))?)
                    .map_err(|e| OxideError::execution(format!("YAML deserialization failed: {}", e)))?;
                Ok(deserialized)
            }
            SerializationFormat::MessagePack => {
                let deserialized = rmp_serde::from_slice(data)
                    .map_err(|e| OxideError::execution(format!("MessagePack deserialization failed: {}", e)))?;
                Ok(deserialized)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerializationFormat {
    Json,
    Yaml,
    MessagePack,
}

impl Default for SerializationFormat {
    fn default() -> Self {
        Self::Json
    }
}

use serde::de::DeserializeOwned;