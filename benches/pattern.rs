use criterion::{Criterion, black_box, criterion_group, criterion_main};
use std::time::Duration;

#[cfg(feature = "custom_regex")]
use oxide::pattern_matcher::Regex;

#[cfg(not(feature = "custom_regex"))]
use regex::Regex;

fn bench_pattern_matching(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern_matching");
    group.measurement_time(Duration::from_secs(5));

    let patterns = [
        r"eval\s*\(",
        r"Function\s*\(",
        r"document\.write\s*\(",
        r"innerHTML\s*=",
        r"window\.location\s*=",
    ];

    // Create a large test string with some matches
    let mut test_script = String::new();
    for i in 0..1000 {
        test_script.push_str(&format!(
            "function test{}() {{ console.log('test'); }}\n",
            i
        ));
        if i % 100 == 0 {
            test_script.push_str("eval ( something )\n");
        }
    }

    for pattern in &patterns {
        let re = Regex::new(pattern).unwrap();
        group.bench_with_input(
            format!("pattern_{}", pattern.replace("\\", "_")),
            &re,
            |b, re| {
                b.iter(|| {
                    black_box(re.is_match(&test_script));
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_pattern_matching);
criterion_main!(benches);
