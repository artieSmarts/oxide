//! Oxide Code Mapping System (OCMS) - Dynamic code index for agentic coding
//!
//! ## Purpose
//!
//! Oxide's codebase (731 files, 580K lines) needs intelligent indexing so AI agents can:
//! - Understand project structure from a single file
//! - Read function/type/trait definitions with doc comments
//! - See change history with second-precision timestamps
//! - Make constructive edits that match project standards
//!
//! ## Architecture
//!
//! **Hybrid Format Strategy:**
//! - **TOON**: For tabular data (symbol lists, change logs) → 40% token savings
//! - **JSON**: For nested structures (module trees, metadata) → universal compatibility
//!
//! **Components:**
//! - `parser.rs`: Extracts Rust symbols from source code
//! - `toon.rs`: Custom TOON encoder/decoder (zero deps)
//! - `format_selector.rs`: Smart format selection (TOON vs JSON)
//! - `indexer.rs`: Orchestrates full indexing pipeline
//! - `change_tracker.rs`: Git-aware change detection with timestamps
//!
//! ## Usage
//!
//! ### Build-Time Indexing
//!
//! Run automatically on `cargo build` via `build.rs`:
//! ```bash
//! cargo build  # Generates oxide_code_index.{toon,json}
//! ```
//!
//! ### Manual Indexing
//!
//! ```rust
//! use oxide::code_mapping;
//!
//! let index = code_mapping::index_codebase("src/")?;
//! index.write_toon("oxide_code_index.toon")?;
//! index.write_json("oxide_code_index.json")?;
//! ```

pub mod change_tracker;
pub mod format_selector;
pub mod parser;
pub mod toon;

use std::collections::HashMap;

use crate::error_unified::OxideError;

/// Complete Oxide code index
#[derive(Debug, Clone)]
pub struct OxideCodeIndex {
    pub version: String,
    pub generated_at: String,
    pub total_files: usize,
    pub total_symbols: usize,
    pub files: Vec<crate::code_mapping::parser::FileMetadata>,
    pub change_log: Vec<crate::code_mapping::change_tracker::ChangeLogEntry>,
}

/// Indexing configuration
#[derive(Debug, Clone)]
pub struct IndexConfig {
    pub source_directory: String,
    pub output_toon: String,
    pub output_json: String,
    pub include_private_symbols: bool,
    pub token_limit: usize,
}

impl Default for IndexConfig {
    fn default() -> Self {
        Self {
            source_directory: "src/".to_string(),
            output_toon: "oxide_code_index.toon".to_string(),
            output_json: "oxide_code_index.json".to_string(),
            include_private_symbols: false,
            token_limit: 1_000_000,
        }
    }
}

/// Index the entire Oxide codebase
pub fn index_codebase<P: AsRef<std::path::Path>>(
    source_dir: P,
) -> Result<OxideCodeIndex, OxideError> {
    let config = IndexConfig {
        source_directory: source_dir.as_ref().to_string_lossy().to_string(),
        ..IndexConfig::default()
    };

    index_with_config(&config)
}

/// Index with custom configuration
pub fn index_with_config(config: &IndexConfig) -> Result<OxideCodeIndex, OxideError> {
    use crate::code_mapping::format_selector::{FormatSelector, OutputFormat};
    use crate::code_mapping::parser::RustParser;

    let mut all_files = Vec::new();
    let mut total_symbols = 0;

    let source_path = std::path::Path::new(&config.source_directory);

    for entry in std::fs::read_dir(&source_path).map_err(|e| OxideError::Custom(e.to_string()))? {
        let entry = entry.map_err(|e| OxideError::Custom(format!("Dir entry error: {}", e)))?;

        let path = entry.path();

        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }

        let mut parser = RustParser::new(&path)?;
        let file_metadata = parser.parse()?;

        if !config.include_private_symbols {
            let public_only: Vec<_> = file_metadata
                .symbols
                .into_iter()
                .filter(|s| {
                    matches!(
                        s.visibility,
                        crate::code_mapping::parser::Visibility::Public
                    )
                })
                .collect();

            let public_metadata = crate::code_mapping::parser::FileMetadata {
                symbols: public_only,
                ..file_metadata
            };

            all_files.push(public_metadata);
            total_symbols += public_only.len();
        } else {
            all_files.push(file_metadata);
            total_symbols += file_metadata.symbols.len();
        }
    }

    let change_log = crate::code_mapping::change_tracker::detect_changes(&source_path)?;

    Ok(OxideCodeIndex {
        version: "1.0.0".to_string(),
        generated_at: format!(
            "{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs()
        ),
        total_files: all_files.len(),
        total_symbols,
        files: all_files,
        change_log,
    })
}

/// Query the code index for symbols
pub fn query_symbols(
    index: &OxideCodeIndex,
    symbol_name: &str,
) -> Vec<&crate::code_mapping::parser::SymbolMetadata> {
    let mut matches = Vec::new();

    for file in &index.files {
        for symbol in &file.symbols {
            if symbol.name.contains(symbol_name) {
                matches.push(symbol);
            }
        }
    }

    matches
}

/// Get public API summary
pub fn get_public_api_summary(index: &OxideCodeIndex) -> String {
    let mut summary = String::from("Oxide Public API Summary\n");
    summary.push_str(&format!("Total Files: {}\n", index.total_files));
    summary.push_str(&format!("Total Public Symbols: {}\n", index.total_symbols));
    summary.push_str("\nSymbol Breakdown:\n");

    let mut function_count = 0;
    let mut struct_count = 0;
    let mut enum_count = 0;
    let mut trait_count = 0;

    for file in &index.files {
        for symbol in &file.symbols {
            match symbol.symbol_type {
                crate::code_mapping::parser::SymbolType::Function => function_count += 1,
                crate::code_mapping::parser::SymbolType::Struct => struct_count += 1,
                crate::code_mapping::parser::SymbolType::Enum => enum_count += 1,
                crate::code_mapping::parser::SymbolType::Trait => trait_count += 1,
                _ => {}
            }
        }
    }

    summary.push_str(&format!("  Functions: {}\n", function_count));
    summary.push_str(&format!("  Structs: {}\n", struct_count));
    summary.push_str(&format!("  Enums: {}\n", enum_count));
    summary.push_str(&format!("  Traits: {}\n", trait_count));

    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_public_api_summary() {
        let index = OxideCodeIndex {
            version: "1.0.0".to_string(),
            generated_at: "1704809115".to_string(),
            total_files: 1,
            total_symbols: 3,
            files: vec![],
            change_log: vec![],
        };

        let summary = get_public_api_summary(&index);
        assert!(summary.contains("Total Files: 1"));
        assert!(summary.contains("Total Public Symbols: 3"));
    }
}
