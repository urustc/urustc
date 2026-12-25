//! Body resolution: modules in module-ID order, items in source order.
//!
//! Every scope already exists (collection opened them in the same
//! traversal order), so the resolver only finds the scope a node opens.
//! It creates the pattern, parameter and label definitions as it meets
//! them, so a reference sees exactly the names declared before it, and it
//! records the references, in semantic order, and the pending macro
//! expansions. Long left-recursive expression chains are walked along
//! their spine without recursion.

use super::FxMap;
use super::hygiene::Contexts;
use super::intern::NameId;
use super::load::{self, Body};
use super::lookup::{Chain, PathStart, synthetic};
use super::walk::{self, chain_head, node_id};
use super::{
    Binding, Crate, DefKind, Expansion, NONE, NameError, Ns, Origin, Ref, ScopeKind, Target,
    node_key,
};
use crate::expand::State;
use crate::lexer::Span;
use crate::short::Short;
use crate::syntax::{
    BinOp, BlockFlavor, GenericKind, ItemKind, Kind, ListId, NodeId, PatFlavor, TyFlavor,
};

#[derive(Clone, Copy)]
struct Ctx {
    file: u32,
    unit: u32,
    module: u32,
    scope: u32,
}

/// A name a pattern binds.
#[derive(Clone, Copy)]
struct PatName {
    name: NameId,
    def: u32,
    by_ref: bool,
    mutable: bool,
    /// The hygiene context of the binding's name.
    ctx: u32,
    /// The indexed entry of the same name and context below this one in
    /// [`Resolver::pats`], [`NONE`], or [`UNINDEXED`].
    below: u32,
}

const BOUNDED_BINDER: &str = "bounds on a higher-ranked lifetime are not allowed";
/// The names a pattern checks for duplicates by scanning, before it
/// indexes them in [`Resolver::pat_top`].
const PAT_SCAN: usize = 16;
/// [`PatName::below`] of a name that is not in [`Resolver::pat_top`].
const UNINDEXED: u32 = NONE - 1;

/// A step of [`Resolver::define_signatures`].
#[derive(Clone, Copy)]
enum SigTask {
    Item(Ctx, NodeId),
    Generic(Ctx, NodeId),
    Node(Ctx, NodeId),
}

/// A hygienic local, parameter or label binding, or a macro definition
/// point. Each scope chains its entries in insertion order, one chain
/// per namespace and name (the chain's key) and one of macro definition
/// points.
#[derive(Clone, Copy)]
struct Local {
    ctx: u32,
    def: u32,
    /// For a `macro_rules!` definition point, its macro record.
    mac: u32,
    /// The previous entry of the same chain: the scope's same-name entries
    /// or its macro definition points.
    prev: u32,
}

/// A generic default being resolved: references to its own or a later
/// parameter of the same list are forward references.
#[derive(Clone, Copy)]
struct Forward {
    scope: u32,
    first: u32,
    file: u32,
    offset: u32,
}

struct Resolver<'k> {
    k: &'k mut Crate,
    pats: Vec<PatName>,
    /// The topmost indexed entry of `pats` per name and hygiene context.
    /// A pattern indexes its names once it has [`PAT_SCAN`] of them, so a
    /// duplicate check stays one lookup however wide the pattern is.
    pat_top: FxMap<(NameId, u32), u32>,
    /// Whether the current pattern's names are indexed in `pat_top`.
    pat_indexed: bool,
    /// Where the pattern or parameter list being resolved starts in
    /// `pats`; duplicates are checked from here.
    pat_base: usize,
    /// Resolving the parameters of a function without a body (a trait
    /// method declaration or a foreign function). As in rustc, their
    /// patterns are names only: no constant lookup, and two parameters
    /// may share a name.
    bodyless: bool,
    /// Nonzero while later or-pattern alternatives are resolved: their
    /// names map to the first alternative's definitions.
    alternative: u32,
    def_kind: DefKind,
    forward: Option<Forward>,
    self_name: NameId,
    /// Inside an anonymous constant (an array length, a repeat count, a
    /// const block or a const generic argument): the scope it appears
    /// in, else [`NONE`]. Scopes are created in pre-order, so a binding
    /// in a scope at or below this ID lies outside the constant, whose
    /// locals and labels it cannot use.
    const_floor: u32,
    /// Inside constant code: [`Crate::const_names`].
    constant: bool,
    /// The expansion facts when resolving an expanded crate.
    pa8: Option<&'k State>,
    contexts: Contexts,
    locals: Vec<Local>,
    /// The newest local or label entry per `(scope, namespace, name)` (`binding_key`).
    local_head: FxMap<u64, u32>,
    /// Per-scope bitmask of namespaces (`1 << ns`) that have at least one hygienic local/label.
    local_ns_mask: Vec<u8>,
    /// The newest `macro_rules!` definition point per scope.
    macro_head: FxMap<u32, u32>,
    /// Bitset of scopes that have a `macro_rules!` definition point.
    macro_bits: Vec<u64>,
    /// Generic parameters and `for<>` binder lifetimes of item signatures
    /// that [`Resolver::define_signatures`] defined ahead of resolution.
    predefined: FxMap<u64, ()>,
    /// The `cmp` language items comparison operators need: none (0),
    /// `PartialEq` (1, an equality operator) or all (2, an ordering one).
    needs_cmp: u8,
    /// The segment index of the base of the last path
    /// [`Resolver::resolve_path`] resolved to an associated target.
    associated_at: usize,
    /// The text of the first segment of the path being resolved.
    first_text: String,
    /// The module, namespace and name that the last path missed.
    missed: Option<(u32, Ns, NameId)>,
    /// Inside a precise capture list (`use<..>`), where a name the type
    /// namespace lacks may be a const parameter.
    capturing: bool,
    /// The next type path names a trait (a bound's, an impl's or a
    /// qualified path's), not a trait object.
    trait_position: bool,
}

pub fn resolve_bodies(k: &mut Crate) -> Result<(), NameError> {
    resolve_bodies_with(k, None)
}

/// Resolves an expanded crate: locals and labels are hygienic.
pub(crate) fn resolve_expanded(k: &mut Crate, state: &State) -> Result<(), NameError> {
    resolve_bodies_with(k, Some(state))?;
    super::legacy::rewrite(k)
}

fn resolve_bodies_with(k: &mut Crate, pa8: Option<&State>) -> Result<(), NameError> {
    // `Self` is only interned by a declaration that defines it.
    let self_name = k.names.find("Self").unwrap_or(NameId(NONE));
    let mut r = Resolver {
        pa8,
        contexts: Contexts::default(),
        locals: Vec::new(),
        local_head: FxMap::default(),
        local_ns_mask: Vec::new(),
        macro_head: FxMap::default(),
        macro_bits: Vec::new(),
        k,
        pats: Vec::new(),
        pat_top: FxMap::default(),
        pat_indexed: false,
        pat_base: 0,
        bodyless: false,
        alternative: 0,
        def_kind: DefKind::Local,
        forward: None,
        self_name,
        const_floor: NONE,
        constant: false,
        predefined: FxMap::default(),
        needs_cmp: 0,
        associated_at: 0,
        first_text: String::new(),
        missed: None,
        capturing: false,
        trait_position: false,
    };
    // An expanded crate defines its item signatures' generic parameters
    // and binder lifetimes first, in source order, then resolves (the
    // definition numbering).
    if r.pa8.is_some() {
        super::apit::desugar(r.k);
        for module in 0..r.k.modules.len() as u32 {
            r.define_signatures(module)?;
        }
    }
    for module in 0..r.k.modules.len() as u32 {
        r.module(module)?;
    }
    match r.needs_cmp {
        0 => {}
        1 => r.k.ensure_partial_eq(),
        _ => r.k.ensure_cmp(),
    }
    r.k.library.note_cmp_named();
    // The compound assignment traits follow the `cmp` items (the
    // overloaded `+=` on an inference variable calls their methods). A
    // crate that is only listed does without them and the constants.
    let typed = r.pa8.is_some_and(|state| !state.config.lists_definitions);
    if typed && r.k.library.assign_named != 0 {
        r.k.ensure_assign_traits();
    }
    // Then a `for` loop's language items, a range expression's `Range`
    // and `Range`'s `Iterator` impls (the primitive constants'
    // definitions, which the reference does not number, stay last). A
    // `no_core` crate's loops are its own items'.
    if r.k.library.for_demanded && !r.k.no_core {
        r.k.ensure_for_loop();
    }
    // Then `Clone`'s member and the slice iterator's `Clone` impl.
    if r.k.library.clone_demanded || r.k.library.clone_self != NONE {
        r.k.ensure_clone_items();
    }
    if r.pa8.is_some() && r.k.library.range_demanded && !r.k.no_core {
        r.k.ensure_iter();
        r.k.ensure_range_struct();
        r.k.library.range_used = true;
    }
    r.k.ensure_range_impls();
    if typed && r.k.library.max_named {
        r.k.ensure_primitive_consts();
    }
    r.k.ensure_auto_companions();
    Ok(())
}

enum Failure {
    Unresolved,
    Private(Ns, NameId),
    Ambiguous(Ns, NameId),
    SuperEscapes,
    External,
    /// A local or parameter outside the anonymous constant that uses it.
    NonConstant,
    SelfInDefault,
    /// A nested item's `Self` value of a generic impl or a trait.
    SelfCapture,
}

impl Resolver<'_> {
    /// The hygiene context of the syntax at `offset` (0 outside
    /// expansion).
    fn context_at(&mut self, file: u32, offset: u32) -> u32 {
        match self.pa8 {
            Some(state) => self.contexts.at(state, file, offset),
            None => 0,
        }
    }

    /// The lexical binding of a path head `name` at `offset`. A token an
    /// opaque `macro` body wrote (rustc's def-site hygiene of macros 2.0)
    /// sees the block items around it, which the same body defines
    /// (`const_eval_select!`'s `compiletime`), then the defining module's
    /// scope and preludes rather than the invocation's module.
    fn head_lookup(&mut self, ctx: Ctx, offset: u32, ns: Ns, name: NameId) -> Option<Binding> {
        if let Some(site) = self.def_site_at(ctx.file, offset) {
            return self.def_site_lookup(ctx.scope, site, ns, name);
        }
        let Some(module) = self.def_site_module(ctx.file, offset) else {
            return self.k.lexical(ctx.scope, ns, name);
        };
        if let Some(binding) = self.k.chain_lookup(ctx.scope, ns, name)
            && binding.scope != NONE
            && self.k.scopes[binding.scope as usize].kind != ScopeKind::Module
        {
            return Some(binding);
        }
        let scope = self.k.modules[module as usize].scope;
        self.k.lexical(scope, ns, name)
    }

    /// The lexical binding of a path head `name` a procedural macro of
    /// crate `krate` spelled with a def-site span in the expansion with
    /// `context` (rustc's def-site hygiene): an item the same expansion
    /// named at its definition site in the scopes around the path, up
    /// to its module; else what the macro crate's root and the
    /// invocation crate's preludes give.
    fn def_site_lookup(
        &mut self,
        scope: u32,
        (krate, context): (u32, u32),
        ns: Ns,
        name: NameId,
    ) -> Option<Binding> {
        let mut at = scope;
        loop {
            if let Some(binding) = self.k.def_site_binding(at, ns, name, context) {
                return Some(binding);
            }
            let sc = self.k.scopes[at as usize];
            if matches!(sc.kind, ScopeKind::Module | ScopeKind::Library) || sc.parent == NONE {
                break;
            }
            at = sc.parent;
        }
        self.k.def_site_root_lookup(krate, scope, ns, name)
    }

    /// The procedural crate and expansion context of a token a procedural
    /// macro spelled with a def-site span.
    fn def_site_at(&self, file: u32, offset: u32) -> Option<(u32, u32)> {
        self.pa8?.procedural_def_site(file, offset)
    }

    /// The defining module of the opaque `macro` whose body wrote the
    /// token at `offset`, if one did.
    fn def_site_module(&self, file: u32, offset: u32) -> Option<u32> {
        self.pa8?.def_site_module(file, offset)
    }

    fn push_local(&mut self, scope: u32, ns: Ns, name: NameId, ctx: u32, def: u32, mac: u32) {
        let at = self.locals.len() as u32;
        let prev = if mac != NONE {
            let word = (scope as usize) >> 6;
            if word >= self.macro_bits.len() {
                self.macro_bits.resize(word + 1, 0);
            }
            self.macro_bits[word] |= 1u64 << (scope & 63);
            self.macro_head.insert(scope, at)
        } else {
            let s = scope as usize;
            if s >= self.local_ns_mask.len() {
                self.local_ns_mask.resize(s + 1, 0);
            }
            self.local_ns_mask[s] |= 1u8 << (ns as u8);
            self.local_head
                .insert(super::binding_key(scope, ns, name), at)
        };
        let prev = prev.unwrap_or(NONE);
        self.locals.push(Local {
            ctx,
            def,
            mac,
            prev,
        });
    }

    /// The hygienic local or label `name` written in context `ctx`, seen
    /// from `scope`: the latest one with the same context, where passing
    /// the definition point of the macro whose expansion made the context's
    /// last mark removes the mark (rustc's `MacroDefinition` rib). Returns
    /// the definition and its scope, or `None` where an item is nearer.
    ///
    /// Only same-name entries and macro definition points can affect the
    /// answer, so each scope walks those two chains, merged newest first,
    /// rather than every binding it holds.
    fn local_lookup(&self, scope: u32, ns: Ns, name: NameId, mut ctx: u32) -> Option<(u32, u32)> {
        let state = self.pa8?;
        let ns_bit = 1u8 << (ns as u8);
        let has_any_macros = !self.macro_bits.is_empty();
        let mut at_scope = scope;
        loop {
            let mut named = if self
                .local_ns_mask
                .get(at_scope as usize)
                .is_some_and(|&m| (m & ns_bit) != 0)
            {
                self.local_head
                    .get(&super::binding_key(at_scope, ns, name))
                    .copied()
                    .unwrap_or(NONE)
            } else {
                NONE
            };
            let mut macros = if has_any_macros
                && self
                    .macro_bits
                    .get((at_scope as usize) >> 6)
                    .is_some_and(|&w| (w & (1u64 << (at_scope & 63))) != 0)
            {
                self.macro_head.get(&at_scope).copied().unwrap_or(NONE)
            } else {
                NONE
            };
            while named != NONE || macros != NONE {
                if macros != NONE && (named == NONE || macros > named) {
                    let e = self.locals[macros as usize];
                    if let Some((mark, rest)) = self.contexts.split(ctx)
                        && state.invocations[mark as usize - 1].mac == e.mac
                    {
                        ctx = rest;
                    }
                    macros = e.prev;
                } else {
                    let e = self.locals[named as usize];
                    if e.ctx == ctx {
                        return Some((e.def, at_scope));
                    }
                    named = e.prev;
                }
            }
            // A block's own item hides the locals around it (rustc's
            // `Block` rib): `let f = 1; { const f: i32 = 5; f }` is 5.
            let item = self.k.binding(at_scope, ns, name);
            if item.is_some_and(|b| !b.member && !self.k.defs[b.def as usize].kind.is_local()) {
                return None;
            }
            let sc = self.k.scopes[at_scope as usize];
            if sc.barrier || sc.parent == NONE {
                return None;
            }
            if ns == Ns::Label && matches!(sc.kind, ScopeKind::Closure | ScopeKind::Async) {
                return None;
            }
            at_scope = sc.parent;
        }
    }

    fn ast(&self, file: u32) -> &crate::syntax::Ast {
        &self.k.files[file as usize].ast
    }

    fn kind(&self, file: u32, node: NodeId) -> Kind {
        self.ast(file).node(node).kind
    }

    fn span(&self, file: u32, node: NodeId) -> Span {
        self.ast(file).node(node).span
    }

    fn text(&self, file: u32, span: Span) -> &str {
        &self.k.files[file as usize].text[span.lo as usize..span.hi as usize]
    }

    /// Whether position `offset` of unit `file` has edition 2015
    /// ([`crate::expand::editions`]).
    fn legacy_at(&self, file: u32, offset: u32) -> bool {
        let edition = match self.pa8 {
            Some(state) => state.edition_at(self.k, file, offset),
            None => self.k.edition_of(file),
        };
        edition == crate::edition::Edition::E2015
    }

    /// The binding of `name` in `ns` that an edition-2015 `::name` path's
    /// first segment names: a member of its crate root, else
    /// [`Crate::root_fallback`]'s type.
    fn root_member(&mut self, ctx: Ctx, ns: Ns, name: NameId) -> Option<Binding> {
        let root = self.k.crate_root(ctx.module);
        let scope = self.k.modules[root as usize].scope;
        match self.k.member(scope, ns, name) {
            Some(binding) => Some(binding),
            None if ns == Ns::Type => self.k.root_fallback(ctx.module, ctx.file, name),
            None => None,
        }
    }

    fn active(&self, file: u32, node: NodeId) -> Option<NodeId> {
        let source = &self.k.files[file as usize];
        walk::active(&source.ast, &source.configured, node)
    }

    fn list(&self, file: u32, list: ListId) -> Vec<NodeId> {
        self.ast(file)
            .list(list)
            .iter()
            .map(|&raw| node_id(raw))
            .collect()
    }

    fn intern(&mut self, file: u32, span: Span) -> NameId {
        let source = &self.k.files[file as usize];
        let text = &source.text[span.lo as usize..span.hi as usize];
        self.k.names.intern_ident(text)
    }

    fn scope_of(&self, ctx: Ctx, node: NodeId) -> u32 {
        *self
            .k
            .scope_of
            .get(&node_key(ctx.unit, node.index()))
            .expect("collection opened the node's scope")
    }

    fn open(&self, ctx: Ctx, node: NodeId) -> Ctx {
        Ctx {
            scope: self.scope_of(ctx, node),
            ..ctx
        }
    }

    fn error(
        &self,
        ctx: Ctx,
        offset: u32,
        message: impl Into<std::borrow::Cow<'static, str>>,
    ) -> NameError {
        NameError::new(ctx.file, offset, message)
    }

    fn push_ref(
        &mut self,
        ctx: Ctx,
        node: NodeId,
        ns: Ns,
        target: Target,
    ) -> Result<(), NameError> {
        if let (Some(forward), Target::Def(def)) = (self.forward, target) {
            let d = self.k.defs[def as usize];
            if d.kind == DefKind::Generic && d.scope == forward.scope && def >= forward.first {
                return Err(NameError::new(
                    forward.file,
                    forward.offset,
                    "generic default references a parameter not yet declared",
                ));
            }
        }
        // An associated path's prefix names its type too (`Option::<u8>::
        // f` declares `Option`).
        // Only a definition without source is the library's.
        if let Target::Def(def) | Target::Associated(def) = target
            && let Some(d) = self.k.defs.get(def as usize)
            && d.file == NONE
        {
            self.k.library.note_use(def);
            if self.constant && self.k.imported.contains(def) {
                self.k.const_names.insert(d.name.0, ());
            }
        }
        self.k.refs.push(Ref {
            file: ctx.file,
            node: node.index(),
            scope: ctx.scope,
            ns,
            target,
        });
        Ok(())
    }

    fn expansion(&mut self, ctx: Ctx, node: NodeId) {
        self.k.expansions.push(Expansion {
            file: ctx.file,
            node: node.index(),
            scope: ctx.scope,
        });
    }

    // ----- modules and items -----

    /// The module's context and its item nodes.
    fn module_items(&self, module: u32) -> (Ctx, Vec<NodeId>) {
        let m = self.k.modules[module as usize];
        let ctx = Ctx {
            file: m.file,
            unit: m.unit,
            module,
            scope: m.scope,
        };
        let items = match m.body {
            Body::FileRoot => {
                let Some(root) = load::root_items(&self.k.files[m.file as usize]) else {
                    return (ctx, Vec::new());
                };
                match self.kind(m.file, root) {
                    Kind::Crate(list) => self.list(m.file, list),
                    _ => Vec::new(),
                }
            }
            Body::Inline(node) => {
                let Kind::Item(id) = self.kind(m.file, node_id(node)) else {
                    return (ctx, Vec::new());
                };
                match self.ast(m.file).item(id).kind {
                    ItemKind::Module { items: Some(list) } => self.list(m.file, list),
                    _ => Vec::new(),
                }
            }
        };
        (ctx, items)
    }

    fn module(&mut self, module: u32) -> Result<(), NameError> {
        let (ctx, items) = self.module_items(module);
        for item in items {
            self.item(ctx, item)?;
        }
        Ok(())
    }

    /// Defines the generic parameters and `for<>` binder lifetimes of a
    /// module's items, bodies included, in the collection order: each
    /// parameter before its bounds, an item's generics before its
    /// signature, where-clauses and body. Nothing resolves here.
    fn define_signatures(&mut self, module: u32) -> Result<(), NameError> {
        let (ctx, items) = self.module_items(module);
        let mut stack: Vec<SigTask> = items
            .into_iter()
            .rev()
            .map(|n| SigTask::Item(ctx, n))
            .collect();
        let mut scratch = Vec::new();
        while let Some(task) = stack.pop() {
            let mark = stack.len();
            match task {
                SigTask::Item(ctx, node) => self.signature_item(ctx, node, &mut stack),
                SigTask::Generic(ctx, param) => {
                    self.define_param(ctx, param)?;
                    if let Kind::Generic(gid) = self.kind(ctx.file, param) {
                        let g = *self.ast(ctx.file).generic(gid);
                        let file = ctx.file;
                        stack.extend(
                            self.list(file, g.bounds)
                                .into_iter()
                                .map(|b| SigTask::Node(ctx, b)),
                        );
                        stack.extend(g.ty.map(|t| SigTask::Node(ctx, t)));
                        stack.extend(g.default.map(|d| SigTask::Node(ctx, d)));
                    }
                }
                SigTask::Node(ctx, node) => {
                    let Some(node) = self.active(ctx.file, node) else {
                        continue;
                    };
                    let file = ctx.file;
                    match self.kind(file, node) {
                        Kind::Item(_) => stack.push(SigTask::Item(ctx, node)),
                        Kind::Bound { binders, value, .. } => {
                            let inner = self.open(ctx, node);
                            self.unbounded_binder(ctx, binders)?;
                            self.quantified_lifetimes(inner, node, binders)?;
                            stack.extend(
                                self.list(file, binders)
                                    .into_iter()
                                    .map(|b| SigTask::Generic(inner, b)),
                            );
                            stack.push(SigTask::Node(inner, value));
                        }
                        Kind::Where {
                            has_binder,
                            binders,
                            subject,
                            bounds,
                        } => {
                            let inner = if has_binder {
                                self.open(ctx, node)
                            } else {
                                ctx
                            };
                            if has_binder {
                                self.unbounded_binder(ctx, binders)?;
                                self.quantified_lifetimes(inner, node, binders)?;
                                stack.extend(
                                    self.list(file, binders)
                                        .into_iter()
                                        .map(|b| SigTask::Generic(inner, b)),
                                );
                            }
                            stack.push(SigTask::Node(inner, subject));
                            stack.extend(
                                self.list(file, bounds)
                                    .into_iter()
                                    .map(|b| SigTask::Node(inner, b)),
                            );
                        }
                        Kind::FunctionType(id) => {
                            let fty = *self.ast(file).fn_type(id);
                            let inner = if fty.has_binder {
                                self.open(ctx, node)
                            } else {
                                ctx
                            };
                            if fty.has_binder {
                                self.unbounded_binder(ctx, fty.binders)?;
                                stack.extend(
                                    self.list(file, fty.binders)
                                        .into_iter()
                                        .map(|b| SigTask::Generic(inner, b)),
                                );
                            }
                            stack.extend(
                                self.list(file, fty.params)
                                    .into_iter()
                                    .map(|p| SigTask::Node(inner, p)),
                            );
                            stack.extend(fty.result.map(|r| SigTask::Node(inner, r)));
                        }
                        // Macro input is opaque.
                        Kind::Macro { .. } => {}
                        _ => {
                            scratch.clear();
                            walk::children(self.ast(file), node, &mut scratch);
                            stack.extend(scratch.iter().map(|&c| SigTask::Node(ctx, c)));
                        }
                    }
                }
            }
            // Each task's children run in source order.
            stack[mark..].reverse();
        }
        Ok(())
    }

    /// Pushes an item's generic parameters and then its other parts.
    fn signature_item(&mut self, ctx: Ctx, node: NodeId, stack: &mut Vec<SigTask>) {
        let Some(node) = self.active(ctx.file, node) else {
            return;
        };
        let Kind::Item(id) = self.kind(ctx.file, node) else {
            stack.push(SigTask::Node(ctx, node));
            return;
        };
        let file = ctx.file;
        let item = *self.ast(file).item(id);
        let nodes = |r: &Self, list: ListId, ctx: Ctx| -> Vec<SigTask> {
            r.list(file, list)
                .into_iter()
                .map(|n| SigTask::Node(ctx, n))
                .collect()
        };
        let parts: Vec<SigTask> = match item.kind {
            ItemKind::ExternBlock { items, .. } => {
                let inner = self.open(ctx, node);
                stack.extend(
                    self.list(file, items)
                        .into_iter()
                        .map(|c| SigTask::Item(inner, c)),
                );
                return;
            }
            ItemKind::Function(sig) => {
                let inner = self.open(ctx, node);
                let mut parts = nodes(self, sig.params, inner);
                parts.extend(sig.result.map(|r| SigTask::Node(inner, r)));
                parts.extend(nodes(self, item.where_clause, inner));
                parts.extend(sig.body.map(|b| SigTask::Node(inner, b)));
                parts
            }
            ItemKind::Struct { fields, .. } | ItemKind::Union { fields } => {
                let inner = self.open(ctx, node);
                let mut parts = nodes(self, item.where_clause, inner);
                parts.extend(nodes(self, fields, inner));
                parts
            }
            ItemKind::Enum { variants } => {
                let inner = self.open(ctx, node);
                let mut parts = nodes(self, item.where_clause, inner);
                parts.extend(nodes(self, variants, inner));
                parts
            }
            ItemKind::Trait { bounds, items, .. } => {
                let inner = self.open(ctx, node);
                let mut parts = nodes(self, bounds, inner);
                parts.extend(nodes(self, item.where_clause, inner));
                parts.extend(
                    self.list(file, items)
                        .into_iter()
                        .map(|c| SigTask::Item(inner, c)),
                );
                parts
            }
            ItemKind::Impl {
                trait_path,
                ty,
                items,
                ..
            } => {
                let inner = self.open(ctx, node);
                let mut parts: Vec<SigTask> = trait_path
                    .map(|t| SigTask::Node(inner, t))
                    .into_iter()
                    .collect();
                parts.push(SigTask::Node(inner, ty));
                parts.extend(nodes(self, item.where_clause, inner));
                parts.extend(
                    self.list(file, items)
                        .into_iter()
                        .map(|c| SigTask::Item(inner, c)),
                );
                parts
            }
            ItemKind::Const { ty, value } | ItemKind::Static { ty, value, .. } => {
                let inner = self.open(ctx, node);
                let mut parts = vec![SigTask::Node(inner, ty)];
                parts.extend(value.map(|v| SigTask::Node(inner, v)));
                parts
            }
            ItemKind::TypeAlias { bounds, ty } => {
                let inner = self.open(ctx, node);
                let mut parts = nodes(self, bounds, inner);
                parts.extend(ty.map(|t| SigTask::Node(inner, t)));
                parts.extend(nodes(self, item.where_clause, inner));
                parts
            }
            _ => return,
        };
        let inner = self.open(ctx, node);
        // Synthetic `impl` parameters are numbered before the written ones
        // (the reference's collection order, [`super::apit`]).
        let generics = self.list(file, item.generics);
        let ast = self.ast(file);
        let (synthetic, written): (Vec<NodeId>, Vec<NodeId>) = generics
            .into_iter()
            .partition(|&g| ast.impl_param_source(g).is_some());
        stack.extend(
            synthetic
                .into_iter()
                .chain(written)
                .map(|g| SigTask::Generic(inner, g)),
        );
        stack.extend(parts);
    }

    /// Resolves an item's body or value, which is constant code or not
    /// whatever its item is nested in.
    fn code(&mut self, constant: bool, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let outer = std::mem::replace(&mut self.constant, constant);
        let result = self.expr(ctx, node);
        self.constant = outer;
        result
    }

    fn item(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let Some(node) = self.active(ctx.file, node) else {
            return Ok(());
        };
        let Kind::Item(id) = self.kind(ctx.file, node) else {
            return self.expr(ctx, node);
        };
        let item = *self.ast(ctx.file).item(id);
        match item.kind {
            ItemKind::Function(sig) => {
                let inner = self.open(ctx, node);
                self.generics(inner, item.generics)?;
                // An expanded crate resolves the where-clause with the
                // generics, before the parameters (rustc's generic rib).
                if self.pa8.is_some() {
                    self.where_clause(inner, item.where_clause)?;
                }
                let bodyless = sig.body.is_none();
                self.params(inner, sig.params, DefKind::Parameter, bodyless)?;
                if let Some(result) = sig.result {
                    self.ty(inner, result)?;
                }
                if self.pa8.is_none() {
                    self.where_clause(inner, item.where_clause)?;
                }
                if let Some(body) = sig.body {
                    self.code(sig.is_const, inner, body)?;
                }
            }
            ItemKind::Struct { fields, .. } | ItemKind::Union { fields } => {
                let inner = self.open(ctx, node);
                self.generics(inner, item.generics)?;
                self.where_clause(inner, item.where_clause)?;
                self.fields(inner, fields)?;
            }
            ItemKind::Enum { variants } => {
                let inner = self.open(ctx, node);
                self.generics(inner, item.generics)?;
                self.where_clause(inner, item.where_clause)?;
                for variant in self.list(ctx.file, variants) {
                    let Some(variant) = self.active(ctx.file, variant) else {
                        continue;
                    };
                    let Kind::Variant(vid) = self.kind(ctx.file, variant) else {
                        continue;
                    };
                    let v = *self.ast(ctx.file).variant(vid);
                    self.fields(inner, v.fields)?;
                    if let Some(discriminant) = v.discriminant {
                        self.code(true, inner, discriminant)?;
                    }
                }
            }
            ItemKind::Trait { bounds, items, .. } => {
                let inner = self.open(ctx, node);
                self.generics(inner, item.generics)?;
                for bound in self.list(ctx.file, bounds) {
                    self.bound(inner, bound)?;
                }
                self.where_clause(inner, item.where_clause)?;
                for child in self.list(ctx.file, items) {
                    self.item(inner, child)?;
                }
            }
            ItemKind::Impl {
                trait_path,
                ty,
                items,
                ..
            } => {
                let inner = self.open(ctx, node);
                self.generics(inner, item.generics)?;
                if let Some(path) = trait_path {
                    self.trait_path(inner, path)?;
                }
                self.ty(inner, ty)?;
                self.where_clause(inner, item.where_clause)?;
                for child in self.list(ctx.file, items) {
                    self.item(inner, child)?;
                }
            }
            ItemKind::Const { ty, value } | ItemKind::Static { ty, value, .. } => {
                let inner = self.open(ctx, node);
                self.generics(inner, item.generics)?;
                self.ty(inner, ty)?;
                if let Some(value) = value {
                    self.code(true, inner, value)?;
                }
            }
            ItemKind::TypeAlias { bounds, ty } => {
                let inner = self.open(ctx, node);
                self.generics(inner, item.generics)?;
                for bound in self.list(ctx.file, bounds) {
                    self.bound(inner, bound)?;
                }
                if let Some(ty) = ty {
                    self.ty(inner, ty)?;
                }
                self.where_clause(inner, item.where_clause)?;
            }
            ItemKind::ExternBlock { items, .. } => {
                let inner = self.open(ctx, node);
                for child in self.list(ctx.file, items) {
                    self.item(inner, child)?;
                }
            }
            ItemKind::MacroInvocation(mac) => {
                if self.pa8.is_some() {
                    self.expr(ctx, mac)?;
                } else {
                    self.expansion(ctx, mac);
                }
            }
            ItemKind::MacroRules(_) => {
                if let Some(state) = self.pa8
                    && let Some(&mac) = state.rules_at.get(&node_key(ctx.file, node.index()))
                {
                    self.push_local(ctx.scope, Ns::Macro, NameId(NONE), 0, NONE, mac);
                }
            }
            ItemKind::ForeignType { .. }
            | ItemKind::Module { .. }
            | ItemKind::Use(_)
            | ItemKind::MacroDef { .. }
            | ItemKind::ExternCrate { .. } => {}
        }
        Ok(())
    }

    fn fields(&mut self, ctx: Ctx, fields: ListId) -> Result<(), NameError> {
        for field in self.list(ctx.file, fields) {
            let Some(field) = self.active(ctx.file, field) else {
                continue;
            };
            if let Kind::FieldDef(fid) = self.kind(ctx.file, field) {
                let ty = self.ast(ctx.file).field(fid).ty;
                self.ty(ctx, ty)?;
            }
        }
        Ok(())
    }

    /// Defines the lifetimes a parameter list or `for<>` binder declares.
    /// An expanded crate defines them as resolution enters their scope,
    /// after the primitives; a plain crate at collection.
    fn define_params(&mut self, ctx: Ctx, params: ListId) -> Result<(), NameError> {
        if self.pa8.is_none() {
            return Ok(());
        }
        for param in self.list(ctx.file, params) {
            self.define_param(ctx, param)?;
        }
        Ok(())
    }

    /// Rejects a `for<..>` binder's first lifetime with bounds (rustc:
    /// "bounds cannot be used in this context").
    fn unbounded_binder(&self, ctx: Ctx, binders: ListId) -> Result<(), NameError> {
        for param in self.list(ctx.file, binders) {
            let Some(param) = self.active(ctx.file, param) else {
                continue;
            };
            if let Kind::Generic(id) = self.kind(ctx.file, param)
                && !self
                    .list(ctx.file, self.ast(ctx.file).generic(id).bounds)
                    .is_empty()
            {
                let lo = self.span(ctx.file, param).lo;
                return Err(NameError::new(ctx.file, lo, BOUNDED_BINDER));
            }
        }
        Ok(())
    }

    /// Defines the lifetimes of quantifier `node`'s `for<..>` binder (a
    /// bound's or a where-clause's): one shadowing an enclosing lifetime
    /// is the quantifier's error (`shadow-outer`).
    fn quantified_lifetimes(
        &mut self,
        ctx: Ctx,
        node: NodeId,
        params: ListId,
    ) -> Result<(), NameError> {
        if self.pa8.is_none() {
            return Ok(());
        }
        for param in self.list(ctx.file, params) {
            if let Err(e) = self.define_param(ctx, param) {
                return Err(
                    match e.message.contains("shadows a lifetime already in scope") {
                        true => NameError::new(
                            ctx.file,
                            self.span(ctx.file, node).lo,
                            "quantified lifetime shadows an enclosing lifetime",
                        ),
                        false => e,
                    },
                );
            }
        }
        Ok(())
    }

    /// Defines one generic parameter or binder lifetime once.
    fn define_param(&mut self, ctx: Ctx, param: NodeId) -> Result<(), NameError> {
        let Some(param) = self.active(ctx.file, param) else {
            return Ok(());
        };
        let Kind::Generic(gid) = self.kind(ctx.file, param) else {
            return Ok(());
        };
        let g = *self.ast(ctx.file).generic(gid);
        let source = self.ast(ctx.file).impl_param_source(param);
        // Collection defined a listed crate's written types and constants.
        let listed = self.pa8.is_some_and(|state| state.config.lists_definitions);
        if (listed && g.kind != GenericKind::Lifetime && source.is_none())
            || (self.predefined)
                .insert(node_key(ctx.file, param.index()), ())
                .is_some()
        {
            return Ok(());
        }
        // An argument-position `impl` type's synthetic parameter is
        // anonymous: an unnameable name, no binding ([`super::apit`]).
        if let Some(source) = source {
            let spelling = format!("{}{}-{}", super::apit::ANONYMOUS, ctx.file, source.index());
            let name = self.k.names.intern_ident(&spelling);
            let at = Some((ctx.file, source.index()));
            self.k.new_def(
                Ns::Type,
                DefKind::Generic,
                name,
                ctx.scope,
                ctx.module,
                at,
                NONE,
            );
            return Ok(());
        }
        let name = self.intern(ctx.file, g.name);
        let ns = match g.kind {
            GenericKind::Lifetime => Ns::Lifetime,
            GenericKind::Type => Ns::Type,
            GenericKind::Const => Ns::Value,
        };
        // Collection checked the types' and constants' names.
        if ns == Ns::Lifetime {
            if super::collect::binds_generic(self.k, ctx.scope, ns, name) {
                let message = format!("duplicate lifetime name `{}`", self.k.name(name));
                return Err(NameError::new(ctx.file, g.name.lo, message));
            }
            super::collect::lifetime_shadow(self.k, ctx.scope, name, ctx.file, g.name.lo)?;
        }
        let def = self.k.new_def(
            ns,
            DefKind::Generic,
            name,
            ctx.scope,
            ctx.module,
            Some((ctx.file, param.index())),
            NONE,
        );
        self.k.bind_direct(ctx.scope, def, false);
        Ok(())
    }

    fn generics(&mut self, ctx: Ctx, generics: ListId) -> Result<(), NameError> {
        self.define_params(ctx, generics)?;
        for param in self.list(ctx.file, generics) {
            let Some(param) = self.active(ctx.file, param) else {
                continue;
            };
            let Kind::Generic(gid) = self.kind(ctx.file, param) else {
                continue;
            };
            let g = *self.ast(ctx.file).generic(gid);
            for bound in self.list(ctx.file, g.bounds) {
                self.bound(ctx, bound)?;
            }
            if let Some(ty) = g.ty {
                self.ty(ctx, ty)?;
            }
            if let Some(default) = g.default {
                let name = self.intern(ctx.file, g.name);
                let ns = match g.kind {
                    GenericKind::Lifetime => Ns::Lifetime,
                    GenericKind::Type => Ns::Type,
                    GenericKind::Const => Ns::Value,
                };
                let first = self
                    .k
                    .binding(ctx.scope, ns, name)
                    .map_or(NONE, |binding| binding.def);
                let saved = self.forward.replace(Forward {
                    scope: ctx.scope,
                    first,
                    file: ctx.file,
                    offset: self.span(ctx.file, param).lo,
                });
                let result = match g.kind {
                    GenericKind::Const => self.generic_arg(ctx, default),
                    _ => self.ty(ctx, default),
                };
                self.forward = saved;
                result?;
            }
        }
        Ok(())
    }

    fn where_clause(&mut self, ctx: Ctx, clause: ListId) -> Result<(), NameError> {
        for predicate in self.list(ctx.file, clause) {
            let Some(predicate) = self.active(ctx.file, predicate) else {
                continue;
            };
            let Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } = self.kind(ctx.file, predicate)
            else {
                self.ty(ctx, predicate)?;
                continue;
            };
            let inner = if has_binder {
                let inner = self.open(ctx, predicate);
                self.quantified_lifetimes(inner, predicate, binders)?;
                inner
            } else {
                ctx
            };
            self.ty(inner, subject)?;
            for bound in self.list(ctx.file, bounds) {
                self.bound(inner, bound)?;
            }
        }
        Ok(())
    }

    fn bound(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let Some(node) = self.active(ctx.file, node) else {
            return Ok(());
        };
        match self.kind(ctx.file, node) {
            Kind::Bound { binders, value, .. } => {
                let inner = self.open(ctx, node);
                self.quantified_lifetimes(inner, node, binders)?;
                self.trait_path(inner, value)
            }
            _ => self.ty(ctx, node),
        }
    }

    // ----- patterns -----

    /// Resolves the parameters of a function or closure and binds them in
    /// the item's scope.
    fn params(
        &mut self,
        ctx: Ctx,
        params: ListId,
        kind: DefKind,
        bodyless: bool,
    ) -> Result<(), NameError> {
        let base = self.pats.len();
        let group = self.enter_group(base, bodyless);
        let saved = std::mem::replace(&mut self.def_kind, kind);
        for param in self.list(ctx.file, params) {
            let Some(param) = self.active(ctx.file, param) else {
                continue;
            };
            // The names of a function without a body are distinct within
            // one parameter only.
            if bodyless {
                self.pat_base = self.pats.len();
                self.pat_indexed = false;
            }
            match self.kind(ctx.file, param) {
                // The type resolves before the pattern, as a `let`'s: a
                // library header the type loads (the prelude `Option`)
                // is defined before the parameter's binding (pa26
                // `library-types/option`).
                Kind::Parameter { pat, ty } => {
                    if let Some(ty) = ty {
                        self.ty(ctx, ty)?;
                    }
                    self.pattern(ctx, pat)?;
                }
                Kind::Receiver { lifetime, .. } => {
                    if lifetime.lo != lifetime.hi {
                        self.lifetime_at(ctx, param, lifetime)?;
                    }
                    let name = self.k.names.intern("self");
                    let span = self.span(ctx.file, param);
                    self.add_binding(ctx, name, param, (span.lo, span.lo), false, false)?;
                }
                Kind::Variadic => {}
                _ => self.ty(ctx, param)?,
            }
        }
        self.def_kind = saved;
        self.leave_group(group);
        self.bind_pats(ctx, base);
        Ok(())
    }

    /// Resolves one complete pattern and binds its names in `ctx.scope`.
    fn bind_pattern(&mut self, ctx: Ctx, pat: NodeId) -> Result<(), NameError> {
        let base = self.pats.len();
        let group = self.enter_group(base, false);
        let saved = std::mem::replace(&mut self.def_kind, DefKind::Local);
        let result = self.pattern(ctx, pat);
        self.def_kind = saved;
        self.leave_group(group);
        result?;
        self.bind_pats(ctx, base);
        Ok(())
    }

    /// Starts a pattern or parameter list whose names start at `base`. A
    /// type or constant inside an enclosing pattern (an array length, a
    /// const block) starts its own group: it neither sees the enclosing
    /// names as duplicates nor belongs to an enclosing or-pattern
    /// alternative.
    fn enter_group(&mut self, base: usize, bodyless: bool) -> (usize, u32, bool, bool) {
        let saved = (
            self.pat_base,
            self.alternative,
            self.bodyless,
            self.pat_indexed,
        );
        self.pat_base = base;
        self.alternative = 0;
        self.bodyless = bodyless;
        self.pat_indexed = false;
        saved
    }

    fn leave_group(&mut self, (base, alternative, bodyless, indexed): (usize, u32, bool, bool)) {
        self.pat_base = base;
        self.alternative = alternative;
        self.bodyless = bodyless;
        self.pat_indexed = indexed;
    }

    /// Resolves an anonymous constant: see [`Resolver::const_floor`].
    fn anon_const(
        &mut self,
        ctx: Ctx,
        resolve: impl FnOnce(&mut Self) -> Result<(), NameError>,
    ) -> Result<(), NameError> {
        let saved = std::mem::replace(&mut self.const_floor, ctx.scope);
        let constant = std::mem::replace(&mut self.constant, true);
        let result = resolve(self);
        self.const_floor = saved;
        self.constant = constant;
        result
    }

    /// [`Resolver::anon_const`] for the anonymous constant at `node`,
    /// which typing checks as a body of its own: unless it is a literal,
    /// its scope is recorded for its type-relative paths' and method
    /// calls' traits in scope, with whether it is a repeat count
    /// ([`Crate::anon_scopes`]).
    fn anon_body(
        &mut self,
        ctx: Ctx,
        (node, repeat): (NodeId, bool),
        resolve: impl FnOnce(&mut Self) -> Result<(), NameError>,
    ) -> Result<(), NameError> {
        if let Some(active) = self.active(ctx.file, node)
            && !matches!(
                self.kind(ctx.file, active),
                Kind::Literal(_) | Kind::DeferredLiteral(_)
            )
        {
            self.k
                .anon_scopes
                .insert(node_key(ctx.file, active.index()), (ctx.scope, repeat));
        }
        self.anon_const(ctx, resolve)
    }

    /// Whether a binding lies outside the anonymous constant being
    /// resolved.
    fn outside_const(&self, binding: &Binding) -> bool {
        self.const_floor != NONE && binding.scope <= self.const_floor
    }

    fn bind_pats(&mut self, ctx: Ctx, base: usize) {
        for at in base..self.pats.len() {
            let p = self.pats[at];
            if self.pa8.is_some() {
                self.push_local(ctx.scope, Ns::Value, p.name, p.ctx, p.def, NONE);
                continue;
            }
            self.k.bind(Binding {
                scope: ctx.scope,
                name: p.name,
                def: p.def,
                access: ctx.module,
                import: NONE,
                ns: Ns::Value,
                origin: Origin::Direct,
                ambiguous: false,
                member: false,
            });
        }
        self.truncate_pats(base);
    }

    /// Pushes a pattern name, indexed as the topmost of its name and
    /// context when its pattern is indexed.
    fn push_pat(&mut self, mut p: PatName) {
        let at = self.pats.len() as u32;
        p.below = if self.pat_indexed {
            self.pat_top.insert((p.name, p.ctx), at).unwrap_or(NONE)
        } else {
            UNINDEXED
        };
        self.pats.push(p);
    }

    /// Pops the pattern names above `len`, restoring the entry below each
    /// indexed one as the topmost.
    fn truncate_pats(&mut self, len: usize) {
        if self.pat_top.is_empty() {
            self.pats.truncate(len);
            return;
        }
        while self.pats.len() > len {
            let p = self.pats.pop().expect("above len");
            match p.below {
                UNINDEXED => {}
                NONE => {
                    self.pat_top.remove(&(p.name, p.ctx));
                }
                below => {
                    self.pat_top.insert((p.name, p.ctx), below);
                }
            }
        }
    }

    /// Whether the current pattern already binds `name` in `hygiene`: a
    /// scan of a small pattern, else one lookup of its topmost entry,
    /// which is in the pattern when it lies at or above `pat_base`.
    fn pattern_binds(&mut self, name: NameId, hygiene: u32) -> bool {
        if !self.pat_indexed {
            let names = &self.pats[self.pat_base..];
            if names.len() < PAT_SCAN {
                return names.iter().any(|p| p.name == name && p.ctx == hygiene);
            }
            self.index_pattern();
        }
        self.pat_top
            .get(&(name, hygiene))
            .is_some_and(|&at| at as usize >= self.pat_base)
    }

    /// Indexes the current pattern's names in `pat_top`, once it has
    /// [`PAT_SCAN`] of them.
    #[cold]
    #[inline(never)]
    fn index_pattern(&mut self) {
        self.pat_indexed = true;
        for at in self.pat_base..self.pats.len() {
            let p = self.pats[at];
            self.pats[at].below = self
                .pat_top
                .insert((p.name, p.ctx), at as u32)
                .unwrap_or(NONE);
        }
    }

    /// Binds `name`, whose identifier starts at `at` (its hygiene: a
    /// macro's `ref $name` binds in the name's context), reporting at
    /// `offset`.
    #[allow(clippy::too_many_arguments)]
    fn add_binding(
        &mut self,
        ctx: Ctx,
        name: NameId,
        node: NodeId,
        (offset, at): (u32, u32),
        by_ref: bool,
        mutable: bool,
    ) -> Result<(), NameError> {
        let hygiene = self.context_at(ctx.file, at);
        if self.pattern_binds(name, hygiene) {
            return Err(self.error(ctx, offset, "duplicate binding in pattern or parameters"));
        }
        let def = if self.alternative > 0 {
            NONE
        } else {
            self.k.new_def(
                Ns::Value,
                self.def_kind,
                name,
                ctx.scope,
                ctx.module,
                Some((ctx.file, node.index())),
                NONE,
            )
        };
        self.push_pat(PatName {
            name,
            def,
            by_ref,
            mutable,
            ctx: hygiene,
            below: UNINDEXED,
        });
        Ok(())
    }

    /// Whether the identifier pattern at `offset` of unit `file` binds
    /// although `found` is a constant or a static of its name: a derive
    /// writes its bindings (`state`, `other`) with its own definition
    /// site, where the item's scope is not seen. (Its other identifier
    /// patterns are the unit struct it derives for.)
    fn derived_binding(&self, file: u32, offset: u32, found: Binding) -> bool {
        matches!(
            self.k.defs[found.def as usize].kind,
            DefKind::Generic | DefKind::Const | DefKind::Static
        ) && self.pa8.is_some_and(|state| state.derived(file, offset))
    }

    fn pattern(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let Some(node) = self.active(ctx.file, node) else {
            return Ok(());
        };
        match self.kind(ctx.file, node) {
            Kind::Binding {
                mutable,
                by_ref,
                name,
                sub,
            } => {
                let id = self.intern(ctx.file, name);
                let offset = self.span(ctx.file, node).lo;
                if !self.bodyless
                    && let Some(binding) = self.head_lookup(ctx, name.lo, Ns::Value, id)
                    && !self.derived_binding(ctx.file, name.lo, binding)
                {
                    let def = self.k.defs[binding.def as usize];
                    // A const generic parameter (the value namespace's
                    // generic) is a path pattern (the Reference's
                    // `patterns.ident.precedent`) whose value is unknown
                    // before instantiation (`patterns.const.generic`;
                    // rustc's E0158 and E0530).
                    if def.kind == DefKind::Generic {
                        let message = match mutable || by_ref || sub.is_some() {
                            false => "const parameters cannot be used in patterns",
                            true => {
                                "pattern binding cannot shadow a constant, static or constructor"
                            }
                        };
                        return Err(self.error(ctx, offset, message));
                    }
                    let constant = match def.kind {
                        // A tuple constructor is a path of the wrong form,
                        // which typing reports.
                        DefKind::Const | DefKind::Constructor | DefKind::Variant => Some(true),
                        DefKind::Static => Some(false),
                        _ => None,
                    };
                    if let Some(pathlike) = constant {
                        if !pathlike || mutable || by_ref || sub.is_some() {
                            return Err(self.error(
                                ctx,
                                offset,
                                "pattern binding cannot shadow a constant, static or constructor",
                            ));
                        }
                        if binding.ambiguous {
                            return Err(self.ambiguous(ctx, offset, Ns::Value, id));
                        }
                        return self.push_ref(ctx, node, Ns::Value, Target::Def(binding.def));
                    }
                }
                self.add_binding(ctx, id, node, (offset, name.lo), by_ref, mutable)?;
                if let Some(sub) = sub {
                    self.pattern(ctx, sub)?;
                }
                Ok(())
            }
            Kind::Pattern {
                flavor: PatFlavor::Or,
                children,
                ..
            } => self.or_pattern(ctx, children),
            Kind::Pattern { path, children, .. } => {
                if let Some(path) = path {
                    self.path(ctx, path, Ns::Value)?;
                }
                for child in self.list(ctx.file, children) {
                    self.pattern(ctx, child)?;
                }
                Ok(())
            }
            Kind::StructPattern { path, fields, .. } => {
                self.path(ctx, path, Ns::Type)?;
                for field in self.list(ctx.file, fields) {
                    let Some(field) = self.active(ctx.file, field) else {
                        continue;
                    };
                    match self.kind(ctx.file, field) {
                        Kind::PatternField { pat, .. } => self.pattern(ctx, pat)?,
                        _ => self.pattern(ctx, field)?,
                    }
                }
                Ok(())
            }
            Kind::ReferencePattern { pat, .. } => self.pattern(ctx, pat),
            Kind::Receiver { lifetime, .. } => {
                if lifetime.lo != lifetime.hi {
                    self.lifetime_at(ctx, node, lifetime)?;
                }
                let name = self.k.names.intern("self");
                let offset = self.span(ctx.file, node).lo;
                self.add_binding(ctx, name, node, (offset, offset), false, false)
            }
            Kind::Group(inner) => self.pattern(ctx, inner),
            Kind::Tuple(items) | Kind::Array(items) => {
                for item in self.list(ctx.file, items) {
                    self.pattern(ctx, item)?;
                }
                Ok(())
            }
            Kind::PatternRange { start, end, .. } => {
                if let Some(start) = start {
                    self.expr(ctx, start)?;
                }
                if let Some(end) = end {
                    self.expr(ctx, end)?;
                }
                Ok(())
            }
            Kind::Wildcard | Kind::RestPattern | Kind::Literal(_) | Kind::DeferredLiteral(_) => {
                Ok(())
            }
            Kind::Macro { .. } => {
                self.expansion(ctx, node);
                Ok(())
            }
            _ => self.expr(ctx, node),
        }
    }

    fn or_pattern(&mut self, ctx: Ctx, children: ListId) -> Result<(), NameError> {
        let alternatives: Vec<NodeId> = self
            .list(ctx.file, children)
            .into_iter()
            .filter_map(|alt| self.active(ctx.file, alt))
            .collect();
        let Some((&first, rest)) = alternatives.split_first() else {
            return Ok(());
        };
        let base = self.pats.len();
        self.pattern(ctx, first)?;
        let names: Vec<PatName> = self.pats[base..].to_vec();
        for &alt in rest {
            // Resolve the alternative without the first one's names.
            self.truncate_pats(base);
            self.alternative += 1;
            let result = self.pattern(ctx, alt);
            self.alternative -= 1;
            result?;
            let mut got: Vec<PatName> = self.pats[base..].to_vec();
            self.truncate_pats(base);
            let mut want = names.clone();
            got.sort_by_key(|p| (p.name.0, p.ctx));
            want.sort_by_key(|p| (p.name.0, p.ctx));
            let same = got.len() == want.len()
                && got.iter().zip(&want).all(|(a, b)| {
                    a.name == b.name
                        && a.ctx == b.ctx
                        && a.by_ref == b.by_ref
                        && a.mutable == b.mutable
                });
            if !same {
                let offset = self.span(ctx.file, alt).lo;
                return Err(self.error(
                    ctx,
                    offset,
                    "or-pattern alternatives bind different names or modes",
                ));
            }
        }
        self.truncate_pats(base);
        for p in names {
            self.push_pat(p);
        }
        Ok(())
    }

    // ----- expressions -----

    fn expr(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let Some(node) = self.active(ctx.file, node) else {
            return Ok(());
        };
        let kind = self.kind(ctx.file, node);
        match kind {
            Kind::Item(_) => self.item(ctx, node),
            Kind::Name | Kind::Path { .. } => self.path(ctx, node, Ns::Value),
            Kind::Qualified { .. } => self.qualified(ctx, node),
            Kind::Block {
                flavor: BlockFlavor::Const,
                ..
            } if self.const_floor != ctx.scope => self.anon_const(ctx, |this| this.expr(ctx, node)),
            Kind::Block { stmts, tail, .. } => {
                let inner = self.open(ctx, node);
                for stmt in self.list(ctx.file, stmts) {
                    self.expr(inner, stmt)?;
                }
                if let Some(tail) = tail {
                    self.expr(inner, tail)?;
                }
                Ok(())
            }
            Kind::Repeat { value, count } => {
                self.expr(ctx, value)?;
                self.anon_body(ctx, (count, true), |this| this.expr(ctx, count))
            }
            Kind::Statement { expr: inner, .. } => self.expr(ctx, inner),
            Kind::Expansion { items, tail } => {
                for item in self.list(ctx.file, items) {
                    self.expr(ctx, item)?;
                }
                if let Some(tail) = tail {
                    self.expr(ctx, tail)?;
                }
                Ok(())
            }
            Kind::Let(id) => {
                let stmt = *self.ast(ctx.file).let_stmt(id);
                if let Some(ty) = stmt.ty {
                    self.ty(ctx, ty)?;
                }
                if let Some(init) = stmt.init {
                    self.expr(ctx, init)?;
                }
                if let Some(els) = stmt.els {
                    self.expr(ctx, els)?;
                }
                self.bind_pattern(ctx, stmt.pat)
            }
            Kind::LetCondition { pat, value } => {
                self.expr(ctx, value)?;
                self.bind_pattern(ctx, pat)
            }
            Kind::If { .. } => self.if_chain(ctx, node),
            Kind::While { cond, body } => {
                let inner = self.open(ctx, node);
                self.expr(inner, cond)?;
                self.expr(inner, body)
            }
            Kind::For { pat, iter, body } => {
                self.expr(ctx, iter)?;
                let inner = self.open(ctx, node);
                self.bind_pattern(inner, pat)?;
                self.expr(inner, body)?;
                // The loop desugars to the iterator language items,
                // published after the walk (after the operators' items:
                // the reference's names view).
                self.k.library.for_demanded = true;
                Ok(())
            }
            Kind::Label { label, body } => {
                let inner = self.open(ctx, node);
                let name = self.intern(ctx.file, label);
                let def = self.k.new_def(
                    Ns::Label,
                    DefKind::Label,
                    name,
                    inner.scope,
                    ctx.module,
                    Some((ctx.file, node.index())),
                    NONE,
                );
                if self.pa8.is_some() {
                    let hygiene = self.context_at(ctx.file, label.lo);
                    self.push_local(inner.scope, Ns::Label, name, hygiene, def, NONE);
                } else {
                    self.k.bind_direct(inner.scope, def, false);
                }
                self.expr(inner, body)
            }
            Kind::Break { label, value } => {
                if let Some(label) = label.get() {
                    self.label(ctx, node, label)?;
                }
                if let Some(value) = value {
                    self.expr(ctx, value)?;
                }
                Ok(())
            }
            Kind::Continue(label) => {
                if let Some(label) = label.get() {
                    self.label(ctx, node, label)?;
                }
                Ok(())
            }
            Kind::Match { scrutinee, arms } => {
                self.expr(ctx, scrutinee)?;
                for arm in self.list(ctx.file, arms) {
                    let Some(arm) = self.active(ctx.file, arm) else {
                        continue;
                    };
                    let Kind::Arm { pat, guard, body } = self.kind(ctx.file, arm) else {
                        continue;
                    };
                    let inner = self.open(ctx, arm);
                    self.bind_pattern(inner, pat)?;
                    if let Some(guard) = guard {
                        self.expr(inner, guard)?;
                    }
                    self.expr(inner, body)?;
                }
                Ok(())
            }
            Kind::Closure {
                params, ret, body, ..
            } => {
                let inner = self.open(ctx, node);
                self.params(inner, params, DefKind::Parameter, false)?;
                if let Some(ret) = ret {
                    self.ty(inner, ret)?;
                }
                self.expr(inner, body)
            }
            Kind::Macro { .. } => {
                self.expansion(ctx, node);
                Ok(())
            }
            Kind::Struct { path, fields, base } => {
                self.path(ctx, path, Ns::Type)?;
                for field in self.list(ctx.file, fields) {
                    self.expr(ctx, field)?;
                }
                if let Some(base) = base {
                    self.expr(ctx, base)?;
                }
                Ok(())
            }
            Kind::FieldInit { value, .. } => self.expr(ctx, value),
            Kind::OffsetOf { ty, .. } => self.ty(ctx, ty),
            Kind::InlineAsm {
                templates,
                operands,
                ..
            } => {
                self.k.asms.push((ctx.file, node.index()));
                for part in self
                    .list(ctx.file, templates)
                    .into_iter()
                    .chain(self.list(ctx.file, operands))
                {
                    self.expr(ctx, part)?;
                }
                Ok(())
            }
            Kind::Literal(_)
            | Kind::DeferredLiteral(_)
            | Kind::Wildcard
            | Kind::EmptyStatement
            | Kind::RestPattern => Ok(()),
            Kind::Type { .. }
            | Kind::NeverType
            | Kind::InferType
            | Kind::FunctionType(_)
            | Kind::TraitType { .. } => self.ty(ctx, node),
            _ if chain_head(self.ast(ctx.file), node).is_some() => self.chain(ctx, node),
            _ => {
                // A half-open range expression is a `core::ops::Range`,
                // published after the walk.
                if let Kind::Range {
                    start: Some(_),
                    end: Some(_),
                    inclusive: false,
                } = self.kind(ctx.file, node)
                {
                    self.k.library.range_demanded = true;
                }
                let mut children = Vec::new();
                walk::children(self.ast(ctx.file), node, &mut children);
                for child in children {
                    self.expr(ctx, child)?;
                }
                Ok(())
            }
        }
    }

    /// An `if` and its `else if` chain, walked without recursion. Each
    /// condition's bindings live in that `if`'s own scope; every `else`
    /// sees only the enclosing scope.
    fn if_chain(&mut self, ctx: Ctx, mut node: NodeId) -> Result<(), NameError> {
        loop {
            let Kind::If { cond, then, els } = self.kind(ctx.file, node) else {
                return self.expr(ctx, node);
            };
            let inner = self.open(ctx, node);
            self.expr(inner, cond)?;
            self.expr(inner, then)?;
            match els.and_then(|els| self.active(ctx.file, els)) {
                Some(els) => node = els,
                None => return Ok(()),
            }
        }
    }

    /// A left-recursive chain, walked without recursion on its spine.
    fn chain(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let mut spine = vec![node];
        let mut head = node;
        while let Some(left) = chain_head(self.ast(ctx.file), head) {
            let Some(left) = self.active(ctx.file, left) else {
                break;
            };
            if chain_head(self.ast(ctx.file), left).is_none() {
                self.expr(ctx, left)?;
                break;
            }
            spine.push(left);
            head = left;
        }
        for &link in spine.iter().rev() {
            match self.kind(ctx.file, link) {
                Kind::Binary { op, right, .. } => {
                    self.expr(ctx, right)?;
                    // Comparisons desugar to the `cmp` language items,
                    // loaded after resolution (the reference's names view
                    // numbers them after the walk's demands); an equality
                    // operator needs only `PartialEq`.
                    let level = match op {
                        BinOp::Eq | BinOp::Ne => 1,
                        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => 2,
                        _ => 0,
                    };
                    self.needs_cmp = self.needs_cmp.max(level);
                    // A compound assignment names its `ops` trait, which
                    // is published after resolution.
                    if let Some(i) = super::library::assign_index(op) {
                        self.k.library.assign_named |= 1 << i;
                    }
                }
                Kind::Cast { ty, .. } => self.ty(ctx, ty)?,
                Kind::Call { args, .. } => {
                    for arg in self.list(ctx.file, args) {
                        self.expr(ctx, arg)?;
                    }
                }
                Kind::MethodCall(id) => {
                    let m = *self.ast(ctx.file).method(id);
                    self.library_member(ctx, m.name);
                    let args = m.args;
                    for arg in self.list(ctx.file, args) {
                        self.expr(ctx, arg)?;
                    }
                }
                Kind::GenericMethodCall { method, args, .. } => {
                    // `method` is the applied name `f::<..>`.
                    let base = match self.kind(ctx.file, method) {
                        Kind::Applied { base, .. } => base,
                        _ => method,
                    };
                    let name = match self.kind(ctx.file, base) {
                        Kind::MethodName { name } => name,
                        _ => self.span(ctx.file, base),
                    };
                    self.library_member(ctx, name);
                    self.segment_args(ctx, method)?;
                    for arg in self.list(ctx.file, args) {
                        self.expr(ctx, arg)?;
                    }
                }
                Kind::Index { index, .. } => self.expr(ctx, index)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn label(&mut self, ctx: Ctx, node: NodeId, label: Span) -> Result<(), NameError> {
        let name = self.intern(ctx.file, label);
        if self.pa8.is_some() {
            let hygiene = self.context_at(ctx.file, label.lo);
            return match self.local_lookup(ctx.scope, Ns::Label, name, hygiene) {
                Some((def, scope)) if !(self.const_floor != NONE && scope <= self.const_floor) => {
                    self.push_ref(ctx, node, Ns::Label, Target::Def(def))
                }
                _ => {
                    let offset = self.span(ctx.file, node).lo;
                    Err(self.error(ctx, offset, "unresolved label"))
                }
            };
        }
        match self.k.chain_lookup(ctx.scope, Ns::Label, name) {
            Some(binding) if !self.outside_const(&binding) => {
                self.push_ref(ctx, node, Ns::Label, Target::Def(binding.def))
            }
            _ => {
                let offset = self.span(ctx.file, node).lo;
                Err(self.error(ctx, offset, "unresolved label"))
            }
        }
    }

    // ----- types -----

    /// A path in trait position, resolved as a type: its own trait is no
    /// trait object, its arguments' may be.
    fn trait_path(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        self.trait_position = true;
        let done = self.ty(ctx, node);
        self.trait_position = false;
        done
    }

    /// A type path, recording one that names a trait: a trait object
    /// written without `dyn`.
    fn type_path(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let trait_position = std::mem::take(&mut self.trait_position);
        let at = self.k.refs.len();
        self.path(ctx, node, Ns::Type)?;
        if !trait_position
            && let Some(r) = self.k.refs.get(at)
            && (r.file, r.node) == (ctx.file, node.index())
            && let Target::Def(def) = r.target
            && matches!(
                self.k.defs[def as usize].kind,
                DefKind::Trait | DefKind::TraitAlias | DefKind::BuiltinTrait
            )
        {
            self.k.bare_objects.push((ctx.file, node.index()));
        }
        Ok(())
    }

    fn ty(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let Some(node) = self.active(ctx.file, node) else {
            return Ok(());
        };
        match self.kind(ctx.file, node) {
            Kind::Name => {
                let span = self.span(ctx.file, node);
                if self.text(ctx.file, span).starts_with('\'') {
                    self.lifetime_at(ctx, node, span)
                } else {
                    self.type_path(ctx, node)
                }
            }
            Kind::Path { .. } | Kind::Applied { .. } => self.type_path(ctx, node),
            Kind::Qualified { .. } => self.qualified(ctx, node),
            Kind::Type { flavor, children } => {
                let children = self.list(ctx.file, children);
                for (i, &child) in children.iter().enumerate() {
                    if flavor == TyFlavor::Array && i == 1 {
                        self.anon_body(ctx, (child, false), |this| this.expr(ctx, child))?;
                    } else if flavor == TyFlavor::PatRange && i == 1 {
                        // Each range end is an anonymous constant
                        // (rustc's `TyPatKind::Range` ends).
                        self.anon_body(ctx, (child, false), |this| this.pattern(ctx, child))?;
                    } else {
                        self.ty(ctx, child)?;
                    }
                }
                Ok(())
            }
            Kind::Group(inner) => self.ty(ctx, inner),
            Kind::Tuple(items) => {
                for item in self.list(ctx.file, items) {
                    self.ty(ctx, item)?;
                }
                Ok(())
            }
            // An argument-position `impl` type's bounds are its synthetic
            // parameter's, resolved with the generics ([`super::apit`]).
            Kind::TraitType { .. } if self.ast(ctx.file).impl_param(node).is_some() => Ok(()),
            Kind::TraitType { bounds, .. } => {
                if self.ast(ctx.file).is_bare_object(node) {
                    self.k.bare_objects.push((ctx.file, node.index()));
                }
                for bound in self.list(ctx.file, bounds) {
                    self.bound(ctx, bound)?;
                }
                Ok(())
            }
            Kind::Bound { .. } => self.bound(ctx, node),
            Kind::FunctionType(id) => {
                let fty = *self.ast(ctx.file).fn_type(id);
                let inner = if fty.has_binder {
                    let inner = self.open(ctx, node);
                    self.define_params(inner, fty.binders)?;
                    inner
                } else {
                    ctx
                };
                for param in self.list(inner.file, fty.params) {
                    let Some(param) = self.active(ctx.file, param) else {
                        continue;
                    };
                    // A parameter is a field definition: an optional name
                    // (which binds nothing) and its type.
                    match self.kind(ctx.file, param) {
                        Kind::FieldDef(fid) => {
                            let ty = self.ast(ctx.file).field(fid).ty;
                            self.ty(inner, ty)?;
                        }
                        Kind::Parameter { ty: Some(ty), .. } => self.ty(inner, ty)?,
                        Kind::Parameter { ty: None, pat } => self.ty(inner, pat)?,
                        Kind::Variadic => {}
                        _ => self.ty(inner, param)?,
                    }
                }
                if let Some(result) = fty.result {
                    self.ty(inner, result)?;
                }
                Ok(())
            }
            Kind::PreciseCapture(items) => {
                self.capturing = true;
                let mut done = Ok(());
                for item in self.list(ctx.file, items) {
                    done = self.ty(ctx, item);
                    if done.is_err() {
                        break;
                    }
                }
                self.capturing = false;
                done
            }
            Kind::NeverType | Kind::InferType | Kind::Wildcard => Ok(()),
            Kind::Macro { .. } => {
                self.expansion(ctx, node);
                Ok(())
            }
            _ => self.expr(ctx, node),
        }
    }

    fn lifetime_at(&mut self, ctx: Ctx, node: NodeId, span: Span) -> Result<(), NameError> {
        let text = self.text(ctx.file, span);
        if text == "'static" || text == "'_" {
            return Ok(());
        }
        let name = self.intern(ctx.file, span);
        match self.k.chain_lookup(ctx.scope, Ns::Lifetime, name) {
            Some(binding) => self.push_ref(ctx, node, Ns::Lifetime, Target::Def(binding.def)),
            None => {
                let offset = self.span(ctx.file, node).lo;
                Err(self.error(ctx, offset, "unresolved lifetime name"))
            }
        }
    }

    /// A generic argument: a lifetime, a type, a constant or a constraint.
    /// A single name that is not a type is a constant.
    fn generic_arg(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let Some(node) = self.active(ctx.file, node) else {
            return Ok(());
        };
        match self.kind(ctx.file, node) {
            Kind::Name => {
                let span = self.span(ctx.file, node);
                if self.text(ctx.file, span).starts_with('\'') {
                    return self.lifetime_at(ctx, node, span);
                }
                let name = self.intern(ctx.file, span);
                // A hidden type name still counts as a type, as in rustc.
                if matches!(
                    self.k.lexical_chain(ctx.scope, Ns::Type, name),
                    Chain::Missing
                ) && self.k.lexical(ctx.scope, Ns::Value, name).is_some()
                {
                    return self
                        .anon_body(ctx, (node, false), |this| this.path(ctx, node, Ns::Value));
                }
                self.path(ctx, node, Ns::Type)
            }
            Kind::Constraint { target, eq, bounds } => {
                // A generic associated type's arguments (`Out<'a, U> =
                // X`).
                let segment = match self.kind(ctx.file, target) {
                    Kind::Path { segments, .. } => self.list(ctx.file, segments).last().copied(),
                    _ => Some(target),
                };
                if let Some(segment) = segment {
                    self.segment_args(ctx, segment)?;
                }
                if let Some(eq) = eq {
                    self.ty(ctx, eq)?;
                }
                for bound in self.list(ctx.file, bounds) {
                    self.bound(ctx, bound)?;
                }
                Ok(())
            }
            Kind::Literal(_)
            | Kind::DeferredLiteral(_)
            | Kind::Block { .. }
            | Kind::Unary { .. } => self.anon_body(ctx, (node, false), |this| this.expr(ctx, node)),
            _ => self.ty(ctx, node),
        }
    }

    /// The generic arguments of an applied path segment.
    fn segment_args(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        if let Kind::Applied { args, output, .. } = self.kind(ctx.file, node) {
            for arg in self.list(ctx.file, args) {
                self.generic_arg(ctx, arg)?;
            }
            if let Some(output) = output {
                self.ty(ctx, output)?;
            }
        }
        Ok(())
    }

    /// `<T as Trait>::rest`: only the type and the trait are resolved.
    fn qualified(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let Kind::Qualified {
            ty,
            trait_path,
            rest,
        } = self.kind(ctx.file, node)
        else {
            return Ok(());
        };
        let (_, named) = self.segments(ctx.file, rest);
        // A trait member's name is noted before its qualified type and
        // trait resolve (the reference's numbering,: `<u8 as
        // core::ops::Add>::add` publishes the pointers' `add` before
        // `ops`).
        if trait_path.is_some() {
            self.library_member(ctx, named[0].0);
        }
        self.ty(ctx, ty)?;
        if let Some(path) = trait_path {
            self.trait_path(ctx, path)?;
        }
        let segments = match self.kind(ctx.file, rest) {
            Kind::Path { segments, .. } => self.list(ctx.file, segments),
            _ => vec![rest],
        };
        if trait_path.is_none() {
            self.library_member(ctx, named[0].0);
        }
        // A member of an associated type (`<T as Tr>::Item::MAX`).
        if let [_, .., (last, _)] = named.as_slice() {
            self.library_member(ctx, *last);
        }
        for segment in segments {
            self.segment_args(ctx, segment)?;
        }
        Ok(())
    }

    // ----- paths -----

    /// The segments of a path node: `(name span, applied node)`.
    fn segments(&self, file: u32, node: NodeId) -> (bool, Short<(Span, NodeId), 8>) {
        let segment = |node: NodeId| -> (Span, NodeId) {
            match self.kind(file, node) {
                Kind::Applied { base, .. } => (self.span(file, base), node),
                Kind::MethodName { name } => (name, node),
                _ => (self.span(file, node), node),
            }
        };
        let mut out = Short::new((Span { lo: 0, hi: 0 }, node));
        match self.kind(file, node) {
            Kind::Path { absolute, segments } => {
                let list = self.ast(file).list(segments);
                out.extend(list.iter().map(|&raw| segment(node_id(raw))));
                (absolute, out)
            }
            _ => {
                out.push(segment(node));
                (false, out)
            }
        }
    }

    fn path(&mut self, ctx: Ctx, node: NodeId, ns: Ns) -> Result<(), NameError> {
        let Some(node) = self.active(ctx.file, node) else {
            return Ok(());
        };
        match self.kind(ctx.file, node) {
            Kind::Qualified { .. } => return self.qualified(ctx, node),
            Kind::Name | Kind::Path { .. } | Kind::Applied { .. } => {}
            _ => {
                return match ns {
                    Ns::Type => self.ty(ctx, node),
                    _ => self.expr(ctx, node),
                };
            }
        }
        let (absolute, segments) = self.segments(ctx.file, node);
        // A value path of a member named `clone` publishes `Clone` before
        // it resolves (the reference's names view,: `m::S::clone`,
        // `core::slice::Iter::clone`).
        if ns == Ns::Value
            && self.pa8.is_some()
            && let [_, .., (last, _)] = segments.as_slice()
            && self.text(ctx.file, *last) == "clone"
        {
            self.k.ensure_lib_module(super::library::LibModule::Clone);
        }
        let start = self.span(ctx.file, node).lo;
        let target = match self.resolve_path(ctx, &segments, absolute, ns) {
            Ok(target) => target,
            Err(Failure::Unresolved) if ns == Ns::Type && !absolute && segments.len() == 1 => {
                return match self.resolve_path(ctx, &segments, absolute, Ns::Value) {
                    // A precise capture names a const parameter (`use<N>`).
                    Ok(Target::Def(def))
                        if self.k.defs[def as usize].kind == DefKind::Generic && self.capturing =>
                    {
                        self.push_ref(ctx, node, Ns::Value, Target::Def(def))
                    }
                    Ok(Target::Def(def)) if self.k.defs[def as usize].kind == DefKind::Generic => {
                        Err(self.error(ctx, start, "const parameter cannot be used as a type"))
                    }
                    _ => Err(self.failure(ctx, start, ns, Failure::Unresolved)),
                };
            }
            Err(failure) => return Err(self.failure(ctx, start, ns, failure)),
        };
        if ns == Ns::Value
            && let Target::Associated(_) = target
            && let Some(&(last, _)) = segments.last()
        {
            self.library_member(ctx, last);
            let rest = segments.len() - self.associated_at - 1;
            if rest > 1 {
                self.k
                    .associated_rest
                    .insert(super::node_key(ctx.file, node.index()), rest as u32);
            }
        }
        self.push_ref(ctx, node, ns, target)?;
        for &(_, segment) in segments.iter() {
            self.segment_args(ctx, segment)?;
        }
        Ok(())
    }

    /// Publishes the library member a type-relative path or method call
    /// of an expanded crate may name (the on-demand publication: the
    /// slice `len` at the first member so named, whatever it selects; a
    /// member `MAX` asks for the primitive constants after the walk).
    fn library_member(&mut self, ctx: Ctx, name: Span) {
        // A source client's provider primitive members of the name.
        if !self.k.imported.is_empty() {
            let text = &self.k.files[ctx.file as usize].text[name.lo as usize..name.hi as usize];
            if let Some(id) = self.k.names.find(text.strip_prefix("r#").unwrap_or(text)) {
                self.k.member_names.insert(id.0, ());
                if self.constant {
                    self.k.const_names.insert(id.0, ());
                }
            }
        }
        if self.pa8.is_none() {
            return;
        }
        match self.text(ctx.file, name) {
            "len" => self.k.ensure_slice_len(),
            "add" => self.k.ensure_ptr_add(),
            "MAX" | "MIN" => self.k.library.max_named = true,
            // A slice iterator method's name publishes the `for` loop's
            // items after the walk.
            "iter" | "iter_mut" => self.k.library.for_demanded = true,
            // `clone` publishes `Clone`'s member (and the slice iterator's
            // impl) after the walk.
            "clone" => self.k.library.clone_demanded = true,
            // A comparison method's name types its trait.
            name => {
                use super::library::{CMP_ORD, CMP_PARTIAL_EQ, CMP_PARTIAL_ORD, cmp_methods};
                let mut bits = 0;
                for bit in [CMP_PARTIAL_EQ, CMP_PARTIAL_ORD, CMP_ORD] {
                    if cmp_methods(bit).contains(&name) {
                        bits |= bit;
                    }
                }
                self.k.library.cmp_named |= bits;
                // Its trait is published at the name, not after the walk
                // as an operator's (a later local numbers after `eq`
                // named by a method or path, before it under `==`).
                match bits {
                    0 => {}
                    CMP_PARTIAL_EQ => self.k.ensure_partial_eq(),
                    _ => self.k.ensure_cmp(),
                }
            }
        }
    }

    fn failure(&self, ctx: Ctx, offset: u32, ns: Ns, failure: Failure) -> NameError {
        match failure {
            Failure::Unresolved | Failure::External
                if let Some(message) = self.k.unusable_at(ctx.file, offset) =>
            {
                self.error(ctx, offset, message.to_owned())
            }
            Failure::Unresolved
                if let Some((owner, ns, name)) = self.missed
                    && self.k.keeps_private(owner, ns, name) =>
            {
                self.failure(ctx, offset, ns, Failure::Private(ns, name))
            }
            Failure::Unresolved => self.error(
                ctx,
                offset,
                match ns {
                    Ns::Type => "unresolved type name",
                    Ns::Value => "unresolved value name",
                    Ns::Macro => "unresolved macro name",
                    Ns::Lifetime => "unresolved lifetime name",
                    Ns::Label => "unresolved label",
                },
            ),
            Failure::Private(ns, name) => self.error(
                ctx,
                offset,
                format!("private {} name `{}`", ns.name(), self.k.name(name)),
            ),
            Failure::Ambiguous(ns, name) => self.ambiguous(ctx, offset, ns, name),
            Failure::SuperEscapes => self.error(ctx, offset, "super escapes crate root"),
            Failure::External => self.error(ctx, offset, super::imports::NO_CRATE),
            // rustc's E0435 under the course's message for a value that
            // is no constant.
            Failure::NonConstant => self.error(ctx, offset, "unsupported value declaration"),
            Failure::SelfInDefault => {
                self.error(ctx, offset, "generic parameter defaults cannot use `Self`")
            }
            Failure::SelfCapture => self.error(
                ctx,
                offset,
                "Self constructor cannot capture outer implementation parameters",
            ),
        }
    }

    fn ambiguous(&self, ctx: Ctx, offset: u32, ns: Ns, name: NameId) -> NameError {
        self.error(
            ctx,
            offset,
            format!("ambiguous {} name `{}`", ns.name(), self.k.name(name)),
        )
    }

    /// A failed lookup in a scope chain that holds an unexpanded macro
    /// waits for the expansion.
    fn pending(&self, scope: u32) -> Option<u32> {
        if self.pa8.is_some() {
            return None;
        }
        let mut at = scope;
        while at != NONE {
            let sc = self.k.scopes[at as usize];
            if sc.pending {
                return Some(at);
            }
            if sc.kind == ScopeKind::Module {
                break;
            }
            at = sc.parent;
        }
        None
    }

    /// A longer path that ordinary lookup cannot finish (a missing
    /// member, `super` out of place, or a value where a container is
    /// needed). Headed by a relative primitive name, it is the primitive
    /// with associated segments left, as in rustc's `resolve_qpath`;
    /// privacy and ambiguity stay errors.
    fn missing(&self, plain_first: bool, first: NameId) -> Result<Target, Failure> {
        match self.k.primitive(first) {
            Some(primitive) if plain_first => Ok(Target::Associated(primitive)),
            _ => Err(Failure::Unresolved),
        }
    }

    fn resolve_path(
        &mut self,
        ctx: Ctx,
        segments: &[(Span, NodeId)],
        absolute: bool,
        ns: Ns,
    ) -> Result<Target, Failure> {
        self.missed = None;
        // The first segment's text, in a buffer the paths share.
        let mut first_text = std::mem::take(&mut self.first_text);
        first_text.clear();
        first_text.push_str(self.text(ctx.file, segments[0].0));
        let target = self.resolve_path_from(ctx, segments, (absolute, ns), &mut first_text);
        self.first_text = first_text;
        target
    }

    /// [`Resolver::resolve_path`] with the first segment's text.
    fn resolve_path_from(
        &mut self,
        ctx: Ctx,
        segments: &[(Span, NodeId)],
        (absolute, ns): (bool, Ns),
        first_text: &mut String,
    ) -> Result<Target, Failure> {
        let (first_span, _) = segments[0];
        // A relative primitive with associated segments is the first.
        self.associated_at = 0;
        // A transcribed `$crate` of this crate's macro is `crate`; an
        // imported macro's is its crate's root.
        let mut dollar = None;
        let mut graph_dollar = None;
        if first_text == "$crate" {
            dollar = self
                .pa8
                .and_then(|state| state.dollar_crate(ctx.file, first_span.lo));
            // A whole-graph crate's macro names its own crate.
            if !self.k.guests.is_empty() {
                graph_dollar = self
                    .pa8
                    .map(|state| state.dollar_module(self.k, ctx.file, first_span.lo));
            }
            first_text.clear();
            first_text.push_str("crate");
        }
        let first_text = first_text.as_str();
        let first = self.k.names.intern_ident(first_text);
        // An ADT's `Self` is complete only after its parameters, so their
        // defaults cannot name it (rustc E0735); a trait's can.
        if first == self.self_name
            && !absolute
            && self
                .forward
                .is_some_and(|f| self.k.scopes[f.scope as usize].kind == ScopeKind::Adt)
        {
            return Err(Failure::SelfInDefault);
        }
        if segments.len() == 1 && !absolute {
            if ns == Ns::Value && first == self.self_name {
                // The innermost impl's or trait's `Self`; trait
                // selection's typer rejects a trait's (rustc E0423) and
                // an outer generic impl's from a nested item (rustc
                // E0401).
                return match self.k.self_ctor_lookup(ctx.scope, first) {
                    Some((_, true)) => Err(Failure::SelfCapture),
                    Some((def, false)) => Ok(Target::SelfCtor(def)),
                    None => Err(Failure::Unresolved),
                };
            }
            if self.pa8.is_some() && ns == Ns::Value {
                let hygiene = self.context_at(ctx.file, first_span.lo);
                if let Some((def, scope)) = self.local_lookup(ctx.scope, ns, first, hygiene) {
                    if self.const_floor != NONE && scope <= self.const_floor {
                        return Err(Failure::NonConstant);
                    }
                    return Ok(Target::Def(def));
                }
            }
            let Some(binding) = self.head_lookup(ctx, first_span.lo, ns, first) else {
                return match self.pending(ctx.scope) {
                    Some(scope) => Ok(Target::Pending(scope)),
                    None => Err(Failure::Unresolved),
                };
            };
            if binding.ambiguous {
                return Err(Failure::Ambiguous(ns, first));
            }
            if matches!(
                self.k.defs[binding.def as usize].kind,
                DefKind::Local | DefKind::Parameter
            ) && self.outside_const(&binding)
            {
                return Err(Failure::NonConstant);
            }
            if ns == Ns::Type
                && self.k.defs[binding.def as usize].kind == DefKind::Module
                && let Some(primitive) = self.k.primitive(first)
            {
                return Ok(Target::Def(primitive));
            }
            return Ok(Target::Def(binding.def));
        }
        // The first segment of a longer path.
        let mut plain_first = false;
        let start = match dollar {
            Some(c) => PathStart::External(Some(synthetic(
                self.k.imported.roots[c as usize],
                first,
                Ns::Type,
            ))),
            // A language-item path head only `format_args!` spells
            // (`$format_argument`): no module or privacy applies.
            None if first_text.starts_with('$') => match self.k.lang_struct(&first_text[1..]) {
                Some(def) => PathStart::External(Some(synthetic(def, first, Ns::Type))),
                None => return Err(Failure::Unresolved),
            },
            None if let Some(module) = graph_dollar => PathStart::Module(module),
            // An edition-2015 `::name` starts at the crate root.
            None if absolute && self.legacy_at(ctx.file, first_span.lo) => {
                let seg_ns = if segments.len() == 1 { ns } else { Ns::Type };
                match self.root_member(ctx, seg_ns, first) {
                    Some(binding) if binding.ambiguous => {
                        return Err(Failure::Ambiguous(seg_ns, first));
                    }
                    found => PathStart::External(Some(found.ok_or(Failure::Unresolved)?)),
                }
            }
            // A def-site `crate`, `self` or `super` starts at the macro's
            // definition site.
            None if !absolute
                && matches!(first_text, "crate" | "self" | "super")
                && let Some(site) = self.def_site_at(ctx.file, first_span.lo) =>
            {
                self.k.def_site_start(ctx.module, site, first_text, first)
            }
            None => self.k.path_start(ctx.scope, first_text, absolute),
        };
        let mut current = match start {
            PathStart::Module(module) => synthetic(self.k.module_def(module), first, Ns::Type),
            PathStart::SuperEscapes => return Err(Failure::SuperEscapes),
            PathStart::External(Some(binding)) => binding,
            PathStart::External(None) => return Err(Failure::External),
            PathStart::Name => {
                plain_first = true;
                match self.head_lookup(ctx, first_span.lo, Ns::Type, first) {
                    Some(binding) if binding.ambiguous => {
                        return Err(Failure::Ambiguous(Ns::Type, first));
                    }
                    Some(binding) => binding,
                    None => {
                        return match self.pending(ctx.scope) {
                            Some(scope) => Ok(Target::Pending(scope)),
                            None => Err(Failure::Unresolved),
                        };
                    }
                }
            }
        };
        // `super` continues only a leading run of `self` and `super`.
        let mut allow_super = !absolute && matches!(first_text, "self" | "super");
        for (i, &(span, _)) in segments.iter().enumerate().skip(1) {
            let last = i + 1 == segments.len();
            let text = self.text(ctx.file, span).to_owned();
            let name = self.k.names.intern_ident(&text);
            let kind = if current.def == NONE {
                DefKind::Module
            } else {
                self.k.defs[current.def as usize].kind
            };
            // A path through `Clone` publishes its member at once
            // (`Clone::clone`, the reference's names view).
            if self.k.library.is_clone_trait(current.def) {
                self.k.ensure_clone_members();
            }
            match kind {
                DefKind::Module | DefKind::ExternCrate | DefKind::Enum | DefKind::Trait => {}
                // A comparison trait's member is its definition, as a
                // user trait's (the reference's `Ord::cmp`).
                DefKind::BuiltinTrait if self.k.has_trait_members(current.def) => {}
                // `ManuallyDrop::new` is its constructor (the reference's
                // names view refers to it).
                DefKind::Struct if last && current.def == self.k.library.manually_drop => {}
                // So are `AtomicU32::new` and its methods.
                DefKind::Struct if last && current.def == self.k.library.atomic_u32 => {}
                DefKind::Struct
                | DefKind::Alias
                | DefKind::Generic
                | DefKind::Primitive
                | DefKind::SelfType
                | DefKind::ForeignType
                | DefKind::BuiltinTrait => {
                    self.associated_at = i - 1;
                    return Ok(Target::Associated(current.def));
                }
                _ => return self.missing(plain_first, first),
            }
            if text == "super" {
                if !allow_super {
                    return self.missing(plain_first, first);
                }
                let module = if current.def == NONE {
                    0
                } else {
                    let members = self.k.defs[current.def as usize].members;
                    self.k.scopes[members as usize].module
                };
                match self.k.modules[module as usize].parent {
                    NONE => return Err(Failure::SuperEscapes),
                    parent => {
                        current = synthetic(self.k.module_def(parent), name, Ns::Type);
                        continue;
                    }
                }
            }
            allow_super = false;
            let Some(scope) = self.k.members_of(current.def) else {
                return self.missing(plain_first, first);
            };
            let seg_ns = if last { ns } else { Ns::Type };
            // A def-site name sees what its own expansion named at its
            // definition site first.
            let context = self.def_site_at(ctx.file, span.lo).map_or(NONE, |s| s.1);
            let own = self.k.def_site_binding(scope, seg_ns, name, context);
            let found = (own.or_else(|| self.k.member(scope, seg_ns, name)))
                .filter(|b| !self.k.hides_member(b.def, context));
            match found {
                Some(binding) => {
                    if !self.k.accessible(binding.access, ctx.module) {
                        return Err(Failure::Private(seg_ns, name));
                    }
                    if binding.ambiguous {
                        return Err(Failure::Ambiguous(seg_ns, name));
                    }
                    current = binding;
                }
                // As in rustc, an enum or trait base keeps a missing
                // member as an associated item (an inherent impl's, or an
                // error later).
                None if matches!(
                    kind,
                    DefKind::Enum | DefKind::Trait | DefKind::BuiltinTrait | DefKind::Struct
                ) =>
                {
                    self.associated_at = i - 1;
                    return Ok(Target::Associated(current.def));
                }
                None => {
                    self.missed = Some((current.def, seg_ns, name));
                    return self.missing(plain_first, first);
                }
            }
        }
        Ok(Target::Def(current.def))
    }
}
