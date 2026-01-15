fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::collections::HashMap;
    use std::fs;
    use std::path::Path;

    fn count_lines_in_file(path: &Path) -> usize {
        fs::read_to_string(path).unwrap_or_default().lines().count()
    }

    let mut file_counts = HashMap::new();

    fn visit_dirs(
        dir: &Path,
        counts: &mut HashMap<String, usize>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if dir.is_dir() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_dir() {
                    visit_dirs(&path, counts)?;
                } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                    let count = count_lines_in_file(&path);
                    if count > 700 {
                        counts.insert(path.to_string_lossy().to_string(), count);
                    }
                }
            }
        }
        Ok(())
    }

    visit_dirs(Path::new("src"), &mut file_counts)?;

    let mut sorted_files: Vec<_> = file_counts.into_iter().collect();
    sorted_files.sort_by(|a, b| b.1.cmp(&a.1)); // Sort by line count descending

    println!("Rust source files in src/ exceeding 500 lines (sorted by line count):");
    for (file, count) in sorted_files {
        println!("{}: {} lines", file, count);
    }

    Ok(())
}
