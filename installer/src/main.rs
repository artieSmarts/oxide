//! Oxide Installer Binary
//!
//! Lightweight installer that:
//! 1. Installs Oxide package
//! 2. Launches post-install user analysis using Oxide's modules
//! 3. Generates personalized palette and Artie personality profile
//! 4. Saves to ~/.oxide/profile.json for first launch
//!
//! This binary is separate from Oxide itself but delegates to Oxide's
//! capabilities after installation for the "getting to know you" process.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("🌌 Welcome to Oxide Browser Installation");

    // Phase 1: Package Installation
    println!("\n📦 Installing Oxide...");
    if let Err(e) = install_package() {
        eprintln!("❌ Installation failed: {}", e);
        std::process::exit(1);
    }

    println!("✅ Oxide installed successfully!");

    // Phase 2: User Personalization
    // This is where we leverage Oxide's modules to get to know the user
    println!("\n🎨 Let's personalize your experience...");
    println!("This will help us understand your aesthetic and create your AI assistant, Artie.\n");

    match run_personalization() {
        Ok(profile_path) => {
            println!("\n✅ Personalization complete!");
            println!("📁 Profile saved to: {}", profile_path.display());
            println!("\n🚀 Launch Oxide to see your personalized experience!");
        }
        Err(e) => {
            eprintln!("⚠️  Personalization failed: {}", e);
            eprintln!(
                "Don't worry - Oxide will use beautiful defaults and learn about you over time."
            );
        }
    }
}

/// Install the Oxide package to the system
fn install_package() -> Result<(), String> {
    // Platform-specific installation logic
    #[cfg(target_os = "macos")]
    {
        install_macos()
    }

    #[cfg(target_os = "linux")]
    {
        install_linux()
    }

    #[cfg(target_os = "windows")]
    {
        install_windows()
    }
}

#[cfg(target_os = "macos")]
fn install_macos() -> Result<(), String> {
    // Copy Oxide.app to /Applications/
    let source = std::env::current_exe()
        .map_err(|e| format!("Failed to get installer path: {}", e))?
        .parent()
        .ok_or("Invalid installer path")?
        .join("Oxide.app");

    let dest = PathBuf::from("/Applications/Oxide.app");

    // Note: In real implementation, this would use proper macOS installation APIs
    // For now, simplified version
    std::fs::create_dir_all(&dest).map_err(|e| format!("Failed to create app directory: {}", e))?;

    // Copy app bundle
    copy_dir_all(&source, &dest).map_err(|e| format!("Failed to copy app: {}", e))?;

    Ok(())
}

#[cfg(target_os = "linux")]
fn install_linux() -> Result<(), String> {
    // Install to /opt/oxide or ~/.local/share/oxide
    Err("Linux installation not yet implemented".to_string())
}

#[cfg(target_os = "windows")]
fn install_windows() -> Result<(), String> {
    // Install to Program Files
    Err("Windows installation not yet implemented".to_string())
}

/// Copy directory recursively
fn copy_dir_all(src: &PathBuf, dst: &PathBuf) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &dst.join(entry.file_name()))?;
        } else {
            std::fs::copy(entry.path(), dst.join(entry.file_name()))?;
        }
    }
    Ok(())
}

/// Run personalization process using Oxide's modules
fn run_personalization() -> Result<PathBuf, String> {
    // Find the installed Oxide binary
    let oxide_bin = find_oxide_binary()?;

    // Launch Oxide with special --personalization-wizard flag
    // This tells Oxide to run in a special mode that:
    // 1. Doesn't show the main UI
    // 2. Runs the aesthetic analysis modules
    // 3. Saves the profile and exits

    println!("🔍 Analyzing your digital aesthetic...");

    let output = Command::new(&oxide_bin)
        .arg("--personalization-wizard")
        .output()
        .map_err(|e| format!("Failed to run personalization: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Personalization failed: {}", stderr));
    }

    // Profile is saved to ~/.oxide/profile.json by Oxide
    let profile_path = dirs::home_dir()
        .ok_or("Could not find home directory")?
        .join(".oxide")
        .join("profile.json");

    if !profile_path.exists() {
        return Err("Profile was not created".to_string());
    }

    Ok(profile_path)
}

/// Find the installed Oxide binary
fn find_oxide_binary() -> Result<PathBuf, String> {
    #[cfg(target_os = "macos")]
    {
        Ok(PathBuf::from(
            "/Applications/Oxide.app/Contents/MacOS/oxide",
        ))
    }

    #[cfg(target_os = "linux")]
    {
        // Try common locations
        for path in &[
            "~/.local/share/oxide/bin/oxide",
            "/opt/oxide/bin/oxide",
            "/usr/local/bin/oxide",
        ] {
            let expanded = shellexpand::tilde(path);
            let path = PathBuf::from(expanded.as_ref());
            if path.exists() {
                return Ok(path);
            }
        }
        Err("Could not find Oxide binary".to_string())
    }

    #[cfg(target_os = "windows")]
    {
        Ok(PathBuf::from("C:\\Program Files\\Oxide\\oxide.exe"))
    }
}

// Minimal dependencies for installer
#[cfg(not(target_os = "macos"))]
mod dirs {
    use std::path::PathBuf;
    pub fn home_dir() -> Option<PathBuf> {
        std::env::var("HOME").ok().map(PathBuf::from)
    }
}

#[cfg(target_os = "macos")]
mod dirs {
    use std::path::PathBuf;
    pub fn home_dir() -> Option<PathBuf> {
        std::env::var("HOME").ok().map(PathBuf::from)
    }
}
