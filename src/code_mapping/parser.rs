//! Rust source code parser for Oxide Code Mapping System
//!
//! Zero-dependency parser that extracts:
//! - Public functions (pub fn)
//! - Public structs (pub struct)
//! - Public enums (pub enum)
//! - Public traits (pub trait)
//! - Public modules (pub mod)
//! - Public types (pub type)
//! - Doc comments (/// and //!)

use std::collections::HashMap;
use std::path::Path;

/// Errors during Rust source parsing
#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    IoError(String),
    ParseError { line: usize, message: String },
    InvalidRustSyntax { position: usize, message: String },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::IoError(msg) => write!(f, "IO error: {}", msg),
            ParseError::ParseError { line, message } => {
                write!(f, "Parse error at line {}: {}", line, message)
            }
            ParseError::InvalidRustSyntax { position, message } => {
                write!(
                    f,
                    "Invalid Rust syntax at position {}: {}",
                    position, message
                )
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// Symbol types extracted from Rust source
#[derive(Debug, Clone, PartialEq)]
pub enum SymbolType {
    Function,
    Struct,
    Enum,
    Trait,
    Module,
    TypeAlias,
    Constant,
    Static,
}

/// Visibility of symbols
#[derive(Debug, Clone, PartialEq)]
pub enum Visibility {
    Public,
    Private,
    Crate,
    Super,
    PubCrate,
    PubSelf,
}

/// Metadata for a single symbol
#[derive(Debug, Clone)]
pub struct SymbolMetadata {
    pub name: String,
    pub symbol_type: SymbolType,
    pub visibility: Visibility,
    pub documentation: Option<String>,
    pub line_number: usize,
    pub signature: Option<String>,
    pub attributes: Vec<String>,
}

/// Metadata for a single Rust source file
#[derive(Debug, Clone)]
pub struct FileMetadata {
    pub path: String,
    pub module_path: String,
    pub symbols: Vec<SymbolMetadata>,
    pub line_count: usize,
    pub character_count: usize,
}

/// Rust source code parser
pub struct RustParser {
    content: String,
    lines: Vec<String>,
    file_path: String,
    current_line: usize,
    current_pos: usize,
}

impl RustParser {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self, ParseError> {
        let path = path.as_ref();
        let content =
            std::fs::read_to_string(path).map_err(|e| ParseError::IoError(e.to_string()))?;

        let lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();

        let file_path = path.to_string_lossy().to_string();

        Ok(Self {
            content,
            lines,
            file_path,
            current_line: 0,
            current_pos: 0,
        })
    }

    pub fn parse(&mut self) -> Result<FileMetadata, ParseError> {
        let mut symbols = Vec::new();

        for (line_idx, line) in self.lines.iter().enumerate() {
            self.current_line = line_idx + 1;
            self.current_pos = 0;

            if let Some(symbol) = self.parse_line(line) {
                symbols.push(symbol);
            }
        }

        let module_path = self.extract_module_path();

        Ok(FileMetadata {
            path: self.file_path.clone(),
            module_path,
            symbols,
            line_count: self.lines.len(),
            character_count: self.content.len(),
        })
    }

    fn extract_module_path(&self) -> String {
        self.file_path
            .replace("src/", "")
            .replace(".rs", "")
            .replace('/', "::")
            .replace('\\', "::")
    }

    fn parse_line(&mut self, line: &str) -> Option<SymbolMetadata> {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            return None;
        }

        let (attributes, rest) = self.extract_attributes(trimmed);

        if let Some(symbol) = self.try_parse_pub_symbol(rest, attributes) {
            return Some(symbol);
        }

        None
    }

    fn extract_attributes(&mut self, line: &str) -> (Vec<String>, String) {
        let mut attributes = Vec::new();
        let mut rest = line.trim();

        while rest.starts_with('#') {
            if let Some(end) =
                rest.find(|c: char| c != '#' && c != '[' && c != '(' && !c.is_whitespace())
            {
                let attr = rest[..=end].trim();
                if !attr.is_empty() {
                    attributes.push(attr.to_string());
                }
                rest = rest[end..].trim();
            } else {
                break;
            }
        }

        (attributes, rest.to_string())
    }

    fn try_parse_pub_symbol(
        &mut self,
        line: &str,
        attributes: Vec<String>,
    ) -> Option<SymbolMetadata> {
        let trimmed = line.trim();

        if !trimmed.starts_with("pub ") && !trimmed.starts_with("#[") {
            return None;
        }

        let rest = if trimmed.starts_with("pub ") {
            trimmed[4..].trim()
        } else {
            trimmed.trim()
        };

        let visibility = if trimmed.starts_with("pub ") {
            Visibility::Public
        } else {
            Visibility::Private
        };

        if rest.starts_with("fn ") {
            Some(self.parse_function(rest, visibility, attributes))
        } else if rest.starts_with("struct ") {
            Some(self.parse_struct(rest, visibility, attributes))
        } else if rest.starts_with("enum ") {
            Some(self.parse_enum(rest, visibility, attributes))
        } else if rest.starts_with("trait ") {
            Some(self.parse_trait(rest, visibility, attributes))
        } else if rest.starts_with("mod ") {
            Some(self.parse_module(rest, visibility, attributes))
        } else if rest.starts_with("type ") {
            Some(self.parse_type_alias(rest, visibility, attributes))
        } else if rest.starts_with("const ") {
            Some(self.parse_constant(rest, visibility, attributes))
        } else if rest.starts_with("static ") {
            Some(self.parse_static(rest, visibility, attributes))
        } else {
            None
        }
    }

    fn parse_function(
        &mut self,
        line: &str,
        visibility: Visibility,
        attributes: Vec<String>,
    ) -> Option<SymbolMetadata> {
        let rest = line[3..].trim();
        let name = self.extract_identifier(rest)?;

        let signature = self.extract_function_signature(rest);

        Some(SymbolMetadata {
            name: name.to_string(),
            symbol_type: SymbolType::Function,
            visibility,
            documentation: None,
            line_number: self.current_line,
            signature: Some(signature),
            attributes,
        })
    }

    fn parse_struct(
        &mut self,
        line: &str,
        visibility: Visibility,
        attributes: Vec<String>,
    ) -> Option<SymbolMetadata> {
        let rest = line[7..].trim();
        let name = self.extract_identifier(rest)?;

        Some(SymbolMetadata {
            name: name.to_string(),
            symbol_type: SymbolType::Struct,
            visibility,
            documentation: None,
            line_number: self.current_line,
            signature: None,
            attributes,
        })
    }

    fn parse_enum(
        &mut self,
        line: &str,
        visibility: Visibility,
        attributes: Vec<String>,
    ) -> Option<SymbolMetadata> {
        let rest = line[5..].trim();
        let name = self.extract_identifier(rest)?;

        Some(SymbolMetadata {
            name: name.to_string(),
            symbol_type: SymbolType::Enum,
            visibility,
            documentation: None,
            line_number: self.current_line,
            signature: None,
            attributes,
        })
    }

    fn parse_trait(
        &mut self,
        line: &str,
        visibility: Visibility,
        attributes: Vec<String>,
    ) -> Option<SymbolMetadata> {
        let rest = line[6..].trim();
        let name = self.extract_identifier(rest)?;

        Some(SymbolMetadata {
            name: name.to_string(),
            symbol_type: SymbolType::Trait,
            visibility,
            documentation: None,
            line_number: self.current_line,
            signature: None,
            attributes,
        })
    }

    fn parse_module(
        &mut self,
        line: &str,
        visibility: Visibility,
        attributes: Vec<String>,
    ) -> Option<SymbolMetadata> {
        let rest = line[4..].trim();
        let name = self.extract_identifier(rest)?;

        Some(SymbolMetadata {
            name: name.to_string(),
            symbol_type: SymbolType::Module,
            visibility,
            documentation: None,
            line_number: self.current_line,
            signature: None,
            attributes,
        })
    }

    fn parse_type_alias(
        &mut self,
        line: &str,
        visibility: Visibility,
        attributes: Vec<String>,
    ) -> Option<SymbolMetadata> {
        let rest = line[5..].trim();
        let name = self.extract_identifier(rest)?;

        Some(SymbolMetadata {
            name: name.to_string(),
            symbol_type: SymbolType::TypeAlias,
            visibility,
            documentation: None,
            line_number: self.current_line,
            signature: None,
            attributes,
        })
    }

    fn parse_constant(
        &mut self,
        line: &str,
        visibility: Visibility,
        attributes: Vec<String>,
    ) -> Option<SymbolMetadata> {
        let rest = line[6..].trim();
        let name = self.extract_identifier(rest)?;

        Some(SymbolMetadata {
            name: name.to_string(),
            symbol_type: SymbolType::Constant,
            visibility,
            documentation: None,
            line_number: self.current_line,
            signature: None,
            attributes,
        })
    }

    fn parse_static(
        &mut self,
        line: &str,
        visibility: Visibility,
        attributes: Vec<String>,
    ) -> Option<SymbolMetadata> {
        let rest = line[7..].trim();
        let name = self.extract_identifier(rest)?;

        Some(SymbolMetadata {
            name: name.to_string(),
            symbol_type: SymbolType::Static,
            visibility,
            documentation: None,
            line_number: self.current_line,
            signature: None,
            attributes,
        })
    }

    fn extract_identifier(&self, input: &str) -> Option<&str> {
        let mut chars = input.chars();
        let mut end = 0;

        for c in chars {
            if c.is_whitespace() || c == '{' || c == '<' || c == ':' || c == '=' {
                break;
            }
            end += 1;
        }

        if end == 0 { None } else { Some(&input[..end]) }
    }

    fn extract_function_signature(&self, line: &str) -> String {
        let mut signature = String::new();
        let mut in_parens = false;
        let mut angle_brackets = 0;

        for c in line.chars() {
            match c {
                '(' => {
                    in_parens = true;
                    signature.push(c);
                }
                ')' => {
                    in_parens = false;
                    signature.push(c);
                }
                '<' | '>' => {
                    if in_parens {
                        angle_brackets += if c == '<' { 1 } else { -1 };
                    }
                    signature.push(c);
                }
                '{' | ';' => break,
                _ => {
                    if !in_parens
                        || angle_brackets == 0
                        || c.is_alphanumeric()
                        || c == '_'
                        || c == ':'
                        || c == '&'
                    {
                        signature.push(c);
                    }
                }
            }
        }

        signature.trim().to_string()
    }
}

/// Extract doc comments from Rust source code
pub struct DocCommentExtractor {
    lines: Vec<String>,
}

impl DocCommentExtractor {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self, ParseError> {
        let content = std::fs::read_to_string(path.as_ref())
            .map_err(|e| ParseError::IoError(e.to_string()))?;

        let lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();

        Ok(Self { lines })
    }

    pub fn extract(&self) -> HashMap<usize, String> {
        let mut docs = HashMap::new();
        let mut current_doc = String::new();
        let mut last_doc_line = 0;

        for (line_idx, line) in self.lines.iter().enumerate() {
            let trimmed = line.trim();

            if trimmed.starts_with("///") {
                if !current_doc.is_empty() {
                    docs.insert(last_doc_line, current_doc.trim().to_string());
                }
                current_doc.clear();
                if let Some(content) = trimmed[3..].trim() {
                    current_doc.push_str(content);
                    current_doc.push('\n');
                }
                last_doc_line = line_idx + 1;
            } else if trimmed.starts_with("//!") {
                if !current_doc.is_empty() {
                    docs.insert(last_doc_line, current_doc.trim().to_string());
                }
                current_doc.clear();
                if let Some(content) = trimmed[3..].trim() {
                    current_doc.push_str(content);
                    current_doc.push('\n');
                }
                last_doc_line = line_idx + 1;
            } else if trimmed.starts_with("//") || trimmed.starts_with("/*") {
                if !current_doc.is_empty() {
                    docs.insert(last_doc_line, current_doc.trim().to_string());
                }
                current_doc.clear();
            } else {
                continue;
            }
        }

        if !current_doc.is_empty() {
            docs.insert(last_doc_line, current_doc.trim().to_string());
        }

        docs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_function() {
        let content = r#"
            pub fn my_function(x: i32) -> i32 {
                x + 1
            }
        "#;

        let mut parser = RustParser {
            content: content.to_string(),
            lines: content.lines().map(|s| s.to_string()).collect(),
            file_path: "test.rs".to_string(),
            current_line: 0,
            current_pos: 0,
        };

        let result = parser.parse_line("  pub fn my_function(x: i32) -> i32 {");
        assert!(result.is_some());
        let symbol = result.unwrap();
        assert_eq!(symbol.name, "my_function");
        assert_eq!(symbol.symbol_type, SymbolType::Function);
        assert_eq!(symbol.visibility, Visibility::Public);
    }

    #[test]
    fn test_parse_struct() {
        let line = "pub struct MyStruct {";
        let mut parser = RustParser {
            content: String::new(),
            lines: vec![],
            file_path: "test.rs".to_string(),
            current_line: 1,
            current_pos: 0,
        };

        let result = parser.parse_struct(line, Visibility::Public, vec![]);
        assert!(result.is_some());
        assert_eq!(result.unwrap().name, "MyStruct");
    }

    #[test]
    fn test_extract_doc_comment() {
        let content = r#"
            /// This is a function
            /// with multiline docs
            pub fn my_function() {}
        "#;

        let extractor = DocCommentExtractor {
            lines: content.lines().map(|s| s.to_string()).collect(),
        };

        let docs = extractor.extract();
        assert_eq!(docs.len(), 1);
        assert!(docs.contains_key(&1));
    }

    #[test]
    fn test_extract_attributes() {
        let line = r#"#[derive(Debug, Clone)] pub struct MyStruct;"#;
        let mut parser = RustParser {
            content: String::new(),
            lines: vec![],
            file_path: "test.rs".to_string(),
            current_line: 1,
            current_pos: 0,
        };

        let (attrs, rest) = parser.extract_attributes(line);
        assert_eq!(attrs.len(), 1);
        assert_eq!(attrs[0], "derive(Debug, Clone)");
        assert!(rest, "pub struct MyStruct;");
    }
}
