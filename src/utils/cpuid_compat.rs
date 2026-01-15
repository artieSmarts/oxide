//! Raw Cpuid compatibility module - provides CPU feature detection
//! Since Oxide targets zero external dependencies, this provides basic
//! CPU feature detection without the raw_cpuid crate.

use std::arch::{is_aarch64_feature_detected, is_x86_feature_detected};

/// CPU vendor identification
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CpuVendor {
    Intel,
    AMD,
    Apple,
    Unknown,
}

/// CPU brand string
#[derive(Debug, Clone)]
pub struct CpuBrand {
    pub vendor: CpuVendor,
    pub brand_string: String,
    pub base_frequency_mhz: f64,
    pub boost_frequency_mhz: f64,
    pub cores: u32,
    pub threads: u32,
}

/// CPU feature flags
#[derive(Debug, Clone)]
pub struct CpuFeatures {
    /// AES-NI instruction set
    pub aes: bool,
    /// AVX2 instruction set
    pub avx2: bool,
    /// AVX-512 instruction set
    pub avx512: bool,
    /// FMA3 instruction set
    pub fma: bool,
    /// SSE4.1 instruction set
    pub sse4_1: bool,
    /// SSE4.2 instruction set
    pub sse4_2: bool,
    /// SHA extension
    pub sha: bool,
    /// BMI2 instruction set
    pub bmi2: bool,
    /// LZCNT instruction set
    pub lzcnt: bool,
    /// MOVBE instruction
    pub movbe: bool,
    /// XSAVE/XRSTOR
    pub xsave: bool,
    /// OSXSAVE
    pub osxsave: bool,
}

/// CPU cache information
#[derive(Debug, Clone)]
pub struct CacheInfo {
    pub l1_instruction_kb: u32,
    pub l1_data_kb: u32,
    pub l2_kb: u32,
    pub l3_kb: u32,
}

/// CPU ID information container
#[derive(Debug, Clone)]
pub struct CpuId {
    /// CPU vendor information
    pub vendor: CpuVendor,
    /// CPU brand information
    pub brand: CpuBrand,
    /// Supported CPU features
    pub features: CpuFeatures,
    /// Cache information
    pub cache: CacheInfo,
    /// CPU signature
    pub signature: u32,
    /// Family/Model/Stepping
    pub family: u8,
    pub model: u8,
    pub stepping: u8,
}

impl CpuId {
    /// Create a new CpuId instance with detected CPU information
    pub fn new() -> Self {
        #[cfg(target_arch = "x86_64")]
        {
            Self::detect_x86()
        }
        #[cfg(target_arch = "aarch64")]
        {
            Self::detect_aarch64()
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            Self::detect_generic()
        }
    }

    #[cfg(target_arch = "x86_64")]
    fn detect_x86() -> Self {
        let vendor = Self::detect_vendor();
        let features = Self::detect_features();
        let cache = Self::detect_cache();
        let signature = Self::detect_signature();
        let (family, model, stepping) = Self::decode_signature(signature);
        let brand = Self::detect_brand(&vendor);

        Self {
            vendor,
            brand,
            features,
            cache,
            signature,
            family,
            model,
            stepping,
        }
    }

    #[cfg(target_arch = "aarch64")]
    fn detect_aarch64() -> Self {
        let vendor = CpuVendor::Apple;
        let features = CpuFeatures {
            aes: false,
            avx2: false,
            avx512: false,
            fma: false,
            sse4_1: false,
            sse4_2: false,
            sha: false,
            bmi2: false,
            lzcnt: false,
            movbe: false,
            xsave: false,
            osxsave: false,
        };
        let cache = CacheInfo {
            l1_instruction_kb: 128,
            l1_data_kb: 128,
            l2_kb: 4096,
            l3_kb: 16384,
        };
        let signature = 0;
        let (family, model, stepping) = (0, 0, 0);
        let brand = CpuBrand {
            vendor: vendor.clone(),
            brand_string: "Apple Silicon".to_string(),
            base_frequency_mhz: 2000.0,
            boost_frequency_mhz: 3200.0,
            cores: 8,
            threads: 8,
        };

        Self {
            vendor,
            brand,
            features,
            cache,
            signature,
            family,
            model,
            stepping,
        }
    }

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    fn detect_generic() -> Self {
        Self {
            vendor: CpuVendor::Unknown,
            brand: CpuBrand {
                vendor: CpuVendor::Unknown,
                brand_string: "Unknown CPU".to_string(),
                base_frequency_mhz: 0.0,
                boost_frequency_mhz: 0.0,
                cores: 1,
                threads: 1,
            },
            features: CpuFeatures {
                aes: false,
                avx2: false,
                avx512: false,
                fma: false,
                sse4_1: false,
                sse4_2: false,
                sha: false,
                bmi2: false,
                lzcnt: false,
                movbe: false,
                xsave: false,
                osxsave: false,
            },
            cache: CacheInfo {
                l1_instruction_kb: 32,
                l1_data_kb: 32,
                l2_kb: 256,
                l3_kb: 0,
            },
            signature: 0,
            family: 0,
            model: 0,
            stepping: 0,
        }
    }

    fn detect_vendor() -> CpuVendor {
        // Read vendor string from CPUID
        // This is a simplified version - real implementation would use cpuid instruction
        #[cfg(target_arch = "x86_64")]
        {
            // Check using std::arch
            if is_x86_feature_detected!("sse4_1") {
                // Intel or AMD - try to distinguish
                // For now, default to Intel
                return CpuVendor::Intel;
            }
        }
        CpuVendor::Unknown
    }

    fn detect_features() -> CpuFeatures {
        #[cfg(target_arch = "x86_64")]
        {
            CpuFeatures {
                aes: is_x86_feature_detected!("aes"),
                avx2: is_x86_feature_detected!("avx2"),
                avx512: is_x86_feature_detected!("avx512f"),
                fma: is_x86_feature_detected!("fma"),
                sse4_1: is_x86_feature_detected!("sse4.1"),
                sse4_2: is_x86_feature_detected!("sse4.2"),
                sha: is_x86_feature_detected!("sha"),
                bmi2: is_x86_feature_detected!("bmi2"),
                lzcnt: is_x86_feature_detected!("lzcnt"),
                movbe: is_x86_feature_detected!("movbe"),
                xsave: is_x86_feature_detected!("xsave"),
                osxsave: is_x86_feature_detected!("xsave"),
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            CpuFeatures {
                aes: false,
                avx2: false,
                avx512: false,
                fma: false,
                sse4_1: false,
                sse4_2: false,
                sha: false,
                bmi2: false,
                lzcnt: false,
                movbe: false,
                xsave: false,
                osxsave: false,
            }
        }
    }

    fn detect_cache() -> CacheInfo {
        // Simplified cache detection
        CacheInfo {
            l1_instruction_kb: 32,
            l1_data_kb: 32,
            l2_kb: 256,
            l3_kb: 8192,
        }
    }

    fn detect_signature() -> u32 {
        // CPUID leaf 1 - processor info and feature bits
        0
    }

    fn decode_signature(signature: u32) -> (u8, u8, u8) {
        let stepping = (signature & 0xF) as u8;
        let model = ((signature >> 4) & 0xF) as u8;
        let family = ((signature >> 8) & 0xF) as u8;
        (family, model, stepping)
    }

    fn detect_brand(vendor: &CpuVendor) -> CpuBrand {
        let brand_string = match vendor {
            CpuVendor::Intel => "Intel Processor".to_string(),
            CpuVendor::AMD => "AMD Processor".to_string(),
            _ => "Unknown Processor".to_string(),
        };

        CpuBrand {
            vendor: vendor.clone(),
            brand_string,
            base_frequency_mhz: 2500.0,
            boost_frequency_mhz: 4000.0,
            cores: 4,
            threads: 8,
        }
    }
}

impl Default for CpuId {
    fn default() -> Self {
        Self::new()
    }
}

/// Check if the CPU supports a specific feature
#[cfg(target_arch = "x86_64")]
pub fn cpu_supports_feature(feature: &str) -> bool {
    match feature {
        "aes" => is_x86_feature_detected!("aes"),
        "avx2" => is_x86_feature_detected!("avx2"),
        "avx512" => is_x86_feature_detected!("avx512f"),
        "fma" => is_x86_feature_detected!("fma"),
        "sse4.1" => is_x86_feature_detected!("sse4.1"),
        "sse4.2" => is_x86_feature_detected!("sse4.2"),
        "sha" => is_x86_feature_detected!("sha"),
        "bmi2" => is_x86_feature_detected!("bmi2"),
        _ => false,
    }
}

#[cfg(not(target_arch = "x86_64"))]
pub fn cpu_supports_feature(_feature: &str) -> bool {
    false
}

/// Get available parallelism (number of CPU cores)
pub fn available_parallelism() -> std::num::NonZeroUsize {
    std::thread::available_parallelism().unwrap_or_else(|| std::num::NonZeroUsize::new(1).unwrap())
}

/// Hyper-threading enabled flag
pub fn hyper_threading_enabled() -> bool {
    // Simplified check - would need more sophisticated detection
    available_parallelism().get() > 1
}
