//! Modules and names: module loading, interning, declaration
//! collection, import resolution and lexical name resolution.
//!
//! The phases run in order over one [`Crate`]:
//!
//! 1. [`load`]: the driver's [`SourceProvider`] supplies source files;
//!    each is parsed once and configured, and the module tree is
//!    discovered in configured source order.
//! 2. [`collect`]: one depth-first traversal creates every scope and the
//!    item, generic and module definitions with their bindings.
//! 3. [`imports`]: a dependency worklist resolves use trees and globs.
//! 4. [`resolve`]: bodies are resolved module by module, creating the
//!    pattern, parameter and label definitions and the references.
//!
//! [`text`] renders the typed records. Filesystem and environment access
//! stay in the driver.

pub(crate) mod apit;
pub(crate) mod collect;
mod hygiene;
pub(crate) mod imports;
pub mod intern;
pub(crate) mod legacy;
pub(crate) mod library;
pub(crate) mod load;
pub(crate) mod lookup;
mod nfc;
mod nfc_tables;
pub(crate) mod resolve;
#[cfg(test)]
mod tests;
pub(crate) mod text;
pub(crate) mod walk;

use std::borrow::Cow;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::path::{Path, PathBuf};

use crate::configuration::Config;
use crate::syntax::Ast;
use crate::syntax::config::Configured;

use intern::{Interner, NameId};

pub use nfc::normalized as nfc_normalized;
pub use text::write_records;

/// An absent ID.
pub const NONE: u32 = u32::MAX;
/// The access of a public name.
pub const PUBLIC: u32 = u32::MAX;

/// Fast FxHash for integer and byte-slice keys: 8-byte chunks, direct integer
/// methods (`#[derive(Hash)]` enums hit `write_u8`/`write_u16`), and a single
/// upper-half fold (`h ^ (h >> 32)`) so both `hashbrown`'s low bucket bits and
/// top H2 tag bits / `IdTable`'s upper 32 bits carry full entropy.
#[derive(Default, Clone, Copy)]
pub struct FxHasher(u64);

impl FxHasher {
    #[inline]
    fn add(&mut self, word: u64) {
        const K: u64 = 0xf135_7aea_2e62_a9c5;
        self.0 = self.0.wrapping_add(word).wrapping_mul(K);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let (chunks, rest) = bytes.as_chunks::<8>();
        for &chunk in chunks {
            self.add(u64::from_le_bytes(chunk));
        }
        if !rest.is_empty() {
            let mut tail = [0u8; 8];
            tail[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(tail) ^ ((rest.len() as u64) << 56));
        }
    }

    #[inline]
    fn write_u8(&mut self, value: u8) {
        self.add(u64::from(value));
    }

    #[inline]
    fn write_u16(&mut self, value: u16) {
        self.add(u64::from(value));
    }

    #[inline]
    fn write_u32(&mut self, value: u32) {
        self.add(u64::from(value));
    }

    #[inline]
    fn write_u64(&mut self, value: u64) {
        self.add(value);
    }

    #[inline]
    fn write_usize(&mut self, value: usize) {
        self.add(value as u64);
    }

    #[inline]
    fn write_i8(&mut self, value: i8) {
        self.add(value as u8 as u64);
    }

    #[inline]
    fn write_i16(&mut self, value: i16) {
        self.add(value as u16 as u64);
    }

    #[inline]
    fn write_i32(&mut self, value: i32) {
        self.add(value as u32 as u64);
    }

    #[inline]
    fn write_i64(&mut self, value: i64) {
        self.add(value as u64);
    }

    #[inline]
    fn write_isize(&mut self, value: isize) {
        self.add(value as u64);
    }
}

pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;
pub type FxSet<K> = std::collections::HashSet<K, BuildHasherDefault<FxHasher>>;

/// A name namespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Ns {
    Type = 0,
    Value = 1,
    Macro = 2,
    Lifetime = 3,
    Label = 4,
}

impl Ns {
    pub fn name(self) -> &'static str {
        match self {
            Ns::Type => "type",
            Ns::Value => "value",
            Ns::Macro => "macro",
            Ns::Lifetime => "lifetime",
            Ns::Label => "label",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DefKind {
    Primitive,
    Module,
    Function,
    Struct,
    Constructor,
    Enum,
    Variant,
    Trait,
    /// `trait NAME = BOUNDS;` (unstable): a trait without members whose
    /// uses name its bounds.
    TraitAlias,
    BuiltinTrait,
    Alias,
    Const,
    Static,
    Generic,
    Local,
    Parameter,
    SelfType,
    Macro,
    BuiltinMacro,
    ExternCrate,
    ForeignType,
    Label,
    Lifetime,
    /// The stable identity of an `async` block or closure's body, named
    /// `_` in the value namespace.
    AsyncBlock,
    /// The stable identity of a `gen` block's or `#[coroutine]`
    /// closure's body.
    GeneratorBlock,
}

impl DefKind {
    pub fn name(self) -> &'static str {
        match self {
            DefKind::Primitive => "primitive",
            DefKind::Module => "module",
            DefKind::Function => "function",
            DefKind::Struct => "struct",
            DefKind::Constructor => "constructor",
            DefKind::Enum => "enum",
            DefKind::Variant => "variant",
            DefKind::Trait => "trait",
            DefKind::TraitAlias => "trait-alias",
            DefKind::BuiltinTrait => "builtin-trait",
            DefKind::Alias => "alias",
            DefKind::Const => "const",
            DefKind::Static => "static",
            DefKind::Generic => "generic",
            DefKind::Local => "local",
            DefKind::Parameter => "parameter",
            DefKind::SelfType => "self-type",
            DefKind::Macro => "macro",
            DefKind::BuiltinMacro => "builtin-macro",
            DefKind::ExternCrate => "extern-crate",
            DefKind::ForeignType => "foreign-type",
            DefKind::Label => "label",
            DefKind::Lifetime => "lifetime",
            DefKind::AsyncBlock => "async-block",
            DefKind::GeneratorBlock => "generator-block",
        }
    }

    /// Whether the definition belongs to a body or a generic list, so an
    /// item boundary hides it.
    pub fn is_local(self) -> bool {
        matches!(
            self,
            DefKind::Generic
                | DefKind::Local
                | DefKind::Parameter
                | DefKind::SelfType
                | DefKind::Label
                | DefKind::Lifetime
        )
    }
}

/// `Def::flags`: a unit constructor (struct or variant), usable as a
/// pattern constant.
pub const DEF_UNIT: u8 = 1;
/// `Def::flags`: a tuple constructor.
pub const DEF_TUPLE: u8 = 2;
/// `Def::flags`: a `#[non_exhaustive]` struct, enum or variant, which other
/// crates neither construct nor match as complete.
pub const DEF_OPEN: u8 = 4;

/// One definition: 28 bytes.
#[derive(Clone, Copy, Debug)]
pub struct Def {
    pub ns: Ns,
    pub kind: DefKind,
    pub flags: u8,
    pub name: NameId,
    pub scope: u32,
    /// [`PUBLIC`] or the ID of the module it is restricted to.
    pub access: u32,
    pub file: u32,
    pub node: u32,
    pub members: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ScopeKind {
    Module,
    /// A free item's own scope: generics and parameters.
    Item,
    /// The scope of an item directly inside an impl or trait, which sees
    /// the impl's generics and `Self`.
    AssocItem,
    /// A struct, union or enum: `Self` names the type.
    Adt,
    Trait,
    Impl,
    Block,
    Closure,
    /// An `async` or `gen` block: it captures locals but hides labels.
    Async,
    /// Arms, conditions, labels, loop patterns, bounds and binders.
    Rib,
    Library,
}

/// One scope: 16 bytes (with namespace binding bitmask in the trailing byte).
#[derive(Clone, Copy, Debug)]
pub struct Scope {
    pub module: u32,
    pub parent: u32,
    /// For an ADT scope, the type's definition; for a function's item
    /// scope, the function; otherwise [`NONE`].
    pub owner: u32,
    pub kind: ScopeKind,
    pub barrier: bool,
    /// The scope holds an unexpanded item or statement macro.
    pub pending: bool,
    /// Bitmask of namespaces (`1 << (ns as u8)`) that have at least one binding in this scope.
    pub ns_mask: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Origin {
    Direct,
    Import,
    Glob,
}

/// One namespace binding.
#[derive(Clone, Copy, Debug)]
pub struct Binding {
    pub scope: u32,
    pub name: NameId,
    pub def: u32,
    pub access: u32,
    /// The import ID of an import or glob binding.
    pub import: u32,
    pub ns: Ns,
    pub origin: Origin,
    pub ambiguous: bool,
    /// Only visible through a path (enum variants, associated items).
    pub member: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Def(u32),
    Associated(u32),
    SelfCtor(u32),
    Pending(u32),
}

/// One resolved reference.
#[derive(Clone, Copy, Debug)]
pub struct Ref {
    pub file: u32,
    pub node: u32,
    pub scope: u32,
    pub ns: Ns,
    pub target: Target,
}

#[derive(Clone, Copy, Debug)]
pub struct Expansion {
    pub file: u32,
    pub node: u32,
    pub scope: u32,
}

/// One module instance.
#[derive(Clone, Copy, Debug)]
pub struct Module {
    pub name: NameId,
    pub file: u32,
    /// The file inclusion (unit) the module's syntax belongs to.
    pub unit: u32,
    pub scope: u32,
    pub parent: u32,
    /// Where the module's items are.
    pub body: load::Body,
    pub def: u32,
    pub no_implicit_prelude: bool,
    /// The crate the module belongs to: 0 for the root crate, `1 + i` for
    /// whole-graph guest `i` ([`Crate::guests`]).
    pub krate: u32,
}

/// A whole-graph guest crate: a crate root after the root crate's module
/// tree, with the preludes the root crate keeps in [`Crate`]'s own
/// fields.
#[derive(Clone, Copy, Debug)]
pub struct GuestRoot {
    pub name: NameId,
    /// Its key in the graph, its name unless two crates share that.
    pub key: NameId,
    /// Whether it names the crates of its own list
    /// ([`Crate::graph_externs`]) and the sysroot's alone.
    pub lists_externs: bool,
    /// Its root module and that module's definition.
    pub module: u32,
    pub def: u32,
    /// Its root file: the files from here to the next guest's are its own.
    pub first_file: u32,
    /// Its edition.
    pub edition: crate::edition::Edition,
    pub extern_prelude: u32,
    pub prelude_import: u32,
    pub source_prelude: u32,
}

/// One loaded source file: its immutable source image, syntax and
/// configuration.
pub struct SourceFile {
    pub text: String,
    pub ast: Ast,
    pub configured: Configured,
}

/// A source the provider supplies.
pub struct Provided {
    /// The canonical cache identity; one parse per identity.
    pub identity: PathBuf,
    pub bytes: Vec<u8>,
}

/// Supplies module source files to the resolver. The driver owns all
/// filesystem access.
pub trait SourceProvider {
    fn exists(&mut self, requested: &Path) -> bool;
    fn load(&mut self, requested: &Path) -> Result<Provided, String>;
}

/// A resolution error: `ERROR: file FILE: OFFSET: MESSAGE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameError {
    pub file: u32,
    pub offset: u32,
    pub message: Cow<'static, str>,
    /// Reported at its raw unit offset without expansion notes, as the
    /// reference's late gate errors are.
    pub unit: bool,
}

impl NameError {
    pub fn new(file: u32, offset: u32, message: impl Into<Cow<'static, str>>) -> NameError {
        NameError {
            file,
            offset,
            message: message.into(),
            unit: false,
        }
    }

    /// This error at its raw unit offset.
    pub fn at_unit(self) -> NameError {
        NameError { unit: true, ..self }
    }
}

/// The root source of a crate.
pub struct RootSource {
    pub text: String,
    /// The requested path of the root, or a virtual root in the current
    /// directory for standard input.
    pub path: PathBuf,
    pub identity: Option<PathBuf>,
}

/// Everything the phases know about one crate.
pub struct Crate {
    pub names: Interner,
    pub files: Vec<SourceFile>,
    pub modules: Vec<Module>,
    pub scopes: Vec<Scope>,
    pub defs: Vec<Def>,
    pub bindings: Vec<Binding>,
    /// `(scope, namespace, name)` to the binding's index.
    pub binding_index: FxMap<u64, u32>,
    /// Indices into [`Crate::bindings`] of bindings created by `use` imports
    /// (`binding.import != NONE`), so passes checking imports skip thousands
    /// of imported library bindings.
    pub import_bindings: Vec<u32>,
    /// How many times a binding was replaced ([`Crate::bind`]): what a
    /// memo of resolutions through bindings is valid for.
    pub rebound: u32,
    /// The next binding of the same scope, in insertion order.
    pub binding_next: Vec<u32>,
    /// The first and last binding of each scope that has bindings.
    pub scope_bindings: Vec<(u32, u32)>,
    pub refs: Vec<Ref>,
    pub expansions: Vec<Expansion>,
    /// `(unit, node)` to the scope a syntax node opens.
    pub scope_of: FxMap<u64, u32>,
    /// `(file, node)` of an anonymous constant other than a literal (an
    /// array length, a repeat count, a const block or a const generic
    /// argument) to the scope it appears in, whose traits its
    /// type-relative paths and method calls see (itoa's `[u8;
    /// Self::MAX_STR_LEN]` in a guest's trait impl), and whether it is a
    /// repeat count, which may name a generic impl's `Self`.
    pub anon_scopes: FxMap<u64, (u32, bool)>,
    /// The inline assembly blocks resolution walked: `(file, node)`,
    /// checked before typing ([`crate::types::asm`]).
    pub asms: Vec<(u32, u32)>,
    /// `(scope, definition, access)` of each type-namespace item an
    /// underscore import (`use m::Tr as _`) names: its traits are in scope
    /// for method lookup. The first
    /// [`crate::metadata::import::Imported::unnamed`] are imported crates'
    /// public ones.
    pub underscore_imports: Vec<(u32, u32, u32)>,
    /// The root crate's name, once expanded.
    pub root_name: String,
    pub library: library::Library,
    /// The extern prelude scope, once something is put in it.
    pub extern_prelude: u32,
    /// The crate root's `#[prelude_import]` glob of a `no_core` crate
    /// (core's `use prelude::rust_2024::*;`), or [`NONE`]. It binds
    /// nothing in the root: once resolved, the module it names is
    /// `source_prelude`, the standard prelude every module falls back to
    /// after the extern prelude (rustc's `Resolver::prelude`).
    pub prelude_import: u32,
    pub source_prelude: u32,
    /// A `no_core` crate's `#[lang = "..."]` structs, enums, variants and
    /// traits (by their type definitions), in collection order: the
    /// language-item path heads `format_args!` spells
    /// ([`Crate::lang_struct`]), the `?` operator's `Continue` and
    /// `Break`, `CoroutineState`, and `TrivialClone`.
    pub lang_structs: Vec<(String, u32)>,
    /// [`Crate::owned_box_def`].
    owned_box: u32,
    pub no_std: bool,
    /// `#![no_core]`: no library, extern crates, preludes or builtin
    /// macros.
    pub no_core: bool,
    /// The root crate's edition; a guest's is its
    /// [`GuestRoot::edition`].
    pub edition: crate::edition::Edition,
    /// A source core or client: its types follow the reference's source
    /// layout model ([`crate::types::layout`]'s niches and byte tags).
    pub source_layout: bool,
    /// Whether the crate is a library of the hosted toolchain
    /// ([`crate::metadata::LIBRARY_PROFILE`]).
    pub source_library: bool,
    /// Whether the crate is compiled for the hosted toolchain: with its
    /// whole graph, as one of the toolchain's libraries, or as a client
    /// of them. Its layouts and calls are the toolchain's own.
    pub hosted: bool,
    /// Each legacy const call's callee path (`node_key`) to the operands
    /// that are its const arguments, in parameter order ([`legacy`]).
    pub legacy_args: FxMap<u64, Vec<u32>>,
    /// Those operands (`node_key`), each a braced const argument.
    pub legacy_operands: FxMap<u64, ()>,
    pub primitives: [u32; 19],
    /// The definition of the crate root module, created only when an
    /// import names the root itself (`use crate as name;`).
    pub root_def: u32,
    /// The flattened use leaves, in import-ID order.
    pub imports: Vec<imports::Import>,
    /// The path segment nodes of every import.
    pub import_segs: Vec<u32>,
    /// Single-segment `use` leaves that name a `macro_rules!` macro in
    /// textual scope: import ID to the macro's definition.
    pub macro_imports: FxMap<u32, u32>,
    /// The builtin macro prelude of an expanded crate: the bang builtins
    /// are definitions `1..=builtin_macros` (none outside expansion).
    pub builtin_macros: u32,
    /// The `test` attribute macro's definition, created when an import
    /// first names it so it never shifts a source definition.
    pub test_macro: u32,
    /// `(unit, field node)` to the module a `pub(in path)`, `pub(crate)`,
    /// `pub(self)` or `pub(super)` struct or union field is restricted to
    /// (reads it as the field's access).
    pub field_access: FxMap<u64, u32>,
    /// A function or static declared in an `extern` block to the block's
    /// node (in the item's unit): type checking takes its ABI and
    /// default safety there.
    pub foreign: FxMap<u32, u32>,
    /// `(unit, node, defs)` of each external block, in collection order
    /// (foreign item checking's `unsafe` requirement), where `defs`
    /// counts the definitions collected before it (the attribute
    /// contracts' item order).
    pub extern_blocks: Vec<(u32, u32, u32)>,
    /// `(unit, path node)` of a type-relative value path with more than
    /// one segment after its resolved base to that count (`T::Out::f`,
    /// `Self::Out::MAX`; `u8::Nothing::MAX` is rejected by the typer).
    pub associated_rest: FxMap<u64, u32>,
    /// The names of the crate's method calls and type-relative member
    /// paths: a source client declares the provider's primitive inherent
    /// members of those names alone.
    pub member_names: FxMap<u32, ()>,
    /// The crates a client imports: their published declarations are
    /// definitions without syntax ([`crate::metadata::import`]).
    pub imported: crate::metadata::import::Imported,
    /// The whole-graph guest crates, in dependency order, and the root
    /// crate's name they may name it by.
    pub guests: Vec<GuestRoot>,
    pub graph_root_name: Option<NameId>,
    /// The guests' own extern lists: the crate that each name is in the
    /// crate of a number.
    pub graph_externs: FxMap<(u32, NameId), u32>,
    /// The root module of the whole-graph crate whose macro transcribed
    /// a `use` leaf's leading `$crate`, by import ID.
    pub graph_dollar: FxMap<u32, u32>,
    /// The [`DefKind::AsyncBlock`] or [`DefKind::GeneratorBlock`] of each
    /// generated body, by the node key of its block or closure; an
    /// `async` closure's is its own body's.
    pub generated: FxMap<u64, u32>,
    /// The root module of each procedural macro crate the command line
    /// names.
    pub procedural_crates: Vec<u32>,
    /// Those crates as extern crates: the root by the crate that has it,
    /// or [`NONE`] for every crate of the session, and its name there.
    pub procedural_externs: FxMap<(u32, NameId), u32>,
    /// The items a procedural macro named with def-site spans, by
    /// binding key and the expansion's context: rustc's def-site hygiene
    /// shows them only to paths the same expansion spelled at its
    /// definition site.
    pub def_site_items: FxMap<(u64, u32), Binding>,
    /// The keys of [`Crate::def_site_items`] by binding scope, in binding
    /// order, so a scope's def-site names are read without a scan.
    pub def_site_scopes: FxMap<u32, Vec<(u64, u32)>>,
    /// Modules a procedural macro named with def-site spans, by
    /// definition: their expansion's context. A def-site `self` or
    /// `super` starts at the nearest one (rustc's `resolve_self`).
    pub def_site_modules: FxMap<u32, u32>,
    /// Member definitions (variants, trait and impl items) a procedural
    /// macro named with def-site spans, by definition: their
    /// expansion's context. rustc matches member names hygienically, so
    /// only that expansion's def-site uses reach them.
    pub def_site_members: FxMap<u32, u32>,
    /// The import segments (indices into [`Crate::import_segs`]) a
    /// procedural macro spelled with def-site spans: its crate and the
    /// expansion's context.
    pub import_sites: FxMap<u32, (u32, u32)>,
    /// Each resolved import's source (the re-export chains): a single
    /// import's first bound binding's scope and name, a glob's source
    /// scope (any name), or [`NONE`].
    pub import_sources: Vec<(u32, NameId)>,
    /// `(file, node)` of each type written as a trait without `dyn`, in
    /// resolution order: a type path naming a trait, or a bare trait
    /// type ([`crate::syntax::Ast::is_bare_object`]).
    pub bare_objects: Vec<(u32, u32)>,
}

pub const PRIMITIVES: [&str; 19] = [
    "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64",
    "u128", "usize", "f32", "f64", "f16", "f128",
];

#[inline(always)]
pub fn binding_key(scope: u32, ns: Ns, name: NameId) -> u64 {
    debug_assert!(name.0 < 1 << 29);
    (u64::from(scope) << 32) | (u64::from(name.0) << 3) | ns as u64
}

pub fn node_key(unit: u32, node: u32) -> u64 {
    (u64::from(unit) << 32) | u64::from(node)
}

/// The bound of an analysis on one body: `bound`, the handout's, in a
/// course unit. The crates Cargo builds have tables and generated bodies
/// no course unit has, so a hosted unit's is wider: it only stops an
/// analysis that would not end.
pub fn room(hosted: bool, bound: u64) -> u64 {
    match hosted {
        true => bound * 64,
        false => bound,
    }
}

impl Crate {
    /// A crate with no syntax, which expansion leaves behind once it
    /// takes its crate.
    pub(crate) fn empty() -> Crate {
        Crate {
            names: intern::Interner::new(),
            files: Vec::new(),
            modules: Vec::new(),
            scopes: Vec::new(),
            defs: Vec::new(),
            bindings: Vec::new(),
            binding_index: FxMap::default(),
            import_bindings: Vec::new(),
            rebound: 0,
            binding_next: Vec::new(),
            scope_bindings: Vec::new(),
            refs: Vec::new(),
            expansions: Vec::new(),
            scope_of: FxMap::default(),
            asms: Vec::new(),
            underscore_imports: Vec::new(),
            root_name: String::new(),
            library: Default::default(),
            extern_prelude: NONE,
            prelude_import: NONE,
            source_prelude: NONE,
            lang_structs: Vec::new(),
            owned_box: NONE,
            no_std: false,
            no_core: false,
            edition: Default::default(),
            source_layout: false,
            source_library: false,
            hosted: false,
            legacy_args: crate::names::FxMap::default(),
            legacy_operands: crate::names::FxMap::default(),
            primitives: [NONE; 19],
            root_def: NONE,
            imports: Vec::new(),
            import_segs: Vec::new(),
            macro_imports: FxMap::default(),
            builtin_macros: 0,
            test_macro: NONE,
            field_access: FxMap::default(),
            foreign: FxMap::default(),
            extern_blocks: Vec::new(),
            associated_rest: FxMap::default(),
            anon_scopes: FxMap::default(),
            member_names: FxMap::default(),
            imported: Default::default(),
            guests: Vec::new(),
            graph_root_name: None,
            graph_externs: FxMap::default(),
            procedural_crates: Vec::new(),
            procedural_externs: FxMap::default(),
            def_site_items: FxMap::default(),
            def_site_scopes: FxMap::default(),
            def_site_modules: FxMap::default(),
            def_site_members: FxMap::default(),
            import_sites: FxMap::default(),
            import_sources: Vec::new(),
            bare_objects: Vec::new(),
            graph_dollar: FxMap::default(),
            generated: FxMap::default(),
        }
    }

    /// The edition of the crate whose syntax `unit` holds: a
    /// whole-graph guest's from its first file on, else the root's.
    pub fn edition_of(&self, unit: u32) -> crate::edition::Edition {
        match self.guests.iter().rev().find(|g| g.first_file <= unit) {
            Some(guest) => guest.edition,
            None => self.edition,
        }
    }

    /// The root module of the crate unit `unit` belongs to.
    pub fn root_of(&self, unit: u32) -> u32 {
        (self.guests.iter().rev())
            .find(|g| g.first_file <= unit)
            .map_or(0, |guest| guest.module)
    }

    #[inline]
    pub fn new_scope(&mut self, module: u32, parent: u32, kind: ScopeKind, barrier: bool) -> u32 {
        let id = self.scopes.len() as u32;
        self.scopes.push(Scope {
            module,
            parent,
            owner: NONE,
            kind,
            barrier,
            pending: false,
            ns_mask: 0,
        });
        id
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn new_def(
        &mut self,
        ns: Ns,
        kind: DefKind,
        name: NameId,
        scope: u32,
        access: u32,
        source: Option<(u32, u32)>,
        members: u32,
    ) -> u32 {
        let id = self.defs.len() as u32;
        let (file, node) = source.unwrap_or((NONE, NONE));
        self.defs.push(Def {
            ns,
            kind,
            flags: 0,
            name,
            scope,
            access,
            file,
            node,
            members,
        });
        id
    }

    /// The definitions outside the imported crates': the crate's own
    /// and the built-in library's, in order. An imported definition has
    /// no source ([`crate::metadata::import::publish`]), so a pass over
    /// what the crate wrote reads these and not a provider's
    /// declarations, however many it publishes.
    pub fn own_defs(&self) -> std::iter::Chain<std::ops::Range<u32>, std::ops::Range<u32>> {
        (0..self.imported.start).chain(self.imported.end..self.defs.len() as u32)
    }

    /// The definitions a pass over the traits visits, in definition
    /// order: the crate's own and, of the imported ones (which have no
    /// source), only the library's published traits.
    pub fn trait_pass_defs(&self) -> impl Iterator<Item = u32> {
        let imported = self.imported.start..self.imported.end;
        let library = self.library.trait_defs();
        let library = (library.into_iter()).filter(move |def| imported.contains(def));
        (0..self.imported.start)
            .chain(library)
            .chain(self.imported.end..self.defs.len() as u32)
    }

    #[inline]
    pub fn binding(&self, scope: u32, ns: Ns, name: NameId) -> Option<&Binding> {
        let sc = self.scopes.get(scope as usize)?;
        if (sc.ns_mask & (1u8 << (ns as u8))) == 0 {
            return None;
        }
        self.binding_index
            .get(&binding_key(scope, ns, name))
            .map(|&at| &self.bindings[at as usize])
    }

    /// Adds or replaces a binding, keeping its first insertion position.
    pub fn bind(&mut self, binding: Binding) -> u32 {
        use std::collections::hash_map::Entry;
        let key = binding_key(binding.scope, binding.ns, binding.name);
        match self.binding_index.entry(key) {
            Entry::Occupied(occ) => {
                let at = *occ.get();
                let had_import = self.bindings[at as usize].import != NONE;
                let has_import = binding.import != NONE;
                self.bindings[at as usize] = binding;
                self.rebound += 1;
                if !had_import && has_import {
                    self.import_bindings.push(at);
                }
                at
            }
            Entry::Vacant(vac) => {
                let at = self.bindings.len() as u32;
                let has_import = binding.import != NONE;
                let s = binding.scope as usize;
                let ns_bit = 1u8 << (binding.ns as u8);
                self.bindings.push(binding);
                self.binding_next.push(NONE);
                vac.insert(at);
                if has_import {
                    self.import_bindings.push(at);
                }
                self.scopes[s].ns_mask |= ns_bit;
                if s >= self.scope_bindings.len() {
                    self.scope_bindings.resize(s + 1, (NONE, NONE));
                }
                let entry = &mut self.scope_bindings[s];
                if entry.0 != NONE {
                    self.binding_next[entry.1 as usize] = at;
                    entry.1 = at;
                } else {
                    *entry = (at, at);
                }
                at
            }
        }
    }

    /// Fast path for [`Crate::bind`] used by metadata import when
    /// `scope_bindings` is already pre-sized and `binding.import == NONE`.
    #[inline]
    pub fn bind_imported(&mut self, binding: Binding) -> u32 {
        use std::collections::hash_map::Entry;
        debug_assert!(binding.import == NONE);
        let key = binding_key(binding.scope, binding.ns, binding.name);
        match self.binding_index.entry(key) {
            Entry::Occupied(occ) => {
                let at = *occ.get();
                self.bindings[at as usize] = binding;
                self.rebound += 1;
                at
            }
            Entry::Vacant(vac) => {
                let at = self.bindings.len() as u32;
                let s = binding.scope as usize;
                let ns_bit = 1u8 << (binding.ns as u8);
                self.bindings.push(binding);
                self.binding_next.push(NONE);
                vac.insert(at);
                self.scopes[s].ns_mask |= ns_bit;
                let entry = &mut self.scope_bindings[s];
                if entry.0 != NONE {
                    self.binding_next[entry.1 as usize] = at;
                    entry.1 = at;
                } else {
                    *entry = (at, at);
                }
                at
            }
        }
    }

    /// Makes room for `more` bindings.
    pub fn reserve_bindings(&mut self, more: usize) {
        self.bindings.reserve(more);
        self.binding_next.reserve(more);
        self.binding_index.reserve(more);
    }

    /// Binds a definition directly in `scope` at the definition's access.
    #[inline]
    pub fn bind_direct(&mut self, scope: u32, def: u32, member: bool) -> u32 {
        let d = self.defs[def as usize];
        self.bind(Binding {
            scope,
            name: d.name,
            def,
            access: d.access,
            import: NONE,
            ns: d.ns,
            origin: Origin::Direct,
            ambiguous: false,
            member,
        })
    }

    /// The crate root's module definition, created on first use.
    pub fn root_module_def(&mut self) -> u32 {
        if self.root_def == NONE {
            self.root_def = self.new_def(Ns::Type, DefKind::Module, NameId(0), 0, PUBLIC, None, 0);
        }
        self.root_def
    }

    /// The root module of the crate module `module` belongs to.
    pub fn crate_root(&self, module: u32) -> u32 {
        match self.modules[module as usize].krate {
            0 => 0,
            g => self.guests[g as usize - 1].module,
        }
    }

    /// The root module of the program's top crate: the last whole-graph
    /// guest, else the crate root.
    pub fn top_root(&self) -> u32 {
        self.guests.last().map_or(0, |g| g.module)
    }

    /// The guest whose source file `file` (a physical unit) is, as `1 +
    /// i`, or 0 for the root crate's.
    pub fn crate_of_file(&self, file: u32) -> u32 {
        self.guests
            .iter()
            .rposition(|g| g.first_file <= file)
            .map_or(0, |i| i as u32 + 1)
    }

    /// The crate that declares definition `def` (0 or `1 + i`).
    pub fn crate_of_def(&self, def: u32) -> u32 {
        let scope = self.defs[def as usize].scope;
        self.modules[self.scopes[scope as usize].module as usize].krate
    }

    /// The root module of crate `krate` (0 or `1 + i`).
    pub fn root_of_crate(&self, krate: u32) -> u32 {
        match krate {
            0 => 0,
            g => self.guests[g as usize - 1].module,
        }
    }

    /// The extern prelude scope of the crate of `module`, or [`NONE`].
    pub fn extern_prelude_of(&self, module: u32) -> u32 {
        match self.modules.get(module as usize).map_or(0, |m| m.krate) {
            0 => self.extern_prelude,
            g => self.guests[g as usize - 1].extern_prelude,
        }
    }

    /// The `#[prelude_import]` of the crate of `module`, or [`NONE`].
    pub fn prelude_import_of(&self, module: u32) -> u32 {
        match self.modules.get(module as usize).map_or(0, |m| m.krate) {
            0 => self.prelude_import,
            g => self.guests[g as usize - 1].prelude_import,
        }
    }

    /// The source prelude module scope of the crate of `module`, or
    /// [`NONE`].
    pub fn source_prelude_of(&self, module: u32) -> u32 {
        match self.modules.get(module as usize).map_or(0, |m| m.krate) {
            0 => self.source_prelude,
            g => self.guests[g as usize - 1].source_prelude,
        }
    }

    /// What an analysis whose bound on one body is `bound`, the handout's,
    /// allows here ([`room`]).
    pub fn room(&self, bound: u64) -> u64 {
        room(self.hosted, bound)
    }

    /// Whether the crate is compiled apart for the hosted toolchain: its
    /// code and that of its graph's crates must agree on their own.
    pub fn separate(&self) -> bool {
        self.hosted && self.guests.is_empty()
    }

    /// The root scope of the crate named `name` that a whole-graph crate
    /// of `module` may name: the root crate or an earlier guest. A guest
    /// with an extern list names that list's crates, then the sysroot's
    /// by their keys.
    pub fn graph_crate(&self, name: NameId, module: u32) -> Option<u32> {
        let current = self.modules[module as usize].krate;
        if self.guests.is_empty() || current == 0 {
            return None;
        }
        let root = |g: &GuestRoot| self.modules[g.module as usize].scope;
        let lists = self.guests[current as usize - 1].lists_externs;
        if lists && let Some(&target) = self.graph_externs.get(&(current, name)) {
            return Some(root(&self.guests[target as usize - 1]));
        }
        if self.graph_root_name == Some(name) {
            return Some(0);
        }
        let mut earlier = self.guests[..current as usize - 1].iter();
        if !lists {
            return earlier.rfind(|g| g.name == name).map(root);
        }
        matches!(self.name(name), "alloc" | "std" | "proc_macro" | "test")
            .then(|| earlier.rfind(|g| g.key == name).map(root))?
    }

    /// The extern prelude scope of the crate of `module`, created on
    /// first use.
    pub fn ensure_extern_prelude_of(&mut self, module: u32) -> u32 {
        match self.modules[module as usize].krate {
            0 => self.ensure_extern_prelude(),
            g => {
                let guest = g as usize - 1;
                if self.guests[guest].extern_prelude == NONE {
                    let root = self.guests[guest].module;
                    self.guests[guest].extern_prelude =
                        self.new_scope(root, NONE, ScopeKind::Library, true);
                }
                self.guests[guest].extern_prelude
            }
        }
    }

    /// Whether `ctx`'s module and scope are a crate root's.
    pub fn is_root_scope(&self, module: u32, scope: u32) -> bool {
        self.crate_root(module) == module && self.modules[module as usize].scope == scope
    }

    /// Whether module `inner` is `outer` or inside it.
    pub fn is_within(&self, mut inner: u32, outer: u32) -> bool {
        loop {
            if inner == outer {
                return true;
            }
            if inner == NONE {
                return false;
            }
            inner = self.modules[inner as usize].parent;
        }
    }

    /// Whether a name of `access` is visible from `module`.
    pub fn accessible(&self, access: u32, module: u32) -> bool {
        access == PUBLIC || self.is_within(module, access)
    }

    /// The innermost module that holds both `a` and `b`: a name visible
    /// from it is visible from both.
    pub fn enclosing_both(&self, mut a: u32, b: u32) -> u32 {
        while !self.is_within(b, a) {
            a = self.modules[a as usize].parent;
        }
        a
    }

    /// The narrower of two accesses that are both visible from one module.
    pub fn narrower(&self, a: u32, b: u32) -> u32 {
        if a == PUBLIC {
            b
        } else if b == PUBLIC || self.is_within(a, b) {
            a
        } else {
            b
        }
    }

    pub fn name(&self, id: NameId) -> &str {
        self.names.get(id)
    }
}

/// Runs every phase and returns the typed name facts.
pub fn resolve_crate(
    root: RootSource,
    provider: &mut dyn SourceProvider,
    config: &Config,
) -> Result<Crate, NameError> {
    let loaded = load::load(root, provider, config, false)?;
    let mut krate = collect::collect(loaded)?;
    imports::resolve_imports(&mut krate)?;
    resolve::resolve_bodies(&mut krate)?;
    Ok(krate)
}
