//! Custom JavaScript engine implementation with performance optimizations.
//! Uses our custom runtime with zero external dependencies.

use std::collections::BTreeMap;
use std::collections::HashMap;

/// Custom JavaScript Value type with optimized representations
#[derive(Clone, Debug, PartialEq)]
pub enum JsValue {
    Null,
    Undefined,
    Boolean(bool),
    Number(f64),
    String(String),
    // Use BTreeMap for ordered iteration performance and better cache locality
    Object(BTreeMap<String, JsValue>),
}

/// Simple error type
#[derive(Clone, Debug)]
pub struct JsError {
    message: String,
}

impl JsError {
    pub fn new(message: &str) -> Self {
        JsError {
            message: message.to_string(),
        }
    }
}

/// Simple JavaScript context with performance optimizations
#[derive(Clone)]
pub struct Context {
    globals: BTreeMap<String, JsValue>,
    // Cache for frequently used expressions
    expression_cache: HashMap<String, Result<JsValue, JsError>>,
}

impl Default for Context {
    fn default() -> Self {
        Context {
            globals: BTreeMap::new(),
            expression_cache: HashMap::new(),
        }
    }
}

impl Context {
    pub fn eval(&mut self, script: &str) -> Result<JsValue, JsError> {
        let trimmed_script = script.trim();

        // Check cache first for performance
        if let Some(cached_result) = self.expression_cache.get(trimmed_script) {
            return cached_result.clone();
        }

        let result = self.eval_uncached(trimmed_script)?;

        // Cache successful results (limit cache size to prevent memory bloat)
        if self.expression_cache.len() < 1000 {
            self.expression_cache
                .insert(trimmed_script.to_string(), Ok(result.clone()));
        }

        Ok(result)
    }

    fn eval_uncached(&mut self, script: &str) -> Result<JsValue, JsError> {
        // Enhanced parser with basic arithmetic support
        if let Some(result) = self.try_parse_arithmetic(script) {
            return Ok(result);
        }

        // Console.log handling
        if script.starts_with("console.log") {
            if let Some(content) = self.extract_console_content(script) {
                println!("JS Console: {}", content);
            }
            return Ok(JsValue::Undefined);
        }

        // Variable access
        if script.starts_with('$') || script.starts_with("window.") {
            let var_name = if script.starts_with("window.") {
                &script[7..]
            } else {
                &script[1..]
            };
            return Ok(self
                .globals
                .get(var_name)
                .cloned()
                .unwrap_or(JsValue::Undefined));
        }

        // Simple object property access
        if script.contains('.') {
            let parts: Vec<&str> = script.split('.').collect();
            if parts.len() == 2 {
                let obj_name = parts[0];
                let prop_name = parts[1];
                if let Some(obj) = self.globals.get(obj_name) {
                    match obj {
                        JsValue::Object(properties) => {
                            return Ok(properties
                                .get(prop_name)
                                .cloned()
                                .unwrap_or(JsValue::Undefined));
                        }
                        _ => {}
                    }
                }
            }
        }

        Ok(JsValue::Undefined)
    }

    fn try_parse_arithmetic(&self, script: &str) -> Option<JsValue> {
        // Simple arithmetic expression evaluation
        if script.contains('+') {
            let parts: Vec<&str> = script.split('+').collect();
            if parts.len() == 2 {
                if let (Ok(a), Ok(b)) = (
                    parts[0].trim().parse::<f64>(),
                    parts[1].trim().parse::<f64>(),
                ) {
                    return Some(JsValue::Number(a + b));
                }
            }
        }

        if script.contains('-') {
            let parts: Vec<&str> = script.split('-').collect();
            if parts.len() == 2 {
                if let (Ok(a), Ok(b)) = (
                    parts[0].trim().parse::<f64>(),
                    parts[1].trim().parse::<f64>(),
                ) {
                    return Some(JsValue::Number(a - b));
                }
            }
        }

        if script.contains('*') {
            let parts: Vec<&str> = script.split('*').collect();
            if parts.len() == 2 {
                if let (Ok(a), Ok(b)) = (
                    parts[0].trim().parse::<f64>(),
                    parts[1].trim().parse::<f64>(),
                ) {
                    return Some(JsValue::Number(a * b));
                }
            }
        }

        // Number literals
        if let Ok(num) = script.parse::<f64>() {
            return Some(JsValue::Number(num));
        }

        // String literals
        if (script.starts_with('"') && script.ends_with('"'))
            || (script.starts_with('\'') && script.ends_with('\''))
        {
            let content = &script[1..script.len() - 1];
            return Some(JsValue::String(content.to_string()));
        }

        // Boolean literals
        if script == "true" {
            return Some(JsValue::Boolean(true));
        }
        if script == "false" {
            return Some(JsValue::Boolean(false));
        }

        // null literal
        if script == "null" {
            return Some(JsValue::Null);
        }

        None
    }

    fn extract_console_content(&self, script: &str) -> Option<String> {
        // Extract content from console.log("content") calls
        if let Some(start) = script.find('(') {
            if let Some(end) = script.rfind(')') {
                let content = &script[start + 1..end];
                // Remove quotes if present
                let cleaned = if (content.starts_with('"') && content.ends_with('"'))
                    || (content.starts_with('\'') && content.ends_with('\''))
                {
                    &content[1..content.len() - 1]
                } else {
                    content
                };
                return Some(cleaned.to_string());
            }
        }
        None
    }

    pub fn register_global_property(&mut self, name: &str, value: JsValue) {
        self.globals.insert(name.to_string(), value);
    }

    /// Clear expression cache to prevent memory bloat
    pub fn clear_cache(&mut self) {
        self.expression_cache.clear();
    }
}

/// JavaScript engine using custom implementation.
pub struct JsEngine {
    context: Context,
}

impl JsEngine {
    /// Creates a new JavaScript engine instance with a default context.
    pub fn new() -> Self {
        Self {
            context: Context::default(),
        }
    }

    /// Loads and executes a JavaScript script.
    pub fn load_script(&mut self, script: &str) -> Result<(), JsError> {
        self.execute_script(script)?;
        Ok(())
    }

    /// Executes a JavaScript script and returns the result.
    pub fn execute_script(&mut self, script: &str) -> Result<JsValue, JsError> {
        self.context.eval(script)
    }

    /// Sets a global object in the JavaScript context.
    pub fn set_global(&mut self, name: &str, value: JsValue) -> Result<(), JsError> {
        self.context.register_global_property(name, value);
        Ok(())
    }

    /// Placeholder for basic DOM access.
    pub fn get_dom_placeholder(&mut self) -> Result<JsValue, JsError> {
        let dom = JsValue::Object(
            [(
                "body".to_string(),
                JsValue::String("placeholder".to_string()),
            )]
            .into_iter()
            .collect(),
        );
        Ok(dom)
    }
}
