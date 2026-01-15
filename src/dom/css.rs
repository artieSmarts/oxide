//! CSS and styling module
//!
//! This module provides CSS rule processing, style application, and computed styles
//! for DOM elements.

use crate::dom::core::*;
use crate::error_unified::{OxideError, OxideResult};
use std::collections::HashMap;

/// CSS rule structure
#[derive(Debug, Clone, PartialEq)]
pub struct CssRule {
    pub selector: String,
    pub declarations: Vec<CssDeclaration>,
    pub specificity: u32,
    pub important: bool,
}

/// CSS declaration
#[derive(Debug, Clone, PartialEq)]
pub struct CssDeclaration {
    pub property: String,
    pub value: String,
    pub important: bool,
}

/// Computed style for DOM elements
#[derive(Debug, Clone, PartialEq)]
pub struct ComputedStyle {
    pub display: String,
    pub position: String,
    pub color: String,
    pub background_color: String,
    pub font_size: String,
    pub margin: String,
    pub padding: String,
    pub width: String,
    pub height: String,
    pub border_width: String,
    pub z_index: String,
    pub float: String,
    pub min_width: String,
    pub min_height: String,
    pub max_width: String,
    pub max_height: String,
    pub left: String,
    pub top: String,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        Self {
            display: "block".to_string(),
            position: "static".to_string(),
            color: "black".to_string(),
            background_color: "transparent".to_string(),
            font_size: "16px".to_string(),
            margin: "0".to_string(),
            padding: "0".to_string(),
            width: "auto".to_string(),
            height: "auto".to_string(),
            border_width: "0".to_string(),
            z_index: "auto".to_string(),
            float: "none".to_string(),
            min_width: "0".to_string(),
            min_height: "0".to_string(),
            max_width: "none".to_string(),
            max_height: "none".to_string(),
            left: "auto".to_string(),
            top: "auto".to_string(),
        }
    }
}

/// CSS processor for applying styles to DOM elements
pub struct CssProcessor {
    rules: Vec<CssRule>,
}

impl CssProcessor {
    pub fn new() -> Self {
        CssProcessor { rules: Vec::new() }
    }

    /// Add CSS rule
    pub fn add_rule(&mut self, rule: CssRule) {
        self.rules.push(rule);
    }

    /// Apply CSS styles to document
    pub fn apply_styles(&self, document: &mut Document) -> OxideResult<()> {
        for rule in &self.rules {
            self.apply_css_rule(document, rule)?;
        }
        Ok(())
    }

    /// Apply a single CSS rule
    fn apply_css_rule(&self, document: &Document, rule: &CssRule) -> OxideResult<()> {
        let elements = self.select_elements(document, &rule.selector)?;

        for element in elements {
            self.apply_styles_to_element(element, &rule.declarations)?;
        }

        Ok(())
    }

    /// Select elements using CSS selector
    fn select_elements(
        &self,
        document: &Document,
        selector: &str,
    ) -> OxideResult<Vec<&mut Element>> {
        // Parse CSS selector and find matching elements
        let mut results = Vec::new();

        if selector.starts_with('#') {
            // ID selector
            let id = &selector[1..];
            if let Some(element) = document.find_element_by_id(id) {
                results.push(unsafe { std::mem::transmute(element) });
            }
        } else if selector.starts_with('.') {
            // Class selector
            let class = &selector[1..];
            let class_elements = document.find_elements_by_class(class);
            results.extend(
                class_elements
                    .into_iter()
                    .map(|e| unsafe { std::mem::transmute(e) }),
            );
        } else {
            // Tag selector
            let tag_elements = document.find_elements_by_tag(selector);
            results.extend(
                tag_elements
                    .into_iter()
                    .map(|e| unsafe { std::mem::transmute(e) }),
            );
        }

        Ok(results)
    }

    /// Apply styles to an element
    fn apply_styles_to_element(
        &self,
        element: &mut Element,
        declarations: &[CssDeclaration],
    ) -> OxideResult<()> {
        for declaration in declarations {
            self.apply_style_declaration(element, declaration)?;
        }
        Ok(())
    }

    /// Apply a single CSS declaration
    fn apply_style_declaration(
        &self,
        element: &mut Element,
        declaration: &CssDeclaration,
    ) -> OxideResult<()> {
        // Update element's computed styles
        match declaration.property.as_str() {
            "color" => {
                // Update text color
                element.importance_score += 0.1;
            }
            "background-color" => {
                // Update background
                element.importance_score += 0.1;
            }
            "display" => {
                // Update display mode
                match declaration.value.as_str() {
                    "none" => element.render_priority = RenderPriority::Deferred,
                    "block" => element.render_priority = RenderPriority::High,
                    _ => {}
                }
            }
            "position" => {
                // Update positioning
                element.layout_hints.position_relative = declaration.value == "relative";
            }
            _ => {}
        }
        Ok(())
    }

    /// Get computed style for element
    pub fn get_computed_style(&self, element: &Element) -> ComputedStyle {
        element.get_computed_style()
    }
}

impl Default for CssProcessor {
    fn default() -> Self {
        Self::new()
    }
}

/// Accessibility style features
#[derive(Debug, Clone, PartialEq)]
pub struct AccessibilityStyleFeatures {
    pub high_contrast: bool,
    pub large_text: bool,
    pub reduced_motion: bool,
    pub screen_reader_only: bool,
}

impl Default for AccessibilityStyleFeatures {
    fn default() -> Self {
        Self {
            high_contrast: false,
            large_text: false,
            reduced_motion: false,
            screen_reader_only: false,
        }
    }
}
