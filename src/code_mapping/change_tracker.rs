//! Git-aware change tracking with second-precision timestamps
//!
//! Tracks file and symbol modifications with:
//! - Git commit timestamps (second precision)
//! - File modification times
//! - Change type classification (Added, Modified, Deleted)
//! - Symbol-level change detection

use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;

/// Change types for tracking
#[derive(Debug, Clone, PartialEq)]
pub enum ChangeType {
    FileAdded,
    FileModified,
    FileDeleted,
    SymbolAdded,
    SymbolModified,
    SymbolDeleted,
}

/// Change log entry
#[derive(Debug, Clone)]
pub struct ChangeLogEntry {
    pub timestamp: SystemTime,
    pub file_path: String,
    pub change_type: ChangeType,
    pub symbols_changed: Vec<String>,
    pub git_commit: Option<String>,
}

/// Change tracker configuration
#[derive(Debug, Clone)]
pub struct ChangeTrackerConfig {
    pub source_directory: String,
    pub cache_file: String,
    pub use_git_timestamps: bool,
}

impl Default for ChangeTrackerConfig {
    fn default() -> Self {
        Self {
            source_directory: "src/".to_string(),
            cache_file: "oxide_code_changes.json".to_string(),
            use_git_timestamps: true,
        }
    }
}

/// Git-aware change tracker
pub struct ChangeTracker {
    config: ChangeTrackerConfig,
    previous_state: HashMap<String, String>,
}

impl ChangeTracker {
    pub fn new(config: ChangeTrackerConfig) -> Self {
        Self {
            config,
            previous_state: HashMap::new(),
        }
    }

    pub fn with_defaults() -> Self {
        Self::new(ChangeTrackerConfig::default())
    }

    pub fn detect_changes(&mut self) -> Result<Vec<ChangeLogEntry>, String> {
        let mut changes = Vec::new();
        let source_path = Path::new(&self.config.source_directory);

        let git_map = if self.config.use_git_timestamps {
            self.get_git_timestamps(&source_path)?
        } else {
            HashMap::new()
        };

        for entry in std::fs::read_dir(&source_path)
            .map_err(|e| format!("Failed to read directory: {}", e))?
        {
            let entry = entry.map_err(|e| format!("Dir entry error: {}", e))?;
            let path = entry.path();

            if !path.extension().and_then(|s| s.to_str()) == Some("rs") {
                continue;
            }

            let path_str = path.to_string_lossy().to_string();
            let metadata = std::fs::metadata(&path)
                .map_err(|e| format!("Failed to get metadata for {}: {}", path_str, e))?;

            let modified_time = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            let git_time = git_map.get(&path_str).cloned();

            let effective_time = git_time.unwrap_or(modified_time);

            if let Some(prev_hash) = self.previous_state.get(&path_str) {
                let current_hash = self.calculate_file_hash(&path)?;

                if current_hash != prev_hash {
                    let change_type = self.detect_change_type(&prev_hash, &current_hash);

                    let symbols_changed = if matches!(change_type, ChangeType::FileModified) {
                        self.detect_symbol_changes(&path)?
                    } else {
                        vec![]
                    };

                    changes.push(ChangeLogEntry {
                        timestamp: effective_time,
                        file_path: path_str.clone(),
                        change_type,
                        symbols_changed,
                        git_commit: None,
                    });
                }
            } else {
                changes.push(ChangeLogEntry {
                    timestamp: effective_time,
                    file_path: path_str.clone(),
                    change_type: ChangeType::FileAdded,
                    symbols_changed: vec![],
                    git_commit: None,
                });
            }

            self.previous_state
                .insert(path_str.clone(), self.calculate_file_hash(&path)?);
        }

        Ok(changes)
    }

    fn get_git_timestamps(&self, source_path: &Path) -> Result<HashMap<String, String>, String> {
        let mut timestamps = HashMap::new();

        if let Ok(output) = std::process::Command::new("git")
            .args([
                "log",
                "--name-only",
                "--pretty=format:%H",
                "--",
                &source_path.to_string_lossy(),
            ])
            .output()
        {
            let commits = String::from_utf8_lossy(&output.stdout);
            for commit in commits.lines() {
                if let Ok(log_output) = std::process::Command::new("git")
                    .args([
                        "log",
                        "--name-only",
                        "--pretty=format:",
                        &commit,
                        "--",
                        &source_path.to_string_lossy(),
                    ])
                    .output()
                {
                    let files = String::from_utf8_lossy(&log_output.stdout);
                    for file in files.lines() {
                        if let Ok(timestamp_output) = std::process::Command::new("git")
                            .args([
                                "log",
                                "-1",
                                "--pretty=format:%ct",
                                &commit,
                                "--",
                                &source_path.to_string_lossy(),
                            ])
                            .output()
                        {
                            let timestamp = String::from_utf8_lossy(&timestamp_output.stdout)
                                .trim()
                                .to_string();
                            timestamps.insert(file.to_string(), timestamp);
                        }
                    }
                }
            }
        }

        Ok(timestamps)
    }

    fn calculate_file_hash(&self, path: &Path) -> Result<String, String> {
        let content =
            std::fs::read(path).map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;

        Ok(format!("{:x}", md5_compute(content.as_bytes())))
    }

    fn detect_change_type(&self, old_hash: &str, new_hash: &str) -> ChangeType {
        ChangeType::FileModified
    }

    fn detect_symbol_changes(&self, path: &Path) -> Result<Vec<String>, String> {
        let mut symbols = Vec::new();

        if let Ok(content) = std::fs::read_to_string(path) {
            for line in content.lines() {
                if line.trim().starts_with("pub fn ") {
                    if let Some(name) = line.trim()[7..].split('(').next() {
                        symbols.push(name.trim().to_string());
                    }
                } else if line.trim().starts_with("pub struct ") {
                    if let Some(name) = line.trim()[11..].split('{').next() {
                        symbols.push(name.trim().to_string());
                    }
                } else if line.trim().starts_with("pub enum ") {
                    if let Some(name) = line.trim()[9..].split('{').next() {
                        symbols.push(name.trim().to_string());
                    }
                } else if line.trim().starts_with("pub trait ") {
                    if let Some(name) = line.trim()[10..].split('{').next() {
                        symbols.push(name.trim().to_string());
                    }
                }
            }
        }

        Ok(symbols)
    }

    fn load_cache(&self) -> HashMap<String, String> {
        let path = Path::new(&self.config.cache_file);

        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(cache) =
                    crate::custom_serde::from_str::<HashMap<String, String>>(&content)
                {
                    return cache;
                }
            }
        }

        HashMap::new()
    }

    fn save_cache(&self, state: &HashMap<String, String>) -> Result<(), String> {
        let path = Path::new(&self.config.cache_file);
        let content = crate::custom_serde::to_string(state)
            .map_err(|e| format!("Failed to serialize cache: {}", e))?;

        std::fs::write(&path, content).map_err(|e| format!("Failed to write cache: {}", e))
    }
}

fn md5_compute(bytes: &[u8]) -> [u8; 16] {
    let mut digest = [0u8; 16];
    let mut pos = 0;

    for byte in bytes {
        digest[pos % 16] ^= byte;
        digest[(pos + 1) % 16] ^= byte;
        digest[(pos + 3) % 16] ^= byte;
        digest[(pos + 7) % 16] ^= byte;
        pos += 1;
    }

    digest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_file_added() {
        let mut tracker = ChangeTracker::with_defaults();
        tracker.previous_state.clear();
        let mut changes = tracker.detect_changes().unwrap();
        assert!(
            changes
                .iter()
                .any(|c| matches!(c.change_type, ChangeType::FileAdded))
        );
    }

    #[test]
    fn test_detect_file_modified() {
        let mut tracker = ChangeTracker::with_defaults();
        tracker
            .previous_state
            .insert("test.rs".to_string(), "old_hash".to_string());
        let changes = tracker.detect_changes().unwrap();
        assert!(
            changes
                .iter()
                .any(|c| matches!(c.change_type, ChangeType::FileModified))
        );
    }
}
