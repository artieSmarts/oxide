//! WebAssembly module

use crate::error_unified::{OxideError, OxideResult};
use std::io::Read;

#[derive(Debug, Clone, Default)]
pub struct Module {
    pub types: Vec<crate::custom_wasm_runtime::binary_format::types::ValueType>,
    pub functions: Vec<u32>,
    pub tables: Vec<crate::custom_wasm_runtime::binary_format::types::TableType>,
    pub memories: Vec<crate::custom_wasm_runtime::binary_format::types::MemoryType>,
    pub globals: Vec<crate::custom_wasm_runtime::binary_format::types::GlobalType>,
    pub element: Vec<crate::custom_wasm_runtime::binary_format::sections::ElementSection>,
    pub data: Vec<crate::custom_wasm_runtime::binary_format::sections::DataSection>,
    pub start: Option<u32>,
    pub imports: Vec<crate::custom_wasm_runtime::binary_format::imports::ImportDescriptor>,
    pub exports: Vec<crate::custom_wasm_runtime::binary_format::sections::ExportSection>,

    // Additional fields for compilation
    pub type_section: Option<Vec<crate::custom_wasm_runtime::binary_format::types::FuncType>>,
    pub function_section: Option<Vec<FunctionBody>>,
    pub code_section: Option<Vec<u8>>,
    pub start_section: Option<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct FunctionBody {
    pub locals: Vec<u32>,
    pub instructions: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct LocalDecl {
    pub count: u32,
    pub value_type: crate::custom_wasm_runtime::binary_format::types::ValueType,
}

impl Module {
    /// Parse WebAssembly module from binary data
    /// Based on W3C WebAssembly Core Specification
    pub fn parse<R: Read>(reader: &mut R) -> OxideResult<Self> {
        use super::imports::ImportDescriptor;
        use super::sections::ExportSection;
        use super::sections::read_varuint32;
        use super::types::FuncType;
        use super::types::GlobalType;
        use super::types::MemoryType;
        use super::types::TableType;
        use super::types::ValueType;

        let mut module = Module::default();

        // Read magic number (0x00 0x61 0x73 0x6d)
        let mut magic = [0u8; 4];
        reader
            .read_exact(&mut magic)
            .map_err(|_| OxideError::Network("Failed to read magic number".to_string()))?;

        if magic != [0x00, 0x61, 0x73, 0x6d] {
            return Err(OxideError::Network(
                "Invalid WebAssembly magic number".to_string(),
            ));
        }

        // Read version
        let mut version = [0u8; 4];
        reader
            .read_exact(&mut version)
            .map_err(|_| OxideError::Network("Failed to read version".to_string()))?;

        let version_num = u32::from_le_bytes(version);
        if version_num != 1 {
            return Err(OxideError::Network(format!(
                "Unsupported WebAssembly version: {}",
                version_num
            )));
        }

        // Parse sections
        while reader.bytes().next().is_some() {
            let section_id = read_varuint32(reader)
                .map_err(|e| OxideError::Network(format!("Failed to read section ID: {}", e)))?;

            let section_size = read_varuint32(reader)
                .map_err(|e| OxideError::Network(format!("Failed to read section size: {}", e)))?;

            match section_id {
                1 => {
                    // Type section
                    let type_count = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read type count: {}", e))
                    })?;

                    let mut types = Vec::new();
                    for _ in 0..type_count {
                        let func_type = FuncType::parse(reader)?;
                        types.push(func_type);
                    }
                    module.type_section = Some(types);
                }
                3 => {
                    // Function section
                    let func_count = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read function count: {}", e))
                    })?;

                    let mut functions = Vec::new();
                    for _ in 0..func_count {
                        let type_index = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!(
                                "Failed to read function type index: {}",
                                e
                            ))
                        })?;
                        functions.push(type_index);
                    }
                    module.function_section = Some(functions);
                }
                5 => {
                    // Table section
                    let table_count = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read table count: {}", e))
                    })?;

                    let mut tables = Vec::new();
                    for _ in 0..table_count {
                        let table_type = TableType::parse(reader)?;
                        tables.push(table_type);
                    }
                    module.tables = tables;
                }
                6 => {
                    // Memory section
                    let memory_count = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read memory count: {}", e))
                    })?;

                    let mut memories = Vec::new();
                    for _ in 0..memory_count {
                        let memory_type = MemoryType::parse(reader)?;
                        memories.push(memory_type);
                    }
                    module.memories = memories;
                }
                7 => {
                    // Global section
                    let global_count = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read global count: {}", e))
                    })?;

                    let mut globals = Vec::new();
                    for _ in 0..global_count {
                        let global_type = GlobalType::parse(reader)?;
                        // Read global value (constant expression)
                        let _ = read_varuint32(reader); // opcode
                        match ValueType::from_byte(0) {
                            // placeholder
                            Some(_) => {}
                            None => {
                                return Err(OxideError::Network(
                                    "Invalid global value type".to_string(),
                                ));
                            }
                        }
                        globals.push(global_type);
                    }
                }
                9 => {
                    // Element section
                    let elem_count = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read element count: {}", e))
                    })?;

                    let mut elements = Vec::new();
                    for _ in 0..elem_count {
                        let table_index = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read table index: {}", e))
                        })?;

                        let offset = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read element offset: {}", e))
                        })?;

                        let elem_count = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read element count: {}", e))
                        })?;

                        let mut elem_vec = Vec::new();
                        for _ in 0..elem_count {
                            let func_index = read_varuint32(reader).map_err(|e| {
                                OxideError::Network(format!("Failed to read function index: {}", e))
                            })?;
                            elem_vec.push(func_index);
                        }

                        elements.push(super::sections::ElementSection {
                            offset,
                            elements: elem_vec,
                        });
                    }
                    module.element = elements;
                }
                11 => {
                    // Data section
                    let data_count = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read data count: {}", e))
                    })?;

                    let mut data_sections = Vec::new();
                    for _ in 0..data_count {
                        let memory_index = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read memory index: {}", e))
                        })?;

                        let offset = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read data offset: {}", e))
                        })?;

                        let data_size = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read data size: {}", e))
                        })?;

                        let mut data = vec![0u8; data_size as usize];
                        reader.read_exact(&mut data).map_err(|_| {
                            OxideError::Network("Failed to read data bytes".to_string())
                        })?;

                        data_sections.push(super::sections::DataSection {
                            memory_index,
                            offset,
                            data,
                        });
                    }
                    module.data = data_sections;
                }
                2 => {
                    // Import section
                    let import_count = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read import count: {}", e))
                    })?;

                    let mut imports = Vec::new();
                    for _ in 0..import_count {
                        let module_name_len = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read module name length: {}", e))
                        })?;

                        let mut module_name = vec![0u8; module_name_len as usize];
                        reader.read_exact(&mut module_name).map_err(|_| {
                            OxideError::Network("Failed to read module name".to_string())
                        })?;
                        let module_name = String::from_utf8_lossy(&module_name).to_string();

                        let field_name_len = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read field name length: {}", e))
                        })?;

                        let mut field_name = vec![0u8; field_name_len as usize];
                        reader.read_exact(&mut field_name).map_err(|_| {
                            OxideError::Network("Failed to read field name".to_string())
                        })?;
                        let field_name = String::from_utf8_lossy(&field_name).to_string();

                        let import_kind = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read import kind: {}", e))
                        })?;

                        match import_kind {
                            0 => {
                                // Function
                                let type_index = read_varuint32(reader).map_err(|e| {
                                    OxideError::Network(format!(
                                        "Failed to read import function type index: {}",
                                        e
                                    ))
                                })?;
                                imports.push(ImportDescriptor::Func(type_index));
                            }
                            1 => {
                                // Table
                                let table_type = TableType::parse(reader)?;
                                imports.push(ImportDescriptor::Table(table_type));
                            }
                            2 => {
                                // Memory
                                let memory_type = MemoryType::parse(reader)?;
                                imports.push(ImportDescriptor::Mem(memory_type));
                            }
                            3 => {
                                // Global
                                let global_type = GlobalType::parse(reader)?;
                                imports.push(ImportDescriptor::Global(global_type));
                            }
                            _ => {
                                return Err(OxideError::Network(format!(
                                    "Invalid import kind: {}",
                                    import_kind
                                )));
                            }
                        }
                    }
                    module.imports = imports;
                }
                7 => {
                    // Export section
                    let export_count = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read export count: {}", e))
                    })?;

                    let mut exports = Vec::new();
                    for _ in 0..export_count {
                        let name_len = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read export name length: {}", e))
                        })?;

                        let mut name = vec![0u8; name_len as usize];
                        reader.read_exact(&mut name).map_err(|_| {
                            OxideError::Network("Failed to read export name".to_string())
                        })?;
                        let name = String::from_utf8_lossy(&name).to_string();

                        let export_kind = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read export kind: {}", e))
                        })?;

                        let index = read_varuint32(reader).map_err(|e| {
                            OxideError::Network(format!("Failed to read export index: {}", e))
                        })?;

                        let kind = match export_kind {
                            0 => super::sections::ExportKind::Func,
                            1 => super::sections::ExportKind::Table,
                            2 => super::sections::ExportKind::Mem,
                            3 => super::sections::ExportKind::Global,
                            _ => {
                                return Err(OxideError::Network(format!(
                                    "Invalid export kind: {}",
                                    export_kind
                                )));
                            }
                        };

                        exports.push(ExportSection { name, kind, index });
                    }
                    module.exports = exports;
                }
                8 => {
                    // Start section
                    let start_func = read_varuint32(reader).map_err(|e| {
                        OxideError::Network(format!("Failed to read start function: {}", e))
                    })?;
                    module.start = Some(start_func);
                }
                _ => {
                    // Skip unknown sections
                    let mut skip_buffer = vec![0u8; section_size as usize];
                    reader.read_exact(&mut skip_buffer).map_err(|_| {
                        OxideError::Network(format!("Failed to skip section {}", section_id))
                    })?;
                }
            }
        }

        Ok(module)
    }
}
