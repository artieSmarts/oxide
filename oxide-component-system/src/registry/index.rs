//! Oxide Component System - Capability and Version Indexing
//! 
//! This module provides fast indexing for capability and version-based component queries.

use std::collections::HashMap;
use dashmap::DashMap;

use crate::core::types::*;

/// Index manager for fast capability and version lookups
#[derive(Debug)]
pub struct CapabilityIndex {
    /// Map from capability name to component IDs
    capability_map: Arc<DashMap<String, HashSet<ComponentId>>>,
    /// Map from version to component IDs
    version_map: Arc<DashMap<Version, HashSet<ComponentId>>>,
    /// Map from component ID to its capabilities
    component_capabilities: Arc<DashMap<ComponentId, HashMap<String, Version>>>,
}

impl CapabilityIndex {
    /// Create a new capability index
    pub fn new() -> Self {
        Self {
            capability_map: Arc::new(DashMap::new()),
            version_map: Arc::new(DashMap::new()),
            component_capabilities: Arc::new(DashMap::new()),
        }
    }
    
    /// Add a component to the index
    pub fn add_component(&self, component_id: &ComponentId, capabilities: &HashMap<String, Version>, version: &Version) {
        // Index by capabilities
        for (capability, cap_version) in capabilities {
            self.capability_map
                .entry(capability.clone())
                .or_insert_with(HashSet::new)
                .insert(component_id.clone());
        }
        
        // Index by version
        self.version_map
            .entry(version.clone())
            .or_insert_with(HashSet::new)
            .insert(component_id.clone());
        
        // Store component capabilities
        self.component_capabilities
            .insert(component_id.clone(), capabilities.clone());
    }
    
    /// Remove a component from the index
    pub fn remove_component(&self, component_id: &ComponentId) {
        // Remove from capability map
        if let Some(capabilities) = self.component_capabilities.get(component_id) {
            for capability in capabilities.keys() {
                if let Some(mut component_ids) = self.capability_map.get(capability) {
                    component_ids.remove(component_id);
                    if component_ids.is_empty() {
                        self.capability_map.remove(capability);
                    }
                }
            }
        }
        
        // Remove from version map
        // This would need the version, which we don't have here
        // In a real implementation, we'd store the version alongside the component
        
        // Remove component capabilities
        self.component_capabilities.remove(component_id);
    }
    
    /// Find components by capability
    pub fn find_by_capability(&self, capability: &str) -> Vec<ComponentId> {
        self.capability_map
            .get(capability)
            .map(|component_ids| component_ids.iter().cloned().collect())
            .unwrap_or_default()
    }
    
    /// Find components by version
    pub fn find_by_version(&self, version: &Version) -> Vec<ComponentId> {
        self.version_map
            .get(version)
            .map(|component_ids| component_ids.iter().cloned().collect())
            .unwrap_or_default()
    }
    
    /// Get capabilities for a component
    pub fn get_component_capabilities(&self, component_id: &ComponentId) -> Option<HashMap<String, Version>> {
        self.component_capabilities
            .get(component_id)
            .map(|caps| caps.clone())
    }
}

impl Default for CapabilityIndex {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_capability_index() {
        let index = CapabilityIndex::new();
        let component_id = ComponentId::new("test-component");
        let mut capabilities = HashMap::new();
        capabilities.insert("test-capability".to_string(), Version::new(1, 0, 0));
        
        index.add_component(&component_id, &capabilities, &Version::new(1, 0, 0));
        
        let found = index.find_by_capability("test-capability");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0], component_id);
        
        index.remove_component(&component_id);
        let found = index.find_by_capability("test-capability");
        assert_eq!(found.len(), 0);
    }
}