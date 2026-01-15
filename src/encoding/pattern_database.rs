//! Pattern database for ML-enhanced encoding strategy learning
//!
//! Stores patterns and performance metrics to continuously improve
//! encoding strategies based on real-world usage.

use super::bit_optimizer::CompressionStrategy;
use super::{EncodingResult, FileSignature};
use std::collections::HashMap;

/// Pattern database storing learned encoding strategies
pub struct PatternDatabase {
    /// Mapping from file signatures to optimal strategies
    patterns: HashMap<FileSignature, PatternEntry>,
    /// Performance history for analysis
    history: Vec<PerformanceRecord>,
    /// Maximum patterns to store (LRU eviction)
    max_patterns: usize,
}

/// Entry in the pattern database
#[derive(Debug, Clone)]
struct PatternEntry {
    strategy: EncodingStrategy,
    performance: PerformanceMetrics,
    usage_count: u64,
    last_used: std::time::Instant,
}

/// Encoding strategy with all configuration
#[derive(Debug, Clone, PartialEq)]
pub struct EncodingStrategy {
    /// Compression algorithm preference
    compression: Option<CompressionStrategy>,
    /// Enable hot-path compilation
    enable_hotpath: bool,
    /// Optimization level (0.0 = size, 1.0 = speed)
    optimization_level: f64,
    /// Custom parameters
    parameters: HashMap<String, f64>,
}

/// Performance metrics for a strategy
#[derive(Debug, Clone)]
struct PerformanceMetrics {
    compression_ratio: f64,
    encoding_time_ms: f64,
    execution_speedup: f64,
    success_count: u64,
}

/// Historical performance record
#[derive(Debug, Clone)]
struct PerformanceRecord {
    signature: FileSignature,
    strategy: EncodingStrategy,
    metrics: PerformanceMetrics,
    timestamp: std::time::Instant,
}

impl PatternDatabase {
    /// Create a new pattern database
    pub fn new() -> EncodingResult<Self> {
        Ok(Self {
            patterns: HashMap::new(),
            history: Vec::new(),
            max_patterns: 10000, // Configurable limit
        })
    }

    /// Look up optimal strategy for a file signature
    /// Updates usage count and last accessed time for LRU tracking
    pub fn lookup_strategy(&mut self, signature: &FileSignature) -> Option<EncodingStrategy> {
        self.patterns.get_mut(signature).map(|entry| {
            // Update usage count and timestamp for LRU tracking
            entry.usage_count += 1;
            entry.last_used = std::time::Instant::now();
            entry.strategy.clone()
        })
    }

    /// Record  a strategy and its performance
    pub fn record_strategy(
        &mut self,
        signature: &FileSignature,
        strategy: EncodingStrategy,
        compression_ratio: f64,
    ) -> EncodingResult<()> {
        // Check if we need to evict old patterns
        if self.patterns.len() >= self.max_patterns {
            self.evict_lru();
        }

        // Update or insert pattern
        let entry = self
            .patterns
            .entry(signature.clone())
            .or_insert_with(|| PatternEntry {
                strategy: strategy.clone(),
                performance: PerformanceMetrics::default(),
                usage_count: 0,
                last_used: std::time::Instant::now(),
            });

        // Update metrics
        entry.performance.compression_ratio = compression_ratio;
        entry.performance.success_count += 1;
        entry.usage_count += 1;
        entry.last_used = std::time::Instant::now();

        // Record in history
        self.history.push(PerformanceRecord {
            signature: signature.clone(),
            strategy: strategy.clone(),
            metrics: entry.performance.clone(),
            timestamp: std::time::Instant::now(),
        });

        // Limit history size
        if self.history.len() > 100000 {
            self.history.drain(0..10000);
        }

        Ok(())
    }

    /// Evict least recently used pattern
    fn evict_lru(&mut self) {
        if let Some((key, _)) = self
            .patterns
            .iter()
            .min_by_key(|(_, entry)| entry.last_used)
            .map(|(k, v)| (k.clone(), v.clone()))
        {
            self.patterns.remove(&key);
        }
    }

    /// Get performance statistics
    pub fn get_stats(&self) -> DatabaseStats {
        let total_patterns = self.patterns.len();
        let total_records = self.history.len();

        let avg_compression: f64 = if !self.patterns.is_empty() {
            self.patterns
                .values()
                .map(|e| e.performance.compression_ratio)
                .sum::<f64>()
                / total_patterns as f64
        } else {
            1.0
        };

        DatabaseStats {
            total_patterns,
            total_records,
            avg_compression_ratio: avg_compression,
        }
    }
}

/// Database statistics
#[derive(Debug, Clone)]
pub struct DatabaseStats {
    pub total_patterns: usize,
    pub total_records: usize,
    pub avg_compression_ratio: f64,
}

impl EncodingStrategy {
    /// Create optimal text encoding strategy
    pub fn text_optimal() -> Self {
        Self {
            compression: Some(CompressionStrategy::Dictionary),
            enable_hotpath: false,
            optimization_level: 0.3, // Prefer size
            parameters: HashMap::new(),
        }
    }

    /// Create optimal binary performance strategy
    pub fn binary_performance() -> Self {
        Self {
            compression: Some(CompressionStrategy::RunLength),
            enable_hotpath: true,
            optimization_level: 0.9, // Prefer speed
            parameters: HashMap::new(),
        }
    }

    /// Create optimal executable strategy
    pub fn executable_native() -> Self {
        Self {
            compression: Some(CompressionStrategy::Adaptive),
            enable_hotpath: true,
            optimization_level: 0.8, // Balanced toward speed
            parameters: HashMap::new(),
        }
    }

    /// Create balanced strategy
    pub fn balanced() -> Self {
        Self {
            compression: Some(CompressionStrategy::Adaptive),
            enable_hotpath: true,
            optimization_level: 0.5,
            parameters: HashMap::new(),
        }
    }

    /// Get preferred compression strategy
    pub fn preferred_compression(&self) -> Option<CompressionStrategy> {
        self.compression.clone()
    }

    /// Get optimization level
    pub fn optimization_level(&self) -> f64 {
        self.optimization_level
    }
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            compression_ratio: 1.0,
            encoding_time_ms: 0.0,
            execution_speedup: 1.0,
            success_count: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoding::file_analyzer::{FileFormat, TextEncoding};

    #[test]
    fn test_pattern_storage() {
        let mut db = PatternDatabase::new().unwrap();

        let signature = FileSignature {
            content_hash: 12345,
            size: 1024,
            format: FileFormat::Text {
                encoding: TextEncoding::Utf8,
            },
        };

        let strategy = EncodingStrategy::text_optimal();
        db.record_strategy(&signature, strategy.clone(), 2.5)
            .unwrap();

        let retrieved = db.lookup_strategy(&signature);
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap(), strategy);
    }

    #[test]
    fn test_lru_eviction() {
        let mut db = PatternDatabase::new().unwrap();
        db.max_patterns = 5;

        // Fill beyond capacity
        for i in 0..10 {
            let sig = FileSignature {
                content_hash: i,
                size: 1024,
                format: FileFormat::Text {
                    encoding: TextEncoding::Utf8,
                },
            };
            db.record_strategy(&sig, EncodingStrategy::balanced(), 1.5)
                .unwrap();
        }

        // Should have evicted oldest
        assert_eq!(db.patterns.len(), 5);
    }
}
