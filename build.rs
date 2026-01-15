//! Minimal OCMS build script - No types, just direct operations

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    if std::env::var("OCMS_SKIP_INDEX").is_ok() {
        println!("cargo:warning=OCMS: Skipping code index (OCMS_SKIP_INDEX set)");
        return;
    }

    let src_dir = PathBuf::from("src");
    let out_dir =
        PathBuf::from(std::env::var("OUT_DIR").unwrap_or("target/debug/build".to_string()));

    let mut file_count = 0;
    let mut symbol_count = 0;
    let mut toon_content = String::new();

    toon_content.push_str("version: 1.0.0\n");
    toon_content.push_str("generated_at: ");
    toon_content.push_str(&format!(
        "{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    ));
    toon_content.push_str("\n\ntotal_files: 0\n");
    toon_content.push_str("total_symbols: 0\n\n");

    for entry in std::fs::read_dir(&src_dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();

        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }

        let path_str = path.to_string_lossy().to_string();
        let symbols = match parse_rust_file(&path) {
            Some(s) => s,
            None => continue,
        };

        if symbols.is_empty() {
            continue;
        }

        file_count += 1;
        symbol_count += symbols.len();

        toon_content.push_str("path: ");
        toon_content.push_str(&path_str);
        toon_content.push('\n');
        toon_content.push_str("module: ");
        toon_content.push_str(
            &path_str
                .replace("src/", "")
                .replace(".rs", "")
                .replace("/", "::"),
        );
        toon_content.push_str("\n");
        toon_content.push_str("symbols[");
        toon_content.push_str(&format!("{}", symbols.len()));
        toon_content.push_str("]{name,type,line}\n");

        for s in symbols {
            toon_content.push_str("  ");
            toon_content.push_str(&s.name);
            toon_content.push_str(",");
            toon_content.push_str(&s.symbol_type);
            toon_content.push_str(",");
            toon_content.push_str(&s.line_number.to_string());
            toon_content.push_str("\n");
        }

        toon_content.push_str("\n");
    }

    let toon_path = out_dir.join("oxide_code_index.toon");

    fs::write(&toon_path, toon_content).expect("Failed to write TOON file");

    println!(
        "cargo:warning=OCMS: Generated TOON index: {} files, {} symbols",
        file_count, symbol_count
    );
}

fn parse_rust_file(path: &std::path::Path) -> Option<Vec<Symbol>> {
    let content = std::fs::read_to_string(&path).ok()?;
    let mut symbols = Vec::new();

    for (line_idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with("pub fn ") {
            if let Some(name) = trimmed[7..].split('(').next() {
                symbols.push(Symbol {
                    name: name.trim().to_string(),
                    symbol_type: "Function",
                    line_number: line_idx + 1,
                    signature: None,
                });
            }
        } else if trimmed.starts_with("pub struct ") {
            if let Some(name) = trimmed[11..].split('{').next() {
                symbols.push(Symbol {
                    name: name.trim().to_string(),
                    symbol_type: "Struct",
                    line_number: line_idx + 1,
                    signature: None,
                });
            }
        }
    }

    if symbols.is_empty() {
        None
    } else {
        Some(symbols)
    }
}

struct Symbol {
    name: String,
    symbol_type: &'static str,
    line_number: usize,
    signature: Option<String>,
}
