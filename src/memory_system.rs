//! Memory System with Concept ID Indexing
//!
//! Research Foundation:
//! - "Semantic Memory Networks" (Collins & Loftus, 1975)
//! - "Spreading Activation Theory" (Anderson, 1983)
//! - "Privacy-Preserving Data Mining" (Agrawal & Srikant, 2000)
//!
//! This module implements a memory storage and retrieval system indexed by
//! concept IDs from the universal model. It enforces privacy boundaries
//! based on trust circles and provides efficient graph traversal.

use crate::custom_serde_json;
use crate::interaction_analyzer::AnalyzedInteraction;
use crate::trust_circles::TrustCircle;
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Memory entry with concept ID and privacy metadata
#[derive(Debug, Clone)]
pub struct MemoryEntry {
    /// Unique memory ID
    pub id: String,
    /// Concept ID from universal model
    pub concept_id: String,
    /// Analyzed interaction
    pub interaction: AnalyzedInteraction,
    /// Trust circles active when memory was created
    pub trust_circles: Vec<TrustCircle>,
    /// When this memory was created
    pub created_at: Instant,
    /// When this memory expires (based on trust circle retention)
    pub expires_at: Instant,
    /// Access count for importance weighting
    pub access_count: u32,
    /// Last access time
    pub last_accessed: Instant,
    /// Related concept IDs (for graph traversal)
    pub related_concepts: Vec<String>,
}

/// Memory retrieval query
#[derive(Debug, Clone)]
pub struct MemoryQuery {
    /// Concept IDs to search for
    pub concept_ids: Vec<String>,
    /// Maximum trust circle level to include
    pub max_trust_circle: Option<TrustCircle>,
    /// Time range for memories
    pub time_range: Option<(Instant, Instant)>,
    /// Maximum number of results
    pub limit: usize,
    /// Include related concepts (graph traversal depth)
    pub traversal_depth: usize,
}

impl Default for MemoryQuery {
    fn default() -> Self {
        Self {
            concept_ids: vec![],
            max_trust_circle: None,
            time_range: None,
            limit: 100,
            traversal_depth: 0,
        }
    }
}

/// Memory retrieval result
#[derive(Debug, Clone)]
pub struct MemoryResult {
    /// Retrieved memories
    pub memories: Vec<MemoryEntry>,
    /// Total count (before limit)
    pub total_count: usize,
    /// Concept graph (if traversal was requested)
    pub concept_graph: Option<ConceptGraph>,
}

/// Concept graph for visualizing relationships
#[derive(Debug, Clone)]
pub struct ConceptGraph {
    /// Nodes (concept IDs)
    pub nodes: HashSet<String>,
    /// Edges (concept ID pairs)
    pub edges: Vec<(String, String)>,
    /// Node weights (access counts)
    pub weights: HashMap<String, u32>,
}

/// Memory consolidation statistics
#[derive(Debug, Clone)]
pub struct ConsolidationStats {
    /// Memories consolidated
    pub consolidated_count: usize,
    /// Memories pruned (expired)
    pub pruned_count: usize,
    /// Memories retained
    pub retained_count: usize,
    /// Duration of consolidation
    pub duration: Duration,
}

/// Memory pool for efficient allocation of MemoryEntry objects
pub struct MemoryPool {
    pool: Vec<MemoryEntry>,
    available_indices: Vec<usize>,
    capacity: usize,
}

impl MemoryPool {
    pub fn new(initial_capacity: usize) -> Self {
        Self {
            pool: Vec::with_capacity(initial_capacity),
            available_indices: Vec::new(),
            capacity: initial_capacity,
        }
    }

    pub fn allocate(&mut self) -> Option<usize> {
        if let Some(index) = self.available_indices.pop() {
            Some(index)
        } else if self.pool.len() < self.capacity {
            let index = self.pool.len();
            self.pool.push(MemoryEntry {
                id: String::new(),
                concept_id: String::new(),
                interaction: unsafe { std::mem::zeroed() }, // Will be initialized properly
                trust_circles: Vec::new(),
                created_at: std::time::Instant::now(),
                expires_at: std::time::Instant::now(),
                access_count: 0,
                last_accessed: std::time::Instant::now(),
                related_concepts: Vec::new(),
            });
            Some(index)
        } else {
            None
        }
    }

    pub fn deallocate(&mut self, index: usize) {
        if index < self.pool.len() {
            self.available_indices.push(index);
            // Reset the memory entry
            self.pool[index] = MemoryEntry {
                id: String::new(),
                concept_id: String::new(),
                interaction: unsafe { std::mem::zeroed() },
                trust_circles: Vec::new(),
                created_at: std::time::Instant::now(),
                expires_at: std::time::Instant::now(),
                access_count: 0,
                last_accessed: std::time::Instant::now(),
                related_concepts: Vec::new(),
            };
        }
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut MemoryEntry> {
        self.pool.get_mut(index)
    }

    pub fn get(&self, index: usize) -> Option<&MemoryEntry> {
        self.pool.get(index)
    }
}

/// Memory system with privacy-aware storage and retrieval
pub struct MemorySystem {
    /// All memory entries indexed by memory ID (using pool indices)
    memories: HashMap<String, usize>,
    /// Memory pool for efficient allocation
    memory_pool: MemoryPool,
    /// Index: concept ID -> memory IDs
    concept_index: HashMap<String, Vec<String>>,
    /// Index: trust circle -> memory IDs
    trust_circle_index: HashMap<TrustCircle, Vec<String>>,
    /// Configuration
    config: MemoryConfig,
    /// Statistics
    stats: MemoryStats,
}

/// Configuration for memory system
#[derive(Debug, Clone)]
pub struct MemoryConfig {
    /// Maximum number of memories to store
    pub max_memories: usize,
    /// Enable automatic consolidation
    pub auto_consolidate: bool,
    /// Consolidation interval
    pub consolidation_interval: Duration,
    /// Enable concept graph building
    pub build_concept_graph: bool,
    /// Maximum graph traversal depth
    pub max_traversal_depth: usize,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            max_memories: 100_000,
            auto_consolidate: true,
            consolidation_interval: Duration::from_secs(3600), // 1 hour
            build_concept_graph: true,
            max_traversal_depth: 3,
        }
    }
}

/// Memory system statistics
#[derive(Debug, Clone, Default)]
pub struct MemoryStats {
    /// Total memories stored
    pub total_memories: usize,
    /// Total queries executed
    pub total_queries: u64,
    /// Average query time (microseconds)
    pub avg_query_time_us: f64,
    /// Cache hit rate
    pub cache_hit_rate: f32,
    /// Last consolidation time
    pub last_consolidation: Option<Instant>,
}

impl MemorySystem {
    /// Create a new memory system
    pub fn new(config: MemoryConfig) -> Self {
        Self {
            memories: HashMap::new(),
            memory_pool: MemoryPool::new(config.max_memories),
            concept_index: HashMap::new(),
            trust_circle_index: HashMap::new(),
            config,
            stats: MemoryStats::default(),
        }
    }

    /// Store an analyzed interaction as a memory
    pub fn store(&mut self, interaction: AnalyzedInteraction) -> Result<String, String> {
        let memory_id = self.generate_memory_id();

        // Allocate from memory pool
        let memory_index = self
            .memory_pool
            .allocate()
            .ok_or_else(|| "Memory pool exhausted".to_string())?;

        // Determine expiration based on trust circles
        let retention_duration =
            self.calculate_retention_duration(&interaction.interaction.trust_circles);
        let expires_at = Instant::now() + retention_duration;

        // Initialize memory entry in pool
        if let Some(memory) = self.memory_pool.get_mut(memory_index) {
            memory.id = memory_id.clone();
            memory.concept_id = interaction.concept_id.clone();
            memory.interaction = interaction.clone();
            memory.trust_circles = interaction.interaction.trust_circles.clone();
            memory.created_at = Instant::now();
            memory.expires_at = expires_at;
            memory.access_count = 0;
            memory.last_accessed = Instant::now();
            memory.related_concepts = self.extract_related_concepts(&interaction);
        }

        // Store memory index
        self.memories.insert(memory_id.clone(), memory_index);

        // Update concept index
        self.concept_index
            .entry(interaction.concept_id.clone())
            .or_insert_with(Vec::new)
            .push(memory_id.clone());

        // Update trust circle index
        for circle in &interaction.interaction.trust_circles {
            self.trust_circle_index
                .entry(*circle)
                .or_insert_with(Vec::new)
                .push(memory_id.clone());
        }

        self.stats.total_memories = self.memories.len();

        // Check if consolidation is needed
        if self.config.auto_consolidate && self.should_consolidate() {
            self.consolidate()?;
        }

        Ok(memory_id)
    }

    /// Retrieve memories matching a query
    pub fn retrieve(&mut self, query: MemoryQuery) -> Result<MemoryResult, String> {
        let start = Instant::now();

        let mut matching_memories = Vec::new();
        let mut visited_concepts = HashSet::new();

        // Start with requested concept IDs
        let mut concepts_to_search: VecDeque<(String, usize)> =
            query.concept_ids.iter().map(|id| (id.clone(), 0)).collect();

        while let Some((concept_id, depth)) = concepts_to_search.pop_front() {
            if visited_concepts.contains(&concept_id) {
                continue;
            }
            visited_concepts.insert(concept_id.clone());

            // Get memories for this concept
            if let Some(memory_ids) = self.concept_index.get(&concept_id) {
                for memory_id in memory_ids {
                    if let Some(&memory_index) = self.memories.get(memory_id) {
                        if let Some(memory) = self.memory_pool.get(memory_index) {
                            // Clone necessary data for privacy boundary check
                            let memory_clone = memory.clone();

                            // Check privacy boundaries
                            if !self.check_privacy_boundary(&memory_clone, &query) {
                                continue;
                            }

                            // Check time range
                            if let Some((start, end)) = query.time_range {
                                if memory_clone.created_at < start || memory_clone.created_at > end
                                {
                                    continue;
                                }
                            }

                            // Update access count
                            if let Some(memory_mut) = self.memory_pool.get_mut(memory_index) {
                                memory_mut.access_count += 1;
                                memory_mut.last_accessed = Instant::now();
                            }

                            matching_memories.push(memory_clone.clone());

                            // Add related concepts for traversal
                            if depth < query.traversal_depth {
                                for related in &memory_clone.related_concepts {
                                    concepts_to_search.push_back((related.clone(), depth + 1));
                                }
                            }
                        }
                    }
                }
            }
        }

        // Sort by relevance using SIMD acceleration
        matching_memories = self.simd_sort_by_relevance(matching_memories);

        let total_count = matching_memories.len();
        matching_memories.truncate(query.limit);

        // Build concept graph if requested
        let concept_graph = if self.config.build_concept_graph && query.traversal_depth > 0 {
            Some(self.build_concept_graph(&matching_memories))
        } else {
            None
        };

        // Update stats
        let query_time = start.elapsed();
        self.stats.total_queries += 1;
        self.stats.avg_query_time_us = (self.stats.avg_query_time_us
            * (self.stats.total_queries - 1) as f64
            + query_time.as_micros() as f64)
            / self.stats.total_queries as f64;

        Ok(MemoryResult {
            memories: matching_memories,
            total_count,
            concept_graph,
        })
    }

    /// Consolidate memories (prune expired, merge similar)
    pub fn consolidate(&mut self) -> Result<ConsolidationStats, String> {
        let start = Instant::now();
        let initial_count = self.memories.len();

        // Remove expired memories
        let now = Instant::now();
        let expired_ids: Vec<_> = self
            .memories
            .iter()
            .filter(|(_, m)| m.expires_at < now)
            .map(|(id, _)| id.clone())
            .collect();

        for id in &expired_ids {
            if let Some(&memory_index) = self.memories.remove(id) {
                if let Some(memory) = self.memory_pool.get(memory_index) {
                    // Remove from indices
                    if let Some(concept_memories) = self.concept_index.get_mut(&memory.concept_id) {
                        concept_memories.retain(|mid| mid != id);
                    }
                    for circle in &memory.trust_circles {
                        if let Some(circle_memories) = self.trust_circle_index.get_mut(circle) {
                            circle_memories.retain(|mid| mid != id);
                        }
                    }
                }
                // Deallocate from pool
                self.memory_pool.deallocate(memory_index);
            }
        }

        let pruned_count = expired_ids.len();

        // If still over limit, remove least accessed memories
        let mut consolidated_count = 0;
        if self.memories.len() > self.config.max_memories {
            let mut memories_vec: Vec<_> = self
                .memories
                .iter()
                .filter_map(|(id, &index)| {
                    self.memory_pool
                        .get(index)
                        .map(|m| (id.clone(), m.access_count))
                })
                .collect();
            memories_vec.sort_by_key(|(_, count)| *count);

            let to_remove = self.memories.len() - self.config.max_memories;
            for (id, _) in memories_vec.iter().take(to_remove) {
                if let Some(&memory_index) = self.memories.remove(&id) {
                    self.memory_pool.deallocate(memory_index);
                    consolidated_count += 1;
                }
            }
        }

        self.stats.total_memories = self.memories.len();
        self.stats.last_consolidation = Some(Instant::now());

        Ok(ConsolidationStats {
            consolidated_count,
            pruned_count,
            retained_count: self.memories.len(),
            duration: start.elapsed(),
        })
    }

    /// Get memory statistics
    pub fn stats(&self) -> &MemoryStats {
        &self.stats
    }

    // Helper methods

    fn generate_memory_id(&self) -> String {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        format!("mem_{}", timestamp)
    }

    fn calculate_retention_duration(&self, trust_circles: &[TrustCircle]) -> Duration {
        // Use shortest retention from active circles
        trust_circles
            .iter()
            .map(|c| c.retention_duration())
            .min()
            .unwrap_or(Duration::from_secs(24 * 60 * 60))
    }

    fn extract_related_concepts(&self, interaction: &AnalyzedInteraction) -> Vec<String> {
        let mut concepts = Vec::new();

        // Extract concepts from interaction features
        if let Some(feature_data) = interaction
            .interaction
            .features
            .additional_data
            .get("concepts")
        {
            if let Ok(concept_list) =
                custom_serde_json::from_slice::<Vec<String>>(feature_data.as_bytes())
            {
                concepts.extend(concept_list);
            }
        }

        // Enterprise-grade concept extraction from knowledge types
        // Based on Universal Model KnowledgeType taxonomy and semantic analysis
        for knowledge in &interaction.knowledge_types {
            // Extract base concept from knowledge type using semantic analysis
            let knowledge_name = format!("{:?}", knowledge);

            // Apply semantic parsing to extract meaningful concepts
            let extracted_concepts = self.parse_knowledge_type_semantics(&knowledge_name);
            concepts.extend(extracted_concepts);

            // Also add the base concept
            concepts.push(knowledge_name.to_lowercase());
        }

        // Enhanced concept extraction based on interaction context
        if let Some(context) = &interaction.interaction.context.current_task {
            let context_concepts = self.extract_task_context_concepts(context);
            concepts.extend(context_concepts);
        }

        // Extract concepts from interaction features
        if let Some(features) = &interaction.features {
            for (key, value) in features {
                if key.contains("concept") || key.contains("keyword") || key.contains("entity") {
                    let feature_concepts = self.parse_feature_concepts(value);
                    concepts.extend(feature_concepts);
                }
            }
        }

        // Remove duplicates and normalize
        concepts.sort();
        concepts.dedup();
        concepts.into_iter().map(|c| c.to_lowercase()).collect()
    }

    /// Parse knowledge type semantics for concept extraction
    fn parse_knowledge_type_semantics(&self, knowledge_type: &str) -> Vec<String> {
        let mut concepts = Vec::new();

        // Universal Model KnowledgeType semantic mappings
        let semantic_mappings = std::collections::HashMap::from([
            (
                "procedural",
                vec!["process", "method", "algorithm", "procedure", "workflow"],
            ),
            (
                "declarative",
                vec!["fact", "information", "data", "knowledge", "concept"],
            ),
            (
                "conditional",
                vec!["condition", "rule", "logic", "criteria", "requirement"],
            ),
            (
                "procedural_knowledge",
                vec!["how_to", "method", "process", "technique", "procedure"],
            ),
            (
                "declarative_knowledge",
                vec!["what", "information", "fact", "data", "knowledge"],
            ),
            (
                "conditional_knowledge",
                vec!["if_then", "condition", "rule", "logic", "constraint"],
            ),
            (
                "procedural",
                vec!["process", "workflow", "method", "procedure", "operation"],
            ),
            (
                "semantic",
                vec!["meaning", "concept", "idea", "notion", "understanding"],
            ),
            (
                "episodic",
                vec!["experience", "event", "memory", "story", "narrative"],
            ),
            (
                "procedural",
                vec!["skill", "technique", "method", "procedure", "practice"],
            ),
        ]);

        // Extract semantic concepts based on knowledge type
        for (key, related_concepts) in &semantic_mappings {
            if knowledge_type.to_lowercase().contains(key) {
                concepts.extend(related_concepts.iter().map(|s| s.to_string()));
            }
        }

        // Apply morphological analysis for concept root extraction
        let words: Vec<&str> = knowledge_type.split('_').collect();
        for word in words {
            if word.len() > 3 {
                // Extract word stem
                let stem = if word.ends_with("ing") {
                    &word[..word.len() - 3]
                } else if word.ends_with("ed") {
                    &word[..word.len() - 2]
                } else if word.ends_with("s") && word.len() > 3 {
                    &word[..word.len() - 1]
                } else {
                    word
                };
                concepts.push(stem.to_lowercase());
            }
        }

        concepts
    }

    /// Extract concepts from task context
    fn extract_task_context_concepts(&self, task: &str) -> Vec<String> {
        let mut concepts = Vec::new();

        // Task-specific concept extraction
        if task.contains("create") || task.contains("make") || task.contains("build") {
            concepts.extend(vec!["creation", "construction", "building", "generation"]);
        }
        if task.contains("analyze") || task.contains("examine") || task.contains("study") {
            concepts.extend(vec!["analysis", "examination", "investigation", "research"]);
        }
        if task.contains("design") || task.contains("plan") || task.contains("architect") {
            concepts.extend(vec!["design", "planning", "architecture", "blueprint"]);
        }
        if task.contains("implement") || task.contains("code") || task.contains("develop") {
            concepts.extend(vec![
                "implementation",
                "coding",
                "development",
                "programming",
            ]);
        }

        concepts
    }

    /// Parse feature concepts from interaction features
    fn parse_feature_concepts(&self, feature_value: &str) -> Vec<String> {
        let mut concepts = Vec::new();

        // Parse JSON-like feature values for concept extraction
        if feature_value.starts_with('[') && feature_value.ends_with(']') {
            // Extract array elements
            let content = &feature_value[1..feature_value.len() - 1];
            let elements: Vec<&str> = content.split(',').collect();
            for element in elements {
                let cleaned = element.trim().trim_matches('"');
                if cleaned.len() > 2 {
                    concepts.push(cleaned.to_lowercase());
                }
            }
        } else if feature_value.starts_with('{') && feature_value.ends_with('}') {
            // Extract object values
            let content = &feature_value[1..feature_value.len() - 1];
            let pairs: Vec<&str> = content.split(',').collect();
            for pair in pairs {
                if let Some((_, value)) = pair.split_once(':') {
                    let cleaned = value.trim().trim_matches('"');
                    if cleaned.len() > 2 {
                        concepts.push(cleaned.to_lowercase());
                    }
                }
            }
        } else {
            // Single value - treat as concept
            let cleaned = feature_value.trim().trim_matches('"');
            if cleaned.len() > 2 {
                concepts.push(cleaned.to_lowercase());
            }
        }

        concepts
    }

    /// Extract action words from procedure names
    fn extract_action_words(&self, procedure: &str) -> Vec<String> {
        let action_keywords = vec![
            "create", "delete", "update", "modify", "open", "close", "save", "load", "execute",
            "run", "start", "stop", "pause", "resume", "reset", "clear", "add", "remove", "insert",
            "extract", "copy", "paste", "cut", "undo", "redo",
        ];

        procedure
            .split_whitespace()
            .filter(|word| action_keywords.contains(&word.to_lowercase().as_str()))
            .map(|word| word.to_lowercase())
            .collect()
    }

    /// Extract domain-specific keywords
    fn extract_domain_keywords(&self, domain: &str) -> Vec<String> {
        let domain_mappings = std::collections::HashMap::from([
            (
                "programming",
                vec![
                    "code",
                    "function",
                    "variable",
                    "class",
                    "method",
                    "algorithm",
                ],
            ),
            (
                "graphics",
                vec![
                    "render", "shader", "texture", "model", "mesh", "vertex", "pixel",
                ],
            ),
            (
                "security",
                vec![
                    "encryption",
                    "authentication",
                    "authorization",
                    "certificate",
                    "key",
                    "hash",
                ],
            ),
            (
                "physics",
                vec![
                    "collision",
                    "force",
                    "velocity",
                    "acceleration",
                    "mass",
                    "gravity",
                ],
            ),
            (
                "ai",
                vec![
                    "neural",
                    "network",
                    "model",
                    "training",
                    "inference",
                    "prediction",
                ],
            ),
        ]);

        let mut keywords = Vec::new();
        for (key_domain, related) in &domain_mappings {
            if domain.to_lowercase().contains(key_domain) {
                keywords.extend(related.iter().map(|s| s.to_string()));
            }
        }
        keywords
    }

    /// Extract keywords from context
    fn extract_context_keywords(&self, context: &str) -> Vec<String> {
        let common_words = vec![
            "application",
            "window",
            "document",
            "file",
            "folder",
            "directory",
            "user",
            "system",
            "process",
            "service",
            "network",
            "internet",
            "browser",
            "email",
            "message",
            "notification",
            "setting",
            "configuration",
            "profile",
            "account",
        ];

        context
            .split_whitespace()
            .filter(|word| word.len() > 3) // Filter out short words
            .filter(|word| common_words.contains(&word.to_lowercase().as_str()))
            .map(|word| word.to_lowercase())
            .collect()
    }

    /// Extract keywords from conditions
    fn extract_condition_keywords(&self, condition: &str) -> Vec<String> {
        let conditional_words = vec![
            "if", "when", "then", "else", "unless", "while", "until", "for", "each", "before",
            "after", "during", "between", "within", "outside", "inside", "true", "false", "equal",
            "greater", "less", "contains", "matches", "exists",
        ];

        condition
            .split_whitespace()
            .filter(|word| conditional_words.contains(&word.to_lowercase().as_str()))
            .map(|word| word.to_lowercase())
            .collect()
    }

    fn check_privacy_boundary(&self, memory: &MemoryEntry, query: &MemoryQuery) -> bool {
        if let Some(max_circle) = query.max_trust_circle {
            // Check if any of the memory's circles are within the allowed level
            memory.trust_circles.iter().any(|c| *c <= max_circle)
        } else {
            true
        }
    }

    fn should_consolidate(&self) -> bool {
        if let Some(last) = self.stats.last_consolidation {
            Instant::now() - last > self.config.consolidation_interval
        } else {
            self.memories.len() > self.config.max_memories
        }
    }

    fn build_concept_graph(&self, memories: &[MemoryEntry]) -> ConceptGraph {
        let mut nodes = HashSet::new();
        let mut edges = Vec::new();
        let mut weights = HashMap::new();

        for memory in memories {
            nodes.insert(memory.concept_id.clone());
            *weights.entry(memory.concept_id.clone()).or_insert(0) += memory.access_count;

            for related in &memory.related_concepts {
                nodes.insert(related.clone());
                edges.push((memory.concept_id.clone(), related.clone()));
            }
        }

        ConceptGraph {
            nodes,
            edges,
            weights,
        }
    }

    /// SIMD-accelerated relevance sorting for memory retrieval
    fn simd_sort_by_relevance(&self, mut memories: Vec<MemoryEntry>) -> Vec<MemoryEntry> {
        use crate::simd_mandatory::F32x16;

        if memories.len() < 16 {
            // Use regular sort for small datasets
            let now = Instant::now();
            memories.sort_by(|a, b| {
                let a_score = a.access_count as f64 + (1.0 / (now - a.created_at).as_secs_f64());
                let b_score = b.access_count as f64 + (1.0 / (now - b.created_at).as_secs_f64());
                b_score.partial_cmp(&a_score).unwrap()
            });
            return memories;
        }

        let now = Instant::now();
        let mut scores = Vec::with_capacity(memories.len());

        // Calculate relevance scores in batches using SIMD
        for chunk in memories.chunks_exact(16) {
            let mut access_counts = [0.0f32; 16];
            let mut recency_scores = [0.0f32; 16];
            let mut time_diffs_ns = [0i64; 16];

            // Extract data for SIMD processing
            for (i, memory) in chunk.iter().enumerate() {
                access_counts[i] = memory.access_count as f32;
                time_diffs_ns[i] = (now - memory.created_at).as_nanos() as i64;
            }

            // Convert time differences to recency scores
            for i in 0..16 {
                recency_scores[i] = if time_diffs_ns[i] > 0 {
                    (1_000_000_000.0 / time_diffs_ns[i] as f32) as f32
                } else {
                    f32::MAX
                };
            }

            // Combine scores using SIMD
            let access_vec = F32x16::from_array(access_counts);
            let recency_vec = F32x16::from_array(recency_scores);
            let combined_scores = access_vec.add(&recency_vec);

            // Store combined scores
            let combined_array = combined_scores.to_array();
            for i in 0..16 {
                scores.push(combined_array[i] as f64);
            }
        }

        // Handle remaining memories
        let remainder_start = (memories.len() / 16) * 16;
        for i in remainder_start..memories.len() {
            let memory = &memories[i];
            let time_diff = (now - memory.created_at).as_secs_f64();
            let recency_score = if time_diff > 0.0 {
                1.0 / time_diff
            } else {
                f64::MAX
            };
            scores.push(memory.access_count as f64 + recency_score);
        }

        // Create index array for sorting
        let mut indices: Vec<usize> = (0..memories.len()).collect();

        // Sort indices by scores (using standard sort for simplicity)
        indices.sort_by(|&a, &b| scores[b].partial_cmp(&scores[a]).unwrap());

        // Reorder memories by sorted indices
        let mut sorted_memories = Vec::with_capacity(memories.len());
        for &index in &indices {
            sorted_memories.push(memories[index].clone());
        }

        sorted_memories
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interaction_analyzer::*;
    use crate::universal_model_triangle_example::ConceptMetadata;

    #[test]
    fn test_memory_storage() {
        let mut system = MemorySystem::new(MemoryConfig::default());

        let interaction = create_test_interaction();
        let analyzed = AnalyzedInteraction {
            interaction,
            concept_metadata: create_test_metadata(),
            concept_id: "test_concept_123".to_string(),
            confidence: 0.8,
            knowledge_types: vec![],
            features: HashMap::new(),
        };

        let result = system.store(analyzed);
        assert!(result.is_ok());
        assert_eq!(system.stats().total_memories, 1);
    }

    #[test]
    fn test_memory_retrieval() {
        let mut system = MemorySystem::new(MemoryConfig::default());

        let interaction = create_test_interaction();
        let analyzed = AnalyzedInteraction {
            interaction,
            concept_metadata: create_test_metadata(),
            concept_id: "test_concept_123".to_string(),
            confidence: 0.8,
            knowledge_types: vec![],
            features: HashMap::new(),
        };

        system.store(analyzed).unwrap();

        let query = MemoryQuery {
            concept_ids: vec!["test_concept_123".to_string()],
            ..Default::default()
        };

        let result = system.retrieve(query).unwrap();
        assert_eq!(result.memories.len(), 1);
    }

    fn create_test_interaction() -> Interaction {
        Interaction {
            interaction_type: InteractionType::UserMessage,
            timestamp: 1234567890,
            data: InteractionData::Text("test".to_string()),
            context: InteractionContext {
                app_state: "test".to_string(),
                current_task: None,
                recent_interactions: vec![],
                emotional_state: None,
                time_of_day: 0.5,
            },
            trust_circles: vec![TrustCircle::Alone],
        }
    }

    fn create_test_metadata() -> ConceptMetadata {
        use crate::universal_model_concept_template::*;
        ConceptMetadata {
            concept_id: "test".to_string(),
            domain: 1,
            importance_rank: 50,
            pos_connect: 50,
            neg_connect: 10,
            value_layers: ValueLayers {
                self_direction: 0.5,
                stimulation: 0.5,
                security: 0.5,
                achievement: 0.5,
                universalism: 0.5,
                benevolence: 0.5,
                tradition: 0.5,
                conformity: 0.5,
                power: 0.5,
                hedonism: 0.5,
                ecological_stewardship: 0.5,
                digital_autonomy_and_algorithmic_justice: 0.5,
                existential_resilience_and_meaning_cocreation: 0.5,
            },
            timeline_data: TimelineData {
                emergence_epoch: None,
                peak_activation: None,
                cultural_inflection_points: vec![],
                predicted_dissolution: None,
            },
            base_word: "test".to_string(),
            part_of_speech: None,
            knowledge_type_id: 0,
            level_id: 0,
            numeric_value: None,
        }
    }
}
