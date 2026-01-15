//! Demo Runner - Interactive Command-Line Interface for Oxide Platform Showcase
//!
//! This module provides an interactive command-line interface for running and demonstrating
//! the various capabilities of the oxide platform, including GPU acceleration, AI/ML inference,
//! graphics rendering, and fact-checking.

use crate::custom_tokio::time::Duration;
use std::io::{self, Write};
use std::sync::Arc;

use crate::demo::unified_system_demo::{DemoReport, DemoResult, UnifiedSystemDemo};
use crate::error_unified::OxideResult;

/// Interactive demo runner
pub struct DemoRunner {
    demo: UnifiedSystemDemo,
    interactive_mode: bool,
    auto_demo: bool,
}

impl DemoRunner {
    /// Create new demo runner
    pub fn new() -> Self {
        println!("🎮 Initializing Oxide Platform Demo Runner");

        Self {
            demo: UnifiedSystemDemo::new(),
            interactive_mode: true,
            auto_demo: false,
        }
    }

    /// Run the complete demo experience
    pub async fn run_demo(&mut self) -> OxideResult<()> {
        println!("\n🎯 ==========================================");
        println!("🚀 OXIDE PLATFORM UNIFIED SYSTEM DEMO");
        println!("🎯 ==========================================\n");

        println!("Welcome to the comprehensive demonstration of the oxide platform!");
        println!("This demo showcases:");
        println!("  • GPU-accelerated AI/ML operations with Metal");
        println!("  • Real-time graphics with neural enhancement");
        println!("  • ML-powered fact-checking and verification");
        println!("  • Unified system architecture and performance");
        println!("\n");

        // Initialize all subsystems
        self.initialize_demo().await?;

        if self.auto_demo {
            self.run_automated_demo().await?;
        } else {
            self.run_interactive_demo().await?;
        }

        // Generate final report
        self.generate_final_report().await?;

        Ok(())
    }

    /// Initialize demo subsystems
    async fn initialize_demo(&mut self) -> OxideResult<()> {
        println!("🔧 Initializing all oxide platform subsystems...\n");

        match self.demo.initialize().await {
            Ok(_) => {
                println!("✅ All subsystems initialized successfully!\n");
                Ok(())
            }
            Err(e) => {
                println!("❌ Failed to initialize subsystems: {:?}", e);
                Err(e)
            }
        }
    }

    /// Run interactive demo mode
    async fn run_interactive_demo(&mut self) -> OxideResult<()> {
        println!("🎮 Starting Interactive Demo Mode\n");
        println!("Available commands:");
        println!("  1-5  - Run specific scenarios");
        println!("  all  - Run all scenarios");
        println!("  status - Show current system status");
        println!("  help - Show this help");
        println!("  quit - Exit demo\n");

        loop {
            print!("oxide-demo> ");
            if let Err(e) = io::stdout().flush() {
                crate::error!("Failed to flush stdout: {}", e);
            }

            let mut input = String::new();
            match io::stdin().read_line(&mut input) {
                Ok(_) => {
                    let input = input.trim().to_lowercase();

                    match input.as_str() {
                        "1" | "ai_accelerated_graphics" => {
                            self.run_scenario("ai_accelerated_graphics").await?;
                        }
                        "2" | "real_time_fact_checking" => {
                            self.run_scenario("real_time_fact_checking").await?;
                        }
                        "3" | "gpu_accelerated_inference" => {
                            self.run_scenario("gpu_accelerated_inference").await?;
                        }
                        "4" | "unified_ml_pipeline" => {
                            self.run_scenario("unified_ml_pipeline").await?;
                        }
                        "5" | "cross_platform_performance" => {
                            self.run_scenario("cross_platform_performance").await?;
                        }
                        "all" => {
                            self.run_all_scenarios().await?;
                        }
                        "status" => {
                            self.show_system_status().await?;
                        }
                        "help" => {
                            self.show_help();
                        }
                        "quit" | "exit" | "q" => {
                            println!("👋 Thanks for trying the oxide platform demo!");
                            break;
                        }
                        "" => continue,
                        _ => {
                            println!("❓ Unknown command. Type 'help' for available commands.");
                        }
                    }
                }
                Err(_) => {
                    println!("❌ Error reading input");
                    break;
                }
            }

            println!(); // Add blank line for readability
        }

        Ok(())
    }

    /// Run automated demo mode
    async fn run_automated_demo(&mut self) -> OxideResult<()> {
        println!("🤖 Starting Automated Demo Mode\n");

        println!("Running all scenarios in sequence...\n");

        self.run_all_scenarios().await?;

        Ok(())
    }

    /// Run a specific scenario
    async fn run_scenario(&mut self, scenario_name: &str) -> OxideResult<()> {
        println!("🎬 Running scenario: {}\n", scenario_name);

        let result = self.demo.run_scenario(scenario_name).await;

        match result {
            Ok(demo_result) => {
                if demo_result.success {
                    println!("✅ Scenario completed successfully!");
                    self.display_scenario_metrics(&demo_result);
                } else {
                    println!("❌ Scenario failed!");
                }
            }
            Err(e) => {
                println!("❌ Error running scenario: {:?}", e);
            }
        }

        Ok(())
    }

    /// Run all scenarios
    async fn run_all_scenarios(&mut self) -> OxideResult<()> {
        let scenarios = self.demo.get_available_scenarios();

        for (i, scenario) in scenarios.iter().enumerate() {
            println!("\n📊 Scenario {}/{}: {}", i + 1, scenarios.len(), scenario);

            self.run_scenario(scenario).await?;

            // Brief pause between scenarios
            if i < scenarios.len() - 1 {
                crate::custom_tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }

        println!("\n🎉 All scenarios completed!");
        Ok(())
    }

    /// Display scenario metrics
    fn display_scenario_metrics(&self, result: &DemoResult) {
        println!("📈 Scenario Metrics:");
        for (key, value) in &result.metrics {
            println!("  {}: {}", key, value);
        }
        println!("  Duration: {:.2}s", result.duration.as_secs_f64());
    }

    /// Show current system status
    async fn show_system_status(&mut self) -> OxideResult<()> {
        println!("📊 Current System Status:");
        println!("-------------------------");

        let metrics = self.demo.get_performance_metrics();
        let state = self.demo.get_demo_state();

        println!(
            "🚀 GPU Acceleration: {}",
            if state.gpu_acceleration_enabled {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        println!(
            "🔍 Fact-Checking: {}",
            if state.fact_checking_enabled {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        println!(
            "🎨 Graphics Effects: {}",
            if state.graphics_effects_enabled {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        println!();

        println!("📈 Performance Metrics:");
        println!("  GPU Utilization: {:.1}%", metrics.gpu_utilization);
        println!("  Graphics FPS: {:.1}", metrics.graphics_fps);
        println!("  Total Operations: {}", metrics.total_operations);
        println!(
            "  Success Rate: {:.1}%",
            if metrics.total_operations > 0 {
                (metrics.successful_operations as f64 / metrics.total_operations as f64) * 100.0
            } else {
                0.0
            }
        );

        if !metrics.ai_inference_latency.is_empty() {
            let avg_ai_latency = metrics.ai_inference_latency.iter().sum::<f64>()
                / metrics.ai_inference_latency.len() as f64;
            println!("  AI Inference Latency: {:.1}ms (avg)", avg_ai_latency);
        }

        if !metrics.fact_checking_latency.is_empty() {
            let avg_fact_latency = metrics.fact_checking_latency.iter().sum::<f64>()
                / metrics.fact_checking_latency.len() as f64;
            println!("  Fact-Checking Latency: {:.1}ms (avg)", avg_fact_latency);
        }

        Ok(())
    }

    /// Show help information
    fn show_help(&self) {
        println!("📚 Available Commands:");
        println!("----------------------");
        println!("Scenario Commands:");
        println!("  1, ai_accelerated_graphics    - AI-enhanced graphics demo");
        println!("  2, real_time_fact_checking    - ML-powered fact verification");
        println!("  3, gpu_accelerated_inference  - Neural network on GPU");
        println!("  4, unified_ml_pipeline        - End-to-end ML pipeline");
        println!("  5, cross_platform_performance - System benchmarks");
        println!();
        println!("General Commands:");
        println!("  all        - Run all scenarios sequentially");
        println!("  status     - Show current system status and metrics");
        println!("  help       - Show this help message");
        println!("  quit       - Exit the demo");
        println!();
        println!("🎯 Demo Features:");
        println!("  • Real GPU acceleration with Metal compute shaders");
        println!("  • AI-powered graphics with neural enhancement");
        println!("  • Multi-source ML fact-checking and verification");
        println!("  • Unified AI/ML architecture with performance monitoring");
        println!("  • Cross-platform performance optimization");
    }

    /// Generate final demo report
    async fn generate_final_report(&mut self) -> OxideResult<()> {
        println!("\n📋 Generating Final Demo Report...");

        let report = self.demo.generate_demo_report();

        println!("\n🎯 =========================================");
        println!("📊 OXIDE PLATFORM DEMO SUMMARY REPORT");
        println!("🎯 =========================================\n");

        println!("🕒 Timestamp: {:?}", report.timestamp);
        println!("📊 Total Scenarios: {}", report.total_scenarios);
        println!("✅ Completed Scenarios: {}", report.completed_scenarios);
        println!(
            "📈 Overall Success Rate: {:.1}%\n",
            report.overall_success_rate
        );

        println!("🚀 System Capabilities Demonstrated:");
        for capability in report.system_capabilities {
            println!("  • {}", capability);
        }
        println!();

        println!("📊 Performance Summary:");
        for (metric, value) in report.performance_summary {
            println!("  {}: {}", metric, value);
        }
        println!();

        println!("🎉 Demo completed successfully!");
        println!("💡 The oxide platform showcases:");
        println!("  • Unified AI/ML architecture with GPU acceleration");
        println!("  • Real-time graphics with neural enhancement");
        println!("  • Multi-source fact-checking with ML verification");
        println!("  • Cross-platform performance optimization");
        println!("  • Integrated system architecture");

        Ok(())
    }

    /// Set interactive mode
    pub fn set_interactive_mode(&mut self, interactive: bool) {
        self.interactive_mode = interactive;
    }

    /// Set auto demo mode
    pub fn set_auto_demo(&mut self, auto: bool) {
        self.auto_demo = auto;
    }
}

/// Main demo entry point
pub async fn run_main_demo() -> OxideResult<()> {
    let mut runner = DemoRunner::new();

    // Parse command line arguments to determine mode
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        match args[1].to_lowercase().as_str() {
            "--auto" | "-a" => {
                runner.set_auto_demo(true);
                runner.set_interactive_mode(false);
            }
            "--help" | "-h" => {
                print_demo_usage();
                return Ok(());
            }
            _ => {
                print_demo_usage();
                return Ok(());
            }
        }
    }

    runner.run_demo().await
}

/// Print demo usage information
fn print_demo_usage() {
    println!("🎮 Oxide Platform Unified System Demo");
    println!("=====================================\n");

    println!("Usage:");
    println!("  cargo run --bin oxide-demo              # Interactive mode");
    println!("  cargo run --bin oxide-demo -- --auto    # Automated mode");
    println!("  cargo run --bin oxide-demo -- --help    # Show this help\n");

    println!("Interactive Mode Features:");
    println!("  • Command-line interface for scenario selection");
    println!("  • Real-time system status and metrics");
    println!("  • Detailed performance monitoring");
    println!("  • Comprehensive demo report generation\n");

    println!("Automated Mode Features:");
    println!("  • Runs all scenarios sequentially");
    println!("  • Generates comprehensive report");
    println!("  • No user interaction required\n");

    println!("Demo Scenarios:");
    println!("  1. AI-Accelerated Graphics    - GPU-enhanced rendering");
    println!("  2. Real-Time Fact-Checking    - ML-powered verification");
    println!("  3. GPU-Accelerated Inference  - Neural networks on Metal");
    println!("  4. Unified ML Pipeline        - End-to-end AI/ML workflow");
    println!("  5. Cross-Platform Performance - System-wide benchmarks\n");

    println!("🎯 This demo showcases the hyper-integrated oxide platform");
    println!("   combining GPU acceleration, AI/ML, graphics, and security");
    println!("   into a unified, high-performance system architecture.");
}

/// Demo configuration
#[derive(Debug, Clone)]
pub struct DemoConfig {
    pub enable_gpu_acceleration: bool,
    pub enable_fact_checking: bool,
    pub enable_graphics_effects: bool,
    pub run_all_scenarios: bool,
    pub scenario_timeout_seconds: u64,
    pub auto_mode: bool,
}

impl Default for DemoConfig {
    fn default() -> Self {
        Self {
            enable_gpu_acceleration: true,
            enable_fact_checking: true,
            enable_graphics_effects: true,
            run_all_scenarios: false,
            scenario_timeout_seconds: 30,
            auto_mode: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demo_runner_creation() {
        let mut rt = crate::custom_tokio::Runtime::new()expect("demo: should not fail");
        rt.block_on(async {
            let runner = DemoRunner::new();
            assert!(runner.interactive_mode);
            assert!(!runner.auto_demo);
        });
    }

    #[test]
    fn test_demo_initialization() {
        let mut rt = crate::custom_tokio::Runtime::new()expect("demo: should not fail");
        rt.block_on(async {
            let mut runner = DemoRunner::new();
            let result = runner.initialize_demo().await;
            assert!(result.is_ok());
        });
    }

    #[test]
    fn test_demo_config_creation() {
        let config = DemoConfig::default();
        assert!(config.enable_gpu_acceleration);
        assert!(config.enable_fact_checking);
        assert!(config.enable_graphics_effects);
        assert_eq!(config.scenario_timeout_seconds, 30);
    }
}
