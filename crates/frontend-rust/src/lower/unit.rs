//! The LowIR unit: its roots and symbol spellings (the native slice of
//! metadata's crate identities and foreign item checking's linkage).
//!
//! A program is rooted at its `main` and spells internal symbols
//! `rg.N`. A library (`--crate-type=lib`) has no entry adapter. Its
//! internal symbols carry the crate identity,
//! `rgc$NAME$DISAMBIGUATOR$internal$rg.N`, where each part is `LEN_HEX`
//! of its bytes. It is rooted at each function the crate publishes
//! (reachable from the root through public bindings, re-exports
//! included), named `rgc$NAME$DISAMBIGUATOR$f$SEGMENT$...$` by its
//! defining module path. In both,
//! every `#[unsafe(no_mangle)]` function is a root named by its
//! identifier, and a foreign function is a declaration named by its
//! identifier. The roots are demanded in definition order, after `main`.

use std::fmt::Write;

use super::{LResult, Lower, UNSUPPORTED};
use crate::lowered::{Function, Ty};
use crate::metadata::export::Unnumbered;
use crate::names::{Crate, DefKind, NONE, PUBLIC, ScopeKind};
use crate::types::ty::{self, TyKind};

/// What a LowIR unit roots and how it spells its symbols.
pub struct Unit<'a> {
    /// A program's selected `main`; a library has none.
    pub main: Option<super::Entry>,
    /// A library's crate name and disambiguator.
    pub library: Option<(&'a str, &'a str)>,
    /// An object unit's crate name and disambiguator: a program whose
    /// internal symbols carry its crate identity.
    pub object: Option<(&'a str, &'a str)>,
    /// The exported definitions and exact linker names.
    pub linkage: &'a crate::lints::linkage::Linkage,
    /// A source core built for a profile: its published functions are its
    /// clients' to instantiate, and it lowers only its exported ones. One
    /// without is lowered as any library, for its text alone.
    pub source_core: bool,
    /// What a source core's unit compiles for its clients.
    pub provided: Provided,
    /// What locates the call sites of caller locations.
    pub sites: Option<&'a super::Sites<'a>>,
    pub platform: crate::configuration::Platform,
    /// Whether the session unwinds (`--panic=unwind`, a hosted build
    /// macro hosts): `catch_unwind` installs a handler.
    pub unwind: bool,
    /// Whether the unit states its object's bindings
    /// ([`crate::lowered::Program::object_view`]).
    pub object_view: bool,
    /// Only a listing needs to retain the course's per-function records.
    pub native: bool,
    /// Whether integer arithmetic checks for overflow, as it does unless
    /// the command says `--overflow-checks=no` ([`super::arith`]).
    pub overflow_checks: bool,
}

/// A source core's concrete functions that its unit compiles for its
/// clients ([`provided`]), in definition order: each a procedure under its
/// own symbol. One the lowering profile refuses stays its clients'
/// template.
#[derive(Default)]
pub struct Provided {
    /// Those it compiles in any case, after the unit's own roots.
    pub roots: Vec<u32>,
    /// Those its clients call where the unit has compiled one for its own
    /// use, and otherwise compile themselves.
    pub offered: Vec<u32>,
}

/// `LEN_HEX` of a symbol part's bytes.
fn part(out: &mut String, text: &str) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let _ = write!(out, "{}_", text.len());
    out.reserve(2 * text.len() + 1);
    for byte in text.bytes() {
        out.push(HEX[usize::from(byte >> 4)] as char);
        out.push(HEX[usize::from(byte & 15)] as char);
    }
}

/// The functions and statics the crate publishes: reachable from the root
/// module through public bindings (imports and re-exports included), whatever
/// their defining modules' visibility, sorted and deduplicated.
fn published(k: &Crate) -> Vec<u32> {
    let mut out = Vec::new();
    let mut seen = vec![false; k.modules.len()];
    let mut queue = vec![0u32];
    seen[0] = true;
    let module_of: crate::names::FxMap<u32, u32> = (0..k.modules.len() as u32)
        .map(|m| (k.modules[m as usize].def, m))
        .collect();
    while let Some(module) = queue.pop() {
        let mut at = k
            .scope_bindings
            .get(k.modules[module as usize].scope as usize)
            .map_or(NONE, |&(first, _)| first);
        while at != NONE {
            let b = &k.bindings[at as usize];
            at = k.binding_next[at as usize];
            if b.access != PUBLIC || b.member {
                continue;
            }
            match k.defs[b.def as usize].kind {
                DefKind::Function | DefKind::Static => out.push(b.def),
                DefKind::Module => {
                    if let Some(&m) = module_of.get(&b.def)
                        && !std::mem::replace(&mut seen[m as usize], true)
                    {
                        queue.push(m);
                    }
                }
                _ => {}
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// What each symbol that the compiler makes for an item begins with.
pub const SYMBOL_PREFIX: &str = "rgc$";

/// A library's symbol prefix, `rgc$NAME$DISAMBIGUATOR$`.
pub fn symbol_prefix(name: &str, disambiguator: &str) -> String {
    let mut id = String::from(SYMBOL_PREFIX);
    part(&mut id, name);
    id.push('$');
    part(&mut id, disambiguator);
    id.push('$');
    id
}

/// The linker name of static `def`, which `#[used]` keeps, in the crate
/// of name and disambiguator `identity`.
pub fn kept_symbol(
    k: &Crate,
    identity: Option<(&str, &str)>,
    linkage: &crate::lints::linkage::Linkage,
    unnumbered: &Unnumbered,
    def: u32,
) -> String {
    if linkage.is_exported(def) {
        return linkage.symbol(k, def).to_owned();
    }
    let id = identity.map_or_else(String::new, |(name, d)| symbol_prefix(name, d));
    match defining_path(k, def) {
        Some(path) => format!("{id}s${path}"),
        None => nested_static_symbol(k, &id, unnumbered, def),
    }
}

/// Whether static `def` is declared `mut` (an imported static's
/// declaration says so: [`crate::metadata`]).
pub fn static_is_mut(k: &Crate, def: u32) -> bool {
    let Some(&d) = k.defs.get(def as usize) else {
        return false;
    };
    if let Some((_, crate::metadata::Decl::Static { mutable, .. })) = k.imported.decl(def) {
        return mutable;
    }
    if d.kind != DefKind::Static || d.file == NONE {
        return false;
    }
    let ast = &k.files[d.file as usize].ast;
    match ast.node(crate::syntax::NodeId::from_index(d.node)).kind {
        crate::syntax::Kind::Item(id) => {
            matches!(
                ast.item(id).kind,
                crate::syntax::ItemKind::Static { mutable: true, .. }
            )
        }
        _ => false,
    }
}

/// Whether `def` is a free item of a module, which has a
/// [`defining_path`]: not an item of a block, impl or trait.
pub fn module_level(k: &Crate, def: u32) -> bool {
    let scope = k.scopes[k.defs[def as usize].scope as usize];
    // A foreign item's own scope is its extern block.
    let foreign = scope.kind == ScopeKind::Rib && scope.parent != NONE;
    let kind = match foreign {
        true => k.scopes[scope.parent as usize].kind,
        false => scope.kind,
    };
    kind == ScopeKind::Module
}

/// A free item's defining module path from the crate root, as
/// `SEGMENT$` parts; [`None`] for an item in a block, impl or trait.
pub fn defining_path(k: &Crate, def: u32) -> Option<String> {
    module_level(k, def).then(|| path_from(k, def))
}

/// Trait member `def`'s path under its module-level trait `trait_def`
/// (the reference's `Trait::member` symbol).
pub fn member_path(k: &Crate, trait_def: u32, def: u32) -> Option<String> {
    let mut path = defining_path(k, trait_def)?;
    part(&mut path, k.names.get(k.defs[def as usize].name));
    path.push('$');
    Some(path)
}

/// [`defining_path`] of a module-level definition.
fn path_from(k: &Crate, def: u32) -> String {
    let d = &k.defs[def as usize];
    let scope = &k.scopes[d.scope as usize];
    let mut names = vec![k.names.get(d.name)];
    let mut module = scope.module;
    // A whole-graph guest crate's root has no parent; its items' paths
    // start with its name, marked apart from any module's, and its key
    // where another crate may have the name.
    while module != 0 && k.modules[module as usize].parent != NONE {
        let m = &k.modules[module as usize];
        names.push(k.names.get(m.name));
        module = m.parent;
    }
    let length = names.iter().map(|name| name.len() + 1).sum();
    let mut path = String::with_capacity(length);
    let krate = k.modules[module as usize].krate;
    if krate > 0 {
        let guest = &k.guests[krate as usize - 1];
        let (name, key) = (k.name(guest.name), k.name(guest.key));
        match name == key {
            true => part(&mut path, &format!("<{name}>")),
            false => part(&mut path, &format!("<{name}@{key}>")),
        }
        path.push('$');
    }
    for name in names.iter().rev() {
        part(&mut path, name);
        path.push('$');
    }
    path
}

/// A source core's functions its unit compiles for its clients: each
/// function of `bodies` (the crate's own) that
/// is one procedure whatever its caller — not generic (nor a generic
/// owner's), defining no opaque result, no closure's or inline
/// constant's body, no intrinsic's fallback — and is not already a root
/// under a linker name of its own (an exported one), a foreign
/// declaration or a naked function. A function that enables target
/// features is its users' to compile, as a generic one is: `core::arch`
/// is 5,000 of core's 22,500 concrete functions and three fifths of
/// their code (rustc compiles an `#[inline]` function where it is used,
/// and each of these is one).
///
/// An `#[inline]` function (each derived method is one) is its users' too,
/// as rustc has it: most of a library's are used by none of its clients.
/// Unless the unit is `optimized`, where such a function ends in its
/// callers, the clients call what the unit compiles for itself. An
/// installed library compiles them all (`inline` says so): it serves
/// clients of every level, and an unoptimized one calls them.
pub fn provided(
    k: &Crate,
    typed: &crate::types::Typed,
    bodies: &[crate::bodies::BodyRecord],
    linkage: &crate::lints::linkage::Linkage,
    (inline, optimized): (bool, bool),
) -> Provided {
    let mut all: Vec<u32> = (bodies.iter())
        .filter(|body| {
            let def = body.def;
            body.closure == NONE
                && body.inline == NONE
                && matches!(body.kind, crate::bodies::BodyKind::Function { .. })
                && typed.params_of(def).is_empty()
                && !typed.reveals_result(def)
                && !k.foreign.contains_key(&def)
                && !typed.naked.contains_key(&def)
                && !linkage.is_exported(def)
                && !k.is_intrinsic_fn(def)
                && !super::declared_intrinsic(k, def)
                && !typed.fn_features.contains_key(&def)
        })
        .map(|body| body.def)
        .collect();
    all.sort_unstable();
    all.dedup();
    let users = |def: &u32| !inline && linkage.inlined(*def);
    let (mut offered, roots) = all.into_iter().partition(users);
    if optimized {
        offered = Vec::new();
    }
    Provided { roots, offered }
}

/// The unit's procedure roots in lowering's order: the entry, then the
/// published and exported functions in definition order (instance
/// discovery's roots).
pub fn roots(k: &Crate, unit: &Unit<'_>) -> Vec<u32> {
    let mut roots = Vec::new();
    if unit.library.is_some() && !unit.source_core {
        let published = published(k);
        roots.extend(published.into_iter().filter(|&def| {
            k.defs[def as usize].kind == crate::names::DefKind::Function
                && !k.foreign.contains_key(&def)
                && module_level(k, def)
        }));
    }
    let exported = unit.linkage.exported.iter().copied();
    roots.extend(exported.filter(|&def| k.defs[def as usize].kind == DefKind::Function));
    roots.sort_unstable();
    roots.dedup();
    if let Some(entry) = unit.main {
        roots.insert(0, entry.def);
    }
    roots
}

impl Lower<'_> {
    /// Spells the unit's symbols and returns its roots other than `main`,
    /// in definition order. Two published procedures with one linker name
    /// are outside the profile; the runtime's and exported names are
    /// [`super::link`]'s.
    pub(super) fn unit_roots(&mut self, unit: &Unit<'_>) -> LResult<Vec<u32>> {
        let k = self.k;
        let mut roots = Vec::new();
        let mut named = Vec::new();
        if let Some((name, disambiguator)) = unit.object {
            let id = symbol_prefix(name, disambiguator);
            self.p.symbols.internal = format!("{id}internal$");
        }
        if let Some((name, disambiguator)) = unit.library {
            let id = symbol_prefix(name, disambiguator);
            self.p.symbols.internal = format!("{id}internal$");
            let published = published(k);
            for def in published {
                // A published static is named by its defining path and
                // made before the procedures.
                if k.defs[def as usize].kind == DefKind::Static
                    && self.init_of[def as usize] != NONE
                    && !unit.linkage.is_exported(def)
                    && let Some(path) = defining_path(k, def)
                {
                    self.data.static_names.insert(def, format!("{id}s${path}"));
                    self.published_statics.push(def);
                    continue;
                }
                // A published foreign function is a root: the library
                // declares it (as the reference does), named by its
                // `link_name` or identifier below.
                if k.defs[def as usize].kind == DefKind::Function && k.foreign.contains_key(&def) {
                    roots.push(def);
                    continue;
                }
                if self.body_of[def as usize] != NONE
                    && !unit.source_core
                    && !unit.linkage.is_exported(def)
                    && let Some(path) = defining_path(k, def)
                {
                    roots.push(def);
                    named.push((def, [id.as_str(), "f$", &path].concat()));
                }
            }
        }
        // An exported static is a named global made before the
        // procedures, in definition order with the published ones.
        for &def in &unit.linkage.exported {
            let symbol = unit.linkage.symbol(k, def).to_owned();
            if k.defs[def as usize].kind == DefKind::Static {
                if self.init_of[def as usize] != NONE {
                    self.data.static_names.insert(def, symbol);
                    self.published_statics.push(def);
                }
                continue;
            }
            if self.body_of[def as usize] == NONE {
                return Err(self.def_error(def, UNSUPPORTED));
            }
            roots.push(def);
            named.push((def, symbol));
        }
        // A `#[used]` static is the unit's storage whatever reads it,
        // under a name the link step keeps it by.
        let identity = unit.library.or(unit.object);
        for &def in &unit.linkage.used {
            if self.init_of[def as usize] != NONE && !self.data.static_names.contains_key(&def) {
                let name = kept_symbol(k, identity, unit.linkage, &self.p.unnumbered, def);
                self.data.static_names.insert(def, name);
                self.published_statics.push(def);
            }
        }
        self.published_statics.sort_unstable();
        // A source core's other module-level statics, which its
        // templates may read: named by path as a published one; a nested
        // one by its number, as the reference's `static$N`
        // (`static-initializer-closure`: `table()`'s `&TABLE`).
        if let (true, Some((name, disambiguator))) = (unit.source_core, unit.library) {
            let id = symbol_prefix(name, disambiguator);
            for &def in &self.initialized {
                if k.defs[def as usize].kind == DefKind::Static
                    && !self.data.static_names.contains_key(&def)
                    && !k.foreign.contains_key(&def)
                {
                    let name = match defining_path(k, def) {
                        Some(path) => format!("{id}s${path}"),
                        None => nested_static_symbol(k, &id, &self.p.unnumbered, def),
                    };
                    self.data.static_names.insert(def, name);
                    self.source_statics.push(def);
                }
            }
        }
        // A foreign declaration is named by its `link_name` or identifier;
        // it takes that name when first demanded ([`super::link`]).
        let mut foreign: Vec<u32> = k.foreign.keys().copied().collect();
        foreign.sort_unstable();
        let mut declared = Vec::new();
        for def in foreign {
            let symbol = unit.linkage.symbol(k, def).to_owned();
            if k.defs[def as usize].kind == DefKind::Static {
                if unit.linkage.weak.contains_key(&def) {
                    self.data.weak.insert(def, ());
                }
                self.data.static_names.insert(def, symbol);
            } else {
                declared.push((def, symbol));
            }
        }
        // A source core's provided function is named by its definition:
        // its metadata records the symbol for its clients.
        if let Some((name, disambiguator)) = unit.library {
            let id = symbol_prefix(name, disambiguator);
            let provided = unit.provided.roots.iter().chain(&unit.provided.offered);
            let declarations = crate::metadata::numbers::in_symbols(self.k, self.typed);
            let number = |def: u32| declarations.map_or(def, |all| all.number(def));
            let name = |def| [id.as_str(), "p$", &number(def).to_string()].concat();
            named.extend(provided.map(|&def| (def, name(def))));
        }
        let mut spellings: Vec<(&str, u32)> = named.iter().map(|(d, s)| (s.as_str(), *d)).collect();
        spellings.sort_unstable();
        for pair in spellings.windows(2) {
            if pair[0].0 == pair[1].0 {
                return Err(self.def_error(pair[0].1.max(pair[1].1), UNSUPPORTED));
            }
        }
        self.p.symbols.named.extend(named);
        self.p.symbols.named.extend(declared);
        roots.sort_unstable();
        Ok(roots)
    }

    /// Names the private statics a library's published statics' values
    /// reach, through statics and promoted objects: the library's storage
    /// too, named by path and made with the published ones in definition
    /// order (the reference's `storage-metadata/shared-roots`).
    pub(super) fn publish_reached_statics(&mut self, unit: &Unit<'_>) {
        let Some((name, disambiguator)) = unit.library else {
            return;
        };
        let id = symbol_prefix(name, disambiguator);
        let mut seen: crate::names::FxMap<u32, ()> = Default::default();
        let mut queue: Vec<super::consteval::Value> = (self.published_statics.iter())
            .filter_map(|def| self.data.values.get(def).cloned())
            .collect();
        let mut reached = Vec::new();
        while let Some(value) = queue.pop() {
            for w in value.iter() {
                let Some(target) = w.pointer_bytes().map(|_| w.bits as u32) else {
                    continue;
                };
                if seen.insert(target, ()).is_some() {
                    continue;
                }
                match &self.data.targets[target as usize] {
                    &super::data::Target::Static(def)
                        if self.init_of[def as usize] != NONE
                            && !self.published_statics.contains(&def)
                            && !self.data.static_names.contains_key(&def)
                            && !self.k.foreign.contains_key(&def) =>
                    {
                        let Some(path) = defining_path(self.k, def) else {
                            continue;
                        };
                        self.data.static_names.insert(def, format!("{id}s${path}"));
                        reached.push(def);
                        queue.extend(self.data.values.get(&def).cloned());
                    }
                    super::data::Target::Object(value, _) => queue.push(value.clone()),
                    _ => {}
                }
            }
        }
        self.published_statics.extend(reached);
        self.published_statics.sort_unstable();
    }

    /// Names the instances that the unit shares with other crates
    /// ([`crate::monomorphization::share`]): a library's own for its
    /// clients, and those its libraries have compiled.
    pub(super) fn name_shared(&mut self, unit: &Unit<'_>) {
        let own = unit.library.map(|(name, d)| symbol_prefix(name, d));
        let symbols = &mut self.p.symbols;
        symbols.sharers.push(own.unwrap_or_default());
        // The first instance of a key has its symbol.
        let mut keys: crate::names::FxSet<u64> = Default::default();
        for &(key, i) in &self.mono.keys {
            if keys.insert(key) {
                symbols
                    .shared
                    .insert(crate::lowered::SYM_INST + i, (0, key));
            }
        }
        let mut sharers: crate::names::FxMap<u32, u32> = Default::default();
        for (&i, external) in &self.mono.external {
            let sharer = *sharers.entry(external.krate).or_insert_with(|| {
                let krate = self.k.imported.artifact(external.krate);
                let prefix = symbol_prefix(&krate.name, &krate.disambiguator);
                symbols.sharers.push(prefix);
                symbols.sharers.len() as u32 - 1
            });
            let named = (sharer, external.key);
            symbols.shared.insert(crate::lowered::SYM_INST + i, named);
        }
    }

    /// Declares imported function `def` by its provider's symbol, with
    /// the parameters and result its signature lowers to.
    pub(super) fn declare_imported(&mut self, def: u32) -> LResult<()> {
        let Some((_, crate::metadata::Decl::Function { symbol, .. })) = self.k.imported.decl(def)
        else {
            return Err(self.def_error(def, UNSUPPORTED));
        };
        self.p.symbols.named.insert(def, symbol.to_owned());
        let types = &self.typed.types;
        // A provider-compiled function's signature is the one its
        // procedure takes ([`crate::monomorphization::Mono::declared`]).
        let sig = match self.mono.declared.get(&def) {
            Some(&sig) => sig,
            None => match self.typed.def_type(def).map(|item| types.kind(item)) {
                Some(TyKind::FnItem { sig, .. }) => sig,
                _ => return Err(self.def_error(def, UNSUPPORTED)),
            },
        };
        self.declare_compiled(def, def, sig)
    }

    /// Declares instance `i`, which a library has compiled
    /// ([`crate::monomorphization::share`]), unless another of the unit's
    /// instances is that one too: its destructor's, once called by name
    /// and once by glue.
    pub(super) fn declare_external(&mut self, i: u32, sig: ty::TyId) -> LResult<()> {
        let sym = crate::lowered::SYM_INST + i;
        let name = self.p.symbols.shared[&sym];
        if self.external.insert(name, ()).is_some() {
            return Ok(());
        }
        let def = self.mono.instances[i as usize].def;
        self.declare_compiled(sym, def, sig)
    }

    /// Declares procedure `sym` of function `def`, which another crate
    /// has compiled with signature `sig`.
    fn declare_compiled(&mut self, sym: u32, def: u32, sig: ty::TyId) -> LResult<()> {
        let types = &self.typed.types;
        let TyKind::Function {
            params,
            result,
            c_abi,
            ..
        } = types.kind(sig)
        else {
            return Err(self.def_error(def, UNSUPPORTED));
        };
        // A C-convention function (its own or a foreign one it publishes)
        // is declared as its provider's foreign functions are.
        if c_abi.is_c() {
            return self.declare_procedure((sym, def), sig, false);
        }
        let params = types.list(params).to_vec();
        let first = self.p.types.len() as u32;
        let result_repr = self
            .repr(result)
            .ok_or_else(|| self.def_error(def, UNSUPPORTED))?;
        if result_repr.out_pointer() {
            self.push_result_place();
        }
        for param in params {
            let repr = self
                .repr(param)
                .ok_or_else(|| self.def_error(def, UNSUPPORTED))?;
            if let Some(ty) = repr.abi() {
                self.p.types.push(ty);
            }
        }
        // A tracked function's caller location is its last parameter, a
        // provider-compiled one's too.
        if self.typed.callers.tracked.contains_key(&def) {
            self.p.types.push(Ty::Ptr);
        }
        let ret = match result_repr.out_pointer() {
            true => Ty::Void,
            false => result_repr.abi().unwrap_or(Ty::Void),
        };
        self.p.functions.push(Function {
            sym,
            params: first,
            param_count: self.p.types.len() as u32 - first,
            slots: first,
            slot_count: 0,
            ret,
            objs: self.p.objs.len() as u32,
            noreturn: result == ty::NEVER,
            entry: false,
            blocks: self.p.blocks.len() as u32,
            blocks_end: self.p.blocks.len() as u32,
            declare: true,
            abi: u32::MAX,
            weak: false,
        });
        Ok(())
    }

    /// Declares foreign function `def` with the parameters and result its
    /// block's convention lowers them to: C's objects whole
    /// ([`super::cabi`]), the Rust convention's by address.
    pub(super) fn declare_foreign(&mut self, def: u32) -> LResult<()> {
        // An `extern_weak` static's function: weak unless a strong
        // declaration joins its name.
        if self.data.weak.contains_key(&def) {
            let sig = self
                .weak_signature(self.static_ty(def))
                .ok_or_else(|| self.def_error(def, UNSUPPORTED))?;
            self.data
                .weak_decls
                .push((def, true, self.p.functions.len() as u32));
            return self.declare_signature(def, sig, true);
        }
        let typed = self.typed;
        let item = (typed.def_type(def)).ok_or_else(|| self.def_error(def, UNSUPPORTED))?;
        let TyKind::FnItem { sig, .. } = typed.types.kind(item) else {
            return Err(self.def_error(def, UNSUPPORTED));
        };
        self.declare_signature(def, sig, false)
    }

    /// Declares procedure `def` (a foreign function, or an `extern_weak`
    /// static's weak function target) with signature `sig`.
    pub(super) fn declare_signature(&mut self, def: u32, sig: ty::TyId, weak: bool) -> LResult<()> {
        self.declare_procedure((def, def), sig, weak)
    }

    /// Declares procedure `sym` of function `def` with signature `sig`.
    fn declare_procedure(
        &mut self,
        (sym, def): (u32, u32),
        sig: ty::TyId,
        weak: bool,
    ) -> LResult<()> {
        let types = &self.typed.types;
        let TyKind::Function {
            params,
            result,
            c_abi: conv,
            ..
        } = types.kind(self.typed.settled_signature(sig))
        else {
            return Err(self.def_error(def, UNSUPPORTED));
        };
        let c_abi = conv.is_c();
        let boundary = |lower: &mut Self, t| match c_abi {
            true => lower
                .c_repr(t)
                .map_err(|message| lower.def_error(def, message)),
            false => Ok((
                lower
                    .repr(t)
                    .ok_or_else(|| lower.def_error(def, UNSUPPORTED))?,
                crate::lowered::Classes::UNSTATED,
            )),
        };
        let first = self.p.types.len() as u32;
        let objs = self.p.abi_objs.len() as u32;
        let result_boundary = boundary(self, result)?;
        let ret_obj = Self::obj_abi(result_boundary).filter(|_| c_abi);
        let out_pointer = result_boundary.0.out_pointer() && !c_abi;
        if out_pointer {
            self.push_result_place();
        }
        for &param in types.list(params) {
            let mut found = boundary(self, param)?;
            if c_abi {
                found = self.passed_as(param, found);
            }
            self.push_param(found, c_abi);
        }
        let ret = match ret_obj {
            Some(_) => Ty::Obj,
            None if out_pointer => Ty::Void,
            None => result_boundary.0.abi().unwrap_or(Ty::Void),
        };
        self.p.functions.push(Function {
            sym,
            params: first,
            param_count: self.p.types.len() as u32 - first,
            slots: first,
            slot_count: 0,
            ret,
            objs: self.p.objs.len() as u32,
            noreturn: result == ty::NEVER,
            entry: false,
            blocks: self.p.blocks.len() as u32,
            blocks_end: self.p.blocks.len() as u32,
            declare: true,
            abi: u32::MAX,
            weak,
        });
        self.record_fn_abi(objs, ret_obj, conv.is_variadic());
        Ok(())
    }
}

/// A source core's nested static `def`'s linker name under symbol prefix
/// `id`: `static$N` of its reference number, as its metadata publishes
/// it.
pub fn nested_static_symbol(
    k: &crate::names::Crate,
    id: &str,
    unnumbered: &Unnumbered,
    def: u32,
) -> String {
    format!("{id}static${}", unnumbered.number(k, def))
}
