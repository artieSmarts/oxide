//! # Oxide Shader Compilation Pipeline
//!
//! A comprehensive shader compilation system that provides unified compilation
//! from WGSL source to platform-specific shader formats, with advanced features
//! for October 2025 including subgroup operations, cooperative vectors, and work graphs.
//!
//! ## Features
//!
//! - **Unified Interface**: Single API for compiling WGSL to SPIR-V, MSL, DXIL
//! - **Naga Integration**: Uses naga for parsing and validation with custom extensions
//! - **Platform Optimization**: Backend-specific optimization passes
//! - **Variant Caching**: Intelligent caching of shader variants for performance
//! - **Advanced Features**: Support for subgroup ops, cooperative vectors, work graphs
//! - **Hot Reloading**: Development workflow support with live shader updates
//! - **Comprehensive Diagnostics**: Detailed error reporting for compilation failures

pub mod cache;
pub mod d3d12;
pub mod diagnostics;
pub mod formal_verification;
pub mod hot_reload;
pub mod interface;
pub mod metal;
pub mod naga_ext;
pub mod optimization;
pub mod security;
pub mod validation;
pub mod vulkan;

// Re-export main types
pub use cache::ShaderCache;
pub use diagnostics::{CompilationError, Diagnostic, DiagnosticLevel};
pub use hot_reload::HotReloader;
pub use interface::{CompileRequest, CompileResult, ShaderCompiler, ShaderTarget};

// Internal modules
mod extensions;
mod platform;
