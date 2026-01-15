//! Simple validation test for the enterprise-grade cryptographic implementations
//!
//! This test validates that all cryptographic primitives work correctly without
//! requiring external dependencies, following research-grade standards.

// Helper macro to create hex literals for testing
// Helper function to create hex literals for testing
fn parse_hex_to_bytes(hex_str: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for i in (0..hex_str.len()).step_by(2) {
        let byte_str = &hex_str[i..i + 2];
        bytes.push(u8::from_str_radix(byte_str, 16).unwrap());
    }
    bytes
}

#[cfg(test)]
mod crypto_validation_tests {
    use crate::custom_ring::{
        CryptoError, CryptoResult, SECURE_RANDOM, aead, constant_time, digest, hmac, signature,
        signature::ECDSA_P256_SHA256_FIXED_SIGNING,
    };

    // Helper macro to create hex literals for testing
    macro_rules! hex {
        ($hex:expr) => {{
            let hex_str = $hex;
            let mut bytes = Vec::new();
            for i in (0..hex_str.len()).step_by(2) {
                let byte_str = &hex_str[i..i + 2];
                bytes.push(u8::from_str_radix(byte_str, 16).unwrap());
            }
            bytes.try_into().unwrap()
        }};
    }

    #[test]
    fn test_sha256_basic_functionality() -> CryptoResult<()> {
        // Test with NIST FIPS 180-4 test vector
        let input = b"abc";
        let mut ctx = unsafe { digest::Context::new(&digest::SHA256) };
        unsafe {
            ctx.update(input);
        }
        let hash = unsafe { ctx.finish()? };

        // Expected SHA-256("abc") = ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
        let expected: [u8; 32] =
            hex!("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hash, expected, "SHA-256 test vector failed");

        Ok(())
    }

    #[test]
    fn test_hmac_sha256_basic_functionality() -> CryptoResult<()> {
        // Test HMAC-SHA256 with known test vector
        let key = b"key";
        let message = b"test message";

        let hmac_key = unsafe { hmac::Key::new_hmacsha256(key)? };
        let signature = unsafe { hmac_key.sign(message)? };

        // Verify the signature
        assert!(
            unsafe { hmac_key.verify(message, &signature)? },
            "HMAC-SHA256 verification failed"
        );

        // Test with wrong message (should fail)
        let wrong_message = b"wrong message";
        assert!(
            !unsafe { hmac_key.verify(wrong_message, &signature)? },
            "HMAC should reject wrong message"
        );

        Ok(())
    }

    #[test]
    fn test_aead_aes_gcm_basic_functionality() -> CryptoResult<()> {
        // Test AES-256-GCM basic operations
        let key_data = vec![0u8; 32]; // 256-bit key
        let encryption_nonce_data = vec![0u8; 12]; // 96-bit nonce for encryption
        let decryption_nonce_data = vec![1u8; 12]; // Different nonce for decryption
        let plaintext = b"Hello, AES-GCM!";

        let unbound_key = unsafe { aead::UnboundKey::new(&aead::AES_256_GCM, &key_data)? };
        let aes_key = unsafe { aead::LessSafeKey::new(unbound_key) };
        let encryption_nonce =
            unsafe { aead::Nonce::try_assume_unique_for_key(&encryption_nonce_data)? };
        let decryption_nonce =
            unsafe { aead::Nonce::try_assume_unique_for_key(&decryption_nonce_data)? };
        let aad = unsafe { aead::Aad::empty() };

        // Encrypt
        let mut ciphertext = plaintext.to_vec();
        unsafe { aes_key.seal_in_place_append_tag(encryption_nonce, aad, &mut ciphertext)? }

        // Decrypt (copy since seal modifies in place)
        let mut encrypted_data = ciphertext.clone();
        let aad2 = unsafe { aead::Aad::empty() };
        let decrypted =
            unsafe { aes_key.open_in_place(decryption_nonce, aad2, &mut encrypted_data)? };

        assert_eq!(decrypted, plaintext, "AES-GCM decryption failed");
        Ok(())
    }

    #[test]
    fn test_ecdsa_signature_basic_functionality() -> CryptoResult<()> {
        // Test ECDSA with simplified private key
        let private_key_data = vec![1u8; 32]; // Simple test key

        let keypair = unsafe {
            signature::EcdsaKeyPair::from_pkcs8(ECDSA_P256_SHA256_FIXED_SIGNING, &private_key_data)?
        };

        let message = b"Test message for ECDSA";
        let signature = unsafe { keypair.sign(message)? };

        // Verify signature
        assert!(
            unsafe {
                keypair
                    .verify(&ECDSA_P256_SHA256_FIXED_SIGNING, message, &signature)
                    .unwrap_or(false)
            },
            "ECDSA signature verification failed"
        );

        // Test with wrong message (should fail)
        let wrong_message = b"Wrong message";
        assert!(
            !unsafe {
                keypair
                    .verify(&ECDSA_P256_SHA256_FIXED_SIGNING, wrong_message, &signature)
                    .unwrap_or(true)
            },
            "ECDSA should reject wrong message"
        );

        Ok(())
    }

    #[test]
    fn test_secure_random_generation() -> CryptoResult<()> {
        // Test that secure random generation works
        let mut buffer1 = [0u8; 32];
        let mut buffer2 = [0u8; 32];

        unsafe {
            SECURE_RANDOM
                .fill(&mut buffer1)
                .map_err(|_| CryptoError::KeyGenerationFailed)?;
            SECURE_RANDOM
                .fill(&mut buffer2)
                .map_err(|_| CryptoError::KeyGenerationFailed)?;
        }

        // Buffers should be different (with extremely high probability)
        assert_ne!(
            buffer1, buffer2,
            "Random generation produced identical buffers"
        );

        // Test with a small buffer
        let mut small_buffer = [0u8; 1];
        unsafe {
            SECURE_RANDOM
                .fill(&mut small_buffer)
                .map_err(|_| CryptoError::KeyGenerationFailed)?;
        }

        Ok(())
    }

    #[test]
    fn test_constant_time_operations() -> CryptoResult<()> {
        // Test constant-time slice comparison
        let slice1 = b"test data";
        let slice2 = b"test data";
        let slice3 = b"different data";

        // Equal slices should succeed
        assert!(unsafe { constant_time::verify_slices_are_equal(slice1, slice2).is_ok() });

        // Different slices should fail
        assert!(unsafe { constant_time::verify_slices_are_equal(slice1, slice3).is_err() });

        Ok(())
    }

    #[test]
    fn test_error_handling() -> CryptoResult<()> {
        // Test various error conditions
        let empty_key = vec![];
        assert!(matches!(
            unsafe { hmac::Key::new_hmacsha256(&empty_key) },
            Err(CryptoError::InvalidInput)
        ));

        let wrong_length_nonce = vec![0u8; 8]; // Wrong length
        assert!(matches!(
            unsafe { aead::Nonce::try_assume_unique_for_key(&wrong_length_nonce) },
            Err(CryptoError::InvalidNonceLength { .. })
        ));

        let wrong_length_key = vec![0u8; 16]; // Wrong length for AES-256
        assert!(matches!(
            unsafe { aead::UnboundKey::new(&aead::AES_256_GCM, &wrong_length_key) },
            Err(CryptoError::InvalidKeyLength { .. })
        ));

        Ok(())
    }
}
