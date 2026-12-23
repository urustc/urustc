//! The lowered [`Program`] stated in the shared LowIR records of
//! `urc-lowir`, with no text between ([`typed`] builds them).
//!
//! The records are the ones the LowIR reader makes of the text
//! [`crate::lowered::text`] writes, stated in that text's order: symbols
//! are named at their first mention, signatures at each header and each
//! indirect call, blocks at their first label or use, temporaries where
//! they are defined and literals where they are used. Both paths
//! therefore hand the code generator one program and get one object.

mod asm;
mod body;
mod records;
mod typed;
mod values;

use crate::lowered::text::{self, Names};
use crate::lowered::{DataItem, Function, Global, ObjAbi, Operand, ParamFact, Program, Sym, Ty};
use crate::names::FxMap;
use records::NO_ID;
use typed::Module;
use values::Ctx;

/// States `program` in the shared LowIR records, which the driver hands to
/// a code generator or to the public writer.
pub fn state(program: &Program) -> Result<urc_lowir::lowir_program_h::Program, String> {
    let stated = text::with_names(program, |names| {
        Encoder::new(program, names, Module::new()?).program()
    })?;
    Ok(stated.finish())
}

/// The translation's state over one program.
struct Encoder<'e, 'p, 'o> {
    p: &'e Program,
    names: &'e mut Names<'p, 'o>,
    module: Module,
    /// The library's IDs of the procedures and globals named so far.
    syms: FxMap<Sym, u32>,
    data: FxMap<u32, u32>,
    /// Each live procedure's place in [`Program::functions`]: a direct
    /// call's parameters are its callee's.
    headers: FxMap<Sym, u32>,
    /// The headers by spelled name, made when a callee has no header
    /// under its own symbol.
    spelled: Option<FxMap<Box<[u8]>, u32>>,
    /// Each assembly template's argument contexts.
    templates: Vec<Box<[Ctx]>>,
    parameters: Vec<records::Parameter>,
    items: Vec<records::DataItem>,
    body: body::Scratch,
}

impl<'e, 'p, 'o> Encoder<'e, 'p, 'o> {
    fn new(p: &'e Program, names: &'e mut Names<'p, 'o>, module: Module) -> Self {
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
            module,
            syms: FxMap::with_capacity_and_hasher(live_fns, Default::default()),
            data: FxMap::with_capacity_and_hasher(live_globals, Default::default()),
            headers,
            spelled: None,
            templates: Vec::new(),
            parameters: Vec::new(),
            items: Vec::new(),
            body: body::Scratch::default(),
        }
    }

    /// States the program in its text's order: the live globals, the
    /// assembly templates, the live functions (a naked one's body after
    /// its declaration), the module assembly.
    fn program(mut self) -> Result<Module, String> {
        let p = self.p;
        for (id, global) in p.globals.iter().enumerate() {
            if !p.dead_globals.contains_key(&(id as u32)) {
                self.global(id as u32, global)?;
            }
        }
        self.assemblies()?;
        for (at, function) in p.functions.iter().enumerate() {
            if p.dead_functions.contains_key(&(at as u32)) {
                continue;
            }
            self.function(function)?;
            if let Some(&u) = p.assembly_functions.get(&(at as u32)) {
                let symbol = self.symbol(function.sym)?;
                self.naked(symbol, function, u)?;
            }
        }
        for &u in &p.assembly_globals {
            self.module_assembly(u)?;
        }
        Ok(self.module)
    }

    /// The library's ID of procedure `sym`, named at its first mention.
    fn symbol(&mut self, sym: Sym) -> Result<u32, String> {
        if let Some(&id) = self.syms.get(&sym) {
            return Ok(id);
        }
        let id = self.module.symbol(self.names.sym(sym))?;
        self.syms.insert(sym, id);
        Ok(id)
    }

    /// The library's ID of global `id` (a place, or a vtable's number).
    fn datum(&mut self, id: u32) -> Result<u32, String> {
        if let Some(&symbol) = self.data.get(&id) {
            return Ok(symbol);
        }
        let symbol = self.module.symbol(self.names.data(id))?;
        self.data.insert(id, symbol);
        Ok(symbol)
    }

    fn global(&mut self, id: u32, g: &Global) -> Result<(), String> {
        let p = self.p;
        let symbol = self.datum(id)?;
        let mut items = std::mem::take(&mut self.items);
        items.clear();
        let stated = match g.declare {
            true => &[][..],
            false => &p.data[g.items as usize..g.items_end as usize],
        };
        for &item in stated {
            let item = self.item(item)?;
            items.push(item);
        }
        let binding = match (g.declare, g.weak) {
            (true, true) => values::BINDING_WEAK,
            (false, _) if p.private_global(g) => values::BINDING_INTERNAL,
            _ => 0,
        };
        let storage = match g.writable {
            true => 0,
            false => values::STORAGE_READONLY,
        };
        let ty = values::object((g.size, g.align));
        (self.module).global(symbol, ty, (binding, storage), &items, g.declare)?;
        self.items = items;
        if let Some(section) = p.global_sections.get(&id) {
            (self.module).symbol_name(symbol, values::KEY_SECTION, section.as_bytes())?;
        }
        if let Some(name) = self.names.global_object(id, g) {
            (self.module).symbol_name(symbol, values::KEY_OBJECT, name.as_bytes())?;
        }
        Ok(())
    }

    /// One item of a global's contents.
    fn item(&mut self, item: DataItem) -> Result<records::DataItem, String> {
        let address = |symbol, addend: u64| records::DataItem {
            ty: values::PTR,
            amount: addend as i64,
            symbol,
            kind: values::DATA_ADDRESS,
            ..records::DataItem::default()
        };
        Ok(match item {
            DataItem::Scalar { ty, value } => {
                let ctx = Ctx::of(ty);
                let (_, _, bits) = match value {
                    Operand::Int(value) => values::integer(u128::from(value), ctx),
                    Operand::Lit(at) => values::literal(self.p.lits[at as usize], ctx),
                    Operand::Null => values::integer(0, ctx),
                    _ => return Err(String::from("a global's scalar is no literal")),
                };
                records::DataItem {
                    ty: values::scalar(ty),
                    bits,
                    symbol: NO_ID,
                    kind: values::DATA_SCALAR,
                    ..records::DataItem::default()
                }
            }
            DataItem::Zero(bytes) => records::DataItem {
                amount: bytes as i64,
                symbol: NO_ID,
                kind: values::DATA_ZERO,
                ..records::DataItem::default()
            },
            DataItem::Addr { global, addend } => address(self.datum(global)?, addend),
            DataItem::Function(sym) => address(self.symbol(sym)?, 0),
        })
    }

    /// A result's type word: a C-ABI object's or a scalar's.
    fn result(ret: Ty, obj: Option<ObjAbi>) -> u64 {
        match obj {
            Some(obj) if ret == Ty::Obj => values::object((obj.size, obj.align)),
            _ => values::scalar(ret),
        }
    }

    /// A signature: `params`, an object one the next C-ABI boundary from
    /// [`Program::abi_objs`]`[objs]`, the `result` word and the facts a
    /// header or an indirect call states after it.
    fn boundary(
        &mut self,
        params: &[Ty],
        objs: u32,
        result: u64,
        facts: (bool, bool, Option<ObjAbi>),
    ) -> Result<u32, String> {
        self.parameters(params, objs)?;
        self.signature(result, facts, (false, false))
    }

    /// Fills the parameter records of a signature.
    fn parameters(&mut self, params: &[Ty], mut objs: u32) -> Result<(), String> {
        self.parameters.clear();
        for &ty in params {
            let mut parameter = records::Parameter::default();
            if ty == Ty::Obj {
                let Some(obj) = self.p.abi_objs.get(objs as usize) else {
                    return Err(String::from("an object parameter has no boundary"));
                };
                objs += 1;
                parameter.ty = values::object((obj.size, obj.align));
                parameter.classes = values::classes(obj.classes);
            } else {
                parameter.ty = values::scalar(ty);
            }
            self.parameters.push(parameter);
        }
        Ok(())
    }

    /// The signature of the filled parameters.
    fn signature(
        &mut self,
        result: u64,
        (variadic, noreturn, ret): (bool, bool, Option<ObjAbi>),
        (nonnull, nothrow): (bool, bool),
    ) -> Result<u32, String> {
        let mut boundary = records::Boundary::default();
        if variadic {
            boundary.arity = values::ARITY_VARIADIC;
        }
        if noreturn {
            boundary.returns = values::RETURN_NORETURN;
        } else if nonnull {
            boundary.returns = values::RETURN_NONNULL;
        }
        if nothrow {
            boundary.unwind = values::UNWIND_NO;
        }
        if let Some(obj) = ret {
            boundary.result_classes = values::classes(obj.classes);
        }
        self.module.boundary(result, &self.parameters, &boundary)
    }

    fn function(&mut self, f: &Function) -> Result<(), String> {
        let p = self.p;
        let symbol = self.symbol(f.sym)?;
        let params = &p.types[f.params as usize..(f.params + f.param_count) as usize];
        let abi = p.fn_abis.get(f.abi as usize).copied();
        let ret = abi.and_then(|a| a.ret);
        let result = Self::result(f.ret, ret);
        let facts = (abi.is_some_and(|a| a.variadic), f.noreturn, ret);
        self.parameters(params, abi.map_or(0, |a| a.objs))?;
        for &(at, fact) in p.facts_of(f.params, f.param_count) {
            let parameter = &mut self.parameters[(at - f.params) as usize];
            parameter.object_bytes = fact.bytes();
            (parameter.pass, parameter.alias) = match fact {
                ParamFact::Result(_) => (values::PASS_RESULT, values::ALIAS_RESULT),
                ParamFact::Unaliased(_) => (0, values::ALIAS_NONE),
                ParamFact::Readable(_) => (0, 0),
            };
        }
        let nonnull = p.nonnull_results.contains_key(&f.sym);
        // The library takes a function for a C one, whose name may make
        // it a builtin: only the C library's memory functions are.
        let library = f.declare && p.c_library.contains_key(&f.sym);
        let signature = self.signature(result, facts, (nonnull, library))?;
        let mut binding = 0;
        if f.weak {
            binding = values::BINDING_WEAK;
        }
        if !f.declare && (p.private_function(f) || self.names.binds_internally(f.sym)) {
            binding = values::BINDING_INTERNAL;
        }
        self.module
            .function(symbol, signature, binding, !f.declare)?;
        let linkage = match library {
            true => values::LINKAGE_C,
            false => values::LINKAGE_DEFAULT,
        };
        (self.module).symbol_fact(symbol, values::KEY_LINKAGE, linkage)?;
        if !f.declare {
            use crate::lints::linkage::{HINT_ALWAYS, HINT_COLD, HINT_INLINE, HINT_NEVER};
            let hints = p.hints_of(f.sym);
            for (hint, key) in [
                (HINT_ALWAYS, values::KEY_FORCE_INLINE),
                (HINT_INLINE, values::KEY_INLINE_HINT),
                (HINT_NEVER, values::KEY_NO_INLINE),
                (HINT_COLD, values::KEY_COLD),
            ] {
                if hints & hint != 0 {
                    self.module.symbol_fact(symbol, key, 1)?;
                }
            }
        }
        if let Some(section) = p.section_of(f.sym).filter(|_| !f.declare) {
            (self.module).symbol_name(symbol, values::KEY_SECTION, section.as_bytes())?;
        }
        if f.entry {
            (self.module).symbol_fact(symbol, values::KEY_ROLE, values::ROLE_ENTRY)?;
        }
        if let Some(name) = self.names.function_object(f) {
            (self.module).symbol_name(symbol, values::KEY_OBJECT, name.as_bytes())?;
        }
        if f.declare {
            return Ok(());
        }
        self.body(symbol, f, (result, ret))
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
