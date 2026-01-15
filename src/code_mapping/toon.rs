//! Oxide-TOON Encoder and Decoder
//!
//! Zero-dependency implementation of TOON format optimized for code metadata
//! Subset of full TOON spec focused on:
//! - Tabular symbol lists
//! - Simple key-value objects
//! - Change logs (uniform arrays)
//! - Fallback to JSON for nested structures

use std::collections::HashMap;
use std::fmt;
use std::io::{self, Write};

/// Oxide-TOON parsing errors
#[derive(Debug, Clone, PartialEq)]
pub enum ToonError {
    InvalidSyntax {
        line: usize,
        column: usize,
        message: String,
    },
    LengthMismatch {
        declared: usize,
        actual: usize,
    },
    FieldCountMismatch {
        expected: usize,
        actual: usize,
    },
    InvalidUtf8 {
        position: usize,
    },
    UnsupportedStructure {
        reason: String,
    },
    IoError(String),
}

impl fmt::Display for ToonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ToonError::InvalidSyntax {
                line,
                column,
                message,
            } => {
                write!(
                    f,
                    "Syntax error at line {}, column {}: {}",
                    line, column, message
                )
            }
            ToonError::LengthMismatch { declared, actual } => {
                write!(
                    f,
                    "Length mismatch: declared {} but found {}",
                    declared, actual
                )
            }
            ToonError::FieldCountMismatch { expected, actual } => {
                write!(
                    f,
                    "Field count mismatch: expected {} but found {}",
                    expected, actual
                )
            }
            ToonError::InvalidUtf8 { position } => {
                write!(f, "Invalid UTF-8 at position {}", position)
            }
            ToonError::UnsupportedStructure { reason } => {
                write!(f, "Unsupported structure: {}", reason)
            }
            ToonError::IoError(msg) => {
                write!(f, "IO error: {}", msg)
            }
        }
    }
}

impl std::error::Error for ToonError {}

/// TOON value types
#[derive(Debug, Clone, PartialEq)]
pub enum ToonValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Array(Vec<ToonValue>),
    Object(HashMap<String, ToonValue>),
    Null,
}

/// TOON encoder for converting Rust types to TOON format
pub struct ToonEncoder {
    buffer: String,
    indent_level: usize,
    indent_size: usize,
}

impl ToonEncoder {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            indent_level: 0,
            indent_size: 2,
        }
    }

    pub fn with_indent(indent_size: usize) -> Self {
        Self {
            buffer: String::new(),
            indent_level: 0,
            indent_size,
        }
    }

    pub fn encode(&mut self, value: &ToonValue) -> Result<String, ToonError> {
        self.buffer.clear();
        self.encode_value(value)?;
        Ok(self.buffer.clone())
    }

    pub fn encode_to<W: Write>(
        &mut self,
        value: &ToonValue,
        writer: &mut W,
    ) -> Result<(), ToonError> {
        self.buffer.clear();
        self.encode_value(value)?;
        writer
            .write_all(self.buffer.as_bytes())
            .map_err(|e| ToonError::IoError(e.to_string()))?;
        Ok(())
    }

    fn encode_value(&mut self, value: &ToonValue) -> Result<(), ToonError> {
        match value {
            ToonValue::String(s) => self.encode_string(s),
            ToonValue::Integer(n) => {
                self.buffer.push_str(&n.to_string());
                Ok(())
            }
            ToonValue::Float(f) => {
                self.buffer.push_str(&f.to_string());
                Ok(())
            }
            ToonValue::Boolean(b) => {
                self.buffer.push_str(if *b { "true" } else { "false" });
                Ok(())
            }
            ToonValue::Array(arr) => self.encode_array(arr),
            ToonValue::Object(obj) => self.encode_object(obj),
            ToonValue::Null => {
                self.buffer.push_str("null");
                Ok(())
            }
        }
    }

    fn encode_string(&mut self, s: &str) -> Result<(), ToonError> {
        if Self::needs_quoting(s) {
            self.buffer.push('"');
            for c in s.chars() {
                match c {
                    '"' => self.buffer.push_str("\\\""),
                    '\\' => self.buffer.push_str("\\\\"),
                    '\n' => self.buffer.push_str("\\n"),
                    _ => self.buffer.push(c),
                }
            }
            self.buffer.push('"');
        } else {
            self.buffer.push_str(s);
        }
        Ok(())
    }

    fn encode_array(&mut self, arr: &[ToonValue]) -> Result<(), ToonError> {
        if Self::is_uniform_primitive_array(arr) {
            self.encode_tabular_array(arr)?;
        } else {
            self.encode_generic_array(arr)?;
        }
        Ok(())
    }

    fn encode_tabular_array(&mut self, arr: &[ToonValue]) -> Result<(), ToonError> {
        self.buffer.push('[');
        for (i, val) in arr.iter().enumerate() {
            if i > 0 {
                self.buffer.push(',');
            }
            self.encode_value(val)?;
        }
        self.buffer.push(']');
        Ok(())
    }

    fn encode_generic_array(&mut self, arr: &[ToonValue]) -> Result<(), ToonError> {
        self.buffer.push('[');
        for (i, val) in arr.iter().enumerate() {
            if i > 0 {
                self.buffer.push(',');
            }
            self.encode_value(val)?;
        }
        self.buffer.push(']');
        Ok(())
    }

    fn encode_object(&mut self, obj: &HashMap<String, ToonValue>) -> Result<(), ToonError> {
        for (i, (key, val)) in obj.iter().enumerate() {
            if i > 0 {
                self.buffer.push('\n');
            }
            self.encode_string(key)?;
            self.buffer.push_str(": ");
            self.encode_value(val)?;
        }
        Ok(())
    }

    fn needs_quoting(s: &str) -> bool {
        s.contains(' ')
            || s.contains(':')
            || s.contains('[')
            || s.contains(']')
            || s.starts_with(char::is_whitespace)
            || s.ends_with(char::is_whitespace)
    }

    fn is_uniform_primitive_array(arr: &[ToonValue]) -> Result<(), ToonError> {
        if arr.is_empty() {
            return Ok(());
        }

        let first_type = std::mem::discriminant(&arr[0]);

        for val in arr {
            if !matches!(
                val,
                ToonValue::String(_)
                    | ToonValue::Integer(_)
                    | ToonValue::Float(_)
                    | ToonValue::Boolean(_)
            ) {
                return Err(ToonError::UnsupportedStructure {
                    reason: "Mixed array cannot use tabular format".to_string(),
                });
            }

            if std::mem::discriminant(val) != first_type {
                return Err(ToonError::UnsupportedStructure {
                    reason: "Array has mixed primitive types".to_string(),
                });
            }
        }
        Ok(())
    }
}

/// TOON decoder for parsing TOON format back to Rust types
pub struct ToonDecoder {
    input: String,
    position: usize,
    line: usize,
    column: usize,
}

impl ToonDecoder {
    pub fn new(input: String) -> Self {
        Self {
            input,
            position: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn decode(&mut self) -> Result<ToonValue, ToonError> {
        self.skip_whitespace();
        if self.is_eof() {
            return Err(ToonError::InvalidSyntax {
                line: self.line,
                column: self.column,
                message: "Empty input".to_string(),
            });
        }

        self.parse_value()
    }

    fn current_char(&self) -> Option<char> {
        self.input.chars().nth(self.position)
    }

    fn peek_char(&self) -> Option<char> {
        self.input.chars().nth(self.position + 1)
    }

    fn is_eof(&self) -> bool {
        self.position >= self.input.len()
    }

    fn advance(&mut self) {
        let c = self.current_char();
        if let Some(ch) = c {
            self.position += 1;
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.current_char() {
            if !c.is_whitespace() {
                break;
            }
            self.advance();
        }
    }

    fn parse_value(&mut self) -> Result<ToonValue, ToonError> {
        match self.current_char() {
            Some('"') => self.parse_string(),
            Some('[') => self.parse_array(),
            Some('0'..='9' | '-') => self.parse_number(),
            Some('t' | 'f') => self.parse_boolean(),
            Some('n') => self.parse_null(),
            _ => self.parse_identifier(),
        }
    }

    fn parse_string(&mut self) -> Result<ToonValue, ToonError> {
        self.advance();
        let mut result = String::new();
        let mut escaped = false;

        while let Some(c) = self.current_char() {
            if escaped {
                match c {
                    '"' => result.push('"'),
                    '\\' => result.push('\\'),
                    'n' => result.push('\n'),
                    _ => {
                        return Err(ToonError::InvalidSyntax {
                            line: self.line,
                            column: self.column,
                            message: format!("Invalid escape sequence \\{}", c),
                        });
                    }
                }
                escaped = false;
            } else if c == '"' {
                self.advance();
                return Ok(ToonValue::String(result));
            } else if c == '\\' {
                escaped = true;
            } else {
                result.push(c);
            }
            self.advance();
        }

        Err(ToonError::InvalidSyntax {
            line: self.line,
            column: self.column,
            message: "Unterminated string".to_string(),
        })
    }

    fn parse_number(&mut self) -> Result<ToonValue, ToonError> {
        let start_pos = self.position;

        while let Some(c) = self.current_char() {
            if c.is_ascii_digit() || c == '-' || c == '.' {
                self.advance();
            } else {
                break;
            }
        }

        let num_str = &self.input[start_pos..self.position];

        if num_str.contains('.') {
            let float_val: f64 = num_str.parse().map_err(|_| ToonError::InvalidSyntax {
                line: self.line,
                column: self.column,
                message: format!("Invalid float: {}", num_str),
            })?;
            Ok(ToonValue::Float(float_val))
        } else {
            let int_val: i64 = num_str.parse().map_err(|_| ToonError::InvalidSyntax {
                line: self.line,
                column: self.column,
                message: format!("Invalid integer: {}", num_str),
            })?;
            Ok(ToonValue::Integer(int_val))
        }
    }

    fn parse_boolean(&mut self) -> Result<ToonValue, ToonError> {
        let start_pos = self.position;

        if self.input.starts_with("true", start_pos) {
            self.position += 4;
            self.column += 4;
            return Ok(ToonValue::Boolean(true));
        } else if self.input.starts_with("false", start_pos) {
            self.position += 5;
            self.column += 5;
            return Ok(ToonValue::Boolean(false));
        }

        Err(ToonError::InvalidSyntax {
            line: self.line,
            column: self.column,
            message: "Invalid boolean (expected 'true' or 'false')".to_string(),
        })
    }

    fn parse_null(&mut self) -> Result<ToonValue, ToonError> {
        if self.input.starts_with("null", self.position) {
            self.position += 4;
            self.column += 4;
            return Ok(ToonValue::Null);
        }

        Err(ToonError::InvalidSyntax {
            line: self.line,
            column: self.column,
            message: "Invalid null (expected 'null')".to_string(),
        })
    }

    fn parse_identifier(&mut self) -> Result<ToonValue, ToonError> {
        let start_pos = self.position;

        while let Some(c) = self.current_char() {
            if c.is_whitespace() || c == ':' || c == ',' || c == '[' || c == ']' {
                break;
            }
            self.advance();
        }

        Ok(ToonValue::String(
            self.input[start_pos..self.position].to_string(),
        ))
    }

    fn parse_array(&mut self) -> Result<ToonValue, ToonError> {
        self.advance();
        self.skip_whitespace();

        let mut values = Vec::new();

        while let Some(c) = self.current_char() {
            if c == ']' {
                self.advance();
                return Ok(ToonValue::Array(values));
            }

            if !values.is_empty() && c == ',' {
                self.advance();
                self.skip_whitespace();
            } else if !values.is_empty() && !c.is_whitespace() {
                return Err(ToonError::InvalidSyntax {
                    line: self.line,
                    column: self.column,
                    message: "Expected ',' or ']' in array".to_string(),
                });
            }

            let val = self.parse_value()?;
            values.push(val);
            self.skip_whitespace();
        }

        Err(ToonError::InvalidSyntax {
            line: self.line,
            column: self.column,
            message: "Unterminated array".to_string(),
        })
    }
}

pub mod helpers {
    use super::*;

    pub fn hashmap_to_toon(obj: &HashMap<String, ToonValue>) -> Result<String, ToonError> {
        let value = ToonValue::Object(obj.clone());
        let mut encoder = ToonEncoder::new();
        encoder.encode(&value)
    }

    pub fn vec_to_toon(arr: &[ToonValue]) -> Result<String, ToonError> {
        let value = ToonValue::Array(arr.to_vec());
        let mut encoder = ToonEncoder::new();
        encoder.encode(&value)
    }

    pub fn key_value(key: &str, value: &ToonValue) -> Result<String, ToonError> {
        let mut obj = HashMap::new();
        obj.insert(key.to_string(), value.clone());
        hashmap_to_toon(&obj)
    }

    pub fn toon_to_hashmap(input: &str) -> Result<HashMap<String, ToonValue>, ToonError> {
        let mut decoder = ToonDecoder::new(input.to_string());
        match decoder.decode()? {
            ToonValue::Object(obj) => Ok(obj),
            _ => Err(ToonError::InvalidSyntax {
                line: 0,
                column: 0,
                message: "Expected object at top level".to_string(),
            }),
        }
    }

    pub fn toon_to_vec(input: &str) -> Result<Vec<ToonValue>, ToonError> {
        let mut decoder = ToonDecoder::new(input.to_string());
        match decoder.decode()? {
            ToonValue::Array(arr) => Ok(arr),
            _ => Err(ToonError::InvalidSyntax {
                line: 0,
                column: 0,
                message: "Expected array at top level".to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_string_no_quotes() {
        let value = ToonValue::String("my_function".to_string());
        let mut encoder = ToonEncoder::new();
        let result = encoder.encode(&value).unwrap();
        assert_eq!(result, "my_function");
    }

    #[test]
    fn test_encode_string_with_space() {
        let value = ToonValue::String("my function".to_string());
        let mut encoder = ToonEncoder::new();
        let result = encoder.encode(&value).unwrap();
        assert_eq!(result, r#""my function""#);
    }

    #[test]
    fn test_encode_integer() {
        let value = ToonValue::Integer(123);
        let mut encoder = ToonEncoder::new();
        let result = encoder.encode(&value).unwrap();
        assert_eq!(result, "123");
    }

    #[test]
    fn test_encode_boolean() {
        let value = ToonValue::Boolean(true);
        let mut encoder = ToonEncoder::new();
        let result = encoder.encode(&value).unwrap();
        assert_eq!(result, "true");
    }

    #[test]
    fn test_decode_simple_string() {
        let input = "hello";
        let mut decoder = ToonDecoder::new(input.to_string());
        let result = decoder.decode().unwrap();
        assert_eq!(result, ToonValue::String("hello".to_string()));
    }

    #[test]
    fn test_decode_number() {
        let input = "42";
        let mut decoder = ToonDecoder::new(input.to_string());
        let result = decoder.decode().unwrap();
        assert_eq!(result, ToonValue::Integer(42));
    }

    #[test]
    fn test_decode_array() {
        let input = "[1,2,3]";
        let mut decoder = ToonDecoder::new(input.to_string());
        let result = decoder.decode().unwrap();
        assert_eq!(
            result,
            ToonValue::Array(vec![
                ToonValue::Integer(1),
                ToonValue::Integer(2),
                ToonValue::Integer(3),
            ])
        );
    }
}
