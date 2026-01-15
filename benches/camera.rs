use criterion::{Criterion, black_box, criterion_group, criterion_main};
use std::time::Duration;

#[cfg(all(
    any(target_os = "linux", target_os = "freebsd"),
    feature = "custom_rscam"
))]
use oxide::camera::{Camera, Config};

#[cfg(all(
    any(target_os = "linux", target_os = "freebsd"),
    not(feature = "custom_rscam")
))]
use rscam::{Camera, Config};

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn bench_capture_1000_frames(c: &mut Criterion) {
    let mut group = c.benchmark_group("camera_capture");
    group.measurement_time(Duration::from_secs(10));

    group.bench_function("capture_1000_frames", |b| {
        b.iter(|| {
            let mut camera = Camera::new("/dev/video0").unwrap();
            camera
                .start(&Config {
                    interval: (1, 30),
                    resolution: (640, 480),
                    format: b"MJPG".clone(),
                    ..Default::default()
                })
                .unwrap();

            for _ in 0..1000 {
                let _frame = black_box(camera.capture_frame().unwrap());
            }
        });
    });

    group.finish();
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
fn bench_capture_1000_frames(_c: &mut Criterion) {
    // No-op on non-Linux
}

criterion_group!(benches, bench_capture_1000_frames);
criterion_main!(benches);
