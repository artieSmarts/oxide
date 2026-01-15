//! Module definition for WebAssembly binary format

pub mod imports;
pub mod module;
pub mod sections;
pub mod types;

pub use module::Module;
