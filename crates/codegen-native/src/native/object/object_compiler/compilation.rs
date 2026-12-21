use super::allocation_cpp::{Error, ErrorKind};
use super::assembler_h::{CodeString, FixupKind};
use super::assembly_module_text_h::ModuleErrorKind;
use super::backend_error_h::BackendError;
use super::bulk_policy_h::{kLibraryCopyBytes, kLoopCopyBytes};
use super::dwarf_lines_h::DwarfLines;
use super::emitter_h::{
    Emitting, FunctionEmitter, IndirectBranch, RuntimeSymbols, UnwindFacts, X86CodeOptions,
};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::global_data_h::*;
use super::host_builtins_h::{kHostBuiltinCount, kHostBuiltins};
use super::host_unwind_cpp::*;
use super::host_unwind_h::{LsdaScratch, LsdaTypeField};
use super::image_h::{Image, Section};
use super::internal_error_h::InternalError;
use super::ir_symbol_model_h::*;
use super::lowir_assembly_h::find_assembly_function;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_program_h::{
    self as lowir, EquivalentEntry, FunctionBody, JumpThunk, Program, SymbolKind,
};
use super::lowir_types_h::{
    GlobalInit, Opcode, SF_KEEP_ALIAS, SF_OBJECT_ROOT, SF_REPLACEABLE, Type, TypeKind, ValueKind,
    integer_bits, spelling_TypeKind,
};
use super::mir_h::{EhModel, Function};
use super::native_asm_environment_h::EnvironmentError;
use super::native_asm_inline_module_h::{InlineModuleLocation, InlineModulePlacement};
use super::native_asm_module_cpp::assembly_diagnostic;
use super::native_asm_module_h::emit_assembly_items;
use super::object_compiler_h::{ObjectBuilder, ObjectStats};
use super::object_file_h::{self as object, Binding, ObjectFile, SectionKind, SymbolType};
use super::operand_h::SymbolAccess;
use super::optimizer_h::{call_library_for_long_copies, legalize_i386_word_pairs};
use super::registers_h::*;
use super::runtime_h::*;
use super::selector_h::Selector;
use super::target_h::Target;
use super::target_model_h;
use crate::compat::{
    BadAlloc, byte_string::ByteString, host_metrics, nullable_owned::NullableOwned, owned::Owned,
    reentrant::Slot, vector,
};
use std::{ffi::CStr, mem::MaybeUninit};

fn milliseconds_since(start: i64) -> f64 {
    host_metrics::steady_now().wrapping_sub(start) as f64 / 1_000_000.0
}
fn align_up(value: u64, align: u64) -> u64 {
    value.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1)
}
#[derive(Clone, Copy, Default)]
struct Placement {
    section: u32,
    offset: u64,
    size: u64,
}
#[derive(Clone, Copy)]
struct CodeRange {
    symbol: u32,
    start: u64,
    end: u64,
    section: u32,
    base: u64,
    dropped: bool,
    cold_fragment: bool,
    cold_partner: u32,
}
struct InlineFunctionModule {
    site: InlineModuleLocation,
    function: usize,
}
#[derive(Clone, Copy)]
struct PendingRelocation {
    section: u32,
    offset: u64,
    r#type: u32,
    target: u32,
    addend: i64,
}
#[derive(Clone, Copy, Default)]
struct UnwindEntry {
    range: u32,
    code_bytes: u32,
    cfi_first: u32,
    cfi_count: u32,
    lsda_first: u32,
    lsda_count: u32,
    types_first: u32,
    types_count: u32,
}
#[derive(Clone, Copy)]
struct UnwindRelocation {
    section: u32,
    offset: u64,
    cell: u32,
    target_section: u32,
    addend: i64,
}
#[derive(Default)]
struct WordHash32;
impl FlatMapHash<u32> for WordHash32 {
    fn hash(&self, key: &u32) -> u64 {
        *key as u64
    }
}
const kNoCell: u32 = 0xffff_ffff;
#[derive(Clone, Copy)]
struct Cell {
    target: u32,
    symbol: u32,
    section: u32,
    shared: bool,
}
// Object compiler owner. The source's selector binds the program and its own
// stats, and its emitter the image, its text, the runtime symbols and the emit
// stats; here `function` lends them to each selection and emission (see
// `Selecting` and `Emitting`), and `append`/`finish` receive `&mut Program`
// directly.
//
// Object compiler slots: the symbol maps and the spelling scratch are Slot
// members so section_symbol works through &self while callers hold borrows of
// other members.
pub(super) struct ObjectCompiler<'a> {
    stats_: &'a mut ObjectStats,
    debug_: NullableOwned<DwarfLines>,
    image_: Image,
    runtime_: RuntimeSymbols,
    selector_: Option<Selector>,
    emitter_: FunctionEmitter,
    mir_: Function,
    assembly_text_: bool,
    code16gcc_: bool,
    assembly_strings_: Vec<CodeString>,
    inline_modules_: Vec<InlineFunctionModule>,
    emitted_: Vec<u8>,
    jump_thunk_index_: Vec<u32>,
    jump_thunks_indexed_: usize,
    share_entries_: bool,
    entries_indexed_: bool,
    equivalent_targets_: FlatMap<u32, u32, WordHash32>,
    shared_entry_: MaybeUninit<JumpThunk>,
    shared_aliases_: Vec<EquivalentEntry>,
    pruned_: Vec<u8>,
    code_labels_: Vec<(u32, u32)>,
    runtime_names_: Vec<&'static CStr>,
    program_symbols_: u32,
    placement_: Vec<Placement>,
    object_symbol_: Slot<Vec<u32>>,
    by_name_: Slot<Vec<u32>>,
    ranges_: Vec<CodeRange>,
    pending_: Vec<PendingRelocation>,
    grouped_: Vec<u32>,
    eh_model_: EhModel,
    position_independent_: bool,
    kernel_model_: bool,
    unwind_tables_: bool,
    function_sections_: bool,
    data_sections_: bool,
    cold_sections_: bool,
    library_copies_: bool,
    unwind_: Vec<UnwindEntry>,
    cfi_pool_: Vec<u8>,
    lsda_pool_: Vec<u8>,
    type_fields_: Vec<LsdaTypeField>,
    lsda_scratch_: LsdaScratch,
    spelling_: Slot<ByteString>,
    cells_: Vec<Cell>,
    cell_index_: FlatMap<u32, u32, WordHash32>,
    unwind_relocations_: Vec<UnwindRelocation>,
    section_symbols_: Slot<Vec<u32>>,
    group_members_: Vec<(u32, u32)>,
    host_builtins_: [(u32, u32); kHostBuiltinCount],
    personality_: u32,
    text_: std::cell::Cell<u32>,
    rodata_: std::cell::Cell<u32>,
    data_: std::cell::Cell<u32>,
    bss_: std::cell::Cell<u32>,
    relro_: std::cell::Cell<u32>,
    unlikely_: std::cell::Cell<u32>,
    tdata_: std::cell::Cell<u32>,
    tbss_: std::cell::Cell<u32>,
    section_names_: [u32; 11],
    relro_name_: u32,
    unlikely_name_: u32,
    named_sections_: Vec<u32>,
    rodata_constants_section_: u32,
    rodata_constants_base_: u64,
}
impl<'a> ObjectCompiler<'a> {
    fn slot(&self, image_symbol: u32) -> u32 {
        if image_symbol < Image::kLocalSymbols {
            image_symbol
        } else {
            self.program_symbols_
                .wrapping_add(image_symbol.wrapping_sub(Image::kLocalSymbols))
        }
    }
    fn new(
        stats: &'a mut ObjectStats,
        eh_model: EhModel,
        (optimization_level, position_independent): (i32, bool),
        target: Target,
        red_zone: bool,
        function_sections: bool,
        code_options: X86CodeOptions,
    ) -> Result<Self, Error> {
        let debug = NullableOwned::default();
        let image = Image::new();
        let runtime = RuntimeSymbols::default();
        let selector = crate::compat::cpp_try!(Selector::create());
        let emitter = FunctionEmitter::new();
        let i386 = target_model_h::is_i386(target);
        let mut this = Self {
            stats_: stats,
            debug_: debug,
            image_: image,
            runtime_: runtime,
            selector_: Some(selector),
            emitter_: emitter,
            mir_: Function::default(),
            assembly_text_: code_options.assembly_text,
            code16gcc_: code_options.code16gcc,
            assembly_strings_: Vec::new(),
            inline_modules_: Vec::new(),
            emitted_: Vec::new(),
            jump_thunk_index_: Vec::new(),
            jump_thunks_indexed_: 0,
            share_entries_: optimization_level >= 1,
            entries_indexed_: false,
            equivalent_targets_: FlatMap::new(),
            shared_entry_: MaybeUninit::uninit(),
            shared_aliases_: Vec::new(),
            pruned_: Vec::new(),
            code_labels_: Vec::new(),
            runtime_names_: Vec::new(),
            program_symbols_: 0,
            placement_: Vec::new(),
            object_symbol_: Slot::new(Vec::new()),
            by_name_: Slot::new(Vec::new()),
            ranges_: Vec::new(),
            pending_: Vec::new(),
            grouped_: Vec::new(),
            eh_model_: eh_model,
            position_independent_: position_independent,
            kernel_model_: code_options.kernel_model,
            unwind_tables_: code_options.unwind_tables && !i386,
            function_sections_: function_sections && target == Target::Linux,
            data_sections_: code_options.data_sections && target == Target::Linux,
            cold_sections_: optimization_level >= 1 && target == Target::Linux,
            library_copies_: optimization_level >= 1
                && eh_model == EhModel::Host
                && !i386
                && !code_options.kernel_model,
            unwind_: Vec::new(),
            cfi_pool_: Vec::new(),
            lsda_pool_: Vec::new(),
            type_fields_: Vec::new(),
            lsda_scratch_: LsdaScratch::default(),
            spelling_: Slot::new(ByteString::new()),
            cells_: Vec::new(),
            cell_index_: FlatMap::new(),
            unwind_relocations_: Vec::new(),
            section_symbols_: Slot::new(Vec::new()),
            group_members_: Vec::new(),
            host_builtins_: [(0, 0); kHostBuiltinCount],
            personality_: 0,
            text_: std::cell::Cell::new(0),
            rodata_: std::cell::Cell::new(0),
            data_: std::cell::Cell::new(0),
            bss_: std::cell::Cell::new(0),
            relro_: std::cell::Cell::new(0),
            unlikely_: std::cell::Cell::new(0),
            tdata_: std::cell::Cell::new(0),
            tbss_: std::cell::Cell::new(0),
            section_names_: [0; 11],
            relro_name_: 0,
            unlikely_name_: 0,
            named_sections_: Vec::new(),
            rodata_constants_section_: 0,
            rodata_constants_base_: 0,
        };
        crate::compat::cpp_try!(this.configure(
            eh_model,
            (optimization_level, position_independent),
            target,
            red_zone,
            i386,
            code_options,
        ));
        Ok(this)
    }

    fn configure(
        &mut self,
        eh_model: EhModel,
        (optimization_level, position_independent): (i32, bool),
        target: Target,
        red_zone: bool,
        i386: bool,
        code_options: X86CodeOptions,
    ) -> Result<(), Error> {
        self.image_.target = target;
        let selector = self.selector_.as_mut().unwrap();
        selector.set_target(target);
        if i386 {
            selector.set_i386_abi(
                code_options.regparm,
                code_options.stack_alignment,
                code_options.code16gcc,
            );
        }
        selector.set_eh_model(eh_model);
        selector.set_position_independent(position_independent);
        selector.set_optimization_level(optimization_level);
        self.emitter_.set_eh_model(eh_model);
        self.emitter_.set_red_zone(red_zone);
        let mut emit_options = code_options;
        if optimization_level >= 3
            && self.cold_sections_
            && !i386
            && !emit_options.kernel_model
            && !self.function_sections_
            && !emit_options.assembly_text
        {
            emit_options.split_cold_blocks = true;
            emit_options.rodata_jump_tables = true;
        }
        self.emitter_.set_code_options(&self.image_, emit_options);
        selector.set_sse2(code_options.sse2 && !i386);
        selector.set_jump_tables(code_options.jump_tables && !i386);
        selector.set_kernel_model(code_options.kernel_model);
        for k in 0..kHostBuiltinCount {
            self.host_builtins_[k] = (0, 0);
        }
        crate::compat::cpp_try!(self.declare_symbols());
        if i386 && position_independent {
            self.runtime_.i386_got = crate::compat::cpp_try!(self.image_.add_symbol());
            crate::compat::cpp_try!(vector::push(
                &mut self.runtime_names_,
                c"_GLOBAL_OFFSET_TABLE_",
            ));
        }
        if code_options.indirect_branch == IndirectBranch::ExternalThunk {
            let thunks: [&CStr; kGprCount as usize] = [
                c"__x86_indirect_thunk_rax",
                c"__x86_indirect_thunk_rcx",
                c"__x86_indirect_thunk_rdx",
                c"__x86_indirect_thunk_rbx",
                c"__x86_indirect_thunk_rsp",
                c"__x86_indirect_thunk_rbp",
                c"__x86_indirect_thunk_rsi",
                c"__x86_indirect_thunk_rdi",
                c"__x86_indirect_thunk_r8",
                c"__x86_indirect_thunk_r9",
                c"__x86_indirect_thunk_r10",
                c"__x86_indirect_thunk_r11",
                c"__x86_indirect_thunk_r12",
                c"__x86_indirect_thunk_r13",
                c"__x86_indirect_thunk_r14",
                c"__x86_indirect_thunk_r15",
            ];
            let image = &mut self.image_;
            self.runtime_.indirect_thunk_base = image.add_symbol()?;
            vector::push(&mut self.runtime_names_, thunks[0])?;
            for &name in &thunks[1..] {
                image.add_symbol()?;
                vector::push(&mut self.runtime_names_, name)?;
            }
        }
        Ok(())
    }

    fn object_name(&self, p: &Program, symbol: u32) -> u32 {
        let s = &(&p.symbols)[symbol as usize];
        let name = if s.metadata.object != 0 {
            s.metadata.object
        } else {
            s.name
        };
        let mut k = 0;
        while s.metadata.object != 0 && k < kHostBuiltinCount {
            if self.host_builtins_[k].0 == name {
                return self.host_builtins_[k].1;
            }
            k += 1;
        }
        name
    }
    fn comdat_definition(&self, p: &Program, symbol: u32) -> bool {
        let s = &p.symbols[symbol as usize];
        (s.kind == SymbolKind::FunctionDefinition
            || s.kind == SymbolKind::GlobalDefinition
            || !find_assembly_function(p, symbol).is_null())
            && s.metadata.facts.binding == SBM_WEAK
            && (s.metadata.facts.flags & SF_REPLACEABLE.0) == 0
    }
    fn shared_section(
        &self,
        out: &mut ObjectFile,
        name: &CStr,
        kind: SectionKind,
    ) -> Result<u32, Error> {
        let index = if kind == SectionKind::Text {
            &self.text_
        } else if kind == SectionKind::Rodata {
            &self.rodata_
        } else if kind == SectionKind::Data {
            &self.data_
        } else if kind == SectionKind::TlsData {
            &self.tdata_
        } else if kind == SectionKind::TlsBss {
            &self.tbss_
        } else {
            &self.bss_
        };
        if index.get() == 0 {
            index.set(crate::compat::cpp_try!(out.add_section_name(name, kind, 1)));
        }
        Ok(index.get())
    }
    // The section helpers take the members they use, so callers can hold a
    // program spelling or a spelling slot of this compiler across the call.
    fn own_section(
        grouped: &mut Vec<u32>,
        out: &mut ObjectFile,
        name: &CStr,
        symbol: u32,
        kind: SectionKind,
        spelling: &mut u32,
    ) -> Result<u32, Error> {
        crate::compat::cpp_try!(vector::push(grouped, symbol));
        Self::separate_section(out, name, kind, spelling)
    }
    fn separate_section(
        out: &mut ObjectFile,
        name: &CStr,
        kind: SectionKind,
        spelling: &mut u32,
    ) -> Result<u32, Error> {
        if *spelling == 0 {
            *spelling = crate::compat::cpp_try!((*out).add_string(name.to_bytes()));
        }
        Ok(crate::compat::cpp_try!(
            (*out).add_section(*spelling, kind, 1)
        ))
    }
    fn shared_relro_section(&self, out: &mut ObjectFile) -> Result<u32, Error> {
        if self.relro_.get() == 0 {
            self.relro_
                .set(crate::compat::cpp_try!(out.add_section_name(
                    c".data.rel.ro",
                    SectionKind::Data,
                    1
                )));
        }
        Ok(self.relro_.get())
    }
    fn shared_unlikely_section(&self, out: &mut ObjectFile) -> Result<u32, Error> {
        if self.unlikely_.get() == 0 {
            self.unlikely_
                .set(crate::compat::cpp_try!(out.add_section_name(
                    c".text.unlikely",
                    SectionKind::Text,
                    1,
                )));
        }
        Ok(self.unlikely_.get())
    }
    fn named_section(
        named_sections: &mut Vec<u32>,
        p: &Program,
        out: &mut ObjectFile,
        name: u32,
        mut kind: SectionKind,
    ) -> Result<u32, Error> {
        let mut priority = 0;
        let spelling = p.spelling_cstr(name);
        if kind != SectionKind::Text
            && super::lowir_startup_sections_h::initializer_section(spelling, &mut priority)
        {
            kind = SectionKind::InitArray;
        } else if kind != SectionKind::Text
            && super::lowir_startup_sections_h::finalizer_section(spelling, &mut priority)
        {
            kind = SectionKind::FiniArray;
        }
        if named_sections.len() <= name as usize {
            crate::compat::cpp_try!(vector::resize(
                named_sections,
                if p.names().size() > name {
                    p.names().size()
                } else {
                    name.wrapping_add(1)
                } as usize,
                0,
            ));
        }
        let index = &mut named_sections[name as usize];
        if *index == 0 {
            *index =
                crate::compat::cpp_try!((*out).add_section_name(p.spelling_cstr(name), kind, 1,));
        } else {
            let old = (&out.sections)[*index as usize].kind;
            if kind != old
                && (kind == SectionKind::Text
                    || old == SectionKind::Text
                    || kind == SectionKind::Metadata
                    || kind == SectionKind::MetadataStrings
                    || old == SectionKind::Metadata
                    || old == SectionKind::MetadataStrings)
            {
                return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                    c"incompatible properties for a named section",
                ))
                .into());
            } else if kind == SectionKind::Data {
                (&mut out.sections)[*index as usize].kind = SectionKind::Data;
            }
        }
        Ok(*index)
    }
    fn declare_symbols(&mut self) -> Result<(), Error> {
        let names = [
            kEhTopSymbol,
            kEhPayloadSymbol,
            kEhSelectorSymbol,
            kEhDispatchSymbol,
            kEhUncaughtSymbol,
            kEhCatchSymbol,
        ];
        let slots = [
            &mut self.runtime_.eh_top,
            &mut self.runtime_.eh_payload,
            &mut self.runtime_.eh_selector,
            &mut self.runtime_.eh_dispatch,
            &mut self.runtime_.eh_uncaught,
            &mut self.runtime_.eh_catch,
        ];
        let image = &mut self.image_;
        for k in 0..6 {
            *slots[k] = crate::compat::cpp_try!((*image).add_symbol());
            crate::compat::cpp_try!(vector::push(&mut self.runtime_names_, names[k],));
        }
        for (k, division_symbol) in kWideDivisionSymbols.iter().enumerate() {
            self.runtime_.wide_division[k] = crate::compat::cpp_try!((*image).add_symbol());
            crate::compat::cpp_try!(vector::push(&mut self.runtime_names_, *division_symbol,));
        }
        for (k, conversion_symbol) in kFloatConversionSymbols.iter().enumerate() {
            self.runtime_.float_conversion[k] = crate::compat::cpp_try!((*image).add_symbol());
            crate::compat::cpp_try!(vector::push(&mut self.runtime_names_, *conversion_symbol,));
        }
        self.runtime_.unwind_resume = crate::compat::cpp_try!((*image).add_symbol());
        crate::compat::cpp_try!(vector::push(&mut self.runtime_names_, c"_Unwind_Resume",));
        self.personality_ = crate::compat::cpp_try!((*image).add_symbol());
        crate::compat::cpp_try!(vector::push(
            &mut self.runtime_names_,
            c"__gxx_personality_v0",
        ));
        if image.target == Target::MacOS && self.eh_model_ == EhModel::Host {
            self.runtime_.tlv_lookup = crate::compat::cpp_try!((*image).add_symbol());
            crate::compat::cpp_try!(vector::push(
                &mut self.runtime_names_,
                c"__cppgm_tlv_address",
            ));
        }
        Ok(())
    }
    // The source returns a pointer to the thunk; here a copy, with whether it
    // is shared_entry_ (the source compares the pointer with it).
    fn jump_thunk(&mut self, p: &Program, symbol: u32) -> Result<Option<(JumpThunk, bool)>, Error> {
        while self.jump_thunks_indexed_ < p.jump_thunks.len() {
            let thunk = p.jump_thunks[self.jump_thunks_indexed_].symbol;
            if thunk as usize >= self.jump_thunk_index_.len() {
                let size = usize::max(
                    thunk.wrapping_add(1) as usize,
                    self.jump_thunk_index_.len().wrapping_mul(2),
                );
                crate::compat::cpp_try!(vector::resize(&mut self.jump_thunk_index_, size, 0,));
            }
            (&mut self.jump_thunk_index_)[thunk as usize] =
                self.jump_thunks_indexed_.wrapping_add(1) as u32;
            self.jump_thunks_indexed_ += 1;
        }
        if (symbol as usize) < self.jump_thunk_index_.len()
            && (&self.jump_thunk_index_)[symbol as usize] != 0
        {
            Ok(Some((
                p.jump_thunks[(&self.jump_thunk_index_)[symbol as usize].wrapping_sub(1) as usize],
                false,
            )))
        } else if self.share_entries_ {
            self.equivalent_entry(p, symbol)
        } else {
            Ok(None)
        }
    }
    fn equivalent_entry(
        &mut self,
        p: &Program,
        symbol: u32,
    ) -> Result<Option<(JumpThunk, bool)>, Error> {
        if !self.entries_indexed_ {
            for entry in &p.equivalent_entries {
                let source = &p.symbols[entry.symbol as usize];
                let target = &p.symbols[entry.target as usize];
                if source.kind == SymbolKind::FunctionDefinition
                    && target.kind == SymbolKind::FunctionDefinition
                    && source.metadata.facts.binding == target.metadata.facts.binding
                    && source.metadata.section == target.metadata.section
                    && (source.metadata.facts.binding == SBM_STRONG
                        || source.metadata.facts.binding == SBM_WEAK)
                    && ((source.metadata.facts.flags | target.metadata.facts.flags)
                        & SF_REPLACEABLE.0)
                        == 0
                    && (self.image_.target != Target::MacOS
                        || (source.metadata.tls_for == kNoId) == (target.metadata.tls_for == kNoId))
                    && p.same_entry_abi(entry.symbol, entry.target)
                {
                    crate::compat::cpp_try!(
                        self.equivalent_targets_
                            .insert(&entry.symbol, &entry.target)
                    );
                }
            }
            self.entries_indexed_ = true;
            self.share_entries_ = self.equivalent_targets_.size() != 0;
        }
        let Some(&mut target) = self.equivalent_targets_.find_mut(&symbol) else {
            return Ok(None);
        };
        let entry = self.shared_entry_.write(JumpThunk {
            symbol,
            target,
            this_index: 0,
            adjustment: 0,
            vcall_offset: 0,
        });
        Ok(Some((*entry, true)))
    }
    fn check_i386_function(&self, p: &Program, symbol: u32) -> Result<(), Error> {
        let program = p;
        let symbol = &program.symbols[symbol as usize];
        let function = &program.functions[symbol.detail as usize];
        let signature = &program.signatures[function.signature as usize];
        let scalar = |ty: Type| {
            ty.is_void() || ty.is_pointer() || (ty.is_integer() && integer_bits(ty.kind()) <= 32)
        };
        if !scalar(signature.result) && signature.result.kind() != TypeKind::I64 {
            return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                c"unsupported i386 return type"
            ))
            .into());
        }
        let body = function.body.get().unwrap();
        for &block in &body.layout {
            let mut id = body.blocks[block as usize].first;
            while id != kNoId {
                let inst = &body.instructions[id as usize];
                let ty = inst.r#type;
                let pair = ty.kind() == TypeKind::I64
                    && matches!(
                        inst.op,
                        Opcode::Call
                            | Opcode::Return
                            | Opcode::Load
                            | Opcode::Store
                            | Opcode::Copy
                            | Opcode::VaArg
                    );
                if !scalar(ty) && !pair && !ty.is_object() && inst.op != Opcode::Index {
                    let mut message = crate::compat::cpp_try!(ByteString::from_bytes(
                        b"unsupported i386 operation type: "
                    ));
                    crate::compat::cpp_try!(
                        message.append(spelling_TypeKind(ty.kind()).to_bytes())
                    );
                    crate::compat::cpp_try!(message.append(b" in "));
                    crate::compat::cpp_try!(
                        message.append(program.spelling_cstr(symbol.name).to_bytes())
                    );
                    crate::compat::cpp_try!(message.append(b" at opcode "));
                    let mut digits = [0; 20];
                    crate::compat::cpp_try!(message.append(host_metrics::decimal_long(
                        i64::from(inst.op.0),
                        &mut digits
                    )));
                    return Err(crate::compat::cpp_try!(BackendError::from_string(
                        message.as_bytes()
                    ))
                    .into());
                }
                if inst.op == Opcode::Throw
                    || inst.op == Opcode::Resume
                    || (inst.op >= Opcode::EhTry && inst.op <= Opcode::EhEnd)
                {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"i386 C exception handling is not implemented"
                    ))
                    .into());
                }
                id = inst.next;
            }
        }
        Ok(())
    }

    fn function(&mut self, program: &mut Program, symbol: u32) -> Result<(), Error> {
        if target_model_h::is_i386(self.image_.target) {
            crate::compat::cpp_try!(legalize_i386_word_pairs(program, symbol));
            crate::compat::cpp_try!(self.check_i386_function(program, symbol));
        }
        if self.library_copies_ {
            crate::compat::cpp_try!(call_library_for_long_copies(
                program,
                symbol,
                kLibraryCopyBytes,
                kLoopCopyBytes,
            ));
        }
        let p: &Program = program;
        let extra_preserved = if self.image_.target == Target::MacOS
            && self.eh_model_ == EhModel::Host
            && p.symbols[symbol as usize].metadata.tls_for != kNoId
        {
            kCallerSavedGprs & !((1u32 << RAX) | (1u32 << RDI))
        } else {
            0
        };
        let thunk = if extra_preserved == 0 {
            crate::compat::cpp_try!(self.jump_thunk(p, symbol))
        } else {
            None
        };
        if let Some((thunk, shared)) = thunk {
            return self.emit_thunk(symbol, thunk, shared);
        }
        let is_i386 = target_model_h::is_i386(self.image_.target);
        let comdat = self.comdat_definition(p, symbol);
        let explicit_section = p.symbols[symbol as usize].metadata.section;
        self.emitter_.set_split_cold_for_fn(
            self.cold_sections_
                && !is_i386
                && !self.kernel_model_
                && !self.function_sections_
                && !self.assembly_text_
                && !comdat
                && explicit_section == 0,
        );
        if !self.stats_.clocks && !self.stats_.census {
            crate::compat::cpp_try!(self.selector_.as_mut().unwrap().select(
                p,
                symbol,
                &mut self.mir_,
                extra_preserved,
            ));
            {
                let mut view = Emitting::begin(
                    &mut self.emitter_,
                    &self.mir_,
                    &mut self.image_,
                    &self.runtime_,
                    &mut self.stats_.emit,
                );
                crate::compat::cpp_try!(view.emit(&self.mir_));
            }
        } else {
            let before = *self.selector_.as_ref().unwrap().stats();
            let mut phase = host_metrics::steady_now();
            crate::compat::cpp_try!(self.selector_.as_mut().unwrap().select(
                p,
                symbol,
                &mut self.mir_,
                extra_preserved,
            ));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.select_ms += milliseconds_since(phase);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats_.select_ms.add_value(milliseconds_since(phase));
            }
            if self.stats_.census {
                #[cfg(not(feature = "telemetry-off"))]
                crate::compat::cpp_try!(super::function_census_cpp::append_function_census(
                    p,
                    &self.mir_,
                    &before,
                    self.selector_.as_ref().unwrap().stats(),
                    &mut self.stats_.census_lines,
                ));
                #[cfg(feature = "telemetry-off")]
                crate::compat::cpp_try!(
                    super::function_census_cpp::append_function_census_disabled(
                        p,
                        &self.mir_,
                        &before,
                        self.selector_.as_ref().unwrap().stats(),
                        &mut self.stats_.census_lines,
                    )
                );
            }
            phase = host_metrics::steady_now();
            {
                let mut view = Emitting::begin(
                    &mut self.emitter_,
                    &self.mir_,
                    &mut self.image_,
                    &self.runtime_,
                    &mut self.stats_.emit,
                );
                crate::compat::cpp_try!(view.emit(&self.mir_));
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.encode_ms += milliseconds_since(phase);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats_.encode_ms.add_value(milliseconds_since(phase));
            }
        }
        // Pack a straight-line leaf into one 32-byte instruction window.
        // The object writer places each range independently, so use its
        // exact encoded length without a second encoding pass.
        if self.mir_.align_loops
            && self.mir_.word_bytes == 8
            && self.mir_.blocks.len() == 1
            && self.mir_.omit_frame_pointer
            && !self.emitter_.calls_out_
            && self.mir_.assembly.is_null()
        {
            let bytes = self.image_.text_.len() as u64 - self.image_.symbol(symbol).offset;
            if (17..=32).contains(&bytes) {
                self.image_.align_code(symbol, 32, 1);
            }
        }
        let strings = self.emitter_.assembly_strings();
        if !strings.is_empty() {
            crate::compat::cpp_try!(vector::insert_copy(&mut self.assembly_strings_, strings));
        }
        for site in self.emitter_.inline_modules() {
            let module = site.module.clone();
            let mut exit_offsets = Vec::new();
            crate::compat::cpp_try!(vector::assign_copy(&mut exit_offsets, &site.exit_offsets));
            crate::compat::cpp_try!(vector::push(
                &mut self.inline_modules_,
                InlineFunctionModule {
                    site: InlineModuleLocation {
                        module,
                        offset: site.offset,
                        exit_offsets
                    },
                    function: self.ranges_.len(),
                },
            ));
        }
        let hot_range = self.ranges_.len() as u32;
        let cold_frag = self.emitter_.cold_fragment_bounds();
        let hot_end = match cold_frag {
            Some((_, cold_start, _)) => cold_start,
            None => self.image_.text_.len() as u64,
        };
        crate::compat::cpp_try!(vector::push(
            &mut self.ranges_,
            CodeRange {
                symbol,
                start: self.image_.symbol(symbol).offset,
                end: hot_end,
                section: 0,
                base: 0,
                dropped: false,
                cold_fragment: false,
                cold_partner: kNoId,
            },
        ));
        let mut cold_info = None;
        if let Some((cold_sym, cold_start, cold_end)) = cold_frag {
            let cold_range = self.ranges_.len() as u32;
            self.ranges_[hot_range as usize].cold_partner = cold_range;
            crate::compat::cpp_try!(vector::push(
                &mut self.ranges_,
                CodeRange {
                    symbol: cold_sym,
                    start: cold_start,
                    end: cold_end,
                    section: 0,
                    base: 0,
                    dropped: false,
                    cold_fragment: true,
                    cold_partner: kNoId,
                },
            ));
            cold_info = Some((cold_range, cold_start, cold_end));
        }
        let hot_local_sym = self.emitter_.hot_local_symbol();
        if hot_local_sym != kNoId {
            crate::compat::cpp_try!(vector::push(
                &mut self.code_labels_,
                (hot_local_sym, symbol)
            ));
        }
        for label in &self.mir_.code_labels {
            crate::compat::cpp_try!(vector::push(&mut self.code_labels_, (label.symbol, symbol),));
        }
        if !target_model_h::is_i386(self.image_.target) && !self.emitter_.locations().is_empty() {
            if self.debug_.is_null() {
                self.debug_
                    .reset(Some(crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<
                        _,
                        BadAlloc,
                    >(
                        DwarfLines::default()
                    )))));
            }
            let f = &p.functions[p.symbols[symbol as usize].detail as usize];
            let range = &self.ranges_[hot_range as usize];
            crate::compat::cpp_try!(self.debug_.get_mut().unwrap().append(
                symbol,
                range.end.wrapping_sub(range.start) as u32,
                f.location,
                self.emitter_.locations(),
                &self.mir_,
                self.emitter_.frame_base(),
            ));
        }
        if symbol as usize >= self.emitted_.len() {
            let size = usize::max(
                symbol.wrapping_add(1) as usize,
                self.emitted_.len().wrapping_mul(2),
            );
            crate::compat::cpp_try!(vector::resize(&mut self.emitted_, size, 0));
        }
        self.emitted_[symbol as usize] = 1;
        if self.eh_model_ == EhModel::Host {
            crate::compat::cpp_try!(self.record_unwind(hot_range, true, None,));
            if let Some((cold_range, cold_start, cold_end)) = cold_info
                && cold_end > cold_start
            {
                let cold_unwind = self.emitter_.take_cold_unwind();
                let res = self.record_unwind(cold_range, false, Some(&cold_unwind));
                self.emitter_.restore_cold_unwind(cold_unwind);
                crate::compat::cpp_try!(res);
            }
        }
        Ok(())
    }
    fn emit_thunk(&mut self, symbol: u32, thunk: JumpThunk, shared: bool) -> Result<(), Error> {
        if shared {
            crate::compat::cpp_try!(vector::push(
                &mut self.shared_aliases_,
                EquivalentEntry {
                    symbol,
                    target: thunk.target,
                },
            ));
        } else {
            crate::compat::cpp_try!(emit_jump_thunk(
                &mut self.image_,
                symbol,
                thunk.target,
                if thunk.this_index == 0 { RDI } else { RSI },
                thunk.adjustment,
                thunk.vcall_offset,
            ));
            crate::compat::cpp_try!(vector::push(
                &mut self.ranges_,
                CodeRange {
                    symbol,
                    start: self.image_.symbol(symbol).offset,
                    end: self.image_.text_.len() as u64,
                    section: 0,
                    base: 0,
                    dropped: false,
                    cold_fragment: false,
                    cold_partner: kNoId,
                },
            ));
            if self.eh_model_ == EhModel::Host {
                let last_range = self.ranges_.len().wrapping_sub(1) as u32;
                crate::compat::cpp_try!(self.record_unwind(last_range, false, None,));
            }
        }
        if symbol as usize >= self.emitted_.len() {
            let size = usize::max(
                symbol.wrapping_add(1) as usize,
                self.emitted_.len().wrapping_mul(2),
            );
            crate::compat::cpp_try!(vector::resize(&mut self.emitted_, size, 0,));
        }
        self.emitted_[symbol as usize] = 1;

        Ok(())
    }
    fn record_unwind(
        &mut self,
        range: u32,
        encoded: bool,
        generated: Option<&UnwindFacts>,
    ) -> Result<(), Error> {
        if !self.unwind_tables_ {
            return Ok(());
        }
        let defaults = UnwindEntry::default();
        let mut entry = UnwindEntry { range, ..defaults };
        let r = (&self.ranges_)[range as usize];
        entry.code_bytes = r.end.wrapping_sub(r.start) as u32;
        entry.cfi_first = self.cfi_pool_.len() as u32;
        entry.lsda_first = self.lsda_pool_.len() as u32;
        entry.types_first = self.type_fields_.len() as u32;
        if encoded {
            let facts = self.emitter_.unwind();
            entry.code_bytes = facts.size;
            let before = self.lsda_pool_.len();
            let lsda = crate::compat::cpp_try!(encode_lsda(
                &facts.calls,
                &facts.pads,
                &self.mir_.eh.tables,
                &mut self.lsda_pool_,
                &mut self.type_fields_,
                &mut self.lsda_scratch_,
            ));
            crate::compat::cpp_try!(encode_frame_instructions(facts, lsda, &mut self.cfi_pool_,));
            entry.lsda_count = self.lsda_pool_.len().wrapping_sub(before) as u32;
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.landings = self
                    .stats_
                    .landings
                    .wrapping_add(self.mir_.eh.landings.len() as u64);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats_
                    .landings
                    .add_value(self.mir_.eh.landings.len() as u64);
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.lsdas = self.stats_.lsdas.wrapping_add(lsda as u64);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats_.lsdas.add_value(lsda as u64);
            }
        } else if let Some(facts) = generated {
            crate::compat::cpp_try!(encode_frame_instructions(facts, false, &mut self.cfi_pool_,));
        }
        entry.cfi_count = (self.cfi_pool_.len() as u32).wrapping_sub(entry.cfi_first);
        entry.types_count = (self.type_fields_.len() as u32).wrapping_sub(entry.types_first);
        crate::compat::cpp_try!(vector::push(&mut self.unwind_, entry));
        Ok(())
    }
    fn emit_remaining(&mut self, program: &mut Program) -> Result<(), Error> {
        let mut i = 0;
        while i < program.order.len() {
            let s = program.order[i];
            let symbol = &program.symbols[s as usize];
            if symbol.kind != SymbolKind::FunctionDefinition
                || ((s as usize) < self.emitted_.len() && self.emitted_[s as usize] != 0)
            {
                i += 1;
                continue;
            }
            let detail = symbol.detail;
            crate::compat::cpp_try!(self.function(program, s));
            program.functions[detail as usize].body.reset(None);
            i += 1;
        }
        self.stats_.select = *self.selector_.as_ref().unwrap().stats();
        let p: &Program = program;
        let mut s = 0u32;
        while (s as usize) < p.symbols.len() {
            let symbol = &p.symbols[s as usize];
            if !find_assembly_function(p, s).is_null() {
                s = s.wrapping_add(1);
                continue;
            }
            if symbol.kind == SymbolKind::FunctionDeclaration
                && (symbol.metadata.facts.role == SR_CPU_QUERY
                    || symbol.metadata.facts.role == SR_XSTATE_QUERY)
            {
                if self.image_.symbol(s).section != Section::Undefined {
                    s = s.wrapping_add(1);
                    continue;
                }
                let mut facts = UnwindFacts::default();
                if symbol.metadata.facts.role == SR_CPU_QUERY {
                    crate::compat::cpp_try!(emit_cpu_query(&mut self.image_, s, &mut facts));
                } else {
                    crate::compat::cpp_try!(emit_xstate_query(&mut self.image_, s, &mut facts));
                }
                crate::compat::cpp_try!(vector::push(
                    &mut self.ranges_,
                    CodeRange {
                        symbol: s,
                        start: self.image_.symbol(s).offset,
                        end: self.image_.text_.len() as u64,
                        section: 0,
                        base: 0,
                        dropped: false,
                        cold_fragment: false,
                        cold_partner: kNoId,
                    },
                ));
                if self.eh_model_ == EhModel::Host {
                    let last_range = self.ranges_.len().wrapping_sub(1) as u32;
                    crate::compat::cpp_try!(self.record_unwind(last_range, false, Some(&facts),));
                }
                s = s.wrapping_add(1);
                continue;
            }
            if symbol.kind != SymbolKind::FunctionDeclaration
                || symbol.metadata.tls_for == kNoId
                || self.image_.symbol(s).section != Section::Undefined
            {
                s = s.wrapping_add(1);
                continue;
            }
            let mut facts = UnwindFacts::default();
            let darwin = self.image_.target == Target::MacOS && self.eh_model_ == EhModel::Host;
            crate::compat::cpp_try!(emit_tls_wrapper(
                &mut self.image_,
                s,
                symbol.metadata.tls_for,
                if darwin { Some(&mut facts) } else { None },
            ));
            crate::compat::cpp_try!(vector::push(
                &mut self.ranges_,
                CodeRange {
                    symbol: s,
                    start: self.image_.symbol(s).offset,
                    end: self.image_.text_.len() as u64,
                    section: 0,
                    base: 0,
                    dropped: false,
                    cold_fragment: false,
                    cold_partner: kNoId,
                },
            ));
            if self.eh_model_ == EhModel::Host {
                let last_range = self.ranges_.len().wrapping_sub(1) as u32;
                crate::compat::cpp_try!(self.record_unwind(
                    last_range,
                    false,
                    if darwin { Some(&facts) } else { None },
                ));
            }
            s = s.wrapping_add(1);
        }
        Ok(())
    }
    fn local_function(&self, p: &Program, image_symbol: u32) -> bool {
        let s = &p.symbols[image_symbol as usize];
        if (s.metadata.facts.role != SR_NONE
            && s.metadata.facts.role != SR_CPU_QUERY
            && s.metadata.facts.role != SR_XSTATE_QUERY)
            || (s.metadata.facts.flags & SF_OBJECT_ROOT.0) != 0
        {
            return false;
        }
        s.metadata.facts.binding == SBM_INTERNAL
            || (s.kind == SymbolKind::FunctionDeclaration
                && find_assembly_function(p, image_symbol).is_null())
    }
    fn prune_functions(&mut self, p: &Program) -> Result<(), Error> {
        self.program_symbols_ = p.symbols.len() as u32;
        let program_symbols = self.program_symbols_;
        let slot_of = |image_symbol: u32| -> usize {
            if image_symbol < Image::kLocalSymbols {
                image_symbol as usize
            } else {
                program_symbols.wrapping_add(image_symbol.wrapping_sub(Image::kLocalSymbols))
                    as usize
            }
        };
        let image = &self.image_;
        let fixups = (*image).code_fixups();
        let mut range_of = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut range_of,
            program_symbols.wrapping_add((*image).local_count()) as usize,
            kNoId,
        ));
        let mut first_fixup = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut first_fixup,
            self.ranges_.len() + 1,
            0u32,
        ));
        let mut f = 0;
        let mut r = 0u32;
        while (r as usize) < self.ranges_.len() {
            let range = &mut (&mut self.ranges_)[r as usize];
            range_of[slot_of(range.symbol)] = r;
            while f < fixups.len() && (fixups[f].offset as u64) < range.start {
                f += 1;
            }
            first_fixup[r as usize] = f as u32;
            range.dropped = true;
            r = r.wrapping_add(1);
        }
        first_fixup[self.ranges_.len()] = fixups.len() as u32;
        for &(label, owner) in &self.code_labels_ {
            range_of[slot_of(label)] = range_of[slot_of(owner)];
        }
        let mut work = Vec::new();
        // The ranges are a parameter, not a capture, so the scans below can
        // read them between reaches.
        let reach = |ranges: &mut Vec<CodeRange>,
                     image_symbol: u32,
                     work: &mut Vec<u32>|
         -> Result<(), BadAlloc> {
            let idx = slot_of(image_symbol);
            if idx >= range_of.len() || range_of[idx] == kNoId {
                return Ok(());
            }
            let r = range_of[idx];
            let partner = {
                let range = &mut ranges[r as usize];
                if !range.dropped {
                    return Ok(());
                }
                range.dropped = false;
                range.cold_partner
            };
            crate::compat::cpp_try!(vector::push(work, r));
            if partner != kNoId && ranges[partner as usize].dropped {
                ranges[partner as usize].dropped = false;
                crate::compat::cpp_try!(vector::push(work, partner));
            }
            Ok(())
        };
        let assembly = p.assembly.get();
        let opaque_assembly = assembly
            .is_some_and(|module| !module.globals.is_empty() || !module.functions.is_empty());
        for r in 0..self.ranges_.len() {
            let range = (&self.ranges_)[r];
            if range.symbol >= Image::kLocalSymbols {
                continue;
            }
            if !self.local_function(p, range.symbol)
                || (opaque_assembly && p.literal_assembly_root(range.symbol))
            {
                crate::compat::cpp_try!(reach(&mut self.ranges_, range.symbol, &mut work));
            }
        }
        if let Some(assembly) = assembly {
            let mut reach_symbols = |operands: &[Value]| -> Result<(), BadAlloc> {
                for operand in operands {
                    if operand.kind == ValueKind::Symbol {
                        reach(&mut self.ranges_, operand.index, &mut work)?;
                    }
                }
                Ok(())
            };
            for global in &assembly.globals {
                crate::compat::cpp_try!(reach_symbols(&global.arguments));
            }
            for function in &assembly.functions {
                let body = function.body.get().expect("live assembly function body");
                crate::compat::cpp_try!(reach_symbols(&body.operands));
            }
            for module in &self.inline_modules_ {
                for &input in &module.site.module.as_deref().unwrap().inputs[1..] {
                    crate::compat::cpp_try!(reach(&mut self.ranges_, input, &mut work));
                }
            }
        }
        let mut i = 0;
        while i < p.order.len() {
            let symbol = &p.symbols[p.order[i] as usize];
            if symbol.kind != SymbolKind::GlobalDefinition {
                i += 1;
                continue;
            }
            let global = &p.globals[symbol.detail as usize];
            if global.init == GlobalInit::Address {
                crate::compat::cpp_try!(reach(&mut self.ranges_, global.address, &mut work));
            } else if global.init == GlobalInit::Data {
                for k in 0..global.item_count {
                    let item = &p.data_items[global.first_item.wrapping_add(k) as usize];
                    if item.has_address() {
                        crate::compat::cpp_try!(reach(&mut self.ranges_, item.address, &mut work));
                    }
                }
            }
            i += 1;
        }
        let mut local_target = false;
        for alias in &p.aliases {
            local_target = local_target || {
                let r = range_of[alias.target as usize];
                r != kNoId && (&self.ranges_)[r as usize].dropped
            };
        }
        if local_target {
            let mut declared = Vec::new();
            crate::compat::cpp_try!(vector::resize(
                &mut declared,
                p.names().size() as usize,
                0u8
            ));
            for (s, symbol) in p.symbols.iter().enumerate() {
                if symbol.kind == SymbolKind::FunctionDeclaration {
                    declared[self.object_name(p, s as u32) as usize] = 1;
                }
            }
            for alias in &p.aliases {
                if declared[alias.object as usize] != 0 {
                    crate::compat::cpp_try!(reach(&mut self.ranges_, alias.target, &mut work));
                }
            }
        }
        while let Some(r) = work.pop() {
            let mut k = first_fixup[r as usize];
            while k < first_fixup[r.wrapping_add(1) as usize]
                && (fixups[k as usize].offset as u64) < (&self.ranges_)[r as usize].end
            {
                crate::compat::cpp_try!(reach(
                    &mut self.ranges_,
                    fixups[k as usize].target,
                    &mut work
                ));
                k = k.wrapping_add(1);
            }
        }
        for range in &self.ranges_ {
            if !range.dropped {
                continue;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.pruned_functions = self.stats_.pruned_functions.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats_.pruned_functions.add_value(1);
            }
            if (range.symbol as usize) < p.symbols.len() {
                crate::compat::cpp_try!(vector::resize(&mut self.pruned_, p.symbols.len(), 0,));
                (&mut self.pruned_)[range.symbol as usize] = 1;
            }
        }
        Ok(())
    }
    fn place_text(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        self.program_symbols_ = p.symbols.len() as u32;
        crate::compat::cpp_try!(vector::assign(
            &mut self.placement_,
            self.program_symbols_
                .wrapping_add(self.image_.local_count()) as usize,
            Placement::default(),
        ));
        let mut text_string = 0;
        for r in 0..self.ranges_.len() {
            if (&self.ranges_)[r].dropped {
                continue;
            }
            let symbol = (&self.ranges_)[r].symbol;
            let comdat = (symbol as usize) < p.symbols.len() && self.comdat_definition(p, symbol);
            let program = p;
            let explicit_section = if (symbol as usize) < program.symbols.len() {
                program.symbols[symbol as usize].metadata.section
            } else {
                0
            };
            let section = if explicit_section != 0 {
                let mut spelling = 0;
                if comdat {
                    let name = program.spelling_cstr(explicit_section);
                    crate::compat::cpp_try!(Self::own_section(
                        &mut self.grouped_,
                        out,
                        name,
                        symbol,
                        SectionKind::Text,
                        &mut spelling,
                    ))
                } else {
                    crate::compat::cpp_try!(Self::named_section(
                        &mut self.named_sections_,
                        program,
                        out,
                        explicit_section,
                        SectionKind::Text
                    ))
                }
            } else {
                let cold = (&self.ranges_)[r].cold_fragment
                    || (self.cold_sections_
                        && (symbol as usize) < program.symbols.len()
                        && (program.symbols[symbol as usize].metadata.facts.flags & SF_COLD.0)
                            != 0);
                let name = if cold { c".text.unlikely" } else { c".text" };
                let spelling = if cold {
                    &mut self.unlikely_name_
                } else {
                    &mut self.section_names_[SectionKind::Text as usize]
                };
                if comdat {
                    crate::compat::cpp_try!(Self::own_section(
                        &mut self.grouped_,
                        out,
                        name,
                        symbol,
                        SectionKind::Text,
                        spelling,
                    ))
                } else if self.function_sections_ {
                    crate::compat::cpp_try!(Self::separate_section(
                        out,
                        name,
                        SectionKind::Text,
                        spelling
                    ))
                } else if cold {
                    crate::compat::cpp_try!(self.shared_unlikely_section(out))
                } else {
                    crate::compat::cpp_try!(self.shared_section(out, c".text", SectionKind::Text))
                }
            };
            (&mut self.ranges_)[r].section = section;
            let section = &mut (&mut out.sections)[section as usize];
            let image = &self.image_;
            let image_symbol = image.symbol(symbol);
            let align = image_symbol.code_align;
            section.align = section
                .align
                .max(align.max(image_symbol.code_window) as u64);
            let range = &mut (&mut self.ranges_)[r];
            range.base = align_up(section.bytes.len() as u64, align as u64);
            if image_symbol.code_window > align {
                range.base = range.base.wrapping_add(
                    range.start.wrapping_sub(range.base) & u64::from(image_symbol.code_window - 1),
                );
            }
            crate::compat::cpp_try!(vector::resize(
                &mut section.bytes,
                range.base as usize,
                0xcc,
            ));
            crate::compat::cpp_try!(vector::insert_copy(
                &mut section.bytes,
                &image.text_[range.start as usize..range.end as usize],
            ));
            section.size = section.bytes.len() as u64;
            // The range's remaining uses read it; a copy leaves the
            // compiler free for the slot lookup below.
            let range = *range;
            let strings = &self.assembly_strings_;
            while text_string < strings.len() && u64::from(strings[text_string].offset) < range.end
            {
                let span = strings[text_string];
                text_string += 1;
                if u64::from(span.offset) >= range.start {
                    crate::compat::cpp_try!(vector::push(
                        &mut out.assembly_strings,
                        object::AssemblyString {
                            section: range.section,
                            offset: range
                                .base
                                .wrapping_add(u64::from(span.offset))
                                .wrapping_sub(range.start),
                            size: span.size,
                        },
                    ));
                }
            }
            let slot = self.slot(range.symbol);
            (&mut self.placement_)[slot as usize] = Placement {
                section: range.section,
                offset: range.base,
                size: range.end.wrapping_sub(range.start),
            };
        }
        for alias in &self.shared_aliases_ {
            let slot = self.slot(alias.symbol);
            let target = self.slot(alias.target);
            (&mut self.placement_)[slot as usize] = (&self.placement_)[target as usize];
        }
        let image = &self.image_;
        for &(label, owner_symbol) in &self.code_labels_ {
            let owner = (&self.placement_)[self.slot(owner_symbol) as usize];
            // The assigned value is evaluated before the place, and the
            // slot lookup only reads, so it may come first.
            let slot = self.slot(label);
            (&mut self.placement_)[slot as usize] = Placement {
                section: owner.section,
                offset: owner
                    .offset
                    .wrapping_add((*image).symbol(label).offset)
                    .wrapping_sub((*image).symbol(owner_symbol).offset),
                size: 0,
            };
        }
        Ok(())
    }
    fn place_constants(&mut self, out: &mut ObjectFile) -> Result<(), Error> {
        let image = &self.image_;
        if image.rodata_.is_empty() {
            return Ok(());
        }
        let rodata =
            crate::compat::cpp_try!(self.shared_section(out, c".rodata", SectionKind::Rodata,));
        let section = &mut (&mut out.sections)[rodata as usize];
        let base = align_up(section.size, 16);
        self.rodata_constants_section_ = rodata;
        self.rodata_constants_base_ = base;
        crate::compat::cpp_try!(vector::resize(&mut section.bytes, base as usize, 0));
        crate::compat::cpp_try!(vector::insert_copy(&mut section.bytes, &image.rodata_,));
        section.size = section.bytes.len() as u64;
        section.align = section.align.max(16);
        for k in 0..(*image).local_count() {
            let s = Image::kLocalSymbols.wrapping_add(k);
            if (*image).symbol(s).section == Section::Rodata {
                let slot = self.slot(s);
                (&mut self.placement_)[slot as usize] = Placement {
                    section: rodata,
                    offset: base.wrapping_add((*image).symbol(s).offset),
                    size: 0,
                };
            }
        }
        Ok(())
    }
    fn place_inline_modules(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        if self.inline_modules_.is_empty() {
            return Ok(());
        }
        // Indexes, as the source's inner loop: object_symbol takes the
        // compiler, so no borrow of a module spans it.
        for m in 0..self.inline_modules_.len() {
            if !(&self.ranges_)[self.inline_modules_[m].function].dropped {
                let mut id = 1;
                while id
                    < self.inline_modules_[m]
                        .site
                        .module
                        .as_deref()
                        .unwrap()
                        .inputs
                        .len()
                {
                    let input = self.inline_modules_[m]
                        .site
                        .module
                        .as_deref()
                        .unwrap()
                        .inputs[id];
                    self.object_symbol(p, out, input)?;
                    id += 1;
                }
            }
        }
        let modules = &self.inline_modules_;
        let result = (|| -> Result<(), EnvironmentError> {
            let mut placement = InlineModulePlacement::new(&mut *out)?;
            for module in modules {
                let site = &module.site;
                let range = &(&self.ranges_)[module.function];
                if !range.dropped {
                    placement.append(
                        site.module.as_deref().unwrap(),
                        range.section,
                        range
                            .base
                            .wrapping_add(u64::from(site.offset))
                            .wrapping_sub(range.start),
                        self.object_symbol_.get_mut(),
                        &site.exit_offsets,
                    )?;
                }
            }
            Ok(())
        })();
        match result {
            Ok(()) => Ok(()),
            Err(EnvironmentError::Native(error)) => Err(error),
            Err(EnvironmentError::Module(module)) => match module.into_kind() {
                ModuleErrorKind::Native(error) => Err(error),
                ModuleErrorKind::Allocation(error) => Err(error.into()),
                ModuleErrorKind::String(error) => Err(error.into()),
                ModuleErrorKind::Assembly(error) => Err(assembly_diagnostic(
                    b"assembly line ",
                    error.line,
                    error.message.as_bytes(),
                )),
            },
        }
    }

    fn place_globals(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        let mut addresses = Vec::new();
        let pointer_relocation =
            object::x86_absolute_relocation(p.pointer_type().pointer_bytes(), false);
        let mut i = 0;
        while i < p.order.len() {
            let s = p.order[i];
            let symbol = &p.symbols[s as usize];
            if symbol.kind != SymbolKind::GlobalDefinition {
                i += 1;
                continue;
            }
            let global = &p.globals[symbol.detail as usize];
            let readonly = symbol.metadata.facts.storage == GSM_READONLY;
            let metadata = symbol.metadata.facts.storage == GSM_METADATA
                || symbol.metadata.facts.storage == GSM_METADATA_STRINGS;
            let relro =
                readonly && self.eh_model_ == EhModel::Host && global_has_addresses(p, global);
            let mut kind = if readonly && !relro {
                SectionKind::Rodata
            } else if !relro && crate::compat::cpp_try!(global_is_zero(p, global)) {
                SectionKind::Bss
            } else {
                SectionKind::Data
            };
            if self.eh_model_ == EhModel::Host && symbol.metadata.facts.storage == GSM_THREAD_LOCAL
            {
                kind = if kind == SectionKind::Bss {
                    SectionKind::TlsBss
                } else {
                    SectionKind::TlsData
                };
            }
            if metadata {
                if symbol.metadata.section == 0 {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"metadata storage requires a named section",
                    ))
                    .into());
                }
                kind = if symbol.metadata.facts.storage == GSM_METADATA_STRINGS {
                    SectionKind::MetadataStrings
                } else {
                    SectionKind::Metadata
                };
            }
            let shared_names = [
                c"", c".text", c".rodata", c".data", c".bss", c"", c"", c".tdata", c".tbss", c"",
                c"",
            ];
            let k = kind as usize;
            let name = if relro {
                c".data.rel.ro"
            } else {
                shared_names[k]
            };
            let index;
            if symbol.metadata.section != 0 {
                index = crate::compat::cpp_try!(Self::named_section(
                    &mut self.named_sections_,
                    p,
                    out,
                    symbol.metadata.section,
                    if metadata {
                        kind
                    } else if readonly && !relro {
                        SectionKind::Rodata
                    } else {
                        SectionKind::Data
                    },
                ));
                kind = (&out.sections)[index as usize].kind;
            } else {
                let comdat = self.comdat_definition(p, s);
                index = if comdat || self.data_sections_ {
                    let spelling = if relro {
                        &mut self.relro_name_
                    } else {
                        &mut self.section_names_[k]
                    };
                    if comdat {
                        Self::own_section(&mut self.grouped_, out, name, s, kind, spelling)?
                    } else {
                        Self::separate_section(out, name, kind, spelling)?
                    }
                } else if relro {
                    self.shared_relro_section(out)?
                } else {
                    self.shared_section(out, name, kind)?
                };
            }
            let section = &mut (&mut out.sections)[index as usize];
            let mut align = 1;
            let mut size = global_size(p, global, &mut align);
            if metadata
                && !global.typed
                && global.init == GlobalInit::Data
                && global.item_count == 0
            {
                size = 0;
                align = 1;
            }
            if align as u64 > section.align {
                section.align = align as u64;
            }
            let offset = align_up(section.size, align as u64);
            section.size = offset.wrapping_add(size);
            let slot = self.slot(s);
            (&mut self.placement_)[slot as usize] = Placement {
                section: index,
                offset,
                size,
            };
            if kind == SectionKind::Bss || kind == SectionKind::TlsBss {
                i += 1;
                continue;
            }
            crate::compat::cpp_try!(vector::resize(&mut section.bytes, section.size as usize, 0,));
            addresses.clear();
            crate::compat::cpp_try!(write_global(
                p,
                global,
                &mut section.bytes,
                offset,
                &mut addresses,
            ));
            for address in &addresses {
                crate::compat::cpp_try!(vector::push(
                    &mut self.pending_,
                    PendingRelocation {
                        section: index,
                        offset: offset.wrapping_add(address.offset),
                        r#type: pointer_relocation,
                        target: address.target,
                        addend: address.addend,
                    },
                ));
            }
            i += 1;
        }
        Ok(())
    }
    fn place_startup(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        let mut s = 0u32;
        while (s as usize) < p.symbols.len() {
            let symbol = &p.symbols[s as usize];
            if symbol.kind != SymbolKind::FunctionDefinition
                && find_assembly_function(p, s).is_null()
            {
                s = s.wrapping_add(1);
                continue;
            }
            let role = symbol.metadata.facts.role;
            if role != SR_INIT && role != SR_FINI {
                s = s.wrapping_add(1);
                continue;
            }
            let init = role == SR_INIT;
            let index = crate::compat::cpp_try!((*out).add_section_name(
                if init { c".init_array" } else { c".fini_array" },
                if init {
                    SectionKind::InitArray
                } else {
                    SectionKind::FiniArray
                },
                8,
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut (&mut out.sections)[index as usize].bytes,
                8,
                0,
            ));
            (&mut out.sections)[index as usize].size = 8;
            crate::compat::cpp_try!(vector::push(
                &mut self.pending_,
                PendingRelocation {
                    section: index,
                    offset: 0,
                    r#type: object::R_X86_64_64,
                    target: s,
                    addend: 0,
                },
            ));
            s = s.wrapping_add(1);
        }
        Ok(())
    }
    fn cell(&mut self, image_symbol: u32) -> Result<u32, Error> {
        if let Some(&mut known) = self.cell_index_.find_mut(&image_symbol) {
            return Ok(known);
        }
        let index = self.cells_.len() as u32;
        crate::compat::cpp_try!(vector::push(
            &mut self.cells_,
            Cell {
                target: image_symbol,
                symbol: 0,
                section: 0,
                shared: false,
            },
        ));
        crate::compat::cpp_try!(self.cell_index_.insert(&image_symbol, &index));
        Ok(index)
    }
    fn place_unwind(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        if self.eh_model_ != EhModel::Host || self.unwind_.is_empty() {
            return Ok(());
        }
        let mut lsda_section = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut lsda_section, self.unwind_.len(), 0u32,));
        let mut lsda_offset = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut lsda_offset, self.unwind_.len(), 0u64,));
        let mut shared_lsda = 0;
        let mut lsda_names = [0; 2];
        let (mut any_lsda, mut plain) = (false, false);
        for entry in &self.unwind_ {
            if !(&self.ranges_)[entry.range as usize].dropped {
                if entry.lsda_count != 0 {
                    any_lsda = true;
                } else {
                    plain = true;
                }
            }
        }
        let personality_cell = if any_lsda {
            crate::compat::cpp_try!(self.cell(self.personality_))
        } else {
            kNoCell
        };
        for u in 0..self.unwind_.len() {
            let entry = (&self.unwind_)[u];
            if entry.lsda_count == 0 || (&self.ranges_)[entry.range as usize].dropped {
                continue;
            }
            let range = (&self.ranges_)[entry.range as usize];
            let comdat =
                range.symbol < self.program_symbols_ && self.comdat_definition(p, range.symbol);
            // GNU ld -r rejects ordered and ordinary sections of the same
            // name. Keep the ordered tables separate from those produced
            // by other compilers and from our own unsplit or grouped tables.
            let ordered = !comdat && self.function_sections_ && !self.assembly_text_;
            let name = &mut lsda_names[usize::from(ordered)];
            if *name == 0 {
                *name = crate::compat::cpp_try!(out.add_string(if ordered {
                    b".gcc_except_table.urc.ordered"
                } else {
                    b".gcc_except_table"
                }));
            }
            // A live FDE retains the whole input section containing its LSDA.
            // Let section GC discard each dead function's table with its code.
            let index = if !ordered && !comdat && shared_lsda != 0 {
                shared_lsda
            } else {
                let index = crate::compat::cpp_try!(out.add_section(*name, SectionKind::Rodata, 4));
                if comdat {
                    crate::compat::cpp_try!(vector::push(
                        &mut self.group_members_,
                        (range.symbol, index),
                    ));
                } else if ordered {
                    // LLD conservatively marks non-code FDE targets live.
                    // Associate each ungrouped LSDA with the owning text.
                    out.sections[index as usize].link_order = range.section;
                } else {
                    shared_lsda = index;
                }
                index
            };
            let section = &mut (&mut out.sections)[index as usize];
            let offset = align_up(section.bytes.len() as u64, 4);
            crate::compat::cpp_try!(vector::resize(&mut section.bytes, offset as usize, 0,));
            crate::compat::cpp_try!(vector::insert_copy(
                &mut section.bytes,
                &(&self.lsda_pool_)[entry.lsda_first as usize
                    ..entry.lsda_first.wrapping_add(entry.lsda_count) as usize],
            ));
            section.size = section.bytes.len() as u64;
            lsda_section[u] = index;
            lsda_offset[u] = offset;
            for t in 0..entry.types_count {
                let field = (&self.type_fields_)[entry.types_first.wrapping_add(t) as usize];
                let cell = crate::compat::cpp_try!(self.cell(field.r#type));
                crate::compat::cpp_try!(vector::push(
                    &mut self.unwind_relocations_,
                    UnwindRelocation {
                        section: index,
                        offset: offset.wrapping_add(field.offset as u64),
                        cell,
                        target_section: 0,
                        addend: 0,
                    },
                ));
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.unwind_bytes = self
                    .stats_
                    .unwind_bytes
                    .wrapping_add(entry.lsda_count as u64);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats_.unwind_bytes.add_value(entry.lsda_count as u64);
            }
        }
        let frame =
            crate::compat::cpp_try!((*out).add_section_name(c".eh_frame", SectionKind::Rodata, 8,));
        let bytes = &mut (&mut out.sections)[frame as usize].bytes;
        let (mut plain_cie, mut personality_cie) = (0, 0);
        if plain {
            plain_cie = bytes.len() as u32;
            crate::compat::cpp_try!(encode_cie(false, bytes));
        }
        if any_lsda {
            personality_cie = bytes.len() as u32;
            let field = crate::compat::cpp_try!(encode_cie(true, bytes));
            crate::compat::cpp_try!(vector::push(
                &mut self.unwind_relocations_,
                UnwindRelocation {
                    section: frame,
                    offset: field as u64,
                    cell: personality_cell,
                    target_section: 0,
                    addend: 0,
                },
            ));
        }
        for u in 0..self.unwind_.len() {
            let entry = (&self.unwind_)[u];
            let range = (&self.ranges_)[entry.range as usize];
            if range.dropped {
                continue;
            }
            let lsda = entry.lsda_count != 0;
            let (mut pc_field, mut lsda_field) = (0, 0);
            crate::compat::cpp_try!(encode_fde(
                if lsda { personality_cie } else { plain_cie },
                entry.code_bytes,
                lsda,
                (
                    &(&self.cfi_pool_)[entry.cfi_first as usize..],
                    entry.cfi_count as usize
                ),
                bytes,
                &mut pc_field,
                &mut lsda_field,
            ));
            crate::compat::cpp_try!(vector::push(
                &mut self.unwind_relocations_,
                UnwindRelocation {
                    section: frame,
                    offset: pc_field as u64,
                    cell: kNoCell,
                    target_section: range.section,
                    addend: range.base as i64,
                },
            ));
            if lsda {
                crate::compat::cpp_try!(vector::push(
                    &mut self.unwind_relocations_,
                    UnwindRelocation {
                        section: frame,
                        offset: lsda_field as u64,
                        cell: kNoCell,
                        target_section: lsda_section[u],
                        addend: lsda_offset[u] as i64,
                    },
                ));
            }
        }
        let size = bytes.len() as u64;
        (&mut out.sections)[frame as usize].size = size;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats_.unwind_bytes = self.stats_.unwind_bytes.wrapping_add(size);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.stats_.unwind_bytes.add_value(size);
        }
        drop(std::mem::take(&mut self.cfi_pool_));
        drop(std::mem::take(&mut self.lsda_pool_));
        drop(std::mem::take(&mut self.type_fields_));
        Ok(())
    }
    fn section_symbol(&self, out: &mut ObjectFile, section: u32) -> Result<u32, Error> {
        if section as usize >= self.section_symbols_.len() {
            crate::compat::cpp_try!(self.section_symbols_.resize(out.sections.len(), 0,));
        }
        if self.section_symbols_.at(section as usize) == 0 {
            let defaults = object::Symbol::default();
            let symbol = object::Symbol {
                r#type: SymbolType::Section,
                section,
                ..defaults
            };
            self.section_symbols_.set_at(
                section as usize,
                crate::compat::cpp_try!((*out).add_symbol(&symbol)),
            );
        }
        Ok(self.section_symbols_.at(section as usize))
    }
    fn add_unwind_relocations(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        for i in 0..self.cells_.len() {
            if self.image_.target == Target::MacOS {
                continue;
            }
            let cell_target = (&self.cells_)[i].target;
            let target = crate::compat::cpp_try!(self.object_symbol(p, out, cell_target));
            let shared = (&out.symbols)[target as usize].binding != Binding::Local;
            (&mut self.cells_)[i].shared = shared;
            let mut symbol = object::Symbol::default();
            let spelling_ = self.spelling_.get_mut();
            crate::compat::cpp_try!(spelling_.assign(b"DW.ref."));
            crate::compat::cpp_try!(spelling_.append(out.symbol_name_cstr(target).to_bytes()));
            symbol.name = crate::compat::cpp_try!((*out).add_string_string(spelling_));
            symbol.r#type = SymbolType::Object;
            let section = if shared {
                symbol.binding = Binding::Weak;
                symbol.visibility = object::Visibility::Hidden;
                crate::compat::cpp_try!(spelling_.insert_prefix(b".data."));
                crate::compat::cpp_try!((*out).add_section_name(
                    CStr::from_bytes_until_nul(spelling_.as_bytes_with_nul()).unwrap(),
                    SectionKind::Data,
                    8,
                ))
            } else {
                crate::compat::cpp_try!(self.shared_section(out, c".data", SectionKind::Data,))
            };
            (&mut self.cells_)[i].section = section;
            let section = &mut (&mut out.sections)[section as usize];
            if section.align < 8 {
                section.align = 8;
            }
            symbol.section = (&self.cells_)[i].section;
            symbol.value = align_up(section.size, 8);
            symbol.size = 8;
            section.size = symbol.value.wrapping_add(8);
            crate::compat::cpp_try!(vector::resize(&mut section.bytes, section.size as usize, 0,));
            crate::compat::cpp_try!(vector::push(
                &mut section.relocations,
                object::Relocation {
                    offset: symbol.value,
                    r#type: object::R_X86_64_64,
                    symbol: target,
                    addend: 0,
                },
            ));
            (&mut self.cells_)[i].symbol = crate::compat::cpp_try!((*out).add_symbol(&symbol));
        }
        for i in 0..self.unwind_relocations_.len() {
            let r = (&self.unwind_relocations_)[i];
            let mut relocation = object::Relocation {
                offset: r.offset,
                r#type: object::R_X86_64_PC32,
                symbol: if r.cell != kNoCell {
                    (&self.cells_)[r.cell as usize].symbol
                } else {
                    crate::compat::cpp_try!(self.section_symbol(out, r.target_section,))
                },
                addend: r.addend,
            };
            if self.image_.target == Target::MacOS && r.cell != kNoCell {
                relocation.r#type = object::R_X86_64_GOTPCREL;
                let cell_target = (&self.cells_)[r.cell as usize].target;
                relocation.symbol =
                    crate::compat::cpp_try!(self.object_symbol(p, out, cell_target));
            }
            crate::compat::cpp_try!(vector::push(
                &mut (&mut out.sections)[r.section as usize].relocations,
                relocation,
            ));
        }
        Ok(())
    }
    fn nonlocal_function(&self, p: &Program, image_symbol: u32) -> bool {
        image_symbol < Image::kLocalSymbols
            && lowir::is_function_kind((&p.symbols)[image_symbol as usize].kind)
            && ((&self.placement_)[self.slot(image_symbol) as usize].section == 0
                || !self.local_function(p, image_symbol))
            && !(*p).has_local_elf_visibility(image_symbol)
    }
    fn object_symbol(
        &mut self,
        p: &Program,
        out: &mut ObjectFile,
        image_symbol: u32,
    ) -> Result<u32, Error> {
        let index = self.slot(image_symbol) as usize;
        if self.object_symbol_.at(index) != 0 {
            return Ok(self.object_symbol_.at(index));
        }
        let mut symbol = object::Symbol::default();
        let place = (&self.placement_)[index];
        symbol.section = place.section;
        symbol.value = place.offset;
        symbol.size = place.size;
        if image_symbol >= Image::kLocalSymbols {
            if place.section == 0 {
                let name = (&self.runtime_names_)
                    [image_symbol.wrapping_sub(Image::kLocalSymbols) as usize];
                symbol.name = crate::compat::cpp_try!((*out).add_string(name.to_bytes()));
                symbol.binding = Binding::Global;
            } else {
                symbol.r#type = if self.image_.symbol(image_symbol).section == Section::Text {
                    SymbolType::None
                } else {
                    SymbolType::Object
                };
            }
            let added = crate::compat::cpp_try!((*out).add_symbol(&symbol));
            self.object_symbol_.set_at(index, added);
            return Ok(added);
        }
        let s = &p.symbols[image_symbol as usize];
        let defined = place.section != 0;
        let binding = s.metadata.facts.binding;
        symbol.r#type = if lowir::is_function_kind(s.kind) {
            SymbolType::Function
        } else {
            SymbolType::Object
        };
        if self.eh_model_ == EhModel::Host && !defined {
            symbol.r#type = SymbolType::None;
        }
        if self.eh_model_ == EhModel::Host && s.metadata.facts.storage == GSM_THREAD_LOCAL {
            symbol.r#type = SymbolType::Tls;
        }
        symbol.binding = if binding == SBM_WEAK {
            Binding::Weak
        } else {
            Binding::Global
        };
        symbol.visibility = match s.metadata.facts.visibility {
            super::ir_symbol_model_h::SV_DEFAULT => object::Visibility::Default,
            super::ir_symbol_model_h::SV_INTERNAL => object::Visibility::Internal,
            super::ir_symbol_model_h::SV_HIDDEN => object::Visibility::Hidden,
            super::ir_symbol_model_h::SV_PROTECTED => object::Visibility::Protected,
            _ => unreachable!("validated LowIR symbol visibility"),
        };
        let raw = !find_assembly_function(p, image_symbol).is_null();
        if ((defined || raw) && binding == SBM_INTERNAL)
            || (defined && s.kind == SymbolKind::FunctionDeclaration && !raw)
        {
            symbol.binding = Binding::Local;
        }
        let name = self.object_name(p, image_symbol);
        if symbol.binding != Binding::Local && self.by_name_.at(name as usize) != 0 {
            let existing = &mut (&mut out.symbols)[self.by_name_.at(name as usize) as usize];
            if defined && existing.section == object::kUndefinedSection {
                symbol.name = existing.name;
                *existing = symbol;
            }
            self.object_symbol_
                .set_at(index, self.by_name_.at(name as usize));
            return Ok(self.object_symbol_.at(index));
        }
        let spelling = p.spelling_bytes(name);
        if symbol.binding == Binding::Local && s.metadata.object == 0 {
            let spelling_ = self.spelling_.get_mut();
            crate::compat::cpp_try!(spelling_.assign(b"@"));
            crate::compat::cpp_try!(spelling_.append(spelling));
            symbol.name = crate::compat::cpp_try!((*out).add_string_string(spelling_));
        } else {
            symbol.name = crate::compat::cpp_try!((*out).add_string(spelling));
        }
        let added = crate::compat::cpp_try!((*out).add_symbol(&symbol));
        if symbol.binding != Binding::Local {
            self.by_name_.set_at(name as usize, added);
        }
        self.object_symbol_.set_at(index, added);
        Ok(added)
    }
    fn define_alias(
        &mut self,
        p: &Program,
        out: &mut ObjectFile,
        name: u32,
        target: u32,
        declaration: u32,
    ) -> Result<u32, Error> {
        let mut alias = (&out.symbols)[target as usize];
        let existing_index = if declaration != 0 {
            declaration
        } else {
            self.by_name_.at(name as usize)
        };
        if existing_index != 0 {
            let existing = &mut (&mut out.symbols)[existing_index as usize];
            if existing.section == object::kUndefinedSection {
                alias.name = existing.name;
                alias.binding = existing.binding;
                *existing = alias;
            }
            return Ok(existing_index);
        }
        alias.name = crate::compat::cpp_try!((*out).add_string(p.spelling_bytes(name),));
        if alias.binding == Binding::Local {
            return Ok(crate::compat::cpp_try!((*out).add_symbol(&alias)));
        }
        self.by_name_.set_at(
            name as usize,
            crate::compat::cpp_try!((*out).add_symbol(&alias)),
        );
        Ok(self.by_name_.at(name as usize))
    }
    fn add_symbols(&mut self, p: &mut Program, out: &mut ObjectFile) -> Result<(), Error> {
        if self.eh_model_ == EhModel::Host {
            for (k, host_builtin) in kHostBuiltins[..kHostBuiltinCount].iter().enumerate() {
                let names = *host_builtin;
                let name = p.names().find_bytes(names[0].to_bytes());
                if name != 0 {
                    self.host_builtins_[k] = (
                        name,
                        crate::compat::cpp_try!(p.intern_name(names[1].to_bytes())),
                    );
                }
            }
        }
        crate::compat::cpp_try!(vector::assign(
            self.object_symbol_.get_mut(),
            self.placement_.len(),
            0,
        ));
        crate::compat::cpp_try!(vector::assign(
            self.by_name_.get_mut(),
            p.names().size() as usize + 1,
            0,
        ));
        for i in 0..self.ranges_.len() {
            let range = (&self.ranges_)[i];
            if !range.dropped {
                crate::compat::cpp_try!(self.object_symbol(p, out, range.symbol));
            }
        }
        for a in 0..self.shared_aliases_.len() {
            let symbol = self.shared_aliases_[a].symbol;
            crate::compat::cpp_try!(self.object_symbol(p, out, symbol));
        }
        let mut i = 0;
        while i < p.order.len() {
            let s = (&p.order)[i];
            if (&self.placement_)[self.slot(s) as usize].section != 0 {
                crate::compat::cpp_try!(self.object_symbol(p, out, s));
            }
            i += 1;
        }
        self.add_assembly_symbols(p, out)?;
        if p.assembly
            .get()
            .is_none_or(|module| module.functions.is_empty())
        {
            self.add_aliases(p, out)?;
        }
        Ok(())
    }
    fn add_assembly_symbols(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        let Some(module) = p.assembly.get() else {
            return Ok(());
        };
        for function in &module.functions {
            self.object_symbol(p, out, function.symbol)?;
            for &value in &function.body.get().unwrap().operands {
                if value.is(ValueKind::Symbol) {
                    self.object_symbol(p, out, value.index)?;
                }
            }
        }
        for item in &module.globals {
            for &value in &item.arguments {
                if value.is(ValueKind::Symbol) {
                    self.object_symbol(p, out, value.index)?;
                }
            }
        }
        Ok(())
    }
    fn add_aliases(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        let mut declarations = Vec::new();
        if !p.aliases.is_empty() {
            let mut names = Vec::new();
            crate::compat::cpp_try!(vector::resize(&mut names, p.names().size() as usize, 0u8));
            crate::compat::cpp_try!(vector::assign(
                &mut declarations,
                p.names().size() as usize,
                0u32,
            ));
            for alias in &p.aliases {
                names[alias.object as usize] = 1;
            }
            for &id in &p.order {
                let kind = p.symbols[id as usize].kind;
                if (kind == SymbolKind::FunctionDeclaration
                    || kind == SymbolKind::GlobalDeclaration)
                    && names[self.object_name(p, id) as usize] != 0
                {
                    let declaration = crate::compat::cpp_try!(self.object_symbol(p, out, id));
                    if p.symbols[id as usize].metadata.facts.binding == SBM_INTERNAL {
                        (&mut out.symbols)[declaration as usize].binding = Binding::Local;
                    }
                    declarations[self.object_name(p, id) as usize] = declaration;
                }
            }
        }
        for alias in &p.aliases {
            if alias.target as usize >= self.pruned_.len()
                || (&self.pruned_)[alias.target as usize] == 0
            {
                let target = crate::compat::cpp_try!(self.object_symbol(p, out, alias.target));
                crate::compat::cpp_try!(self.define_alias(
                    p,
                    out,
                    alias.object,
                    target,
                    declarations[alias.object as usize],
                ));
            }
        }
        let mut s = 0u32;
        while (s as usize) < p.symbols.len() {
            let symbol = &p.symbols[s as usize];
            if (&self.placement_)[self.slot(s) as usize].section == 0
                && find_assembly_function(p, s).is_null()
            {
                s = s.wrapping_add(1);
                continue;
            }
            if (symbol.metadata.facts.flags & SF_KEEP_ALIAS.0) != 0
                && symbol.metadata.object != 0
                && symbol.metadata.object != symbol.name
            {
                let target = crate::compat::cpp_try!(self.object_symbol(p, out, s));
                crate::compat::cpp_try!(self.define_alias(p, out, symbol.name, target, 0));
            }
            if symbol.metadata.facts.role == SR_ENTRY && {
                let entry = crate::compat::cpp_try!(self.object_symbol(p, out, s));
                out.symbol_name_cstr(entry) != c"main"
            } {
                let index = crate::compat::cpp_try!(self.object_symbol(p, out, s));
                let mut entry = out.symbols[index as usize];
                entry.name = crate::compat::cpp_try!((*out).add_string(b"main"));
                entry.binding = Binding::Global;
                crate::compat::cpp_try!((*out).add_symbol(&entry));
            }
            s = s.wrapping_add(1);
        }
        Ok(())
    }
    fn add_relocations(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        let target = self.image_.target;
        let fixup_count = self.image_.code_fixups().len();
        let mut r = 0;
        for f in 0..fixup_count {
            let fixup = self.image_.code_fixups()[f];
            while r < self.ranges_.len() && (fixup.offset as u64) >= (&self.ranges_)[r].end {
                r += 1;
            }
            if r == self.ranges_.len() || (fixup.offset as u64) < (&self.ranges_)[r].start {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"code reference outside every function",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            let range = (&self.ranges_)[r];
            if range.dropped {
                continue;
            }
            let mut relocation = object::Relocation {
                offset: range
                    .base
                    .wrapping_add((fixup.offset as u64).wrapping_sub(range.start)),
                symbol: crate::compat::cpp_try!(self.object_symbol(p, out, fixup.target,)),
                r#type: 0,
                addend: 0,
            };
            if target_model_h::is_i386(target) {
                relocation.r#type = match fixup.kind {
                    FixupKind::I386Got => object::R_I386_GOT,
                    FixupKind::I386GotPc => object::R_I386_GOTPC,
                    FixupKind::Address | FixupKind::SignedAddress => {
                        if fixup.absolute {
                            object::x86_absolute_relocation(u32::from(fixup.end), false)
                        } else if fixup.branch {
                            object::R_X86_64_PLT32
                        } else {
                            object::R_X86_64_PC32
                        }
                    }
                    _ => {
                        return Err(
                            BackendError::from_cstr(c"unsupported i386 code relocation")?.into(),
                        );
                    }
                };
                relocation.addend = if fixup.absolute {
                    fixup.addend
                } else {
                    fixup.addend.wrapping_sub(i64::from(fixup.end))
                };
            } else if fixup.absolute {
                relocation.r#type = object::x86_absolute_relocation(
                    u32::from(fixup.end),
                    fixup.kind == FixupKind::SignedAddress,
                );
                relocation.addend = fixup.addend;
                let view = &*out;
                let target = &view.symbols[relocation.symbol as usize];
                if self.kernel_model_
                    && relocation.r#type == object::R_X86_64_32S
                    && target.binding == Binding::Local
                    && target.r#type == SymbolType::Object
                    && target.section > 0
                    && (target.section as usize) < view.sections.len()
                    && view.sections[target.section as usize].merge_size == 0
                    && !view.sections[target.section as usize].merge_strings
                {
                    relocation.addend = relocation.addend.wrapping_add(target.value as i64);
                    let section = target.section;
                    relocation.symbol = self.section_symbol(out, section)?;
                }
            } else if fixup.kind == FixupKind::Got {
                relocation.r#type = object::R_X86_64_REX_GOTPCRELX;
                relocation.addend = fixup.addend.wrapping_sub(fixup.end as i64);
                let bytes = &mut (&mut out.sections)[range.section as usize].bytes;
                let at = relocation.offset as usize;
                if fixup.addend == 0
                    && fixup.target < Image::kLocalSymbols
                    && (&self.placement_)[self.slot(fixup.target) as usize].section != 0
                    && !self.nonlocal_function(p, fixup.target)
                    && super::operands_cpp::host_symbol_access(
                        p,
                        fixup.target,
                        self.position_independent_,
                        self.kernel_model_,
                    ) == SymbolAccess::Direct
                    && at >= 3
                    && (bytes[at - 3] & 0xf8) == 0x48
                    && bytes[at - 2] == 0x8b
                    && (bytes[at - 1] & 0xc7) == 0x05
                {
                    bytes[at - 2] = 0x8d;
                    relocation.r#type = object::R_X86_64_PC32;
                }
            } else if fixup.kind == FixupKind::Tlv {
                relocation.r#type = object::R_MACHO_TLV;
                relocation.addend = fixup.addend.wrapping_sub(fixup.end as i64);
            } else if fixup.kind == FixupKind::TpOff {
                relocation.r#type = object::R_X86_64_TPOFF32;
                relocation.addend = fixup.addend;
            } else if fixup.kind == FixupKind::GotTpOff {
                relocation.r#type = object::R_X86_64_GOTTPOFF;
                relocation.addend = fixup.addend.wrapping_sub(fixup.end as i64);
            } else {
                relocation.r#type = if fixup.branch {
                    object::R_X86_64_PLT32
                } else {
                    object::R_X86_64_PC32
                };
                relocation.addend = fixup.addend.wrapping_sub(fixup.end as i64);
                if !fixup.branch
                    && self.eh_model_ == EhModel::Host
                    && !self.kernel_model_
                    && self.nonlocal_function(p, fixup.target)
                {
                    let bytes = &mut (&mut out.sections)[range.section as usize].bytes;
                    let at = relocation.offset as usize;
                    if at < 3
                        || (bytes[at - 3] & 0xf8) != 0x48
                        || bytes[at - 2] != 0x8d
                        || (bytes[at - 1] & 0xc7) != 0x05
                        || fixup.addend != 0
                    {
                        return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                            c"a non-local function's address outside a lea",
                            InternalError::kNoLocation,
                        ))
                        .into());
                    }
                    bytes[at - 2] = 0x8b;
                    relocation.r#type = object::R_X86_64_REX_GOTPCRELX;
                }
            }
            crate::compat::cpp_try!(vector::push(
                &mut (&mut out.sections)[range.section as usize].relocations,
                relocation,
            ));
        }
        for i in 0..self.pending_.len() {
            let pending = (&self.pending_)[i];
            let relocation = object::Relocation {
                offset: pending.offset,
                r#type: pending.r#type,
                symbol: crate::compat::cpp_try!(self.object_symbol(p, out, pending.target,)),
                addend: pending.addend,
            };
            crate::compat::cpp_try!(vector::push(
                &mut (&mut out.sections)[pending.section as usize].relocations,
                relocation,
            ));
        }
        let rodata_fixup_count = self.image_.rodata_pc32_fixups().len();
        for f in 0..rodata_fixup_count {
            let fixup = self.image_.rodata_pc32_fixups()[f];
            if (fixup.owner as usize) < self.pruned_.len()
                && self.pruned_[fixup.owner as usize] != 0
            {
                continue;
            }
            let relocation = object::Relocation {
                offset: self
                    .rodata_constants_base_
                    .wrapping_add(fixup.rodata_offset),
                r#type: object::R_X86_64_PC32,
                symbol: crate::compat::cpp_try!(self.object_symbol(p, out, fixup.target)),
                addend: fixup.addend,
            };
            crate::compat::cpp_try!(vector::push(
                &mut (&mut out.sections)[self.rodata_constants_section_ as usize].relocations,
                relocation,
            ));
        }
        Ok(())
    }
    fn add_groups(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        let section_count = out.sections.len();
        let mut exports = Vec::<Vec<u32>>::new();
        crate::compat::cpp_try!(vector::resize_default(&mut exports, section_count));
        let mut grouped = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut grouped, section_count, 0u8));
        for &symbol in &self.grouped_ {
            let section = (&self.placement_)[self.slot(symbol) as usize].section;
            grouped[section as usize] = 1;
        }
        for (k, symbol) in out.symbols.iter().enumerate() {
            if (symbol.section as usize) < grouped.len()
                && grouped[symbol.section as usize] != 0
                && symbol.binding != Binding::Local
            {
                crate::compat::cpp_try!(vector::push(
                    &mut exports[symbol.section as usize],
                    k as u32,
                ));
            }
        }
        for i in 0..self.grouped_.len() {
            let symbol = (&self.grouped_)[i];
            let mut group = object::Group {
                signature: crate::compat::cpp_try!(self.object_symbol(p, out, symbol)),
                sections: Vec::new(),
            };
            let section = (&self.placement_)[self.slot(symbol) as usize].section;
            let names = &mut exports[section as usize];
            if self.image_.target == Target::Linux && names.len() > 1 {
                crate::compat::sort::sort(names, |a, b| {
                    out.symbol_name_cstr(a) < out.symbol_name_cstr(b)
                });
                let mut key =
                    crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_comdat_exports."));
                for &name in names.iter() {
                    let text = out.symbol_name_cstr(name).to_bytes();
                    let length = crate::compat::cpp_try!(crate::compat::decimal::unsigned(
                        text.len() as u64,
                    ));
                    crate::compat::cpp_try!(key.append(length.as_bytes()));
                    crate::compat::cpp_try!(key.push_back(b':'));
                    crate::compat::cpp_try!(key.append(text));
                }
                let mut signature = (&out.symbols)[group.signature as usize];
                signature.name = crate::compat::cpp_try!((*out).add_string_string(&key));
                signature.size = 0;
                signature.binding = Binding::Local;
                signature.r#type = SymbolType::None;
                group.signature = crate::compat::cpp_try!((*out).add_symbol(&signature));
            }
            crate::compat::cpp_try!(vector::push(&mut group.sections, section));
            (&mut out.sections)[section as usize].group = out.groups.len() as u32;
            crate::compat::cpp_try!(vector::push(&mut out.groups, group));
        }
        let mut g = 0;
        for member in &self.group_members_ {
            while g < self.grouped_.len() && (&self.grouped_)[g] != member.0 {
                g += 1;
            }
            if g == self.grouped_.len() {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"an LSDA of a function without its group",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            crate::compat::cpp_try!(vector::push(&mut (&mut out.groups)[g].sections, member.1,));
            (&mut out.sections)[member.1 as usize].group = g as u32;
        }
        for c in &self.cells_ {
            if c.shared {
                let mut group = object::Group {
                    signature: c.symbol,
                    sections: Vec::new(),
                };
                crate::compat::cpp_try!(vector::push(&mut group.sections, c.section));
                (&mut out.sections)[c.section as usize].group = out.groups.len() as u32;
                crate::compat::cpp_try!(vector::push(&mut out.groups, group,));
            }
        }
        Ok(())
    }
    fn place_debug(&mut self, p: &Program, out: &mut ObjectFile) -> Result<(), Error> {
        if self.debug_.is_null() {
            return Ok(());
        }
        let mut symbols = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut symbols, p.symbols.len(), kNoId,));
        for i in 0..self.ranges_.len() {
            let range = (&self.ranges_)[i];
            if !range.dropped && (range.symbol as usize) < symbols.len() {
                symbols[range.symbol as usize] =
                    crate::compat::cpp_try!(self.object_symbol(p, out, range.symbol));
            }
        }
        let lines = self.debug_.get().unwrap();
        crate::compat::cpp_try!(lines.write(out, p, &symbols));
        Ok(())
    }
    fn finish(&mut self, program: &mut Program, out: &mut ObjectFile) -> Result<(), Error> {
        out.architecture = target_model_h::describe(self.image_.target).architecture;
        out.assembly_text = self.assembly_text_;
        crate::compat::cpp_try!(self.emit_remaining(program));
        crate::compat::cpp_try!(self.prune_functions(program));
        if self.image_.target == Target::MacOS && self.eh_model_ == EhModel::Host {
            let mut needed = false;
            for fixup in self.image_.code_fixups() {
                needed = needed || fixup.kind == FixupKind::Tlv;
            }
            if needed {
                let mut facts = UnwindFacts::default();
                crate::compat::cpp_try!(emit_tlv_lookup(
                    &mut self.image_,
                    self.runtime_.tlv_lookup,
                    &mut facts,
                ));
                crate::compat::cpp_try!(vector::push(
                    &mut self.ranges_,
                    CodeRange {
                        symbol: self.runtime_.tlv_lookup,
                        start: self.image_.symbol(self.runtime_.tlv_lookup).offset,
                        end: self.image_.text_.len() as u64,
                        section: 0,
                        base: 0,
                        dropped: false,
                        cold_fragment: false,
                        cold_partner: kNoId,
                    },
                ));
                let last_range = self.ranges_.len().wrapping_sub(1) as u32;
                crate::compat::cpp_try!(self.record_unwind(last_range, false, Some(&facts),));
            }
        }
        crate::compat::cpp_try!(self.place_text(program, out));
        crate::compat::cpp_try!(self.place_globals(program, out));
        crate::compat::cpp_try!(self.place_constants(out));
        crate::compat::cpp_try!(self.place_startup(program, out));
        crate::compat::cpp_try!(self.place_unwind(program, out));
        crate::compat::cpp_try!(self.add_symbols(program, out));
        crate::compat::cpp_try!(self.add_relocations(program, out));
        crate::compat::cpp_try!(self.add_unwind_relocations(program, out));
        crate::compat::cpp_try!(self.add_groups(program, out));
        crate::compat::cpp_try!(self.place_debug(program, out));
        let program: &Program = program;
        if let Some(module) = program.assembly.get() {
            if !module.globals.is_empty() || !module.functions.is_empty() {
                let environment = self
                    .selector_
                    .as_mut()
                    .unwrap()
                    .assembly_environment(program)?;
                emit_assembly_items(
                    out,
                    program,
                    self.image_.target,
                    self.object_symbol_.get_mut(),
                    environment,
                    self.code16gcc_,
                )?;
            }
            if !module.functions.is_empty() {
                self.add_aliases(program, out)?;
            }
        }
        crate::compat::cpp_try!(self.place_inline_modules(program, out));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats_.sections = out.sections.len().wrapping_sub(1) as u64;
            self.stats_.symbols = out.symbols.len().wrapping_sub(1) as u64;
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.stats_
                .sections
                .assign(out.sections.len().wrapping_sub(1) as u64);
            self.stats_
                .symbols
                .assign(out.symbols.len().wrapping_sub(1) as u64);
        }
        for section in &out.sections {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.relocations = self
                    .stats_
                    .relocations
                    .wrapping_add(section.relocations.len() as u64);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats_
                    .relocations
                    .add_value(section.relocations.len() as u64);
            }
        }
        Ok(())
    }
}
impl Drop for ObjectCompiler<'_> {
    fn drop(&mut self) {
        // C++ implicit destruction visits resource fields in reverse order.
        drop(std::mem::take(&mut self.named_sections_));
        drop(std::mem::take(&mut self.group_members_));
        drop(std::mem::take(self.section_symbols_.get_mut()));
        drop(std::mem::take(&mut self.unwind_relocations_));
        drop(std::mem::replace(&mut self.cell_index_, FlatMap::new()));
        drop(std::mem::take(&mut self.cells_));
        drop(std::mem::replace(
            self.spelling_.get_mut(),
            ByteString::new(),
        ));
        drop(std::mem::take(&mut self.lsda_scratch_));
        drop(std::mem::take(&mut self.type_fields_));
        drop(std::mem::take(&mut self.lsda_pool_));
        drop(std::mem::take(&mut self.cfi_pool_));
        drop(std::mem::take(&mut self.unwind_));
        drop(std::mem::take(&mut self.grouped_));
        drop(std::mem::take(&mut self.pending_));
        drop(std::mem::take(&mut self.ranges_));
        drop(std::mem::take(self.by_name_.get_mut()));
        drop(std::mem::take(self.object_symbol_.get_mut()));
        drop(std::mem::take(&mut self.placement_));
        drop(std::mem::take(&mut self.runtime_names_));
        drop(std::mem::take(&mut self.code_labels_));
        drop(std::mem::take(&mut self.pruned_));
        drop(std::mem::take(&mut self.shared_aliases_));
        drop(std::mem::replace(
            &mut self.equivalent_targets_,
            FlatMap::new(),
        ));
        drop(std::mem::take(&mut self.jump_thunk_index_));
        drop(std::mem::take(&mut self.emitted_));
        drop(std::mem::take(&mut self.inline_modules_));
        drop(std::mem::take(&mut self.assembly_strings_));
        drop(std::mem::take(&mut self.mir_));
        drop(std::mem::take(&mut self.emitter_));
        drop(self.selector_.take());
        drop(std::mem::take(&mut self.image_));
        self.debug_.reset(None);
    }
}
impl<'a> ObjectBuilder<'a> {
    pub fn new(
        stats: &'a mut ObjectStats,
        eh_model: EhModel,
        (optimization_level, position_independent): (i32, bool),
        target: Target,
        red_zone: bool,
        function_sections: bool,
        code_options: X86CodeOptions,
    ) -> Result<Self, Error> {
        let compiler = crate::compat::cpp_try!(Owned::try_new_with(|| {
            ObjectCompiler::new(
                stats,
                eh_model,
                (optimization_level, position_independent),
                target,
                red_zone,
                function_sections,
                code_options,
            )
        }));
        Ok(Self {
            compiler_: compiler,
        })
    }
    pub(super) fn append_definition(
        &mut self,
        program: &mut Program,
        function: u32,
    ) -> Result<(), Error> {
        self.compiler_.get_mut().function(program, function)
    }
    pub fn finish(&mut self, program: &mut Program, out: &mut ObjectFile) -> Result<(), Error> {
        self.compiler_.get_mut().finish(program, out)
    }
}
fn literal_offset(body: &FunctionBody, v: Value, out: &mut i64) -> bool {
    if !v.is(ValueKind::Integer) {
        return false;
    }
    *out = body.literals[v.index as usize].low as i64;
    true
}
fn defined(body: &FunctionBody, v: Value) -> Option<&Instruction> {
    if !v.is(ValueKind::Temp)
        || v.index as usize >= body.temps.len()
        || body.temps[v.index as usize].def == kNoId
    {
        return None;
    }
    Some(&body.instructions[body.temps[v.index as usize].def as usize])
}
fn thunk_body(program: &Program, symbol: u32, out: &mut JumpThunk) -> bool {
    let body = program.functions[program.symbols[symbol as usize].detail as usize]
        .body
        .get()
        .expect("live thunk function body");
    if body.layout.len() != 1 {
        return false;
    }
    let block = &body.blocks[body.layout[0] as usize];
    let (mut call, mut ret) = (None, None);
    let mut i = block.first;
    while i != kNoId {
        let inst = &body.instructions[i as usize];
        if inst.op == Opcode::Call {
            if call.is_some() {
                return false;
            }
            call = Some(inst);
        } else if inst.op == Opcode::Return {
            ret = Some(inst);
        } else if inst.op != Opcode::Index && inst.op != Opcode::Load {
            return false;
        }
        i = inst.next;
    }
    let (Some(call), Some(ret)) = (call, ret) else {
        return false;
    };
    if !call.ops[0].is(ValueKind::Symbol)
        || call.extra_count != body.parameter_count
        || !(ret.ops[0].is(ValueKind::None)
            || (call.result != kNoId && ret.ops[0] == Value::temp(call.result)))
    {
        return false;
    }
    *out = JumpThunk {
        symbol,
        target: call.ops[0].index,
        this_index: kNoId,
        adjustment: 0,
        vcall_offset: 0,
    };
    for k in 0..call.extra_count {
        let argument = body.operands[call.extra_first.wrapping_add(k) as usize];
        if argument == Value::temp(k) {
            continue;
        }
        if out.this_index != kNoId || k > 1 {
            return false;
        }
        out.this_index = k;
        let Some(outer) = defined(body, argument) else {
            return false;
        };
        if outer.op != Opcode::Index {
            return false;
        }
        let mut fixed = Some(outer);
        if !outer.ops[1].is(ValueKind::Integer) {
            let offset = defined(body, outer.ops[1]);
            let row = if let Some(offset) = offset.filter(|i| i.op == Opcode::Load) {
                defined(body, offset.ops[0])
            } else {
                None
            };
            let table = if let Some(row) = row.filter(|i| i.op == Opcode::Index) {
                defined(body, row.ops[0])
            } else {
                None
            };
            fixed = defined(body, outer.ops[0]);
            if table.is_none()
                || table.unwrap().op != Opcode::Load
                || !(table.unwrap().ops[0] == outer.ops[0])
                || !literal_offset(body, row.unwrap().ops[1], &mut out.vcall_offset)
                || out.vcall_offset == 0
            {
                return false;
            }
            if outer.ops[0] == Value::temp(k) {
                continue;
            }
        }
        if fixed.is_none()
            || fixed.unwrap().op != Opcode::Index
            || !(fixed.unwrap().ops[0] == Value::temp(k))
            || !literal_offset(body, fixed.unwrap().ops[1], &mut out.adjustment)
        {
            return false;
        }
    }
    out.this_index != kNoId
}
pub fn recover_jump_thunks(program: &mut Program, eh_model: EhModel) -> Result<(), Error> {
    if !program.jump_thunks.is_empty() {
        return Ok(());
    }
    for i in 0..program.order.len() {
        let symbol = program.order[i];
        let s = &program.symbols[symbol as usize];
        if s.kind != SymbolKind::FunctionDefinition || s.metadata.object == 0 {
            continue;
        }
        let object = program.spelling_cstr(s.metadata.object).to_bytes();
        if !object.starts_with(b"_ZTh") && !object.starts_with(b"_ZTv") {
            continue;
        }
        let signature =
            &program.signatures[program.functions[s.detail as usize].signature as usize];
        if eh_model != EhModel::Host && signature.boundary.arity != CAM_VARIADIC {
            continue;
        }

        // thunk_body publishes all fields before returning true; use a local
        // initialized representation because failure may also assign fields.
        let mut value = JumpThunk {
            symbol: 0,
            target: 0,
            this_index: 0,
            adjustment: 0,
            vcall_offset: 0,
        };
        if thunk_body(program, symbol, &mut value) {
            crate::compat::cpp_try!(vector::push(&mut program.jump_thunks, value));
        }
    }
    Ok(())
}
pub(super) fn compile_support_program(
    completed: super::runtime_library_cpp::CompletedSupportProgram<'_>,
    out: &mut ObjectFile,
    error: &mut ByteString,
    target: Target,
) -> Result<bool, Error> {
    compile_object(
        completed.into_program(),
        out,
        error,
        None,
        (EhModel::Course, 0, false),
        (target, true, false),
        X86CodeOptions::default(),
    )
}

pub fn compile_object(
    program: &mut Program,
    out: &mut ObjectFile,
    error: &mut ByteString,
    stats: Option<&mut ObjectStats>,
    (eh_model, optimization_level, position_independent): (EhModel, i32, bool),
    (target, red_zone, function_sections): (Target, bool, bool),
    code_options: X86CodeOptions,
) -> Result<bool, Error> {
    let architecture = target_model_h::describe(target).architecture;
    use target_model_h::Architecture;
    if (architecture != Architecture::X86_64 && architecture != Architecture::I386)
        || target_model_h::describe(program.target).architecture != architecture
    {
        crate::compat::cpp_try!(
            error.assign(b"x86 object emission requires an x86 target and layout")
        );
        return Ok(false);
    }
    let mut local = ObjectStats::default();
    // Keep the original try scope: builder destruction precedes the catch and
    // local destruction. Only BackendError is caught; all other errors propagate.
    let result = (|| -> Result<(), Error> {
        let mut builder = crate::compat::cpp_try!(ObjectBuilder::new(
            stats.unwrap_or(&mut local),
            eh_model,
            (optimization_level, position_independent),
            target,
            red_zone,
            function_sections,
            code_options,
        ));
        builder.finish(program, out)
    })();
    match result.map_err(Error::into_kind) {
        Ok(()) => Ok(true),
        Err(ErrorKind::Backend(e)) => {
            crate::compat::cpp_try!(error.assign(e.0.what().to_bytes()));
            Ok(false)
        }
        Err(e) => Err(Error::throw(e)),
    }
}

/// Graph admitted by the original native driver boundary. The backend
/// reads it normally; the assembly route alone can borrow it for mutation.
pub(super) struct NativeBackendProgram<'a>(&'a mut Program);

impl NativeBackendProgram<'_> {
    pub(super) fn program(&self) -> &Program {
        self.0
    }

    pub(super) fn compile_opaque_items(
        &mut self,
        out: &mut ObjectFile,
        options: &super::backend_h::BackendOptions<'_>,
        error: &mut ByteString,
        stats: Option<&mut ObjectStats>,
    ) -> Result<bool, Error> {
        compile_object(
            self.0,
            out,
            error,
            stats,
            (EhModel::Course, options.optimization_level, false),
            (options.target, true, false),
            X86CodeOptions::default(),
        )
    }
}

pub fn compile_program(
    program: &mut Program,
    options: &super::backend_h::BackendOptions<'_>,
    error: &mut ByteString,
    stats_line: Option<&mut ByteString>,
) -> Result<bool, Error> {
    super::backend_cpp::compile_validated_program(
        NativeBackendProgram(program),
        options,
        error,
        stats_line,
    )
}

#[cfg(test)]
#[path = "compilation/tests.rs"]
mod tests;
