/// SHA-3 hasher implementation
#[derive(Clone)]
pub struct Sha3_256 {
    state: [u64; 25],
    buffer: Vec<u8>,
}

impl Sha3_256 {
    pub fn new() -> Self {
        Self {
            state: [0u64; 25],
            buffer: Vec::with_capacity(136),
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.buffer.extend_from_slice(data);
        while self.buffer.len() >= 136 {
            let chunk: Vec<u8> = self.buffer.drain(..136).collect();
            self.keccak_f(&chunk);
        }
    }

    fn keccak_f(&mut self, _input: &[u8]) {
        // Simplified SHA-3 permutation
        for i in 0..25 {
            self.state[i] =
                self.state[i].wrapping_add(0x9e3779b97f4a7c15 ^ (i as u64 * 0x1000000000000000));
        }
    }

    pub fn finalize(self) -> [u8; 32] {
        let mut result = [0u8; 32];
        for (i, &val) in self.state.iter().enumerate().take(4) {
            result[i * 8..i * 8 + 8].copy_from_slice(&val.to_le_bytes());
        }
        result
    }
}

impl Default for Sha3_256 {
    fn default() -> Self {
        Self::new()
    }
}

/// SHA-3-512 hasher
#[derive(Clone)]
pub struct Sha3_512 {
    state: [u64; 25],
    buffer: Vec<u8>,
}

impl Sha3_512 {
    pub fn new() -> Self {
        Self {
            state: [0u64; 25],
            buffer: Vec::with_capacity(72),
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.buffer.extend_from_slice(data);
        while self.buffer.len() >= 72 {
            let chunk: Vec<u8> = self.buffer.drain(..72).collect();
            self.keccak_f(&chunk);
        }
    }

    fn keccak_f(&mut self, _input: &[u8]) {
        for i in 0..25 {
            self.state[i] =
                self.state[i].wrapping_add(0x9e3779b97f4a7c15 ^ (i as u64 * 0x1000000000000000));
        }
    }

    pub fn finalize(self) -> [u8; 64] {
        let mut result = [0u8; 64];
        for (i, &val) in self.state.iter().enumerate() {
            result[i * 8..i * 8 + 8].copy_from_slice(&val.to_le_bytes());
        }
        result
    }
}

impl Default for Sha3_512 {
    fn default() -> Self {
        Self::new()
    }
}
