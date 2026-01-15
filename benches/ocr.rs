use criterion::{Criterion, black_box, criterion_group, criterion_main};
use image::{ImageBuffer, ImageFormat, Rgb};
use std::io::Cursor;

#[cfg(feature = "custom_ocr")]
use oxide::ocr::OcrEngine;
#[cfg(not(feature = "custom_ocr"))]
use tesseract::Tesseract;

// Generate test image data (simple PNG image for benchmarking)
fn generate_test_image() -> Vec<u8> {
    let mut img = ImageBuffer::<Rgb<u8>, _>::new(100, 100);
    for (_x, _y, pixel) in img.enumerate_pixels_mut() {
        *pixel = Rgb([255, 255, 255]);
    }
    let mut buffer = Vec::new();
    img.write_to(&mut Cursor::new(&mut buffer), ImageFormat::Png)
        .unwrap();
    buffer
}

#[cfg(feature = "custom_ocr")]
fn bench_custom_ocr(c: &mut Criterion) {
    let image_data = generate_test_image();
    let mut ocr = OcrEngine::new(None, Some("eng")).unwrap();
    ocr.set_image_from_mem(&image_data).unwrap();

    c.bench_function("custom_ocr", |b| {
        b.iter(|| {
            black_box(ocr.get_text().unwrap());
        })
    });
}

#[cfg(not(feature = "custom_ocr"))]
fn bench_tesseract_ocr(c: &mut Criterion) {
    let image_data = generate_test_image();

    c.bench_function("tesseract_ocr", |b| {
        b.iter(|| {
            let mut tess = Tesseract::new(None, Some("eng")).unwrap();
            let mut tess = tess.set_image_from_mem(&image_data).unwrap();
            black_box(tess.get_text().unwrap());
        })
    });
}

#[cfg(feature = "custom_ocr")]
criterion_group!(custom_ocr_benches, bench_custom_ocr);

#[cfg(not(feature = "custom_ocr"))]
criterion_group!(tesseract_ocr_benches, bench_tesseract_ocr);

#[cfg(feature = "custom_ocr")]
criterion_main!(custom_ocr_benches);

#[cfg(not(feature = "custom_ocr"))]
criterion_main!(tesseract_ocr_benches);
