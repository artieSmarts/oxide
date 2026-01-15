# Error Handling API

The Error module provides comprehensive error handling, recovery strategies, and diagnostic capabilities for the Oxide Component System.

## OxideError

The main error type for the component system with enhanced context tracking and structured logging.

```rust
#[derive(Error, Debug)]
pub enum OxideError {
    #[error("Component {component_id} already exists")]
    ComponentExists { 
        component_id: String,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component {component_id} not found")]
    ComponentNotFound { 
        component_id: String,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component validation failed: {message}")]
    Validation { 
        message: String,
        context: Option<ErrorContext>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component loading failed: {message}")]
    Loading { 
        message: String,
        context: Option<ErrorContext>,
        duration: Option<Duration>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component execution failed: {message}")]
    Execution { 
        message: String,
        context: Option<ErrorContext>,
        operation_duration: Option<Duration>,
        performance_metrics: Option<ErrorPerformanceMetrics>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Security violation: {message}")]
    Security { 
        message: String,
        context: Option<ErrorContext>,
        severity: SecuritySeverity,
        violation_type: String,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Performance constraint violation: {message}")]
    Performance { 
        message: String,
        context: Option<ErrorContext>,
        threshold_exceeded: Option<f64>,
        actual_value: Option<f64>,
        constraint_type: String,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Serialization error: {message}")]
    Serialization { 
        message: String,
        context: Option<ErrorContext>,
        data_type: Option<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Deserialization error: {message}")]
    Deserialization { 
        message: String,
        context: Option<ErrorContext>,
        data_type: Option<String>,
        source_format: Option<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Configuration error: {message}")]
    Configuration { 
        message: String,
        context: Option<ErrorContext>,
        config_path: Option<String>,
        parameter_name: Option<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Resource limit exceeded: {resource_type} (limit: {limit})")]
    ResourceLimitExceeded { 
        resource_type: String,
        limit: usize,
        context: Option<ErrorContext>,
        current_usage: Option<usize>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Dependency resolution failed for component {component_id}: {message}")]
    DependencyResolution { 
        component_id: String,
        message: String,
        context: Option<ErrorContext>,
        missing_dependencies: Vec<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("IO error: {message}")]
    Io { 
        message: String,
        context: Option<ErrorContext>,
        io_error_kind: Option<std::io::ErrorKind>,
        file_path: Option<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Invalid component specification: {message}")]
    InvalidSpecification { 
        message: String,
        context: Option<ErrorContext>,
        specification_type: Option<String>,
        validation_errors: Vec<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component interface mismatch: expected {expected}, found {found}")]
    InterfaceMismatch { 
        expected: String,
        found: String,
        context: Option<ErrorContext>,
        interface_type: Option<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Capability requirement not met: {capability}")]
    CapabilityNotMet { 
        capability: String,
        context: Option<ErrorContext>,
        available_capabilities: Vec<String>,
        required_capabilities: Vec<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Performance regression detected: {component_id} exceeds target by {variance}%")]
    PerformanceRegression { 
        component_id: String,
        variance: f64,
        context: Option<ErrorContext>,
        target_value: Option<f64>,
        actual_value: Option<f64>,
        regression_threshold: Option<f64>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Component lifecycle error: {message}")]
    Lifecycle { 
        message: String,
        context: Option<ErrorContext>,
        current_state: Option<String>,
        target_state: Option<String>,
        transition_type: Option<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
}
```

## Error Creation

### Factory Methods

```rust
impl OxideError {
    /// Create a new validation error
    pub fn validation<T: fmt::Display>(message: T) -> Self;
    
    /// Create a new component not found error
    pub fn not_found<T: fmt::Display>(component_id: T) -> Self;
    
    /// Create a new component exists error
    pub fn exists<T: fmt::Display>(component_id: T) -> Self;
    
    /// Create a new loading error
    pub fn loading<T: fmt::Display>(message: T) -> Self;
    
    /// Create a new execution error
    pub fn execution<T: fmt::Display>(message: T) -> Self;
    
    /// Create a new security error with severity
    pub fn security<T: fmt::Display>(message: T, severity: SecuritySeverity) -> Self;
    
    /// Create a new performance error
    pub fn performance<T: fmt::Display>(message: T) -> Self;
    
    /// Create a new serialization error
    pub fn serialization<T: fmt::Display>(message: T) -> Self;
    
    /// Create a new deserialization error
    pub fn deserialization<T: fmt::Display>(message: T) -> Self;
    
    /// Create a new configuration error
    pub fn configuration<T: fmt::Display>(message: T) -> Self;
    
    /// Create a new IO error
    pub fn io<T: fmt::Display>(message: T) -> Self;
}
```

**Example:**
```rust
// Validation errors
let validation_error = OxideError::validation("Invalid component configuration");

// Component errors
let not_found_error = OxideError::not_found("missing-component");
let exists_error = OxideError::exists("duplicate-component");

// Security errors
let security_error = OxideError::security(
    "Unauthorized access attempt", 
    SecuritySeverity::High
);

// Performance errors
let performance_error = OxideError::performance("Response time exceeded threshold");

// Configuration errors
let config_error = OxideError::configuration("Missing required parameter: database_url");
```

### Enhanced Error Creation

```rust
impl OxideError {
    /// Create a validation error with error context
    pub fn validation_with_context<T: fmt::Display>(message: T, context: ErrorContext) -> Self;
    
    /// Create a loading error with timing
    pub fn loading_with_timing<T: fmt::Display>(message: T, duration: Duration, context: ErrorContext) -> Self;
    
    /// Create an execution error with performance metrics
    pub fn execution_with_metrics<T: fmt::Display>(
        message: T,
        operation_duration: Duration,
        performance_metrics: ErrorPerformanceMetrics,
        context: ErrorContext,
    ) -> Self;
    
    /// Create a security error with full context
    pub fn security_with_context<T: fmt::Display>(
        message: T,
        severity: SecuritySeverity,
        violation_type: String,
        context: ErrorContext,
    ) -> Self;
    
    /// Create a performance error with metrics
    pub fn performance_with_metrics<T: fmt::Display>(
        message: T,
        threshold_exceeded: f64,
        actual_value: f64,
        constraint_type: String,
        context: ErrorContext,
    ) -> Self;
}
```

**Example:**
```rust
// Enhanced error with context
let context = ErrorContext::new()
    .with_operation("component_initialization")
    .with_component_id("my-component")
    .with_timestamp(std::time::Instant::now());

let validation_error = OxideError::validation_with_context(
    "Invalid configuration parameter",
    context
);

// Performance error with metrics
let perf_metrics = ErrorPerformanceMetrics {
    cpu_usage: 95.0,
    memory_usage: 1024 * 1024 * 1024, // 1GB
    response_time_ms: 5000.0,
};

let perf_error = OxideError::performance_with_metrics(
    "Response time exceeded threshold",
    1000.0,    // threshold
    5000.0,    // actual value
    "response_time".to_string(),
    context
);
```

## Security Severity

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecuritySeverity {
    Low,       // Minor security issues
    Medium,    // Moderate security concerns
    High,      // Significant security risks
    Critical,  // Severe security vulnerabilities
}
```

**Example:**
```rust
use SecuritySeverity::*;

let severity = match access_level {
    "public" => Low,
    "internal" => Medium,
    "restricted" => High,
    "sensitive" => Critical,
};

let security_error = OxideError::security(
    format!("Unauthorized access to {} resource", resource_type),
    severity
);
```

## Error Context

### ErrorContext

Contextual information for error tracking and debugging.

```rust
pub struct ErrorContext {
    operation: Option<String>,
    component_id: Option<ComponentId>,
    timestamp: Option<std::time::Instant>,
    correlation_id: Option<String>,
    user_id: Option<String>,
    session_id: Option<String>,
    additional_data: HashMap<String, serde_json::Value>,
}
```

**Example:**
```rust
let context = ErrorContext::new()
    .with_operation("component_initialization")
    .with_component_id(ComponentId::new("data-processor"))
    .with_correlation_id("req-12345")
    .with_user_id("user-789")
    .with_additional_data("retry_count".to_string(), serde_json::Value::Number(3.into()));

let error = OxideError::execution_with_context(
    "Component initialization failed",
    context
);
```

## Error Logging and Monitoring

### Structured Logging

```rust
impl OxideError {
    /// Log the error with structured tracing
    pub fn log(&self);
    
    /// Get the error severity level for monitoring
    pub fn severity_level(&self) -> tracing::Level;
    
    /// Get error category for filtering and monitoring
    pub fn category(&self) -> &'static str;
    
    /// Check if error should trigger alerting
    pub fn should_alert(&self) -> bool;
}
```

**Example:**
```rust
let error = OxideError::not_found("missing-component");

// Log with structured data
error.log();

// Check severity and category
let severity = error.severity_level(); // tracing::Level::WARN
let category = error.category();       // "component"
let should_alert = error.should_alert(); // false

// Handle based on severity
match error.severity_level() {
    tracing::Level::ERROR => {
        // Send to alerting system
        alert_system.send_error_alert(error);
    }
    tracing::Level::WARN => {
        // Log for review
        logger.warn("Component error occurred", error);
    }
    _ => {
        // Debug level - just log
        logger.debug!("Component operation", error);
    }
}
```

## Error Performance Metrics

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPerformanceMetrics {
    pub cpu_usage: f64,
    pub memory_usage: u64,
    pub response_time_ms: f64,
}
```

**Example:**
```rust
let metrics = ErrorPerformanceMetrics {
    cpu_usage: 85.5,
    memory_usage: 512 * 1024 * 1024, // 512MB
    response_time_ms: 2500.0,
};

let error = OxideError::execution_with_metrics(
    "Slow operation detected",
    std::time::Duration::from_millis(2500),
    metrics,
    context
);
```

## ValidationResult

```rust
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

impl ValidationResult {
    /// Create a valid validation result
    pub fn valid() -> Self;
    
    /// Create an invalid validation result
    pub fn invalid(errors: Vec<String>) -> Self;
    
    /// Add a warning
    pub fn with_warning<T: Into<String>>(self, warning: T) -> Self;
    
    /// Add an error
    pub fn with_error<T: Into<String>>(self, error: T) -> Self;
    
    /// Check for warnings
    pub fn has_warnings(&self) -> bool;
    
    /// Check for errors
    pub fn has_errors(&self) -> bool;
}
```

**Example:**
```rust
// Create validation result
let mut result = ValidationResult::valid();

// Add warnings
result = result.with_warning("Deprecated API usage");
result = result.with_warning("Configuration file format will change in next version");

// Add errors
result = result.with_error("Missing required parameter: database_url");
result = result.with_error("Invalid port number: 70000");

// Check result
if result.has_errors() {
    eprintln!("Validation failed with {} errors:", result.errors.len());
    for error in &result.errors {
        eprintln!("  Error: {}", error);
    }
}

if result.has_warnings() {
    println!("Validation has {} warnings:", result.warnings.len());
    for warning in &result.warnings {
        println!("  Warning: {}", warning);
    }
}
```

## Error Recovery

### Recovery Strategies

```rust
pub enum RecoveryStrategy {
    Retry { max_attempts: u32, backoff: Duration },
    Fallback { fallback_component: ComponentId },
    Skip { continue_processing: bool },
    Escalate { escalate_to: ComponentId },
    Manual { requires_user_intervention: bool },
}

pub struct ErrorRecoveryPlan {
    pub strategy: RecoveryStrategy,
    pub error: OxideError,
    pub context: ErrorContext,
    pub recovery_actions: Vec<RecoveryAction>,
}

pub struct RecoveryAction {
    pub action_type: String,
    pub parameters: HashMap<String, serde_json::Value>,
    pub estimated_duration: Option<Duration>,
}
```

**Example:**
```rust
// Create recovery plan for component failure
let recovery_plan = ErrorRecoveryPlan {
    strategy: RecoveryStrategy::Retry { 
        max_attempts: 3, 
        backoff: Duration::from_secs(5) 
    },
    error: OxideError::not_found("database-component"),
    context: context.clone(),
    recovery_actions: vec![
        RecoveryAction {
            action_type: "restart_component".to_string(),
            parameters: {
                let mut params = HashMap::new();
                params.insert("component_id".to_string(), serde_json::Value::String("database-component".to_string()));
                params
            },
            estimated_duration: Some(Duration::from_secs(10)),
        },
        RecoveryAction {
            action_type: "check_dependencies".to_string(),
            parameters: HashMap::new(),
            estimated_duration: Some(Duration::from_secs(2)),
        },
    ],
};

// Execute recovery
match execute_recovery(recovery_plan).await {
    Ok(_) => println!("Recovery successful"),
    Err(e) => {
        eprintln!("Recovery failed: {}", e);
        // Escalate to higher level
    }
}
```

## Error Handling Patterns

### Component Error Handling

```rust
#[async_trait]
impl Component for MyComponent {
    async fn start(&self, context: &ComponentContext) -> OxideResult<()> {
        // Attempt to start component
        match self.initialize_database().await {
            Ok(_) => {
                info!("Database initialized successfully");
                Ok(())
            }
            Err(e) => {
                // Log the error with context
                let error_context = ErrorContext::new()
                    .with_operation("database_initialization")
                    .with_component_id(self.id().clone());
                e.log();
                
                // Attempt recovery
                if self.attempt_database_recovery(&e).await? {
                    info!("Database recovery successful");
                    Ok(())
                } else {
                    // Return error with context
                    Err(OxideError::execution_with_context(
                        format!("Failed to initialize database: {}", e),
                        error_context
                    ))
                }
            }
        }
    }
    
    async fn initialize_database(&self) -> OxideResult<()> {
        // Database initialization logic
        // ... implementation details
        Ok(())
    }
    
    async fn attempt_database_recovery(&self, error: &OxideError) -> OxideResult<bool> {
        match error {
            OxideError::Io { io_error_kind, .. } => {
                match io_error_kind {
                    Some(std::io::ErrorKind::ConnectionRefused) => {
                        // Retry connection
                        tokio::time::sleep(Duration::from_secs(5)).await;
                        self.initialize_database().await?;
                        Ok(true)
                    }
                    _ => Ok(false)
                }
            }
            _ => Ok(false)
        }
    }
}
```

### Registry Error Handling

```rust
impl ComponentRegistry {
    pub async fn register_with_retry(&self, component: Arc<dyn Component>) -> OxideResult<ComponentHandle> {
        let mut attempts = 0;
        let max_attempts = 3;
        
        loop {
            match self.register(component.clone()).await {
                Ok(handle) => {
                    info!("Component registered successfully after {} attempts", attempts);
                    return Ok(handle);
                }
                Err(OxideError::ComponentExists { component_id, .. }) => {
                    // Component already exists, try unregistering first
                    info!("Component {} already exists, attempting cleanup", component_id);
                    if let Err(unregister_error) = self.unregister(&component_id).await {
                        return Err(unregister_error);
                    }
                    
                    attempts += 1;
                    if attempts >= max_attempts {
                        return Err(OxideError::execution(
                            format!("Failed to register component after {} attempts", attempts)
                        ));
                    }
                    
                    // Wait before retry
                    tokio::time::sleep(Duration::from_millis(100 * attempts)).await;
                }
                Err(e) => {
                    // Other errors - don't retry
                    return Err(e);
                }
            }
        }
    }
}
```

## Complete Error Handling Example

```rust
use oxide_components::*;
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone)]
struct ErrorExample {
    component_id: ComponentId,
    operation_count: u32,
}

#[async_trait]
impl Component for ErrorExample {
    fn id(&self) -> &ComponentId {
        &self.component_id
    }
    
    fn version(&self) -> &Version {
        &Version::new(1, 0, 0)
    }
    
    fn capabilities(&self) -> &Capabilities {
        static CAPABILITIES: std::sync::OnceLock<Capabilities> = std::sync::OnceLock::new();
        CAPABILITIES.get_or_init(|| {
            let mut caps = Capabilities::new();
            caps.provides("error.handling.demo", Version::new(1, 0, 0));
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
                id: self.component_id.clone(),
                name: "Error Handling Demo".to_string(),
                version: Version::new(1, 0, 0),
                description: "Demonstrates error handling patterns".to_string(),
                author: "Oxide Team".to_string(),
                capabilities: Capabilities::new(),
                resource_requirements: ResourceRequirements::default(),
                configuration_schema: None,
            }
        })
    }
    
    async fn initialize(&self, context: &ComponentContext) -> OxideResult<()> {
        let context = ErrorContext::new()
            .with_operation("initialize")
            .with_component_id(self.component_id.clone());
        
        info!("Initializing error handling demo component");
        
        // Simulate initialization that might fail
        if self.operation_count == 0 {
            return Err(OxideError::validation_with_context(
                "Component requires operation count > 0",
                context
            ));
        }
        
        Ok(())
    }
    
    async fn start(&self, context: &ComponentContext) -> OxideResult<()> {
        let context = ErrorContext::new()
            .with_operation("start")
            .with_component_id(self.component_id.clone());
        
        // Demonstrate different error types
        let error_type = self.operation_count % 10;
        
        match error_type {
            0 => Err(OxideError::not_found("simulated-missing-component")),
            1 => Err(OxideError::execution("Simulated execution error")),
            2 => Err(OxideError::security("Simulated security violation", SecuritySeverity::Medium)),
            3 => Err(OxideError::performance("Simulated performance issue")),
            4 => Err(OxideError::configuration("Simulated configuration error")),
            _ => {
                info!("Component started successfully");
                Ok(())
            }
        }
    }
    
    async fn handle_command(&self, command: &ComponentCommand, context: &ComponentContext) -> OxideResult<ComponentResponse> {
        let operation = command.name.as_str();
        
        match operation {
            "simulate_error" => {
                let error_type = command.parameters.get("type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("validation");
                
                let error = match error_type {
                    "validation" => OxideError::validation("Simulated validation error"),
                    "execution" => OxideError::execution("Simulated execution error"),
                    "security" => OxideError::security("Simulated security error", SecuritySeverity::High),
                    "performance" => OxideError::performance("Simulated performance error"),
                    _ => OxideError::validation(format!("Unknown error type: {}", error_type)),
                };
                
                error.log();
                Ok(ComponentResponse::failure(format!("Simulated {} error", error_type)))
            }
            "validate_something" => {
                let result = ValidationResult::valid()
                    .with_warning("This is a demonstration warning")
                    .with_error("This is a demonstration error");
                
                Ok(ComponentResponse::success(result))
            }
            _ => Ok(ComponentResponse::failure(format!("Unknown command: {}", operation)))
        }
    }
    
    fn get_metrics(&self) -> ComponentMetrics {
        ComponentMetrics::new(self.component_id.clone())
    }
    
    fn validate_configuration(&self, _config: &ComponentConfig) -> OxideResult<ValidationResult> {
        Ok(ValidationResult::valid())
    }
    
    fn validate_security(&self) -> OxideResult<ValidationResult> {
        Ok(ValidationResult::valid())
    }
}

#[tokio::main]
async fn main() -> OxideResult<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    let component_id = ComponentId::new("error-demo");
    let component = Arc::new(ErrorExample {
        component_id: component_id.clone(),
        operation_count: 5,
    });
    
    // Test different error scenarios
    let scenarios = vec![
        ("initialize", "Initialization"),
        ("start", "Starting"),
        ("simulate_error", "Error Simulation"),
    ];
    
    for (operation, description) in scenarios {
        println!("\n=== Testing {} ===", description);
        
        match operation {
            "initialize" => {
                let result = component.initialize(&ComponentContext::new(
                    component_id.clone(),
                    tokio::runtime::Handle::current(),
                    Arc::new(MockRegistry),
                    Arc::new(MockSecurityManager),
                    Arc::new(MockPerformanceMonitor),
                    Arc::new(MockConfigManager),
                    Arc::new(MockSerializationManager),
                )).await;
                
                match result {
                    Ok(_) => println!("✓ Initialization successful"),
                    Err(e) => {
                        println!("✗ Initialization failed: {}", e);
                        e.log();
                    }
                }
            }
            "start" => {
                let result = component.start(&ComponentContext::new(
                    component_id.clone(),
                    tokio::runtime::Handle::current(),
                    Arc::new(MockRegistry),
                    Arc::new(MockSecurityManager),
                    Arc::new(MockPerformanceMonitor),
                    Arc::new(MockConfigManager),
                    Arc::new(MockSerializationManager),
                )).await;
                
                match result {
                    Ok(_) => println!("✓ Start successful"),
                    Err(e) => {
                        println!("✗ Start failed: {}", e);
                        e.log();
                        println!("  Severity: {:?}", e.severity_level());
                        println!("  Category: {}", e.category());
                        println!("  Should alert: {}", e.should_alert());
                    }
                }
            }
            "simulate_error" => {
                let command = ComponentCommand {
                    name: "simulate_error".to_string(),
                    parameters: {
                        let mut params = HashMap::new();
                        params.insert("type".to_string(), serde_json::Value::String("validation".to_string()));
                        params
                    },
                };
                
                let result = component.handle_command(&command, &ComponentContext::new(
                    component_id.clone(),
                    tokio::runtime::Handle::current(),
                    Arc::new(MockRegistry),
                    Arc::new(MockSecurityManager),
                    Arc::new(MockPerformanceMonitor),
                    Arc::new(MockConfigManager),
                    Arc::new(MockSerializationManager),
                )).await;
                
                match result {
                    Ok(response) => {
                        println!("Command result: {}", response.message);
                    }
                    Err(e) => {
                        println!("Command failed: {}", e);
                    }
                }
            }
            _ => {}
        }
    }
    
    Ok(())
}

// Mock implementations for testing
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

## Error Handling Best Practices

### 1. Contextual Error Creation
Always provide meaningful context:

```rust
// Bad: Generic error
return Err(OxideError::validation("Invalid"));

// Good: Contextual error with details
return Err(OxideError::validation_with_context(
    format!("Invalid configuration for component {}: missing required field 'database_url'", component_id),
    ErrorContext::new()
        .with_component_id(component_id)
        .with_operation("configuration_validation")
        .with_correlation_id(correlation_id)
));
```

### 2. Error Categorization
Use appropriate error types:

```rust
// Bad: Wrong error type
return Err(OxideError::execution("Component not found"));

// Good: Correct error type
return Err(OxideError::not_found("missing-component"));
```

### 3. Error Logging
Always log errors with appropriate context:

```rust
match operation().await {
    Ok(result) => Ok(result),
    Err(e) => {
        // Log with context
        let context = ErrorContext::new()
            .with_operation("data_processing")
            .with_component_id(self.id().clone());
        
        e.log();
        
        // Return error with context
        Err(OxideError::execution_with_context(
            format!("Data processing failed: {}", e),
            context
        ))
    }
}
```

### 4. Recovery Strategies
Implement appropriate recovery:

```rust
async fn robust_operation(&self) -> OxideResult<()> {
    for attempt in 1..=3 {
        match self.risky_operation().await {
            Ok(_) => return Ok(()),
            Err(OxideError::Io { io_error_kind: Some(std::io::ErrorKind::ConnectionRefused), .. }) => {
                if attempt < 3 {
                    tokio::time::sleep(Duration::from_secs(2 * attempt)).await;
                    continue;
                }
            }
            Err(e) => return Err(e),
        }
    }
    
    Err(OxideError::execution("Operation failed after all retries"))
}
```

### 5. Alert Management
Alert on significant errors:

```rust
fn handle_error(&self, error: OxideError) {
    if error.should_alert() {
        alert_system.send_alert(error.clone());
    }
    
    // Log for monitoring
    metrics.increment_counter("errors_total", 
        "category", error.category(),
        "severity", format!("{:?}", error.severity_level())
    );
}
```

---

*Next: [Main System API](system.md)*