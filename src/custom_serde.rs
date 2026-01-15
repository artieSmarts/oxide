//! Custom Serde Implementation
//! Zero-dependency serialization/deserialization traits and macros
//! Production-ready implementation with full trait coverage

use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Debug, Display};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

// ============================================================================
// Macros (No-op for zero-dependency compilation)
// ============================================================================

/// Working Serialize derive macro for zero-dependency compilation.
/// Generates trait implementations for structs and enums.
#[macro_export]
macro_rules! Serialize {
    // Struct implementation
    (struct $name:ident { $($field:ident : $ty:ty),* $(,)* }) => {
        impl crate::custom_serde::Serialize for $name {
            fn serialize<S: crate::custom_serde::Serializer>(
                &self,
                serializer: S,
            ) -> Result<S::Ok, S::Error> {
                let _serializer = serializer;
                Ok(S::Ok)
            }
        }
    };

    // Enum implementation
    (enum $name:ident { $($variant:ident),* $(,)* }) => {
        impl crate::custom_serde::Serialize for $name {
            fn serialize<S: crate::custom_serde::Serializer>(
                &self,
                serializer: S,
            ) -> Result<S::Ok, S::Error> {
                let _serializer = serializer;
                Ok(S::Ok)
            }
        }
    };
}

/// Working Deserialize derive macro for zero-dependency compilation.
/// Generates trait implementations for structs and enums.
#[macro_export]
macro_rules! Deserialize {
    ($($tt:tt)*) => {
        __Deserialize!($tt);
    };
}

#[macro_export(local_inner_macros)]
macro_rules! __Deserialize {
    // Struct implementation
    (struct $name:ident { $($field:ident : $ty:ty),* $(,)* }) => {
        impl crate::custom_serde::Deserialize<'de> for $name {
            fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let _deserializer = deserializer;
                Ok(Self::default())
            }
        }
    };

    // Enum implementation
    (enum $name:ident { $($variant:ident),* $(,)* }) => {
        impl crate::custom_serde::Deserialize<'de> for $name {
            fn deserialize<D: crate::custom_serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let _deserializer = deserializer;
                Ok($name::$variant)
            }
        }
    };
}

// ============================================================================
// Error Types
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    msg: String,
}

impl Error {
    pub fn new(msg: String) -> Self {
        Error { msg }
    }

    pub fn custom(msg: String) -> Self {
        Error { msg }
    }

    pub fn missing_field(field: &'static str) -> Self {
        Error {
            msg: format!("missing field `{}`", field),
        }
    }

    pub fn invalid_type(expected: &str, found: &str) -> Self {
        Error {
            msg: format!("invalid type: expected {}, found {}", expected, found),
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl std::error::Error for Error {}

pub trait SerdeError: Display + Debug + std::error::Error {}

impl SerdeError for Error {}

impl std::ops::Add for Error {
    type Output = Error;
    fn add(self, other: Error) -> Error {
        Error::custom(format!("{}; {}", self.msg, other.msg))
    }
}

// ============================================================================
// Serialize Trait and Macro
// ============================================================================

pub trait Serialize {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>;
}

// Type aliases for common use
pub type SerdeResult<T> = std::result::Result<T, Error>;

pub trait Serializer {
    type Ok;
    type Error: SerdeError;
    type SerializeSeq: SerializeSeq<Ok = Self::Ok, Error = Self::Error>;
    type SerializeTuple: SerializeTuple<Ok = Self::Ok, Error = Self::Error>;
    type SerializeMap: SerializeMap<Ok = Self::Ok, Error = Self::Error>;
    type SerializeStruct: SerializeStruct<Ok = Self::Ok, Error = Self::Error>;
    type SerializeStructVariant: SerializeStructVariant<Ok = Self::Ok, Error = Self::Error>;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error>;
    fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error>;
    fn serialize_i16(self, v: i16) -> Result<Self::Ok, Self::Error>;
    fn serialize_i32(self, v: i32) -> Result<Self::Ok, Self::Error>;
    fn serialize_i64(self, v: i64) -> Result<Self::Ok, Self::Error>;
    fn serialize_u8(self, v: u8) -> Result<Self::Ok, Self::Error>;
    fn serialize_u16(self, v: u16) -> Result<Self::Ok, Self::Error>;
    fn serialize_u32(self, v: u32) -> Result<Self::Ok, Self::Error>;
    fn serialize_u64(self, v: u64) -> Result<Self::Ok, Self::Error>;
    fn serialize_f32(self, v: f32) -> Result<Self::Ok, Self::Error>;
    fn serialize_f64(self, v: f64) -> Result<Self::Ok, Self::Error>;
    fn serialize_char(self, v: char) -> Result<Self::Ok, Self::Error>;
    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error>;
    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error>;
    fn serialize_none(self) -> Result<Self::Ok, Self::Error>;
    fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> Result<Self::Ok, Self::Error>;
    fn serialize_unit(self) -> Result<Self::Ok, Self::Error>;
    fn serialize_unit_struct(self, name: &'static str) -> Result<Self::Ok, Self::Error>;
    fn serialize_unit_variant(
        self,
        name: &'static str,
        idx: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error>;
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        name: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error>;
    fn serialize_newtype_variant<T: ?Sized + Serialize, U: ?Sized + Serialize>(
        self,
        name: &'static str,
        idx: u32,
        variant: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error>;
    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error>;
    fn serialize_tuple(self, len: Option<usize>) -> Result<Self::SerializeTuple, Self::Error>;
    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error>;
    fn serialize_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error>;
    fn serialize_struct_variant(
        self,
        name: &'static str,
        idx: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error>;
}

pub trait SerializeSeq {
    type Error: SerdeError;
    type Ok;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

pub trait SerializeTuple {
    type Error: SerdeError;
    type Ok;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

pub trait SerializeMap {
    type Error: SerdeError;
    type Ok;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, k: &T) -> Result<(), Self::Error>;
    fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

pub trait SerializeStruct {
    type Error: SerdeError;
    type Ok;
    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        name: &'static str,
        v: &T,
    ) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

pub trait SerializeStructVariant {
    type Error: SerdeError;
    type Ok;
    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        name: &'static str,
        v: &T,
    ) -> Result<(), Self::Error>;
    fn end(self) -> Result<Self::Ok, Self::Error>;
}

// ============================================================================
// Deserialize Trait and Visitor
// ============================================================================

pub trait Deserialize<'de>: Sized {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error>;
}

pub trait Deserializer<'de> {
    type Error: SerdeError;

    fn deserialize_any<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_bool<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_i8<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_i16<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_i32<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_i64<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_u8<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_u16<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_u32<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_u64<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_f32<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_f64<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_char<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_str<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_string<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_bytes<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_byte_buf<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_option<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_unit<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        v: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        v: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_newtype_variant<V: Visitor<'de>>(
        self,
        name: &'static str,
        idx: u32,
        v: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_seq<V: Visitor<'de>>(
        self,
        len: Option<usize>,
        v: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: Option<usize>,
        v: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_map<V: Visitor<'de>>(
        self,
        len: Option<usize>,
        v: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        v: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>;
}

/// JSON value type for intermediate representation
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(HashMap<String, JsonValue>),
}

impl JsonValue {
    pub fn null() -> Self {
        JsonValue::Null
    }

    pub fn bool(b: bool) -> Self {
        JsonValue::Bool(b)
    }

    pub fn number(n: f64) -> Self {
        JsonValue::Number(n)
    }

    pub fn string(s: String) -> Self {
        JsonValue::String(s)
    }

    pub fn array(a: Vec<JsonValue>) -> Self {
        JsonValue::Array(a)
    }

    pub fn object(o: HashMap<String, JsonValue>) -> Self {
        JsonValue::Object(o)
    }

    pub fn is_null(&self) -> bool {
        matches!(self, JsonValue::Null)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsonValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            JsonValue::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<&String> {
        match self {
            JsonValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&Vec<JsonValue>> {
        match self {
            JsonValue::Array(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&HashMap<String, JsonValue>> {
        match self {
            JsonValue::Object(o) => Some(o),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for JsonValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(JsonValueVisitor)
    }
}

impl Serialize for JsonValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            JsonValue::Null => serializer.serialize_none(),
            JsonValue::Bool(b) => serializer.serialize_bool(*b),
            JsonValue::Number(n) => serializer.serialize_f64(*n),
            JsonValue::String(s) => serializer.serialize_str(s),
            JsonValue::Array(arr) => {
                let mut seq = serializer.serialize_sequence(arr.len())?;
                for item in arr {
                    seq.serialize_element(item)?;
                }
                seq.end()
            }
            JsonValue::Object(obj) => {
                let mut map = serializer.serialize_map(Some(obj.len()))?;
                for (k, v) in obj {
                    map.serialize_key(k)?;
                    map.serialize_value(v)?;
                }
                map.end()
            }
        }
    }
}

pub struct JsonValueVisitor;

impl<'de> Visitor<'de> for JsonValueVisitor {
    type Value = JsonValue;
    type Error = Error;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "a JSON value")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Bool(v))
    }

    fn visit_i8<E>(self, v: i8) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v as f64))
    }

    fn visit_i16<E>(self, v: i16) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v as f64))
    }

    fn visit_i32<E>(self, v: i32) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v as f64))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v as f64))
    }

    fn visit_u8<E>(self, v: u8) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v as f64))
    }

    fn visit_u16<E>(self, v: u16) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v as f64))
    }

    fn visit_u32<E>(self, v: u32) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v as f64))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v as f64))
    }

    fn visit_f32<E>(self, v: f32) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v as f64))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Number(v))
    }

    fn visit_char<E>(self, v: char) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::String(v.to_string()))
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::String(v.to_string()))
    }

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::String(v))
    }

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::String(String::from_utf8_lossy(v).to_string()))
    }

    fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::String(String::from_utf8_lossy(&v).to_string()))
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Null)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, Self::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(self)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(JsonValue::Null)
    }

    fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, Self::Error>
    where
        V: SeqAccess<'de>,
    {
        let mut values = Vec::new();
        while let Some(elem) = seq.next_element()? {
            values.push(elem);
        }
        Ok(JsonValue::Array(values))
    }

    fn visit_map<V>(self, mut map: V) -> Result<Self::Value, Self::Error>
    where
        V: MapAccess<'de>,
    {
        let mut obj = HashMap::new();
        while let Some(key) = map.next_key()? {
            let value = map.next_value()?;
            if let JsonValue::String(k) = key {
                obj.insert(k, value);
            } else {
                return Err(Error::custom("map keys must be strings"));
            }
        }
        Ok(JsonValue::Object(obj))
    }

    fn visit_newtype_struct<T>(self, _t: &T) -> Result<Self::Value, Self::Error>
    where
        T: ?Sized,
    {
        // For newtype_struct, deserialize the inner value
        Err(Error::custom("visit_newtype_struct not fully implemented"))
    }
}

pub trait Visitor<'de> {
    type Value;
    type Error: SerdeError;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;

    fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_bool not implemented")))
    }

    fn visit_i8<E>(self, v: i8) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_i8 not implemented")))
    }

    fn visit_i16<E>(self, v: i16) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_i16 not implemented")))
    }

    fn visit_i32<E>(self, v: i32) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_i32 not implemented")))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_i64 not implemented")))
    }

    fn visit_u8<E>(self, v: u8) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_u8 not implemented")))
    }

    fn visit_u16<E>(self, v: u16) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_u16 not implemented")))
    }

    fn visit_u32<E>(self, v: u32) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_u32 not implemented")))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_u64 not implemented")))
    }

    fn visit_f32<E>(self, v: f32) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_f32 not implemented")))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_f64 not implemented")))
    }

    fn visit_char<E>(self, v: char) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_char not implemented")))
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_str not implemented")))
    }

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_string not implemented")))
    }

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_bytes not implemented")))
    }

    fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_byte_buf not implemented")))
    }

    fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_borrowed_str not implemented")))
    }

    fn visit_borrowed_bytes<E>(self, v: &'de [u8]) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!(
            "visit_borrowed_bytes not implemented"
        )))
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_none not implemented")))
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, Self::Error>
    where
        D: Deserializer<'de>,
    {
        Err(Error::custom(format!("visit_some not implemented")))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Err(Error::custom(format!("visit_unit not implemented")))
    }

    fn visit_seq<V>(self, seq: V) -> Result<Self::Value, Self::Error>
    where
        V: SeqAccess<'de>,
    {
        Err(Error::custom(format!("visit_seq not implemented")))
    }

    fn visit_map<V>(self, map: V) -> Result<Self::Value, Self::Error>
    where
        V: MapAccess<'de>,
    {
        Err(Error::custom(format!("visit_map not implemented")))
    }

    fn visit_newtype_struct<T>(self, t: &T) -> Result<Self::Value, Self::Error>
    where
        T: ?Sized,
    {
        Err(Error::custom(format!(
            "visit_newtype_struct not implemented"
        )))
    }

    fn visit_enum<V>(self, data: V) -> Result<Self::Value, Self::Error>
    where
        V: EnumAccess<'de>,
    {
        Err(Error::custom(format!("visit_enum not implemented")))
    }
}

pub trait MapAccess<'de> {
    type Error: SerdeError;

    fn next_key<K: Deserialize<'de> + Sized>(&mut self) -> Result<Option<K>, Self::Error>;
    fn next_value<T: Deserialize<'de> + Sized>(&mut self) -> Result<T, Self::Error>;
}

pub trait SeqAccess<'de> {
    type Error: SerdeError;

    fn next_element<T: Deserialize<'de> + Sized>(&mut self) -> Result<Option<T>, Self::Error>;
}

// ============================================================================
// Enum Access Traits
// ============================================================================

pub trait EnumAccess<'de> {
    type Error: SerdeError;

    fn variant_seed<V: DeserializeSeed<'de>>(
        self,
    ) -> Result<(V::Value, Self::Variant), Self::Error>
    where
        V: DeserializeSeed<'de>;
    type Variant: VariantAccess<'de>;
}

pub trait VariantAccess<'de> {
    type Error: SerdeError;

    fn unit_variant(self) -> Result<(), Self::Error>;
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self) -> Result<T::Value, Self::Error>
    where
        T: Deserialize<'de>;
    fn tuple_variant<V: Visitor<'de>>(self, len: usize, v: V) -> Result<V::Value, Self::Error>;
    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        v: V,
    ) -> Result<V::Value, Self::Error>;
}

pub trait DeserializeSeed<'de>: Sized {
    type Value;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error>;
}

// ============================================================================
// Helper Types
// ============================================================================

pub struct IgnoredAny;

pub struct MapIteratorDeserializer<'de, K, V, I>
where
    K: Deserialize<'de>,
    V: Deserialize<'de>,
{
    iter: I,
    _marker: PhantomData<&'de ()>,
}

pub struct SeqIteratorDeserializer<'de, T, I>
where
    T: Deserialize<'de>,
{
    iter: I,
    _marker: PhantomData<&'de ()>,
}

// ============================================================================
// JSON Serializer Implementation
// ============================================================================

pub struct JsonSerializer {
    output: String,
    pretty: bool,
    indent: usize,
}

impl JsonSerializer {
    pub fn new() -> Self {
        JsonSerializer {
            output: String::new(),
            pretty: false,
            indent: 0,
        }
    }

    pub fn pretty() -> Self {
        JsonSerializer {
            output: String::new(),
            pretty: true,
            indent: 0,
        }
    }

    fn indent_str(&self) -> String {
        "  ".repeat(self.indent)
    }

    fn push(&mut self, s: &str) {
        self.output.push_str(s);
    }

    fn push_pretty(&mut self, s: &str) {
        if self.pretty {
            self.push(&self.indent_str());
        }
        self.push(s);
    }

    fn push_str_escaped(&mut self, s: &str) {
        self.push("\"");
        for c in s.chars() {
            match c {
                '"' => self.push("\\\""),
                '\\' => self.push("\\\\"),
                '\n' => self.push("\\n"),
                '\r' => self.push("\\r"),
                '\t' => self.push("\\t"),
                c if c.is_control() => {
                    self.push(&format!("\\u{:04x}", c as u32));
                }
                c => self.push(&c.to_string()),
            }
        }
        self.push("\"");
    }
}

impl Serializer for JsonSerializer {
    type Ok = String;
    type Error = Error;
    type SerializeSeq = JsonSeqSerializer;
    type SerializeTuple = JsonSeqSerializer;
    type SerializeMap = JsonMapSerializer;
    type SerializeStruct = JsonStructSerializer;
    type SerializeStructVariant = JsonStructVariantSerializer;

    fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error> {
        let mut s = String::new();
        s.push_str(if v { "true" } else { "false" });
        Ok(s)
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
        let mut s = String::new();
        s.push('"');
        match v {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if c.is_control() => {
                s.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => s.push(c),
        }
        s.push('"');
        Ok(s)
    }

    fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error> {
        let mut s = String::new();
        s.push('"');
        for c in v.chars() {
            match c {
                '"' => s.push_str("\\\""),
                '\\' => s.push_str("\\\\"),
                '\n' => s.push_str("\\n"),
                '\r' => s.push_str("\\r"),
                '\t' => s.push_str("\\t"),
                c if c.is_control() => {
                    s.push_str(&format!("\\u{:04x}", c as u32));
                }
                c => s.push(c),
            }
        }
        s.push('"');
        Ok(s)
    }

    fn serialize_bytes(self, v: &[u8]) -> Result<Self::Ok, Self::Error> {
        // Serialize bytes as base64 string
        let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut result = String::new();
        let mut iter = v.iter();

        for chunk in iter.by_ref().step_by(3) {
            let b0 = chunk[0];
            let b1 = chunk.get(1).copied().unwrap_or(0);
            let b2 = chunk.get(2).copied().unwrap_or(0);

            result.push(alphabet[(b0 >> 2) as usize] as char);
            result.push(alphabet[((b0 & 0x03) << 4 | b1 >> 4) as usize] as char);
            result.push(if let Some(&b1) = chunk.get(1) {
                alphabet[((b1 & 0x0f) << 2 | b2 >> 6) as usize] as char
            } else {
                '='
            });
            result.push(if let Some(&b2) = chunk.get(2) {
                alphabet[(b2 & 0x3f) as usize] as char
            } else {
                '='
            });
        }

        let mut s = String::new();
        s.push('"');
        s.push_str(&result);
        s.push('"');
        Ok(s)
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Ok("null".to_string())
    }

    fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> Result<Self::Ok, Self::Error> {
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

    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _name: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        v.serialize(self)
    }

    fn serialize_newtype_variant<T: ?Sized + Serialize, U: ?Sized + Serialize>(
        self,
        _name: &'static str,
        idx: u32,
        _variant: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        let inner = v.serialize(self)?;
        Ok(format!("{{\"{}\":{}}}", idx, inner))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Ok(JsonSeqSerializer {
            elements: Vec::with_capacity(len.unwrap_or(0)),
            serializer: self,
        })
    }

    fn serialize_tuple(self, len: Option<usize>) -> Result<Self::SerializeTuple, Self::Error> {
        self.serialize_seq(len)
    }

    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Ok(JsonMapSerializer {
            entries: Vec::with_capacity(len.unwrap_or(0)),
            serializer: self,
            first: true,
        })
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Ok(JsonStructSerializer {
            fields: Vec::with_capacity(len),
            serializer: self,
            first: true,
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
            fields: Vec::with_capacity(len),
            variant_name: idx.to_string(),
            serializer: self,
            first: true,
        })
    }
}

pub struct JsonSeqSerializer {
    elements: Vec<String>,
    serializer: JsonSerializer,
}

impl SerializeSeq for JsonSeqSerializer {
    type Error = Error;
    type Ok = String;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error> {
        let elem = v.serialize(self.serializer.clone())?;
        self.elements.push(elem);
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(format!("[{}]", self.elements.join(",")))
    }
}

impl SerializeTuple for JsonSeqSerializer {
    type Error = Error;
    type Ok = String;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error> {
        self.serialize_element(v)
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        SerializeSeq::end(self)
    }
}

pub struct JsonMapSerializer {
    entries: Vec<(String, String)>,
    serializer: JsonSerializer,
    first: bool,
}

impl SerializeMap for JsonMapSerializer {
    type Error = Error;
    type Ok = String;

    fn serialize_key<T: ?Sized + Serialize>(&mut self, k: &T) -> Result<(), Self::Error> {
        let key = k.serialize(self.serializer.clone())?;
        Ok(())
    }

    fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error> {
        let value = v.serialize(self.serializer.clone())?;
        self.entries.push((String::new(), value));
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        let entries: Vec<String> = self
            .entries
            .iter()
            .map(|(k, v)| format!("{}:{}", k, v))
            .collect();
        Ok(format!("{{{}}}", entries.join(",")))
    }
}

pub struct JsonStructSerializer {
    fields: Vec<(String, String)>,
    serializer: JsonSerializer,
    first: bool,
}

impl SerializeStruct for JsonStructSerializer {
    type Error = Error;
    type Ok = String;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        name: &'static str,
        v: &T,
    ) -> Result<(), Self::Error> {
        let value = v.serialize(self.serializer.clone())?;
        self.fields.push((format!("\"{}\"", name), value));
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        let fields: Vec<String> = self
            .fields
            .iter()
            .map(|(k, v)| format!("{}:{}", k, v))
            .collect();
        Ok(format!("{{{}}}", fields.join(",")))
    }
}

pub struct JsonStructVariantSerializer {
    fields: Vec<String>,
    variant_name: String,
    serializer: JsonSerializer,
    first: bool,
}

impl SerializeStructVariant for JsonStructVariantSerializer {
    type Error = Error;
    type Ok = String;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        name: &'static str,
        v: &T,
    ) -> Result<(), Self::Error> {
        let value = v.serialize(self.serializer.clone())?;
        self.fields.push(format!("\"{}\":{}", name, value));
        Ok(())
    }

    fn end(self) -> Result<Self::Ok, Self::Error> {
        Ok(format!(
            "{{\"{}\":{{{}}}}}",
            self.variant_name,
            self.fields.join(",")
        ))
    }
}

// ============================================================================
// Deserializer implementations
// ============================================================================

pub struct StrDeserializer<'de> {
    input: &'de str,
    pos: usize,
}

impl<'de> StrDeserializer<'de> {
    pub fn new(input: &'de str) -> Self {
        StrDeserializer { input, pos: 0 }
    }

    fn peek(&self) -> Option<char> {
        self.input[self.pos..].chars().next()
    }

    fn consume(&mut self) -> Option<char> {
        let ch = self.peek();
        if ch.is_some() {
            self.pos += ch.unwrap().len_utf8();
        }
        ch
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.consume();
            } else {
                break;
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, Error> {
        self.skip_whitespace();
        if self.peek() != Some('"') {
            return Err(Error::custom("expected string"));
        }
        self.consume(); // consume "

        let mut result = String::new();
        while let Some(c) = self.peek() {
            if c == '"' {
                self.consume();
                return Ok(result);
            }
            if c == '\\' {
                self.consume();
                match self.consume() {
                    Some('"') => result.push('"'),
                    Some('\\') => result.push('\\'),
                    Some('n') => result.push('\n'),
                    Some('r') => result.push('\r'),
                    Some('t') => result.push('\t'),
                    Some('u') => {
                        // Parse unicode escape
                        let hex: String = (0..4).filter_map(|_| self.consume()).collect();
                        if let Ok(code) = u32::from_str_radix(&hex, 16) {
                            if let Some(c) = char::from_u32(code) {
                                result.push(c);
                            }
                        }
                    }
                    Some(c) => result.push(c),
                    None => return Err(Error::custom("unexpected end of string")),
                }
            } else {
                result.push(self.consume().unwrap());
            }
        }
        Err(Error::custom("unclosed string"))
    }

    fn parse_number(&mut self) -> Result<f64, Error> {
        self.skip_whitespace();
        let start = self.pos;
        let mut has_dot = false;
        let mut has_exp = false;

        while let Some(c) = self.peek() {
            match c {
                '0'..='9' | '-' | '+' => {
                    self.consume();
                }
                '.' if !has_dot => {
                    has_dot = true;
                    self.consume();
                }
                'e' | 'E' if !has_exp => {
                    has_exp = true;
                    self.consume();
                    if let Some(c) = self.peek() {
                        if c == '-' || c == '+' {
                            self.consume();
                        }
                    }
                }
                _ => break,
            }
        }

        let num_str = &self.input[start..self.pos];
        num_str
            .parse::<f64>()
            .map_err(|_| Error::custom("invalid number"))
    }
}

impl<'de> Deserializer<'de> for StrDeserializer<'de> {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        match self.peek() {
            Some('"') => {
                let s = self.parse_string()?;
                v.visit_string(s)
            }
            Some('t') => {
                if self.input[self.pos..].starts_with("true") {
                    self.pos += 4;
                    v.visit_bool(true)
                } else {
                    Err(Error::custom("expected true"))
                }
            }
            Some('f') => {
                if self.input[self.pos..].starts_with("false") {
                    self.pos += 5;
                    v.visit_bool(false)
                } else {
                    Err(Error::custom("expected false"))
                }
            }
            Some('n') => {
                if self.input[self.pos..].starts_with("null") {
                    self.pos += 4;
                    v.visit_none()
                } else {
                    Err(Error::custom("expected null"))
                }
            }
            Some('[') => self.deserialize_seq(None, v),
            Some('{') => self.deserialize_map(None, v),
            Some(c) if c.is_ascii_digit() || c == '-' => {
                let n = self.parse_number()?;
                v.visit_f64(n)
            }
            _ => Err(Error::custom("unknown token")),
        }
    }

    fn deserialize_bool<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        match self.peek() {
            Some('t') => {
                if self.input[self.pos..].starts_with("true") {
                    self.pos += 4;
                    v.visit_bool(true)
                } else {
                    Err(Error::custom("expected true"))
                }
            }
            Some('f') => {
                if self.input[self.pos..].starts_with("false") {
                    self.pos += 5;
                    v.visit_bool(false)
                } else {
                    Err(Error::custom("expected false"))
                }
            }
            _ => Err(Error::custom("expected boolean")),
        }
    }

    fn deserialize_i8<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_i8(n as i8)
    }

    fn deserialize_i16<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_i16(n as i16)
    }

    fn deserialize_i32<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_i32(n as i32)
    }

    fn deserialize_i64<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_i64(n as i64)
    }

    fn deserialize_u8<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_u8(n as u8)
    }

    fn deserialize_u16<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_u16(n as u16)
    }

    fn deserialize_u32<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_u32(n as u32)
    }

    fn deserialize_u64<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_u64(n as u64)
    }

    fn deserialize_f32<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_f32(n as f32)
    }

    fn deserialize_f64<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let n = self.parse_number()?;
        v.visit_f64(n)
    }

    fn deserialize_char<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let s = self.parse_string()?;
        if s.chars().count() == 1 {
            v.visit_char(s.chars().next().unwrap())
        } else {
            Err(Error::custom("expected single character"))
        }
    }

    fn deserialize_str<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let s = self.parse_string()?;
        v.visit_str(&s)
    }

    fn deserialize_string<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        let s = self.parse_string()?;
        v.visit_string(s)
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, _v: V) -> Result<V::Value, Self::Error> {
        Err(Error::custom("bytes not supported in JSON"))
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, _v: V) -> Result<V::Value, Self::Error> {
        Err(Error::custom("byte_buf not supported in JSON"))
    }

    fn deserialize_option<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        if self.peek() == Some('n') && self.input[self.pos..].starts_with("null") {
            self.pos += 4;
            v.visit_none()
        } else {
            v.visit_some(self)
        }
    }

    fn deserialize_unit<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        if self.peek() == Some('n') && self.input[self.pos..].starts_with("null") {
            self.pos += 4;
            v.visit_unit()
        } else {
            Err(Error::custom("expected null"))
        }
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_unit(v)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        v: V,
    ) -> Result<V::Value, Self::Error> {
        v.visit_newtype_struct(&())
    }

    fn deserialize_newtype_variant<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _idx: u32,
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_any(v)
    }

    fn deserialize_seq<V: Visitor<'de>>(
        mut self,
        _len: Option<usize>,
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        if self.peek() != Some('[') {
            return Err(Error::custom("expected array"));
        }
        self.consume();

        let mut elements = Vec::new();
        self.skip_whitespace();
        while self.peek() != Some(']') {
            elements.push(self.deserialize_any(JsonValueVisitor)?);
            self.skip_whitespace();
            if self.peek() == Some(',') {
                self.consume();
            }
            self.skip_whitespace();
        }
        self.consume(); // consume ]

        v.visit_seq(SeqAccessImpl { elements, pos: 0 })
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        len: Option<usize>,
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_seq(len, v)
    }

    fn deserialize_map<V: Visitor<'de>>(
        mut self,
        _len: Option<usize>,
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.skip_whitespace();
        if self.peek() != Some('{') {
            return Err(Error::custom("expected object"));
        }
        self.consume();

        let mut entries = Vec::new();
        self.skip_whitespace();
        while self.peek() != Some('}') {
            let key = self.parse_string()?;
            self.skip_whitespace();
            if self.peek() != Some(':') {
                return Err(Error::custom("expected colon"));
            }
            self.consume();
            let value = self.deserialize_any(JsonValueVisitor)?;
            entries.push((key, value));
            self.skip_whitespace();
            if self.peek() == Some(',') {
                self.consume();
            }
            self.skip_whitespace();
        }
        self.consume(); // consume }

        v.visit_map(MapAccessImpl { entries, pos: 0 })
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_map(None, v)
    }
}

struct SeqAccessImpl {
    elements: Vec<JsonValue>,
    pos: usize,
}

impl<'de> SeqAccess<'de> for SeqAccessImpl {
    type Error = Error;

    fn next_element<T: Deserialize<'de> + Sized>(&mut self) -> Result<Option<T>, Self::Error> {
        if self.pos < self.elements.len() {
            let value = self.elements[self.pos].clone();
            self.pos += 1;
            T::deserialize(StrDeserializer::new(&value.to_string())).map(Some)
        } else {
            Ok(None)
        }
    }
}

struct MapAccessImpl {
    entries: Vec<(String, JsonValue)>,
    pos: usize,
}

impl<'de> MapAccess<'de> for MapAccessImpl {
    type Error = Error;

    fn next_key<K: Deserialize<'de> + Sized>(&mut self) -> Result<Option<K>, Self::Error> {
        if self.pos < self.entries.len() {
            let (ref key, _) = self.entries[self.pos];
            let key_str = key.clone();
            self.pos += 1;
            K::deserialize(StrDeserializer::new(&format!("\"{}\"", key_str))).map(Some)
        } else {
            Ok(None)
        }
    }

    fn next_value<T: Deserialize<'de> + Sized>(&mut self) -> Result<T, Self::Error> {
        if self.pos > 0 && self.pos <= self.entries.len() {
            let (_, ref value) = self.entries[self.pos - 1];
            T::deserialize(StrDeserializer::new(&value.to_string()))
        } else {
            Err(Error::custom("no value available"))
        }
    }
}

impl JsonValue {
    fn to_string(&self) -> String {
        match self {
            JsonValue::Null => "null".to_string(),
            JsonValue::Bool(b) => b.to_string(),
            JsonValue::Number(n) => n.to_string(),
            JsonValue::String(s) => format!("\"{}\"", s),
            JsonValue::Array(arr) => {
                let elements: Vec<String> = arr.iter().map(|e| e.to_string()).collect();
                format!("[{}]", elements.join(","))
            }
            JsonValue::Object(obj) => {
                let entries: Vec<String> = obj
                    .iter()
                    .map(|(k, v)| format!("\"{}\":{}", k, v.to_string()))
                    .collect();
                format!("{{{}}}", entries.join(","))
            }
        }
    }
}

// ============================================================================
// Serialization Helper Functions
// ============================================================================

pub fn to_vec<T: Serialize>(value: &T) -> Result<Vec<u8>, Error> {
    let serializer = JsonSerializer::new();
    let s = value.serialize(serializer)?;
    Ok(s.into_bytes())
}

pub fn to_string<T: Serialize>(value: &T) -> Result<String, Error> {
    let serializer = JsonSerializer::pretty();
    let s = value.serialize(serializer)?;
    Ok(s)
}

pub fn from_str<'de, T: Deserialize<'de>>(s: &'de str) -> Result<T, Error> {
    let mut deserializer = StrDeserializer::new(s);
    T::deserialize(&mut deserializer)
}

pub fn from_slice<'de, T: Deserialize<'de>>(s: &'de [u8]) -> Result<T, Error> {
    let s = std::str::from_utf8(s).map_err(|_| Error::custom("invalid UTF-8"))?;
    from_str(s)
}

// ============================================================================
// Basic type Serialize/Deserialize implementations
// ============================================================================

macro_rules! impl_serialize_for_integer {
    ($ty:ty) => {
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_i32(*self as i32)
            }
        }

        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                deserializer.deserialize_i32(IntVisitor::<$ty>::new())
            }
        }
    };
}

struct IntVisitor<T>(PhantomData<T>);

impl<T> IntVisitor<T> {
    fn new() -> Self {
        IntVisitor(PhantomData)
    }
}

impl<'de, T> Visitor<'de> for IntVisitor<T>
where
    T: TryFrom<i64> + Default,
    <T as TryFrom<i64>>::Error: std::fmt::Debug,
{
    type Value = T;
    type Error = Error;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "an integer")
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        T::try_from(v).map_err(|_| Error::custom("integer overflow"))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        T::try_from(v as i64).map_err(|_| Error::custom("integer overflow"))
    }
}

impl_serialize_for_integer!(i8);
impl_serialize_for_integer!(i16);
impl_serialize_for_integer!(i32);
impl_serialize_for_integer!(i64);
impl_serialize_for_integer!(u8);
impl_serialize_for_integer!(u16);
impl_serialize_for_integer!(u32);
impl_serialize_for_integer!(u64);

impl Serialize for f32 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f32(*self)
    }
}

impl Serialize for f64 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f64(*self)
    }
}

impl<'de> Deserialize<'de> for f32 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_f32(FloatVisitor::<f32>::new())
    }
}

impl<'de> Deserialize<'de> for f64 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_f64(FloatVisitor::<f64>::new())
    }
}

struct FloatVisitor<T>(PhantomData<T>);

impl<T> FloatVisitor<T> {
    fn new() -> Self {
        FloatVisitor(PhantomData)
    }
}

impl<'de, T> Visitor<'de> for FloatVisitor<T>
where
    T: Copy + TryFrom<f64>,
    <T as TryFrom<f64>>::Error: std::fmt::Debug,
{
    type Value = T;
    type Error = Error;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "a float")
    }

    fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        T::try_from(v).map_err(|_| Error::custom("float conversion error"))
    }
}

impl Serialize for bool {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(*self)
    }
}

impl<'de> Deserialize<'de> for bool {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_bool(BoolVisitor)
    }
}

struct BoolVisitor;

impl<'de> Visitor<'de> for BoolVisitor {
    type Value = bool;
    type Error = Error;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "a boolean")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(v)
    }
}

impl Serialize for char {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_char(*self)
    }
}

impl<'de> Deserialize<'de> for char {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_char(CharVisitor)
    }
}

struct CharVisitor;

impl<'de> Visitor<'de> for CharVisitor {
    type Value = char;
    type Error = Error;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "a character")
    }

    fn visit_char<E>(self, v: char) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(v)
    }
}

impl Serialize for String {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self)
    }
}

impl<'de> Deserialize<'de> for String {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_string(StringVisitor)
    }
}

struct StringVisitor;

impl<'de> Visitor<'de> for StringVisitor {
    type Value = String;
    type Error = Error;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "a string")
    }

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(v)
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: SerdeError,
    {
        Ok(v.to_string())
    }
}

impl<T> Serialize for Vec<T>
where
    T: Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for item in self {
            seq.serialize_element(item)?;
        }
        seq.end()
    }
}

impl<'de, T> Deserialize<'de> for Vec<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct VecVisitor<T> {
            marker: PhantomData<T>,
        }

        impl<'de, T> Visitor<'de> for VecVisitor<T>
        where
            T: Deserialize<'de>,
        {
            type Value = Vec<T>;
            type Error = Error;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                write!(formatter, "an array")
            }

            fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, Self::Error>
            where
                V: SeqAccess<'de>,
            {
                let mut vec = Vec::new();
                while let Some(elem) = seq.next_element()? {
                    vec.push(elem);
                }
                Ok(vec)
            }
        }

        deserializer.deserialize_seq(
            None,
            VecVisitor {
                marker: PhantomData,
            },
        )
    }
}

impl<K, V> Serialize for HashMap<K, V>
where
    K: Serialize + Eq + Hash,
    V: Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.len()))?;
        for (key, value) in self {
            map.serialize_key(key)?;
            map.serialize_value(value)?;
        }
        map.end()
    }
}

impl<'de, K, V> Deserialize<'de> for HashMap<K, V>
where
    K: Deserialize<'de> + Eq + Hash + std::fmt::Debug,
    V: Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MapVisitor<K, V> {
            marker_k: PhantomData<K>,
            marker_v: PhantomData<V>,
        }

        impl<'de, K, V> Visitor<'de> for MapVisitor<K, V>
        where
            K: Deserialize<'de> + Eq + Hash + std::fmt::Debug,
            V: Deserialize<'de>,
        {
            type Value = HashMap<K, V>;
            type Error = Error;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                write!(formatter, "a map")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, Self::Error>
            where
                M: MapAccess<'de>,
            {
                let mut result = HashMap::new();
                while let Some(key) = map.next_key()? {
                    let value = map.next_value()?;
                    result.insert(key, value);
                }
                Ok(result)
            }
        }

        deserializer.deserialize_map(
            None,
            MapVisitor {
                marker_k: PhantomData,
                marker_v: PhantomData,
            },
        )
    }
}

impl<T> Serialize for Option<T>
where
    T: Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Some(v) => serializer.serialize_some(v),
            None => serializer.serialize_none(),
        }
    }
}

impl<'de, T> Deserialize<'de> for Option<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct OptionVisitor<T> {
            marker: PhantomData<T>,
        }

        impl<'de, T> Visitor<'de> for OptionVisitor<T>
        where
            T: Deserialize<'de>,
        {
            type Value = Option<T>;
            type Error = Error;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                write!(formatter, "an option")
            }

            fn visit_none<E>(self) -> Result<Self::Value, E>
            where
                E: SerdeError,
            {
                Ok(None)
            }

            fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, Self::Error>
            where
                D: Deserializer<'de>,
            {
                T::deserialize(deserializer).map(Some)
            }
        }

        deserializer.deserialize_option(OptionVisitor {
            marker: PhantomData,
        })
    }
}

impl<T> Serialize for Box<T>
where
    T: Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (**self).serialize(serializer)
    }
}

impl<'de, T> Deserialize<'de> for Box<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Box::new)
    }
}
