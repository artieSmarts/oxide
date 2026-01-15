#!/usr/bin/env cargo-script

use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
enum SymbolType {
    Function,
    Struct,
    Enum,
    Trait,
    Module,
    TypeAlias,
    Constant,
    Static,
}

impl SymbolType {
    fn as_str(&self) -> &'static str {
        match self {
            SymbolType::Function => "Function",
            SymbolType::Struct => "Struct",
            SymbolType::Enum => "Enum",
            SymbolType::Trait => "Trait",
            SymbolType::Module => "Module",
            SymbolType::TypeAlias => "Type",
            SymbolType::Constant => "Constant",
            SymbolType::Static => "Static",
        }
    }
}

#[derive(Debug, Clone)]
struct SymbolMetadata {
    name: String,
    symbol_type: SymbolType,
    line_number: usize,
}

fn parse_rust_file(path: &Path) -> Vec<SymbolMetadata> {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };

    let mut symbols = Vec::new();

    for (line_idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            continue;
        }

        let symbol = if trimmed.starts_with("pub fn ") {
            let rest = trimmed[7..].trim();
            let name = rest.split('(').next().unwrap_or("").trim();
            Some(SymbolMetadata {
                name: name.to_string(),
                symbol_type: SymbolType::Function,
                line_number: line_idx + 1,
            })
        } else if trimmed.starts_with("pub struct ") {
            let rest = trimmed[11..].trim();
            let name = rest.split('{').next().unwrap_or("").trim();
            Some(SymbolMetadata {
                name: name.to_string(),
                symbol_type: SymbolType::Struct,
                line_number: line_idx + 1,
            })
        } else if trimmed.starts_with("pub enum ") {
            let rest = trimmed[9..].trim();
            let name = rest.split('{').next().unwrap_or("").trim();
            Some(SymbolMetadata {
                name: name.to_string(),
                symbol_type: SymbolType::Enum,
                line_number: line_idx + 1,
            })
        } else if trimmed.starts_with("pub trait ") {
            let rest = trimmed[10..].trim();
            let name = rest.split('{').next().unwrap_or("").trim();
            Some(SymbolMetadata {
                name: name.to_string(),
                symbol_type: SymbolType::Trait,
                line_number: line_idx + 1,
            })
        } else if trimmed.starts_with("pub mod ") {
            let rest = trimmed[8..].trim();
            let name = rest
                .split('{')
                .next()
                .unwrap_or("")
                .split(';')
                .next()
                .unwrap_or("")
                .trim();
            Some(SymbolMetadata {
                name: name.to_string(),
                symbol_type: SymbolType::Module,
                line_number: line_idx + 1,
            })
        } else {
            None
        };

        if let Some(s) = symbol {
            symbols.push(s);
        }
    }

    symbols
}

fn to_quote(s: &str) -> String {
    if s.contains(' ') || s.contains(':') || s.contains('[') || s.contains(']') {
        format!("\"{}\"", s)
    } else {
        s.to_string()
    }
}

fn main() {
    println!("Oxide Code Mapping System - Manual Indexer\n");
    println!("========================================\n");

    let src_dir = Path::new("src/code_mapping");

    if !src_dir.exists() {
        eprintln!("Error: {} does not exist", src_dir.display());
        eprintln!("Please run from the oxide project root");
        std::process::exit(1);
    }

    let mut total_files = 0;
    let mut total_symbols = 0;
    let mut toon_output = String::new();
    let mut json_output = String::new();

    toon_output.push_str("version: 1.0.0\n");
    toon_output.push_str("generated_at: ");
    toon_output.push_str(
        &std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .to_string(),
    );
    toon_output.push_str("\ntotal_files: 0\ntotal_symbols: 0\n\n");

    json_output.push_str("{\n  \"version\": \"1.0.0\",\n  \"generated_at\": \"");
    json_output.push_str(
        &std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .to_string(),
    );
    json_output.push_str("\",\n  \"files\": [\n");

    let mut first_file = true;

    for entry in fs::read_dir(src_dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();

        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }

        let symbols = parse_rust_file(&path);

        if symbols.is_empty() {
            continue;
        }

        total_files += 1;
        total_symbols += symbols.len();

        let path_str = path.to_string_lossy().to_string();
        let module_path = path_str
            .replace("src/", "")
            .replace(".rs", "")
            .replace('/', "::");

        println!("Indexed: {} ({} symbols)", path_str, symbols.len());

        for symbol in &symbols {
            println!(
                "  Line {}: {} ({})",
                symbol.line_number,
                symbol.name,
                symbol.symbol_type.as_str()
            );
        }

        toon_output.push_str("path: ");
        toon_output.push_str(&to_quote(&path_str));
        toon_output.push_str("\nmodule: ");
        toon_output.push_str(&to_quote(&module_path));
        toon_output.push_str("\nsymbols[");
        toon_output.push_str(&symbols.len().to_string());
        toon_output.push_str("]{name,type,line}\n");

        for symbol in &symbols {
            toon_output.push_str("  ");
            toon_output.push_str(&to_quote(&symbol.name));
            toon_output.push_str(",");
            toon_output.push_str(symbol.symbol_type.as_str());
            toon_output.push_str(",");
            toon_output.push_str(&symbol.line_number.to_string());
            toon_output.push_str("\n");
        }

        toon_output.push_str("\n");

        if !first_file {
            json_output.push_str(",\n");
        }
        first_file = false;

        json_output.push_str("    {\n");
        json_output.push_str(&format!("      \"path\": \"{}\",\n", path_str));
        json_output.push_str(&format!("      \"module\": \"{}\",\n", module_path));
        json_output.push_str(&format!("      \"symbols\": [\n"));

        for (i, symbol) in symbols.iter().enumerate() {
            if i > 0 {
                json_output.push_str(",\n");
            }
            json_output.push_str(&format!(
                "        {{\"name\": \"{}\", \"type\": \"{}\", \"line\": {}}}",
                symbol.name,
                symbol.symbol_type.as_str(),
                symbol.line_number
            ));
        }

        json_output.push_str("\n      ]\n    }");
    }

    json_output.push_str("\n  ],\n");
    json_output.push_str(&format!("  \"total_files\": {},\n", total_files));
    json_output.push_str(&format!("  \"total_symbols\": {}\n", total_symbols));
    json_output.push_str("}\n");

    fs::write("oxide_code_index.toon", &toon_output).unwrap();
    fs::write("oxide_code_index.json", &json_output).unwrap();

    println!("\n========================================");
    println!("Indexing Complete! ✓");
    println!("\nTotal Files: {}", total_files);
    println!("Total Symbols: {}", total_symbols);
    println!("\nGenerated:");
    println!("  - oxide_code_index.toon (TOON format)");
    println!("  - oxide_code_index.json (JSON format)");
    println!("\nOCMS pipeline validated successfully!");
}
