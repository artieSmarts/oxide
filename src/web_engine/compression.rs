//! Compression and encoding utilities for web engine
//! Handles Huffman coding, gzip decompression, and DEFLATE processing

use crate::error_unified::{OxideError, OxideResult};
use std::io::Cursor;

/// Bit reader for Huffman decoding
pub struct BitReader {
    data: Vec<u8>,
    byte_pos: usize,
    bit_pos: u8,
}

impl BitReader {
    pub fn new(data: &[u8]) -> Self {
        Self {
            data: data.to_vec(),
            byte_pos: 0,
            bit_pos: 0,
        }
    }

    pub fn read_bit(&mut self) -> Option<u8> {
        if self.byte_pos >= self.data.len() {
            return None;
        }

        let bit = (self.data[self.byte_pos] >> (7 - self.bit_pos)) & 1;
        self.bit_pos += 1;

        if self.bit_pos >= 8 {
            self.bit_pos = 0;
            self.byte_pos += 1;
        }

        Some(bit)
    }

    pub fn bits_remaining(&self) -> usize {
        (self.data.len() - self.byte_pos) * 8 - self.bit_pos as usize
    }
}

/// Huffman tree node
#[derive(Debug)]
pub struct HuffmanNode {
    pub symbol: Option<u8>,
    pub left: Option<Box<HuffmanNode>>,
    pub right: Option<Box<HuffmanNode>>,
}

impl HuffmanNode {
    pub fn new_leaf(symbol: u8) -> Self {
        Self {
            symbol: Some(symbol),
            left: None,
            right: None,
        }
    }

    pub fn new_internal() -> Self {
        Self {
            symbol: None,
            left: None,
            right: None,
        }
    }
}

/// DEFLATE block processing result
#[derive(Debug, PartialEq)]
pub enum DeflateBlockResult {
    Complete,
    Continue,
    Error(String),
}

/// Compression utilities
pub struct CompressionUtils;

impl CompressionUtils {
    /// Decode chunked HTTP content
    pub fn decode_chunked_content(content: &str) -> OxideResult<String> {
        let mut decoded = String::new();
        let mut lines = content.lines();

        while let Some(chunk_size_line) = lines.next() {
            let chunk_size = u64::from_str_radix(chunk_size_line.trim(), 16)
                .map_err(|_| OxideError::Parsing("Invalid chunk size".to_string()))?;

            if chunk_size == 0 {
                break; // End of chunks
            }

            let mut chunk_data = String::new();
            let mut remaining = chunk_size;

            while remaining > 0 {
                if let Some(line) = lines.next() {
                    let line_bytes = line.as_bytes();
                    let take_bytes = (remaining as usize).min(line_bytes.len());
                    chunk_data.push_str(&line[..take_bytes]);
                    remaining -= take_bytes as u64;

                    if take_bytes < line_bytes.len() {
                        // Handle partial line
                        break;
                    }
                } else {
                    break;
                }
            }

            decoded.push_str(&chunk_data);

            // Skip CRLF after chunk data
            lines.next();
        }

        Ok(decoded)
    }
}
