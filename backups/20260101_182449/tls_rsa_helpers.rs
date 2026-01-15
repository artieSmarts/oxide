// RSA helper methods for TLS implementation
// Oxide native big integer arithmetic for RSA operations

use crate::tls::TlsError;

/// Convert bytes to big integer representation
pub fn bytes_to_bigint(bytes: &[u8]) -> Vec<u8> {
    // Remove leading zeros and ensure non-empty result
    let mut result = bytes.to_vec();
    while result.len() > 1 && result[0] == 0 {
        result.remove(0);
    }
    result
}

/// Big integer modular exponentiation using square-and-multiply algorithm
pub fn bigint_mod_exp(base: &[u8], exponent: &[u8], modulus: &[u8]) -> Result<Vec<u8>, TlsError> {
    if modulus.iter().all(|&b| b == 0) {
        return Err(TlsError::CryptoError("Invalid modulus".to_string()));
    }
    
    let mut result = vec![1u8];
    let base_squared = bigint_mod(base, modulus)?;
    
    // Convert exponent to binary bits
    let exp_bits = bytes_to_bits(exponent);
    
    for &bit in exp_bits.iter().rev() {
        if bit {
            result = bigint_mod_mul(&result, &base_squared, modulus)?;
        }
    }
    
    Ok(result)
}

/// Big integer modular multiplication
pub fn bigint_mod_mul(a: &[u8], b: &[u8], modulus: &[u8]) -> Result<Vec<u8>, TlsError> {
    let product = bigint_mul(a, b);
    bigint_mod(&product, modulus)
}

/// Big integer multiplication using schoolbook algorithm
pub fn bigint_mul(a: &[u8], b: &[u8]) -> Vec<u8> {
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
pub fn bigint_mod(dividend: &[u8], divisor: &[u8]) -> Result<Vec<u8>, TlsError> {
    if divisor.is_empty() || (divisor.len() == 1 && divisor[0] == 0) {
        return Err(TlsError::CryptoError("Division by zero".to_string()));
    }
    
    let mut remainder = dividend.to_vec();
    
    while bigint_compare(&remainder, divisor) >= 0 {
        remainder = bigint_sub(&remainder, divisor);
    }
    
    // Remove leading zeros
    while remainder.len() > 1 && remainder[0] == 0 {
        remainder.remove(0);
    }
    
    Ok(remainder)
}

/// Big integer subtraction
pub fn bigint_sub(a: &[u8], b: &[u8]) -> Vec<u8> {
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
pub fn bigint_compare(a: &[u8], b: &[u8]) -> i32 {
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

/// Convert bytes to bit representation
pub fn bytes_to_bits(bytes: &[u8]) -> Vec<bool> {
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