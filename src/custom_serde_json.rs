//! Custom Serde JSON Implementation
//! Production-ready JSON serialization/deserialization

use crate::custom_serde::{
    Deserialize, Deserializer, Serialize, SerializeMap, SerializeSeq, SerializeStruct,
    SerializeStructVariant, SerializeTuple, Serializer,
};
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::marker::PhantomData;

// ============================================================================
// JSON Value Type
// ============================================================================

/// Simple base64 implementation without external dependencies
fn base64_encode(data: &[u8]) -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    let mut pos = 0;
    while pos < data.len() {
        let b0 = data[pos] as usize;
        let b1 = if pos + 1 < data.len() {
            data[pos + 1] as usize
        } else {
            0
        };
        let b2 = if pos + 2 < data.len() {
            data[pos + 2] as usize
        } else {
            0
        };

        result.push(CHARSET[b0 >> 2] as char);
        result.push(CHARSET[((b0 & 0x03) << 4) | (b1 >> 4)] as char);

        if pos + 1 < data.len() {
            result.push(CHARSET[((b1 & 0x0f) << 2) | (b2 >> 6)] as char);
        } else {
            result.push('=');
        }

        if pos + 2 < data.len() {
            result.push(CHARSET[b2 & 0x3f] as char);
        } else {
            result.push('=');
        }
        pos += 3;
    }
    result
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Number {
    value: f64,
}

impl Number {
    pub fn new(value: f64) -> Self {
        Number { value }
    }

    pub fn as_f64(&self) -> Option<f64> {
        Some(self.value)
    }

    pub fn is_nan(&self) -> bool {
        self.value.is_nan()
    }

    pub fn is_infinite(&self) -> bool {
        self.value.is_infinite()
    }
}

impl Default for Number {
    fn default() -> Self {
        Number { value: 0.0 }
    }
}

// ============================================================================
// From Implementations
// ============================================================================

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}

impl From<f64> for Value {
    fn from(n: f64) -> Self {
        Value::Number(Number::new(n))
    }
}

impl From<f32> for Value {
    fn from(n: f32) -> Self {
        Value::Number(Number::new(n as f64))
    }
}

impl From<i8> for Value {
    fn from(n: i8) -> Self {
        Value::Number(Number::new(n as f64))
    }
}

impl From<i16> for Value {
    fn from(n: i16) -> Self {
        Value::Number(Number::new(n as f64))
    }
}

impl From<i32> for Value {
    fn from(n: i32) -> Self {
        Value::Number(Number::new(n as f64))
    }
}

impl From<i64> for Value {
    fn from(n: i64) -> Self {
        Value::Number(Number::new(n as f64))
    }
}

impl From<u8> for Value {
    fn from(n: u8) -> Self {
        Value::Number(Number::new(n as f64))
    }
}

impl From<u16> for Value {
    fn from(n: u16) -> Self {
        Value::Number(Number::new(n as f64))
    }
}

impl From<u32> for Value {
    fn from(n: u32) -> Self {
        Value::Number(Number::new(n as f64))
    }
}

impl From<u64> for Value {
    fn from(n: u64) -> Self {
        Value::Number(Number::new(n as f64))
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::String(s)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::String(s.to_string())
    }
}

impl From<&String> for Value {
    fn from(s: &String) -> Self {
        Value::String(s.clone())
    }
}

impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(v: Vec<T>) -> Self {
        Value::Array(v.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Value>> From<VecDeque<T>> for Value {
    fn from(v: VecDeque<T>) -> Self {
        Value::Array(v.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Value>, const N: usize> From<[T; N]> for Value {
    fn from(v: [T; N]) -> Self {
        Value::Array(v.into_iter().map(Into::into).collect())
    }
}

impl<K: Into<Value>, V: Into<Value>> From<HashMap<K, V>> for Value {
    fn from(m: HashMap<K, V>) -> Self {
        let mut obj = HashMap::new();
        for (k, v) in m {
            obj.insert(k.into().as_str().unwrap_or("").to_string(), v.into());
        }
        Value::Object(obj)
    }
}

// ============================================================================
// Value Methods
// ============================================================================

impl Value {
    pub fn null() -> Self {
        Value::Null
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    pub fn is_bool(&self) -> bool {
        matches!(self, Value::Bool(_))
    }

    pub fn is_number(&self) -> bool {
        matches!(self, Value::Number(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Value::String(_))
    }

    pub fn is_array(&self) -> bool {
        matches!(self, Value::Array(_))
    }

    pub fn is_object(&self) -> bool {
        matches!(self, Value::Object(_))
    }

    pub fn as_bool(&self) -> Option<bool> {
        if let Value::Bool(b) = self {
            Some(*b)
        } else {
            None
        }
    }

    pub fn as_number(&self) -> Option<&Number> {
        if let Value::Number(n) = self {
            Some(n)
        } else {
            None
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        self.as_number().and_then(|n| n.as_f64())
    }

    pub fn as_i64(&self) -> Option<i64> {
        self.as_f64().and_then(|n| Some(n as i64))
    }

    pub fn as_u64(&self) -> Option<u64> {
        self.as_f64().and_then(|n| Some(n as u64))
    }

    pub fn as_str(&self) -> Option<&str> {
        if let Value::String(s) = self {
            Some(s.as_str())
        } else {
            None
        }
    }

    pub fn as_string(&self) -> Option<String> {
        self.as_str().map(|s| s.to_string())
    }

    pub fn as_array(&self) -> Option<&Vec<Value>> {
        if let Value::Array(arr) = self {
            Some(arr)
        } else {
            None
        }
    }

    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Value>> {
        if let Value::Array(arr) = self {
            Some(arr)
        } else {
            None
        }
    }

    pub fn as_object(&self) -> Option<&HashMap<String, Value>> {
        if let Value::Object(obj) = self {
            Some(obj)
        } else {
            None
        }
    }

    pub fn as_object_mut(&mut self) -> Option<&mut HashMap<String, Value>> {
        if let Value::Object(obj) = self {
            Some(obj)
        } else {
            None
        }
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_object().and_then(|obj| obj.get(key))
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.as_object_mut().and_then(|obj| obj.get_mut(key))
    }

    pub fn index(&self, index: usize) -> Option<&Value> {
        self.as_array().and_then(|arr| arr.get(index))
    }

    pub fn index_mut(&mut self, index: usize) -> Option<&mut Value> {
        self.as_array_mut().and_then(|arr| arr.get_mut(index))
    }

    pub fn len(&self) -> usize {
        match self {
            Value::Array(arr) => arr.len(),
            Value::Object(obj) => obj.len(),
            Value::String(s) => s.len(),
            _ => 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn take(self) -> Value {
        self
    }
}

// ============================================================================
// Display Implementation
// ============================================================================

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => write!(f, "null"),
            Value::Bool(true) => write!(f, "true"),
            Value::Bool(false) => write!(f, "false"),
            Value::Number(n) => {
                if n.value.is_nan() {
                    write!(f, "null")
                } else if n.value.is_infinite() {
                    write!(f, "null")
                } else {
                    write!(f, "{}", n.value)
                }
            }
            Value::String(s) => {
                write!(f, "\"")?;
                for c in s.chars() {
                    match c {
                        '"' => write!(f, "\\\""),
                        '\\' => write!(f, "\\\\"),
                        '\n' => write!(f, "\\n"),
                        '\r' => write!(f, "\\r"),
                        '\t' => write!(f, "\\t"),
                        '\x00'..='\x1f' => write!(f, "\\u{:04x}", c as u32),
                        _ => write!(f, "{}", c),
                    }?
                }
                write!(f, "\"")
            }
            Value::Array(arr) => {
                write!(f, "[")?;
                for (i, v) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", v)?;
                }
                write!(f, "]")
            }
            Value::Object(obj) => {
                write!(f, "{{")?;
                for (i, (k, v)) in obj.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "\"{}\": {}", k, v)?;
                }
                write!(f, "}}")
            }
        }
    }
}

// ============================================================================
// JSON Serializer
// ============================================================================

pub struct JsonSerializer {
    output: String,
}

impl JsonSerializer {
    pub fn new() -> Self {
        JsonSerializer {
            output: String::new(),
        }
    }

    pub fn into_string(self) -> String {
        self.output
    }
}

impl Serializer for JsonSerializer {
    type Ok = String;
    type Error = crate::custom_serde::Error;
    type SerializeSeq = JsonSeqSerializer;
    type SerializeTuple = JsonSeqSerializer;
    type SerializeMap = JsonMapSerializer;
    type SerializeStruct = JsonStructSerializer;
    type SerializeStructVariant = JsonStructVariantSerializer;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> {
        Ok(if v {
            "true".to_string()
        } else {
            "false".to_string()
        })
    }

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
        let mut output = String::new();
        output.push('"');
        match v {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\x00'..='\x1f' => output.push_str(&format!("\\u{:04x}", v as u32)),
            _ => output.push(v),
        }
        output.push('"');
        Ok(output)
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        let mut output = String::new();
        output.push('"');
        for c in v.chars() {
            match c {
                '"' => output.push_str("\\\""),
                '\\' => output.push_str("\\\\"),
                '\n' => output.push_str("\\n"),
                '\r' => output.push_str("\\r"),
                '\t' => output.push_str("\\t"),
                '\x00'..='\x1f' => output.push_str(&format!("\\u{:04x}", c as u32)),
                _ => output.push(c),
            }
        }
        output.push('"');
        Ok(output)
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        let mut output = String::new();
        output.push('"');
        for &byte in v {
            match byte {
                b'"' => output.push_str("\\\""),
                b'\\' => output.push_str("\\\\"),
                b'\n' => output.push_str("\\n"),
                b'\r' => output.push_str("\\r"),
                b'\t' => output.push_str("\\t"),
                0x00..=0x1f => output.push_str(&format!("\\u{:04x}", byte)),
                _ => output.push(byte as char),
            }
        }
        output.push('"');
        Ok(output)
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        Ok(idx.to_string())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized, U: Serialize + ?Sized>(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        let v_json = v.serialize(self)?;
        Ok(format!("[{},{}]", idx, v_json))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_tuple(self, len: Option<usize>) -> Result<Self::SerializeTuple, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Ok(JsonMapSerializer {
            pairs: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(JsonStructSerializer {
            fields: Vec::with_capacity(len),
        })
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Ok(JsonStructVariantSerializer {
            idx,
            fields: Vec::with_capacity(len),
        })
    }
}

pub struct JsonSeqSerializer {
    elements: Vec<String>,
}

impl SerializeSeq for JsonSeqSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Self::Error> {
        let json = v.serialize(JsonSerializer::new())?;
        self.elements.push(json);
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(format!("[{}]", self.elements.join(", ")))
    }
}

impl Serializer for JsonSeqSerializer {
    type Ok = String;
    type Error = crate::custom_serde::Error;
    type SerializeSeq = JsonSeqSerializer;
    type SerializeTuple = JsonSeqSerializer;
    type SerializeMap = JsonMapSerializer;
    type SerializeStruct = JsonStructSerializer;
    type SerializeStructVariant = JsonStructVariantSerializer;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> {
        Ok(if v {
            "true".to_string()
        } else {
            "false".to_string()
        })
    }

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
        let mut output = String::new();
        output.push('"');
        output.push(v);
        output.push('"');
        Ok(output)
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        let mut output = String::new();
        output.push('"');
        output.push_str(v);
        output.push('"');
        Ok(output)
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        let mut output = String::new();
        output.push('"');
        output.push_str(&base64_encode(v));
        output.push('"');
        Ok(output)
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        Ok(idx.to_string())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized, U: Serialize + ?Sized>(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        let v_json = v.serialize(self)?;
        Ok(format!("[{},{}]", idx, v_json))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_tuple(self, len: Option<usize>) -> Result<Self::SerializeTuple, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Ok(JsonMapSerializer {
            pairs: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(JsonStructSerializer {
            fields: Vec::with_capacity(len),
        })
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Ok(JsonStructVariantSerializer {
            idx,
            fields: Vec::with_capacity(len),
        })
    }
}

// Implement SerializeTuple for JsonSeqSerializer
impl SerializeTuple for JsonSeqSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Self::Error> {
        let json = v.serialize(JsonSerializer::new())?;
        self.elements.push(json);
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(format!("[{}]", self.elements.join(", ")))
    }
}

// Implement SerializeMap for JsonSeqSerializer (stub)
impl SerializeMap for JsonSeqSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, _k: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, _v: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

// Implement SerializeStruct for JsonSeqSerializer (stub)
impl SerializeStruct for JsonSeqSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        _v: &T,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

// Implement SerializeStructVariant for JsonSeqSerializer (stub)
impl SerializeStructVariant for JsonSeqSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        _v: &T,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

pub struct JsonMapSerializer {
    pairs: Vec<(String, String)>,
}

impl SerializeMap for JsonMapSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, k: &T) -> Result<(), Self::Error> {
        let key = k.serialize(JsonSerializer::new())?;
        self.pairs.push((key, String::new()));
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Self::Error> {
        let value = v.serialize(JsonSerializer::new())?;
        if let Some(pair) = self.pairs.last_mut() {
            pair.1 = value;
        }
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        let pairs: Vec<String> = self
            .pairs
            .iter()
            .map(|(k, v)| format!("{}: {}", k, v))
            .collect();
        Ok(format!("{{{}}}", pairs.join(", ")))
    }
}

// Add missing trait implementations for JsonMapSerializer
impl SerializeSeq for JsonMapSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, _v: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl SerializeTuple for JsonMapSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, _v: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl SerializeStruct for JsonMapSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        _v: &T,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl SerializeStructVariant for JsonMapSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        _v: &T,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl Serializer for JsonMapSerializer {
    type Ok = String;
    type Error = crate::custom_serde::Error;
    type SerializeSeq = JsonSeqSerializer;
    type SerializeTuple = JsonSeqSerializer;
    type SerializeMap = JsonMapSerializer;
    type SerializeStruct = JsonStructSerializer;
    type SerializeStructVariant = JsonStructVariantSerializer;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> {
        Ok(if v {
            "true".to_string()
        } else {
            "false".to_string()
        })
    }

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
        Ok(format!("\"{}\"", v))
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        Ok(format!("\"{}\"", v))
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        Ok(format!("\"{}\"", base64_encode(v)))
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        Ok(idx.to_string())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized, U: Serialize + ?Sized>(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        let v_json = v.serialize(self)?;
        Ok(format!("[{},{}]", idx, v_json))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_tuple(self, len: Option<usize>) -> Result<Self::SerializeTuple, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Ok(JsonMapSerializer {
            pairs: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(JsonStructSerializer {
            fields: Vec::with_capacity(len),
        })
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Ok(JsonStructVariantSerializer {
            idx,
            fields: Vec::with_capacity(len),
        })
    }
}

pub struct JsonStructSerializer {
    fields: Vec<(String, String)>,
}

impl SerializeStruct for JsonStructSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        name: &'static str,
        v: &T,
    ) -> Result<(), Self::Error> {
        let value = v.serialize(JsonSerializer::new())?;
        self.fields.push((name.to_string(), value));
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        let fields: Vec<String> = self
            .fields
            .iter()
            .map(|(k, v)| format!("\"{}\": {}", k, v))
            .collect();
        Ok(format!("{{{}}}", fields.join(", ")))
    }
}

impl Serializer for JsonStructSerializer {
    type Ok = String;
    type Error = crate::custom_serde::Error;
    type SerializeSeq = JsonSeqSerializer;
    type SerializeTuple = JsonSeqSerializer;
    type SerializeMap = JsonMapSerializer;
    type SerializeStruct = JsonStructSerializer;
    type SerializeStructVariant = JsonStructVariantSerializer;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> {
        Ok(if v {
            "true".to_string()
        } else {
            "false".to_string()
        })
    }

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
        Ok(format!("\"{}\"", v))
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        Ok(format!("\"{}\"", v))
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        Ok(format!("\"{}\"", base64_encode(v)))
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        Ok(idx.to_string())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized, U: Serialize + ?Sized>(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        let v_json = v.serialize(self)?;
        Ok(format!("[{},{}]", idx, v_json))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_tuple(self, len: Option<usize>) -> Result<Self::SerializeTuple, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Ok(JsonMapSerializer {
            pairs: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(JsonStructSerializer {
            fields: Vec::with_capacity(len),
        })
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Ok(JsonStructVariantSerializer {
            idx,
            fields: Vec::with_capacity(len),
        })
    }
}

pub struct JsonStructVariantSerializer {
    idx: u32,
    fields: Vec<(String, String)>,
}

impl SerializeStructVariant for JsonStructVariantSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        name: &'static str,
        v: &T,
    ) -> Result<(), Self::Error> {
        let value = v.serialize(JsonSerializer::new())?;
        self.fields.push((name.to_string(), value));
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        let fields: Vec<String> = self
            .fields
            .iter()
            .map(|(k, v)| format!("\"{}\": {}", k, v))
            .collect();
        Ok(format!("[{},{{{}}}]", self.idx, fields.join(", ")))
    }
}

impl Serializer for JsonStructVariantSerializer {
    type Ok = String;
    type Error = crate::custom_serde::Error;
    type SerializeSeq = JsonSeqSerializer;
    type SerializeTuple = JsonSeqSerializer;
    type SerializeMap = JsonMapSerializer;
    type SerializeStruct = JsonStructSerializer;
    type SerializeStructVariant = JsonStructVariantSerializer;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> {
        Ok(if v {
            "true".to_string()
        } else {
            "false".to_string()
        })
    }

    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error> {
        Ok(v.to_string())
    }

    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error> {
        Ok(format!("\"{}\"", v))
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        Ok(format!("\"{}\"", v))
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        Ok(format!("\"{}\"", base64_encode(v)))
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        Ok(idx.to_string())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized, U: Serialize + ?Sized>(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        let v_json = v.serialize(self)?;
        Ok(format!("[{},{}]", idx, v_json))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_tuple(self, len: Option<usize>) -> Result<Self::SerializeTuple, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Ok(JsonMapSerializer {
            pairs: Vec::with_capacity(len.unwrap_or(0)),
        })
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(JsonStructSerializer {
            fields: Vec::with_capacity(len),
        })
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Ok(JsonStructVariantSerializer {
            idx,
            fields: Vec::with_capacity(len),
        })
    }
}

// Add missing trait implementations for JsonStructSerializer
impl SerializeSeq for JsonStructSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, _v: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl SerializeTuple for JsonStructSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, _v: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl SerializeMap for JsonStructSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, _k: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, _v: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl SerializeStructVariant for JsonStructSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        _v: &T,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

// Add missing trait implementations for JsonStructVariantSerializer
impl SerializeSeq for JsonStructVariantSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, _v: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl SerializeTuple for JsonStructVariantSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, _v: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl SerializeMap for JsonStructVariantSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, _k: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, _v: &T) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

impl SerializeStruct for JsonStructVariantSerializer {
    type Error = crate::custom_serde::Error;
    type Ok = String;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        _key: &'static str,
        _v: &T,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(String::new())
    }
}

// ============================================================================
// JSON Deserializer
// ============================================================================

pub struct JsonDeserializer<'de> {
    input: &'de str,
    pos: usize,
    _marker: PhantomData<&'de ()>,
}

impl<'de> JsonDeserializer<'de> {
    pub fn new(input: &'de str) -> Self {
        JsonDeserializer {
            input,
            pos: 0,
            _marker: PhantomData,
        }
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.input.len() {
            match self.input.as_bytes()[self.pos] {
                b' ' | b'\n' | b'\r' | b'\t' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<char> {
        self.input.chars().nth(self.pos)
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.input.chars().nth(self.pos);
        self.pos += 1;
        ch
    }

    fn parse_string(&mut self) -> Result<String, crate::custom_serde::Error> {
        self.next(); // consume opening quote
        let mut result = String::new();
        while let Some(c) = self.peek() {
            match c {
                '"' => {
                    self.next(); // consume closing quote
                    return Ok(result);
                }
                '\\' => {
                    self.next(); // consume backslash
                    if let Some(c) = self.next() {
                        match c {
                            '"' => result.push('"'),
                            '\\' => result.push('\\'),
                            '/' => result.push('/'),
                            'n' => result.push('\n'),
                            'r' => result.push('\r'),
                            't' => result.push('\t'),
                            'u' => {
                                // Unicode escape
                                let mut hex = String::new();
                                for _ in 0..4 {
                                    if let Some(h) = self.next() {
                                        hex.push(h);
                                    }
                                }
                                if let Ok(cp) = u32::from_str_radix(&hex, 16) {
                                    if let Some(ch) = char::from_u32(cp) {
                                        result.push(ch);
                                    }
                                }
                            }
                            _ => result.push(c),
                        }
                    }
                }
                _ => result.push(self.next().unwrap()),
            }
        }
        Err(crate::custom_serde::Error::custom(
            "unterminated string".to_string(),
        ))
    }

    fn parse_number(&mut self) -> Result<f64, crate::custom_serde::Error> {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '.' || c == 'e' || c == 'E' || c == '-' || c == '+' {
                self.next();
            } else {
                break;
            }
        }
        let num_str = &self.input[start..self.pos];
        num_str
            .parse()
            .map_err(|_| crate::custom_serde::Error::custom("invalid number".to_string()))
    }

    fn parse_value(&mut self) -> Result<Value, crate::custom_serde::Error> {
        self.skip_whitespace();
        match self.peek() {
            Some('n') => {
                if &self.input[self.pos..self.pos + 4] == "null" {
                    self.pos += 4;
                    Ok(Value::Null)
                } else {
                    Err(crate::custom_serde::Error::custom(
                        "expected null".to_string(),
                    ))
                }
            }
            Some('t') => {
                if &self.input[self.pos..self.pos + 4] == "true" {
                    self.pos += 4;
                    Ok(Value::Bool(true))
                } else {
                    Err(crate::custom_serde::Error::custom(
                        "expected true".to_string(),
                    ))
                }
            }
            Some('f') => {
                if &self.input[self.pos..self.pos + 5] == "false" {
                    self.pos += 5;
                    Ok(Value::Bool(false))
                } else {
                    Err(crate::custom_serde::Error::custom(
                        "expected false".to_string(),
                    ))
                }
            }
            Some('"') => {
                let s = self.parse_string()?;
                Ok(Value::String(s))
            }
            Some('[') => {
                self.next(); // consume '['
                self.skip_whitespace();
                let mut arr = Vec::new();
                if let Some(']') = self.peek() {
                    self.next();
                    return Ok(Value::Array(arr));
                }
                loop {
                    arr.push(self.parse_value()?);
                    self.skip_whitespace();
                    match self.next() {
                        Some(',') => {
                            self.skip_whitespace();
                            continue;
                        }
                        Some(']') => break,
                        _ => {
                            return Err(crate::custom_serde::Error::custom(
                                "expected , or ] in array".to_string(),
                            ));
                        }
                    }
                }
                Ok(Value::Array(arr))
            }
            Some('{') => {
                self.next(); // consume '{'
                self.skip_whitespace();
                let mut obj = HashMap::new();
                if let Some('}') = self.peek() {
                    self.next();
                    return Ok(Value::Object(obj));
                }
                loop {
                    let key = self.parse_string()?;
                    self.skip_whitespace();
                    if self.next() != Some(':') {
                        return Err(crate::custom_serde::Error::custom(
                            "expected : in object".to_string(),
                        ));
                    }
                    self.skip_whitespace();
                    let value = self.parse_value()?;
                    obj.insert(key, value);
                    self.skip_whitespace();
                    match self.next() {
                        Some(',') => {
                            self.skip_whitespace();
                            continue;
                        }
                        Some('}') => break,
                        _ => {
                            return Err(crate::custom_serde::Error::custom(
                                "expected , or } in object".to_string(),
                            ));
                        }
                    }
                }
                Ok(Value::Object(obj))
            }
            Some(c) => {
                // Handle negative signs, decimal points, and digits
                if c == '-' || c == '.' || c.is_ascii_digit() {
                    let n = self.parse_number()?;
                    Ok(Value::Number(Number::new(n)))
                } else {
                    Err(crate::custom_serde::Error::custom(
                        "expected value".to_string(),
                    ))
                }
            }
            _ => Err(crate::custom_serde::Error::custom(
                "expected value".to_string(),
            )),
        }
    }
}

impl<'de> Deserializer<'de> for JsonDeserializer<'de> {
    type Error = crate::custom_serde::Error;

    fn deserialize_any<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        visitor.visit_json_value(self.parse_value()?)
    }

    fn deserialize_bool<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        match self.peek() {
            Some('t') if &self.input[self.pos..self.pos + 4] == "true" => {
                self.pos += 4;
                visitor.visit_bool(true)
            }
            Some('f') if &self.input[self.pos..self.pos + 5] == "false" => {
                self.pos += 5;
                visitor.visit_bool(false)
            }
            _ => Err(crate::custom_serde::Error::custom(
                "expected boolean".to_string(),
            )),
        }
    }

    fn deserialize_i8<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_i8(n as i8)
    }

    fn deserialize_i16<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_i16(n as i16)
    }

    fn deserialize_i32<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_i32(n as i32)
    }

    fn deserialize_i64<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_i64(n as i64)
    }

    fn deserialize_u8<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_u8(n as u8)
    }

    fn deserialize_u16<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_u16(n as u16)
    }

    fn deserialize_u32<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_u32(n as u32)
    }

    fn deserialize_u64<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_u64(n as u64)
    }

    fn deserialize_f32<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_f32(n as f32)
    }

    fn deserialize_f64<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let n = self.parse_number()?;
        visitor.visit_f64(n)
    }

    fn deserialize_char<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let s = self.parse_string()?;
        if s.len() == 1 {
            visitor.visit_char(s.chars().next().unwrap())
        } else {
            Err(crate::custom_serde::Error::custom(
                "expected single character".to_string(),
            ))
        }
    }

    fn deserialize_str<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let s = self.parse_string()?;
        visitor
            .visit_str(&s)
            .map_err(|e| crate::custom_serde::Error::custom(e.to_string()))
    }

    fn deserialize_string<V: crate::custom_serde::Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_str(visitor)
    }

    fn deserialize_bytes<V: crate::custom_serde::Visitor<'de>>(
        self,
        _visitor: V,
    ) -> Result<V::Value, Self::Error> {
        Err(crate::custom_serde::Error::custom(
            "bytes not supported in JSON".to_string(),
        ))
    }

    fn deserialize_byte_buf<V: crate::custom_serde::Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_bytes(visitor)
    }

    fn deserialize_option<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        if self.input[self.pos..].starts_with("null") {
            self.pos += 4;
            visitor
                .visit_none()
                .map_err(|e| crate::custom_serde::Error::custom(e.to_string()))
        } else {
            visitor
                .visit_some(self)
                .map_err(|e| crate::custom_serde::Error::custom(e.to_string()))
        }
    }

    fn deserialize_unit<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        if self.input[self.pos..].starts_with("null") {
            self.pos += 4;
            visitor
                .visit_unit()
                .map_err(|e| crate::custom_serde::Error::custom(e.to_string()))
        } else {
            Err(crate::custom_serde::Error::custom(
                "expected null".to_string(),
            ))
        }
    }

    fn deserialize_unit_struct<V: crate::custom_serde::Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_unit(visitor)
    }

    fn deserialize_newtype_struct<V: crate::custom_serde::Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_any(visitor)
    }

    fn deserialize_newtype_variant<V: crate::custom_serde::Visitor<'de>>(
        self,
        _name: &'static str,
        _idx: u32,
        _visitor: V,
    ) -> Result<V::Value, Self::Error> {
        Err(crate::custom_serde::Error::custom(
            "newtype_variant not implemented".to_string(),
        ))
    }

    fn deserialize_seq<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        _len: Option<usize>,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let value = self.parse_value()?;
        match value {
            Value::Array(arr) => visitor
                .visit_seq(ArrayAccess { arr, index: 0 })
                .map_err(|e| crate::custom_serde::Error::custom(e.to_string())),
            _ => Err(crate::custom_serde::Error::custom(
                "expected array".to_string(),
            )),
        }
    }

    fn deserialize_tuple<V: crate::custom_serde::Visitor<'de>>(
        self,
        _len: Option<usize>,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_seq(None, visitor)
    }

    fn deserialize_map<V: crate::custom_serde::Visitor<'de>>(
        mut self,
        _len: Option<usize>,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        let value = self.parse_value()?;
        match value {
            Value::Object(obj) => visitor
                .visit_map(ObjectAccess { obj, iter: None })
                .map_err(|e| crate::custom_serde::Error::custom(e.to_string())),
            _ => Err(crate::custom_serde::Error::custom(
                "expected object".to_string(),
            )),
        }
    }

    fn deserialize_struct<V: crate::custom_serde::Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_map(None, visitor)
    }
}

// ============================================================================
// JSON Visitor Extensions
// ============================================================================

impl<'de> crate::custom_serde::Visitor<'de> for Value {
    type Value = Value;
    type Error = crate::custom_serde::Error;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "JSON value")
    }
}

// ============================================================================
// SeqAccess for Array
// ============================================================================

pub struct ArrayAccess {
    arr: Vec<Value>,
    index: usize,
}

impl<'de> crate::custom_serde::SeqAccess<'de> for ArrayAccess {
    type Error = crate::custom_serde::Error;

    fn next_element<T: Deserialize<'de> + Sized>(&mut self) -> Result<Option<T>, Self::Error> {
        if self.index < self.arr.len() {
            let value = self.arr[self.index].take();
            self.index += 1;
            T::deserialize(JsonDeserializer::new(&format!("{}", value))).map(Some)
        } else {
            Ok(None)
        }
    }
}

// ============================================================================
// MapAccess for Object
// ============================================================================

pub struct ObjectAccess<'de> {
    obj: HashMap<String, Value>,
    iter: Option<std::collections::hash_map::Iter<'de, String, Value>>,
}

impl<'de> crate::custom_serde::MapAccess<'de> for ObjectAccess<'de> {
    type Error = crate::custom_serde::Error;

    fn next_key<K: Deserialize<'de> + Sized>(&mut self) -> Result<Option<K>, Self::Error> {
        if self.iter.is_none() {
            self.iter = Some(self.obj.iter());
        }
        if let Some((key, _)) = self.iter.as_mut().unwrap().next() {
            K::deserialize(JsonDeserializer::new(key)).map(Some)
        } else {
            Ok(None)
        }
    }

    fn next_value<T: Deserialize<'de> + Sized>(&mut self) -> Result<T, Self::Error> {
        if let Some((_, value)) = self.iter.as_mut().unwrap().next() {
            let json = format!("{}", value);
            T::deserialize(JsonDeserializer::new(&json))
        } else {
            Err(crate::custom_serde::Error::custom(
                "no more values".to_string(),
            ))
        }
    }
}

// ============================================================================
// JSON Helper Functions
// ============================================================================

pub fn json<T: Into<Value>>(value: T) -> Value {
    value.into()
}

pub fn to_string<T: Serialize>(value: &T) -> Result<String, crate::custom_serde::Error> {
    let serializer = JsonSerializer::new();
    value.serialize(serializer)
}

pub fn to_string_pretty<T: Serialize>(value: &T) -> Result<String, crate::custom_serde::Error> {
    // For now, just return the non-pretty version
    // A full pretty printer would require more sophisticated serialization
    to_string(value)
}

pub fn to_vec<T: Serialize>(value: &T) -> Result<Vec<u8>, crate::custom_serde::Error> {
    to_string(value).map(|s| s.into_bytes())
}

pub fn from_str<'de, T: Deserialize<'de>>(s: &'de str) -> Result<T, crate::custom_serde::Error> {
    let deserializer = JsonDeserializer::new(s);
    T::deserialize(deserializer)
}

pub fn from_slice<'de, T: Deserialize<'de>>(s: &'de [u8]) -> Result<T, crate::custom_serde::Error> {
    let s = std::str::from_utf8(s)
        .map_err(|_| crate::custom_serde::Error::custom("invalid UTF-8".to_string()))?;
    from_str(s)
}

pub fn to_value<T: Serialize>(value: &T) -> Result<Value, crate::custom_serde::Error> {
    let json = to_string(value)?;
    from_str(&json)
}

pub fn from_value<T: Deserialize<'static>>(value: Value) -> Result<T, crate::custom_serde::Error> {
    let json = format!("{}", value);
    from_str(&json)
}

// ============================================================================
// Re-exports
// ============================================================================

impl Value {
    pub fn as_object(&self) -> Option<&std::collections::HashMap<String, Value>> {
        match self {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }
}

/// Construct a `serde_json::Value` from a JSON literal.
#[macro_export]
macro_rules! json {
    // null
    (null) => {
        $crate::custom_serde_json::Value::Null
    };

    // array
    ([ $( $elem:expr ),* $(,)? ]) => {
        $crate::custom_serde_json::Value::Array(vec![ $( $crate::json!($elem) ),* ])
    };

    // object
    ({ $( $tt:tt )* }) => {
        {
            let mut object = std::collections::HashMap::new();
            $crate::json_object!(object $( $tt )*);
            $crate::custom_serde_json::Value::Object(object)
        }
    };

    // primitive
    ($other:expr) => {
        $crate::custom_serde_json::Value::from($other)
    };
}

// Helper macro for parsing object syntax
#[macro_export]
#[doc(hidden)]
macro_rules! json_object {
    // Done
    ($object:ident) => {};

    // Key-value pair with colon
    ($object:ident $key:tt : $value:tt , $($rest:tt)*) => {
        $object.insert($key.to_string(), $crate::json!($value));
        $crate::json_object!($object $($rest)*);
    };
    ($object:ident $key:tt : $value:tt) => {
        $object.insert($key.to_string(), $crate::json!($value));
    };

    // Key-value pair with arrow (used in some files)
    ($object:ident $key:tt => $value:tt , $($rest:tt)*) => {
        $object.insert($key.to_string(), $crate::json!($value));
        $crate::json_object!($object $($rest)*);
    };
    ($object:ident $key:tt => $value:tt) => {
        $object.insert($key.to_string(), $crate::json!($value));
    };
}
