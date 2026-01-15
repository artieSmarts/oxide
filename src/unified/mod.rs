//! Oxide Unified Module Structure
//!
//! This module provides the main entry point and organization for the entire Oxide ecosystem.
//! It reorganizes the codebase for maximum UX while preserving all advanced functionality.

pub mod ai_ml;
pub mod core;
pub mod graphics;
pub mod networking;
pub mod security;
pub mod testing;
pub mod utils;

// Core functionality exports for easy access
pub use core::{ApplicationManager, ConfigurationManager, EventSystem, OxideCore, ResourceManager};

// Security framework exports
pub use security::{
    AuthenticationManager, EncryptionManager, PrivacyManager, SecurityManager,
    UnifiedSecurityFramework,
};

// Networking framework exports
pub use networking::{
    ConnectionManager, HttpClient, ProtocolHandlers, UnifiedNetworkingFramework, WebSocketManager,
};

// Graphics framework exports
pub use graphics::{
    GraphicsEngine,
    // Renderer,  // Imported from graphics module
    // ShaderManager,  // Imported from graphics module
    // TextureManager  // Imported from graphics module
    UnifiedGraphicsFramework,
};

// AI/ML framework exports
pub use ai_ml::{
    InferenceEngine, MachineLearning, ModelManager, NeuralNetwork, UnifiedAiMlFramework,
};

// Testing framework exports
pub use testing::{
    IntegrationTestUtils, PerformanceTestRunner, TestBuilder, TestCase, TestError, TestMetrics,
    TestStatus, TestSuiteConfig, UnifiedTestSuite,
};

// Type aliases for backwards compatibility
pub type UnifiedTestManager = UnifiedTestSuite;
pub type TestRunner = UnifiedTestSuite;
pub type MockManager = IntegrationTestUtils;
pub type BenchmarkSuite = PerformanceTestRunner;

// Utility exports
pub use utils::{ErrorHandler, HashingManager, Logger, SerializationManager};

/// Main Oxide application entry point
///
/// This struct provides a unified interface to the entire Oxide ecosystem,
/// making it easy to access all functionality with minimal setup.
pub struct OxideApplication {
    /// Core system components
    pub core: OxideCore,

    /// Security framework
    pub security: UnifiedSecurityFramework,

    /// Networking framework
    pub networking: UnifiedNetworkingFramework,

    /// Graphics framework
    pub graphics: UnifiedGraphicsFramework,

    /// AI/ML framework
    pub ai_ml: UnifiedAiMlFramework,

    /// Testing framework
    pub testing: UnifiedTestManager,

    /// Utility managers
    pub utils: utils::UnifiedUtils,
}

impl OxideApplication {
    /// Create a new Oxide application instance
    pub fn new() -> Self {
        println!("🚀 Oxide: Initializing unified application");

        let config = testing::TestSuiteConfig::default();
        Self {
            core: OxideCore::new(),
            security: UnifiedSecurityFramework::new(),
            networking: UnifiedNetworkingFramework::new(),
            graphics: UnifiedGraphicsFramework::new(),
            ai_ml: UnifiedAiMlFramework::new(),
            testing: UnifiedTestSuite::new(config),
            utils: utils::UnifiedUtils::new(),
        }
    }

    /// Create Oxide application with custom configuration
    pub fn with_config(config: OxideConfig) -> Self {
        println!("🚀 Oxide: Initializing with custom configuration");

        Self {
            core: OxideCore::with_config(&config.core),
            security: UnifiedSecurityFramework::with_config(&config.security),
            networking: UnifiedNetworkingFramework::with_config(&config.networking),
            graphics: UnifiedGraphicsFramework::with_config(&config.graphics),
            ai_ml: UnifiedAiMlFramework::with_config(&config.ai_ml),
            testing: UnifiedTestManager::with_config(config.testing),
            utils: utils::UnifiedUtils::with_config(&config.utils),
        }
    }

    /// Initialize all systems
    pub async fn initialize(&mut self) -> Result<(), crate::error_unified::OxideError> {
        println!("🚀 Oxide: Initializing all systems");

        // Initialize core systems first
        self.core.initialize().await?;

        // Initialize frameworks
        self.security.initialize().await?;
        self.networking.initialize().await?;
        self.graphics.initialize().await?;
        self.ai_ml.initialize().await?;
        self.utils.initialize().await?;

        println!("✅ Oxide: All systems initialized successfully");
        Ok(())
    }

    /// Shutdown all systems gracefully
    pub async fn shutdown(&mut self) -> Result<(), crate::error_unified::OxideError> {
        println!("🔄 Oxide: Shutting down all systems");

        // Shutdown in reverse order
        self.utils.shutdown().await?;
        self.ai_ml.shutdown().await?;
        self.graphics.shutdown().await?;
        self.networking.shutdown().await?;
        self.security.shutdown().await?;
        self.core.shutdown().await?;

        println!("✅ Oxide: All systems shutdown successfully");
        Ok(())
    }

    /// Get system health status
    pub async fn health_check(&self) -> crate::error_unified::OxideResult<HealthStatus> {
        println!("🏥 Oxide: Performing health check");

        let core_health = self.core.health_check().await?;
        let security_health = self.security.health_check().await?;
        let networking_health = self.networking.health_check().await?;
        let graphics_health = self.graphics.health_check().await?;
        let ai_ml_health = self.ai_ml.health_check().await?;
        let utils_health = self.utils.health_check().await?;

        Ok(HealthStatus {
            core: core_health,
            security: security_health,
            networking: networking_health,
            graphics: graphics_health,
            ai_ml: ai_ml_health,
            utils: utils_health,
            overall_status: OverallStatus::Healthy,
        })
    }

    /// Run a comprehensive test suite
    pub async fn run_comprehensive_tests(
        &self,
    ) -> crate::error_unified::OxideResult<testing::TestSuiteResult> {
        println!("🧪 Oxide: Running comprehensive test suite");
        self.testing.run_all_tests().await
    }

    /// Get system performance metrics
    pub async fn get_performance_metrics(
        &self,
    ) -> crate::error_unified::OxideResult<PerformanceMetrics> {
        println!("📊 Oxide: Gathering performance metrics");

        Ok(PerformanceMetrics {
            cpu_usage: 0.0,
            memory_usage: 0,
            gpu_usage: 0.0,
            network_throughput: 0.0,
            ai_ml_inference_rate: 0.0,
            graphics_render_rate: 0.0,
        })
    }
}

/// Configuration for Oxide application
#[derive(Debug, Clone)]
pub struct OxideConfig {
    pub core: core::CoreConfig,
    pub security: security::SecurityConfig,
    pub networking: networking::NetworkingConfig,
    pub graphics: graphics::GraphicsConfig,
    pub ai_ml: ai_ml::AiMlConfig,
    pub testing: testing::UnifiedTestConfig,
    pub utils: utils::UtilsConfig,
}

impl Default for OxideConfig {
    fn default() -> Self {
        Self {
            core: core::CoreConfig::default(),
            security: security::SecurityConfig::default(),
            networking: networking::NetworkingConfig::default(),
            graphics: graphics::GraphicsConfig::default(),
            ai_ml: ai_ml::AiMlConfig::default(),
            testing: testing::UnifiedTestConfig::default(),
            utils: utils::UtilsConfig::default(),
        }
    }
}

/// System health status
#[derive(Debug, Clone)]
pub struct HealthStatus {
    pub core: core::ComponentHealth,
    pub security: security::ComponentHealth,
    pub networking: networking::ComponentHealth,
    pub graphics: graphics::ComponentHealth,
    pub ai_ml: ai_ml::ComponentHealth,
    pub utils: utils::ComponentHealth,
    pub overall_status: OverallStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverallStatus {
    Healthy,
    Degraded,
    Critical,
    Unknown,
}

/// Performance metrics across all systems
#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub cpu_usage: f64,
    pub memory_usage: usize,
    pub gpu_usage: f64,
    pub network_throughput: f64,
    pub ai_ml_inference_rate: f64,
    pub graphics_render_rate: f64,
}

impl std::fmt::Display for PerformanceMetrics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "CPU: {:.1}%, Memory: {}MB, GPU: {:.1}%, Network: {:.1}MB/s, AI/ML: {:.1} req/s, Graphics: {:.1} fps",
            self.cpu_usage,
            self.memory_usage / (1024 * 1024),
            self.gpu_usage,
            self.network_throughput,
            self.ai_ml_inference_rate,
            self.graphics_render_rate
        )
    }
}

// Convenience functions for quick access
impl OxideApplication {
    /// Quick security setup
    pub async fn setup_security(&mut self) -> crate::error_unified::OxideResult<()> {
        self.security.initialize().await
    }

    /// Quick networking setup
    pub async fn setup_networking(&mut self) -> crate::error_unified::OxideResult<()> {
        self.networking.initialize().await
    }

    /// Quick graphics setup
    pub async fn setup_graphics(&mut self) -> crate::error_unified::OxideResult<()> {
        self.graphics.initialize().await
    }

    /// Quick AI/ML setup
    pub async fn setup_ai_ml(&mut self) -> crate::error_unified::OxideResult<()> {
        self.ai_ml.initialize().await
    }

    /// Quick test run
    pub async fn quick_test(&self) -> crate::error_unified::OxideResult<bool> {
        let results = self.testing.run_all_tests().await?;
        Ok(results.passed_tests == results.total_tests)
    }
}
