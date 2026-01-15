//! Shader variant caching for performance.
//!
//! Provides intelligent caching of compiled shader variants to avoid
//! recompilation of similar shaders with different parameters.

use crate::graphics::compiler::interface::{CompileRequest, CompileResult};
use crate::graphics::error::{GraphicsError, GraphicsResult};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

/// Shader cache for compiled variants.
pub struct ShaderCache {
    /// Cache entries keyed by hash of compilation request
    entries: HashMap<u64, CacheEntry>,
    /// Maximum cache size in bytes
    max_size: usize,
    /// Current cache size
    current_size: usize,
}

#[derive(Clone)]
struct CacheEntry {
    /// Compiled result
    result: CompileResult,
    /// Cache timestamp
    timestamp: Instant,
    /// Size in bytes
    size: usize,
    /// Usage count
    access_count: u32,
}

impl ShaderCache {
    /// Create a new shader cache.
    pub unsafe fn new() -> Self {
        Self {
            entries: HashMap::new(),
            max_size: 100 * 1024 * 1024, // 100MB default
            current_size: 0,
        }
    }

    /// Get a cached compilation result.
    pub unsafe fn get(&self, request: &CompileRequest) -> Option<CompileResult> {
        let key = unsafe { self.hash_request(request) };
        if let Some(entry) = self.entries.get(&key) {
            // Check if entry is still valid (not expired)
            if entry.timestamp.elapsed() < Duration::from_secs(3600) {
                // 1 hour TTL
                return Some(entry.result.clone());
            }
        }
        None
    }

    /// Insert a compilation result into the cache.
    pub unsafe fn insert(&mut self, request: CompileRequest, result: CompileResult) {
        let key = unsafe { self.hash_request(&request) };
        let size = self.estimate_size(&result);

        // Evict entries if necessary
        while self.current_size + size > self.max_size {
            unsafe {
                self.evict_lru();
            }
        }

        let entry = CacheEntry {
            result,
            timestamp: Instant::now(),
            size,
            access_count: 0,
        };

        if let Some(old_entry) = self.entries.insert(key, entry) {
            self.current_size -= old_entry.size;
        }
        self.current_size += size;
    }

    /// Clear the entire cache.
    pub unsafe fn clear(&mut self) {
        self.entries.clear();
        self.current_size = 0;
    }

    /// Get cache statistics.
    pub unsafe fn stats(&self) -> CacheStats {
        CacheStats {
            entries: self.entries.len(),
            total_size: self.current_size,
            max_size: self.max_size,
        }
    }

    /// Compute hash for compilation request.
    unsafe fn hash_request(&self, request: &CompileRequest) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        let mut hasher = DefaultHasher::new();

        request.source.hash(&mut hasher);
        request.target.hash(&mut hasher);
        request.stage.hash(&mut hasher);
        request.entry_point.hash(&mut hasher);
        // Include relevant options in hash
        request.optimize.hash(&mut hasher);
        request.debug.hash(&mut hasher);

        hasher.finish()
    }

    /// Estimate size of compilation result.
    unsafe fn estimate_size(&self, result: &CompileResult) -> usize {
        match result {
            CompileResult::SpirV(spv) => spv.len() * 4,
            CompileResult::Msl(msl) => msl.len(),
            CompileResult::Dxil(dxil) => dxil.len(),
        }
    }

    /// Evict least recently used entry.
    unsafe fn evict_lru(&mut self) {
        let key_to_remove = self
            .entries
            .iter()
            .min_by_key(|(_, e)| e.timestamp)
            .map(|(&k, _)| k);
        if let Some(key) = key_to_remove {
            if let Some(entry) = self.entries.remove(&key) {
                self.current_size -= entry.size;
            }
        }
    }
}

/// Cache statistics.
pub struct CacheStats {
    /// Number of cached entries
    pub entries: usize,
    /// Total cache size in bytes
    pub total_size: usize,
    /// Maximum cache size in bytes
    pub max_size: usize,
}
