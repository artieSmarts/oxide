//! Standalone Benchmark Example
//! 
//! This example demonstrates the benchmarking capabilities of the oxide-component-system
//! without requiring the full system to be compiled and functional.

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use std::time::{Duration, Instant};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use dashmap::DashMap;
use arc_swap::ArcSwap;
use serde::{Serialize, Deserialize};
use serde_json;
use serde_yaml;
use rmp_serde::{to_vec, from_slice};

/// Mock component for benchmarking
#[derive(Debug)]
struct MockComponent {
    id: String,
    execution_count: std::sync::atomic::AtomicU64,
}

impl MockComponent {
    pub fn new(id: String) -> Self {
        Self {
            id,
            execution_count: std::sync::atomic::AtomicU64::new(0),
        }
    }
    
    pub fn simulate_work(&self, duration_ms: u64) {
        std::thread::sleep(Duration::from_millis(duration_ms));
        self.execution_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Test data for serialization benchmarking
#[derive(Debug, Serialize, Deserialize, Clone)]
struct TestData {
    pub id: String,
    pub values: Vec<f64>,
    pub metadata: HashMap<String, serde_json::Value>,
}

impl Default for TestData {
    fn default() -> Self {
        Self {
            id: "test-001".to_string(),
            values: (0..100).map(|i| i as f64 * 1.5).collect(),
            metadata: {
                let mut map = HashMap::new();
                map.insert("category".to_string(), serde_json::Value::String("benchmark".to_string()));
                map
            },
        }
    }
}

/// Component lifecycle benchmarks
fn benchmark_component_lifecycle(c: &mut Criterion) {
    let mut group = c.benchmark_group("component_lifecycle");
    
    // Component initialization
    group.bench_function("initialization", |b| {
        b.iter(|| {
            let component = MockComponent::new(format!("bench-{}", black_box(Instant::now().elapsed().as_nanos())));
            black_box(component);
        });
    });
    
    // Component execution simulation
    group.bench_function("execution", |b| {
        let component = MockComponent::new("exec-bench".to_string());
        
        b.iter(|| {
            component.simulate_work(5); // 5ms simulated work
        });
    });
    
    group.finish();
}

/// Component registry benchmarks
fn benchmark_registry_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("registry_operations");
    
    // HashMap-based registry (baseline)
    group.bench_function("hashmap_insert", |b| {
        let registry = Arc::new(Mutex::new(HashMap::new()));
        
        b.iter(|| {
            let registry = Arc::clone(&registry);
            std::thread::spawn(move || {
                for i in 0..100 {
                    let mut reg = registry.lock().unwrap();
                    reg.insert(format!("component-{}", i), MockComponent::new(format!("component-{}", i)));
                }
            }).join().unwrap();
        });
    });
    
    // DashMap-based registry (lock-free)
    group.bench_function("dashmap_insert", |b| {
        let registry = Arc::new(DashMap::new());
        
        b.iter(|| {
            let registry = Arc::clone(&registry);
            std::thread::spawn(move || {
                for i in 0..100 {
                    registry.insert(format!("component-{}", i), MockComponent::new(format!("component-{}", i)));
                }
            }).join().unwrap();
        });
    });
    
    group.finish();
}

/// Serialization benchmarks
fn benchmark_serialization(c: &mut Criterion) {
    let mut group = c.benchmark_group("serialization");
    let test_data = TestData::default();
    
    // JSON serialization
    group.bench_function("json_serialize", |b| {
        b.iter(|| {
            black_box(serde_json::to_string(&test_data).unwrap());
        });
    });
    
    // JSON deserialization
    let json_data = serde_json::to_string(&test_data).unwrap();
    group.bench_function("json_deserialize", |b| {
        b.iter(|| {
            black_box(serde_json::from_str::<TestData>(&json_data).unwrap());
        });
    });
    
    // YAML serialization
    group.bench_function("yaml_serialize", |b| {
        b.iter(|| {
            black_box(serde_yaml::to_string(&test_data).unwrap());
        });
    });
    
    // YAML deserialization
    let yaml_data = serde_yaml::to_string(&test_data).unwrap();
    group.bench_function("yaml_deserialize", |b| {
        b.iter(|| {
            black_box(serde_yaml::from_str::<TestData>(&yaml_data).unwrap());
        });
    });
    
    // MessagePack serialization
    group.bench_function("msgpack_serialize", |b| {
        b.iter(|| {
            black_box(to_vec(&test_data).unwrap());
        });
    });
    
    // MessagePack deserialization
    let msgpack_data = to_vec(&test_data).unwrap();
    group.bench_function("msgpack_deserialize", |b| {
        b.iter(|| {
            black_box(from_slice::<TestData>(&msgpack_data).unwrap());
        });
    });
    
    group.finish();
}

/// Memory usage benchmarks
fn benchmark_memory_usage(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_usage");
    
    // Component memory footprint
    group.bench_function("component_creation", |b| {
        b.iter(|| {
            let components: Vec<MockComponent> = (0..1000)
                .map(|i| MockComponent::new(format!("component-{}", i)))
                .collect();
            black_box(components);
        });
    });
    
    // Registry memory scaling
    group.bench_function("registry_scaling", |b| {
        let registry = Arc::new(DashMap::new());
        
        b.iter(|| {
            let registry = Arc::clone(&registry);
            std::thread::spawn(move || {
                for i in 0..1000 {
                    registry.insert(format!("component-{}", i), MockComponent::new(format!("component-{}", i)));
                }
            }).join().unwrap();
        });
    });
    
    group.finish();
}

/// Concurrent operation benchmarks
fn benchmark_concurrent_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_operations");
    
    // Multi-threaded component creation
    group.bench_function("concurrent_creation", |b| {
        b.iter(|| {
            let mut handles = Vec::new();
            
            for _ in 0..10 {
                let handle = std::thread::spawn(|| {
                    for i in 0..100 {
                        let component = MockComponent::new(format!("thread-component-{}", i));
                        black_box(component);
                    }
                });
                handles.push(handle);
            }
            
            for handle in handles {
                handle.join().unwrap();
            }
        });
    });
    
    // Concurrent registry operations
    group.bench_function("concurrent_registry_ops", |b| {
        let registry = Arc::new(DashMap::new());
        
        b.iter(|| {
            let mut handles = Vec::new();
            
            for t in 0..10 {
                let registry = Arc::clone(&registry);
                let handle = std::thread::spawn(move || {
                    for i in 0..100 {
                        registry.insert(format!("thread-{}-component-{}", t, i), MockComponent::new(format!("thread-{}-component-{}", t, i)));
                    }
                });
                handles.push(handle);
            }
            
            for handle in handles {
                handle.join().unwrap();
            }
        });
    });
    
    group.finish();
}

/// Lock-free data structure benchmarks
fn benchmark_lock_free_structures(c: &mut Criterion) {
    let mut group = c.benchmark_group("lock_free_structures");
    
    // DashMap performance
    group.bench_function("dashmap_operations", |b| {
        let map = Arc::new(DashMap::new());
        
        b.iter(|| {
            let map = Arc::clone(&map);
            
            std::thread::spawn(move || {
                // Insert operations
                for i in 0..1000 {
                    map.insert(i, format!("value-{}", i));
                }
                
                // Read operations
                for i in 0..1000 {
                    let _ = map.get(&i);
                }
            }).join().unwrap();
        });
    });
    
    // ArcSwap performance
    group.bench_function("arcswap_operations", |b| {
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

/// End-to-end workflow benchmarks
fn benchmark_workflow_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("workflow_performance");
    
    // Complete component lifecycle workflow
    group.bench_function("full_lifecycle_workflow", |b| {
        b.iter(|| {
            // Simulate complete workflow
            let component = MockComponent::new("workflow-component".to_string());
            
            // Initialization phase
            component.simulate_work(10);
            
            // Execution phase (multiple cycles)
            for _ in 0..10 {
                component.simulate_work(5);
            }
            
            // Cleanup phase
            component.simulate_work(2);
            
            black_box(component);
        });
    });
    
    // Registry + Component integration
    group.bench_function("registry_component_integration", |b| {
        let registry = Arc::new(DashMap::new());
        
        b.iter(|| {
            // Create registry
            for i in 0..100 {
                registry.insert(format!("component-{}", i), MockComponent::new(format!("component-{}", i)));
            }
            
            // Simulate component access
            for i in 0..100 {
                if let Some(component) = registry.get(&format!("component-{}", i)) {
                    component.simulate_work(1);
                }
            }
            
            black_box(registry);
        });
    });
    
    group.finish();
}

fn run_comprehensive_benchmarks() {
    let criterion = Criterion::default()
        .configure_from_args()
        .sample_size(100)
        .warm_up_time(Duration::from_secs(2))
        .measurement_time(Duration::from_secs(10));
    
    let mut c = criterion;
    
    benchmark_component_lifecycle(&mut c);
    benchmark_registry_operations(&mut c);
    benchmark_serialization(&mut c);
    benchmark_memory_usage(&mut c);
    benchmark_concurrent_operations(&mut c);
    benchmark_lock_free_structures(&mut c);
    benchmark_workflow_performance(&mut c);
    
    c.final_summary();
}

criterion_group!(
    benches,
    benchmark_component_lifecycle,
    benchmark_registry_operations,
    benchmark_serialization,
    benchmark_memory_usage,
    benchmark_concurrent_operations,
    benchmark_lock_free_structures,
    benchmark_workflow_performance
);

criterion_main!(benches);

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mock_component_creation() {
        let component = MockComponent::new("test".to_string());
        assert_eq!(component.id, "test");
    }
    
    #[test]
    fn test_test_data_serialization() {
        let data = TestData::default();
        let json = serde_json::to_string(&data).unwrap();
        let parsed: TestData = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.id, data.id);
    }
    
    #[test]
    fn test_dashmap_operations() {
        let map = DashMap::new();
        map.insert("key1", "value1");
        map.insert("key2", "value2");
        
        assert_eq!(map.get("key1").unwrap().value(), "value1");
        assert_eq!(map.get("key2").unwrap().value(), "value2");
    }
}

fn main() {
    println!("Oxide Component System - Standalone Benchmark Suite");
    println!("==================================================");
    println!("");
    println!("This example demonstrates the comprehensive benchmarking");
    println!("capabilities of the oxide-component-system.");
    println!("");
    println!("Running benchmarks...");
    println!("");
    
    // Note: In a real scenario, this would run the actual benchmarks
    // For now, we just demonstrate the structure
    
    run_comprehensive_benchmarks();
}