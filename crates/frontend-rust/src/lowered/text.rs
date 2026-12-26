//! LowIR text: the deterministic serialization of a [`Program`].
//!
//! The text is the only output of the model; nothing reads it back.
//! Integer literals print their unsigned decimal bits, floats print
//! 17-place scientific decimals (`f32` through its exact `f64` value) or
//! `nan`/`inf`/`-inf`.

use std::io::{self, Write};

use super::hostimport;
use super::{
    AsmDialect, AsmPiece, AsmRegs, AsmUse, Assembly, BinOp, Block, CallAbi, Classes, ConvOp,
    DataItem, Function, Global, InlineAsm, Inst, Lit, LitKind, ObjAbi, Operand, ParamFact, Pred,
    Program, REGISTERS, SYM_ABORT, SYM_MAIN, SYM_REM_F32, SYM_REM_F64, Sym, TailFact, Term, Ty,
    UnOp, XMM,
};
use crate::configuration::Platform;
use crate::records::CHUNK;
use urc_lowir::lowir_types_h::{VectorOp, spelling_VectorOp};

/// Writes the program: the data globals, then the functions in order.
pub fn write_program(program: &Program, out: &mut impl Write) -> io::Result<()> {
    let objects = Objects::of(program);
    let mut w = Writer {
        p: program,
        buf: Vec::with_capacity(2 * CHUNK),
        out,
        ret_obj: None,
        generated: None,
        objects: &objects,
    };
    // The text without a profile is x86-64's.
    let profile = match program.platform {
        Platform::X86_64Linux => None,
        Platform::AArch64Linux => Some("target aarch64 1"),
        Platform::Wasm32Wasi => Some("target wasi 1"),
    };
    if let Some(profile) = profile {
        w.push(profile);
        w.line()?;
    }
    for (id, global) in program.globals.iter().enumerate() {
        if !program.dead_globals.contains_key(&(id as u32)) {
            w.global(id as u32, global)?;
        }
    }
    for (id, &asm) in program.assemblies.iter().enumerate() {
        w.assembly(id as u32, asm)?;
    }
    for (at, function) in program.functions.iter().enumerate() {
        if program.dead_functions.contains_key(&(at as u32)) {
            continue;
        }
        w.function(function)?;
        if let Some(&u) = program.assembly_functions.get(&(at as u32)) {
            w.assembly_function(function, u)?;
        }
    }
    // The module assembly blocks' invocations.
    for &u in &program.assembly_globals {
        w.push("assembly_global ");
        w.asm_use(u);
        w.line()?;
    }
    w.out.write_all(&w.buf)
}

/// The LowIR names of a program's symbols as its text spells them, for
/// the object bridge ([`crate::lowered::convert`]): `run` asks for each name it
/// states.
pub fn with_names<R>(program: &Program, run: impl FnOnce(&mut Names<'_, '_>) -> R) -> R {
    let objects = Objects::of(program);
    let mut out = io::sink();
    let w = Writer {
        p: program,
        buf: Vec::new(),
        out: &mut out,
        ret_obj: None,
        generated: None,
        objects: &objects,
    };
    run(&mut Names(w))
}

/// See [`with_names`].
pub struct Names<'p, 'o>(Writer<'p, 'o, io::Sink>);

impl Names<'_, '_> {
    /// Procedure `sym`'s name, without its `@`.
    pub fn sym(&mut self, sym: Sym) -> &[u8] {
        self.0.buf.clear();
        self.0.sym(sym);
        &self.0.buf[1..]
    }

    /// Global `id`'s name, without its `@`.
    pub fn data(&mut self, id: u32) -> &[u8] {
        self.0.buf.clear();
        self.0.data(id);
        &self.0.buf[1..]
    }

    /// The linker name `f` states as its `object=`, if its own name
    /// needs one.
    pub fn function_object(&self, f: &Function) -> Option<&str> {
        let name = self.0.p.symbols.named.get(&f.sym)?;
        (self.0.objects.functions)
            .contains_key(&**name)
            .then_some(name.as_str())
    }

    /// The linker name global `id` states as its `object=`.
    pub fn global_object(&self, id: u32, g: &Global) -> Option<&str> {
        let p = self.0.p;
        (self.0.objects.globals)
            .contains_key(&id)
            .then(|| p.symbols.globals[g.name as usize].as_str())
    }

    /// Whether defined procedure `sym` binds internally
    /// ([`Writer::internal_instance`], or an intrinsic procedure).
    pub fn binds_internally(&self, sym: Sym) -> bool {
        self.0.internal_instance(sym) || crate::lowered::is_intrinsic(sym)
    }
}

/// The text buffer and its output. The buffer is written out once it holds
/// a chunk, checked after every line, so a large function's text never
/// accumulates: between lines the buffer holds less than a chunk.
struct Writer<'p, 'o, W: Write> {
    p: &'p Program,
    buf: Vec<u8>,
    out: &'o mut W,
    /// The function being written's C-ABI object result.
    ret_obj: Option<ObjAbi>,
    /// Where the generated `rg.` symbol being written starts, when an
    /// exact linker name might hold it ([`Writer::settle`]).
    generated: Option<usize>,
    /// The symbols spelled by their objects.
    objects: &'o Objects<'p>,
}

/// The LowIR spellings of the procedures and globals whose linker names
/// need an object spelling, each made once: a procedure's by its name
/// (an alias's symbol is its owner's), a global's by its place.
#[derive(Default)]
struct Objects<'p> {
    functions: crate::names::FxMap<&'p str, String>,
    globals: crate::names::FxMap<u32, String>,
}

impl<'p> Objects<'p> {
    fn of(program: &'p Program) -> Objects<'p> {
        let symbols = &program.symbols;
        let mut objects = Objects::default();
        let functions = symbols.named.values().any(|name| needs_object(name));
        let globals = symbols.globals.iter().any(|name| needs_object(name));
        if !functions && !globals {
            return objects;
        }
        let present = present_object_names(program);
        if functions {
            for (at, f) in program.functions.iter().enumerate() {
                if let Some(name) = symbols.named.get(&f.sym)
                    && needs_object(name)
                {
                    let spelled = object_spelling(&present, 'f', at as u32);
                    objects.functions.insert(name, spelled);
                }
            }
        }
        if globals {
            for (at, g) in program.globals.iter().enumerate() {
                if g.name != u32::MAX && needs_object(&symbols.globals[g.name as usize]) {
                    let spelled = object_spelling(&present, 'g', at as u32);
                    objects.globals.insert(at as u32, spelled);
                }
            }
        }
        objects
    }
}

/// The exact `rg.object.` names the program spells: its procedures' and
/// named globals' (exports, used foreign declarations and the imported
/// declarations it uses). An unused declaration's name is not one, as
/// the reference spells it (review).
fn present_object_names(program: &Program) -> crate::names::FxSet<&str> {
    let symbols = &program.symbols;
    let functions = (program.functions.iter()).filter_map(|f| symbols.named.get(&f.sym));
    let globals = (program.globals.iter())
        .filter(|g| g.name != u32::MAX)
        .map(|g| &symbols.globals[g.name as usize]);
    functions
        .chain(globals)
        .map(String::as_str)
        .filter(|name| name.starts_with("rg.object."))
        .collect()
}

/// `@rg.object.KIND.N.K` of the function (`f`) or global (`g`) at
/// position `N`, `K` the least such name the program does not spell.
fn object_spelling(present: &crate::names::FxSet<&str>, kind: char, at: u32) -> String {
    let k = (0u64..)
        .find(|k| !present.contains(format!("rg.object.{kind}.{at}.{k}").as_str()))
        .unwrap_or_default();
    format!("@rg.object.{kind}.{at}.{k}")
}

/// Whether linker name `name` has a byte outside LowIR's symbol alphabet
/// (ASCII letters and digits, `_`, `$`, `.` and any non-ASCII byte): the
/// LowIR symbol is then `rg.object.KIND.N.K`, its `object=` metadata the
/// name (the reference's spelling).
pub fn needs_object(name: &str) -> bool {
    (name.bytes()).any(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$' | b'.' | 0x80..)))
}

impl<W: Write> Writer<'_, '_, W> {
    /// Ends a line and writes the buffer out once it holds a chunk.
    #[inline(always)]
    fn line(&mut self) -> io::Result<()> {
        self.buf.push(b'\n');
        if self.buf.len() >= CHUNK {
            self.spill()?;
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn spill(&mut self) -> io::Result<()> {
        self.out.write_all(&self.buf)?;
        self.buf.clear();
        Ok(())
    }

    fn push(&mut self, text: &str) {
        self.buf.extend_from_slice(text.as_bytes());
    }

    /// IDs and literal bits. Single digits, the most common IDs, stay
    /// inline; the rest take the shared two-digit formatter, so values up to
    /// `u64::MAX` never take a 128-bit division.
    fn num(&mut self, value: u128) {
        if value < 10 {
            self.buf.push(b'0' + value as u8);
            return;
        }
        crate::records::push_u128(&mut self.buf, value);
    }

    /// Whether a defined procedure is an item's generic instance under a
    /// crate-qualified linker name (a library's `rgc$..$internal$rg.N.iK`
    /// or another crate's `SYMBOL.iK`): such definitions bind locally, so
    /// units that instantiate the same item never collide. One that a
    /// library shares with its clients has a name of its own. Closure bodies
    /// and call adapters keep the default binding, as the reference prints.
    fn internal_instance(&self, sym: Sym) -> bool {
        let symbols = &self.p.symbols;
        if !crate::lowered::is_instance(sym) || symbols.shared.contains_key(&sym) {
            return false;
        }
        let (def, _) = symbols.instances[(sym - crate::lowered::SYM_INST) as usize];
        let adapter = crate::lowered::ADAPTER_DEF..crate::lowered::ADAPTER_DEF + 3;
        if crate::lowered::is_closure(def) || adapter.contains(&def) {
            return false;
        }
        !symbols.internal.is_empty() || symbols.imported.contains_key(&def)
    }

    fn sym(&mut self, sym: Sym) {
        self.sym_spelling(sym);
        self.settle();
    }

    fn sym_spelling(&mut self, sym: Sym) {
        let symbols = &self.p.symbols;
        match sym {
            SYM_ABORT => self.push("@abort"),
            crate::lowered::SYM_UNWIND_RESUME => self.push("@_Unwind_Resume"),
            SYM_MAIN => {
                self.push("@");
                self.push(self.p.platform.entry());
            }
            shared if let Some(&(sharer, key)) = symbols.shared.get(&shared) => {
                self.push("@");
                self.push(&symbols.sharers[sharer as usize]);
                self.push("g$");
                self.num(u128::from(key));
            }
            inst if crate::lowered::is_instance(inst) => {
                let (def, index) = symbols.instances[(inst - crate::lowered::SYM_INST) as usize];
                if let Some(name) = symbols.imported.get(&def) {
                    self.push("@");
                    self.push(name);
                    self.push(".i");
                    self.num(u128::from(index));
                    return;
                }
                self.internal();
                if (crate::lowered::ADAPTER_DEF..crate::lowered::ADAPTER_DEF + 3).contains(&def) {
                    self.push("closure.adapter.");
                    self.push(
                        ["Fn", "FnMut", "FnOnce"][(def - crate::lowered::ADAPTER_DEF) as usize],
                    );
                } else if crate::lowered::is_closure(def) {
                    self.push("closure.");
                    let n = symbols.closures[(def - crate::lowered::SYM_CLOSURE) as usize];
                    self.num(u128::from(n));
                } else {
                    self.item(def);
                }
                self.push(".i");
                self.num(u128::from(index));
            }
            closure if crate::lowered::is_closure(closure) => {
                self.internal();
                self.push("closure.");
                let n = symbols.closures[(closure - crate::lowered::SYM_CLOSURE) as usize];
                self.num(u128::from(n));
            }
            glue if crate::lowered::is_glue(glue) => {
                self.internal();
                self.push("drop.");
                self.num(u128::from(glue - crate::lowered::SYM_DROP));
            }
            shim if crate::lowered::is_virtual(shim) => {
                let (shape, slot) = symbols.virtuals[(shim - crate::lowered::SYM_VIRTUAL) as usize];
                self.internal();
                if shape == crate::lowered::REIFIED {
                    self.push("reified.");
                    self.num(u128::from(slot));
                    return;
                }
                if shape >= crate::lowered::CALLABLE_TARGET {
                    self.push(if shape == crate::lowered::CALLABLE_VIRTUAL {
                        "callable.virtual."
                    } else {
                        "callable.target."
                    });
                    self.num(u128::from(slot));
                    return;
                }
                self.push("virtual.");
                self.num(u128::from(shape));
                self.push(".");
                self.num(u128::from(slot));
            }
            intrinsic if crate::lowered::is_intrinsic(intrinsic) => {
                let (name, number) =
                    symbols.intrinsics[(intrinsic - crate::lowered::SYM_INTRINSIC) as usize];
                self.internal();
                self.push("intrinsic.");
                self.push(name);
                self.push(".t");
                self.num(u128::from(number));
            }
            float if crate::lowered::is_float(float) => {
                let (_, name, ty, _) =
                    crate::lowered::FLOAT_KERNELS[(float - crate::lowered::SYM_FLOAT) as usize];
                if name == "powi" {
                    self.internal();
                    self.push(if ty == Ty::F32 {
                        "powi.f32"
                    } else {
                        "powi.f64"
                    });
                } else {
                    self.push("@");
                    self.push(name);
                }
            }
            memory if crate::lowered::is_memory(memory) => {
                self.push("@");
                self.push(
                    crate::lowered::MEMORY_KERNELS[(memory - crate::lowered::SYM_MEMORY) as usize]
                        .0,
                );
            }
            soft if crate::lowered::is_soft(soft) => {
                self.push("@");
                self.push(
                    crate::lowered::SOFT_KERNELS[(soft - crate::lowered::SYM_SOFT) as usize].0,
                );
            }
            def if let Some(name) = symbols.named.get(&def) => {
                match self.objects.functions.get(&**name) {
                    Some(spelled) => self.push(spelled),
                    None => {
                        self.push("@");
                        self.push(name);
                    }
                }
            }
            special @ (SYM_REM_F32 | SYM_REM_F64) => {
                self.internal();
                self.push(if special == SYM_REM_F32 {
                    "rem.f32"
                } else {
                    "rem.f64"
                });
            }
            def => {
                self.internal();
                self.item(def);
            }
        }
    }

    /// The number of function `def` in its symbol.
    fn item(&mut self, def: u32) {
        let declarations = self.p.symbols.declarations.as_ref();
        self.num(u128::from(declarations.map_or(def, |all| all.number(def))));
    }

    /// `@` and the internal prefix of `rg.` symbols.
    fn internal(&mut self) {
        self.push("@");
        if !self.p.symbols.reserved.is_empty() {
            self.generated = Some(self.buf.len());
        }
        self.push(&self.p.symbols.internal);
        self.push("rg.");
    }

    /// Respells the generated symbol just written when an exact linker
    /// name holds it: `rg.internal.K.NAME`, `K` the least such name no
    /// exact one holds (the reference's spelling; used or not, every
    /// exported and foreign name is reserved).
    fn settle(&mut self) {
        let Some(start) = self.generated.take() else {
            return;
        };
        let reserved = &self.p.symbols.reserved;
        let Ok(name) = std::str::from_utf8(&self.buf[start..]) else {
            return;
        };
        if !reserved.contains(name) {
            return;
        }
        let k = (0u64..)
            .find(|k| !reserved.contains(&format!("rg.internal.{k}.{name}")))
            .unwrap_or_default();
        let prefix = format!("rg.internal.{k}.");
        self.buf.splice(start..start, prefix.bytes());
    }

    /// ` [object="NAME"]` of a linker name spelled by its object: `"`,
    /// `\`, tab, newline and carriage return escaped, other bytes raw.
    fn object_name(&mut self, name: &str) {
        self.push(" [object=\"");
        for &b in name.as_bytes() {
            match b {
                b'"' => self.push("\\\""),
                b'\\' => self.push("\\\\"),
                b'\t' => self.push("\\t"),
                b'\n' => self.push("\\n"),
                b'\r' => self.push("\\r"),
                _ => self.buf.push(b),
            }
        }
        self.push("\"]");
    }

    /// A data global's symbol: `@rg.data.N` by its place, or a vtable's
    /// `@rg.vtable.N` by its number (`id` the number with
    /// [`crate::lowered::TABLE`] set, or its place).
    fn data(&mut self, id: u32) {
        let name = match self.p.globals.get(id as usize) {
            Some(g) if g.table != u32::MAX => crate::lowered::TABLE + g.table,
            Some(g) if g.name != u32::MAX => {
                let p = self.p;
                let name = &p.symbols.globals[g.name as usize];
                if let Some(spelled) = self.objects.globals.get(&id) {
                    return self.push(spelled);
                }
                self.push("@");
                self.push(name);
                return;
            }
            _ => id,
        };
        self.internal();
        match name & crate::lowered::TABLE {
            0 => self.push("data."),
            _ => self.push("vtable."),
        }
        self.num(u128::from(name & !crate::lowered::TABLE));
        self.settle();
    }

    /// Global `id`'s object metadata, when its name needs one.
    fn global_object(&mut self, id: u32, g: &Global) {
        if self.objects.globals.contains_key(&id) {
            let p = self.p;
            self.object_name(&p.symbols.globals[g.name as usize]);
        }
    }

    /// `global @rg.data.N : obj<SIZExALIGN> [storage=readonly] = { ITEMS }`,
    /// or `storage=thread_local`; another writable global omits the storage
    /// attribute.
    fn global(&mut self, id: u32, g: &Global) -> io::Result<()> {
        self.push(if g.declare {
            "declare global "
        } else {
            "global "
        });
        self.data(id);
        self.push(" : obj<");
        self.obj((g.size, g.align));
        self.push(">");
        let mut before = " [";
        if let Some(section) = self.p.global_sections.get(&id) {
            self.push(before);
            self.push("section=");
            self.push(section);
            before = ", ";
        }
        for (stated, spelled) in [
            (g.weak, "binding=weak"),
            (self.p.private_global(g), "binding=internal"),
            (g.thread_local, "storage=thread_local"),
            (!g.writable && !g.thread_local, "storage=readonly"),
        ] {
            if stated {
                self.push(before);
                self.push(spelled);
                before = ", ";
            }
        }
        if before == ", " {
            self.push("]");
        }
        self.global_object(id, g);
        // Another crate's global has no contents.
        if g.declare {
            return self.line();
        }
        self.push(" = {");
        self.line()?;
        for item in &self.p.data[g.items as usize..g.items_end as usize] {
            self.push("  ");
            match *item {
                DataItem::Scalar { ty, bits } => {
                    self.push(ty.name());
                    self.push(" ");
                    self.num(bits.get());
                }
                DataItem::Zero(bytes) => {
                    self.push("zero ");
                    self.num(u128::from(bytes));
                }
                DataItem::Addr { global, addend } => {
                    self.push("ptr addr ");
                    self.data(global);
                    if addend != 0 {
                        self.push(" + ");
                        self.num(u128::from(addend));
                    }
                }
                DataItem::Function(sym) => {
                    self.push("ptr addr ");
                    self.sym(sym);
                }
            }
            self.line()?;
        }
        self.push("}");
        self.line()
    }

    fn function(&mut self, f: &Function) -> io::Result<()> {
        let p = self.p;
        self.push(if f.declare {
            "declare function "
        } else {
            "function "
        });
        let start = self.buf.len();
        self.sym(f.sym);
        let imported = match f.declare {
            true => hostimport::parts(&self.buf[start + 1..]),
            false => None,
        };
        self.push("(");
        let params = &p.types[f.params as usize..(f.params + f.param_count) as usize];
        let abi = p.fn_abis.get(f.abi as usize).copied();
        let facts = p.facts_of(f.params, f.param_count);
        self.params(params, abi.map_or(0, |a| a.objs), (f.params, facts));
        self.push(") -> ");
        self.ret_obj = abi.and_then(|a| a.ret);
        self.result(f.ret, self.ret_obj);
        if f.entry {
            self.push(" [role=entry]");
        }
        let internal = !f.declare
            && (self.internal_instance(f.sym)
                || crate::lowered::is_intrinsic(f.sym)
                || p.private_function(f));
        let (section, hints) = match f.declare {
            true => (None, 0),
            false => (p.section_of(f.sym), p.hints_of(f.sym)),
        };
        self.linkage(section, f.weak, internal, hints);
        if f.declare && p.c_library.contains_key(&f.sym) {
            self.push(" [unwind=no, linkage=c]");
        }
        self.result_facts(abi.is_some_and(|a| a.variadic), f.noreturn, self.ret_obj);
        if p.nonnull_results.contains_key(&f.sym) {
            self.push(" [return=nonnull]");
        }
        if let Some(name) = p.symbols.named.get(&f.sym)
            && self.objects.functions.contains_key(&**name)
        {
            self.object_name(name);
        }
        if f.declare {
            if let Some([module, name]) = imported {
                self.line()?;
                self.push("import ");
                self.sym(f.sym);
                for text in [module, name] {
                    self.push(" ");
                    self.quoted(&String::from_utf8_lossy(&text));
                }
            }
            return self.line();
        }
        self.push(" {");
        self.line()?;
        let slots = &p.types[f.slots as usize..(f.slots + f.slot_count) as usize];
        let mut obj = f.objs as usize;
        for (id, ty) in slots.iter().enumerate() {
            self.push("  slot $s");
            self.num(id as u128);
            self.push(" : ");
            if *ty == Ty::Obj {
                self.push("obj<");
                self.obj(p.objs[obj]);
                self.push(">");
                obj += 1;
            } else {
                self.push(ty.name());
            }
            self.line()?;
        }
        for block in &p.blocks[f.blocks as usize..f.blocks_end as usize] {
            self.block(block)?;
        }
        self.push("}");
        self.line()
    }

    /// `@asmN(ARGS)`: an assembly block's invocation.
    fn asm_use(&mut self, u: AsmUse) {
        self.push("@asm");
        self.num(u128::from(u.asm));
        self.push("(");
        let p = self.p;
        for (at, &arg) in p.args[u.args as usize..(u.args + u.count) as usize]
            .iter()
            .enumerate()
        {
            if at > 0 {
                self.push(", ");
            }
            self.operand(arg);
        }
        self.push(")");
    }

    /// A naked function's body after its declaration: `{ block ^b0: asm
    /// @asmN(ARGS) unreachable }`, the reference's text.
    fn assembly_function(&mut self, f: &Function, u: AsmUse) -> io::Result<()> {
        self.push("assembly_function ");
        self.sym(f.sym);
        self.push(" {");
        self.line()?;
        self.push("  block ^b0:");
        self.line()?;
        self.push("    asm ");
        self.asm_use(u);
        self.line()?;
        self.push("    unreachable");
        self.line()?;
        self.push("}");
        self.line()
    }

    /// `SIZExALIGN`.
    fn obj(&mut self, (size, align): (u64, u32)) {
        self.num(u128::from(size));
        self.push("x");
        self.num(u128::from(align));
    }

    /// The parameters; an `obj` one is the next C-ABI boundary from
    /// [`Program::abi_objs`]`[objs]`.
    fn params(
        &mut self,
        params: &[Ty],
        mut objs: u32,
        (first, mut facts): (u32, &[(u32, ParamFact)]),
    ) {
        for (id, ty) in params.iter().enumerate() {
            if id > 0 {
                self.push(", ");
            }
            self.push("%p");
            self.num(id as u128);
            self.push(" : ");
            if *ty == Ty::Obj {
                let obj = self.p.abi_objs[objs as usize];
                objs += 1;
                self.obj_ty(obj);
                self.classes("classes=", obj.classes);
            } else {
                self.push(ty.name());
            }
            if let Some((&(at, fact), rest)) = facts.split_first()
                && at == first + id as u32
            {
                self.param_fact(fact);
                facts = rest;
            }
        }
    }

    fn param_fact(&mut self, fact: ParamFact) {
        self.push(match fact {
            ParamFact::Place => return self.push(" [pass=indirect_result]"),
            ParamFact::Result(_) => " [pass=indirect_result, alias=exclusive_result, object_bytes=",
            ParamFact::Unaliased(_) => " [alias=noalias, object_bytes=",
            ParamFact::Readable(_) => " [object_bytes=",
        });
        self.num(u128::from(fact.bytes()));
        self.push("]");
    }

    /// `obj<SIZExALIGN>`.
    fn obj_ty(&mut self, obj: ObjAbi) {
        self.push("obj<");
        self.obj((obj.size, obj.align));
        self.push(">");
    }

    /// ` [KEY=CLASSES]`, when classes are stated.
    fn classes(&mut self, key: &str, classes: Classes) {
        let mut spelled = String::new();
        if classes.spell(&mut spelled) {
            self.push(" [");
            self.push(match classes.shaped() {
                Some(_) if key == "classes=" => "shape=",
                Some(_) => "result_shape=",
                None => key,
            });
            self.push(&spelled);
            self.push("]");
        }
    }

    /// A result type: a C-ABI object's or a scalar's.
    fn result(&mut self, ret: Ty, obj: Option<ObjAbi>) {
        match obj {
            Some(obj) if ret == Ty::Obj => self.obj_ty(obj),
            _ => self.push(ret.name()),
        }
    }

    /// The binding of a function and what a definition's attributes ask of
    /// the backend ([`Program::hints_of`]), in the order of the backend's
    /// keys: one list.
    fn linkage(&mut self, section: Option<&str>, weak: bool, internal: bool, hints: u8) {
        use crate::lints::linkage::{HINT_ALWAYS, HINT_COLD, HINT_INLINE, HINT_NEVER};
        let mut before = " [";
        if let Some(section) = section {
            self.push(before);
            self.push("section=");
            self.push(section);
            before = ", ";
        }
        for (stated, spelled) in [
            (weak, "binding=weak"),
            (internal, "binding=internal"),
            (hints & HINT_ALWAYS != 0, "force_inline=yes"),
            (hints & HINT_INLINE != 0, "inline_hint=yes"),
            (hints & HINT_NEVER != 0, "no_inline=yes"),
            (hints & HINT_COLD != 0, "cold=yes"),
        ] {
            if stated {
                self.push(before);
                self.push(spelled);
                before = ", ";
            }
        }
        if before == ", " {
            self.push("]");
        }
    }

    /// A signature's variadic arity, `noreturn` and object result
    /// classes.
    fn result_facts(&mut self, variadic: bool, noreturn: bool, obj: Option<ObjAbi>) {
        if variadic {
            self.push(" [arity=variadic]");
        }
        if noreturn {
            self.push(" [return=noreturn]");
        }
        if let Some(obj) = obj {
            self.classes("result_classes=", obj.classes);
        }
    }

    fn block(&mut self, block: &Block) -> io::Result<()> {
        self.push("  block ^b");
        self.num(u128::from(block.label));
        self.push(":");
        self.line()?;
        for inst in &self.p.insts[block.first as usize..block.end as usize] {
            self.push("    ");
            self.inst(inst);
            self.line()?;
        }
        self.push("    ");
        match block.term {
            Term::Jump(target) => {
                self.push("jump ^b");
                self.num(u128::from(target));
            }
            Term::Branch { cond, then, els } => {
                self.push("branch ");
                self.operand(cond);
                self.push(", ^b");
                self.num(u128::from(then));
                self.push(", ^b");
                self.num(u128::from(els));
            }
            Term::Return { ty, value } => {
                self.push("return ");
                self.result(ty, self.ret_obj);
                self.push(" ");
                self.operand(value);
            }
            Term::ReturnVoid => self.push("return void"),
            Term::Unreachable => self.push("unreachable"),
        }
        self.line()
    }

    fn dst(&mut self, dst: u32) {
        self.push("%t");
        self.num(u128::from(dst));
        self.push(" = ");
    }

    fn inst(&mut self, inst: &Inst) {
        match *inst {
            Inst::Unary { dst, op, ty, a } => {
                self.dst(dst);
                self.push(match op {
                    UnOp::Neg => "unary neg ",
                    UnOp::Not => "unary not ",
                    UnOp::BitNot => "unary bitnot ",
                    UnOp::Ctz => "unary ctz ",
                    UnOp::Clz => "unary clz ",
                    UnOp::Bswap => "unary bswap ",
                    UnOp::Sqrt => "unary sqrt ",
                    UnOp::Floor => "unary floor ",
                    UnOp::Ceil => "unary ceil ",
                    UnOp::Truncate => "unary ftrunc ",
                    UnOp::Nearest => "unary nearest ",
                });
                self.push(ty.name());
                self.push(" ");
                self.operand(a);
            }
            Inst::Binary { dst, op, ty, a, b } => {
                self.dst(dst);
                self.push("binary ");
                self.push(bin_name(op));
                self.push(" ");
                self.pair(ty, a, b);
            }
            Inst::Cmp {
                dst,
                pred,
                ty,
                a,
                b,
            } => {
                self.dst(dst);
                self.push("cmp ");
                self.push(pred_name(pred));
                self.push(" ");
                self.pair(ty, a, b);
            }
            Inst::Convert {
                dst,
                op,
                to,
                from,
                a,
            } => {
                self.dst(dst);
                self.push("convert ");
                self.push(conv_name(op));
                self.push(" ");
                self.push(to.name());
                self.push(" ");
                self.push(from.name());
                self.push(" ");
                self.operand(a);
            }
            Inst::Copy { dst, ty, a } => {
                self.dst(dst);
                self.push("copy ");
                self.push(ty.name());
                self.push(" ");
                self.operand(a);
            }
            Inst::NonNull { dst, a } => {
                self.dst(dst);
                self.push("copy nonnull ptr ");
                self.operand(a);
            }
            Inst::Load { dst, ty, slot } => {
                self.dst(dst);
                self.push("load ");
                self.push(ty.name());
                self.push(" $s");
                self.num(u128::from(slot));
            }
            Inst::Store { ty, value, slot } => {
                self.push("store ");
                self.push(ty.name());
                self.push(" ");
                self.operand(value);
                self.push(", $s");
                self.num(u128::from(slot));
            }
            Inst::Addr { dst, sym } => {
                self.dst(dst);
                self.push("addr ");
                self.sym(sym);
            }
            Inst::DataAddr { dst, data } => {
                self.dst(dst);
                self.push("addr ");
                self.data(data);
            }
            Inst::SlotAddr { dst, slot } => {
                self.dst(dst);
                self.push("addr $s");
                self.num(u128::from(slot));
            }
            Inst::Index { dst, base, offset } | Inst::Element { dst, base, offset } => {
                self.dst(dst);
                self.push(match *inst {
                    Inst::Element { .. } => "index inbounds u8 ",
                    _ => "index u8 ",
                });
                self.operand(base);
                self.push(", ");
                self.operand(offset);
            }
            Inst::IndexOf {
                dst,
                ty,
                base,
                offset,
            } => {
                self.dst(dst);
                self.push("index ");
                self.push(ty.name());
                self.push(" ");
                self.operand(base);
                self.push(", ");
                self.operand(offset);
            }
            Inst::Vector { dst, op, a, b } => {
                self.dst(dst);
                self.push("vector ");
                self.push(vector_name(op.op));
                for (at, &operand) in [a, b][..op.arity()].iter().enumerate() {
                    self.push(if at == 0 { " " } else { ", " });
                    self.operand(operand);
                }
                if op.takes_immediate() {
                    self.push(", ");
                    self.num(u128::from(op.immediate));
                }
            }
            Inst::Pages { dst, more } => {
                self.dst(dst);
                match more {
                    Some(more) => {
                        self.push("memory_grow ");
                        self.operand(more);
                    }
                    None => self.push("memory_size"),
                }
            }
            Inst::Fused {
                dst,
                ty,
                double,
                args,
            } => {
                self.dst(dst);
                match ty {
                    Ty::V128 => {
                        self.push("vector ");
                        self.push(vector_name(crate::lowered::fused(double)));
                    }
                    _ => {
                        self.push("fma ");
                        self.push(ty.name());
                    }
                }
                let args = &self.p.args[args as usize..args as usize + 3];
                for (at, &operand) in args.iter().enumerate() {
                    self.push(if at == 0 { " " } else { ", " });
                    self.operand(operand);
                }
            }
            Inst::LoadPtr { dst, ty, ptr } => {
                self.dst(dst);
                self.push("load ");
                self.push(ty.name());
                self.push(" ");
                self.operand(ptr);
            }
            Inst::StorePtr { ty, value, ptr } => {
                self.push("store ");
                self.push(ty.name());
                self.push(" ");
                self.operand(value);
                self.push(", ");
                self.operand(ptr);
            }
            Inst::CopyObj { obj, src, dst } => {
                self.push("copyobj ");
                self.obj(self.p.objs[obj as usize]);
                self.push(" ");
                self.operand(src);
                self.push(", ");
                self.operand(dst);
            }
            Inst::LoadVolatile { dst, ty, ptr } => {
                self.dst(dst);
                self.push("load volatile ");
                self.push(ty.name());
                self.push(" ");
                self.operand(ptr);
            }
            Inst::StoreVolatile { ty, value, ptr } => {
                self.push("store volatile ");
                self.push(ty.name());
                self.push(" ");
                self.operand(value);
                self.push(", ");
                self.operand(ptr);
            }
            Inst::VaStart { list } => {
                self.push("va_start ");
                self.operand(list);
            }
            Inst::VaArg { dst, ty, list } => {
                self.dst(dst);
                self.push("va_arg ");
                self.push(ty.name());
                self.push(" ");
                self.operand(list);
            }
            Inst::Atomic { dst, at } => self.atomic(dst, self.p.atomics[at as usize]),
            Inst::Asm { asm, ptr } => {
                self.push("asm @asm");
                self.num(u128::from(asm));
                self.push("(");
                if self.p.assemblies[asm as usize] == Assembly::BlackBox {
                    self.operand(ptr);
                }
                self.push(")");
            }
            Inst::AsmCall { asm, args, count } => {
                self.push("asm ");
                self.asm_use(AsmUse { asm, args, count });
            }
            Inst::Call { dst, ret, call } => self.call(dst, ret, call),
            Inst::EhTry { handler } => {
                self.push("eh_try ^b");
                self.num(u128::from(handler));
            }
            Inst::EhCleanup { handler } => {
                self.push("eh_cleanup ^b");
                self.num(u128::from(handler));
            }
            Inst::EhEnd => self.push("eh_end"),
            Inst::EhCatchAll { selector } => {
                self.push("eh_catch_all, ");
                self.num(u128::from(selector));
            }
            Inst::Exception { dst, ty } => {
                self.dst(dst);
                self.push("exception ");
                self.push(ty.name());
            }
        }
    }

    /// Assembly block `@asmN`: the reference's text.
    fn assembly(&mut self, id: u32, asm: Assembly) -> io::Result<()> {
        match asm {
            Assembly::Inline(at) => {
                let p = self.p;
                self.inline_asm(id, &p.inline_asms[at as usize])?;
            }
            Assembly::BlackBox => {
                self.push("assembly @asm");
                self.num(u128::from(id));
                self.own_header(1);
                self.line()?;
                self.push("  operand ptr 0 -1 1 0 0 {");
                self.line()?;
                self.push("    alternative 1 0 -1 {");
                self.line()?;
                self.groups(AsmRegs::general(self.p.platform))?;
                for close in ["    }", "  }", "}"] {
                    self.push(close);
                    self.line()?;
                }
            }
            // A fence's block: no operand, its text if any.
            Assembly::Fence | Assembly::Barrier | Assembly::Isb | Assembly::Pause => {
                self.push("assembly @asm");
                self.num(u128::from(id));
                self.own_header(0);
                self.line()?;
                let text = match asm {
                    Assembly::Fence => Some("  text \"mfence\""),
                    Assembly::Isb => Some("  text \"isb\""),
                    Assembly::Pause => Some("  text \"pause\""),
                    _ => None,
                };
                if let Some(text) = text {
                    self.push(text);
                    self.line()?;
                }
                self.push("}");
                self.line()?;
            }
        }
        Ok(())
    }

    /// Source assembly block `@asmN`: its header, operands with their
    /// one register alternative, and template pieces.
    fn inline_asm(&mut self, id: u32, asm: &InlineAsm) -> io::Result<()> {
        self.push("assembly @asm");
        self.num(u128::from(id));
        self.push(" ");
        self.push(asm.dialect.name());
        self.push(" ");
        self.push(asm.memory);
        self.push(" ");
        self.num(u128::from(asm.properties));
        self.push(" ");
        self.num(u128::from(asm.state_read));
        self.push(" ");
        self.num(u128::from(asm.state_write));
        self.push(" ");
        self.num(u128::from(asm.args));
        self.push(" {");
        self.line()?;
        for o in &asm.operands {
            self.push("  operand ");
            self.push(match (o.ty, o.bytes) {
                (Some(ty), _) => ty.name(),
                (None, 2) => "obj<2x2>",
                (None, 8) => "obj<8x8>",
                (None, 32) => "obj<32x32>",
                (None, 64) => "obj<64x64>",
                (None, _) => "v128",
            });
            for index in [o.input, o.output] {
                self.push(" ");
                match index {
                    crate::names::NONE => self.push("-1"),
                    at => self.num(u128::from(at)),
                }
            }
            self.push(" ");
            // The exit's number is a write with a flag of its own.
            let exit = matches!(o.regs, AsmRegs::Exit);
            self.num(u128::from(o.access | if exit { 64 } else { 0 }));
            self.push(if o.storage { " 1 0 {" } else { " 0 0 {" });
            self.line()?;
            if exit {
                self.push("  }");
                self.line()?;
                continue;
            }
            self.push(match o.regs {
                AsmRegs::Immediate => "    alternative 4 0 -1 {",
                AsmRegs::Symbol => "    alternative 8 0 -1 {",
                AsmRegs::Label => "    alternative 16 0 -1 {",
                _ if o.early => "    alternative 1 1 -1 {",
                _ => "    alternative 1 0 -1 {",
            });
            self.line()?;
            self.groups(o.regs)?;
            self.push("    }");
            self.line()?;
            self.push("  }");
            self.line()?;
        }
        for bit in (0..24u32).filter(|&bit| asm.clobbers & 1u32 << bit != 0) {
            self.push(match bit / 8 {
                0 => "  clobber st(",
                1 => "  clobber mm",
                _ => "  clobber tmm",
            });
            self.num(u128::from(bit % 8));
            if bit < 8 {
                self.push(")");
            }
            self.line()?;
        }
        for piece in &asm.pieces {
            match piece {
                AsmPiece::Text(text) => {
                    self.push("  text ");
                    self.quoted(text);
                }
                &AsmPiece::Use {
                    operand,
                    bits,
                    shift,
                } => {
                    self.push("  use ");
                    self.num(u128::from(operand));
                    let used = asm.operands.get(operand as usize);
                    self.push(" ");
                    self.num(u128::from(used.map_or(0, |o| o.regs.form())));
                    self.push(" ");
                    self.num(u128::from(bits));
                    self.push(" ");
                    self.num(u128::from(shift));
                }
            }
            self.line()?;
        }
        self.push("}");
        self.line()
    }

    /// The header of a block the compiler writes itself, of `args`
    /// arguments, after its name.
    fn own_header(&mut self, args: u32) {
        self.push(" ");
        self.push(AsmDialect::of(self.p.platform).name());
        self.push(" readwrite 1 0 0 ");
        self.num(u128::from(args));
        self.push(" {");
    }

    /// An operand's register groups, one per line.
    fn groups(&mut self, regs: AsmRegs) -> io::Result<()> {
        const GENERAL: [&str; 13] = [
            "rax", "rcx", "rdx", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15",
        ];
        const KREG: [&str; 7] = ["k1", "k2", "k3", "k4", "k5", "k6", "k7"];
        let regs: &[&str] = match regs {
            AsmRegs::General => &GENERAL,
            AsmRegs::Abcd => &GENERAL[..3],
            AsmRegs::Xmm => &XMM[..16],
            AsmRegs::Zmm => &XMM,
            AsmRegs::Kreg => &KREG,
            AsmRegs::ArmGeneral => &REGISTERS[..29],
            AsmRegs::ArmVector(count) => &XMM[..usize::from(count)],
            AsmRegs::Fixed(name) => &[name],
            AsmRegs::Immediate | AsmRegs::Symbol | AsmRegs::Label | AsmRegs::Exit => &[],
        };
        for reg in regs {
            self.push("      group (");
            self.push(reg);
            self.push(":0)");
            self.line()?;
        }
        Ok(())
    }

    /// `text` quoted as the backend's lexer reads it: `\n`, `\t` and
    /// `\r` escaped, a backslash or quote preceded by a backslash.
    fn quoted(&mut self, text: &str) {
        self.buf.push(b'"');
        for &b in text.as_bytes() {
            match b {
                b'\n' => self.buf.extend_from_slice(b"\\n"),
                b'\t' => self.buf.extend_from_slice(b"\\t"),
                b'\r' => self.buf.extend_from_slice(b"\\r"),
                b'\\' | b'"' => self.buf.extend_from_slice(&[b'\\', b]),
                _ => self.buf.push(b),
            }
        }
        self.buf.push(b'"');
    }

    fn call(&mut self, dst: u32, ret: Ty, call: u32) {
        let p = self.p;
        let site = p.calls[call as usize];
        let abi = match p.call_abis.binary_search_by_key(&call, |&(c, _)| c) {
            Ok(at) => Some(p.call_abis[at].1),
            Err(_) => None,
        };
        let ret_obj = abi.and_then(|a| a.ret);
        if ret == Ty::Obj {
            self.push("%o");
            self.num(u128::from(dst));
            self.push(" = ");
        } else if ret != Ty::Void {
            self.dst(dst);
        }
        self.push("call ");
        self.result(ret, ret_obj);
        self.push(" ");
        self.operand(site.callee);
        self.push("(");
        let args = &p.args[site.args as usize..(site.args + site.count) as usize];
        for (at, &arg) in args.iter().enumerate() {
            if at > 0 {
                self.push(", ");
            }
            self.operand(arg);
        }
        self.push(")");
        // What the call states of arguments past its fixed parameters.
        if let Some(CallAbi {
            tails: (first, end),
            ..
        }) = abi
            && first < end
        {
            self.push(" [");
            let tails = &p.tails[first as usize..end as usize];
            for (at, &(arg, tail)) in tails.iter().enumerate() {
                if at > 0 {
                    self.push(", ");
                }
                let classes = match tail {
                    TailFact::Object(classes) => classes,
                    TailFact::Scalar(ty) => {
                        self.push("argument_type=");
                        self.num(u128::from(arg));
                        self.push(":");
                        self.push(ty.name());
                        continue;
                    }
                };
                self.push(match classes.shaped() {
                    Some(_) => "argument_shape=",
                    None => "classes=",
                });
                self.num(u128::from(arg));
                self.push(":");
                // An object passed in memory states it.
                let mut spelled = String::new();
                if !classes.spell(&mut spelled) {
                    spelled.push_str("memory");
                }
                self.push(&spelled);
            }
            self.push("]");
        }
        if site.sig != u32::MAX {
            self.push(" as (");
            let fixed = abi.map_or(site.count, |a| a.fixed);
            self.params(
                &p.types[site.sig as usize..(site.sig + fixed) as usize],
                abi.map_or(0, |a| a.objs),
                (site.sig, p.facts_of(site.sig, fixed)),
            );
            self.push(") -> ");
            self.result(ret, ret_obj);
            self.result_facts(abi.is_some_and(|a| a.variadic), site.noreturn, ret_obj);
        }
    }

    fn pair(&mut self, ty: Ty, a: Operand, b: Operand) {
        self.push(ty.name());
        self.push(" ");
        self.operand(a);
        self.push(", ");
        self.operand(b);
    }

    fn operand(&mut self, operand: Operand) {
        match operand {
            Operand::Temp(id) => {
                self.push("%t");
                self.num(u128::from(id));
            }
            Operand::Param(id) => {
                self.push("%p");
                self.num(u128::from(id));
            }
            Operand::Int(value) => self.num(u128::from(value)),
            Operand::Lit(at) => {
                let lit = self.p.lits[at as usize];
                self.lit(lit);
            }
            Operand::Sym(sym) => self.sym(sym),
            Operand::Data(id) => self.data(id),
            Operand::Null => self.push("nullptr"),
            Operand::Slot(id) => {
                self.push("$s");
                self.num(u128::from(id));
            }
            Operand::Obj(id) => {
                self.push("%o");
                self.num(u128::from(id));
            }
        }
    }

    fn lit(&mut self, lit: Lit) {
        let bits = lit.bits.get();
        let value = match lit.kind {
            LitKind::Int => return self.num(bits),
            LitKind::F32 => f64::from(f32::from_bits(bits as u32)),
            LitKind::F64 => f64::from_bits(bits as u64),
        };
        if value.is_nan() {
            self.push("nan");
        } else if value.is_infinite() {
            self.push(if value < 0.0 { "-inf" } else { "inf" });
        } else {
            // Writing into a byte vector cannot fail.
            let _ = write!(self.buf, "{value:.17e}");
        }
    }
}

/// The LowIR library's name of vector operation `op`.
fn vector_name(op: VectorOp) -> &'static str {
    (spelling_VectorOp(op).to_str()).expect("the vocabulary is ASCII")
}

fn bin_name(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "add",
        BinOp::Sub => "sub",
        BinOp::Mul => "mul",
        BinOp::Div => "div",
        BinOp::Mod => "mod",
        BinOp::UDiv => "udiv",
        BinOp::UMod => "umod",
        BinOp::And => "and",
        BinOp::Or => "or",
        BinOp::Xor => "xor",
        BinOp::Shl => "shl",
        BinOp::Shr => "shr",
        BinOp::UShr => "ushr",
        BinOp::AddNoWrap => "add nowrap",
        BinOp::SubNoWrap => "sub nowrap",
        BinOp::MulNoWrap => "mul nowrap",
        BinOp::DivExact => "div exact",
        BinOp::ShrExact => "shr exact",
    }
}

fn pred_name(pred: Pred) -> &'static str {
    match pred {
        Pred::Eq => "eq",
        Pred::Ne => "ne",
        Pred::Lt => "lt",
        Pred::Le => "le",
        Pred::Gt => "gt",
        Pred::Ge => "ge",
        Pred::Ult => "ult",
        Pred::Ule => "ule",
        Pred::Ugt => "ugt",
        Pred::Uge => "uge",
    }
}

impl<W: Write> Writer<'_, '_, W> {
    /// An atomic operation.
    fn atomic(&mut self, dst: u32, op: crate::lowered::AtomicOp) {
        use crate::lowered::AtomicKind;
        if op.kind == AtomicKind::Fence {
            self.push("atomic_thread_fence ");
            return self.num(u128::from(op.order));
        }
        if op.kind.defines() {
            self.dst(dst);
        }
        self.push(match op.kind {
            AtomicKind::Load => "atomic_load ",
            AtomicKind::Store => "atomic_store ",
            AtomicKind::Exchange => "atomic_exchange ",
            AtomicKind::CompareExchange => "atomic_compare_exchange ",
            AtomicKind::AddFetch => "atomic_add_fetch ",
            AtomicKind::Fence => unreachable!("a fence has no operand"),
        });
        self.push(op.ty.name());
        self.push(" ");
        let operands: &[Operand] = match op.kind {
            AtomicKind::Load => &[op.ptr],
            AtomicKind::Store => &[op.a, op.ptr],
            AtomicKind::Exchange | AtomicKind::AddFetch => &[op.ptr, op.a],
            AtomicKind::CompareExchange => &[op.ptr, op.a, op.b],
            AtomicKind::Fence => &[],
        };
        for &operand in operands {
            self.operand(operand);
            self.push(", ");
        }
        self.num(u128::from(op.order));
        if op.kind == AtomicKind::CompareExchange {
            self.push(", ");
            self.num(u128::from(op.failure));
        }
    }
}

fn conv_name(op: ConvOp) -> &'static str {
    match op {
        ConvOp::Sext => "sext",
        ConvOp::Zext => "zext",
        ConvOp::Trunc => "trunc",
        ConvOp::SiToFp => "sitofp",
        ConvOp::UiToFp => "uitofp",
        ConvOp::FpToSi => "fptosi",
        ConvOp::FpToUi => "fptoui",
        ConvOp::FpExt => "fpext",
        ConvOp::FpTrunc => "fptrunc",
        ConvOp::TruncExact => "trunc exact",
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Block, Function, Inst, Lit, LitKind, Operand, Program, Term, Ty};
    use super::{CHUNK, Objects, Writer, needs_object, write_program};
    use crate::types::Bits;

    /// Records the longest single write.
    #[derive(Default)]
    struct Longest {
        bytes: Vec<u8>,
        longest: usize,
    }

    impl std::io::Write for Longest {
        fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
            self.longest = self.longest.max(data.len());
            self.bytes.extend_from_slice(data);
            Ok(data.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn one_large_function_streams_in_chunks() {
        let mut p = Program::default();
        let count = 4 * CHUNK as u32 / 16;
        p.insts.extend((0..count).map(|dst| Inst::Copy {
            dst,
            ty: Ty::I32,
            a: Operand::Int(dst),
        }));
        p.blocks.push(Block {
            label: 0,
            first: 0,
            end: count,
            term: Term::ReturnVoid,
        });
        p.functions.push(Function {
            sym: 0,
            params: 0,
            param_count: 0,
            slots: 0,
            slot_count: 0,
            objs: 0,
            ret: Ty::Void,
            noreturn: false,
            entry: false,
            blocks: 0,
            blocks_end: 1,
            declare: false,
            abi: u32::MAX,
            weak: false,
        });
        let mut out = Longest::default();
        write_program(&p, &mut out).unwrap();
        let text = String::from_utf8(out.bytes).unwrap();
        assert!(text.len() > 4 * CHUNK);
        assert_eq!(text.lines().count(), count as usize + 4);
        assert!(text.ends_with("    return void\n}\n"));
        // Each write is at most one chunk plus the line that filled it.
        assert!(out.longest < CHUNK + 64, "a write of {} bytes", out.longest);
    }

    fn spell(bits: u128, kind: LitKind) -> String {
        let p = Program::default();
        let mut sink = std::io::sink();
        let objects = Objects::default();
        let mut w = Writer {
            p: &p,
            buf: Vec::new(),
            out: &mut sink,
            ret_obj: None,
            generated: None,
            objects: &objects,
        };
        w.lit(Lit {
            bits: Bits::new(bits),
            kind,
        });
        String::from_utf8(w.buf).unwrap()
    }

    #[test]
    fn object_spellings_follow_the_reference_alphabet() {
        for plain in [
            "main",
            "1abc",
            "a$b",
            "a.b",
            "_x",
            "caf\u{e9}",
            "\u{65e5}\u{672c}",
        ] {
            assert!(!needs_object(plain), "{plain}");
        }
        for odd in [
            "a-b", "c d", "q\"b", "q\\b", "x@y", "a+b", "a\tb", "ab\u{7f}", "a:b",
        ] {
            assert!(needs_object(odd), "{odd}");
        }
    }

    #[test]
    fn literals_spell_like_the_reference() {
        assert_eq!(
            spell(1.0f64.to_bits().into(), LitKind::F64),
            "1.00000000000000000e0"
        );
        assert_eq!(
            spell(66.0f64.to_bits().into(), LitKind::F64),
            "6.60000000000000000e1"
        );
        assert_eq!(
            spell(73.9f32.to_bits().into(), LitKind::F32),
            "7.39000015258789062e1"
        );
        assert_eq!(
            spell(f32::from_bits(3).to_bits().into(), LitKind::F32),
            "4.20389539297445121e-45"
        );
        assert_eq!(
            spell(5e-324f64.to_bits().into(), LitKind::F64),
            "4.94065645841246544e-324"
        );
        assert_eq!(spell(f32::INFINITY.to_bits().into(), LitKind::F32), "inf");
        assert_eq!(
            spell(f64::NEG_INFINITY.to_bits().into(), LitKind::F64),
            "-inf"
        );
        assert_eq!(
            spell(u128::MAX, LitKind::Int),
            "340282366920938463463374607431768211455"
        );
    }
}
