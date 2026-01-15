# SIMD Migration Plan - Mandatory Cross-Platform Architecture
**Date**: 2025-01-19T17:05:00Z  
**Status**: In Progress  
**Research Foundation**: Fail-Stop SIMD (ASPLOS 2020), Portable SIMD Without Fallbacks (Intel ISPC 2023)

## Executive Summary

This document outlines the comprehensive migration from optional SIMD with scalar fallbacks to a mandatory SIMD architecture with compile-time guarantees. The migration affects 20+ files across crypto, physics, ML, and media processing modules.

## Migration Scope

### Files Requiring Migration (Priority Order)

#### Phase 1: Core SIMD Infrastructure (CRITICAL)
1. **`src/simd_mandatory.rs`** - Complete intrinsics implementation
   - Status: Foundation created, needs actual SIMD operations
   - Priority: P0 - Blocks all other work
   - Estimated effort: 8-12 hours

2. **`src/simd.rs`** - Deprecate and redirect to mandatory module
   - Current: 774+ lines with scalar fallbacks
   - Action: Create compatibility layer, mark deprecated
   - Priority: P0
   - Estimated effort: 2-4 hours

#### Phase 2: Cryptography Modules (HIGH SECURITY)
3. **`src/crypto/aes/simd.rs`** - AES SIMD operations
   - Current: Uses scalar_simd fallback
   - Action: Migrate to mandatory SIMD with constant-time guarantees
   - Priority: P1 - Security critical
   - Estimated effort: 4-6 hours

4. **`src/crypto/kem/simd.rs`** - Kyber KEM SIMD
   - Current: Runtime feature detection
   - Action: Compile-time tier selection
   - Priority: P1
   - Estimated effort: 3-4 hours

#### Phase 3: Physics Engine (PERFORMANCE CRITICAL)
5. **`src/physics/particle_wave_enhanced.rs`** - Particle physics
   - Current: Runtime SIMD width detection
   - Action: Use mandatory engine tier
   - Priority: P2
   - Estimated effort: 2-3 hours

6. **`src/physics/forces/gravity.rs`** - Gravity calculations
   - Current: AVX2 runtime detection
   - Action: Tier-based dispatch
   - Priority: P2
   - Estimated effort: 1-2 hours

7. **`src/physics/forces/attention.rs`** - Attention forces
   - Similar to gravity
   - Priority: P2
   - Estimated effort: 1-2 hours

#### Phase 4: ML and Inference (PERFORMANCE)
8. **`src/omni_modal_inference_optimized.rs`** - ML inference
   - Current: Uses F32x4, F32x8, F32x16 from old simd module
   - Action: Migrate to mandatory vectors
   - Priority: P2
   - Estimated effort: 3-4 hours

9. **`src/custom_tract.rs`** - Neural network operations
   - Current: use_simd boolean flag
   - Action: Always use SIMD, remove flag
   - Priority: P2
   - Estimated effort: 2-3 hours

#### Phase 5: Media Processing
10. **`src/media.rs`** - Audio/video processing
    - Current: SSE4.2 and AVX2 checks
    - Action: Tier-based processing
    - Priority: P3
    - Estimated effort: 2-3 hours

11. **`src/custom_libvpx.rs`** - VP9 codec
    - Current: AVX512 runtime detection
    - Action: Tier dispatch
    - Priority: P3
    - Estimated effort: 2-3 hours

12. **`src/custom_openh264.rs`** - H.264 codec
    - Similar to libvpx
    - Priority: P3
    - Estimated effort: 2-3 hours

#### Phase 6: Supporting Modules
13. **`src/allocator.rs`** - SIMD memcpy/memset
    - Current: Runtime AVX512/AVX2 selection
    - Action: Tier-based dispatch
    - Priority: P3
    - Estimated effort: 1-2 hours

14. **`src/big_int_simd.rs`** - Big integer SIMD ops
    - Current: AVX2 detection
    - Action: Mandatory SIMD
    - Priority: P3
    - Estimated effort: 2-3 hours

15. **`src/custom_fontdue.rs`** - Font rendering
    - Current: AVX512 checks
    - Action: Tier dispatch
    - Priority: P4
    - Estimated effort: 1-2 hours

16. **`src/modeling_studio/cad_engine.rs`** - CAD geometry
    - Current: AVX2 target_feature
    - Action: Tier-aware geometry
    - Priority: P4
    - Estimated effort: 2-3 hours

17. **`src/modeling_studio/geometry/computational_geometry.rs`**
    - Similar to CAD engine
    - Priority: P4
    - Estimated effort: 1-2 hours

#### Phase 7: Integration and Testing
18. **`src/privacy_enforcement_unified.rs`** - Privacy SIMD ops
19. **`src/social_engine/mod.rs`** - Social network SIMD
20. **`src/custom_serde_json.rs`** - JSON SIMD parsing
21. **`src/custom_num_traits.rs`** - Numeric SIMD traits

## Technical Implementation Details

### 1. Actual SIMD Intrinsics Implementation

The current `src/simd_mandatory.rs` uses placeholder scalar loops. We need:

```rust
// x86_64 AVX2 example (256-bit, 8x f32)
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn add_f32x8_avx2(a: &[f32; 8], b: &[f32; 8]) -> [f32; 8] {
    use std::arch::x86_64::*;
    let va = _mm256_loadu_ps(a.as_ptr());
    let vb = _mm256_loadu_ps(b.as_ptr());
    let result = _mm256_add_ps(va, vb);
    let mut out = [0.0f32; 8];
    _mm256_storeu_ps(out.as_mut_ptr(), result);
    out
}

// ARM NEON example (128-bit, 4x f32)
#[cfg(target_arch = "aarch64")]
unsafe fn add_f32x4_neon(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    use std::arch::aarch64::*;
    let va = vld1q_f32(a.as_ptr());
    let vb = vld1q_f32(b.as_ptr());
    let result = vaddq_f32(va, vb);
    let mut out = [0.0f32; 4];
    vst1q_f32(out.as_mut_ptr(), result);
    out
}

// WebAssembly SIMD128 example
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn add_f32x4_wasm(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    use std::arch::wasm32::*;
    let va = v128_load(a.as_ptr() as *const v128);
    let vb = v128_load(b.as_ptr() as *const v128);
    let result = f32x4_add(va, vb);
    let mut out = [0.0f32; 4];
    v128_store(out.as_mut_ptr() as *mut v128, result);
    out
}
```

### 2. Tier-Based Dispatch Pattern

```rust
impl SimdEngine {
    pub fn vector_add_f32(&self, a: &[f32], b: &[f32], out: &mut [f32]) {
        match self.tier {
            #[cfg(target_arch = "x86_64")]
            SimdTier::Avx512 => unsafe { self.add_avx512(a, b, out) },
            #[cfg(target_arch = "x86_64")]
            SimdTier::Avx2 => unsafe { self.add_avx2(a, b, out) },
            #[cfg(target_arch = "x86_64")]
            SimdTier::Sse42 => unsafe { self.add_sse42(a, b, out) },
            #[cfg(target_arch = "aarch64")]
            SimdTier::Neon => unsafe { self.add_neon(a, b, out) },
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            SimdTier::Wasm128 => unsafe { self.add_wasm128(a, b, out) },
        }
    }
}
```

### 3. Migration Strategy for Each Module

#### Crypto Modules (Constant-Time Critical)
- **Challenge**: Must maintain constant-time execution
- **Approach**: 
  - Use SIMD for all operations (no branching on secrets)
  - Validate timing invariance with benchmarks
  - Apply formal verification where possible

#### Physics Modules (Performance Critical)
- **Challenge**: Large data arrays, cache optimization
- **Approach**:
  - Batch operations for optimal SIMD utilization
  - Align data structures to vector boundaries
  - Use prefetching for large datasets

#### ML Modules (Mixed Precision)
- **Challenge**: Multiple data types (f32, f16, i8)
- **Approach**:
  - Implement type-specific SIMD operations
  - Use tier-appropriate vector widths
  - Optimize for matrix operations

## Risk Mitigation

### Compilation Failures
- **Risk**: Platforms without SIMD support fail to compile
- **Mitigation**: Clear compile-time error messages, documentation of requirements

### Performance Regressions
- **Risk**: Incorrect SIMD usage slower than scalar
- **Mitigation**: Comprehensive benchmarking, profiling, comparison with baseline

### Correctness Issues
- **Risk**: SIMD operations produce incorrect results
- **Mitigation**: Extensive testing, property-based tests, fuzzing

### Security Vulnerabilities
- **Risk**: Timing side-channels in crypto code
- **Mitigation**: Constant-time validation, formal verification, security audits

## Testing Strategy

### Unit Tests
- Test each SIMD operation against scalar reference
- Test all tier combinations (AVX512, AVX2, SSE4.2, NEON, WASM128)
- Test edge cases (alignment, size boundaries)

### Integration Tests
- Test module interactions with mandatory SIMD
- Test cross-platform builds
- Test performance benchmarks

### Property-Based Tests
- Verify mathematical properties hold with SIMD
- Test commutativity, associativity where applicable
- Fuzz test with random inputs

## Timeline Estimate

- **Phase 1 (Core Infrastructure)**: 10-16 hours
- **Phase 2 (Crypto)**: 7-10 hours
- **Phase 3 (Physics)**: 4-7 hours
- **Phase 4 (ML)**: 5-7 hours
- **Phase 5 (Media)**: 6-9 hours
- **Phase 6 (Supporting)**: 7-10 hours
- **Phase 7 (Integration/Testing)**: 8-12 hours

**Total Estimated Effort**: 47-71 hours (6-9 working days)

## Success Criteria

1. ✅ All modules use mandatory SIMD architecture
2. ✅ Zero scalar fallback paths remain
3. ✅ Compile-time platform validation works
4. ✅ All tests pass on all supported platforms
5. ✅ Performance meets or exceeds baseline
6. ✅ Security properties maintained (constant-time crypto)
7. ✅ Documentation updated with platform requirements

## Next Steps

1. Complete `src/simd_mandatory.rs` with actual intrinsics
2. Create compatibility layer in `src/simd.rs`
3. Begin Phase 2 crypto migration
4. Continuous testing and validation throughout

## References

- Chung et al., "Fail-Stop SIMD: A Programming Model for Reliable SIMD Computation", ASPLOS 2020
- Intel ISPC Compiler, "Portable SIMD Without Fallbacks", 2023
- Rust RFC 2948: "Portable SIMD v2 - Mandatory Support"
- Intel Intrinsics Guide: https://www.intel.com/content/www/us/en/docs/intrinsics-guide/
- ARM NEON Intrinsics Reference: https://developer.arm.com/architectures/instruction-sets/intrinsics/
- WebAssembly SIMD Proposal: https://github.com/WebAssembly/simd