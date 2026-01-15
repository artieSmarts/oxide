//! Oxide Component System - Component Registry
//! 
//! This module implements the concurrent component registry using DashMap for
//! lock-free access to component instances, metadata, and lifecycle state.

use std::collections::HashMap;
use std::sync::Arc;
use dashmap::DashMap;
use arc_swap::ArcSwap;
use async_trait::async_trait;
use tracing::{debug, warn, error, info};

use crate::core::types::*;
use crate::core::component::{Component, ComponentHandle};
use crate::error::{OxideError, OxideResult, ValidationResult};

/// Component entry in the registry
#[derive(Debug, Clone)]
pub struct ComponentEntry {
    pub component: Arc<dyn Component>,
    pub metadata: ComponentMetadata,
    pub lifecycle_state: Arc<AtomicLifecycleState>,
    pub performance_profile: Arc<PerformanceProfile>,
    pub security_context: Arc<SecurityContext>,
    pub registration_time: std::time::Instant,
    pub last_accessed: std::time::Instant,
}

/// Performance profile for a component
#[derive(Debug, Clone)]
pub struct PerformanceProfile {
    pub average_execution_time: std::time::Duration,
    pub memory_usage: u64,
    pub cpu_usage: f32,
    pub throughput: f64,
    pub error_rate: f64,
}

/// Security context for a component
#[derive(Debug, Clone)]
pub struct SecurityContext {
    pub component_id: ComponentId,
    pub permissions: Permissions,
    pub resource_limits: ResourceLimits,
    pub isolation_level: IsolationLevel,
    pub audit_trail: Arc<Mutex<Vec<SecurityEvent>>>,
}

/// Permissions for component operations
#[derive(Debug, Clone, Default)]
pub struct Permissions {
    pub can_access_network: bool,
    pub can_access_filesystem: bool,
    pub can_create_processes: bool,
    pub can_modify_system_state: bool,
    pub custom_permissions: HashMap<String, bool>,
}

/// Resource limits for a component
#[derive(Debug, Clone)]
pub struct ResourceLimits {
    pub max_memory: u64,
    pub max_cpu_percent: f32,
    pub max_file_descriptors: u32,
    pub max_network_connections: u32,
}

/// Isolation level for component execution
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsolationLevel {
    None,
    Thread,
    Process,
    Container,
}

/// Security event for audit trail
#[derive(Debug, Clone)]
pub struct SecurityEvent {
    pub timestamp: std::time::Instant,
    pub event_type: SecurityEventType,
    pub description: String,
    pub allowed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityEventType {
    CapabilityAccess,
    ResourceAccess,
    NetworkAccess,
    FilesystemAccess,
    ProcessCreation,
}

/// Component registry with concurrent access using DashMap
#[derive(Debug)]
pub struct ComponentRegistry {
    /// Main component registry with lock-free concurrent access
    components: Arc<DashMap<ComponentId, ComponentEntry>>,
    
    /// Dependency graph for dependency resolution
    dependency_graph: Arc<DashMap<ComponentId, Vec<ComponentId>>>,
    
    /// Capability index for fast capability-based queries
    capability_index: Arc<DashMap<String, HashSet<ComponentId>>>,
    
    /// Version cache for compatibility checking
    version_cache: Arc<ArcSwap<VersionCache>>,
    
    /// Metrics collection
    registry_metrics: Arc<RegistryMetrics>,
}

/// Version cache for efficient version compatibility checking
#[derive(Debug, Clone)]
pub struct VersionCache {
    pub component_versions: HashMap<ComponentId, Version>,
    pub capability_versions: HashMap<String, HashMap<ComponentId, Version>>,
    pub compatibility_matrix: HashMap<(ComponentId, ComponentId), bool>,
}

/// Registry metrics for monitoring
#[derive(Debug, Clone, Default)]
pub struct RegistryMetrics {
    pub total_components: std::sync::atomic::AtomicU64,
    pub active_components: std::sync::atomic::AtomicU64,
    pub registration_count: std::sync::atomic::AtomicU64,
    pub lookup_count: std::sync::atomic::AtomicU64,
    pub lookup_errors: std::sync::atomic::AtomicU64,
}

impl ComponentRegistry {
    /// Create a new empty component registry
    pub fn new() -> Self {
        Self {
            components: Arc::new(DashMap::new()),
            dependency_graph: Arc::new(DashMap::new()),
            capability_index: Arc::new(DashMap::new()),
            version_cache: Arc::new(ArcSwap::new(Arc::new(VersionCache {
                component_versions: HashMap::new(),
                capability_versions: HashMap::new(),
                compatibility_matrix: HashMap::new(),
            }))),
            registry_metrics: Arc::new(RegistryMetrics::default()),
        }
    }
    
    /// Register a new component
    pub async fn register(&self, component: Arc<dyn Component>) -> OxideResult<ComponentHandle> {
        let component_id = component.id().clone();
        let metadata = component.metadata().clone();
        
        // Check if component already exists
        if self.components.contains_key(&component_id) {
            return Err(OxideError::exists(component_id.as_str()));
        }
        
        // Validate component before registration
        let validation_result = component.validate_security()?;
        if !validation_result.is_valid {
            return Err(OxideError::validation(format!(
                "Component {} failed security validation: {:?}",
                component_id, validation_result.errors
            )));
        }
        
        // Create component entry
        let entry = ComponentEntry {
            component: Arc::clone(&component),
            metadata: metadata.clone(),
            lifecycle_state: Arc::new(AtomicLifecycleState::new(LifecycleState::Uninitialized)),
            performance_profile: Arc::new(PerformanceProfile {
                average_execution_time: std::time::Duration::from_millis(0),
                memory_usage: 0,
                cpu_usage: 0.0,
                throughput: 0.0,
                error_rate: 0.0,
            }),
            security_context: Arc::new(SecurityContext {
                component_id: component_id.clone(),
                permissions: Permissions::default(),
                resource_limits: ResourceLimits {
                    max_memory: 1024 * 1024 * 1024, // 1GB default
                    max_cpu_percent: 50.0,
                    max_file_descriptors: 100,
                    max_network_connections: 10,
                },
                isolation_level: IsolationLevel::Thread,
                audit_trail: Arc::new(Mutex::new(Vec::new())),
            }),
            registration_time: std::time::Instant::now(),
            last_accessed: std::time::Instant::now(),
        };
        
        // Insert into registry
        self.components.insert(component_id.clone(), entry);
        
        // Update capability index
        for (capability, version) in metadata.capabilities.provides.clone() {
            self.capability_index
                .entry(capability.clone())
                .or_insert_with(HashSet::new)
                .insert(component_id.clone());
        }
        
        // Update version cache
        self.update_version_cache(&component_id, &metadata.version);
        
        // Update metrics
        self.registry_metrics.total_components.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.registry_metrics.registration_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        debug!("Component {} registered successfully", component_id);
        
        Ok(ComponentHandle::new(
            component_id,
            Arc::new(AtomicLifecycleState::new(LifecycleState::Uninitialized)),
        ))
    }
    
    /// Get a component by ID
    pub async fn get(&self, component_id: &ComponentId) -> OxideResult<Arc<dyn Component>> {
        self.registry_metrics.lookup_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        match self.components.get(component_id) {
            Some(entry) => {
                let mut entry = entry;
                entry.last_accessed = std::time::Instant::now();
                Ok(Arc::clone(&entry.component))
            }
            None => {
                self.registry_metrics.lookup_errors.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                Err(OxideError::not_found(component_id.as_str()))
            }
        }
    }
    
    /// Find components by capability
    pub async fn find_by_capability(&self, capability: &str) -> OxideResult<Vec<Arc<dyn Component>>> {
        let mut result = Vec::new();
        
        if let Some(component_ids) = self.capability_index.get(capability) {
            for component_id in component_ids.iter() {
                if let Some(entry) = self.components.get(component_id) {
                    result.push(Arc::clone(&entry.component));
                }
            }
        }
        
        if result.is_empty() {
            return Err(OxideError::validation(format!(
                "No components found with capability '{}'",
                capability
            )));
        }
        
        Ok(result)
    }
    
    /// Find components by version compatibility
    pub async fn find_by_version(&self, version: &Version) -> OxideResult<Vec<Arc<dyn Component>>> {
        let mut result = Vec::new();
        
        for entry in self.components.iter() {
            if entry.metadata.version.is_compatible_with(version) {
                result.push(Arc::clone(&entry.component));
            }
        }
        
        if result.is_empty() {
            return Err(OxideError::validation(format!(
                "No components found compatible with version {}",
                version
            )));
        }
        
        Ok(result)
    }
    
    /// Unregister a component
    pub async fn unregister(&self, component_id: &ComponentId) -> OxideResult<()> {
        // Remove from main registry
        if let Some((_, entry)) = self.components.remove(component_id) {
            // Remove from capability index
            for (capability, _) in entry.metadata.capabilities.provides.clone() {
                if let Some(mut component_ids) = self.capability_index.get(&capability) {
                    component_ids.remove(component_id);
                    if component_ids.is_empty() {
                        self.capability_index.remove(&capability);
                    }
                }
            }
            
            // Update metrics
            self.registry_metrics.total_components.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            
            debug!("Component {} unregistered successfully", component_id);
            Ok(())
        } else {
            Err(OxideError::not_found(component_id.as_str()))
        }
    }
    
    /// List all registered components
    pub async fn list(&self) -> Vec<ComponentId> {
        self.components
            .iter()
            .map(|entry| entry.key().clone())
            .collect()
    }
    
    /// Get registry statistics
    pub fn get_stats(&self) -> RegistryStats {
        RegistryStats {
            total_components: self.registry_metrics.total_components.load(std::sync::atomic::Ordering::Relaxed),
            active_components: self.registry_metrics.active_components.load(std::sync::atomic::Ordering::Relaxed),
            registration_count: self.registry_metrics.registration_count.load(std::sync::atomic::Ordering::Relaxed),
            lookup_count: self.registry_metrics.lookup_count.load(std::sync::atomic::Ordering::Relaxed),
            lookup_errors: self.registry_metrics.lookup_errors.load(std::sync::atomic::Ordering::Relaxed),
            capability_count: self.capability_index.len() as u64,
        }
    }
    
    /// Update the version cache
    fn update_version_cache(&self, component_id: &ComponentId, version: &Version) {
        let mut cache = self.version_cache.load_full();
        cache.component_versions.insert(component_id.clone(), version.clone());
        
        // Update compatibility matrix for all other components
        for (other_id, other_version) in cache.component_versions.iter() {
            if other_id != component_id {
                let compatibility = version.is_compatible_with(other_version);
                cache.compatibility_matrix.insert(
                    (component_id.clone(), other_id.clone()),
                    compatibility,
                );
                cache.compatibility_matrix.insert(
                    (other_id.clone(), component_id.clone()),
                    other_version.is_compatible_with(version),
                );
            }
        }
        
        self.version_cache.store(Arc::new(cache));
    }
    
    /// Check if two components are compatible
    pub fn are_compatible(&self, id1: &ComponentId, id2: &ComponentId) -> bool {
        let cache = self.version_cache.load();
        cache.compatibility_matrix
            .get(&(id1.clone(), id2.clone()))
            .copied()
            .unwrap_or(false)
    }
    
    /// Resolve component dependencies
    pub async fn resolve_dependencies(&self, component_id: &ComponentId) -> OxideResult<Vec<ComponentId>> {
        // This is a simplified dependency resolution
        // In a real implementation, this would be much more sophisticated
        
        if let Some(entry) = self.components.get(component_id) {
            let mut dependencies = Vec::new();
            
            for (capability, required_version) in entry.metadata.capabilities.requires.clone() {
                // Find components that provide this capability
                if let Some(providing_components) = self.capability_index.get(&capability) {
                    for provider_id in providing_components.iter() {
                        if let Some(provider_entry) = self.components.get(provider_id) {
                            if provider_entry.metadata.version.is_compatible_with(&required_version) {
                                if provider_id != component_id {
                                    dependencies.push(provider_id.clone());
                                }
                                break;
                            }
                        }
                    }
                }
            }
            
            Ok(dependencies)
        } else {
            Err(OxideError::not_found(component_id.as_str()))
        }
    }
}

/// Statistics about the registry
#[derive(Debug, Clone)]
pub struct RegistryStats {
    pub total_components: u64,
    pub active_components: u64,
    pub registration_count: u64,
    pub lookup_count: u64,
    pub lookup_errors: u64,
    pub capability_count: u64,
}

impl Default for ComponentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for Permissions {
    fn default() -> Self {
        Self {
            can_access_network: false,
            can_access_filesystem: false,
            can_create_processes: false,
            can_modify_system_state: false,
            custom_permissions: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::component::TestComponent;
    
    #[tokio::test]
    async fn test_component_registration() {
        let registry = ComponentRegistry::new();
        let component = Arc::new(TestComponent::new(ComponentId::new("test-component")));
        
        let handle = registry.register(Arc::clone(&component)).await.unwrap();
        assert_eq!(handle.id().as_str(), "test-component");
        
        let retrieved = registry.get(handle.id()).await.unwrap();
        assert_eq!(retrieved.id(), component.id());
    }
    
    #[tokio::test]
    async fn test_duplicate_registration() {
        let registry = ComponentRegistry::new();
        let component = Arc::new(TestComponent::new(ComponentId::new("test-component")));
        
        registry.register(Arc::clone(&component)).await.unwrap();
        
        let result = registry.register(component).await;
        assert!(matches!(result, Err(OxideError::ComponentExists { .. })));
    }
    
    #[tokio::test]
    async fn test_capability_lookup() {
        let registry = ComponentRegistry::new();
        let component = Arc::new(TestComponent::new(ComponentId::new("test-component")));
        
        registry.register(component).await.unwrap();
        
        let found = registry.find_by_capability("test-capability").await.unwrap();
        assert_eq!(found.len(), 1);
    }
    
    #[tokio::test]
    async fn test_nonexistent_component() {
        let registry = ComponentRegistry::new();
        
        let result = registry.get(&ComponentId::new("nonexistent")).await;
        assert!(matches!(result, Err(OxideError::ComponentNotFound { .. })));
    }
}