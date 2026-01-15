//! WebAssembly imports

#[derive(Debug, Clone)]
pub struct ImportDescriptor {
    pub module: String,
    pub name: String,
    pub desc: ImportDesc,
}

#[derive(Debug, Clone)]
pub enum ImportDesc {
    Func(u32),
    Table(TableType),
    Mem(MemoryType),
    Global(GlobalType),
}

#[derive(Debug, Clone)]
pub struct TableType {
    pub limits: crate::custom_wasm_runtime::binary_format::types::Limits,
    pub elem_type: ElementType,
}

#[derive(Debug, Clone)]
pub enum ElementType {
    FuncRef,
}

#[derive(Debug, Clone)]
pub struct MemoryType {
    pub limits: crate::custom_wasm_runtime::binary_format::types::Limits,
}

#[derive(Debug, Clone)]
pub struct GlobalType {
    pub value_type: crate::custom_wasm_runtime::binary_format::types::ValueType,
    pub mutability: bool,
}
