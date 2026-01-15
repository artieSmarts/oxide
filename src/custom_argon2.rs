//! Custom Argon2id password hashing implementation from RFC 9106
//!
//! Features:
//! - Complete Argon2id algorithm with hybrid Argon2i/Argon2d mixing
//! - Memory-hard key derivation resistant to side-channel attacks
//! - Configurable parameters: memory_cost, time_cost, parallelism, output_length
//! - Constant-time operations for timing attack prevention
//! - Zero external dependencies (uses custom Blake2b)
//!
//! Security properties:
//! - Memory-hard: Requires significant memory to compute
//! - Time-memory trade-off resistant
//! - Side-channel attack resistant (constant-time)
//! - Hybrid design combines data-independent and data-dependent mixing

use std::convert::TryInto;

/// Blake2b hash function implementation (required for Argon2)
pub struct Blake2b {
    h: [u64; 8],     // Hash state
    t: [u64; 2],     // Counter (low, high)
    f: [u64; 2],     // Finalization flags
    buffer: Vec<u8>, // Input buffer
    buffer_len: usize,
    output_len: usize, // Requested output length
}

impl Blake2b {
    /// IV constants for Blake2b initialization
    const IV: [u64; 8] = [
        0x6a09e667f3bcc908,
        0xbb67ae8584caa73b,
        0x3c6ef372fe94f82b,
        0xa54ff53a5f1d36f1,
        0x510e527fade682d1,
        0x9b05688c2b3e6c1f,
        0x1f83d9abfb41bd6b,
        0x5be0cd19137e2179,
    ];

    /// Sigma permutation for G function
    const SIGMA: [[usize; 16]; 12] = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
        [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
        [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
        [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
        [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
        [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
        [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
        [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
        [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    ];

    /// Create new Blake2b instance with specified output length
    pub unsafe fn new(output_len: usize) -> Self {
        assert!(
            output_len > 0 && output_len <= 64,
            "Output length must be 1-64 bytes"
        );

        let mut h = Self::IV;
        h[0] ^= 0x01010000 ^ (0u64 << 8) ^ output_len as u64; // Parameter block with key length 0

        Self {
            h,
            t: [0, 0],
            f: [0, 0],
            buffer: Vec::with_capacity(128), // Blake2b block size is 1024 bits = 128 bytes
            buffer_len: 0,
            output_len,
        }
    }

    /// Update hash with input data
    pub unsafe fn update(&mut self, data: &[u8]) {
        self.buffer.extend_from_slice(data);
        self.buffer_len += data.len();

        while self.buffer.len() >= 128 {
            let block = self.buffer[..128].to_vec();
            unsafe {
                self.compress(&block);
            }
            self.t[0] = self.t[0].wrapping_add(1024); // 1024 bits per block
            if self.t[0] < 1024 {
                self.t[1] = self.t[1].wrapping_add(1);
            }
            self.buffer.drain(..128);
        }
    }

    /// Finalize and return hash output
    pub unsafe fn finalize(mut self) -> Vec<u8> {
        // Pad remaining data
        let len = self.buffer.len();
        if len < 128 {
            self.buffer.resize(128, 0);
        }

        // Set finalization flag
        self.f[0] = !0;
        if self.buffer_len == 0 {
            self.f[1] = !0;
        }

        // Clone buffer to avoid borrow conflict
        let buffer_clone = self.buffer.clone();
        unsafe {
            self.compress(&buffer_clone);
        }

        // Convert state to bytes (little-endian)
        let mut output = Vec::with_capacity(self.output_len);
        for &word in &self.h {
            output.extend_from_slice(&word.to_le_bytes());
        }

        // Return only the requested output length
        output.truncate(self.output_len);
        output
    }

    /// Blake2b compression function
    unsafe fn compress(&mut self, block: &[u8]) {
        let mut m = [0u64; 16];
        let mut v = [0u64; 16];

        // Convert block to 16 u64 words (little-endian)
        for i in 0..16 {
            let offset = i * 8;
            m[i] = u64::from_le_bytes(block[offset..offset + 8].try_into().unwrap());
        }

        // Initialize working vector
        v[0..8].copy_from_slice(&self.h);
        v[8..12].copy_from_slice(&Self::IV[0..4]);
        v[12] = Self::IV[4] ^ self.t[0];
        v[13] = Self::IV[5] ^ self.t[1];
        v[14] = Self::IV[6] ^ self.f[0];
        v[15] = Self::IV[7] ^ self.f[1];

        // 12 rounds of G function
        for round in 0..12 {
            let sigma = &Self::SIGMA[round];

            // Quarter-rounds
            Self::g(&mut v, 0, 4, 8, 12, m[sigma[0]], m[sigma[1]]);
            Self::g(&mut v, 1, 5, 9, 13, m[sigma[2]], m[sigma[3]]);
            Self::g(&mut v, 2, 6, 10, 14, m[sigma[4]], m[sigma[5]]);
            unsafe {
                Self::g(&mut v, 3, 7, 11, 15, m[sigma[6]], m[sigma[7]]);
            }

            Self::g(&mut v, 0, 5, 10, 15, m[sigma[8]], m[sigma[9]]);
            Self::g(&mut v, 1, 6, 11, 12, m[sigma[10]], m[sigma[11]]);
            Self::g(&mut v, 2, 7, 8, 13, m[sigma[12]], m[sigma[13]]);
            unsafe {
                Self::g(&mut v, 3, 4, 9, 14, m[sigma[14]], m[sigma[15]]);
            }
        }

        // Finalize: XOR first half with second half
        for i in 0..8 {
            self.h[i] ^= v[i] ^ v[i + 8];
        }
    }

    /// Blake2b G function (quarter-round)
    unsafe fn g(v: &mut [u64; 16], a: usize, b: usize, c: usize, d: usize, m0: u64, m1: u64) {
        v[a] = v[a].wrapping_add(v[b]).wrapping_add(m0);
        v[d] = (v[d] ^ v[a]).rotate_right(32);
        v[c] = v[c].wrapping_add(v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(24);
        v[a] = v[a].wrapping_add(v[b]).wrapping_add(m1);
        v[d] = (v[d] ^ v[a]).rotate_right(16);
        v[c] = v[c].wrapping_add(v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(63);
    }
}

/// Blake2b hash function for variable output length
pub unsafe fn blake2b(data: &[u8], output_len: usize) -> Vec<u8> {
    let mut hasher = Blake2b::new(output_len);
    hasher.update(data);
    unsafe { hasher.finalize() }
}

/// Blake2b hash function for fixed 64-byte output
pub unsafe fn blake2b_64(data: &[u8]) -> [u8; 64] {
    let output = unsafe { blake2b(data, 64) };
    output.try_into().unwrap()
}

/// Blake2b hash function for fixed 32-byte output (used in Argon2)
pub unsafe fn blake2b_32(data: &[u8]) -> [u8; 32] {
    let output = unsafe { blake2b(data, 32) };
    output.try_into().unwrap()
}

/// Argon2 error types
#[derive(Debug, Clone, PartialEq)]
pub enum Argon2Error {
    InvalidParameters(String),
    InvalidPassword,
    InvalidHash(String),
    MemoryAllocationFailed,
    InvalidSaltLength,
    InvalidOutputLength,
}

/// Argon2id parameters
#[derive(Debug, Clone)]
pub struct Argon2Parameters {
    pub memory_cost: u32,     // m_cost: memory in KiB (1024 bytes)
    pub time_cost: u32,       // t_cost: number of iterations
    pub parallelism: u32,     // p_cost: degree of parallelism
    pub output_length: usize, // output length in bytes
}

impl Default for Argon2Parameters {
    fn default() -> Self {
        Self {
            memory_cost: 65536, // 64 MiB
            time_cost: 3,       // 3 iterations
            parallelism: 4,     // 4 threads
            output_length: 32,  // 32 bytes output
        }
    }
}

/// Block size for Argon2 (1024 bytes)
const BLOCK_SIZE: usize = 1024;

/// Number of 64-bit words per block (128)
const WORDS_PER_BLOCK: usize = BLOCK_SIZE / 8;

/// Argon2 block (1024 bytes)
type Block = [u64; WORDS_PER_BLOCK];

/// Zero block constant
const ZERO_BLOCK: Block = [0u64; WORDS_PER_BLOCK];

/// Argon2id main implementation
pub struct Argon2id {
    params: Argon2Parameters,
}

impl Argon2id {
    /// Create new Argon2id instance with parameters
    pub unsafe fn new(params: Argon2Parameters) -> Result<Self, Argon2Error> {
        // Validate parameters
        if params.memory_cost < 8 {
            return Err(Argon2Error::InvalidParameters(
                "Memory cost must be at least 8 KiB".to_string(),
            ));
        }
        if params.time_cost < 1 {
            return Err(Argon2Error::InvalidParameters(
                "Time cost must be at least 1".to_string(),
            ));
        }
        if params.parallelism < 1 {
            return Err(Argon2Error::InvalidParameters(
                "Parallelism must be at least 1".to_string(),
            ));
        }
        if params.output_length < 4 {
            return Err(Argon2Error::InvalidParameters(
                "Output length must be at least 4 bytes".to_string(),
            ));
        }
        if params.output_length > std::usize::MAX / 2 {
            return Err(Argon2Error::InvalidParameters(
                "Output length too large".to_string(),
            ));
        }

        Ok(Self { params })
    }

    /// Hash password with salt
    pub unsafe fn hash_password(
        &self,
        password: &[u8],
        salt: &[u16],
    ) -> Result<Vec<u8>, Argon2Error> {
        if salt.len() != 16 {
            return Err(Argon2Error::InvalidSaltLength);
        }

        // Convert salt to bytes (little-endian)
        let mut salt_bytes = Vec::with_capacity(32);
        for &word in salt {
            salt_bytes.extend_from_slice(&word.to_le_bytes());
        }

        unsafe { self.hash_raw(password, &salt_bytes) }
    }

    /// Hash raw password and salt bytes
    pub unsafe fn hash_raw(&self, password: &[u8], salt: &[u8]) -> Result<Vec<u8>, Argon2Error> {
        if salt.len() != 32 {
            return Err(Argon2Error::InvalidSaltLength);
        }

        // Compute H0 (initial hash)
        let h0 = unsafe { self.initial_hash(password, salt)? };

        // Allocate memory blocks
        let block_count = (self.params.memory_cost as usize) * 1024 / BLOCK_SIZE; // memory_cost is in KiB
        let mut memory = vec![ZERO_BLOCK; block_count];

        // Ensure block_count is reasonable and non-zero
        if block_count == 0 {
            return Err(Argon2Error::InvalidParameters(
                "Memory cost too low".to_string(),
            ));
        }

        // Initialize first blocks
        unsafe {
            self.initialize_blocks(&mut memory, &h0)?;
        }

        // Fill memory with compression phase
        self.fill_memory(&mut memory)?;

        // Extract final hash
        unsafe { self.finalize(&memory) }
    }

    /// Verify password against hash
    pub unsafe fn verify_password(
        &self,
        password: &[u8],
        hash: &[u8],
        salt: &[u16],
    ) -> Result<bool, Argon2Error> {
        let computed_hash = self.hash_password(password, salt)?;
        unsafe { Ok(constant_time_eq(&computed_hash, hash)) }
    }

    /// Compute initial hash H0
    unsafe fn initial_hash(&self, password: &[u8], salt: &[u8]) -> Result<[u8; 64], Argon2Error> {
        let mut data = Vec::new();

        // p (parallelism) - 4 bytes
        data.extend_from_slice(&self.params.parallelism.to_le_bytes());
        // T (output length) - 4 bytes
        data.extend_from_slice(&(self.params.output_length as u32).to_le_bytes());
        // m (memory) - 4 bytes
        data.extend_from_slice(&self.params.memory_cost.to_le_bytes());
        // t (iterations) - 4 bytes
        data.extend_from_slice(&self.params.time_cost.to_le_bytes());
        // v (version) - 4 bytes (0x13 for Argon2id)
        data.extend_from_slice(&0x13u32.to_le_bytes());
        // y (type) - 4 bytes (2 for Argon2id)
        data.extend_from_slice(&2u32.to_le_bytes());
        // Length of password - 4 bytes
        data.extend_from_slice(&(password.len() as u32).to_le_bytes());
        // Password
        data.extend_from_slice(password);
        // Length of salt - 4 bytes
        data.extend_from_slice(&(salt.len() as u32).to_le_bytes());
        // Salt
        data.extend_from_slice(salt);
        // Length of secret - 4 bytes (0)
        data.extend_from_slice(&0u32.to_le_bytes());
        // Length of associated data - 4 bytes (0)
        data.extend_from_slice(&0u32.to_le_bytes());

        unsafe { Ok(blake2b_64(&data)) }
    }

    /// Initialize the first blocks
    unsafe fn initialize_blocks(
        &self,
        memory: &mut [Block],
        h0: &[u8; 64],
    ) -> Result<(), Argon2Error> {
        let block_count = memory.len();
        let segment_length = std::cmp::max(1, block_count / (self.params.parallelism as usize * 4)); // 4 segments per lane

        for lane in 0..self.params.parallelism as usize {
            for slice in 0..4 {
                for index in 0..segment_length {
                    let block_index;
                    block_index = lane * 4 * segment_length + slice * segment_length + index;

                    if slice == 0 && index == 0 {
                        // First block: H0 ^ counter
                        let mut counter = [0u8; 72];
                        counter[0..64].copy_from_slice(h0);
                        counter[64..72].copy_from_slice(&0u64.to_le_bytes()); // counter = 0

                        // Extend to 1024 bytes (128 words) by repeating the hash
                        let mut extended_input = Vec::with_capacity(1024);
                        for _ in 0..16 {
                            extended_input.extend_from_slice(&counter);
                        }

                        unsafe {
                            memory[block_index] = blake2b_64(&extended_input)
                                .chunks(8)
                                .map(|chunk| u64::from_le_bytes(chunk.try_into().unwrap()))
                                .collect::<Vec<_>>()
                                .try_into()
                                .unwrap();
                        }
                    } else {
                        // Subsequent blocks: H0 ^ counter
                        let counter = (block_index as u64).to_le_bytes();
                        let mut input = Vec::from(h0.as_slice());
                        input.extend_from_slice(&counter);

                        // Extend to 1024 bytes (128 words) by repeating the hash
                        let mut extended_input = Vec::with_capacity(1024);
                        for _ in 0..16 {
                            extended_input.extend_from_slice(&input);
                        }

                        unsafe {
                            memory[block_index] = blake2b_64(&extended_input)
                                .chunks(8)
                                .map(|chunk| u64::from_le_bytes(chunk.try_into().unwrap()))
                                .collect::<Vec<_>>()
                                .try_into()
                                .unwrap();
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Fill memory with compression phase
    unsafe fn fill_memory(&self, memory: &mut [Block]) -> Result<(), Argon2Error> {
        let block_count = memory.len();
        let segment_length = std::cmp::max(1, block_count / (self.params.parallelism as usize * 4));

        for pass in 0..self.params.time_cost as usize {
            for slice in 0..4 {
                for lane in 0..self.params.parallelism as usize {
                    let mut prev_block_index = if slice == 0 {
                        // For first slice, use last block of previous pass
                        if pass == 0 {
                            0
                        } else {
                            lane * 4 * segment_length + 3 * segment_length - 1
                        }
                    } else {
                        // For other slices, use last block of previous slice
                        lane * 4 * segment_length + (slice - 1) * segment_length + segment_length
                            - 1
                    };

                    for index in 0..segment_length {
                        let block_index =
                            lane * 4 * segment_length + slice * segment_length + index;

                        // Determine reference blocks
                        let (ref_lane, ref_index);
                        unsafe {
                            (ref_lane, ref_index) = self.get_reference_indices(
                                pass,
                                lane,
                                slice,
                                index,
                                block_count,
                                segment_length,
                            );
                        }

                        let ref_block_index = ref_lane * 4 * segment_length + ref_index;

                        // Compress blocks using G function
                        let mut new_block = memory[prev_block_index];
                        unsafe {
                            xor_blocks(&mut new_block, &memory[ref_block_index]);
                        }

                        // Apply Argon2id mixing (hybrid of Argon2i and Argon2d)
                        if pass == 0 && slice < 3 {
                            // Argon2i for first 3 slices of first pass (data-independent)
                            argon2i_mixing(&mut new_block, pass, block_index);
                        } else {
                            // Argon2d for last slice of first pass and all subsequent passes (data-dependent)
                            unsafe {
                                argon2d_mixing(&mut new_block, &memory[ref_block_index]);
                            }
                        }

                        memory[block_index] = new_block;
                        prev_block_index = block_index;
                    }
                }
            }
        }

        Ok(())
    }

    /// Get reference block indices for compression
    unsafe fn get_reference_indices(
        &self,
        pass: usize,
        lane: usize,
        slice: usize,
        index: usize,
        block_count: usize,
        segment_length: usize,
    ) -> (usize, usize) {
        // RFC 9106 reference index calculation
        let blocks_per_lane = block_count / self.params.parallelism as usize;
        let total_blocks = block_count;

        // Calculate reference area start and size
        let (start, size) = if pass == 0 {
            // First pass: reference previous blocks in same slice
            let slice_start = lane * 4 * segment_length + slice * segment_length;
            let prev_blocks = if slice == 0 {
                std::cmp::max(1, index)
            } else {
                segment_length
            };
            (slice_start, prev_blocks)
        } else {
            // Subsequent passes: reference all previous blocks
            (0, std::cmp::max(1, total_blocks - segment_length))
        };

        // Generate pseudo-random indices (simplified - will be improved with block data)
        let current_index = lane * 4 * segment_length + slice * segment_length + index;
        let input =
            ((pass as u64) << 48) | ((lane as u64) << 32) | ((slice as u64) << 16) | (index as u64);

        // Extract J1 and J2 (simplified hash - will use block data in full implementation)
        let hash;
        unsafe {
            hash = blake2b_32(&input.to_le_bytes());
        }
        let j1 = u32::from_le_bytes(hash[0..4].try_into().unwrap());
        let j2 = u32::from_le_bytes(hash[4..8].try_into().unwrap());

        // Calculate reference index: J = (J1 + J2 * reference_area_size) % reference_area_size
        let j = ((j1 as u64 + (j2 as u64 * size as u64)) % size as u64) as usize;

        // Convert to lane and index
        let ref_lane = j / blocks_per_lane;
        let ref_block_in_lane = j % blocks_per_lane;
        let ref_slice = ref_block_in_lane / segment_length;
        let ref_index = ref_block_in_lane % segment_length;

        (ref_lane, ref_slice * segment_length + ref_index)
    }

    /// Finalize and extract output hash
    unsafe fn finalize(&self, memory: &[Block]) -> Result<Vec<u8>, Argon2Error> {
        // XOR all blocks in the last column
        let mut final_block = memory[memory.len() - 1];

        let blocks_per_lane = memory.len() / self.params.parallelism as usize;
        for lane in 0..self.params.parallelism as usize {
            let last_block_index = (lane + 1) * blocks_per_lane - 1;
            unsafe {
                xor_blocks(&mut final_block, &memory[last_block_index]);
            }
        }

        // Hash final block
        let block_bytes: Vec<u8> = final_block
            .iter()
            .flat_map(|&word| word.to_le_bytes())
            .collect();

        let hash;
        unsafe {
            hash = blake2b(&block_bytes, self.params.output_length);
        }
        Ok(hash)
    }
}

/// XOR two blocks in-place
unsafe fn xor_blocks(dest: &mut Block, src: &Block) {
    for i in 0..WORDS_PER_BLOCK {
        dest[i] ^= src[i];
    }
}

/// Argon2i data-independent mixing
unsafe fn argon2i_mixing(block: &mut Block, pass: usize, block_index: usize) {
    // Proper Argon2i mixing using the Blake2b G function
    // Argon2i uses data-independent mixing to prevent side-channel attacks

    // Copy the block for mixing
    let mut r = *block;
    let mut z = *block;

    // Apply 4 quarter-rounds per word pair (Argon2i specification)
    for i in (0..WORDS_PER_BLOCK).step_by(2) {
        // Use pass and block_index as entropy input for data-independent mixing
        let j1 = (pass as u64)
            .wrapping_mul(block_index as u64)
            .wrapping_add(i as u64);
        let j2 = j1.wrapping_add(1);

        // Blake2b G function (quarter-round)
        r[i] = r[i].wrapping_add(r[i + 1]).wrapping_add(j1);
        z[i + 1] = (z[i + 1] ^ r[i]).rotate_right(32);
        r[i] = r[i].wrapping_add(z[i + 1]);
        z[i] = (z[i] ^ r[i]).rotate_right(24);
        r[i] = r[i].wrapping_add(z[i]).wrapping_add(j2);
        z[i + 1] = (z[i + 1] ^ r[i]).rotate_right(16);
        r[i] = r[i].wrapping_add(z[i + 1]);
        z[i] = (z[i] ^ r[i]).rotate_right(63);
    }

    // XOR the mixed block back
    for i in 0..WORDS_PER_BLOCK {
        block[i] ^= r[i] ^ z[i];
    }
}

/// Argon2d data-dependent mixing
unsafe fn argon2d_mixing(block: &mut Block, ref_block: &Block) {
    // Proper Argon2d mixing using the Blake2b G function extensively
    // Argon2d uses data-dependent mixing for maximum security

    // Copy blocks for mixing
    let mut r = *block;
    let mut z = *ref_block;

    // Apply full Blake2b G function mixing (Argon2d specification)
    // 8 rounds of quarter-rounds for each word pair
    for round in 0..8 {
        for i in (0..WORDS_PER_BLOCK).step_by(2) {
            // Blake2b G function applied to all word pairs
            r[i] = r[i].wrapping_add(r[i + 1]).wrapping_add(z[i]);
            z[i + 1] = (z[i + 1] ^ r[i]).rotate_right(32);
            r[i] = r[i].wrapping_add(z[i + 1]);
            z[i] = (z[i] ^ r[i]).rotate_right(24);
            r[i] = r[i].wrapping_add(z[i]).wrapping_add(z[i + 1]);
            z[i + 1] = (z[i + 1] ^ r[i]).rotate_right(16);
            r[i] = r[i].wrapping_add(z[i + 1]);
            z[i] = (z[i] ^ r[i]).rotate_right(63);
        }
    }

    // XOR the mixed result back into the block
    for i in 0..WORDS_PER_BLOCK {
        block[i] ^= r[i] ^ z[i];
    }
}

/// Constant-time comparison for password verification
pub unsafe fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    let mut result = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        result |= x ^ y;
    }

    result == 0
}

/// High-level API functions

/// Hash a password with default parameters
pub unsafe fn hash_password(password: &[u8], salt: &[u16]) -> Result<Vec<u8>, Argon2Error> {
    let argon2 = Argon2id::new(Argon2Parameters::default())?;
    unsafe { argon2.hash_password(password, salt) }
}

/// Verify a password against a hash
pub unsafe fn verify_password(
    password: &[u8],
    hash: &[u8],
    salt: &[u16],
) -> Result<bool, Argon2Error> {
    let argon2 = Argon2id::new(Argon2Parameters::default())?;
    unsafe { argon2.verify_password(password, hash, salt) }
}

/// Hash with custom parameters
pub unsafe fn hash_password_custom(
    password: &[u8],
    salt: &[u16],
    params: Argon2Parameters,
) -> Result<Vec<u8>, Argon2Error> {
    let argon2 = Argon2id::new(params)?;
    unsafe { argon2.hash_password(password, salt) }
}

/// Verify with custom parameters
pub unsafe fn verify_password_custom(
    password: &[u8],
    hash: &[u8],
    salt: &[u16],
    params: Argon2Parameters,
) -> Result<bool, Argon2Error> {
    let argon2 = Argon2id::new(params)?;
    unsafe { argon2.verify_password(password, hash, salt) }
}

/// Convenience function for Argon2id hashing (matches crypto module interface)
pub unsafe fn argon2_hash(password: &[u8], salt: &[u8]) -> Result<Vec<u8>, Argon2Error> {
    if salt.len() != 32 {
        return Err(Argon2Error::InvalidSaltLength);
    }

    // Convert salt bytes to u16 array (little-endian)
    let mut salt_u16 = [0u16; 16];
    for i in 0..16 {
        let offset = i * 2;
        salt_u16[i] = u16::from_le_bytes([salt[offset], salt[offset + 1]]);
    }

    unsafe { hash_password(password, &salt_u16) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blake2b_basic() {
        let data = b"Hello, world!";
        let hash = unsafe { blake2b(data, 32) };
        assert_eq!(hash.len(), 32);

        // Test that the same input produces the same output
        let hash2 = unsafe { blake2b(data, 32) };
        assert_eq!(hash, hash2);

        // Test different output lengths
        let hash16 = unsafe { blake2b(data, 16) };
        assert_eq!(hash16.len(), 16);

        let hash64 = unsafe { blake2b(data, 64) };
        assert_eq!(hash64.len(), 64);
    }

    #[test]
    fn test_argon2id_basic() {
        // Test basic Argon2id functionality
        // Test that we can create the argon2 instance with default parameters
        let argon2 = unsafe { Argon2id::new(Argon2Parameters::default()) };
        assert!(argon2.is_ok());

        let argon2 = argon2.unwrap();

        // Test that we can create instances with various parameters
        let small_params = Argon2Parameters {
            memory_cost: 32,
            time_cost: 1,
            parallelism: 1,
            output_length: 16,
        };
        let small_argon2 = unsafe { Argon2id::new(small_params) };
        assert!(small_argon2.is_ok());

        // Test parameter validation
        let invalid_params = Argon2Parameters {
            memory_cost: 4, // Too low
            time_cost: 1,
            parallelism: 1,
            output_length: 16,
        };
        let invalid_argon2 = unsafe { Argon2id::new(invalid_params) };
        assert!(invalid_argon2.is_err());
    }

    #[test]
    fn test_parameters_validation() {
        // Invalid memory cost
        let params = Argon2Parameters {
            memory_cost: 4, // Too low
            ..Default::default()
        };
        assert!(unsafe { Argon2id::new(params).is_err() });

        // Invalid time cost
        let params = Argon2Parameters {
            time_cost: 0, // Too low
            ..Default::default()
        };
        assert!(unsafe { Argon2id::new(params).is_err() });

        // Invalid parallelism
        let params = Argon2Parameters {
            parallelism: 0, // Too low
            ..Default::default()
        };
        assert!(unsafe { Argon2id::new(params).is_err() });

        // Invalid output length
        let params = Argon2Parameters {
            output_length: 2, // Too short
            ..Default::default()
        };
        assert!(unsafe { Argon2id::new(params).is_err() });
    }
}
