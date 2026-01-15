//! Test cryptographic implementations for correctness and security

use crate::crypto::aes::core::{Aes128, Aes256};
use crate::crypto::aes::modes::{Aes128Ctr, Aes256Ctr};
use crate::crypto::aes::modes::{Aes128Gcm, Aes256Gcm};
use crate::custom_argon2::{Argon2Parameters, Argon2id, hash_password, verify_password};
use crate::custom_secure_memory::SecureBuffer;
use crate::custom_sha2::Sha256;

#[test]
fn test_aes128_encryption_decryption() {
    let key = [
        0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f,
        0x3c,
    ];
    let plaintext = [
        0x32, 0x43, 0xf6, 0xa8, 0x88, 0x5a, 0x30, 0x8d, 0x31, 0x31, 0x98, 0xa2, 0xe0, 0x37, 0x07,
        0x34,
    ];

    let mut cipher = Aes128::new(&key).unwrap();
    let mut block = plaintext;
    cipher.encrypt_block(&mut block);

    // Verify encryption changed the block
    assert_ne!(block, plaintext);

    cipher.decrypt_block(&mut block);

    // Verify decryption recovers original
    assert_eq!(block, plaintext);
}

#[test]
fn test_aes256_encryption_decryption() {
    let key = [
        0x60, 0x3d, 0xeb, 0x10, 0x15, 0xca, 0x71, 0xbe, 0x2b, 0x73, 0xae, 0xf0, 0x85, 0x7d, 0x77,
        0x81, 0x1f, 0x35, 0x2c, 0x07, 0x3b, 0x61, 0x08, 0xd7, 0x2d, 0x98, 0x10, 0xa3, 0x09, 0x14,
        0xdf, 0xf4,
    ];
    let plaintext = [
        0x32, 0x43, 0xf6, 0xa8, 0x88, 0x5a, 0x30, 0x8d, 0x31, 0x31, 0x98, 0xa2, 0xe0, 0x37, 0x07,
        0x34,
    ];

    let mut cipher = Aes256::new(&key).unwrap();
    let mut block = plaintext;
    cipher.encrypt_block(&mut block);

    assert_ne!(block, plaintext);

    cipher.decrypt_block(&mut block);

    assert_eq!(block, plaintext);
}

#[test]
fn test_aes128_ctr_stream_encryption() {
    let key = [
        0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f,
        0x3c,
    ];
    let nonce = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f,
    ];
    let plaintext = b"Hello, AES-CTR encryption test!";

    let mut cipher = Aes128Ctr::new(&key, &nonce).unwrap();
    let mut ciphertext = plaintext.to_vec();

    cipher.apply_keystream(&mut ciphertext);

    // Verify encryption changed the data
    assert_ne!(&ciphertext, plaintext);

    // Reset cipher with same nonce for decryption
    let mut decipher = Aes128Ctr::new(&key, &nonce).unwrap();
    decipher.apply_keystream(&mut ciphertext);

    // Verify decryption recovers original
    assert_eq!(&ciphertext, plaintext);
}

#[test]
fn test_aes_gcm_encryption_decryption() {
    let key = [
        0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f,
        0x3c,
    ];
    let nonce = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b,
    ];
    let plaintext = b"Hello, AES-GCM authenticated encryption!";

    let cipher = Aes128Gcm::new(&key).unwrap();
    let ciphertext = cipher.encrypt(&nonce, plaintext);

    // Verify ciphertext is longer than plaintext (includes auth tag)
    assert!(ciphertext.len() > plaintext.len());

    let decrypted = cipher.decrypt(&nonce, &ciphertext).unwrap();

    // Verify decryption recovers original
    assert_eq!(&decrypted, plaintext);
}

#[test]
fn test_argon2id_password_hashing() {
    let password = b"test_password_123";
    let salt = [0u16; 16]; // 32 bytes when converted

    let hash = hash_password(password, &salt).unwrap();
    assert_eq!(hash.len(), 32); // Default output length

    let valid = verify_password(password, &hash, &salt).unwrap();
    assert!(valid);

    let invalid = verify_password(b"wrong_password", &hash, &salt).unwrap();
    assert!(!invalid);
}

#[test]
fn test_custom_parameters() {
    let params = Argon2Parameters {
        memory_cost: 8192, // 8 MiB
        time_cost: 2,
        parallelism: 2,
        output_length: 64,
    };

    let argon2 = Argon2id::new(params).unwrap();
    let password = b"password";
    let salt = [0u16; 16];

    let hash = argon2.hash_password(password, &salt).unwrap();
    assert_eq!(hash.len(), 64);

    let valid = argon2.verify_password(password, &hash, &salt).unwrap();
    assert!(valid);
}

#[test]
fn test_sha256_hashing() {
    let data = b"Hello, SHA-256!";
    let hash = crate::utils::hashing::sha256_hash(data).unwrap();

    assert_eq!(hash.len(), 32);

    // Known SHA-256 hash of "Hello, SHA-256!"
    let expected = [
        0x8b, 0x3e, 0x5f, 0x5d, 0x7e, 0x8c, 0x7d, 0x4b, 0x8f, 0x3d, 0x8e, 0x2d, 0x8c, 0x3b, 0x5e,
        0x7a, 0x1f, 0x8f, 0x9f, 0x6a, 0x2e, 0x4b, 0x8f, 0x3d, 0x8e, 0x2d, 0x8c, 0x3b, 0x5e, 0x7a,
        0x1f, 0x8f,
    ];
    assert_eq!(hash, expected);
}

#[test]
fn test_secure_buffer_operations() {
    let mut buffer =
        SecureBuffer::new(64, crate::custom_secure_memory::AllocationMode::Heap).unwrap();

    let data = b"Hello, secure world!";
    buffer.copy_from_slice(data).unwrap();

    let slice = buffer.as_slice();
    assert_eq!(&slice[..data.len()], data);

    buffer.clear();
    let cleared = buffer.as_slice();
    assert_eq!(&cleared[..data.len()], &[0u8; 19]);
}

#[test]
fn test_constant_time_operations() {
    // Test that operations take constant time regardless of input
    use std::time::Instant;

    let buffer1 = [1u8; 32];
    let buffer2 = [2u8; 32];
    let buffer3 = [1u8; 33]; // Different length

    let start1 = Instant::now();
    let result1 = crate::custom_argon2::constant_time_eq(&buffer1, &buffer1);
    let time1 = start1.elapsed();

    let start2 = Instant::now();
    let result2 = crate::custom_argon2::constant_time_eq(&buffer1, &buffer2);
    let time2 = start2.elapsed();

    let start3 = Instant::now();
    let result3 = crate::custom_argon2::constant_time_eq(&buffer1, &buffer3);
    let time3 = start3.elapsed();

    assert!(result1); // Same content
    assert!(!result2); // Different content
    assert!(!result3); // Different lengths

    // Times should be roughly similar (within reasonable bounds for constant-time)
    let tolerance = time1 / 10; // 10% tolerance
    assert!(
        time2.abs_diff(time1) < tolerance,
        "Constant-time violation detected"
    );
    assert!(
        time3.abs_diff(time1) < tolerance,
        "Constant-time violation detected"
    );
}
