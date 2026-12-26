use super::{
    aarch64_link_h::{Abs32, Abs64, Prel32, Prel64},
    allocation_cpp::Error,
    asm_model_h::SymbolReference,
    assembly_module_text_h::ModuleLine,
    assembly_parser_h::SymbolLookup,
    backend_error_h::BackendError,
    host_unwind_cpp::{
        encode_cie_description, encode_debug_cie, encode_debug_fde, encode_fde_description,
        unwind_pointer_bytes,
    },
    host_unwind_h::{CieDescription, FdeDescription},
    native_asm_environment_h::EnvironmentError,
    native_asm_module_cpp::assembly_diagnostic,
    native_asm_module_layout_h::ModuleLayout,
    native_asm_module_symbols_cpp::object_string,
    native_asm_module_unwind_h::{Cie, Frame, ModuleUnwind, PositionedEvent},
    native_asm_unwind_rules_h::{
        AssemblyCfiEvent, AssemblyCfiOp, AssemblyCfiRules, CfiDebugFrame, CfiEhFrame,
        parse_assembly_cfi,
    },
    object_file_h::{self as object, ObjectFile, Relocation, SectionKind, Symbol, SymbolType},
    target_h::Target,
    target_model_h::{Architecture, describe, is_aarch64},
};
use crate::compat::{BadAlloc, nullable_owned::NullableOwned, owned::Owned, vector};

fn initial_rule(op: AssemblyCfiOp) -> bool {
    use AssemblyCfiOp::*;
    matches!(
        op,
        DefCfa
            | DefRegister
            | DefOffset
            | Adjust
            | Offset
            | RelOffset
            | ValOffset
            | Register
            | Restore
            | Undefined
            | Same
    )
}

fn same(a: &CieDescription, b: &CieDescription) -> bool {
    a.personality == b.personality
        && a.initial == b.initial
        && a.signal == b.signal
        && a.return_column == b.return_column
        && a.personality_encoding == b.personality_encoding
        && a.lsda_encoding == b.lsda_encoding
        && a.initial_rules == b.initial_rules
}

pub(super) struct Procedure {
    section: u32,
    first: u32,
    // Rust drops fields in declaration order. The source destroys rules
    // before the description and its initial-rule vector.
    rules: AssemblyCfiRules,
    description: CieDescription,
    personality: SymbolReference,
    lsda: SymbolReference,
    initial_bytes: u32,
    initial_open: bool,
}

impl Procedure {
    fn new(
        section: u32,
        first: u32,
        simple: bool,
        architecture: Architecture,
    ) -> Result<Self, BadAlloc> {
        let i386 = architecture == Architecture::I386;
        let arm = architecture == Architecture::AArch64;
        let rules = AssemblyCfiRules::new(simple, architecture)?;
        Ok(Self {
            section,
            first,
            description: CieDescription {
                initial: !simple && !arm,
                address_bytes: if i386 { 4 } else { 8 },
                return_column: if arm {
                    30
                } else if i386 {
                    8
                } else {
                    16
                },
                ..CieDescription::default()
            },
            personality: SymbolReference::default(),
            lsda: SymbolReference::default(),
            initial_bytes: rules.bytes().len() as u32,
            rules,
            initial_open: true,
        })
    }
}

impl ModuleUnwind {
    pub(super) fn new(target: Target) -> Self {
        Self {
            target_: target,
            events_: Vec::new(),
            positioned_: Vec::new(),
            current_: NullableOwned::default(),
            sections_: CfiEhFrame,
            started_: false,
            section_symbols_: Vec::new(),
            runtime_: Frame::default(),
            debug_: Frame::default(),
        }
    }

    pub(super) fn begin(&mut self, anchor: u32) -> Result<(), BadAlloc> {
        vector::push(
            &mut self.events_,
            AssemblyCfiEvent {
                op: AssemblyCfiOp::Start,
                anchor,
                ..AssemblyCfiEvent::default()
            },
        )
    }

    pub(super) fn end(&mut self, anchor: u32) -> Result<(), BadAlloc> {
        vector::push(
            &mut self.events_,
            AssemblyCfiEvent {
                op: AssemblyCfiOp::End,
                anchor,
                ..AssemblyCfiEvent::default()
            },
        )
    }

    pub(super) fn record(
        &mut self,
        line: &ModuleLine,
        anchor: u32,
        symbols: Option<&mut dyn SymbolLookup>,
    ) -> Result<(), EnvironmentError> {
        if self.events_.len() >= 1_000_000 {
            return Err(assembly_diagnostic(
                b"assembly CFI line ",
                line.line,
                b"CFI directive count exceeds limit",
            )
            .into());
        }
        vector::push(
            &mut self.events_,
            parse_assembly_cfi(line, anchor, symbols, describe(self.target_).architecture)?,
        )?;
        Ok(())
    }

    pub(super) fn flush(
        &mut self,
        section: u32,
        lines: &[u32],
        positions: &[u32],
        end: u32,
    ) -> Result<(), BadAlloc> {
        let mut index = 0;
        for event in &self.events_ {
            while index < lines.len() && lines[index] < event.anchor {
                index += 1;
            }
            let mut bytes = Vec::new();
            vector::assign_copy(&mut bytes, &event.bytes)?;
            vector::push(
                &mut self.positioned_,
                PositionedEvent {
                    event: AssemblyCfiEvent { bytes, ..*event },
                    section,
                    offset: positions.get(index).copied().unwrap_or(end),
                    boundary: false,
                },
            )?;
        }
        self.events_.clear();
        Ok(())
    }

    fn apply(
        &mut self,
        out: &mut ObjectFile,
        event: &AssemblyCfiEvent,
        section: u32,
        position: u32,
    ) -> Result<(), Error> {
        use AssemblyCfiOp::*;
        if event.op == Sections {
            if event.sections & CfiDebugFrame != 0 && self.target_ == Target::MacOS {
                return Err(assembly_diagnostic(
                    b"assembly CFI line ",
                    event.line,
                    b".debug_frame requires ELF",
                ));
            }
            if self.started_ && event.sections & CfiEhFrame & !self.sections_ != 0 {
                return Err(assembly_diagnostic(
                    b"assembly CFI line ",
                    event.line,
                    b"inconsistent CFI section selection",
                ));
            }
            self.sections_ = if self.started_ {
                self.sections_ | event.sections
            } else {
                event.sections
            };
            return Ok(());
        }
        if event.op == Start {
            if !self.current_.is_null() {
                return Err(assembly_diagnostic(
                    b"assembly CFI line ",
                    event.line,
                    b"nested CFI procedures",
                ));
            }
            self.started_ = true;
            self.current_.reset(Some(Owned::try_new_with(|| {
                Procedure::new(
                    section,
                    position,
                    event.simple,
                    describe(self.target_).architecture,
                )
            })?));
            return Ok(());
        }
        let Some(procedure) = self.current_.get_mut() else {
            return Err(assembly_diagnostic(
                b"assembly CFI line ",
                event.line,
                b"CFI directive outside a procedure",
            ));
        };
        if section != procedure.section || position < procedure.first {
            return Err(assembly_diagnostic(
                b"assembly CFI line ",
                event.line,
                b"CFI procedure changed its code section",
            ));
        }
        match event.op {
            End => {
                self.emit(out, position)?;
                self.current_.reset(None);
            }
            Signal => procedure.description.signal = true,
            ReturnColumn => procedure.description.return_column = event.reg,
            Personality => {
                procedure.description.personality = event.encoding != 0xff;
                procedure.description.personality_encoding = event.encoding;
                procedure.personality = event.reference;
            }
            Lsda => {
                procedure.description.lsda_encoding = event.encoding;
                procedure.lsda = event.reference;
            }
            _ => {
                procedure.rules.apply(event, position - procedure.first)?;
                if position == procedure.first && procedure.initial_open && initial_rule(event.op) {
                    procedure.initial_bytes = procedure.rules.bytes().len() as u32;
                } else {
                    procedure.initial_open = false;
                }
            }
        }
        Ok(())
    }

    fn section_symbol(
        section_symbols: &mut Vec<u32>,
        out: &mut ObjectFile,
        section: u32,
    ) -> Result<u32, BadAlloc> {
        if section_symbols.is_empty() {
            vector::resize(section_symbols, out.sections.len(), 0)?;
            for (i, symbol) in out.symbols.iter().enumerate().skip(1) {
                let section = symbol.section as usize;
                if symbol.r#type == SymbolType::Section
                    && section < section_symbols.len()
                    && section_symbols[section] == 0
                {
                    section_symbols[section] = i as u32;
                }
            }
        }
        let section_index = section as usize;
        if section_index >= section_symbols.len() {
            vector::resize(section_symbols, section_index + 1, 0)?;
        }
        let id = &mut section_symbols[section_index];
        if *id != 0 {
            return Ok(*id);
        }
        *id = out.add_symbol(&Symbol {
            r#type: SymbolType::Section,
            section,
            ..Symbol::default()
        })?;
        Ok(*id)
    }

    fn pointer_relocation(
        out: &mut ObjectFile,
        target: Target,
        address_bytes: u8,
        (section, offset): (u32, u32),
        encoding: u8,
        reference: SymbolReference,
        personality: bool,
    ) -> Result<(), BadAlloc> {
        let bytes = unwind_pointer_bytes(encoding, address_bytes);
        let relative = (encoding & 0x70) == 0x10;
        let arm = is_aarch64(target);
        let mut kind = if arm {
            match (relative, bytes == 8) {
                (true, true) => Prel64,
                (true, false) => Prel32,
                (false, true) => Abs64,
                (false, false) => Abs32,
            }
        } else if relative {
            if bytes == 8 {
                object::R_X86_64_PC64
            } else {
                object::R_X86_64_PC32
            }
        } else if bytes == 8 {
            object::R_X86_64_64
        } else if encoding & 15 == 11 {
            object::R_X86_64_32S
        } else {
            object::R_X86_64_32
        };
        if target == Target::MacOS && personality && encoding == 0x9b {
            kind = object::R_X86_64_GOTPCREL;
        }
        vector::push(
            &mut out.sections[section as usize].relocations,
            Relocation {
                offset: u64::from(offset),
                r#type: kind,
                symbol: reference.symbol,
                addend: reference.addend,
            },
        )
    }

    fn emit(&mut self, out: &mut ObjectFile, end: u32) -> Result<(), Error> {
        let procedure = self
            .current_
            .get_mut()
            .expect("CFI End has a live procedure");
        let instructions = procedure.rules.bytes();
        vector::assign_copy(
            &mut procedure.description.initial_rules,
            &instructions[..procedure.initial_bytes as usize],
        )?;
        if self.sections_ & CfiEhFrame != 0 {
            Self::emit_frame(
                &mut self.runtime_,
                out,
                self.target_,
                &mut self.section_symbols_,
                procedure,
                end,
                false,
            )?;
        }
        if self.sections_ & CfiDebugFrame != 0 {
            Self::emit_frame(
                &mut self.debug_,
                out,
                self.target_,
                &mut self.section_symbols_,
                procedure,
                end,
                true,
            )?;
        }
        Ok(())
    }

    fn emit_frame(
        frame: &mut Frame,
        out: &mut ObjectFile,
        target: Target,
        section_symbols: &mut Vec<u32>,
        procedure: &Procedure,
        end: u32,
        debug: bool,
    ) -> Result<(), Error> {
        let address_bytes = procedure.description.address_bytes;
        if frame.section == 0 {
            let (name, kind) = if debug {
                (c".debug_frame", SectionKind::Metadata)
            } else {
                (c".eh_frame", SectionKind::Rodata)
            };
            for i in 1..out.sections.len() {
                let section = &out.sections[i];
                if object_string(out, section.name) == name.to_bytes()
                    && section.group == object::kNoGroup
                    && section.kind == kind
                {
                    frame.section = i as u32;
                    break;
                }
            }
            if frame.section == 0 {
                frame.section = out.add_section_name(name, kind, address_bytes.into())?;
            }
        }
        let mut cie = 0;
        let mut found = false;
        let section_index = frame.section as usize;
        for item in &frame.cies {
            if same(&item.description, &procedure.description)
                && item.personality == procedure.personality.symbol
                && item.addend == procedure.personality.addend
            {
                cie = item.offset;
                found = true;
                break;
            }
        }
        if !found {
            let bytes = &mut out.sections[section_index].bytes;
            cie = bytes.len() as u32;
            if debug {
                encode_debug_cie(&procedure.description, bytes)?;
            } else {
                let field = encode_cie_description(&procedure.description, bytes)?;
                if procedure.description.personality {
                    Self::pointer_relocation(
                        out,
                        target,
                        address_bytes,
                        (frame.section, field),
                        procedure.description.personality_encoding,
                        procedure.personality,
                        true,
                    )?;
                }
            }
            let mut description = CieDescription {
                personality: procedure.description.personality,
                initial: procedure.description.initial,
                signal: procedure.description.signal,
                return_column: procedure.description.return_column,
                personality_encoding: procedure.description.personality_encoding,
                lsda_encoding: procedure.description.lsda_encoding,
                address_bytes: procedure.description.address_bytes,
                initial_rules: Vec::new(),
            };
            vector::assign_copy(
                &mut description.initial_rules,
                &procedure.description.initial_rules,
            )?;
            let entry = Cie {
                description,
                personality: procedure.personality.symbol,
                addend: procedure.personality.addend,
                offset: cie,
            };
            vector::push_with(&mut frame.cies, || {
                // The source pushes an lvalue Cie after constructing it.
                let mut initial_rules = Vec::new();
                vector::assign_copy(&mut initial_rules, &entry.description.initial_rules)?;
                Ok::<_, BadAlloc>(Cie {
                    description: CieDescription {
                        initial_rules,
                        ..entry.description
                    },
                    personality: entry.personality,
                    addend: entry.addend,
                    offset: entry.offset,
                })
            })?;
        }
        let rules = &procedure.rules.bytes()[procedure.initial_bytes as usize..];
        let code_bytes = end - procedure.first;
        if debug {
            let section = &mut out.sections[section_index];
            let cie_field = encode_debug_fde(
                code_bytes,
                rules,
                rules.len(),
                &mut section.bytes,
                address_bytes,
            )?;
            section.size = section.bytes.len() as u64;
            let symbol = Self::section_symbol(section_symbols, out, frame.section)?;
            vector::push(
                &mut out.sections[section_index].relocations,
                Relocation {
                    offset: u64::from(cie_field),
                    r#type: if is_aarch64(target) {
                        Abs32
                    } else {
                        object::R_X86_64_32
                    },
                    symbol,
                    addend: i64::from(cie),
                },
            )?;
            let symbol = Self::section_symbol(section_symbols, out, procedure.section)?;
            vector::push(
                &mut out.sections[section_index].relocations,
                Relocation {
                    offset: u64::from(cie_field.wrapping_add(4)),
                    r#type: if is_aarch64(target) {
                        Abs64
                    } else {
                        object::x86_absolute_relocation(address_bytes.into(), false)
                    },
                    symbol,
                    addend: i64::from(procedure.first),
                },
            )?;
            return Ok(());
        }
        let (mut pc_field, mut lsda_field) = (0, 0);
        let description = FdeDescription {
            cie,
            code_bytes,
            lsda_encoding: procedure.description.lsda_encoding,
            address_bytes,
        };
        let section = &mut out.sections[section_index];
        encode_fde_description(
            &description,
            rules,
            rules.len(),
            &mut section.bytes,
            &mut pc_field,
            &mut lsda_field,
        )?;
        section.size = section.bytes.len() as u64;
        let symbol = Self::section_symbol(section_symbols, out, procedure.section)?;
        vector::push(
            &mut out.sections[section_index].relocations,
            Relocation {
                offset: u64::from(pc_field),
                r#type: if is_aarch64(target) {
                    Prel32
                } else {
                    object::R_X86_64_PC32
                },
                symbol,
                addend: i64::from(procedure.first),
            },
        )?;
        if description.lsda_encoding != 0xff {
            Self::pointer_relocation(
                out,
                target,
                address_bytes,
                (frame.section, lsda_field),
                description.lsda_encoding,
                procedure.lsda,
                false,
            )?;
        }
        Ok(())
    }

    pub(super) fn boundary(&mut self) -> Result<(), BadAlloc> {
        vector::push(
            &mut self.positioned_,
            PositionedEvent {
                event: AssemblyCfiEvent::default(),
                section: 0,
                offset: 0,
                boundary: true,
            },
        )
    }

    pub(super) fn finish(
        &mut self,
        out: &mut ObjectFile,
        layout: &ModuleLayout,
    ) -> Result<(), Error> {
        self.boundary()?;
        // Replay never touches the queue. Move its header for the replay and
        // restore the owner on both the normal and error paths.
        let queue = std::mem::take(&mut self.positioned_);
        let result = (|| {
            for positioned in &queue {
                if !positioned.boundary {
                    self.apply(
                        out,
                        &positioned.event,
                        positioned.section,
                        layout.position(positioned.section, u64::from(positioned.offset)) as u32,
                    )?;
                } else if !self.current_.is_null() {
                    return Err(BackendError::from_cstr(
                        c"assembly CFI line 1: unterminated CFI procedure",
                    )?
                    .into());
                }
            }
            Ok(())
        })();
        self.positioned_ = queue;
        result
    }
}

impl Drop for ModuleUnwind {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.debug_));
        drop(std::mem::take(&mut self.runtime_));
        drop(std::mem::take(&mut self.section_symbols_));
        self.current_.reset(None);
        drop(std::mem::take(&mut self.positioned_));
        drop(std::mem::take(&mut self.events_));
    }
}
