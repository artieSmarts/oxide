//! Oxide Component System - Lifecycle Management
//! 
//! This module provides async lifecycle management for components.

pub mod state;
pub mod scheduler;

pub use state::*;
pub use scheduler::*;

/// Lifecycle manager for component lifecycle operations
#[derive(Debug)]
pub struct LifecycleManager {
    registry: std::sync::Arc<dyn crate::core::context::ComponentRegistryExt>,
}

impl LifecycleManager {
    pub fn new(registry: std::sync::Arc<dyn crate::core::context::ComponentRegistryExt>) -> Self {
        Self { registry }
    }
    
    pub async fn initialize_component(&self, component: &std::sync::Arc<dyn crate::core::component::Component>, context: &crate::core::component::ComponentContext) -> crate::error::OxideResult<()> {
        component.initialize(context).await
    }
    
    pub async fn start_component(&self, component: &std::sync::Arc<dyn crate::core::component::Component>, context: &crate::core::component::ComponentContext) -> crate::error::OxideResult<()> {
        component.start(context).await
    }
    
    pub async fn stop_component(&self, component: &std::sync::Arc<dyn crate::core::component::Component>, context: &crate::core::component::ComponentContext) -> crate::error::OxideResult<()> {
        component.stop(context).await
    }
    
    pub fn get_stats(&self) -> crate::lib::LifecycleStats {
        crate::lib::LifecycleStats::default()
    }
}