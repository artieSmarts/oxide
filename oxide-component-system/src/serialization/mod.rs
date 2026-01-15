//! Oxide Component System - Serialization Framework
//! 
//! Multi-format serialization support with version migration.

pub mod manager;
pub mod formats;
pub mod version;

pub use manager::*;

#[derive(Debug)]
pub struct SerializationManager;

impl SerializationManager {
    pub fn new() -> Self {
        Self
    }
    
    pub async fn serialize<T>(&self, data: &T) -> crate::error::OxideResult<Vec<u8>>
    where
        T: serde::Serialize,
    {
        let serialized = serde_json::to_vec(data)
            .map_err(|e| crate::error::OxideError::serialization(e.to_string()))?;
        Ok(serialized)
    }
    
    pub async fn deserialize<T>(&self, data: &[u8]) -> crate::error::OxideResult<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let deserialized = serde_json::from_slice(data)
            .map_err(|e| crate::error::OxideError::deserialization(e.to_string()))?;
        Ok(deserialized)
    }
}