# Oxide AI Fact-Checking System - Technical Reference

## API Reference

### Core System API

#### FactCheckingSystem

The main entry point for all fact-checking operations.

```rust
pub struct FactCheckingSystem {
    pub extraction_engine: FactExtractionEngine,
    pub verification_pipeline: VerificationPipeline,
    pub authentication_system: FactAuthenticationSystem,
    pub knowledge_extension: FactCheckingKnowledgeExtension,
    pub confirmation_ui: FactConfirmationUI,
    pub system_config: FactCheckingConfig,
}
```

##### Methods

**`fn new() -> Self`**
- Creates a new fact-checking system with default configuration
- Initializes all components with sensible defaults
- Returns: New `FactCheckingSystem` instance

**`fn with_config(config: FactCheckingConfig) -> Self`**
- Creates a fact-checking system with custom configuration
- Parameters: 
  - `config`: Custom configuration settings
- Returns: New `FactCheckingSystem` instance with custom settings

**`async fn process_fact(&self, fact_content: &str, context: &ContextData, user_state: &UserEmotionalState) -> Result<FactProcessingResultSet, String>`**
- Processes a fact through the complete fact-checking pipeline
- Parameters:
  - `fact_content`: The text content to be fact-checked
  - `context`: Current user context data
  - `user_state`: Current emotional and cognitive state
- Returns: Complete processing results with verification status
- Errors: String with error description if processing fails

**`fn get_system_status(&self) -> FactCheckingStatus`**
- Returns current system status and component health
- Returns: Status information for all system components

---

### Fact Extraction API

#### FactExtractionEngine

Handles extraction and initial analysis of factual claims.

```rust
pub struct FactExtractionEngine {
    pub nlp_processor: AdvancedNLPEngine,
    pub confidence_scorer: ConfidenceScorer,
    pub knowledge_classifier: KnowledgeTypeClassifier,
    pub extraction_rules: Vec<ExtractionRule>,
    pub fact_cache: FactCache,
}
```

##### Methods

**`async fn extract_facts_from_context(&self, content: &str, context: &ContextData, user_state: &UserEmotionalState) -> Result<Vec<ExtractedFact>, String>`**
- Extracts facts from the provided content
- Parameters:
  - `content`: Text content to analyze
  - `context`: Current context data
  - `user_state`: Current user emotional state
- Returns: Vector of extracted facts
- Errors: String with extraction error details

**`async fn calculate_confidence_score(&self, fact: &ExtractedFact, context: &ContextData, user_state: &UserEmotionalState) -> Result<f64, String>`**
- Calculates confidence score for an extracted fact
- Parameters:
  - `fact`: The fact to score
  - `context`: Current context data
  - `user_state`: Current user state
- Returns: Confidence score between 0.0 and 1.0
- Errors: String with scoring error details

##### Configuration

```rust
pub struct FactCheckingConfig {
    pub confidence_thresholds: ConfidenceThresholds,
    pub verification_settings: VerificationSettings,
    pub privacy_settings: PrivacySettings,
    pub performance_settings: PerformanceSettings,
}
```

**Confidence Thresholds**
- `auto_accept: f64` - Threshold for automatic fact acceptance (default: 0.85)
- `secondary_verify: f64` - Threshold for secondary verification (default: 0.60)
- `multi_source_verify: f64` - Threshold for multi-source verification (default: 0.30)
- `user_confirmation: f64` - Threshold requiring user confirmation (default: 0.30)

---

### Verification API

#### VerificationPipeline

Multi-source verification system with Byzantine fault tolerance.

```rust
pub struct VerificationPipeline {
    pub ai_cross_validator: AICrossValidator,
    pub knowledge_graph_validator: KnowledgeGraphValidator,
    pub temporal_validator: TemporalConsistencyValidator,
    pub consensus_engine: ByzantineConsensusEngine,
    pub verification_cache: VerificationCache,
    pub max_parallel_validators: usize,
}
```

##### Methods

**`async fn verify_fact_secondary(&self, fact: &ExtractedFact, initial_confidence: f64) -> Result<VerificationResult, String>`**
- Performs secondary verification for medium-confidence facts
- Parameters:
  - `fact`: The fact to verify
  - `initial_confidence`: Initial confidence score
- Returns: Verification result with detailed status
- Errors: String with verification error details

**`async fn verify_fact_multi_source(&self, fact: &ExtractedFact, initial_confidence: f64) -> Result<VerificationResult, String>`**
- Performs comprehensive multi-source verification
- Parameters:
  - `fact`: The fact to verify
  - `initial_confidence`: Initial confidence score
- Returns: Comprehensive verification result
- Errors: String with verification error details

##### Verification Status Types

```rust
pub enum VerificationStatus {
    Verified,              // High confidence, multi-source validation
    PartiallyVerified,     // Medium confidence, some validation sources
    Contradicted,          // Conflicting evidence found
    Uncertain,             // Insufficient evidence for conclusion
    RequiresConfirmation,  // Human judgment required
    Failed,                // Verification process failed
}
```

##### Verification Sources

```rust
pub enum VerificationSource {
    AICrossValidation,     // Multiple AI model consensus
    KnowledgeGraph,        // Knowledge base correlation
    TemporalConsistency,   // Time-based consistency check
    SemanticAnalysis,      // Linguistic consistency
    ExternalValidation,    // External source verification
    UserConfirmation,      // Human validation
}
```

---

### Authentication API

#### FactAuthenticationSystem

Cryptographic authentication and integrity verification.

```rust
pub struct FactAuthenticationSystem {
    pub local_key_manager: LocalKeyManager,
    pub signing_engine: CryptographicSigningEngine,
    pub zkp_validator: ZeroKnowledgeProofValidator,
    pub integrity_checker: IntegrityChecker,
    pub authentication_cache: AuthenticationCache,
}
```

##### Methods

**`async fn authenticate_fact(&self, fact: &VerificationResult) -> Result<AuthenticationResult, String>`**
- Authenticates a verified fact using cryptographic methods
- Parameters:
  - `fact`: The verification result to authenticate
- Returns: Authentication result with cryptographic proof
- Errors: String with authentication error details

##### Authentication Result

```rust
pub struct AuthenticationResult {
    pub fact_id: String,
    pub is_authentic: bool,
    pub confidence_score: f64,
    pub authentication_metadata: AuthenticationMetadata,
    pub verification_chain: Vec<VerificationStep>,
}
```

##### Security Levels

```rust
pub enum SecurityLevel {
    Low,              // Basic security
    Medium,           // Standard security
    High,             // Enhanced security
    QuantumResistant, // Post-quantum security
    PostQuantum,      // Full post-quantum cryptography
}
```

---

### Knowledge Graph Integration API

#### KnowledgeGraphIntegrationSystem

Integration with Oxide's 28-knowledge-type framework.

```rust
pub struct KnowledgeGraphIntegrationSystem {
    pub knowledge_type_extender: KnowledgeTypeExtender,
    pub cross_system_correlator: CrossSystemCorrelator,
    pub temporal_data_preserver: TemporalDataPreserver,
    pub validation_pipeline_integration: ValidationPipelineIntegration,
    pub cross_system_learner: CrossSystemLearner,
    pub concept_resolution_engine: ConceptResolutionEngine,
    pub fact_validation_coordinator: FactValidationCoordinator,
}
```

##### Methods

**`async fn integrate_fact_with_knowledge_graph(&self, fact_extraction: &FactExtractionResult, verification_result: &VerificationResult) -> Result<KnowledgeGraphIntegrationResult, String>`**
- Integrates a fact with the knowledge graph system
- Parameters:
  - `fact_extraction`: The extracted fact data
  - `verification_result`: The verification results
- Returns: Integration result with correlation data
- Errors: String with integration error details

**`async fn update_knowledge_graph_with_insights(&self, validation_insights: &ValidationInsights) -> Result<(), String>`**
- Updates the knowledge graph with validation insights
- Parameters:
  - `validation_insights`: Insights from validation processes
- Returns: Empty result on success
- Errors: String with update error details

---

### UX Interface API

#### UXFactConfirmationSystem

Emotion-aware user interface for fact confirmation.

```rust
pub struct UXFactConfirmationSystem {
    pub emotion_aware_processor: EmotionAwareFactProcessor,
    pub progressive_disclosure_manager: ProgressiveDisclosureManager,
    pub adaptive_ui_coordinator: AdaptiveUICoordinator,
    pub confirmation_workflow_engine: ConfirmationWorkflowEngine,
    pub user_state_adapter: UserStateAdapter,
    pub ui_component_library: UIComponentLibrary,
    pub interaction_tracker: InteractionTracker,
}
```

##### Methods

**`async fn process_fact_confirmation(&mut self, fact_content: &str, verification_result: &VerificationResult, user_indicators: &EmotionalIndicators, context: &str) -> Result<UXConfirmationResult, String>`**
- Processes fact confirmation with emotion-aware UX optimization
- Parameters:
  - `fact_content`: The fact content to present
  - `verification_result`: The verification result
  - `user_indicators`: Current emotional indicators
  - `context`: Current context string
- Returns: UX-optimized confirmation interface
- Errors: String with UX processing error details

##### Disclosure Levels

```rust
pub enum DisclosureLevel {
    Minimal,   // Essential information only
    Basic,     // Key facts with simple confirmation
    Moderate,  // More details with sources
    Detailed,  // Comprehensive information
}
```

---

## Configuration Guide

### System Configuration

#### Basic Configuration

```rust
use oxide_fact_checking::{FactCheckingSystem, FactCheckingConfig, ConfidenceThresholds};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = FactCheckingConfig {
        confidence_thresholds: ConfidenceThresholds {
            auto_accept: 0.90,      // More conservative auto-acceptance
            secondary_verify: 0.65, // Slightly higher secondary verification
            multi_source_verify: 0.35, // Lower multi-source threshold
            user_confirmation: 0.35, // Higher user confirmation threshold
        },
        verification_settings: VerificationSettings {
            byzantine_threshold: 5,  // More validators for critical facts
            consensus_threshold: 0.75, // Higher consensus requirement
            max_verification_time_ms: 3000, // 3 second timeout
            parallel_verification: true,
        },
        privacy_settings: PrivacySettings {
            local_processing_only: true,
            zero_knowledge_verification: true,
            data_retention_hours: 48, // Keep data for 2 days
            encryption_level: EncryptionLevel::PostQuantum,
        },
        performance_settings: PerformanceSettings {
            max_concurrent_verifications: 20,
            cache_verified_facts: true,
            cache_ttl_hours: 2,
            enable_lazy_loading: true,
        },
    };
    
    let fact_checker = FactCheckingSystem::with_config(config);
    Ok(())
}
```

#### Advanced Configuration

```rust
// Custom extraction rules
let mut extraction_rules = Vec::new();
extraction_rules.push(ExtractionRule {
    rule_id: "scientific_facts".to_string(),
    pattern: ExtractionPattern::SemanticTemplate(
        "According to [source], [fact] is [value]".to_string()
    ),
    confidence_boost: 0.15,
    applicable_types: vec![FactType::Statistical, FactType::Numerical],
    priority: 1,
});

// Custom verification settings
let verification_settings = VerificationSettings {
    byzantine_threshold: 7,  // More validators for scientific facts
    consensus_threshold: 0.80, // Higher consensus for scientific claims
    max_verification_time_ms: 5000, // Longer timeout for complex verification
    parallel_verification: true,
};

// Knowledge graph integration settings
let knowledge_graph_config = KnowledgeGraphIntegrationConfig {
    enable_cross_domain_correlation: true,
    correlation_threshold: 0.75,
    enable_temporal_learning: true,
    adaptation_rate: 0.1,
};

// UX configuration
let ux_config = UXConfiguration {
    emotion_awareness_enabled: true,
    progressive_disclosure_enabled: true,
    accessibility_compliance_level: AccessibilityLevel::WCAG_AA,
    adaptive_timing_enabled: true,
};
```

### Environment-Specific Configurations

#### Development Configuration

```rust
fn create_development_config() -> FactCheckingConfig {
    FactCheckingConfig {
        confidence_thresholds: ConfidenceThresholds {
            auto_accept: 0.95,      // Very conservative in development
            secondary_verify: 0.70,
            multi_source_verify: 0.40,
            user_confirmation: 0.40,
        },
        verification_settings: VerificationSettings {
            byzantine_threshold: 1,  // Single validator for speed
            consensus_threshold: 0.60, // Lower threshold for development
            max_verification_time_ms: 1000, // Fast verification
            parallel_verification: false, // Sequential for debugging
        },
        privacy_settings: PrivacySettings {
            local_processing_only: true,
            zero_knowledge_verification: false, // Disable for development
            data_retention_hours: 1, // Short retention
            encryption_level: EncryptionLevel::AES256,
        },
        performance_settings: PerformanceSettings {
            max_concurrent_verifications: 5, // Limited concurrency
            cache_verified_facts: false, // No caching for fresh results
            cache_ttl_hours: 0,
            enable_lazy_loading: false, // Load everything upfront
        },
    }
}
```

#### Production Configuration

```rust
fn create_production_config() -> FactCheckingConfig {
    FactCheckingConfig {
        confidence_thresholds: ConfidenceThresholds {
            auto_accept: 0.85,      // Standard production thresholds
            secondary_verify: 0.60,
            multi_source_verify: 0.30,
            user_confirmation: 0.30,
        },
        verification_settings: VerificationSettings {
            byzantine_threshold: 5,  // Robust validation
            consensus_threshold: 0.67, // Standard consensus
            max_verification_time_ms: 2000,
            parallel_verification: true,
        },
        privacy_settings: PrivacySettings {
            local_processing_only: true,
            zero_knowledge_verification: true,
            data_retention_hours: 24,
            encryption_level: EncryptionLevel::PostQuantum,
        },
        performance_settings: PerformanceSettings {
            max_concurrent_verifications: 50,
            cache_verified_facts: true,
            cache_ttl_hours: 4,
            enable_lazy_loading: true,
        },
    }
}
```

---

## Data Flow Documentation

### Processing Pipeline

```mermaid
graph TD
    A[Input Content] --> B[Fact Extraction]
    B --> C[Confidence Scoring]
    C --> D{Confidence Threshold}
    
    D -->|High (>0.85)| E[Auto-Accept]
    D -->|Medium (0.60-0.85)| F[Secondary Verification]
    D -->|Low (0.30-0.60)| G[Multi-Source Verification]
    D -->|Critical (<0.30)| H[User Confirmation Required]
    
    F --> I[Verification Pipeline]
    G --> I
    I --> J[AI Cross-Validation]
    I --> K[Knowledge Graph Check]
    I --> L[Temporal Consistency]
    I --> M[Semantic Analysis]
    
    J --> N[Byzantine Consensus]
    K --> N
    L --> N
    M --> N
    
    N --> O[Authentication]
    O --> P[Knowledge Graph Integration]
    P --> Q[Learning & Adaptation]
    
    H --> R[UX-Optimized Interface]
    R --> S[User Decision]
    S --> I
    
    Q --> T[Result Output]
    E --> T
    O --> T
```

### Data Structures

#### ExtractedFact

```rust
pub struct ExtractedFact {
    pub fact_id: String,              // Unique identifier
    pub content: String,              // Fact content
    pub fact_type: FactType,          // Type classification
    pub confidence_score: f64,        // Extraction confidence
    pub extraction_metadata: ExtractionMetadata,
    pub knowledge_type: Option<KnowledgeType>, // Knowledge domain
    pub entities: Vec<ExtractedEntity>,        // Related entities
    pub relationships: Vec<ExtractedRelationship>, // Entity relationships
}
```

#### VerificationResult

```rust
pub struct VerificationResult {
    pub fact_id: String,
    pub confidence_scores: Vec<ConfidenceScore>, // From each source
    pub verification_status: VerificationStatus,
    pub sources: Vec<VerificationSource>,        // Sources used
    pub consensus_achieved: bool,
    pub requires_user_confirmation: bool,
    pub verification_details: VerificationDetails,
}
```

#### ConfidenceScore

```rust
pub struct ConfidenceScore {
    pub source: VerificationSource,
    pub score: f64,                    // 0.0 to 1.0
    pub reasoning: String,             // Explanation
    pub timestamp: u64,                // When scored
}
```

### Caching Strategy

#### Multi-Level Caching

1. **Fact Extraction Cache**
   - Content-based hashing
   - TTL: 1 hour
   - Max size: 1000 entries

2. **Verification Cache**
   - Fact ID based
   - TTL: 30 minutes
   - Max size: 500 entries

3. **Authentication Cache**
   - Result based
   - TTL: 30 minutes
   - Max size: 500 entries

4. **Knowledge Graph Cache**
   - Concept based
   - TTL: 4 hours
   - Max size: 2000 entries

#### Cache Implementation

```rust
pub struct FactCache {
    pub verified_facts: HashMap<String, CachedFact>,
    pub cache_ttl_seconds: u64,
    pub max_cache_size: usize,
}

impl FactCache {
    pub fn get_facts(&self, content_hash: &str) -> Option<Vec<ExtractedFact>> {
        if let Some(cached_fact) = self.verified_facts.get(content_hash) {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            
            if now < cached_fact.cache_expiry {
                return Some(vec![cached_fact.fact.clone()]);
            }
        }
        None
    }
}
```

---

## Security Model

### Cryptographic Framework

#### Local Key Management

```rust
pub struct LocalKeyManager {
    pub master_key: Option<MasterKey>,
    pub derived_keys: HashMap<String, DerivedKey>,
    pub key_rotation_schedule: KeyRotationSchedule,
    pub secure_storage: SecureStorage,
}
```

**Key Hierarchy**
1. **Master Key**: Root of all cryptographic operations
2. **Derived Keys**: Application-specific keys derived from master
3. **Session Keys**: Temporary keys for individual operations
4. **Verification Keys**: Keys used for fact authentication

#### Signing Algorithms

```rust
pub enum SigningAlgorithmType {
    ECDSA,           // Elliptic Curve Digital Signature Algorithm
    EdDSA,           // Edwards-curve Digital Signature Algorithm
    RSA,             // RSA Digital Signature Algorithm
    BLS,             // Boneh-Lynn-Shacham signatures
    PostQuantum,     // Post-quantum signature algorithms
}
```

#### Hash Functions

```rust
pub enum HashFunctionType {
    SHA256,          // SHA-256 hash function
    SHA3,            // SHA-3 family
    Blake2,          // BLAKE2 hash function
    BLAKE3,          // BLAKE3 hash function
    PostQuantumHash, // Post-quantum hash functions
}
```

### Zero-Knowledge Proofs

#### ZKP Implementation

```rust
pub struct FactVerificationZKP {
    pub proof_generator: ZKPProofGenerator,
    pub verification_circuit: VerificationCircuit,
    pub privacy_preserving_verification: bool,
    pub proving_system: ProvingSystem,
}

pub enum ProvingSystem {
    Groth16,    // zk-SNARK construction
    PLONK,     // Polynomial protocol
    Halo2,     // Recursive SNARKs
    Bulletproofs, // Range proofs
    SNARKs,    // Succinct Non-interactive Arguments
    STARKs,    // Scalable Transparent ARguments
}
```

#### Privacy-Preserving Verification

```rust
impl FactVerificationZKP {
    pub async fn create_verification_proof(
        &self,
        fact: &VerificationResult,
        private_inputs: &PrivateInputs,
    ) -> Result<ZKPProof, String> {
        // Generate proof without revealing sensitive data
        let proof = self.proof_generator.generate_proof(
            &fact.verification_status,
            private_inputs,
            &self.verification_circuit,
        ).await?;
        
        Ok(proof)
    }
}
```

### Integrity Protection

#### Tamper Detection

```rust
pub struct TamperDetectionSystem {
    pub detection_algorithms: Vec<TamperDetectionAlgorithm>,
    pub alert_thresholds: HashMap<TamperType, f64>,
    pub response_actions: HashMap<TamperType, ResponseAction>,
}

pub enum TamperDetectionType {
    ChecksumMismatch,    // Data integrity violation
    HashDeviation,       // Hash function anomaly
    SignatureInvalid,    // Signature verification failure
    PermissionEscalation, // Unauthorized access attempt
    TimingAnomaly,       // Unusual timing patterns
}
```

#### Audit Logging

```rust
pub struct AuditLog {
    pub entries: Vec<AuditEntry>,
    pub log_integrity: LogIntegrity,
    pub retention_policy: RetentionPolicy,
}

pub struct AuditEntry {
    pub entry_id: String,
    pub timestamp: u64,
    pub event_type: AuditEventType,
    pub user_id: String,
    pub resource_id: String,
    pub action: String,
    pub result: AuditResult,
    pub metadata: HashMap<String, String>,
}
```

### Byzantine Fault Tolerance

#### Consensus Implementation

```rust
pub struct ByzantineConsensusEngine {
    pub validator_nodes: Vec<ValidatorNode>,
    pub consensus_threshold: f64,
    pub fault_tolerance_threshold: usize,
    pub prepare_timeout_ms: u64,
    pub commit_timeout_ms: u64,
}

impl ByzantineConsensusEngine {
    pub async fn achieve_consensus(
        &self,
        fact: &ExtractedFact,
        confidence_scores: &[ConfidenceScore],
    ) -> Result<ConsensusDecision, String> {
        // PBFT-inspired consensus algorithm
        let required_validators = (self.fault_tolerance_threshold * 2) + 1;
        
        // Phase 1: Prepare
        let prepare_result = self.run_prepare_phase(fact, required_validators).await?;
        
        // Phase 2: Commit
        let commit_result = self.run_commit_phase(fact, &prepare_result).await?;
        
        // Phase 3: Decide
        Ok(self.calculate_final_decision(&commit_result))
    }
}
```

#### Validator Network

```rust
pub struct ValidatorNode {
    pub node_id: String,
    pub node_type: NodeType,
    pub reliability_score: f64,
    pub specialization_areas: Vec<String>,
    pub last_activity: u64,
    pub byzantine_resistance: f64,
}

pub enum NodeType {
    KnowledgeGraph,   // Knowledge base validation
    TemporalAnalyzer, // Time-based validation
    SemanticAnalyzer, // Linguistic validation
    External,         // External source validation
    User,            // Human validation
}
```

---

## Performance Specifications

### Processing Speed

| Operation | Typical Time | Maximum Time | Notes |
|-----------|-------------|--------------|-------|
| Fact Extraction | 50-150ms | 500ms | Depends on content length |
| High Confidence Verification | 100-200ms | 1000ms | Auto-accept path |
| Secondary Verification | 200-500ms | 2000ms | Limited validation sources |
| Multi-Source Verification | 500-1500ms | 5000ms | Full validation pipeline |
| Authentication | 50-200ms | 1000ms | Cryptographic operations |
| UX Interface Adaptation | 10-50ms | 200ms | Emotion-aware adjustments |

### Resource Usage

#### Memory Consumption

```rust
pub struct MemoryUsageStats {
    pub peak_usage_mb: f64,
    pub average_usage_mb: f64,
    pub memory_leak_score: f64,      // 0.0 = no leaks, 1.0 = significant leaks
    pub allocation_frequency: f64,   // Allocations per second
    pub gc_pressure_score: f64,      // Garbage collection pressure
    pub heap_fragmentation_percent: f64,
}

// Typical memory usage
pub const TYPICAL_MEMORY_USAGE: MemoryUsageStats = MemoryUsageStats {
    peak_usage_mb: 45.0,
    average_usage_mb: 32.0,
    memory_leak_score: 0.02,  // Very low leak rate
    allocation_frequency: 150.0,
    gc_pressure_score: 0.15,  // Low GC pressure
    heap_fragmentation_percent: 12.0, // Reasonable fragmentation
};
```

#### CPU Utilization

```rust
pub struct ResourceUtilizationStats {
    pub cpu_utilization_percent: f64,
    pub memory_utilization_percent: f64,
    pub io_utilization_percent: f64,
    pub network_utilization_percent: f64,
    pub gpu_utilization_percent: f64,
}

// Typical CPU usage patterns
pub const TYPICAL_CPU_USAGE: ResourceUtilizationStats = ResourceUtilizationStats {
    cpu_utilization_percent: 25.0,    // Moderate CPU usage
    memory_utilization_percent: 40.0, // Normal memory usage
    io_utilization_percent: 5.0,      // Low I/O usage
    network_utilization_percent: 0.0, // No network usage (local processing)
    gpu_utilization_percent: 0.0,     // No GPU usage
};
```

### Throughput Metrics

```rust
pub struct ThroughputMetrics {
    pub facts_processed_per_second: f64,
    pub peak_throughput: f64,
    pub sustainable_throughput: f64,
    pub throughput_degradation_percent: f64,
    pub batch_processing_efficiency: f64,
}

// Performance benchmarks
pub const THROUGHPUT_BENCHMARKS: ThroughputMetrics = ThroughputMetrics {
    facts_processed_per_second: 125.0,
    peak_throughput: 200.0,                    // Short bursts
    sustainable_throughput: 100.0,             // Long-term rate
    throughput_degradation_percent: 8.5,       // Under sustained load
    batch_processing_efficiency: 0.92,         // 92% efficiency
};
```

### Scalability Characteristics

#### Horizontal Scaling

- **Concurrent Fact Processing**: Up to 100 simultaneous verifications
- **Memory Scaling**: Linear with concurrent operations
- **CPU Scaling**: Near-linear up to 8 cores, diminishing returns beyond
- **Storage Scaling**: Depends on knowledge graph size

#### Performance Optimization

```rust
impl PerformanceOptimizer {
    pub fn optimize_for_workload(&self, workload: &WorkloadCharacteristics) -> OptimizationSettings {
        let mut settings = OptimizationSettings::default();
        
        match workload.workload_type {
            WorkloadType::HighThroughput => {
                settings.max_concurrent_verifications = 50;
                settings.enable_aggressive_caching = true;
                settings.cache_ttl_multiplier = 2.0;
            }
            WorkloadType::LowLatency => {
                settings.max_concurrent_verifications = 10;
                settings.enable_parallel_verification = false;
                settings.prioritize_simple_facts = true;
            }
            WorkloadType::HighAccuracy => {
                settings.consensus_threshold = 0.85;
                settings.byzantine_threshold = 7;
                settings.enable_cross_validation = true;
            }
        }
        
        settings
    }
}
```

This technical reference provides comprehensive documentation for all APIs, configuration options, data flows, and security mechanisms in the Oxide AI Fact-Checking System. For usage examples and implementation guides, see the [Usage Documentation](./oxide_ai_fact_checking_usage.md).