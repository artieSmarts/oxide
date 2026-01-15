//! Demo Module - Comprehensive Oxide Platform Demonstration
//! 
//! This module provides a complete demonstration system for showcasing the
//! hyper-integrated capabilities of the oxide platform, including GPU acceleration,
//! AI/ML inference, graphics rendering, and fact-checking.

pub mod unified_system_demo;
pub mod demo_runner;
pub mod main;

// Re-export main components for easy access
pub use unified_system_demo::{UnifiedSystemDemo, DemoResult, DemoReport, DemoState, PerformanceMetrics};
pub use demo_runner::{DemoRunner, run_main_demo, DemoConfig};
pub use main::{run_demo_health_check, run_performance_benchmark, check_system_compatibility, DemoSetup};

/// Demo module version
pub const DEMO_VERSION: &str = "1.0.0";

/// Demo module information
pub struct DemoInfo {
    pub name: String,
    pub version: String,
    pub description: String,
    pub features: Vec<String>,
    pub requirements: Vec<String>,
}

impl DemoInfo {
    pub fn new() -> Self {
        Self {
            name: "Oxide Platform Unified System Demo".to_string(),
            version: DEMO_VERSION.to_string(),
            description: "Comprehensive demonstration of the oxide platform's integrated capabilities".to_string(),
            features: vec![
                "GPU-accelerated AI/ML operations with Metal compute shaders".to_string(),
                "Real-time graphics with neural enhancement".to_string(),
                "ML-powered fact-checking and verification".to_string(),
                "Unified system architecture with cross-platform performance".to_string(),
                "Interactive command-line interface with real-time metrics".to_string(),
                "Automated and manual demo modes".to_string(),
                "Comprehensive performance benchmarking".to_string(),
                "System compatibility checking".to_string(),
            ],
            requirements: vec![
                "macOS with Metal support (recommended)".to_string(),
                "4GB+ system memory".to_string(),
                "Modern GPU with compute capabilities".to_string(),
                "Rust toolchain with tokio async runtime".to_string(),
            ],
        }
    }
}

/// Quick demo runner for integration testing
pub async fn run_quick_demo() -> Result<(), Box<dyn std::error::Error>> {
    let mut runner = DemoRunner::new();
    
    // Initialize subsystems
    runner.initialize_demo().await?;
    
    // Run a single quick scenario
    runner.run_scenario("ai_accelerated_graphics").await?;
    
    Ok(())
}

/// Demo statistics
pub struct DemoStats {
    pub total_runs: u64,
    pub successful_runs: u64,
    pub average_duration_ms: f64,
    pub gpu_utilization_avg: f64,
    pub scenarios_tested: Vec<String>,
}

impl DemoStats {
    pub fn new() -> Self {
        Self {
            total_runs: 0,
            successful_runs: 0,
            average_duration_ms: 0.0,
            gpu_utilization_avg: 0.0,
            scenarios_tested: vec![
                "ai_accelerated_graphics".to_string(),
                "real_time_fact_checking".to_string(),
                "gpu_accelerated_inference".to_string(),
                "unified_ml_pipeline".to_string(),
                "cross_platform_performance".to_string(),
            ],
        }
    }
    
    pub fn record_run(&mut self, success: bool, duration_ms: f64) {
        self.total_runs += 1;
        if success {
            self.successful_runs += 1;
        }
        
        // Update running average
        let total_duration = self.average_duration_ms * (self.total_runs - 1) as f64;
        self.average_duration_ms = (total_duration + duration_ms) / self.total_runs as f64;
    }
    
    pub fn success_rate(&self) -> f64 {
        if self.total_runs > 0 {
            (self.successful_runs as f64 / self.total_runs as f64) * 100.0
        } else {
            0.0
        }
    }
}

/// Demo configuration presets
pub enum DemoPreset {
    /// Full featured demo with all capabilities
    FullFeature,
    /// GPU-focused demo emphasizing Metal acceleration
    GpuAccelerated,
    /// AI/ML focused demo
    AiMlDemo,
    /// Performance benchmarking demo
    PerformanceTest,
    /// Quick demo for testing
    QuickTest,
}

impl DemoPreset {
    pub fn create_config(&self) -> DemoConfig {
        match self {
            DemoPreset::FullFeature => DemoConfig {
                enable_gpu_acceleration: true,
                enable_fact_checking: true,
                enable_graphics_effects: true,
                run_all_scenarios: true,
                scenario_timeout_seconds: 30,
                auto_mode: false,
            },
            DemoPreset::GpuAccelerated => DemoConfig {
                enable_gpu_acceleration: true,
                enable_fact_checking: false,
                enable_graphics_effects: true,
                run_all_scenarios: false,
                scenario_timeout_seconds: 45,
                auto_mode: false,
            },
            DemoPreset::AiMlDemo => DemoConfig {
                enable_gpu_acceleration: true,
                enable_fact_checking: true,
                enable_graphics_effects: false,
                run_all_scenarios: false,
                scenario_timeout_seconds: 60,
                auto_mode: false,
            },
            DemoPreset::PerformanceTest => DemoConfig {
                enable_gpu_acceleration: true,
                enable_fact_checking: true,
                enable_graphics_effects: true,
                run_all_scenarios: true,
                scenario_timeout_seconds: 120,
                auto_mode: true,
            },
            DemoPreset::QuickTest => DemoConfig {
                enable_gpu_acceleration: false,
                enable_fact_checking: false,
                enable_graphics_effects: false,
                run_all_scenarios: false,
                scenario_timeout_seconds: 10,
                auto_mode: false,
            },
        }
    }
}

/// Demo environment information
pub struct DemoEnvironment {
    pub os: String,
    pub arch: String,
    pub metal_supported: bool,
    pub gpu_available: bool,
    pub memory_gb: u64,
    pub cpu_cores: u32,
}

impl DemoEnvironment {
    pub fn detect() -> Self {
        let os = std::env::consts::OS.to_string();
        let arch = std::env::consts::ARCH.to_string();
        
        #[cfg(target_os = "macos")]
        let metal_supported = true;
        #[cfg(not(target_os = "macos"))]
        let metal_supported = false;
        
        let gpu_available = metal_supported; // Simplified detection
        
        Self {
            os,
            arch,
            metal_supported,
            gpu_available,
            memory_gb: 8, // Default assumption
            cpu_cores: 4, // Default assumption
        }
    }
    
    pub fn compatibility_score(&self) -> f64 {
        let mut score = 0.0;
        
        // OS compatibility
        if self.os == "macos" {
            score += 30.0;
        } else {
            score += 15.0; // Partial support
        }
        
        // Metal support
        if self.metal_supported {
            score += 25.0;
        }
        
        // GPU availability
        if self.gpu_available {
            score += 20.0;
        }
        
        // Memory
        if self.memory_gb >= 8 {
            score += 15.0;
        } else if self.memory_gb >= 4 {
            score += 10.0;
        } else {
            score += 5.0;
        }
        
        // CPU cores
        if self.cpu_cores >= 8 {
            score += 10.0;
        } else if self.cpu_cores >= 4 {
            score += 7.0;
        } else {
            score += 3.0;
        }
        
        score
    }
    
    pub fn recommended_preset(&self) -> DemoPreset {
        if self.compatibility_score() >= 80.0 {
            DemoPreset::FullFeature
        } else if self.metal_supported && self.gpu_available {
            DemoPreset::GpuAccelerated
        } else if self.memory_gb >= 4 {
            DemoPreset::AiMlDemo
        } else {
            DemoPreset::QuickTest
        }
    }
}

/// Demo utilities
pub struct DemoUtils;

impl DemoUtils {
    /// Format duration in a human-readable way
    pub fn format_duration(duration: std::time::Duration) -> String {
        let secs = duration.as_secs();
        if secs < 60 {
            format!("{:.1}s", secs as f64)
        } else {
            let minutes = secs / 60;
            let remaining_secs = secs % 60;
            format!("{}m {:.0}s", minutes, remaining_secs)
        }
    }
    
    /// Format percentage with one decimal place
    pub fn format_percentage(value: f64) -> String {
        format!("{:.1}%", value)
    }
    
    /// Format memory size in appropriate units
    pub fn format_memory(bytes: u64) -> String {
        if bytes < 1024 * 1024 {
            format!("{} B", bytes)
        } else if bytes < 1024 * 1024 * 1024 {
            format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
        } else {
            format!("{:.1} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
        }
    }
    
    /// Create a progress bar visualization
    pub fn create_progress_bar(current: usize, total: usize, width: usize) -> String {
        if total == 0 {
            return String::new();
        }
        
        let ratio = current as f64 / total as f64;
        let filled = (ratio * width as f64) as usize;
        let empty = width - filled;
        
        let filled_str = "█".repeat(filled);
        let empty_str = "░".repeat(empty);
        
        format!("[{}{}] {:.1}%", filled_str, empty_str, ratio * 100.0)
    }
    
    /// Validate demo configuration
    pub fn validate_config(config: &DemoConfig) -> Result<(), String> {
        if !config.enable_gpu_acceleration && !config.enable_fact_checking && !config.enable_graphics_effects {
            return Err("At least one demo feature must be enabled".to_string());
        }
        
        if config.scenario_timeout_seconds == 0 {
            return Err("Scenario timeout must be greater than 0".to_string());
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demo_info_creation() {
        let info = DemoInfo::new();
        assert_eq!(info.name, "Oxide Platform Unified System Demo");
        assert!(!info.features.is_empty());
        assert!(!info.requirements.is_empty());
    }

    #[test]
    fn test_demo_stats() {
        let mut stats = DemoStats::new();
        assert_eq!(stats.total_runs, 0);
        assert_eq!(stats.success_rate(), 0.0);
        
        stats.record_run(true, 1000.0);
        assert_eq!(stats.total_runs, 1);
        assert_eq!(stats.success_rate(), 100.0);
        
        stats.record_run(false, 2000.0);
        assert_eq!(stats.total_runs, 2);
        assert_eq!(stats.success_rate(), 50.0);
    }

    #[test]
    fn test_demo_environment_detection() {
        let env = DemoEnvironment::detect();
        assert!(!env.os.is_empty());
        assert!(!env.arch.is_empty());
        assert!(env.compatibility_score() >= 0.0);
        assert!(env.compatibility_score() <= 100.0);
    }

    #[test]
    fn test_demo_presets() {
        let full_config = DemoPreset::FullFeature.create_config();
        assert!(full_config.enable_gpu_acceleration);
        assert!(full_config.enable_fact_checking);
        assert!(full_config.enable_graphics_effects);
        
        let quick_config = DemoPreset::QuickTest.create_config();
        assert!(!quick_config.enable_gpu_acceleration);
        assert!(!quick_config.enable_fact_checking);
        assert!(!quick_config.enable_graphics_effects);
    }

    #[test]
    fn test_demo_utils() {
        let utils = DemoUtils;
        
        let duration = std::time::Duration::from_millis(1500);
        assert_eq!(utils.format_duration(duration), "1.5s");
        
        let duration = std::time::Duration::from_secs(65);
        assert_eq!(utils.format_duration(duration), "1m 5s");
        
        assert_eq!(utils.format_percentage(85.5), "85.5%");
        
        let progress = utils.create_progress_bar(3, 10, 20);
        assert!(progress.contains('█'));
        assert!(progress.contains('░'));
        assert!(progress.contains("30.0%"));
        
        let config = DemoConfig::default();
        assert!(utils.validate_config(&config).is_ok());
        
        let invalid_config = DemoConfig {
            enable_gpu_acceleration: false,
            enable_fact_checking: false,
            enable_graphics_effects: false,
            ..Default::default()
        };
        assert!(utils.validate_config(&invalid_config).is_err());
    }
}
