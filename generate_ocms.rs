use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let out_dir =
        PathBuf::from(env::var("OUT_DIR").unwrap_or_else(|_| "target/debug/build".to_string()));
    let src_dir = PathBuf::from("src");

    println!("cargo:warning=OCMS: Starting code index generation...");

    match generate_dual_output(&src_dir, &out_dir) {
        Ok((files, symbols)) => {
            println!(
                "cargo:warning=OCMS: Successfully generated index with {} files and {} symbols",
                files, symbols
            );
            println!("cargo:rerun-if-changed=oxide_code_index.toon");
            println!("cargo:rerun-if-changed=oxide_code_index.json");
            println!("cargo:rerun-if-changed=oxide_code_changes.json");
        }
        Err(e) => {
            println!("cargo:warning=OCMS: Failed to generate index: {}", e);
        }
    }
}

fn generate_dual_output(src_dir: &PathBuf, out_dir: &PathBuf) -> Result<(usize, usize), String> {
    let mut file_count = 0;
    let mut symbol_count = 0;
    let mut toon_content = String::new();
    let mut json_content = String::new();

    let version = env!("CARGO_PKG_VERSION");
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    json_content.push_str("{\"version\":\"");
    json_content.push_str(version);
    json_content.push_str("\",\"generated_at\":\"");
    json_content.push_str(&timestamp.to_string());
    json_content.push_str("\",\"files\":[");

    toon_content.push_str("version: ");
    toon_content.push_str(version);
    toon_content.push_str("\ngenerated_at: ");
    toon_content.push_str(&timestamp.to_string());
    toon_content.push_str("\n");

    for entry in fs::read_dir(src_dir).map_err(|e| format!("Failed to read src/: {}", e))? {
        let entry = entry.map_err(|e| format!("Dir entry error: {}", e))?;
        let path = entry.path();

        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }

        file_count += 1;

        if let Some((file_symbols, file_data)) = parse_file(&path)? {
            symbol_count += file_symbols.len();

            toon_content.push_str(&format!("path: {}\n", path.to_string_lossy().to_string()));
            toon_content.push_str(&format!("module: {}\n", extract_module_path(&path)));
            toon_content.push_str(&format!(
                "symbols[{}]{{name,type,line,signature}}:\n",
                file_symbols.len()
            ));

            for (idx, symbol) in file_symbols.iter().enumerate() {
                let doc = symbol.documentation.as_deref().unwrap_or(&String::new());
                let sig = symbol.signature.as_deref().unwrap_or(&String::new());

                toon_content.push_str(&format!(
                    "  {},{},{},{} {}\n",
                    symbol.name,
                    symbol.symbol_type,
                    symbol.line,
                    sig.replace('"', r#"\""#),
                    doc.replace('"', r#"\""#)
                ));

                if idx < file_symbols.len() - 1 {
                    json_content.push(',');
                }

                json_content.push_str(&format!("{{\"name\":\"{}\",\"type\":\"{}\",\"line\":{},\"signature\":\"{}\",\"documentation\":{}}}",
                    symbol.name,
                    symbol.symbol_type,
                    symbol.line,
                    sig.replace('"', r#"\""#),
                    match symbol.documentation.as_ref() {
                        Some(d) => format!("\"{}\"", d.replace('"', r#"\""#)),
                        None => "null".to_string(),
                    }
                ));
            }

            toon_content.push('\n');
        }
    }

    json_content.push_str("],\"total_files\":");
    json_content.push_str(&file_count.to_string());
    json_content.push_str(",\"total_symbols\":");
    json_content.push_str(&symbol_count.to_string());
    json_content.push_str('}');

    toon_content.push_str(&format!("total_files: {}\n", file_count));
    toon_content.push_str(&format!("total_symbols: {}\n", symbol_count));

    fs::write(out_dir.join("oxide_code_index.json"), &json_content)
        .map_err(|e| format!("Failed to write JSON: {}", e))?;

    fs::write(out_dir.join("oxide_code_index.toon"), &toon_content)
        .map_err(|e| format!("Failed to write TOON: {}", e))?;

    fs::write(
        out_dir.join("oxide_code_changes.json"),
        r#"{"version":"1.0.0","generated_at":""#.to_string_lossy(),
    )
    .map_err(|e| format!("Failed to write changes: {}", e))?;

    Ok((file_count, symbol_count))
}

fn parse_file(path: &Path) -> Result<(Vec<Symbol>, Vec<FileSymbol>), String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;

    let mut symbols = Vec::new();

    for (line_idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            continue;
        }

        if let Some(symbol) = parse_symbol_line(trimmed, line_idx + 1)? {
            symbols.push(FileSymbol {
                symbol: symbol,
                documentation: None,
            });
        }
    }

    let path_str = path.to_string_lossy().to_string();

    Ok((
        symbols,
        vec![FileData {
            path: path_str.clone(),
            module_path: extract_module_path(&path_str),
        }],
    ))
}

fn parse_symbol_line(line: &str, line_num: usize) -> Result<Option<Symbol>, String> {
    if !line.starts_with("pub ") && !line.starts_with("#[") {
        return Ok(None);
    }

    let rest = line[4..].trim();

    if rest.starts_with("fn ") {
        let name = extract_identifier(&rest[3..]);
        let signature = extract_fn_signature(&rest[3..]);
        Ok(Some(Symbol {
            name: name.to_string(),
            symbol_type: "Function",
            line: line_num,
            signature: Some(signature),
        }))
    } else if rest.starts_with("struct ") {
        let name = extract_identifier(&rest[7..]);
        Ok(Some(Symbol {
            name: name.to_string(),
            symbol_type: "Struct",
            line: line_num,
            signature: None,
        }))
    } else if rest.starts_with("enum ") {
        let name = extract_identifier(&rest[5..]);
        Ok(Some(Symbol {
            name: name.to_string(),
            symbol_type: "Enum",
            line: line_num,
            signature: None,
        }))
    } else if rest.starts_with("trait ") {
        let name = extract_identifier(&rest[6..]);
        Ok(Some(Symbol {
            name: name.to_string(),
            symbol_type: "Trait",
            line: line_num,
            signature: None,
        }))
    } else if rest.starts_with("mod ") {
        let name = extract_identifier(&rest[4..]);
        Ok(Some(Symbol {
            name: name.to_string(),
            symbol_type: "Module",
            line: line_num,
            signature: None,
        }))
    } else if rest.starts_with("type ") {
        let name = extract_identifier(&rest[5..]);
        Ok(Some(Symbol {
            name: name.to_string(),
            symbol_type: "Type",
            line: line_num,
            signature: None,
        }))
    } else {
        Ok(None)
    }
}

fn extract_identifier(input: &str) -> &str {
    let mut chars = input.chars();
    let mut end = 0;

    for c in chars {
        if c.is_whitespace() || c == '{' || c == '<' || c == ':' || c == '=' {
            break;
        }
        end += 1;
    }

    &input[..end]
}

fn extract_fn_signature(line: &str) -> String {
    let mut signature = String::new();
    let mut in_parens = false;

    for c in line.chars() {
        match c {
            '(' => {
                in_parens = true;
                signature.push(c);
            }
            ')' => {
                in_parens = false;
                signature.push(c);
            }
            '{' | ';' | '=' => break,
            _ => {
                if in_parens
                    || c.is_alphanumeric()
                    || c == '_'
                    || c == ':'
                    || c == '&'
                    || c == '<'
                    || c == '>'
                {
                    signature.push(c);
                }
            }
        }
    }

    signature.trim().to_string()
}

fn extract_module_path(path_str: &str) -> String {
    path_str
        .replace("src/", "")
        .replace(".rs", "")
        .replace("/", "::")
        .replace("\\", "::")
}

struct Symbol {
    name: String,
    symbol_type: &'static str,
    line: usize,
    signature: Option<String>,
}

struct FileSymbol {
    symbol: Symbol,
    documentation: Option<String>,
}

struct FileData {
    path: String,
    module_path: String,
}
