//! Oxide Component System - Component Context
//! 
//! This module defines the component execution context and service extensions.

use async_trait::async_trait;
use std::sync::Arc;

use crate::core::types::*;
use crate::error::{OxideError, OxideResult};

/// Extension traits for system services (to avoid circular dependencies)
#[async_trait]
pub trait ComponentRegistryExt: Send + Sync {
    async fn get_component(&self, id: &ComponentId) -> OxideResult<Arc<dyn crate::core::component::Component>>;
    async fn find_by_capability(&self, capability: &str) -> OxideResult<Vec<Arc<dyn crate::core::component::Component>>>;
}

#[async_trait]
pub trait SecurityManagerExt: Send + Sync {
    async fn check_capability(&self, component_id: &ComponentId, capability: &str) -> OxideResult<bool>;
}

#[async_trait]
pub trait PerformanceMonitorExt: Send + Sync {
    async fn record_metric(&self, component_id: &ComponentId, name: &str, value: f64);
}

#[async_trait]
pub trait ConfigurationManagerExt: Send + Sync {
    async fn get_component_config(&self, component_id: &ComponentId) -> OxideResult<crate::core::component::ComponentConfig>;
}

#[async_trait]
pub trait SerializationManagerExt: Send + Sync {
    async fn serialize<T>(&self, data: &T) -> OxideResult<Vec<u8>>
    where
        T: serde::Serialize;
    async fn deserialize<T>(&self, data: &[u8]) -> OxideResult<T>
    where
        T: serde::de::DeserializeOwned;
}