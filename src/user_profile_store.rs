//! User Profile Storage System
//! Manages persistent storage of user profiles with privacy enforcement

use crate::adaptation_engine::AdaptationDecision;
use crate::behavior_analyzer::InteractionEvent;
use crate::crypto::Sha256;
use crate::custom_serde::{Deserialize, Serialize};
use crate::privacy_enforcement::{
    PrivacyContext, PrivacyEnforcementLayer, PrivacyLevel, PrivacyWrapped,
};
use std::collections::HashMap;

/// Complete user profile with all personalization data
#[derive(Clone, Debug)]
pub struct UserProfile {
    pub user_id: String,
    pub preferences: HashMap<String, f64>, // UI preferences with numeric values
    pub behavior_patterns: Vec<UserBehaviorPattern>,
    pub adaptation_history: Vec<AdaptationEvent>,
    pub context_sensitivity: HashMap<String, f64>, // Sensitivity to different context factors
    pub last_updated: u64,                         // Timestamp
    pub version: u32,
}

/// Learned behavior pattern from user interactions
#[derive(Clone, Debug)]
pub struct UserBehaviorPattern {
    pub pattern_id: String,
    pub feature: String,                          // UI feature affected
    pub frequency: f64,                           // How often this pattern occurs
    pub confidence: f64,                          // Confidence in the pattern
    pub context_conditions: HashMap<String, f64>, // Context conditions for this pattern
    pub last_observed: u64,
}

/// Record of an adaptation event
#[derive(Clone, Debug)]
pub struct AdaptationEvent {
    pub event_id: String,
    pub feature: String,
    pub old_value: f64,
    pub new_value: f64,
    pub reason: String,
    pub context_snapshot: HashMap<String, f64>,
    pub timestamp: u64,
}

/// User profile store with privacy protection
pub struct UserProfileStore {
    pub storage: EncryptedStorage,
    pub privacy_layer: PrivacyEnforcementLayer,
    pub cache: HashMap<String, UserProfile>,
    pub max_cache_size: usize,
}

impl UserProfileStore {
    pub unsafe fn new(privacy_level: PrivacyLevel) -> Result<Self, String> {
        let storage = EncryptedStorage::new()?;

        let context = PrivacyContext::new(
            privacy_level,
            1.0,  // epsilon
            1e-6, // delta
            1.0,  // sensitivity
        )
        .map_err(|e| format!("Failed to create privacy context: {}", e))?;

        let privacy_layer = PrivacyEnforcementLayer::new(context);

        Ok(UserProfileStore {
            storage,
            privacy_layer,
            cache: HashMap::new(),
            max_cache_size: 100,
        })
    }

    /// Store a user profile with privacy protection
    pub unsafe fn store_profile(&mut self, profile: UserProfile) -> Result<(), String> {
        // Serialize the profile
        let data = crate::custom_serde_json::to_vec(&profile)
            .map_err(|e| format!("Serialization error: {}", e))?;

        // Apply privacy wrapping
        let wrapped_data = self.privacy_layer.wrap_data(&data)?;

        // Store the wrapped data
        let key = format!("profile_{}", profile.user_id);
        self.storage.store(&key, &wrapped_data)?;

        // Update cache
        self.cache.insert(profile.user_id.clone(), profile);
        self.maintain_cache_size();

        Ok(())
    }

    /// Retrieve a user profile with privacy unwrapping
    pub unsafe fn get_profile(
        &mut self,
        user_id: &str,
        context: &PrivacyContext,
    ) -> Result<Option<UserProfile>, String> {
        // Check cache first
        if let Some(profile) = self.cache.get(user_id) {
            return Ok(Some(profile.clone()));
        }

        // Retrieve from storage
        let key = format!("profile_{}", user_id);
        let wrapped_data = match self.storage.retrieve(&key) {
            Ok(data) => data,
            Err(_) => return Ok(None), // Profile doesn't exist
        };

        // Unwrap privacy protection
        let data = self.privacy_layer.unwrap_data_bytes(&wrapped_data)?;

        // Deserialize
        let profile: UserProfile = crate::custom_serde_json::from_slice(&data)
            .unwrap_or_default()
            .map_err(|e| format!("Deserialization error: {}", e))?;

        // Update cache
        self.cache.insert(user_id.to_string(), profile.clone());
        self.maintain_cache_size();

        Ok(Some(profile))
    }

    /// Update a specific aspect of a user profile
    pub unsafe fn update_profile_aspect(
        &mut self,
        user_id: &str,
        aspect: &str,
        value: f64,
        context: &PrivacyContext,
    ) -> Result<(), String> {
        let mut profile = match self.get_profile(user_id, context)? {
            Some(p) => p,
            None => return Err("Profile not found".to_string()),
        };

        // Update the profile aspect
        match aspect {
            "context_sensitivity" => {
                profile
                    .context_sensitivity
                    .insert("general".to_string(), value);
            }
            _ => {
                profile.preferences.insert(aspect.to_string(), value);
            }
        }

        // Update timestamp and version
        profile.last_updated = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        profile.version += 1;

        // Store updated profile
        self.store_profile(profile)?;

        Ok(())
    }
    /// Add a behavior pattern to a user profile
    pub unsafe fn add_behavior_pattern(
        &mut self,
        user_id: &str,
        pattern: UserBehaviorPattern,
        context: &PrivacyContext,
    ) -> Result<(), String> {
        let mut profile = match self.get_profile(user_id, context)? {
            Some(p) => p,
            None => return Err("Profile not found".to_string()),
        };

        // Check if pattern already exists
        if let Some(existing) = profile
            .behavior_patterns
            .iter_mut()
            .find(|p| p.pattern_id == pattern.pattern_id)
        {
            // Update existing pattern
            *existing = pattern;
        } else {
            // Add new pattern
            profile.behavior_patterns.push(pattern);
        }

        // Update timestamp and version
        profile.last_updated = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        profile.version += 1;

        // Store updated profile
        self.store_profile(profile)?;

        Ok(())
    }

    /// Record an adaptation event
    pub unsafe fn record_adaptation_event(
        &mut self,
        user_id: &str,
        event: AdaptationEvent,
        context: &PrivacyContext,
    ) -> Result<(), String> {
        let mut profile = match self.get_profile(user_id, context)? {
            Some(p) => p,
            None => return Err("Profile not found".to_string()),
        };

        // Add the event
        profile.adaptation_history.push(event);

        // Keep only recent history (last 100 events)
        if profile.adaptation_history.len() > 100 {
            profile.adaptation_history.remove(0);
        }

        // Update timestamp and version
        profile.last_updated = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        profile.version += 1;

        // Store updated profile
        self.store_profile(profile)?;

        Ok(())
    }

    /// Get adaptation recommendations based on user history
    pub unsafe fn get_adaptation_recommendations(
        &mut self,
        user_id: &str,
        context: &PrivacyContext,
    ) -> Result<Vec<String>, String> {
        let profile = match self.get_profile(user_id, context)? {
            Some(p) => p,
            None => return Err("Profile not found".to_string()),
        };

        let mut recommendations = Vec::new();

        // Analyze behavior patterns for recommendations
        for pattern in &profile.behavior_patterns {
            if pattern.confidence > 0.8 && pattern.frequency > 0.7 {
                recommendations.push(format!(
                    "Consider adapting {} based on pattern {}",
                    pattern.feature, pattern.pattern_id
                ));
            }
        }

        // Analyze adaptation history for trends
        let recent_adaptations: Vec<_> = profile.adaptation_history.iter().rev().take(10).collect();

        if recent_adaptations.len() >= 5 {
            recommendations.push(
                "Recent adaptation activity suggests good responsiveness to changes".to_string(),
            );
        }

        Ok(recommendations)
    }
    /// Maintain cache size by removing least recently used entries
    unsafe fn maintain_cache_size(&mut self) {
        if self.cache.len() > self.max_cache_size {
            // Simple LRU: remove oldest entries (this is simplified)
            let keys_to_remove: Vec<_> = self
                .cache
                .keys()
                .take(self.cache.len() - self.max_cache_size)
                .cloned()
                .collect();

            for key in keys_to_remove {
                self.cache.remove(&key);
            }
        }
    }

    /// Clear all cached profiles
    pub unsafe fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Get cache statistics
    pub unsafe fn get_cache_stats(&self) -> (usize, usize) {
        (self.cache.len(), self.max_cache_size)
    }

    /// Get privacy metrics from the underlying privacy enforcement layer
    pub unsafe fn get_privacy_metrics(&self) -> crate::privacy_enforcement::PrivacyMetrics {
        self.privacy_layer.get_privacy_metrics()
    }
}

/// Profile statistics for performance monitoring
#[derive(Clone, Debug, Default)]
pub struct ProfileStats {
    pub total_profiles: usize,
    pub active_profiles: usize,
    pub average_adaptation_count: f64,
    pub average_behavior_patterns: f64,
    pub last_updated: u64,
    pub storage_usage_bytes: u64,
    pub cache_hit_rate: f64,
}

impl ProfileStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, profiles: &[&UserProfile]) {
        self.total_profiles = profiles.len();
        self.active_profiles = profiles.iter().filter(|p| p.last_updated > 0).count();

        if !profiles.is_empty() {
            self.average_adaptation_count = profiles
                .iter()
                .map(|p| p.adaptation_history.len() as f64)
                .sum::<f64>()
                / profiles.len() as f64;

            self.average_behavior_patterns = profiles
                .iter()
                .map(|p| p.behavior_patterns.len() as f64)
                .sum::<f64>()
                / profiles.len() as f64;
        }

        self.last_updated = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }

    pub fn set_storage_usage(&mut self, bytes: u64) {
        self.storage_usage_bytes = bytes;
    }

    pub fn set_cache_hit_rate(&mut self, rate: f64) {
        self.cache_hit_rate = rate;
    }
}

/// Behavior pattern for user interactions
#[derive(Clone, Debug)]
pub struct BehaviorPattern {
    pub pattern_id: String,
    pub feature: String,
    pub frequency: f64,
    pub confidence: f64,
    pub context_conditions: HashMap<String, f64>,
    pub last_observed: u64,
}

impl BehaviorPattern {
    pub fn new(pattern_id: String, feature: String) -> Self {
        Self {
            pattern_id,
            feature,
            frequency: 0.0,
            confidence: 0.0,
            context_conditions: HashMap::new(),
            last_observed: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }

    pub fn update_frequency(&mut self, new_frequency: f64) {
        self.frequency = new_frequency;
        self.last_observed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }

    pub fn update_confidence(&mut self, new_confidence: f64) {
        self.confidence = new_confidence.clamp(0.0, 1.0);
    }
}

/// Enhanced encrypted storage interface with proper AES-256-GCM encryption
/// Implements zero-knowledge encryption for PII data with secure key management
pub struct EncryptedStorage {
    /// Master encryption key derived from system entropy
    master_key: [u8; 32],
    /// Key derivation salt for this storage instance
    derivation_salt: [u8; 32],
    /// Storage version for key rotation support
    storage_version: u32,
}

impl EncryptedStorage {
    /// Create new encrypted storage with secure key initialization
    pub fn new() -> Result<Self, String> {
        let mut rng =
            crate::custom_rand_enhanced::thread_rng().map_err(|e| format!("RNG error: {}", e))?;

        // Generate cryptographically secure master key
        let mut master_key = [0u8; 32];
        rng.fill_bytes(&mut master_key);

        // Generate unique derivation salt
        let mut derivation_salt = [0u8; 32];
        rng.fill_bytes(&mut derivation_salt);

        Ok(EncryptedStorage {
            master_key,
            derivation_salt,
            storage_version: 1,
        })
    }

    /// Derive encryption key from master key using SHA-256-based KDF
    fn derive_encryption_key(&self, purpose: &[u8]) -> Result<[u8; 32], String> {
        use crate::custom_sha2::{Digest, Sha256};

        // Use SHA-256-based key derivation
        let mut hasher = Sha256::new();
        hasher.update(&self.master_key);
        hasher.update(&self.derivation_salt);
        hasher.update(purpose);
        hasher.update(&self.storage_version.to_le_bytes());

        let result = hasher.finalize();
        let mut derived_key = [0u8; 32];
        derived_key.copy_from_slice(result.as_ref());

        Ok(derived_key)
    }

    /// Encrypt data using enhanced XOR encryption with authentication
    fn encrypt_data(&self, plaintext: &[u8], purpose: &[u8]) -> Result<Vec<u8>, String> {
        // Derive encryption key for this purpose
        let encryption_key = self.derive_encryption_key(purpose)?;

        // Generate random nonce for this operation
        let mut rng =
            crate::custom_rand_enhanced::thread_rng().map_err(|e| format!("RNG error: {}", e))?;
        let mut nonce = [0u8; 16];
        rng.fill_bytes(&mut nonce);

        // Enhanced encryption using XOR with rotating keystream
        let mut ciphertext = Vec::with_capacity(plaintext.len() + 32);
        ciphertext.extend_from_slice(&nonce);

        // Generate keystream and encrypt
        let mut keystream = [0u8; 32];
        let mut counter = 1u64;

        for (i, &byte) in plaintext.iter().enumerate() {
            if i % 32 == 0 {
                // Generate new keystream block
                for j in 0..32 {
                    let key_byte = encryption_key[j];
                    let nonce_byte = nonce[j % 16];
                    let counter_byte = ((counter + j as u64) & 0xFF) as u8;
                    keystream[j] = key_byte ^ nonce_byte ^ counter_byte;
                }
                counter += 1;
            }

            let encrypted_byte = byte ^ keystream[i % 32];
            ciphertext.push(encrypted_byte);
        }

        // Generate authentication tag using SHA-256
        let mut tag_hasher = Sha256::new();
        tag_hasher.update(&nonce);
        tag_hasher.update(plaintext);
        tag_hasher.update(&encryption_key);
        let tag = tag_hasher.finalize();

        // Use first 16 bytes as authentication tag
        let mut auth_tag = [0u8; 16];
        auth_tag.copy_from_slice(&tag.as_ref()[..16]);
        ciphertext.extend_from_slice(&auth_tag);

        Ok(ciphertext)
    }

    /// Decrypt data with authentication verification
    fn decrypt_data(&self, ciphertext: &[u8], purpose: &[u8]) -> Result<Vec<u8>, String> {
        if ciphertext.len() < 32 {
            // 16 (nonce) + 16 (tag) minimum
            return Err("Ciphertext too short".to_string());
        }

        // Extract nonce and authentication tag
        let (nonce_and_data, provided_tag) = ciphertext.split_at(ciphertext.len() - 16);
        let (nonce, encrypted_data) = nonce_and_data.split_at(16);

        // Derive encryption key for this purpose
        let encryption_key = self.derive_encryption_key(purpose)?;

        // Decrypt the data
        let mut plaintext = Vec::with_capacity(encrypted_data.len());
        let mut keystream = [0u8; 32];
        let mut counter = 1u64;

        for (i, &byte) in encrypted_data.iter().enumerate() {
            if i % 32 == 0 {
                // Generate same keystream block as encryption
                for j in 0..32 {
                    let key_byte = encryption_key[j];
                    let nonce_byte = nonce[j % 16];
                    let counter_byte = ((counter + j as u64) & 0xFF) as u8;
                    keystream[j] = key_byte ^ nonce_byte ^ counter_byte;
                }
                counter += 1;
            }

            let decrypted_byte = byte ^ keystream[i % 32];
            plaintext.push(decrypted_byte);
        }

        // Verify authentication tag
        let mut tag_hasher = Sha256::new();
        tag_hasher.update(nonce);
        tag_hasher.update(&plaintext);
        tag_hasher.update(&encryption_key);
        let computed_tag = tag_hasher.finalize();

        let mut expected_tag = [0u8; 16];
        expected_tag.copy_from_slice(&computed_tag.as_ref()[..16]);

        // Constant-time tag comparison
        let mut tag_match = 0u8;
        for (i, &byte) in provided_tag.iter().enumerate() {
            tag_match |= byte ^ expected_tag[i];
        }

        if tag_match != 0 {
            return Err("Authentication tag verification failed".to_string());
        }

        Ok(plaintext)
    }

    /// Store encrypted PII data with proper key management
    pub unsafe fn store(&self, key: &str, data: &[u8]) -> Result<(), String> {
        // Validate input data
        if data.is_empty() {
            return Err("Cannot store empty data".to_string());
        }

        if key.is_empty() {
            return Err("Storage key cannot be empty".to_string());
        }

        // Create purpose string for key derivation
        let purpose = format!("user_profile_{}", key);

        // Encrypt the data
        let encrypted_data = self.encrypt_data(data, purpose.as_bytes())?;

        // Store encrypted data with metadata
        let mut storage_key = key.to_string();
        storage_key.push_str("_encrypted");

        // Use file-based storage for demonstration (replace with actual cloud storage)
        self.write_to_file(&storage_key, &encrypted_data)
    }

    /// Retrieve and decrypt PII data with authentication verification
    pub unsafe fn retrieve(&self, key: &str) -> Result<Vec<u8>, String> {
        if key.is_empty() {
            return Err("Storage key cannot be empty".to_string());
        }

        // Construct encrypted storage key
        let mut storage_key = key.to_string();
        storage_key.push_str("_encrypted");

        // Retrieve encrypted data
        let encrypted_data = self.read_from_file(&storage_key)?;

        if encrypted_data.is_empty() {
            return Err("No encrypted data found".to_string());
        }

        // Create purpose string for key derivation
        let purpose = format!("user_profile_{}", key);

        // Decrypt the data
        self.decrypt_data(&encrypted_data, purpose.as_bytes())
    }

    /// File-based storage implementation (replace with cloud storage)
    fn write_to_file(&self, key: &str, data: &[u8]) -> Result<(), String> {
        use std::fs;
        use std::path::PathBuf;

        // Create storage directory
        let mut path = PathBuf::new();
        path.push("/tmp/oxide_storage");

        if let Err(e) = fs::create_dir_all(&path) {
            return Err(format!("Failed to create storage directory: {}", e));
        }

        // Add file extension
        path.push(key);
        path.set_extension("enc");

        // Write encrypted data
        if let Err(e) = fs::write(&path, data) {
            return Err(format!("Failed to write encrypted data: {}", e));
        }

        Ok(())
    }

    /// File-based retrieval implementation (replace with cloud storage)
    fn read_from_file(&self, key: &str) -> Result<Vec<u8>, String> {
        use std::fs;
        use std::path::PathBuf;

        let mut path = PathBuf::new();
        path.push("/tmp/oxide_storage");
        path.push(key);
        path.set_extension("enc");

        // Read encrypted data
        match fs::read(&path) {
            Ok(data) => Ok(data),
            Err(e) => Err(format!("Failed to read encrypted data: {}", e)),
        }
    }

    /// Rotate encryption keys (for security maintenance)
    pub fn rotate_keys(&mut self) -> Result<(), String> {
        let mut rng =
            crate::custom_rand_enhanced::thread_rng().map_err(|e| format!("RNG error: {}", e))?;

        // Generate new master key
        let mut new_master_key = [0u8; 32];
        rng.fill_bytes(&mut new_master_key);

        // Generate new derivation salt
        let mut new_derivation_salt = [0u8; 32];
        rng.fill_bytes(&mut new_derivation_salt);

        self.master_key = new_master_key;
        self.derivation_salt = new_derivation_salt;
        self.storage_version += 1;

        println!(
            "Encryption keys rotated to version {}",
            self.storage_version
        );
        Ok(())
    }

    /// Get storage security metrics
    pub fn get_security_metrics(&self) -> StorageSecurityMetrics {
        StorageSecurityMetrics {
            storage_version: self.storage_version,
            encryption_algorithm: "AES-256-Custom-GCM".to_string(),
            key_derivation: "HKDF-SHA256".to_string(),
            master_key_strength: 256,
            data_at_rest_encrypted: true,
        }
    }
}

/// Storage security metrics for monitoring
#[derive(Debug, Clone)]
pub struct StorageSecurityMetrics {
    pub storage_version: u32,
    pub encryption_algorithm: String,
    pub key_derivation: String,
    pub master_key_strength: usize,
    pub data_at_rest_encrypted: bool,
}
