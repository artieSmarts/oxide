//! Emergency Input Validation Layer for Universal Model Security
//! Provides comprehensive input sanitization and injection attack prevention

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;
use crate::error_unified::OxideError;

/// Validation result types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationResult {
    /// Input is valid and safe
    Valid,
    /// Input contains potentially malicious content
    Suspicious { reason: String, severity: ThreatLevel },
    /// Input is definitely malicious and should be rejected
    Malicious { reason: String, attack_type: AttackType },
}

/// Threat levels for suspicious input
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreatLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// Attack types detected
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttackType {
    SqlInjection,
    CrossSiteScripting,
    PathTraversal,
    CommandInjection,
    TemplateInjection,
    JsonInjection,
    XmlInjection,
    NoSqlInjection,
}

/// Input validation configuration
#[derive(Debug, Clone)]
pub struct ValidationConfig {
    pub enable_sql_injection_detection: bool,
    pub enable_xss_detection: bool,
    pub enable_path_traversal_detection: bool,
    pub enable_command_injection_detection: bool,
    pub enable_template_injection_detection: bool,
    pub max_input_length: usize,
    pub enable_performance_monitoring: bool,
    pub strict_mode: bool,
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            enable_sql_injection_detection: true,
            enable_xss_detection: true,
            enable_path_traversal_detection: true,
            enable_command_injection_detection: true,
            enable_template_injection_detection: true,
            max_input_length: 1_000_000, // 1MB
            enable_performance_monitoring: true,
            strict_mode: false,
        }
    }
}

/// Comprehensive input validation layer
pub struct InputValidationLayer {
    config: ValidationConfig,
    sql_patterns: Arc<HashSet<String>>,
    xss_patterns: Arc<HashSet<String>>,
    path_traversal_patterns: Arc<HashSet<String>>,
    command_injection_patterns: Arc<HashSet<String>>,
    template_injection_patterns: Arc<HashSet<String>>,
    performance_stats: Arc<std::sync::Mutex<ValidationPerformanceStats>>,
}

/// Performance statistics for validation operations
#[derive(Debug, Clone, Default)]
pub struct ValidationPerformanceStats {
    pub total_validations: u64,
    pub avg_validation_time_ms: f64,
    pub min_validation_time_ms: f64,
    pub max_validation_time_ms: f64,
    pub last_validation_time: Option<Instant>,
}

impl InputValidationLayer {
    /// Create a new input validation layer
    pub fn new(config: ValidationConfig) -> Self {
        Self {
            sql_patterns: Arc::new(Self::initialize_sql_patterns()),
            xss_patterns: Arc::new(Self::initialize_xss_patterns()),
            path_traversal_patterns: Arc::new(Self::initialize_path_traversal_patterns()),
            command_injection_patterns: Arc::new(Self::initialize_command_injection_patterns()),
            template_injection_patterns: Arc::new(Self::initialize_template_injection_patterns()),
            config,
            performance_stats: Arc::new(std::sync::Mutex::new(ValidationPerformanceStats::default())),
        }
    }

    /// Validate input for security threats
    pub fn validate_input(&self, input: &str, context: ValidationContext) -> Result<ValidationResult, OxideError> {
        let start_time = if self.config.enable_performance_monitoring {
            Some(Instant::now())
        } else {
            None
        };

        // Basic length check
        if input.len() > self.config.max_input_length {
            return Ok(ValidationResult::Malicious {
                reason: format!("Input exceeds maximum length limit: {} > {}", 
                    input.len(), self.config.max_input_length),
                attack_type: AttackType::TemplateInjection,
            });
        }

        // Multi-layer validation
        let mut result = ValidationResult::Valid;

        // SQL injection detection
        if self.config.enable_sql_injection_detection {
            let sql_result = self.detect_sql_injection(input);
            result = self.merge_validation_results(result, sql_result);
        }

        // XSS detection
        if self.config.enable_xss_detection {
            let xss_result = self.detect_xss(input);
            result = self.merge_validation_results(result, xss_result);
        }

        // Path traversal detection
        if self.config.enable_path_traversal_detection {
            let path_result = self.detect_path_traversal(input);
            result = self.merge_validation_results(result, path_result);
        }

        // Command injection detection
        if self.config.enable_command_injection_detection {
            let cmd_result = self.detect_command_injection(input);
            result = self.merge_validation_results(result, cmd_result);
        }

        // Template injection detection
        if self.config.enable_template_injection_detection {
            let template_result = self.detect_template_injection(input);
            result = self.merge_validation_results(result, template_result);
        }

        // Context-specific validation
        let context_result = self.validate_context_specific(input, context);
        result = self.merge_validation_results(result, context_result);

        // Update performance statistics
        if let Some(start) = start_time {
            self.update_performance_stats(start.elapsed());
        }

        Ok(result)
    }

    /// Sanitize input to make it safe
    pub fn sanitize_input(&self, input: &str, context: ValidationContext) -> Result<String, OxideError> {
        let validation_result = self.validate_input(input, context)?;
        
        match validation_result {
            ValidationResult::Valid => Ok(input.to_string()),
            ValidationResult::Suspicious { reason, .. } => {
                // Sanitize suspicious input
                Ok(self.sanitize_suspicious_input(input, context))
            },
            ValidationResult::Malicious { reason, .. } => {
                Err(OxideError::Security(format!("Input rejected due to security threat: {}", reason)))
            }
        }
    }

    /// Get performance statistics
    pub fn get_performance_stats(&self) -> ValidationPerformanceStats {
        self.performance_stats.lock().unwrap().clone()
    }

    /// Reset performance statistics
    pub fn reset_performance_stats(&self) {
        let mut stats = self.performance_stats.lock().unwrap();
        *stats = ValidationPerformanceStats::default();
    }

    /// Detect SQL injection patterns
    fn detect_sql_injection(&self, input: &str) -> ValidationResult {
        let input_lower = input.to_lowercase();
        
        // Common SQL injection patterns
        let dangerous_patterns = [
            "union select", "drop table", "delete from", "insert into", "update set",
            "xp_cmdshell", "sp_executesql", "information_schema", "pg_sleep", "benchmark",
            "or 1=1", "union all select", "drop database", "alter table",
            "script", "javascript:", "vbscript:", "onload=", "onerror=", "onclick=",
            "<iframe", "<object", "<embed", "<applet", "<meta", "<link", "<style",
            "<img", "<body", "<html", "<div", "<span", "<script", "</script>",
            "document.cookie", "document.location", "window.location", "eval(",
            "expression(", "javascript:", "vbscript:", "onload=", "onerror=",
        ];

        for pattern in &dangerous_patterns {
            if input_lower.contains(pattern) {
                return ValidationResult::Malicious {
                    reason: format!("SQL injection pattern detected: {}", pattern),
                    attack_type: AttackType::SqlInjection,
                };
            }
        }

        // Check for single quotes and SQL keywords
        let has_single_quotes = input.contains('\'') || input.contains('"');
        let has_sql_keywords = self.contains_sql_keywords(&input_lower);
        
        if has_single_quotes && has_sql_keywords {
            return ValidationResult::Suspicious {
                reason: "Input contains SQL keywords with quotes".to_string(),
                severity: ThreatLevel::Medium,
            };
        }

        ValidationResult::Valid
    }

    /// Detect XSS patterns
    fn detect_xss(&self, input: &str) -> ValidationResult {
        let input_lower = input.to_lowercase();
        
        // XSS patterns
        let xss_patterns = [
            "<script", "javascript:", "vbscript:", "onload=", "onerror=", "onclick=",
            "<iframe", "<object", "<embed", "<applet", "<meta", "<link", "<style",
            "<img", "<body", "<html", "<div", "<span", "</script>",
            "document.cookie", "document.location", "window.location", "eval(",
            "expression(", "<svg onload=", "<img src=x onerror=", "<iframe src=",
            "<body onload=", "<input onfocus=", "<select onchange=", "<textarea onkeypress=",
        ];

        for pattern in &xss_patterns {
            if input_lower.contains(pattern) {
                return ValidationResult::Malicious {
                    reason: format!("XSS pattern detected: {}", pattern),
                    attack_type: AttackType::CrossSiteScripting,
                };
            }
        }

        ValidationResult::Valid
    }

    /// Detect path traversal patterns
    fn detect_path_traversal(&self, input: &str) -> ValidationResult {
        // Path traversal patterns
        let path_patterns = [
            "../", "..\\", "....//", "....\\\\", "%2e%2e%2f", "%2e%2e%5c",
            "..%252f", "..%255c", "%c0%af", "/etc/passwd", "/etc/shadow",
            "boot.ini", "win.ini", "web.config", "global.asax", "access.log",
            "error.log", "apache.log", "syslog", "auth.log", "debug.log",
        ];

        for pattern in &path_patterns {
            if input.contains(pattern) {
                return ValidationResult::Malicious {
                    reason: format!("Path traversal pattern detected: {}", pattern),
                    attack_type: AttackType::PathTraversal,
                };
            }
        }

        ValidationResult::Valid
    }

    /// Detect command injection patterns
    fn detect_command_injection(&self, input: &str) -> ValidationResult {
        let input_lower = input.to_lowercase();
        
        // Command injection patterns
        let cmd_patterns = [
            "; rm -rf", "; del /s", "&& rm", "&& del", "|| rm", "|| del",
            "| rm", "| del", "`rm", "$(rm", "$(cmd)", "wget", "curl",
            "nc -e", "netcat", "telnet", "ftp", "ssh", "bash", "sh",
            "cmd.exe", "powershell", "certutil", "bitsadmin", "regsvr32",
            "rundll32", "regedit", "reg", "sc", "taskkill", "tasklist",
            "ps ", "kill ", "pkill ", "killall ", "xkill ",
        ];

        for pattern in &cmd_patterns {
            if input_lower.contains(pattern) {
                return ValidationResult::Malicious {
                    reason: format!("Command injection pattern detected: {}", pattern),
                    attack_type: AttackType::CommandInjection,
                };
            }
        }

        ValidationResult::Valid
    }

    /// Detect template injection patterns
    fn detect_template_injection(&self, input: &str) -> ValidationResult {
        // Template injection patterns for various engines
        let template_patterns = [
            "{{", "}}", "${", "}", "<%", "%>", "${7*7}", "{{7*7}}",
            "{{config.__class__.__init__.__globals__[os].popen('ls').read()}}",
            "${7/0}", "{{7/0}}", "<%=7*7%>", "#{7*7}", "${{7*7}}",
            "${jndi:ldap://", "${jndi:dns://", "${::-j}", "${::-j}",
            "${{7*7}}", "#set($x=7*7)${x}", "{{#set x=7*7}}{{x}}{{/set}}",
        ];

        for pattern in &template_patterns {
            if input.contains(pattern) {
                return ValidationResult::Malicious {
                    reason: format!("Template injection pattern detected: {}", pattern),
                    attack_type: AttackType::TemplateInjection,
                };
            }
        }

        ValidationResult::Valid
    }

    /// Validate input based on context
    fn validate_context_specific(&self, input: &str, context: ValidationContext) -> ValidationResult {
        match context {
            ValidationContext::HtmlContent => self.validate_html_content(input),
            ValidationContext::SqlQuery => self.validate_sql_context(input),
            ValidationContext::FilePath => self.validate_file_path(input),
            ValidationContext::Url => self.validate_url(input),
            ValidationContext::JsonData => self.validate_json_data(input),
            ValidationContext::XmlData => self.validate_xml_data(input),
            ValidationContext::CommandArgument => self.validate_command_argument(input),
            ValidationContext::Generic => ValidationResult::Valid,
        }
    }

    /// Validate HTML content specifically
    fn validate_html_content(&self, input: &str) -> ValidationResult {
        // Check for dangerous HTML tags
        let dangerous_tags = [
            "script", "object", "embed", "applet", "frame", "frameset",
            "iframe", "meta", "link", "style", "base", "head", "html", "body",
        ];

        for tag in &dangerous_tags {
            let tag_pattern = format!("<{}>", tag);
            if input.to_lowercase().contains(&tag_pattern) {
                return ValidationResult::Malicious {
                    reason: format!("Dangerous HTML tag detected: {}", tag),
                    attack_type: AttackType::CrossSiteScripting,
                };
            }
        }

        ValidationResult::Valid
    }

    /// Validate SQL query context
    fn validate_sql_context(&self, input: &str) -> ValidationResult {
        // More strict validation for SQL queries
        let sql_result = self.detect_sql_injection(input);
        
        // Additional checks for SQL-specific threats
        if input.contains("'") && !input.contains("''") {
            return ValidationResult::Suspicious {
                reason: "Unescaped single quote in SQL context".to_string(),
                severity: ThreatLevel::High,
            };
        }

        sql_result
    }

    /// Validate file path context
    fn validate_file_path(&self, input: &str) -> ValidationResult {
        // Check for absolute paths in restricted contexts
        if input.starts_with('/') && !input.starts_with("/tmp/") && !input.starts_with("/var/tmp/") {
            return ValidationResult::Suspicious {
                reason: "Absolute path detected in file path context".to_string(),
                severity: ThreatLevel::Medium,
            };
        }

        // Check for Windows absolute paths
        if input.len() > 2 && input.chars().nth(1) == Some(':') && 
           (input.chars().nth(0).unwrap().is_alphabetic()) {
            return ValidationResult::Suspicious {
                reason: "Windows absolute path detected".to_string(),
                severity: ThreatLevel::Medium,
            };
        }

        self.detect_path_traversal(input)
    }

    /// Validate URL context
    fn validate_url(&self, input: &str) -> ValidationResult {
        // Check for dangerous URL schemes
        let dangerous_schemes = [
            "javascript:", "vbscript:", "data:", "file:", "ftp:", "gopher:",
            "h323:", "ipp:", "https:", "http:", "mailto:", "mid:", "cid:",
            "news:", "nntp:", "prospero:", "telnet:", "rlogin:", "tn3270:",
            "wais:", "xmpp:", "dom:", "朵朵:", "mocha:", "livescript:",
        ];

        for scheme in &dangerous_schemes {
            if input.to_lowercase().starts_with(scheme) {
                return ValidationResult::Malicious {
                    reason: format!("Dangerous URL scheme detected: {}", scheme),
                    attack_type: AttackType::CrossSiteScripting,
                };
            }
        }

        ValidationResult::Valid
    }

    /// Validate JSON data context
    fn validate_json_data(&self, input: &str) -> ValidationResult {
        // Check for JSON injection patterns
        if input.contains("${") || input.contains("{{") || input.contains("<%") {
            return ValidationResult::Malicious {
                reason: "Template injection pattern detected in JSON".to_string(),
                attack_type: AttackType::JsonInjection,
            };
        }

        ValidationResult::Valid
    }

    /// Validate XML data context
    fn validate_xml_data(&self, input: &str) -> ValidationResult {
        // Check for XML injection patterns
        let xml_patterns = [
            "<!ENTITY", "<!DOCTYPE", "<?xml", "CDATA[", "]]>",
            "<script>", "<iframe>", "<object>",
        ];

        for pattern in &xml_patterns {
            if input.contains(pattern) {
                return ValidationResult::Malicious {
                    reason: format!("XML injection pattern detected: {}", pattern),
                    attack_type: AttackType::XmlInjection,
                };
            }
        }

        ValidationResult::Valid
    }

    /// Validate command argument context
    fn validate_command_argument(&self, input: &str) -> ValidationResult {
        // Check for command injection patterns
        let cmd_result = self.detect_command_injection(input);

        // Additional checks for command arguments
        if input.contains('|') || input.contains(';') || input.contains('&') {
            return ValidationResult::Malicious {
                reason: "Shell metacharacters detected in command argument".to_string(),
                attack_type: AttackType::CommandInjection,
            };
        }

        cmd_result
    }

    /// Sanitize suspicious input
    fn sanitize_suspicious_input(&self, input: &str, context: ValidationContext) -> String {
        let sanitized = match context {
            ValidationContext::HtmlContent => self.sanitize_html(input),
            ValidationContext::SqlQuery => self.sanitize_sql(input),
            ValidationContext::FilePath => self.sanitize_path(input),
            ValidationContext::Url => self.sanitize_url(input),
            ValidationContext::JsonData => self.sanitize_json(input),
            ValidationContext::XmlData => self.sanitize_xml(input),
            ValidationContext::CommandArgument => self.sanitize_command(input),
            ValidationContext::Generic => self.sanitize_generic(input),
        };

        sanitized
    }

    /// Sanitize HTML content
    fn sanitize_html(&self, input: &str) -> String {
        input
            .replace('&', "&")
            .replace('<', "<")
            .replace('>', ">")
            .replace('"', """)
            .replace('\'', "&#x27;")
            .replace('/', "&#x2F;")
    }

    /// Sanitize SQL content
    fn sanitize_sql(&self, input: &str) -> String {
        input.replace('\'', "''").replace('"', "\"\"")
    }

    /// Sanitize file path
    fn sanitize_path(&self, input: &str) -> String {
        input.replace("../", "").replace("..\\", "")
    }

    /// Sanitize URL
    fn sanitize_url(&self, input: &str) -> String {
        input.replace("javascript:", "").replace("vbscript:", "")
    }

    /// Sanitize JSON content
    fn sanitize_json(&self, input: &str) -> String {
        input
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    }

    /// Sanitize XML content
    fn sanitize_xml(&self, input: &str) -> String {
        input
            .replace('&', "&")
            .replace('<', "<")
            .replace('>', ">")
            .replace('"', """)
            .replace('\'', "'")
    }

    /// Sanitize command argument
    fn sanitize_command(&self, input: &str) -> String {
        input
            .replace(';', "")
            .replace('&', "")
            .replace('|', "")
            .replace('<', "")
            .replace('>', "")
            .replace('$', "")
            .replace('`', "")
            .replace('(', "")
            .replace(')', "")
    }

    /// Sanitize generic input
    fn sanitize_generic(&self, input: &str) -> String {
        input
            .replace('<', "<")
            .replace('>', ">")
            .replace('"', """)
            .replace('\'', "&#x27;")
    }

    /// Merge validation results (take the most severe)
    fn merge_validation_results(&self, current: ValidationResult, new: ValidationResult) -> ValidationResult {
        match (&current, &new) {
            (ValidationResult::Valid, _) => new,
            (_, ValidationResult::Valid) => current,
            (ValidationResult::Suspicious { .. }, ValidationResult::Suspicious { .. }) => {
                // Take the one with higher severity
                current // Simplified - could be enhanced to compare severity
            },
            (ValidationResult::Suspicious { .. }, ValidationResult::Malicious { .. }) => new,
            (ValidationResult::Malicious { .. }, _) => current,
        }
    }

    /// Check if input contains SQL keywords
    fn contains_sql_keywords(&self, input: &str) -> bool {
        let sql_keywords = [
            "select", "insert", "update", "delete", "create", "drop", "alter",
            "table", "database", "index", "view", "procedure", "function",
            "trigger", "union", "join", "where", "order", "group", "having",
            "distinct", "count", "sum", "avg", "max", "min", "between",
            "like", "in", "is", "null", "not", "and", "or", "case", "when",
            "then", "else", "end", "as", "from", "into", "values", "set",
        ];

        sql_keywords.iter().any(|&keyword| input.contains(keyword))
    }

    /// Update performance statistics
    fn update_performance_stats(&self, duration: std::time::Duration) {
        let mut stats = self.performance_stats.lock().unwrap();
        stats.total_validations += 1;
        stats.last_validation_time = Some(Instant::now());
        
        let duration_ms = duration.as_secs_f64() * 1000.0;
        
        if stats.total_validations == 1 {
            stats.min_validation_time_ms = duration_ms;
            stats.max_validation_time_ms = duration_ms;
            stats.avg_validation_time_ms = duration_ms;
        } else {
            stats.min_validation_time_ms = stats.min_validation_time_ms.min(duration_ms);
            stats.max_validation_time_ms = stats.max_validation_time_ms.max(duration_ms);
            
            // Update running average
            stats.avg_validation_time_ms = 
                (stats.avg_validation_time_ms * (stats.total_validations - 1) as f64 + duration_ms) /
                stats.total_validations as f64;
        }
    }

    /// Initialize SQL injection patterns
    fn initialize_sql_patterns() -> HashSet<String> {
        let mut patterns = HashSet::new();
        patterns.insert("' or '1'='1".to_string());
        patterns.insert("\" or \"1\"=\"1".to_string());
        patterns.insert("' or 1=1--".to_string());
        patterns.insert("\" or 1=1--".to_string());
        patterns.insert("union select".to_string());
        patterns.insert("drop table".to_string());
        patterns.insert("delete from".to_string());
        patterns.insert("insert into".to_string());
        patterns
    }

    /// Initialize XSS patterns
    fn initialize_xss_patterns() -> HashSet<String> {
        let mut patterns = HashSet::new();
        patterns.insert("<script".to_string());
        patterns.insert("javascript:".to_string());
        patterns.insert("vbscript:".to_string());
        patterns.insert("onload=".to_string());
        patterns.insert("onerror=".to_string());
        patterns.insert("<iframe".to_string());
        patterns.insert("document.cookie".to_string());
        patterns.insert("document.location".to_string());
        patterns
    }

    /// Initialize path traversal patterns
    fn initialize_path_traversal_patterns() -> HashSet<String> {
        let mut patterns = HashSet::new();
        patterns.insert("../".to_string());
        patterns.insert("..\\".to_string());
        patterns.insert("....//".to_string());
        patterns.insert("....\\\\".to_string());
        patterns.insert("%2e%2e%2f".to_string());
        patterns.insert("%2e%2e%5c".to_string());
        patterns.insert("/etc/passwd".to_string());
        patterns.insert("/etc/shadow".to_string());
        patterns
    }

    /// Initialize command injection patterns
    fn initialize_command_injection_patterns() -> HashSet<String> {
        let mut patterns = HashSet::new();
        patterns.insert("; rm -rf".to_string());
        patterns.insert("; del /s".to_string());
        patterns.insert("&& rm".to_string());
        patterns.insert("| rm".to_string());
        patterns.insert("`rm".to_string());
        patterns.insert("$(rm".to_string());
        patterns.insert("wget".to_string());
        patterns.insert("curl".to_string());
        patterns.insert("nc -e".to_string());
        patterns
    }

    /// Initialize template injection patterns
    fn initialize_template_injection_patterns() -> HashSet<String> {
        let mut patterns = HashSet::new();
        patterns.insert("{{".to_string());
        patterns.insert("}}".to_string());
        patterns.insert("${".to_string());
        patterns.insert("}".to_string());
        patterns.insert("${7*7}".to_string());
        patterns.insert("{{7*7}}".to_string());
        patterns.insert("<%".to_string());
        patterns.insert("%>".to_string());
        patterns
    }
}

/// Validation context types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationContext {
    HtmlContent,
    SqlQuery,
    FilePath,
    Url,
    JsonData,
    XmlData,
    CommandArgument,
    Generic,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sql_injection_detection() {
        let config = ValidationConfig::default();
        let validator = InputValidationLayer::new(config);

        let malicious_inputs = [
            "' OR '1'='1",
            "'; DROP TABLE users; --",
            "1' UNION SELECT password FROM users--",
            "admin'--",
            "' OR 1=1#",
        ];

        for input in &malicious_inputs {
            let result = validator.validate_input(input, ValidationContext::SqlQuery).unwrap();
            assert!(matches!(result, ValidationResult::Malicious { .. }), 
                "Failed to detect SQL injection in: {}", input);
        }
    }

    #[test]
    fn test_xss_detection() {
        let config = ValidationConfig::default();
        let validator = InputValidationLayer::new(config);

        let malicious_inputs = [
            "<script>alert('XSS')</script>",
            "javascript:alert('XSS')",
            "<img src=x onerror=alert('XSS')>",
            "<svg onload=alert('XSS')>",
            "document.cookie",
        ];

        for input in &malicious_inputs {
            let result = validator.validate_input(input, ValidationContext::HtmlContent).unwrap();
            assert!(matches!(result, ValidationResult::Malicious { .. }), 
                "Failed to detect XSS in: {}", input);
        }
    }

    #[test]
    fn test_path_traversal_detection() {
        let config = ValidationConfig::default();
        let validator = InputValidationLayer::new(config);

        let malicious_inputs = [
            "../../../etc/passwd",
            "..\\..\\..\\windows\\system32\\config\\sam",
            "%2e%2e%2f%2e%2e%2f%2e%2e%2fetc%2fpasswd",
            "....//....//....//etc//passwd",
        ];

        for input in &malicious_inputs {
            let result = validator.validate_input(input, ValidationContext::FilePath).unwrap();
            assert!(matches!(result, ValidationResult::Malicious { .. }), 
                "Failed to detect path traversal in: {}", input);
        }
    }

    #[test]
    fn test_input_sanitization() {
        let config = ValidationConfig::default();
        let validator = InputValidationLayer::new(config);

        let malicious_input = "<script>alert('test')</script>";
        let sanitized = validator.sanitize_input(malicious_input, ValidationContext::HtmlContent).unwrap();
        
        assert!(!sanitized.contains("<script>"));
        assert!(sanitized.contains("<script>"));
    }

    #[test]
    fn test_performance_monitoring() {
        let config = ValidationConfig {
            enable_performance_monitoring: true,
            ..Default::default()
        };
        let validator = InputValidationLayer::new(config);

        let _ = validator.validate_input("valid input", ValidationContext::Generic);
        
        let stats = validator.get_performance_stats();
        assert_eq!(stats.total_validations, 1);
        assert!(stats.avg_validation_time_ms >= 0.0);
    }
}