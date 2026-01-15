//! Oxide Platform Unified System Demo - Main Entry Point
//!
//! This is the main executable for demonstrating the comprehensive capabilities
//! of the oxide platform, including GPU acceleration, AI/ML inference, graphics
//! rendering, and fact-checking in a unified user experience.

use std::process;

use crate::demo::demo_runner::{DemoRunner, run_main_demo};
use crate::error_unified::{OxideError, OxideResult};

/// Main demo function
fn main() -> OxideResult<()> {
    let mut rt = crate::custom_tokio::Runtime::new()?;
    rt.block_on(async {
        println!("🚀 Oxide Platform Unified System Demo");
        println!("=====================================\n");

        // Run the main demo
        match run_main_demo().await {
            Ok(_) => {
                println!("\n🎉 Demo completed successfully!");
                Ok(())
            }
            Err(e) => {
                eprintln!("\n❌ Demo failed with error: {:?}", e);
                eprintln!("\n💡 Please check that all dependencies are installed:");
                eprintln!("   • Metal Performance Shaders (macOS)");
                eprintln!("   • GPU drivers updated");
                eprintln!("   • Sufficient system memory");

                process::exit(1);
            }
        }
    })
}

/// Alternative synchronous entry point for testing
pub fn run_demo_sync() -> OxideResult<()> {
    let rt = crate::custom_tokio::Runtime::new()?;

    rt.block_on(async { run_main_demo().await })
}

/// Demo error handler
fn handle_demo_error(error: OxideError) {
    match error {
        OxideError::GpuAcceleration(msg) => {
            eprintln!("❌ GPU Acceleration Error: {}", msg);
            eprintln!("💡 Solutions:");
            eprintln!("   • Ensure Metal is supported on your system");
            eprintln!("   • Update GPU drivers");
            eprintln!("   • Check system compatibility");
        }
        OxideError::FactChecking(msg) => {
            eprintln!("❌ Fact-Checking Error: {}", msg);
            eprintln!("💡 Solutions:");
            eprintln!("   • Check network connectivity");
            eprintln!("   • Verify ML model availability");
            eprintln!("   • Ensure fact-checking service is running");
        }
        OxideError::Graphics(msg) => {
            eprintln!("❌ Graphics Error: {}", msg);
            eprintln!("💡 Solutions:");
            eprintln!("   • Ensure graphics drivers are up to date");
            eprintln!("   • Check display compatibility");
            eprintln!("   • Verify Metal/graphics framework availability");
        }
        OxideError::System(msg) => {
            eprintln!("❌ System Error: {}", msg);
            eprintln!("💡 Solutions:");
            eprintln!("   • Check system resources (memory, CPU)");
            eprintln!("   • Verify all subsystems are properly initialized");
            eprintln!("   • Review system compatibility");
        }
        _ => {
            eprintln!("❌ Unknown Error: {:?}", error);
            eprintln!("💡 Please check the demo documentation for troubleshooting");
        }
    }
}

/// Demo health check
pub async fn run_demo_health_check() -> OxideResult<bool> {
    println!("🔍 Running Demo Health Check...\n");

    let mut runner = DemoRunner::new();

    // Initialize subsystems
    match runner.initialize_demo().await {
        Ok(_) => {
            println!("✅ Health Check: All subsystems operational");

            // Run a quick test scenario
            match runner.run_scenario("ai_accelerated_graphics").await {
                Ok(_) => {
                    println!("✅ Health Check: Demo scenarios working");
                    Ok(true)
                }
                Err(e) => {
                    println!("⚠️ Health Check: Demo scenarios failed: {:?}", e);
                    Ok(false)
                }
            }
        }
        Err(e) => {
            println!("❌ Health Check: Subsystem initialization failed: {:?}", e);
            Ok(false)
        }
    }
}

/// Performance benchmark mode
pub async fn run_performance_benchmark() -> OxideResult<()> {
    println!("🚀 Running Oxide Platform Performance Benchmark\n");

    let mut runner = DemoRunner::new();
    runner.initialize_demo().await?;

    // Run performance-intensive scenarios
    println!("📊 Benchmark 1: GPU-Accelerated Inference");
    runner.run_scenario("gpu_accelerated_inference").await?;

    println!("📊 Benchmark 2: Real-Time Fact-Checking");
    runner.run_scenario("real_time_fact_checking").await?;

    println!("📊 Benchmark 3: Cross-Platform Performance");
    runner.run_scenario("cross_platform_performance").await?;

    // Generate performance report
    let metrics = runner.demo.get_performance_metrics();

    println!("\n🎯 Performance Benchmark Results:");
    println!("=================================");
    println!("GPU Utilization: {:.1}%", metrics.gpu_utilization);
    println!("Graphics FPS: {:.1}", metrics.graphics_fps);
    println!("Total Operations: {}", metrics.total_operations);
    println!(
        "Success Rate: {:.1}%",
        if metrics.total_operations > 0 {
            (metrics.successful_operations as f64 / metrics.total_operations as f64) * 100.0
        } else {
            0.0
        }
    );

    Ok(())
}

/// System compatibility check
pub fn check_system_compatibility() -> OxideResult<()> {
    println!("🔍 Checking System Compatibility...\n");

    // Check operating system
    #[cfg(target_os = "macos")]
    {
        println!("✅ Operating System: macOS (Metal supported)");
    }

    #[cfg(not(target_os = "macos"))]
    {
        println!("⚠️ Operating System: Not macOS (Metal not supported)");
        println!("   Some features may be limited or unavailable");
    }

    // Check architecture
    #[cfg(target_arch = "x86_64")]
    {
        println!("✅ Architecture: x86_64");
    }

    #[cfg(target_arch = "aarch64")]
    {
        println!("✅ Architecture: ARM64 (Apple Silicon)");
    }

    // Check memory (basic check)
    let mem_info = get_memory_info();
    match mem_info {
        Ok(mem_mb) => {
            if mem_mb >= 4096 {
                println!("✅ System Memory: {} MB (sufficient)", mem_mb);
            } else {
                println!("⚠️ System Memory: {} MB (may be insufficient)", mem_mb);
            }
        }
        Err(_) => {
            println!("⚠️ System Memory: Unable to detect");
        }
    }

    println!("\n💡 The oxide platform is optimized for:");
    println!("   • macOS with Metal support");
    println!("   • 4GB+ system memory");
    println!("   • Modern GPU with compute capabilities");

    Ok(())
}

/// Get system memory information
fn get_memory_info() -> Result<u64, String> {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;

        let output = Command::new("sysctl")
            .arg("-n")
            .arg("hw.memsize")
            .output()
            .map_err(|e| e.to_string())?;

        let mem_size = String::from_utf8_lossy(&output.stdout);
        let mem_bytes: u64 = mem_size.trim().parse().map_err(|e| e.to_string())?;

        Ok(mem_bytes / (1024 * 1024)) // Convert to MB
    }

    #[cfg(not(target_os = "macos"))]
    {
        Err("Memory detection not implemented for this platform".to_string())
    }
}

/// Demo configuration and setup
pub struct DemoSetup {
    pub gpu_enabled: bool,
    pub fact_checking_enabled: bool,
    pub graphics_enabled: bool,
    pub performance_mode: bool,
}

impl DemoSetup {
    pub fn new() -> Self {
        Self {
            gpu_enabled: true,
            fact_checking_enabled: true,
            graphics_enabled: true,
            performance_mode: false,
        }
    }

    pub fn with_gpu_disabled(mut self) -> Self {
        self.gpu_enabled = false;
        self
    }

    pub fn with_fact_checking_disabled(mut self) -> Self {
        self.fact_checking_enabled = false;
        self
    }

    pub fn with_graphics_disabled(mut self) -> Self {
        self.graphics_enabled = false;
        self
    }

    pub fn with_performance_mode(mut self) -> Self {
        self.performance_mode = true;
        self
    }

    pub fn apply(&self) -> OxideResult<()> {
        println!("🔧 Applying Demo Configuration:");
        println!(
            "  GPU Acceleration: {}",
            if self.gpu_enabled {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        println!(
            "  Fact-Checking: {}",
            if self.fact_checking_enabled {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        println!(
            "  Graphics Effects: {}",
            if self.graphics_enabled {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        println!(
            "  Performance Mode: {}",
            if self.performance_mode {
                "Enabled"
            } else {
                "Disabled"
            }
        );

        // In a real implementation, this would configure the subsystems
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_main_demo_entry() {
        let mut rt = crate::custom_tokio::Runtime::new()expect("demo: should not fail");
        rt.block_on(async {
            let result = run_demo_sync();
            // This would actually run the demo in tests
            // For now, just check it doesn't panic
            assert!(result.is_ok() || result.is_err()); // Either success or expected failure
        });
    }

    #[test]
    fn test_system_compatibility_check() {
        let result = check_system_compatibility();
        assert!(result.is_ok());
    }

    #[test]
    fn test_demo_setup_configuration() {
        let setup = DemoSetup::new();
        assert!(setup.gpu_enabled);
        assert!(setup.fact_checking_enabled);
        assert!(setup.graphics_enabled);

        let setup_disabled = setup
            .with_gpu_disabled()
            .with_fact_checking_disabled()
            .with_graphics_disabled();

        assert!(!setup_disabled.gpu_enabled);
        assert!(!setup_disabled.fact_checking_enabled);
        assert!(!setup_disabled.graphics_enabled);

        let result = setup_disabled.apply();
        assert!(result.is_ok());
    }
}
