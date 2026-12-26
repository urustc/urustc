//! Linker names: one LowIR symbol per exact name.
//!
//! The exported definitions own their names before any body is lowered
//! ([`Lower::link_exports`]). A foreign declaration takes its name when
//! lowering first demands it: a call, a reification or a constant's
//! function pointer ([`Lower::link_foreign_fn`]), a place of a static
//! ([`Lower::link_foreign_static`]), at that node; or a relocation in a
//! static's data, at the first function body's root. The runtime `abort`
//! takes its name when a panic path first needs it ([`Lower::link_abort`],
//! a conflict at the current body's root). The entry's `main` takes its
//! name last, once every procedure is lowered ([`Lower::link_entry`]): a
//! foreign declaration or an export already named `main` conflicts with it
//! at the first function body's root. A name already taken by a
//! declaration or definition of the same kind and LowIR signature is that
//! procedure or global (an alias); another kind or signature is an error.
//!
//! A function's signature key is its lowered boundary: each physical
//! parameter (`u64` and `i64` are one, as are references and raw
//! pointers; a C object by size, alignment and classes), the result,
//! the variadic arity and `noreturn`. A global's is its size, alignment
//! and writability. Each name is keyed once; only declarations and
//! definitions with linker names are, so the table is small.

use super::aggr::Repr;
use super::{LResult, Lower, LowerError};
use crate::lowered::{SYM_ABORT, SYM_MAIN, SYM_UNWIND_RESUME, Sym, Ty};
use crate::names::{DefKind, NONE};
use crate::syntax::NodeId;
use crate::types::ty::{self, TyKind};

pub const INCOMPATIBLE_SYMBOL: &str = "incompatible LowIR symbol declarations";
pub const KIND_CONFLICT: &str = "LowIR symbol kind conflicts with prior declaration";
pub const INCOMPATIBLE_GLOBAL: &str = "incompatible LowIR global declarations";

/// The entry adapter's key: no Rust signature has it.
const ENTRY_KEY: u64 = u64::MAX - 1;

/// A taken linker name: its kind, signature key and owner.
pub(super) struct Entry {
    global: bool,
    key: Box<[u64]>,
    owner: Sym,
}

impl Lower<'_> {
    /// Takes linker `name` for `owner` of `key`: `None` when new, the
    /// existing owner when compatible, else the conflict. The first owner
    /// keeps the name.
    fn link(
        &mut self,
        name: &str,
        global: bool,
        mut key: Vec<u64>,
        owner: Sym,
    ) -> Result<Option<Sym>, &'static str> {
        // std's runtime abort is keyed without `noreturn`: panic_abort
        // declares it `-> !` over std::rt's `()` definition, and the
        // reference links the two in either order (a `u8` result still
        // conflicts; an upstream graph probes `runtime-abort/*`).
        if !global
            && (name == "__rust_abort" || name.ends_with("7___rustc12___rust_abort"))
            && let Some(last) = key.last_mut()
        {
            *last &= !2;
        }
        match self.linker.get(name) {
            None => {
                let key = key.into_boxed_slice();
                self.linker
                    .insert(name.to_owned(), Entry { global, key, owner });
                Ok(None)
            }
            Some(e) if e.global != global => Err(KIND_CONFLICT),
            Some(e) => {
                // A strong declaration joining an `extern_weak` static's
                // symbol makes it strong ([`Lower::bind_weak`]).
                if self.data.weak.contains_key(&e.owner) && !self.data.weak.contains_key(&owner) {
                    self.data.strong.insert(e.owner, ());
                }
                match *e.key == *key {
                    true => Ok(Some(e.owner)),
                    false if global => Err(INCOMPATIBLE_GLOBAL),
                    false => Err(INCOMPATIBLE_SYMBOL),
                }
            }
        }
    }

    /// Reserves the exact linker names that a generated symbol's spelling
    /// could meet: every export and foreign declaration of the unit and
    /// every function or static symbol its crate graph publishes (an
    /// export or a library's foreign declaration, transitive ones too),
    /// used or not, named `rg.` or under the internal prefix (the
    /// reference's `rg.internal.K.` respelling, `generated-*`; review).
    /// Most units have none, and the writer then never compares a
    /// generated name.
    pub(super) fn reserve_exact_names(&mut self, unit: &super::Unit<'_>) {
        let k = self.k;
        let symbols = &mut self.p.symbols;
        let internal = symbols.internal.as_bytes();
        let held = |name: &[u8]| {
            name.starts_with(b"rg.") || !internal.is_empty() && name.starts_with(internal)
        };
        let mut reserved = Vec::new();
        for &def in unit.linkage.exported.iter().chain(k.foreign.keys()) {
            let name = unit.linkage.symbol(k, def);
            if held(name.as_bytes()) {
                reserved.push(name.to_owned());
            }
        }
        // A provider lists the symbols a client could hold.
        for artifact in &k.imported.graph.crates {
            for head in artifact.held_symbols().filter_map(|o| artifact.head_at(o)) {
                if let Some(name) = artifact.symbol(&head).filter(|name| held(name)) {
                    reserved.push(String::from_utf8_lossy(name).into_owned());
                }
            }
        }
        symbols.reserved.extend(reserved);
    }

    /// The owner of taken linker `name`, when a definition (not a
    /// foreign declaration) took it (the default allocator shim).
    pub(super) fn linked_definition(&self, name: &str) -> Option<Sym> {
        let e = self.linker.get(name)?;
        (!e.global && !self.k.foreign.contains_key(&e.owner)).then_some(e.owner)
    }

    /// Function `def`'s signature key.
    fn fn_key(&mut self, def: u32) -> LResult<Vec<u64>> {
        let typed = self.typed;
        let Some(TyKind::FnItem { sig, .. }) =
            typed.def_type(def).map(|item| typed.types.kind(item))
        else {
            return Err(self.def_error(def, super::UNSUPPORTED));
        };
        self.sig_key(def, sig)
    }

    /// The key of function signature `sig`: `def`'s, or the function
    /// pointer `extern_weak` static `def` holds.
    fn sig_key(&mut self, def: u32, sig: ty::TyId) -> LResult<Vec<u64>> {
        let typed = self.typed;
        let TyKind::Function {
            params,
            result,
            c_abi: conv,
            ..
        } = typed.types.kind(typed.settled_signature(sig))
        else {
            return Err(self.def_error(def, super::UNSUPPORTED));
        };
        let c = conv.is_c();
        let mut key = Vec::new();
        let boundary = |lower: &mut Self, t, key: &mut Vec<u64>, result: bool| -> LResult<()> {
            let (repr, classes) = match c {
                true => match lower.c_repr(t) {
                    Ok(found) if !result => lower.passed_as(t, found),
                    found => found.map_err(|message| lower.def_error(def, message))?,
                },
                false => (
                    lower
                        .repr(t)
                        .ok_or_else(|| lower.def_error(def, super::UNSUPPORTED))?,
                    crate::lowered::Classes::UNSTATED,
                ),
            };
            match repr {
                Repr::Obj {
                    size,
                    align,
                    abi: None,
                } if c && classes != crate::lowered::Classes::INDIRECT => {
                    key.extend([Ty::Obj as u64, size, u64::from(align), u64::from(classes.0)])
                }
                // A Rust-ABI aggregate result is the leading out pointer.
                Repr::Obj { abi: None, .. } if result => key.insert(0, Ty::Ptr as u64),
                _ => key.extend(repr.abi().map(|ty| ty as u64)),
            }
            Ok(())
        };
        for &param in typed.types.list(params) {
            boundary(self, param, &mut key, false)?;
        }
        key.push(u64::MAX);
        if result != ty::UNIT && result != ty::NEVER {
            boundary(self, result, &mut key, true)?;
        }
        key.push(u64::from(conv.is_variadic()) | u64::from(result == ty::NEVER) << 1);
        Ok(key)
    }

    /// Static `def`'s global key: size, alignment and writability.
    fn global_key(&self, def: u32) -> Option<Vec<u64>> {
        let t = self.static_ty(def);
        if t == NONE || !self.typed.layouts.get(t).is_sized() {
            return None;
        }
        let layout = self.typed.layouts.get(t);
        let writable = self.static_mutable(def) || layout.interior_mutable();
        Some(vec![
            layout.size.max(u64::from(layout.align)),
            u64::from(layout.align),
            u64::from(writable),
        ])
    }

    /// The exported definitions take their names before any body; a
    /// conflict is the first function body's.
    pub(super) fn link_exports(
        &mut self,
        exported: &[u32],
        symbol: impl Fn(u32) -> String,
    ) -> LResult<()> {
        for &def in exported {
            let global = self.k.defs[def as usize].kind == DefKind::Static;
            let key = match global {
                true => self
                    .global_key(def)
                    .ok_or_else(|| self.def_error(def, super::UNSUPPORTED))?,
                false => self.fn_key(def)?,
            };
            if let Err(message) = self.link(&symbol(def), global, key, def) {
                return Err(self.first_body_error(message));
            }
        }
        Ok(())
    }

    /// The entry's `main` takes its name ([`Platform::entry`]) once every
    /// procedure is lowered: a declaration or definition that has it already
    /// conflicts with it at the first function body's root.
    pub(super) fn link_entry(&mut self) -> LResult<()> {
        match self.link(self.platform.entry(), false, vec![ENTRY_KEY], SYM_MAIN) {
            Err(message) => Err(self.first_body_error(message)),
            Ok(_) => Ok(()),
        }
    }

    /// `message` at the first function body's root; the input's, without
    /// a position, when the unit has no function body (a library of
    /// declarations).
    pub(super) fn first_body_error(&self, message: &'static str) -> LowerError {
        match self.body_of.iter().copied().filter(|&at| at != NONE).min() {
            Some(first) => self.body_root_error(first as usize, message),
            None => LowerError::new(super::INPUT, 0, message),
        }
    }

    /// `message` at body `at`'s root.
    fn body_root_error(&self, at: usize, message: &'static str) -> LowerError {
        let (file, node) = self.b.bodies[at].source;
        if file >= crate::bodies::IMPORTED_FILE {
            return LowerError::new(0, 0, message);
        }
        let offset = self.k.files[file as usize]
            .ast
            .node(NodeId::from_index(node))
            .span
            .lo;
        LowerError::new(file, offset, message)
    }

    /// A source client's imported bodiless function `def` (a source
    /// core's extern block declaration): its exact linker name.
    pub(super) fn imported_declaration(&self, def: u32) -> Option<&str> {
        use crate::metadata::{BodyRef, Decl};
        if !crate::monomorphization::source_client(self.k) {
            return None;
        }
        match self.k.imported.decl(def) {
            Some((
                _,
                Decl::Function {
                    symbol,
                    body: BodyRef::None,
                    intrinsic: false,
                    ..
                },
            )) => Some(symbol),
            _ => None,
        }
    }

    /// Whether function `def` is another crate's of C's convention that
    /// has an exact linker name. This crate may have one of that name too.
    pub(super) fn imports_c_function(&self, def: u32) -> bool {
        let named = |symbol: &[u8]| !symbol.starts_with(super::unit::SYMBOL_PREFIX.as_bytes());
        self.k.imported.symbol(def).is_some_and(named)
            && self.typed.def_type(def).is_some_and(|item| {
                let types = &self.typed.types;
                matches!(types.kind(item), TyKind::FnItem { sig, .. }
                    if matches!(types.kind(sig), TyKind::Function { c_abi, .. } if c_abi.is_c()))
            })
    }

    /// Foreign function `def`'s name, as lowering first demands it: its
    /// own declaration, or the owner's alias. An owner of another
    /// signature is called through its address ([`Lower::clashing`]): the
    /// linker compares no signatures. Another crate's exact name is linked
    /// as the crate's own foreign one (two of core's extern blocks declare
    /// `panic_impl`, which the client's panic handler defines).
    pub(super) fn link_foreign_fn(&mut self, def: u32) -> LResult<Result<(), &'static str>> {
        if self.linked.insert(def, ()).is_some() {
            return Ok(Ok(()));
        }
        if let Some(symbol) = self.imported_declaration(def) {
            let symbol = symbol.to_owned();
            self.p.symbols.named.insert(def, symbol);
        } else if self.imports_c_function(def) {
            let symbol = self.k.imported.symbol(def).unwrap_or_default();
            let symbol = String::from_utf8_lossy(symbol).into_owned();
            self.p.symbols.named.insert(def, symbol);
        }
        let Some(name) = self.p.symbols.named.get(&def).cloned() else {
            return Ok(Ok(()));
        };
        let key = self.fn_key(def)?;
        let owner = match self.link(&name, false, key, def) {
            Err(INCOMPATIBLE_SYMBOL) => {
                self.clashing.insert(def, ());
                Some(self.linker[&name].owner)
            }
            Err(message) => return Ok(Err(message)),
            Ok(owner) => owner,
        };
        if let Some(owner) = owner.filter(|&owner| owner != def) {
            self.foreign_alias.insert(def, owner);
        }
        Ok(Ok(()))
    }

    /// Records `message` at the current body's root, reported once that
    /// procedure is lowered.
    fn body_conflict(&mut self, message: &'static str) {
        if self.link_error.is_none() {
            self.link_error = Some(self.body_root_error(self.f.body, message));
        }
    }

    /// Foreign static `def`'s name, as lowering first demands it. An
    /// `extern_weak` static's names its symbol: a function of the
    /// signature a function pointer (or its `Option`) has, else a global
    /// of its layout; its own storage is an unnamed holder of the
    /// address. A taken name is its owner's ([`super::data`]).
    pub(super) fn link_foreign_static(&mut self, def: u32) -> Result<(), &'static str> {
        if self.linked.insert(def, ()).is_some() {
            return Ok(());
        }
        let weak = self.data.weak.contains_key(&def);
        let t = self.static_ty(def);
        let (global, key) = match (weak && t != NONE)
            .then(|| self.weak_signature(t))
            .flatten()
        {
            Some(sig) => (
                false,
                self.sig_key(def, sig).map_err(|error| error.message)?,
            ),
            None => match self.global_key(def) {
                Some(key) => (true, key),
                None => return Ok(()),
            },
        };
        let name = match self.data.static_names.get(&def) {
            Some(name) => name.clone(),
            None => self.k.names.get(self.k.defs[def as usize].name).to_owned(),
        };
        let owner = match self.link(&name, global, key, def) {
            // Only its address counts ([`super::data`]).
            Err(INCOMPATIBLE_GLOBAL | INCOMPATIBLE_SYMBOL) => Some(self.linker[&name].owner),
            linked => linked?,
        };
        if let Some(owner) = owner.filter(|_| weak) {
            self.data.weak_owner.insert(def, owner);
        }
        Ok(())
    }

    /// Float kernel `sym`'s C library name as a call first needs it:
    /// whether it is declared here (else a compatible foreign
    /// declaration provides it). Its key is a C declaration's of the
    /// same parameters and result; a conflict is the current body's.
    pub(super) fn link_float(&mut self, sym: Sym) -> bool {
        let (_, name, ty, arity) =
            crate::lowered::FLOAT_KERNELS[(sym - crate::lowered::SYM_FLOAT) as usize];
        let mut key = vec![ty as u64; usize::from(arity)];
        key.extend([u64::MAX, ty as u64, 0]);
        self.link_runtime(name, key, sym)
    }

    /// The parameters of runtime function `sym`, which the unit declares or
    /// defines with others.
    pub(super) fn clashing_runtime(&self, sym: Sym) -> Option<Vec<Ty>> {
        let runtime = sym == SYM_ABORT || sym == SYM_UNWIND_RESUME;
        if !(runtime || crate::lowered::is_float(sym)) || !self.clashing.contains_key(&sym) {
            return None;
        }
        Some(match sym {
            SYM_ABORT => Vec::new(),
            SYM_UNWIND_RESUME => vec![Ty::Ptr],
            _ => {
                let at = (sym - crate::lowered::SYM_FLOAT) as usize;
                let (_, _, ty, arity) = crate::lowered::FLOAT_KERNELS[at];
                vec![ty; usize::from(arity)]
            }
        })
    }

    /// The name of the C or compiler runtime's function `sym`, of the
    /// signature `key`: whether it is declared here.
    pub(super) fn link_c_function(&mut self, name: &str, key: Vec<u64>, sym: Sym) -> bool {
        match self.link(name, false, key, sym) {
            Ok(None) => true,
            Ok(Some(_)) => false,
            Err(message) => {
                self.body_conflict(message);
                false
            }
        }
    }

    /// Memory kernel `sym`'s C library name as a call first needs it:
    /// whether it is declared here (`false`: a compatible foreign
    /// declaration provides it), or `None` when the name is not the C
    /// library's in this unit: a definition owns it, or a declaration
    /// of another signature ([`super::memkernel`]).
    pub(super) fn link_memory(&mut self, sym: Sym) -> Option<bool> {
        let name = crate::lowered::MEMORY_KERNELS[(sym - crate::lowered::SYM_MEMORY) as usize].0;
        let (params, result) = crate::lowered::memory_signature(sym, self.platform);
        let mut key: Vec<u64> = params.iter().map(|&ty| ty as u64).collect();
        key.extend([u64::MAX, result as u64, 0]);
        match self.link(name, false, key, sym) {
            Ok(None) => {
                self.p.c_library.insert(sym, ());
                Some(true)
            }
            Ok(Some(owner)) => {
                let declared = (owner as usize) < self.k.defs.len()
                    && (self.k.foreign.contains_key(&owner)
                        || self.imported_declaration(owner).is_some());
                if declared {
                    self.p.c_library.insert(owner, ());
                }
                declared.then_some(false)
            }
            Err(_) => None,
        }
    }

    /// The runtime `abort`'s name as a panic path first needs it:
    /// whether it is declared here (else its owner provides `@abort`).
    pub(super) fn link_abort(&mut self) -> bool {
        self.link_runtime("abort", vec![u64::MAX, 2], SYM_ABORT)
    }

    /// The unwinder's `_Unwind_Resume`, as [`Lower::link_abort`]: the
    /// `unwind` crate declares it too.
    pub(super) fn link_resume(&mut self) -> bool {
        let key = vec![Ty::Ptr as u64, u64::MAX, 2];
        self.link_runtime("_Unwind_Resume", key, SYM_UNWIND_RESUME)
    }

    /// The name of runtime function `sym` of the signature `key`: whether
    /// it is declared here. One of another signature is called through its
    /// address ([`Lower::clashing_runtime`]).
    fn link_runtime(&mut self, name: &str, key: Vec<u64>, sym: Sym) -> bool {
        match self.link(name, false, key, sym) {
            Ok(None) => true,
            Ok(Some(_)) => false,
            Err(INCOMPATIBLE_SYMBOL) => {
                self.clashing.insert(sym, ());
                false
            }
            Err(message) => {
                self.body_conflict(message);
                false
            }
        }
    }
}
