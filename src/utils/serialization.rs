//! Centralized Serialization Module
//!
//! Consolidates all JSON and serialization implementations across Oxide.
//! Uses custom_serde_json for zero-dependency serialization.

use crate::custom_serde::{Deserialize, Serialize};
use crate::custom_serde_json::Value;
use crate::error_unified::{OxideError, OxideResult};

/// Serialize data to JSON bytes
pub fn json_serialize<T: Serialize>(data: &T) -> OxideResult<Vec<u8>> {
    crate::custom_serde_json::to_string(data)
        .map(|s| s.into_bytes())
        .map_err(|e| OxideError::Custom(format!("JSON serialization failed: {}", e)))
}

/// Deserialize data from JSON bytes
pub fn json_deserialize<T: for<'de> Deserialize<'de>>(data: &[u8]) -> OxideResult<T> {
    let s = std::str::from_utf8(data)
        .map_err(|e| OxideError::Custom(format!("Invalid UTF-8: {}", e)))?;
    crate::custom_serde_json::from_str(s)
        .map_err(|e| OxideError::Custom(format!("JSON deserialization failed: {}", e)))
}

/// Serialize data to JSON string
pub fn json_serialize_string<T: Serialize>(data: &T) -> OxideResult<String> {
    crate::custom_serde_json::to_string(data)
        .map_err(|e| OxideError::Custom(format!("JSON string serialization failed: {}", e)))
}

/// Deserialize data from JSON string
pub fn json_deserialize_string<T: for<'de> Deserialize<'de>>(s: &str) -> OxideResult<T> {
    crate::custom_serde_json::from_str(s)
        .map_err(|e| OxideError::Custom(format!("JSON string deserialization failed: {}", e)))
}

/// Serialize to Value
pub fn to_value<T: Serialize>(data: &T) -> OxideResult<Value> {
    let s = crate::custom_serde_json::to_string(data)
        .map_err(|e| OxideError::Custom(format!("JSON serialization failed: {}", e)))?;
    crate::custom_serde_json::from_str(&s)
        .map_err(|e| OxideError::Custom(format!("JSON to Value failed: {}", e)))
}

/// Deserialize from Value
pub fn from_value<T: for<'de> Deserialize<'de>>(value: Value) -> OxideResult<T> {
    let s = crate::custom_serde_json::to_string(&value)
        .map_err(|e| OxideError::Custom(format!("Value to JSON failed: {}", e)))?;
    crate::custom_serde_json::from_str(&s)
        .map_err(|e| OxideError::Custom(format!("Value deserialization failed: {}", e)))
}
