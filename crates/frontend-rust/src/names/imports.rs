//! Import resolution: a dependency worklist over the flattened use leaves.
//!
//! An import that cannot be decided yet (its path or name may still be
//! supplied by an unresolved import) waits on the scope that blocks it
//! and is woken when that scope's bindings or pending imports change.
//! A resolved glob is an edge from its source scope; a glob binding is
//! derived from every glob edge into its scope and recomputed when a
//! source changes, so replaced targets update downstream globs. Direct
//! and explicit bindings shadow glob bindings; different glob targets
//! mark the binding ambiguous. The retry work is budgeted.
//!
//! An import binds once every namespace of its name is decided. When no
//! import can proceed so, each binds the namespaces already decided, as
//! rustc's always do (`use crate::Error` through `pub use error::Error`,
//! where `error` globs a module that re-exports `crate::Error`), and a
//! name one glob gives serves although others of its scope are pending
//! (`pub use linux::a::*; pub use linux::b::*;`, `linux` itself from a
//! glob); one of those giving another item makes it ambiguous. Only when
//! that decides nothing more are undetermined names absent.

use std::collections::VecDeque;

use super::intern::NameId;
use super::lookup::{PathStart, synthetic};
use super::walk::node_id;
use super::{Binding, Crate, DefKind, FxMap, NONE, NameError, Ns, Origin, ScopeKind, binding_key};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportKind {
    Single,
    /// `path::{self}`: imports the module the path names.
    SelfImport,
    Glob,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Pending,
    Done,
    Failed,
}

/// One flattened use leaf.
#[derive(Clone, Copy, Debug)]
pub struct Import {
    pub file: u32,
    /// The leaf's start, where its errors are reported.
    pub offset: u32,
    /// The path segment nodes in [`Crate::import_segs`].
    pub segs: (u32, u32),
    pub absolute: bool,
    /// Whether the path starts at its crate root: an edition-2015 path
    /// not headed by a path keyword (rustc's prepended `{{root}}`, by the
    /// first segment's span edition).
    pub crate_relative: bool,
    pub kind: ImportKind,
    /// The bound name (alias, last segment or module).
    pub name: NameId,
    pub underscore: bool,
    pub scope: u32,
    pub module: u32,
    /// The import's own visibility.
    pub access: u32,
    pub state: State,
    /// Its lint chain link ([`crate::expand::State::lint_link`]).
    pub lint: u32,
    /// The expansion context of the def-site span a procedural macro
    /// spelled the bound name (a glob: its first token) with, or
    /// [`NONE`]: the import binds among [`Crate::def_site_items`].
    pub site: u32,
}

impl Import {
    /// Whether the path starts at a root and at no name in scope: after
    /// `::` the extern prelude, for edition 2015 the crate's root.
    pub fn starts_at_root(&self) -> bool {
        self.absolute || self.crate_relative
    }
}

/// The result of one resolution attempt.
enum Attempt {
    Done,
    Blocked(u32),
    Failed(NameError),
}

struct Worklist {
    queue: VecDeque<u32>,
    queued: Vec<bool>,
    waiting: FxMap<u32, Vec<u32>>,
    /// Glob edges by source scope: `(importer scope, glob import)`.
    edges: FxMap<u32, Vec<(u32, u32)>>,
    /// Glob imports into each scope, ascending.
    into: FxMap<u32, Vec<u32>>,
    pending_names: FxMap<u64, u32>,
    pending_globs: FxMap<u32, u32>,
    errors: Vec<Option<NameError>>,
    changes: Vec<u64>,
    /// The source scope of each resolved glob import.
    glob_source: Vec<u32>,
    /// Undetermined names count as absent (no import can progress).
    forced: bool,
    /// Whether a blocked import binds the namespaces already decided.
    partial: bool,
    /// The namespaces such an import has bound, a bit for each.
    bound: FxMap<u32, u8>,
    /// The glob bindings imports took before every glob that may give the
    /// name was resolved, each with its import.
    taken: Vec<(u32, u64)>,
    /// The crates that imports took from the extern prelude before every
    /// glob that may give the name was resolved, each with its import.
    heads: Vec<(u32, Binding)>,
    /// The names that imports took from a glob of a scope around them: the
    /// import, the name and its definition.
    from_globs: Vec<(u32, Ns, NameId, u32)>,
    /// Retry work: attempts and changes of existing glob bindings.
    work: u64,
    budget: u64,
    /// Pending imports per scope, of any kind.
    pending_total: FxMap<u32, u32>,
    /// The scope of the import being resolved.
    current: u32,
    /// The import being resolved.
    importing: u32,
    /// Scopes no pending import can change any more.
    settled: Vec<bool>,
    stamps: Vec<u32>,
    stamp: u32,
    frames: Vec<(u32, u32, bool)>,
    visited: Vec<u32>,
}

impl Worklist {
    fn is_settled(&self, scope: u32) -> bool {
        self.settled.get(scope as usize).copied().unwrap_or(false)
    }

    fn settle(&mut self, scope: u32) {
        let slot = scope as usize;
        if self.settled.len() <= slot {
            self.settled.resize(slot + 1, false);
        }
        self.settled[slot] = true;
    }

    /// Whether a pending import other than a glob names `name` in `scope`.
    fn awaits_name(&self, scope: u32, name: NameId) -> bool {
        let key = binding_key(scope, Ns::Type, name);
        self.pending_names.get(&key).is_some_and(|&count| count > 0)
    }

    /// Visits one scope of a [`may_bind`] walk: returns the scope if a
    /// pending import may bind the name in it, or pushes its frame.
    fn enter(
        &mut self,
        scope: u32,
        name: NameId,
        frames: &mut Vec<(u32, u32, bool)>,
        visited: &mut Vec<u32>,
        all_quiet: &mut bool,
    ) -> Option<u32> {
        let slot = scope as usize;
        if self.stamps.len() <= slot {
            self.stamps.resize(slot + 1, 0);
        }
        self.stamps[slot] = self.stamp;
        if self
            .pending_globs
            .get(&scope)
            .is_some_and(|&count| count > 0)
            || self.awaits_name(scope, name)
        {
            return Some(scope);
        }
        // The import being resolved may still wait, so its scope stays
        // unsettled.
        let quiet = scope != self.current
            && !self
                .pending_total
                .get(&scope)
                .is_some_and(|&count| count > 0);
        *all_quiet &= quiet;
        visited.push(scope);
        frames.push((scope, 0, quiet));
        None
    }
}

pub fn resolve_imports(k: &mut Crate) -> Result<(), NameError> {
    let all = 0..k.imports.len() as u32;
    resolve_imports_in(k, all)
}

/// [`resolve_imports`], which takes the imports in the order `first`
/// lists them: the order that names are bound in.
pub fn resolve_imports_in(
    k: &mut Crate,
    first: impl Iterator<Item = u32>,
) -> Result<(), NameError> {
    let count = k.imports.len();
    if count == 0 {
        return Ok(());
    }
    let mut w = Worklist {
        queue: first.collect(),
        queued: vec![true; count],
        waiting: FxMap::default(),
        edges: FxMap::default(),
        into: FxMap::default(),
        pending_names: FxMap::default(),
        pending_globs: FxMap::default(),
        errors: vec![None; count],
        changes: Vec::new(),
        glob_source: vec![NONE; count],
        forced: false,
        partial: false,
        bound: FxMap::default(),
        taken: Vec::new(),
        heads: Vec::new(),
        from_globs: Vec::new(),
        work: 0,
        budget: 1_000_000 + 128 * count as u64,
        pending_total: FxMap::default(),
        current: NONE,
        importing: NONE,
        settled: Vec::new(),
        stamps: Vec::new(),
        stamp: 0,
        frames: Vec::new(),
        visited: Vec::new(),
    };
    k.import_sources = vec![(NONE, NameId(0)); count];
    for import in &k.imports {
        *w.pending_total.entry(import.scope).or_default() += 1;
        match import.kind {
            ImportKind::Glob => *w.pending_globs.entry(import.scope).or_default() += 1,
            _ => {
                *w.pending_names
                    .entry(binding_key(import.scope, Ns::Type, import.name))
                    .or_default() += 1
            }
        }
    }
    // The lowest import that may still be pending.
    let mut lowest = 0usize;
    loop {
        let id = match w.queue.pop_front() {
            Some(id) => {
                w.queued[id as usize] = false;
                if k.imports[id as usize].state != State::Pending {
                    continue;
                }
                id
            }
            None => {
                // No import can make progress: decide the first pending one
                // with undetermined names treated as absent.
                while lowest < count && k.imports[lowest].state != State::Pending {
                    lowest += 1;
                }
                if lowest == count {
                    break;
                }
                if !w.partial {
                    w.partial = true;
                    w.waiting.clear();
                    for id in lowest..count {
                        if k.imports[id].state == State::Pending {
                            w.queued[id] = true;
                            w.queue.push_back(id as u32);
                        }
                    }
                    continue;
                }
                w.forced = true;
                lowest as u32
            }
        };
        w.work += 1;
        if w.work > w.budget {
            let import = k.imports[id as usize];
            return Err(NameError::new(
                import.file,
                import.offset,
                "import resolution exceeds its work budget",
            ));
        }
        // An import does not wait for itself.
        adjust(k, &mut w, id, false);
        w.current = k.imports[id as usize].scope;
        w.importing = id;
        let result = attempt(k, &mut w, id);
        w.forced = false;
        w.current = NONE;
        match result {
            Attempt::Done => finish(k, &mut w, id, State::Done),
            Attempt::Blocked(scope) => {
                adjust(k, &mut w, id, true);
                w.waiting.entry(scope).or_default().push(id);
            }
            Attempt::Failed(error) => {
                w.errors[id as usize] = Some(error);
                finish(k, &mut w, id, State::Failed);
            }
        }
        if !drain_changes(k, &mut w) {
            let import = k.imports[id as usize];
            return Err(NameError::new(
                import.file,
                import.offset,
                "import resolution exceeds its work budget",
            ));
        }
    }
    for &(id, key) in &w.taken {
        let at = k.binding_index.get(&k.bindings, key);
        let ambiguous = at.is_some_and(|at| k.bindings[at as usize].ambiguous);
        if ambiguous && w.errors[id as usize].is_none() {
            let import = k.imports[id as usize];
            w.errors[id as usize] = Some(NameError::new(import.file, import.offset, AMBIGUOUS));
        }
    }
    // The ambiguity also explains a path that the crate could not complete.
    for &(id, krate) in &w.heads {
        let import = k.imports[id as usize];
        if glob_competes(k, import.scope, krate) {
            w.errors[id as usize] = Some(NameError::new(import.file, import.offset, AMBIGUOUS));
        }
    }
    // A glob's name does not shadow a prelude's either.
    for (id, ns, name, def) in std::mem::take(&mut w.from_globs) {
        let import = k.imports[id as usize];
        if w.errors[id as usize].is_none()
            && let LexImport::Found(outer) = prelude_for_import(k, &mut w, import, ns, name)
            && !same_item(k, outer.def, def)
        {
            w.errors[id as usize] = Some(NameError::new(import.file, import.offset, AMBIGUOUS));
        }
    }
    for (id, import) in k.imports.iter().enumerate() {
        if let Some(error) = w.errors[id].take() {
            return Err(error);
        }
        if import.state == State::Pending {
            return Err(NameError::new(
                import.file,
                import.offset,
                "unresolved import",
            ));
        }
    }
    spread_underscore_imports(k, &mut w);
    Ok(())
}

/// Gives each glob import its source scope's underscore imports, as it
/// gives a named binding (the Reference: "asterisk glob imports will
/// import items imported with `_` in their unnameable form"): where the
/// importing module may access the import, at the narrower of the two
/// accesses, and so through chains of globs. A child's `use super::*;`
/// has its parent's private `use m::Tr as _;` (rustc's
/// `traits_in_scope`), a sibling's glob only a `pub` one, as another
/// crate's does (`prelude { pub use crate::Tr as _; }`).
fn spread_underscore_imports(k: &mut Crate, w: &mut Worklist) {
    let read = |&(scope, ..): &(u32, u32, u32)| w.edges.contains_key(&scope);
    if w.edges.is_empty() || !k.underscore_imports.iter().any(read) {
        return;
    }
    // The widest access each `(scope, trait)` has so far.
    let mut widest: FxMap<(u32, u32), u32> = FxMap::default();
    for &(scope, def, access) in &k.underscore_imports {
        widest.entry((scope, def)).or_insert(access);
    }
    let mut at = 0;
    while at < k.underscore_imports.len() {
        let (scope, def, access) = k.underscore_imports[at];
        at += 1;
        let Some(edges) = w.edges.get(&scope) else {
            continue;
        };
        for &(importer, glob) in edges {
            let module = k.scopes[importer as usize].module;
            if !k.accessible(access, module) {
                continue;
            }
            let given = k.narrower(k.imports[glob as usize].access, access);
            let wider = match widest.get(&(importer, def)) {
                Some(&had) => k.strictly_wider(given, had),
                None => true,
            };
            if wider {
                widest.insert((importer, def), given);
                k.underscore_imports.push((importer, def, given));
            }
        }
    }
}

fn finish(k: &mut Crate, w: &mut Worklist, id: u32, state: State) {
    k.imports[id as usize].state = state;
    let scope = k.imports[id as usize].scope;
    if let Some(count) = w.pending_total.get_mut(&scope) {
        *count -= 1;
    }
    wake(w, scope);
}

/// Counts a pending import in (or out of) its scope's pending names.
fn adjust(k: &Crate, w: &mut Worklist, id: u32, pending: bool) {
    let import = k.imports[id as usize];
    let count = match import.kind {
        ImportKind::Glob => w.pending_globs.entry(import.scope).or_default(),
        _ => w
            .pending_names
            .entry(binding_key(import.scope, Ns::Type, import.name))
            .or_default(),
    };
    if pending {
        *count += 1;
    } else {
        *count -= 1;
    }
}

fn wake(w: &mut Worklist, scope: u32) {
    if let Some(waiters) = w.waiting.remove(&scope) {
        for id in waiters {
            if !w.queued[id as usize] {
                w.queued[id as usize] = true;
                w.queue.push_back(id);
            }
        }
    }
}

/// Whether an unresolved import may still bind `name` in `scope`, either
/// directly or through a glob source. Returns the blocking scope.
///
/// The glob graph is walked iteratively in post-order. A scope settles
/// once neither it nor anything it glob-imports from has a pending
/// import; settling is permanent, so a resolved chain is walked once even
/// while its importer still has other pending imports. A cycle settles
/// when the whole walk was quiet.
fn may_bind(w: &mut Worklist, scope: u32, name: NameId) -> Option<u32> {
    if w.forced || w.is_settled(scope) {
        return None;
    }
    w.stamp += 1;
    let mut frames = std::mem::take(&mut w.frames);
    let mut visited = std::mem::take(&mut w.visited);
    frames.clear();
    visited.clear();
    let mut all_quiet = true;
    let mut blocker = w.enter(scope, name, &mut frames, &mut visited, &mut all_quiet);
    while blocker.is_none() {
        let Some(&(at, next, ok)) = frames.last() else {
            break;
        };
        let source = w
            .into
            .get(&at)
            .and_then(|globs| globs.get(next as usize))
            .map(|&glob| w.glob_source[glob as usize]);
        match source {
            Some(source) => {
                frames.last_mut().expect("a frame").1 += 1;
                if source == NONE || w.is_settled(source) {
                    continue;
                }
                if w.stamps.get(source as usize) == Some(&w.stamp) {
                    // On the walk already and not settled: a cycle or an
                    // unsettled subtree.
                    frames.last_mut().expect("a frame").2 = false;
                    continue;
                }
                blocker = w.enter(source, name, &mut frames, &mut visited, &mut all_quiet);
            }
            None => {
                frames.pop();
                if ok {
                    w.settle(at);
                } else if let Some(parent) = frames.last_mut() {
                    parent.2 = false;
                }
            }
        }
    }
    if blocker.is_none() && all_quiet {
        for &at in &visited {
            w.settle(at);
        }
    }
    w.frames = frames;
    w.visited = visited;
    blocker
}

fn segment_name(k: &mut Crate, file: u32, node: u32) -> (NameId, String) {
    let source = &k.files[file as usize];
    let span = source.ast.node(node_id(node)).span;
    let mut text = source.text[span.lo as usize..span.hi as usize].to_owned();
    // A transcribed `$crate` of this crate's macro is `crate`.
    if text == "$crate" {
        text = "crate".to_owned();
    }
    (k.names.intern_ident(&text), text)
}

/// The root module definition of the imported crate whose macro
/// transcribed import `id`'s leading `$crate`.
fn dollar_root(k: &Crate, id: u32) -> Option<u32> {
    // A whole-graph crate's macro names its crate's root.
    if let Some(&module) = k.graph_dollar.get(&id) {
        return Some(k.module_def(module));
    }
    let &c = k.imported.dollar_imports.get(&id)?;
    Some(k.imported.roots[c as usize])
}

/// The kind of a container definition; [`NONE`] is the crate root.
fn kind_of(k: &Crate, def: u32) -> DefKind {
    if def == NONE {
        DefKind::Module
    } else {
        k.defs[def as usize].kind
    }
}

/// An import path through a type (`use S::C`, `use u32::MAX`): the
/// reference's message for a member of a struct, alias or primitive.
const ASSOCIATED: &str = "associated items cannot be imported";

/// Whether `def` is a type whose members are associated items (no
/// module, enum or trait scope).
fn names_type(k: &Crate, def: u32) -> bool {
    def != NONE
        && matches!(
            k.defs[def as usize].kind,
            DefKind::Struct | DefKind::Alias | DefKind::Primitive | DefKind::ForeignType
        )
}

/// The module ID of a local module definition.
fn local_module(k: &Crate, def: u32) -> Option<u32> {
    if def == NONE {
        return Some(0);
    }
    let d = &k.defs[def as usize];
    if d.kind != DefKind::Module || d.members == NONE {
        return None;
    }
    let scope = &k.scopes[d.members as usize];
    (scope.kind == ScopeKind::Module).then_some(scope.module)
}

/// A `::name` that is no crate.
pub(super) const NO_CRATE: &str = "external-crate paths require external metadata";

/// The error of `import`, whose first segment `text` names nothing:
/// `message`, or what `--extern` left the name with.
fn headless(k: &Crate, import: Import, text: &str, message: &'static str) -> NameError {
    let message = k.imported.unusable(text).unwrap_or(message).to_owned();
    NameError::new(import.file, import.offset, message)
}

/// One resolution attempt of an import.
fn attempt(k: &mut Crate, w: &mut Worklist, id: u32) -> Attempt {
    let import = k.imports[id as usize];
    let err = |message: &'static str| NameError::new(import.file, import.offset, message);
    let (first, len) = import.segs;
    let segs: Vec<u32> = k.import_segs[first as usize..(first + len) as usize].to_vec();
    // An empty glob path is the crate root's only in edition 2015 (`use
    // *;`).
    if segs.is_empty() && !import.crate_relative {
        return Attempt::Failed(err(match import.kind {
            ImportKind::Glob => "empty path",
            _ => "unresolved import",
        }));
    }
    // A single-segment import names something in scope.
    if import.kind == ImportKind::Single
        && segs.len() == 1
        && !import.absolute
        && !import.crate_relative
    {
        let (name, text) = segment_name(k, import.file, segs[0]);
        let site = k.import_sites.get(&first).copied();
        if matches!(text.as_str(), "crate" | "$crate" | "self" | "super") {
            if let Some(root) = dollar_root(k, id) {
                return bind_module(k, w, id, synthetic(root, name, Ns::Type));
            }
            // `use crate as name;`: the module itself, renamed.
            return match start_of(k, import, site, &text, name) {
                PathStart::Module(module) => {
                    let module = synthetic(k.module_def(module), name, Ns::Type);
                    bind_module(k, w, id, module)
                }
                PathStart::External(Some(root)) => bind_module(k, w, id, root),
                PathStart::SuperEscapes => Attempt::Failed(err("super escapes crate root")),
                _ => Attempt::Failed(err("unresolved import")),
            };
        }
        let mut found = Vec::new();
        let mut blocked = None;
        for ns in [Ns::Type, Ns::Value, Ns::Macro] {
            // A `macro_rules!` macro in textual scope comes first.
            if ns == Ns::Macro
                && let Some(&def) = k.macro_imports.get(&id)
            {
                // It may be re-exported within its crate.
                let access = match k.defs[def as usize].access {
                    super::PUBLIC => super::PUBLIC,
                    module => k.crate_root(module),
                };
                found.push(Binding {
                    access,
                    ..synthetic(def, name, ns)
                });
                continue;
            }
            match lexical_for_import(k, w, import, ns, name, site) {
                LexImport::Found(binding) => found.push(binding),
                LexImport::Blocked(scope) if !w.partial => return Attempt::Blocked(scope),
                LexImport::Blocked(scope) => blocked = Some(scope),
                LexImport::Missing => {}
                LexImport::Error(message) => return Attempt::Failed(err(message)),
            }
        }
        return bind_decided(k, w, id, &found, blocked);
    }
    // Resolve the module path.
    let module_len = match import.kind {
        ImportKind::Single => segs.len() - 1,
        _ => segs.len(),
    };
    let mut container: Option<Binding> = None;
    // `super` continues only a leading run of `self` and `super`.
    let mut allow_super = !import.absolute;
    for (i, &seg) in segs[..module_len].iter().enumerate() {
        let (name, text) = segment_name(k, import.file, seg);
        let site = k.import_sites.get(&(first + i as u32)).copied();
        let starts_run = allow_super && matches!(text.as_str(), "self" | "super");
        allow_super = starts_run;
        let next = match container {
            None if let Some(root) = dollar_root(k, id) => Some(synthetic(root, name, Ns::Type)),
            None if import.crate_relative => {
                match root_member(k, w, import, Ns::Type, name, site) {
                    MemberImport::Found(binding) => Some(binding),
                    MemberImport::Blocked(scope) => return Attempt::Blocked(scope),
                    MemberImport::Missing => None,
                }
            }
            None => match start_of(k, import, site, &text, name) {
                PathStart::Module(module) => {
                    let def = k.module_def(module);
                    Some(synthetic(def, name, Ns::Type))
                }
                PathStart::SuperEscapes => {
                    return Attempt::Failed(err("super escapes crate root"));
                }
                PathStart::External(Some(binding)) => Some(binding),
                PathStart::External(None) => {
                    return Attempt::Failed(headless(k, import, &text, NO_CRATE));
                }
                PathStart::Name => match lexical_for_import(k, w, import, Ns::Type, name, site) {
                    LexImport::Found(binding) => Some(binding),
                    LexImport::Blocked(scope) => return Attempt::Blocked(scope),
                    // A relative primitive name heads the path as a type
                    // (`use u32::MAX`), as in a value path.
                    LexImport::Missing => {
                        k.primitive(name).map(|def| synthetic(def, name, Ns::Type))
                    }
                    LexImport::Error(message) => return Attempt::Failed(err(message)),
                },
            },
            Some(prev) => {
                if text == "super" && starts_run {
                    let Some(module) = local_module(k, prev.def) else {
                        return Attempt::Failed(err("unresolved import"));
                    };
                    match k.modules[module as usize].parent {
                        NONE => return Attempt::Failed(err("super escapes crate root")),
                        parent => Some(synthetic(k.module_def(parent), name, Ns::Type)),
                    }
                } else if matches!(text.as_str(), "self" | "crate" | "$crate" | "super") {
                    return Attempt::Failed(err("unresolved import"));
                } else {
                    match k.import_members_of(prev.def) {
                        None if names_type(k, prev.def) => return Attempt::Failed(err(ASSOCIATED)),
                        Some(scope) => match member_for_import(k, w, scope, Ns::Type, name, site) {
                            MemberImport::Found(binding) => {
                                if !k.accessible(binding.access, import.module) {
                                    return Attempt::Failed(err(
                                        "private import or widened visibility",
                                    ));
                                }
                                Some(binding)
                            }
                            MemberImport::Blocked(scope) => return Attempt::Blocked(scope),
                            MemberImport::Missing => None,
                        },
                        None => None,
                    }
                }
            }
        };
        match next {
            Some(binding) if binding.ambiguous => return Attempt::Failed(err(AMBIGUOUS)),
            Some(binding) => container = Some(binding),
            None if container.is_none() => {
                return Attempt::Failed(headless(k, import, &text, "unresolved import"));
            }
            None if container.is_some_and(|c| k.keeps_private(c.def, Ns::Type, name)) => {
                return Attempt::Failed(err("private import or widened visibility"));
            }
            None => return Attempt::Failed(err("unresolved import")),
        }
    }
    let Some(container) = container else {
        // An edition-2015 `use *;` globs the crate root, and `use name;`
        // imports a member of it.
        if import.crate_relative && segs.is_empty() {
            let root = k.crate_root(import.module);
            let container = synthetic(k.module_def(root), import.name, Ns::Type);
            return import_from(k, w, id, container, &segs);
        }
        if import.crate_relative {
            let (name, _) = segment_name(k, import.file, segs[0]);
            let site = k.import_sites.get(&first).copied();
            let mut found = Vec::new();
            let mut blocked = None;
            for ns in [Ns::Type, Ns::Value, Ns::Macro] {
                match root_member(k, w, import, ns, name, site) {
                    MemberImport::Found(binding) => found.push(binding),
                    MemberImport::Blocked(scope) if !w.partial => return Attempt::Blocked(scope),
                    MemberImport::Blocked(scope) => blocked = Some(scope),
                    MemberImport::Missing => {}
                }
            }
            return bind_decided(k, w, id, &found, blocked);
        }
        // `use ::name;` imports an extern prelude crate.
        let (_, text) = segment_name(k, import.file, segs[0]);
        return match k.path_start(import.scope, &text, true) {
            PathStart::External(Some(binding)) => bind_single(k, w, id, &[binding], false),
            _ => Attempt::Failed(headless(k, import, &text, NO_CRATE)),
        };
    };
    import_from(k, w, id, container, &segs)
}

/// Completes import `id` from `container`, what its module path names:
/// binds it (`path::{self}`), globs its members or binds the leaf's
/// namespaces.
fn import_from(
    k: &mut Crate,
    w: &mut Worklist,
    id: u32,
    container: Binding,
    segs: &[u32],
) -> Attempt {
    let import = k.imports[id as usize];
    let err = |message: &'static str| NameError::new(import.file, import.offset, message);
    let (first, len) = import.segs;
    let kind = kind_of(k, container.def);
    // The library's `sync` is a path to `atomic`, not a module an import
    // names itself or globs (the reference: `use core::sync as s;`, `use
    // core::sync::{self};` and `use core::sync::*;` are unresolved).
    if import.kind != ImportKind::Single && k.is_sync_module(container.def) {
        return Attempt::Failed(err("unresolved import"));
    }
    match import.kind {
        ImportKind::SelfImport => {
            // `path::{self}` imports what the path names in the type
            // namespace; it must be module-like, as in rustc (a library
            // trait too: `use core::ops::Add::{self};`).
            if !matches!(
                kind,
                DefKind::Module
                    | DefKind::ExternCrate
                    | DefKind::Enum
                    | DefKind::Trait
                    | DefKind::BuiltinTrait
            ) {
                return Attempt::Failed(err("unresolved import"));
            }
            bind_module(k, w, id, container)
        }
        ImportKind::Glob => {
            if !matches!(kind, DefKind::Module | DefKind::ExternCrate | DefKind::Enum) {
                return Attempt::Failed(err("glob target is not a module or enum"));
            }
            let Some(source) = k.import_members_of(container.def) else {
                return Attempt::Failed(err("unresolved import"));
            };
            // A scope cannot glob-import itself (e.g., module-level `use self::*;`
            // or `use super::m::*;`), whereas a block inside a module may
            // glob-import its enclosing module (`source != import.scope`).
            if source == import.scope {
                return Attempt::Failed(err("unresolved import"));
            }
            // The `#[prelude_import]` binds nothing in the root: its
            // module becomes the source prelude.
            if id == k.prelude_import_of(import.module) {
                match k.modules[import.module as usize].krate {
                    0 => k.source_prelude = source,
                    g => k.guests[g as usize - 1].source_prelude = source,
                }
                return Attempt::Done;
            }
            if import.site != NONE {
                return def_site_glob(k, w, id, source);
            }
            w.glob_source[id as usize] = source;
            k.import_sources[id as usize] = (source, NameId(0));
            w.edges.entry(source).or_default().push((import.scope, id));
            let into = w.into.entry(import.scope).or_default();
            let at = into.partition_point(|&glob| glob < id);
            into.insert(at, id);
            // Import every current binding of the source.
            let keys: Vec<(Ns, NameId)> = k
                .bindings_of(source)
                .into_iter()
                .map(|b| (b.ns, b.name))
                .collect();
            for (ns, name) in keys {
                merge(k, w, import.scope, ns, name, id);
            }
            Attempt::Done
        }
        ImportKind::Single => {
            let (name, _) = segment_name(k, import.file, *segs.last().expect("a segment"));
            let site = k.import_sites.get(&(first + len - 1)).copied();
            let Some(scope) = k.import_members_of(container.def) else {
                if names_type(k, container.def) {
                    return Attempt::Failed(err(ASSOCIATED));
                }
                return Attempt::Failed(err("unresolved import"));
            };
            let mut found = Vec::new();
            let mut blocked = None;
            let mut value = false;
            for ns in [Ns::Type, Ns::Value, Ns::Macro] {
                match member_for_import(k, w, scope, ns, name, site) {
                    MemberImport::Found(binding) => {
                        value |= ns == Ns::Value;
                        found.push(binding);
                    }
                    MemberImport::Blocked(scope) if !w.partial => return Attempt::Blocked(scope),
                    MemberImport::Blocked(scope) => blocked = Some(scope),
                    MemberImport::Missing => {}
                }
            }
            let private = |ns| k.keeps_private(container.def, ns, name);
            if found.is_empty()
                && blocked.is_none()
                && [Ns::Type, Ns::Value].into_iter().any(private)
            {
                return Attempt::Failed(err("private import or widened visibility"));
            }
            // Associated items need qualified paths; importing a trait's
            // is unstable in Rust 1.98 (`import_trait_associated_functions`).
            if kind == DefKind::Trait && !found.is_empty() {
                return Attempt::Failed(err("`use` of trait associated items is unstable"));
            }
            // A library trait's methods (`use core::cmp::Ord::cmp;`) are
            // the reference's associated items; its associated types are
            // not found (`use core::iter::Iterator::Item;`).
            if kind == DefKind::BuiltinTrait && !found.is_empty() {
                return Attempt::Failed(err(if value {
                    ASSOCIATED
                } else {
                    "unresolved import"
                }));
            }
            found.retain(|b| !k.is_sync_module(b.def));
            bind_decided(k, w, id, &found, blocked)
        }
    }
}

/// An import path through a name several globs give.
const AMBIGUOUS: &str = "ambiguous import path binding";

enum LexImport {
    Found(Binding),
    Blocked(u32),
    Missing,
    Error(&'static str),
}

/// Resolves an import path's first segment from the import's scope:
/// lexical scopes up to the module, then the extern prelude.
fn lexical_for_import(
    k: &mut Crate,
    w: &mut Worklist,
    import: Import,
    ns: Ns,
    name: NameId,
    site: Option<(u32, u32)>,
) -> LexImport {
    if let Some(site) = site {
        return def_site_lexical(k, w, import.scope, ns, name, site);
    }
    if ns == Ns::Type {
        k.demand_library(import.scope, name);
    }
    let mut scope = import.scope;
    // A glob binding of a block, which does not shadow an outer name.
    let mut inner: Option<Binding> = None;
    // What a pending glob that may still give the name waits for.
    let mut open: Option<u32> = None;
    loop {
        let sc = k.scopes[scope as usize];
        let binding = k
            .binding(scope, ns, name)
            .copied()
            .filter(|b| !b.member && !k.defs[b.def as usize].kind.is_local());
        match binding {
            Some(binding) => {
                if let Some(blocker) = open {
                    return LexImport::Blocked(blocker);
                }
                if let Some(first) = inner {
                    if !same_item(k, first.def, binding.def) {
                        return LexImport::Error(AMBIGUOUS);
                    }
                    return LexImport::Found(first);
                }
                // A direct or explicit binding is final; a glob binding may
                // still be shadowed or become ambiguous.
                if binding.origin != Origin::Glob {
                    return LexImport::Found(binding);
                }
                if let Some(blocker) = may_bind(w, scope, name)
                    && !take_glob(w, binding)
                {
                    return LexImport::Blocked(blocker);
                }
                inner = Some(binding);
            }
            None => {
                if inner.is_none()
                    && let Some(blocker) = may_bind(w, scope, name)
                {
                    if ns != Ns::Type || w.awaits_name(scope, name) {
                        return LexImport::Blocked(blocker);
                    }
                    open.get_or_insert(blocker);
                }
            }
        }
        if sc.kind == ScopeKind::Module || sc.parent == NONE {
            break;
        }
        scope = sc.parent;
    }
    // A glob's name does not shadow a crate of the extern prelude: an import
    // that could mean either is ambiguous. So it means the crate while globs
    // are pending, and `heads` compares what they bring at the end. Two
    // globs of `std` in one module would wait for each other otherwise.
    let external = match ns {
        Ns::Type => k.extern_prelude_binding(import.scope, name),
        _ => None,
    };
    if let Some(first) = inner {
        return match external {
            Some(binding) if !same_item(k, first.def, binding.def) => LexImport::Error(AMBIGUOUS),
            _ => {
                w.from_globs.push((w.importing, ns, name, first.def));
                LexImport::Found(first)
            }
        };
    }
    if let Some(binding) = external {
        if open.is_some() || w.forced {
            w.heads.push((w.importing, binding));
        }
        return LexImport::Found(binding);
    }
    if let Some(blocker) = open {
        return LexImport::Blocked(blocker);
    }
    prelude_for_import(k, w, import, ns, name)
}

/// What the preludes other than the extern prelude give an import path's
/// first segment.
fn prelude_for_import(
    k: &mut Crate,
    w: &mut Worklist,
    import: Import,
    ns: Ns,
    name: NameId,
) -> LexImport {
    // The source prelude of a `no_core` crate, once its import is
    // resolved and its module's globs settle.
    let prelude_import = k.prelude_import_of(import.module);
    if prelude_import != NONE && k.extern_prelude_enabled(import.module) {
        let prelude = k.imports[prelude_import as usize];
        if prelude.state == State::Pending && !w.forced {
            return LexImport::Blocked(prelude.scope);
        }
        let source_prelude = k.source_prelude_of(import.module);
        if source_prelude != NONE {
            if let Some(binding) = k.binding(source_prelude, ns, name).copied() {
                return LexImport::Found(binding);
            }
            if let Some(blocker) = may_bind(w, source_prelude, name) {
                return LexImport::Blocked(blocker);
            }
        }
    }
    // `use line as l;` and `use test as alias;` name the builtin macro
    // prelude (rustc's standard library prelude of `core::prelude::v1`).
    if ns == Ns::Macro
        && let Some(def) = k.prelude_macro(name)
    {
        return LexImport::Found(synthetic(def, name, ns));
    }
    // `pub use bool;` names a builtin type (core's `primitive` module).
    if ns == Ns::Type
        && k.no_core
        && let Some(def) = k.primitive(name)
    {
        return LexImport::Found(synthetic(def, name, ns));
    }
    LexImport::Missing
}

/// Whether a glob gave `scope`, or a scope around it in its module, another
/// item with the name of the extern prelude's `krate`.
fn glob_competes(k: &Crate, mut scope: u32, krate: Binding) -> bool {
    loop {
        if let Some(b) = k.binding(scope, Ns::Type, krate.name)
            && !b.member
            && !k.defs[b.def as usize].kind.is_local()
        {
            return b.origin == Origin::Glob && !same_item(k, b.def, krate.def);
        }
        let sc = k.scopes[scope as usize];
        if sc.kind == ScopeKind::Module || sc.parent == NONE {
            return false;
        }
        scope = sc.parent;
    }
}

/// Where an import path's first segment `text` starts: a def-site
/// `crate`, `self` or `super` at the macro's definition site.
fn start_of(
    k: &mut Crate,
    import: Import,
    site: Option<(u32, u32)>,
    text: &str,
    name: NameId,
) -> PathStart {
    match site {
        Some(site) if !import.absolute && matches!(text, "crate" | "self" | "super") => {
            k.def_site_start(import.module, site, text, name)
        }
        _ => k.path_start(import.scope, text, import.absolute),
    }
}

/// [`lexical_for_import`] of a name a procedural macro spelled with a
/// def-site span: what the same expansion named at its definition site
/// in the scopes up to the module, then the macro crate's root and the
/// importing crate's preludes. A pending import of the name in a scope
/// on the way may still bind it.
fn def_site_lexical(
    k: &mut Crate,
    w: &mut Worklist,
    from: u32,
    ns: Ns,
    name: NameId,
    (krate, context): (u32, u32),
) -> LexImport {
    let mut scope = from;
    loop {
        if let Some(binding) = k.def_site_binding(scope, ns, name, context) {
            return LexImport::Found(binding);
        }
        if let Some(blocker) = may_bind(w, scope, name) {
            return LexImport::Blocked(blocker);
        }
        let sc = k.scopes[scope as usize];
        if sc.kind == ScopeKind::Module || sc.parent == NONE {
            break;
        }
        scope = sc.parent;
    }
    match k.def_site_root_lookup(krate, from, ns, name) {
        Some(binding) => LexImport::Found(binding),
        None => LexImport::Missing,
    }
}

/// A glob a procedural macro spelled with a def-site span: once no
/// import of the source scope is pending, its bindings, and those the
/// same expansion named there at its definition site, bind among the
/// importer's def-site names, so only that expansion's def-site paths
/// see them. Later glob propagation into the source does not reach it.
fn def_site_glob(k: &mut Crate, w: &mut Worklist, id: u32, source: u32) -> Attempt {
    if !w.forced && w.pending_total.get(&source).is_some_and(|&count| count > 0) {
        return Attempt::Blocked(source);
    }
    let import = k.imports[id as usize];
    let context = import.site;
    let mut provided = k.bindings_of(source);
    provided.extend(
        (k.def_site_bindings_of(source).into_iter())
            .filter(|&(_, c)| c == context)
            .map(|(b, _)| b),
    );
    for b in provided {
        if !k.accessible(b.access, import.module) || k.defs[b.def as usize].kind.is_local() {
            continue;
        }
        let key = (binding_key(import.scope, b.ns, b.name), context);
        if k.def_site_items.contains_key(&key) {
            continue;
        }
        let binding = Binding {
            scope: import.scope,
            access: k.narrower(import.access, b.access),
            import: id,
            origin: Origin::Glob,
            ambiguous: false,
            member: false,
            ..b
        };
        k.bind_def_site(context, binding);
    }
    Attempt::Done
}

/// Binds a single import whose name a procedural macro spelled with a
/// def-site span among [`Crate::def_site_items`].
fn bind_def_site(k: &mut Crate, id: u32, available: &[Binding]) -> Attempt {
    let import = k.imports[id as usize];
    for b in available {
        let key = (binding_key(import.scope, b.ns, import.name), import.site);
        if k.def_site_items
            .get(&key)
            .is_some_and(|e| e.origin != Origin::Glob)
        {
            return Attempt::Failed(NameError::new(
                import.file,
                import.offset,
                format!(
                    "duplicate imported {} name `{}`",
                    b.ns.name(),
                    k.name(import.name)
                ),
            ));
        }
    }
    for b in available {
        let binding = Binding {
            scope: import.scope,
            name: import.name,
            def: b.def,
            access: k.narrower(import.access, b.access),
            import: id,
            ns: b.ns,
            origin: Origin::Import,
            ambiguous: false,
            member: false,
        };
        k.bind_def_site(import.site, binding);
    }
    Attempt::Done
}

enum MemberImport {
    Found(Binding),
    Blocked(u32),
    Missing,
}

fn member_for_import(
    k: &mut Crate,
    w: &mut Worklist,
    scope: u32,
    ns: Ns,
    name: NameId,
    site: Option<(u32, u32)>,
) -> MemberImport {
    // A def-site name sees what its own expansion named at its definition
    // site first, and a member another expansion named there is hidden.
    let context = site.map_or(NONE, |s| s.1);
    if let Some(binding) = k.def_site_binding(scope, ns, name, context) {
        return MemberImport::Found(binding);
    }
    let binding = k
        .member(scope, ns, name)
        .filter(|b| !k.hides_member(b.def, context));
    // A direct or explicit binding is final.
    if let Some(binding) = binding
        && binding.origin != Origin::Glob
    {
        return MemberImport::Found(binding);
    }
    match (may_bind(w, scope, name), binding) {
        (Some(_), Some(binding)) if take_glob(w, binding) => MemberImport::Found(binding),
        (Some(blocker), _) => MemberImport::Blocked(blocker),
        (None, Some(binding)) => MemberImport::Found(binding),
        (None, None) => MemberImport::Missing,
    }
}

/// Whether an import takes glob binding `b` although pending globs may
/// still give its name: once none could proceed otherwise, unless an
/// import of that name in its scope may shadow it.
fn take_glob(w: &mut Worklist, b: Binding) -> bool {
    let takes = w.partial && !w.awaits_name(b.scope, b.name);
    if takes {
        w.taken
            .push((w.importing, binding_key(b.scope, b.ns, b.name)));
    }
    takes
}

/// [`member_for_import`] of the crate root of `import`, which a
/// crate-relative path's first segment names; a missing type is
/// [`Crate::root_fallback`]'s.
fn root_member(
    k: &mut Crate,
    w: &mut Worklist,
    import: Import,
    ns: Ns,
    name: NameId,
    site: Option<(u32, u32)>,
) -> MemberImport {
    let root = k.crate_root(import.module);
    let scope = k.modules[root as usize].scope;
    match member_for_import(k, w, scope, ns, name, site) {
        MemberImport::Missing if ns == Ns::Type => {
            match k.root_fallback(import.module, import.file, name) {
                Some(binding) => MemberImport::Found(binding),
                None => MemberImport::Missing,
            }
        }
        found => found,
    }
}

/// Binds a module-like `container` named by a `self` import or by
/// `crate`, `self` or `super` itself. The keyword forms need a name, and
/// importing the crate root gives it a definition.
fn bind_module(k: &mut Crate, w: &mut Worklist, id: u32, mut container: Binding) -> Attempt {
    let import = k.imports[id as usize];
    if !import.underscore && matches!(k.name(import.name), "crate" | "$crate" | "self" | "super") {
        return Attempt::Failed(NameError::new(
            import.file,
            import.offset,
            "imports need to be explicitly named",
        ));
    }
    if container.def == NONE && !import.underscore {
        container.def = k.root_module_def();
    }
    bind_single(k, w, id, &[container], true)
}

/// Binds single import `id`'s name in the namespaces `found` once every
/// one is decided. While scope `blocked` may still decide another, those
/// that satisfy the import by themselves are bound and it waits.
fn bind_decided(
    k: &mut Crate,
    w: &mut Worklist,
    id: u32,
    found: &[Binding],
    blocked: Option<u32>,
) -> Attempt {
    let Some(scope) = blocked else {
        return bind_single(k, w, id, found, false);
    };
    let import = k.imports[id as usize];
    let has_wide = found.iter().any(|b| {
        !b.ambiguous
            && k.accessible(b.access, import.module)
            && k.accessible(b.access, k.access_module(import.access))
            && k.within_access(import.access, b.access)
    });
    if !import.underscore && import.site == NONE && has_wide {
        for &b in found {
            let free = (k.binding(import.scope, b.ns, import.name))
                .is_none_or(|e| e.origin == Origin::Glob);
            if free && !b.ambiguous && k.accessible(b.access, import.module) {
                bind_import(k, w, id, b);
                *w.bound.entry(id).or_default() |= 1 << b.ns as u8;
            }
        }
    }
    Attempt::Blocked(scope)
}

/// Binds the name of import `id` in the namespace of what it found, `b`.
fn bind_import(k: &mut Crate, w: &mut Worklist, id: u32, b: Binding) {
    let import = k.imports[id as usize];
    let access = k.narrower(import.access, b.access);
    k.bind(Binding {
        scope: import.scope,
        name: import.name,
        def: b.def,
        access,
        import: id,
        ns: b.ns,
        origin: Origin::Import,
        ambiguous: false,
        member: false,
    });
    w.changes.push(binding_key(import.scope, b.ns, import.name));
}

/// Binds the namespaces a single import found.
fn bind_single(
    k: &mut Crate,
    w: &mut Worklist,
    id: u32,
    found: &[Binding],
    self_import: bool,
) -> Attempt {
    let import = k.imports[id as usize];
    let err = |message: String| NameError::new(import.file, import.offset, message);
    let available: Vec<Binding> = found
        .iter()
        .copied()
        .filter(|b| self_import || k.accessible(b.access, import.module))
        .collect();
    if available.is_empty() {
        return Attempt::Failed(if found.is_empty() {
            err("unresolved import".into())
        } else {
            err("private import or widened visibility".into())
        });
    }
    if !available.iter().any(|b| {
        k.accessible(b.access, k.access_module(import.access))
            && k.within_access(import.access, b.access)
    }) {
        return Attempt::Failed(err("private import or widened visibility".into()));
    }
    if available.iter().any(|b| b.ambiguous) {
        return Attempt::Failed(err(AMBIGUOUS.into()));
    }
    if import.underscore {
        for b in available.iter().filter(|b| b.ns == Ns::Type) {
            k.underscore_imports
                .push((import.scope, b.def, import.access));
        }
        return Attempt::Done;
    }
    if import.site != NONE {
        return bind_def_site(k, id, &available);
    }
    let bound = w.bound.get(&id).copied().unwrap_or(0);
    let is_bound = |b: &Binding| bound & 1 << b.ns as u8 != 0;
    for b in &available {
        if let Some(existing) = k.binding(import.scope, b.ns, import.name)
            && existing.origin != Origin::Glob
            && !is_bound(b)
        {
            return Attempt::Failed(err(format!(
                "duplicate imported {} name `{}`",
                b.ns.name(),
                k.name(import.name)
            )));
        }
    }
    k.import_sources[id as usize] = (available[0].scope, available[0].name);
    for b in available.into_iter().filter(|b| !is_bound(b)) {
        bind_import(k, w, id, b);
    }
    Attempt::Done
}

/// Whether two bindings' definitions are one item: `extern crate` items
/// and imported re-exports of one crate all name its root module.
fn same_item(k: &Crate, a: u32, b: u32) -> bool {
    a == b || {
        let crate_root = |def: u32| match k.defs.get(def as usize) {
            Some(d) if matches!(d.kind, DefKind::ExternCrate | DefKind::Module) => Some(d.members),
            _ => None,
        };
        crate_root(a).is_some_and(|scope| scope != NONE && Some(scope) == crate_root(b))
    }
}

/// Merges one glob's provision of `(ns, name)` into the glob binding of
/// `scope`, with the result [`recompute`] would give: the first usable
/// provider's definition, at the widest access any provider of that
/// definition grants (the first such provider is the import), ambiguous
/// when providers differ. A provider whose own binding changed, or one
/// with a different definition, needs the full recompute.
fn merge(k: &mut Crate, w: &mut Worklist, scope: u32, ns: Ns, name: NameId, glob: u32) {
    let existing = k.binding(scope, ns, name).copied();
    if let Some(e) = existing {
        if e.origin != Origin::Glob {
            return;
        }
        // The chosen provider changed, or ambiguity, which depends on
        // every provider (one that disagreed may now agree or be unusable).
        if e.import == glob || e.ambiguous {
            return recompute(k, w, scope, ns, name);
        }
    }
    let source = w.glob_source[glob as usize];
    let Some(b) = k.binding(source, ns, name).copied() else {
        return;
    };
    let module = k.scopes[scope as usize].module;
    if !k.accessible(b.access, module) || k.defs[b.def as usize].kind.is_local() {
        return;
    }
    let access = k.narrower(k.imports[glob as usize].access, b.access);
    // The first provider to deliver; any other delivers its own merge.
    let Some(e) = existing else {
        let binding = Binding {
            scope,
            name,
            def: b.def,
            access,
            import: glob,
            ns,
            origin: Origin::Glob,
            ambiguous: b.ambiguous,
            member: false,
        };
        return update(k, w, None, binding);
    };
    if !same_item(k, b.def, e.def) {
        return recompute(k, w, scope, ns, name);
    }
    let merged = if k.strictly_wider(access, e.access) || (access == e.access && glob < e.import) {
        Binding {
            access,
            import: glob,
            ..e
        }
    } else {
        e
    };
    let merged = Binding {
        ambiguous: b.ambiguous,
        ..merged
    };
    update(k, w, existing, merged);
}

/// Recomputes the glob binding of `(scope, ns, name)` from every glob
/// edge into the scope.
fn recompute(k: &mut Crate, w: &mut Worklist, scope: u32, ns: Ns, name: NameId) {
    let existing = k.binding(scope, ns, name).copied();
    if existing.is_some_and(|e| e.origin != Origin::Glob) {
        return;
    }
    let module = k.scopes[scope as usize].module;
    let mut chosen: Option<Binding> = None;
    let mut ambiguous = false;
    if let Some(globs) = w.into.get(&scope) {
        for &glob in globs {
            let source = w.glob_source[glob as usize];
            let Some(b) = k.binding(source, ns, name).copied() else {
                continue;
            };
            if !k.accessible(b.access, module) || k.defs[b.def as usize].kind.is_local() {
                continue;
            }
            let access = k.narrower(k.imports[glob as usize].access, b.access);
            // A name ambiguous in its source stays so through its globs.
            ambiguous |= b.ambiguous;
            match &mut chosen {
                None => {
                    chosen = Some(Binding {
                        scope,
                        name,
                        def: b.def,
                        access,
                        import: glob,
                        ns,
                        origin: Origin::Glob,
                        ambiguous: false,
                        member: false,
                    });
                }
                Some(first) if !same_item(k, first.def, b.def) => ambiguous = true,
                // The same definition through a more visible path.
                Some(first) => {
                    if k.strictly_wider(access, first.access) {
                        first.access = access;
                        first.import = glob;
                    }
                }
            }
        }
    }
    let Some(mut chosen) = chosen else {
        return;
    };
    chosen.ambiguous = ambiguous;
    update(k, w, existing, chosen);
}

/// Stores a recomputed glob binding if it changed. Changing an existing
/// binding is retry work: it is bounded while glob visibility only widens,
/// and the budget stops a propagation that does not settle.
fn update(k: &mut Crate, w: &mut Worklist, existing: Option<Binding>, binding: Binding) {
    if let Some(e) = existing {
        if e.def == binding.def
            && e.ambiguous == binding.ambiguous
            && e.import == binding.import
            && e.access == binding.access
        {
            return;
        }
        w.work += 1;
    }
    k.bind(binding);
    w.changes
        .push(binding_key(binding.scope, binding.ns, binding.name));
}

/// Propagates changed bindings to glob importers and wakes waiters.
/// Returns false when the work budget is exhausted.
fn drain_changes(k: &mut Crate, w: &mut Worklist) -> bool {
    // In order: a glob importer sees its source's bindings in the order
    // they appear.
    let mut at = 0;
    while at < w.changes.len() {
        if w.work > w.budget {
            w.changes.clear();
            return false;
        }
        let key = w.changes[at];
        at += 1;
        let scope = (key >> 32) as u32;
        let name = NameId(((key >> 3) & ((1 << 29) - 1)) as u32);
        let ns = match key & 7 {
            0 => Ns::Type,
            1 => Ns::Value,
            2 => Ns::Macro,
            3 => Ns::Lifetime,
            _ => Ns::Label,
        };
        wake(w, scope);
        if let Some(edges) = w.edges.remove(&scope) {
            for &(importer, glob) in &edges {
                merge(k, w, importer, ns, name, glob);
            }
            w.edges.insert(scope, edges);
        }
    }
    w.changes.clear();
    true
}

impl Crate {
    /// The bindings of a scope in insertion order.
    pub fn bindings_of(&self, scope: u32) -> Vec<Binding> {
        self.each_binding(scope).copied().collect()
    }

    /// [`Self::bindings_of`], where they are.
    pub fn each_binding(&self, scope: u32) -> impl Iterator<Item = &Binding> {
        let some = |at: u32| (at != NONE).then_some(at);
        let first = self.scope_bindings.get(scope as usize);
        let first = first.and_then(|&(first, _)| some(first));
        std::iter::successors(first, move |&at| some(self.binding_next[at as usize]))
            .map(|at| &self.bindings[at as usize])
    }

    /// The module an access restricts to, or the root for public.
    pub fn access_module(&self, access: u32) -> u32 {
        if access == super::PUBLIC { 0 } else { access }
    }

    /// Whether access `a` reaches strictly more modules than `b`; both
    /// are visible from one module, so they are ordered.
    pub fn strictly_wider(&self, a: u32, b: u32) -> bool {
        a != b && (a == super::PUBLIC || (b != super::PUBLIC && self.is_within(b, a)))
    }

    /// Whether `inner` access is no wider than `outer`.
    pub fn within_access(&self, inner: u32, outer: u32) -> bool {
        if outer == super::PUBLIC {
            return true;
        }
        if inner == super::PUBLIC {
            return false;
        }
        self.is_within(inner, outer)
    }
}
