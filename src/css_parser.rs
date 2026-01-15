use std::collections::HashMap;

/// Represents a CSS selector.
#[derive(Debug, Clone, PartialEq)]
pub struct Selector {
    pub value: String,
}

/// OXIDE layout-specific CSS value types
/// Represents computed layout values used by the layout engine

/// Represents a length value (px, em, rem, etc.)
#[derive(Debug, Clone, PartialEq)]
pub struct LengthValue {
    pub value: f32,
    pub unit: LengthUnit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LengthUnit {
    Pixels,
    Em,
    Rem,
    Percent,
    ViewportWidth,
    ViewportHeight,
    Auto,
}

/// Represents a percentage value
#[derive(Debug, Clone, PartialEq)]
pub struct PercentageValue {
    pub value: f32, // 0.0 to 100.0
}

/// Represents a CSS value that can be used in layout calculations
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutCssValue {
    Length(LengthValue),
    Percentage(PercentageValue),
    Keyword(String),
    Color(String),
    None,
}

/// Specificity calculation: (id, class, tag)
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Specificity(pub usize, pub usize, pub usize);

impl Specificity {
    pub fn new() -> Self {
        Specificity(0, 0, 0)
    }

    /// Calculate specificity for a selector string.
    pub fn calculate(selector: &str) -> Self {
        let mut spec = Specificity::new();
        let chars: Vec<char> = selector.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '#' {
                spec.0 += 1;
                i += 1;
                while i < chars.len()
                    && !chars[i].is_whitespace()
                    && chars[i] != '.'
                    && chars[i] != '['
                    && chars[i] != ':'
                    && chars[i] != '>'
                    && chars[i] != '+'
                    && chars[i] != '~'
                {
                    i += 1;
                }
            } else if chars[i] == '.' {
                spec.1 += 1;
                i += 1;
            } else if chars[i] == '[' {
                spec.1 += 1;
                while i < chars.len() && chars[i] != ']' {
                    i += 1;
                }
                i += 1;
            } else if chars[i] == ':' {
                if i + 1 < chars.len() && chars[i + 1] == ':' {
                    // Pseudo-element, no extra specificity
                    i += 2;
                    while i < chars.len() && chars[i].is_alphabetic() {
                        i += 1;
                    }
                } else {
                    // Pseudo-class
                    spec.1 += 1;
                    i += 1;
                    while i < chars.len() && chars[i].is_alphabetic() {
                        i += 1;
                    }
                }
            } else if chars[i].is_alphabetic() {
                spec.2 += 1;
                while i < chars.len() && chars[i].is_alphabetic() {
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
        spec
    }
}

/// Represents a CSS declaration (property: value).
#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    pub property: String,
    pub value: String,
    pub important: bool,
}

/// Represents a CSS rule with selectors and declarations.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub selectors: Vec<Selector>,
    pub declarations: Vec<Declaration>,
    pub origin: Origin,
}

/// Origin for cascade order.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    UserAgent,
    User,
    Author,
}

/// Represents a media query rule.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaRule {
    pub condition: String,
    pub rules: Vec<Rule>,
}

/// Represents a CSS stylesheet.
#[derive(Debug, Clone, PartialEq)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
    pub media_rules: Vec<MediaRule>,
}

/// Represents computed style values.
#[derive(Debug, Clone, PartialEq)]
pub struct ComputedStyle {
    pub properties: HashMap<String, String>,
}

/// Error type for CSS parsing.
#[derive(Debug)]
pub enum ParseError {
    CssparserError(String),
    InvalidCss(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ParseError::CssparserError(msg) => write!(f, "CSS parser error: {}", msg),
            ParseError::InvalidCss(msg) => write!(f, "Invalid CSS: {}", msg),
        }
    }
}

impl std::error::Error for ParseError {}

/// Matches a selector to an element (simplified).
pub fn selector_matches(selector: &str, element: &crate::dom::Element) -> bool {
    // Simple matching: if selector is tag name or has class/id
    if selector == element.tag_name {
        return true;
    }
    if selector.starts_with('.') {
        let class = &selector[1..];
        return element
            .attributes
            .iter()
            .any(|attr| attr.name == "class" && attr.value.contains(class));
    }
    if selector.starts_with('#') {
        let id = &selector[1..];
        return element
            .attributes
            .iter()
            .any(|attr| attr.name == "id" && attr.value == id);
    }
    false
}

/// Computes the cascade: sorts declarations by specificity and origin.
pub fn cascade_declarations(
    matched_declarations: Vec<(Declaration, Specificity, Origin)>,
) -> Vec<Declaration> {
    let mut sorted: Vec<_> = matched_declarations
        .into_iter()
        .map(|(decl, spec, origin)| (decl, spec, origin))
        .collect();
    sorted.sort_by(|a, b| {
        // First by origin (higher precedence first)
        b.2.cmp(&a.2).then(
            // Then by specificity
            b.1.cmp(&a.1),
        )
    });
    sorted.into_iter().map(|(decl, _, _)| decl).collect()
}

/// Resolves inheritance for a property.
pub fn inherit_property(
    property: &str,
    parent_computed: &ComputedStyle,
    specified: Option<&str>,
) -> String {
    if let Some(value) = specified {
        value.to_string()
    } else {
        // Inherit if property inherits
        match property {
            "color" | "font-size" | "font-family" => parent_computed
                .properties
                .get(property)
                .cloned()
                .unwrap_or("inherit".to_string()),
            _ => "initial".to_string(),
        }
    }
}

/// Computes values (resolve relative units, etc.).
pub fn compute_value(property: &str, value: &str) -> String {
    // Simple: for now, just return as is, but could resolve em, %, etc.
    value.to_string()
}

/// Builds computed style for an element.
pub fn compute_style(
    element: &crate::dom::Element,
    parent_style: Option<&ComputedStyle>,
    stylesheet: &Stylesheet,
) -> ComputedStyle {
    let mut matched = Vec::new();

    // Collect matching declarations
    for rule in &stylesheet.rules {
        for selector in &rule.selectors {
            if selector_matches(&selector.value, element) {
                let spec = Specificity::calculate(&selector.value);
                for decl in &rule.declarations {
                    matched.push((decl.clone(), spec.clone(), rule.origin.clone()));
                }
            }
        }
    }

    // Cascade
    let cascaded = cascade_declarations(matched);

    // Build computed
    let mut properties = HashMap::new();
    for decl in cascaded {
        let computed_value = compute_value(&decl.property, &decl.value);
        properties.insert(decl.property, computed_value);
    }

    // Inheritance
    if let Some(parent) = parent_style {
        for (prop, value) in &parent.properties {
            if !properties.contains_key(prop) {
                properties.insert(prop.clone(), inherit_property(prop, parent, None));
            }
        }
    }

    ComputedStyle { properties }
}

/// Parses a CSS string into a Stylesheet (enhanced).
pub fn parse_css(css: &str) -> Result<Stylesheet, ParseError> {
    let mut rules = Vec::new();
    let mut media_rules = Vec::new();

    // Simple parsing: handle @media
    let mut current_css = css;
    while let Some(media_start) = current_css.find("@media") {
        let before = &current_css[..media_start];
        // Parse rules before @media
        if !before.trim().is_empty() {
            rules.extend(parse_rules(before)?);
        }

        // Find end of media block
        let mut brace_count = 0;
        let mut end = media_start;
        for (i, c) in current_css[media_start..].chars().enumerate() {
            if c == '{' {
                brace_count += 1;
            } else if c == '}' {
                brace_count -= 1;
                if brace_count == 0 {
                    end = media_start + i + 1;
                    break;
                }
            }
        }

        let media_block = &current_css[media_start..end];
        let media_rule = parse_media_rule(media_block)?;
        media_rules.push(media_rule);

        current_css = &current_css[end..];
    }

    // Parse remaining rules
    if !current_css.trim().is_empty() {
        rules.extend(parse_rules(current_css)?);
    }

    Ok(Stylesheet { rules, media_rules })
}

/// Parses rules from CSS string.
fn parse_rules(css: &str) -> Result<Vec<Rule>, ParseError> {
    let rule_blocks: Vec<&str> = css.split('}').collect();
    let rules: Result<Vec<_>, _> = rule_blocks
        .iter()
        .filter_map(|block| {
            if block.trim().is_empty() {
                return None;
            }

            let parts: Vec<&str> = block.split('{').collect();
            if parts.len() != 2 {
                return Some(Err(ParseError::InvalidCss(
                    "Invalid rule format".to_string(),
                )));
            }

            let selectors_str = parts[0].trim();
            let declarations_str = parts[1].trim();

            let selectors: Vec<Selector> = selectors_str
                .split(',')
                .map(|s| Selector {
                    value: s.trim().to_string(),
                })
                .collect();

            let mut declarations = Vec::new();
            for decl in declarations_str.split(';') {
                let decl = decl.trim();
                if decl.is_empty() {
                    continue;
                }

                let parts: Vec<&str> = decl.splitn(2, ':').collect();
                if parts.len() != 2 {
                    return Some(Err(ParseError::InvalidCss(
                        "Invalid declaration format".to_string(),
                    )));
                }

                let property = parts[0].trim().to_string();
                let value_str = parts[1].trim();
                let important = value_str.ends_with("!important");
                let value = if important {
                    value_str.trim_end_matches("!important").trim().to_string()
                } else {
                    value_str.to_string()
                };

                declarations.push(Declaration {
                    property,
                    value,
                    important,
                });
            }

            Some(Ok(Rule {
                selectors,
                declarations,
                origin: Origin::Author,
            }))
        })
        .collect();

    rules
}

/// CssParser - Main entry point for CSS parsing operations
#[derive(Debug, Clone)]
pub struct CssParser {
    /// The stylesheet being parsed
    stylesheet: Stylesheet,
    /// Current parsing state
    state: ParserState,
}

#[derive(Debug, Clone, PartialEq)]
enum ParserState {
    Initial,
    InStyleBlock,
    InRules,
}

impl CssParser {
    /// Creates a new CssParser instance
    pub fn new() -> Self {
        CssParser {
            stylesheet: Stylesheet::new(),
            state: ParserState::Initial,
        }
    }

    /// Parses a CSS string and returns a Stylesheet
    pub fn parse(&mut self, css: &str) -> Result<Stylesheet, ParseError> {
        self.stylesheet = parse_stylesheet(css)?;
        Ok(self.stylesheet.clone())
    }

    /// Parses a CSS file from a string slice
    pub fn parse_str(css: &str) -> Result<Stylesheet, ParseError> {
        parse_stylesheet(css)
    }
}

impl Default for CssParser {
    fn default() -> Self {
        CssParser::new()
    }
}

/// Parses a media rule.
fn parse_media_rule(media_block: &str) -> Result<MediaRule, ParseError> {
    // Simple: extract condition and rules
    let start = media_block
        .find('{')
        .ok_or(ParseError::InvalidCss("No { in media".to_string()))?;
    let condition = media_block["@media".len()..start].trim().to_string();
    let rules_css = &media_block[start + 1..media_block.len() - 1];
    let rules = parse_rules(rules_css)?;
    Ok(MediaRule { condition, rules })
}
