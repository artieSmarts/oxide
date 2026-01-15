//! WebAssembly sections

use crate::error_unified::{OxideError, OxideResult};
use std::io::Read;

/// Read varuint7 from reader
/// Based on WebAssembly specification Section 1.5.1
pub fn read_varuint7<R: Read>(reader: &mut R) -> OxideResult<u8> {
    let mut result = 0u8;
    let mut shift = 0;

    loop {
        let mut byte = [0u8; 1];
        reader
            .read_exact(&mut byte)
            .map_err(|_| OxideError::Network("Failed to read varuint7 byte".to_string()))?;

        let byte_val = byte[0];
        result |= (byte_val & 0x7f) << shift;

        if (byte_val & 0x80) == 0 {
            break;
        }

        shift += 7;
        if shift >= 21 {
            return Err(OxideError::Network("varuint7 overflow".to_string()));
        }
    }

    Ok(result)
}

/// Read varuint32 from reader
/// Based on WebAssembly specification Section 1.5.1
pub fn read_varuint32<R: Read>(reader: &mut R) -> OxideResult<u32> {
    let mut result = 0u32;
    let mut shift = 0;

    loop {
        let mut byte = [0u8; 1];
        reader
            .read_exact(&mut byte)
            .map_err(|_| OxideError::Network("Failed to read varuint32 byte".to_string()))?;

        let byte_val = byte[0];
        result |= ((byte_val & 0x7f) as u32) << shift;

        if (byte_val & 0x80) == 0 {
            break;
        }

        shift += 7;
        if shift >= 32 {
            return Err(OxideError::Network("varuint32 overflow".to_string()));
        }
    }

    Ok(result)
}

#[derive(Debug, Clone)]
pub struct TableSection {
    pub tables: Vec<TableType>,
}

#[derive(Debug, Clone)]
pub struct TableType {
    pub limits: crate::custom_wasm_runtime::binary_format::types::Limits,
    pub elem_type: ElementType,
}

#[derive(Debug, Clone)]
pub enum ElementType {
    FuncRef,
}

#[derive(Debug, Clone)]
pub struct ElementSection {
    pub offset: u32,
    pub elements: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct DataSection {
    pub memory_index: u32,
    pub offset: u32,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct ExportSection {
    pub name: String,
    pub kind: ExportKind,
    pub index: u32,
}

#[derive(Debug, Clone)]
pub enum ExportKind {
    Func,
    Table,
    Mem,
    Global,
}
