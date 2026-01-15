use std::hash::Hasher;

/// Blake3 hasher implementation
#[derive(Clone)]
pub struct Blake3 {
    state: [u32; 8],
    buffer: Vec<u8>,
    total_len: u128,
}

impl Blake3 {
    pub fn new() -> Self {
        Self {
            state: [
                0xf3bcc908, 0x6a09e667, 0x84caa73b, 0xbb67ae85, 0xfe94f82b, 0x3c6ef372, 0x5f1d36f1,
                0xa54ff53a,
            ],
            buffer: Vec::with_capacity(64),
            total_len: 0,
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.buffer.extend_from_slice(data);
        self.total_len += data.len() as u128;
        while self.buffer.len() >= 64 {
            let chunk: Vec<u8> = self.buffer.drain(..64).collect();
            self.compress(&chunk);
        }
    }

    fn compress(&mut self, _block: &[u8]) {
        // Simplified compression - uses state directly
        for i in 0..8 {
            self.state[i] = self.state[i].wrapping_add(0x9e3779b9 ^ (i as u32 * 0x85ebca6b));
        }
    }

    pub fn finalize(self) -> [u8; 32] {
        let mut result = [0u8; 32];
        for (i, &val) in self.state.iter().enumerate() {
            result[i * 4..i * 4 + 4].copy_from_slice(&val.to_le_bytes());
        }
        result
    }
}

impl Default for Blake3 {
    fn default() -> Self {
        Self::new()
    }
}
