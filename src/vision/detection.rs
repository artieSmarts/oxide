// Detection submodule

#[derive(Debug, Clone)]
pub struct TextDetectionParams {
    pub min_confidence: f32,
}

impl Default for TextDetectionParams {
    fn default() -> Self {
        Self {
            min_confidence: 0.5,
        }
    }
}

pub struct TextDetector;

impl TextDetector {
    pub fn new() -> Self {
        Self
    }

    pub fn detect_text(
        &self,
        _image: &crate::custom_image::RgbaImage,
        _params: &TextDetectionParams,
    ) -> Vec<String> {
        vec![]
    }
}
