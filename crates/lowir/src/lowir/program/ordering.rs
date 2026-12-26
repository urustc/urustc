use super::ir_symbol_model_h::{
    CRM_NORETURN, GSM_THREAD_LOCAL, LLM_C, SBM_INTERNAL, SBM_WEAK, SF_COLD, SF_OBJECT_ROOT,
    SV_DEFAULT,
};
use super::lowir_instruction_h::*;
use super::lowir_name_table_h::{NameId, NameTable};
use super::lowir_program_h::*;
use super::lowir_types_h::{ExceptionAbi, IF_SIGNATURE, Opcode, ValueKind, is_terminator};
use super::target_model_h as target_model;
use crate::compat::owned::Owned;
use crate::compat::{BadAlloc, vector};
use std::ffi::CStr;

pub fn order_as_written(program: &mut Program) -> Result<(), BadAlloc> {
    let mut written = Vec::new();
    written
        .try_reserve_exact(program.order.len())
        .map_err(|_| BadAlloc)?;
    for kind in kWrittenSymbolKinds {
        for &id in &program.order {
            if program.symbols[id as usize].kind == kind {
                written.push(id);
            }
        }
    }
    vector::swap(&mut program.order, &mut written);
    Ok(())
}

pub fn number_temps_as_defined(body: &mut FunctionBody) -> Result<(), BadAlloc> {
    let mut map = Vec::new();
    vector::resize(&mut map, body.temps.len(), kNoId)?;
    let mut next = body.parameter_count;
    let mut moved = false;
    for t in 0..body.parameter_count {
        map[t as usize] = t;
    }
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            i = inst.next;
            let result = inst.result;
            if result == kNoId {
                continue;
            }
            moved = moved || result != next;
            map[result as usize] = next;
            next = next.wrapping_add(1);
        }
    }
    if !moved {
        return Ok(());
    }
    for t in &mut map {
        if *t == kNoId {
            *t = next;
            next = next.wrapping_add(1);
        }
    }
    let mut temps = Vec::new();
    vector::resize(
        &mut temps,
        body.temps.len(),
        Temp {
            name: 0,
            r#type: super::lowir_types_h::Type::scalar(super::lowir_types_h::TypeKind::Void),
            def: 0,
            kind: super::lowir_local_kinds_h::TempKind::Plain,
        },
    )?;
    for (t, &destination) in map.iter().enumerate() {
        temps[destination as usize] = body.temps[t];
    }
    vector::swap(&mut body.temps, &mut temps);
    let remap = |v: &mut Value| {
        if v.kind == ValueKind::Temp {
            v.index = map[v.index as usize];
        }
    };
    for inst in &mut body.instructions {
        if inst.result != kNoId {
            inst.result = map[inst.result as usize];
        }
        for v in &mut inst.ops {
            remap(v);
        }
    }
    for v in &mut body.operands {
        remap(v);
    }
    Ok(())
}

impl Program {
    /// Calls `visit` with each symbol that is an operand of module assembly
    /// or of an assembly function. No instruction of a function definition
    /// tells what the text does with it.
    pub fn for_each_assembly_symbol<E>(
        &self,
        mut visit: impl FnMut(SymbolId) -> Result<(), E>,
    ) -> Result<(), E> {
        let Some(assembly) = self.assembly.get() else {
            return Ok(());
        };
        let globals = assembly.globals.iter().map(|global| &global.arguments);
        let functions = assembly.functions.iter().map(|function| {
            let body = function.body.get();
            &body.expect("an assembly function has a body").operands
        });
        for value in globals.chain(functions).flatten() {
            if value.kind == ValueKind::Symbol {
                visit(value.index)?;
            }
        }
        Ok(())
    }

    pub fn literal_assembly_root(&self, symbol: SymbolId) -> bool {
        let metadata = &self.symbols[symbol as usize].metadata;
        let requires_used = self.target == target_model::Target::Linux
            || self.target == target_model::Target::AArch64Linux;
        !requires_used
            || metadata.facts.linkage != LLM_C
            || metadata.facts.binding != SBM_INTERNAL
            || metadata.object != 0
            || (metadata.facts.flags & SF_OBJECT_ROOT.0) != 0
    }

    pub fn has_local_elf_visibility(&self, id: SymbolId) -> bool {
        let symbol = &self.symbols[id as usize];
        if symbol.metadata.facts.visibility == SV_DEFAULT
            || target_model::describe(self.target).object_format != target_model::ObjectFormat::Elf
        {
            return false;
        }
        // An undefined weak reference can be absent and needs the GOT's
        // absolute zero address even with nondefault visibility.
        let weak = symbol.metadata.facts.binding == SBM_WEAK
            || (symbol.kind == SymbolKind::Unresolved && self.forward_binding(id) == SBM_WEAK.0);
        !weak
            || symbol.kind == SymbolKind::GlobalDefinition
            || symbol.kind == SymbolKind::FunctionDefinition
            || (symbol.kind == SymbolKind::Unresolved && self.forward_defined(id))
    }

    pub fn new() -> Result<Self, BadAlloc> {
        let names = crate::compat::cpp_try!(NameTable::new_owned());
        Ok(Self {
            target: target_model::Target::Linux,
            explicit_target: false,
            deferred_constant_probes: false,
            exception_abi: ExceptionAbi::Opaque,
            function_writes: Vec::new(),
            unkept_parameters: Vec::new(),
            function_bindings: Vec::new(),
            read_only_functions: Vec::new(),
            view: None,
            allocation_functions: Vec::new(),
            debug: Default::default(),
            assembly: Default::default(),
            names,
            symbols: Table::new(),
            symbol_by_name: Vec::new(),
            order: Vec::new(),
            globals: Table::new(),
            data_items: Table::new(),
            data_item_offsets: Default::default(),
            functions: Vec::new(),
            signatures: Table::new(),
            parameters: Table::new(),
            aliases: Vec::new(),
            equivalent_entries: Vec::new(),
            forward_boundaries: Vec::new(),
            forward_globals: Vec::new(),
            jump_thunks: Vec::new(),
        })
    }

    pub fn same_entry_abi(&self, first: SymbolId, second: SymbolId) -> bool {
        if first as usize >= self.symbols.len()
            || second as usize >= self.symbols.len()
            || !is_function_kind(self.symbols[first as usize].kind)
            || !is_function_kind(self.symbols[second as usize].kind)
        {
            return false;
        }
        if self.functions[self.symbols[first as usize].detail as usize].signature == kNoId
            || self.functions[self.symbols[second as usize].detail as usize].signature == kNoId
        {
            return false;
        }
        let a = &self.signatures
            [self.functions[self.symbols[first as usize].detail as usize].signature as usize];
        let b = &self.signatures
            [self.functions[self.symbols[second as usize].detail as usize].signature as usize];
        if a.result != b.result
            || a.parameter_count != b.parameter_count
            || a.boundary.arity != b.boundary.arity
            || a.boundary.this_return != b.boundary.this_return
            || a.boundary.result_classes != b.boundary.result_classes
            || a.boundary.result_shape != b.boundary.result_shape
        {
            return false;
        }
        // Empty parameter lists do not demand a parameter record.
        for i in 0..a.parameter_count {
            let ap = &self.parameters[a.first_parameter as usize + i as usize];
            let bp = &self.parameters[b.first_parameter as usize + i as usize];
            if ap.r#type != bp.r#type
                || ap.metadata.pass != bp.metadata.pass
                || ap.metadata.classes != bp.metadata.classes
                || ap.metadata.shape != bp.metadata.shape
            {
                return false;
            }
        }
        true
    }

    pub fn symbol_for(&mut self, name: NameId) -> Result<SymbolId, BadAlloc> {
        if name as usize >= self.symbol_by_name.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.symbol_by_name,
                if self.names.size() > name {
                    self.names.size()
                } else {
                    name.wrapping_add(1)
                } as usize,
                kNoId,
            ));
        }
        if self.symbol_by_name[name as usize] == kNoId && self.waits_for_turn() {
            return Err(BadAlloc);
        }
        let entry = &mut self.symbol_by_name[name as usize];
        if *entry == kNoId {
            *entry = self.symbols.len() as SymbolId;
            let symbol = Symbol {
                name,
                kind: SymbolKind::Unresolved,
                detail: kNoId,
                metadata: SymbolMetadata::default(),
            };
            crate::compat::cpp_try!(self.symbols.add(symbol));
        }
        Ok(*entry)
    }

    pub fn declare_global(
        &mut self,
        id: SymbolId,
        kind: SymbolKind,
        global: &Global,
    ) -> Result<(), BadAlloc> {
        if self.waits_for_turn() {
            return Err(BadAlloc);
        }
        let symbol = &mut self.symbols[id as usize];
        symbol.kind = kind;
        symbol.detail = self.globals.len() as u32;
        crate::compat::cpp_try!(self.globals.add(*global));
        crate::compat::cpp_try!(vector::push(&mut self.order, id));
        Ok(())
    }

    pub fn declare_function(
        &mut self,
        id: SymbolId,
        kind: SymbolKind,
        signature: SignatureId,
    ) -> Result<(), BadAlloc> {
        if self.waits_for_turn() {
            return Err(BadAlloc);
        }
        let symbol = &mut self.symbols[id as usize];
        symbol.kind = kind;
        symbol.detail = self.functions.len() as u32;
        let mut function = Function {
            signature,
            location: DebugLocation {
                file: 0,
                line: 0,
                column: 0,
                scope: 0,
            },
            body: Default::default(),
        };
        if kind == SymbolKind::FunctionDefinition {
            function
                .body
                .reset(Some(crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<
                    _,
                    BadAlloc,
                >(
                    FunctionBody::default()
                ),))));
        }
        if kind == SymbolKind::FunctionDefinition {
            function.body.get_mut().unwrap().pointer_bytes =
                target_model::data_layout(self.target).pointer_bytes;
        }
        crate::compat::cpp_try!(vector::push(&mut self.functions, function));
        crate::compat::cpp_try!(vector::push(&mut self.order, id));
        Ok(())
    }

    /// The borrowed call boundary. None is the source's null result.
    pub fn call_signature(&self, call: &Instruction) -> Option<&Signature> {
        if (call.flags & IF_SIGNATURE.0) != 0 {
            return Some(&self.signatures[call.immediate as SignatureId as usize]);
        }
        if !call.ops[0].is(ValueKind::Symbol) {
            return None;
        }
        let callee = &self.symbols[call.ops[0].index as usize];
        if !is_function_kind(callee.kind) {
            let forward = if callee.kind == SymbolKind::Unresolved {
                self.forward_boundary(call.ops[0].index)
            } else {
                kNoId
            };
            return if forward != kNoId {
                Some(&self.signatures[forward as usize])
            } else {
                None
            };
        }
        let signature = self.functions[callee.detail as usize].signature;
        if signature != kNoId {
            Some(&self.signatures[signature as usize])
        } else {
            None
        }
    }

    /// The borrowed boundary together with its originating signature-table slot.
    #[inline]
    pub fn indexed_call_signature(&self, call: &Instruction) -> Option<(usize, &Signature)> {
        self.call_signature(call).map(|signature| {
            // call_signature chose an element of this table.
            (self.signatures.place_of(signature), signature)
        })
    }

    pub fn set_forward_boundary(
        &mut self,
        symbol: SymbolId,
        signature: SignatureId,
    ) -> Result<(), BadAlloc> {
        if symbol as usize >= self.forward_boundaries.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.forward_boundaries,
                if self.symbols.len() > symbol as usize {
                    self.symbols.len()
                } else {
                    symbol.wrapping_add(1) as usize
                },
                kNoId,
            ));
        }
        self.forward_boundaries[symbol as usize] = signature;
        Ok(())
    }

    pub fn set_forward_global(
        &mut self,
        symbol: SymbolId,
        binding: u8,
        storage: u8,
        defined: bool,
    ) -> Result<(), BadAlloc> {
        if symbol as usize >= self.forward_globals.len() {
            crate::compat::cpp_try!(vector::resize(
                &mut self.forward_globals,
                if self.symbols.len() > symbol as usize {
                    self.symbols.len()
                } else {
                    symbol.wrapping_add(1) as usize
                },
                0,
            ));
        }
        self.forward_globals[symbol as usize] =
            (binding as u32 | if defined { 8 } else { 0 } | ((storage as u32) << 4)) as u8;
        Ok(())
    }

    pub fn forward_binding(&self, symbol: SymbolId) -> u8 {
        if (symbol as usize) < self.forward_globals.len() {
            self.forward_globals[symbol as usize] & 7
        } else {
            0
        }
    }
    pub fn forward_storage(&self, symbol: SymbolId) -> u8 {
        if (symbol as usize) < self.forward_globals.len() {
            self.forward_globals[symbol as usize] >> 4
        } else {
            0
        }
    }
    /// Whether each thread has its own `symbol`: the address is a value of
    /// the running thread, and no constant that data could hold.
    pub fn is_thread_local(&self, symbol: SymbolId) -> bool {
        let known = &self.symbols[symbol as usize];
        let storage = match known.kind {
            SymbolKind::Unresolved => self.forward_storage(symbol),
            _ => known.metadata.facts.storage.0,
        };
        storage == GSM_THREAD_LOCAL.0
    }
    pub fn forward_defined(&self, symbol: SymbolId) -> bool {
        (symbol as usize) < self.forward_globals.len()
            && (self.forward_globals[symbol as usize] & 8) != 0
    }

    #[inline]
    pub fn may_end_block(&self, inst: &Instruction) -> bool {
        if is_terminator(inst.op) {
            return true;
        }
        if inst.op != Opcode::Call {
            return false;
        }
        self.call_signature(inst)
            .is_some_and(|boundary| boundary.boundary.returns == CRM_NORETURN)
    }

    #[inline]
    pub fn cold_call(&self, inst: &Instruction) -> bool {
        inst.op == Opcode::Call
            && inst.ops[0].is(ValueKind::Symbol)
            && (self.symbols[inst.ops[0].index as usize]
                .metadata
                .facts
                .flags
                & SF_COLD.0)
                != 0
    }
    #[inline]
    pub fn rare_call(&self, inst: &Instruction) -> bool {
        inst.op == Opcode::Call && (self.cold_call(inst) || self.may_end_block(inst))
    }
    pub fn nonlocal_function(&self, symbol: SymbolId) -> NonlocalFunction {
        let callee = &self.symbols[symbol as usize];
        if !is_function_kind(callee.kind)
            || callee.metadata.facts.linkage != LLM_C
            || callee.metadata.facts.no_builtin
            || callee.metadata.facts.binding == SBM_INTERNAL
        {
            return NonlocalFunction::None;
        }
        let name = self.spelling_cstr(if callee.metadata.object != 0 {
            callee.metadata.object
        } else {
            callee.name
        });
        for candidate in [c"setjmp", c"_setjmp", c"sigsetjmp", c"__sigsetjmp"] {
            if name == candidate {
                return NonlocalFunction::Setjmp;
            }
        }
        for candidate in [
            c"longjmp",
            c"_longjmp",
            c"siglongjmp",
            c"__longjmp_chk",
            c"__wasm_longjmp",
        ] {
            if name == candidate {
                return NonlocalFunction::Longjmp;
            }
        }
        for candidate in [c"savectx", c"getcontext", c"vfork"] {
            if name == candidate {
                return NonlocalFunction::ReturnsTwice;
            }
        }
        NonlocalFunction::None
    }
    pub fn strlen_function(&self, symbol: SymbolId) -> bool {
        let callee = &self.symbols[symbol as usize];
        if !is_function_kind(callee.kind) {
            return false;
        }
        let spelling = self.spelling_cstr(if callee.metadata.object != 0 {
            callee.metadata.object
        } else {
            callee.name
        });
        (callee.metadata.object != 0 && spelling == c"cppgm_builtin_strlen")
            || (callee.metadata.facts.linkage == LLM_C
                && !callee.metadata.facts.no_builtin
                && spelling == c"strlen")
    }

    pub fn builtin_memcpy(&self, symbol: SymbolId) -> bool {
        let callee = &self.symbols[symbol as usize];
        is_function_kind(callee.kind) && callee.metadata.object != 0 && {
            self.spelling_is(callee.metadata.object, c"cppgm_builtin_memcpy")
        }
    }

    pub fn trap_function(&self, symbol: SymbolId) -> bool {
        let callee = &self.symbols[symbol as usize];
        is_function_kind(callee.kind) && callee.metadata.object != 0 && {
            self.spelling_is(callee.metadata.object, c"cppgm_builtin_trap")
        }
    }

    pub fn memset_function(&self, symbol: SymbolId) -> bool {
        let callee = &self.symbols[symbol as usize];
        if !is_function_kind(callee.kind) {
            return false;
        }
        let spelling = self.spelling_cstr(if callee.metadata.object != 0 {
            callee.metadata.object
        } else {
            callee.name
        });
        (callee.metadata.object != 0 && spelling == c"cppgm_builtin_memset")
            || (callee.metadata.facts.linkage == LLM_C
                && !callee.metadata.facts.no_builtin
                && spelling == c"memset")
    }

    pub fn memcpy_function(&self, symbol: SymbolId) -> bool {
        let callee = &self.symbols[symbol as usize];
        if !is_function_kind(callee.kind)
            && (callee.kind != SymbolKind::Unresolved || self.forward_boundary(symbol) == kNoId)
        {
            return false;
        }
        let spelling = self.spelling_cstr(if callee.metadata.object != 0 {
            callee.metadata.object
        } else {
            callee.name
        });
        (callee.metadata.object != 0 && spelling == c"cppgm_builtin_memcpy")
            || (callee.metadata.facts.linkage == LLM_C
                && !callee.metadata.facts.no_builtin
                && spelling == c"memcpy")
    }

    pub fn memcmp_function(&self, symbol: SymbolId) -> bool {
        let callee = &self.symbols[symbol as usize];
        if !is_function_kind(callee.kind) {
            return false;
        }
        let spelling = self.spelling_cstr(if callee.metadata.object != 0 {
            callee.metadata.object
        } else {
            callee.name
        });
        (callee.metadata.object != 0 && spelling == c"cppgm_builtin_memcmp")
            || (callee.metadata.facts.linkage == LLM_C
                && !callee.metadata.facts.no_builtin
                && spelling == c"memcmp")
    }

    pub fn memmove_function(&self, symbol: SymbolId) -> bool {
        let callee = &self.symbols[symbol as usize];
        if !is_function_kind(callee.kind) {
            return false;
        }
        let spelling = self.spelling_cstr(if callee.metadata.object != 0 {
            callee.metadata.object
        } else {
            callee.name
        });
        (callee.metadata.object != 0 && spelling == c"cppgm_builtin_memmove")
            || (callee.metadata.facts.linkage == LLM_C
                && !callee.metadata.facts.no_builtin
                && spelling == c"memmove")
    }

    pub fn math_function(&self, symbol: SymbolId) -> MathFunction {
        let callee = &self.symbols[symbol as usize];
        if callee.kind != SymbolKind::FunctionDeclaration {
            return MathFunction::None;
        }
        self.declared_math_function(symbol, &callee.metadata)
    }

    pub fn declared_math_function(
        &self,
        symbol: SymbolId,
        metadata: &SymbolMetadata,
    ) -> MathFunction {
        if metadata.facts.linkage != LLM_C || metadata.facts.no_builtin {
            return MathFunction::None;
        }
        static kFunctions: [(&CStr, MathFunction); 13] = [
            (c"fabs", MathFunction::Fabs),
            (c"fabsf", MathFunction::Fabs),
            (c"abs", MathFunction::Abs),
            (c"labs", MathFunction::Abs),
            (c"llabs", MathFunction::Abs),
            (c"pow", MathFunction::Pow),
            (c"powf", MathFunction::Pow),
            (c"sqrt", MathFunction::Sqrt),
            (c"sqrtf", MathFunction::Sqrt),
            (c"sin", MathFunction::Sin),
            (c"sinf", MathFunction::Sin),
            (c"cos", MathFunction::Cos),
            (c"cosf", MathFunction::Cos),
        ];
        let spelling = self.spelling_cstr(if metadata.object != 0 {
            metadata.object
        } else {
            self.symbols[symbol as usize].name
        });
        for f in &kFunctions {
            if spelling == f.0 {
                return f.1;
            }
        }
        MathFunction::None
    }

    pub fn add_signature(&mut self, signature: &Signature) -> Result<SignatureId, BadAlloc> {
        Self::append_signature(&mut self.signatures, signature)
    }

    #[inline]
    pub(super) fn append_signature(
        signatures: &mut Table<Signature>,
        signature: &Signature,
    ) -> Result<SignatureId, BadAlloc> {
        crate::compat::cpp_try!(signatures.add(*signature));
        Ok((signatures.len() - 1) as SignatureId)
    }
}

pub fn object_alias_targets(
    program: &Program,
    canonical: &[SymbolId],
    targets: &mut Vec<SymbolId>,
) -> Result<SymbolId, BadAlloc> {
    vector::assign(targets, program.symbols.len(), kNoId)?;
    if program.aliases.is_empty() {
        return Ok(kNoId);
    }
    let mut names = Vec::new();
    vector::resize(&mut names, program.names.size() as usize, kNoId)?;
    for alias in &program.aliases {
        names[alias.object as usize] = if canonical.is_empty() {
            alias.target
        } else {
            canonical[alias.target as usize]
        };
    }
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if !is_global_kind(symbol.kind) && !is_function_kind(symbol.kind) {
            continue;
        }
        let target = names[if symbol.metadata.object != 0 {
            symbol.metadata.object
        } else {
            symbol.name
        } as usize];
        if target == kNoId {
            continue;
        }
        if symbol.kind == SymbolKind::FunctionDefinition
            || symbol.kind == SymbolKind::GlobalDefinition
        {
            return Ok(id);
        }
        targets[id as usize] = target;
    }
    let mut state = Vec::new();
    vector::resize(&mut state, program.symbols.len(), 0u8)?;
    let mut path = Vec::new();
    for &id in &program.order {
        if targets[id as usize] == kNoId || state[id as usize] == 2 {
            continue;
        }
        let mut target = id;
        path.clear();
        while targets[target as usize] != kNoId && state[target as usize] == 0 {
            state[target as usize] = 1;
            vector::push(&mut path, target)?;
            target = targets[target as usize];
        }
        if state[target as usize] == 1 {
            return Ok(id);
        }
        if state[target as usize] == 2 {
            target = targets[target as usize];
        }
        let kind = program.symbols[target as usize].kind;
        if kind != SymbolKind::FunctionDefinition && kind != SymbolKind::GlobalDefinition {
            return Ok(id);
        }
        for &source in &path {
            if is_function_kind(program.symbols[source as usize].kind) != is_function_kind(kind) {
                return Ok(source);
            }
            targets[source as usize] = target;
            state[source as usize] = 2;
        }
    }
    Ok(kNoId)
}

impl Drop for Program {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.jump_thunks));
        drop(std::mem::take(&mut self.forward_globals));
        drop(std::mem::take(&mut self.forward_boundaries));
        drop(std::mem::take(&mut self.equivalent_entries));
        drop(std::mem::take(&mut self.function_bindings));
        drop(std::mem::take(&mut self.aliases));
        drop(std::mem::take(&mut self.parameters));
        drop(std::mem::take(&mut self.signatures));
        drop(std::mem::take(&mut self.functions));
        drop(std::mem::take(&mut self.data_item_offsets));
        drop(std::mem::take(&mut self.data_items));
        drop(std::mem::take(&mut self.globals));
        drop(std::mem::take(&mut self.order));
        drop(std::mem::take(&mut self.symbol_by_name));
        drop(std::mem::take(&mut self.symbols));
    }
}
