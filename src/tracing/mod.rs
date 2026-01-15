//! Custom Tracing Implementation for Zero-Dependency Performance Monitoring
//!
//! Provides #[instrument] attribute for automatic function timing and logging
//! without external tracing dependencies.

use std::sync::OnceLock;
use std::time::Instant;

/// Span for tracking function execution
#[derive(Debug, Clone)]
pub struct Span {
    pub id: String,
    pub name: String,
    pub start: Instant,
    pub metadata: HashMap<String, String>,
}

impl Span {
    pub fn new(name: String) -> Self {
        Span {
            id: format!("span_{}", name),
            name,
            start: Instant::now(),
            metadata: HashMap::new(),
        }
    }

    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }
}

/// Global span registry for tracking active spans
pub struct SpanRegistry {
    active_spans: Mutex<HashMap<String, Span>>,
    span_stack: Mutex<Vec<String>>,
}

impl SpanRegistry {
    pub fn new() -> Self {
        SpanRegistry {
            active_spans: Mutex::new(HashMap::new()),
            span_stack: Mutex::new(Vec::new()),
        }
    }

    pub fn start_span(&self, name: String) -> Span {
        let span = Span::new(name.clone());
        self.active_spans
            .lock()
            .unwrap()
            .insert(span.id.clone(), span.clone());
        self.span_stack.lock().unwrap().push(span.id.clone());
        span
    }

    pub fn end_span(&self, id: String) {
        let span_opt = self.active_spans.lock().unwrap().remove(&id);
        if let Some(mut span) = span_opt {
            let duration = span.start.elapsed();
            println!("[{}] {} completed in {:?}", span.name, id, duration);
        }
        self.span_stack.lock().unwrap().pop();
    }

    pub fn current_span(&self) -> Option<String> {
        self.span_stack.lock().unwrap().last().cloned()
    }
}

/// Global span registry instance - using OnceLock for zero-dependency initialization
static GLOBAL_REGISTRY: OnceLock<SpanRegistry> = OnceLock::new();

/// Get the global span registry, initializing it if needed
pub fn global_registry() -> &'static SpanRegistry {
    GLOBAL_REGISTRY.get_or_init(|| SpanRegistry::new())
}

/// Helper macro for manual span creation
#[macro_export]
macro_rules! create_span {
    ($name:expr) => {{
        let _span = $crate::tracing::global_registry().start_span(stringify!($name));
        _span
    }};
}

#[macro_export]
macro_rules! end_span {
    ($span:expr) => {{
        $crate::tracing::GLOBAL_REGISTRY.end_span($span.id.clone());
    }};
}

#[macro_export]
macro_rules! instrument_fn {
    ($name:ident($($args:tt)*) -> $ret:ty $body:block) => {
        pub fn $name($($args)*) -> $ret {
            let _span = $crate::tracing::create_span!(stringify!($name));
            let result = (|| $body)();
            $crate::tracing::end_span!(_span);
            result
        }
    };
}

#[macro_export]
macro_rules! instrument_async_fn {
    ($name:ident($($args:tt)*) -> impl Future<Output = $ret:ty> $body:block) => {
        pub async fn $name($($args)*) -> impl Future<Output = $ret:ty> {
            let _span = $crate::tracing::create_span!(stringify!($name));
            let result = async move || $body;
            let result = result.await;
            $crate::tracing::end_span!(_span);
            result
        }
    };
}

/// Simple span guard for RAII pattern
pub struct SpanGuard {
    span: Span,
}

impl SpanGuard {
    pub fn new(name: String) -> Self {
        SpanGuard {
            span: GLOBAL_REGISTRY.start_span(name),
        }
    }
}

impl Drop for SpanGuard {
    fn drop(&mut self) {
        GLOBAL_REGISTRY.end_span(self.span.id.clone());
    }
}

#[macro_export]
macro_rules! with_span {
    ($name:expr, $block:block) => {{
        let _guard = $crate::tracing::SpanGuard::new(stringify!($name));
        $block
    }};
}
