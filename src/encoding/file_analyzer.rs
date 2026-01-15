//! File format analysis and detection
//!
//! Provides zero-dependency file format detection using magic bytes,
//! structure analysis, and entropy measurements.

use super::EncodingResult;

/// Universal file analyzer
pub struct FileAnalyzer {
    detectors: Vec<Box<dyn FormatDetector>>,
}

/// Trait for format-specific detectors
pub trait FormatDetector: Send + Sync {
    /// Attempt to detect format from data
    fn detect(&self, data: &[u8]) -> Option<FileFormat>;

    /// Estimate compression ratio for this format
    fn estimate_compression_ratio(&self, data: &[u8]) -> f64;

    /// Priority (higher = check first)
    fn priority(&self) -> u32;
}

/// Detected file format
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FileFormat {
    /// Text file with specific encoding
    Text { encoding: TextEncoding },
    /// Binary executable
    Executable {
        platform: Platform,
        architecture: Architecture,
    },
    /// Generic binary data
    Binary { subtype: BinarySubtype },
    /// Image file
    Image { format: ImageFormat },
    /// Audio file
    Audio { format: AudioFormat },
    /// Video file
    Video { format: VideoFormat },
    /// Archive/compressed file
    Archive { format: ArchiveFormat },
    /// Unknown format
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextEncoding {
    Utf8,
    Utf16Le,
    Utf16Be,
    Ascii,
    Latin1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    Linux,
    Windows,
    MacOS,
    WebAssembly,
    Universal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Architecture {
    X86_64,
    Aarch64,
    X86,
    Arm,
    Wasm32,
    Wasm64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinarySubtype {
    Object,
    SharedLibrary,
    Data,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Webp,
    Gif,
    Bmp,
    Raw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioFormat {
    Mp3,
    Flac,
    Wav,
    Ogg,
    Aac,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VideoFormat {
    Mp4,
    Webm,
    Avi,
    Mkv,
}

impl std::fmt::Display for VideoFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VideoFormat::Mp4 => write!(f, "MP4"),
            VideoFormat::Webm => write!(f, "WebM"),
            VideoFormat::Avi => write!(f, "AVI"),
            VideoFormat::Mkv => write!(f, "MKV"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArchiveFormat {
    Zip,
    Tar,
    Gzip,
    Bzip2,
    Xz,
}

impl FileAnalyzer {
    /// Create a new file analyzer with all built-in detectors
    pub fn new() -> EncodingResult<Self> {
        let mut detectors: Vec<Box<dyn FormatDetector>> = Vec::new();

        // Add all detectors in priority order
        detectors.push(Box::new(ExecutableDetector));
        detectors.push(Box::new(ArchiveDetector));
        detectors.push(Box::new(ImageDetector));
        detectors.push(Box::new(AudioDetector));
        detectors.push(Box::new(VideoDetector));
        detectors.push(Box::new(TextDetector));
        detectors.push(Box::new(BinaryDetector));

        // Sort by priority
        detectors.sort_by_key(|d| std::cmp::Reverse(d.priority()));

        Ok(Self { detectors })
    }

    /// Detect file format from data
    pub fn detect_format(&self, data: &[u8]) -> EncodingResult<FileFormat> {
        if data.is_empty() {
            return Ok(FileFormat::Unknown);
        }

        // Try each detector in priority order
        for detector in &self.detectors {
            if let Some(format) = detector.detect(data) {
                return Ok(format);
            }
        }

        Ok(FileFormat::Unknown)
    }

    /// Estimate compression ratio for data
    pub fn estimate_compression(&self, data: &[u8]) -> f64 {
        let format = self.detect_format(data).unwrap_or(FileFormat::Unknown);

        // Find matching detector and get estimate
        for detector in &self.detectors {
            if let Some(detected) = detector.detect(data) {
                if detected == format {
                    return detector.estimate_compression_ratio(data);
                }
            }
        }

        1.0 // Default: no compression
    }

    /// Analyze entropy of data (0.0 = uniform, 1.0 = random)
    pub fn analyze_entropy(&self, data: &[u8]) -> f64 {
        if data.is_empty() {
            return 0.0;
        }

        // Count byte frequencies
        let mut freq = [0u32; 256];
        for &byte in data {
            freq[byte as usize] += 1;
        }

        // Calculate Shannon entropy
        let len = data.len() as f64;
        let mut entropy = 0.0;
        for &count in &freq {
            if count > 0 {
                let p = count as f64 / len;
                entropy -= p * p.log2();
            }
        }

        // Normalize to 0.0-1.0 range (max entropy for bytes is 8.0)
        entropy / 8.0
    }
}

/// Executable file detector
struct ExecutableDetector;

impl FormatDetector for ExecutableDetector {
    fn detect(&self, data: &[u8]) -> Option<FileFormat> {
        if data.len() < 4 {
            return None;
        }

        // ELF (Linux)
        if data.starts_with(&[0x7f, b'E', b'L', b'F']) {
            let arch = if data.len() > 18 {
                match data[18] {
                    0x3e => Architecture::X86_64,
                    0xb7 => Architecture::Aarch64,
                    _ => Architecture::X86_64,
                }
            } else {
                Architecture::X86_64
            };
            return Some(FileFormat::Executable {
                platform: Platform::Linux,
                architecture: arch,
            });
        }

        // MZ (Windows PE)
        if data.starts_with(b"MZ") {
            return Some(FileFormat::Executable {
                platform: Platform::Windows,
                architecture: Architecture::X86_64,
            });
        }

        // Mach-O (macOS)
        if data.len() >= 4 {
            let magic = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
            if matches!(magic, 0xfeedface | 0xfeedfacf | 0xcefaedfe | 0xcffaedfe) {
                return Some(FileFormat::Executable {
                    platform: Platform::MacOS,
                    architecture: Architecture::X86_64,
                });
            }
        }

        // WebAssembly
        if data.starts_with(&[0x00, b'a', b's', b'm']) {
            return Some(FileFormat::Executable {
                platform: Platform::WebAssembly,
                architecture: Architecture::Wasm32,
            });
        }

        None
    }

    fn estimate_compression_ratio(&self, _data: &[u8]) -> f64 {
        1.3 // Executables typically compress ~30%
    }

    fn priority(&self) -> u32 {
        100 // Highest priority
    }
}

/// Archive file detector
struct ArchiveDetector;

impl FormatDetector for ArchiveDetector {
    fn detect(&self, data: &[u8]) -> Option<FileFormat> {
        if data.len() < 4 {
            return None;
        }

        // ZIP
        if data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06") {
            return Some(FileFormat::Archive {
                format: ArchiveFormat::Zip,
            });
        }

        // GZIP
        if data.starts_with(&[0x1f, 0x8b]) {
            return Some(FileFormat::Archive {
                format: ArchiveFormat::Gzip,
            });
        }

        // BZIP2
        if data.starts_with(b"BZh") {
            return Some(FileFormat::Archive {
                format: ArchiveFormat::Bzip2,
            });
        }

        // TAR
        if data.len() >= 262 && &data[257..262] == b"ustar" {
            return Some(FileFormat::Archive {
                format: ArchiveFormat::Tar,
            });
        }

        // XZ
        if data.starts_with(&[0xfd, 0x37, 0x7a, 0x58, 0x5a, 0x00]) {
            return Some(FileFormat::Archive {
                format: ArchiveFormat::Xz,
            });
        }

        None
    }

    fn estimate_compression_ratio(&self, _data: &[u8]) -> f64 {
        1.05 // Already compressed
    }

    fn priority(&self) -> u32 {
        90
    }
}

/// Image file detector
struct ImageDetector;

impl FormatDetector for ImageDetector {
    fn detect(&self, data: &[u8]) -> Option<FileFormat> {
        if data.len() < 8 {
            return None;
        }

        // PNG
        if data.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
            return Some(FileFormat::Image {
                format: ImageFormat::Png,
            });
        }

        // JPEG
        if data.starts_with(&[0xff, 0xd8, 0xff]) {
            return Some(FileFormat::Image {
                format: ImageFormat::Jpeg,
            });
        }

        // WebP
        if data.len() >= 12 && data.starts_with(b"RIFF") && &data[8..12] == b"WEBP" {
            return Some(FileFormat::Image {
                format: ImageFormat::Webp,
            });
        }

        // GIF
        if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
            return Some(FileFormat::Image {
                format: ImageFormat::Gif,
            });
        }

        // BMP
        if data.starts_with(b"BM") {
            return Some(FileFormat::Image {
                format: ImageFormat::Bmp,
            });
        }

        None
    }

    fn estimate_compression_ratio(&self, _data: &[u8]) -> f64 {
        1.1 // Images often already compressed
    }

    fn priority(&self) -> u32 {
        80
    }
}

/// Audio file detector
struct AudioDetector;

impl FormatDetector for AudioDetector {
    fn detect(&self, data: &[u8]) -> Option<FileFormat> {
        if data.len() < 4 {
            return None;
        }

        // MP3
        if data.starts_with(&[0xff, 0xfb]) || data.starts_with(b"ID3") {
            return Some(FileFormat::Audio {
                format: AudioFormat::Mp3,
            });
        }

        // FLAC
        if data.starts_with(b"fLaC") {
            return Some(FileFormat::Audio {
                format: AudioFormat::Flac,
            });
        }

        // WAV
        if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WAVE") {
            return Some(FileFormat::Audio {
                format: AudioFormat::Wav,
            });
        }

        // OGG
        if data.starts_with(b"OggS") {
            return Some(FileFormat::Audio {
                format: AudioFormat::Ogg,
            });
        }

        None
    }

    fn estimate_compression_ratio(&self, _data: &[u8]) -> f64 {
        1.05 // Audio typically compressed
    }

    fn priority(&self) -> u32 {
        70
    }
}

/// Video file detector
struct VideoDetector;

impl FormatDetector for VideoDetector {
    fn detect(&self, data: &[u8]) -> Option<FileFormat> {
        if data.len() < 12 {
            return None;
        }

        // MP4
        if data.len() >= 12 {
            let ftyp = &data[4..8];
            if ftyp == b"ftyp" {
                return Some(FileFormat::Video {
                    format: VideoFormat::Mp4,
                });
            }
        }

        // WebM
        if data.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) {
            return Some(FileFormat::Video {
                format: VideoFormat::Webm,
            });
        }

        // AVI
        if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"AVI ") {
            return Some(FileFormat::Video {
                format: VideoFormat::Avi,
            });
        }

        None
    }

    fn estimate_compression_ratio(&self, _data: &[u8]) -> f64 {
        1.02 // Video heavily compressed
    }

    fn priority(&self) -> u32 {
        60
    }
}

/// Text file detector
struct TextDetector;

impl FormatDetector for TextDetector {
    fn detect(&self, data: &[u8]) -> Option<FileFormat> {
        if data.is_empty() {
            return None;
        }

        // Check for UTF-8 BOM
        if data.starts_with(&[0xef, 0xbb, 0xbf]) {
            return Some(FileFormat::Text {
                encoding: TextEncoding::Utf8,
            });
        }

        // Check for UTF-16 LE BOM
        if data.starts_with(&[0xff, 0xfe]) {
            return Some(FileFormat::Text {
                encoding: TextEncoding::Utf16Le,
            });
        }

        // Check for UTF-16 BE BOM
        if data.starts_with(&[0xfe, 0xff]) {
            return Some(FileFormat::Text {
                encoding: TextEncoding::Utf16Be,
            });
        }

        // Sample first 512 bytes for text detection
        let sample_size = data.len().min(512);
        let sample = &data[..sample_size];

        // Count printable ASCII and valid UTF-8
        let mut ascii_count = 0;
        let mut control_count = 0;

        for &byte in sample {
            if byte >= 32 && byte < 127 || byte == b'\n' || byte == b'\r' || byte == b'\t' {
                ascii_count += 1;
            } else if byte < 32 {
                control_count += 1;
            }
        }

        let ascii_ratio = ascii_count as f64 / sample_size as f64;
        let control_ratio = control_count as f64 / sample_size as f64;

        // Heuristic: > 80% printable ASCII, < 10% control = likely text
        if ascii_ratio > 0.8 && control_ratio < 0.1 {
            // Try UTF-8 validation
            if std::str::from_utf8(sample).is_ok() {
                return Some(FileFormat::Text {
                    encoding: TextEncoding::Utf8,
                });
            } else {
                return Some(FileFormat::Text {
                    encoding: TextEncoding::Ascii,
                });
            }
        }

        None
    }

    fn estimate_compression_ratio(&self, data: &[u8]) -> f64 {
        // Text compresses very well
        let sample_size = data.len().min(1024);
        let sample = &data[..sample_size];

        // Estimate based on entropy
        let mut freq = [0u32; 256];
        for &byte in sample {
            freq[byte as usize] += 1;
        }

        let mut unique = 0;
        for &count in &freq {
            if count > 0 {
                unique += 1;
            }
        }

        // More unique bytes = less compressible
        if unique < 50 {
            3.0 // Highly repetitive
        } else if unique < 100 {
            2.0 // Normal text
        } else {
            1.5 // Diverse text
        }
    }

    fn priority(&self) -> u32 {
        20 // Low priority (fallback to binary if not text)
    }
}

/// Binary file detector (fallback)
struct BinaryDetector;

impl FormatDetector for BinaryDetector {
    fn detect(&self, data: &[u8]) -> Option<FileFormat> {
        if data.is_empty() {
            return None;
        }

        // Default to generic binary
        Some(FileFormat::Binary {
            subtype: BinarySubtype::Data,
        })
    }

    fn estimate_compression_ratio(&self, _data: &[u8]) -> f64 {
        1.4 // Binary data often compresses reasonably
    }

    fn priority(&self) -> u32 {
        0 // Lowest priority (catch-all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_elf_detection() {
        let elf = vec![0x7f, b'E', b'L', b'F', 0x02, 0x01, 0x01, 0x00];
        let analyzer = FileAnalyzer::new().unwrap();
        let format = analyzer.detect_format(&elf).unwrap();
        assert!(matches!(
            format,
            FileFormat::Executable {
                platform: Platform::Linux,
                ..
            }
        ));
    }

    #[test]
    fn test_png_detection() {
        let png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        let analyzer = FileAnalyzer::new().unwrap();
        let format = analyzer.detect_format(&png).unwrap();
        assert!(matches!(
            format,
            FileFormat::Image {
                format: ImageFormat::Png
            }
        ));
    }

    #[test]
    fn test_text_detection() {
        let text = b"Hello, World!\nThis is a test.";
        let analyzer = FileAnalyzer::new().unwrap();
        let format = analyzer.detect_format(text).unwrap();
        assert!(matches!(format, FileFormat::Text { .. }));
    }

    #[test]
    fn test_entropy_calculation() {
        let analyzer = FileAnalyzer::new().unwrap();

        // Uniform data (low entropy)
        let uniform = vec![0u8; 1024];
        let entropy = analyzer.analyze_entropy(&uniform);
        assert!(entropy < 0.1);

        // Random data (high entropy)
        let random: Vec<u8> = (0..1024).map(|i| (i * 123 + 456) as u8).collect();
        let entropy = analyzer.analyze_entropy(&random);
        assert!(entropy > 0.9);
    }
}
