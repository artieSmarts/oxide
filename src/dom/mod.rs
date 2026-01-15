//! DOM module for OXIDE Browser
//!
//! This module provides a modular DOM implementation with the following sub-modules:
//! - `core`: Fundamental DOM structures and types
//! - `builder`: DOM construction and building functionality
//! - `css`: CSS styling and computed styles
//! - `events`: Event handling system
//! - `javascript`: JavaScript execution engine
//! - `accessibility`: Accessibility features and WCAG compliance
//! - `semantic`: Semantic analysis and AI-enhanced processing
//! - `monitoring`: DOM monitoring and optimization metrics

pub mod accessibility;
pub mod builder;
pub mod core;
pub mod css;
pub mod events;
pub mod javascript;
pub mod monitoring;
pub mod semantic;

// Re-export commonly used types for convenience
pub use core::{
    AccessibilityInfo, AccessibilityIssue, AccessibilityReport, Arena, Attribute, CommentNode,
    ContentCategory, Document, DocumentMetadata, DocumentNode, DocumentSemanticAnalysis, Element,
    ElementSemanticAnalysis, EmotionalContext, EmotionalTone, EventHandler, HandlerType,
    IssueSeverity, LayoutHints, Node, PerformanceMetrics, Position, ProcessingInstructionNode,
    RenderPriority, TextDirection, TextNode, TextSemanticType, WcagLevel,
};

pub use builder::DomBuilder;

pub use css::{AccessibilityStyleFeatures, ComputedStyle, CssDeclaration, CssRule};

pub use events::DomEvent;

pub use javascript::{
    DomAccessLevel, JsEngine, JsExecutionContext, JsExecutionResult, JsPerformanceMetrics,
    OxideJsRuntime, SecureJsEnvironment, SecurityLevel,
};

pub use accessibility::{
    AccessibilityAnnouncement, AccessibilityState, AccessibilityStateSync, AnnouncementPriority,
};

pub use semantic::{
    ContentPattern, PatternType, SemanticContentType, SemanticStructure, TextContentType,
    TextSemanticAnalysis,
};

pub use monitoring::{DomMonitoringService, DomOptimizationMetrics, DomSemanticOptimizationResult};
