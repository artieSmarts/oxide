//! WebAssembly types

#[derive(Debug, Clone)]
pub struct ValueType {
    pub kind: ValueKind,
}

impl Default for ValueType {
    fn default() -> Self {
        ValueType {
            kind: ValueKind::default(),
        }
    }
}

impl ValueType {
    /// Convert from byte value
    pub fn from_byte(byte: u8) -> Option<Self> {
        let kind = match byte {
            0x7F => ValueKind::I32,
            0x7E => ValueKind::I64,
            0x7D => ValueKind::F32,
            0x7C => ValueKind::F64,
            _ => return None,
        };
        Some(ValueType { kind })
    }

    /// Convert to byte value
    pub fn to_byte(&self) -> u8 {
        match self.kind {
            ValueKind::I32 => 0x7F,
            ValueKind::I64 => 0x7E,
            ValueKind::F32 => 0x7D,
            ValueKind::F64 => 0x7C,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub enum ValueKind {
    #[default]
    I32,
    I64,
    F32,
    F64,
}

#[derive(Debug, Clone)]
pub struct MemoryType {
    pub limits: Limits,
}

#[derive(Debug, Clone)]
pub struct Limits {
    pub min: u32,
    pub max: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct TableType {
    pub limits: Limits,
    pub elem_type: ElementType,
}

#[derive(Debug, Clone)]
pub enum ElementType {
    FuncRef,
}

// Type alias for compatibility
extern crate alloc;
use alloc::vec::Vec;

/// Element type enum (alias for compatibility)
pub type ElemType = ElementType;

impl ElementType {
    /// Convert from byte value
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0x70 => Some(ElementType::FuncRef),
            _ => None,
        }
    }

    /// Convert to byte value
    pub fn to_byte(&self) -> u8 {
        match self {
            ElementType::FuncRef => 0x70,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GlobalType {
    pub value_type: ValueType,
    pub mutability: bool,
}

#[derive(Debug, Clone)]
pub struct FuncType {
    pub params: Vec<ValueType>,
    pub results: Vec<ValueType>,
}

impl FuncType {
    /// Create a new function type with empty parameters and results
    pub fn new() -> Self {
        FuncType {
            params: Vec::new(),
            results: Vec::new(),
        }
    }

    /// Create a function type with specified parameters and results
    pub fn with_params_results(params: Vec<ValueType>, results: Vec<ValueType>) -> Self {
        FuncType { params, results }
    }

    /// Get the number of parameters
    pub fn params_len(&self) -> u32 {
        self.params.len() as u32
    }

    /// Get the number of results
    pub fn results_len(&self) -> u32 {
        self.results.len() as u32
    }
}
