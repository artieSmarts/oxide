# Serialization Module API

The Serialization module provides comprehensive data serialization and deserialization support across multiple formats with version migration capabilities.

## SerializationManager

The main serialization manager that handles different serialization formats.

```rust
#[derive(Debug)]
pub struct SerializationManager {
    default_format: SerializationFormat,
}

impl SerializationManager {
    /// Create a new serialization manager
    pub fn new(default_format: SerializationFormat) -> Self;
    
    /// Serialize data using the default format
    pub async fn serialize<T>(&self, data: &T) -> OxideResult<Vec<u8>>
    where
        T: Serialize;
    
    /// Deserialize data using the default format
    pub async fn deserialize<T>(&self, data: &[u8]) -> OxideResult<T>
    where
        T: DeserializeOwned;
}
```

**Example:**
```rust
let manager = SerializationManager::new(SerializationFormat::Json);

// Serialize data
let data = MyStruct { field: "value".to_string() };
let serialized = manager.serialize(&data).await?;

// Deserialize data
let deserialized: MyStruct = manager.deserialize(&serialized).await?;
```

## Serialization Formats

### SerializationFormat

Supported serialization formats.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerializationFormat {
    Json,         // JSON format
    Yaml,         // YAML format
    MessagePack,  // MessagePack binary format
}
```

**Example:**
```rust
// JSON serialization
let json_manager = SerializationManager::new(SerializationFormat::Json);

// YAML serialization
let yaml_manager = SerializationManager::new(SerializationFormat::Yaml);

// MessagePack serialization
let msgpack_manager = SerializationManager::new(SerializationFormat::MessagePack);
```

## JSON Serialization

### Features
- Human-readable text format
- Wide compatibility and tooling support
- Excellent for configuration and debugging
- Schema validation support

### Usage

```rust
#[derive(Serialize, Deserialize, Debug)]
struct ConfigData {
    name: String,
    version: String,
    settings: HashMap<String, serde_json::Value>,
}

async fn json_example() -> OxideResult<()> {
    let manager = SerializationManager::new(SerializationFormat::Json);
    
    // Create data
    let config = ConfigData {
        name: "MyApp".to_string(),
        version: "1.0.0".to_string(),
        settings: {
            let mut map = HashMap::new();
            map.insert("debug".to_string(), serde_json::Value::Bool(true));
            map.insert("port".to_string(), serde_json::Value::Number(8080.into()));
            map
        },
    };
    
    // Serialize
    let json_data = serde_json::to_string_pretty(&config)
        .map_err(|e| OxideError::serialization(format!("JSON serialization failed: {}", e)))?;
    println!("Serialized JSON:\n{}", json_data);
    
    // Deserialize
    let deserialized: ConfigData = serde_json::from_str(&json_data)
        .map_err(|e| OxideError::deserialization(format!("JSON deserialization failed: {}", e)))?;
    
    println!("Name: {}", deserialized.name);
    println!("Version: {}", deserialized.version);
    
    Ok(())
}
```

## YAML Serialization

### Features
- Human-readable, configuration-friendly format
- Excellent for configuration files
- Comments and documentation support
- Strict schema validation

### Usage

```rust
#[derive(Serialize, Deserialize, Debug)]
struct ServiceConfig {
    name: String,
    port: u16,
    endpoints: Vec<String>,
    database: DatabaseConfig,
}

#[derive(Serialize, Deserialize, Debug)]
struct DatabaseConfig {
    host: String,
    port: u16,
    username: String,
    password: String,
    database: String,
}

async fn yaml_example() -> OxideResult<()> {
    let manager = SerializationManager::new(SerializationFormat::Yaml);
    
    // Create configuration
    let config = ServiceConfig {
        name: "user-service".to_string(),
        port: 8080,
        endpoints: vec![
            "/api/users".to_string(),
            "/api/users/{id}".to_string(),
        ],
        database: DatabaseConfig {
            host: "localhost".to_string(),
            port: 5432,
            username: "admin".to_string(),
            password: "secret".to_string(),
            database: "users".to_string(),
        },
    };
    
    // Serialize to YAML
    let yaml_content = serde_yaml::to_string(&config)
        .map_err(|e| OxideError::serialization(format!("YAML serialization failed: {}", e)))?;
    println!("YAML Configuration:\n{}", yaml_content);
    
    // Deserialize from YAML
    let deserialized: ServiceConfig = serde_yaml::from_str(&yaml_content)
        .map_err(|e| OxideError::deserialization(format!("YAML deserialization failed: {}", e)))?;
    
    println!("Service: {} on port {}", deserialized.name, deserialized.port);
    
    Ok(())
}
```

### YAML Configuration File Example

```yaml
# service-config.yaml
name: user-service
port: 8080
endpoints:
  - /api/users
  - /api/users/{id}
database:
  host: localhost
  port: 5432
  username: admin
  password: secret
  database: users
```

## MessagePack Serialization

### Features
- Binary format for high performance
- Compact data representation
- Fast serialization/deserialization
- Network transmission optimized

### Usage

```rust
#[derive(Serialize, Deserialize, Debug)]
struct MetricData {
    component_id: ComponentId,
    timestamp: u64,
    metrics: HashMap<String, f64>,
}

async fn msgpack_example() -> OxideResult<()> {
    let manager = SerializationManager::new(SerializationFormat::MessagePack);
    
    // Create metric data
    let metric_data = MetricData {
        component_id: ComponentId::new("data-processor"),
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
        metrics: {
            let mut map = HashMap::new();
            map.insert("cpu_usage".to_string(), 45.2);
            map.insert("memory_usage_mb".to_string(), 256.0);
            map.insert("requests_per_second".to_string(), 150.0);
            map
        },
    };
    
    // Serialize to MessagePack (binary format)
    let binary_data = rmp_serde::to_vec(&metric_data)
        .map_err(|e| OxideError::serialization(format!("MessagePack serialization failed: {}", e)))?;
    println!("Serialized to {} bytes", binary_data.len());
    
    // Deserialize from MessagePack
    let deserialized: MetricData = rmp_serde::from_slice(&binary_data)
        .map_err(|e| OxideError::deserialization(format!("MessagePack deserialization failed: {}", e)))?;
    
    println!("Component: {}", deserialized.component_id);
    for (name, value) in &deserialized.metrics {
        println!("  {}: {}", name, value);
    }
    
    Ok(())
}
```

## Multi-Format Serialization

### Format Comparison

```rust
#[derive(Serialize, Deserialize, Debug)]
struct TestData {
    id: u64,
    name: String,
    values: Vec<f64>,
    metadata: HashMap<String, String>,
}

async fn format_comparison() -> OxideResult<()> {
    let test_data = TestData {
        id: 12345,
        name: "Performance Test".to_string(),
        values: vec![1.1, 2.2, 3.3, 4.4, 5.5],
        metadata: {
            let mut map = HashMap::new();
            map.insert("version".to_string(), "1.0".to_string());
            map.insert("type".to_string(), "benchmark".to_string());
            map
        },
    };
    
    let formats = vec![
        SerializationFormat::Json,
        SerializationFormat::Yaml,
        SerializationFormat::MessagePack,
    ];
    
    for format in formats {
        let manager = SerializationManager::new(format);
        
        // Serialize
        let start = std::time::Instant::now();
        let serialized = manager.serialize(&test_data).await?;
        let serialize_time = start.elapsed();
        
        // Deserialize
        let start = std::time::Instant::now();
        let _deserialized: TestData = manager.deserialize(&serialized).await?;
        let deserialize_time = start.elapsed();
        
        println!("{:?} - Size: {} bytes, Serialize: {:?}, Deserialize: {:?}", 
                 format, 
                 serialized.len(), 
                 serialize_time, 
                 deserialize_time);
    }
    
    Ok(())
}
```

## Version Migration

### Versioned Data

```rust
#[derive(Serialize, Deserialize, Debug)]
struct ConfigV1 {
    name: String,
    port: u16,
}

#[derive(Serialize, Deserialize, Debug)]
struct ConfigV2 {
    name: String,
    port: u16,
    host: String,
    ssl_enabled: bool,
}

#[derive(Serialize, Deserialize, Debug)]
struct ConfigV3 {
    name: String,
    server: ServerConfig,
    ssl: SslConfig,
    logging: LoggingConfig,
}

#[derive(Serialize, Deserialize, Debug)]
struct ServerConfig {
    host: String,
    port: u16,
}

#[derive(Serialize, Deserialize, Debug)]
struct SslConfig {
    enabled: bool,
    certificate_path: Option<String>,
    private_key_path: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
struct LoggingConfig {
    level: String,
    file_path: Option<String>,
}
```

### Migration Functions

```rust
fn migrate_v1_to_v2(config_v1: ConfigV1) -> ConfigV2 {
    ConfigV2 {
        name: config_v1.name,
        port: config_v1.port,
        host: "localhost".to_string(), // Default host
        ssl_enabled: false, // Default SSL
    }
}

fn migrate_v2_to_v3(config_v2: ConfigV2) -> ConfigV3 {
    ConfigV3 {
        name: config_v2.name,
        server: ServerConfig {
            host: config_v2.host,
            port: config_v2.port,
        },
        ssl: SslConfig {
            enabled: config_v2.ssl_enabled,
            certificate_path: None,
            private_key_path: None,
        },
        logging: LoggingConfig {
            level: "info".to_string(),
            file_path: None,
        },
    }
}

async fn migration_example() -> OxideResult<()> {
    // Original V1 config
    let config_v1 = ConfigV1 {
        name: "my-service".to_string(),
        port: 8080,
    };
    
    // Serialize V1
    let manager = SerializationManager::new(SerializationFormat::Json);
    let serialized_v1 = manager.serialize(&config_v1).await?;
    
    // Deserialize as V1
    let deserialized_v1: ConfigV1 = manager.deserialize(&serialized_v1).await?;
    
    // Migrate to V2
    let config_v2 = migrate_v1_to_v2(deserialized_v1);
    let serialized_v2 = manager.serialize(&config_v2).await?;
    
    // Migrate to V3
    let config_v3 = migrate_v2_to_v3(config_v2);
    let serialized_v3 = manager.serialize(&config_v3).await?;
    
    println!("V1 size: {} bytes", serialized_v1.len());
    println!("V2 size: {} bytes", serialized_v2.len());
    println!("V3 size: {} bytes", serialized_v3.len());
    
    Ok(())
}
```

## Error Handling

### Serialization Errors

```rust
#[async_trait]
impl Component {
    async fn handle_serialization(&self, data: &TestData) -> OxideResult<Vec<u8>> {
        let manager = SerializationManager::new(SerializationFormat::Json);
        
        match manager.serialize(data).await {
            Ok(serialized) => Ok(serialized),
            Err(OxideError::Serialization { message, data_type, .. }) => {
                error!("Serialization failed for {}: {}", data_type.unwrap_or_default(), message);
                Err(OxideError::serialization_with_type(
                    format!("Failed to serialize component data: {}", message),
                    "TestData".to_string()
                ))
            }
            Err(e) => Err(e),
        }
    }
    
    async fn handle_deserialization(&self, data: &[u8]) -> OxideResult<TestData> {
        let manager = SerializationManager::new(SerializationFormat::Json);
        
        match manager.deserialize(data).await {
            Ok(deserialized) => Ok(deserialized),
            Err(OxideError::Deserialization { message, source_format, .. }) => {
                error!("Deserialization failed from {:?}: {}", source_format, message);
                Err(OxideError::deserialization_with_format(
                    format!("Failed to deserialize component data: {}", message),
                    source_format.unwrap_or_default()
                ))
            }
            Err(e) => Err(e),
        }
    }
}
```

## Streaming Serialization

### Large Data Handling

```rust
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn streaming_serialization() -> OxideResult<()> {
    let manager = SerializationManager::new(SerializationFormat::Json);
    
    // Create a large dataset
    let large_data: Vec<TestData> = (0..1000).map(|i| TestData {
        id: i,
        name: format!("Item {}", i),
        values: (0..10).map(|v| v as f64).collect(),
        metadata: {
            let mut map = HashMap::new();
            map.insert("index".to_string(), i.to_string());
            map
        },
    }).collect();
    
    // Serialize to file
    let mut file = tokio::fs::File::create("large_data.json").await?;
    let json_data = serde_json::to_string_pretty(&large_data)
        .map_err(|e| OxideError::serialization(format!("JSON serialization failed: {}", e)))?;
    file.write_all(json_data.as_bytes()).await?;
    
    // Read and deserialize from file
    let mut file = tokio::fs::File::open("large_data.json").await?;
    let mut content = String::new();
    file.read_to_string(&mut content).await?;
    
    let deserialized: Vec<TestData> = serde_json::from_str(&content)
        .map_err(|e| OxideError::deserialization(format!("JSON deserialization failed: {}", e)))?;
    
    println!("Loaded {} items", deserialized.len());
    
    Ok(())
}
```

## Complete Serialization Example

```rust
use oxide_components::*;
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
struct ComponentState {
    component_id: ComponentId,
    state_data: HashMap<String, serde_json::Value>,
    timestamp: u64,
    version: String,
}

#[tokio::main]
async fn main() -> OxideResult<()> {
    // Test different serialization formats
    let formats = vec![
        SerializationFormat::Json,
        SerializationFormat::Yaml,
        SerializationFormat::MessagePack,
    ];
    
    let component_id = ComponentId::new("test-component");
    let state_data = {
        let mut map = HashMap::new();
        map.insert("status".to_string(), serde_json::Value::String("running".to_string()));
        map.insert("requests".to_string(), serde_json::Value::Number(1000.into()));
        map.insert("memory_mb".to_string(), serde_json::Value::Number(256.into()));
        map
    };
    
    let state = ComponentState {
        component_id: component_id.clone(),
        state_data,
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
        version: "1.0.0".to_string(),
    };
    
    for format in formats {
        println!("\n=== Testing {:?} ===", format);
        
        let manager = SerializationManager::new(format);
        
        // Serialize
        let start = std::time::Instant::now();
        let serialized = manager.serialize(&state).await?;
        let serialize_duration = start.elapsed();
        
        println!("Serialized in {:?}", serialize_duration);
        println!("Size: {} bytes", serialized.len());
        
        // Show sample of serialized data
        if format == SerializationFormat::Json {
            if let Ok(json_str) = std::str::from_utf8(&serialized) {
                let preview = if json_str.len() > 200 { 
                    format!("{}...", &json_str[..200]) 
                } else { 
                    json_str.to_string() 
                };
                println!("Sample:\n{}", preview);
            }
        }
        
        // Deserialize
        let start = std::time::Instant::now();
        let deserialized: ComponentState = manager.deserialize(&serialized).await?;
        let deserialize_duration = start.elapsed();
        
        println!("Deserialized in {:?}", deserialize_duration);
        println!("Component ID: {}", deserialized.component_id);
        println!("Version: {}", deserialized.version);
        println!("Timestamp: {}", deserialized.timestamp);
        
        // Verify data integrity
        if deserialized.component_id == state.component_id &&
           deserialized.version == state.version &&
           deserialized.state_data.len() == state.state_data.len() {
            println!("✓ Data integrity verified");
        } else {
            println!("✗ Data integrity check failed");
        }
    }
    
    Ok(())
}
```

## Serialization Best Practices

### 1. Format Selection
Choose the appropriate format for your use case:

```rust
// Configuration files - use YAML for readability
let manager = SerializationManager::new(SerializationFormat::Yaml);

// API responses - use JSON for web compatibility
let manager = SerializationManager::new(SerializationFormat::Json);

// High-performance scenarios - use MessagePack
let manager = SerializationManager::new(SerializationFormat::MessagePack);
```

### 2. Error Handling
Always handle serialization errors gracefully:

```rust
async fn safe_serialize<T>(manager: &SerializationManager, data: &T) -> OxideResult<Vec<u8>>
where
    T: Serialize,
{
    match manager.serialize(data).await {
        Ok(serialized) => Ok(serialized),
        Err(e) => {
            error!("Serialization failed: {}", e);
            Err(OxideError::serialization(format!("Failed to serialize data: {}", e)))
        }
    }
}
```

### 3. Version Management
Plan for data format evolution:

```rust
#[derive(Serialize, Deserialize, Debug)]
struct VersionedData {
    version: String,  // Always include version
    data: MyData,
}

impl VersionedData {
    fn migrate_if_needed(&mut self) -> OxideResult<()> {
        match self.version.as_str() {
            "1.0" => {
                // Migrate from 1.0 to current version
                self.version = "2.0".to_string();
                self.perform_migration_1_0_to_2_0();
            }
            "2.0" => {
                // Already current version
            }
            _ => return Err(OxideError::invalid_specification(
                format!("Unsupported data version: {}", self.version)
            )),
        }
        Ok(())
    }
}
```

### 4. Performance Considerations
Monitor serialization performance:

```rust
async fn benchmark_serialization<T>(manager: &SerializationManager, data: &T, iterations: usize) -> OxideResult<f64>
where
    T: Serialize + DeserializeOwned + Clone,
{
    let mut total_duration = std::time::Duration::from_secs(0);
    
    for _ in 0..iterations {
        let start = std::time::Instant::now();
        let _serialized = manager.serialize(data).await?;
        let _deserialized: T = manager.deserialize(&_serialized).await?;
        total_duration += start.elapsed();
    }
    
    let avg_duration = total_duration.as_nanos() as f64 / iterations as f64;
    Ok(avg_duration)
}
```

---

*Next: [Error Handling API](error.md)*