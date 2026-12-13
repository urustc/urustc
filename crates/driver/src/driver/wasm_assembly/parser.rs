//! Translation of dev/src/wasm/assembly_parser.cpp.

use super::{
    arena_h::Arena,
    lowir_instruction_h::kNoId,
    macro_expander_h::ExpansionFailure,
    pp_token_h::PPTokenKind,
    target_model_h::Target,
    wasm_assembly_parser_h::{
        AssemblyError, FunctionRecord, GlobalRecord, Kind, Line, Parser, Symbol,
    },
    wasm_mir_h::{Error, Function, ValueType, WasmError, spelling_value_type as spelling},
    wasm_module_h::Signature,
    wasm_object_h::Object,
};
use crate::compat::{byte_string::ByteString, vector};
use crate::token_input::RetainedTokens;
use std::ffi::CStr;

impl<'a> Parser<'a, '_> {
    pub(super) fn symbol(&mut self, spelling: &[u8], kind: Kind) -> Result<u32, Error> {
        let name = self.names.intern_bytes(spelling)?;
        if self.by_name.len() < self.names.size() as usize {
            vector::resize(&mut self.by_name, self.names.size() as usize, kNoId)?;
        }
        let entry = &mut self.by_name[name as usize];
        if *entry == kNoId {
            *entry = self.symbols.len() as u32;
            let record = Symbol {
                name,
                kind: Kind::Unknown,
                detail: kNoId,
                flags: 2,
                offset: 0,
                size: 0,
                defined: false,
            };
            vector::push(&mut self.symbols, record)?;
        }
        let id = *entry;
        let record = &mut self.symbols[id as usize];
        if kind == Kind::Unknown || record.kind == kind {
            return Ok(id);
        }
        if record.kind != Kind::Unknown {
            return Err(WasmError::new(&ByteString::concat(
                b"conflicting Wasm assembly symbol kinds: ",
                spelling,
            )?)?
            .into());
        }
        record.kind = kind;
        if kind == Kind::Function {
            record.detail = self.functions.len() as u32;
            let function = FunctionRecord {
                signature: Signature::default(),
                import_module: ByteString::new(),
                import_name: ByteString::new(),
                explicit_module: false,
                explicit_name: false,
                body: Function::default(),
                symbol: id,
                typed: false,
            };
            vector::push(&mut self.functions, function)?;
        } else if kind == Kind::Global {
            record.detail = self.globals.len() as u32;
            let global = GlobalRecord {
                symbol: id,
                r#type: ValueType::I32,
                mutable_value: true,
                typed: false,
            };
            vector::push(&mut self.globals, global)?;
        }
        Ok(id)
    }

    pub(super) fn r#type(&self, line: &mut Line<'_>) -> Result<ValueType, Error> {
        let name = line.word()?;
        let types = [
            ValueType::I32,
            ValueType::I64,
            ValueType::F32,
            ValueType::F64,
            ValueType::V128,
            ValueType::FuncRef,
            ValueType::ExternRef,
        ];
        for ty in types {
            if name.as_bytes() == spelling(ty) {
                return Ok(ty);
            }
        }
        Err(WasmError::new(&ByteString::concat(
            b"unsupported Wasm assembly value type: ",
            name.as_bytes(),
        )?)?
        .into())
    }

    fn type_list(&self, line: &mut Line<'_>, types: &mut Vec<ValueType>) -> Result<(), Error> {
        line.expect(b"(")?;
        if line.accept(b")")? {
            return Ok(());
        }
        loop {
            vector::push(types, self.r#type(line)?)?;
            if !line.accept(b",")? {
                break;
            }
        }
        line.expect(b")")
    }

    fn label(&mut self, line: &mut Line<'_>) -> Result<(), Error> {
        if self.active != kNoId {
            return Err(WasmError::from_literal(
                b"a Wasm assembly function must end before the next label",
            )?
            .into());
        }
        let id = self.symbol(line.word()?.as_bytes(), Kind::Unknown)? as usize;
        line.expect(b":")?;
        line.done()?;
        if self.symbols[id].defined {
            return Err(WasmError::from_literal(b"duplicate Wasm assembly definition")?.into());
        }
        self.symbols[id].defined = true;
        self.pending_label = id as u32;
        if self.section.as_bytes() == b".globals" {
            if self.symbols[id].kind != Kind::Global {
                return Err(
                    WasmError::from_literal(b"a Wasm global label requires .globaltype")?.into(),
                );
            }
        } else if self.section.as_bytes().starts_with(b".text") {
            let spelling = self.names.spelling_cstr(self.symbols[id].name);
            let name = ByteString::from_bytes(spelling.to_bytes())?;
            let function = self.symbol(name.as_bytes(), Kind::Function)? as usize;
            let detail = self.symbols[function].detail;
            self.active = detail;
            self.functions[detail as usize].body.location = *self.location;
        } else {
            self.data_label(id as u32)?;
        }
        Ok(())
    }

    fn function_type(&mut self, line: &mut Line<'_>) -> Result<(), Error> {
        let id = self.symbol(line.word()?.as_bytes(), Kind::Function)? as usize;
        let mut signature = Signature::default();
        self.type_list(line, &mut signature.parameters)?;
        line.expect(b"->")?;
        self.type_list(line, &mut signature.results)?;
        let function = &mut self.functions[self.symbols[id].detail as usize];
        if function.typed && signature != function.signature {
            return Err(
                WasmError::from_literal(b"conflicting Wasm assembly function types")?.into(),
            );
        }
        function.signature = signature;
        function.typed = true;
        function.body.parameter_count = function.signature.parameters.len() as u32;
        Ok(())
    }

    fn global_type(&mut self, line: &mut Line<'_>) -> Result<(), Error> {
        let id = self.symbol(line.word()?.as_bytes(), Kind::Global)? as usize;
        line.expect(b",")?;
        let value = self.r#type(line)?;
        let mut mutable_value = true;
        if line.accept(b",")? {
            line.expect(b"immutable")?;
            mutable_value = false;
        }
        let global = &mut self.globals[self.symbols[id].detail as usize];
        if global.typed && (global.r#type != value || global.mutable_value != mutable_value) {
            return Err(WasmError::from_literal(b"conflicting Wasm assembly global types")?.into());
        }
        global.r#type = value;
        global.mutable_value = mutable_value;
        global.typed = true;
        Ok(())
    }

    fn import_binding(&mut self, line: &mut Line<'_>, module: bool) -> Result<(), Error> {
        let id = self.symbol(line.word()?.as_bytes(), Kind::Function)? as usize;
        line.expect(b",")?;
        let function = &mut self.functions[self.symbols[id].detail as usize];
        let (explicit_binding, binding) = if module {
            (&mut function.explicit_module, &mut function.import_module)
        } else {
            (&mut function.explicit_name, &mut function.import_name)
        };
        let value = if line.token()?.record().kind == PPTokenKind::StringLiteral {
            line.string()?
        } else {
            line.word()?
        };
        if *explicit_binding && *binding != value {
            return Err(
                WasmError::from_literal(b"conflicting Wasm assembly import bindings")?.into(),
            );
        }
        binding.move_assign(value);
        *explicit_binding = true;
        Ok(())
    }

    fn directive(&mut self, name: &[u8], line: &mut Line<'_>) -> Result<(), Error> {
        if matches!(name, b".globl" | b".global" | b".weak" | b".hidden") {
            loop {
                let id = self.symbol(line.word()?.as_bytes(), Kind::Unknown)? as usize;
                let flags = &mut self.symbols[id].flags;
                if name == b".hidden" {
                    *flags |= 4;
                } else {
                    *flags = (*flags & !3) | u32::from(name == b".weak");
                }
                if !line.accept(b",")? {
                    break;
                }
            }
        } else if name == b".functype" {
            self.function_type(line)?;
        } else if name == b".globaltype" {
            self.global_type(line)?;
        } else if matches!(name, b".import_module" | b".import_name") {
            self.import_binding(line, name == b".import_module")?;
        } else if name == b".local" {
            if self.active == kNoId {
                return Err(
                    WasmError::from_literal(b".local outside a Wasm assembly function")?.into(),
                );
            }
            loop {
                let ty = self.r#type(line)?;
                vector::push(&mut self.functions[self.active as usize].body.locals, ty)?;
                if !line.accept(b",")? {
                    break;
                }
            }
        } else if name == b".text" || name == b".globals" {
            self.section.assign(name)?;
        } else if name == b".section" {
            self.section = line.word()?;
            if line.accept(b",")? {
                line.string()?;
                line.expect(b",")?;
                line.expect(b"@")?;
            }
        } else if name == b".int8" && self.section.as_bytes() == b".custom_section.target_features"
        {
            loop {
                let byte = line.integer()?;
                if byte > 255 {
                    return Err(WasmError::from_literal(b"overflowing target feature byte")?.into());
                }
                self.features.byte(byte as u8)?;
                if !line.accept(b",")? {
                    break;
                }
            }
        } else if name == b".ascii" && self.section.as_bytes() == b".custom_section.target_features"
        {
            let text = line.string()?;
            vector::insert_copy(&mut self.features.data, text.as_bytes())?;
        } else if (if self.wide_addresses {
            matches!(name, b".int64" | b".quad")
        } else {
            matches!(name, b".int32" | b".long")
        }) && self.section.as_bytes().starts_with(b".init_array")
        {
            let section = self.section.as_bytes();
            let mut priority = 65535;
            if section.len() > 11 {
                priority = 0;
                if section[11] != b'.' || section.len() == 12 {
                    return Err(
                        WasmError::from_literal(b"invalid constructor priority section")?.into(),
                    );
                }
                for &c in &section[12..] {
                    if !c.is_ascii_digit() || priority > 6553 {
                        return Err(
                            WasmError::from_literal(b"invalid constructor priority")?.into()
                        );
                    }
                    priority = priority * 10 + u32::from(c - b'0');
                }
                if priority > 65535 {
                    return Err(
                        WasmError::from_literal(b"overflowing constructor priority")?.into(),
                    );
                }
            }
            let function = self.symbol(line.word()?.as_bytes(), Kind::Function)?;
            vector::push(&mut self.initializers, (priority, function))?;
        } else if !self.data_directive(name, line)? {
            return Err(WasmError::new(&ByteString::concat(
                b"unsupported Wasm assembly directive: ",
                name,
            )?)?
            .into());
        }
        line.done()
    }

    fn run(&mut self, object: &mut Object) -> Result<(), AssemblyError> {
        let mut line = Line::default();
        while self.next_line(&mut line)? {
            if line.tokens.len() >= 2 && line.tokens.last().unwrap().spelling() == b":" {
                self.label(&mut line)?;
            } else {
                let name = line.word()?;
                if name.as_bytes()[0] == b'.' {
                    self.directive(name.as_bytes(), &mut line)?;
                } else {
                    self.instruction(name.as_bytes(), &mut line)?;
                }
            }
        }
        if self.active != kNoId {
            return Err(Error::from(WasmError::from_literal(
                b"unterminated Wasm assembly function",
            )?)
            .into());
        }
        self.emit(object)?;
        Ok(())
    }
}

pub fn assemble(
    tokens: RetainedTokens<'_, ExpansionFailure>,
    object: &mut Object,
    target: Target,
    location: &mut u32,
) -> Result<(), AssemblyError> {
    let mut arena = Arena::new();
    let mut parser =
        Parser::new(tokens, location, &mut arena, target == Target::Wasm64).map_err(Error::from)?;
    parser.run(object)
}
