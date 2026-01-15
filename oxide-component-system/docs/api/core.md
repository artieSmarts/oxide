# Core Module API

The Core module provides the fundamental types, traits, and data structures that form the foundation of the Oxide Component System.

## Component Trait

The `Component` trait is the core interface that all components must implement.

```rust
#[async_trait]
pub trait Component: Send + Sync + 'static {
    // Core identification
    fn id(&self) -> &ComponentId;
    fn version(&self) -> &Version;
    fn capabilities(&self) -> &Capabilities;
    fn resource_requirements(&self) -> &ResourceRequirements;
    fn metadata(&self) -> &ComponentMetadata;
    
    // Lifecycle methods
    async fn initialize(&self, context: &ComponentContext) -> OxideResult<()>;
    async fn start(&self, context: &ComponentContext) -> OxideResult<()>;
    async fn pause(&self, context: &ComponentContext) -> OxideResult<()>;
    async fn resume(&self, context: &ComponentContext) -> OxideResult<()>;
    async fn stop(&self, context: &ComponentContext) -> OxideResult<()>;
    async fn cleanup(&self, context: &ComponentContext) -> OxideResult<()>;
    
    // Validation and metrics
    fn get_metrics(&self) -> ComponentMetrics;
    fn validate_configuration(&self, config: &ComponentConfig) -> OxideResult<ValidationResult>;
    fn validate_security(&self) -> OxideResult<ValidationResult>;
    
    // Utility methods
    fn can_handle_capability(&self, capability: &str) -> bool;
    fn health_status(&self) -> HealthStatus;
    async fn handle_command(&self, command: &ComponentCommand, context: &ComponentContext) -> OxideResult<ComponentResponse>;
}
```

### Lifecycle Methods

#### `initialize(context)`
Called once when the component is first loaded. Components should perform one-time initialization here.

```rust
async fn initialize(&self, context: &ComponentContext) -> OxideResult<()> {
    info!("Initializing component: {}", self.id());
    // Initialize resources, connections, etc.
    Ok(())
}
```

#### `start(context)`
Called after initialization to begin normal operation.

```rust
async fn start(&self, context: &ComponentContext) -> OxideResult<()> {
    info!("Starting component: {}", self.id());
    // Begin processing, start workers, etc.
    Ok(())
}
```

#### `pause(context)` / `resume(context)`
Temporarily suspend or resume component operation.

```rust
async fn pause(&self, context: &ComponentContext) -> OxideResult<()> {
    info!("Pausing component: {}", self.id());
    // Suspend operations gracefully
    Ok(())
}

async fn resume(&self, context: &ComponentContext) -> OxideResult<()> {
    info!("Resuming component: {}", self.id());
    // Resume operations
    Ok(())
}
```

#### `stop(context)` / `cleanup(context)`
Gracefully shut down the component and release all resources.

```rust
async fn stop(&self, context: &ComponentContext) -> OxideResult<()> {
    info!("Stopping component: {}", self.id());
    // Stop processing, save state
    Ok(())
}

async fn cleanup(&self, context: &ComponentContext) -> OxideResult<()> {
    info!("Cleaning up component: {}", self.id());
    // Release all resources
    Ok(())
}
```

## Core Types

### ComponentId

Unique identifier for components.

```rust
#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComponentId(pub String);

impl ComponentId {
    pub fn new<T: Into<String>>(id: T) -> Self;
    pub fn as_str(&self) -> &str;
}

impl std::fmt::Display for ComponentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
}
```

**Example:**
```rust
let id = ComponentId::new("my-component");
println!("Component ID: {}", id);
let id_str = id.as_str(); // "my-component"
```

### Version

Semantic versioning with compatibility checking.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub pre: Option<String>,
}

impl Version {
    pub fn new(major: u32, minor: u32, patch: u32) -> Self;
    pub fn new_with_pre<T: Into<String>>(major: u32, minor: u32, patch: u32, pre: T) -> Self;
    pub fn is_compatible_with(&self, other: &Version) -> bool;
}
```

**Example:**
```rust
let v1 = Version::new(1, 0, 0);
let v2 = Version::new_with_pre(1, 1, 0, "beta");

if v1.is_compatible_with(&v2) {
    println!("Versions are compatible");
}
```

### Capabilities

Component capability management system.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capabilities {
    provides: HashMap<String, Version>,
    requires: HashMap<String, Version>,
}

impl Capabilities {
    pub fn new() -> Self;
    pub fn provides<T: Into<String>>(&mut self, name: T, version: Version);
    pub fn requires<T: Into<String>>(&mut self, name: T, version: Version);
    pub fn provides_capability(&self, name: &str, version: &Version) -> bool;
    pub fn has_requirements(&self, available: &Capabilities) -> bool;
}
```

**Example:**
```rust
let mut caps = Capabilities::new();
caps.provides("data.processing", Version::new(1, 0, 0));
caps.requires("logging", Version::new(1, 0, 0));

if caps.provides_capability("data.processing", &Version::new(1, 0, 0)) {
    println!("Component provides data processing capability");
}
```

### ResourceRequirements

Resource limits and requirements for components.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRequirements {
    pub memory_limit: Option<u64>,
    pub cpu_limit: Option<f32>,
    pub execution_timeout: Option<Duration>,
    pub max_file_descriptors: Option<u32>,
    pub network_access: NetworkAccess,
    pub filesystem_access: FilesystemAccess,
}
```

### LifecycleState

Component lifecycle state enumeration.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifecycleState {
    Uninitialized,
    Initializing,
    Initialized,
    Starting,
    Running,
    Pausing,
    Paused,
    Stopping,
    Stopped,
    Cleanup,
    Error,
}
```

### HealthStatus

Component health status levels.

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,        // Component is functioning normally
    Degraded,       // Component has minor issues but is operational
    Unhealthy,      // Component has significant issues affecting functionality
    Critical,       // Component is in a critical failure state
}
```

## ComponentContext

Execution context provided to components, giving access to system services.

```rust
#[derive(Clone)]
pub struct ComponentContext {
    pub component_id: ComponentId,
    pub runtime_handle: tokio::runtime::Handle,
    pub registry: Arc<dyn ComponentRegistryExt>,
    pub security_manager: Arc<dyn SecurityManagerExt>,
    pub performance_monitor: Arc<dyn PerformanceMonitorExt>,
    pub configuration_manager: Arc<dyn ConfigurationManagerExt>,
    pub serialization_manager: Arc<dyn SerializationManagerExt>,
}
```

### Context Methods

#### Component Discovery
```rust
// Get a specific component
pub async fn get_component(&self, id: &ComponentId) -> OxideResult<Arc<dyn Component>>;

// Find components by capability
pub async fn find_components_by_capability(&self, capability: &str) -> OxideResult<Vec<Arc<dyn Component>>>;
```

#### Security and Configuration
```rust
// Check capability access
pub async fn has_capability(&self, capability: &str) -> OxideResult<bool>;

// Get component configuration
pub async fn get_configuration(&self) -> OxideResult<ComponentConfig>;
```

#### Performance Monitoring
```rust
// Record a performance metric
pub async fn record_metric(&self, name: &str, value: f64);
```

#### Serialization
```rust
// Serialize data
pub async fn serialize<T>(&self, data: &T) -> OxideResult<Vec<u8>>
where T: serde::Serialize;

// Deserialize data
pub async fn deserialize<T>(&self, data: &[u8]) -> OxideResult<T>
where T: serde::de::DeserializeOwned;
```

## ComponentMetrics

Performance metrics collected during component execution.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentMetrics {
    pub component_id: ComponentId,
    pub uptime: Duration,
    pub execution_count: u64,
    pub error_count: u64,
    pub average_execution_time: Duration,
    pub memory_usage_bytes: u64,
    pub cpu_usage_percent: f32,
    pub custom_metrics: HashMap<String, f64>,
}

impl ComponentMetrics {
    pub fn new(component_id: ComponentId) -> Self;
    pub fn record_execution(&mut self, duration: Duration);
    pub fn record_error(&mut self);
    pub fn record_memory_usage(&mut self, bytes: u64);
    pub fn record_cpu_usage(&mut self, percent: f32);
    pub fn record_custom_metric(&mut self, name: String, value: f64);
    pub fn error_rate(&self) -> f64;
    pub fn is_healthy(&self) -> bool;
}
```

**Example:**
```rust
let mut metrics = ComponentMetrics::new(component_id.clone());
metrics.record_execution(Duration::from_millis(100));
metrics.record_cpu_usage(50.0);
metrics.record_custom_metric("requests_per_second".to_string(), 150.0);

if metrics.is_healthy() {
    println!("Component is healthy");
}
```

## Component Configuration

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentConfig {
    pub component_id: ComponentId,
    pub settings: HashMap<String, serde_json::Value>,
    pub enabled: bool,
    pub auto_start: bool,
    pub health_check_interval: Option<Duration>,
}
```

## Commands and Responses

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentCommand {
    pub name: String,
    pub parameters: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentResponse {
    pub success: bool,
    pub data: Option<serde_json::Value>,
    pub message: String,
}

impl ComponentResponse {
    pub fn success<T: serde::Serialize>(data: T) -> Self;
    pub fn failure<T: std::fmt::Display>(message: T) -> Self;
}
```

**Example:**
```rust
// Creating responses
let success_response = ComponentResponse::success("Operation completed");
let error_response = ComponentResponse::failure("Component not found");

// Handling commands
async fn handle_command(&self, command: &ComponentCommand, context: &ComponentContext) -> OxideResult<ComponentResponse> {
    match command.name.as_str() {
        "get_status" => {
            let status = self.get_status().await?;
            Ok(ComponentResponse::success(status))
        }
        "reset" => {
            self.reset().await?;
            Ok(ComponentResponse::success("Reset completed"))
        }
        _ => Ok(ComponentResponse::failure(format!("Unknown command: {}", command.name)))
    }
}
```

## Helper Macros

### `impl_component_base!`

Macro to implement basic Component trait methods.

```rust
#[macro_export]
macro_rules! impl_component_base {
    ($component:ty) => {
        impl $component {
            pub fn id(&self) -> &ComponentId { &self.id }
            pub fn version(&self) -> &Version { &self.version }
            pub fn capabilities(&self) -> &Capabilities { &self.capabilities }
            pub fn resource_requirements(&self) -> &ResourceRequirements { &self.resource_requirements }
            pub fn metadata(&self) -> &ComponentMetadata { &self.metadata }
        }
    };
}
```

**Usage:**
```rust
struct MyComponent {
    id: ComponentId,
    version: Version,
    capabilities: Capabilities,
    // ... other fields
}

impl_component_base!(MyComponent);
```

## Complete Example

```rust
use oxide_components::*;
use async_trait::async_trait;

struct DataProcessor {
    id: ComponentId,
    version: Version,
    capabilities: Capabilities,
    resource_requirements: ResourceRequirements,
    metadata: ComponentMetadata,
}

impl DataProcessor {
    pub fn new(name: String) -> Self {
        let id = ComponentId::new(name);
        let version = Version::new(1, 0, 0);
        
        let mut capabilities = Capabilities::new();
        capabilities.provides("data.processing", version.clone());
        
        let resource_requirements = ResourceRequirements {
            memory_limit: Some(1024 * 1024 * 1024), // 1GB
            cpu_limit: Some(80.0),
            ..Default::default()
        };
        
        Self {
            id: id.clone(),
            version,
            capabilities,
            resource_requirements,
            metadata: ComponentMetadata {
                id,
                name: "Data Processor".to_string(),
                version: Version::new(1, 0, 0),
                description: "Processes data streams".to_string(),
                author: "Oxide Team".to_string(),
                capabilities: Capabilities::new(),
                resource_requirements: ResourceRequirements::default(),
                configuration_schema: None,
            },
        }
    }
}

impl_component_base!(DataProcessor);

#[async_trait]
impl Component for DataProcessor {
    async fn initialize(&self, context: &ComponentContext) -> OxideResult<()> {
        info!("Initializing DataProcessor: {}", self.id());
        
        // Initialize processing pipeline
        context.record_metric("initialization_time_ms", 10.0).await;
        Ok(())
    }
    
    async fn start(&self, context: &ComponentContext) -> OxideResult<()> {
        info!("Starting DataProcessor: {}", self.id());
        
        // Start processing workers
        Ok(())
    }
    
    async fn handle_command(&self, command: &ComponentCommand, context: &ComponentContext) -> OxideResult<ComponentResponse> {
        match command.name.as_str() {
            "process_data" => {
                let data = command.parameters.get("data");
                if let Some(json_data) = data {
                    // Process the data
                    let result = format!("Processed: {:?}", json_data);
                    Ok(ComponentResponse::success(result))
                } else {
                    Ok(ComponentResponse::failure("Missing 'data' parameter"))
                }
            }
            _ => Ok(ComponentResponse::failure(format!("Unknown command: {}", command.name)))
        }
    }
    
    fn get_metrics(&self) -> ComponentMetrics {
        ComponentMetrics::new(self.id.clone())
    }
    
    fn validate_configuration(&self, config: &ComponentConfig) -> OxideResult<ValidationResult> {
        // Validate configuration
        Ok(ValidationResult::valid())
    }
    
    fn validate_security(&self) -> OxideResult<ValidationResult> {
        // Validate security requirements
        Ok(ValidationResult::valid())
    }
}
```

---

*Next: [Registry Module API](registry.md)*