//! Render Target abstraction for graphics operations.

use crate::graphics::types::Texture;
use std::sync::Arc;

/// Represents a target for rendering operations.
/// Usually wraps a Texture or a Window Surface.
#[derive(Debug, Clone)]
pub struct RenderTarget {
    pub texture: Arc<Texture>,
    pub label: Option<String>,
}

impl RenderTarget {
    /// Create a new render target from a texture.
    pub fn new(texture: Arc<Texture>) -> Self {
        Self {
            texture,
            label: None,
        }
    }

    /// Create a new render target with a label.
    pub fn with_label(texture: Arc<Texture>, label: &str) -> Self {
        Self {
            texture,
            label: Some(label.to_string()),
        }
    }
}
