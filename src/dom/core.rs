//! Core DOM structures
//!
//! This module contains the fundamental data structures for the DOM implementation
//! including nodes, elements, attributes, and text nodes.

use crate::error_unified::{OxideError, OxideResult};
use crate::html_parser::{
    AccessibilityFeatures, ContentType, FormStructure, HeadingInfo, MediaInfo, NavigationInfo,
    SemanticAnalysis, SemanticStructure,
};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;

/// Represents a DOM attribute with a name and value.
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
    pub quoted: bool,
    pub namespace: Option<String>,
    pub semantic_role: Option<String>,
    pub accessibility_info: Option<AccessibilityInfo>,
}

/// Accessibility information for DOM elements
#[derive(Debug, Clone, PartialEq)]
pub struct AccessibilityInfo {
    pub aria_label: Option<String>,
    pub aria_role: Option<String>,
    pub aria_properties: HashMap<String, String>,
    pub tab_index: Option<i32>,
    pub focusable: bool,
    pub screen_reader_text: Option<String>,
}

/// DOM node types
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element(Element),
    Text(TextNode),
    Comment(CommentNode),
    Document(DocumentNode),
    ProcessingInstruction(ProcessingInstructionNode),
}

/// Enhanced text node with semantic analysis
#[derive(Debug, Clone, PartialEq)]
pub struct TextNode {
    pub content: String,
    pub semantic_type: TextSemanticType,
    pub importance_score: f64,
    pub language: Option<String>,
    pub direction: TextDirection,
}

/// Semantic types for text content
#[derive(Debug, Clone, PartialEq)]
pub enum TextSemanticType {
    Heading,
    Paragraph,
    Link,
    ListItem,
    TableCell,
    FormLabel,
    ButtonText,
    Navigation,
    Content,
    Metadata,
    Unknown,
}

/// Text direction for internationalization
#[derive(Debug, Clone, PartialEq)]
pub enum TextDirection {
    Ltr,
    Rtl,
    Auto,
}

/// Comment node with metadata
#[derive(Debug, Clone, PartialEq)]
pub struct CommentNode {
    pub content: String,
    pub position: Position,
    pub semantic_hint: Option<String>,
}

/// Document node with metadata
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentNode {
    pub url: Option<String>,
    pub title: Option<String>,
    pub language: Option<String>,
    pub charset: Option<String>,
    pub viewport: Option<String>,
    pub metadata: HashMap<String, String>,
}

/// Processing instruction node
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessingInstructionNode {
    pub target: String,
    pub data: String,
}

/// Position tracking for error handling and debugging
#[derive(Debug, Clone, PartialEq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub byte_offset: usize,
}

/// Enhanced DOM element with AI-enhanced features
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub tag_name: String,
    pub namespace: Option<String>,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Node>,
    pub parent: Option<Box<Element>>,
    pub position: Option<Position>,

    // AI-enhanced properties
    pub semantic_analysis: Option<ElementSemanticAnalysis>,
    pub importance_score: f64,
    pub render_priority: RenderPriority,
    pub layout_hints: LayoutHints,
    pub event_handlers: HashMap<String, EventHandler>,
}

/// Semantic analysis for individual elements
#[derive(Debug, Clone, PartialEq)]
pub struct ElementSemanticAnalysis {
    pub semantic_role: Option<String>,
    pub content_category: ContentCategory,
    pub interactive_score: f64,
    pub accessibility_features: AccessibilityFeatures,
    pub seo_importance: f64,
    pub emotional_context: Option<EmotionalContext>,
}

/// Content categorization for AI processing
#[derive(Debug, Clone, PartialEq)]
pub enum ContentCategory {
    Navigation,
    Header,
    MainContent,
    Sidebar,
    Footer,
    Form,
    Media,
    Interactive,
    Decorative,
    Metadata,
    Unknown,
}

/// Emotional context for emotion-aware UI
#[derive(Debug, Clone, PartialEq)]
pub struct EmotionalContext {
    pub tone: EmotionalTone,
    pub intensity: f64,
    pub confidence: f64,
}

/// Emotional tone classification
#[derive(Debug, Clone, PartialEq)]
pub enum EmotionalTone {
    Informative,
    Urgent,
    Friendly,
    Professional,
    Casual,
    Warning,
    Error,
    Success,
    Neutral,
}

/// Render priority for optimization
#[derive(Debug, Clone, PartialEq)]
pub enum RenderPriority {
    Critical,
    High,
    Normal,
    Low,
    Deferred,
}

/// Layout hints for performance optimization
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutHints {
    pub fixed_size: bool,
    pub overflow_hidden: bool,
    pub position_relative: bool,
    pub transform_present: bool,
    pub animation_present: bool,
    pub responsive_breakpoint: Option<String>,
}

/// Event handler information
#[derive(Debug, Clone, PartialEq)]
pub struct EventHandler {
    pub event_type: String,
    pub handler_type: HandlerType,
    pub attributes: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HandlerType {
    JavaScript,
    Builtin,
    Custom,
}

/// Helper implementations for Element
impl Element {
    /// Check if element is clickable
    pub fn is_clickable(&self) -> bool {
        matches!(
            self.tag_name.as_str(),
            "a" | "button" | "input" | "select" | "textarea"
        ) || self.attributes.iter().any(|a| a.name.starts_with("on"))
            || self
                .attributes
                .iter()
                .any(|a| a.name == "role" && a.value == "button")
    }

    /// Get attribute value by name
    pub fn get_attribute_value(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|attr| attr.name == name)
            .map(|attr| attr.value.as_str())
    }

    /// Check if element has attribute
    pub fn has_attribute(&self, name: &str) -> bool {
        self.attributes.iter().any(|attr| attr.name == name)
    }

    /// Clone element without parent
    pub fn clone_without_parent(&self) -> Element {
        Element {
            tag_name: self.tag_name.clone(),
            namespace: self.namespace.clone(),
            attributes: self.attributes.clone(),
            children: self.children.clone(),
            parent: None,
            position: self.position.clone(),
            semantic_analysis: self.semantic_analysis.clone(),
            importance_score: self.importance_score,
            render_priority: self.render_priority.clone(),
            layout_hints: self.layout_hints.clone(),
            event_handlers: self.event_handlers.clone(),
        }
    }

    /// Set attribute value
    pub fn set_attribute_value(&mut self, name: &str, value: String) {
        if let Some(attr) = self.attributes.iter_mut().find(|a| a.name == name) {
            attr.value = value;
        } else {
            self.attributes.push(Attribute {
                name: name.to_string(),
                value,
                quoted: true,
                namespace: None,
                semantic_role: None,
                accessibility_info: None,
            });
        }
    }

    /// Remove attribute
    pub fn remove_attribute(&mut self, name: &str) -> Option<Attribute> {
        let index = self.attributes.iter().position(|a| a.name == name)?;
        Some(self.attributes.remove(index))
    }

    /// Add child node
    pub fn add_child(&mut self, child: Node) {
        self.children.push(child);
    }

    /// Remove child node
    pub fn remove_child(&mut self, index: usize) -> Option<Node> {
        if index < self.children.len() {
            Some(self.children.remove(index))
        } else {
            None
        }
    }

    /// Get child count
    pub fn child_count(&self) -> usize {
        self.children.len()
    }

    /// Get child by index
    pub fn get_child(&self, index: usize) -> Option<&Node> {
        self.children.get(index)
    }

    /// Create a new element with just a tag name
    pub fn new(tag_name: String) -> Self {
        Self {
            tag_name,
            namespace: None,
            attributes: Vec::new(),
            children: Vec::new(),
            parent: None,
            position: None,
            semantic_analysis: None,
            importance_score: 1.0,
            render_priority: RenderPriority::Normal,
            layout_hints: LayoutHints {
                fixed_size: false,
                overflow_hidden: false,
                position_relative: false,
                transform_present: false,
                animation_present: false,
                responsive_breakpoint: None,
            },
            event_handlers: HashMap::new(),
        }
    }
}

/// Enhanced document with comprehensive metadata
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub root: Element,
    pub nodes: Vec<Node>,
    pub metadata: DocumentMetadata,
    pub semantic_analysis: Option<DocumentSemanticAnalysis>,
    pub performance_metrics: PerformanceMetrics,
    pub accessibility_report: AccessibilityReport,
}

impl Document {
    pub fn new(root: Element) -> Self {
        Self {
            root,
            nodes: Vec::new(),
            metadata: DocumentMetadata {
                url: None,
                title: None,
                description: None,
                keywords: Vec::new(),
                author: None,
                language: None,
                charset: None,
                viewport: None,
                robots: None,
                canonical_url: None,
                language_direction: TextDirection::Ltr,
            },
            semantic_analysis: None,
            performance_metrics: PerformanceMetrics {
                dom_size: 0,
                max_depth: 0,
                element_count: 1, // root
                text_node_count: 0,
                attribute_count: 0,
                estimated_render_time: 0.0,
                memory_footprint: 0,
            },
            accessibility_report: AccessibilityReport {
                overall_score: 100.0,
                issues: Vec::new(),
                recommendations: Vec::new(),
                wcag_level: WcagLevel::AA,
            },
        }
    }
}

/// Document metadata
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentMetadata {
    pub url: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub keywords: Vec<String>,
    pub author: Option<String>,
    pub language: Option<String>,
    pub charset: Option<String>,
    pub viewport: Option<String>,
    pub robots: Option<String>,
    pub canonical_url: Option<String>,
    pub language_direction: TextDirection,
}

/// Overall document semantic analysis
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentSemanticAnalysis {
    pub content_type: ContentType,
    pub overall_structure: SemanticStructure,
    pub semantic_tags: Vec<String>,
    pub heading_hierarchy: Vec<HeadingInfo>,
    pub form_structure: FormStructure,
    pub media_elements: Vec<MediaInfo>,
    pub navigation_structure: Vec<NavigationInfo>,
    pub seo_score: f64,
    pub accessibility_score: f64,
    pub performance_score: f64,
}

/// Performance metrics for optimization
#[derive(Debug, Clone, PartialEq)]
pub struct PerformanceMetrics {
    pub dom_size: usize,
    pub max_depth: usize,
    pub element_count: usize,
    pub text_node_count: usize,
    pub attribute_count: usize,
    pub estimated_render_time: f64,
    pub memory_footprint: usize,
}

/// Accessibility report
#[derive(Debug, Clone, PartialEq)]
pub struct AccessibilityReport {
    pub overall_score: f64,
    pub issues: Vec<AccessibilityIssue>,
    pub recommendations: Vec<String>,
    pub wcag_level: WcagLevel,
}

/// Accessibility issue
#[derive(Debug, Clone, PartialEq)]
pub struct AccessibilityIssue {
    pub severity: IssueSeverity,
    pub description: String,
    pub element_path: String,
    pub recommendation: String,
}

/// Issue severity levels
#[derive(Debug, Clone, PartialEq)]
pub enum IssueSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

/// WCAG compliance level
#[derive(Debug, Clone, PartialEq)]
pub enum WcagLevel {
    A,
    AA,
    AAA,
}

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
        self.items.last().unwrap()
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

/// Helper implementations for Node
impl Node {
    /// Gets attribute count for performance metrics
    pub fn get_attribute_count(&self) -> usize {
        match self {
            Node::Element(element) => element.attributes.len(),
            _ => 0,
        }
    }

    /// Checks if node is interactive
    pub fn is_interactive(&self) -> bool {
        match self {
            Node::Element(element) => {
                matches!(
                    element.tag_name.as_str(),
                    "a" | "button" | "input" | "select" | "textarea"
                ) || element.attributes.iter().any(|a| a.name.starts_with("on"))
            }
            _ => false,
        }
    }

    /// Gets text content from node
    pub fn get_text_content(&self) -> String {
        match self {
            Node::Text(text_node) => text_node.content.clone(),
            Node::Element(element) => element
                .children
                .iter()
                .map(|child| child.get_text_content())
                .collect::<Vec<_>>()
                .join(" "),
            _ => String::new(),
        }
    }
}
