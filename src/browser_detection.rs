//! Browser Detection Engine
//!
//! Comprehensive browser detection system for identifying installed browsers,
//! locating data directories, and enabling cross-platform browser data import.

use crate::error_handling::OxideResult;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Supported browser types
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BrowserType {
    Chrome,
    Chromium,
    Firefox,
    Safari,
    Edge,
    Opera,
    Brave,
    Vivaldi,
    Tor,
    Unknown(String),
}

impl BrowserType {
    /// Get display name for browser type
    pub fn display_name(&self) -> &str {
        match self {
            BrowserType::Chrome => "Google Chrome",
            BrowserType::Chromium => "Chromium",
            BrowserType::Firefox => "Mozilla Firefox",
            BrowserType::Safari => "Safari",
            BrowserType::Edge => "Microsoft Edge",
            BrowserType::Opera => "Opera",
            BrowserType::Brave => "Brave",
            BrowserType::Vivaldi => "Vivaldi",
            BrowserType::Tor => "Tor Browser",
            BrowserType::Unknown(name) => name,
        }
    }

    /// Get browser identifier string
    pub fn identifier(&self) -> &str {
        match self {
            BrowserType::Chrome => "chrome",
            BrowserType::Chromium => "chromium",
            BrowserType::Firefox => "firefox",
            BrowserType::Safari => "safari",
            BrowserType::Edge => "edge",
            BrowserType::Opera => "opera",
            BrowserType::Brave => "brave",
            BrowserType::Vivaldi => "vivaldi",
            BrowserType::Tor => "tor",
            BrowserType::Unknown(name) => name,
        }
    }
}

/// Browser installation information
#[derive(Debug, Clone)]
pub struct BrowserInfo {
    pub browser_type: BrowserType,
    pub display_name: String,
    pub version: Option<String>,
    pub install_path: Option<PathBuf>,
    pub data_directory: Option<PathBuf>,
    pub profile_directories: Vec<PathBuf>,
    pub is_installed: bool,
    pub supports_import: bool,
}

impl BrowserInfo {
    fn new(browser_type: BrowserType) -> Self {
        Self {
            display_name: browser_type.display_name().to_string(),
            browser_type,
            version: None,
            install_path: None,
            data_directory: None,
            profile_directories: Vec::new(),
            is_installed: false,
            supports_import: false,
        }
    }
}

/// Browser detection result
#[derive(Debug)]
pub struct BrowserDetectionResult {
    pub detected_browsers: Vec<BrowserInfo>,
    pub total_detected: usize,
    pub import_capable_browsers: Vec<BrowserInfo>,
}

/// Cross-platform browser detection engine
pub struct BrowserDetectionEngine {
    /// Operating system type
    os_type: OsType,
    /// Base directories for different platforms
    base_directories: HashMap<String, PathBuf>,
}

#[derive(Debug, Clone, PartialEq)]
enum OsType {
    MacOs,
    Windows,
    Linux,
    Unknown,
}

impl BrowserDetectionEngine {
    /// Create new browser detection engine
    pub fn new() -> Self {
        let os_type = Self::detect_os_type();
        let base_directories = Self::get_base_directories(&os_type);

        Self {
            os_type,
            base_directories,
        }
    }

    /// Detect installed browsers on the system
    pub fn detect_browsers(&self) -> OxideResult<BrowserDetectionResult> {
        let mut detected_browsers = Vec::new();
        let mut import_capable = Vec::new();

        // Detect each browser type
        for browser_type in self.get_supported_browsers() {
            let mut browser_info = BrowserInfo::new(browser_type.clone());

            // Check if browser is installed
            if self.detect_browser_installation(&browser_type, &mut browser_info)? {
                browser_info.is_installed = true;

                // Find data directories and profiles
                self.find_browser_data(&browser_type, &mut browser_info)?;

                // Check if browser supports import operations
                browser_info.supports_import = self.can_import_from_browser(&browser_type)?;

                detected_browsers.push(browser_info.clone());

                if browser_info.supports_import {
                    import_capable.push(browser_info);
                }
            } else {
                detected_browsers.push(browser_info);
            }
        }

        Ok(BrowserDetectionResult {
            detected_browsers: detected_browsers.clone(),
            total_detected: detected_browsers.iter().filter(|b| b.is_installed).count(),
            import_capable_browsers: import_capable,
        })
    }

    /// Detect specific browser installation
    pub fn detect_browser(&self, browser_type: &BrowserType) -> OxideResult<BrowserInfo> {
        let mut browser_info = BrowserInfo::new(browser_type.clone());

        if self.detect_browser_installation(browser_type, &mut browser_info)? {
            browser_info.is_installed = true;
            self.find_browser_data(browser_type, &mut browser_info)?;
            browser_info.supports_import = self.can_import_from_browser(browser_type)?;
        }

        Ok(browser_info)
    }

    /// Get list of supported browsers for detection
    fn get_supported_browsers(&self) -> Vec<BrowserType> {
        vec![
            BrowserType::Chrome,
            BrowserType::Chromium,
            BrowserType::Firefox,
            BrowserType::Safari,
            BrowserType::Edge,
            BrowserType::Opera,
            BrowserType::Brave,
            BrowserType::Vivaldi,
            BrowserType::Tor,
        ]
    }

    /// Detect operating system type
    fn detect_os_type() -> OsType {
        match std::env::consts::OS {
            "macos" => OsType::MacOs,
            "windows" => OsType::Windows,
            "linux" => OsType::Linux,
            _ => OsType::Unknown,
        }
    }

    /// Get base directories for different platforms
    fn get_base_directories(os_type: &OsType) -> HashMap<String, PathBuf> {
        let mut directories = HashMap::new();

        match os_type {
            OsType::MacOs => {
                directories.insert("home".to_string(), PathBuf::from("/Users"));
                directories.insert(
                    "app_support".to_string(),
                    PathBuf::from("/Library/Application Support"),
                );
                directories.insert(
                    "containers".to_string(),
                    PathBuf::from("/Library/Containers"),
                );
            }
            OsType::Windows => {
                if let Ok(home) = std::env::var("USERPROFILE") {
                    directories.insert("home".to_string(), PathBuf::from(home));
                }
                directories.insert("local_app_data".to_string(), PathBuf::from("C:/Users"));
                directories.insert("roaming_app_data".to_string(), PathBuf::from("C:/Users"));
            }
            OsType::Linux => {
                if let Ok(home) = std::env::var("HOME") {
                    directories.insert("home".to_string(), PathBuf::from(home));
                }
                directories.insert("config".to_string(), PathBuf::from("/home"));
            }
            OsType::Unknown => {}
        }

        directories
    }

    /// Detect if a specific browser is installed
    fn detect_browser_installation(
        &self,
        browser_type: &BrowserType,
        info: &mut BrowserInfo,
    ) -> OxideResult<bool> {
        match browser_type {
            BrowserType::Chrome => self.detect_chrome(info),
            BrowserType::Chromium => self.detect_chromium(info),
            BrowserType::Firefox => self.detect_firefox(info),
            BrowserType::Safari => self.detect_safari(info),
            BrowserType::Edge => self.detect_edge(info),
            BrowserType::Opera => self.detect_opera(info),
            BrowserType::Brave => self.detect_brave(info),
            BrowserType::Vivaldi => self.detect_vivaldi(info),
            BrowserType::Tor => self.detect_tor(info),
            BrowserType::Unknown(_) => Ok(false),
        }
    }

    /// Find browser data directories and profiles
    fn find_browser_data(
        &self,
        browser_type: &BrowserType,
        info: &mut BrowserInfo,
    ) -> OxideResult<()> {
        match browser_type {
            BrowserType::Chrome => self.find_chrome_data(info),
            BrowserType::Chromium => self.find_chromium_data(info),
            BrowserType::Firefox => self.find_firefox_data(info),
            BrowserType::Safari => self.find_safari_data(info),
            BrowserType::Edge => self.find_edge_data(info),
            BrowserType::Opera => self.find_opera_data(info),
            BrowserType::Brave => self.find_brave_data(info),
            BrowserType::Vivaldi => self.find_vivaldi_data(info),
            BrowserType::Tor => self.find_tor_data(info),
            BrowserType::Unknown(_) => Ok(()),
        }
    }

    /// Check if browser supports import operations
    fn can_import_from_browser(&self, browser_type: &BrowserType) -> OxideResult<bool> {
        match browser_type {
            BrowserType::Chrome
            | BrowserType::Chromium
            | BrowserType::Edge
            | BrowserType::Opera
            | BrowserType::Brave
            | BrowserType::Vivaldi => {
                // Chromium-based browsers have similar data formats
                Ok(true)
            }
            BrowserType::Firefox => {
                // Firefox has different data format but can be supported
                Ok(true)
            }
            BrowserType::Safari => {
                // Safari data access is limited on macOS
                Ok(self.os_type == OsType::MacOs)
            }
            BrowserType::Tor => {
                // Tor Browser is Firefox-based but may have restrictions
                Ok(true)
            }
            BrowserType::Unknown(_) => Ok(false),
        }
    }

    // Browser-specific detection methods for macOS priority

    fn detect_chrome(&self, info: &mut BrowserInfo) -> OxideResult<bool> {
        match self.os_type {
            OsType::MacOs => {
                let app_path = "/Applications/Google Chrome.app";
                if Path::new(app_path).exists() {
                    info.install_path = Some(PathBuf::from(app_path));
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            _ => Ok(false), // Placeholder for other platforms
        }
    }

    fn detect_firefox(&self, info: &mut BrowserInfo) -> OxideResult<bool> {
        match self.os_type {
            OsType::MacOs => {
                let app_path = "/Applications/Firefox.app";
                if Path::new(app_path).exists() {
                    info.install_path = Some(PathBuf::from(app_path));
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }

    fn detect_safari(&self, info: &mut BrowserInfo) -> OxideResult<bool> {
        match self.os_type {
            OsType::MacOs => {
                // Safari is built into macOS, so it's always "installed"
                info.install_path = Some(PathBuf::from("/System/Applications/Safari.app"));
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn detect_edge(&self, info: &mut BrowserInfo) -> OxideResult<bool> {
        match self.os_type {
            OsType::MacOs => {
                let app_path = "/Applications/Microsoft Edge.app";
                if Path::new(app_path).exists() {
                    info.install_path = Some(PathBuf::from(app_path));
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }

    fn detect_brave(&self, info: &mut BrowserInfo) -> OxideResult<bool> {
        match self.os_type {
            OsType::MacOs => {
                let app_path = "/Applications/Brave Browser.app";
                if Path::new(app_path).exists() {
                    info.install_path = Some(PathBuf::from(app_path));
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }

    fn detect_opera(&self, info: &mut BrowserInfo) -> OxideResult<bool> {
        match self.os_type {
            OsType::MacOs => {
                let app_path = "/Applications/Opera.app";
                if Path::new(app_path).exists() {
                    info.install_path = Some(PathBuf::from(app_path));
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }

    fn detect_vivaldi(&self, info: &mut BrowserInfo) -> OxideResult<bool> {
        match self.os_type {
            OsType::MacOs => {
                let app_path = "/Applications/Vivaldi.app";
                if Path::new(app_path).exists() {
                    info.install_path = Some(PathBuf::from(app_path));
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }

    fn detect_tor(&self, info: &mut BrowserInfo) -> OxideResult<bool> {
        match self.os_type {
            OsType::MacOs => {
                let app_path = "/Applications/Tor Browser.app";
                if Path::new(app_path).exists() {
                    info.install_path = Some(PathBuf::from(app_path));
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }

    fn detect_chromium(&self, info: &mut BrowserInfo) -> OxideResult<bool> {
        match self.os_type {
            OsType::MacOs => {
                let app_path = "/Applications/Chromium.app";
                if Path::new(app_path).exists() {
                    info.install_path = Some(PathBuf::from(app_path));
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }

    // Browser-specific data directory finding methods

    fn find_chrome_data(&self, info: &mut BrowserInfo) -> OxideResult<()> {
        match self.os_type {
            OsType::MacOs => {
                if let Some(home) = self.base_directories.get("home") {
                    let data_path = home.join("Library/Application Support/Google/Chrome");
                    if data_path.exists() {
                        info.data_directory = Some(data_path.clone());

                        // Find profile directories
                        if let Ok(entries) = fs::read_dir(&data_path) {
                            for entry in entries.flatten() {
                                if entry.path().is_dir() {
                                    let dir_name = entry.file_name().to_string_lossy().to_string();
                                    if dir_name == "Default" || dir_name.starts_with("Profile ") {
                                        info.profile_directories.push(entry.path());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {} // Placeholder for other platforms
        }
        Ok(())
    }

    fn find_firefox_data(&self, info: &mut BrowserInfo) -> OxideResult<()> {
        match self.os_type {
            OsType::MacOs => {
                if let Some(home) = self.base_directories.get("home") {
                    let data_path = home.join("Library/Application Support/Firefox");
                    if data_path.exists() {
                        info.data_directory = Some(data_path.clone());

                        // Firefox profiles are in a different location
                        let profiles_path =
                            home.join("Library/Application Support/Firefox/Profiles");
                        if profiles_path.exists() {
                            if let Ok(entries) = fs::read_dir(&profiles_path) {
                                for entry in entries.flatten() {
                                    if entry.path().is_dir()
                                        && entry
                                            .path()
                                            .extension()
                                            .map_or(false, |ext| ext == "default")
                                    {
                                        info.profile_directories.push(entry.path());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn find_safari_data(&self, info: &mut BrowserInfo) -> OxideResult<()> {
        match self.os_type {
            OsType::MacOs => {
                if let Some(home) = self.base_directories.get("home") {
                    let data_path = home.join("Library/Safari");
                    if data_path.exists() {
                        info.data_directory = Some(data_path.clone());
                        // Safari data is primarily in the main directory
                        info.profile_directories.push(data_path);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn find_edge_data(&self, info: &mut BrowserInfo) -> OxideResult<()> {
        match self.os_type {
            OsType::MacOs => {
                if let Some(home) = self.base_directories.get("home") {
                    let data_path = home.join("Library/Application Support/Microsoft Edge");
                    if data_path.exists() {
                        info.data_directory = Some(data_path.clone());

                        if let Ok(entries) = fs::read_dir(&data_path) {
                            for entry in entries.flatten() {
                                if entry.path().is_dir() {
                                    let dir_name = entry.file_name().to_string_lossy().to_string();
                                    if dir_name == "Default" || dir_name.starts_with("Profile ") {
                                        info.profile_directories.push(entry.path());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn find_brave_data(&self, info: &mut BrowserInfo) -> OxideResult<()> {
        match self.os_type {
            OsType::MacOs => {
                if let Some(home) = self.base_directories.get("home") {
                    let data_path =
                        home.join("Library/Application Support/BraveSoftware/Brave-Browser");
                    if data_path.exists() {
                        info.data_directory = Some(data_path.clone());

                        if let Ok(entries) = fs::read_dir(&data_path) {
                            for entry in entries.flatten() {
                                if entry.path().is_dir() {
                                    let dir_name = entry.file_name().to_string_lossy().to_string();
                                    if dir_name == "Default" || dir_name.starts_with("Profile ") {
                                        info.profile_directories.push(entry.path());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn find_opera_data(&self, info: &mut BrowserInfo) -> OxideResult<()> {
        match self.os_type {
            OsType::MacOs => {
                if let Some(home) = self.base_directories.get("home") {
                    let data_path =
                        home.join("Library/Application Support/com.operasoftware.Opera");
                    if data_path.exists() {
                        info.data_directory = Some(data_path.clone());

                        if let Ok(entries) = fs::read_dir(&data_path) {
                            for entry in entries.flatten() {
                                if entry.path().is_dir() {
                                    let dir_name = entry.file_name().to_string_lossy().to_string();
                                    if dir_name == "Default" || dir_name.starts_with("Profile ") {
                                        info.profile_directories.push(entry.path());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn find_vivaldi_data(&self, info: &mut BrowserInfo) -> OxideResult<()> {
        match self.os_type {
            OsType::MacOs => {
                if let Some(home) = self.base_directories.get("home") {
                    let data_path = home.join("Library/Application Support/Vivaldi");
                    if data_path.exists() {
                        info.data_directory = Some(data_path.clone());

                        if let Ok(entries) = fs::read_dir(&data_path) {
                            for entry in entries.flatten() {
                                if entry.path().is_dir() {
                                    let dir_name = entry.file_name().to_string_lossy().to_string();
                                    if dir_name == "Default" || dir_name.starts_with("Profile ") {
                                        info.profile_directories.push(entry.path());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn find_tor_data(&self, info: &mut BrowserInfo) -> OxideResult<()> {
        match self.os_type {
            OsType::MacOs => {
                if let Some(_home) = self.base_directories.get("home") {
                    // Tor Browser data is typically in the application bundle
                    if let Some(app_path) = &info.install_path {
                        let data_path = app_path.join("Contents/Resources/TorBrowser-Data");
                        if data_path.exists() {
                            info.data_directory = Some(data_path.clone());
                            // Tor Browser profiles are in the TorBrowser-Data directory
                            let profiles_path = data_path.join("Browser");
                            if profiles_path.exists() {
                                info.profile_directories.push(profiles_path);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn find_chromium_data(&self, info: &mut BrowserInfo) -> OxideResult<()> {
        match self.os_type {
            OsType::MacOs => {
                if let Some(home) = self.base_directories.get("home") {
                    let data_path = home.join("Library/Application Support/Chromium");
                    if data_path.exists() {
                        info.data_directory = Some(data_path.clone());

                        if let Ok(entries) = fs::read_dir(&data_path) {
                            for entry in entries.flatten() {
                                if entry.path().is_dir() {
                                    let dir_name = entry.file_name().to_string_lossy().to_string();
                                    if dir_name == "Default" || dir_name.starts_with("Profile ") {
                                        info.profile_directories.push(entry.path());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Get all import-capable browsers
    pub fn get_import_capable_browsers(&self) -> OxideResult<Vec<BrowserInfo>> {
        let detection_result = self.detect_browsers()?;
        Ok(detection_result.import_capable_browsers)
    }

    /// Check if any browsers are available for import
    pub fn has_import_capable_browsers(&self) -> OxideResult<bool> {
        let capable_browsers = self.get_import_capable_browsers()?;
        Ok(!capable_browsers.is_empty())
    }
}

impl Default for BrowserDetectionEngine {
    fn default() -> Self {
        Self::new()
    }
}
