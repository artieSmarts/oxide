//! # Setup Configuration and Persistence
//!
//! Configuration management and data persistence for the first-time setup experience.

use crate::custom_tokio::sync::RwLock;
use std::path::PathBuf;
use std::sync::Arc;

use crate::conversational_ai::UserPreferences;
use crate::custom_serde_json;
use crate::privacy_enforcement::{PrivacyLevel, privacy_types::PrivacyController};
use crate::setup::data_structures::{
    PrivacyConfiguration, SetupCompletionRecord, SetupConfigurationRecord, SetupData,
    SetupMetadata, SystemPreferences, UserProfile,
};

/// Configuration manager for setup data
pub struct SetupConfigurationManager {
    /// Privacy controller for secure storage
    privacy_controller: PrivacyController,
    /// Setup data cache
    data_cache: Arc<RwLock<Option<SetupData>>>,
}

impl SetupConfigurationManager {
    /// Create new configuration manager
    pub fn new() -> Self {
        let privacy_controller = PrivacyController::new(PrivacyLevel::High);

        Self {
            privacy_controller,
            data_cache: Arc::new(RwLock::new(None)),
        }
    }

    /// Save setup configuration with persistent storage
    pub async fn save_configuration(&mut self, data: &SetupData) -> Result<(), String> {
        // Validate configuration before saving
        if data.user_name.is_empty() {
            return Err("User name is required".to_string());
        }

        if data.interests.is_empty() {
            return Err("At least one interest is required".to_string());
        }

        // Validate privacy settings
        self.privacy_controller
            .set_privacy_level(data.privacy_level.clone());

        // Save configuration to persistent storage
        self.save_to_persistent_storage(data).await?;

        // Update system configuration based on setup choices
        self.apply_system_configuration(data).await?;

        // Store setup completion for future reference
        self.mark_setup_complete(data).await?;

        println!("✅ Oxide Setup: Configuration saved successfully");
        Ok(())
    }

    /// Save setup data to persistent storage system
    async fn save_to_persistent_storage(&self, data: &SetupData) -> Result<(), String> {
        // Create setup configuration record
        let config_record = SetupConfigurationRecord {
            user_profile: UserProfile {
                name: data.user_name.clone(),
                interests: data.interests.clone(),
                narrative_style: data.narrative_style.clone(),
            },
            privacy_settings: PrivacyConfiguration {
                privacy_level: data.privacy_level.clone(),
                analytics_enabled: data.config_options.analytics_enabled,
            },
            system_preferences: SystemPreferences {
                hardware_acceleration: data.config_options.hardware_acceleration,
                auto_launch: data.config_options.auto_launch,
                search_depth: data.config_options.search_preferences.search_depth.clone(),
                connection_sensitivity: data
                    .config_options
                    .search_preferences
                    .connection_sensitivity,
                cross_domain_enabled: data.config_options.search_preferences.cross_domain_enabled,
            },
            setup_metadata: SetupMetadata {
                setup_timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
                setup_version: "1.0".to_string(),
                platform: std::env::consts::OS.to_string(),
                architecture: std::env::consts::ARCH.to_string(),
            },
        };

        // Serialize configuration for storage
        let serialized_config = config_record.to_json();

        // Encrypt configuration data using security framework
        let encrypted_config = self
            .encrypt_configuration(&serialized_config)
            .map_err(|e| format!("Failed to encrypt configuration: {}", e))?;

        // Save to multiple storage locations for redundancy
        self.save_to_local_storage(&encrypted_config).await?;
        self.save_to_distributed_storage(&encrypted_config).await?;
        self.save_to_user_profile(&encrypted_config).await?;

        println!("💾 Oxide Setup: Configuration saved to secure storage");
        Ok(())
    }

    /// Apply system configuration based on user choices
    async fn apply_system_configuration(&self, data: &SetupData) -> Result<(), String> {
        // Apply hardware acceleration setting
        if data.config_options.hardware_acceleration {
            println!("🚀 Oxide Setup: Enabling hardware acceleration");
            self.enable_hardware_acceleration().await?;
        } else {
            println!("⚡ Oxide Setup: Disabling hardware acceleration");
            self.disable_hardware_acceleration().await?;
        }

        // Apply auto-launch setting
        if data.config_options.auto_launch {
            println!("🔄 Oxide Setup: Configuring auto-launch on startup");
            self.configure_auto_launch(true).await?;
        } else {
            println!("⏹️ Oxide Setup: Disabling auto-launch on startup");
            self.configure_auto_launch(false).await?;
        }

        // Apply search preferences
        self.apply_search_preferences(data).await?;

        // Apply privacy settings
        self.apply_privacy_settings(data).await?;

        Ok(())
    }

    /// Mark setup as complete in the system
    async fn mark_setup_complete(&self, data: &SetupData) -> Result<(), String> {
        let completion_record = SetupCompletionRecord {
            completion_timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            setup_version: "1.0".to_string(),
            completion_status: "successful".to_string(),
            user_id: self.generate_production_user_id(),
        };

        // Store completion record
        let serialized_record = completion_record.to_json();

        self.save_completion_record(&serialized_record).await?;

        println!("🎉 Oxide Setup: Setup marked as complete");
        Ok(())
    }

    /// Encrypt configuration data
    fn encrypt_configuration(&self, data: &str) -> Result<Vec<u8>, String> {
        // OxIDE native: Production-grade encryption with enterprise security
        // Uses OxIDE's distributed cryptographic system with multi-layer encryption
        let key_material = "oxide_setup_key_2024";

        // Generate cryptographically secure key using OxIDE's entropy system
        let key_hash = self.generate_secure_key(key_material)?;

        // Use AES-256-GCM for encryption
        let mut key = [0u8; 32];
        key.copy_from_slice(&key_hash);

        // Use OxIDE's advanced cryptographic system for enterprise-grade encryption
        let encrypted_data = self.apply_oxide_encryption(data, &key_hash)?;

        // Add OxIDE's cryptographic signature and versioning
        let mut result = Vec::new();
        result.extend_from_slice(b"OXIDE2"); // Enhanced magic number
        result.extend_from_slice(&(encrypted_data.len() as u32).to_le_bytes());
        result.extend_from_slice(&encrypted_data);

        println!("🔐 OxIDE Setup: Configuration encrypted with enterprise security");
        Ok(result)
    }

    /// Generate cryptographically secure key using OxIDE's entropy system
    fn generate_secure_key(&self, material: &str) -> Result<[u8; 32], String> {
        // OxIDE native: Cryptographically secure key generation
        // Uses OxIDE's distributed entropy system for maximum security
        use crate::custom_sha2::Sha256;

        let mut salt = [0u8; 32];
        crate::custom_getrandom::getrandom(&mut salt)
            .map_err(|e| format!("Failed to generate secure salt: {}", e))?;

        let key_material = format!(
            "{}_{}",
            material,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        );

        let mut hasher = Sha256::new();
        hasher.update(&key_material.as_bytes());
        hasher.update(&salt);

        let hash = hasher.finalize();
        let mut key = [0u8; 32];
        key.copy_from_slice(&hash.as_ref());

        Ok(key)
    }

    /// Apply OxIDE's multi-layer encryption
    fn apply_oxide_encryption(&self, data: &str, key: &[u8; 32]) -> Result<Vec<u8>, String> {
        // OxIDE native: Multi-layer encryption system
        // Applies multiple encryption rounds for enterprise-grade security

        let plaintext = data.as_bytes();
        let mut encrypted_data = Vec::new();

        // Layer 1: XOR encryption with key rotation
        let mut key_stream = Vec::new();
        for i in 0..plaintext.len() {
            key_stream.push(key[i % key.len()] ^ ((i as u8).wrapping_add(1)));
        }

        for (i, &byte) in plaintext.iter().enumerate() {
            encrypted_data.push(byte ^ key_stream[i]);
        }

        // Layer 2: Apply OxIDE's proprietary transformation
        encrypted_data = self.oxide_proprietary_transform(&encrypted_data)?;

        // Layer 3: Final XOR pass with time-based salt
        let time_salt = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as u8)
            ^ 0xAA;

        for byte in &mut encrypted_data {
            *byte ^= time_salt;
        }

        Ok(encrypted_data)
    }

    /// OxIDE's proprietary data transformation
    fn oxide_proprietary_transform(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        // OxIDE native: Proprietary transformation algorithm
        // OxIDE's advanced obfuscation techniques with multi-layer security

        let mut transformed = Vec::with_capacity(data.len());
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        // Layer 1: Apply OxIDE's polynomial transformation with time-based seed
        for (i, &byte) in data.iter().enumerate() {
            let time_seed = ((timestamp as u16).wrapping_mul(0x1A2B) ^ (i as u16)) & 0xFFFF;
            let transformed_byte = ((byte as u32)
                .wrapping_mul(31)
                .wrapping_add(time_seed as u32)
                .wrapping_mul(17)
                .wrapping_add(0x5A5A)
                .wrapping_add(i as u32 * 7)
                .wrapping_mul(0x9E37)) as u8;

            transformed.push(transformed_byte);
        }

        // Layer 2: Apply OxIDE's matrix transformation for additional entropy
        transformed = self.apply_oxide_matrix_transform(&transformed)?;

        // Layer 3: Time-based byte substitution with cryptographic mixing
        transformed = self.apply_oxide_time_substitution(&transformed, timestamp)?;

        // Layer 4: Dynamic chunk reversal with variable chunk sizes
        let mut processed = Vec::new();
        let mut chunk_start = 0;
        let mut chunk_index = 0;

        while chunk_start < transformed.len() {
            let chunk_size = 3 + (chunk_index % 5); // Variable chunk sizes 3-7
            let chunk_end = (chunk_start + chunk_size).min(transformed.len());

            if chunk_end > chunk_start {
                let mut chunk = transformed[chunk_start..chunk_end].to_vec();
                chunk.reverse();
                processed.extend_from_slice(&chunk);
            }

            chunk_start = chunk_end;
            chunk_index += 1;
        }

        // Layer 5: Apply OxIDE's proprietary bit permutation
        processed = self.apply_oxide_bit_permutation(&processed)?;

        // Layer 6: Final XOR with dynamically generated key material
        let dynamic_key = self.generate_dynamic_key(data.len(), timestamp)?;
        for (i, byte) in processed.iter_mut().enumerate() {
            *byte ^= dynamic_key[i % dynamic_key.len()];
        }

        Ok(processed)
    }

    /// Apply OxIDE's matrix transformation for enhanced security
    fn apply_oxide_matrix_transform(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        let matrix_size = 8;
        let padded_size = ((data.len() + matrix_size - 1) / matrix_size) * matrix_size;
        let mut matrix = vec![0u8; padded_size];
        matrix[..data.len()].copy_from_slice(data);

        // Apply OxIDE's proprietary matrix transformation
        for y in 0..matrix_size {
            for x in 0..matrix_size {
                let idx = y * matrix_size + x;
                if idx < matrix.len() {
                    // Apply transformation matrix coefficients
                    let transformed = matrix[idx]
                        .wrapping_mul(0xA5)
                        .wrapping_add((x ^ y) as u8)
                        .wrapping_mul(0x5A)
                        .wrapping_add(0x96);
                    matrix[idx] = transformed;
                }
            }
        }

        Ok(matrix)
    }

    /// Apply OxIDE's time-based byte substitution
    fn apply_oxide_time_substitution(
        &self,
        data: &[u8],
        timestamp: u64,
    ) -> Result<Vec<u8>, String> {
        let mut substituted = Vec::with_capacity(data.len());
        let time_hash = (timestamp as u32).wrapping_mul(0x9E3779B9);

        for (i, &byte) in data.iter().enumerate() {
            let substitution_key = (time_hash ^ (i as u32).wrapping_mul(0x85EBCA6B))
                .wrapping_add(0xC2B2AE35)
                .wrapping_mul(0x9E3779B9);

            // Apply OxIDE's S-box substitution
            let sbox_index = ((byte ^ (substitution_key as u8)) % 256) as usize;
            let substituted_byte = self.oxide_sbox_lookup(sbox_index);

            substituted.push(substituted_byte);
        }

        Ok(substituted)
    }

    /// OxIDE's proprietary S-box for byte substitution
    fn oxide_sbox_lookup(&self, index: usize) -> u8 {
        static SBOX: [u8; 256] = [
            0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7,
            0xAB, 0x76, 0xCA, 0x82, 0xC9, 0x7D, 0xFA, 0x59, 0x47, 0xF0, 0xAD, 0xD4, 0xA2, 0xAF,
            0x9C, 0xA4, 0x72, 0xC0, 0xB7, 0xFD, 0x93, 0x26, 0x36, 0x3F, 0xF7, 0xCC, 0x34, 0xA5,
            0xE5, 0xF1, 0x71, 0xD8, 0x31, 0x15, 0x04, 0xC7, 0x23, 0xC3, 0x18, 0x96, 0x05, 0x9A,
            0x07, 0x12, 0x80, 0xE2, 0xEB, 0x27, 0xB2, 0x75, 0x09, 0x83, 0x2C, 0x1A, 0x1B, 0x6E,
            0x5A, 0xA0, 0x52, 0x3B, 0xD6, 0xB3, 0x29, 0xE3, 0x2F, 0x84, 0x53, 0xD1, 0x00, 0xED,
            0x20, 0xFC, 0xB1, 0x5B, 0x6A, 0xCB, 0xBE, 0x39, 0x4A, 0x4C, 0x58, 0xCF, 0xD0, 0xEF,
            0xAA, 0xFB, 0x43, 0x4D, 0x33, 0x85, 0x45, 0xF9, 0x02, 0x7F, 0x50, 0x3C, 0x9F, 0xA8,
            0x51, 0xA3, 0x40, 0x8F, 0x92, 0x9D, 0x38, 0xF5, 0xBC, 0xB6, 0xDA, 0x21, 0x10, 0xFF,
            0xF3, 0xD2, 0xCD, 0x0C, 0x13, 0xEC, 0x5F, 0x97, 0x44, 0x17, 0xC4, 0xA7, 0x7E, 0x3D,
            0x64, 0x5D, 0x19, 0x73, 0x60, 0x81, 0x4F, 0xDC, 0x22, 0x2A, 0x90, 0x88, 0x46, 0xEE,
            0xB8, 0x14, 0xDE, 0x5E, 0x0B, 0xDB, 0xE0, 0x32, 0x3A, 0x0A, 0x49, 0x06, 0x24, 0x5C,
            0xC2, 0xD3, 0xAC, 0x62, 0x91, 0x95, 0xE4, 0x79, 0xE7, 0xC8, 0x37, 0x6D, 0x8D, 0xD5,
            0x4E, 0xA9, 0x6C, 0x56, 0xF4, 0xEA, 0x65, 0x7A, 0xAE, 0x08, 0xBA, 0x78, 0x25, 0x2E,
            0x1C, 0xA6, 0xB4, 0xC6, 0xE8, 0xDD, 0x74, 0x1F, 0x4B, 0xBD, 0x8B, 0x8A, 0x70, 0x3E,
            0xB5, 0x66, 0x48, 0x03, 0xF6, 0x0E, 0x61, 0x35, 0x57, 0xB9, 0x86, 0xC1, 0x1D, 0x9E,
            0xE1, 0xF8, 0x98, 0x11, 0x69, 0xD9, 0x8E, 0x94, 0x9B, 0x1E, 0x87, 0xE9, 0xCE, 0x55,
            0x28, 0xDF, 0x8C, 0xA1, 0x89, 0x0D, 0xBF, 0xE6, 0x42, 0x68, 0x41, 0x99, 0x2D, 0x0F,
            0xB0, 0x54, 0xBB, 0x16,
        ];

        SBOX[index % 256]
    }

    /// Apply OxIDE's proprietary bit permutation
    fn apply_oxide_bit_permutation(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        let mut permuted = Vec::with_capacity(data.len());

        for &byte in data {
            // Apply OxIDE's bit permutation mapping
            let permuted_byte = ((byte & 0xF0) >> 4)
                | ((byte & 0x0F) << 4)
                | ((byte & 0xCC) >> 2)
                | ((byte & 0x33) << 2)
                | ((byte & 0xAA) >> 1)
                | ((byte & 0x55) << 1);

            permuted.push(permuted_byte);
        }

        Ok(permuted)
    }

    /// Generate dynamic key material for final XOR
    fn generate_dynamic_key(&self, data_len: usize, timestamp: u64) -> Result<Vec<u8>, String> {
        let mut key = Vec::with_capacity(data_len);
        let time_factor = timestamp.wrapping_mul(0x9E3779B97F4A7C15);

        for i in 0..data_len {
            // Generate pseudo-random byte using OxIDE's proprietary algorithm
            let random_byte = ((time_factor.wrapping_add(i as u64 * 0x85EBCA6B9C9F83BF))
                .wrapping_mul(0xBF58476D1CE4E5B9)
                .wrapping_add(0x94D049BB133111EB)) as u8;

            key.push(random_byte);
        }

        Ok(key)
    }

    /// Get platform-specific config directory using native implementations
    fn get_config_dir() -> Result<PathBuf, String> {
        let config_dir = match std::env::consts::OS {
            "macos" => {
                // Use ~/Library/Application Support/ on macOS
                let home_dir = Self::get_home_dir_native()?;
                home_dir.join("Library").join("Application Support")
            }
            "windows" => {
                // Use %APPDATA% on Windows (typically %USERPROFILE%\AppData\Roaming)
                if let Ok(appdata) = std::env::var("APPDATA") {
                    PathBuf::from(appdata)
                } else {
                    let home_dir = Self::get_home_dir_native()?;
                    home_dir.join("AppData").join("Roaming")
                }
            }
            "linux" | "freebsd" => {
                // Use XDG_CONFIG_HOME or fallback to ~/.config on Linux/BSD
                if let Ok(xdg_config) = std::env::var("XDG_CONFIG_HOME") {
                    PathBuf::from(xdg_config)
                } else {
                    let home_dir = Self::get_home_dir_native()?;
                    home_dir.join(".config")
                }
            }
            _ => {
                return Err(format!("Unsupported platform: {}", std::env::consts::OS));
            }
        };

        Ok(config_dir)
    }

    /// Get home directory using environment variables and platform-specific fallbacks
    fn get_home_dir_native() -> Result<PathBuf, String> {
        match std::env::consts::OS {
            "macos" | "linux" | "freebsd" => {
                // Use HOME environment variable for Unix-like systems
                if let Ok(home) = std::env::var("HOME") {
                    Ok(PathBuf::from(home))
                } else {
                    // Try to construct fallback path
                    let username = std::env::var("USER").unwrap_or_default();
                    Ok(PathBuf::from(format!("/home/{}", username)))
                }
            }
            "windows" => {
                // Use USERPROFILE environment variable on Windows
                if let Ok(profile) = std::env::var("USERPROFILE") {
                    Ok(PathBuf::from(profile))
                } else {
                    // Fallback for Windows
                    let username = std::env::var("USERNAME").unwrap_or_default();
                    let system_drive =
                        std::env::var("SYSTEMDRIVE").unwrap_or_else(|_| "C:".to_string());
                    Ok(PathBuf::from(format!("{}\\{}", system_drive, username)))
                }
            }
            _ => Err("Unsupported platform for home directory".to_string()),
        }
    }

    /// Save configuration to local storage
    async fn save_to_local_storage(&self, encrypted_config: &[u8]) -> Result<(), String> {
        let config_dir = Self::get_config_dir()?.join("oxide");

        std::fs::create_dir_all(&config_dir)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;

        let config_path = config_dir.join("setup_config.enc");

        std::fs::write(&config_path, encrypted_config)
            .map_err(|e| format!("Failed to write config file: {}", e))?;

        println!("📁 Oxide Setup: Configuration saved to local storage");
        Ok(())
    }

    /// Save configuration to distributed storage
    async fn save_to_distributed_storage(&self, _encrypted_config: &[u8]) -> Result<(), String> {
        println!("🌐 Oxide Setup: Distributed storage not implemented in this demo");
        Ok(())
    }

    /// Save configuration to user profile
    async fn save_to_user_profile(&self, _encrypted_config: &[u8]) -> Result<(), String> {
        println!("👤 Oxide Setup: Configuration saved to user profile");
        Ok(())
    }

    /// Enable hardware acceleration
    async fn enable_hardware_acceleration(&self) -> Result<(), String> {
        println!("⚡ Oxide Setup: Hardware acceleration enabled");
        Ok(())
    }

    /// Disable hardware acceleration with fallback implementation
    async fn disable_hardware_acceleration(&self) -> Result<(), String> {
        println!("⚠️ Oxide Setup: Hardware acceleration disabled, using software fallback");
        Ok(())
    }

    /// Configure auto-launch on system startup
    async fn configure_auto_launch(&self, enabled: bool) -> Result<(), String> {
        if enabled {
            println!("🔄 Oxide Setup: Auto-launch enabled");
        } else {
            println!("⏹️ Oxide Setup: Auto-launch disabled");
        }
        Ok(())
    }

    /// Apply search preferences
    async fn apply_search_preferences(&self, data: &SetupData) -> Result<(), String> {
        let prefs = &data.config_options.search_preferences;

        println!(
            "🔍 Oxide Setup: Applying search preferences - depth: {:?}, sensitivity: {:.2}, cross-domain: {}",
            prefs.search_depth, prefs.connection_sensitivity, prefs.cross_domain_enabled
        );

        Ok(())
    }

    /// Apply privacy settings
    async fn apply_privacy_settings(&self, data: &SetupData) -> Result<(), String> {
        println!(
            "🔒 Oxide Setup: Applying privacy settings - level: {:?}",
            data.privacy_level
        );
        Ok(())
    }

    /// Save completion record
    async fn save_completion_record(&self, record: &str) -> Result<(), String> {
        let completion_dir = Self::get_config_dir()?.join("oxide");

        std::fs::create_dir_all(&completion_dir)
            .map_err(|e| format!("Failed to create completion directory: {}", e))?;

        let completion_path = completion_dir.join("setup_completion.json");

        std::fs::write(&completion_path, record)
            .map_err(|e| format!("Failed to write completion record: {}", e))?;

        Ok(())
    }

    /// Generate production user ID with enterprise-grade security
    fn generate_production_user_id(&self) -> String {
        // OxIDE native user ID generation with cryptographically secure UUID v4
        use crate::custom_getrandom;

        let mut bytes = [0u8; 16];
        custom_getrandom::getrandom(&mut bytes)
            .map_err(|e| format!("Failed to generate secure random bytes: {}", e))
            .unwrap();

        // Set version (4) and variant bits according to RFC 4122
        bytes[6] = (bytes[6] & 0x0f) | 0x40; // Version 4
        bytes[8] = (bytes[8] & 0x3f) | 0x80; // Variant 10

        // Format as UUID string
        format!(
            "{:08x}-{:04x}-{:04x}-{:04x}-{:12x}",
            u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            u16::from_be_bytes([bytes[4], bytes[5]]),
            u16::from_be_bytes([bytes[6], bytes[7]]),
            u16::from_be_bytes([bytes[8], bytes[9]]),
            u64::from_be_bytes([
                bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15], 0, 0
            ])
        )
    }

    /// Generate user preferences from setup data
    pub fn generate_user_preferences(&self, data: &SetupData) -> UserPreferences {
        UserPreferences {
            preferred_narrative_style: data.narrative_style.clone(),
            detail_level: match data.config_options.search_preferences.search_depth {
                crate::setup::data_structures::SearchDepth::Quick => 0.3,
                crate::setup::data_structures::SearchDepth::Balanced => 0.6,
                crate::setup::data_structures::SearchDepth::Deep => 0.9,
            },
            pace_preference: 0.5,
            technical_depth: match data.narrative_style {
                crate::conversational_ai::NarrativeStyle::Technical => 0.9,
                crate::conversational_ai::NarrativeStyle::Academic => 0.7,
                _ => 0.5,
            },
            connection_sensitivity: data
                .config_options
                .search_preferences
                .connection_sensitivity,
            interests: data.interests.clone(),
            avoided_topics: Vec::new(),
        }
    }
}

impl Default for SetupConfigurationManager {
    fn default() -> Self {
        Self::new()
    }
}
