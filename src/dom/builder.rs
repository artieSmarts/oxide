//! DOM building and construction module
//!
//! This module provides builders and construction utilities for creating DOM structures
//! efficiently with memory management through arenas.

use crate::dom::core::*;
use crate::error_unified::{OxideError, OxideResult};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;

/// Custom arena implementation for zero-dependency memory management
pub struct Arena<T> {
    items: Vec<T>,
    capacity: usize,
}

impl<T> Arena<T> {
    pub fn new() -> Self {
        Arena {
            items: Vec::new(),
            capacity: 1024,
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Arena {
            items: Vec::with_capacity(capacity),
            capacity,
        }
    }

    pub fn alloc(&mut self, item: T) -> &T {
        self.items.push(item);
        // Safe alternative: use last() which returns None if empty
        self.items.last().unwrap()
    }

    pub fn alloc_many(&mut self, items: Vec<T>) -> &[T] {
        let start = self.items.len();
        self.items.extend(items);
        // Safe alternative: use slice with bounds checking
        let end = self.items.len();
        &self.items[start..end]
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}

/// Enhanced DOM builder with AI processing
pub struct DomBuilder {
    arena: Arena<Node>,
    element_arena: Arena<Element>,
    attribute_arena: Arena<Attribute>,
}

impl DomBuilder {
    pub fn new() -> Self {
        DomBuilder {
            arena: Arena::with_capacity(4096),
            element_arena: Arena::with_capacity(2048),
            attribute_arena: Arena::with_capacity(1024),
        }
    }

    /// Creates an enhanced element with AI processing
    pub fn create_element(
        &mut self,
        tag_name: String,
        attributes: Vec<Attribute>,
        children: Vec<Node>,
        position: Option<Position>,
    ) -> Element {
        let semantic_analysis = self.analyze_element_semantics(&tag_name, &attributes, &children);
        let importance_score = self.calculate_importance_score(&tag_name, &attributes, &children);
        let render_priority = self.determine_render_priority(&tag_name, &attributes);
        let layout_hints = self.extract_layout_hints(&attributes);

        Element {
            tag_name,
            namespace: None,
            attributes: self.alloc_attributes(attributes),
            children,
            parent: None,
            position,
            semantic_analysis: Some(semantic_analysis),
            importance_score,
            render_priority,
            layout_hints,
            event_handlers: HashMap::new(),
        }
    }

    /// Creates a text node with semantic analysis
    pub fn create_text_node(&mut self, content: String) -> Node {
        let semantic_type = self.classify_text_semantics(&content);
        let importance_score = self.calculate_text_importance(&content, &semantic_type);
        let language = self.detect_language(&content);

        Node::Text(TextNode {
            content,
            semantic_type,
            importance_score,
            language,
            direction: TextDirection::Auto,
        })
    }

    /// Creates a comment node
    pub fn create_comment(&mut self, content: String, position: Position) -> Node {
        Node::Comment(CommentNode {
            content,
            position,
            semantic_hint: self.extract_comment_semantics(&content),
        })
    }

    /// Allocates attributes in arena
    fn alloc_attributes(&mut self, attributes: Vec<Attribute>) -> Vec<Attribute> {
        attributes
            .into_iter()
            .map(|attr| self.attribute_arena.alloc(attr).clone())
            .collect()
    }

    /// Allocates nodes in arena
    pub fn alloc_node(&mut self, node: Node) -> &Node {
        self.arena.alloc(node)
    }

    /// Allocates elements in arena
    pub fn alloc_element(&mut self, element: Element) -> &Element {
        self.element_arena.alloc(element)
    }

    /// Extracts comment semantics
    fn extract_comment_semantics(&self, content: &str) -> Option<String> {
        let content = content.to_lowercase();

        if content.contains("todo") || content.contains("fixme") {
            Some("development".to_string())
        } else if content.contains("deprecated") {
            Some("deprecated".to_string())
        } else if content.contains("hack") || content.contains("workaround") {
            Some("workaround".to_string())
        } else {
            None
        }
    }

    /// Classifies text semantics
    fn classify_text_semantics(&self, content: &str) -> TextSemanticType {
        let trimmed = content.trim();
        if trimmed.is_empty() {
            return TextSemanticType::Unknown;
        }

        // Simple heuristics for text classification
        if trimmed.len() < 50 && trimmed.contains('.') {
            TextSemanticType::Paragraph
        } else if trimmed.starts_with('#') {
            TextSemanticType::Heading
        } else if trimmed.starts_with('-') || trimmed.starts_with('*') {
            TextSemanticType::ListItem
        } else if trimmed.starts_with("http") || trimmed.contains("www") {
            TextSemanticType::Link
        } else {
            TextSemanticType::Content
        }
    }

    /// Calculates text importance
    fn calculate_text_importance(&self, content: &str, semantic_type: &TextSemanticType) -> f64 {
        let base_score = match semantic_type {
            TextSemanticType::Heading => 8.0,
            TextSemanticType::Link => 6.0,
            TextSemanticType::Paragraph => 4.0,
            TextSemanticType::ListItem => 3.0,
            TextSemanticType::ButtonText => 7.0,
            TextSemanticType::Navigation => 5.0,
            TextSemanticType::Content => 2.0,
            _ => 1.0,
        };

        // Length factor
        let length_factor = (content.len() as f64 / 100.0).min(2.0);
        base_score * length_factor
    }

    /// Basic language detection
    fn detect_language(&self, _content: &str) -> Option<String> {
        // Simplified language detection
        Some("en".to_string())
    }

    /// AI-enhanced element semantic analysis
    fn analyze_element_semantics(
        &self,
        tag_name: &str,
        attributes: &[Attribute],
        children: &[Node],
    ) -> ElementSemanticAnalysis {
        let semantic_role = self.determine_semantic_role(tag_name, attributes);
        let content_category = self.classify_content_category(tag_name, children);
        let interactive_score = self.calculate_interactive_score(tag_name, attributes);
        let accessibility_features = self.extract_accessibility_features(attributes);
        let seo_importance = self.calculate_seo_importance(tag_name, attributes, children);
        let emotional_context = self.analyze_emotional_context(tag_name, children);

        ElementSemanticAnalysis {
            semantic_role,
            content_category,
            interactive_score,
            accessibility_features,
            seo_importance,
            emotional_context,
        }
    }

    /// Determines semantic role of an element
    fn determine_semantic_role(&self, tag_name: &str, attributes: &[Attribute]) -> Option<String> {
        // HTML5 semantic elements
        match tag_name {
            "article" => Some("article".to_string()),
            "section" => Some("region".to_string()),
            "nav" => Some("navigation".to_string()),
            "aside" => Some("complementary".to_string()),
            "header" => Some("banner".to_string()),
            "footer" => Some("contentinfo".to_string()),
            "main" => Some("main".to_string()),
            "figure" => Some("figure".to_string()),
            "figcaption" => Some("caption".to_string()),
            "time" => Some("time".to_string()),
            "address" => Some("address".to_string()),
            _ => None,
        };

        // ARIA roles from attributes
        for attr in attributes {
            if attr.name == "role" {
                return Some(attr.value.clone());
            }
        }

        None
    }

    /// Classifies content category
    fn classify_content_category(&self, tag_name: &str, children: &[Node]) -> ContentCategory {
        match tag_name {
            "nav" => ContentCategory::Navigation,
            "header" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => ContentCategory::Header,
            "main" => ContentCategory::MainContent,
            "aside" => ContentCategory::Sidebar,
            "footer" => ContentCategory::Footer,
            "form" | "input" | "button" | "select" | "textarea" => ContentCategory::Form,
            "img" | "video" | "audio" | "canvas" => ContentCategory::Media,
            "a" | "button" | "input[type=button]" | "input[type=submit]" => {
                ContentCategory::Interactive
            }
            _ => ContentCategory::Unknown,
        }
    }

    /// Calculates interactive score
    fn calculate_interactive_score(&self, tag_name: &str, attributes: &[Attribute]) -> f64 {
        let mut score = 0.0;

        match tag_name {
            "a" => score += 1.0,
            "button" | "input" | "select" | "textarea" => score += 1.0,
            "img" | "video" | "audio" => {
                if attributes
                    .iter()
                    .any(|a| a.name == "usemap" || a.name == "controls")
                {
                    score += 0.8;
                }
            }
            _ => {}
        }

        // Check for event handlers
        for attr in attributes {
            if attr.name.starts_with("on") {
                score += 0.5;
            }
        }

        score.min(1.0)
    }

    /// Extracts accessibility features
    fn extract_accessibility_features(
        &self,
        attributes: &[Attribute],
    ) -> crate::html_parser::AccessibilityFeatures {
        let mut alt_text_count = 0;
        let mut aria_labels = 0;
        let mut has_heading_structure = false;
        let mut keyboard_navigation = false;
        let mut screen_reader_friendly = false;

        for attr in attributes {
            if attr.name == "alt" {
                alt_text_count += 1;
            }
            if attr.name.starts_with("aria-") {
                aria_labels += 1;
            }
            if attr.name == "tabindex" {
                keyboard_navigation = true;
            }
        }

        crate::html_parser::AccessibilityFeatures {
            alt_text_count,
            aria_labels,
            heading_structure: has_heading_structure,
            color_contrast_info: None,
            keyboard_navigation,
            screen_reader_friendly,
        }
    }

    /// Calculates SEO importance
    fn calculate_seo_importance(
        &self,
        tag_name: &str,
        attributes: &[Attribute],
        children: &[Node],
    ) -> f64 {
        let mut score = 0.0;

        match tag_name {
            "h1" => score += 10.0,
            "h2" => score += 8.0,
            "h3" => score += 6.0,
            "title" => score += 9.0,
            "meta" => score += 5.0,
            "img" => {
                if attributes
                    .iter()
                    .any(|a| a.name == "alt" && !a.value.is_empty())
                {
                    score += 4.0;
                }
            }
            "a" => {
                if attributes.iter().any(|a| a.name == "title") {
                    score += 3.0;
                }
            }
            _ => {}
        }

        // Content length factor
        let text_content: String = children
            .iter()
            .filter_map(|node| {
                if let Node::Text(text_node) = node {
                    Some(text_node.content.clone())
                } else {
                    None
                }
            })
            .collect();

        if text_content.len() > 100 {
            score += 2.0;
        }

        score
    }

    /// Analyzes emotional context
    fn analyze_emotional_context(
        &self,
        tag_name: &str,
        children: &[Node],
    ) -> Option<EmotionalContext> {
        // Simple emotional analysis based on content
        let text_content: String = children
            .iter()
            .filter_map(|node| {
                if let Node::Text(text_node) = node {
                    Some(text_node.content.to_lowercase())
                } else {
                    None
                }
            })
            .collect();

        let mut tone = EmotionalTone::Neutral;
        let mut intensity = 0.5;
        let mut confidence = 0.5;

        if text_content.contains("urgent") || text_content.contains("asap") {
            tone = EmotionalTone::Urgent;
            intensity = 0.8;
            confidence = 0.7;
        } else if text_content.contains("error") || text_content.contains("failed") {
            tone = EmotionalTone::Error;
            intensity = 0.9;
            confidence = 0.8;
        } else if text_content.contains("success") || text_content.contains("completed") {
            tone = EmotionalTone::Success;
            intensity = 0.7;
            confidence = 0.8;
        } else if text_content.contains("warning") || text_content.contains("caution") {
            tone = EmotionalTone::Warning;
            intensity = 0.6;
            confidence = 0.7;
        }

        Some(EmotionalContext {
            tone,
            intensity,
            confidence,
        })
    }

    /// Calculates importance score for elements
    fn calculate_importance_score(
        &self,
        tag_name: &str,
        attributes: &[Attribute],
        children: &[Node],
    ) -> f64 {
        let mut score = 0.0;

        match tag_name {
            "h1" => score += 10.0,
            "h2" => score += 8.0,
            "h3" => score += 6.0,
            "main" => score += 9.0,
            "article" => score += 7.0,
            "nav" => score += 5.0,
            _ => score += 1.0,
        }

        // ID attribute increases importance
        if attributes.iter().any(|a| a.name == "id") {
            score += 3.0;
        }

        // Class importance
        for attr in attributes {
            if attr.name == "class" && attr.value.contains("important") {
                score += 2.0;
            }
        }

        score
    }

    /// Determines render priority
    fn determine_render_priority(
        &self,
        tag_name: &str,
        attributes: &[Attribute],
    ) -> RenderPriority {
        match tag_name {
            "img" | "video" | "audio" => {
                if attributes
                    .iter()
                    .any(|a| a.name == "loading" && a.value == "lazy")
                {
                    RenderPriority::Low
                } else {
                    RenderPriority::High
                }
            }
            "script" | "style" => RenderPriority::Critical,
            _ => RenderPriority::Normal,
        }
    }

    /// Extracts layout hints from attributes
    fn extract_layout_hints(&self, attributes: &[Attribute]) -> LayoutHints {
        let mut hints = LayoutHints {
            fixed_size: false,
            overflow_hidden: false,
            position_relative: false,
            transform_present: false,
            animation_present: false,
            responsive_breakpoint: None,
        };

        for attr in attributes {
            match attr.name.as_str() {
                "style" => {
                    let style = &attr.value;
                    if style.contains("position: fixed") || style.contains("position:absolute") {
                        hints.fixed_size = true;
                    }
                    if style.contains("overflow: hidden") {
                        hints.overflow_hidden = true;
                    }
                    if style.contains("position: relative") {
                        hints.position_relative = true;
                    }
                    if style.contains("transform:") {
                        hints.transform_present = true;
                    }
                    if style.contains("animation:") || style.contains("transition:") {
                        hints.animation_present = true;
                    }
                }
                "class" => {
                    if attr.value.contains("fixed") {
                        hints.fixed_size = true;
                    }
                }
                "data-breakpoint" => {
                    hints.responsive_breakpoint = Some(attr.value.clone());
                }
                _ => {}
            }
        }

        hints
    }
}
