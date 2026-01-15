//! Custom UUID implementation (zero external dependencies)
//! Provides UUID v4 generation for OXIDE browser

use std::fmt;
use std::string::ToString;

/// UUID version variant
#[derive(Debug, Clone, PartialEq)]
pub enum UuidVariant {
    RFC4122,
    Microsoft,
    Future,
}

/// UUID version
#[derive(Debug, Clone, PartialEq)]
pub enum UuidVersion {
    V1, // Time-based
    V3, // MD5 hash
    V4, // Random (most common)
    V5, // SHA-1 hash
}

/// UUID structure
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Uuid([u8; 16]);

impl Uuid {
    /// Creates a new UUID v4 (randomly generated)
    pub fn new_v4() -> Self {
        let mut bytes = [0u8; 16];
        // Generate random bytes using OS randomness
        getrandom::getrandom(&mut bytes).expect("failed to generate random bytes");

        // Set version bits (4) and variant bits (2, 3)
        bytes[6] = (bytes[6] & 0x0f) | 0x40; // Version 4
        bytes[8] = (bytes[8] & 0x3f) | 0x80; // Variant RFC4122

        Uuid(bytes)
    }

    /// Returns the UUID as a byte array
    pub fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }

    /// Returns the UUID as a hex string (hyphenated format)
    pub fn to_hyphenated_string(&self) -> String {
        format!(
            "{:08x}-{:04x}-{:04x}-{:04x}-{:12x}",
            u32::from_be_bytes([self.0[0], self.0[1], self.0[2], self.0[3]]),
            u16::from_be_bytes([self.0[4], self.0[5]]),
            u16::from_be_bytes([self.0[6], self.0[7]]),
            u16::from_be_bytes([self.0[8], self.0[9]]),
            u64::from_be_bytes([
                self.0[10], self.0[11], self.0[12], self.0[13], self.0[14], self.0[15]
            ])
        )
    }

    /// Returns the version of this UUID
    pub fn get_version(&self) -> Option<UuidVersion> {
        let version = (self.0[6] & 0xf0) >> 4;
        match version {
            1 => Some(UuidVersion::V1),
            3 => Some(UuidVersion::V3),
            4 => Some(UuidVersion::V4),
            5 => Some(UuidVersion::V5),
            _ => None,
        }
    }

    /// Returns the variant of this UUID
    pub fn get_variant(&self) -> Option<UuidVariant> {
        let variant = self.0[8] >> 4;
        match variant {
            0..=1 => Some(UuidVariant::Microsoft),
            2 => Some(UuidVariant::RFC4122),
            _ => Some(UuidVariant::Future),
        }
    }

    /// Creates a UUID from a byte array
    pub fn from_bytes(bytes: &[u8; 16]) -> Self {
        Uuid(*bytes)
    }

    /// Creates a UUID from a hyphenated string
    pub fn from_hyphenated_str(s: &str) -> Result<Self, ParseError> {
        let hex = s.replace('-', "");
        if hex.len() != 32 {
            return Err(ParseError);
        }

        let mut bytes = [0u8; 16];
        for i in 0..16 {
            bytes[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|_| ParseError)?;
        }

        Ok(Uuid(bytes))
    }

    /// Creates a nil UUID (all zeros)
    pub fn nil() -> Self {
        Uuid([0u8; 16])
    }
}

impl Default for Uuid {
    fn default() -> Self {
        Uuid::nil()
    }
}

impl fmt::Debug for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.to_hyphenated_string())
    }
}

impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.to_hyphenated_string())
    }
}

impl ToString for Uuid {
    fn to_string(&self) -> String {
        self.to_hyphenated_string()
    }
}

impl PartialEq<Uuid> for Uuid {
    fn eq(&self, other: &Uuid) -> bool {
        self.0 == other.0
    }
}

/// Parse error for UUID parsing
#[derive(Debug)]
pub struct ParseError;

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "invalid UUID string")
    }
}

impl std::error::Error for ParseError {}

/// Simple getrandom implementation using std::collections::hash_map::RandomState
mod getrandom {
    pub fn getrandom(dest: &mut [u8]) -> Result<(), getrandom::Error> {
        // Use std's random state for entropy
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};

        let state = RandomState::new();
        let mut hasher = state.build_hasher();

        // Mix in current time and address for additional entropy
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let addr = &dest as *const [u8] as usize;

        hasher.write_u128(now as u128);
        hasher.write_usize(addr);

        let hash = hasher.finish();

        // Use hash to seed simple LCG for random bytes
        let mut seed = hash;
        for byte in dest.iter_mut() {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *byte = (seed >> 24) as u8;
        }

        Ok(())
    }

    #[derive(Debug)]
    pub struct Error;
}
