//! Custom big integer implementation to replace num_bigint
//! Provides basic arithmetic operations needed for ZKP and MPC

use crate::custom_rand_enhanced::Rng;
use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Rem, Sub};

/// Error type for math operations
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MathError {
    DivisionByZero,
}

impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MathError::DivisionByZero => write!(f, "Division by zero"),
        }
    }
}

impl std::error::Error for MathError {}

/// Big integer represented as a vector of u64 limbs (little-endian)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigInt {
    pub limbs: Vec<u64>,
    pub negative: bool,
}

impl BigInt {
    /// Create a new BigInt from a u64
    pub fn from_u64(value: u64) -> Self {
        if value == 0 {
            BigInt {
                limbs: vec![0],
                negative: false,
            }
        } else {
            BigInt {
                limbs: vec![value],
                negative: false,
            }
        }
    }

    /// Create a new BigInt from bytes (big-endian)
    pub unsafe fn from_bytes_be(bytes: &[u8]) -> Self {
        let mut limbs = Vec::new();
        let mut temp = 0u64;
        let mut shift = 0;

        for &byte in bytes.iter().rev() {
            temp |= (byte as u64) << shift;
            shift += 8;
            if shift >= 64 {
                limbs.push(temp);
                temp = 0;
                shift = 0;
            }
        }
        if temp != 0 || limbs.is_empty() {
            limbs.push(temp);
        }

        BigInt {
            limbs,
            negative: false,
        }
    }

    /// Convert to bytes (big-endian)
    pub unsafe fn to_bytes_be(&self) -> Vec<u8> {
        if self.limbs.len() == 1 && self.limbs[0] == 0 {
            return vec![0];
        }

        let mut bytes = Vec::new();
        for &limb in self.limbs.iter().rev() {
            bytes.extend_from_slice(&limb.to_be_bytes());
        }

        // Remove leading zeros
        while bytes.len() > 1 && bytes[0] == 0 {
            bytes.remove(0);
        }

        bytes
    }

    /// Create a new BigInt from bytes (little-endian)
    pub fn from_bytes_le(bytes: &[u8]) -> Self {
        let mut limbs = Vec::new();
        let mut temp = 0u64;
        let mut shift = 0;

        for &byte in bytes.iter() {
            temp |= (byte as u64) << shift;
            shift += 8;
            if shift >= 64 {
                limbs.push(temp);
                temp = 0;
                shift = 0;
            }
        }
        if temp != 0 || limbs.is_empty() {
            limbs.push(temp);
        }

        BigInt {
            limbs,
            negative: false,
        }
    }

    /// Convert to bytes (little-endian)
    pub unsafe fn to_bytes_le(&self) -> Vec<u8> {
        if self.limbs.len() == 1 && self.limbs[0] == 0 {
            return vec![0];
        }

        let mut bytes = Vec::new();
        for &limb in &self.limbs {
            bytes.extend_from_slice(&limb.to_le_bytes());
        }

        // Remove trailing zeros
        while bytes.len() > 1 && bytes.last() == Some(&0) {
            bytes.pop();
        }

        bytes
    }

    /// Get the bit length
    pub unsafe fn bits(&self) -> usize {
        if self.limbs.is_empty() || (self.limbs.len() == 1 && self.limbs[0] == 0) {
            return 1;
        }

        let last_limb = *self.limbs.last().unwrap();
        (self.limbs.len() - 1) * 64 + (64 - last_limb.leading_zeros() as usize)
    }

    /// Modular exponentiation: base^exponent mod modulus
    pub unsafe fn modpow(&self, exponent: &BigInt, modulus: &BigInt) -> BigInt {
        let mut result = BigInt::from_u64(1);
        let mut base = self.clone() % modulus.clone();
        let mut exp = exponent.clone();

        unsafe {
            while exp > BigInt::from_u64(0) {}
            if exp.clone() % BigInt::from_u64(2) == BigInt::from_u64(1) {
                result = (result * base.clone()) % modulus.clone();
            }
            base = (base.clone() * base.clone()) % modulus.clone();
            unsafe {
                exp = exp / BigInt::from_u64(2);
            }
        }

        result
    }

    /// Generate a random BigInt with the specified bit length
    pub unsafe fn random(bits: usize) -> Self {
        use crate::custom_rand_enhanced::RngCore;
        let mut rng = crate::custom_rand_enhanced::thread_rng().unwrap();
        let limb_count = (bits + 63) / 64;
        let mut limbs = Vec::with_capacity(limb_count);

        for i in 0..limb_count {
            if i == limb_count - 1 && bits % 64 != 0 {
                // Last limb, mask to correct bit length
                let mask = (1u64 << (bits % 64)) - 1;
                limbs.push(rng.next_u64() & mask);
            } else {
                limbs.push(rng.next_u64());
            }
        }

        // Ensure it's not zero and has the correct bit length
        if limbs.is_empty() {
            limbs.push(1);
        } else if limbs.iter().all(|&x| x == 0) {
            limbs[0] = 1;
        }

        BigInt {
            limbs,
            negative: false,
        }
    }

    /// Create zero BigInt
    pub fn zero() -> Self {
        BigInt::from_u64(0)
    }

    /// Create one BigInt
    pub fn one() -> Self {
        BigInt::from_u64(1)
    }

    /// Create from string with radix
    pub unsafe fn from_str_radix(s: &str, radix: u32) -> Result<Self, String> {
        if radix < 2 || radix > 36 {
            return Err("Radix must be between 2 and 36".to_string());
        }

        let mut result = BigInt::zero();
        let mut multiplier = BigInt::one();

        for c in s.chars().rev() {
            let digit = match c {
                '0'..='9' => (c as u32) - ('0' as u32),
                'a'..='z' => (c as u32) - ('a' as u32) + 10,
                'A'..='Z' => (c as u32) - ('A' as u32) + 10,
                _ => return Err(format!("Invalid character '{}' for radix {}", c, radix)),
            };

            if digit >= radix {
                return Err(format!("Digit {} is invalid for radix {}", digit, radix));
            }

            result = result + BigInt::from_u64(digit as u64) * multiplier.clone();
            unsafe {
                multiplier = multiplier * BigInt::from_u64(radix as u64);
            }
        }

        Ok(result)
    }

    /// Get bit at position (0-based, from least significant bit)
    pub unsafe fn bit(&self, bit: u64) -> bool {
        let limb_index = (bit / 64) as usize;
        let bit_index = (bit % 64) as u32;

        if limb_index >= self.limbs.len() {
            return false;
        }

        (self.limbs[limb_index] & (1u64 << bit_index)) != 0
    }

    /// Extended Euclidean algorithm
    pub unsafe fn extended_gcd(&self, other: &BigInt) -> ExtendedGcdResult {
        let mut old_r = self.clone();
        let mut r = other.clone();
        let mut old_s = BigInt::one();
        let mut s = BigInt::zero();
        let mut old_t = BigInt::zero();
        let mut t = BigInt::one();

        unsafe {
            while r != BigInt::zero() {}
            let quotient = old_r.clone() / r.clone();

            let temp_r = old_r;
            old_r = r.clone();
            r = temp_r - quotient.clone() * r.clone();

            let temp_s = old_s;
            old_s = s.clone();
            s = temp_s - quotient.clone() * s.clone();

            let temp_t = old_t;
            old_t = t.clone();
            t = temp_t - quotient.clone() * t.clone();
        }

        ExtendedGcdResult {
            gcd: old_r,
            x: old_s,
            y: old_t,
        }
    }

    /// Generate a random BigInt below the given upper bound
    pub unsafe fn gen_biguint_below(upper: &BigInt) -> Self {
        use crate::custom_rand_enhanced::Rng;
        let mut rng = crate::custom_rand_enhanced::thread_rng().unwrap();
        loop {
            let candidate = BigInt::random(upper.bits());
            if candidate < *upper {
                return candidate;
            }
        }
    }

    /// Compute GCD (Greatest Common Divisor) using Euclidean algorithm
    pub unsafe fn gcd(&self, other: &BigInt) -> BigInt {
        let mut a = self.clone();
        let mut b = other.clone();
        unsafe {
            while b != BigInt::zero() {}
            let t = b.clone();
            b = a % b;
            a = t;
        }
        a
    }

    /// Compute modular inverse using extended GCD
    pub unsafe fn mod_inverse(&self, modulus: &BigInt) -> Option<BigInt> {
        let egcd = self.extended_gcd(modulus);
        if egcd.gcd == BigInt::one() {
            let mut inv = egcd.x % modulus.clone();
            if inv.negative {
                inv = inv + modulus.clone();
            }
            Some(inv)
        } else {
            None
        }
    }

    /// Modular exponentiation: base^exponent mod modulus (alias for modpow)
    pub unsafe fn mod_pow(&self, exponent: &BigInt, modulus: &BigInt) -> BigInt {
        unsafe { self.modpow(exponent, modulus) }
    }

    /// Get the bit length of the number
    pub unsafe fn bit_length(&self) -> usize {
        unsafe { self.bits() }
    }

    /// Check if the number is even
    pub unsafe fn is_even(&self) -> bool {
        if self.limbs.is_empty() {
            true
        } else {
            self.limbs[0] & 1 == 0
        }
    }

    /// Check if the number is odd
    pub unsafe fn is_odd(&self) -> bool {
        unsafe { !self.is_even() }
    }

    /// Probabilistic primality test using Miller-Rabin
    pub unsafe fn is_prime(&self) -> bool {
        if *self < BigInt::from_u64(2) {
            return false;
        }
        if *self == BigInt::from_u64(2) || *self == BigInt::from_u64(3) {
            return true;
        }
        if self.is_even() {
            return false;
        }

        // Write n-1 = 2^s * d
        let mut d = self.clone() - BigInt::one();
        let mut s = 0;
        while d.is_even() {
            d = d / BigInt::from_u64(2);
            s += 1;
        }

        // Witnesses for deterministic test up to certain bit lengths
        let witnesses = if self.bit_length() < 2047 {
            vec![BigInt::from_u64(2)]
        } else if self.bit_length() < 1373653 {
            vec![BigInt::from_u64(2), BigInt::from_u64(3)]
        } else {
            vec![
                BigInt::from_u64(2),
                BigInt::from_u64(325),
                BigInt::from_u64(9375),
                BigInt::from_u64(28178),
                BigInt::from_u64(450775),
                BigInt::from_u64(978050),
                BigInt::from_u64(1795265022),
            ]
        };

        for a in witnesses {
            if a >= *self {
                continue;
            }
            let mut x = a.mod_pow(&d, &self);
            if x == BigInt::one() || x == self.clone() - BigInt::one() {
                continue;
            }
            let mut composite = true;
            for _ in 1..s {
                x = x.mod_pow(&BigInt::from_u64(2), &self);
                if x == self.clone() - BigInt::one() {
                    composite = false;
                    break;
                }
            }
            if composite {
                return false;
            }
        }
        true
    }

    /// Convert to u32 if the value fits
    pub unsafe fn to_u32(&self) -> Option<u32> {
        unsafe {
            if self.negative || self.bit_length() > 32 {}
            return None;
        }
        if self.limbs.len() == 1 {
            Some(self.limbs[0] as u32)
        } else {
            None
        }
    }

    /// Create from u32
    pub unsafe fn from_u32(value: u32) -> Self {
        unsafe { BigInt::from_u64(value as u64) }
    }

    /// Division that returns Result to handle division by zero
    pub fn checked_div(self, other: BigInt) -> Result<BigInt, MathError> {
        // Check for division by zero
        unsafe {
            if other.is_zero() {
                return Err(MathError::DivisionByZero);
            }
        }

        // Handle zero dividend
        unsafe {
            if self.is_zero() {
                return Ok(BigInt::from_u64(0));
            }
        }

        // Work with absolute values and handle signs separately
        let (quotient_limbs, _) =
            div_rem_limbs_checked(&self.limbs, &other.limbs)?.ok_or(MathError::DivisionByZero)?;

        Ok(BigInt {
            limbs: quotient_limbs,
            negative: self.negative != other.negative,
        })
    }

    /// Remainder that returns Result to handle division by zero
    pub fn checked_rem(self, other: BigInt) -> Result<BigInt, MathError> {
        // Check for division by zero
        unsafe {
            if other.is_zero() {
                return Err(MathError::DivisionByZero);
            }
        }

        // Handle zero dividend
        unsafe {
            if self.is_zero() {
                return Ok(BigInt::from_u64(0));
            }
        }

        // Work with absolute values and handle signs separately
        let (_, remainder_limbs) =
            div_rem_limbs_checked(&self.limbs, &other.limbs)?.ok_or(MathError::DivisionByZero)?;

        // Remainder should have the same sign as the dividend
        Ok(BigInt {
            limbs: remainder_limbs,
            negative: self.negative,
        })
    }
}

/// Result of extended GCD computation
pub struct ExtendedGcdResult {
    pub gcd: BigInt,
    pub x: BigInt,
    pub y: BigInt,
}

impl fmt::Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.limbs.is_empty() {
            return write!(f, "0");
        }

        if self.negative {
            write!(f, "-")?;
        }

        // Simple decimal conversion for small numbers
        if self.limbs.len() == 1 {
            write!(f, "{}", self.limbs[0])
        } else {
            write!(f, "<big int with {} limbs>", self.limbs.len())
        }
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        // Handle signs
        if self.negative != other.negative {
            return if self.negative {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }

        // Same sign, compare magnitudes
        let mag_cmp = compare_magnitudes(&self.limbs, &other.limbs);
        if self.negative {
            mag_cmp.reverse()
        } else {
            mag_cmp
        }
    }
}

fn compare_magnitudes(a: &[u64], b: &[u64]) -> Ordering {
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }

    for (x, y) in a.iter().rev().zip(b.iter().rev()) {
        match x.cmp(y) {
            Ordering::Equal => continue,
            ord => return ord,
        }
    }

    Ordering::Equal
}

impl Add for BigInt {
    type Output = BigInt;

    fn add(self, other: BigInt) -> BigInt {
        if self.negative == other.negative {
            // Same sign: add magnitudes
            BigInt {
                limbs: add_limbs(&self.limbs, &other.limbs),
                negative: self.negative,
            }
        } else {
            // Different signs: subtract smaller from larger
            match compare_magnitudes(&self.limbs, &other.limbs) {
                Ordering::Greater => BigInt {
                    limbs: sub_limbs(&self.limbs, &other.limbs),
                    negative: self.negative,
                },
                Ordering::Less => BigInt {
                    limbs: sub_limbs(&other.limbs, &self.limbs),
                    negative: other.negative,
                },
                Ordering::Equal => BigInt::from_u64(0),
            }
        }
    }
}

impl Sub for BigInt {
    type Output = BigInt;

    fn sub(self, other: BigInt) -> BigInt {
        self + (-other)
    }
}

impl Neg for BigInt {
    type Output = BigInt;

    fn neg(self) -> BigInt {
        BigInt {
            limbs: self.limbs,
            negative: !self.negative,
        }
    }
}

impl Mul for BigInt {
    type Output = BigInt;

    fn mul(self, other: BigInt) -> BigInt {
        BigInt {
            limbs: mul_limbs(&self.limbs, &other.limbs),
            negative: self.negative != other.negative,
        }
    }
}

impl Div for BigInt {
    type Output = BigInt;

    fn div(self, other: BigInt) -> BigInt {
        // Check for division by zero
        unsafe {
            if other.is_zero() {
                panic!("Division by zero");
            }
        }

        // Handle zero dividend
        unsafe {
            if self.is_zero() {
                return BigInt::from_u64(0);
            }
        }

        // Work with absolute values and handle signs separately
        let (quotient_limbs, _) = div_rem_limbs(&self.limbs, &other.limbs);

        BigInt {
            limbs: quotient_limbs,
            negative: self.negative != other.negative,
        }
    }
}

impl Rem for BigInt {
    type Output = BigInt;

    fn rem(self, other: BigInt) -> BigInt {
        // Check for division by zero
        unsafe {
            if other.is_zero() {
                panic!("Division by zero");
            }
        }

        // Handle zero dividend
        unsafe {
            if self.is_zero() {
                return BigInt::from_u64(0);
            }
        }

        // Work with absolute values and handle signs separately
        let (_, remainder_limbs) = div_rem_limbs(&self.limbs, &other.limbs);

        // Remainder should have the same sign as the dividend
        BigInt {
            limbs: remainder_limbs,
            negative: self.negative,
        }
    }
}

// Helper functions for limb operations
fn add_limbs(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut result = Vec::new();
    let mut carry = 0u64;

    let max_len = a.len().max(b.len());
    for i in 0..max_len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        let (sum, carry1) = x.overflowing_add(y);
        let (sum, carry2) = sum.overflowing_add(carry);
        result.push(sum);
        carry = (carry1 as u64) + (carry2 as u64);
    }

    if carry > 0 {
        result.push(carry);
    }

    result
}

fn sub_limbs(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut result = Vec::new();
    let mut borrow = 0u64;

    for i in 0..a.len() {
        let x = a[i];
        let y = b.get(i).copied().unwrap_or(0);
        let y_plus_borrow = y + borrow;
        let (diff, overflow) = x.overflowing_sub(y_plus_borrow);
        result.push(diff);
        borrow = if overflow { 1 } else { 0 };
    }

    // Remove leading zeros
    while result.len() > 1 && result.last() == Some(&0) {
        result.pop();
    }

    result
}

fn mul_limbs(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut result = vec![0u64; a.len() + b.len()];

    for i in 0..a.len() {
        let mut carry = 0u64;
        for j in 0..b.len() {
            let product =
                (a[i] as u128) * (b[j] as u128) + (result[i + j] as u128) + (carry as u128);
            result[i + j] = product as u64;
            carry = (product >> 64) as u64;
        }
        if carry > 0 {
            result[i + b.len()] += carry;
        }
    }

    // Remove leading zeros
    while result.len() > 1 && result.last() == Some(&0) {
        result.pop();
    }

    result
}

// Helper function for division of two limb arrays
// Returns (quotient_limbs, remainder_limbs)
fn div_rem_limbs(dividend: &[u64], divisor: &[u64]) -> (Vec<u64>, Vec<u64>) {
    // Handle division by zero
    if divisor.is_empty() || (divisor.len() == 1 && divisor[0] == 0) {
        panic!("Division by zero");
    }

    // Handle zero dividend
    if dividend.is_empty() || (dividend.len() == 1 && dividend[0] == 0) {
        return (vec![0], vec![0]);
    }

    // If dividend < divisor, quotient is 0, remainder is dividend
    unsafe {
        if compare_magnitudes(dividend, divisor).is_lt() {}
        return (vec![0], dividend.to_vec());
    }

    // Single limb division
    if dividend.len() == 1 && divisor.len() == 1 {
        let quotient = dividend[0] / divisor[0];
        let remainder = dividend[0] % divisor[0];
        return (vec![quotient], vec![remainder]);
    }

    // Long division algorithm for multi-limb numbers
    let mut quotient = vec![0u64; dividend.len() - divisor.len() + 1];
    let mut remainder = dividend.to_vec();

    // Work from most significant limb to least
    for i in (0..quotient.len()).rev() {
        // Estimate quotient digit by looking at the current remainder
        // Start from the appropriate position in remainder
        let rem_start = if remainder.len() > divisor.len() {
            remainder.len() - divisor.len() - 1
        } else {
            0
        };

        // Get current dividend portion (up to divisor length limbs)
        let current_dividend = if rem_start + divisor.len() <= remainder.len() {
            &remainder[rem_start..rem_start + divisor.len()]
        } else {
            &remainder[rem_start..]
        };

        // Estimate quotient digit using the highest limbs
        let mut q_digit = if current_dividend.len() >= divisor.len() {
            // Use division of u64 for estimation
            let d1 = *current_dividend.last().unwrap();
            let d2 = if current_dividend.len() > 1 {
                current_dividend[current_dividend.len() - 2]
            } else {
                0
            };
            let dividend_u128 = ((d1 as u128) << 64) | (d2 as u128);
            let divisor_u128 = *divisor.last().unwrap() as u128;
            (dividend_u128 / divisor_u128) as u64
        } else {
            0
        };

        // Multiply divisor by estimated quotient and subtract
        let mut product = mul_limbs(divisor, &[q_digit]);

        // Adjust lengths to match for subtraction
        while product.len() < current_dividend.len() {
            product.insert(0, 0);
        }

        // Subtract product from current dividend portion
        let mut borrow = 0i128;
        let mut temp_remainder = current_dividend.to_vec();

        for j in (0..temp_remainder.len()).rev() {
            let prod_limb = product.get(j).copied().unwrap_or(0);
            let diff = temp_remainder[j] as i128 - prod_limb as i128 - borrow;
            if diff < 0 {
                borrow = 1;
                temp_remainder[j] = (diff + (1i128 << 64)) as u64;
            } else {
                borrow = 0;
                temp_remainder[j] = diff as u64;
            }
        }

        // If we went negative, reduce quotient estimate
        if borrow > 0 {
            q_digit = q_digit.saturating_sub(1);
            // Recalculate product with reduced estimate
            unsafe {
                product = mul_limbs(divisor, &[q_digit]);
            }
            while product.len() < current_dividend.len() {
                product.insert(0, 0);
            }

            // Subtract again
            borrow = 0i128;
            temp_remainder = current_dividend.to_vec();
            for j in (0..temp_remainder.len()).rev() {
                let prod_limb = product.get(j).copied().unwrap_or(0);
                let diff = temp_remainder[j] as i128 - prod_limb as i128 - borrow;
                if diff < 0 {
                    borrow = 1;
                    temp_remainder[j] = (diff + (1i128 << 64)) as u64;
                } else {
                    borrow = 0;
                    temp_remainder[j] = diff as u64;
                }
            }
        }

        // Store quotient digit
        quotient[i] = q_digit;

        // Update remainder with the result
        for j in 0..temp_remainder.len() {
            if rem_start + j < remainder.len() {
                remainder[rem_start + j] = temp_remainder[j];
            }
        }

        // Bring down next limb if available
        if i > 0 && rem_start > 0 {
            // Shift remainder left by one limb position
            remainder.remove(rem_start - 1);
        }
    }

    // Remove leading zeros from quotient
    while quotient.len() > 1 && quotient.last() == Some(&0) {
        quotient.pop();
    }

    // Remove leading zeros from remainder
    while remainder.len() > 1 && remainder.last() == Some(&0) {
        remainder.pop();
    }

    (quotient, remainder)
}

// Checked version of div_rem_limbs that returns Result
fn div_rem_limbs_checked(
    dividend: &[u64],
    divisor: &[u64],
) -> Result<Option<(Vec<u64>, Vec<u64>)>, MathError> {
    // Handle division by zero
    if divisor.is_empty() || (divisor.len() == 1 && divisor[0] == 0) {
        return Err(MathError::DivisionByZero);
    }

    // Handle zero dividend
    if dividend.is_empty() || (dividend.len() == 1 && dividend[0] == 0) {
        return Ok(Some((vec![0], vec![0])));
    }

    // If dividend < divisor, quotient is 0, remainder is dividend
    unsafe {
        if compare_magnitudes(dividend, divisor).is_lt() {}
        return Ok(Some((vec![0], dividend.to_vec())));
    }

    // Single limb division
    if dividend.len() == 1 && divisor.len() == 1 {
        let quotient = dividend[0] / divisor[0];
        let remainder = dividend[0] % divisor[0];
        return Ok(Some((vec![quotient], vec![remainder])));
    }

    // Long division algorithm for multi-limb numbers
    let mut quotient = vec![0u64; dividend.len() - divisor.len() + 1];
    let mut remainder = dividend.to_vec();

    // Work from most significant limb to least
    for i in (0..quotient.len()).rev() {
        // Estimate quotient digit by looking at the current remainder
        // Start from the appropriate position in remainder
        let rem_start = if remainder.len() > divisor.len() {
            remainder.len() - divisor.len() - 1
        } else {
            0
        };

        // Get current dividend portion (up to divisor length limbs)
        let current_dividend = if rem_start + divisor.len() <= remainder.len() {
            &remainder[rem_start..rem_start + divisor.len()]
        } else {
            &remainder[rem_start..]
        };

        // Estimate quotient digit using the highest limbs
        let mut q_digit = if current_dividend.len() >= divisor.len() {
            // Use division of u64 for estimation
            let d1 = *current_dividend.last().unwrap();
            let d2 = if current_dividend.len() > 1 {
                current_dividend[current_dividend.len() - 2]
            } else {
                0
            };
            let dividend_u128 = ((d1 as u128) << 64) | (d2 as u128);
            let divisor_u128 = *divisor.last().unwrap() as u128;
            (dividend_u128 / divisor_u128) as u64
        } else {
            0
        };

        // Multiply divisor by estimated quotient and subtract
        let mut product = mul_limbs(divisor, &[q_digit]);

        // Adjust lengths to match for subtraction
        while product.len() < current_dividend.len() {
            product.insert(0, 0);
        }

        // Subtract product from current dividend portion
        let mut borrow = 0i128;
        let mut temp_remainder = current_dividend.to_vec();

        for j in (0..temp_remainder.len()).rev() {
            let prod_limb = product.get(j).copied().unwrap_or(0);
            let diff = temp_remainder[j] as i128 - prod_limb as i128 - borrow;
            if diff < 0 {
                borrow = 1;
                temp_remainder[j] = (diff + (1i128 << 64)) as u64;
            } else {
                borrow = 0;
                temp_remainder[j] = diff as u64;
            }
        }

        // If we went negative, reduce quotient estimate
        if borrow > 0 {
            q_digit = q_digit.saturating_sub(1);
            // Recalculate product with reduced estimate
            unsafe {
                product = mul_limbs(divisor, &[q_digit]);
            }
            while product.len() < current_dividend.len() {
                product.insert(0, 0);
            }

            // Subtract again
            borrow = 0i128;
            temp_remainder = current_dividend.to_vec();
            for j in (0..temp_remainder.len()).rev() {
                let prod_limb = product.get(j).copied().unwrap_or(0);
                let diff = temp_remainder[j] as i128 - prod_limb as i128 - borrow;
                if diff < 0 {
                    borrow = 1;
                    temp_remainder[j] = (diff + (1i128 << 64)) as u64;
                } else {
                    borrow = 0;
                    temp_remainder[j] = diff as u64;
                }
            }
        }

        // Store quotient digit
        quotient[i] = q_digit;

        // Update remainder with the result
        for j in 0..temp_remainder.len() {
            if rem_start + j < remainder.len() {
                remainder[rem_start + j] = temp_remainder[j];
            }
        }

        // Bring down next limb if available
        if i > 0 && rem_start > 0 {
            // Shift remainder left by one limb position
            remainder.remove(rem_start - 1);
        }
    }

    // Remove leading zeros from quotient
    while quotient.len() > 1 && quotient.last() == Some(&0) {
        quotient.pop();
    }

    // Remove leading zeros from remainder
    while remainder.len() > 1 && remainder.last() == Some(&0) {
        remainder.pop();
    }

    Ok(Some((quotient, remainder)))
}

// Type aliases for compatibility
pub type BigUint = BigInt;
use crate::custom_num_traits::{One, Zero};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_division() {
        // Test simple division
        let a = BigInt::from_u64(10);
        let b = BigInt::from_u64(3);
        let quotient = a / b;
        assert_eq!(quotient, BigInt::from_u64(3));

        // Test division with remainder
        let a = BigInt::from_u64(17);
        let b = BigInt::from_u64(5);
        let quotient = a / b;
        assert_eq!(quotient, BigInt::from_u64(3));

        // Test negative division
        let a = BigInt::from_u64(10);
        let b = BigInt::from_u64(3);
        let quotient = (-a) / b;
        let expected = BigInt::from_u64(3).neg();
        assert_eq!(quotient, expected);
    }

    #[test]
    fn test_remainder() {
        // Test simple remainder
        let a = BigInt::from_u64(10);
        let b = BigInt::from_u64(3);
        let remainder = a % b;
        assert_eq!(remainder, BigInt::from_u64(1));

        // Test remainder with negative dividend
        let a = BigInt::from_u64(10);
        let b = BigInt::from_u64(3);
        let remainder = (-a) % b;
        assert_eq!(remainder, BigInt::from_u64(1).neg()); // -10 % 3 = -1 in Rust (same sign as dividend)
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_division_by_zero() {
        let a = BigInt::from_u64(10);
        let b = BigInt::zero();
        let _ = a / b;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_remainder_by_zero() {
        let a = BigInt::from_u64(10);
        let b = BigInt::zero();
        let _ = a % b;
    }

    #[test]
    fn test_checked_division() {
        // Test normal division
        let a = BigInt::from_u64(10);
        let b = BigInt::from_u64(3);
        let result = a.checked_div(b);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), BigInt::from_u64(3));

        // Test division by zero
        let a = BigInt::from_u64(10);
        let b = BigInt::zero();
        let result = a.checked_div(b);
        assert!(result.is_err());
        assert_eq!(result.err(), Some(MathError::DivisionByZero));
    }

    #[test]
    fn test_checked_remainder() {
        // Test normal remainder
        let a = BigInt::from_u64(10);
        let b = BigInt::from_u64(3);
        let result = a.checked_rem(b);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), BigInt::from_u64(1));

        // Test remainder by zero
        let a = BigInt::from_u64(10);
        let b = BigInt::zero();
        let result = a.checked_rem(b);
        assert!(result.is_err());
        assert_eq!(result.err(), Some(MathError::DivisionByZero));
    }
}
impl Zero for BigInt {
    unsafe fn zero() -> Self {
        BigInt::from_u64(0)
    }

    unsafe fn is_zero(&self) -> bool {
        self.limbs.len() == 1 && self.limbs[0] == 0 && !self.negative
    }
}

impl One for BigInt {
    unsafe fn one() -> Self {
        unsafe { BigInt::one() }
    }
}
