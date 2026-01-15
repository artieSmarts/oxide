//! Smart format selection logic for Oxide Code Mapping System
//!
//! Decides optimal output format (TOON vs JSON) based on data structure:
//! - TOON: Best for tabular arrays (symbol lists, change logs)
//! - JSON: Best for nested/hierarchical structures (module trees, metadata)

use super::{parser::SymbolType, toon::ToonValue};

/// Output format types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutputFormat {
    Toon,
    Json,
}

/// Data structure complexity classification
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StructureComplexity {
    /// Uniform tabular data (ideal for TOON)
    Tabular,

    /// Mixed uniform and nested structures
    SemiUniform,

    /// Deeply nested/hierarchical (use JSON)
    Nested,

    /// Sparse adjacency matrix (use TOON)
    Sparse,
}

/// Format selection strategy
pub struct FormatSelector {
    token_limit: usize,
    toon_preference: bool,
}

impl FormatSelector {
    pub fn new() -> Self {
        Self {
            token_limit: 1_000_000,
            toon_preference: true,
        }
    }

    pub fn with_token_limit(limit: usize) -> Self {
        Self {
            token_limit: limit,
            toon_preference: true,
        }
    }

    pub fn prefer_json(&mut self) -> &mut Self {
        self.toon_preference = false;
        self
    }

    pub fn prefer_toon(&mut self) -> &mut Self {
        self.toon_preference = true;
        self
    }

    pub fn select_format_for_symbols(
        &self,
        symbol_count: usize,
        max_nesting_depth: usize,
    ) -> OutputFormat {
        let complexity = Self::analyze_symbol_list_complexity(symbol_count, max_nesting_depth);

        match complexity {
            StructureComplexity::Tabular if self.toon_preference => OutputFormat::Toon,
            StructureComplexity::Sparse if self.toon_preference => OutputFormat::Toon,
            _ => OutputFormat::Json,
        }
    }

    pub fn select_format_for_changes(&self, change_count: usize) -> OutputFormat {
        if self.toon_preference && change_count > 10 {
            OutputFormat::Toon
        } else {
            OutputFormat::Json
        }
    }

    pub fn select_format_for_metadata(&self, has_nested_objects: bool) -> OutputFormat {
        if self.toon_preference && !has_nested_objects {
            OutputFormat::Toon
        } else {
            OutputFormat::Json
        }
    }

    fn analyze_symbol_list_complexity(
        symbol_count: usize,
        max_nesting_depth: usize,
    ) -> StructureComplexity {
        if max_nesting_depth == 0 && symbol_count > 5 {
            StructureComplexity::Tabular
        } else if max_nesting_depth == 1 && symbol_count > 10 {
            StructureComplexity::SemiUniform
        } else if max_nesting_depth >= 3 {
            StructureComplexity::Nested
        } else {
            StructureComplexity::Sparse
        }
    }

    pub fn estimate_token_savings(
        &self,
        format: OutputFormat,
        symbol_count: usize,
        use_toon: bool,
    ) -> (usize, usize) {
        if !use_toon {
            let json_tokens = symbol_count * 120;
            return (json_tokens, 0);
        }

        let json_tokens = symbol_count * 120;
        let toon_tokens = symbol_count * 72;

        (json_tokens, json_tokens - toon_tokens)
    }

    pub fn get_format_description(&self, format: OutputFormat) -> &'static str {
        match format {
            OutputFormat::Toon => "TOON (tabular, 40% token savings)",
            OutputFormat::Json => "JSON (nested structures, universal)",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_toon_for_tabular() {
        let selector = FormatSelector::new();
        let format = selector.select_format_for_symbols(100, 0);
        assert_eq!(format, OutputFormat::Toon);
    }

    #[test]
    fn test_select_json_for_nested() {
        let selector = FormatSelector::new();
        let format = selector.select_format_for_symbols(50, 4);
        assert_eq!(format, OutputFormat::Json);
    }

    #[test]
    fn test_estimate_token_savings() {
        let selector = FormatSelector::new();
        let (original, savings) = selector.estimate_token_savings(OutputFormat::Toon, 100, true);
        assert_eq!(original, 12000);
        assert_eq!(savings, 4800);
    }

    #[test]
    fn test_prefer_json() {
        let mut selector = FormatSelector::new();
        selector.prefer_json();
        let format = selector.select_format_for_symbols(100, 0);
        assert_eq!(format, OutputFormat::Json);
    }
}
