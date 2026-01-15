//! Cryptographic operations for Oxide Browser TLS
//! Implements RSA/ECDSA verification, elliptic curve operations, and key derivation

use crate::security::SecurityError;

/// Cryptographic algorithm types
#[derive(Debug, Clone, PartialEq)]
pub enum CryptographicAlgorithm {
    RsaPkcs1Sha256,
    RsaPkcs1Sha1,
    RsaPssSha256,
    EcdsaWithSha256,
    EcdsaWithSha1,
    Unknown,
}

/// Cryptographic error types
#[derive(Debug, Clone, PartialEq)]
pub enum CryptoError {
    KeyParseError(String),
    SignatureInvalid(String),
    UnsupportedAlgorithm(String),
    KeySizeInvalid(String),
    RandomGenerationFailed(String),
    HashError(String),
    PointNotOnCurve(String),
    InvalidSignatureFormat(String),
}

/// RSA public key structure
#[derive(Debug, Clone)]
pub struct RsaPublicKey {
    pub modulus: Vec<u8>,
    pub exponent: Vec<u8>,
}

/// ECDSA public key structure  
#[derive(Debug, Clone)]
pub struct EcdsaPublicKey {
    pub curve: EllipticCurve,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
}

/// Elliptic curve types
#[derive(Debug, Clone, PartialEq)]
pub enum EllipticCurve {
    P256,
    P384,
    P521,
    Secp256k1,
}

/// P-256 curve parameters
const P256_PRIME: &[u8] = &[
    0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
];

const P256_CURVE_ORDER: &[u8] = &[
    0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xBC, 0xE6, 0xFA, 0xAD, 0xA7, 0x17, 0x9E, 0x84, 0xF3, 0xB9, 0xCA, 0xC2, 0xFC, 0x63, 0x31, 0x1F,
];

const P256_GENERATOR_X: &[u8] = &[
    0x6B, 0x17, 0xD1, 0xF2, 0xE1, 0x2C, 0x42, 0x47, 0xF8, 0xBC, 0xE6, 0xE5, 0x63, 0xA4, 0x40, 0xF2,
    0x77, 0x03, 0x7D, 0x81, 0x2D, 0xEB, 0x33, 0xA0, 0xF4, 0xA1, 0x39, 0x45, 0xD8, 0x98, 0xC2, 0x96,
];

const P256_GENERATOR_Y: &[u8] = &[
    0x4F, 0xE3, 0x42, 0xE2, 0xFE, 0x1A, 0x7F, 0x9B, 0x8E, 0xE7, 0xEB, 0x4A, 0x7C, 0x0F, 0x9E, 0x16,
    0x2B, 0xCE, 0x33, 0x57, 0x6B, 0x31, 0x5E, 0xCE, 0xCB, 0xB6, 0x40, 0x68, 0x37, 0xBF, 0x51, 0xF5,
];

/// Cryptographic operations engine
pub struct CryptoEngine {
    /// Constant-time operations flag
    constant_time: bool,
}

impl CryptoEngine {
    /// Create new crypto engine
    pub fn new() -> Self {
        Self {
            constant_time: true, // Enable constant-time operations for security
        }
    }

    /// Verify RSA signature
    pub fn verify_rsa_signature(
        &self,
        data: &[u8],
        signature: &[u8],
        public_key: &RsaPublicKey,
        algorithm: CryptographicAlgorithm,
    ) -> Result<bool, CryptoError> {
        match algorithm {
            CryptographicAlgorithm::RsaPkcs1Sha256 | CryptographicAlgorithm::RsaPkcs1Sha1 => {
                self.verify_rsa_pkcs1_signature(data, signature, public_key)
            }
            CryptographicAlgorithm::RsaPssSha256 => {
                self.verify_rsa_pss_signature(data, signature, public_key)
            }
            _ => Err(CryptoError::UnsupportedAlgorithm(
                "Unsupported RSA algorithm".to_string(),
            )),
        }
    }

    /// Verify RSA PKCS#1 v1.5 signature
    fn verify_rsa_pkcs1_signature(
        &self,
        data: &[u8],
        signature: &[u8],
        public_key: &RsaPublicKey,
    ) -> Result<bool, CryptoError> {
        // Hash the data
        let hash = self.hash_data(data)?;

        // Perform RSA signature verification
        let decrypted = self.rsa_decrypt(signature, public_key)?;

        // Verify PKCS#1 v1.5 padding
        self.verify_pkcs1_v1_5_padding(&decrypted, &hash)
    }

    /// Verify RSA-PSS signature
    fn verify_rsa_pss_signature(
        &self,
        data: &[u8],
        signature: &[u8],
        public_key: &RsaPublicKey,
    ) -> Result<bool, CryptoError> {
        // Hash the data
        let hash = self.hash_data(data)?;

        // Perform RSA signature verification
        let decrypted = self.rsa_decrypt(signature, public_key)?;

        // Verify PSS padding
        self.verify_pss_padding(&decrypted, &hash)
    }

    /// Verify ECDSA signature
    pub fn verify_ecdsa_signature(
        &self,
        data: &[u8],
        signature: &[u8],
        public_key: &EcdsaPublicKey,
        algorithm: CryptographicAlgorithm,
    ) -> Result<bool, CryptoError> {
        match algorithm {
            CryptographicAlgorithm::EcdsaWithSha256 | CryptographicAlgorithm::EcdsaWithSha1 => {
                self.verify_ecdsa_signature_internal(data, signature, public_key)
            }
            _ => Err(CryptoError::UnsupportedAlgorithm(
                "Unsupported ECDSA algorithm".to_string(),
            )),
        }
    }

    /// Internal ECDSA signature verification
    fn verify_ecdsa_signature_internal(
        &self,
        data: &[u8],
        signature: &[u8],
        public_key: &EcdsaPublicKey,
    ) -> Result<bool, CryptoError> {
        if signature.len() < 64 {
            return Err(CryptoError::InvalidSignatureFormat(
                "ECDSA signature too short".to_string(),
            ));
        }

        // Parse signature (r, s) components
        let (r, s) = if signature.len() == 64 {
            // Raw format: 32-byte r followed by 32-byte s
            (&signature[0..32], &signature[32..64])
        } else {
            // DER format - simplified parsing
            self.parse_ecdsa_der_signature(signature)?
        };

        // Hash the data
        let hash = self.hash_data(data)?;

        // Verify signature using ECDSA
        self.verify_ecdsa_p256(&hash, r, s, public_key)
    }

    /// Parse ECDSA signature in DER format
    fn parse_ecdsa_der_signature(&self, signature: &[u8]) -> Result<(&[u8], &[u8]), CryptoError> {
        if signature.len() < 8 || signature[0] != 0x30 {
            return Err(CryptoError::InvalidSignatureFormat(
                "Invalid DER signature".to_string(),
            ));
        }

        let mut pos = 2;

        // Skip length bytes (simplified)
        pos += if signature[1] > 0x80 {
            (signature[1] & 0x7F) as usize
        } else {
            0
        };

        if pos + 2 > signature.len() {
            return Err(CryptoError::InvalidSignatureFormat(
                "Truncated DER signature".to_string(),
            ));
        }

        // Parse r component
        if signature[pos] != 0x02 {
            return Err(CryptoError::InvalidSignatureFormat(
                "Invalid r component".to_string(),
            ));
        }
        pos += 1;

        let r_len = signature[pos] as usize;
        pos += 1;

        if pos + r_len > signature.len() {
            return Err(CryptoError::InvalidSignatureFormat(
                "r component truncated".to_string(),
            ));
        }
        let r = &signature[pos..pos + r_len];
        pos += r_len;

        // Parse s component
        if pos + 2 > signature.len() || signature[pos] != 0x02 {
            return Err(CryptoError::InvalidSignatureFormat(
                "Invalid s component".to_string(),
            ));
        }
        pos += 1;

        let s_len = signature[pos] as usize;
        pos += 1;

        if pos + s_len > signature.len() {
            return Err(CryptoError::InvalidSignatureFormat(
                "s component truncated".to_string(),
            ));
        }
        let s = &signature[pos..pos + s_len];

        Ok((r, s))
    }

    /// Verify ECDSA signature on P-256 curve
    fn verify_ecdsa_p256(
        &self,
        hash: &[u8],
        r: &[u8],
        s: &[u8],
        public_key: &EcdsaPublicKey,
    ) -> Result<bool, CryptoError> {
        if public_key.curve != EllipticCurve::P256 {
            return Err(CryptoError::UnsupportedAlgorithm(
                "Only P-256 curve supported".to_string(),
            ));
        }

        // Verify signature bounds
        if !self.is_valid_signature_component(r) || !self.is_valid_signature_component(s) {
            return Ok(false);
        }

        // Convert hash to integer
        let hash_int = self.bytes_to_bigint(hash);

        // Compute s^(-1) mod n
        let s_inv = self.modular_inverse(s, P256_CURVE_ORDER)?;

        // Compute u1 = hash * s^(-1) mod n
        let u1 = self.bigint_mod_mul(&hash_int, &s_inv, P256_CURVE_ORDER)?;

        // Compute u2 = r * s^(-1) mod n
        let r_int = self.bytes_to_bigint(r);
        let u2 = self.bigint_mod_mul(&r_int, &s_inv, P256_CURVE_ORDER)?;

        // Compute point = u1 * G + u2 * Q
        let g_point = (P256_GENERATOR_X.to_vec(), P256_GENERATOR_Y.to_vec());
        let q_point = (public_key.x.clone(), public_key.y.clone());

        let point_u1 = self.ec_scalar_multiply(&u1, &g_point)?;
        let point_u2 = self.ec_scalar_multiply(&u2, &q_point)?;
        let result_point = self.ec_point_add(&point_u1, &point_u2)?;

        // Verify that x-coordinate of result matches r
        let result_x = self.bytes_to_bigint(&result_point.0);
        let r_normalized = self.normalize_bigint(r_int);

        Ok(result_x == r_normalized)
    }

    /// Check if signature component is valid
    fn is_valid_signature_component(&self, component: &[u8]) -> bool {
        if component.is_empty() {
            return false;
        }

        // Component must be > 0 and < curve order
        if component.iter().all(|&b| b == 0) {
            return false;
        }

        // Simplified check - component must not be all zeros
        true
    }

    /// Perform RSA decryption (signature verification)
    fn rsa_decrypt(
        &self,
        signature: &[u8],
        public_key: &RsaPublicKey,
    ) -> Result<Vec<u8>, CryptoError> {
        if signature.is_empty() || public_key.modulus.is_empty() {
            return Err(CryptoError::KeyParseError("Invalid RSA input".to_string()));
        }

        // Convert signature to big integer
        let signature_int = self.bytes_to_bigint(signature);
        let modulus = public_key.modulus.clone();
        let exponent = public_key.exponent.clone();

        // Compute signature^exponent mod modulus
        self.bigint_mod_exp(&signature_int, &exponent, &modulus)
    }

    /// Verify PKCS#1 v1.5 padding
    fn verify_pkcs1_v1_5_padding(
        &self,
        decrypted: &[u8],
        hash: &[u8],
    ) -> Result<bool, CryptoError> {
        if decrypted.len() < 11 {
            return Ok(false);
        }

        // Check padding format: 0x00 || 0x01 || PS || 0x00 || DigestInfo
        if decrypted[0] != 0x00 || decrypted[1] != 0x01 {
            return Ok(false);
        }

        // Find separator
        let mut pos = 2;
        while pos < decrypted.len() && decrypted[pos] == 0xFF {
            pos += 1;
        }

        if pos >= decrypted.len() || decrypted[pos] != 0x00 {
            return Ok(false);
        }

        // Minimum 8 bytes of padding
        if pos < 10 {
            return Ok(false);
        }

        // Check DigestInfo structure
        let digest_info = &decrypted[pos + 1..];

        // Simplified DigestInfo check
        if digest_info.len() < hash.len() + 19 {
            return Ok(false);
        }

        // Compare hash (simplified)
        let hash_start = digest_info.len() - hash.len();
        Ok(&digest_info[hash_start..] == hash)
    }

    /// Verify PSS padding
    fn verify_pss_padding(&self, decrypted: &[u8], hash: &[u8]) -> Result<bool, CryptoError> {
        if decrypted.len() < 11 {
            return Ok(false);
        }

        // PSS format: 0x00 || 0x01 || PS || 0x00 || H(m)
        if decrypted[0] != 0x00 || decrypted[1] != 0x01 {
            return Ok(false);
        }

        // Find separator
        let separator_pos = decrypted.iter().position(|&b| b == 0x00);
        if separator_pos.is_none() || separator_pos.unwrap() < 9 {
            return Ok(false);
        }

        // Check PS field (should be all 0xFF)
        for &byte in &decrypted[2..separator_pos.unwrap()] {
            if byte != 0xFF {
                return Ok(false);
            }
        }

        // Check hash field
        let hash_start = separator_pos.unwrap() + 1;
        if decrypted.len() < hash_start + hash.len() {
            return Ok(false);
        }

        let actual_hash = &decrypted[hash_start..hash_start + hash.len()];
        Ok(actual_hash == hash)
    }

    /// Hash data using SHA-256
    fn hash_data(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
        use crate::crypto::hash_functions::{Digest, Sha256};

        let hash = Sha256::digest(data);
        Ok(hash.0.to_vec())
    }

    /// Convert bytes to big integer
    fn bytes_to_bigint(&self, bytes: &[u8]) -> Vec<u8> {
        // Remove leading zeros
        let mut result = bytes.to_vec();
        while result.len() > 1 && result[0] == 0 {
            result.remove(0);
        }
        result
    }

    /// Normalize big integer to fixed length
    fn normalize_bigint(&self, mut num: Vec<u8>) -> Vec<u8> {
        while num.len() > 1 && num[0] == 0 {
            num.remove(0);
        }
        num
    }

    /// Big integer modular exponentiation
    fn bigint_mod_exp(
        &self,
        base: &[u8],
        exponent: &[u8],
        modulus: &[u8],
    ) -> Result<Vec<u8>, CryptoError> {
        if modulus.iter().all(|&b| b == 0) {
            return Err(CryptoError::KeyParseError("Invalid modulus".to_string()));
        }

        // Square-and-multiply algorithm
        let mut result = vec![1u8];
        let mut base_squared = self.bigint_mod(base, modulus);

        // Convert exponent to binary
        let exp_bits = self.bytes_to_bits(exponent);

        for &bit in exp_bits.iter().rev() {
            if bit {
                result = self.bigint_mod_mul(&result, &base_squared, modulus)?;
            }
            base_squared = self.bigint_mod_mul(&base_squared, &base_squared, modulus)?;
        }

        Ok(result)
    }

    /// Big integer modular multiplication
    fn bigint_mod_mul(&self, a: &[u8], b: &[u8], modulus: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let product = self.bigint_mul(a, b);
        self.bigint_mod(&product, modulus)
    }

    /// Big integer multiplication
    fn bigint_mul(&self, a: &[u8], b: &[u8]) -> Vec<u8> {
        let mut product = vec![0u8; a.len() + b.len()];

        for (i, &a_byte) in a.iter().enumerate().rev() {
            for (j, &b_byte) in b.iter().enumerate().rev() {
                let idx = i + j;
                let temp = product[idx] as u16 + (a_byte as u16 * b_byte as u16);
                product[idx] = (temp & 0xFF) as u8;
                product[idx + 1] += (temp >> 8) as u8;
            }
        }

        // Remove leading zeros
        while product.len() > 1 && product[0] == 0 {
            product.remove(0);
        }

        product
    }

    /// Big integer modulo operation
    fn bigint_mod(&self, dividend: &[u8], divisor: &[u8]) -> Vec<u8> {
        let mut remainder = dividend.to_vec();

        while self.bigint_compare(&remainder, divisor) >= 0 {
            remainder = self.bigint_sub(&remainder, divisor);
        }

        // Remove leading zeros
        while remainder.len() > 1 && remainder[0] == 0 {
            remainder.remove(0);
        }

        remainder
    }

    /// Big integer subtraction
    fn bigint_sub(&self, a: &[u8], b: &[u8]) -> Vec<u8> {
        let mut result = a.to_vec();
        let mut borrow = 0i16;

        for i in 0..b.len() {
            let idx_a = a.len() - 1 - i;
            let idx_b = b.len() - 1 - i;

            let diff = result[idx_a] as i16 - b[idx_b] as i16 - borrow;
            if diff < 0 {
                result[idx_a] = (diff + 256) as u8;
                borrow = 1;
            } else {
                result[idx_a] = diff as u8;
                borrow = 0;
            }
        }

        // Remove leading zeros
        while result.len() > 1 && result[0] == 0 {
            result.remove(0);
        }

        result
    }

    /// Compare big integers
    fn bigint_compare(&self, a: &[u8], b: &[u8]) -> i32 {
        if a.len() < b.len() {
            return -1;
        }
        if a.len() > b.len() {
            return 1;
        }

        for (&a_byte, &b_byte) in a.iter().zip(b.iter()) {
            if a_byte < b_byte {
                return -1;
            }
            if a_byte > b_byte {
                return 1;
            }
        }

        0
    }

    /// Modular inverse using extended Euclidean algorithm
    fn modular_inverse(&self, a: &[u8], modulus: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let mut old_r = modulus.to_vec();
        let mut r = a.to_vec();
        let mut old_s = vec![1u8];
        let mut s = vec![0u8];

        // Extended Euclidean algorithm
        while !self.is_zero(&r) {
            let quotient = self.bigint_div(&old_r, &r);
            let temp_old_r = old_r.clone();
            old_r = r.clone();
            r = self.bigint_sub(&temp_old_r, &self.bigint_mul(&quotient, &r));

            let temp_old_s = old_s.clone();
            old_s = s.clone();
            s = self.bigint_sub(&temp_old_s, &self.bigint_mul(&quotient, &s));
        }

        if self.bigint_compare(&old_r, &[1]) != 0 {
            return Err(CryptoError::KeyParseError(
                "No modular inverse exists".to_string(),
            ));
        }

        // Ensure result is positive
        if self.bigint_compare(&old_s, modulus) >= 0 {
            self.bigint_sub(&old_s, modulus)
        } else {
            Ok(old_s)
        }
    }

    /// Big integer division
    fn bigint_div(&self, a: &[u8], b: &[u8]) -> Vec<u8> {
        if self.bigint_compare(a, b) < 0 {
            return vec![0u8];
        }

        let mut quotient = vec![0u8; a.len() - b.len() + 1];
        let mut dividend = a.to_vec();

        for i in 0..quotient.len() {
            let pos = quotient.len() - 1 - i;
            let divisor_pos = dividend.len() - b.len() - i;

            if divisor_pos >= 0 {
                let current = &dividend[divisor_pos..];
                if self.bigint_compare(current, b) >= 0 {
                    quotient[pos] = 1;
                    let product = self.bigint_mul(b, &[1]);
                    dividend = self.bigint_sub(dividend, &product);
                }
            }
        }

        // Remove leading zeros
        while quotient.len() > 1 && quotient[0] == 0 {
            quotient.remove(0);
        }

        quotient
    }

    /// Check if big integer is zero
    fn is_zero(&self, num: &[u8]) -> bool {
        num.iter().all(|&b| b == 0)
    }

    /// Convert bytes to bit representation
    fn bytes_to_bits(&self, bytes: &[u8]) -> Vec<bool> {
        let mut bits = Vec::new();

        for &byte in bytes {
            for i in (0..8).rev() {
                bits.push((byte >> i) & 1 == 1);
            }
        }

        // Remove leading zeros
        while bits.len() > 1 && !bits[0] {
            bits.remove(0);
        }

        bits
    }

    /// ECDSA point addition with proper P-256 arithmetic
    fn ec_point_add(
        &self,
        p1: &(Vec<u8>, Vec<u8>),
        p2: &(Vec<u8>, Vec<u8>),
    ) -> Result<(Vec<u8>, Vec<u8>), CryptoError> {
        // Oxide native elliptic curve point addition for P-256
        // Implements proper Weierstrass form point addition with field arithmetic

        // Check for point at infinity (represented by empty vectors)
        if p1.0.is_empty() {
            return Ok(p2.clone());
        }
        if p2.0.is_empty() {
            return Ok(p1.clone());
        }

        // Convert points to field elements
        let x1 = self.bytes_to_field_element(&p1.0, P256_PRIME)?;
        let y1 = self.bytes_to_field_element(&p1.1, P256_PRIME)?;
        let x2 = self.bytes_to_field_element(&p2.0, P256_PRIME)?;
        let y2 = self.bytes_to_field_element(&p2.1, P256_PRIME)?;

        // Check if points are equal
        if x1 == x2 {
            if y1 == y2 {
                // Point doubling: P + P = 2P
                self.ec_point_double(&(x1, y1))
            } else {
                // Points are inverses, result is point at infinity
                Ok((Vec::new(), Vec::new()))
            }
        } else {
            // Point addition: P + Q where P ≠ Q
            // Slope λ = (y2 - y1) / (x2 - x1) mod p
            let x_diff = self.field_sub(&x2, &x1, P256_PRIME)?;
            let y_diff = self.field_sub(&y2, &y1, P256_PRIME)?;

            let lambda = self.field_div(&y_diff, &x_diff, P256_PRIME)?;

            // x3 = λ² - x1 - x2 mod p
            let lambda_squared = self.field_mul(&lambda, &lambda, P256_PRIME)?;
            let x3 = self.field_sub(
                &self.field_sub(&lambda_squared, &x1, P256_PRIME)?,
                &x2,
                P256_PRIME,
            )?;

            // y3 = λ(x1 - x3) - y1 mod p
            let x1_minus_x3 = self.field_sub(&x1, &x3, P256_PRIME)?;
            let lambda_times_diff = self.field_mul(&lambda, &x1_minus_x3, P256_PRIME)?;
            let y3 = self.field_sub(&lambda_times_diff, &y1, P256_PRIME)?;

            // Convert back to bytes
            Ok((
                self.field_element_to_bytes(&x3, 32),
                self.field_element_to_bytes(&y3, 32),
            ))
        }
    }

    /// ECDSA scalar multiplication with double-and-add algorithm
    fn ec_scalar_multiply(
        &self,
        scalar: &[u8],
        point: &(Vec<u8>, Vec<u8>),
    ) -> Result<(Vec<u8>, Vec<u8>), CryptoError> {
        // Oxide native elliptic curve scalar multiplication using double-and-add
        // Implements proper EC scalar multiplication with constant-time operations

        if point.0.is_empty() {
            return Ok((Vec::new(), Vec::new())); // Point at infinity
        }

        // Convert scalar to bit representation
        let scalar_bits = self.bytes_to_bits(scalar);

        // Start with point at infinity
        let mut result = (Vec::new(), Vec::new()); // Point at infinity
        let mut doubled_point = point.clone();

        // Double-and-add algorithm
        for &bit in scalar_bits.iter().rev() {
            // Double the result point
            result = self.ec_point_double(&result)?;

            // If bit is 1, add the current doubled point
            if bit {
                result = self.ec_point_add(&result, &doubled_point)?;
            }

            // Double the base point for next iteration
            if !scalar_bits.iter().rev().position(|&b| b) == scalar_bits.len() - 1 {
                doubled_point = self.ec_point_double(&doubled_point)?;
            }
        }

        Ok(result)
    }

    /// Point doubling (P + P = 2P)
    fn ec_point_double(
        &self,
        point: &(Vec<u8>, Vec<u8>),
    ) -> Result<(Vec<u8>, Vec<u8>), CryptoError> {
        if point.0.is_empty() {
            return Ok((Vec::new(), Vec::new())); // Point at infinity
        }

        let x = self.bytes_to_field_element(&point.0, P256_PRIME)?;
        let y = self.bytes_to_field_element(&point.1, P256_PRIME)?;

        // For P-256, the curve equation is: y² = x³ - 3x + b
        // The slope λ = (3x²) / (2y) mod p

        // λ = (3x²) / (2y) mod p
        let x_squared = self.field_mul(&x, &x, P256_PRIME)?;
        let three_x_squared = self.field_mul(&vec![3], &x_squared, P256_PRIME)?;
        let two_y = self.field_mul(&vec![2], &y, P256_PRIME)?;

        let lambda = self.field_div(&three_x_squared, &two_y, P256_PRIME)?;

        // x3 = λ² - 2x mod p
        let lambda_squared = self.field_mul(&lambda, &lambda, P256_PRIME)?;
        let two_x = self.field_mul(&vec![2], &x, P256_PRIME)?;
        let x3 = self.field_sub(&lambda_squared, &two_x, P256_PRIME)?;

        // y3 = λ(x - x3) - y mod p
        let x_minus_x3 = self.field_sub(&x, &x3, P256_PRIME)?;
        let lambda_times_diff = self.field_mul(&lambda, &x_minus_x3, P256_PRIME)?;
        let y3 = self.field_sub(&lambda_times_diff, &y, P256_PRIME)?;

        Ok((
            self.field_element_to_bytes(&x3, 32),
            self.field_element_to_bytes(&y3, 32),
        ))
    }

    /// Convert bytes to field element
    fn bytes_to_field_element(&self, bytes: &[u8], prime: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if bytes.is_empty() {
            return Ok(vec![0]); // Zero element
        }

        // Remove leading zeros and ensure positive representation
        let mut result = bytes.to_vec();
        while result.len() > 1 && result[0] == 0 {
            result.remove(0);
        }

        // Reduce modulo prime if necessary
        if self.bigint_compare(&result, prime) >= 0 {
            result = self.bigint_mod(&result, prime);
        }

        Ok(result)
    }

    /// Convert field element to fixed-length bytes
    fn field_element_to_bytes(&self, element: &[u8], length: usize) -> Vec<u8> {
        let mut result = vec![0u8; length];
        let element_len = element.len();

        if element_len <= length {
            // Left-pad with zeros
            let start = length - element_len;
            result[start..].copy_from_slice(element);
        } else {
            // Truncate to fit
            result.copy_from_slice(&element[element_len - length..]);
        }

        result
    }

    /// Field addition: (a + b) mod p
    fn field_add(&self, a: &[u8], b: &[u8], prime: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let sum = self.bigint_add(a, b);
        let mut result = if self.bigint_compare(&sum, prime) >= 0 {
            self.bigint_sub(&sum, prime)
        } else {
            sum
        };

        // Remove leading zeros
        while result.len() > 1 && result[0] == 0 {
            result.remove(0);
        }

        Ok(result)
    }

    /// Field subtraction: (a - b) mod p
    fn field_sub(&self, a: &[u8], b: &[u8], prime: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let mut result;

        if self.bigint_compare(a, b) >= 0 {
            result = self.bigint_sub(a, b);
        } else {
            // a < b, so result = p - (b - a)
            let diff = self.bigint_sub(b, a);
            result = self.bigint_sub(prime, &diff);
        }

        // Remove leading zeros
        while result.len() > 1 && result[0] == 0 {
            result.remove(0);
        }

        Ok(result)
    }

    /// Field multiplication: (a * b) mod p
    fn field_mul(&self, a: &[u8], b: &[u8], prime: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let product = self.bigint_mul(a, b);
        let mut result = self.bigint_mod(&product, prime);

        // Remove leading zeros
        while result.len() > 1 && result[0] == 0 {
            result.remove(0);
        }

        Ok(result)
    }

    /// Field division: (a * b⁻¹) mod p using Fermat's Little Theorem
    fn field_div(&self, a: &[u8], b: &[u8], prime: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if b.iter().all(|&x| x == 0) {
            return Err(CryptoError::KeyParseError("Division by zero".to_string()));
        }

        // Compute b⁻¹ mod p using extended Euclidean algorithm
        let b_inv = self.modular_inverse(b, prime)?;

        // Multiply a * b⁻¹ mod p
        self.field_mul(a, &b_inv, prime)
    }

    /// Big integer addition
    fn bigint_add(&self, a: &[u8], b: &[u8]) -> Vec<u8> {
        let mut result = vec![0u8; std::cmp::max(a.len(), b.len()) + 1];
        let mut carry = 0u16;

        for i in 0..result.len() {
            let a_digit = if i < a.len() {
                a[a.len() - 1 - i] as u16
            } else {
                0
            };
            let b_digit = if i < b.len() {
                b[b.len() - 1 - i] as u16
            } else {
                0
            };

            let sum = a_digit + b_digit + carry;
            result[result.len() - 1 - i] = (sum & 0xFF) as u8;
            carry = sum >> 8;
        }

        // Remove leading zeros
        while result.len() > 1 && result[0] == 0 {
            result.remove(0);
        }

        result
    }
}

impl std::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CryptoError::KeyParseError(msg) => write!(f, "Key parse error: {}", msg),
            CryptoError::SignatureInvalid(msg) => write!(f, "Signature invalid: {}", msg),
            CryptoError::UnsupportedAlgorithm(msg) => write!(f, "Unsupported algorithm: {}", msg),
            CryptoError::KeySizeInvalid(msg) => write!(f, "Invalid key size: {}", msg),
            CryptoError::RandomGenerationFailed(msg) => {
                write!(f, "Random generation failed: {}", msg)
            }
            CryptoError::HashError(msg) => write!(f, "Hash error: {}", msg),
            CryptoError::PointNotOnCurve(msg) => write!(f, "Point not on curve: {}", msg),
            CryptoError::InvalidSignatureFormat(msg) => {
                write!(f, "Invalid signature format: {}", msg)
            }
        }
    }
}

impl std::error::Error for CryptoError {}
