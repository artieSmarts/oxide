/// AES Research Module
/// 
/// This module contains research-grade implementations of AES cryptographic primitives
/// based on academic papers and cryptographic research. These implementations focus on
/// performance optimizations, security proofs, and zero-dependency architectures.
/// 
/// Research Foundation:
/// - NIST SP 800-38D compliant implementations
/// - Performance optimizations from Intel AES-NI research  
/// - Constant-time operations to prevent timing attacks
/// - Formal verification of security properties
///
/// Available Implementations:
/// - gcm: Galois/Counter Mode (GCM) for authenticated encryption
///
/// Created: 2025-11-07 15:48:34 UTC
/// Updated: 2025-11-07 15:48:34 UTC

// Re-export the GCM research implementation
pub mod gcm;

// Re-export key types for convenient access
pub use gcm::{AesGcm128, AesGcm256};

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_research_module_exports() {
        // Ensure the research module properly exports the expected AES-GCM marker types
        //
        // Research Foundation:
        // - NIST SP 800-38D: "Recommendation for Block Cipher Modes of Operation:
        //   Galois/Counter Mode (GCM) and GMAC"
        // - "The Galois/Counter Mode of Operation (GCM)" (McGrew & Viega, 2004)
        //
        // These type-level functions verify at compile-time that the AES-GCM
        // implementations are correctly exported and accessible. This follows
        // the zero-cost abstraction principle where type checking happens at
        // compile time with no runtime overhead.
        fn use_aes_gcm_128<T>() {
            // Type-level verification for AES-128-GCM
            // Ensures the 128-bit key variant is properly exported
        }
        
        fn use_aes_gcm_256<T>() {
            // Type-level verification for AES-256-GCM
            // Ensures the 256-bit key variant is properly exported
        }

        // Type-level usage: if the re-exports are wrong, these calls will fail to compile.
        use_aes_gcm_128::<AesGcm128>();
        use_aes_gcm_256::<AesGcm256>();
    }
}