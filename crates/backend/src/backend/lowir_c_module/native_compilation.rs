use super::backend_lowir_c_module_h::{CppgmLowir, ErrorText, Text};
use super::codegen_error::Error;
use super::ir_symbol_model_h as ir;
use super::lowir_instruction_h::{Constant, Literal};
use super::lowir_interface_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::{DataItemKind, GlobalInit, Type, TypeKind, ValueKind};
use super::target_model_h::{Target, data_layout, is_wasm};
use crate::compat::{byte_string::ByteString, owned::Owned};
use crate::library_program::build_library_wasm_object;
use urc_codegen_native::native_program;

pub fn r#type(bits: CppgmType) -> Type {
    Type(bits)
}
pub fn valid_type(bits: CppgmType, target: Target) -> bool {
    let t = r#type(bits);
    if t.kind_bits() as u32 >= super::lowir_model_h::kTypeKindCount {
        return false;
    }
    if t.is_object() {
        return t.bytes() != 0 && t.align_log2() <= 31;
    }
    if t.is_pointer() {
        return t.align_log2() == 0
            && t.bytes() <= 8
            && t.pointer_bytes() == u32::from(data_layout(target).pointer_bytes);
    }
    t.align_log2() == 0 && t.bytes() == 0
}
// Demands borrow the module state exclusively; foreign arguments arrive as
// slices (typed records, which can alias only module pools no demand but
// reserve/commit writes) or Text views (strings, which may alias the error).
impl CppgmLowir {
    pub fn symbol(&mut self, error: &mut ErrorText<'_>, name: Text<'_>) -> Result<u32, Error> {
        if !self.ready(error) {
            return Ok(CPPGM_NO_ID);
        }
        if name.is_null() || name.length() == 0 || name.bytes(error).contains(&0) {
            Self::fail(error, b"invalid symbol name");
            return Ok(CPPGM_NO_ID);
        }
        let name = self.program.intern_name(name.bytes(error))?;
        Ok(self.program.symbol_for(name)?)
    }
    pub fn signature(
        &mut self,
        error: &mut ErrorText<'_>,
        mut result: CppgmType,
        parameters: Option<&[CppgmType]>,
        count: u32,
        variadic: u32,
    ) -> Result<u32, Error> {
        if !self.ready(error) {
            return Ok(CPPGM_NO_ID);
        }
        let result_record = Self::resolve_record(&self.records, &mut result);
        let target = self.program.target;
        if !valid_type(result, target) || (count != 0 && parameters.is_none()) || variadic > 1 {
            Self::fail(error, b"invalid signature");
            return Ok(CPPGM_NO_ID);
        }
        let parameters = parameters.unwrap_or_default();
        let mut signature = Signature {
            result: r#type(result),
            first_parameter: self.program.parameters.len() as u32,
            parameter_count: count,
            boundary: BoundaryMetadata::default(),
        };
        signature.boundary.result_classes = Self::record_classes(&self.records, result_record, 0);
        signature.boundary.result_shape =
            Self::record_shape(&self.records, result_record, Default::default());
        signature.boundary.arity = if variadic != 0 {
            ir::CAM_VARIADIC
        } else {
            ir::CAM_FIXED
        };
        for i in 0..count {
            let mut bits = parameters[i as usize];
            let record = Self::resolve_record(&self.records, &mut bits);
            if !valid_type(bits, target) || r#type(bits).is_void() {
                Self::fail(error, b"invalid parameter type");
                return Ok(CPPGM_NO_ID);
            }
            let parameter = Parameter {
                name: 0,
                r#type: r#type(bits),
                metadata: ir::ParameterMetadata {
                    classes: Self::record_classes(&self.records, record, 0),
                    shape: Self::record_shape(&self.records, record, Default::default()),
                    ..Default::default()
                },
            };
            let index = self.program.parameters.len() as u32;
            Self::note_parameter_record(&mut self.parameter_records, index, record)?;
            self.program.parameters.add(parameter)?;
        }
        Ok(self.program.add_signature(&signature)?)
    }
    pub fn function(
        &mut self,
        error: &mut ErrorText<'_>,
        id: u32,
        signature: u32,
        binding: u32,
        definition: u32,
    ) -> Result<bool, Error> {
        if !self.ready(error) {
            return Ok(false);
        }
        if id as usize >= self.program.symbols.len()
            || signature as usize >= self.program.signatures.len()
            || binding > 3
            || definition > 1
        {
            return Ok(Self::fail(error, b"invalid function declaration"));
        }
        let symbol = self.program.symbols[id as usize];
        if symbol.kind == SymbolKind::Unresolved {
            self.program.declare_function(
                id,
                if definition != 0 {
                    SymbolKind::FunctionDefinition
                } else {
                    SymbolKind::FunctionDeclaration
                },
                signature,
            )?;
            self.program.symbols[id as usize].metadata.facts.linkage = ir::LLM_C;
        } else {
            if symbol.kind != SymbolKind::FunctionDeclaration || definition == 0 {
                return Ok(Self::fail(
                    error,
                    b"duplicate function declaration or definition",
                ));
            }
            if self.program.functions[symbol.detail as usize].signature != signature {
                return Ok(Self::fail(
                    error,
                    b"function signature differs from declaration",
                ));
            }
            self.program.symbols[id as usize].kind = SymbolKind::FunctionDefinition;
            let function = &mut self.program.functions[symbol.detail as usize];
            function.body.reset(Some(Owned::try_new_with(|| {
                Ok::<_, crate::compat::BadAlloc>(FunctionBody::default())
            })?));
        }
        self.program.symbols[id as usize].metadata.facts.binding =
            ir::SymbolBindingMode(binding as u8);
        Ok(true)
    }
    pub fn global(
        &mut self,
        error: &mut ErrorText<'_>,
        id: u32,
        mut bits: CppgmType,
        (binding, storage): (u32, u32),
        (items, count): (Option<&[CppgmDataItem]>, u32),
        declaration: u32,
    ) -> Result<bool, Error> {
        if !self.ready(error) {
            return Ok(false);
        }
        Self::resolve_record(&self.records, &mut bits);
        let target = self.program.target;
        if id as usize >= self.program.symbols.len()
            || self.program.symbols[id as usize].kind != SymbolKind::Unresolved
            || !valid_type(bits, target)
            || binding > 3
            || storage > 2
            || declaration > 1
            || (count != 0 && items.is_none())
            || (declaration != 0 && (count != 0 || r#type(bits).is_void()))
        {
            return Ok(Self::fail(error, b"invalid global declaration"));
        }
        let items = items.unwrap_or_default();
        let global = Global {
            typed: !r#type(bits).is_void(),
            r#type: r#type(bits),
            init: if declaration != 0 {
                GlobalInit::None
            } else {
                GlobalInit::Data
            },
            first_item: self.program.data_items.len() as u32,
            item_count: count,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
        };
        for i in 0..count {
            let input = items[i as usize];
            let mut item_type = input.r#type;
            Self::resolve_record(&self.records, &mut item_type);
            if input.kind > u32::from(DataItemKind::UnalignedAddress.0)
                || !valid_type(item_type, target)
            {
                return Ok(Self::fail(error, b"invalid global data item"));
            }
            let t = r#type(item_type);
            let mut item = DataItem {
                kind: DataItemKind(input.kind as u8),
                r#type: t,
                constant: Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                },
                address: 0,
                amount: 0,
            };
            if (item.has_address() && input.symbol as usize >= self.program.symbols.len())
                || (item.kind == DataItemKind::Zero && input.amount < 0)
                || (item.kind == DataItemKind::UnalignedAddress && !item.r#type.is_pointer())
            {
                return Ok(Self::fail(error, b"invalid global data item"));
            }
            item.constant.kind = if item.r#type.is_float() {
                ValueKind::Float
            } else {
                ValueKind::Integer
            };
            item.constant.float_kind = if item.r#type.is_float() {
                item.r#type.kind()
            } else {
                TypeKind::Void
            };
            item.constant.bits = Literal {
                low: input.bits.low,
                high: input.bits.high,
            };
            item.address = input.symbol;
            item.amount = input.amount;
            self.program.data_items.add(item)?;
        }
        self.program.declare_global(
            id,
            if declaration != 0 {
                SymbolKind::GlobalDeclaration
            } else {
                SymbolKind::GlobalDefinition
            },
            &global,
        )?;
        self.program.symbols[id as usize].metadata.facts.binding =
            ir::SymbolBindingMode(binding as u8);
        self.program.symbols[id as usize].metadata.facts.storage =
            ir::GlobalStorageMode(storage as u8);
        Ok(true)
    }
    pub fn validate(&mut self, error: &mut ErrorText<'_>) -> Result<bool, Error> {
        if error.is_set() {
            return Ok(false);
        }
        if self.consumed {
            return Ok(Self::fail(error, b"module has already been consumed"));
        }
        if self.validated {
            return Ok(true);
        }
        for function in &self.program.functions {
            if function
                .body
                .get()
                .is_some_and(|body| body.construction_state == 1)
            {
                return Ok(Self::fail(error, b"uncommitted direct function body"));
            }
        }
        if !self.records.is_empty() {
            self.state_record_facts()?;
        }
        if let Some(message) = native_program::validate(&mut self.program)? {
            return Ok(Self::fail(error, message.as_bytes()));
        }
        self.validated = true;
        Ok(true)
    }
    pub fn write(&mut self, error: &mut ErrorText<'_>, path: Text<'_>) -> Result<bool, Error> {
        if path.is_null() || !self.validate(error)? {
            return Ok(if path.is_null() {
                Self::fail(error, b"null output path")
            } else {
                false
            });
        }
        let path = ByteString::from_bytes(path.bytes(error))?;
        if !super::lowir_text_writer_cpp::write_program_file(&self.program, &path)? {
            return Ok(Self::fail(error, b"cannot write LowIR output"));
        }
        Ok(true)
    }
    pub(super) fn compile(
        &mut self,
        error: &mut ErrorText<'_>,
        level: u32,
        pic: u32,
        native: impl FnOnce(&mut Program, &mut Vec<u8>, &mut ErrorText<'_>) -> Result<bool, Error>,
    ) -> Result<bool, Error> {
        if level > 3 || pic > 1 {
            return Ok(Self::fail(error, b"invalid compile options"));
        }
        let target = self.program.target;
        if pic != 0 && is_wasm(target) {
            return Ok(Self::fail(
                error,
                b"Wasm relocatable objects require CPPGM_CODE_FIXED",
            ));
        }
        if self.consumed {
            return Ok(Self::fail(error, b"module has already been consumed"));
        }
        if !self.validate(error)? {
            return Ok(false);
        }
        self.consumed = true;
        let _lock = native_program::lock();
        let mut message = ByteString::new();
        if is_wasm(target) {
            let mut result = super::wasm_object_h::Object::default();
            let mut dump = ByteString::new();
            if !build_library_wasm_object(
                &mut self.program,
                target,
                level as i32,
                &mut result,
                &mut dump,
                &mut message,
            )? {
                return Ok(Self::fail(error, message.as_bytes()));
            }
            super::wasm_object_validation_cpp::validate_object(&result)?;
            let mut bytes = super::wasm_bytes_h::Bytes::default();
            super::wasm_object_writer_cpp::write_object(&result, &mut bytes)?;
            self.object = bytes.data;
            return Ok(true);
        }
        native(&mut self.program, &mut self.object, error)
    }

    /// The C library's compile demand: compile once with the library's
    /// native backend. The foreign entry point in the C ABI boundary crate
    /// converts the result to its C width.
    pub fn compile_library(
        &mut self,
        error: &mut ErrorText<'_>,
        level: u32,
        pic: u32,
        flags: CppgmCompileFlags,
    ) -> Result<bool, Error> {
        if flags & !(CPPGM_COMPILE_FUNCTION_SECTIONS | CPPGM_COMPILE_DATA_SECTIONS) != 0 {
            return Ok(Self::fail(error, b"invalid compile flags"));
        }
        let sections = native_program::SectionOptions {
            function_sections: flags & CPPGM_COMPILE_FUNCTION_SECTIONS != 0,
            data_sections: flags & CPPGM_COMPILE_DATA_SECTIONS != 0,
        };
        if !sections.supported(self.program.target) {
            return Ok(Self::fail(
                error,
                b"section flags require a Linux ELF target",
            ));
        }
        self.compile(error, level, pic, |program, output, error| {
            // compile lends the same module graph only after validation. This
            // module was created by the C library and only its own demands
            // write it. They invalidate validation before edits, and a
            // successful commit ends all foreign writes through the reserved
            // body pointers.
            let threads = super::compat::threads::Threads::ONE;
            let placement = native_program::Placement {
                pic: pic != 0,
                ..Default::default()
            };
            match native_program::emit_validated(
                program, output, level, placement, sections, threads,
            )? {
                Some(message) => Ok(Self::fail(error, message.as_bytes())),
                None => Ok(true),
            }
        })
    }
}
