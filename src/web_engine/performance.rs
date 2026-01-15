//! Performance optimization module
//! Contains performance optimization structs, caching, resource management, and scheduling

use crate::dom::css::CssRule;
use std::collections::HashMap;
use std::time::Duration;

/// Performance optimization system
#[derive(Debug, Clone)]
pub struct PerformanceOptimizer {
    pub resource_pool: ResourcePool,
    pub cache_manager: CacheManager,
    pub render_scheduler: RenderScheduler,
    pub memory_manager: MemoryManager,
}

/// Resource pool for efficient allocation
#[derive(Debug, Clone)]
pub struct ResourcePool {
    pub dom_nodes: usize,
    pub render_objects: usize,
    pub textures: usize,
    pub memory_usage: usize,
}

/// Cache management for performance
#[derive(Debug, Clone)]
pub struct CacheManager {
    pub html_cache: HtmlCache,
    pub css_cache: CssCache,
    pub image_cache: ImageCache,
    pub script_cache: ScriptCache,
}

/// HTML caching system
#[derive(Debug, Clone)]
pub struct HtmlCache {
    pub cached_documents: HashMap<String, CachedDocument>,
    pub max_size: usize,
    pub current_size: usize,
}

/// Cached document with metadata
#[derive(Debug, Clone)]
pub struct CachedDocument {
    pub content: String,
    pub parsed_document: Option<crate::dom::Document>,
    pub last_modified: std::time::SystemTime,
    pub access_count: usize,
}

/// CSS caching system
#[derive(Debug, Clone)]
pub struct CssCache {
    pub cached_stylesheets: HashMap<String, CachedStylesheet>,
    pub max_size: usize,
    pub current_size: usize,
}

/// Cached stylesheet
#[derive(Debug, Clone)]
pub struct CachedStylesheet {
    pub content: String,
    pub parsed_rules: Option<Vec<crate::css_parser::CssRule>>,
    pub last_modified: std::time::SystemTime,
}

/// Image caching system
#[derive(Debug, Clone)]
pub struct ImageCache {
    pub cached_images: HashMap<String, CachedImage>,
    pub max_size: usize,
    pub current_size: usize,
}

/// Cached image
#[derive(Debug, Clone)]
pub struct CachedImage {
    pub data: Vec<u8>,
    pub format: ImageFormat,
    pub dimensions: (u32, u32),
    pub last_access: std::time::SystemTime,
}

/// Image formats
#[derive(Debug, Clone, PartialEq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Webp,
    Svg,
}

/// Script caching system
#[derive(Debug, Clone)]
pub struct ScriptCache {
    pub cached_scripts: HashMap<String, CachedScript>,
    pub max_size: usize,
    pub current_size: usize,
}

/// Cached script
#[derive(Debug, Clone)]
pub struct CachedScript {
    pub code: String,
    pub compiled: Option<CompiledScript>,
    pub last_access: std::time::SystemTime,
}

/// Compiled script representation
#[derive(Debug, Clone)]
pub struct CompiledScript {
    pub bytecode: Vec<u8>,
    pub metadata: ScriptMetadata,
}

/// Script metadata
#[derive(Debug, Clone)]
pub struct ScriptMetadata {
    pub complexity_score: f64,
    pub security_level: crate::web_engine::browser_state::SecurityLevel,
    pub performance_impact: f64,
}

/// Render scheduling for performance
#[derive(Debug, Clone)]
pub struct RenderScheduler {
    pub priority_queue: Vec<RenderTask>,
    pub frame_budget: Duration,
    pub adaptive_quality: bool,
}

/// Render task for scheduling
#[derive(Debug, Clone)]
pub struct RenderTask {
    pub task_type: RenderTaskType,
    pub priority: f64,
    pub estimated_time: Duration,
    pub dependencies: Vec<String>,
}

/// Render task types
#[derive(Debug, Clone, PartialEq)]
pub enum RenderTaskType {
    Layout,
    Paint,
    Composite,
    TextureUpload,
    Animation,
}

/// Memory management system
#[derive(Debug, Clone)]
pub struct MemoryManager {
    pub current_usage: usize,
    pub peak_usage: usize,
    pub gc_threshold: usize,
    pub auto_gc: bool,
}
