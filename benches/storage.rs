use criterion::{Criterion, black_box, criterion_group, criterion_main};
use oxide::storage::HierarchicalStorage;

fn bench_storage_get(c: &mut Criterion) {
    let storage = HierarchicalStorage::new();

    // Populate with some data
    for i in 0..1000 {
        storage.set(format!("key{}", i), format!("value{}", i));
    }

    c.bench_function("storage_get", |b| {
        b.iter(|| {
            for i in 0..1000 {
                black_box(storage.get(&format!("key{}", i % 1000)));
            }
        })
    });
}

fn bench_storage_set(c: &mut Criterion) {
    let storage = HierarchicalStorage::new();

    c.bench_function("storage_set", |b| {
        b.iter(|| {
            for i in 0..1000 {
                black_box(storage.set(format!("key{}", i), format!("value{}", i)));
            }
        })
    });
}

criterion_group!(benches, bench_storage_get, bench_storage_set);
criterion_main!(benches);
