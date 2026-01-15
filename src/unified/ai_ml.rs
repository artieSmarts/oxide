//! Oxide AI/ML Module - Unified Interface
//!
//! Re-exports the unified AI/ML framework for easy access through the unified module.

use crate::error_unified::OxideError;

pub use crate::ml::NeuralNetwork;

/// AI/ML configuration for unified interface
#[derive(Debug, Clone)]
pub struct AiMlConfig {
    pub model_path: String,
    pub max_concurrent_models: usize,
    pub gpu_acceleration: bool,
}

impl Default for AiMlConfig {
    fn default() -> Self {
        Self {
            model_path: "models/".to_string(),
            max_concurrent_models: 4,
            gpu_acceleration: false,
        }
    }
}

/// Component health for unified interface  
#[derive(Debug, Clone)]
pub struct ComponentHealth {
    pub is_healthy: bool,
    pub active_models: usize,
    pub gpu_utilization: f32,
}

/// AI/ML metrics for unified interface
#[derive(Debug, Clone)]
pub struct AiMlMetrics {
    pub total_predictions: u64,
    pub average_inference_time: f64,
    pub model_accuracy: f64,
}

/// Unified AI/ML framework
pub struct UnifiedAiMlFramework {
    config: AiMlConfig,
    neural_network: Option<NeuralNetwork>,
    initialized: bool,
}

impl UnifiedAiMlFramework {
    pub fn new() -> Self {
        Self::with_config(AiMlConfig::default())
    }

    pub fn with_config(config: AiMlConfig) -> Self {
        Self {
            neural_network: Some(NeuralNetwork::new()),
            config,
            initialized: false,
        }
    }

    pub async fn initialize(&mut self) -> Result<(), OxideError> {
        println!(
            "🔬 Unified AI/ML: Initializing framework with GPU acceleration: {}",
            self.config.gpu_acceleration
        );
        self.initialized = true;
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<(), OxideError> {
        println!("🔬 Unified AI/ML: Shutting down framework");
        self.initialized = false;
        Ok(())
    }

    pub async fn health_check(&self) -> Result<bool, OxideError> {
        Ok(self.initialized)
    }

    pub async fn predict(&self, input: &[f64]) -> Result<Vec<f64>, OxideError> {
        if let Some(nn) = &self.neural_network {
            nn.predict(&[input.to_vec()])
                .await
                .map_err(|e| OxideError::Custom(e.to_string()))
        } else {
            Err(OxideError::Custom(
                "Neural network not initialized".to_string(),
            ))
        }
    }
}

impl Default for UnifiedAiMlFramework {
    fn default() -> Self {
        Self::new()
    }
}

/// Type aliases for unified interface compatibility
pub type MachineLearning = crate::ml::MachineLearning;
pub type InferenceEngine = crate::ml::InferenceEngine;
pub type ModelManager = crate::ml::ModelManager;

/// NLP analysis types for fact extraction
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NlpAnalysisType {
    Sentiment,
    EntityRecognition,
    KeywordExtraction,
    Summarization,
    Classification,
}

/// Text input for NLP processing
#[derive(Debug, Clone, PartialEq)]
pub struct TextInput {
    pub content: String,
    pub language: Option<String>,
    pub max_length: Option<usize>,
}

impl TextInput {
    pub fn new(content: String) -> Self {
        Self {
            content,
            language: None,
            max_length: None,
        }
    }
}
