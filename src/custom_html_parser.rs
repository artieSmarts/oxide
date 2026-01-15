//! Custom HTML parser module providing alternative HTML parsing capabilities.
//!
//! This module offers custom HTML parsing functionality that can be extended
//! beyond the standard html_parser module.

use crate::error_unified::OxideResult;

/// Token types for HTML parsing
#[derive(Debug, Clone, PartialEq)]
pub enum HtmlToken {
    StartTag {
        name: String,
        attributes: Vec<Attribute>,
        self_closing: bool,
    },
    EndTag {
        name: String,
    },
    Text(String),
    Comment(String),
    Doctype(String),
}

/// HTML attribute representation
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
}

/// HTML tokenizer that breaks HTML into tokens
pub struct Tokenizer<'a> {
    input: &'a str,
    position: usize,
}

impl<'a> Tokenizer<'a> {
    /// Create a new tokenizer for the given HTML input
    pub unsafe fn new(input: &'a str) -> Self {
        Tokenizer { input, position: 0 }
    }

    /// Check if we have reached the end of input
    unsafe fn is_at_end(&self) -> bool {
        self.position >= self.input.len()
    }

    /// Get the current character
    unsafe fn current_char(&self) -> Option<char> {
        self.input.chars().nth(self.position)
    }

    /// Get the next character
    unsafe fn next_char(&self) -> Option<char> {
        self.input.chars().nth(self.position + 1)
    }

    /// Advance position by one character
    unsafe fn advance(&mut self) {
        if !self.is_at_end() {
            self.position += 1;
        }
    }

    /// Consume and return the current character, advancing position
    unsafe fn consume(&mut self) -> Option<char> {
        let ch = self.current_char();
        self.advance();
        ch
    }

    /// Skip whitespace characters
    unsafe fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char() {
            if !ch.is_whitespace() {
                break;
            }
            self.advance();
        }
    }

    /// Tokenize the entire input into a vector of tokens
    pub unsafe fn tokenize(&mut self) -> Vec<HtmlToken> {
        let mut tokens = Vec::new();

        while !self.is_at_end() {
            match self.current_char() {
                Some('<') => {
                    if let Some(token) = self.parse_tag() {
                        tokens.push(token);
                    }
                }
                Some('&') => {
                    // Handle HTML entities (simplified)
                    if let Some(text) = self.parse_entity() {
                        tokens.push(HtmlToken::Text(text));
                    }
                }
                Some(ch) => {
                    let text = self.parse_text();
                    if !text.is_empty() {
                        tokens.push(HtmlToken::Text(text));
                    }
                }
                None => break,
            }
        }

        tokens
    }

    /// Parse a tag (opening, closing, or self-closing)
    unsafe fn parse_tag(&mut self) -> Option<HtmlToken> {
        self.consume(); // consume '<'

        // Check for doctype
        if self.input[self.position..]
            .to_lowercase()
            .starts_with("!doctype")
        {
            return self.parse_doctype();
        }

        // Check for comment
        if self.input[self.position..].starts_with("!--") {
            return self.parse_comment();
        }

        // Check if it's a closing tag
        let is_closing = if self.current_char() == Some('/') {
            self.advance();
            true
        } else {
            false
        };

        // Parse tag name
        let tag_name = self.parse_tag_name();

        if tag_name.is_empty() {
            return None;
        }

        if is_closing {
            // Find closing '>'
            while let Some(ch) = self.current_char() {
                if ch == '>' {
                    self.advance();
                    break;
                }
                self.advance();
            }
            return Some(HtmlToken::EndTag { name: tag_name });
        }

        // Parse attributes
        let attributes = self.parse_attributes();

        // Check for self-closing tag
        let self_closing = if self.current_char() == Some('/') {
            self.advance();
            true
        } else {
            false
        };

        // Find closing '>'
        while let Some(ch) = self.current_char() {
            if ch == '>' {
                self.advance();
                break;
            }
            self.advance();
        }

        Some(HtmlToken::StartTag {
            name: tag_name,
            attributes,
            self_closing,
        })
    }

    /// Parse tag name
    unsafe fn parse_tag_name(&mut self) -> String {
        let mut name = String::new();
        while let Some(ch) = self.current_char() {
            if ch.is_alphanumeric() || ch == '-' || ch == '_' {
                name.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        name
    }

    /// Parse attributes
    unsafe fn parse_attributes(&mut self) -> Vec<Attribute> {
        let mut attributes = Vec::new();

        loop {
            self.skip_whitespace();

            match self.current_char() {
                Some(ch) if ch.is_alphabetic() || ch == '_' => {
                    if let Some(attr) = self.parse_attribute() {
                        attributes.push(attr);
                    }
                }
                Some('/') | Some('>') | None => break,
                _ => self.advance(), // Skip invalid characters
            }
        }

        attributes
    }

    /// Parse a single attribute
    unsafe fn parse_attribute(&mut self) -> Option<Attribute> {
        let name = self.parse_attribute_name();

        self.skip_whitespace();

        if self.current_char() == Some('=') {
            self.advance(); // consume '='
            self.skip_whitespace();

            let value = self.parse_attribute_value();
            Some(Attribute { name, value })
        } else {
            // Boolean attribute
            Some(Attribute {
                name,
                value: String::new(),
            })
        }
    }

    /// Parse attribute name
    unsafe fn parse_attribute_name(&mut self) -> String {
        let mut name = String::new();
        while let Some(ch) = self.current_char() {
            if ch.is_alphanumeric() || ch == '-' || ch == '_' || ch == ':' {
                name.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        name
    }

    /// Parse attribute value
    unsafe fn parse_attribute_value(&mut self) -> String {
        let quote = self.current_char();

        let quoted = if quote == Some('"') || quote == Some('\'') {
            self.advance(); // consume quote
            true
        } else {
            false
        };

        let mut value = String::new();
        while let Some(ch) = self.current_char() {
            if quoted && ch == quote.unwrap() {
                self.advance(); // consume closing quote
                break;
            } else if !quoted && (ch.is_whitespace() || ch == '>' || ch == '/') {
                break;
            } else {
                value.push(ch);
                self.advance();
            }
        }
        value
    }

    /// Parse doctype
    unsafe fn parse_doctype(&mut self) -> Option<HtmlToken> {
        let mut doctype = String::from("<!");
        self.advance(); // consume '!'
        while !self.is_at_end() {
            if let Some(ch) = self.consume() {
                doctype.push(ch);
                if ch == '>' {
                    break;
                }
            }
        }
        Some(HtmlToken::Doctype(doctype))
    }

    /// Parse comment
    unsafe fn parse_comment(&mut self) -> Option<HtmlToken> {
        let mut comment = String::from("<!--");
        self.advance(); // consume '!'
        self.advance(); // consume '-'
        self.advance(); // consume '-'

        while !self.is_at_end() {
            if self.input[self.position..].starts_with("-->") {
                comment.push_str("-->");
                self.advance();
                self.advance();
                self.advance();
                break;
            } else if let Some(ch) = self.consume() {
                comment.push(ch);
            }
        }
        Some(HtmlToken::Comment(comment))
    }

    /// Parse text content
    unsafe fn parse_text(&mut self) -> String {
        let mut text = String::new();
        while let Some(ch) = self.current_char() {
            if ch == '<' || ch == '&' {
                break;
            }
            text.push(ch);
            self.advance();
        }
        text
    }

    /// Parse HTML entity with full support for numeric and named entities
    /// Based on HTML5 specification for entity parsing
    /// Supports: &amp; &lt; &gt; &quot; &#39; &#123; &#xAB; etc.
    unsafe fn parse_entity(&mut self) -> Option<String> {
        self.consume(); // consume '&'

        let mut entity = String::new();
        let mut is_numeric = false;
        let mut is_hex = false;

        // Check for numeric entity start
        if self.current_char() == Some('#') {
            is_numeric = true;
            self.advance(); // consume '#'

            // Check for hex format
            if self.current_char() == Some('x') || self.current_char() == Some('X') {
                is_hex = true;
                self.advance(); // consume 'x' or 'X'
            }
        }

        // Parse entity content
        while let Some(ch) = self.current_char() {
            if ch == ';' {
                self.advance(); // consume ';'
                break;
            }

            if ch.is_alphanumeric() || (is_numeric && ch == 'x') {
                entity.push(ch);
                self.advance();
            } else {
                // Invalid entity format, treat as literal
                break;
            }
        }

        // Decode the entity
        if entity.is_empty() {
            // No entity content, return literal &
            return Some("&".to_string());
        }

        if is_numeric {
            // Parse numeric entity (decimal or hex)
            if let Some(code_point) = if is_hex {
                u32::from_str_radix(&entity, 16).ok()
            } else {
                u32::from_str_radix(&entity, 10).ok()
            }
            .and_then(std::char::from_u32)
            {
                return Some(code_point.to_string());
            }
        } else {
            // Parse named entity
            match entity.to_lowercase().as_str() {
                "amp" => return Some("&".to_string()),
                "lt" => return Some("<".to_string()),
                "gt" => return Some(">".to_string()),
                "quot" => return Some("\"".to_string()),
                "apos" | "39" => return Some("'".to_string()),
                "nbsp" => return Some(" ".to_string()),
                "copy" => return Some("©".to_string()),
                "reg" => return Some("®".to_string()),
                "trade" => return Some("™".to_string()),
                "hellip" => return Some("...".to_string()),
                "mdash" => return Some("—".to_string()),
                "ndash" => return Some("–".to_string()),
                "laquo" => return Some("«".to_string()),
                "raquo" => return Some("»".to_string()),
                "micro" => return Some("µ".to_string()),
                "para" => return Some("¶".to_string()),
                "sect" => return Some("§".to_string()),
                "uml" => return Some("¨".to_string()),
                "circ" => return Some("^".to_string()),
                "tilde" => return Some("~".to_string()),
                "acute" => return Some("´".to_string()),
                "grave" => return Some("`".to_string()),
                "cedil" => return Some("¸".to_string()),
                _ => {
                    // Unknown entity, return as literal
                    let prefix = if is_numeric { "#" } else { "" };
                    return Some(format!("&{}{}", prefix, entity));
                }
            }
        }

        // Fallback for invalid numeric entities
        let prefix = if is_hex { "#x" } else { "#" };
        Some(format!("&{}{};", prefix, entity))
    }
}

/// Custom HTML attribute representation
#[derive(Debug, Clone, PartialEq)]
pub struct CustomAttribute {
    pub name: String,
    pub value: String,
}

/// Custom HTML node representation
#[derive(Debug, Clone, PartialEq)]
pub enum CustomNode {
    Element(CustomElement),
    Text(String),
}

/// Custom HTML element representation
#[derive(Debug, Clone, PartialEq)]
pub struct CustomElement {
    pub tag_name: String,
    pub attributes: Vec<CustomAttribute>,
    pub children: Vec<CustomNode>,
}

/// Custom HTML document representation
#[derive(Debug, Clone, PartialEq)]
pub struct CustomDocument {
    pub root: CustomElement,
}

/// Error type for custom HTML parsing
#[derive(Debug)]
pub enum CustomParseError {
    ParseFailed(String),
    InvalidStructure(String),
}

impl std::fmt::Display for CustomParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CustomParseError::ParseFailed(msg) => write!(f, "Parse failed: {}", msg),
            CustomParseError::InvalidStructure(msg) => write!(f, "Invalid structure: {}", msg),
        }
    }
}

impl std::error::Error for CustomParseError {}

/// Custom HTML parser with enhanced features
pub struct CustomHtmlParser {
    strict_mode: bool,
    max_depth: usize,
}

impl CustomHtmlParser {
    /// Create a new custom HTML parser
    pub unsafe fn new() -> Self {
        CustomHtmlParser {
            strict_mode: false,
            max_depth: 100,
        }
    }

    /// Enable strict parsing mode
    pub unsafe fn set_strict_mode(&mut self, strict: bool) {
        self.strict_mode = strict;
    }

    /// Set maximum parsing depth
    pub unsafe fn set_max_depth(&mut self, depth: usize) {
        self.max_depth = depth;
    }

    /// Parse HTML string into custom document
    pub unsafe fn parse(&self, html: &str) -> Result<CustomDocument, CustomParseError> {
        // Use our tokenizer to break HTML into tokens
        let mut tokenizer = Tokenizer::new(html);
        let tokens = tokenizer.tokenize();

        // Parse tokens into DOM
        self.parse_tokens(&tokens)
    }

    /// Parse tokens into DOM structure
    unsafe fn parse_tokens(
        &self,
        tokens: &[HtmlToken],
    ) -> Result<CustomDocument, CustomParseError> {
        let mut parser = DomParser::new(tokens, self.max_depth);
        parser.parse_document()
    }
}

/// DOM parser that builds the document tree from tokens
struct DomParser<'a> {
    tokens: &'a [HtmlToken],
    position: usize,
    max_depth: usize,
    current_depth: usize,
}

impl<'a> DomParser<'a> {
    unsafe fn new(tokens: &'a [HtmlToken], max_depth: usize) -> Self {
        DomParser {
            tokens,
            position: 0,
            max_depth,
            current_depth: 0,
        }
    }

    unsafe fn current_token(&self) -> Option<&HtmlToken> {
        self.tokens.get(self.position)
    }

    unsafe fn is_at_end(&self) -> bool {
        self.position >= self.tokens.len()
    }

    unsafe fn advance(&mut self) {
        if self.position < self.tokens.len() {
            self.position += 1;
        }
    }

    unsafe fn parse_document(&mut self) -> Result<CustomDocument, CustomParseError> {
        // Find or create root element
        let mut root = CustomElement {
            tag_name: "html".to_string(),
            attributes: Vec::new(),
            children: Vec::new(),
        };

        // Parse all tokens
        while !self.is_at_end() {
            let token = self.current_token().cloned();
            if token.is_none() {
                break;
            }
            let token = token.unwrap();

            match token {
                HtmlToken::StartTag {
                    name,
                    attributes,
                    self_closing,
                } => {
                    if self.current_depth >= self.max_depth {
                        return Err(CustomParseError::ParseFailed(
                            "Maximum nesting depth exceeded".to_string(),
                        ));
                    }

                    self.current_depth += 1;
                    let element =
                        match self.parse_element(name.clone(), attributes.clone(), self_closing) {
                            Ok(elem) => elem,
                            Err(e) => {
                                self.current_depth -= 1;
                                return Err(e);
                            }
                        };
                    self.current_depth -= 1;

                    root.children.push(CustomNode::Element(element));
                }
                HtmlToken::Text(text) => {
                    if !text.trim().is_empty() {
                        root.children.push(CustomNode::Text(text));
                    }
                    self.advance();
                }
                HtmlToken::Comment(_) | HtmlToken::Doctype(_) => {
                    // Skip comments and doctypes for now
                    self.advance();
                }
                HtmlToken::EndTag { .. } => {
                    // Unexpected end tag at document level
                    self.advance();
                }
            }
        }

        Ok(CustomDocument { root })
    }

    unsafe fn parse_element(
        &mut self,
        tag_name: String,
        attributes: Vec<Attribute>,
        self_closing: bool,
    ) -> Result<CustomElement, CustomParseError> {
        self.advance(); // consume start tag

        let mut element = CustomElement {
            tag_name,
            attributes: attributes
                .into_iter()
                .map(|attr| CustomAttribute {
                    name: attr.name,
                    value: attr.value,
                })
                .collect(),
            children: Vec::new(),
        };

        if self_closing {
            return Ok(element);
        }

        // Parse children until we find the matching end tag
        while !self.is_at_end() {
            let token = self.current_token().cloned();
            if token.is_none() {
                break;
            }
            let token = token.unwrap();

            match token {
                HtmlToken::StartTag {
                    name,
                    attributes,
                    self_closing,
                } => {
                    if self.current_depth >= self.max_depth {
                        return Err(CustomParseError::ParseFailed(
                            "Maximum nesting depth exceeded".to_string(),
                        ));
                    }

                    self.current_depth += 1;
                    let child_element =
                        match self.parse_element(name.clone(), attributes.clone(), self_closing) {
                            Ok(elem) => elem,
                            Err(e) => {
                                self.current_depth -= 1;
                                return Err(e);
                            }
                        };
                    self.current_depth -= 1;

                    element.children.push(CustomNode::Element(child_element));
                }
                HtmlToken::EndTag { name } => {
                    if name == element.tag_name {
                        self.advance(); // consume end tag
                        break;
                    } else {
                        // Mismatched tags - for error recovery, just continue
                        self.advance();
                    }
                }
                HtmlToken::Text(text) => {
                    if !text.trim().is_empty() {
                        element.children.push(CustomNode::Text(text));
                    }
                    self.advance();
                }
                HtmlToken::Comment(_) | HtmlToken::Doctype(_) => {
                    // Skip comments and doctypes
                    self.advance();
                }
            }
        }

        Ok(element)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_custom_parser_creation() {
        unsafe {
            let parser = CustomHtmlParser::new();
            assert!(!parser.strict_mode);
            assert_eq!(parser.max_depth, 100);
        }
    }

    #[test]
    fn test_custom_parser_configuration() {
        unsafe {
            let mut parser = CustomHtmlParser::new();
            parser.set_strict_mode(true);
            parser.set_max_depth(50);
            assert!(parser.strict_mode);
            assert_eq!(parser.max_depth, 50);
        }
    }

    #[test]
    fn test_custom_parser_basic_parsing() {
        unsafe {
            let parser = CustomHtmlParser::new();
            let result = parser.parse("<html></html>");
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_tokenizer_basic() {
        unsafe {
            let mut tokenizer = Tokenizer::new("<html></html>");
            let tokens = tokenizer.tokenize();
            assert!(!tokens.is_empty());
        }
    }

    #[test]
    fn test_tokenizer_with_attributes() {
        unsafe {
            let mut tokenizer = Tokenizer::new(r#"<div class="test" id="mydiv"></div>"#);
            let tokens = tokenizer.tokenize();
            assert!(!tokens.is_empty());
            // Check that we have a start tag with attributes
            if let Some(HtmlToken::StartTag { attributes, .. }) = tokens.first() {
                assert!(!attributes.is_empty());
            }
        }
    }
}

/// Custom HTML sanitizer module (replacement for ammonia)
pub mod custom_ammonia {
    use std::borrow::Cow;
    use std::collections::HashSet;

    /// HTML Sanitizer Builder (compatible with ammonia::Builder API)
    pub struct Builder {
        allowed_tags: HashSet<String>,
        allowed_attributes: HashSet<String>,
        generic_attributes: HashSet<String>,
        clean_content_tags: HashSet<String>,
        url_schemes: HashSet<String>,
        attribute_filter: Option<Box<dyn Fn(&str, &str, &str) -> Option<Cow<'static, str>>>>,
        link_rel: Option<String>,
    }

    // Manual implementation of Clone to exclude attribute_filter field
    impl Clone for Builder {
        fn clone(&self) -> Self {
            Self {
                allowed_tags: self.allowed_tags.clone(),
                allowed_attributes: self.allowed_attributes.clone(),
                generic_attributes: self.generic_attributes.clone(),
                clean_content_tags: self.clean_content_tags.clone(),
                url_schemes: self.url_schemes.clone(),
                attribute_filter: None, // Cannot clone dyn Fn traits
                link_rel: self.link_rel.clone(),
            }
        }
    }

    // Manual implementation of Debug to exclude attribute_filter field
    impl std::fmt::Debug for Builder {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("Builder")
                .field("allowed_tags", &self.allowed_tags)
                .field("allowed_attributes", &self.allowed_attributes)
                .field("generic_attributes", &self.generic_attributes)
                .field("clean_content_tags", &self.clean_content_tags)
                .field("url_schemes", &self.url_schemes)
                .field("attribute_filter", &"<function>")
                .field("link_rel", &self.link_rel)
                .finish()
        }
    }

    impl Default for Builder {
        fn default() -> Self {
            Self {
                allowed_tags: HashSet::new(),
                allowed_attributes: HashSet::new(),
                generic_attributes: HashSet::new(),
                clean_content_tags: HashSet::new(),
                url_schemes: HashSet::from(["https".into(), "http".into()]),
                attribute_filter: None,
                link_rel: None,
            }
        }
    }

    impl Builder {
        /// Create a new builder
        pub unsafe fn new() -> Self {
            Self::default()
        }

        /// Set allowed tags
        pub fn tags<T: IntoIterator<Item = S>, S: AsRef<str>>(mut self, tags: T) -> Self {
            self.allowed_tags = tags
                .into_iter()
                .map(|s| s.as_ref().to_lowercase())
                .collect();
            self
        }

        /// Set allowed attributes for all tags
        pub fn generic_attributes<T: IntoIterator<Item = S>, S: AsRef<str>>(
            mut self,
            attrs: T,
        ) -> Self {
            self.generic_attributes = attrs
                .into_iter()
                .map(|s| s.as_ref().to_lowercase())
                .collect();
            self
        }

        /// Set tags that should have their content cleaned
        pub fn clean_content_tags<T: IntoIterator<Item = S>, S: AsRef<str>>(
            mut self,
            tags: T,
        ) -> Self {
            self.clean_content_tags = tags
                .into_iter()
                .map(|s| s.as_ref().to_lowercase())
                .collect();
            self
        }

        /// Set allowed URL schemes
        pub fn url_schemes<T: IntoIterator<Item = S>, S: AsRef<str>>(mut self, schemes: T) -> Self {
            self.url_schemes = schemes
                .into_iter()
                .map(|s| s.as_ref().to_lowercase())
                .collect();
            self
        }

        /// Set link rel attribute
        pub fn link_rel<T: Into<Option<S>>, S: AsRef<str>>(mut self, rel: T) -> Self {
            self.link_rel = rel.into().map(|s| s.as_ref().to_string());
            self
        }

        /// Set attribute filter function
        pub fn attribute_filter<F>(mut self, filter: F) -> Self
        where
            F: Fn(&str, &str, &str) -> Option<Cow<'static, str>> + 'static,
        {
            self.attribute_filter = Some(Box::new(filter));
            self
        }

        /// Sanitize HTML content
        pub unsafe fn clean(&self, html: &str) -> String {
            let mut result = String::new();
            let mut in_script = false;

            let chars: Vec<char> = html.chars().collect();
            let mut i = 0;

            while i < chars.len() {
                if i + 4 <= chars.len() && &chars[i..i + 4] == &['<', 's', 'c', 'r'] {
                    if i + 7 <= chars.len()
                        && &chars[i..i + 7] == &['<', 's', 'c', 'r', 'i', 'p', 't']
                    {
                        in_script = true;
                        i += 7;
                        while i < chars.len() && chars[i] != '>' {
                            i += 1;
                        }
                        if i < chars.len() {
                            i += 1;
                        }
                        continue;
                    }
                }

                if i + 4 <= chars.len() && &chars[i..i + 4] == &['<', '/', 's', 'c'] {
                    if i + 8 <= chars.len()
                        && &chars[i..i + 8] == &['<', '/', 's', 'c', 'r', 'i', 'p', 't']
                    {
                        in_script = false;
                        i += 8;
                        while i < chars.len() && chars[i] != '>' {
                            i += 1;
                        }
                        if i < chars.len() {
                            i += 1;
                        }
                        continue;
                    }
                }

                if i + 4 <= chars.len() && &chars[i..i + 4] == &['<', 's', 't', 'y'] {
                    if i + 7 <= chars.len() && &chars[i..i + 7] == &['<', 's', 't', 'y', 'l', 'e'] {
                        in_script = true;
                        i += 7;
                        while i < chars.len() && chars[i] != '>' {
                            i += 1;
                        }
                        if i < chars.len() {
                            i += 1;
                        }
                        continue;
                    }
                }

                if i + 5 <= chars.len() && &chars[i..i + 5] == &['<', '/', 's', 't', 'y'] {
                    if i + 8 <= chars.len()
                        && &chars[i..i + 8] == &['<', '/', 's', 't', 'y', 'l', 'e']
                    {
                        in_script = false;
                        i += 8;
                        while i < chars.len() && chars[i] != '>' {
                            i += 1;
                        }
                        if i < chars.len() {
                            i += 1;
                        }
                        continue;
                    }
                }

                if i + 7 <= chars.len() && &chars[i..i + 7] == &['<', 'i', 'f', 'r', 'a', 'm', 'e']
                {
                    in_script = true;
                    i += 7;
                    while i < chars.len() && chars[i] != '>' {
                        i += 1;
                    }
                    if i < chars.len() {
                        i += 1;
                    }
                    continue;
                }

                if i + 8 <= chars.len()
                    && &chars[i..i + 8] == &['<', '/', 'i', 'f', 'r', 'a', 'm', 'e']
                {
                    in_script = false;
                    i += 8;
                    while i < chars.len() && chars[i] != '>' {
                        i += 1;
                    }
                    if i < chars.len() {
                        i += 1;
                    }
                    continue;
                }

                if chars[i] == '<' && !in_script && i + 1 < chars.len() {
                    let mut tag_name = String::new();
                    let mut j = i + 1;
                    let mut is_closing = false;

                    if chars[j] == '/' {
                        is_closing = true;
                        j += 1;
                    }

                    while j < chars.len() && chars[j].is_alphabetic() {
                        tag_name.push(chars[j]);
                        j += 1;
                    }

                    if !tag_name.is_empty() {
                        let tag_lower = tag_name.to_lowercase();
                        if self.allowed_tags.contains(&tag_lower) {
                            result.push(chars[i]);
                            if is_closing {
                                result.push('/');
                            }
                            result.push_str(&tag_name);

                            while j < chars.len() && chars[j] != '>' {
                                if chars[j] == '"' {
                                    result.push('"');
                                    j += 1;
                                    while j < chars.len() && chars[j] != '"' {
                                        match chars[j] {
                                            '&' => result.push_str("&"),
                                            '<' => result.push_str("<"),
                                            '>' => result.push_str(">"),
                                            '"' => result.push_str(""),
                                            _ => result.push(chars[j]),
                                        }
                                        j += 1;
                                    }
                                    if j < chars.len() {
                                        result.push('"');
                                        j += 1;
                                    }
                                } else {
                                    result.push(chars[j]);
                                    j += 1;
                                }
                            }
                            if j < chars.len() {
                                result.push('>');
                                i = j + 1;
                            } else {
                                i = j;
                            }
                        } else {
                            while i < chars.len() && chars[i] != '>' {
                                i += 1;
                            }
                            if i < chars.len() {
                                i += 1;
                            }
                        }
                    } else {
                        if chars[i] == '&' {
                            result.push_str("&");
                        } else if chars[i] == '<' {
                            result.push_str("<");
                        } else if chars[i] == '>' {
                            result.push_str(">");
                        } else if chars[i] == '"' {
                            result.push_str("");
                        } else if chars[i] == '\'' {
                            result.push_str("&#x27;");
                        } else {
                            result.push(chars[i]);
                        }
                        i += 1;
                    }
                } else {
                    if in_script {
                        result.push(chars[i]);
                    } else {
                        if chars[i] == '&' {
                            result.push_str("&");
                        } else if chars[i] == '<' {
                            result.push_str("<");
                        } else if chars[i] == '>' {
                            result.push_str(">");
                        } else if chars[i] == '"' {
                            result.push_str("");
                        } else if chars[i] == '\'' {
                            result.push_str("&#x27;");
                        } else {
                            result.push(chars[i]);
                        }
                    }
                    i += 1;
                }
            }

            result
        }
    }
}
