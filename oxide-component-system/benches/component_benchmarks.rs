//! Oxide Component System - Comprehensive Benchmarking Suite
//! 
//! This module provides a complete benchmarking suite for the oxide component system,
//! integrating with the existing performance monitoring infrastructure and providing
//! comprehensive performance analysis, regression detection, and optimization insights.

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use tokio::runtime::Runtime;
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::collections::HashMap;
use dashmap::DashMap;
use arc_swap::ArcSwap;
use serde::{Serialize, Deserialize};
use serde_json;
use serde_yaml;
use rmp_serde::{to_vec, from_slice};

// Import oxide component system modules
use oxide_components::{
    core::{
        component::{Component, ComponentContext, ComponentMetrics, ComponentConfig},
        types::{ComponentId, Version, Capabilities, ResourceRequirements, ComponentMetadata},
        registry::ComponentRegistry,
    },
    performance::{
        UnifiedPerformanceSystem, 
        PerformanceSystemConfig, 
        BenchmarkRunner, 
        BenchmarkConfig,
        BenchmarkResult,
        RegressionAnalysis
    },
    error::OxideResult,
    serialization::{SerializationManager, SerializationFormat},
    lifecycle::LifecycleManager,
};

/// Test component for benchmarking
#[derive(Debug)]
struct BenchmarkTestComponent {
    id: ComponentId,
    version: Version,
    capabilities: Capabilities,
    resource_requirements: ResourceRequirements,
    metadata: ComponentMetadata,
    execution_count: std::sync::atomic::AtomicU64,
    error_count: std::sync::atomic::AtomicU64,
}

impl BenchmarkTestComponent {
    pub fn new(id: ComponentId) -> Self {
        let version = Version::new(1, 0, 0);
        let mut capabilities = Capabilities::new();
        capabilities.provides("benchmark-test".to_string(), version.clone());
        capabilities.requires("runtime".to_string(), Version::new(1, 0, 0));
        
        let resource_requirements = ResourceRequirements {
            memory_mb: 64,
            cpu_cores: 1,
            disk_space_mb: 10,
            network_required: false,
        };
        
        Self {
            id: id.clone(),
            version,
            capabilities,
            resource_requirements,
            metadata: ComponentMetadata {
                id: id.clone(),
                name: format!("Benchmark Test Component {}", id),
                version: Version::new(1, 0, 0),
                description: "Test component for benchmarking".to_string(),
                author: "Benchmark Suite".to_string(),
                capabilities: capabilities.clone(),
                resource_requirements: resource_requirements.clone(),
                configuration_schema: None,
            },
            execution_count: std::sync::atomic::AtomicU64::new(0),
            error_count: std::sync::atomic::AtomicU64::new(0),
        }
    }
    
    /// Simulate some work for benchmarking
    fn simulate_work(&self, duration_ms: u64) {
        std::thread::sleep(Duration::from_millis(duration_ms));
        self.execution_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

#[async_trait::async_trait]
impl Component for BenchmarkTestComponent {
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
    
    async fn initialize(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.simulate_work(10); // 10ms initialization
        Ok(())
    }
    
    async fn start(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.simulate_work(5); // 5ms start
        Ok(())
    }
    
    async fn pause(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.simulate_work(2); // 2ms pause
        Ok(())
    }
    
    async fn resume(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.simulate_work(2); // 2ms resume
        Ok(())
    }
    
    async fn stop(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.simulate_work(3); // 3ms stop
        Ok(())
    }
    
    async fn cleanup(&self, _context: &ComponentContext) -> OxideResult<()> {
        self.simulate_work(1); // 1ms cleanup
        Ok(())
    }
    
    fn get_metrics(&self) -> ComponentMetrics {
        let execution_count = self.execution_count.load(std::sync::atomic::Ordering::Relaxed);
        let error_count = self.error_count.load(std::sync::atomic::Ordering::Relaxed);
        
        ComponentMetrics {
            component_id: self.id.clone(),
            uptime: Duration::from_secs(execution_count as u64),
            execution_count,
            error_count,
            average_execution_time: Duration::from_millis(10),
            memory_usage_bytes: 64 * 1024 * 1024, // 64MB
            cpu_usage_percent: 50.0,
            custom_metrics: HashMap::new(),
        }
    }
    
    fn validate_configuration(&self, _config: &ComponentConfig) -> OxideResult<oxide_components::error::ValidationResult> {
        Ok(oxide_components::error::ValidationResult {
            is_valid: true,
            errors: vec![],
            warnings: vec![],
        })
    }
    
    fn validate_security(&self) -> OxideResult<oxide_components::error::ValidationResult> {
        Ok(oxide_components::error::ValidationResult {
            is_valid: true,
            errors: vec![],
            warnings: vec![],
        })
    }
}

/// Test data structures for serialization benchmarking
#[derive(Debug, Serialize, Deserialize, Clone)]
struct BenchmarkTestData {
    pub id: String,
    pub name: String,
    pub values: Vec<f64>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub timestamp: u64,
    pub nested_data: Option<Box<BenchmarkTestData>>,
}

impl Default for BenchmarkTestData {
    fn default() -> Self {
        Self {
            id: "benchmark-001".to_string(),
            name: "Test Data".to_string(),
            values: (0..100).map(|i| i as f64 * 1.5).collect(),
            metadata: {
                let mut map = HashMap::new();
                map.insert("category".to_string(), serde_json::Value::String("benchmark".to_string()));
                map.insert("priority".to_string(), serde_json::Value::Number(serde_json::Number::from(1)));
                map
            },
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            nested_data: None,
        }
    }
}

/// Global benchmark configuration
#[derive(Debug, Clone)]
struct BenchmarkSuiteConfig {
    pub component_count: usize,
    pub concurrent_threads: usize,
    pub iterations: u64,
    pub warmup_iterations: u64,
    pub test_data_size: usize,
}

impl Default for BenchmarkSuiteConfig {
    fn default() -> Self {
        Self {
            component_count: 100,
            concurrent_threads: 10,
            iterations: 1000,
            warmup_iterations: 100,
            test_data_size: 1000,
        }
    }
}

/// Core Component Lifecycle Benchmarks
fn benchmark_component_lifecycle(c: &mut Criterion) {
    let mut group = c.benchmark_group("component_lifecycle");
    let config = BenchmarkSuiteConfig::default();
    
    let runtime = Runtime::new().unwrap();
    let registry = Arc::new(ComponentRegistry::new());
    
    // Component initialization benchmark
    group.bench_function("initialization", |b| {
        b.iter(|| {
            let component = Arc::new(BenchmarkTestComponent::new(
                ComponentId::new(format!("bench-init-{}", black_box(Instant::now().elapsed().as_nanos())))
            ));
            
            runtime.block_on(async {
                let context = create_test_context(&registry).await;
                let _ = component.initialize(&context).await;
            });
        });
    });
    
    // Component lifecycle sequence benchmark
    group.bench_function("lifecycle_sequence", |b| {
        b.iter(|| {
            let component = Arc::new(BenchmarkTestComponent::new(
                ComponentId::new(format!("bench-lifecycle-{}", black_box(Instant::now().elapsed().as_nanos())))
            ));
            
            runtime.block_on(async {
                let context = create_test_context(&registry).await;
                
                // Full lifecycle sequence
                let _ = component.initialize(&context).await;
                let _ = component.start(&context).await;
                let _ = component.pause(&context).await;
                let _ = component.resume(&context).await;
                let _ = component.stop(&context).await;
                let _ = component.cleanup(&context).await;
            });
        });
    });
    
    group.finish();
}

/// Component Registry Performance Benchmarks
fn benchmark_component_registry(c: &mut Criterion) {
    let mut group = c.benchmark_group("component_registry");
    let runtime = Runtime::new().unwrap();
    let registry = Arc::new(ComponentRegistry::new());
    
    // Registration performance
    group.bench_function("registration", |b| {
        b.iter(|| {
            let component = Arc::new(BenchmarkTestComponent::new(
                ComponentId::new(format!("bench-reg-{}", black_box(Instant::now().elapsed().as_nanos())))
            ));
            
            runtime.block_on(async {
                let _ = registry.register(component).await;
            });
        });
    });
    
    // Lookup performance
    group.bench_function("lookup", |b| {
        b.iter(|| {
            let component_id = ComponentId::new("bench-lookup");
            let component = Arc::new(BenchmarkTestComponent::new(component_id.clone()));
            
            runtime.block_on(async {
                let _ = registry.register(component).await;
                let _ = registry.get(&component_id).await;
            });
        });
    });
    
    // Capability-based lookup
    group.bench_function("capability_lookup", |b| {
        b.iter(|| {
            let component = Arc::new(BenchmarkTestComponent::new(
                ComponentId::new(format!("bench-cap-{}", black_box(Instant::now().elapsed().as_nanos())))
            ));
            
            runtime.block_to(async {
                let _ = registry.register(component).await;
                let _ = registry.find_by_capability("benchmark-test").await;
            });
        });
    });
    
    group.finish();
}

/// Concurrent Performance Benchmarks
fn benchmark_concurrent_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_operations");
    let config = BenchmarkSuiteConfig::default();
    let runtime = Runtime::new().unwrap();
    let registry = Arc::new(ComponentRegistry::new());
    
    // Concurrent registration
    group.bench_function("concurrent_registration", |b| {
        b.iter(|| {
            let registry = Arc::clone(&registry);
            let mut handles = Vec::new();
            
            for i in 0..config.concurrent_threads {
                let registry = Arc::clone(&registry);
                let handle = std::thread::spawn(move || {
                    let runtime = Runtime::new().unwrap();
                    let component = Arc::new(BenchmarkTestComponent::new(
                        ComponentId::new(format!("concurrent-reg-{}-{}", i, black_box(Instant::now().elapsed().as_nanos())))
                    ));
                    
                    runtime.block_on(async {
                        let _ = registry.register(component).await;
                    });
                });
                handles.push(handle);
            }
            
            for handle in handles {
                let _ = handle.join();
            }
        });
    });
    
    // Concurrent lookups
    group.bench_function("concurrent_lookups", |b| {
        b.iter(|| {
            let registry = Arc::clone(&registry);
            let mut handles = Vec::new();
            
            // Pre-register some components
            runtime.block_on(async {
                for i in 0..config.component_count {
                    let component = Arc::new(BenchmarkTestComponent::new(
                        ComponentId::new(format!("pre-reg-{}", i))
                    ));
                    let _ = registry.register(component).await;
                }
            });
            
            // Perform concurrent lookups
            for i in 0..config.concurrent_threads {
                let registry = Arc::clone(&registry);
                let handle = std::thread::spawn(move || {
                    let runtime = Runtime::new().unwrap();
                    
                    runtime.block_on(async {
                        for j in 0..(config.component_count / config.concurrent_threads) {
                            let component_id = ComponentId::new(format!("pre-reg-{}", i * (config.component_count / config.concurrent_threads) + j));
                            let _ = registry.get(&component_id).await;
                        }
                    });
                });
                handles.push(handle);
            }
            
            for handle in handles {
                let _ = handle.join();
            }
        });
    });
    
    group.finish();
}

/// Serialization Performance Benchmarks
fn benchmark_serialization(c: &mut Criterion) {
    let mut group = c.benchmark_group("serialization");
    let test_data = create_test_data();
    let json_data = serde_json::to_string(&test_data).unwrap();
    let yaml_data = serde_yaml::to_string(&test_data).unwrap();
    let msgpack_data = to_vec(&test_data).unwrap();
    
    // JSON serialization
    group.bench_function("json_serialize", |b| {
        b.iter(|| {
            black_box(serde_json::to_string(&test_data).unwrap());
        });
    });
    
    // JSON deserialization
    group.bench_function("json_deserialize", |b| {
        b.iter(|| {
            black_box(serde_json::from_str::<BenchmarkTestData>(&json_data).unwrap());
        });
    });
    
    // YAML serialization
    group.bench_function("yaml_serialize", |b| {
        b.iter(|| {
            black_box(serde_yaml::to_string(&test_data).unwrap());
        });
    });
    
    // YAML deserialization
    group.bench_function("yaml_deserialize", |b| {
        b.iter(|| {
            black_box(serde_yaml::from_str::<BenchmarkTestData>(&yaml_data).unwrap());
        });
    });
    
    // MessagePack serialization
    group.bench_function("msgpack_serialize", |b| {
        b.iter(|| {
            black_box(to_vec(&test_data).unwrap());
        });
    });
    
    // MessagePack deserialization
    group.bench_function("msgpack_deserialize", |b| {
        b.iter(|| {
            black_box(from_slice::<BenchmarkTestData>(&msgpack_data).unwrap());
        });
    });
    
    // Serialization format comparison
    group.bench_function("format_comparison", |b| {
        b.iter(|| {
            // Serialize in all formats
            let json = serde_json::to_string(&test_data).unwrap();
            let yaml = serde_yaml::to_string(&test_data).unwrap();
            let msgpack = to_vec(&test_data).unwrap();
            
            // Deserialize from all formats
            let _json_parsed = serde_json::from_str::<BenchmarkTestData>(&json).unwrap();
            let _yaml_parsed = serde_yaml::from_str::<BenchmarkTestData>(&yaml).unwrap();
            let _msgpack_parsed = from_slice::<BenchmarkTestData>(&msgpack).unwrap();
        });
    });
    
    group.finish();
}

/// Memory Usage Benchmarks
fn benchmark_memory_usage(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_usage");
    
    // Component memory footprint
    group.bench_function("component_memory_footprint", |b| {
        b.iter(|| {
            let components: Vec<Arc<dyn Component>> = (0..1000)
                .map(|i| {
                    Arc::new(BenchmarkTestComponent::new(
                        ComponentId::new(format!("mem-bench-{}", i))
                    )) as Arc<dyn Component>
                })
                .collect();
            
            black_box(components);
        });
    });
    
    // Registry memory usage
    group.bench_function("registry_memory_usage", |b| {
        b.iter(|| {
            let registry = Arc::new(ComponentRegistry::new());
            let runtime = Runtime::new().unwrap();
            
            runtime.block_on(async {
                for i in 0..1000 {
                    let component = Arc::new(BenchmarkTestComponent::new(
                        ComponentId::new(format!("registry-mem-{}", i))
                    ));
                    let _ = registry.register(component).await;
                }
            });
            
            black_box(registry);
        });
    });
    
    group.finish();
}

/// Lock-free Data Structure Benchmarks
fn benchmark_lock_free_structures(c: &mut Criterion) {
    let mut group = c.benchmark_group("lock_free_structures");
    
    // DashMap performance
    group.bench_function("dashmap_insert", |b| {
        let dashmap = Arc::new(DashMap::new());
        
        b.iter(|| {
            let dashmap = Arc::clone(&dashmap);
            
            std::thread::spawn(move || {
                for i in 0..1000 {
                    dashmap.insert(i, format!("value-{}", i));
                }
            }).join().unwrap();
        });
    });
    
    group.bench_function("dashmap_lookup", |b| {
        let dashmap = Arc::new(DashMap::new());
        
        // Pre-populate
        for i in 0..1000 {
            dashmap.insert(i, format!("value-{}", i));
        }
        
        b.iter(|| {
            let dashmap = Arc::clone(&dashmap);
            
            std::thread::spawn(move || {
                for i in 0..1000 {
                    let _ = dashmap.get(&i);
                }
            }).join().unwrap();
        });
    });
    
    // ArcSwap performance
    group.bench_function("arcswap_update", |b| {
        let arc_swap = Arc::new(ArcSwap::new(Arc::new(HashMap::new())));
        
        b.iter(|| {
            let arc_swap = Arc::clone(&arc_swap);
            
            std::thread::spawn(move || {
                let mut new_map = HashMap::new();
                for i in 0..1000 {
                    new_map.insert(i, format!("value-{}", i));
                }
                arc_swap.store(Arc::new(new_map));
            }).join().unwrap();
        });
    });
    
    group.finish();
}

/// Integration Benchmarks
fn benchmark_system_integration(c: &mut Criterion) {
    let mut group = c.benchmark_group("system_integration");
    let runtime = Runtime::new().unwrap();
    
    // End-to-end component workflow
    group.bench_function("end_to_end_workflow", |b| {
        b.iter(|| {
            let registry = Arc::new(ComponentRegistry::new());
            let performance_system = Arc::new(UnifiedPerformanceSystem::default());
            
            runtime.block_on(async {
                // Create and register multiple components
                let mut components = Vec::new();
                for i in 0..10 {
                    let component = Arc::new(BenchmarkTestComponent::new(
                        ComponentId::new(format!("e2e-component-{}", i))
                    ));
                    let handle = registry.register(Arc::clone(&component)).await.unwrap();
                    components.push((component, handle));
                }
                
                // Execute workflow on all components
                for (component, _) in &components {
                    let context = create_test_context(&registry).await;
                    let _ = component.initialize(&context).await;
                    let _ = component.start(&context).await;
                    
                    // Collect metrics
                    let metrics = component.get_metrics();
                    black_box(metrics);
                    
                    let _ = component.stop(&context).await;
                    let _ = component.cleanup(&context).await;
                }
                
                // Generate performance report
                let _ = performance_system.generate_system_report().await;
            });
        });
    });
    
    // Error handling performance
    group.bench_function("error_handling", |b| {
        b.iter(|| {
            let registry = Arc::new(ComponentRegistry::new());
            
            runtime.block_on(async {
                // Test error scenarios
                for i in 0..100 {
                    let component_id = ComponentId::new(format!("error-component-{}", i));
                    
                    // Try to get non-existent component
                    let result = registry.get(&component_id).await;
                    match result {
                        Ok(_) => {},
                        Err(_) => {
                            // Expected error - this is normal
                            black_box(());
                        }
                    }
                }
            });
        });
    });
    
    group.finish();
}

/// Performance Monitoring Overhead Benchmarks
fn benchmark_monitoring_overhead(c: &mut Criterion) {
    let mut group = c.benchmark_group("monitoring_overhead");
    let runtime = Runtime::new().unwrap();
    
    // Metrics collection overhead
    group.bench_function("metrics_collection_overhead", |b| {
        b.iter(|| {
            let registry = Arc::new(ComponentRegistry::new());
            let performance_system = Arc::new(UnifiedPerformanceSystem::default());
            
            runtime.block_on(async {
                let component = Arc::new(BenchmarkTestComponent::new(
                    ComponentId::new("metrics-test-component")
                ));
                
                let _ = registry.register(Arc::clone(&component)).await;
                let _ = performance_system.register_component(
                    component.id().clone(), 
                    Arc::new(oxide_components::core::types::AtomicLifecycleState::new(
                        oxide_components::core::types::LifecycleState::Initialized
                    ))
                ).await;
                
                // Collect metrics multiple times
                for _ in 0..100 {
                    let metrics = component.get_metrics();
                    black_box(metrics);
                }
            });
        });
    });
    
    group.finish();
}

/// Helper function to create test component context
async fn create_test_context(registry: &Arc<ComponentRegistry>) -> ComponentContext {
    ComponentContext::new(
        ComponentId::new("benchmark-context"),
        tokio::runtime::Handle::current(),
        Arc::new(TestComponentRegistryExt::new(Arc::clone(registry))),
        Arc::new(TestSecurityManagerExt),
        Arc::new(TestPerformanceMonitorExt),
        Arc::new(TestConfigurationManagerExt),
        Arc::new(TestSerializationManagerExt),
    )
}

/// Test implementations of extension traits
struct TestComponentRegistryExt {
    registry: Arc<ComponentRegistry>,
}

impl TestComponentRegistryExt {
    fn new(registry: Arc<ComponentRegistry>) -> Self {
        Self { registry }
    }
}

#[async_trait::async_trait]
impl oxide_components::core::component::ComponentRegistryExt for TestComponentRegistryExt {
    async fn get_component(&self, id: &ComponentId) -> OxideResult<Arc<dyn Component>> {
        self.registry.get(id).await
    }
    
    async fn find_by_capability(&self, capability: &str) -> OxideResult<Vec<Arc<dyn Component>>> {
        self.registry.find_by_capability(capability).await
    }
}

struct TestSecurityManagerExt;

#[async_trait::async_trait]
impl oxide_components::core::component::SecurityManagerExt for TestSecurityManagerExt {
    async fn check_capability(&self, _component_id: &ComponentId, _capability: &str) -> OxideResult<bool> {
        Ok(true)
    }
}

struct TestPerformanceMonitorExt;

#[async_trait::async_trait]
impl oxide_components::core::component::PerformanceMonitorExt for TestPerformanceMonitorExt {
    async fn record_metric(&self, _component_id: &ComponentId, _name: &str, _value: f64) {
        // No-op for testing
    }
}

struct TestConfigurationManagerExt;

#[async_trait::async_trait]
impl oxide_components::core::component::ConfigurationManagerExt for TestConfigurationManagerExt {
    async fn get_component_config(&self, _component_id: &ComponentId) -> OxideResult<ComponentConfig> {
        Ok(ComponentConfig {
            component_id: ComponentId::new("test"),
            settings: HashMap::new(),
            enabled: true,
            auto_start: false,
            health_check_interval: None,
        })
    }
}

struct TestSerializationManagerExt;

#[async_trait::async_trait]
impl oxide_components::core::component::SerializationManagerExt for TestSerializationManagerExt {
    async fn serialize<T>(&self, data: &T) -> OxideResult<Vec<u8>>
    where
        T: serde::Serialize,
    {
        Ok(serde_json::to_vec(data)?)
    }
    
    async fn deserialize<T>(&self, data: &[u8]) -> OxideResult<T>
    where
        T: serde::de::DeserializeOwned,
    {
        Ok(serde_json::from_slice(data)?)
    }
}

/// Helper function to create test data
fn create_test_data() -> BenchmarkTestData {
    BenchmarkTestData {
        id: "benchmark-test-data".to_string(),
        name: "Comprehensive Test Data".to_string(),
        values: (0..1000).map(|i| (i as f64) * 1.5 + (i as f64 * 0.1).sin()).collect(),
        metadata: {
            let mut map = HashMap::new();
            map.insert("version".to_string(), serde_json::Value::String("1.0.0".to_string()));
            map.insert("size".to_string(), serde_json::Value::Number(serde_json::Number::from(1000)));
            map.insert("complex".to_string(), serde_json::Value::Bool(true));
            map.insert("tags".to_string(), serde_json::Value::Array(vec![
                serde_json::Value::String("benchmark".to_string()),
                serde_json::Value::String("performance".to_string()),
                serde_json::Value::String("test".to_string()),
            ]));
            map
        },
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
        nested_data: Some(Box::new(BenchmarkTestData {
            id: "nested-data".to_string(),
            name: "Nested Test Data".to_string(),
            values: (0..100).map(|i| i as f64 * 2.0).collect(),
            metadata: HashMap::new(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            nested_data: None,
        })),
    }
}

/// Main benchmarking function
fn run_comprehensive_benchmarks() {
    let criterion = Criterion::default()
        .configure_from_args()
        .sample_size(100)
        .warm_up_time(Duration::from_secs(2))
        .measurement_time(Duration::from_secs(10));
    
    // Run all benchmark groups
    let mut c = criterion;
    
    benchmark_component_lifecycle(&mut c);
    benchmark_component_registry(&mut c);
    benchmark_concurrent_operations(&mut c);
    benchmark_serialization(&mut c);
    benchmark_memory_usage(&mut c);
    benchmark_lock_free_structures(&mut c);
    benchmark_system_integration(&mut c);
    benchmark_monitoring_overhead(&mut c);
    
    // Finalize and generate reports
    c.final_summary();
}

// Criterion benchmark groups
criterion_group!(
    benches,
    benchmark_component_lifecycle,
    benchmark_component_registry,
    benchmark_concurrent_operations,
    benchmark_serialization,
    benchmark_memory_usage,
    benchmark_lock_free_structures,
    benchmark_system_integration,
    benchmark_monitoring_overhead
);

criterion_main!(benches);

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_benchmark_component_creation() {
        let component = BenchmarkTestComponent::new(ComponentId::new("test-benchmark"));
        assert_eq!(component.id().as_str(), "test-benchmark");
        assert_eq!(component.capabilities().provides.len(), 1);
    }
    
    #[tokio::test]
    async fn test_benchmark_component_lifecycle() {
        let registry = Arc::new(ComponentRegistry::new());
        let component = Arc::new(BenchmarkTestComponent::new(ComponentId::new("lifecycle-test")));
        let context = create_test_context(&registry).await;
        
        // Test full lifecycle
        assert!(component.initialize(&context).await.is_ok());
        assert!(component.start(&context).await.is_ok());
        assert!(component.pause(&context).await.is_ok());
        assert!(component.resume(&context).await.is_ok());
        assert!(component.stop(&context).await.is_ok());
        assert!(component.cleanup(&context).await.is_ok());
    }
    
    #[test]
    fn test_test_data_creation() {
        let data = create_test_data();
        assert_eq!(data.values.len(), 1000);
        assert!(!data.metadata.is_empty());
    }
}