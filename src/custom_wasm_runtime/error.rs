//! Error types for WebAssembly runtime
//!
use std::fmt;

/// Custom WASM runtime error types
#[derive(Debug, Clone)]
pub enum WasmError {
    ParseError(String),
    ValidationError(String),
    RuntimeError(String),
    MemoryError(String),
    IoError(String),
    InvalidState(String),
    CompileError(String),
    MemoryAccessError(String),
    TableError(String),
    OutOfBounds,
    TruncatedData,
    InvalidInstruction(String),
    Trap(String),
    SecurityError(String),
    StackOverflow,
    InvalidValue(String),
    FunctionError(String),
    TypeError(String),
    StackError(String),
    ControlError(String),
    LocalError(String),
    GlobalError(String),
    InstructionError(String),
}

impl std::fmt::Display for WasmError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            WasmError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            WasmError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            WasmError::RuntimeError(msg) => write!(f, "Runtime error: {}", msg),
            WasmError::MemoryError(msg) => write!(f, "Memory error: {}", msg),
            WasmError::IoError(msg) => write!(f, "IO error: {}", msg),
            WasmError::InvalidState(msg) => write!(f, "Invalid state: {}", msg),
            WasmError::CompileError(msg) => write!(f, "Compile error: {}", msg),
            WasmError::MemoryAccessError(msg) => write!(f, "Memory access error: {}", msg),
            WasmError::TableError(msg) => write!(f, "Table error: {}", msg),
            WasmError::OutOfBounds => write!(f, "Out of bounds access"),
            WasmError::TruncatedData => write!(f, "Truncated data"),
            WasmError::InvalidInstruction(msg) => write!(f, "Invalid instruction: {}", msg),
            WasmError::Trap(msg) => write!(f, "Trap: {}", msg),
            WasmError::SecurityError(msg) => write!(f, "Security error: {}", msg),
            WasmError::StackOverflow => write!(f, "Stack overflow"),
            WasmError::InvalidValue(msg) => write!(f, "Invalid value: {}", msg),
            WasmError::FunctionError(msg) => write!(f, "Function error: {}", msg),
            WasmError::TypeError(msg) => write!(f, "Type error: {}", msg),
            WasmError::StackError(msg) => write!(f, "Stack error: {}", msg),
            WasmError::ControlError(msg) => write!(f, "Control error: {}", msg),
            WasmError::LocalError(msg) => write!(f, "Local error: {}", msg),
            WasmError::GlobalError(msg) => write!(f, "Global error: {}", msg),
            WasmError::InstructionError(msg) => write!(f, "Instruction error: {}", msg),
        }
    }
}

impl std::error::Error for WasmError {}

/// Runtime error alias for compatibility
pub type WasmRuntimeError = WasmError;

/// Result type for WASM operations
pub type WasmResult<T> = Result<T, WasmError>;
