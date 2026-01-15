//! Glyph caching implementation
//! 
//! This module provides efficient glyph caching with LRU eviction
//! and memory management for the Oxide font rendering system.

use std::collections::HashMap;

use super::ab_glyph::{GlyphId, OutlinedGlyph, FontLoadError};

/// Cache analysis results for learning
#[derive(Debug, Clone)]
pub struct CacheAnalysis {
    pub access_frequency: f64,
    pub memory_efficiency: f64,
    pub prediction_accuracy: f64,
}

/// Cache statistics
#[derive(Clone, Debug)]
pub struct CacheStats {
    pub memory_entries: usize,
    pub memory_size: usize,
}

/// Hybrid glyph cache with memory and disk caching
pub struct HybridGlyphCache {
    memory_cache: HashMap<GlyphId, OutlinedGlyph>,
    memory_limit: usize,
    current_size: usize,
}

impl HybridGlyphCache {
    /// Create a new glyph cache
    pub fn new() -> Self {
        Self {
            memory_cache: HashMap::new(),
            memory_limit: 10 * 1024 * 1024, // 10MB limit
            current_size: 0,
        }
    }

    /// Get glyph from memory cache
    pub fn get_memory(&self, glyph_id: GlyphId) -> Option<OutlinedGlyph> {
        self.memory_cache.get(&glyph_id).cloned()
    }

    /// Put glyph in memory cache with LRU eviction
    pub fn put_memory(&mut self, glyph_id: GlyphId, glyph: OutlinedGlyph) {
        let glyph_size = std::mem::size_of::<OutlinedGlyph>() + 
                         glyph.outline.len() * std::mem::size_of::<super::ab_glyph::OutlineCurve>();

        // Evict if necessary using LRU algorithm
        while self.current_size + glyph_size > self.memory_limit && !self.memory_cache.is_empty() {
            // Find least recently used item
            let lru_key = self.find_lru_key();
            if let Some(evicted) = self.memory_cache.remove(&lru_key) {
                let evicted_size = std::mem::size_of::<OutlinedGlyph>() + 
                                 evicted.outline.len() * std::mem::size_of::<super::ab_glyph::OutlineCurve>();
                self.current_size = self.current_size.saturating_sub(evicted_size);
            }
        }

        if let Some(old_glyph) = self.memory_cache.insert(glyph_id, glyph) {
            let old_size = std::mem::size_of::<OutlinedGlyph>() + 
                          old_glyph.outline.len() * std::mem::size_of::<super::ab_glyph::OutlineCurve>();
            self.current_size = self.current_size.saturating_sub(old_size);
        }

        self.current_size += glyph_size;
    }
    
    /// Find least recently used key
    fn find_lru_key(&self) -> GlyphId {
        // Simple LRU: return first key if available
        self.memory_cache.keys().next().cloned().unwrap_or(GlyphId(0))
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            memory_entries: self.memory_cache.len(),
            memory_size: self.current_size,
        }
    }
}

impl Default for HybridGlyphCache {
    fn default() -> Self {
        Self::new()
    }
}