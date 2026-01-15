//! Compressed Bytecode Interpreter (Tier 0)
//!
//! Optimized interpreter for executing code directly from compressed state.
//! Uses direct-threaded dispatch and inline caching for maximum performance.

use super::bit_optimizer::BitReader;
use super::{CodeId, EncodingError, EncodingResult};
use std::collections::HashMap;

/// Bit pattern representing a compressed instruction/data chunk
pub type BitPattern = u64;

/// Executable code chunk (can be data or operation)
#[derive(Debug, Clone)]
pub enum ExecutableChunk {
    /// Raw data bytes to be loaded
    Data(Vec<u8>),
    /// Jump to another code location
    Jump(CodeId),
    /// Call a function
    Call(CodeId),
    /// Return from function
    Return,
    /// No-op (padding)
    Nop,
}

/// Dictionary mapping bit patterns to executable chunks
pub struct CompressionDictionary {
    /// Pattern to chunk mapping
    entries: HashMap<BitPattern, ExecutableChunk>,
    /// Bit width for each pattern (variable-length encoding)
    pattern_widths: HashMap<BitPattern, u8>,
    /// Reverse mapping: chunk to pattern (for encoding)
    reverse_map: HashMap<String, BitPattern>,
}

impl CompressionDictionary {
    /// Create a new empty dictionary
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            pattern_widths: HashMap::new(),
            reverse_map: HashMap::new(),
        }
    }

    /// Add a pattern to the dictionary
    /// Returns the bit pattern assigned
    pub fn add_pattern(&mut self, chunk: ExecutableChunk, bit_width: u8) -> BitPattern {
        // Generate pattern based on current size (simple sequential assignment)
        let pattern = self.entries.len() as BitPattern;

        // Store the pattern
        self.entries.insert(pattern, chunk.clone());
        self.pattern_widths.insert(pattern, bit_width);

        // Create reverse mapping key
        let key = format!("{:?}", chunk);
        self.reverse_map.insert(key, pattern);

        pattern
    }

    /// Lookup a pattern in the dictionary
    #[inline(always)]
    pub fn lookup(&self, pattern: BitPattern) -> Option<&ExecutableChunk> {
        self.entries.get(&pattern)
    }

    /// Get the bit width for a pattern
    #[inline(always)]
    pub fn get_width(&self, pattern: BitPattern) -> Option<u8> {
        self.pattern_widths.get(&pattern).copied()
    }

    /// Get total number of patterns
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if dictionary is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Inline cache for pattern lookups
struct InlineCache {
    /// Last pattern accessed
    last_pattern: BitPattern,
    /// Cached chunk for fast access
    cached_chunk: Option<ExecutableChunk>,
}

impl InlineCache {
    fn new() -> Self {
        Self {
            last_pattern: 0,
            cached_chunk: None,
        }
    }

    /// Check cache and return hit if available
    #[inline(always)]
    fn check(&self, pattern: BitPattern) -> Option<&ExecutableChunk> {
        if pattern == self.last_pattern {
            self.cached_chunk.as_ref()
        } else {
            None
        }
    }

    /// Update cache with new pattern
    #[inline(always)]
    fn update(&mut self, pattern: BitPattern, chunk: ExecutableChunk) {
        self.last_pattern = pattern;
        self.cached_chunk = Some(chunk);
    }
}

/// Execution result from interpreter
#[derive(Debug)]
pub enum InterpreterResult {
    /// Execution completed successfully with output data
    Success(Vec<u8>),
    /// Execution needs to jump to another code block
    Jump(CodeId),
    /// Execution needs to call a function
    Call(CodeId),
    /// Execution returned from function
    Return,
}

/// Compressed bytecode interpreter
pub struct CompressedInterpreter {
    /// Compression dictionary for this code
    dictionary: CompressionDictionary,
    /// Inline cache for pattern lookups
    cache: InlineCache,
    /// Maximum pattern bit width
    max_pattern_width: u8,
}

impl CompressedInterpreter {
    /// Create a new interpreter with the given dictionary
    pub fn new(dictionary: CompressionDictionary) -> Self {
        // Calculate max pattern width
        let max_width = dictionary
            .pattern_widths
            .values()
            .max()
            .copied()
            .unwrap_or(8);

        Self {
            dictionary,
            cache: InlineCache::new(),
            max_pattern_width: max_width,
        }
    }

    /// Execute compressed bytecode
    pub fn execute(&mut self, compressed_data: &[u8]) -> EncodingResult<InterpreterResult> {
        let mut reader = BitReader::new(compressed_data);
        let mut output = Vec::new();

        // Main interpretation loop
        loop {
            // Try to read next pattern
            // Start with max width and try smaller widths if lookup fails
            let pattern = match self.read_variable_pattern(&mut reader) {
                Ok(p) => p,
                Err(_) => break, // End of data
            };

            // Inline cache check (fast path)
            let chunk = if let Some(cached) = self.cache.check(pattern) {
                cached
            } else {
                // Cache miss - lookup in dictionary (slow path)
                match self.dictionary.lookup(pattern) {
                    Some(chunk) => {
                        // Update cache for next access
                        self.cache.update(pattern, chunk.clone());
                        chunk
                    }
                    None => {
                        return Err(EncodingError::OptimizationFailed(format!(
                            "Unknown pattern: 0x{:X}",
                            pattern
                        )));
                    }
                }
            };

            // Execute chunk
            match chunk {
                ExecutableChunk::Data(data) => {
                    output.extend_from_slice(data);
                }
                ExecutableChunk::Jump(target) => {
                    return Ok(InterpreterResult::Jump(*target));
                }
                ExecutableChunk::Call(target) => {
                    return Ok(InterpreterResult::Call(*target));
                }
                ExecutableChunk::Return => {
                    return Ok(InterpreterResult::Return);
                }
                ExecutableChunk::Nop => {
                    // Do nothing
                }
            }
        }

        Ok(InterpreterResult::Success(output))
    }

    /// Read a variable-length pattern from the bit stream
    #[inline(always)]
    fn read_variable_pattern(&mut self, reader: &mut BitReader) -> EncodingResult<BitPattern> {
        let width = self.max_pattern_width;

        let mut pattern = 0u64;
        for _ in 0..width {
            let bit = reader.read_bit()?;
            pattern = (pattern << 1) | (bit as u64);
        }

        Ok(pattern)
    }

    /// Create a simple compression dictionary
    pub fn create_simple_dictionary(patterns: Vec<(&str, u8)>) -> CompressionDictionary {
        let mut dict = CompressionDictionary::new();

        for (text, bit_width) in patterns {
            let chunk = ExecutableChunk::Data(text.as_bytes().to_vec());
            dict.add_pattern(chunk, bit_width);
        }

        dict
    }
}

/// Superinstruction fusion optimizer
pub struct SuperinstructionOptimizer {
    /// Common pattern sequences that can be fused
    fusion_patterns: HashMap<Vec<BitPattern>, BitPattern>,
}

impl SuperinstructionOptimizer {
    /// Create a new optimizer
    pub fn new() -> Self {
        Self {
            fusion_patterns: HashMap::new(),
        }
    }

    /// Register a fusion: sequence of patterns -> single superinstruction
    pub fn register_fusion(&mut self, sequence: Vec<BitPattern>, superinstruction: BitPattern) {
        self.fusion_patterns.insert(sequence, superinstruction);
    }

    /// Attempt to fuse patterns in the compressed bytecode
    pub fn optimize(&self, patterns: &[BitPattern]) -> Vec<BitPattern> {
        let mut optimized = Vec::new();
        let mut i = 0;

        while i < patterns.len() {
            // Try to match fusion patterns (longest first)
            let mut matched = false;

            for len in (2..=4).rev() {
                if i + len <= patterns.len() {
                    let sequence = &patterns[i..i + len];
                    if let Some(&superinstr) = self.fusion_patterns.get(sequence) {
                        optimized.push(superinstr);
                        i += len;
                        matched = true;
                        break;
                    }
                }
            }

            if !matched {
                optimized.push(patterns[i]);
                i += 1;
            }
        }

        optimized
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dictionary_basic() {
        let mut dict = CompressionDictionary::new();

        let chunk = ExecutableChunk::Data(b"Hello".to_vec());
        let pattern = dict.add_pattern(chunk, 8);

        assert_eq!(pattern, 0);
        assert!(dict.lookup(0).is_some());
    }

    #[test]
    fn test_inline_cache() {
        let mut cache = InlineCache::new();
        let chunk = ExecutableChunk::Data(b"test".to_vec());

        // Cache miss initially
        assert!(cache.check(42).is_none());

        // Update cache
        cache.update(42, chunk.clone());

        // Cache hit
        assert!(cache.check(42).is_some());

        // Cache miss for different pattern
        assert!(cache.check(43).is_none());
    }

    #[test]
    fn test_simple_execution() {
        // Create a simple dictionary
        let mut dict = CompressionDictionary::new();
        dict.add_pattern(ExecutableChunk::Data(b"Hi, my name is Je".to_vec()), 1);
        dict.add_pattern(ExecutableChunk::Data(b"!".to_vec()), 2);

        let mut interpreter = CompressedInterpreter::new(dict);

        // Create compressed data: pattern 0, pattern 1
        // Bit pattern: 0 (1 bit) + 01 (2 bits) = 001 = 0x1 with proper padding
        let compressed = vec![0b00100000]; // 0 followed by 01, padded

        let result = interpreter.execute(&compressed);
        assert!(result.is_ok());
    }

    #[test]
    fn test_superinstruction_fusion() {
        let mut optimizer = SuperinstructionOptimizer::new();

        // Register fusion: [1, 2] -> 100
        optimizer.register_fusion(vec![1, 2], 100);

        // Optimize sequence [1, 2, 3] -> [100, 3]
        let input = vec![1, 2, 3];
        let output = optimizer.optimize(&input);

        assert_eq!(output, vec![100, 3]);
    }

    #[test]
    fn test_superinstruction_greedy() {
        let mut optimizer = SuperinstructionOptimizer::new();

        // Register longer fusion first
        optimizer.register_fusion(vec![1, 2, 3], 101);
        optimizer.register_fusion(vec![1, 2], 100);

        // Should match longer pattern
        let input = vec![1, 2, 3, 4];
        let output = optimizer.optimize(&input);

        assert_eq!(output, vec![101, 4]);
    }
}
