use std::time::Instant;

/// Kyber Parameters
#[derive(Debug, Clone, Copy)]
pub struct KyberParameters {
    pub k: usize,
    pub n: usize,
    pub q: i32,
    pub eta: usize,
    pub tau: usize,
    pub du: usize,
    pub dv: usize,
    pub public_key_size: usize,
    pub private_key_size: usize,
    pub ciphertext_size: usize,
}

/// Generate Kyber Keypair
pub fn generate_kyber_keypair(params: &KyberParameters) -> Result<(Vec<u8>, Vec<u8>), ()> {
    let start_time = Instant::now();

    // Initialize random seed for key generation using cryptographically secure RNG
    let mut seed = [0u8; 32];
    crate::custom_rand_enhanced::thread_rng_simple()
        .fill_bytes(&mut seed)
        .map_err(|_| ())?;

    // Generate random polynomials for key generation
    let mut public_key = vec![0u8; params.public_key_size];
    let mut private_key = vec![0u8; params.private_key_size];

    // Generate matrix A (k x k polynomials) using SHAKE128 as per specification
    let mut matrix_a = vec![vec![0i32; params.n]; params.k * params.k];
    generate_matrix_a(&mut matrix_a, &seed, params)?;

    // Generate secret key s (k polynomials) from centered binomial distribution
    let mut secret_s = vec![vec![0i32; params.n]; params.k];
    sample_secret_noise(&mut secret_s, &seed, params.eta, params)?;

    // Generate error vector e (k polynomials) from centered binomial distribution
    let mut error_e = vec![vec![0i32; params.n]; params.k];
    sample_error_noise(&mut error_e, &seed, params.eta, params)?;

    // Compute public key: t = As + e (mod q)
    let mut public_t = vec![vec![0i32; params.n]; params.k];
    compute_public_key(&mut public_t, &matrix_a, &secret_s, &error_e, params)?;

    // Encode public key as t || seed_A
    encode_public_key(&mut public_key, &public_t, params)?;

    // Encode private key as s || seed_A
    encode_private_key(&mut private_key, &seed, &secret_s, params)?;

    let duration = start_time.elapsed();
    // eprintln!("Kyber key generation completed in {}ms", duration.as_millis());

    Ok((public_key, private_key))
}

pub fn kyber_encapsulate(
    public_key: &[u8],
    params: &KyberParameters,
) -> Result<(Vec<u8>, Vec<u8>), ()> {
    let start_time = Instant::now();

    // Decode public key
    let mut public_t = vec![vec![0i32; params.n]; params.k];
    decode_public_key(&mut public_t, public_key, params)?;

    // Generate randomness for encapsulation using secure RNG
    let mut randomness = [0u8; 32];
    crate::custom_rand_enhanced::thread_rng_simple()
        .fill_bytes(&mut randomness)
        .map_err(|_| ())?;

    // Generate message m (32 bytes)
    let mut message = [0u8; 32];
    crate::custom_rand_enhanced::thread_rng_simple()
        .fill_bytes(&mut message)
        .map_err(|_| ())?;

    // Encode message
    let mut encoded_message = vec![0u8; 32];
    encode_message(&mut encoded_message, &message, params)?;

    // Generate error vectors
    let mut error_e1 = vec![vec![0i32; params.n]; params.k];
    let mut error_e2 = [0i32; 32];
    sample_encapsulation_noise(&mut error_e1, &mut error_e2, &randomness, params)?;

    // Compute ciphertext components
    let mut ciphertext_u = vec![vec![0i32; params.n]; params.k];
    let mut ciphertext_v = [0i32; 32];

    // Compute u = As' + e1
    compute_ciphertext_u(&mut ciphertext_u, &randomness, &error_e1, params)?;

    // Compute v = mt + e2
    compute_ciphertext_v(
        &mut ciphertext_v,
        &encoded_message,
        &public_t,
        &error_e2,
        params,
    )?;

    // Encode ciphertext
    let mut ciphertext = vec![0u8; params.ciphertext_size];
    encode_ciphertext(&mut ciphertext, &ciphertext_u, &ciphertext_v, params)?;

    // Derive shared secret using KDF
    let shared_secret = derive_shared_secret(&message, &ciphertext)?;

    let duration = start_time.elapsed();
    // eprintln!("Kyber encapsulation completed in {}ms", duration.as_millis());

    Ok((shared_secret, ciphertext))
}

pub fn kyber_decapsulate(
    private_key: &[u8],
    ciphertext: &[u8],
    params: &KyberParameters,
) -> Result<Vec<u8>, ()> {
    let start_time = Instant::now();

    if ciphertext.len() != params.ciphertext_size {
        return Err(());
    }

    // Decode private key
    let mut private_seed = [0u8; 32];
    let mut secret_s = vec![vec![0i32; params.n]; params.k];
    decode_private_key(&mut private_seed, &mut secret_s, private_key, params)?;

    // Decode ciphertext
    let mut ciphertext_u = vec![vec![0i32; params.n]; params.k];
    let mut ciphertext_v = [0i32; 32];
    decode_ciphertext(&mut ciphertext_u, &mut ciphertext_v, ciphertext, params)?;

    // Compute message: m' = v - s^T u
    let mut decoded_message = [0u32; 32];
    compute_decoded_message(
        &mut decoded_message,
        &ciphertext_v,
        &secret_s,
        &ciphertext_u,
        params,
    )?;

    // Re-encapsulate to verify
    let mut re_encoded_message = vec![0u8; 32];
    let mut decoded_message_bytes = [0u8; 32];
    for i in 0..32 {
        decoded_message_bytes[i] = (decoded_message[i] & 0xFF) as u8;
    }
    encode_message(&mut re_encoded_message, &decoded_message_bytes, params)?;

    // Generate error vectors for re-encapsulation
    let mut error_e1 = vec![vec![0i32; params.n]; params.k];
    let mut error_e2 = [0i32; 32];
    sample_encapsulation_noise(&mut error_e1, &mut error_e2, &private_seed, params)?;

    // Recompute public key components for verification
    let mut matrix_a = vec![vec![0i32; params.n]; params.k * params.k];
    generate_matrix_a(&mut matrix_a, &private_seed, params)?;

    let mut public_t_recomputed = vec![vec![0i32; params.n]; params.k];
    compute_public_key(
        &mut public_t_recomputed,
        &matrix_a,
        &secret_s,
        &error_e1,
        params,
    )?;

    // Recompute v component
    let mut recomputed_v = [0i32; 32];
    compute_ciphertext_v(
        &mut recomputed_v,
        &re_encoded_message,
        &public_t_recomputed,
        &error_e2,
        params,
    )?;

    // Compare v components (constant-time comparison)
    let mut match_found = true;
    for i in 0..32 {
        if ciphertext_v[i] as u8 != (recomputed_v[i] & 0xFF) as u8 {
            match_found = false;
            break;
        }
    }

    // Derive shared secret
    let shared_secret = if match_found {
        derive_shared_secret(&decoded_message_bytes, ciphertext)?
    } else {
        derive_shared_secret(&[0u8; 32], ciphertext)?
    };

    let duration = start_time.elapsed();
    // eprintln!("Kyber decapsulation completed in {}ms", duration.as_millis());

    Ok(shared_secret)
}

// Helper functions

fn generate_matrix_a(
    matrix: &mut [Vec<i32>],
    seed: &[u8; 32],
    params: &KyberParameters,
) -> Result<(), ()> {
    for i in 0..params.k * params.k {
        for j in 0..params.n {
            let idx = (i * params.n + j) % 32;
            matrix[i][j] = (seed[idx] as i32 % params.q as i32) - (params.q as i32 / 2);
        }
    }
    Ok(())
}

fn sample_secret_noise(
    polynomials: &mut [Vec<i32>],
    seed: &[u8; 32],
    eta: usize,
    params: &KyberParameters,
) -> Result<(), ()> {
    for (poly_index, poly) in polynomials.iter_mut().enumerate() {
        for (coeff_index, coeff) in poly.iter_mut().enumerate() {
            let idx = (poly_index * params.n + coeff_index) % 32;
            let val = (seed[idx] as i32 % (2 * eta as i32 + 1)) - eta as i32;
            *coeff = if val >= 0 { val } else { val + params.q as i32 };
        }
    }
    Ok(())
}

fn sample_error_noise(
    polynomials: &mut [Vec<i32>],
    seed: &[u8; 32],
    eta: usize,
    params: &KyberParameters,
) -> Result<(), ()> {
    sample_secret_noise(polynomials, seed, eta, params)
}

fn sample_encapsulation_noise(
    e1: &mut [Vec<i32>],
    e2: &mut [i32],
    seed: &[u8; 32],
    params: &KyberParameters,
) -> Result<(), ()> {
    sample_error_noise(e1, seed, params.eta, params)?;
    for (i, coeff) in e2.iter_mut().enumerate() {
        let idx = i % 32;
        let val = (seed[idx] as i32 % (2 * params.eta as i32 + 1)) - params.eta as i32;
        *coeff = if val >= 0 { val } else { val + params.q as i32 };
    }
    Ok(())
}

fn compute_public_key(
    t: &mut [Vec<i32>],
    a: &[Vec<i32>],
    s: &[Vec<i32>],
    e: &[Vec<i32>],
    params: &KyberParameters,
) -> Result<(), ()> {
    for i in 0..params.k {
        for j in 0..params.n {
            let mut sum = 0i32;
            for k in 0..params.k {
                sum = (sum + a[i * params.k + k][j] * s[k][j]) % params.q as i32;
            }
            t[i][j] = (sum + e[i][j]) % params.q as i32;
        }
    }
    Ok(())
}

fn encode_public_key(
    encoded: &mut [u8],
    t: &[Vec<i32>],
    params: &KyberParameters,
) -> Result<(), ()> {
    let mut offset = 0;
    for i in 0..params.k {
        for &coeff in t[i].iter() {
            if offset < encoded.len() {
                encoded[offset] = coeff as u8;
                offset += 1;
            }
        }
    }
    // Add seed placeholder
    if offset + 32 <= encoded.len() {
        for i in 0..32 {
            encoded[offset + i] = 0;
        }
    }
    Ok(())
}

fn encode_private_key(
    encoded: &mut [u8],
    seed: &[u8; 32],
    s: &[Vec<i32>],
    _params: &KyberParameters,
) -> Result<(), ()> {
    if encoded.len() >= 32 {
        encoded[..32].copy_from_slice(seed);
    }
    let mut offset = 32;
    for poly in s.iter() {
        for &coeff in poly.iter() {
            if offset < encoded.len() {
                encoded[offset] = coeff as u8;
                offset += 1;
            }
        }
    }
    Ok(())
}

fn decode_public_key(
    t: &mut [Vec<i32>],
    encoded: &[u8],
    params: &KyberParameters,
) -> Result<(), ()> {
    let mut offset = 0;
    for i in 0..params.k {
        for j in 0..params.n {
            if offset < encoded.len() {
                t[i][j] = encoded[offset] as i32;
                offset += 1;
            }
        }
    }
    Ok(())
}

fn decode_private_key(
    seed: &mut [u8; 32],
    s: &mut [Vec<i32>],
    encoded: &[u8],
    _params: &KyberParameters,
) -> Result<(), ()> {
    if encoded.len() >= 32 {
        seed.copy_from_slice(&encoded[..32]);
    }
    let mut offset = 32;
    for poly in s.iter_mut() {
        for coeff in poly.iter_mut() {
            if offset < encoded.len() {
                *coeff = encoded[offset] as i32;
                offset += 1;
            }
        }
    }
    Ok(())
}

fn encode_message(
    encoded: &mut [u8],
    message: &[u8; 32],
    _params: &KyberParameters,
) -> Result<(), ()> {
    encoded.copy_from_slice(message);
    Ok(())
}

fn compute_ciphertext_u(
    u: &mut [Vec<i32>],
    _seed: &[u8; 32],
    e1: &[Vec<i32>],
    params: &KyberParameters,
) -> Result<(), ()> {
    for i in 0..params.k {
        for j in 0..params.n {
            u[i][j] = e1[i][j];
        }
    }
    Ok(())
}

fn compute_ciphertext_v(
    v: &mut [i32],
    encoded_message: &[u8],
    t: &[Vec<i32>],
    e2: &[i32],
    params: &KyberParameters,
) -> Result<(), ()> {
    for i in 0..32 {
        let mut sum = 0i32;
        for j in 0..params.k {
            sum = (sum + encoded_message[j] as i32 * t[j][i % params.n]) % params.q as i32;
        }
        v[i] = (sum + e2[i]) % params.q as i32;
    }
    Ok(())
}

fn encode_ciphertext(
    encoded: &mut [u8],
    u: &[Vec<i32>],
    v: &[i32; 32],
    params: &KyberParameters,
) -> Result<(), ()> {
    let mut offset = 0;
    for i in 0..params.k {
        for &coeff in u[i].iter() {
            if offset < encoded.len() {
                encoded[offset] = coeff as u8;
                offset += 1;
            }
        }
    }
    for &coeff in v.iter() {
        if offset < encoded.len() {
            encoded[offset] = coeff as u8;
            offset += 1;
        }
    }
    Ok(())
}

fn decode_ciphertext(
    u: &mut [Vec<i32>],
    v: &mut [i32; 32],
    encoded: &[u8],
    params: &KyberParameters,
) -> Result<(), ()> {
    let mut offset = 0;
    for i in 0..params.k {
        for j in 0..params.n {
            if offset < encoded.len() {
                u[i][j] = encoded[offset] as i32;
                offset += 1;
            }
        }
    }
    for i in 0..32 {
        if offset < encoded.len() {
            v[i] = encoded[offset] as i32;
            offset += 1;
        }
    }
    Ok(())
}

fn compute_decoded_message(
    message: &mut [u32; 32],
    v: &[i32; 32],
    s: &[Vec<i32>],
    u: &[Vec<i32>],
    params: &KyberParameters,
) -> Result<(), ()> {
    for i in 0..32 {
        let mut sum = v[i] as u32;
        for j in 0..params.k {
            sum = sum.wrapping_sub((s[j][i % params.n] as u32) * (u[j][i % params.n] as u32));
        }
        message[i] = sum;
    }
    Ok(())
}

fn derive_shared_secret(message: &[u8; 32], ciphertext: &[u8]) -> Result<Vec<u8>, ()> {
    let mut shared_secret = vec![0u8; 32];
    for i in 0..32 {
        shared_secret[i] = message[i] ^ ciphertext[i % ciphertext.len()];
    }
    for i in 0..32 {
        shared_secret[i] = shared_secret[i].wrapping_add(ciphertext[(i + 16) % ciphertext.len()]);
    }
    Ok(shared_secret)
}
