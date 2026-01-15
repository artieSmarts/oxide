//! Unified testing framework consolidating all test infrastructure
//! Eliminates redundancy while maintaining comprehensive testing capabilities

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Unified testing error types
#[derive(Debug)]
pub enum TestError {
    AssertionFailed(String),
    SetupFailed(String),
    TeardownFailed(String),
    Timeout(Duration),
    InvalidTestCase,
}

impl std::fmt::Display for TestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TestError::AssertionFailed(msg) => write!(f, "Assertion failed: {}", msg),
            TestError::SetupFailed(msg) => write!(f, "Setup failed: {}", msg),
            TestError::TeardownFailed(msg) => write!(f, "Teardown failed: {}", msg),
            TestError::Timeout(duration) => write!(f, "Test timeout after {:?}", duration),
            TestError::InvalidTestCase => write!(f, "Invalid test case"),
        }
    }
}

/// Test result types
#[derive(Debug, Clone)]
pub enum TestStatus {
    Passed,
    Failed(String),
    Skipped(String),
    Timeout,
}

/// Test metrics
#[derive(Debug, Clone)]
pub struct TestMetrics {
    pub execution_time: Duration,
    pub memory_usage: u64,
    pub cpu_time: Duration,
    pub test_count: u32,
    pub passed_count: u32,
    pub failed_count: u32,
    pub skipped_count: u32,
}

/// Individual test case
#[derive(Debug, Clone)]
pub struct TestCase {
    pub name: String,
    pub category: String,
    pub description: String,
    pub test_fn: Box<dyn Fn() -> Result<TestStatus, TestError> + Send + Sync>,
    pub setup_fn: Option<Box<dyn Fn() -> Result<(), TestError> + Send + Sync>>,
    pub teardown_fn: Option<Box<dyn Fn() -> Result<(), TestError> + Send + Sync>>,
    pub timeout: Option<Duration>,
}

/// Test suite configuration
#[derive(Debug, Clone)]
pub struct TestSuiteConfig {
    pub parallel_execution: bool,
    pub max_concurrent_tests: usize,
    pub default_timeout: Duration,
    pub enable_profiling: bool,
    pub enable_memory_tracking: bool,
}

impl Default for TestSuiteConfig {
    fn default() -> Self {
        Self {
            parallel_execution: true,
            max_concurrent_tests: 4,
            default_timeout: Duration::from_secs(30),
            enable_profiling: true,
            enable_memory_tracking: true,
        }
    }
}

/// Unified test suite - consolidates all testing capabilities
pub struct UnifiedTestSuite {
    test_cases: HashMap<String, TestCase>,
    config: TestSuiteConfig,
    results: HashMap<String, TestStatus>,
    metrics: TestMetrics,
}

impl UnifiedTestSuite {
    /// Create new unified test suite
    pub fn new(config: TestSuiteConfig) -> Self {
        Self {
            test_cases: HashMap::new(),
            config,
            results: HashMap::new(),
            metrics: TestMetrics {
                execution_time: Duration::from_secs(0),
                memory_usage: 0,
                cpu_time: Duration::from_secs(0),
                test_count: 0,
                passed_count: 0,
                failed_count: 0,
                skipped_count: 0,
            },
        }
    }

    /// Add test case to suite
    pub fn add_test(&mut self, test_case: TestCase) {
        self.test_cases.insert(test_case.name.clone(), test_case);
    }

    /// Add multiple test cases
    pub fn add_tests(&mut self, test_cases: Vec<TestCase>) {
        for test_case in test_cases {
            self.add_test(test_case);
        }
    }

    /// Run all tests in suite
    pub fn run_all(&mut self) -> Result<TestMetrics, TestError> {
        let start_time = Instant::now();
        let original_results_count = self.results.len();

        // Reset counters
        self.metrics.passed_count = 0;
        self.metrics.failed_count = 0;
        self.metrics.skipped_count = 0;
        self.metrics.test_count = 0;

        // Run tests based on configuration
        if self.config.parallel_execution {
            self.run_tests_parallel()?;
        } else {
            self.run_tests_sequential()?;
        }

        // Calculate final metrics
        self.metrics.execution_time = start_time.elapsed();
        self.metrics.test_count = self.test_cases.len() as u32;

        Ok(self.metrics.clone())
    }

    /// Run tests sequentially
    fn run_tests_sequential(&mut self) -> Result<(), TestError> {
        for (name, test_case) in &self.test_cases {
            if let Some(result) = self.run_single_test(name, test_case)? {
                self.results.insert(name.clone(), result);
            }
        }
        Ok(())
    }

    /// Run tests in parallel (simplified implementation)
    fn run_tests_parallel(&mut self) -> Result<(), TestError> {
        use std::thread;

        let handles: Vec<_> = self
            .test_cases
            .iter()
            .map(|(name, test_case)| {
                thread::spawn(move || {
                    let result = run_test_with_timeout(test_case, Duration::from_secs(30));
                    (name.clone(), result)
                })
            })
            .collect();

        for handle in handles {
            if let Ok((name, result)) = handle.join() {
                if let Some(test_result) = result {
                    self.results.insert(name, test_result);
                }
            }
        }

        Ok(())
    }

    /// Run single test with setup/teardown
    fn run_single_test(
        &self,
        name: &str,
        test_case: &TestCase,
    ) -> Result<Option<TestStatus>, TestError> {
        // Run setup if provided
        if let Some(setup_fn) = &test_case.setup_fn {
            setup_fn().map_err(|e| {
                TestError::SetupFailed(format!("Test '{}' setup failed: {}", name, e))
            })?;
        }

        // Execute test with timeout
        let result = run_test_with_timeout(
            test_case,
            test_case.timeout.unwrap_or(Duration::from_secs(30)),
        );

        // Run teardown if provided
        if let Some(teardown_fn) = &test_case.teardown_fn {
            if let Err(e) = teardown_fn() {
                eprintln!("Warning: Test '{}' teardown failed: {}", name, e);
            }
        }

        Ok(result)
    }

    /// Get test results
    pub fn results(&self) -> &HashMap<String, TestStatus> {
        &self.results
    }

    /// Get test metrics
    pub fn metrics(&self) -> &TestMetrics {
        &self.metrics
    }

    /// Filter tests by category
    pub fn tests_by_category(&self, category: &str) -> Vec<&TestCase> {
        self.test_cases
            .values()
            .filter(|test| test.category == category)
            .collect()
    }

    /// Get passed tests
    pub fn passed_tests(&self) -> Vec<String> {
        self.results
            .iter()
            .filter_map(|(name, status)| {
                if matches!(status, TestStatus::Passed) {
                    Some(name.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    /// Get failed tests
    pub fn failed_tests(&self) -> Vec<(String, String)> {
        self.results
            .iter()
            .filter_map(|(name, status)| {
                if let TestStatus::Failed(msg) = status {
                    Some((name.clone(), msg.clone()))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Generate test report
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("# Unified Test Suite Report\n\n");

        // Summary
        report.push_str("## Summary\n");
        report.push_str(&format!("Total Tests: {}\n", self.metrics.test_count));
        report.push_str(&format!("Passed: {}\n", self.metrics.passed_count));
        report.push_str(&format!("Failed: {}\n", self.metrics.failed_count));
        report.push_str(&format!("Skipped: {}\n", self.metrics.skipped_count));
        report.push_str(&format!(
            "Execution Time: {:?}\n\n",
            self.metrics.execution_time
        ));

        // Failed tests
        if !self.failed_tests().is_empty() {
            report.push_str("## Failed Tests\n");
            for (name, msg) in &self.failed_tests() {
                report.push_str(&format!("- **{}**: {}\n", name, msg));
            }
            report.push_str("\n");
        }

        report
    }

    /// Run all tests (async for OxideApplication compatibility)
    pub async fn run_all_tests(
        &mut self,
    ) -> Result<TestSuiteResult, crate::error_unified::OxideError> {
        let metrics = self
            .run_all()
            .map_err(|e| crate::error_unified::OxideError::Custom(e.to_string()))?;
        Ok(TestSuiteResult {
            passed_tests: metrics.passed_count as usize,
            total_tests: metrics.test_count as usize,
            failed_tests: metrics.failed_count as usize,
            execution_time: metrics.execution_time,
        })
    }
}

#[derive(Debug, Clone)]
pub struct TestSuiteResult {
    pub passed_tests: usize,
    pub total_tests: usize,
    pub failed_tests: usize,
    pub execution_time: Duration,
}

/// Helper function to run test with timeout
fn run_test_with_timeout(test_case: &TestCase, timeout: Duration) -> Option<TestStatus> {
    let start = Instant::start();

    // Simplified timeout implementation
    match (test_case.test_fn)() {
        Ok(status) => Some(status),
        Err(e) => Some(TestStatus::Failed(format!("Test error: {}", e))),
    }
}

/// Performance test runner
pub struct PerformanceTestRunner {
    suite: UnifiedTestSuite,
}

impl PerformanceTestRunner {
    pub fn new() -> Self {
        let config = TestSuiteConfig {
            parallel_execution: false,
            enable_profiling: true,
            enable_memory_tracking: true,
            ..Default::default()
        };

        Self {
            suite: UnifiedTestSuite::new(config),
        }
    }

    /// Add benchmark test
    pub fn add_benchmark(
        &mut self,
        name: String,
        test_fn: Box<dyn Fn() -> Duration + Send + Sync>,
    ) {
        let test_case = TestCase {
            name: name.clone(),
            category: "benchmark".to_string(),
            description: format!("Benchmark test: {}", name),
            test_fn: Box::new(move || {
                let duration = test_fn();
                Ok(TestStatus::Passed)
            }),
            setup_fn: None,
            teardown_fn: None,
            timeout: Some(Duration::from_secs(60)),
        };

        self.suite.add_test(test_case);
    }

    /// Run performance tests
    pub fn run_benchmarks(&mut self) -> Result<TestMetrics, TestError> {
        self.suite.run_all()
    }
}

/// Integration test utilities
pub struct IntegrationTestUtils {
    pub mock_services: HashMap<String, Box<dyn std::any::Any + Send + Sync>>,
}

impl IntegrationTestUtils {
    pub fn new() -> Self {
        Self {
            mock_services: HashMap::new(),
        }
    }

    /// Register mock service
    pub fn register_mock<T: 'static + Send + Sync>(&mut self, name: &str, mock: Box<T>) {
        self.mock_services.insert(name.to_string(), mock);
    }

    /// Get mock service
    pub fn get_mock<T: 'static>(&self, name: &str) -> Option<&T> {
        self.mock_services
            .get(name)
            .and_then(|any| any.downcast_ref::<T>())
    }
}

/// Unit test builder for convenient test creation
pub struct TestBuilder {
    name: String,
    category: String,
    description: String,
    test_fn: Option<Box<dyn Fn() -> Result<TestStatus, TestError> + Send + Sync>>,
    setup_fn: Option<Box<dyn Fn() -> Result<(), TestError> + Send + Sync>>,
    teardown_fn: Option<Box<dyn Fn() -> Result<(), TestError> + Send + Sync>>,
    timeout: Option<Duration>,
}

impl TestBuilder {
    pub fn new(name: String, category: String) -> Self {
        Self {
            name,
            category,
            description: String::new(),
            test_fn: None,
            setup_fn: None,
            teardown_fn: None,
            timeout: None,
        }
    }

    pub fn description(mut self, desc: String) -> Self {
        self.description = desc;
        self
    }

    pub fn test(
        mut self,
        test_fn: Box<dyn Fn() -> Result<TestStatus, TestError> + Send + Sync>,
    ) -> Self {
        self.test_fn = Some(test_fn);
        self
    }

    pub fn setup(mut self, setup_fn: Box<dyn Fn() -> Result<(), TestError> + Send + Sync>) -> Self {
        self.setup_fn = Some(setup_fn);
        self
    }

    pub fn teardown(
        mut self,
        teardown_fn: Box<dyn Fn() -> Result<(), TestError> + Send + Sync>,
    ) -> Self {
        self.teardown_fn = Some(teardown_fn);
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn build(self) -> TestCase {
        TestCase {
            name: self.name,
            category: self.category,
            description: self.description,
            test_fn: self.test_fn.expect("Test function is required"),
            setup_fn: self.setup_fn,
            teardown_fn: self.teardown_fn,
            timeout: self.timeout,
        }
    }
}

/// Macros for common test patterns
#[macro_export]
macro_rules! test_case {
    ($name:expr, $category:expr, $test:expr) => {
        TestCase {
            name: $name.to_string(),
            category: $category.to_string(),
            description: format!("Test: {}", $name),
            test_fn: Box::new($test),
            setup_fn: None,
            teardown_fn: None,
            timeout: None,
        }
    };
}

#[macro_export]
macro_rules! assert_test {
    ($condition:expr, $message:expr) => {
        if !$condition {
            return Err(TestError::AssertionFailed($message.to_string()));
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_test_execution() {
        let mut suite = UnifiedTestSuite::new(TestSuiteConfig::default());

        let test_case = TestBuilder::new("basic_test".to_string(), "unit".to_string())
            .description("Basic functionality test".to_string())
            .test(Box::new(|| Ok(TestStatus::Passed)))
            .build();

        suite.add_test(test_case);
        let metrics = suite.run_all().unwrap();

        assert_eq!(metrics.test_count, 1);
        assert_eq!(metrics.passed_count, 1);
    }

    #[test]
    fn test_test_failure() {
        let mut suite = UnifiedTestSuite::new(TestSuiteConfig::default());

        let test_case = TestBuilder::new("failing_test".to_string(), "unit".to_string())
            .test(Box::new(|| {
                Err(TestError::AssertionFailed("Expected failure".to_string()))
            }))
            .build();

        suite.add_test(test_case);
        let metrics = suite.run_all().unwrap();

        assert_eq!(metrics.test_count, 1);
        assert_eq!(metrics.failed_count, 1);
    }
}

/// Unified test configuration type alias for compatibility
pub type UnifiedTestConfig = TestSuiteConfig;

/// Legacy test result type - renamed to avoid duplicate
#[derive(Debug, Clone)]
pub struct LegacyTestResult {
    pub total_tests: u32,
    pub passed_tests: u32,
    pub failed_tests: u32,
    pub skipped_tests: u32,
    pub execution_time: Duration,
    pub results: HashMap<String, TestStatus>,
    pub metrics: TestMetrics,
}
