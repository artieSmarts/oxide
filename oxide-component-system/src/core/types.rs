//! Oxide Component System - Core Types
//! 
//! This module defines the fundamental types used throughout the component system.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use serde::{Deserialize, Serialize};
use crate::error::OxideResult;

/// Unique component identifier
#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComponentId(pub String);

impl ComponentId {
    /// Create a new component ID from a string
    pub fn new<T: Into<String>>(id: T) -> Self {
        Self(id.into())
    }
    
    /// Convert to string slice
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ComponentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Version information for components
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub pre: Option<String>,
}

impl Version {
    /// Create a new version
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
            pre: None,
        }
    }
    
    /// Create a new version with pre-release identifier
    pub fn new_with_pre<T: Into<String>>(major: u32, minor: u32, patch: u32, pre: T) -> Self {
        Self {
            major,
            minor,
            patch,
            pre: Some(pre.into()),
        }
    }
    
    /// Check if this version is compatible with another
    pub fn is_compatible_with(&self, other: &Version) -> bool {
        self.major == other.major && self.minor >= other.minor
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(f, "-{}", pre)?;
        }
        Ok(())
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let cmp = self.major.cmp(&other.major);
        if cmp != std::cmp::Ordering::Equal {
            return Some(cmp);
        }
        
        let cmp = self.minor.cmp(&other.minor);
        if cmp != std::cmp::Ordering::Equal {
            return Some(cmp);
        }
        
        let cmp = self.patch.cmp(&other.patch);
        if cmp != std::cmp::Ordering::Equal {
            return Some(cmp);
        }
        
        // Pre-release versions are considered older than release versions
        match (self.pre.as_ref(), other.pre.as_ref()) {
            (Some(_), None) => Some(std::cmp::Ordering::Less),
            (None, Some(_)) => Some(std::cmp::Ordering::Greater),
            (Some(a), Some(b)) => Some(a.cmp(b)),
            (None, None) => Some(std::cmp::Ordering::Equal),
        }
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.major == other.major &&
        self.minor == other.minor &&
        self.patch == other.patch &&
        self.pre == other.pre
    }
}

impl Eq for Version {}

/// Component capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capabilities {
    /// Set of capability names this component provides
    provides: HashMap<String, Version>,
    /// Set of capability names this component requires
    requires: HashMap<String, Version>,
}

impl Capabilities {
    /// Create a new empty capabilities set
    pub fn new() -> Self {
        Self {
            provides: HashMap::new(),
            requires: HashMap::new(),
        }
    }
    
    /// Add a capability this component provides
    pub fn provides<T: Into<String>>(&mut self, name: T, version: Version) {
        self.provides.insert(name.into(), version);
    }
    
    /// Add a capability this component requires
    pub fn requires<T: Into<String>>(&mut self, name: T, version: Version) {
        self.requires.insert(name.into(), version);
    }
    
    /// Check if this component provides a capability
    pub fn provides_capability(&self, name: &str, version: &Version) -> bool {
        self.provides.get(name)
            .map(|v| v.is_compatible_with(version))
            .unwrap_or(false)
    }
    
    /// Check if this component has all required capabilities available
    pub fn has_requirements(&self, available: &Capabilities) -> bool {
        self.requires.iter().all(|(name, required_version)| {
            available.provides_capability(name, required_version)
        })
    }
}

/// Resource requirements and limits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRequirements {
    /// Maximum memory usage in bytes
    pub memory_limit: Option<u64>,
    /// Maximum CPU usage percentage
    pub cpu_limit: Option<f32>,
    /// Maximum execution time
    pub execution_timeout: Option<Duration>,
    /// Maximum file descriptors
    pub max_file_descriptors: Option<u32>,
    /// Network access requirements
    pub network_access: NetworkAccess,
    /// File system access requirements
    pub filesystem_access: FilesystemAccess,
}

impl Default for ResourceRequirements {
    fn default() -> Self {
        Self {
            memory_limit: None,
            cpu_limit: None,
            execution_timeout: None,
            max_file_descriptors: None,
            network_access: NetworkAccess::default(),
            filesystem_access: FilesystemAccess::default(),
        }
    }
}

/// Network access configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkAccess {
    pub outbound_allowed: bool,
    pub inbound_allowed: bool,
    pub allowed_ports: Vec<u16>,
    pub allowed_hosts: Vec<String>,
}

impl Default for NetworkAccess {
    fn default() -> Self {
        Self {
            outbound_allowed: false,
            inbound_allowed: false,
            allowed_ports: Vec::new(),
            allowed_hosts: Vec::new(),
        }
    }
}

/// File system access configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilesystemAccess {
    pub allowed_paths: Vec<String>,
    pub readonly_paths: Vec<String>,
    pub temp_path_allowed: bool,
    pub network_paths_allowed: bool,
}

impl Default for FilesystemAccess {
    fn default() -> Self {
        Self {
            allowed_paths: Vec::new(),
            readonly_paths: Vec::new(),
            temp_path_allowed: false,
            network_paths_allowed: false,
        }
    }
}

/// Component metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentMetadata {
    pub id: ComponentId,
    pub name: String,
    pub version: Version,
    pub description: String,
    pub author: String,
    pub capabilities: Capabilities,
    pub resource_requirements: ResourceRequirements,
    pub configuration_schema: Option<String>,
}

/// Lifecycle state of a component
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifecycleState {
    /// Component has not been initialized
    Uninitialized,
    /// Component is being initialized
    Initializing,
    /// Component is initialized but not started
    Initialized,
    /// Component is being started
    Starting,
    /// Component is running
    Running,
    /// Component is being paused
    Pausing,
    /// Component is paused
    Paused,
    /// Component is being stopped
    Stopping,
    /// Component has been stopped
    Stopped,
    /// Component is being cleaned up
    Cleanup,
    /// Component is in an error state
    Error,
}

/// Atomic lifecycle state for thread-safe access
pub struct AtomicLifecycleState {
    state: std::sync::atomic::AtomicU8,
}

impl AtomicLifecycleState {
    /// Create a new atomic lifecycle state
    pub fn new(initial: LifecycleState) -> Self {
        Self {
            state: std::sync::atomic::AtomicU8::new(initial as u8),
        }
    }
    
    /// Get the current lifecycle state
    pub fn get(&self) -> LifecycleState {
        match self.state.load(std::sync::atomic::Ordering::Relaxed) {
            0 => LifecycleState::Uninitialized,
            1 => LifecycleState::Initializing,
            2 => LifecycleState::Initialized,
            3 => LifecycleState::Starting,
            4 => LifecycleState::Running,
            5 => LifecycleState::Pausing,
            6 => LifecycleState::Paused,
            7 => LifecycleState::Stopping,
            8 => LifecycleState::Stopped,
            9 => LifecycleState::Cleanup,
            10 => LifecycleState::Error,
            _ => LifecycleState::Uninitialized,
        }
    }
    
    /// Set the lifecycle state
    pub fn set(&self, new_state: LifecycleState) {
        self.state.store(new_state as u8, std::sync::atomic::Ordering::Relaxed);
    }
    
    /// Attempt to transition to a new state
    pub fn transition(&self, from: LifecycleState, to: LifecycleState) -> bool {
        let current = self.state.load(std::sync::atomic::Ordering::Relaxed);
        if current == from as u8 {
            self.state.store(to as u8, std::sync::atomic::Ordering::Relaxed);
            true
        } else {
            false
        }
    }
}

/// Component handle for external references
#[derive(Clone)]
pub struct ComponentHandle {
    id: ComponentId,
    state: Arc<AtomicLifecycleState>,
}

impl ComponentHandle {
    /// Create a new component handle
    pub fn new(id: ComponentId, state: Arc<AtomicLifecycleState>) -> Self {
        Self { id, state }
    }
    
    /// Get the component ID
    pub fn id(&self) -> &ComponentId {
        &self.id
    }
    
    /// Get the current lifecycle state
    pub fn state(&self) -> LifecycleState {
        self.state.get()
    }
    
    /// Check if the component is in a running state
    pub fn is_running(&self) -> bool {
        matches!(self.state(), LifecycleState::Running)
    }
    
    /// Check if the component can accept new lifecycle commands
    pub fn can_accept_commands(&self) -> bool {
        !matches!(self.state(), LifecycleState::Cleanup)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_component_id() {
        let id = ComponentId::new("test-component");
        assert_eq!(id.as_str(), "test-component");
        assert_eq!(id.to_string(), "test-component");
    }
    
    #[test]
    fn test_version_compatibility() {
        let v1 = Version::new(1, 0, 0);
        let v2 = Version::new(1, 1, 0);
        let v3 = Version::new(2, 0, 0);
        
        assert!(v2.is_compatible_with(&v1));
        assert!(!v3.is_compatible_with(&v1));
    }
    
    #[test]
    fn test_capabilities() {
        let mut caps = Capabilities::new();
        caps.provides("network", Version::new(1, 0, 0));
        caps.requires("logging", Version::new(1, 0, 0));
        
        let mut available = Capabilities::new();
        available.provides("logging", Version::new(1, 0, 0));
        
        assert!(caps.has_requirements(&available));
    }
    
    #[test]
    fn test_lifecycle_state() {
        let state = Arc::new(AtomicLifecycleState::new(LifecycleState::Uninitialized));
        assert_eq!(state.get(), LifecycleState::Uninitialized);
        
        state.set(LifecycleState::Initialized);
        assert_eq!(state.get(), LifecycleState::Initialized);
        
        assert!(state.transition(LifecycleState::Initialized, LifecycleState::Starting));
        assert_eq!(state.get(), LifecycleState::Starting);
        
        assert!(!state.transition(LifecycleState::Uninitialized, LifecycleState::Running));
        assert_eq!(state.get(), LifecycleState::Starting);
    }
}