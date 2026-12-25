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

use super::private::Kind;
use super::{Artifact, Decl, DeclKind, Entry, Graph, ROOT};
use crate::names::intern::NameId;
use crate::names::{Binding, Crate, Def, DefKind, NONE, Ns, Origin, PUBLIC, Scope, ScopeKind};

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
    /// Per graph crate, whether it is linked into the client (named directly
    /// by source or transitively used by a linked crate).
    linked: Vec<bool>,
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

/// The crate word in type identities of the closure at place `at` of its
/// function, whose own is `krate`.
pub fn closure_word(krate: u32, at: u32) -> u32 {
    let hash = [u32::MAX, at].into_iter().fold(krate, |hash, word| {
        (hash ^ word).wrapping_mul(0x0100_0193).rotate_left(15)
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
    /// ([`crate::types::typeid`]): its ordinal and its crate's identity word;
    /// a variant is its enum's, its name folded into the word.
    pub fn identity(&self, def: u32) -> Option<[u32; 2]> {
        let (c, ordinal) = self.origin(def)?;
        let artifact = self.artifact(c);
        if ordinal == ROOT || !artifact.provides() {
            return None;
        }
        let head = artifact.head_at(ordinal)?;
        let word = self.word_of(c);
        if head.kind == DeclKind::Variant {
            let word = variant_word(word, artifact.name(head.name));
            return Some([head.link, word]);
        }
        Some([ordinal, word])
    }

    /// Imported declaration `def`'s kind, read from its head: what a
    /// question about the kind alone asks, without its payload.
    pub fn kind(&self, def: u32) -> Option<DeclKind> {
        match self.origin(def)? {
            (_, ROOT) => None,
            (c, ordinal) => self.artifact(c).head_at(ordinal).map(|head| head.kind),
        }
    }

    /// Whether imported `def` is a `const fn`.
    pub fn is_const_fn(&self, def: u32) -> bool {
        let of = |(c, ordinal): (u32, u32)| self.artifact(c).function_body(ordinal);
        let origin = self.origin(def).filter(|&(_, ordinal)| ordinal != ROOT);
        origin.and_then(of).is_some_and(|(_, is_const)| is_const)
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

    /// Whether `def` is an imported `default` member of an implementation
    /// ([`super::HEAD_DEFAULT`]).
    pub fn specializable(&self, def: u32) -> bool {
        self.kind(def) == Some(DeclKind::Function)
            && self.head_flags(def) & super::HEAD_DEFAULT != 0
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
            self.note_crate(c as u32);
        }
    }

    /// Notes that the client uses imported graph crate `c` (via source naming,
    /// active implicit prelude, or an imported macro's `$crate`), updating both
    /// direct roots and the transitive linked set.
    pub fn note_crate(&mut self, c: u32) {
        if let Some(slot) = self.named.get_mut(c as usize) {
            *slot = true;
            self.mark_linked(c);
        }
    }

    /// Records that import `id` starts with `$crate` transcribed by imported
    /// graph crate `c`, and marks `c` as linked.
    pub fn note_dollar_import(&mut self, id: u32, c: u32) {
        self.dollar_imports.insert(id, c);
        self.note_crate(c);
    }

    /// Marks graph crate `start` and the dependencies it links as linked,
    /// using the single unified edge rule [`Artifact::linked_deps`].
    fn mark_linked(&mut self, start: u32) {
        let Some(artifact) = self.graph.crates.get(start as usize) else {
            return;
        };
        if artifact.hosts_macros() || self.linked[start as usize] {
            return;
        }
        let mut stack = vec![start];
        while let Some(c) = stack.pop() {
            let artifact = &self.graph.crates[c as usize];
            if artifact.hosts_macros() || std::mem::replace(&mut self.linked[c as usize], true) {
                continue;
            }
            stack.extend(artifact.linked_deps());
        }
    }

    /// Whether graph crate `c` is linked into the client (named directly by
    /// source or transitively used by a linked crate).
    pub fn is_linked(&self, c: u32) -> bool {
        self.linked.get(c as usize).copied().unwrap_or(false)
    }

    /// Whether every imported crate in the graph is linked into the client.
    pub fn all_linked(&self) -> bool {
        self.linked.iter().all(|&b| b)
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
        let artifact = self.artifact(c);
        let path = artifact.site_files().get(file as usize)?;
        let line = artifact
            .line(line)
            .unwrap_or_else(|error| super::refuse(error));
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

    /// Whether imported module or type `owner` has a private `kind` named
    /// `name` ([`super::private`]): asked once a use of the name has failed,
    /// to say why.
    pub fn private(&self, owner: u32, kind: Kind, name: &str) -> bool {
        let Some((c, ordinal)) = self.origin(owner) else {
            return false;
        };
        let names = self.artifact(c).private_names();
        let names = names.unwrap_or_else(|error| super::refuse(error));
        names.contains(&(ordinal, kind, name))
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

/// How a kind of declaration is published beside its definition.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Plain,
    /// Its members have a scope.
    Module,
    /// So have these, whose owner it is.
    Owner,
    /// It is its enum's member, in both namespaces.
    Variant,
    /// Its head names its namespace and which of these kinds it is.
    Listed(&'static [DefKind]),
}

/// The namespace, definition kind and shape of each kind of declaration, by
/// its tag.
const KINDS: [(Ns, DefKind, Shape); DeclKind::COUNT] = {
    let mut kinds = [(Ns::Type, DefKind::Module, Shape::Module); DeclKind::COUNT];
    let others = [
        (DeclKind::Foreign, Ns::Type, DefKind::ForeignType),
        (DeclKind::Function, Ns::Value, DefKind::Function),
        (DeclKind::Struct, Ns::Type, DefKind::Struct),
        (DeclKind::Const, Ns::Value, DefKind::Const),
        (DeclKind::Static, Ns::Value, DefKind::Static),
        (DeclKind::Constructor, Ns::Value, DefKind::Constructor),
        // A source core's trait, and a trait impl at its `Self`.
        (DeclKind::Trait, Ns::Type, DefKind::Trait),
        (DeclKind::TraitAlias, Ns::Type, DefKind::TraitAlias),
        (DeclKind::Impl, Ns::Type, DefKind::SelfType),
        (DeclKind::Inherent, Ns::Type, DefKind::SelfType),
        // A source core's enum and its variants (version 11).
        (DeclKind::Enum, Ns::Type, DefKind::Enum),
        (DeclKind::Variant, Ns::Type, DefKind::Variant),
        // A trait's associated type (version 12).
        (DeclKind::AssocType, Ns::Type, DefKind::Alias),
        (DeclKind::Alias, Ns::Type, DefKind::Alias),
        (DeclKind::Opaque, Ns::Type, DefKind::Module),
        (DeclKind::Hidden, Ns::Type, DefKind::Module),
    ];
    let mut at = 0;
    while at < others.len() {
        let (tag, ns, kind) = others[at];
        let shape = match tag {
            DeclKind::Trait | DeclKind::Enum => Shape::Owner,
            DeclKind::Variant => Shape::Variant,
            DeclKind::Opaque => Shape::Listed(&super::OPAQUE_KINDS),
            DeclKind::Hidden => Shape::Listed(&super::HIDDEN_KINDS),
            _ => Shape::Plain,
        };
        kinds[tag as usize] = (ns, kind, shape);
        at += 1;
    }
    kinds
};

/// A published crate's scopes: its modules', enums' and traits' by ordinal
/// (else [`NONE`]), its root's last; and its variants' ordinals.
struct Scopes {
    own: Vec<u32>,
    variants: Vec<u32>,
}

impl Scopes {
    /// The scope of declaration `ordinal`'s members.
    #[inline]
    fn of(&self, ordinal: u32) -> u32 {
        // (The root's ordinal is past every declaration's.)
        let at = match ordinal {
            ROOT => self.own.len() - 1,
            o => o as usize,
        };
        match self.own.get(at) {
            Some(&scope) if scope != NONE => scope,
            _ => super::refuse(super::wire::Malformed("invalid declaration parent")),
        }
    }
}

/// Word `at` of a declaration's head.
#[inline(always)]
fn word(head: &[u8; super::HEAD_BYTES], at: usize) -> u32 {
    u32::from_le_bytes(head.as_chunks::<4>().0[at])
}

/// The definition with head `head` where that adds nothing else, as most do.
#[inline(always)]
fn plain(
    head: &[u8; super::HEAD_BYTES],
    named: &[NameId],
    own: &[u32],
    accesses: [u32; 2],
) -> Option<Def> {
    let &(mut ns, mut kind, shape) = KINDS.get(usize::from(head[0]))?;
    let flags = head[2];
    match shape {
        Shape::Plain => {}
        Shape::Listed(kinds) => {
            kind = *kinds.get(usize::from(head[1]))?;
            if flags & super::HEAD_VALUE != 0 {
                ns = Ns::Value;
            }
        }
        _ => return None,
    }
    // Other kinds use these bits for what is no matter of theirs here.
    if flags & (super::HEAD_OPEN | super::HEAD_THREAD_LOCAL) != 0
        && matches!(kind, DefKind::Struct | DefKind::Static)
    {
        return None;
    }
    let scope = *own.get(word(head, 2) as usize)?;
    (scope != NONE).then_some(Def {
        ns,
        kind,
        flags: 0,
        name: *named.get(word(head, 1) as usize)?,
        scope,
        access: accesses[usize::from(flags & super::HEAD_PRIVATE != 0)],
        file: NONE,
        node: NONE,
        members: NONE,
    })
}

/// Defines `artifact`'s declarations, whose names are `named`, below its root
/// module's scope `root_scope`.
fn define(k: &mut Crate, artifact: &Artifact, root_scope: u32, named: &[NameId]) -> Scopes {
    // A source core's private inherent members are accessible from no
    // client module.
    let private = match artifact.source {
        Some(_) => crate::types::library::LIBRARY_PRIVATE,
        None => PUBLIC,
    };
    let decls = artifact.decl_count() as usize;
    let mut out = Scopes {
        own: vec![NONE; decls + 1],
        variants: Vec::new(),
    };
    out.own[decls] = root_scope;
    let Crate { defs, scopes, .. } = k;
    let first = defs.len() as u32;
    let heads = artifact
        .heads_bytes()
        .as_chunks::<{ super::HEAD_BYTES }>()
        .0;
    let mut other = |ordinal: usize, head: &[u8; super::HEAD_BYTES], out: &mut Scopes| {
        let flags = head[2];
        let Some(&(mut ns, mut kind, shape)) = KINDS.get(usize::from(head[0])) else {
            super::refuse(super::wire::Malformed("invalid declaration kind"))
        };
        let Some(&name) = named.get(word(head, 1) as usize) else {
            super::refuse(super::wire::Malformed("invalid metadata string"))
        };
        // A scope's declarations follow it: a later or missing one's is
        // no scope.
        let mut scope = match word(head, 2) {
            ROOT => root_scope,
            parent => out.of(parent),
        };
        let mut access = match flags & super::HEAD_PRIVATE {
            0 => PUBLIC,
            _ => private,
        };
        let (mut def_flags, mut members) = (0, NONE);
        match shape {
            Shape::Plain => {}
            Shape::Listed(kinds) => {
                if flags & super::HEAD_VALUE != 0 {
                    ns = Ns::Value;
                }
                kind = match kinds.get(usize::from(head[1])) {
                    Some(&kind) => kind,
                    None => {
                        super::refuse(super::wire::Malformed("invalid hidden declaration kind"))
                    }
                };
            }
            // A module's, an enum's and a trait's members have a scope; a
            // variant is its enum's member, bound by name there (version
            // 11), a trait's member function its trait's.
            Shape::Module | Shape::Owner => {
                members = scopes.len() as u32;
                out.own[ordinal] = members;
                scopes.push(Scope {
                    module: 0,
                    parent: NONE,
                    owner: match shape {
                        Shape::Owner => first + ordinal as u32,
                        _ => NONE,
                    },
                    kind: ScopeKind::Library,
                    barrier: true,
                    pending: false,
                    ns_mask: 0,
                });
            }
            // A variant is one definition in both namespaces (a tuple or
            // unit variant's value is its constructor).
            Shape::Variant => {
                scope = out.of(word(head, 4));
                access = PUBLIC;
                out.variants.push(ordinal as u32);
                def_flags = match flags & (super::HEAD_UNIT | super::HEAD_TUPLE) {
                    super::HEAD_UNIT => crate::names::DEF_UNIT,
                    super::HEAD_TUPLE => crate::names::DEF_TUPLE,
                    _ => 0,
                };
            }
        }
        // Few declarations have either bit, which other kinds use for
        // something else.
        if flags & (super::HEAD_OPEN | super::HEAD_THREAD_LOCAL) != 0 {
            match DeclKind::of(head[0]) {
                Ok(DeclKind::Struct | DeclKind::Enum | DeclKind::Variant)
                    if flags & super::HEAD_OPEN != 0 =>
                {
                    def_flags |= crate::names::DEF_OPEN;
                }
                Ok(DeclKind::Static) if flags & super::HEAD_THREAD_LOCAL != 0 => {
                    def_flags |= crate::names::DEF_THREAD_LOCAL;
                }
                _ => {}
            }
        }
        Def {
            ns,
            kind,
            flags: def_flags,
            name,
            scope,
            access,
            file: NONE,
            node: NONE,
            members,
        }
    };
    let accesses = [PUBLIC, private];
    defs.extend(heads.iter().enumerate().map(|(ordinal, head)| {
        plain(head, named, &out.own, accesses).unwrap_or_else(|| other(ordinal, head, &mut out))
    }));
    out
}

/// Binds by name the members of `artifact`'s enums and traits, whose first
/// declaration is definition `first`.
fn bind_members(k: &mut Crate, artifact: &Artifact, first: u32, scopes: &Scopes) {
    let member = |k: &mut Crate, scope: u32, def: u32, ns: Ns| {
        let Def { name, access, .. } = k.defs[def as usize];
        k.bind(Binding {
            scope,
            name,
            def,
            access,
            import: NONE,
            ns,
            origin: Origin::Direct,
            ambiguous: false,
            member: true,
        });
    };
    for &ordinal in &scopes.variants {
        let def = first + ordinal;
        let Def { scope, flags, .. } = k.defs[def as usize];
        member(k, scope, def, Ns::Type);
        // A `#[non_exhaustive]` one's constructor is its crate's.
        if flags != 0 && flags & crate::names::DEF_OPEN == 0 {
            member(k, scope, def, Ns::Value);
        }
    }
    // A trait's functions and constants are its members by name
    // (`Trait::f`, `Trait::C`).
    for (owner, ordinal) in artifact.trait_members() {
        if matches!(
            artifact.head(ordinal).kind,
            DeclKind::Function | DeclKind::Const | DeclKind::Opaque
        ) {
            let def = first + ordinal;
            member(k, scopes.of(owner), def, k.defs[def as usize].ns);
        }
    }
}

/// The crates whose modules a path of the client can enter: those it may
/// name, and those whose declarations and macros such a crate's modules
/// bind. (libc's 7,000 names are bound in no module that std publishes.)
fn enterable(imported: &Imported) -> Vec<bool> {
    let mut reached = vec![false; imported.graph.crates.len()];
    let mut queue: Vec<u32> = (imported.graph.externs.iter()).map(|e| e.1).collect();
    while let Some(c) = queue.pop() {
        if std::mem::replace(&mut reached[c as usize], true) {
            continue;
        }
        let artifact = &imported.graph.crates[c as usize];
        let mut bound = vec![false; artifact.deps.len() + 1];
        let crates = (artifact.bindings().map(|b| b.krate))
            .chain(artifact.macro_bindings.iter().map(|b| b.krate));
        for krate in crates {
            if let Some(bound) = bound.get_mut(krate as usize) {
                *bound = true;
            }
        }
        let deps = artifact.deps.iter().zip(&bound[1..]);
        queue.extend(deps.filter(|(_, bound)| **bound).map(|(&dep, _)| dep));
    }
    reached
}

/// Binds in graph crate `c`'s modules, whose scopes are `scopes`, the names
/// they publish; `names` are its name table's.
fn bind_names(
    k: &mut Crate,
    imported: &Imported,
    primitives: &mut Vec<(u32, NameId, bool, u32)>,
    c: u32,
    (scopes, names): (&Scopes, &[NameId]),
) {
    let artifact = imported.artifact(c);
    for b in artifact.bindings() {
        let scope = scopes.of(b.module);
        if b.unnamed {
            let def = imported.def_in(c, b.krate, b.ordinal);
            k.underscore_imports.push((scope, def, PUBLIC));
            continue;
        }
        let Some(&name) = names.get(b.name as usize) else {
            super::refuse(super::wire::Malformed("invalid metadata binding"));
        };
        if b.krate == super::PRIMITIVE {
            if b.ordinal as usize >= crate::names::PRIMITIVES.len() {
                super::refuse(super::wire::Malformed("invalid metadata binding"));
            }
            primitives.push((scope, name, b.private, b.ordinal));
            continue;
        }
        let def = imported.def_in(c, b.krate, b.ordinal);
        k.bind(Binding {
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
        let scope = scopes.of(b.module);
        let name = k.names.intern(&b.name);
        k.bind(Binding {
            scope,
            name,
            def: imported.macro_in(c, b.krate, b.index),
            access: PUBLIC,
            import: NONE,
            ns: Ns::Macro,
            origin: Origin::Direct,
            ambiguous: false,
            member: false,
        });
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
    let sizes = graph.crates.iter().map(Artifact::name_sizes);
    let (count, bytes) = sizes.fold((0, 0), |sum, size| (sum.0 + size.0, sum.1 + size.1));
    k.names.reserve_with_bytes(count, bytes);
    let decls = (graph.crates.iter()).map(|a| a.decl_count() as usize + 1 + a.macros.len());
    k.defs.reserve(decls.sum());
    // Each crate's scopes and its names.
    let mut scopes: Vec<Scopes> = Vec::with_capacity(graph.crates.len());
    let mut names: Vec<Vec<NameId>> = Vec::with_capacity(graph.crates.len());
    for artifact in &graph.crates {
        let root_scope = k.new_scope(0, NONE, ScopeKind::Library, true);
        let name = k.names.intern(&artifact.name);
        let root = k.new_def(Ns::Type, DefKind::Module, name, 0, PUBLIC, None, root_scope);
        imported.roots.push(root);
        // Each name is interned once, whatever declarations share it.
        let named = artifact.intern_names(&mut k.names);
        scopes.push(define(k, artifact, root_scope, &named));
        names.push(named);
        // Its exported macros follow its declarations (version 17).
        imported.macro_starts.push(k.defs.len() as u32);
        for m in &artifact.macros {
            let name = k.names.intern(&m.name);
            let kind = DefKind::Macro;
            k.new_def(Ns::Macro, kind, name, root_scope, PUBLIC, None, NONE);
        }
    }
    imported.end = k.defs.len() as u32;
    imported.graph = graph;
    imported.index_roles();
    imported.index_extensions();
    let entered = enterable(&imported);
    let bindings = (imported.graph.crates.iter().zip(&entered).zip(&scopes)).map(
        |((artifact, &entered), scopes)| {
            let named = match entered {
                true => artifact.binding_count() + artifact.macro_bindings.len(),
                false => 0,
            };
            named + artifact.trait_member_count() + 2 * scopes.variants.len()
        },
    );
    k.reserve_bindings(bindings.sum());
    if k.scope_bindings.len() < k.scopes.len() {
        k.scope_bindings.resize(k.scopes.len(), (NONE, NONE));
    }
    let mut primitives = Vec::new();
    for (c, artifact) in imported.graph.crates.iter().enumerate() {
        bind_members(k, artifact, imported.roots[c] + 1, &scopes[c]);
        if entered[c] {
            let tables = (&scopes[c], &*names[c]);
            bind_names(k, &imported, &mut primitives, c as u32, tables);
        }
    }
    imported.primitive_bindings = primitives;
    imported.unnamed = k.underscore_imports.len();
    imported.named = vec![false; imported.roots.len()];
    imported.linked = vec![false; imported.roots.len()];
    for (alias, c, entry) in &imported.graph.externs {
        if *entry == Entry::Never {
            continue;
        }
        let name = k.names.intern(alias);
        k.bind_extern_prelude(name, imported.roots[*c as usize]);
    }
    let unless_roots: Vec<u32> = imported
        .graph
        .externs
        .iter()
        .filter(|(_, _, entry)| *entry == Entry::Unless)
        .map(|&(_, c, _)| c)
        .collect();
    for c in unless_roots {
        imported.note_crate(c);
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

#[cfg(test)]
mod tests {
    use super::super::link::Link;
    use super::super::marks::{Legacy, Places, Stability};
    use super::super::wire::Writer;
    use super::super::{
        ABI, Artifact, Entry, Graph, MAGIC, TARGET, VERSION, macros, pack, section,
    };
    use super::publish;
    use crate::edition::Edition;
    use crate::names::Crate;

    fn make_artifact(
        name: &str,
        disambiguator: &str,
        deps: &[&Artifact],
        uses: Vec<u32>,
        uses_recorded: bool,
    ) -> Artifact {
        let mut w = Writer::default();
        w.buf.extend_from_slice(&MAGIC);
        w.u32(TARGET);
        w.u8(ABI);
        w.u16(VERSION);
        w.str(name);
        w.str(disambiguator);
        w.u8(0);
        let mut sections = [const { Vec::new() }; section::COUNT];
        let part = |write: &dyn Fn(&mut Writer)| {
            let mut w = Writer::default();
            write(&mut w);
            w.buf
        };
        sections[section::DEPS] = part(&|w| {
            w.u32(deps.len() as u32);
            for dep in deps {
                w.str(&dep.name);
                w.str(&dep.disambiguator);
                w.u64(dep.interface as u64);
                w.u64((dep.interface >> 64) as u64);
            }
        });
        for s in [
            section::ROLES,
            section::PRIMITIVES,
            section::EXTENSIONS,
            section::FILES,
        ] {
            sections[s] = part(&|w| w.u32(0));
        }
        sections[section::LEGACY] = part(&|w| Legacy::write(&[], w));
        sections[section::PLACES] = part(&|w| Places::default().write(w));
        sections[section::STABILITY] = part(&|w| Stability::write(&[], Default::default(), w));
        sections[section::NAMES] = pack::Names::default().section();
        sections[section::CLOSURES] = vec![0; 4];
        let link = Link {
            uses,
            ..Link::default()
        };
        sections[section::LINK] = part(&|w| link.write_section(w, uses_recorded));
        sections[section::MACROS] = part(&|w| macros::write(w, Edition::E2024, &[], &[], &[]));
        let bytes = pack::assemble(w, &sections);
        Artifact::admit_from(bytes.clone(), None, bytes.len() as u64).expect("admits")
    }

    #[test]
    fn unified_linked_graph_distinguishes_empty_uses_from_unavailable() {
        let leaf = make_artifact("leaf", "d0", &[], vec![], true);
        let empty_recorded = make_artifact("empty_rec", "d1", &[&leaf], vec![], true);
        let unavailable = make_artifact("unavail", "d2", &[&leaf], vec![], false);
        let used_mid = make_artifact("used_mid", "d3", &[&leaf], vec![0], true);
        let unused_ext = make_artifact("unused_ext", "d4", &[], vec![], true);
        let prelude = make_artifact("std_pre", "hosted", &[&leaf], vec![], false);

        let mut graph = Graph {
            crates: vec![
                leaf,
                empty_recorded,
                unavailable,
                used_mid,
                unused_ext,
                prelude,
            ],
            externs: vec![
                ("empty_rec".into(), 1, Entry::Always),
                ("unavail".into(), 2, Entry::Always),
                ("used_mid".into(), 3, Entry::Always),
                ("unused_ext".into(), 4, Entry::Always),
                ("std_pre".into(), 5, Entry::Unless),
            ],
            unusable: Vec::new(),
        };
        graph.crates[1].deps = vec![0];
        graph.crates[2].deps = vec![0];
        graph.crates[3].deps = vec![0];
        graph.crates[5].deps = vec![0];

        // Decline `std_pre` first so `leaf` is not pulled in by it.
        let mut declined = graph;
        declined.externs[4].2 = Entry::Never;
        let mut k = Crate::empty();
        publish(&mut k, declined);

        // Unused explicit extern is not linked.
        assert!(!k.imported.is_linked(4));
        assert!(!k.imported.is_linked(0));

        // Naming `empty_rec` (uses=[], uses_recorded=true) does NOT link `leaf`.
        k.imported.name_root(k.imported.roots[1]);
        assert!(k.imported.is_linked(1));
        assert!(!k.imported.is_linked(0));

        // Naming `used_mid` via `$crate` import DOES link `used_mid` and `leaf`.
        k.imported.note_dollar_import(0, 3);
        assert!(k.imported.is_linked(3));
        assert!(k.imported.is_linked(0));
        assert!(!k.imported.is_linked(4));

        // Macro-only dep (`note_crate`) and transitive 2-hop generic instance chain.
        let deep = make_artifact("deep", "d10", &[], vec![], true);
        let mid_inst = make_artifact("mid_inst", "d11", &[&deep], vec![0], true);
        let top_mac = make_artifact("top_mac", "d12", &[&mid_inst], vec![0], true);
        let unused_side = make_artifact("unused_side", "d13", &[], vec![], true);
        let mut g3 = Graph {
            crates: vec![deep, mid_inst, top_mac, unused_side],
            externs: vec![
                ("top_mac".into(), 2, Entry::Always),
                ("unused_side".into(), 3, Entry::Always),
            ],
            unusable: Vec::new(),
        };
        g3.crates[1].deps = vec![0];
        g3.crates[2].deps = vec![1];
        let mut k3 = Crate::empty();
        publish(&mut k3, g3);
        assert!(!k3.imported.is_linked(0));
        assert!(!k3.imported.is_linked(1));
        assert!(!k3.imported.is_linked(2));
        k3.imported.note_crate(2);
        assert!(k3.imported.is_linked(2));
        assert!(k3.imported.is_linked(1));
        assert!(k3.imported.is_linked(0));
        assert!(!k3.imported.is_linked(3));

        // Active `Entry::Unless` root is linked automatically at publish().
        let leaf2 = make_artifact("leaf", "d0", &[], vec![], true);
        let unavail2 = make_artifact("unavail", "hosted", &[&leaf2], vec![], false);
        let mut g2 = Graph {
            crates: vec![leaf2, unavail2],
            externs: vec![("unavail".into(), 1, Entry::Unless)],
            unusable: Vec::new(),
        };
        g2.crates[1].deps = vec![0];
        let mut k2 = Crate::empty();
        publish(&mut k2, g2);
        assert!(k2.imported.is_linked(1));
        assert!(k2.imported.is_linked(0));
    }
}
