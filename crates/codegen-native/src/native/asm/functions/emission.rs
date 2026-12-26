use super::{
    allocation_cpp::Error,
    asm_model_h::{Dialect, FunctionUnwind},
    assembly_module_text_h::{ModuleLine, module_lines},
    backend_error_h::BackendError,
    ir_symbol_model_h::SBM_WEAK,
    lowir_assembly_h::{AssemblyFunction, AssemblyGlobal, AssemblyModule},
    lowir_program_h::Program,
    lowir_types_h::{Opcode, SF_REPLACEABLE},
    native_asm_binding_h::prepare_assembly_source,
    native_asm_environment_h::{AssemblyEnvironment, EnvironmentError},
    native_asm_module_h::{ModuleAssembler, RawSize},
    native_asm_module_layout_h::Fragment,
    native_asm_module_symbols_h::remap_assembly_symbols,
    object_file_h::{Group, SectionKind, SymbolType},
    target_model_h::is_aarch64,
};
use crate::compat::{byte_string::ByteString, vector};
use std::ffi::CStr;

impl ModuleAssembler<'_> {
    pub(super) fn module_start(&mut self) -> Result<(), EnvironmentError> {
        self.section(b".text", SectionKind::Text, 0, false, false, false)?;
        self.previous_ = 0;
        Ok(())
    }

    fn begin_raw(
        &mut self,
        id: u32,
        name: &CStr,
        comdat: bool,
        initial: bool,
    ) -> Result<(), EnvironmentError> {
        self.flush()?;
        self.unwind_.boundary()?;
        // x86-64 fills the gap to an aligned entry with `int3`. AArch64 code
        // is made of words, and its functions need no more alignment.
        let arm = is_aarch64(self.target_);
        let align = if arm { 4 } else { 16 };
        if comdat {
            self.section_ = self.out_.add_section_name(name, SectionKind::Text, align)?;
            let mut group = Group {
                signature: id,
                sections: Vec::new(),
            };
            vector::push(&mut group.sections, self.section_)?;
            self.out_.sections[self.section_ as usize].group = self.out_.groups.len() as u32;
            vector::push(&mut self.out_.groups, group)?;
        } else {
            self.section(name.to_bytes(), SectionKind::Text, 0, false, false, false)?;
        }
        let text = &mut self.out_.sections[self.section_ as usize];
        text.align = text.align.max(align);
        if arm {
            // (Code of another alignment is refused as it is assembled.)
        } else if self.layout_.pending(self.section_) {
            self.stage(Fragment::align(self.offset(), 0xcc, 16, u64::MAX))?;
        } else {
            while !text.bytes.len().is_multiple_of(16) {
                vector::push(&mut text.bytes, 0xcc)?;
            }
            text.size = text.bytes.len() as u64;
        }
        let size = self.offset();
        let binding = self.out_.symbols[id as usize].binding;
        self.symbols_.bind(self.out_, id, binding)?;
        self.symbols_.define(self.out_, id, self.section_, size)?;
        self.out_.symbols[id as usize].r#type = SymbolType::Function;
        self.raw_symbol_ = id;
        self.raw_section_ = self.section_;
        self.raw_first_ = size as u32;
        self.raw_initial_ = initial;
        if initial {
            self.unwind_.begin((self.code_lines_.len() + 1) as u32)?;
            self.flush()?;
        }
        Ok(())
    }

    fn end_raw(&mut self) -> Result<(), EnvironmentError> {
        if self.raw_initial_ {
            self.unwind_.end((self.code_lines_.len() + 1) as u32)?;
        }
        self.flush()?;
        self.unwind_.boundary()?;
        if self.section_ != self.raw_section_ || !self.section_stack_.is_empty() {
            return Err(Error::from(BackendError::from_cstr(
                c"assembly function must restore its code section",
            )?)
            .into());
        }
        let text = &mut self.out_.sections[self.section_ as usize];
        // A trap ends the function: `brk #1` or `ud2`.
        let trap: &[u8] = if is_aarch64(self.target_) {
            &[0x20, 0x00, 0x20, 0xd4]
        } else {
            &[0x0f, 0x0b]
        };
        for &byte in trap {
            vector::push(&mut text.bytes, byte)?;
        }
        text.size = text.bytes.len() as u64;
        if self
            .layout_
            .crosses(self.section_, u64::from(self.raw_first_), text.size)
        {
            vector::push(
                &mut self.raw_sizes_,
                RawSize {
                    symbol: self.raw_symbol_,
                    section: self.section_,
                    first: u64::from(self.raw_first_),
                    end: text.size,
                },
            )?;
        } else {
            self.out_.symbols[self.raw_symbol_ as usize].size =
                text.size - u64::from(self.raw_first_);
        }
        self.raw_symbol_ = 0;
        Ok(())
    }
}

pub(super) fn emit_assembly_function(
    assembler: &mut ModuleAssembler<'_>,
    program: &Program,
    module: &AssemblyModule,
    function: &AssemblyFunction,
    mapping: &[u32],
    environment: &mut AssemblyEnvironment,
) -> Result<(), EnvironmentError> {
    let body = function.body.get().expect("assembly function has a body");
    struct Source {
        dialect: Dialect,
        lines: Vec<ModuleLine>,
    }
    let mut sources = Vec::new();
    let mut prefix = u32::MAX;
    let mut expander = environment.snapshot(program, 0)?;
    for instruction in &body.instructions {
        if instruction.op != Opcode::Asm {
            continue;
        }
        let mut arguments = Vec::new();
        vector::assign_copy(
            &mut arguments,
            &body.operands[instruction.extra_first as usize
                ..instruction.extra_first as usize + instruction.extra_count as usize],
        )?;
        let mut text = ByteString::new();
        let mut symbols = Vec::new();
        let mut labels = Vec::new();
        let definition = &module.templates[instruction.immediate as usize];
        if let Some(prepare) = environment.prepare_ {
            let mut entry = AssemblyGlobal {
                definition: instruction.immediate as u32,
                arguments,
                literals: Vec::new(),
            };
            vector::assign_copy(&mut entry.literals, &body.literals)?;
            let unique = !((u64::from(function.symbol) << 32) | sources.len() as u64);
            prepare(program, &entry, unique, &mut text, &mut symbols)?;
        } else {
            prepare_assembly_source(
                module,
                instruction.immediate as u32,
                body,
                &arguments,
                &mut text,
                (&mut symbols, &mut labels),
                None,
            )?;
        }
        // (AT&T templates and Intel ones have the same lines.)
        let lines = match definition.base_.dialect {
            Dialect::AArch64 => Dialect::AArch64,
            _ => Dialect::Att,
        };
        if prefix != definition.base_.environment {
            prefix = definition.base_.environment;
            expander = environment.snapshot(program, prefix)?;
        }
        let mut source = Source {
            dialect: module.templates[instruction.immediate as usize]
                .base_
                .dialect,
            lines: expander.expand(&module_lines(&text, &symbols, &labels, lines)?, None)?,
        };
        for line in &mut source.lines {
            remap_assembly_symbols(&mut line.symbols, mapping)?;
        }
        for line in &source.lines {
            assembler.declare(line)?;
        }
        vector::push(&mut sources, source)?;
    }
    let metadata = &program.symbols[function.symbol as usize].metadata;
    let comdat =
        metadata.facts.binding == SBM_WEAK && (metadata.facts.flags & SF_REPLACEABLE.0) == 0;
    let name = if metadata.section != 0 {
        program.spelling_cstr(metadata.section)
    } else {
        c".text"
    };
    assembler.begin_raw(
        mapping[function.symbol as usize],
        name,
        comdat,
        function.unwind == FunctionUnwind::Initial,
    )?;
    for source in &sources {
        assembler.begin(source.dialect)?;
        for line in &source.lines {
            assembler.append(line)?;
        }
    }
    assembler.end_raw()
}
