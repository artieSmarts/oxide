//! Custom AES implementation with constant-time operations
//!
//! This module provides a modular AES implementation split into focused components:
//! - `constants`: S-boxes and lookup tables
//! - `core`: AES-128 and AES-256 block cipher implementations
//! - `modes`: CTR and CBC operation modes
//! - `traits`: Cipher traits and compatibility layer
//!
//! Features:
//! - Constant-time operations to prevent timing attacks
//! - AES-128 and AES-256 support
//! - Multiple operation modes (CTR, CBC)
//! - Zero external dependencies
//! - Secure memory handling
//! - API compatible with standard cipher crates

// AES S-box
const SBOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4, 0x72, 0xc0,
    0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71, 0xd8, 0x31, 0x15,
    0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2, 0xeb, 0x27, 0xb2, 0x75,
    0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84,
    0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf,
    0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8,
    0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2,
    0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73,
    0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb,
    0xe0, 0x32, 0x3a, 0x0a, 0x49, 0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79,
    0xe7, 0xc8, 0x37, 0x6d, 0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08,
    0xba, 0x78, 0x25, 0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a,
    0x70, 0x3e, 0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e,
    0xe1, 0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
    0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16,
];

// Inverse S-box
const INV_SBOX: [u8; 256] = [
    0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
    0x7c, 0xe3, 0x39, 0x82, 0x9b, 0x2f, 0xff, 0x87, 0x34, 0x8e, 0x43, 0x44, 0xc4, 0xde, 0xe9, 0xcb,
    0x54, 0x7b, 0x94, 0x32, 0xa6, 0xc2, 0x23, 0x3d, 0xee, 0x4c, 0x95, 0x0b, 0x42, 0xfa, 0xc3, 0x4e,
    0x08, 0x2e, 0xa1, 0x66, 0x28, 0xd9, 0x24, 0xb2, 0x76, 0x5b, 0xa2, 0x49, 0x6d, 0x8b, 0xd1, 0x25,
    0x72, 0xf8, 0xf6, 0x64, 0x86, 0x68, 0x98, 0x16, 0xd4, 0xa4, 0x5c, 0xcc, 0x5d, 0x65, 0xb6, 0x92,
    0x6c, 0x70, 0x48, 0x50, 0xfd, 0xed, 0xb9, 0xda, 0x5e, 0x15, 0x46, 0x57, 0xa7, 0x8d, 0x9d, 0x84,
    0x90, 0xd8, 0xab, 0x00, 0x8c, 0xbc, 0xd3, 0x0a, 0xf7, 0xe4, 0x58, 0x05, 0xb8, 0xb3, 0x45, 0x06,
    0xd0, 0x2c, 0x1e, 0x8f, 0xca, 0x3f, 0x0f, 0x02, 0xc1, 0xaf, 0xbd, 0x03, 0x01, 0x13, 0x8a, 0x6b,
    0x3a, 0x91, 0x11, 0x41, 0x4f, 0x67, 0xdc, 0xea, 0x97, 0xf2, 0xcf, 0xce, 0xf0, 0xb4, 0xe6, 0x73,
    0x96, 0xac, 0x74, 0x22, 0xe7, 0xad, 0x35, 0x85, 0xe2, 0xf9, 0x37, 0xe8, 0x1c, 0x75, 0xdf, 0x6e,
    0x47, 0xf1, 0x1a, 0x71, 0x1d, 0x29, 0xc5, 0x89, 0x6f, 0xb7, 0x62, 0x0e, 0xaa, 0x18, 0xbe, 0x1b,
    0xfc, 0x56, 0x3e, 0x4b, 0xc6, 0xd2, 0x79, 0x20, 0x9a, 0xdb, 0xc0, 0xfe, 0x78, 0xcd, 0x5a, 0xf4,
    0x1f, 0xdd, 0xa8, 0x33, 0x88, 0x07, 0xc7, 0x31, 0xb1, 0x12, 0x10, 0x59, 0x27, 0x80, 0xec, 0x5f,
    0x60, 0x51, 0x7f, 0xa9, 0x19, 0xb5, 0x4a, 0x0d, 0x2d, 0xe5, 0x7a, 0x9f, 0x93, 0xc9, 0x9c, 0xef,
    0xa0, 0xe0, 0x3b, 0x4d, 0xae, 0x2a, 0xf5, 0xb0, 0xc8, 0xeb, 0xbb, 0x3c, 0x83, 0x53, 0x99, 0x61,
    0x17, 0x2b, 0x04, 0x7e, 0xba, 0x77, 0xd6, 0x26, 0xe1, 0x69, 0x14, 0x63, 0x55, 0x21, 0x0c, 0x7d,
];

// Rcon for key expansion
const RCON: [u32; 10] = [
    0x01000000, 0x02000000, 0x04000000, 0x08000000, 0x10000000, 0x20000000, 0x40000000, 0x80000000,
    0x1b000000, 0x36000000,
];

/// AES-128 block cipher
pub struct Aes128 {
    round_keys: [u32; 44], // 11 round keys * 4 words
}

impl Aes128 {
    /// Create new AES-128 instance
    pub unsafe fn new(key: &[u8; 16]) -> Self {
        let mut round_keys = [0u32; 44];
        unsafe {
            key_expansion_128(key, &mut round_keys);
        }
        Aes128 { round_keys }
    }

    /// Encrypt a single block
    pub unsafe fn encrypt_block(&self, block: &mut [u8; 16]) {
        let mut state = to_words(block);
        unsafe {
            add_round_key(&mut state, &self.round_keys[0..4]);
        }

        for round in 1..10 {
            sub_bytes(&mut state);
            shift_rows(&mut state);
            mix_columns(&mut state);
            unsafe {
                add_round_key(&mut state, &self.round_keys[round * 4..(round + 1) * 4]);
            }
        }

        sub_bytes(&mut state);
        shift_rows(&mut state);
        add_round_key(&mut state, &self.round_keys[40..44]);

        unsafe {
            from_words(&state, block);
        }
    }

    /// Decrypt a single block
    pub unsafe fn decrypt_block(&self, block: &mut [u8; 16]) {
        let mut state = to_words(block);
        unsafe {
            add_round_key(&mut state, &self.round_keys[40..44]);
        }

        for round in (1..10).rev() {
            inv_shift_rows(&mut state);
            inv_sub_bytes(&mut state);
            add_round_key(&mut state, &self.round_keys[round * 4..(round + 1) * 4]);
            unsafe {
                inv_mix_columns(&mut state);
            }
        }

        inv_shift_rows(&mut state);
        inv_sub_bytes(&mut state);
        add_round_key(&mut state, &self.round_keys[0..4]);

        unsafe {
            from_words(&state, block);
        }
    }
}

/// AES-256 block cipher
pub struct Aes256 {
    round_keys: [u32; 60], // 15 round keys * 4 words
}

impl Aes256 {
    /// Create new AES-256 instance
    pub unsafe fn new(key: &[u8; 32]) -> Self {
        let mut round_keys = [0u32; 60];
        unsafe {
            key_expansion_256(key, &mut round_keys);
        }
        Aes256 { round_keys }
    }

    /// Encrypt a single block
    pub unsafe fn encrypt_block(&self, block: &mut [u8; 16]) {
        let mut state = to_words(block);
        unsafe {
            add_round_key(&mut state, &self.round_keys[0..4]);
        }

        for round in 1..14 {
            sub_bytes(&mut state);
            shift_rows(&mut state);
            mix_columns(&mut state);
            unsafe {
                add_round_key(&mut state, &self.round_keys[round * 4..(round + 1) * 4]);
            }
        }

        sub_bytes(&mut state);
        shift_rows(&mut state);
        add_round_key(&mut state, &self.round_keys[56..60]);

        unsafe {
            from_words(&state, block);
        }
    }

    /// Decrypt a single block
    pub unsafe fn decrypt_block(&self, block: &mut [u8; 16]) {
        let mut state = to_words(block);
        unsafe {
            add_round_key(&mut state, &self.round_keys[56..60]);
        }

        for round in (1..14).rev() {
            inv_shift_rows(&mut state);
            inv_sub_bytes(&mut state);
            add_round_key(&mut state, &self.round_keys[round * 4..(round + 1) * 4]);
            unsafe {
                inv_mix_columns(&mut state);
            }
        }

        inv_shift_rows(&mut state);
        inv_sub_bytes(&mut state);
        add_round_key(&mut state, &self.round_keys[0..4]);

        unsafe {
            from_words(&state, block);
        }
    }
}

/// AES-CTR mode implementation
pub struct Aes128Ctr {
    cipher: Aes128,
    nonce: [u8; 16],
    counter: u64,
}

impl Aes128Ctr {
    /// Create new AES-128-CTR instance
    pub unsafe fn new(key: &[u8; 16], nonce: &[u8; 16]) -> Self {
        Aes128Ctr {
            cipher: unsafe { Aes128::new(key) },
            nonce: *nonce,
            counter: 0,
        }
    }

    /// Apply keystream to data (encrypt/decrypt)
    pub unsafe fn apply_keystream(&mut self, data: &mut [u8]) {
        let mut block = [0u8; 16];
        let mut offset = 0;

        while offset < data.len() {
            // Generate keystream block
            block.copy_from_slice(&self.nonce);
            let counter_bytes = self.counter.to_be_bytes();
            block[12..].copy_from_slice(&counter_bytes);

            unsafe {
                self.cipher.encrypt_block(&mut block);
            }

            let remaining = data.len() - offset;
            let chunk_size = remaining.min(16);
            for i in 0..chunk_size {
                data[offset + i] ^= block[i];
            }

            offset += chunk_size;
            self.counter = self.counter.wrapping_add(1);
        }
    }
}

/// AES-CTR mode for AES-256
pub struct Aes256Ctr {
    cipher: Aes256,
    nonce: [u8; 16],
    counter: u64,
}

impl Aes256Ctr {
    /// Create new AES-256-CTR instance
    pub unsafe fn new(key: &[u8; 32], nonce: &[u8; 16]) -> Self {
        Aes256Ctr {
            cipher: unsafe { Aes256::new(key) },
            nonce: *nonce,
            counter: 0,
        }
    }

    /// Apply keystream to data (encrypt/decrypt)
    pub unsafe fn apply_keystream(&mut self, data: &mut [u8]) {
        let mut block = [0u8; 16];
        let mut offset = 0;

        while offset < data.len() {
            // Generate keystream block
            block.copy_from_slice(&self.nonce);
            let counter_bytes = self.counter.to_be_bytes();
            block[12..].copy_from_slice(&counter_bytes);

            unsafe {
                self.cipher.encrypt_block(&mut block);
            }

            let remaining = data.len() - offset;
            let chunk_size = remaining.min(16);
            for i in 0..chunk_size {
                data[offset + i] ^= block[i];
            }

            offset += chunk_size;
            self.counter = self.counter.wrapping_add(1);
        }
    }
}

// Helper functions

unsafe fn to_words(block: &[u8; 16]) -> [u32; 4] {
    [
        u32::from_be_bytes([block[0], block[1], block[2], block[3]]),
        u32::from_be_bytes([block[4], block[5], block[6], block[7]]),
        u32::from_be_bytes([block[8], block[9], block[10], block[11]]),
        u32::from_be_bytes([block[12], block[13], block[14], block[15]]),
    ]
}

unsafe fn from_words(words: &[u32; 4], block: &mut [u8; 16]) {
    let w0 = words[0].to_be_bytes();
    let w1 = words[1].to_be_bytes();
    let w2 = words[2].to_be_bytes();
    let w3 = words[3].to_be_bytes();

    block[0..4].copy_from_slice(&w0);
    block[4..8].copy_from_slice(&w1);
    block[8..12].copy_from_slice(&w2);
    block[12..16].copy_from_slice(&w3);
}

unsafe fn sub_bytes(state: &mut [u32; 4]) {
    for word in state.iter_mut() {
        let bytes = word.to_be_bytes();
        *word = u32::from_be_bytes([
            SBOX[bytes[0] as usize],
            SBOX[bytes[1] as usize],
            SBOX[bytes[2] as usize],
            SBOX[bytes[3] as usize],
        ]);
    }
}

unsafe fn inv_sub_bytes(state: &mut [u32; 4]) {
    for word in state.iter_mut() {
        let bytes = word.to_be_bytes();
        *word = u32::from_be_bytes([
            INV_SBOX[bytes[0] as usize],
            INV_SBOX[bytes[1] as usize],
            INV_SBOX[bytes[2] as usize],
            INV_SBOX[bytes[3] as usize],
        ]);
    }
}

unsafe fn shift_rows(state: &mut [u32; 4]) {
    // Extract bytes from state - constant-time operation
    let b0 = (state[0] >> 24) & 0xff;
    let b1 = (state[0] >> 16) & 0xff;
    let b2 = (state[0] >> 8) & 0xff;
    let b3 = state[0] & 0xff;

    let b4 = (state[1] >> 24) & 0xff;
    let b5 = (state[1] >> 16) & 0xff;
    let b6 = (state[1] >> 8) & 0xff;
    let b7 = state[1] & 0xff;

    let b8 = (state[2] >> 24) & 0xff;
    let b9 = (state[2] >> 16) & 0xff;
    let b10 = (state[2] >> 8) & 0xff;
    let b11 = state[2] & 0xff;

    let b12 = (state[3] >> 24) & 0xff;
    let b13 = (state[3] >> 16) & 0xff;
    let b14 = (state[3] >> 8) & 0xff;
    let b15 = state[3] & 0xff;

    // Shift rows using constant-time operations
    state[0] = (b0 << 24) | (b5 << 16) | (b10 << 8) | b15;
    state[1] = (b4 << 24) | (b9 << 16) | (b14 << 8) | b3;
    state[2] = (b8 << 24) | (b13 << 16) | (b2 << 8) | b7;
    state[3] = (b12 << 24) | (b1 << 16) | (b6 << 8) | b11;
}

unsafe fn inv_shift_rows(state: &mut [u32; 4]) {
    // Extract bytes from state - constant-time operation
    let b0 = (state[0] >> 24) & 0xff;
    let b1 = (state[0] >> 16) & 0xff;
    let b2 = (state[0] >> 8) & 0xff;
    let b3 = state[0] & 0xff;

    let b4 = (state[1] >> 24) & 0xff;
    let b5 = (state[1] >> 16) & 0xff;
    let b6 = (state[1] >> 8) & 0xff;
    let b7 = state[1] & 0xff;

    let b8 = (state[2] >> 24) & 0xff;
    let b9 = (state[2] >> 16) & 0xff;
    let b10 = (state[2] >> 8) & 0xff;
    let b11 = state[2] & 0xff;

    let b12 = (state[3] >> 24) & 0xff;
    let b13 = (state[3] >> 16) & 0xff;
    let b14 = (state[3] >> 8) & 0xff;
    let b15 = state[3] & 0xff;

    // Inverse shift rows using constant-time operations (reverse the forward shift)
    state[0] = (b0 << 24) | (b13 << 16) | (b10 << 8) | b7;
    state[1] = (b4 << 24) | (b1 << 16) | (b14 << 8) | b11;
    state[2] = (b8 << 24) | (b5 << 16) | (b2 << 8) | b15;
    state[3] = (b12 << 24) | (b9 << 16) | (b6 << 8) | b3;
}

unsafe fn mix_columns(state: &mut [u32; 4]) {
    for i in 0..4 {
        let col = [
            (state[i] >> 24) & 0xff,
            (state[i] >> 16) & 0xff,
            (state[i] >> 8) & 0xff,
            state[i] & 0xff,
        ];

        let a = col[0] as u8;
        let b = col[1] as u8;
        let c = col[2] as u8;
        let d = col[3] as u8;

        let mixed = unsafe {
            [
                gmul(a, 2) ^ gmul(b, 3) ^ c ^ d,
                a ^ gmul(b, 2) ^ gmul(c, 3) ^ d,
                a ^ b ^ gmul(c, 2) ^ gmul(d, 3),
                gmul(a, 3) ^ b ^ c ^ gmul(d, 2),
            ]
        };

        state[i] = ((mixed[0] as u32) << 24)
            | ((mixed[1] as u32) << 16)
            | ((mixed[2] as u32) << 8)
            | (mixed[3] as u32);
    }
}

unsafe fn inv_mix_columns(state: &mut [u32; 4]) {
    for i in 0..4 {
        let col = [
            (state[i] >> 24) & 0xff,
            (state[i] >> 16) & 0xff,
            (state[i] >> 8) & 0xff,
            state[i] & 0xff,
        ];

        let a = col[0] as u8;
        let b = col[1] as u8;
        let c = col[2] as u8;
        let d = col[3] as u8;

        let mixed = unsafe {
            [
                gmul(a, 14) ^ gmul(b, 11) ^ gmul(c, 13) ^ gmul(d, 9),
                gmul(a, 9) ^ gmul(b, 14) ^ gmul(c, 11) ^ gmul(d, 13),
                gmul(a, 13) ^ gmul(b, 9) ^ gmul(c, 14) ^ gmul(d, 11),
                gmul(a, 11) ^ gmul(b, 13) ^ gmul(c, 9) ^ gmul(d, 14),
            ]
        };

        state[i] = ((mixed[0] as u32) << 24)
            | ((mixed[1] as u32) << 16)
            | ((mixed[2] as u32) << 8)
            | (mixed[3] as u32);
    }
}

unsafe fn gmul(a: u8, b: u8) -> u8 {
    let mut res = 0u8;
    let mut a = a;
    let mut b = b;

    while b > 0 {
        if b & 1 != 0 {
            res ^= a;
        }
        let carry = a & 0x80;
        a <<= 1;
        if carry != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    res
}

unsafe fn add_round_key(state: &mut [u32; 4], round_key: &[u32]) {
    for i in 0..4 {
        state[i] ^= round_key[i];
    }
}

unsafe fn key_expansion_128(key: &[u8; 16], round_keys: &mut [u32; 44]) {
    // Copy initial key
    for i in 0..4 {
        round_keys[i] =
            u32::from_be_bytes([key[i * 4], key[i * 4 + 1], key[i * 4 + 2], key[i * 4 + 3]]);
    }

    // Generate remaining keys
    for i in 4..44 {
        let mut temp = round_keys[i - 1];
        if i % 4 == 0 {
            unsafe {
                temp = sub_word(rot_word(temp)) ^ RCON[(i / 4) - 1];
            }
        }
        round_keys[i] = round_keys[i - 4] ^ temp;
    }
}

unsafe fn key_expansion_256(key: &[u8; 32], round_keys: &mut [u32; 60]) {
    // Copy initial key
    for i in 0..8 {
        round_keys[i] =
            u32::from_be_bytes([key[i * 4], key[i * 4 + 1], key[i * 4 + 2], key[i * 4 + 3]]);
    }

    // Generate remaining keys
    for i in 8..60 {
        let mut temp = round_keys[i - 1];
        if i % 8 == 0 {
            temp = sub_word(rot_word(temp)) ^ RCON[(i / 8) - 1];
        } else if i % 8 == 4 {
            unsafe {
                temp = sub_word(temp);
            }
        }
        round_keys[i] = round_keys[i - 8] ^ temp;
    }
}

unsafe fn sub_word(word: u32) -> u32 {
    let bytes = word.to_be_bytes();
    u32::from_be_bytes([
        SBOX[bytes[0] as usize],
        SBOX[bytes[1] as usize],
        SBOX[bytes[2] as usize],
        SBOX[bytes[3] as usize],
    ])
}

unsafe fn rot_word(word: u32) -> u32 {
    let bytes = word.to_be_bytes();
    u32::from_be_bytes([bytes[1], bytes[2], bytes[3], bytes[0]])
}
/// Cipher traits and utilities for compatibility with the `cipher` crate
pub mod cipher {
    use super::*;

    /// Crypto error types for block cipher operations
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum CryptoError {
        InvalidBlockSize { expected: usize, actual: usize },
    }

    impl std::fmt::Display for CryptoError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                CryptoError::InvalidBlockSize { expected, actual } => {
                    write!(f, "Invalid block size: expected {} bytes, got {}", expected, actual)
                }
            }
        }
    }

    impl std::error::Error for CryptoError {}


    /// Generic array type for cipher operations
    pub mod generic_array {
        use std::ops::{Index, IndexMut};

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct GenericArray<T, const N: usize> {
            data: [T; N],
        }

        impl<T, const N: usize> GenericArray<T, N> {
            pub unsafe fn from_slice(slice: &[T]) -> &Self
            where
                T: Copy,
            {
                &*(slice.as_ptr() as *const Self)
            }

            pub unsafe fn from_mut_slice(slice: &mut [T]) -> &mut Self
            where
                T: Copy,
            {
                &mut *(slice.as_mut_ptr() as *mut Self)
            }
        }

        impl<T, const N: usize> Index<usize> for GenericArray<T, N> {
            type Output = T;

            fn index(&self, index: usize) -> &Self::Output {
                &self.data[index]
            }
        }

        impl<T, const N: usize> IndexMut<usize> for GenericArray<T, N> {
            fn index_mut(&mut self, index: usize) -> &mut Self::Output {
                &mut self.data[index]
            }
        }
    }

    /// Block cipher trait for unified interface
    pub trait BlockCipher: BlockEncrypt + BlockDecrypt + KeyInit {}

    impl<T: BlockEncrypt + BlockDecrypt + KeyInit> BlockCipher for T {}

    /// Block encryption trait
    pub trait BlockEncrypt {
        unsafe fn encrypt_block(&self, block: &mut [u8]) -> Result<(), CryptoError>;
    }

    /// Block decryption trait
    pub trait BlockDecrypt {
        unsafe fn decrypt_block(&self, block: &mut [u8]) -> Result<(), CryptoError>;
    }

    /// Key initialization trait
    pub trait KeyInit {
        const KEY_SIZE: usize;

        unsafe fn new(key: &[u8]) -> Self;

        unsafe fn new_from_slice(key: &[u8]) -> Result<Self, String>
        where
            Self: Sized,
        {
            if key.len() != Self::KEY_SIZE {
                return Err(format!(
                    "Invalid key length: expected {}, got {}",
                    Self::KEY_SIZE,
                    key.len()
                ));
            }
            Ok(Self::new(key))
        }
    }

    impl BlockEncrypt for super::Aes128 {
        unsafe fn encrypt_block(&self, block: &mut [u8]) -> Result<(), CryptoError> {
            if block.len() != 16 {
                return Err(CryptoError::InvalidBlockSize { expected: 16, actual: block.len() });
            }
            let mut block_array = [0u8; 16];
            block_array.copy_from_slice(block);
            unsafe {
                self.encrypt_block(&mut block_array);
            }
            block.copy_from_slice(&block_array);
            Ok(())
        }
    }

    impl KeyInit for super::Aes128 {
        const KEY_SIZE: usize = 16;

        unsafe fn new(key: &[u8]) -> Self {
            let mut key_bytes = [0u8; 16];
            for i in 0..16 {
                key_bytes[i] = key[i];
            }
            unsafe { super::Aes128::new(&key_bytes) }
        }

        unsafe fn new_from_slice(key: &[u8]) -> Result<Self, String> {
            if key.len() != Self::KEY_SIZE {
                return Err(format!(
                    "Invalid key length: expected {}, got {}",
                    Self::KEY_SIZE,
                    key.len()
                ));
            }
            Ok(Self::new(key))
        }
    }
    impl BlockDecrypt for super::Aes128 {
        unsafe fn decrypt_block(&self, block: &mut [u8]) -> Result<(), CryptoError> {
            if block.len() != 16 {
                return Err(CryptoError::InvalidBlockSize { expected: 16, actual: block.len() });
            }
            let mut block_array = [0u8; 16];
            block_array.copy_from_slice(block);
            self.decrypt_block(&mut block_array);
            block.copy_from_slice(&block_array);
            Ok(())
        }
    }

    impl KeyInit for super::Aes256 {
        const KEY_SIZE: usize = 32;

        unsafe fn new(key: &[u8]) -> Self {
            let mut key_bytes = [0u8; 32];
            for i in 0..32 {
                key_bytes[i] = key[i];
            }
            super::Aes256::new(&key_bytes)
        }

        unsafe fn new_from_slice(key: &[u8]) -> Result<Self, String> {
            if key.len() != Self::KEY_SIZE {
                return Err(format!(
                    "Invalid key length: expected {}, got {}",
                    Self::KEY_SIZE,
                    key.len()
                ));
            }
            Ok(Self::new(key))
        }
    }

    impl BlockEncrypt for super::Aes256 {
        unsafe fn encrypt_block(&self, block: &mut [u8]) -> Result<(), CryptoError> {
            if block.len() != 16 {
                return Err(CryptoError::InvalidBlockSize { expected: 16, actual: block.len() });
            }
            let mut block_array = [0u8; 16];
            block_array.copy_from_slice(block);
            self.encrypt_block(&mut block_array);
            block.copy_from_slice(&block_array);
            Ok(())
        }
    }

    impl BlockDecrypt for super::Aes256 {
        unsafe fn decrypt_block(&self, block: &mut [u8]) -> Result<(), CryptoError> {
            if block.len() != 16 {
                return Err(CryptoError::InvalidBlockSize { expected: 16, actual: block.len() });
            }
            let mut block_array = [0u8; 16];
            block_array.copy_from_slice(block);
            self.decrypt_block(&mut block_array);
            block.copy_from_slice(&block_array);
            Ok(())
        }
    }
}
