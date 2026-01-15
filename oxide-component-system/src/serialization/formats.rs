//! Serialization Formats
//! 
//! This module provides serialization format definitions and utilities.

use serde::{Serialize, Deserialize};

/// Available serialization formats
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