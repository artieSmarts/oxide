#[cfg(feature = "custom_ui")]
use criterion::{black_box, criterion_group, criterion_main, Criterion};
#[cfg(feature = "custom_ui")]
use oxide::ui_framework::*;
#[cfg(feature = "custom_ui")]
use wgpu::{Device, Queue, Surface, SurfaceConfiguration};

#[cfg(feature = "custom_ui")]
#[derive(Clone, PartialEq)]
struct TestData {
    counter: i32,
    text: String,
}

#[cfg(feature = "custom_ui")]
impl Data for TestData {}

#[cfg(feature = "custom_ui")]
fn bench_custom_ui_build(c: &mut Criterion) {
    let data = TestData {
        counter: 42,
        text: "Hello World".to_string(),
    };
    let root = Flex::column()
        .with_child(Label::new(|data: &TestData| format!("Counter: {}", data.counter)))
        .with_child(Button::new("Increment").on_click(|ctx, data| {
            data.counter += 1;
            ctx.data_changed = true;
        }))
        .with_flex_child(
            TextBox::new()
                .lens(Lens::new(
                    |data: &TestData| data.text.clone(),
                    |data: &mut TestData, value: String| data.text = value,
                )),
            1.0
        );

    // Mock renderer (since we can't create real wgpu in bench)
    struct MockRenderer;
    impl MockRenderer {
        fn render(&mut self, _commands: &[RenderCommand]) {}
    }

    let mut ui = Ui::new(root, MockRenderer);

    c.bench_function("custom_ui_build", |b| {
        b.iter(|| {
            ui.update(black_box(&data));
        })
    });
}

#[cfg(feature = "custom_ui")]
criterion_group!(benches, bench_custom_ui_build);
#[cfg(feature = "custom_ui")]
criterion_main!(benches);

#[cfg(not(feature = "custom_ui"))]
fn main() {
    println!("Custom UI feature not enabled, skipping benchmarks");
}