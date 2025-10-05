//! Conditional JavaScript engine module.
//! Uses custom runtime when "custom_js" feature is enabled, otherwise falls back to boa_engine.

#[cfg(feature = "custom_js")]
pub use crate::js_runtime::{Context, JsEngine, JsResult, JsValue};

#[cfg(not(feature = "custom_js"))]
use boa_engine::{Context, JsResult, JsValue};
#[cfg(not(feature = "custom_js"))]
use tokio::task;

/// JavaScript engine using boa for executing scripts.
/// Provides basic script execution and placeholders for DOM integration.
/// Note: Context is not Send, so JsEngine instances are not thread-safe.
/// For multi-threaded use, create separate instances per thread.
#[cfg(not(feature = "custom_js"))]
pub struct JsEngine {
    context: Context,
}

#[cfg(not(feature = "custom_js"))]
impl JsEngine {
    /// Creates a new JavaScript engine instance with a default context.
    pub fn new() -> Self {
        Self {
            context: Context::default(),
        }
    }

    /// Loads and executes a JavaScript script asynchronously.
    /// For now, simply executes the script; future versions may compile and cache.
    pub async fn load_script(&mut self, script: &str) -> JsResult<()> {
        self.execute_script(script).await?;
        Ok(())
    }

    /// Executes a JavaScript script asynchronously and returns the result.
    pub async fn execute_script(&mut self, script: &str) -> JsResult<JsValue> {
        self.context.eval(script)
    }

    /// Sets a global object in the JavaScript context asynchronously.
    pub async fn set_global(&mut self, name: &str, value: JsValue) -> JsResult<()> {
        self.context.register_global_property(name, value, boa_engine::property::Attribute::all());
        Ok(())
    }

    /// Placeholder for basic DOM access asynchronously.
    /// Returns a simple object representing the DOM (to be integrated later).
    pub async fn get_dom_placeholder(&mut self) -> JsResult<JsValue> {
        self.context.eval("({ document: { body: 'placeholder' } })")
    }
}