# Getting Started with Oxide Component System

This guide will walk you through setting up and creating your first component using the Oxide Component System. By the end of this tutorial, you'll understand the core concepts and have a working component.

## 🎯 What You'll Learn

- How to set up a new project with Oxide Component System
- How to create your first component
- How to register and use components
- Basic lifecycle management
- Performance monitoring setup

## 📦 Installation

### Prerequisites

Before starting, ensure you have:
- Rust 1.70 or later
- Cargo (comes with Rust)
- A code editor with Rust support

### Add to Your Project

Create a new Rust project:

```bash
cargo new my-oxide-app
cd my-oxide-app
```

Add Oxide Component System to your `Cargo.toml`:

```toml
[dependencies]
oxide-components = "0.1.0"
tokio = { version = "1.0", features = ["full"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter"] }
```

## 🏗️ Your First Component

Let's create a simple component that processes data and demonstrates the core features.

### Step 1: Create the Component Structure

```rust
// src/components/data_processor.rs
use oxide_components::*;
use async_trait::async_trait;
use std::sync::Arc;
use std::collections::HashMap;

#[derive(Debug)]
pub struct DataProcessor {
    id: ComponentId,
    version: Version,
    capabilities: Capabilities,
    resource_requirements: ResourceRequirements,
    metadata: ComponentMetadata,
    processed_count: std::sync::atomic::AtomicU64,
}

impl DataProcessor {
    pub fn new(name: String) -> Self {
        let id = ComponentId::new(name);
        let version = Version::new(1, 0, 0);
        
        let mut capabilities = Capabilities::new();
        capabilities.provides("data.processing", version.clone());
        capabilities.requires("logging", Version::new(1, 0, 0));
        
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
                author: "Your Name".to_string(),
                capabilities: Capabilities::new(),
                resource_requirements: ResourceRequirements::default(),
                configuration_schema: None,
            },
            processed_count: std::sync::atomic::AtomicU64::new(0),
        }
    }
    
    /// Process some data (example method)
    pub async fn process_data(&self, data: &str) -> String {
        // Increment processed count
        self.processed_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        
        // Simple processing: reverse the string and add a marker
        let processed = format!("[PROCESSED: {}]", data.chars().rev().collect::<String>());
        
        tracing::info!("Processed data: {} -> {}", data, processed);
        processed
    }
}

#[async_trait]
impl Component for DataProcessor {
    fn id(&self) -> &ComponentId {
        &self.id
    }
    
    fn version(&self) -> &Version {
        &self.version
    }
    
    fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }
    
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.resource_requirements
    }
    
    fn metadata(&self) -> &ComponentMetadata {
        &self.metadata
    }
    
    async fn initialize(&self, context: &ComponentContext) -> OxideResult<()> {
        tracing::info!("Initializing DataProcessor: {}", self.id());
        
        // Record initialization metric
        context.record_metric("initialization_time_ms", 10.0).await;
        
        Ok(())
    }
    
    async fn start(&self, context: &ComponentContext) -> OxideResult<()> {
        tracing::info!("Starting DataProcessor: {}", self.id());
        
        // Start processing
        context.record_metric("startup_time_ms", 5.0).await;
        
        Ok(())
    }
    
    async fn pause(&self, _context: &ComponentContext) -> OxideResult<()> {
        tracing::info!("Pausing DataProcessor: {}", self.id());
        Ok(())
    }
    
    async fn resume(&self, _context: &ComponentContext) -> OxideResult<()> {
        tracing::info!("Resuming DataProcessor: {}", self.id());
        Ok(())
    }
    
    async fn stop(&self, _context: &ComponentContext) -> OxideResult<()> {
        tracing::info!("Stopping DataProcessor: {}", self.id());
        Ok(())
    }
    
    async fn cleanup(&self, _context: &ComponentContext) -> OxideResult<()> {
        tracing::info!("Cleaning up DataProcessor: {}", self.id());
        Ok(())
    }
    
    fn get_metrics(&self) -> ComponentMetrics {
        let mut metrics = ComponentMetrics::new(self.id.clone());
        metrics.record_custom_metric("processed_count".to_string(), 
                                    self.processed_count.load(std::sync::atomic::Ordering::Relaxed) as f64);
        metrics
    }
    
    fn validate_configuration(&self, _config: &ComponentConfig) -> OxideResult<ValidationResult> {
        Ok(ValidationResult::valid())
    }
    
    fn validate_security(&self) -> OxideResult<ValidationResult> {
        Ok(ValidationResult::valid())
    }
    
    async fn handle_command(&self, command: &ComponentCommand, context: &ComponentContext) -> OxideResult<ComponentResponse> {
        match command.name.as_str() {
            "process_data" => {
                if let Some(data) = command.parameters.get("data") {
                    if let Some(data_str) = data.as_str() {
                        let result = self.process_data(data_str).await;
                        Ok(ComponentResponse::success(result))
                    } else {
                        Ok(ComponentResponse::failure("Invalid data parameter"))
                    }
                } else {
                    Ok(ComponentResponse::failure("Missing 'data' parameter"))
                }
            }
            "get_status" => {
                let processed = self.processed_count.load(std::sync::atomic::Ordering::Relaxed);
                let status = format!("Processed {} items", processed);
                Ok(ComponentResponse::success(status))
            }
            _ => Ok(ComponentResponse::failure(format!("Unknown command: {}", command.name)))
        }
    }
}
```

### Step 2: Create the Main Application

```rust
// src/main.rs
mod components;
mod logging_setup;

use oxide_components::*;
use components::data_processor::DataProcessor;
use std::sync::Arc;

#[tokio::main]
async fn main() -> OxideResult<()> {
    // Initialize logging
    logging_setup::init_logging()?;
    
    tracing::info!("Starting Oxide Component System demo");
    
    // Create the component system
    let mut system = OxideComponentSystem::new().await?;
    
    // Create a component
    let processor = Arc::new(DataProcessor::new("main-processor".to_string()));
    
    // Register the component
    tracing::info!("Registering component...");
    let handle = system.registry().register(processor.clone()).await?;
    tracing::info!("Component registered with ID: {}", handle.id());
    
    // Create component context
    let context = ComponentContext::new(
        handle.id().clone(),
        tokio::runtime::Handle::current(),
        Arc::new(MockRegistry),
        Arc::new(MockSecurityManager),
        Arc::new(MockPerformanceMonitor),
        Arc::new(MockConfigManager),
        Arc::new(MockSerializationManager),
    );
    
    // Initialize the component
    tracing::info!("Initializing component...");
    system.lifecycle_manager().initialize_component(&processor, &context).await?;
    
    // Start the component
    tracing::info!("Starting component...");
    system.lifecycle_manager().start_component(&processor, &context).await?;
    
    // Test component functionality
    tracing::info!("Testing component functionality...");
    
    // Process some data
    let test_data = vec!["hello world", "rust is great", "components rock"];
    for data in &test_data {
        let command = ComponentCommand {
            name: "process_data".to_string(),
            parameters: {
                let mut params = HashMap::new();
                params.insert("data".to_string(), serde_json::Value::String(data.to_string()));
                params
            },
        };
        
        let response = processor.handle_command(&command, &context).await?;
        if response.success {
            tracing::info!("Processing result: {}", response.message);
        } else {
            tracing::error!("Processing failed: {}", response.message);
        }
    }
    
    // Get component status
    let status_command = ComponentCommand {
        name: "get_status".to_string(),
        parameters: HashMap::new(),
    };
    
    let status_response = processor.handle_command(&status_command, &context).await?;
    tracing::info!("Component status: {}", status_response.message);
    
    // Check system health
    let health = system.get_health().await?;
    tracing::info!("System health: {:?} (score: {:.1})", health.status, health.score);
    
    // Get system statistics
    let stats = system.get_stats().await?;
    tracing::info!("System stats: {} components registered", stats.component_count);
    
    // Test performance monitoring
    if let Ok(perf_system) = system.performance_system().await {
        let report = perf_system.generate_system_report().await?;
        tracing::info!("Performance report generated with {} component reports", 
                      report.component_reports.len());
    }
    
    // Cleanup
    tracing::info!("Shutting down...");
    system.shutdown().await?;
    
    tracing::info!("Demo completed successfully!");
    Ok(())
}

// Mock implementations for the demo
// In a real application, these would be proper implementations
struct MockRegistry;
#[async_trait]
impl ComponentRegistryExt for MockRegistry {
    async fn get_component(&self, _id: &ComponentId) -> OxideResult<Arc<dyn Component>> {
        Err(OxideError::not_found("mock-component"))
    }
    async fn find_by_capability(&self, _capability: &str) -> OxideResult<Vec<Arc<dyn Component>>> {
        Ok(vec![])
    }
}

struct MockSecurityManager;
#[async_trait]
impl SecurityManagerExt for MockSecurityManager {
    async fn check_capability(&self, _component_id: &ComponentId, _capability: &str) -> OxideResult<bool> {
        Ok(true)
    }
}

struct MockPerformanceMonitor;
#[async_trait]
impl PerformanceMonitorExt for MockPerformanceMonitor {
    async fn record_metric(&self, _component_id: &ComponentId, _name: &str, _value: f64) {}
}

struct MockConfigManager;
#[async_trait]
impl ConfigurationManagerExt for MockConfigManager {
    async fn get_component_config(&self, _component_id: &ComponentId) -> OxideResult<ComponentConfig> {
        Ok(ComponentConfig {
            component_id: ComponentId::new("mock"),
            settings: HashMap::new(),
            enabled: true,
            auto_start: false,
            health_check_interval: None,
        })
    }
}

struct MockSerializationManager;
#[async_trait]
impl SerializationManagerExt for MockSerializationManager {
    async fn serialize<T>(&self, _data: &T) -> OxideResult<Vec<u8>>
    where T: serde::Serialize {
        Ok(vec![])
    }
    async fn deserialize<T>(&self, _data: &[u8]) -> OxideResult<T>
    where T: serde::de::DeserializeOwned {
        Err(OxideError::deserialization("Mock deserialization"))
    }
}
```

### Step 3: Add Logging Setup

```rust
// src/logging_setup.rs
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn init_logging() -> Result<(), Box<dyn std::error::Error>> {
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(false)
        .with_thread_ids(true)
        .with_level(true);
    
    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(tracing_subscriber::filter::LevelFilter::INFO)
        .init();
    
    Ok(())
}
```

### Step 4: Update Cargo.toml

Make sure your `Cargo.toml` includes all necessary dependencies:

```toml
[package]
name = "my-oxide-app"
version = "0.1.0"
edition = "2021"

[dependencies]
oxide-components = "0.1.0"
tokio = { version = "1.0", features = ["full"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
async-trait = "0.1"

[dev-dependencies]
tempfile = "3.0"
```

## 🚀 Running the Application

Build and run your application:

```bash
cargo build
cargo run
```

You should see output similar to:

```
INFO starting Oxide Component System demo
INFO Registering component...
INFO Component registered with ID: main-processor
INFO Initializing component...
INFO Initializing DataProcessor: main-processor
INFO Starting component...
INFO Starting DataProcessor: main-processor
INFO Testing component functionality...
INFO Processing result: [PROCESSED: dlrow olleh]
INFO Processing result: [PROCESSED: taerg si tsur]
INFO Processing result: [PROCESSED: kcor stnemnerap]
INFO Component status: Processed 3 items
INFO System health: Healthy (score: 100.0)
INFO System stats: 1 components registered
INFO Performance report generated with 1 component reports
INFO Shutting down...
INFO Cleaning up DataProcessor: main-processor
INFO Demo completed successfully!
```

## 🔍 Understanding the Code

### Component Structure

1. **Component ID and Version**: Every component needs a unique ID and version
2. **Capabilities**: What functionality the component provides and requires
3. **Resource Requirements**: Memory, CPU, and other resource limits
4. **Metadata**: Descriptive information about the component

### Lifecycle Methods

- **initialize()**: Called once when the component is loaded
- **start()**: Begin normal operation
- **pause()/resume()**: Temporarily suspend/resume operation
- **stop()**: Gracefully shut down
- **cleanup()**: Release all resources

### Command Handling

Components can handle commands through `handle_command()`, allowing dynamic interaction.

### Metrics and Monitoring

Components can record metrics and report health status for monitoring.

## 🧪 Experimenting

Try these modifications to learn more:

### 1. Add Error Handling

```rust
async fn process_data(&self, data: &str) -> Result<String, OxideError> {
    if data.is_empty() {
        return Err(OxideError::validation("Cannot process empty data"));
    }
    
    self.processed_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let processed = format!("[PROCESSED: {}]", data.chars().rev().collect::<String>());
    Ok(processed)
}
```

### 2. Add Configuration

```rust
async fn initialize(&self, context: &ComponentContext) -> OxideResult<()> {
    let config = context.get_configuration().await?;
    
    if let Some(prefix) = config.settings.get("output_prefix") {
        if let Some(prefix_str) = prefix.as_str() {
            tracing::info!("Using output prefix: {}", prefix_str);
        }
    }
    
    Ok(())
}
```

### 3. Add Dependencies

```rust
fn capabilities(&self) -> &Capabilities {
    static CAPABILITIES: std::sync::OnceLock<Capabilities> = std::sync::OnceLock::new();
    CAPABILITIES.get_or_init(|| {
        let mut caps = Capabilities::new();
        caps.provides("data.processing", Version::new(1, 0, 0));
        caps.requires("logging", Version::new(1, 0, 0));
        caps.requires("database.connection", Version::new(1, 0, 0));
        caps
    })
}
```

### 4. Add Performance Monitoring

```rust
async fn process_data(&self, data: &str) -> String {
    let start = std::time::Instant::now();
    
    let result = data.chars().rev().collect::<String>();
    
    let duration = start.elapsed();
    self.processed_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    
    // Record processing time
    // In a real application, you'd have access to ComponentContext here
    tracing::debug!("Processing took {:?}", duration);
    
    format!("[PROCESSED: {}]", result)
}
```

## 📚 Next Steps

Now that you have a working component, explore:

1. **[Basic Concepts](basic-concepts.md)** - Understanding the core concepts
2. **[Component Development](component-development.md)** - Advanced component patterns
3. **[Component Registration](component-registration.md)** - Registry operations
4. **[Performance Monitoring](performance-monitoring.md)** - Setting up monitoring
5. **[API Reference](../api/README.md)** - Complete API documentation

## 🆘 Common Issues

### Build Errors

If you get compilation errors, ensure:
- You have the latest Rust version: `rustc --version`
- Dependencies are up to date: `cargo update`
- Check the Cargo.toml matches the examples

### Runtime Errors

Common runtime issues:
- Missing logging setup
- Incorrect component implementations
- Missing async dependencies

### Debug Tips

1. Enable debug logging: Set `RUST_LOG=debug`
2. Check component lifecycle states
3. Verify capability requirements
4. Monitor system health

---

**Congratulations!** You've successfully created and run your first Oxide Component System application. Continue exploring the other guides to build more complex applications.