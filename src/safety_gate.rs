use std::env;

/// Simple safety gate wrapper for oxide tests, independent of oh-my-opencode safety integration.
/// Determines if safety gating should be active for oxide edits based on environment only.

pub fn safety_enabled() -> bool {
    if let Ok(v) = env::var("SISYPHUS_SAFETY_ENABLE") {
        let v = v.to_lowercase();
        if v == "1" || v == "true" {
            return true;
        }
        if v == "0" || v == "false" {
            return false;
        }
    }
    // Default to enabled when not explicitly set
    true
}

pub fn log_safety_gate(label: &str) {
    let enabled = safety_enabled();
    println!(
        "[SafetyGate] {}: {}",
        label,
        if enabled { "ENABLED" } else { "DISABLED" }
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_enabled_when_no_env() {
        let _ = std::env::remove_var("SISYPHUS_SAFETY_ENABLE");
        assert!(safety_enabled());
    }

    #[test]
    fn enabled_when_env_true() {
        std::env::set_var("SISYPHUS_SAFETY_ENABLE", "true");
        assert!(safety_enabled());
        std::env::remove_var("SISYPHUS_SAFETY_ENABLE");
    }

    #[test]
    fn disabled_when_env_false() {
        std::env::set_var("SISYPHUS_SAFETY_ENABLE", "false");
        assert!(!safety_enabled());
        std::env::remove_var("SISYPHUS_SAFETY_ENABLE");
    }
}
