use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

// Lightweight tests for the safety enablement logic (multi-source: env flag, safety.toml, default).
// These tests simulate the enablement decision that Sisyphus safety would use in automation.

fn temp_dir_path() -> PathBuf {
    let mut p = std::env::temp_dir();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    p.push(format!("oxide-safety-test-{}", nanos));
    p
}

fn is_safety_enabled_from_env_and_toml(dir: &PathBuf) -> bool {
    // 1) explicit env flag
    if let Ok(v) = env::var("SISYPHUS_SAFETY_ENABLE") {
        let v = v.to_lowercase();
        if v == "1" || v == "true" {
            return true;
        }
        if v == "0" || v == "false" {
            return false;
        }
    }
    // 2) safety.toml flag (look for enable_by_default = true/false)
    let toml_path = dir.join("safety.toml");
    if let Ok(contents) = fs::read_to_string(&toml_path) {
        for line in contents.lines() {
            let l = line.trim();
            if l.starts_with("enable_by_default") {
                if l.contains("true") {
                    return true;
                }
                if l.contains("false") {
                    return false;
                }
            }
        }
    }
    // 3) default to enabled
    true
}

#[test]
fn safety_enabled_by_default_true_when_no_env_and_toml() {
    // Setup a temporary dir with no safety.toml
    let dir = temp_dir_path();
    fs::create_dir_all(&dir).unwrap();
    let mut p = dir.clone();
    // Ensure no safety.toml exists
    if p.join("safety.toml").exists() {
        fs::remove_file(p.join("safety.toml")).unwrap();
    }
    let res = is_safety_enabled_from_env_and_toml(&dir);
    assert_eq!(res, true, "Default should be enabled");
}

#[test]
fn safety_disabled_when_env_false() {
    let dir = temp_dir_path();
    fs::create_dir_all(&dir).unwrap();
    env::set_var("SISYPHUS_SAFETY_ENABLE", "false");
    let res = is_safety_enabled_from_env_and_toml(&dir);
    assert_eq!(res, false, "Env flag should disable safety");
    env::remove_var("SISYPHUS_SAFETY_ENABLE");
}

#[test]
fn safety_enabled_when_env_true_overrides_toml_and_default() {
    let dir = temp_dir_path();
    fs::create_dir_all(&dir).unwrap();
    // Create a safety.toml with enable_by_default = false to ensure env overrides it
    let mut f = File::create(dir.join("safety.toml")).unwrap();
    writeln!(f, "enable_by_default = false");
    f.sync_all().unwrap();
    env::set_var("SISYPHUS_SAFETY_ENABLE", "true");
    let res = is_safety_enabled_from_env_and_toml(&dir);
    assert_eq!(res, true, "Env true should override defaults");
    env::remove_var("SISYPHUS_SAFETY_ENABLE");
}
