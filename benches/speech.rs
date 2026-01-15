use criterion::{Criterion, black_box, criterion_group, criterion_main};
use std::sync::mpsc;
use tokio::runtime::Runtime;

#[cfg(feature = "custom_speech")]
use oxide::speech::SpeechEngine;
#[cfg(not(feature = "custom_speech"))]
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext};

fn bench_speech_recognition(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    // Generate test audio data (1 second of 16kHz audio)
    let sample_rate = 16000;
    let duration = 1.0;
    let num_samples = (sample_rate as f32 * duration) as usize;
    let audio_data: Vec<f32> = (0..num_samples)
        .map(|i| (i as f32 * 440.0 * 2.0 * std::f32::consts::PI / sample_rate as f32).sin() * 0.5)
        .collect();

    #[cfg(feature = "custom_speech")]
    {
        // For custom speech, we need a model file. For benchmark, assume it exists or mock.
        // In real scenario, download or have the model.
        // For now, skip if model not found.
        if let Ok(engine) = SpeechEngine::new("models/speech.onnx") {
            c.bench_function("custom_speech_recognition", |b| {
                b.iter(|| {
                    black_box(engine.process(black_box(&audio_data)).unwrap());
                });
            });
        }
    }

    #[cfg(not(feature = "custom_speech"))]
    {
        if let Ok(ctx) =
            WhisperContext::new_with_params("models/ggml-base.en.bin", Default::default())
        {
            let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
            params.set_language(Some("en"));
            params.set_translate(false);
            params.set_no_context(true);
            params.set_single_segment(true);

            c.bench_function("whisper_speech_recognition", |b| {
                b.iter(|| {
                    let mut state = ctx.create_state().unwrap();
                    state.full(params.clone(), &audio_data).unwrap();
                    let num_segments = state.full_n_segments() as usize;
                    let mut result = String::new();
                    for i in 0..num_segments {
                        result.push_str(&state.full_get_segment_text_lossy(i as i32));
                    }
                    black_box(result);
                });
            });
        }
    }
}

criterion_group!(benches, bench_speech_recognition);
criterion_main!(benches);
