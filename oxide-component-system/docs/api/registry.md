# Registry Module API

The Registry module provides the component registry for managing component lifecycle, discovery, and dependency resolution with concurrent access.

## ComponentRegistry

The main registry that provides thread-safe, concurrent access to components using DashMap for lock-free operations.

```rust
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
```

### Registry Creation

```rust
impl ComponentRegistry {
    /// Create a new empty component registry
    pub fn new() -> Self;
}
```

**Example:**
```rust
let registry = ComponentRegistry::new();
```

## Component Registration

### `register(component)`

Registers a new component in the registry with validation and security checks.

```rust
pub async fn register(&self, component: Arc<dyn Component>) -> OxideResult<ComponentHandle>
```

**Parameters:**
- `component` - The component to register

**Returns:**
- `OxideResult<ComponentHandle>` - Handle to the registered component

**Example:**
```rust
let component = Arc::new(MyComponent::new());
let handle = registry.register(component).await?;

println!("Registered component: {}", handle.id());
```

**Error Cases:**
- `ComponentExists` - Component with same ID already exists
- `Validation` - Component fails security or configuration validation

### `unregister(component_id)`

Removes a component from the registry.

```rust
pub async fn unregister(&self, component_id: &ComponentId) -> OxideResult<()>
```

**Example:**
```rust
registry.unregister(&ComponentId::new("my-component")).await?;
```

## Component Discovery

### `get(component_id)`

Retrieves a component by its unique ID.

```rust
pub async fn get(&self, component_id: &ComponentId) -> OxideResult<Arc<dyn Component>>
```

**Example:**
```rust
let component = registry.get(&ComponentId::new("my-component")).await?;
println!("Found component: {}", component.id());
```

### `find_by_capability(capability)`

Finds all components that provide a specific capability.

```rust
pub async fn find_by_capability(&self, capability: &str) -> OxideResult<Vec<Arc<dyn Component>>>
```

**Example:**
```rust
let processors = registry.find_by_capability("data.processing").await?;

for processor in processors {
    println!("Found data processor: {}", processor.id());
}
```

### `find_by_version(version)`

Finds all components compatible with a specific version.

```rust
pub async fn find_by_version(&self, version: &Version) -> OxideResult<Vec<Arc<dyn Component>>>
```

**Example:**
```rust
let v1_components = registry.find_by_version(&Version::new(1, 0, 0)).await?;

for component in v1_components {
    println!("Found v1.0.0 compatible component: {}", component.id());
}
```

### `list()`

Lists all registered component IDs.

```rust
pub async fn list(&self) -> Vec<ComponentId>
```

**Example:**
```rust
let all_components = registry.list().await;

for id in all_components {
    println!("Registered component: {}", id);
}
```

## Dependency Resolution

### `resolve_dependencies(component_id)`

Resolves and returns the dependencies for a component.

```rust
pub async fn resolve_dependencies(&self, component_id: &ComponentId) -> OxideResult<Vec<ComponentId>>
```

**Example:**
```rust
let dependencies = registry.resolve_dependencies(&ComponentId::new("my-component")).await?;

println!("Component depends on: {:?}", dependencies);
```

## Version Compatibility

### `are_compatible(id1, id2)`

Checks if two components are version-compatible.

```rust
pub fn are_compatible(&self, id1: &ComponentId, id2: &ComponentId) -> bool
```

**Example:**
```rust
if registry.are_compatible(&id1, &id2) {
    println!("Components are compatible");
}
```

## Registry Statistics

### `get_stats()`

Returns statistics about the registry state.

```rust
pub fn get_stats(&self) -> RegistryStats
```

**Example:**
```rust
let stats = registry.get_stats();
println!("Registry has {} components", stats.total_components);
println!("Active components: {}", stats.active_components);
```

### RegistryStats

```rust
#[derive(Debug, Clone)]
pub struct RegistryStats {
    pub total_components: u64,
    pub active_components: u64,
    pub registration_count: u64,
    pub lookup_count: u64,
    pub lookup_errors: u64,
    pub capability_count: u64,
}
```

## ComponentEntry

Internal structure containing component information.

```rust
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
```

## Performance Profiles

```rust
#[derive(Debug, Clone)]
pub struct PerformanceProfile {
    pub average_execution_time: std::time::Duration,
    pub memory_usage: u64,
    pub cpu_usage: f32,
    pub throughput: f64,
    pub error_rate: f64,
}
```

## Security Context

```rust
#[derive(Debug, Clone)]
pub struct SecurityContext {
    pub component_id: ComponentId,
    pub permissions: Permissions,
    pub resource_limits: ResourceLimits,
    pub isolation_level: IsolationLevel,
    pub audit_trail: Arc<Mutex<Vec<SecurityEvent>>>,
}
```

### Permissions

```rust
#[derive(Debug, Clone, Default)]
pub struct Permissions {
    pub can_access_network: bool,
    pub can_access_filesystem: bool,
    pub can_create_processes: bool,
    pub can_modify_system_state: bool,
    pub custom_permissions: HashMap<String, bool>,
}
```

### Resource Limits

```rust
#[derive(Debug, Clone)]
pub struct ResourceLimits {
    pub max_memory: u64,
    pub max_cpu_percent: f32,
    pub max_file_descriptors: u32,
    pub max_network_connections: u32,
}
```

### Isolation Levels

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsolationLevel {
    None,        // No isolation
    Thread,      // Thread-level isolation
    Process,     // Process-level isolation
    Container,   // Container-level isolation
}
```

### Security Events

```rust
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
```

## Version Cache

```rust
#[derive(Debug, Clone)]
pub struct VersionCache {
    pub component_versions: HashMap<ComponentId, Version>,
    pub capability_versions: HashMap<String, HashMap<ComponentId, Version>>,
    pub compatibility_matrix: HashMap<(ComponentId, ComponentId), bool>,
}
```

## Registry Metrics

```rust
#[derive(Debug, Clone, Default)]
pub struct RegistryMetrics {
    pub total_components: std::sync::atomic::AtomicU64,
    pub active_components: std::sync::atomic::AtomicU64,
    pub registration_count: std::sync::atomic::AtomicU64,
    pub lookup_count: std::sync::atomic::AtomicU64,
    pub lookup_errors: std::sync::atomic::AtomicU64,
}
```

## Complete Usage Example

```rust
use oxide_components::*;
use std::sync::Arc;
use async_trait::async_trait;

#[tokio::main]
async fn main() -> OxideResult<()> {
    // Create registry
    let registry = ComponentRegistry::new();
    
    // Create and register components
    let component1 = Arc::new(MyComponent::new("component1".to_string()));
    let component2 = Arc::new(MyComponent::new("component2".to_string()));
    
    let handle1 = registry.register(Arc::clone(&component1)).await?;
    let handle2 = registry.register(Arc::clone(&component2)).await?;
    
    println!("Registered components: {} and {}", handle1.id(), handle2.id());
    
    // Discover components
    let found_component = registry.get(&ComponentId::new("component1")).await?;
    println!("Found component: {}", found_component.id());
    
    // List all components
    let all_components = registry.list().await;
    println!("All registered components: {:?}", all_components);
    
    // Get statistics
    let stats = registry.get_stats();
    println!("Registry stats: {:?}", stats);
    
    // Unregister a component
    registry.unregister(&ComponentId::new("component2")).await?;
    
    Ok(())
}

struct MyComponent {
    id: ComponentId,
    name: String,
}

impl MyComponent {
    fn new(name: String) -> Self {
        Self {
            id: ComponentId::new(name.clone()),
            name,
        }
    }
}

#[async_trait]
impl Component for MyComponent {
    fn id(&self) -> &ComponentId {
        &self.id
    }
    
    fn version(&self) -> &Version {
        &Version::new(1, 0, 0)
    }
    
    fn capabilities(&self) -> &Capabilities {
        static CAPABILITIES: std::sync::OnceLock<Capabilities> = std::sync::OnceLock::new();
        CAPABILITIES.get_or_init(|| {
            let mut caps = Capabilities::new();
            caps.provides("example.functionality", Version::new(1, 0, 0));
            caps
        })
    }
    
    fn resource_requirements(&self) -> &ResourceRequirements {
        &ResourceRequirements::default()
    }
    
    fn metadata(&self) -> &ComponentMetadata {
        static METADATA: std::sync::OnceLock<ComponentMetadata> = std::sync::OnceLock::new();
        METADATA.get_or_init(|| {
            ComponentMetadata {
                id: self.id.clone(),
                name: self.name.clone(),
                version: Version::new(1, 0, 0),
                description: "Example component".to_string(),
                author: "Example Author".to_string(),
                capabilities: Capabilities::new(),
                resource_requirements: ResourceRequirements::default(),
                configuration_schema: None,
            }
        })
    }
    
    async fn initialize(&self, _context: &ComponentContext) -> OxideResult<()> {
        Ok(())
    }
    
    async fn start(&self, _context: &ComponentContext) -> OxideResult<()> {
        Ok(())
    }
    
    async fn pause(&self, _context: &ComponentContext) -> OxideResult<()> {
        Ok(())
    }
    
    async fn resume(&self, _context: &ComponentContext) -> OxideResult<()> {
        Ok(())
    }
    
    async fn stop(&self, _context: &ComponentContext) -> OxideResult<()> {
        Ok(())
    }
    
    async fn cleanup(&self, _context: &ComponentContext) -> OxideResult<()> {
        Ok(())
    }
    
    fn get_metrics(&self) -> ComponentMetrics {
        ComponentMetrics::new(self.id.clone())
    }
    
    fn validate_configuration(&self, _config: &ComponentConfig) -> OxideResult<ValidationResult> {
        Ok(ValidationResult::valid())
    }
    
    fn validate_security(&self) -> OxideResult<ValidationResult> {
        Ok(ValidationResult::valid())
    }
}
```

## Best Practices

### 1. Error Handling
Always handle registration and lookup errors appropriately:

```rust
match registry.register(component).await {
    Ok(handle) => println!("Component registered: {}", handle.id()),
    Err(OxideError::ComponentExists { id }) => {
        println!("Component already exists: {}", id);
    }
    Err(e) => {
        eprintln!("Registration failed: {}", e);
    }
}
```

### 2. Component Design
Design components with clear capabilities and minimal dependencies:

```rust
fn capabilities(&self) -> &Capabilities {
    static CAPABILITIES: std::sync::OnceLock<Capabilities> = std::sync::OnceLock::new();
    CAPABILITIES.get_or_init(|| {
        let mut caps = Capabilities::new();
        caps.provides("specific.functionality", Version::new(1, 0, 0));
        caps.requires("base.service", Version::new(1, 0, 0));
        caps
    })
}
```

### 3. Registry Performance
Use capability-based queries for efficient component discovery:

```rust
// Instead of listing all components and filtering
let all_components = registry.list().await;
let processors: Vec<_> = all_components
    .into_iter()
    .filter_map(|id| registry.get(&id).ok())
    .filter(|comp| comp.capabilities().provides.contains_key("data.processing"))
    .collect();

// Use capability-based lookup (more efficient)
let processors = registry.find_by_capability("data.processing").await?;
```

### 4. Resource Management
Monitor registry statistics and clean up unused components:

```rust
let stats = registry.get_stats();
if stats.lookup_errors > stats.lookup_count * 0.1 {
    eprintln!("High lookup error rate: {}", stats.lookup_errors);
}
```

---

*Next: [Performance Module API](performance.md)*