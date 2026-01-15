//! Enhanced Consent Management System
//!
//! Granular consent management with GDPR/CCPA compliance,
//! automated data minimization, and purpose limitation.

use crate::custom_serde::{Deserialize, Serialize};
use crate::{error, info, warn};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Consent types
#[derive(Debug, Clone, PartialEq)]
pub enum ConsentType {
    Essential,          // Required for basic functionality
    Analytics,          // Usage analytics and performance monitoring
    Marketing,          // Marketing communications and personalization
    Personalization,    // AI-driven personalization features
    DataSharing,        // Third-party data sharing
    BehavioralTracking, // Behavioral analysis and profiling
    BiometricData,      // Biometric data collection
    LocationData,       // Location-based services
}

/// Consent status
#[derive(Debug, Clone, PartialEq)]
pub enum ConsentStatus {
    Granted,
    Denied,
    Withdrawn,
    Expired,
    Pending,
}

/// Consent record
#[derive(Debug, Clone)]
pub struct ConsentRecord {
    pub user_id: String,
    pub consent_type: ConsentType,
    pub status: ConsentStatus,
    pub granted_timestamp: Option<Instant>,
    pub withdrawn_timestamp: Option<Instant>,
    pub expiry_timestamp: Option<Instant>,
    pub legal_basis: String,
    pub consent_method: ConsentMethod,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

/// Consent method
#[derive(Debug, Clone)]
pub enum ConsentMethod {
    ExplicitOptIn,
    ImpliedConsent,
    CookieBanner,
    API,
    Email,
    Phone,
    InApp,
    Website,
}

/// Data purpose definition
#[derive(Debug, Clone)]
pub struct DataPurpose {
    pub purpose_id: String,
    pub name: String,
    pub description: String,
    pub required_consent_types: Vec<ConsentType>,
    pub retention_period: Duration,
    pub data_categories: Vec<DataCategory>,
    pub processing_basis: ProcessingBasis,
}

/// Data categories
#[derive(Debug, Clone, PartialEq)]
pub enum DataCategory {
    PersonalIdentifiers,
    ContactInformation,
    BiometricData,
    LocationData,
    BehavioralData,
    FinancialData,
    HealthData,
    EducationalData,
    EmploymentData,
    SocialData,
}

/// Legal processing basis
#[derive(Debug, Clone, PartialEq)]
pub enum ProcessingBasis {
    Consent,
    Contract,
    LegalObligation,
    VitalInterests,
    PublicTask,
    LegitimateInterests,
}

/// Consent configuration
#[derive(Debug, Clone)]
pub struct ConsentConfig {
    pub auto_expiry_days: u32,
    pub require_renewal_notice_days: u32,
    pub enable_granular_consent: bool,
    pub enable_purpose_limitation: bool,
    pub enable_data_minimization: bool,
    pub default_consent_status: ConsentStatus,
}

/// Consent Management System
#[derive(Debug)]
pub struct ConsentManagementSystem {
    /// User consent records
    consent_records: Arc<Mutex<HashMap<String, HashMap<ConsentType, ConsentRecord>>>>,
    /// Data purpose registry
    purpose_registry: Arc<Mutex<HashMap<String, DataPurpose>>>,
    /// Consent configuration
    config: ConsentConfig,
    /// Consent audit log
    audit_log: Arc<Mutex<Vec<ConsentAuditEvent>>>,
}

/// Consent audit event
#[derive(Debug, Clone)]
pub struct ConsentAuditEvent {
    pub event_id: String,
    pub user_id: String,
    pub consent_type: ConsentType,
    pub action: ConsentAction,
    pub timestamp: Instant,
    pub details: String,
    pub ip_address: Option<String>,
}

/// Consent actions
#[derive(Debug, Clone, PartialEq)]
pub enum ConsentAction {
    Granted,
    Denied,
    Withdrawn,
    Renewed,
    Expired,
    Updated,
}

/// Consent request
#[derive(Debug, Clone)]
pub struct ConsentRequest {
    pub user_id: String,
    pub consent_type: ConsentType,
    pub action: ConsentAction,
    pub legal_basis: String,
    pub expiry_period: Option<Duration>,
    pub metadata: crate::custom_serde_json::Value,
}

/// Data minimization result
#[derive(Debug, Clone)]
pub struct DataMinimizationResult {
    pub original_data_categories: Vec<DataCategory>,
    pub retained_data_categories: Vec<DataCategory>,
    pub removed_data_categories: Vec<DataCategory>,
    pub minimizations_applied: Vec<DataMinimizationType>,
}

/// Data minimization types
#[derive(Debug, Clone, PartialEq)]
pub enum DataMinimizationType {
    RemoveExcessFields,
    ReducePrecision,
    AnonymizeIdentifiers,
    AggregateData,
    PseudonymizeData,
    DeleteExpiredData,
}

impl ConsentManagementSystem {
    /// Create new consent management system
    pub async fn new(config: ConsentConfig) -> Result<Self, String> {
        info!("Initializing Enhanced Consent Management System");

        let consent_records = Arc::new(Mutex::new(HashMap::new()));
        let purpose_registry = Arc::new(Mutex::new(HashMap::new()));
        let audit_log = Arc::new(Mutex::new(Vec::new()));

        let system = Self {
            consent_records,
            purpose_registry,
            config,
            audit_log,
        };

        // Initialize default data purposes
        system.initialize_default_purposes().await?;

        // Start background tasks
        system.start_background_tasks().await?;

        Ok(system)
    }

    /// Grant consent for a specific type
    pub async fn grant_consent(
        &self,
        request: ConsentRequest,
        ip_address: Option<String>,
    ) -> Result<(), String> {
        let user_id = &request.user_id;
        let consent_type = &request.consent_type;

        // Validate request
        if request.legal_basis.is_empty() {
            return Err("Legal basis is required for consent".to_string());
        }

        let expiry_timestamp = if let Some(expiry_period) = request.expiry_period {
            Some(Instant::now() + expiry_period)
        } else {
            Some(
                Instant::now()
                    + Duration::from_secs(self.config.auto_expiry_days as u64 * 24 * 3600),
            )
        };

        let consent_record = ConsentRecord {
            user_id: user_id.clone(),
            consent_type: consent_type.clone(),
            status: ConsentStatus::Granted,
            granted_timestamp: Some(Instant::now()),
            withdrawn_timestamp: None,
            expiry_timestamp,
            legal_basis: request.legal_basis,
            consent_method: ConsentMethod::API,
            ip_address,
            user_agent: None,
        };

        // Store consent record
        {
            let mut records = self.consent_records.lock().map_err(|e| e.to_string())?;
            let user_consents = records.entry(user_id.clone()).or_insert_with(HashMap::new);
            user_consents.insert(consent_type.clone(), consent_record);
        }

        // Log audit event
        self.log_audit_event(
            user_id,
            consent_type,
            ConsentAction::Granted,
            "Consent granted".to_string(),
            ip_address,
        )
        .await;

        info!(
            "Consent granted for user: {}, type: {:?}",
            user_id, consent_type
        );
        Ok(())
    }

    /// Withdraw consent for a specific type
    pub async fn withdraw_consent(
        &self,
        user_id: &str,
        consent_type: &ConsentType,
        ip_address: Option<String>,
    ) -> Result<(), String> {
        // Update consent record
        {
            let mut records = self.consent_records.lock().map_err(|e| e.to_string())?;

            if let Some(user_consents) = records.get_mut(user_id) {
                if let Some(record) = user_consents.get_mut(consent_type) {
                    record.status = ConsentStatus::Withdrawn;
                    record.withdrawn_timestamp = Some(Instant::now());
                } else {
                    return Err(format!(
                        "No consent record found for user: {}, type: {:?}",
                        user_id, consent_type
                    ));
                }
            } else {
                return Err(format!("No consent records found for user: {}", user_id));
            }
        }

        // Log audit event
        self.log_audit_event(
            user_id,
            consent_type,
            ConsentAction::Withdrawn,
            "Consent withdrawn".to_string(),
            ip_address,
        )
        .await;

        info!(
            "Consent withdrawn for user: {}, type: {:?}",
            user_id, consent_type
        );
        Ok(())
    }

    /// Check if user has valid consent for a specific type
    pub async fn has_valid_consent(
        &self,
        user_id: &str,
        consent_type: &ConsentType,
    ) -> Result<bool, String> {
        let records = self.consent_records.lock().map_err(|e| e.to_string())?;

        if let Some(user_consents) = records.get(user_id) {
            if let Some(record) = user_consents.get(consent_type) {
                match record.status {
                    ConsentStatus::Granted => {
                        // Check if consent has expired
                        if let Some(expiry) = record.expiry_timestamp {
                            if expiry > Instant::now() {
                                return Ok(true);
                            } else {
                                return Ok(false);
                            }
                        }
                        Ok(true)
                    }
                    ConsentStatus::Withdrawn | ConsentStatus::Denied | ConsentStatus::Expired => {
                        Ok(false)
                    }
                    ConsentStatus::Pending => Ok(false),
                }
            } else {
                Ok(false)
            }
        } else {
            Ok(false)
        }
    }

    /// Get user's consent status for all types
    pub async fn get_user_consent_status(
        &self,
        user_id: &str,
    ) -> Result<HashMap<ConsentType, ConsentStatus>, String> {
        let records = self.consent_records.lock().map_err(|e| e.to_string())?;

        if let Some(user_consents) = records.get(user_id) {
            let status_map: HashMap<ConsentType, ConsentStatus> = user_consents
                .iter()
                .map(|(consent_type, record)| (consent_type.clone(), record.status.clone()))
                .collect();
            Ok(status_map)
        } else {
            Ok(HashMap::new())
        }
    }

    /// Register a new data purpose
    pub async fn register_data_purpose(&self, purpose: DataPurpose) -> Result<(), String> {
        let mut registry = self.purpose_registry.lock().map_err(|e| e.to_string())?;
        registry.insert(purpose.purpose_id.clone(), purpose);

        info!("Data purpose registered: {}", purpose.name);
        Ok(())
    }

    /// Check if user consent is sufficient for a data purpose
    pub async fn has_consent_for_purpose(
        &self,
        user_id: &str,
        purpose_id: &str,
    ) -> Result<bool, String> {
        let registry = self.purpose_registry.lock().map_err(|e| e.to_string())?;

        if let Some(purpose) = registry.get(purpose_id) {
            // Check if user has consent for all required consent types
            for consent_type in &purpose.required_consent_types {
                if !self.has_valid_consent(user_id, consent_type).await? {
                    return Ok(false);
                }
            }
            Ok(true)
        } else {
            Err(format!("Data purpose not found: {}", purpose_id))
        }
    }

    /// Apply data minimization based on consent and purpose
    pub async fn apply_data_minimization(
        &self,
        user_id: &str,
        data: &crate::custom_serde_json::Value,
        purpose_id: &str,
    ) -> Result<DataMinimizationResult, String> {
        if !self.config.enable_data_minimization {
            return Ok(DataMinimizationResult {
                original_data_categories: Vec::new(),
                retained_data_categories: Vec::new(),
                removed_data_categories: Vec::new(),
                minimizations_applied: Vec::new(),
            });
        }

        let registry = self.purpose_registry.lock().map_err(|e| e.to_string())?;
        let purpose = registry
            .get(purpose_id)
            .ok_or_else(|| format!("Data purpose not found: {}", purpose_id))?;

        // Check consent for this purpose
        if !self.has_consent_for_purpose(user_id, purpose_id).await? {
            return Err("Insufficient consent for data purpose".to_string());
        }

        // Apply data minimization based on purpose
        let minimizations_applied = self.calculate_minimizations(&purpose, data)?;
        let original_categories = self.identify_data_categories(data)?;

        // Apply minimizations (simplified)
        let minimized_data = self.apply_minimizations(data, &minimizations_applied)?;
        let retained_categories = self.identify_data_categories(&minimized_data)?;

        let removed_categories: Vec<DataCategory> = original_categories
            .iter()
            .filter(|cat| !retained_categories.contains(cat))
            .cloned()
            .collect();

        Ok(DataMinimizationResult {
            original_data_categories: original_categories,
            retained_data_categories: retained_categories,
            removed_data_categories: removed_categories,
            minimizations_applied,
        })
    }

    /// Process consent withdrawal and data deletion
    pub async fn process_consent_withdrawal(
        &self,
        user_id: &str,
        consent_type: &ConsentType,
    ) -> Result<(), String> {
        // Withdraw consent
        self.withdraw_consent(user_id, consent_type, None).await?;

        // Find and delete associated data
        let records = self.consent_records.lock().map_err(|e| e.to_string())?;

        if let Some(user_consents) = records.get(user_id) {
            if let Some(record) = user_consents.get(consent_type) {
                // Delete data associated with this consent type
                info!(
                    "Deleting data for user: {}, consent type: {:?}",
                    user_id, consent_type
                );

                // In production, this would trigger actual data deletion
                // For now, we just log the action
                self.log_audit_event(
                    user_id,
                    consent_type,
                    ConsentAction::Withdrawn,
                    format!(
                        "Data deletion initiated for consent type: {:?}",
                        consent_type
                    ),
                    None,
                )
                .await;
            }
        }

        Ok(())
    }

    /// Generate consent report for compliance
    pub async fn generate_consent_report(&self) -> Result<ConsentReport, String> {
        let records = self.consent_records.lock().map_err(|e| e.to_string())?;
        let registry = self.purpose_registry.lock().map_err(|e| e.to_string())?;

        let total_users = records.len();
        let mut consent_statistics = HashMap::new();

        // Calculate consent statistics
        for (user_id, user_consents) in records.iter() {
            for (consent_type, record) in user_consents {
                let stat = consent_statistics
                    .entry(consent_type.clone())
                    .or_insert_with(|| ConsentStat::new());
                stat.total_users += 1;

                match record.status {
                    ConsentStatus::Granted => stat.granted_count += 1,
                    ConsentStatus::Denied => stat.denied_count += 1,
                    ConsentStatus::Withdrawn => stat.withdrawn_count += 1,
                    ConsentStatus::Expired => stat.expired_count += 1,
                    ConsentStatus::Pending => stat.pending_count += 1,
                }
            }
        }

        Ok(ConsentReport {
            generation_timestamp: Instant::now(),
            total_users,
            consent_statistics,
            data_purposes: registry.len(),
            audit_events_count: self.audit_log.lock().map_err(|e| e.to_string())?.len(),
        })
    }

    /// Initialize default data purposes
    async fn initialize_default_purposes(&self) -> Result<(), String> {
        let default_purposes = vec![
            DataPurpose {
                purpose_id: "essential_services".to_string(),
                name: "Essential Services".to_string(),
                description: "Basic functionality and user authentication".to_string(),
                required_consent_types: vec![ConsentType::Essential],
                retention_period: Duration::from_secs(365 * 24 * 3600), // 1 year
                data_categories: vec![
                    DataCategory::PersonalIdentifiers,
                    DataCategory::ContactInformation,
                ],
                processing_basis: ProcessingBasis::Contract,
            },
            DataPurpose {
                purpose_id: "personalization".to_string(),
                name: "AI Personalization".to_string(),
                description: "AI-driven content and feature personalization".to_string(),
                required_consent_types: vec![
                    ConsentType::Personalization,
                    ConsentType::BehavioralTracking,
                ],
                retention_period: Duration::from_secs(730 * 24 * 3600), // 2 years
                data_categories: vec![
                    DataCategory::BehavioralData,
                    DataCategory::PersonalIdentifiers,
                ],
                processing_basis: ProcessingBasis::Consent,
            },
        ];

        for purpose in default_purposes {
            self.register_data_purpose(purpose).await?;
        }

        info!(
            "Initialized {} default data purposes",
            default_purposes.len()
        );
        Ok(())
    }

    /// Start background tasks
    async fn start_background_tasks(&self) -> Result<(), String> {
        // Consent expiry monitoring
        let consent_records = self.consent_records.clone();
        let audit_log = self.audit_log.clone();

        crate::spawn(async move {
            let mut interval = crate::custom_tokio::time::interval(Duration::from_secs(3600)); // Hourly

            loop {
                interval.tick().await;

                let mut records = consent_records.lock().map_err(|e| e.to_string()).unwrap();
                let mut expired_consents = Vec::new();

                let now = Instant::now();

                // Check for expired consents
                for (user_id, user_consents) in records.iter_mut() {
                    for (consent_type, record) in user_consents.iter_mut() {
                        if let Some(expiry) = record.expiry_timestamp {
                            if expiry <= now && record.status == ConsentStatus::Granted {
                                record.status = ConsentStatus::Expired;
                                expired_consents.push((user_id.clone(), consent_type.clone()));
                            }
                        }
                    }
                }

                // Log expired consents
                for (user_id, consent_type) in expired_consents {
                    let mut log = audit_log.lock().map_err(|e| e.to_string()).unwrap();
                    log.push(ConsentAuditEvent {
                        event_id: format!(
                            "expired_{}_{}",
                            user_id,
                            std::time::SystemTime::now().timestamp()
                        ),
                        user_id,
                        consent_type,
                        action: ConsentAction::Expired,
                        timestamp: Instant::now(),
                        details: "Consent automatically expired".to_string(),
                        ip_address: None,
                    });
                }
            }
        });

        info!("Background consent management tasks started");
        Ok(())
    }

    /// Log audit event
    async fn log_audit_event(
        &self,
        user_id: &str,
        consent_type: &ConsentType,
        action: ConsentAction,
        details: String,
        ip_address: Option<String>,
    ) {
        let mut log = self.audit_log.lock().map_err(|e| e.to_string()).unwrap();

        log.push(ConsentAuditEvent {
            event_id: format!("audit_{}", std::time::SystemTime::now().timestamp_nanos()),
            user_id: user_id.to_string(),
            consent_type: consent_type.clone(),
            action,
            timestamp: Instant::now(),
            details,
            ip_address,
        });

        // Keep only last 10,000 events to prevent memory bloat
        if log.len() > 10000 {
            log.remove(0);
        }
    }

    /// Helper methods for data minimization
    fn calculate_minimizations(
        &self,
        purpose: &DataPurpose,
        data: &crate::custom_serde_json::Value,
    ) -> Result<Vec<DataMinimizationType>, String> {
        let mut minimizations = Vec::new();

        // Apply minimizations based on purpose and data
        if purpose.data_categories.len() > 3 {
            minimizations.push(DataMinimizationType::RemoveExcessFields);
        }

        // Check for precision reduction opportunities
        if data.is_object() {
            minimizations.push(DataMinimizationType::ReducePrecision);
        }

        // Always apply pseudonymization for personal data
        if purpose
            .data_categories
            .iter()
            .any(|cat| matches!(cat, DataCategory::PersonalIdentifiers))
        {
            minimizations.push(DataMinimizationType::PseudonymizeData);
        }

        Ok(minimizations)
    }

    fn apply_minimizations(
        &self,
        data: &crate::custom_serde_json::Value,
        minimizations: &[DataMinimizationType],
    ) -> Result<crate::custom_serde_json::Value, String> {
        let mut result = data.clone();

        for minimization in minimizations {
            match minimization {
                DataMinimizationType::RemoveExcessFields => {
                    // Simplified field removal
                    if let Some(obj) = result.as_object_mut() {
                        obj.retain(|k, _| !k.starts_with("_") && !k.starts_with("temp"));
                    }
                }
                DataMinimizationType::ReducePrecision => {
                    // Reduce numerical precision
                    result = self.reduce_precision(&result)?;
                }
                DataMinimizationType::AnonymizeIdentifiers => {
                    result = self.anonymize_identifiers(&result)?;
                }
                DataMinimizationType::PseudonymizeData => {
                    result = self.pseudonymize_data(&result)?;
                }
                _ => {
                    // Other minimizations would be implemented here
                }
            }
        }

        Ok(result)
    }

    fn reduce_precision(
        &self,
        data: &crate::custom_serde_json::Value,
    ) -> Result<crate::custom_serde_json::Value, String> {
        match data {
            crate::custom_serde_json::Value::Number(num) => {
                if let Some(f) = num.as_f64() {
                    let reduced = (f * 100.0).round() / 100.0; // Reduce to 2 decimal places
                    Ok(crate::custom_serde_json::Value::Number(
                        crate::custom_serde_json::Number::from_f64(reduced).unwrap(),
                    ))
                } else {
                    Ok(data.clone())
                }
            }
            crate::custom_serde_json::Value::Array(arr) => {
                let reduced: Vec<_> = arr
                    .iter()
                    .map(|v| self.reduce_precision(v))
                    .collect::<Result<_, _>>()?;
                Ok(crate::custom_serde_json::Value::Array(reduced))
            }
            crate::custom_serde_json::Value::Object(obj) => {
                let mut reduced = std::collections::HashMap::new();
                for (k, v) in obj {
                    reduced.insert(k.clone(), self.reduce_precision(v)?);
                }
                Ok(crate::custom_serde_json::Value::Object(reduced))
            }
            _ => Ok(data.clone()),
        }
    }

    fn anonymize_identifiers(
        &self,
        data: &crate::custom_serde_json::Value,
    ) -> Result<crate::custom_serde_json::Value, String> {
        match data {
            crate::custom_serde_json::Value::String(s) if s.len() > 8 => {
                let anonymized = format!("{}****{}", &s[..4], &s[s.len() - 4..]);
                Ok(crate::custom_serde_json::Value::String(anonymized))
            }
            crate::custom_serde_json::Value::Array(arr) => {
                let anonymized: Vec<_> = arr
                    .iter()
                    .map(|v| self.anonymize_identifiers(v))
                    .collect::<Result<_, _>>()?;
                Ok(crate::custom_serde_json::Value::Array(anonymized))
            }
            crate::custom_serde_json::Value::Object(obj) => {
                let mut anonymized = std::collections::HashMap::new();
                for (k, v) in obj {
                    anonymized.insert(k.clone(), self.anonymize_identifiers(v)?);
                }
                Ok(crate::custom_serde_json::Value::Object(anonymized))
            }
            _ => Ok(data.clone()),
        }
    }

    fn pseudonymize_data(
        &self,
        data: &crate::custom_serde_json::Value,
    ) -> Result<crate::custom_serde_json::Value, String> {
        // Simplified pseudonymization - replace with actual implementation
        self.anonymize_identifiers(data)
    }

    fn identify_data_categories(
        &self,
        data: &crate::custom_serde_json::Value,
    ) -> Result<Vec<DataCategory>, String> {
        let mut categories = Vec::new();

        // Simplified category detection based on data structure
        if data.is_object() {
            let obj = data.as_object().unwrap();

            if obj.contains_key("email") || obj.contains_key("phone") || obj.contains_key("name") {
                categories.push(DataCategory::PersonalIdentifiers);
                categories.push(DataCategory::ContactInformation);
            }

            if obj.contains_key("location") || obj.contains_key("coordinates") {
                categories.push(DataCategory::LocationData);
            }

            if obj.contains_key("behavior") || obj.contains_key("interactions") {
                categories.push(DataCategory::BehavioralData);
            }
        }

        Ok(categories)
    }
}

/// Supporting data structures

#[derive(Debug, Clone)]
pub struct ConsentStat {
    pub total_users: u64,
    pub granted_count: u64,
    pub denied_count: u64,
    pub withdrawn_count: u64,
    pub expired_count: u64,
    pub pending_count: u64,
}

impl ConsentStat {
    pub fn new() -> Self {
        Self {
            total_users: 0,
            granted_count: 0,
            denied_count: 0,
            withdrawn_count: 0,
            expired_count: 0,
            pending_count: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConsentReport {
    pub generation_timestamp: Instant,
    pub total_users: usize,
    pub consent_statistics: HashMap<ConsentType, ConsentStat>,
    pub data_purposes: usize,
    pub audit_events_count: usize,
}

impl Default for ConsentConfig {
    fn default() -> Self {
        Self {
            auto_expiry_days: 365,
            require_renewal_notice_days: 30,
            enable_granular_consent: true,
            enable_purpose_limitation: true,
            enable_data_minimization: true,
            default_consent_status: ConsentStatus::Pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consent_granting() {
        crate::custom_tokio::Runtime::new().block_on(async {
            let config = ConsentConfig::default();
            let system = ConsentManagementSystem::new(config).await.unwrap();

            let request = ConsentRequest {
                user_id: "user123".to_string(),
                consent_type: ConsentType::Personalization,
                action: ConsentAction::Granted,
                legal_basis: "User consent".to_string(),
                expiry_period: Some(Duration::from_secs(86400)),
                metadata: crate::json!({"source" => "web_form"}),
            };

            let result = system
                .grant_consent(request, Some("192.168.1.1".to_string()))
                .await;
            assert!(result.is_ok());

            let has_consent = system
                .has_valid_consent("user123", &ConsentType::Personalization)
                .await;
            assert!(has_consent.is_ok());
            assert!(has_consent.unwrap());
        });
    }

    #[test]
    fn test_consent_withdrawal() {
        crate::custom_tokio::Runtime::new().block_on(async {
            let config = ConsentConfig::default();
            let system = ConsentManagementSystem::new(config).await.unwrap();

            let request = ConsentRequest {
                user_id: "user123".to_string(),
                consent_type: ConsentType::Personalization,
                action: ConsentAction::Granted,
                legal_basis: "User consent".to_string(),
                expiry_period: None,
                metadata: crate::json!({}),
            };

            system.grant_consent(request, None).await.unwrap();

            let result = system
                .withdraw_consent("user123", &ConsentType::Personalization, None)
                .await;
            assert!(result.is_ok());

            let has_consent = system
                .has_valid_consent("user123", &ConsentType::Personalization)
                .await;
            assert!(has_consent.is_ok());
            assert!(!has_consent.unwrap());
        });
    }

    #[test]
    fn test_data_purpose_registration() {
        crate::custom_tokio::Runtime::new().block_on(async {
            let config = ConsentConfig::default();
            let system = ConsentManagementSystem::new(config).await.unwrap();

            let purpose = DataPurpose {
                purpose_id: "test_purpose".to_string(),
                name: "Test Purpose".to_string(),
                description: "A test data purpose".to_string(),
                required_consent_types: vec![ConsentType::Essential],
                retention_period: Duration::from_secs(86400),
                data_categories: vec![DataCategory::PersonalIdentifiers],
                processing_basis: ProcessingBasis::Consent,
            };

            let result = system.register_data_purpose(purpose).await;
            assert!(result.is_ok());
        });
    }
}
