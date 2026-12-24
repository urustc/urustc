//! A client's imported crates: the admitted graph's published
//! declarations as definitions without syntax.
//!
//! [`publish`] runs after the builtin macro prelude and before the
//! client's own items: each crate, dependencies first, publishes its
//! root module and then each declaration in ordinal order (the
//! reference's definition numbering: a client's first item follows every
//! graph crate's root and published declarations, transitive crates
//! included). Each published module is a library scope holding its public
//! bindings, re-exports bound to the original definition, so paths,
//! imports and globs resolve through the provider's namespace and never
//! reach a private module. Each `--extern` alias enters the extern
//! prelude; a crate the graph only reaches through another provider has
//! no name in the client.

use super::{Artifact, Decl, DeclKind, Graph, Head, ROOT};
use crate::names::{Binding, Crate, DefKind, NONE, Ns, Origin, PUBLIC, ScopeKind};

/// A record naming a declaration or crate its graph lacks, met when it
/// is decoded (admission checked the artifact's framing).
const BAD_REFERENCE: &str = "invalid metadata declaration reference";

/// The imported crates of a client crate.
#[derive(Default)]
pub struct Imported {
    pub graph: Graph,
    /// Per graph crate, its root module's definition; declaration `o`
    /// is definition `roots[c] + 1 + o`.
    pub roots: Vec<u32>,
    /// The imported definitions, `start..end`.
    pub start: u32,
    pub end: u32,
    /// Per graph crate, its first exported macro's definition: its
    /// macros follow its declarations (version 17).
    pub macro_starts: Vec<u32>,
    /// The imports whose leading `$crate` an imported macro transcribed,
    /// and that macro's graph crate: the path starts at its root.
    pub dollar_imports: crate::names::FxMap<u32, u32>,
    /// How many of [`Crate::underscore_imports`] are the imported crates'
    /// public ones: the first.
    pub unnamed: usize,
    /// The namespace bindings of primitive types (version 23) as `(scope,
    /// name, private, index)`: the client's primitives are made after
    /// expansion ([`bind_primitives`]).
    pub primitive_bindings: Vec<(u32, crate::names::intern::NameId, bool, u32)>,
    /// The source cores' role bindings by spelling, diagnostic items then
    /// language items: the bound definition ([`Imported::source_role`]).
    roles: [crate::names::FxMap<Box<str>, u32>; 2],
    /// The roles of each bound definition, by tag and definition: its
    /// crate and its first role there ([`Imported::role_of`]).
    role_names: crate::names::FxMap<(u8, u32), (u32, u32)>,
    /// The inherent members libraries of the graph declare for another
    /// crate's types and object traits, by their owner: each one's crate
    /// and record (version 41).
    extensions: crate::names::FxMap<u32, Vec<(u32, super::MemberRecord)>>,
    /// Per graph crate, whether the client's source names it.
    named: Vec<bool>,
}

/// A crate's identity word in type identities: FNV-1a over its name and
/// disambiguator, never zero (a crate outside a source graph).
pub fn identity_word(name: &str, disambiguator: &str) -> u32 {
    let bytes = name.bytes().chain([0xff]).chain(disambiguator.bytes());
    let hash = bytes.fold(0x811c_9dc5u32, |hash, b| {
        (hash ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    hash.max(1)
}

/// A variant's crate word in type identities: its crate's, with its name.
pub fn variant_word(krate: u32, name: &str) -> u32 {
    let hash = name.bytes().fold(krate, |hash, b| {
        (hash ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    hash.max(1)
}

impl Imported {
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    /// Whether the crate graph holds a source core.
    pub fn has_source_core(&self) -> bool {
        self.graph.crates.iter().any(|a| a.is_source_core())
    }

    /// Whether `def` is an imported definition.
    pub fn contains(&self, def: u32) -> bool {
        (self.start..self.end).contains(&def)
    }

    /// The positions of imported legacy const function `def`'s const
    /// arguments in its direct calls' operands.
    pub fn legacy_positions(&self, def: u32) -> Option<&[u32]> {
        let (c, ordinal) = self.origin(def)?;
        (self.graph.crates.get(c as usize)?.legacy()).positions(ordinal)
    }

    /// Whether `def` is declared by a `provided-contracts-v1` source
    /// provider, whose clients' trait-qualified calls resolve their
    /// implementation after typing (`provided-profile`).
    pub fn provided_contract(&self, def: u32) -> bool {
        self.origin(def).is_some_and(|(c, _)| {
            self.graph.crates[c as usize].source.as_deref()
                == Some(crate::metadata::profiles::PROVIDED_CONTRACTS)
        })
    }

    /// Whether any graph crate publishes a legacy const function.
    pub fn has_legacy(&self) -> bool {
        self.graph.crates.iter().any(|a| a.has_legacy())
    }

    /// Whether `def` is a foreign static another crate publishes: external
    /// storage without a value, as the crate's own foreign statics.
    pub fn foreign_static(&self, def: u32) -> bool {
        self.contains(def)
            && matches!(
                self.decl(def),
                Some((_, super::Decl::Static { foreign: true, .. }))
            )
    }

    /// The graph crate and ordinal ([`ROOT`] for a root module) of
    /// imported definition `def`.
    pub fn origin(&self, def: u32) -> Option<(u32, u32)> {
        if !self.contains(def) {
            return None;
        }
        let c = self.roots.partition_point(|&root| root <= def) - 1;
        let root = self.roots[c];
        Some((c as u32, if def == root { ROOT } else { def - root - 1 }))
    }

    /// Imported function `def`'s head flags (`0` for any other
    /// definition): read without its payload.
    fn head_flags(&self, def: u32) -> u8 {
        match self.origin(def) {
            Some((c, ordinal)) if ordinal != ROOT => {
                (self.artifact(c).head_at(ordinal)).map_or(0, |head| head.flags)
            }
            _ => 0,
        }
    }

    /// Whether a crate of the graph shares type identities with its
    /// clients ([`Artifact::provides`]).
    pub fn shares_identities(&self) -> bool {
        self.graph.crates.iter().any(|a| a.provides())
    }

    /// Graph crate `c`'s identity word ([`identity_word`]).
    pub fn word_of(&self, c: u32) -> u32 {
        let artifact = self.artifact(c);
        identity_word(&artifact.name, &artifact.disambiguator)
    }

    /// A providing core's definition `def`'s identity across units
    /// ([`crate::types::typeid`]): its number in its provider's
    /// compilation (its head's link) and its crate's identity word; a
    /// variant is its enum's, its name folded into the word.
    pub fn identity(&self, def: u32) -> Option<[u32; 2]> {
        let (c, ordinal) = self.origin(def)?;
        let artifact = self.artifact(c);
        if ordinal == ROOT || !artifact.provides() {
            return None;
        }
        let head = artifact.head_at(ordinal)?;
        let word = self.word_of(c);
        if head.kind == DeclKind::Variant {
            let owner = artifact.head_at(head.link)?;
            return Some([owner.link, variant_word(word, artifact.name(head.name))]);
        }
        Some([head.link, word])
    }

    /// Imported declaration `def`'s kind, read from its head: what a
    /// question about the kind alone asks, without its payload.
    pub fn kind(&self, def: u32) -> Option<DeclKind> {
        match self.origin(def)? {
            (_, ROOT) => None,
            (c, ordinal) => self.artifact(c).head_at(ordinal).map(|head| head.kind),
        }
    }

    /// Imported function or static `def`'s linker symbol's bytes, read
    /// without the rest of its payload.
    pub fn symbol(&self, def: u32) -> Option<&[u8]> {
        match self.origin(def)? {
            (_, ROOT) => None,
            (c, ordinal) => {
                let artifact = self.artifact(c);
                artifact.symbol(&artifact.head_at(ordinal)?)
            }
        }
    }

    /// Whether `def` is a source core's bodiless declared intrinsic
    /// ([`super::HEAD_INTRINSIC`]).
    pub fn intrinsic(&self, def: u32) -> bool {
        self.head_flags(def) & super::HEAD_INTRINSIC != 0
    }

    /// Whether `def` is a function its provider's unit defines for its
    /// clients ([`super::HEAD_PROVIDED`]): called by its symbol.
    pub fn provided(&self, def: u32) -> bool {
        self.head_flags(def) & super::HEAD_PROVIDED != 0
    }

    /// Whether `def` is an imported `#[fundamental]` type or trait.
    pub fn fundamental(&self, def: u32) -> bool {
        self.head_flags(def) & super::HEAD_FUNDAMENTAL != 0
    }

    /// Whether `def` is an imported trait with head flag `mark`
    /// ([`super::HEAD_SPECIALIZATION`] or its marker's).
    pub fn trait_mark(&self, def: u32, mark: u8) -> bool {
        self.trait_flags(def) & mark != 0
    }

    /// Imported trait `def`'s head flags; 0 for another declaration.
    pub fn trait_flags(&self, def: u32) -> u8 {
        match self.head_flags(def) {
            0 => 0,
            flags if self.kind(def) == Some(DeclKind::Trait) => flags,
            _ => 0,
        }
    }

    /// Whether imported function `def` was safe before edition 2024
    /// ([`super::HEAD_WAS_SAFE`]).
    pub fn was_safe(&self, def: u32) -> bool {
        self.function_marks(def) & super::HEAD_WAS_SAFE != 0
    }

    /// An imported function's head's `sub`; 0 for another declaration.
    fn function_marks(&self, def: u32) -> u8 {
        let head = self
            .origin(def)
            .and_then(|(c, o)| self.artifact(c).head_at(o));
        head.filter(|head| head.kind == DeclKind::Function)
            .map_or(0, |head| head.sub)
    }

    /// Whether an optimized client compiles its own copy of provided
    /// function `def` for its direct calls ([`super::HEAD_COPIED`]).
    pub fn copied(&self, def: u32) -> bool {
        self.function_marks(def) & super::HEAD_COPIED != 0
    }

    /// Whether imported function `def` checks overflow as its client does
    /// ([`super::HEAD_INHERITS`]).
    pub fn inherits_checks(&self, def: u32) -> bool {
        self.function_marks(def) & super::HEAD_INHERITS != 0
    }

    /// Whether imported function `def` or what it calls does, so that a
    /// client with other checks than its provider's compiles it.
    pub fn follows_checks(&self, def: u32) -> bool {
        self.function_marks(def) & (super::HEAD_INHERITS | super::HEAD_FOLLOWS) != 0
    }

    /// What imported function `def`'s attributes ask of its generated
    /// code ([`crate::lints::linkage::Linkage::hints`]).
    pub fn hints(&self, def: u32) -> u8 {
        const HINTS: u8 = super::HEAD_COPIED - 1;
        (self.function_marks(def) & HINTS) >> super::HEAD_HINTS
    }

    /// Whether `def` is an inline constant of a provider's body
    /// ([`super::HEAD_INLINE_CONST`]).
    pub fn inline_const(&self, def: u32) -> bool {
        let head = self
            .origin(def)
            .and_then(|(c, o)| self.artifact(c).head_at(o));
        head.is_some_and(|h| h.kind == DeclKind::Const && h.sub == super::HEAD_INLINE_CONST)
    }

    /// Whether imported function `def`'s provider was compiled with
    /// overflow checks ([`super::link::Link::checks`]).
    pub fn checks_overflow(&self, def: u32) -> bool {
        self.origin(def)
            .is_none_or(|(c, _)| self.artifact(c).link.checks)
    }

    /// Whether imported function `def` is one the constant evaluator may
    /// run ([`super::HEAD_CONST`]).
    pub fn const_fn(&self, def: u32) -> bool {
        self.head_flags(def) & super::HEAD_CONST != 0
    }

    /// The definition of declaration `ordinal` of graph crate `c`.
    pub fn def_of(&self, c: u32, ordinal: u32) -> u32 {
        match ordinal {
            ROOT => self.roots[c as usize],
            o if o < self.graph.crates[c as usize].decl_count() => self.roots[c as usize] + 1 + o,
            _ => super::refuse(super::wire::Malformed(BAD_REFERENCE)),
        }
    }

    /// The definition a reference of crate `c`'s artifact names: crate
    /// 0 is `c` itself, crate `k` its `k`-th dependency.
    pub fn def_in(&self, c: u32, krate: u32, ordinal: u32) -> u32 {
        self.def_of(self.crate_named(c, krate), ordinal)
    }

    /// The crate that crate `c`'s records number `krate`: itself, then its
    /// dependencies.
    pub fn crate_named(&self, c: u32, krate: u32) -> u32 {
        match krate {
            0 => c,
            k => match self.graph.crates[c as usize].deps.get(k as usize - 1) {
                Some(&target) => target,
                None => super::refuse(super::wire::Malformed(BAD_REFERENCE)),
            },
        }
    }

    /// The macro definition a macro binding of crate `c`'s artifact names
    /// ([`super::macros::MacroBinding`]).
    fn macro_in(&self, c: u32, krate: u32, index: u32) -> u32 {
        let target = self.crate_named(c, krate);
        if index as usize >= self.artifact(target).macros.len() {
            super::refuse(super::wire::Malformed(BAD_REFERENCE));
        }
        self.macro_starts[target as usize] + index
    }

    /// The graph crate and index of imported macro definition `def`.
    pub fn macro_origin(&self, def: u32) -> Option<(u32, u32)> {
        let c = self.macro_starts.partition_point(|&start| start <= def);
        let c = c.checked_sub(1)?;
        let index = def - self.macro_starts[c];
        ((index as usize) < self.artifact(c as u32).macros.len()).then_some((c as u32, index))
    }

    /// The graph crate and the rules' text of imported macro definition
    /// `def`.
    pub fn macro_body(&self, def: u32) -> (u32, &str) {
        let (c, index) = self.macro_origin(def).expect("an imported macro");
        (c, &self.artifact(c).macros[index as usize].body)
    }

    /// Graph crate `target`'s number in crate `c`'s references: 0 for
    /// `c` itself, `k` for its `k`-th dependency
    /// ([`Imported::crate_named`]'s inverse); `None` if `c` does not depend on it.
    pub fn crate_in(&self, c: u32, target: u32) -> Option<u32> {
        if target == c {
            return Some(0);
        }
        let deps = &self.graph.crates[c as usize].deps;
        (deps.iter().position(|&d| d == target)).map(|at| at as u32 + 1)
    }

    /// The root module definition `extern crate NAME;` names: the crate
    /// of `--extern [noprelude:]NAME=FILE`.
    pub fn extern_root(&self, name: &str) -> Option<u32> {
        self.extern_crate(name).map(|c| self.roots[c as usize])
    }

    /// Notes that the client's source names the crate whose root module
    /// is `root`, if that is an imported crate's.
    pub fn name_root(&mut self, root: u32) {
        if let Ok(c) = self.roots.binary_search(&root) {
            self.named[c] = true;
        }
    }

    /// The graph crates that the client's source names.
    pub fn named(&self) -> Vec<u32> {
        let named = (0..).zip(&self.named).filter(|(_, named)| **named);
        named.map(|(c, _)| c).collect()
    }

    /// The graph crate an `extern crate` of `name` names.
    pub fn extern_crate(&self, name: &str) -> Option<u32> {
        self.graph.externs.iter().find(|e| e.0 == name).map(|e| e.1)
    }

    /// Where function `def` is defined, if its calls may report it
    /// ([`super::SITED`]): its path, line and column.
    pub fn definition_site(&self, def: u32) -> Option<(String, u32, u32)> {
        let (c, super::Decl::Function { site, .. }) = self.decl(def)? else {
            return None;
        };
        let (file, line, column) = site?;
        let path = self.artifact(c).site_files().get(file as usize)?;
        Some((path.to_string(), line, column))
    }

    /// The declaration a source core of the graph binds diagnostic or
    /// language item `spelling` to (`tag` [`super::DIAGNOSTIC_ROLE`] or
    /// [`super::LANG_ROLE`]).
    pub fn source_role(&self, tag: u8, spelling: &str) -> Option<u32> {
        let roles = &self.roles[usize::from(tag == super::LANG_ROLE)];
        roles.get(spelling).copied()
    }

    /// The diagnostic or language item spelling a source core binds
    /// imported declaration `def` to, if any.
    pub fn role_of(&self, tag: u8, def: u32) -> Option<&str> {
        let &(c, at) = self.role_names.get(&(tag, def))?;
        let artifact = self.artifact(c);
        Some(artifact.role_spelling(&artifact.roles[at as usize]))
    }

    /// Whether imported function `def` starts a panic (rustc's hooks: the
    /// language items `panic_fmt`, `panic_display`, `begin_panic` and
    /// `panic`): what a constant evaluation that calls it reports.
    pub fn starts_panic(&self, def: u32) -> bool {
        matches!(
            self.role_of(super::LANG_ROLE, def),
            Some("panic_fmt" | "panic_display" | "begin_panic" | "panic")
        )
    }

    /// Indexes the source cores' role bindings: a spelling names its
    /// first source crate's declaration, a declaration its first spelling.
    fn index_roles(&mut self) {
        let total: usize = self
            .graph
            .crates
            .iter()
            .filter(|a| a.source.is_some())
            .map(|a| a.roles.len())
            .sum();
        if total == 0 {
            return;
        }
        self.role_names.reserve(total);
        self.roles[0].reserve(total / 2 + 16);
        self.roles[1].reserve(total / 2 + 16);
        for (c, artifact) in self.graph.crates.iter().enumerate() {
            if artifact.source.is_none() {
                continue;
            }
            // Every spelling of one tag in this crate binds before a later
            // crate's: a crate's own duplicates were refused at admission.
            for (at, role) in artifact.roles.iter().enumerate() {
                let def = self.roots[c] + 1 + role.ordinal;
                self.roles[usize::from(role.tag == super::LANG_ROLE)]
                    .entry(artifact.role_spelling(role).into())
                    .or_insert(def);
                self.role_names
                    .entry((role.tag, def))
                    .or_insert((c as u32, at as u32));
            }
        }
    }

    /// Indexes the members the libraries declare for others' types.
    fn index_extensions(&mut self) {
        for c in 0..self.graph.crates.len() {
            for at in 0..self.graph.crates[c].extensions.len() {
                let (krate, ordinal) = self.graph.crates[c].extensions[at].0;
                let owner = self.def_in(c as u32, krate, ordinal);
                let members = &self.graph.crates[c].extensions[at].1;
                let list = self.extensions.entry(owner).or_default();
                list.extend(members.iter().map(|&m| (c as u32, m)));
            }
        }
    }

    /// The inherent members the graph's libraries declare for imported
    /// type or trait `owner` of another crate.
    pub fn extensions(&self, owner: u32) -> &[(u32, super::MemberRecord)] {
        self.extensions.get(&owner).map_or(&[], Vec::as_slice)
    }

    pub fn artifact(&self, c: u32) -> &Artifact {
        &self.graph.crates[c as usize]
    }

    /// The payload of imported declaration `def` with its crate, or
    /// `None` for a definition that is not an imported declaration.
    pub fn decl(&self, def: u32) -> Option<(u32, Decl<'_>)> {
        match self.origin(def)? {
            (_, ROOT) => None,
            (c, ordinal) if ordinal >= self.artifact(c).decl_count() => None,
            (c, ordinal) => Some((c, self.artifact(c).decl(ordinal))),
        }
    }

    /// What a use of crate name `alias` reports when `--extern` gave it no
    /// one crate.
    pub fn unusable(&self, alias: &str) -> Option<&str> {
        let mut unusable = self.graph.unusable.iter();
        unusable.find(|u| u.0 == alias).map(|u| u.1.as_str())
    }

    /// The policy of imported unstable declaration `def`.
    pub fn unstable(&self, def: u32) -> Option<&crate::sysroot::stability::Unstable> {
        let (c, ordinal) = self.origin(def)?;
        self.artifact(c).stability().used(ordinal)
    }

    /// The policy of const calls of imported function, or of members of
    /// imported trait, `def`.
    pub fn const_unstable(&self, def: u32) -> Option<&crate::sysroot::stability::Unstable> {
        let (c, ordinal) = self.origin(def)?;
        self.artifact(c).stability().constant(ordinal)
    }

    /// The deprecation in effect of imported declaration `def` and its
    /// note (version 17).
    pub fn deprecation(&self, def: u32) -> Option<Option<&str>> {
        match self.origin(def)? {
            (_, ROOT) => None,
            (c, ordinal) => self.artifact(c).deprecation(ordinal),
        }
    }
}

/// The namespace and definition kind of the declaration of head `head`:
/// an opaque or hidden declaration's are its head's.
#[inline]
fn def_kind(head: &Head) -> (Ns, DefKind) {
    let ns = if head.value_ns { Ns::Value } else { Ns::Type };
    let listed = |kinds: &[DefKind]| match kinds.get(usize::from(head.sub)) {
        Some(&kind) => kind,
        None => super::refuse(super::wire::Malformed("invalid hidden declaration kind")),
    };
    match head.kind {
        DeclKind::Module => (Ns::Type, DefKind::Module),
        DeclKind::Foreign => (Ns::Type, DefKind::ForeignType),
        DeclKind::Function => (Ns::Value, DefKind::Function),
        DeclKind::Struct => (Ns::Type, DefKind::Struct),
        DeclKind::Const => (Ns::Value, DefKind::Const),
        DeclKind::Static => (Ns::Value, DefKind::Static),
        DeclKind::Constructor => (Ns::Value, DefKind::Constructor),
        // A source core's trait, and a trait impl at its `Self`.
        DeclKind::Trait => (Ns::Type, DefKind::Trait),
        DeclKind::TraitAlias => (Ns::Type, DefKind::TraitAlias),
        DeclKind::Impl | DeclKind::Inherent => (Ns::Type, DefKind::SelfType),
        // A source core's enum and its variants (version 11).
        DeclKind::Enum => (Ns::Type, DefKind::Enum),
        DeclKind::Variant => (Ns::Type, DefKind::Variant),
        // A trait's associated type (version 12).
        DeclKind::AssocType => (Ns::Type, DefKind::Alias),
        DeclKind::Alias => (Ns::Type, DefKind::Alias),
        DeclKind::Opaque => (ns, listed(&super::OPAQUE_KINDS)),
        DeclKind::Hidden => (ns, listed(&super::HIDDEN_KINDS)),
    }
}

/// Publishes `graph`'s crates in `k`: their definitions, module scopes,
/// bindings and the extern prelude aliases.
pub fn publish(k: &mut Crate, graph: Graph) {
    if graph.crates.is_empty() {
        return;
    }
    let mut imported = Imported {
        start: k.defs.len() as u32,
        ..Imported::default()
    };
    // Each table grows once.
    let bindings = (graph.crates.iter()).map(|artifact| {
        let variants = (artifact
            .heads_bytes()
            .as_chunks::<{ super::HEAD_BYTES }>()
            .0
            .iter())
        .filter(|head| head[0] == DeclKind::Variant as u8);
        artifact.binding_count()
            + artifact.trait_member_count()
            + artifact.macro_bindings.len()
            + 2 * variants.count()
    });
    k.reserve_bindings(bindings.sum());
    // Each crate's module scopes, by ordinal (root last), and its names.
    let mut scopes: Vec<Vec<u32>> = Vec::with_capacity(graph.crates.len());
    let mut names: Vec<Vec<crate::names::intern::NameId>> = Vec::with_capacity(graph.crates.len());
    for artifact in &graph.crates {
        let root_scope = k.new_scope(0, NONE, ScopeKind::Library, true);
        let name = k.names.intern(&artifact.name);
        let root = k.new_def(Ns::Type, DefKind::Module, name, 0, PUBLIC, None, root_scope);
        imported.roots.push(root);
        // Each name is interned once, whatever declarations share it.
        let named = artifact.intern_names(&mut k.names);
        let name_of = |id: u32| match named.get(id as usize) {
            Some(&name) => name,
            None => super::refuse(super::wire::Malformed("invalid metadata string")),
        };
        // A source core's private inherent members are accessible from no
        // client module.
        let private = match artifact.source {
            Some(_) => crate::types::library::LIBRARY_PRIVATE,
            None => PUBLIC,
        };
        let decls = artifact.decl_count() as usize;
        let mut own = vec![NONE; decls + 1];
        own[decls] = root_scope;
        // A scope's declarations follow it: a later or missing one's is
        // no scope.
        let scope_of = |own: &[u32], o: u32| match own.get(o as usize) {
            Some(&scope) if scope != NONE => scope,
            _ => super::refuse(super::wire::Malformed("invalid declaration parent")),
        };
        k.defs.reserve(decls + artifact.macros.len());
        k.scopes.reserve(decls / 16 + 16);
        for (ordinal, b) in artifact
            .heads_bytes()
            .as_chunks::<{ super::HEAD_BYTES }>()
            .0
            .iter()
            .enumerate()
        {
            let kind_tag = match DeclKind::of(b[0]) {
                Ok(kind) => kind,
                Err(error) => super::refuse(error),
            };
            let sub = b[1];
            let flags = b[2];
            let name_id = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
            let parent_ord = u32::from_le_bytes([b[8], b[9], b[10], b[11]]);
            let link = u32::from_le_bytes([b[16], b[17], b[18], b[19]]);
            let parent = match parent_ord {
                ROOT => root_scope,
                p => scope_of(&own, p),
            };
            // A module's, an enum's and a trait's members have a scope; a
            // variant is its enum's member, bound by name there (version
            // 11), a trait's member function its trait's.
            let members = match kind_tag {
                DeclKind::Module | DeclKind::Enum | DeclKind::Trait => {
                    k.new_scope(0, NONE, ScopeKind::Library, true)
                }
                _ => NONE,
            };
            let head = Head {
                kind: kind_tag,
                sub,
                flags,
                value_ns: flags & super::HEAD_VALUE != 0,
                name: name_id,
                parent: parent_ord,
                payload: 0,
                link,
            };
            let (ns, kind) = def_kind(&head);
            let name = name_of(name_id);
            // A variant is one definition in both namespaces (a tuple or
            // unit variant's value is its constructor).
            if kind_tag == DeclKind::Variant {
                let scope = scope_of(&own, link);
                let def = k.new_def(ns, kind, name, scope, PUBLIC, None, NONE);
                k.bind_direct(scope, def, true);
                let vflags = match flags & (super::HEAD_UNIT | super::HEAD_TUPLE) {
                    super::HEAD_UNIT => crate::names::DEF_UNIT,
                    super::HEAD_TUPLE => crate::names::DEF_TUPLE,
                    _ => 0,
                };
                let open = flags & super::HEAD_OPEN != 0;
                let marked = if open { crate::names::DEF_OPEN } else { 0 };
                k.defs[def as usize].flags = vflags | marked;
                // A `#[non_exhaustive]` one's constructor is its crate's.
                if vflags != 0 && !open {
                    k.bind(Binding {
                        scope,
                        name,
                        def,
                        access: PUBLIC,
                        import: NONE,
                        ns: Ns::Value,
                        origin: Origin::Direct,
                        ambiguous: false,
                        member: true,
                    });
                }
                continue;
            }
            own[ordinal] = members;
            let access = match flags & super::HEAD_PRIVATE {
                0 => PUBLIC,
                _ => private,
            };
            let def = k.new_def(ns, kind, name, parent, access, None, members);
            if matches!(kind_tag, DeclKind::Enum | DeclKind::Trait) {
                k.scopes[members as usize].owner = def;
            }
            if matches!(kind_tag, DeclKind::Struct | DeclKind::Enum)
                && flags & super::HEAD_OPEN != 0
            {
                k.defs[def as usize].flags |= crate::names::DEF_OPEN;
            }
        }
        // Pre-size `scope_bindings` for the scopes created above so `k.bind`
        // does not repeatedly resize per scope.
        if k.scope_bindings.len() < k.scopes.len() {
            k.scope_bindings.resize(k.scopes.len(), (NONE, NONE));
        }
        // A trait's functions and constants are its members by name
        // (`Trait::f`, `Trait::C`).
        for (t, m) in artifact.trait_members() {
            if matches!(
                artifact.head(m).kind,
                DeclKind::Function | DeclKind::Const | DeclKind::Opaque
            ) {
                k.bind_direct(scope_of(&own, t), root + 1 + m, true);
            }
        }
        // Its exported macros follow its declarations (version 17).
        imported.macro_starts.push(k.defs.len() as u32);
        for m in &artifact.macros {
            let name = k.names.intern(&m.name);
            k.new_def(
                Ns::Macro,
                DefKind::Macro,
                name,
                own[decls],
                PUBLIC,
                None,
                NONE,
            );
        }
        scopes.push(own);
        names.push(named);
    }
    imported.end = k.defs.len() as u32;
    imported.graph = graph;
    imported.index_roles();
    imported.index_extensions();
    for (c, artifact) in imported.graph.crates.iter().enumerate() {
        let own = &scopes[c];
        let decls = artifact.decl_count() as usize;
        let scope_of = |o: u32| match o {
            ROOT => own[decls],
            m => match own.get(m as usize) {
                Some(&scope) if scope != NONE => scope,
                _ => super::refuse(super::wire::Malformed("invalid published module")),
            },
        };
        for b in artifact.bindings() {
            let scope = scope_of(b.module);
            if b.unnamed {
                let def = imported.def_in(c as u32, b.krate, b.ordinal);
                k.underscore_imports.push((scope, def, PUBLIC));
                continue;
            }
            let Some(&name) = names[c].get(b.name as usize) else {
                super::refuse(super::wire::Malformed("invalid metadata binding"));
            };
            if b.krate == super::PRIMITIVE {
                if b.ordinal as usize >= crate::names::PRIMITIVES.len() {
                    super::refuse(super::wire::Malformed("invalid metadata binding"));
                }
                imported
                    .primitive_bindings
                    .push((scope, name, b.private, b.ordinal));
                continue;
            }
            let def = imported.def_in(c as u32, b.krate, b.ordinal);
            k.bind_imported(Binding {
                scope,
                name,
                def,
                access: if b.private {
                    crate::types::library::LIBRARY_PRIVATE
                } else {
                    PUBLIC
                },
                import: NONE,
                ns: if b.value_ns { Ns::Value } else { Ns::Type },
                origin: Origin::Direct,
                ambiguous: false,
                member: false,
            });
        }
        for b in &artifact.macro_bindings {
            let scope = scope_of(b.module);
            let name = k.names.intern(&b.name);
            k.bind_imported(Binding {
                scope,
                name,
                def: imported.macro_in(c as u32, b.krate, b.index),
                access: PUBLIC,
                import: NONE,
                ns: Ns::Macro,
                origin: Origin::Direct,
                ambiguous: false,
                member: false,
            });
        }
    }
    imported.unnamed = k.underscore_imports.len();
    imported.named = vec![false; imported.roots.len()];
    for (alias, c, _) in imported.graph.externs.iter().filter(|e| e.2) {
        let name = k.names.intern(alias);
        k.bind_extern_prelude(name, imported.roots[*c as usize]);
    }
    k.imported = imported;
}

/// Binds the imported re-exports of primitive types (version 23) once
/// the crate's primitives exist.
pub fn bind_primitives(k: &mut Crate) {
    for (scope, name, private, index) in std::mem::take(&mut k.imported.primitive_bindings) {
        let def = k.primitives[index as usize];
        k.bind(Binding {
            scope,
            name,
            def,
            access: if private {
                crate::types::library::LIBRARY_PRIVATE
            } else {
                PUBLIC
            },
            import: NONE,
            ns: Ns::Type,
            origin: Origin::Direct,
            ambiguous: false,
            member: false,
        });
    }
}
