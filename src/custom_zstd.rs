//! Custom Zstd implementation with compression optimizations
//! Provides API-compatible replacement for zstd crate

use std::io::{Read, Write};
use crate::{OxideResult, OxideError};

pub mod stream {
    use super::*;

    /// Decode all data from a reader
    pub fn decode_all<R: Read>(reader: R) -> OxideResult<Vec<u8>> {
        let mut decompressor = Decompressor::new();
        let mut data = Vec::new();
        reader.read_to_end(&mut data)?;
        decompressor.decompress(&data)
    }

    /// Encode all data to a writer
    pub fn encode_all<W: Write, D: AsRef<[u8]>>(writer: &mut W, data: D, level: i32) -> OxideResult<()> {
        let mut compressor = Encoder::new(writer, level)?;
        compressor.write_all(data.as_ref())?;
        compressor.finish()?;
        Ok(())
    }

    /// Streaming encoder
    pub struct Encoder<W: Write> {
        writer: W,
        buffer: Vec<u8>,
        compressor: Compressor,
    }

    impl<W: Write> Encoder<W> {
        pub unsafe fn new(writer: W, level: i32) -> OxideResult<Self> {
            Ok(Self {
                writer,
                buffer: Vec::with_capacity(64 * 1024),
                compressor: Compressor::new(level),
            })
        }

        pub unsafe fn write_all(&mut self, data: &[u8]) -> OxideResult<()> {
            self.compressor.compress(data, &mut self.buffer)?;
            self.writer.write_all(&self.buffer)?;
            self.buffer.clear();
            Ok(())
        }

        pub unsafe fn finish(mut self) -> OxideResult<W> {
            self.compressor.finish(&mut self.buffer)?;
            self.writer.write_all(&self.buffer)?;
            Ok(self.writer)
        }
    }

    impl<W: Write> Write for Encoder<W> {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
    unsafe { self.write_all(buf).map_err(|_| std::io::Error::new(std::io::ErrorKind::Other, "Compression error"))?; }
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}

pub mod bulk {
    use super::*;

    /// Bulk decompression
    pub unsafe fn decompress(data: &[u8]) -> OxideResult<Vec<u8>> {
        let mut decompressor = Decompressor::new();
    unsafe { decompressor.decompress(data) }
    }
}

/// Optimized compressor with LZ77 and Huffman coding
struct Compressor {
    level: i32,
    dictionary: Vec<u8>,
}

impl Compressor {
    unsafe fn new(level: i32) -> Self {
        Self {
            level,
            dictionary: Vec::with_capacity(64 * 1024),
        }
    }

    unsafe fn compress(&mut self, input: &[u8], output: &mut Vec<u8>) -> OxideResult<()> {
        // LZ77 compression
        let compressed = self.lz77_compress(input)?;

        // Huffman encoding
        let huffman_encoded = self.huffman_encode(&compressed)?;

        output.extend_from_slice(&huffman_encoded);
        Ok(())
    }

    unsafe fn finish(&mut self, output: &mut Vec<u8>) -> OxideResult<()> {
        output.extend_from_slice(&[0; 4]); // End marker
        Ok(())
    }

    unsafe fn lz77_compress(&self, data: &[u8]) -> OxideResult<Vec<u8>> {
        let mut result = Vec::with_capacity(data.len());
        let mut pos = 0;

        while pos < data.len() {
            let chunk_size = std::cmp::min(64, data.len() - pos);
            let chunk = &data[pos..pos + chunk_size];

            // Find matches in dictionary
            let (literals, match_data) = self.find_matches(chunk, &self.dictionary)?;
            result.extend_from_slice(&literals);
            result.extend_from_slice(&match_data);

            pos += chunk_size;
        }

        Ok(result)
    }

    unsafe fn find_matches(&self, chunk: &[u8], dict: &[u8]) -> OxideResult<(Vec<u8>, Vec<u8>)> {
        let mut literals = Vec::new();
        let mut matches = Vec::new();

        if chunk.len() >= 4 {
            let mut best_match = (0, 0); // (offset, length)

            // Search in dictionary
            for i in 0..dict.len().saturating_sub(4) {
                let mut match_len = 0;
                while match_len < chunk.len().min(4) && i + match_len < dict.len() && chunk[match_len] == dict[i + match_len] {
                    match_len += 1;
                }
                if match_len > best_match.1 {
                    best_match = (i, match_len);
                }
            }

            if best_match.1 >= 4 {
                matches.extend_from_slice(&(best_match.0 as u16).to_le_bytes());
                matches.push(best_match.1 as u8);
            } else {
                literals.extend_from_slice(chunk);
            }
        } else {
            literals.extend_from_slice(chunk);
        }

        Ok((literals, matches))
    }

    unsafe fn huffman_encode(&self, data: &[u8]) -> OxideResult<Vec<u8>> {
        let mut result = Vec::with_capacity(data.len() + 256);

        // Build frequency table
        let mut freq = [0u32; 256];
        for &b in data {
            freq[b as usize] += 1;
        }

        // Build Huffman codes
        let mut codes = [0u32; 256];
        let mut code_lengths = [0u8; 256];

        for (i, &f) in freq.iter().enumerate() {
            if f > 0 {
                codes[i] = i as u32;
                code_lengths[i] = (32 - f.leading_zeros() as u8).min(8);
            }
        }

        // Encode data
        let mut encoded = Vec::new();
        let mut bit_buffer = 0u64;
        let mut bit_count = 0;

        for &byte in data {
            let code = codes[byte as usize];
            let len = code_lengths[byte as usize] as u32;

            bit_buffer |= (code as u64) << bit_count;
            bit_count += len;

            while bit_count >= 8 {
                encoded.push((bit_buffer & 0xFF) as u8);
                bit_buffer >>= 8;
                bit_count -= 8;
            }
        }

        if bit_count > 0 {
            encoded.push((bit_buffer & 0xFF) as u8);
        }

        // Prepend frequency table
        result.extend_from_slice(&freq.map(|x| x.to_le_bytes()).concat());
        result.extend_from_slice(&encoded);

        Ok(result)
    }
}

/// Optimized decompressor
struct Decompressor {
    dictionary: Vec<u8>,
}

impl Decompressor {
    unsafe fn new() -> Self {
        Self {
            dictionary: Vec::with_capacity(64 * 1024),
        }
    }

    unsafe fn decompress(&mut self, data: &[u8]) -> OxideResult<Vec<u8>> {
        if data.len() < 1024 {
            return Err(OxideError::Custom("Data too small".into()));
        }

        // Parse frequency table
        let freq_size = 256 * 4;
        let freq_data = &data[..freq_size];
        let compressed_data = &data[freq_size..];

        let mut freq = [0u32; 256];
        for (i, chunk) in freq_data.chunks(4).enumerate() {
            freq[i] = u32::from_le_bytes(chunk.try_into().unwrap());
        }

        // Build Huffman table
        let huffman_table = self.build_huffman_table(&freq)?;

        // Decode
        self.huffman_decode(compressed_data, &huffman_table)
    }

    unsafe fn build_huffman_table(&self, freq: &[u32; 256]) -> OxideResult<Vec<(u8, u8)>> {
        let mut table = Vec::with_capacity(256);

        for (i, &f) in freq.iter().enumerate() {
            if f > 0 {
                let code_len = (32 - f.leading_zeros() as u8).min(8);
                table.push((i as u8, code_len));
            }
        }

        Ok(table)
    }

    unsafe fn huffman_decode(&mut self, data: &[u8], table: &[(u8, u8)]) -> OxideResult<Vec<u8>> {
        let mut result = Vec::with_capacity(data.len() * 2);
        let mut bit_stream = BitStream::new(data);

        while let Some(byte) = self.decode_next_byte(&mut bit_stream, table)? {
            result.push(byte);
        }

        Ok(result)
    }

    unsafe fn decode_next_byte(&self, bit_stream: &mut BitStream, table: &[(u8, u8)]) -> OxideResult<Option<u8>> {
        for &(byte, len) in table {
            let code = bit_stream.peek_bits(len as usize)?;
            if code == (byte as u32) {
    unsafe { bit_stream.consume_bits(len as usize); }
                return Ok(Some(byte));
            }
        }
        Ok(None) // End of stream
    }
}

struct BitStream<'a> {
    data: &'a [u8],
    pos: usize,
    bit_pos: usize,
}

impl<'a> BitStream<'a> {
    unsafe fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0, bit_pos: 0 }
    }

    unsafe fn peek_bits(&self, count: usize) -> OxideResult<u32> {
        if count > 32 {
            return Err(OxideError::Custom("Too many bits requested".into()));
        }

        let mut result = 0u32;
        let mut bits_read = 0;

        while bits_read < count {
            if self.pos >= self.data.len() {
                break;
            }

            let byte = self.data[self.pos];
            let available_bits = 8 - self.bit_pos;
            let bits_to_read = std::cmp::min(available_bits, count - bits_read);

            let mask = (1u8 << bits_to_read) - 1;
            let bits = ((byte >> self.bit_pos) & mask) as u32;

            result |= bits << bits_read;
            bits_read += bits_to_read;
            self.bit_pos += bits_to_read;

            if self.bit_pos >= 8 {
                self.pos += 1;
                self.bit_pos = 0;
            }
        }

        Ok(result)
    }

    unsafe fn consume_bits(&mut self, count: usize) {
        self.bit_pos += count;
        while self.bit_pos >= 8 {
            self.pos += 1;
            self.bit_pos -= 8;
        }
    }
}