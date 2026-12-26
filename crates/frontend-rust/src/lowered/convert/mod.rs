//! The lowered [`Program`] stated in the shared LowIR model of
//! `urc-lowir`, with no text between.
//!
//! The records are the ones the LowIR reader makes of the text
//! [`crate::lowered::text`] writes, stated in that text's order: symbols
//! are named at their first mention, signatures at each header and each
//! indirect call, blocks at their first label or use, temporaries where
//! they are defined and literals where they are used. Both paths
//! therefore hand the code generator one program and get one object.

mod asm;
mod body;
mod pending;
pub(crate) use pending::Bodies;
mod values;

use crate::configuration::Platform;
use crate::lowered::hostimport;
use crate::lowered::text::{self, Names};
use crate::lowered::{DataItem, Function, Global, ObjAbi, ParamFact, Program, Sym, Ty};
use crate::names::FxMap;
use urc_common::target_model_h::Target;
use urc_lowir::ir_symbol_model_h as ir;
use urc_lowir::lowir_instruction_h::{Constant, Literal, Parameter, Signature, kNoId as NO_ID};
use urc_lowir::lowir_program_h::{self as shared, FunctionBinding};
use urc_lowir::lowir_types_h::{DataItemKind, GlobalInit, Type, TypeKind, ValueKind};
use values::Ctx;

/// A failed allocation is all that these constructions report.
fn memory<E>(_: E) -> String {
    String::from("the lowered program ran out of memory")
}

/// A scalar of a global's contents, or none.
fn constant((kind, float_kind, bits): values::Encoded) -> Constant {
    Constant {
        kind,
        float_kind,
        bits,
    }
}

const NOTHING: values::Encoded = (ValueKind::None, TypeKind::Void, Literal { low: 0, high: 0 });

/// States `program` in the shared LowIR records, which the driver hands to
/// a code generator or to the public writer.
pub fn state(mut program: Program) -> Result<shared::Program, String> {
    let bodies = Bodies::take(&mut program);
    text::with_names(&program, |names| {
        let mut empty = shared::Program::new().map_err(memory)?;
        empty.target = match program.platform {
            Platform::X86_64Linux => Target::Linux,
            Platform::AArch64Linux => Target::AArch64Linux,
            Platform::Wasm32Wasi => Target::Wasi,
        };
        // A program without a profile is x86-64's.
        empty.explicit_target = program.platform != Platform::X86_64Linux;
        Encoder::new(&program, names, empty).program(bodies)
    })
}

/// The translation's state over one program.
struct Encoder<'e, 'p, 'o> {
    p: &'e Program,
    names: &'e mut Names<'p, 'o>,
    program: shared::Program,
    /// The shared IDs of the procedures and globals named so far.
    syms: FxMap<Sym, u32>,
    data: FxMap<u32, u32>,
    /// Each live procedure's place in [`Program::functions`]: a direct
    /// call's parameters are its callee's.
    headers: FxMap<Sym, u32>,
    /// The headers by spelled name, made when a callee has no header
    /// under its own symbol.
    spelled: Option<FxMap<Box<[u8]>, u32>>,
}

impl<'e, 'p, 'o> Encoder<'e, 'p, 'o> {
    fn new(p: &'e Program, names: &'e mut Names<'p, 'o>, program: shared::Program) -> Self {
        let live = |at: &usize| !p.dead_functions.contains_key(&(*at as u32));
        let live_fns = p.functions.len().saturating_sub(p.dead_functions.len());
        let live_globals = p.globals.len().saturating_sub(p.dead_globals.len());
        let mut headers = FxMap::with_capacity_and_hasher(live_fns, Default::default());
        for at in (0..p.functions.len()).filter(live) {
            headers.entry(p.functions[at].sym).or_insert(at as u32);
        }
        Encoder {
            p,
            names,
            program,
            syms: FxMap::with_capacity_and_hasher(live_fns, Default::default()),
            data: FxMap::with_capacity_and_hasher(live_globals, Default::default()),
            headers,
            spelled: None,
        }
    }

    /// States the program in its text's order: the live globals, the
    /// assembly templates, the live functions (a naked one's body after
    /// its declaration), the module assembly.
    fn program(mut self, bodies: Bodies) -> Result<shared::Program, String> {
        let p = self.p;
        for (id, global) in p.globals.iter().enumerate() {
            if !p.dead_globals.contains_key(&(id as u32)) {
                self.global(id as u32, global)?;
            }
        }
        self.assemblies()?;
        self.definitions(bodies)?;
        Ok(self.program)
    }

    /// Interns `name` and returns its symbol ID.
    fn named(program: &mut shared::Program, name: &[u8]) -> Result<u32, String> {
        if name.is_empty() || name.contains(&0) {
            return Err(String::from("invalid symbol name"));
        }
        let name = program.intern_name(name).map_err(memory)?;
        program.symbol_for(name).map_err(memory)
    }

    /// The shared ID of procedure `sym`, named at its first mention.
    fn symbol(&mut self, sym: Sym) -> Result<u32, String> {
        if let Some(&id) = self.syms.get(&sym) {
            return Ok(id);
        }
        let id = Self::named(&mut self.program, self.names.sym(sym))?;
        self.syms.insert(sym, id);
        Ok(id)
    }

    /// The shared ID of global `id` (a place, or a vtable's number).
    fn datum(&mut self, id: u32) -> Result<u32, String> {
        if let Some(&symbol) = self.data.get(&id) {
            return Ok(symbol);
        }
        let symbol = Self::named(&mut self.program, self.names.data(id))?;
        self.data.insert(id, symbol);
        Ok(symbol)
    }

    /// The facts of a symbol that has been declared.
    fn metadata(&mut self, symbol: u32) -> &mut shared::SymbolMetadata {
        &mut self.program.symbols[symbol as usize].metadata
    }

    fn global(&mut self, id: u32, g: &Global) -> Result<(), String> {
        let p = self.p;
        let symbol = self.datum(id)?;
        let stated = match g.declare {
            true => &[][..],
            false => &p.data[g.items as usize..g.items_end as usize],
        };
        let first_item = self.program.data_items.len() as u32;
        self.program.data_items.as_mut_vec().reserve(stated.len());
        for &item in stated {
            let item = self.item(item)?;
            self.program.data_items.push(item);
        }
        let ty = values::object((g.size, g.align));
        let global = shared::Global {
            typed: !ty.is_void(),
            r#type: ty,
            init: match g.declare {
                true => GlobalInit::None,
                false => GlobalInit::Data,
            },
            constant: constant(NOTHING),
            address: 0,
            addend: 0,
            first_item,
            item_count: stated.len() as u32,
        };
        let kind = match g.declare {
            true => shared::SymbolKind::GlobalDeclaration,
            false => shared::SymbolKind::GlobalDefinition,
        };
        let program = &mut self.program;
        if program.symbols[symbol as usize].kind != shared::SymbolKind::Unresolved {
            return Err(String::from("a symbol names two globals"));
        }
        (program.declare_global(symbol, kind, &global)).map_err(memory)?;
        let facts = &mut program.symbols[symbol as usize].metadata.facts;
        facts.binding = match (g.declare, g.weak) {
            (true, true) => ir::SBM_WEAK,
            (false, _) if p.private_global(g) => ir::SBM_INTERNAL,
            _ => ir::SBM_DEFAULT,
        };
        facts.storage = match (g.thread_local, g.writable) {
            (true, _) => ir::GSM_THREAD_LOCAL,
            (false, true) => ir::GSM_DEFAULT,
            (false, false) => ir::GSM_READONLY,
        };
        if let Some(section) = p.global_sections.get(&id) {
            let name = self.program.intern_name(section.as_bytes());
            self.metadata(symbol).section = name.map_err(memory)?;
        }
        if let Some(name) = self.names.global_object(id, g) {
            let name = self.program.intern_name(name.as_bytes()).map_err(memory)?;
            self.metadata(symbol).object = name;
        }
        Ok(())
    }

    /// One item of a global's contents.
    fn item(&mut self, item: DataItem) -> Result<shared::DataItem, String> {
        let on = self.p.platform;
        let address = |symbol, addend: u64| shared::DataItem {
            kind: DataItemKind::Address,
            r#type: values::scalar(Ty::Ptr, on),
            constant: constant(values::integer(0, Ctx::Word)),
            address: symbol,
            amount: addend as i64,
        };
        Ok(match item {
            DataItem::Scalar { ty, bits } => shared::DataItem {
                kind: DataItemKind::Scalar,
                r#type: values::scalar(ty, on),
                constant: constant(values::integer(bits.get(), Ctx::of(ty))),
                address: NO_ID,
                amount: 0,
            },
            DataItem::Zero(bytes) => shared::DataItem {
                kind: DataItemKind::Zero,
                r#type: values::scalar(Ty::Void, on),
                constant: constant(values::integer(0, Ctx::Word)),
                address: NO_ID,
                amount: bytes as i64,
            },
            DataItem::Addr { global, addend } => address(self.datum(global)?, addend),
            DataItem::Function(sym) => address(self.symbol(sym)?, 0),
        })
    }

    /// A result's type: a C-ABI object's or a scalar's.
    fn result(ret: Ty, obj: Option<ObjAbi>, on: Platform) -> Type {
        match obj {
            Some(obj) if ret == Ty::Obj => values::object((obj.size, obj.align)),
            _ => values::scalar(ret, on),
        }
    }

    /// States the parameters of a signature, an object one the next C-ABI
    /// boundary from [`Program::abi_objs`]`[objs]`. Returns the first's place.
    fn parameters(&mut self, params: &[Ty], mut objs: u32) -> Result<u32, String> {
        let first = self.program.parameters.len() as u32;
        self.program.parameters.as_mut_vec().reserve(params.len());
        for &ty in params {
            let mut metadata = ir::ParameterMetadata::default();
            let ty = if ty == Ty::Obj {
                let Some(obj) = self.p.abi_objs.get(objs as usize) else {
                    return Err(String::from("an object parameter has no boundary"));
                };
                objs += 1;
                metadata.classes = values::classes(obj.classes);
                metadata.shape = values::shape(obj.classes);
                values::object((obj.size, obj.align))
            } else {
                values::scalar(ty, self.p.platform)
            };
            self.program.parameters.push(Parameter {
                metadata,
                name: 0,
                r#type: ty,
            });
        }
        Ok(first)
    }

    /// States what is known of the pointers among the parameters from `first`
    /// on, which have the `count` types from `types` on.
    fn param_facts(&mut self, first: u32, (types, count): (u32, u32)) {
        for &(at, fact) in self.p.facts_of(types, count) {
            let place = (first + at - types) as usize;
            let metadata = &mut self.program.parameters[place].metadata;
            metadata.object_bytes = fact.bytes();
            (metadata.pass, metadata.alias) = match fact {
                ParamFact::Result(_) => (ir::PPM_INDIRECT_RESULT, ir::PALM_EXCLUSIVE_RESULT),
                ParamFact::Place => (ir::PPM_INDIRECT_RESULT, ir::PALM_DEFAULT),
                ParamFact::Unaliased(_) => (ir::PPM_DIRECT, ir::PALM_NOALIAS),
                ParamFact::Readable(_) => (ir::PPM_DIRECT, ir::PALM_DEFAULT),
            };
        }
    }

    /// The signature of the parameters from `first` on: its result and the
    /// facts a header or an indirect call states after it.
    fn signature(
        &mut self,
        first: u32,
        result: Type,
        (variadic, noreturn, ret): (bool, bool, Option<ObjAbi>),
        (nonnull, nothrow): (bool, bool),
    ) -> Result<u32, String> {
        let mut boundary = ir::FunctionBoundaryMetadata::default();
        if variadic {
            boundary.arity = ir::CAM_VARIADIC;
        }
        if noreturn {
            boundary.returns = ir::CRM_NORETURN;
        } else if nonnull {
            boundary.returns = ir::CRM_NONNULL;
        }
        if nothrow {
            boundary.unwind = ir::CUM_NO;
        }
        if let Some(obj) = ret {
            boundary.result_classes = values::classes(obj.classes);
            boundary.result_shape = values::shape(obj.classes);
        }
        let signature = Signature {
            first_parameter: first,
            parameter_count: self.program.parameters.len() as u32 - first,
            result,
            boundary,
        };
        self.program.add_signature(&signature).map_err(memory)
    }

    fn function(&mut self, f: &Function) -> Result<u32, String> {
        let p = self.p;
        let symbol = self.symbol(f.sym)?;
        let params = &p.types[f.params as usize..(f.params + f.param_count) as usize];
        let abi = p.fn_abis.get(f.abi as usize).copied();
        let ret = abi.and_then(|a| a.ret);
        let result = Self::result(f.ret, ret, self.p.platform);
        let first = self.parameters(params, abi.map_or(0, |a| a.objs))?;
        self.param_facts(first, (f.params, f.param_count));
        let nonnull = p.nonnull_results.contains_key(&f.sym);
        // A function of C linkage may be a builtin by its name: only the C
        // library's memory functions are.
        let library = f.declare && p.c_library.contains_key(&f.sym);
        let facts = (abi.is_some_and(|a| a.variadic), f.noreturn, ret);
        let signature = self.signature(first, result, facts, (nonnull, library))?;
        self.declare(symbol, signature, !f.declare)?;
        let internal = !f.declare && (p.private_function(f) || self.names.binds_internally(f.sym));
        let facts = &mut self.metadata(symbol).facts;
        facts.binding = match f.weak {
            _ if internal => ir::SBM_INTERNAL,
            true => ir::SBM_WEAK,
            false => ir::SBM_DEFAULT,
        };
        facts.linkage = match library {
            true => ir::LLM_C,
            false => ir::LLM_DEFAULT,
        };
        if f.entry {
            facts.role = ir::SR_ENTRY;
        }
        if !f.declare {
            use crate::lints::linkage::{HINT_ALWAYS, HINT_COLD, HINT_INLINE, HINT_NEVER};
            let hints = p.hints_of(f.sym);
            for (hint, flag) in [
                (HINT_ALWAYS, ir::SF_FORCE_INLINE),
                (HINT_INLINE, ir::SF_INLINE_HINT),
                (HINT_NEVER, ir::SF_NO_INLINE),
                (HINT_COLD, ir::SF_COLD),
            ] {
                if hints & hint != 0 {
                    facts.flags |= flag.0;
                }
            }
            if let Some(section) = p.section_of(f.sym) {
                let name = self.program.intern_name(section.as_bytes());
                self.metadata(symbol).section = name.map_err(memory)?;
            }
        }
        if let Some(name) = self.names.function_object(f) {
            let name = self.program.intern_name(name.as_bytes()).map_err(memory)?;
            self.metadata(symbol).object = name;
        }
        Ok(symbol)
    }

    /// Declares or defines function `symbol`. A definition may follow its
    /// declaration.
    fn declare(&mut self, symbol: u32, signature: u32, definition: bool) -> Result<(), String> {
        let program = &mut self.program;
        let stated = program.symbols[symbol as usize];
        if stated.kind == shared::SymbolKind::Unresolved {
            let kind = match definition {
                true => shared::SymbolKind::FunctionDefinition,
                false => shared::SymbolKind::FunctionDeclaration,
            };
            program
                .declare_function(symbol, kind, signature)
                .map_err(memory)?;
            return match definition {
                true => Ok(()),
                false => self.host_import(symbol),
            };
        }
        if stated.kind != shared::SymbolKind::FunctionDeclaration || !definition {
            return Err(String::from("a symbol names two functions"));
        }
        if program.functions[stated.detail as usize].signature != signature {
            return Err(String::from("a function differs from its declaration"));
        }
        // Its body is made when it is opened.
        program.symbols[symbol as usize].kind = shared::SymbolKind::FunctionDefinition;
        Ok(())
    }

    /// States the module and the name of declared function `symbol`, if it is
    /// one of the host's.
    fn host_import(&mut self, symbol: u32) -> Result<(), String> {
        let program = &mut self.program;
        let name = program.symbols[symbol as usize].name;
        let Some([module, name]) = hostimport::parts(program.spelling_bytes(name)) else {
            return Ok(());
        };
        let binding = FunctionBinding {
            symbol,
            module: program.intern_name(&module).map_err(memory)?,
            name: program.intern_name(&name).map_err(memory)?,
            imported: true,
        };
        program.function_bindings.push(binding);
        Ok(())
    }

    /// The parameter types of the procedure a direct call names.
    fn callee_params(&mut self, sym: Sym) -> Result<&'e [Ty], String> {
        let p = self.p;
        let at = match self.headers.get(&sym) {
            Some(&at) => at,
            None => self.callee_by_name(sym)?,
        };
        let f = &p.functions[at as usize];
        Ok(&p.types[f.params as usize..(f.params + f.param_count) as usize])
    }

    /// The header a callee's name has under another symbol.
    #[cold]
    fn callee_by_name(&mut self, sym: Sym) -> Result<u32, String> {
        if self.spelled.is_none() {
            // A name with several headers keeps its first.
            let mut spelled: FxMap<Box<[u8]>, u32> = FxMap::default();
            for (&header, &at) in &self.headers {
                let first = spelled
                    .entry(Box::from(self.names.sym(header)))
                    .or_insert(at);
                *first = at.min(*first);
            }
            self.spelled = Some(spelled);
        }
        let name = self.names.sym(sym);
        match self.spelled.as_ref().and_then(|spelled| spelled.get(name)) {
            Some(&at) => {
                self.headers.insert(sym, at);
                Ok(at)
            }
            None => Err(format!(
                "call of undeclared procedure {}",
                String::from_utf8_lossy(name)
            )),
        }
    }
}
