use crate::encoding::{EncodingResult, InterpreterResult};

#[derive(Debug, Clone)]
pub struct DebugMetadata {
    pub size: usize,
}

pub enum DebugSource {
    Intrinsic(fn() -> EncodingResult<InterpreterResult>),
}

pub struct DebugCode {
    pub source: DebugSource,
    pub metadata: DebugMetadata,
}

impl DebugCode {
    pub fn new(func: fn() -> EncodingResult<InterpreterResult>) -> Self {
        Self {
            source: DebugSource::Intrinsic(func),
            metadata: DebugMetadata { size: 0 },
        }
    }

    pub fn execute(&self) -> EncodingResult<InterpreterResult> {
        match &self.source {
            DebugSource::Intrinsic(func) => func(),
        }
    }
}

fn test_func_static() -> EncodingResult<InterpreterResult> {
    Ok(InterpreterResult::Success(vec![1, 2, 3]))
}

fn simple_func() -> i32 {
    42
}

#[test]
fn test_simple_ptr() {
    let func = simple_func;
    assert_eq!(func(), 42);
}

#[test]
fn test_struct_simple_ptr() {
    struct SimpleWrapper {
        func: fn() -> i32,
    }
    let wrapper = SimpleWrapper { func: simple_func };
    assert_eq!((wrapper.func)(), 42);
}

#[test]
fn test_debug_execution() {
    let native = DebugCode::new(test_func_static);
    let result = native.execute();
    match result {
        Ok(InterpreterResult::Success(data)) => assert_eq!(data, vec![1, 2, 3]),
        _ => panic!("Unexpected result"),
    }
}

pub struct DebugCodeSimple {
    func: fn() -> i32,
}

impl DebugCodeSimple {
    pub fn new(func: fn() -> i32) -> Self {
        Self { func }
    }

    pub fn execute(&self) -> i32 {
        (self.func)()
    }
}
