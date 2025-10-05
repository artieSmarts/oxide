use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::sync::mpsc;
use tokio::runtime::Runtime;

#[cfg(feature = "custom_js")]
use oxide::js_runtime::JsEngine;
#[cfg(not(feature = "custom_js"))]
use oxide::js_engine::JsEngine;

fn bench_js_execution(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    // Simple script for benchmarking
    let script = "1 + 2";

    let mut engine = JsEngine::new();

    c.bench_function("js_execution", |b| {
        b.iter(|| {
            rt.block_on(async {
                black_box(engine.execute_script(black_box(script)).await.unwrap());
            });
        });
    });
}

criterion_group!(benches, bench_js_execution);
criterion_main!(benches);