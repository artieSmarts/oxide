//! Execution Profiler for Hybrid Tiered Execution
//!
//! Tracks execution frequency and manages tier assignments for code blocks.
//! Implements time-decay weighting to prioritize recent executions.

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Unique identifier for a code block
pub type CodeId = u64;

/// Execution tier assignment
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExecutionTier {
    /// Tier 0: Execute from compressed state (cold code)
    Compressed,
    /// Tier 1: Decompressed and cached (warm code)
    Decompressed,
    /// Tier 2: JIT compiled to native (hot code)
    Optimized,
}

/// Configuration for tier promotion/demotion
#[derive(Debug, Clone)]
pub struct TierConfig {
    /// Promote to Tier 1 after this many executions
    pub tier1_threshold: u64,
    /// Promote to Tier 2 after this many executions
    pub tier2_threshold: u64,
    /// Demote if not executed in this duration
    pub demotion_timeout: Duration,
    /// Time decay factor (0.0-1.0) - higher = more weight on recent executions
    pub time_decay_factor: f64,
    /// Maximum number of profiling entries to track
    pub max_entries: usize,
}

impl Default for TierConfig {
    fn default() -> Self {
        Self {
            tier1_threshold: 10,                       // Decompress after 10 executions
            tier2_threshold: 1000,                     // JIT compile after 1000 executions
            demotion_timeout: Duration::from_secs(60), // Demote after 60s idle
            time_decay_factor: 0.95,                   // 95% retention per second
            max_entries: 10000,                        // Track up to 10k code blocks
        }
    }
}

/// Execution statistics for a code block
#[derive(Debug, Clone)]
struct ExecutionStats {
    /// Raw execution count
    raw_count: u64,
    /// Weighted count (with time decay)
    weighted_count: f64,
    /// Last execution time
    last_execution: Instant,
    /// Current tier assignment
    tier: ExecutionTier,
    /// Time spent at current tier
    tier_duration: Duration,
}

impl ExecutionStats {
    fn new() -> Self {
        Self {
            raw_count: 0,
            weighted_count: 0.0,
            last_execution: Instant::now(),
            tier: ExecutionTier::Compressed,
            tier_duration: Duration::ZERO,
        }
    }

    /// Apply time decay to weighted count
    fn apply_time_decay(&mut self, decay_factor: f64, elapsed: Duration) {
        let seconds = elapsed.as_secs_f64();
        self.weighted_count *= decay_factor.powf(seconds);
    }

    /// Record an execution
    fn record_execution(&mut self, decay_factor: f64) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_execution);

        // Apply decay
        self.apply_time_decay(decay_factor, elapsed);

        // Increment counts
        self.raw_count += 1;
        self.weighted_count += 1.0;

        // Update timing
        self.tier_duration += elapsed;
        self.last_execution = now;
    }
}

/// Execution profiler that tracks code execution and manages tier assignments
pub struct ExecutionProfiler {
    stats: HashMap<CodeId, ExecutionStats>,
    config: TierConfig,
    start_time: Instant,
}

impl ExecutionProfiler {
    /// Create a new profiler with default configuration
    pub fn new() -> Self {
        Self::with_config(TierConfig::default())
    }

    /// Create a profiler with custom configuration
    pub fn with_config(config: TierConfig) -> Self {
        Self {
            stats: HashMap::new(),
            config,
            start_time: Instant::now(),
        }
    }

    /// Record execution of a code block
    pub fn record_execution(&mut self, code_id: CodeId) {
        // Evict old entries if we're at capacity
        if self.stats.len() >= self.config.max_entries {
            self.evict_least_recently_used();
        }

        let stats = self
            .stats
            .entry(code_id)
            .or_insert_with(ExecutionStats::new);
        stats.record_execution(self.config.time_decay_factor);
    }

    /// Get the current tier for a code block
    pub fn get_tier(&self, code_id: CodeId) -> ExecutionTier {
        self.stats
            .get(&code_id)
            .map(|s| s.tier)
            .unwrap_or(ExecutionTier::Compressed)
    }

    /// Get weighted execution count
    pub fn get_weighted_count(&self, code_id: CodeId) -> f64 {
        self.stats
            .get(&code_id)
            .map(|s| s.weighted_count)
            .unwrap_or(0.0)
    }

    /// Check if code should be promoted to next tier
    pub fn should_promote(&self, code_id: CodeId) -> Option<ExecutionTier> {
        let stats = self.stats.get(&code_id)?;

        match stats.tier {
            ExecutionTier::Compressed => {
                if stats.weighted_count >= self.config.tier1_threshold as f64 {
                    Some(ExecutionTier::Decompressed)
                } else {
                    None
                }
            }
            ExecutionTier::Decompressed => {
                if stats.weighted_count >= self.config.tier2_threshold as f64 {
                    Some(ExecutionTier::Optimized)
                } else {
                    None
                }
            }
            ExecutionTier::Optimized => None, // Already at highest tier
        }
    }

    /// Check if code should be demoted due to inactivity
    pub fn should_demote(&self, code_id: CodeId) -> Option<ExecutionTier> {
        let stats = self.stats.get(&code_id)?;
        let elapsed = Instant::now().duration_since(stats.last_execution);

        if elapsed > self.config.demotion_timeout {
            match stats.tier {
                ExecutionTier::Compressed => None, // Already at lowest tier
                ExecutionTier::Decompressed => Some(ExecutionTier::Compressed),
                ExecutionTier::Optimized => Some(ExecutionTier::Decompressed),
            }
        } else {
            None
        }
    }

    /// Manually set tier for a code block
    pub fn set_tier(&mut self, code_id: CodeId, tier: ExecutionTier) {
        if let Some(stats) = self.stats.get_mut(&code_id) {
            stats.tier = tier;
            stats.tier_duration = Duration::ZERO;
        }
    }

    /// Get execution statistics
    pub fn get_statistics(&self) -> ProfilerStats {
        let mut tier_counts = [0usize; 3];
        let mut total_executions = 0u64;
        let mut total_weighted = 0.0;

        for stats in self.stats.values() {
            let tier_idx = match stats.tier {
                ExecutionTier::Compressed => 0,
                ExecutionTier::Decompressed => 1,
                ExecutionTier::Optimized => 2,
            };
            tier_counts[tier_idx] += 1;
            total_executions += stats.raw_count;
            total_weighted += stats.weighted_count;
        }

        ProfilerStats {
            total_code_blocks: self.stats.len(),
            compressed_blocks: tier_counts[0],
            decompressed_blocks: tier_counts[1],
            optimized_blocks: tier_counts[2],
            total_executions,
            total_weighted_executions: total_weighted,
            uptime: Instant::now().duration_since(self.start_time),
        }
    }

    /// Evict least recently used entry
    fn evict_least_recently_used(&mut self) {
        if let Some((code_id, _)) = self
            .stats
            .iter()
            .min_by_key(|(_, stats)| stats.last_execution)
            .map(|(id, stats)| (*id, stats.clone()))
        {
            self.stats.remove(&code_id);
        }
    }

    /// Clear all profiling data
    pub fn clear(&mut self) {
        self.stats.clear();
        self.start_time = Instant::now();
    }
}

/// Profiler statistics
#[derive(Debug, Clone)]
pub struct ProfilerStats {
    pub total_code_blocks: usize,
    pub compressed_blocks: usize,
    pub decompressed_blocks: usize,
    pub optimized_blocks: usize,
    pub total_executions: u64,
    pub total_weighted_executions: f64,
    pub uptime: Duration,
}

impl ProfilerStats {
    /// Get percentage of code in each tier
    pub fn tier_distribution(&self) -> [f64; 3] {
        let total = self.total_code_blocks as f64;
        if total == 0.0 {
            return [0.0, 0.0, 0.0];
        }
        [
            (self.compressed_blocks as f64 / total) * 100.0,
            (self.decompressed_blocks as f64 / total) * 100.0,
            (self.optimized_blocks as f64 / total) * 100.0,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;

    #[test]
    fn test_profiler_basic() {
        let mut profiler = ExecutionProfiler::new();
        let code_id = 1;

        // Initial state: compressed tier
        assert_eq!(profiler.get_tier(code_id), ExecutionTier::Compressed);

        // Record some executions
        for _ in 0..5 {
            profiler.record_execution(code_id);
        }

        assert!(profiler.get_weighted_count(code_id) >= 5.0);
    }

    #[test]
    fn test_tier_promotion() {
        let mut config = TierConfig::default();
        config.tier1_threshold = 5;
        config.tier2_threshold = 10;

        let mut profiler = ExecutionProfiler::with_config(config);
        let code_id = 1;

        // Should promote to Tier 1 after 5 executions
        for _ in 0..5 {
            profiler.record_execution(code_id);
        }

        if let Some(new_tier) = profiler.should_promote(code_id) {
            profiler.set_tier(code_id, new_tier);
        }

        assert_eq!(profiler.get_tier(code_id), ExecutionTier::Decompressed);

        // Should promote to Tier 2 after 10 total executions
        for _ in 0..5 {
            profiler.record_execution(code_id);
        }

        if let Some(new_tier) = profiler.should_promote(code_id) {
            profiler.set_tier(code_id, new_tier);
        }

        assert_eq!(profiler.get_tier(code_id), ExecutionTier::Optimized);
    }

    #[test]
    fn test_time_decay() {
        let mut profiler = ExecutionProfiler::new();
        let code_id = 1;

        profiler.record_execution(code_id);
        let initial_count = profiler.get_weighted_count(code_id);

        // Wait a bit for decay
        sleep(Duration::from_millis(10));

        profiler.record_execution(code_id);
        let after_delay = profiler.get_weighted_count(code_id);

        // Second execution should have slightly less weight due to decay
        assert!(after_delay < initial_count + 1.0);
    }

    #[test]
    fn test_statistics() {
        let mut profiler = ExecutionProfiler::new();

        for i in 0..10 {
            profiler.record_execution(i);
        }

        let stats = profiler.get_statistics();
        assert_eq!(stats.total_code_blocks, 10);
        assert_eq!(stats.compressed_blocks, 10); // All start compressed
        assert_eq!(stats.total_executions, 10);
    }
}
