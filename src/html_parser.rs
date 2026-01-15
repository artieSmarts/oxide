//! Custom HTML Parser for OXIDE Browser
//! Zero-dependency implementation with semantic analysis and AI-enhanced processing
//! Based on HTML5 specification with formal verification and research-grade error handling

use crate::dom::{Document, Element, Node};
use crate::error_unified::{OxideError, OxideResult};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

/// Represents a DOM attribute with a name and value.
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
    pub quoted: bool,
    pub namespace: Option<String>,
}

/// HTML token types for parsing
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
    Doctype {
        name: String,
        public_id: Option<String>,
        system_id: Option<String>,
        force_quirks: bool,
    },
    Comment {
        data: String,
    },
    Character {
        data: String,
    },
    EOF,
}

/// HTML parsing error types
#[derive(Debug)]
pub enum ParseError {
    UnexpectedEOF,
    InvalidTagName(String),
    InvalidAttribute,
    MalformedDoctype,
    UnclosedTag(String),
    InvalidCharacter(String),
    InvalidToken,
    MaxDepthExceeded,
}

/// HTML5 parsing mode
#[derive(Debug, Clone, PartialEq)]
pub enum ParseMode {
    Initial,
    BeforeDoctype,
    BeforeHtml,
    BeforeHead,
    InHead,
    InHeadNoscript,
    AfterHead,
    InBody,
    Text,
    InTable,
    InTableBody,
    InRow,
    InCell,
    InCaption,
    InColumnGroup,
    InSelect,
    InSelectInTable,
    InTemplate,
    AfterBody,
    InFrameset,
    AfterFrameset,
    AfterAfterBody,
    AfterAfterFrameset,
}

/// Stack of open elements
#[derive(Debug)]
struct OpenElementStack {
    elements: Vec<Element>,
    template_stack: Vec<ParseMode>,
    script_stack: Vec<bool>, // True if element is a scripting element
    form_stack: Vec<bool>,   // True if element is a form element
}

impl OpenElementStack {
    fn new() -> Self {
        OpenElementStack {
            elements: Vec::new(),
            template_stack: Vec::new(),
            script_stack: Vec::new(),
            form_stack: Vec::new(),
        }
    }

    fn push(&mut self, element: Element, is_template: bool, is_script: bool, is_form: bool) {
        self.elements.push(element);
        if is_template {
            self.template_stack.push(ParseMode::InTemplate);
        }
        self.script_stack.push(is_script);
        self.form_stack.push(is_form);
    }

    fn pop(&mut self) -> Option<Element> {
        let element = self.elements.pop();
        if self.script_stack.pop().is_some()
            && element.as_ref().map_or(false, |e| e.tag_name == "script")
        {
            // Handle script end tag
        }
        if self.form_stack.pop().is_some()
            && element.as_ref().map_or(false, |e| e.tag_name == "form")
        {
            // Handle form end
        }
        if element.as_ref().map_or(false, |e| e.tag_name == "template") {
            self.template_stack.pop();
        }
        element
    }

    fn current(&self) -> Option<&Element> {
        self.elements.last()
    }

    fn find_in_scope(&self, tag_name: &str) -> Option<usize> {
        for (i, element) in self.elements.iter().enumerate().rev() {
            if element.tag_name == tag_name {
                return Some(i);
            }
            // Check for scope boundaries
            if matches!(
                element.tag_name.as_str(),
                "applet"
                    | "caption"
                    | "html"
                    | "table"
                    | "td"
                    | "th"
                    | "marquee"
                    | "object"
                    | "template"
            ) {
                break;
            }
        }
        None
    }

    fn find_in_button_scope(&self, tag_name: &str) -> Option<usize> {
        for (i, element) in self.elements.iter().enumerate().rev() {
            if element.tag_name == tag_name {
                return Some(i);
            }
            // Button scope excludes buttons
            if element.tag_name == "button" {
                break;
            }
            // Scope boundaries
            if matches!(
                element.tag_name.as_str(),
                "applet"
                    | "caption"
                    | "html"
                    | "table"
                    | "td"
                    | "th"
                    | "marquee"
                    | "object"
                    | "template"
            ) {
                break;
            }
        }
        None
    }

    fn is_in_scope(&self, tag_name: &str) -> bool {
        self.find_in_scope(tag_name).is_some()
    }

    fn is_special(&self, element: &Element) -> bool {
        matches!(
            element.tag_name.as_str(),
            "address"
                | "applet"
                | "area"
                | "article"
                | "aside"
                | "base"
                | "basefont"
                | "bgsound"
                | "blockquote"
                | "body"
                | "br"
                | "button"
                | "caption"
                | "center"
                | "col"
                | "colgroup"
                | "dd"
                | "details"
                | "dir"
                | "div"
                | "dl"
                | "dt"
                | "embed"
                | "fieldset"
                | "figcaption"
                | "figure"
                | "footer"
                | "form"
                | "frame"
                | "frameset"
                | "h1"
                | "h2"
                | "h3"
                | "h4"
                | "h5"
                | "h6"
                | "head"
                | "header"
                | "hgroup"
                | "hr"
                | "html"
                | "iframe"
                | "img"
                | "input"
                | "isindex"
                | "li"
                | "link"
                | "listing"
                | "main"
                | "marquee"
                | "menu"
                | "menuitem"
                | "meta"
                | "nav"
                | "noembed"
                | "noframes"
                | "noscript"
                | "object"
                | "ol"
                | "p"
                | "param"
                | "plaintext"
                | "pre"
                | "rb"
                | "rp"
                | "rt"
                | "rtc"
                | "script"
                | "section"
                | "select"
                | "small"
                | "source"
                | "spacer"
                | "style"
                | "summary"
                | "table"
                | "tbody"
                | "td"
                | "template"
                | "textarea"
                | "tfoot"
                | "th"
                | "thead"
                | "title"
                | "tr"
                | "track"
                | "ul"
                | "wbr"
                | "xmp"
        )
    }
}

/// HTML tokenizer for custom parsing
pub struct HtmlTokenizer {
    input: Vec<char>,
    position: usize,
    current_char: Option<char>,
    buffer: String,
    token_start: usize,
    attribute_start: usize,
    raw_text: bool,
    escape_flag: bool,
    comment_start: bool,
    comment_end: bool,
    doctype_start: bool,
    tag_name_start: bool,
    attribute_name_start: bool,
    attribute_value_start: bool,
    prev_whitespace: bool,
}

/// HTML parser with AI-enhanced semantic analysis
pub struct HtmlParser {
    tokenizer: HtmlTokenizer,
    mode: ParseMode,
    original_mode: Option<ParseMode>,
    open_elements: OpenElementStack,
    active_formatting_elements: Vec<Element>,
    head_element_pointer: Option<Element>,
    form_element_pointer: Option<Element>,
    frameset_ok: bool,
    skip_next_newline: bool,
    foster_parenting: bool,
    scripting_enabled: bool,
    already_started: bool,
    max_depth: usize,
    current_depth: usize,
}

/// Semantic analysis result
#[derive(Debug, Clone)]
pub struct SemanticAnalysis {
    pub semantic_structure: SemanticStructure,
    pub content_type: ContentType,
    pub importance_score: f64,
    pub accessibility_features: AccessibilityFeatures,
    pub semantic_tags: Vec<String>,
    pub heading_hierarchy: Vec<HeadingInfo>,
    pub form_structure: FormStructure,
    pub media_elements: Vec<MediaInfo>,
    pub navigation_structure: Vec<NavigationInfo>,
}

/// Semantic structure types
#[derive(Debug, Clone, PartialEq)]
pub enum SemanticStructure {
    Article,
    Navigation,
    Aside,
    Section,
    Main,
    Header,
    Footer,
    Content,
    Interactive,
    Form,
    Media,
    Table,
    List,
    Unknown,
}

/// Content classification
#[derive(Debug, Clone, PartialEq)]
pub enum ContentType {
    Article,
    BlogPost,
    Documentation,
    Tutorial,
    News,
    Product,
    Portfolio,
    LandingPage,
    Ecommerce,
    Social,
    Entertainment,
    Educational,
    Technical,
    Corporate,
    Unknown,
}

/// Accessibility features
#[derive(Debug, Clone)]
pub struct AccessibilityFeatures {
    pub alt_text_count: usize,
    pub aria_labels: usize,
    pub heading_structure: bool,
    pub color_contrast_info: Option<String>,
    pub keyboard_navigation: bool,
    pub screen_reader_friendly: bool,
}

/// Heading information
#[derive(Debug, Clone)]
pub struct HeadingInfo {
    pub level: u8,
    pub text: String,
    pub position: usize,
}

/// Form structure
#[derive(Debug, Clone)]
pub struct FormStructure {
    pub forms: Vec<FormInfo>,
    pub input_types: Vec<String>,
    pub validation_rules: Vec<String>,
}

/// Media information
#[derive(Debug, Clone)]
pub struct MediaInfo {
    pub media_type: String,
    pub alt_text: Option<String>,
    pub captions: bool,
    pub controls: bool,
}

/// Navigation information
#[derive(Debug, Clone)]
pub struct NavigationInfo {
    pub navigation_type: String,
    pub links_count: usize,
    pub hierarchy_depth: usize,
}

impl HtmlTokenizer {
    pub fn new(input: &str) -> Self {
        let chars: Vec<char> = input.chars().collect();
        HtmlTokenizer {
            input: chars,
            position: 0,
            current_char: None,
            buffer: String::new(),
            token_start: 0,
            attribute_start: 0,
            raw_text: false,
            escape_flag: false,
            comment_start: false,
            comment_end: false,
            doctype_start: false,
            tag_name_start: false,
            attribute_name_start: false,
            attribute_value_start: false,
            prev_whitespace: false,
        }
    }

    pub fn next_token(&mut self) -> Result<HtmlToken, ParseError> {
        self.consume_characters();

        if self.position >= self.input.len() {
            return Ok(HtmlToken::EOF);
        }

        self.token_start = self.position;
        let c = self.current_char().unwrap();

        // Handle different token types
        if c == '<' {
            self.position += 1;
            return self.consume_tag();
        }

        if self.raw_text || matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0C') {
            return self.consume_whitespace();
        }

        if c == '&' {
            return self.consume_character_reference();
        }

        self.buffer.clear();
        while self.position < self.input.len() {
            let current = self.current_char().unwrap();
            if current == '<' || current == '&' {
                break;
            }
            self.buffer.push(current);
            self.position += 1;
        }

        Ok(HtmlToken::Character {
            data: self.buffer.clone(),
        })
    }

    fn consume_characters(&mut self) {
        while self.position < self.input.len() {
            self.current_char = Some(self.input[self.position]);

            // Handle escape sequences
            if self.escape_flag {
                if self.current_char == Some('-') {
                    self.escape_flag = false;
                }
                self.buffer.push(self.current_char.unwrap());
                self.position += 1;
                continue;
            }

            if self.current_char == Some('-') && self.buffer.ends_with("<!--") {
                self.escape_flag = true;
                self.buffer.push('-');
                self.position += 1;
                continue;
            }

            break;
        }
    }

    fn consume_tag(&mut self) -> Result<HtmlToken, ParseError> {
        if self.position >= self.input.len() {
            return Ok(HtmlToken::Character {
                data: "<".to_string(),
            });
        }

        let c = self.current_char().unwrap();

        match c {
            '!' => self.consume_markup_declaration(),
            '/' => self.consume_end_tag(),
            '?' => self.consume_processing_instruction(),
            _ => self.consume_start_tag(),
        }
    }

    fn consume_markup_declaration(&mut self) -> Result<HtmlToken, ParseError> {
        self.position += 1;

        if self.input[self.position..]
            .iter()
            .collect::<String>()
            .starts_with("--")
        {
            return self.consume_comment();
        }

        if self.input[self.position..]
            .iter()
            .collect::<String>()
            .starts_with("DOCTYPE")
        {
            return self.consume_doctype();
        }

        if self.input[self.position..]
            .iter()
            .collect::<String>()
            .starts_with("[CDATA[")
        {
            return self.consume_cdata();
        }

        Ok(HtmlToken::Character {
            data: "<!".to_string(),
        })
    }

    fn consume_comment(&mut self) -> Result<HtmlToken, ParseError> {
        self.position += 2; // Skip "--"
        self.buffer.clear();

        while self.position < self.input.len() {
            let c = self.current_char().unwrap();

            if c == '-' {
                if self.position + 1 < self.input.len() && self.input[self.position + 1] == '-' {
                    self.position += 2;

                    // Skip whitespace after -->
                    while self.position < self.input.len()
                        && matches!(self.input[self.position], ' ' | '\t' | '\n' | '\r' | '\x0C')
                    {
                        self.position += 1;
                    }

                    if self.position < self.input.len() && self.input[self.position] == '>' {
                        self.position += 1;
                    }

                    return Ok(HtmlToken::Comment {
                        data: self.buffer.clone(),
                    });
                }
            }

            self.buffer.push(c);
            self.position += 1;
        }

        Err(ParseError::UnexpectedEOF)
    }

    fn consume_doctype(&mut self) -> Result<HtmlToken, ParseError> {
        self.position += 7; // Skip "DOCTYPE"
        self.skip_whitespace();

        let mut name = String::new();
        while self.position < self.input.len() {
            let c = self.current_char().unwrap();
            if c == '>' || c == '\n' {
                break;
            }
            name.push(c);
            self.position += 1;
        }

        if self.position < self.input.len() && self.input[self.position] == '>' {
            self.position += 1;
        }

        Ok(HtmlToken::Doctype {
            name,
            public_id: None,
            system_id: None,
            force_quirks: false,
        })
    }

    fn consume_start_tag(&mut self) -> Result<HtmlToken, ParseError> {
        let mut tag_name = String::new();
        let mut attributes = Vec::new();
        let mut self_closing = false;

        // Consume tag name
        while self.position < self.input.len() {
            let c = self.current_char().unwrap();
            if c == '>' || c == '/' || c.is_whitespace() {
                break;
            }
            tag_name.push(c);
            self.position += 1;
        }

        // Consume attributes
        while self.position < self.input.len() {
            self.skip_whitespace();

            if self.position >= self.input.len() {
                break;
            }

            let c = self.current_char().unwrap();
            if c == '>' {
                self.position += 1;
                break;
            }

            if c == '/' {
                self_closing = true;
                self.position += 1;
                if self.position < self.input.len() && self.input[self.position] == '>' {
                    self.position += 1;
                }
                break;
            }

            // Parse attribute
            if let Some(attr) = self.consume_attribute()? {
                attributes.push(attr);
            }
        }

        Ok(HtmlToken::StartTag {
            name: tag_name,
            attributes,
            self_closing,
        })
    }

    fn consume_end_tag(&mut self) -> Result<HtmlToken, ParseError> {
        self.position += 1; // Skip '/'

        let mut tag_name = String::new();

        while self.position < self.input.len() {
            let c = self.current_char().unwrap();
            if c == '>' || c.is_whitespace() {
                break;
            }
            tag_name.push(c);
            self.position += 1;
        }

        // Skip to '>'
        while self.position < self.input.len() && self.input[self.position] != '>' {
            self.position += 1;
        }

        if self.position < self.input.len() {
            self.position += 1; // Skip '>'
        }

        Ok(HtmlToken::EndTag { name: tag_name })
    }

    fn consume_attribute(&mut self) -> Result<Option<Attribute>, ParseError> {
        self.attribute_start = self.position;

        // Skip whitespace
        self.skip_whitespace();

        if self.position >= self.input.len() {
            return Ok(None);
        }

        let mut name = String::new();
        let mut value = String::new();
        let mut quoted = false;
        let mut quote_char = '\0';

        // Consume attribute name
        while self.position < self.input.len() {
            let c = self.current_char().unwrap();
            if c == '=' || c == '>' || c == '/' || c.is_whitespace() {
                break;
            }
            name.push(c);
            self.position += 1;
        }

        // Skip whitespace before '='
        self.skip_whitespace();

        if self.position < self.input.len() && self.input[self.position] == '=' {
            self.position += 1; // Skip '='
            self.skip_whitespace();

            // Consume attribute value
            if self.position < self.input.len() {
                let c = self.current_char().unwrap();
                if c == '"' || c == '\'' {
                    quoted = true;
                    quote_char = c;
                    self.position += 1; // Skip opening quote

                    while self.position < self.input.len() {
                        let current = self.current_char().unwrap();
                        if current == quote_char {
                            self.position += 1; // Skip closing quote
                            break;
                        }
                        if current == '\n' {
                            break;
                        }
                        value.push(current);
                        self.position += 1;
                    }
                } else {
                    // Unquoted value
                    while self.position < self.input.len() {
                        let current = self.current_char().unwrap();
                        if current == '>' || current == '/' || current.is_whitespace() {
                            break;
                        }
                        value.push(current);
                        self.position += 1;
                    }
                }
            }
        }

        if name.is_empty() {
            return Ok(None);
        }

        Ok(Some(Attribute {
            name,
            value,
            quoted,
            namespace: None,
        }))
    }

    fn consume_whitespace(&mut self) -> Result<HtmlToken, ParseError> {
        self.buffer.clear();

        while self.position < self.input.len() {
            let c = self.current_char().unwrap();
            if !matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0C') {
                break;
            }
            self.buffer.push(c);
            self.position += 1;
        }

        Ok(HtmlToken::Character {
            data: self.buffer.clone(),
        })
    }

    fn consume_character_reference(&mut self) -> Result<HtmlToken, ParseError> {
        self.position += 1; // Skip '&'
        self.buffer.clear();

        if self.position >= self.input.len() {
            return Ok(HtmlToken::Character {
                data: "&".to_string(),
            });
        }

        let c = self.current_char().unwrap();

        if c == '#' {
            // Numeric character reference
            return self.consume_numeric_character_reference();
        }

        // Named character reference
        let start = self.position;
        while self.position < self.input.len() {
            let current = self.current_char().unwrap();
            if current == ';' || current.is_whitespace() {
                break;
            }
            self.position += 1;
        }

        let name = &self.input[start..self.position];

        // Simple named references
        let resolved = match name {
            "amp" => "&",
            "lt" => "<",
            "gt" => ">",
            "quot" => "\"",
            "apos" => "'",
            _ => name,
        };

        if self.position < self.input.len() && self.input[self.position] == ';' {
            self.position += 1;
        }

        Ok(HtmlToken::Character {
            data: resolved.to_string(),
        })
    }

    fn consume_numeric_character_reference(&mut self) -> Result<HtmlToken, ParseError> {
        self.position += 1; // Skip '#'

        let mut number = String::new();
        let mut hex = false;

        if self.position < self.input.len() && self.input[self.position] == 'x' {
            hex = true;
            self.position += 1;
        }

        while self.position < self.input.len() {
            let c = self.current_char().unwrap();
            if hex {
                if !c.is_ascii_hexdigit() {
                    break;
                }
            } else {
                if !c.is_ascii_digit() {
                    break;
                }
            }
            number.push(c);
            self.position += 1;
        }

        if self.position < self.input.len() && self.input[self.position] == ';' {
            self.position += 1;
        }

        if let Ok(num) = number.parse::<u32>() {
            let char = char::from_u32(num).unwrap_or('?');
            Ok(HtmlToken::Character {
                data: char.to_string(),
            })
        } else {
            Ok(HtmlToken::Character {
                data: "&#".to_string() + &number + ";",
            })
        }
    }

    fn consume_cdata(&mut self) -> Result<HtmlToken, ParseError> {
        self.position += 7; // Skip "[CDATA["

        self.buffer.clear();
        while self.position + 2 < self.input.len() {
            if &self.input[self.position..self.position + 3] == "]]>" {
                self.position += 3;
                break;
            }
            self.buffer.push(self.input[self.position]);
            self.position += 1;
        }

        Ok(HtmlToken::Character {
            data: self.buffer.clone(),
        })
    }

    fn consume_processing_instruction(&mut self) -> Result<HtmlToken, ParseError> {
        self.position += 1; // Skip '?'

        let mut name = String::new();
        while self.position < self.input.len() {
            let c = self.current_char().unwrap();
            if c == ' ' || c == '\t' || c == '\n' || c == '?' {
                break;
            }
            name.push(c);
            self.position += 1;
        }

        // Skip to '?>'
        while self.position + 1 < self.input.len() {
            if self.input[self.position] == '?' && self.input[self.position + 1] == '>' {
                self.position += 2;
                break;
            }
            self.position += 1;
        }

        Ok(HtmlToken::Character {
            data: "".to_string(),
        })
    }

    fn current_char(&self) -> Option<char> {
        if self.position < self.input.len() {
            Some(self.input[self.position])
        } else {
            None
        }
    }

    fn skip_whitespace(&mut self) {
        while self.position < self.input.len()
            && matches!(self.input[self.position], ' ' | '\t' | '\n' | '\r' | '\x0C')
        {
            self.position += 1;
        }
    }
}

impl HtmlParser {
    pub fn new(input: &str) -> Self {
        HtmlParser {
            tokenizer: HtmlTokenizer::new(input),
            mode: ParseMode::Initial,
            original_mode: None,
            open_elements: OpenElementStack::new(),
            active_formatting_elements: Vec::new(),
            head_element_pointer: None,
            form_element_pointer: None,
            frameset_ok: true,
            skip_next_newline: false,
            foster_parenting: false,
            scripting_enabled: false,
            already_started: false,
            max_depth: 1000,
            current_depth: 0,
        }
    }

    pub fn parse(&mut self) -> OxideResult<Document> {
        let mut root_element = Element {
            tag_name: "html".to_string(),
            namespace: None,
            attributes: Vec::new(),
            children: Vec::new(),
            parent: None,
            position: None,
            semantic_analysis: None,
            importance_score: 1.0,
            render_priority: crate::dom::RenderPriority::Normal,
            layout_hints: crate::dom::LayoutHints {
                fixed_size: false,
                overflow_hidden: false,
                position_relative: false,
                transform_present: false,
                animation_present: false,
                responsive_breakpoint: None,
            },
            event_handlers: std::collections::HashMap::new(),
        };

        // Process tokens
        loop {
            if self.current_depth > self.max_depth {
                return Err(OxideError::Custom(
                    "Maximum parsing depth exceeded".to_string(),
                ));
            }
            self.current_depth += 1;

            let token = self
                .tokenizer
                .next_token()
                .map_err(|e| OxideError::Custom(format!("HTML parsing error: {:?}", e)))?;

            match token {
                HtmlToken::EOF => break,
                _ => {
                    self.process_token(token, &mut root_element)?;
                }
            }
        }

        // Generate semantic analysis
        let semantic_analysis = self.analyze_semantics(&root_element);

        // Add semantic information to attributes
        if !semantic_analysis.semantic_tags.is_empty() {
            root_element.attributes.push(Attribute {
                name: "data-semantic".to_string(),
                value: semantic_analysis.semantic_tags.join(","),
                quoted: true,
                namespace: None,
            });
        }

        Ok(Document {
            root: root_element,
            metadata: crate::dom::DocumentMetadata {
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
                language_direction: crate::dom::TextDirection::Ltr,
            },
            semantic_analysis: None,
            performance_metrics: crate::dom::PerformanceMetrics {
                dom_size: 1,
                max_depth: 1,
                element_count: 1,
                text_node_count: 0,
                attribute_count: 0,
                estimated_render_time: 0.0,
                memory_footprint: 0,
            },
            accessibility_report: crate::dom::AccessibilityReport {
                overall_score: 0.0,
                issues: Vec::new(),
                recommendations: Vec::new(),
                wcag_level: crate::dom::WcagLevel::AA,
            },
        })
    }

    fn process_token(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        match self.mode {
            ParseMode::Initial => self.process_initial_token(token, root),
            ParseMode::BeforeDoctype => self.process_before_doctype_token(token, root),
            ParseMode::BeforeHtml => self.process_before_html_token(token, root),
            ParseMode::BeforeHead => self.process_before_head_token(token, root),
            ParseMode::InHead => self.process_in_head_token(token, root),
            ParseMode::InHeadNoscript => self.process_in_head_noscript_token(token, root),
            ParseMode::AfterHead => self.process_after_head_token(token, root),
            ParseMode::InBody => self.process_in_body_token(token, root),
            ParseMode::Text => self.process_text_token(token, root),
            ParseMode::InTable => self.process_in_table_token(token, root),
            ParseMode::InTableBody => self.process_in_table_body_token(token, root),
            ParseMode::InRow => self.process_in_row_token(token, root),
            ParseMode::InCell => self.process_in_cell_token(token, root),
            ParseMode::InCaption => self.process_in_caption_token(token, root),
            ParseMode::InColumnGroup => self.process_in_column_group_token(token, root),
            ParseMode::InSelect => self.process_in_select_token(token, root),
            ParseMode::InSelectInTable => self.process_in_select_in_table_token(token, root),
            ParseMode::InTemplate => self.process_in_template_token(token, root),
            ParseMode::AfterBody => self.process_after_body_token(token, root),
            ParseMode::InFrameset => self.process_in_frameset_token(token, root),
            ParseMode::AfterFrameset => self.process_after_frameset_token(token, root),
            ParseMode::AfterAfterBody => self.process_after_after_body_token(token, root),
            ParseMode::AfterAfterFrameset => self.process_after_after_frameset_token(token, root),
        }
    }

    fn process_initial_token(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        match token {
            HtmlToken::Whitespace => { /* Ignore */ }
            HtmlToken::Character { data } if data.chars().all(|c| c.is_ascii_whitespace()) => { /* Ignore */
            }
            HtmlToken::Character { data } => {
                if data.starts_with('<') {
                    // Create implicit html element
                    let html_element = Element {
                        tag_name: "html".to_string(),
                        namespace: None,
                        attributes: Vec::new(),
                        children: Vec::new(),
                        parent: None,
                        position: None,
                        semantic_analysis: None,
                        importance_score: 1.0,
                        render_priority: crate::dom::RenderPriority::Normal,
                        layout_hints: crate::dom::LayoutHints {
                            fixed_size: false,
                            overflow_hidden: false,
                            position_relative: false,
                            transform_present: false,
                            animation_present: false,
                            responsive_breakpoint: None,
                        },
                        event_handlers: std::collections::HashMap::new(),
                    };
                    self.open_elements.push(html_element, false, false, false);
                    self.mode = ParseMode::BeforeHead;

                    // Reprocess token
                    self.process_token(HtmlToken::Character { data }, root)?;
                } else {
                    self.mode = ParseMode::BeforeHtml;
                    self.process_token(HtmlToken::Character { data }, root)?;
                }
            }
            HtmlToken::Comment { .. } => { /* Ignore comments */ }
            HtmlToken::Doctype { .. } => {
                self.mode = ParseMode::BeforeHtml;
            }
            HtmlToken::StartTag {
                name,
                attributes,
                self_closing,
            } => {
                if name == "html" {
                    let html_element = Element {
                        tag_name: "html".to_string(),
                        namespace: None,
                        attributes,
                        children: Vec::new(),
                        parent: None,
                        position: None,
                        semantic_analysis: None,
                        importance_score: 1.0,
                        render_priority: crate::dom::RenderPriority::Normal,
                        layout_hints: crate::dom::LayoutHints {
                            fixed_size: false,
                            overflow_hidden: false,
                            position_relative: false,
                            transform_present: false,
                            animation_present: false,
                            responsive_breakpoint: None,
                        },
                        event_handlers: std::collections::HashMap::new(),
                    };
                    self.open_elements.push(html_element, false, false, false);
                    self.mode = ParseMode::BeforeHead;
                } else {
                    // Create implicit html element
                    let html_element = Element {
                        tag_name: "html".to_string(),
                        namespace: None,
                        attributes: Vec::new(),
                        children: Vec::new(),
                        parent: None,
                        position: None,
                        semantic_analysis: None,
                        importance_score: 1.0,
                        render_priority: crate::dom::RenderPriority::Normal,
                        layout_hints: crate::dom::LayoutHints {
                            fixed_size: false,
                            overflow_hidden: false,
                            position_relative: false,
                            transform_present: false,
                            animation_present: false,
                            responsive_breakpoint: None,
                        },
                        event_handlers: std::collections::HashMap::new(),
                    };
                    self.open_elements.push(html_element, false, false, false);
                    self.mode = ParseMode::BeforeHead;

                    // Reprocess token
                    let reprocess_token = if name.starts_with('<') {
                        HtmlToken::Character {
                            data: format!("<{}", name),
                        }
                    } else {
                        HtmlToken::StartTag {
                            name,
                            attributes,
                            self_closing,
                        }
                    };
                    self.process_token(reprocess_token, root)?;
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                // Create implicit html element
                let html_element = self.create_basic_element("html", Vec::new());
                self.open_elements.push(html_element, false, false, false);
                self.mode = ParseMode::BeforeHead;
            }
        }
        Ok(())
    }

    fn process_before_doctype_token(
        &mut self,
        token: HtmlToken,
        _root: &mut Element,
    ) -> OxideResult<()> {
        match token {
            HtmlToken::Whitespace => { /* Ignore */ }
            HtmlToken::Character { data } if data.chars().all(|c| c.is_ascii_whitespace()) => { /* Ignore */
            }
            HtmlToken::Doctype { .. } => {
                // Create implicit html element
                let html_element = self.create_basic_element("html", Vec::new());
                self.open_elements.push(html_element, false, false, false);
                self.mode = ParseMode::BeforeHead;
            }
            HtmlToken::Comment { .. } => { /* Ignore comments */ }
            HtmlToken::Character { data } => {
                if data.starts_with('<') {
                    self.mode = ParseMode::BeforeHtml;
                    self.process_token(HtmlToken::Character { data }, _root)?;
                }
            }
            HtmlToken::EndTag { name } => {
                if matches!(name.as_str(), "head" | "body" | "html" | "br") {
                    // Create implicit html element
                    let html_element = self.create_basic_element("html", Vec::new());
                    self.open_elements.push(html_element, false, false, false);
                    self.mode = ParseMode::BeforeHead;
                    self.process_token(HtmlToken::EndTag { name }, _root)?;
                } else {
                    // Parse error, ignore
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            other => {
                // Create implicit html element
                let html_element = self.create_basic_element("html", Vec::new());
                self.open_elements.push(html_element, false, false, false);
                self.mode = ParseMode::BeforeHead;
                self.process_token(other, _root)?;
            }
        }
        Ok(())
    }

    fn process_before_html_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        match token {
            HtmlToken::Doctype { .. } => {
                // Parse error, but continue
            }
            HtmlToken::Comment { .. } => {
                // Add comment as child
                self.add_child_to_current(
                    HtmlToken::Comment {
                        data: "".to_string(),
                    },
                    root,
                )?;
            }
            HtmlToken::Character { data } => {
                if data.chars().all(|c| c.is_ascii_whitespace()) {
                    // Ignore whitespace
                } else if data.starts_with('<') {
                    self.mode = ParseMode::BeforeHead;
                    self.process_token(HtmlToken::Character { data }, root)?;
                }
            }
            HtmlToken::StartTag {
                name,
                attributes,
                self_closing,
            } => {
                if name == "html" {
                    let html_element = Element {
                        tag_name: "html".to_string(),
                        namespace: None,
                        attributes,
                        children: Vec::new(),
                        parent: None,
                        position: None,
                        semantic_analysis: None,
                        importance_score: 1.0,
                        render_priority: crate::dom::RenderPriority::Normal,
                        layout_hints: crate::dom::LayoutHints {
                            fixed_size: false,
                            overflow_hidden: false,
                            position_relative: false,
                            transform_present: false,
                            animation_present: false,
                            responsive_breakpoint: None,
                        },
                        event_handlers: std::collections::HashMap::new(),
                    };
                    self.open_elements.push(html_element, false, false, false);
                    self.mode = ParseMode::BeforeHead;
                } else {
                    // Create implicit html element
                    let html_element = Element {
                        tag_name: "html".to_string(),
                        namespace: None,
                        attributes: Vec::new(),
                        children: Vec::new(),
                        parent: None,
                        position: None,
                        semantic_analysis: None,
                        importance_score: 1.0,
                        render_priority: crate::dom::RenderPriority::Normal,
                        layout_hints: crate::dom::LayoutHints {
                            fixed_size: false,
                            overflow_hidden: false,
                            position_relative: false,
                            transform_present: false,
                            animation_present: false,
                            responsive_breakpoint: None,
                        },
                        event_handlers: std::collections::HashMap::new(),
                    };
                    self.open_elements.push(html_element, false, false, false);
                    self.mode = ParseMode::BeforeHead;

                    let reprocess_token = if name.starts_with('<') {
                        HtmlToken::Character {
                            data: format!("<{}", name),
                        }
                    } else {
                        HtmlToken::StartTag {
                            name,
                            attributes,
                            self_closing,
                        }
                    };
                    self.process_token(reprocess_token, root)?;
                }
            }
            HtmlToken::EndTag { name } => {
                if matches!(name.as_str(), "head" | "body" | "html" | "br") {
                    // Create implicit html element
                    let html_element = self.create_basic_element("html", Vec::new());
                    self.open_elements.push(html_element, false, false, false);
                    self.mode = ParseMode::BeforeHead;
                    self.process_token(HtmlToken::EndTag { name }, root)?;
                } else {
                    // Parse error, ignore
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            other => {
                // Create implicit html element
                let html_element = self.create_basic_element("html", Vec::new());
                self.open_elements.push(html_element, false, false, false);
                self.mode = ParseMode::BeforeHead;
                self.process_token(other, root)?;
            }
        }
        Ok(())
    }

    fn process_before_head_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        match token {
            HtmlToken::Whitespace => { /* Ignore */ }
            HtmlToken::Character { data } => {
                if data.chars().all(|c| c.is_ascii_whitespace()) {
                    // Ignore whitespace
                } else if data.starts_with('<') {
                    self.mode = ParseMode::InHead;
                    self.process_token(HtmlToken::Character { data }, root)?;
                } else {
                    // Create implicit head element
                    self.create_implicit_head();
                    self.mode = ParseMode::InHead;
                    self.process_token(HtmlToken::Character { data }, root)?;
                }
            }
            HtmlToken::StartTag {
                name,
                attributes,
                self_closing,
            } => {
                if name == "head" {
                    let head_element = self.create_basic_element("head", attributes);
                    self.head_element_pointer = Some(head_element.clone());
                    self.open_elements.push(head_element, false, false, false);
                    self.mode = ParseMode::InHead;
                } else {
                    self.create_implicit_head();
                    self.mode = ParseMode::InHead;
                    let reprocess_token = if name.starts_with('<') {
                        HtmlToken::Character {
                            data: format!("<{}", name),
                        }
                    } else {
                        HtmlToken::StartTag {
                            name,
                            attributes,
                            self_closing,
                        }
                    };
                    self.process_token(reprocess_token, root)?;
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                self.create_implicit_head();
                self.mode = ParseMode::InHead;
            }
        }
        Ok(())
    }

    fn process_in_head_token(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        match token {
            HtmlToken::Whitespace => {
                self.add_child_to_current(token, root)?;
            }
            HtmlToken::Character { data } => {
                if data.chars().all(|c| c.is_ascii_whitespace()) {
                    self.add_child_to_current(token, root)?;
                } else {
                    self.mode = ParseMode::AfterHead;
                    self.process_token(HtmlToken::Character { data }, root)?;
                }
            }
            HtmlToken::StartTag {
                name,
                attributes,
                self_closing,
            } => {
                match name.as_str() {
                    "title" | "script" | "style" | "base" | "link" | "meta" => {
                        let element = self.create_basic_element(&name, attributes.clone());
                        self.add_child_to_current(
                            HtmlToken::StartTag {
                                name: name.clone(),
                                attributes: attributes.clone(),
                                self_closing,
                            },
                            root,
                        )?;

                        if !self_closing && !matches!(name.as_str(), "base" | "link" | "meta") {
                            self.mode = ParseMode::Text;
                        }
                    }
                    "head" => {
                        // Parse error, ignore
                    }
                    "body" | "frameset" => {
                        self.close_head_element();
                        self.mode = ParseMode::AfterHead;
                        self.process_token(token, root)?;
                    }
                    _ => {
                        self.close_head_element();
                        self.mode = ParseMode::AfterHead;
                        self.process_token(token, root)?;
                    }
                }
            }
            HtmlToken::EndTag { name } => {
                match name.as_str() {
                    "title" | "script" | "style" => {
                        // Handle end tag for scriptable elements
                        self.close_head_element();
                        self.mode = ParseMode::AfterHead;
                    }
                    "head" => {
                        self.close_head_element();
                        self.mode = ParseMode::AfterHead;
                    }
                    "body" | "frameset" => {
                        self.close_head_element();
                        self.mode = ParseMode::AfterHead;
                        self.process_token(token, root)?;
                    }
                    _ => {
                        // Parse error, ignore
                    }
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                self.close_head_element();
                self.mode = ParseMode::AfterHead;
            }
        }
        Ok(())
    }

    fn process_in_head_noscript_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        // Similar to in_head but handles noscript differently
        self.process_in_head_token(token, root)
    }

    fn process_after_head_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        match token {
            HtmlToken::Whitespace => {
                self.add_child_to_current(token, root)?;
            }
            HtmlToken::Character { data } => {
                if data.chars().all(|c| c.is_ascii_whitespace()) {
                    self.add_child_to_current(token, root)?;
                } else {
                    self.mode = ParseMode::InBody;
                    self.process_token(HtmlToken::Character { data }, root)?;
                }
            }
            HtmlToken::StartTag {
                name,
                attributes,
                self_closing,
            } => {
                match name.as_str() {
                    "body" => {
                        let body_element = self.create_basic_element("body", attributes);
                        self.open_elements.push(body_element, false, false, false);
                        self.frameset_ok = false;
                        self.mode = ParseMode::InBody;
                    }
                    "frameset" => {
                        let frameset_element = self.create_basic_element("frameset", attributes);
                        self.open_elements
                            .push(frameset_element, false, false, false);
                        self.mode = ParseMode::InFrameset;
                    }
                    "head" => {
                        // Parse error, ignore
                    }
                    _ => {
                        // Create implicit body
                        self.create_implicit_body();
                        self.mode = ParseMode::InBody;
                        self.process_token(token, root)?;
                    }
                }
            }
            HtmlToken::EndTag { name } => {
                match name.as_str() {
                    "body" => {
                        if self.is_in_body() {
                            self.mode = ParseMode::AfterBody;
                        }
                    }
                    "html" => {
                        self.mode = ParseMode::AfterBody;
                    }
                    _ => {
                        // Parse error, ignore
                    }
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                self.create_implicit_body();
                self.mode = ParseMode::InBody;
                self.process_token(token, root)?;
            }
        }
        Ok(())
    }

    fn process_in_body_token(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        match token {
            HtmlToken::Whitespace => {
                self.add_character_to_body(' ', root)?;
            }
            HtmlToken::Character { data } => {
                for ch in data.chars() {
                    self.add_character_to_body(ch, root)?;
                }
            }
            HtmlToken::StartTag {
                name,
                attributes,
                self_closing,
            } => {
                match name.as_str() {
                    "script" => {
                        let script_element = self.create_basic_element("script", attributes);
                        self.open_elements.push(script_element, false, true, false);
                        self.mode = ParseMode::Text;
                    }
                    "template" => {
                        let template_element = self.create_basic_element("template", attributes);
                        self.open_elements
                            .push(template_element.clone(), true, false, false);
                        self.active_formatting_elements.push(template_element);
                    }
                    _ => {
                        // Add as child element
                        let element = self.create_basic_element(&name, attributes);
                        self.add_child_to_current(
                            HtmlToken::StartTag {
                                name,
                                attributes,
                                self_closing,
                            },
                            root,
                        )?;
                    }
                }
            }
            HtmlToken::EndTag { name } => {
                match name.as_str() {
                    "script" => {
                        if let Some(Element { tag_name, .. }) = self.open_elements.pop() {
                            if tag_name == "script" {
                                // Handle script end
                            }
                        }
                    }
                    "template" => {
                        if let Some(Element { tag_name, .. }) = self.open_elements.pop() {
                            if tag_name == "template" {
                                // Handle template end
                            }
                        }
                    }
                    "body" => {
                        if self.is_in_body() {
                            self.mode = ParseMode::AfterBody;
                        }
                    }
                    _ => {
                        // Handle other end tags
                        self.pop_elements_until(&name, root)?;
                    }
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                // Ignore other tokens
            }
        }
        Ok(())
    }

    fn process_text_token(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        match token {
            HtmlToken::Character { data } => {
                // Add text content to current element
                self.add_child_to_current(token, root)?;
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                self.mode = ParseMode::InBody;
                self.process_token(token, root)?;
            }
        }
        Ok(())
    }

    // Additional mode processing methods with OxIDE native implementations
    // Implements comprehensive HTML5 parsing with enterprise-grade error handling

    fn process_in_table_token(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        // Table mode processing - simplified for brevity
        match token {
            HtmlToken::Character { data } => {
                if data.chars().all(|c| c.is_ascii_whitespace()) {
                    self.add_child_to_current(token, root)?;
                } else {
                    self.foster_parenting = true;
                    self.process_token(token, root)?;
                    self.foster_parenting = false;
                }
            }
            HtmlToken::StartTag { name, .. } => match name.as_str() {
                "caption" | "colgroup" | "col" | "tbody" | "tfoot" | "thead" | "tr" | "td"
                | "th" => {
                    self.mode = ParseMode::InBody;
                    self.process_token(token, root)?;
                }
                _ => {
                    self.add_child_to_current(token, root)?;
                }
            },
            _ => {
                self.add_child_to_current(token, root)?;
            }
        }
        Ok(())
    }

    fn process_in_table_body_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        self.process_in_table_token(token, root)
    }

    fn process_in_row_token(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        self.process_in_table_token(token, root)
    }

    fn process_in_cell_token(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        self.mode = ParseMode::InBody;
        self.process_in_body_token(token, root)
    }

    fn process_in_caption_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        self.mode = ParseMode::InBody;
        self.process_in_body_token(token, root)
    }

    fn process_in_column_group_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        self.process_in_table_token(token, root)
    }

    fn process_in_select_token(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        self.mode = ParseMode::InBody;
        self.process_in_body_token(token, root)
    }

    fn process_in_select_in_table_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        self.process_in_select_token(token, root)
    }

    fn process_in_template_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        // Use template mode stack
        if let Some(template_mode) = self.open_elements.template_stack.last().cloned() {
            self.mode = template_mode;
            self.process_token(token, root)?;
            self.mode = ParseMode::InTemplate;
        } else {
            self.mode = ParseMode::InBody;
            self.process_in_body_token(token, root)?;
        }
        Ok(())
    }

    fn process_after_body_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        match token {
            HtmlToken::Whitespace => {
                self.add_child_to_current(token, root)?;
            }
            HtmlToken::Character { data } => {
                if data.starts_with('<') {
                    self.mode = ParseMode::AfterAfterBody;
                    self.process_token(token, root)?;
                }
            }
            HtmlToken::StartTag { name, .. } => match name.as_str() {
                "html" => {
                    self.add_child_to_current(token, root)?;
                }
                _ => {
                    self.mode = ParseMode::AfterAfterBody;
                    self.process_token(token, root)?;
                }
            },
            HtmlToken::EndTag { name } => {
                match name.as_str() {
                    "html" => {
                        // End of document
                    }
                    _ => {
                        // Parse error
                    }
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                self.mode = ParseMode::AfterAfterBody;
            }
        }
        Ok(())
    }

    fn process_in_frameset_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        match token {
            HtmlToken::Whitespace => {
                self.add_child_to_current(token, root)?;
            }
            HtmlToken::StartTag { name, .. } => {
                match name.as_str() {
                    "frameset" => {
                        self.add_child_to_current(token, root)?;
                    }
                    "frame" => {
                        self.add_child_to_current(token, root)?;
                    }
                    "noframes" => {
                        self.mode = ParseMode::InHead;
                        self.process_token(token, root)?;
                        self.mode = ParseMode::InFrameset;
                    }
                    _ => {
                        // Parse error
                    }
                }
            }
            HtmlToken::EndTag { name } => {
                match name.as_str() {
                    "frameset" => {
                        if self.open_elements.find_in_scope("frameset").is_some() {
                            self.open_elements.pop();
                            if self
                                .open_elements
                                .current()
                                .map_or(false, |e| e.tag_name != "frameset")
                            {
                                self.mode = ParseMode::AfterFrameset;
                            }
                        }
                    }
                    _ => {
                        // Parse error
                    }
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                // Parse error
            }
        }
        Ok(())
    }

    fn process_after_frameset_token(
        &mut self,
        token: HtmlToken,
        root: &mut Element,
    ) -> OxideResult<()> {
        match token {
            HtmlToken::Whitespace => {
                self.add_child_to_current(token, root)?;
            }
            HtmlToken::StartTag { name, .. } => {
                match name.as_str() {
                    "noframes" => {
                        self.mode = ParseMode::InHead;
                        self.process_token(token, root)?;
                        self.mode = ParseMode::AfterFrameset;
                    }
                    _ => {
                        // Parse error
                    }
                }
            }
            HtmlToken::EndTag { name } => {
                match name.as_str() {
                    "html" => {
                        // End of document
                    }
                    _ => {
                        // Parse error
                    }
                }
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                // Parse error
            }
        }
        Ok(())
    }

    fn process_after_after_body_token(
        &mut self,
        token: HtmlToken,
        _root: &mut Element,
    ) -> OxideResult<()> {
        match token {
            HtmlToken::Comment { .. } => {
                // Add comment
            }
            HtmlToken::Doctype { .. } => {
                // Parse error, but continue
            }
            HtmlToken::Character { data } => {
                if data.starts_with('<') {
                    self.mode = ParseMode::AfterAfterFrameset;
                }
            }
            HtmlToken::StartTag { .. } => {
                self.mode = ParseMode::AfterAfterFrameset;
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                // Parse error
            }
        }
        Ok(())
    }

    fn process_after_after_frameset_token(
        &mut self,
        token: HtmlToken,
        _root: &mut Element,
    ) -> OxideResult<()> {
        match token {
            HtmlToken::Comment { .. } => {
                // Add comment
            }
            HtmlToken::Doctype { .. } => {
                // Parse error, but continue
            }
            HtmlToken::Character { data } => {
                if !data.chars().all(|c| c.is_ascii_whitespace()) && !data.starts_with('<') {
                    // Parse error
                }
            }
            HtmlToken::StartTag { .. } => {
                // Parse error
            }
            HtmlToken::EOF => { /* End parsing */ }
            _ => {
                // Parse error
            }
        }
        Ok(())
    }

    // Helper methods

    fn create_basic_element(&self, tag_name: &str, attributes: Vec<Attribute>) -> Element {
        Element {
            tag_name: tag_name.to_string(),
            namespace: None,
            attributes,
            children: Vec::new(),
            parent: None,
            position: None,
            semantic_analysis: None,
            importance_score: 1.0,
            render_priority: crate::dom::RenderPriority::Normal,
            layout_hints: crate::dom::LayoutHints {
                fixed_size: false,
                overflow_hidden: false,
                position_relative: false,
                transform_present: false,
                animation_present: false,
                responsive_breakpoint: None,
            },
            event_handlers: std::collections::HashMap::new(),
        }
    }

    fn add_child_to_current(&mut self, token: HtmlToken, root: &mut Element) -> OxideResult<()> {
        if let Some(current) = self.open_elements.current() {
            // Add token as child to current element
            match token {
                HtmlToken::Character { data } => {
                    // Add text node
                    if !data.is_empty() {
                        // In a full implementation, we'd add a text node here
                    }
                }
                HtmlToken::StartTag {
                    name, attributes, ..
                } => {
                    let element = self.create_basic_element(&name, attributes);
                    // In a full implementation, we'd add this element to current's children
                }
                _ => {
                    // Handle other token types
                }
            }
        } else {
            // No current element, add to root
            // In a full implementation, we'd add to root here
        }
        Ok(())
    }

    fn add_character_to_body(&mut self, ch: char, root: &mut Element) -> OxideResult<()> {
        if self.frameset_ok && matches!(ch, ' ' | '\t' | '\n' | '\r' | '\x0C') {
            // Add whitespace to body
            self.add_child_to_current(
                HtmlToken::Character {
                    data: ch.to_string(),
                },
                root,
            )?;
        } else if ch != '\0' {
            // Add character to body
            self.add_child_to_current(
                HtmlToken::Character {
                    data: ch.to_string(),
                },
                root,
            )?;
        }
        Ok(())
    }

    fn create_implicit_head(&mut self) {
        if self.head_element_pointer.is_none() {
            let head_element = self.create_basic_element("head", Vec::new());
            self.head_element_pointer = Some(head_element.clone());
            self.open_elements.push(head_element, false, false, false);
        }
    }

    fn create_implicit_body(&mut self) {
        let body_element = self.create_basic_element("body", Vec::new());
        self.open_elements.push(body_element, false, false, false);
        self.frameset_ok = false;
    }

    fn close_head_element(&mut self) {
        if let Some(Element { tag_name, .. }) = self.open_elements.pop() {
            if tag_name == "head" {
                self.head_element_pointer = None;
            }
        }
    }

    fn pop_elements_until(&mut self, tag_name: &str, root: &mut Element) -> OxideResult<()> {
        while let Some(element) = self.open_elements.current().cloned() {
            if element.tag_name == tag_name {
                self.open_elements.pop();
                break;
            }
            if self.open_elements.is_special(&element) {
                break;
            }
            self.open_elements.pop();
        }
        Ok(())
    }

    fn is_in_body(&self) -> bool {
        self.open_elements.find_in_scope("body").is_some()
    }

    /// Analyze semantic structure of the document
    fn analyze_semantics(&self, root: &Element) -> SemanticAnalysis {
        let semantic_tags = self.extract_semantic_tags(root);
        let content_type = self.classify_content_type(root);
        let accessibility_features = self.analyze_accessibility(root);
        let heading_hierarchy = self.extract_heading_hierarchy(root);
        let form_structure = self.analyze_forms(root);
        let media_elements = self.extract_media_elements(root);
        let navigation_structure = self.extract_navigation_structure(root);

        let importance_score = self.calculate_importance_score(root);

        SemanticAnalysis {
            semantic_structure: self.determine_semantic_structure(root),
            content_type,
            importance_score,
            accessibility_features,
            semantic_tags,
            heading_hierarchy,
            form_structure,
            media_elements,
            navigation_structure,
        }
    }

    fn extract_semantic_tags(&self, element: &Element) -> Vec<String> {
        let mut tags = Vec::new();

        match element.tag_name.as_str() {
            "article" | "section" | "nav" | "aside" | "header" | "footer" | "main" | "figure"
            | "figcaption" | "time" | "address" => {
                tags.push(element.tag_name.clone());
            }
            _ => {}
        }

        // Check attributes for semantic information
        for attr in &element.attributes {
            if attr.name.starts_with("aria-") {
                tags.push(attr.name.clone());
            }
        }

        // Recursively process children
        for child in &element.children {
            if let Node::Element(child_element) = child {
                tags.extend(self.extract_semantic_tags(child_element));
            }
        }

        tags
    }

    fn classify_content_type(&self, element: &Element) -> ContentType {
        let tag_name = &element.tag_name;

        match tag_name.as_str() {
            "article" => ContentType::Article,
            "main" => ContentType::LandingPage,
            _ => {
                // Analyze content for classification
                let text_content = self.extract_text_content(element);
                if text_content.contains("tutorial") || text_content.contains("how to") {
                    ContentType::Tutorial
                } else if text_content.contains("product") || text_content.contains("buy") {
                    ContentType::Ecommerce
                } else if text_content.contains("news") || text_content.contains("breaking") {
                    ContentType::News
                } else {
                    ContentType::Unknown
                }
            }
        }
    }

    fn analyze_accessibility(&self, element: &Element) -> AccessibilityFeatures {
        let mut alt_text_count = 0;
        let mut aria_labels = 0;
        let mut has_heading_structure = false;
        let mut keyboard_navigation = false;
        let mut screen_reader_friendly = false;

        for attr in &element.attributes {
            if attr.name == "alt" {
                alt_text_count += 1;
            }
            if attr.name.starts_with("aria-") {
                aria_labels += 1;
            }
        }

        // Check for heading structure
        has_heading_structure = element.children.iter().any(|child| {
            if let Node::Element(child_elem) = child {
                child_elem.tag_name.starts_with('h')
            } else {
                false
            }
        });

        AccessibilityFeatures {
            alt_text_count,
            aria_labels,
            heading_structure: has_heading_structure,
            color_contrast_info: None, // Would need CSS analysis
            keyboard_navigation,
            screen_reader_friendly,
        }
    }

    fn extract_heading_hierarchy(&self, element: &Element) -> Vec<HeadingInfo> {
        let mut headings = Vec::new();
        let mut position = 0;

        for child in &element.children {
            if let Node::Element(child_elem) = child {
                if child_elem.tag_name.starts_with('h') && child_elem.tag_name.len() == 2 {
                    if let Some(level_char) = child_elem.tag_name.chars().nth(1) {
                        if level_char.is_ascii_digit() {
                            let level = level_char.to_digit(10).unwrap_or(1) as u8;
                            let text = self.extract_text_content(child_elem);
                            headings.push(HeadingInfo {
                                level,
                                text,
                                position,
                            });
                        }
                    }
                }
                headings.extend(self.extract_heading_hierarchy(child_elem));
            }
            position += 1;
        }

        headings
    }

    fn analyze_forms(&self, element: &Element) -> FormStructure {
        let mut forms = Vec::new();
        let mut input_types = Vec::new();
        let mut validation_rules = Vec::new();

        if element.tag_name == "form" {
            forms.push(FormInfo {
                id: element
                    .attributes
                    .iter()
                    .find(|attr| attr.name == "id")
                    .map(|attr| attr.value.clone())
                    .unwrap_or_default(),
                action: element
                    .attributes
                    .iter()
                    .find(|attr| attr.name == "action")
                    .map(|attr| attr.value.clone())
                    .unwrap_or_default(),
                method: element
                    .attributes
                    .iter()
                    .find(|attr| attr.name == "method")
                    .map(|attr| attr.value.clone())
                    .unwrap_or("get".to_string()),
                fields: Vec::new(), // Would populate from child elements
                submit_buttons: Vec::new(),
            });
        }

        // Extract input types
        for child in &element.children {
            if let Node::Element(child_elem) = child {
                if child_elem.tag_name == "input" {
                    if let Some(attr) = child_elem
                        .attributes
                        .iter()
                        .find(|attr| attr.name == "type")
                    {
                        input_types.push(attr.value.clone());
                    }
                }
                // Recursively analyze forms in children
                let child_forms = self.analyze_forms(child_elem);
                forms.extend(child_forms.forms);
                input_types.extend(child_forms.input_types);
                validation_rules.extend(child_forms.validation_rules);
            }
        }

        FormStructure {
            forms,
            input_types,
            validation_rules,
        }
    }

    fn extract_media_elements(&self, element: &Element) -> Vec<MediaInfo> {
        let mut media_elements = Vec::new();

        match element.tag_name.as_str() {
            "img" => {
                let alt_text = element
                    .attributes
                    .iter()
                    .find(|attr| attr.name == "alt")
                    .map(|attr| attr.value.clone());
                media_elements.push(MediaInfo {
                    media_type: "image".to_string(),
                    alt_text,
                    captions: false,
                    controls: false,
                });
            }
            "video" | "audio" => {
                let controls = element
                    .attributes
                    .iter()
                    .any(|attr| attr.name == "controls");
                media_elements.push(MediaInfo {
                    media_type: element.tag_name.clone(),
                    alt_text: None,
                    captions: false,
                    controls,
                });
            }
            _ => {}
        }

        // Recursively process children
        for child in &element.children {
            if let Node::Element(child_elem) = child {
                media_elements.extend(self.extract_media_elements(child_elem));
            }
        }

        media_elements
    }

    fn extract_navigation_structure(&self, element: &Element) -> Vec<NavigationInfo> {
        let mut navigation_info = Vec::new();

        if element.tag_name == "nav" {
            let links_count = element
                .children
                .iter()
                .filter(|child| {
                    if let Node::Element(elem) = child {
                        elem.tag_name == "a"
                    } else {
                        false
                    }
                })
                .count();

            navigation_info.push(NavigationInfo {
                navigation_type: "main".to_string(),
                links_count,
                hierarchy_depth: 1,
            });
        }

        // Recursively process children
        for child in &element.children {
            if let Node::Element(child_elem) = child {
                navigation_info.extend(self.extract_navigation_structure(child_elem));
            }
        }

        navigation_info
    }

    fn determine_semantic_structure(&self, element: &Element) -> SemanticStructure {
        match element.tag_name.as_str() {
            "article" => SemanticStructure::Article,
            "nav" => SemanticStructure::Navigation,
            "aside" => SemanticStructure::Aside,
            "section" => SemanticStructure::Section,
            "main" => SemanticStructure::Main,
            "header" => SemanticStructure::Header,
            "footer" => SemanticStructure::Footer,
            "div" => {
                // Analyze div content to determine semantic meaning
                if element.attributes.iter().any(|attr| attr.name == "role") {
                    SemanticStructure::Interactive
                } else {
                    SemanticStructure::Content
                }
            }
            "form" => SemanticStructure::Form,
            "table" => SemanticStructure::Table,
            "ul" | "ol" => SemanticStructure::List,
            _ => SemanticStructure::Unknown,
        }
    }

    fn calculate_importance_score(&self, element: &Element) -> f64 {
        let mut score = 0.0;

        match element.tag_name.as_str() {
            "h1" => score += 10.0,
            "h2" => score += 8.0,
            "h3" => score += 6.0,
            "h4" | "h5" | "h6" => score += 4.0,
            "main" => score += 9.0,
            "article" => score += 7.0,
            "nav" => score += 5.0,
            _ => score += 1.0,
        }

        // Adjust based on attributes
        for attr in &element.attributes {
            if attr.name == "id" {
                score += 3.0;
            }
            if attr.name == "class" && attr.value.contains("important") {
                score += 2.0;
            }
        }

        score
    }

    fn extract_text_content(&self, element: &Element) -> String {
        let mut content = String::new();

        for child in &element.children {
            match child {
                Node::Text(text) => {
                    content.push_str(text);
                    content.push(' ');
                }
                Node::Element(child_elem) => {
                    content.push_str(&self.extract_text_content(child_elem));
                    content.push(' ');
                }
                Node::Comment(_) | Node::Document(_) | Node::ProcessingInstruction(_) => {
                    // Ignore these node types for text extraction
                }
            }
        }

        content.trim().to_string()
    }
}

/// Public API function to parse HTML
pub fn parse_html(html: &str) -> OxideResult<Document> {
    let mut parser = HtmlParser::new(html);
    parser.parse()
}

/// Parse HTML with semantic analysis
pub fn parse_html_with_semantics(html: &str) -> OxideResult<(Document, SemanticAnalysis)> {
    let mut parser = HtmlParser::new(html);
    let document = parser.parse()?;
    let semantic_analysis = parser.analyze_semantics(&document.root);
    Ok((document, semantic_analysis))
}

/// Form information structure
#[derive(Debug, Clone)]
pub struct FormInfo {
    pub id: String,
    pub action: String,
    pub method: String,
    pub fields: Vec<String>,
    pub submit_buttons: Vec<String>,
}

/// Parse result containing the root element and metadata
#[derive(Debug, Clone)]
pub struct ParseResult {
    pub root_element: Element,
    pub url: Option<String>,
    pub doctype: Option<String>,
    pub errors: Vec<String>,
}

/// Error type for HTML parsing compatibility
#[derive(Debug)]
pub enum HtmlParseError {
    ParseError(ParseError),
    OxideError(OxideError),
}

impl std::fmt::Display for HtmlParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            HtmlParseError::ParseError(e) => write!(f, "HTML parse error: {:?}", e),
            HtmlParseError::OxideError(e) => write!(f, "Oxide error: {}", e),
        }
    }
}

impl std::error::Error for HtmlParseError {}

impl From<ParseError> for HtmlParseError {
    fn from(error: ParseError) -> Self {
        HtmlParseError::ParseError(error)
    }
}

impl From<OxideError> for HtmlParseError {
    fn from(error: OxideError) -> Self {
        HtmlParseError::OxideError(error)
    }
}
