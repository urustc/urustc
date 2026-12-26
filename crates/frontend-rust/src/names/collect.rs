//! Declaration collection: one depth-first traversal of every module
//! instance in configured source order.
//!
//! It creates every scope (modules, items, blocks, closures, arms,
//! conditions, labels, loop patterns, bounds and binders) in traversal
//! order and records which syntax node opens each one, and it creates
//! the item, variant, constructor, generic and `Self` definitions with
//! their bindings, so every forward-visible item exists before any body
//! is resolved. Use trees are flattened into import records. Patterns,
//! parameters and labels are left to body resolution, which knows the
//! constants and constructors they may name.
//!
//! The traversal runs on an explicit task stack: each task does its own
//! node's work and pushes its children in reverse, which reproduces the
//! recursive pre-order without consuming the call stack for module, file
//! or expression depth.

use super::imports::{Import, ImportKind};
use super::intern::NameId;
use super::load::{self, Body, Loaded};
use super::walk::{self, chain_head, node_id};
use super::{
    Crate, DEF_OPEN, DEF_THREAD_LOCAL, DEF_TUPLE, DEF_UNIT, DefKind, FxMap, Module, NONE,
    NameError, Ns, PRIMITIVES, PUBLIC, ScopeKind, node_key,
};
use crate::diagnostics::SourceError;
use crate::expand::imported::MacroUse;
use crate::expand::{InvPos, State, attrs};
use crate::syntax::generated::ItemContext;
use crate::syntax::{BlockFlavor, GenericKind, ItemKind, Kind, ListId, NodeId, Shape, Vis};

/// The attribute of a type or variant other crates may not take as complete.
const NON_EXHAUSTIVE: &str = "non_exhaustive";
const THREAD_LOCAL: &str = "thread_local";
/// A visibility on an impl, an extern block, a trait or trait-impl
/// member, an enum variant or a variant field (rustc's E0449, AST
/// validation).
const VIS_HERE: &str = "visibility qualifiers are not permitted here";
/// The reference's gates of a `default` item (`min_specialization` and
/// `specialization`).
const DEFAULT_GATE: &str =
    "default declaration requires its specialization feature or exact token allowance";
const EXTERN_TYPE_GATE: &str = "foreign type requires extern_types or exact token allowance";
const DEFAULT_VALUE: &str = "default associated value specialization semantics are not implemented";
const DEFAULT_IMPL: &str = "default impl specialization graph semantics are not implemented";
const DEFAULT_BODY: &str = "default function requires its actual defining body";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Assoc {
    None,
    /// Inside an inherent impl: items keep their own visibility.
    Impl,
    /// Inside a trait impl: items take the trait's visibility and write
    /// none.
    TraitImpl,
    /// Inside a trait: items take the trait's access.
    Trait(u32),
    /// Inside an `extern` block, whose node it holds.
    Extern(u32),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Ctx {
    pub(crate) file: u32,
    pub(crate) unit: u32,
    pub(crate) module: u32,
    pub(crate) scope: u32,
    pub(crate) assoc: Assoc,
    /// The innermost link of the expansion state's lint chain
    /// ([`crate::expand::State::lint_link`]), or [`NONE`].
    pub(crate) lint: u32,
}

/// One step of the traversal.
#[derive(Clone, Copy)]
enum Task {
    /// An entry of an item list: an item, statement or macro.
    Item(Ctx, NodeId),
    Expr(Ctx, NodeId),
    /// A generic parameter: its definition, then its bounds and default.
    Generic(Ctx, NodeId),
    /// A `for<'a>` binder lifetime.
    Binder(Ctx, NodeId),
    Variant(Ctx, NodeId),
    Arm(Ctx, NodeId),
    /// A `for` loop's pattern scope, opened after its iterator, and body.
    ForBody(Ctx, NodeId, NodeId),
    ModuleBody(Ctx, Body),
    /// The end of a block or module during expansion: restore the
    /// textual macro scope.
    Leave(u32),
    /// A macro invocation in item or statement position.
    Invocation(Ctx, NodeId, InvPos),
}

pub struct Collector {
    pub krate: Crate,
    plans: Vec<load::ModPlan>,
    plan_of: FxMap<u64, u32>,
    children: FxMap<(u32, NameId), u32>,
    self_name: NameId,
    segs: Vec<u32>,
    /// The root's `extern crate core as c;` (or `std`) aliases and their
    /// crates, so a `use c::ptr::..` loads the library as a `core` path
    /// does (`unaligned-memory/identity`).
    library_aliases: Vec<String>,
    tasks: Vec<Task>,
    scratch: Vec<NodeId>,
    /// The expansion session's state when collecting for expansion.
    pub(crate) pa8: Option<Box<State>>,
    /// The current textual macro scope.
    pub(crate) textual: u32,
    /// The loader state generated modules resume from.
    pub(crate) resume: load::LoadResume,
    /// The type and const parameters declared so far, by scope and name.
    parameters: FxMap<u64, Ns>,
    /// The first declaration error of a crate being expanded, reported
    /// once its macros are.
    pub(crate) withheld: Option<NameError>,
}

pub fn collect(loaded: Loaded) -> Result<Crate, NameError> {
    let Loaded {
        names,
        files,
        plans,
        plan_of,
        children,
        no_std,
        no_core,
        edition,
        ..
    } = loaded;
    let krate = Crate {
        names,
        files,
        modules: Vec::with_capacity(plans.len()),
        scopes: Vec::new(),
        defs: Vec::new(),
        bindings: Vec::new(),
        binding_index: super::index::BindingIndex::default(),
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
        no_std,
        no_core,
        edition,
        source_layout: false,
        source_library: false,
        hosted: false,
        legacy_args: FxMap::default(),
        legacy_operands: FxMap::default(),
        primitives: [NONE; 19],
        root_def: NONE,
        imports: Vec::new(),
        import_segs: Vec::new(),
        macro_imports: FxMap::default(),
        builtin_macros: 0,
        test_macro: NONE,
        field_access: FxMap::default(),
        associated_rest: FxMap::default(),
        anon_scopes: FxMap::default(),
        member_names: FxMap::default(),
        const_names: FxMap::default(),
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
        foreign: FxMap::default(),
        extern_blocks: Vec::new(),
    };
    let mut c = Collector {
        krate,
        plans,
        plan_of,
        children,
        self_name: NameId(0),
        segs: Vec::new(),
        library_aliases: Vec::new(),
        tasks: Vec::new(),
        scratch: Vec::new(),
        pa8: None,
        textual: 0,
        resume: load::LoadResume::default(),
        parameters: FxMap::default(),
        withheld: None,
    };
    let root = c.plans[0];
    c.krate.modules.push(Module {
        name: root.name,
        file: 0,
        unit: 0,
        scope: 0,
        parent: NONE,
        body: Body::FileRoot,
        def: NONE,
        no_implicit_prelude: root.no_implicit_prelude,
        krate: 0,
    });
    c.krate.new_scope(0, NONE, ScopeKind::Module, true);
    for (i, name) in PRIMITIVES.iter().enumerate() {
        let name = c.krate.names.intern(name);
        c.krate.primitives[i] =
            c.krate
                .new_def(Ns::Type, DefKind::Primitive, name, 0, PUBLIC, None, NONE);
    }
    let ctx = Ctx {
        file: 0,
        unit: 0,
        module: 0,
        scope: 0,
        assoc: Assoc::None,
        lint: NONE,
    };
    c.run(Task::ModuleBody(ctx, Body::FileRoot))?;
    Ok(c.krate)
}

/// A collector for crate expansion: the crate module is definition 0,
/// the builtin macros follow, and primitives come after expansion.
pub(crate) fn expansion_collector(
    loaded: Loaded,
    state: Box<State>,
    builtins: &[NameId],
) -> Collector {
    let Loaded {
        names,
        files,
        plans,
        plan_of,
        children,
        no_std,
        no_core,
        edition,
        resume,
        ..
    } = loaded;
    let krate = Crate {
        names,
        files,
        modules: Vec::with_capacity(plans.len()),
        scopes: Vec::new(),
        defs: Vec::new(),
        bindings: Vec::new(),
        binding_index: super::index::BindingIndex::default(),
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
        no_std,
        no_core,
        edition,
        source_layout: false,
        source_library: false,
        hosted: false,
        legacy_args: FxMap::default(),
        legacy_operands: FxMap::default(),
        primitives: [NONE; 19],
        root_def: NONE,
        imports: Vec::new(),
        import_segs: Vec::new(),
        macro_imports: FxMap::default(),
        builtin_macros: 0,
        test_macro: NONE,
        field_access: FxMap::default(),
        associated_rest: FxMap::default(),
        anon_scopes: FxMap::default(),
        member_names: FxMap::default(),
        const_names: FxMap::default(),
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
        foreign: FxMap::default(),
        extern_blocks: Vec::new(),
    };
    let mut c = Collector {
        krate,
        plans,
        plan_of,
        children,
        self_name: NameId(0),
        segs: Vec::new(),
        library_aliases: Vec::new(),
        tasks: Vec::new(),
        scratch: Vec::new(),
        pa8: Some(state),
        textual: 0,
        resume,
        parameters: FxMap::default(),
        withheld: None,
    };
    let root = c.plans[0];
    c.krate.new_scope(0, NONE, ScopeKind::Module, true);
    let def = c
        .krate
        .new_def(Ns::Type, DefKind::Module, NameId(0), 0, PUBLIC, None, 0);
    c.krate.root_def = def;
    c.krate.modules.push(Module {
        name: root.name,
        file: 0,
        unit: 0,
        scope: 0,
        parent: NONE,
        body: Body::FileRoot,
        def,
        no_implicit_prelude: root.no_implicit_prelude,
        krate: 0,
    });
    for &name in builtins {
        c.krate.new_def(
            Ns::Macro,
            DefKind::BuiltinMacro,
            name,
            0,
            PUBLIC,
            None,
            NONE,
        );
    }
    c.krate.builtin_macros = builtins.len() as u32;
    c
}

impl Collector {
    /// Collects the crate root's items.
    pub(crate) fn collect_root(&mut self) -> Result<(), NameError> {
        let ctx = Ctx {
            file: 0,
            unit: 0,
            module: 0,
            scope: 0,
            assoc: Assoc::None,
            lint: NONE,
        };
        self.textual = 0;
        self.run(Task::ModuleBody(ctx, Body::FileRoot))
    }

    /// Plans and loads a whole-graph guest's root and module tree;
    /// returns its root plan.
    pub(crate) fn load_guest(
        &mut self,
        provider: &mut dyn super::SourceProvider,
        config: &crate::configuration::Config,
        root: super::RootSource,
    ) -> Result<u32, NameError> {
        let parts = load::LoadParts {
            names: &mut self.krate.names,
            files: &mut self.krate.files,
            plans: &mut self.plans,
            plan_of: &mut self.plan_of,
            children: &mut self.children,
            resume: &mut self.resume,
        };
        load::load_guest(parts, provider, config, root)
    }

    /// Collects the root module of whole-graph guest `krate` (`1 + i`)
    /// planned as `plan`, starting textual scope `textual`.
    pub(crate) fn collect_guest_root(
        &mut self,
        plan: u32,
        krate: u32,
        textual: u32,
    ) -> Result<(), NameError> {
        let p = self.plans[plan as usize];
        let module = self.krate.modules.len() as u32;
        if module != plan {
            return Err(NameError::new(
                p.file,
                0,
                "guest crate modules out of plan order",
            ));
        }
        let name = self.krate.guests[krate as usize - 1].name;
        self.plans[plan as usize].name = name;
        let scope = self.krate.new_scope(module, NONE, ScopeKind::Module, true);
        let def = self
            .krate
            .new_def(Ns::Type, DefKind::Module, name, scope, PUBLIC, None, scope);
        self.krate.modules.push(Module {
            name,
            file: p.file,
            unit: p.unit,
            scope,
            parent: NONE,
            body: Body::FileRoot,
            def,
            no_implicit_prelude: p.no_implicit_prelude,
            krate,
        });
        let guest = &mut self.krate.guests[krate as usize - 1];
        guest.module = module;
        guest.def = def;
        let (k, state) = self.state();
        state.reach_file(k, p.file);
        let ctx = Ctx {
            file: p.file,
            unit: p.unit,
            module,
            scope,
            assoc: Assoc::None,
            lint: NONE,
        };
        self.textual = textual;
        self.run(Task::ModuleBody(ctx, Body::FileRoot))
    }

    /// Collects an installed expansion at `node` in `ctx`, continuing the
    /// textual scope `textual`; returns the textual scope after it.
    pub(crate) fn collect_fragment(
        &mut self,
        ctx: Ctx,
        node: NodeId,
        textual: u32,
    ) -> Result<u32, NameError> {
        self.textual = textual;
        self.run(Task::Item(ctx, node))?;
        Ok(self.textual)
    }

    /// Plans and loads the modules generated syntax under `root`
    /// declares.
    pub(crate) fn load_generated(
        &mut self,
        provider: &mut dyn super::SourceProvider,
        config: &crate::configuration::Config,
        at: load::GeneratedAt,
        root: NodeId,
        ext: crate::configuration::Ext<'_>,
    ) -> Result<(), NameError> {
        let parts = load::LoadParts {
            names: &mut self.krate.names,
            files: &mut self.krate.files,
            plans: &mut self.plans,
            plan_of: &mut self.plan_of,
            children: &mut self.children,
            resume: &mut self.resume,
        };
        load::load_generated(parts, provider, config, at, root, ext)
    }

    /// Where module `module`'s `mod name;` children are found.
    pub(crate) fn module_dir(&self, module: u32) -> load::ModDir {
        self.resume
            .dirs
            .get(module as usize)
            .cloned()
            .unwrap_or_default()
    }

    /// Creates the primitive types after expansion, then binds an
    /// imported crate's re-exports of them.
    pub(crate) fn finish_primitives(&mut self) {
        for (i, name) in PRIMITIVES.iter().enumerate() {
            let name = self.krate.names.intern(name);
            self.krate.primitives[i] =
                self.krate
                    .new_def(Ns::Type, DefKind::Primitive, name, 0, PUBLIC, None, NONE);
        }
        crate::metadata::import::bind_primitives(&mut self.krate);
    }

    fn state(&mut self) -> (&mut Crate, &mut State) {
        let state = self.pa8.as_deref_mut().expect("collecting for expansion");
        (&mut self.krate, state)
    }

    /// Reports an invocation to the expansion session.
    fn invocation(&mut self, ctx: Ctx, node: NodeId, pos: InvPos) {
        let textual = self.textual;
        let (k, state) = self.state();
        self.textual = state.invocation(k, ctx, node, pos, textual);
    }

    fn ast(&self, file: u32) -> &crate::syntax::Ast {
        &self.krate.files[file as usize].ast
    }

    /// Whether `node` is a statement macro call: a macro call in statement
    /// position that did not arrive through an `expr` fragment.
    fn stmt_macro(&self, file: u32, node: NodeId) -> bool {
        let ast = self.ast(file);
        matches!(ast.node(node).kind, Kind::Macro { .. })
            && ast.macro_pos(node) != Some(crate::syntax::MacroPos::Expr)
    }

    fn text(&self, file: u32, span: crate::lexer::Span) -> &str {
        &self.krate.files[file as usize].text[span.lo as usize..span.hi as usize]
    }

    /// Whether position `offset` of unit `file` has edition 2015
    /// ([`crate::expand::editions`]).
    pub(crate) fn legacy_at(&self, file: u32, offset: u32) -> bool {
        let edition = match &self.pa8 {
            Some(state) => state.edition_at(&self.krate, file, offset),
            None => self.krate.edition_of(file),
        };
        edition == crate::edition::Edition::E2015
    }

    fn active(&self, file: u32, node: NodeId) -> Option<NodeId> {
        let source = &self.krate.files[file as usize];
        walk::active(&source.ast, &source.configured, node)
    }

    fn list(&self, file: u32, list: ListId) -> Vec<NodeId> {
        self.ast(file)
            .list(list)
            .iter()
            .map(|&raw| node_id(raw))
            .collect()
    }

    fn intern_span(&mut self, file: u32, span: crate::lexer::Span) -> NameId {
        let source = &self.krate.files[file as usize];
        let text = &source.text[span.lo as usize..span.hi as usize];
        self.krate.names.intern_ident(text)
    }

    fn open(&mut self, ctx: Ctx, node: NodeId, kind: ScopeKind, barrier: bool) -> u32 {
        let scope = self.krate.new_scope(ctx.module, ctx.scope, kind, barrier);
        self.krate
            .scope_of
            .insert(node_key(ctx.unit, node.index()), scope);
        scope
    }

    /// Defines the stable identity of a generated body: an anonymous
    /// value of its module that no path names.
    fn generated_body(&mut self, ctx: Ctx, scope: u32, node: NodeId, kind: DefKind) {
        let name = self.krate.names.intern("_");
        let source = Some((ctx.file, node.index()));
        let def = (self.krate).new_def(Ns::Value, kind, name, scope, ctx.module, source, NONE);
        self.krate
            .generated
            .entry(node_key(ctx.file, node.index()))
            .or_insert(def);
    }

    /// Whether attributed closure `outer` is marked `#[coroutine]`
    /// directly or through a `cfg_attr`.
    fn marks_coroutine(&self, ctx: Ctx, outer: NodeId) -> Result<bool, NameError> {
        let Some(state) = self.pa8.as_deref() else {
            return Ok(false);
        };
        let source = &self.krate.files[ctx.file as usize];
        let (ast, text) = (&source.ast, source.text.as_str());
        if !crate::expand::attrs::mentions(ast, text, outer, "coroutine") {
            return Ok(false);
        }
        let attrs = state
            .effective_attrs(ast, text, ctx.file, outer)
            .map_err(|error| NameError::new(ctx.file, error.offset, error.message))?;
        Ok(attrs.iter().any(|effect| {
            matches!(&effect.attr.kind, crate::attr::AttrKind::Normal(item)
                if item.path.is_word(ast.attr_forest(), text, "coroutine"))
        }))
    }

    fn run(&mut self, first: Task) -> Result<(), NameError> {
        self.tasks.push(first);
        while let Some(task) = self.tasks.pop() {
            match task {
                Task::Item(ctx, node) => self.item(ctx, node)?,
                Task::Expr(ctx, node) => self.expr(ctx, node)?,
                Task::Generic(ctx, node) => self.generic(ctx, node)?,
                Task::Binder(ctx, node) => self.binder(ctx, node)?,
                Task::Variant(ctx, node) => self.variant(ctx, node)?,
                Task::Arm(ctx, node) => self.arm(ctx, node)?,
                Task::ForBody(ctx, node, body) => {
                    let scope = self.open(ctx, node, ScopeKind::Rib, false);
                    self.tasks.push(Task::Expr(Ctx { scope, ..ctx }, body));
                }
                Task::ModuleBody(ctx, body) => self.module_body(ctx, body)?,
                Task::Leave(textual) => self.textual = textual,
                Task::Invocation(ctx, node, pos) => self.invocation(ctx, node, pos),
            }
        }
        Ok(())
    }

    /// Starts pushing a node's children in source order.
    fn mark(&self) -> usize {
        self.tasks.len()
    }

    /// Finishes pushing children, so the first child runs first.
    fn done(&mut self, mark: usize) {
        self.tasks[mark..].reverse();
    }

    fn push(&mut self, task: Task) {
        self.tasks.push(task);
    }

    fn push_opt(&mut self, ctx: Ctx, node: Option<NodeId>) {
        if let Some(node) = node {
            self.tasks.push(Task::Expr(ctx, node));
        }
    }

    /// Pushes one task per list entry, in source order.
    fn push_list(&mut self, ctx: Ctx, list: ListId, task: fn(Ctx, NodeId) -> Task) {
        let ast = &self.krate.files[ctx.file as usize].ast;
        self.tasks
            .extend(ast.list(list).iter().map(|&raw| task(ctx, node_id(raw))));
    }

    fn module_body(&mut self, ctx: Ctx, body: Body) -> Result<(), NameError> {
        let mut ctx = ctx;
        let list = match body {
            Body::FileRoot => {
                let Some(root) = load::root_items(&self.krate.files[ctx.file as usize]) else {
                    return Ok(());
                };
                // A file's inner attributes set its items' lint levels.
                let outer = self.ast(ctx.file).root();
                if outer != root {
                    ctx = self.attributed(ctx, outer)?;
                }
                match self.ast(ctx.file).node(root).kind {
                    Kind::Crate(list) => list,
                    _ => return Ok(()),
                }
            }
            Body::Inline(node) => {
                let Kind::Item(id) = self.ast(ctx.file).node(node_id(node)).kind else {
                    unreachable!("an inline module item");
                };
                match self.ast(ctx.file).item(id).kind {
                    ItemKind::Module { items: Some(list) } => list,
                    _ => return Ok(()),
                }
            }
        };
        let mark = self.mark();
        self.push_list(ctx, list, Task::Item);
        self.done(mark);
        Ok(())
    }

    /// Whether `use` item `outer` of a `no_core` crate root is its
    /// `#[prelude_import]` (expansion only).
    fn prelude_import(&self, ctx: Ctx, outer: NodeId) -> Result<bool, NameError> {
        let Some(state) = self.pa8.as_deref() else {
            return Ok(false);
        };
        if !self.krate.no_core || !self.krate.is_root_scope(ctx.module, ctx.scope) {
            return Ok(false);
        }
        let source = &self.krate.files[ctx.file as usize];
        let attrs = state
            .effective_attrs(&source.ast, &source.text, ctx.file, outer)
            .map_err(|error| NameError::new(ctx.file, error.offset, error.message))?;
        Ok(walk::has_word_attr(
            &source.ast,
            &source.text,
            &attrs,
            "prelude_import",
        ))
    }

    /// Records the `use` item `node` (under attributed node `outer`) at
    /// `lo` that added imports from `start` if it is the
    /// `#[prelude_import]`: exactly one glob, once per crate.
    fn set_prelude_import(
        &mut self,
        ctx: Ctx,
        (outer, node): (NodeId, NodeId),
        start: usize,
        lo: u32,
    ) -> Result<(), NameError> {
        if outer == node || !self.prelude_import(ctx, outer)? {
            return Ok(());
        }
        let glob = start + 1 == self.krate.imports.len()
            && self.krate.imports[start].kind == ImportKind::Glob;
        if !glob || self.krate.prelude_import_of(ctx.module) != NONE {
            return Err(NameError::new(
                ctx.file,
                lo,
                "`#[prelude_import]` names one glob import of the crate root",
            ));
        }
        match self.krate.modules[ctx.module as usize].krate {
            0 => self.krate.prelude_import = start as u32,
            g => self.krate.guests[g as usize - 1].prelude_import = start as u32,
        }
        Ok(())
    }

    /// Records struct, enum, variant or trait `def` under attributed node
    /// `outer` if it is a `no_core` crate's language item (expansion only):
    /// the language-item path heads `format_args!` spells name a struct,
    /// the `?` operator's protocol the `Continue` and `Break` variants, a
    /// coroutine's `CoroutineState`, a derive the `trivial_clone` trait.
    fn record_lang_struct(
        &mut self,
        ctx: Ctx,
        attributed: bool,
        outer: NodeId,
        def: u32,
    ) -> Result<(), NameError> {
        let Some(state) = self.pa8.as_deref().filter(|_| attributed) else {
            return Ok(());
        };
        let source = &self.krate.files[ctx.file as usize];
        if !self.krate.no_core
            || !crate::sysroot::roles::mentions_lang(&source.ast, &source.text, outer)
        {
            return Ok(());
        }
        let attrs = state
            .effective_attrs(&source.ast, &source.text, ctx.file, outer)
            .map_err(|error| NameError::new(ctx.file, error.offset, error.message))?;
        if let Some(name) = crate::sysroot::roles::lang_value(&source.ast, &source.text, &attrs) {
            self.krate.lang_structs.push((name, def));
        }
        Ok(())
    }

    /// Marks nominal type or variant `def` as `#[non_exhaustive]` when
    /// attributed node `outer` says so, and gives its constructor's widest
    /// access: other crates cannot name the constructor of a marked one.
    fn record_open(
        &mut self,
        ctx: Ctx,
        attributed: bool,
        outer: NodeId,
        def: u32,
    ) -> Result<u32, NameError> {
        let Some(state) = self.pa8.as_deref().filter(|_| attributed) else {
            return Ok(PUBLIC);
        };
        let source = &self.krate.files[ctx.file as usize];
        let (ast, text) = (&source.ast, source.text.as_str());
        if !crate::expand::attrs::mentions(ast, text, outer, NON_EXHAUSTIVE) {
            return Ok(PUBLIC);
        }
        let attrs = state
            .effective_attrs(ast, text, ctx.file, outer)
            .map_err(|error| NameError::new(ctx.file, error.offset, error.message))?;
        if !walk::has_word_attr(ast, text, &attrs, NON_EXHAUSTIVE) {
            return Ok(PUBLIC);
        }
        self.krate.defs[def as usize].flags |= DEF_OPEN;
        Ok(self.krate.crate_root(ctx.module))
    }

    /// Marks static `def` as `#[thread_local]` when attributed node `outer`
    /// says so.
    fn record_thread_local(&mut self, ctx: Ctx, outer: NodeId, def: u32) -> Result<(), NameError> {
        let Some(state) = self.pa8.as_deref() else {
            return Ok(());
        };
        let source = &self.krate.files[ctx.file as usize];
        let (ast, text) = (&source.ast, source.text.as_str());
        if !crate::expand::attrs::mentions(ast, text, outer, THREAD_LOCAL) {
            return Ok(());
        }
        let attrs = state
            .effective_attrs(ast, text, ctx.file, outer)
            .map_err(|error| NameError::new(ctx.file, error.offset, error.message))?;
        if walk::has_word_attr(ast, text, &attrs, THREAD_LOCAL) {
            self.krate.defs[def as usize].flags |= DEF_THREAD_LOCAL;
        }
        Ok(())
    }

    /// `ctx` under attributed node `outer` once its `#[deprecated]` and
    /// lint attributes are checked (expansion only): the reference parses
    /// a node's attributes as collection reaches it, and the first error
    /// by attribute is reported.
    fn attributed(&mut self, ctx: Ctx, outer: NodeId) -> Result<Ctx, NameError> {
        if let Some(state) = self.pa8.as_deref() {
            use crate::lints::lintattrs;
            use crate::sysroot::deprecation;
            let source = &self.krate.files[ctx.file as usize];
            let (ast, text) = (&source.ast, source.text.as_str());
            let deprecated = deprecation::mentions(ast, text, outer);
            let lints = lintattrs::mentions(ast, text, outer);
            if deprecated || lints {
                let attrs = state
                    .effective_attrs(ast, text, ctx.file, outer)
                    .map_err(|error| NameError::new(ctx.file, error.offset, error.message))?;
                let mut first = None;
                if deprecated
                    && let Err((offset, message)) =
                        deprecation::validate(state, (ast, text), ctx.file, &attrs)
                {
                    let error = NameError::new(ctx.file, offset, message);
                    first = Some(match message == deprecation::SUGGESTION {
                        true => error.at_unit(),
                        false => error,
                    });
                }
                if lints
                    && let Some((offset, message)) =
                        lintattrs::collection_error(state, (ast, text), ctx.file, &attrs)
                    && first.as_ref().is_none_or(|error| offset < error.offset)
                {
                    first = Some(NameError::new(ctx.file, offset, message));
                }
                if let Some(error) = first {
                    return Err(error);
                }
            }
        }
        Ok(self.lint_link(ctx, outer))
    }

    /// `ctx` under attributed node `outer`, whose lint attributes apply to
    /// the syntax it owns (expansion only).
    fn lint_link(&mut self, ctx: Ctx, outer: NodeId) -> Ctx {
        match self.pa8.as_deref_mut() {
            Some(state) => Ctx {
                lint: state.lint_link(ctx.lint, ctx.file, outer),
                ..ctx
            },
            None => ctx,
        }
    }

    /// Fails with a declaration's `error`, or keeps the first one while
    /// expansion collects: an error of any macro precedes it.
    fn withhold(&mut self, error: NameError) -> Result<(), NameError> {
        if self.pa8.is_none() {
            return Err(error);
        }
        self.withheld.get_or_insert(error);
        Ok(())
    }

    /// The access a visibility grants in `module`.
    fn access(&mut self, file: u32, module: u32, vis: Vis) -> Result<u32, NameError> {
        match vis.get() {
            None => Ok(module),
            Some(None) => Ok(PUBLIC),
            Some(Some(path)) => match self.restricted(file, module, path) {
                Ok(access) => Ok(access),
                Err(error) => self.withhold(error).map(|()| module),
            },
        }
    }

    /// Resolves the visibility of every configured field of a struct or
    /// union, recording each restricted one ([`Crate::field_access`]);
    /// returns the narrowest (a tuple constructor's bound).
    fn field_accesses(&mut self, ctx: Ctx, fields: ListId) -> Result<u32, NameError> {
        let mut narrowest = PUBLIC;
        for field in self.list(ctx.file, fields) {
            let Some(field) = self.active(ctx.file, field) else {
                continue;
            };
            if let Kind::FieldDef(fid) = self.ast(ctx.file).node(field).kind {
                let vis = self.ast(ctx.file).field(fid).vis;
                let access = self.access(ctx.file, ctx.module, vis)?;
                if let Some(Some(_)) = vis.get() {
                    self.krate
                        .field_access
                        .insert(node_key(ctx.file, field.index()), access);
                }
                narrowest = self.krate.narrower(narrowest, access);
            }
        }
        Ok(narrowest)
    }

    fn restricted(&mut self, file: u32, module: u32, path: NodeId) -> Result<u32, NameError> {
        let ast = self.ast(file);
        let start = ast.node(path).span.lo;
        let (absolute, segments): (bool, Vec<NodeId>) = match ast.node(path).kind {
            Kind::Path { absolute, segments } => (absolute, self.list(file, segments)),
            _ => (false, vec![path]),
        };
        // An edition-2015 `::a` names the crate root's `a`, and so does an
        // `a` that is no path word.
        let word = |text: &str| matches!(text, "crate" | "$crate" | "self" | "super");
        let rooted = (absolute || !word(self.text(file, self.ast(file).node(segments[0]).span)))
            && self.legacy_at(file, start);
        let mut target = match rooted {
            true => self.krate.crate_root(module),
            false => NONE,
        };
        // `super` continues only a leading run of `self` and `super`.
        let mut allow_super = !rooted;
        for (i, &segment) in segments.iter().enumerate() {
            let span = self.ast(file).node(segment).span;
            let text = self.text(file, span).to_owned();
            let in_run = allow_super && matches!(text.as_str(), "self" | "super");
            allow_super = in_run;
            target = match (i, text.as_str()) {
                (0, "crate" | "$crate") if !rooted => self.krate.crate_root(module),
                (0, "self") if !rooted => module,
                (_, "super") if in_run => {
                    let from = if i == 0 { module } else { target };
                    let parent = self.krate.modules[from as usize].parent;
                    if parent == NONE {
                        return Err(NameError::new(file, start, "super escapes crate root"));
                    }
                    parent
                }
                (0, _) if !rooted => {
                    return Err(NameError::new(
                        file,
                        start,
                        "visibility must name an ancestor module",
                    ));
                }
                _ => {
                    let name = self.krate.names.intern_ident(&text);
                    match self.children.get(&(target, name)) {
                        Some(&child) => child,
                        None => {
                            return Err(NameError::new(
                                file,
                                start,
                                "visibility must name an ancestor module",
                            ));
                        }
                    }
                }
            };
        }
        if !self.krate.is_within(module, target) {
            return Err(NameError::new(
                file,
                start,
                "visibility must name an ancestor module",
            ));
        }
        Ok(target)
    }

    /// Binds an item definition, rejecting a second direct definition of
    /// the name in the scope.
    fn bind_item(
        &mut self,
        ctx: Ctx,
        def: u32,
        member: bool,
        offset: u32,
    ) -> Result<(), NameError> {
        let d = self.krate.defs[def as usize];
        let scope = d.scope;
        if member && let Some(context) = self.def_site_name(d.file, d.node) {
            self.krate.def_site_members.insert(def, context);
        }
        if !member && let Some(context) = self.def_site_name(d.file, d.node) {
            let key = (super::binding_key(scope, d.ns, d.name), context);
            if self.krate.def_site_items.contains_key(&key) && d.ns != Ns::Macro {
                let name = self.krate.name(d.name);
                let message = format!("duplicate {} name `{name}`", d.ns.name());
                return self.withhold(NameError::new(ctx.file, offset, message));
            }
            let binding = super::Binding {
                scope,
                name: d.name,
                def,
                access: d.access,
                import: NONE,
                ns: d.ns,
                origin: super::Origin::Direct,
                ambiguous: false,
                member,
            };
            self.krate.bind_def_site(context, binding);
            if d.kind == DefKind::Module {
                self.krate.def_site_modules.insert(def, context);
            }
            return Ok(());
        }
        if let Some(existing) = self.krate.binding(scope, d.ns, d.name)
            && existing.origin == super::Origin::Direct
            && d.ns != Ns::Macro
        {
            let message = format!(
                "duplicate {} name `{}`",
                d.ns.name(),
                self.krate.name(d.name)
            );
            return self.withhold(NameError::new(ctx.file, offset, message));
        }
        self.krate.bind_direct(scope, def, member);
        Ok(())
    }

    /// The expansion context of the def-site span a procedural macro
    /// spelled the name of item or variant `node` of unit `file` with.
    /// rustc's def-site hygiene keeps such an item out of reach of every
    /// path the invocation's own code writes: the module binds it apart
    /// (`Crate::def_site_items`), for that expansion's def-site paths.
    fn def_site_name(&self, file: u32, node: u32) -> Option<u32> {
        let state = self.pa8.as_deref()?;
        if state.files.get(file as usize)?.def_site.is_empty() {
            return None;
        }
        let ast = self.ast(file);
        let name = match ast.node(NodeId::from_index(node)).kind {
            Kind::Item(id) => ast.item(id).name.get()?,
            Kind::Variant(id) => ast.variant(id).name,
            _ => return None,
        };
        state
            .procedural_def_site(file, name.lo)
            .map(|(_, context)| context)
    }

    /// Applies the first attribute-macro candidate of attributed list
    /// entry `outer` (see `expand::attrs`); returns whether the entry is
    /// removed. A directly written `#[test]` acts at once; any other
    /// candidate waits for resolution, and its free function takes its
    /// definition ID here but is never bound or walked.
    #[inline(never)]
    fn macro_attr(&mut self, ctx: Ctx, outer: NodeId, node: NodeId) -> Result<bool, NameError> {
        let ast = self.ast(ctx.file);
        let planned = matches!(ast.node(node).kind, Kind::Item(id)
                if matches!(ast.item(id).kind, ItemKind::Module { .. }))
            && self.plan_of.contains_key(&node_key(ctx.unit, node.index()));
        let textual = self.textual;
        let (k, state) = self.state();
        let source = &k.files[ctx.file as usize];
        let (ast, text) = (&source.ast, source.text.as_str());
        let source_error =
            |error: SourceError| NameError::new(ctx.file, error.offset, error.message);
        let demands = attrs::demands(ast, text, (state, ctx.file), outer).map_err(source_error)?;
        if let Some(attr) = demands.gated {
            state.gated_attr(ast, text, (ctx.module, ctx.file), &attr);
        }
        if demands.entry && state.config.session.is_some() {
            state.marked.push((ctx, outer));
        }
        let Some(attr) = demands.macro_attr else {
            if demands.values {
                state
                    .attribute_values(ast, text, ctx, (outer, textual))
                    .map_err(source_error)?;
            }
            return Ok(false);
        };
        attrs::inner_contract(ctx.file, &attr)?;
        let item = match ast.node(node).kind {
            Kind::Item(id) => Some(*ast.item(id)),
            _ => None,
        };
        // The loader plans no module under an attribute macro, so removing
        // a planned one would misnumber the modules after it. A course
        // crate's procedural derive is the candidate it cannot see, and a
        // derive needs a struct, enum or union.
        if planned {
            return Err(attrs::derive_target(ctx.file, &attr));
        }
        let owner = match item.map(|item| item.kind) {
            None => attrs::Owner::Syntax,
            _ if ctx.assoc != Assoc::None => attrs::Owner::Other,
            Some(ItemKind::Function(_)) => attrs::Owner::Function,
            Some(ItemKind::MacroInvocation(_)) => attrs::Owner::Invocation,
            _ => attrs::Owner::Other,
        };
        // Without a prelude (`no_core`) `test` resolves like any name.
        if !state.config.no_prelude && attrs::is_test(ast.attr_forest(), text, &attr) {
            attrs::test_contract(ctx.file, &attr, owner)?;
            state.direct_test = true;
            if let Some(at) = attrs::duplicate_test(ast, text, (state, ctx.file), outer) {
                let lint = crate::lints::Lint::DuplicateMacroAttributes;
                let site = (ctx.file, at);
                state.hold_lint(ctx.lint, lint, site, attrs::DUPLICATE_TEST.into());
            }
        } else {
            let (_, state) = self.state();
            let text_node = state.attribute(attrs::AttrWork {
                ctx,
                attr,
                owner,
                outer,
                textual,
                text_node: NONE,
                parent: NONE,
                depth: 0,
            });
            if text_node != NONE {
                self.textual = text_node;
            }
            if let Some(item) = item
                && owner == attrs::Owner::Function
            {
                let name = self.intern_span(ctx.file, item.name.get().expect("named"));
                let access = self.access(ctx.file, ctx.module, item.vis);
                let access = access.unwrap_or(ctx.module);
                let (ns, kind) = (Ns::Value, DefKind::Function);
                self.krate
                    .new_def(ns, kind, name, ctx.scope, access, None, NONE);
            }
        }
        if owner == attrs::Owner::Invocation {
            return Ok(false);
        }
        let source = &mut self.krate.files[ctx.file as usize];
        let start = source.ast.owner_start(outer).unwrap_or(outer.index());
        source.configured.remove_later(start..outer.index() + 1);
        Ok(true)
    }

    /// [`Collector::macro_attr`] for attributed syntax other than an item:
    /// a block, a `let`, an expression statement, whose attributes the
    /// parser attaches to its expression, a field, a parameter or an
    /// expression.
    #[inline(never)]
    fn stmt_macro_attr(
        &mut self,
        ctx: Ctx,
        original: NodeId,
        node: NodeId,
        kind: Kind,
    ) -> Result<bool, NameError> {
        match kind {
            Kind::Statement { expr, .. } if original == node => match self.active(ctx.file, expr) {
                Some(inner) => self.macro_attr(ctx, expr, inner),
                None => Ok(false),
            },
            _ => self.macro_attr(ctx, original, node),
        }
    }

    fn item(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let outer = node;
        let Some(node) = self.active(ctx.file, node) else {
            return Ok(());
        };
        if self.pa8.is_some() && outer != node && self.macro_attr(ctx, outer, node)? {
            return Ok(());
        }
        let ctx = if outer != node {
            self.attributed(ctx, outer)?
        } else {
            ctx
        };
        let Kind::Item(id) = self.ast(ctx.file).node(node).kind else {
            // A statement, expression or other syntax in an item list.
            return self.expr(ctx, node);
        };
        let item = *self.ast(ctx.file).item(id);
        let span = self.ast(ctx.file).node(node).span;
        let source = Some((ctx.file, node.index()));
        let member = matches!(ctx.assoc, Assoc::Impl | Assoc::TraitImpl | Assoc::Trait(_));
        let bare = matches!(ctx.assoc, Assoc::TraitImpl | Assoc::Trait(_))
            || matches!(
                item.kind,
                ItemKind::Impl { .. } | ItemKind::ExternBlock { .. }
            );
        // A trait or trait-impl function's, associated type's or
        // constant's visibility is a header rule; it keeps the
        // inherited access.
        let member_fn = matches!(ctx.assoc, Assoc::TraitImpl | Assoc::Trait(_))
            && matches!(
                item.kind,
                ItemKind::Function(_) | ItemKind::TypeAlias { .. } | ItemKind::Const { .. }
            );
        if bare && !member_fn && item.vis.get().is_some() {
            return Err(NameError::new(ctx.file, span.lo, VIS_HERE));
        }
        let access = match ctx.assoc {
            Assoc::Trait(access) => access,
            Assoc::TraitImpl if member_fn => ctx.module,
            _ => self.access(ctx.file, ctx.module, item.vis)?,
        };
        let item_scope_kind = if member {
            ScopeKind::AssocItem
        } else {
            ScopeKind::Item
        };
        if let Some(m) = self.ast(ctx.file).item_modifier(id)
            && m.kind == crate::syntax::ModifierKind::Default
        {
            self.default_gate(ctx, &item, m.keyword.lo)?;
        }
        // A foreign item is named in the scope holding its block.
        let home = match ctx.assoc {
            Assoc::Extern(_) => self.krate.scopes[ctx.scope as usize].parent,
            _ => ctx.scope,
        };
        match item.kind {
            ItemKind::Function(sig) => {
                let name = self.intern_span(ctx.file, item.name.get().expect("named"));
                if matches!(ctx.assoc, Assoc::TraitImpl) {
                    self.krate.member_names.insert(name.0, ());
                }
                let def = self.krate.new_def(
                    Ns::Value,
                    DefKind::Function,
                    name,
                    home,
                    access,
                    source,
                    NONE,
                );
                self.bind_item(ctx, def, member, span.lo)?;
                if let Assoc::Extern(block) = ctx.assoc {
                    self.krate.foreign.insert(def, block);
                    self.krate.defs[def as usize].scope = ctx.scope;
                }
                let scope = self.open(ctx, node, item_scope_kind, true);
                // Items nested in the body find their lint parent here.
                self.krate.scopes[scope as usize].owner = def;
                let inner = Ctx {
                    scope,
                    assoc: Assoc::None,
                    ..ctx
                };
                let mark = self.mark();
                self.push_list(inner, item.generics, Task::Generic);
                self.push_list(inner, sig.params, Task::Expr);
                self.push_opt(inner, sig.result);
                self.push_list(inner, item.where_clause, Task::Expr);
                self.push_opt(inner, sig.body);
                self.done(mark);
            }
            ItemKind::Struct { shape, fields } => self.struct_item(
                ctx,
                (outer, node),
                item,
                (shape, fields),
                (access, source),
                (member, span.lo),
            )?,
            ItemKind::Union { fields } => {
                let name = self.intern_span(ctx.file, item.name.get().expect("named"));
                let def = self.krate.new_def(
                    Ns::Type,
                    DefKind::Struct,
                    name,
                    ctx.scope,
                    access,
                    source,
                    NONE,
                );
                self.bind_item(ctx, def, member, span.lo)?;
                self.field_accesses(ctx, fields)?;
                let scope = self.open(ctx, node, ScopeKind::Adt, true);
                self.krate.scopes[scope as usize].owner = def;
                self.krate.defs[def as usize].members = scope;
                let inner = Ctx {
                    scope,
                    assoc: Assoc::None,
                    ..ctx
                };
                let mark = self.mark();
                self.push_list(inner, item.generics, Task::Generic);
                self.push_list(inner, item.where_clause, Task::Expr);
                self.push_list(inner, fields, Task::Expr);
                self.done(mark);
            }
            ItemKind::Enum { variants } => {
                let name = self.intern_span(ctx.file, item.name.get().expect("named"));
                let def = self.krate.new_def(
                    Ns::Type,
                    DefKind::Enum,
                    name,
                    ctx.scope,
                    access,
                    source,
                    NONE,
                );
                self.bind_item(ctx, def, member, span.lo)?;
                self.record_lang_struct(ctx, outer != node, outer, def)?;
                self.record_open(ctx, outer != node, outer, def)?;
                let mut scope = self.open(ctx, node, ScopeKind::Adt, true);
                self.krate.scopes[scope as usize].owner = def;
                self.krate.defs[def as usize].members = scope;
                // A parameter named as a variant (`enum E<V> { V(V) }`) is
                // no member: it binds in a scope of its own within.
                if self.shares_names(ctx.file, item.generics, variants) {
                    scope = self.open(Ctx { scope, ..ctx }, node, ScopeKind::Rib, false);
                    self.krate.scopes[scope as usize].owner = def;
                }
                let inner = Ctx {
                    scope,
                    assoc: Assoc::None,
                    ..ctx
                };
                let mark = self.mark();
                self.push_list(inner, item.generics, Task::Generic);
                self.push_list(inner, variants, Task::Variant);
                self.push_list(inner, item.where_clause, Task::Expr);
                self.done(mark);
            }
            ItemKind::Trait {
                bounds,
                items,
                is_alias,
                ..
            } => self.trait_item(
                ctx,
                node,
                item,
                (bounds, items, is_alias),
                (access, source),
                (member, span.lo, outer),
            )?,
            ItemKind::Impl {
                trait_path,
                ty,
                items,
                ..
            } => self.impl_item(ctx, node, item, (trait_path, ty, items), source),
            ItemKind::Const { ty, value } | ItemKind::Static { ty, value, .. } => {
                let is_static = matches!(item.kind, ItemKind::Static { .. });
                let name_span = item.name.get().expect("named");
                let unnamed = self.text(ctx.file, name_span) == "_";
                if unnamed && member {
                    return Err(NameError::new(
                        ctx.file,
                        span.lo,
                        "associated constants require a name",
                    ));
                }
                let name = self.intern_span(ctx.file, name_span);
                let kind = if is_static {
                    DefKind::Static
                } else {
                    DefKind::Const
                };
                let def = self
                    .krate
                    .new_def(Ns::Value, kind, name, home, access, source, NONE);
                if !unnamed {
                    self.bind_item(ctx, def, member, span.lo)?;
                }
                if is_static && outer != node {
                    self.record_thread_local(ctx, outer, def)?;
                }
                if let Assoc::Extern(block) = ctx.assoc {
                    self.krate.foreign.insert(def, block);
                    self.krate.defs[def as usize].scope = ctx.scope;
                }
                let scope = self.open(ctx, node, item_scope_kind, true);
                let inner = Ctx {
                    scope,
                    assoc: Assoc::None,
                    ..ctx
                };
                let mark = self.mark();
                self.push_list(inner, item.generics, Task::Generic);
                self.push(Task::Expr(inner, ty));
                self.push_opt(inner, value);
                self.done(mark);
            }
            ItemKind::TypeAlias { bounds, ty } => {
                let name = self.intern_span(ctx.file, item.name.get().expect("named"));
                let def = self.krate.new_def(
                    Ns::Type,
                    DefKind::Alias,
                    name,
                    ctx.scope,
                    access,
                    source,
                    NONE,
                );
                self.bind_item(ctx, def, member, span.lo)?;
                let scope = self.open(ctx, node, item_scope_kind, true);
                let inner = Ctx {
                    scope,
                    assoc: Assoc::None,
                    ..ctx
                };
                let mark = self.mark();
                self.push_list(inner, item.generics, Task::Generic);
                self.push_list(inner, bounds, Task::Expr);
                self.push_opt(inner, ty);
                self.push_list(inner, item.where_clause, Task::Expr);
                self.done(mark);
            }
            ItemKind::ForeignType { keyword } => {
                // The reference's gate, at `type`.
                if !self.root_feature(ctx.module, "extern_types") {
                    return Err(NameError::new(ctx.file, keyword.lo, EXTERN_TYPE_GATE));
                }
                let name = self.intern_span(ctx.file, item.name.get().expect("named"));
                let def = self.krate.new_def(
                    Ns::Type,
                    DefKind::ForeignType,
                    name,
                    home,
                    access,
                    source,
                    NONE,
                );
                self.bind_item(ctx, def, false, span.lo)?;
                self.krate.defs[def as usize].scope = ctx.scope;
            }
            ItemKind::Module { .. } => {
                self.module_item(ctx, outer, node, item, access, source, span.lo)?;
            }
            ItemKind::Use(tree) => {
                let start = self.krate.imports.len();
                self.segs.clear();
                self.use_tree(ctx, tree, false, access)?;
                self.set_prelude_import(ctx, (outer, node), start, span.lo)?;
                self.preload_library(start);
            }
            ItemKind::ExternCrate { alias } => {
                self.extern_crate(ctx, node, item, alias, access)?;
                if self.krate.is_root_scope(ctx.module, ctx.scope)
                    && outer != node
                    && self.pa8.is_some()
                {
                    self.macro_use_extern(ctx, outer, item);
                }
            }
            ItemKind::ExternBlock { items, .. } => {
                let defs = self.krate.defs.len() as u32;
                self.krate
                    .extern_blocks
                    .push((ctx.file, node.index(), defs));
                let inner = Ctx {
                    scope: self.open(ctx, node, ScopeKind::Rib, true),
                    assoc: Assoc::Extern(node.index()),
                    ..ctx
                };
                let mark = self.mark();
                self.push_list(inner, items, Task::Item);
                self.done(mark);
            }
            ItemKind::MacroRules(_) => self.macro_rules_item(ctx, outer, node, item, source)?,
            ItemKind::MacroDef { .. } => {
                self.macro_def_item(ctx, (outer, node), item, (access, source), span.lo)?
            }
            ItemKind::MacroInvocation(mac) => {
                if self.pa8.is_some() {
                    let owner = match ctx.assoc {
                        Assoc::None => ItemContext::Module,
                        Assoc::Impl | Assoc::TraitImpl => ItemContext::Impl,
                        Assoc::Trait(_) => ItemContext::Trait,
                        Assoc::Extern(_) => ItemContext::Extern,
                    };
                    self.invocation(ctx, mac, InvPos::Items(owner));
                } else {
                    self.krate.scopes[ctx.scope as usize].pending = true;
                }
            }
        }
        Ok(())
    }

    /// A struct item: its definition, a tuple or unit struct's
    /// constructor (no wider than its fields), and its member scope with
    /// the generics, where clause and field tasks.
    fn struct_item(
        &mut self,
        ctx: Ctx,
        (outer, node): (NodeId, NodeId),
        item: crate::syntax::Item,
        (shape, fields): (Shape, ListId),
        (access, source): (u32, Option<(u32, u32)>),
        (member, lo): (bool, u32),
    ) -> Result<(), NameError> {
        let name = self.intern_span(ctx.file, item.name.get().expect("named"));
        let def = self.krate.new_def(
            Ns::Type,
            DefKind::Struct,
            name,
            ctx.scope,
            access,
            source,
            NONE,
        );
        self.bind_item(ctx, def, member, lo)?;
        self.record_lang_struct(ctx, outer != node, outer, def)?;
        let widest = self.record_open(ctx, outer != node, outer, def)?;
        let fields_access = self.field_accesses(ctx, fields)?;
        if shape != Shape::Record {
            let ctor_access = self.krate.narrower(access, fields_access);
            let ctor_access = self.krate.narrower(ctor_access, widest);
            let ctor = self.krate.new_def(
                Ns::Value,
                DefKind::Constructor,
                name,
                ctx.scope,
                ctor_access,
                source,
                NONE,
            );
            self.krate.defs[ctor as usize].flags = if shape == Shape::Unit {
                DEF_UNIT
            } else {
                DEF_TUPLE
            };
            self.bind_item(ctx, ctor, member, lo)?;
        }
        let scope = self.open(ctx, node, ScopeKind::Adt, true);
        self.krate.scopes[scope as usize].owner = def;
        self.krate.defs[def as usize].members = scope;
        let inner = Ctx {
            scope,
            assoc: Assoc::None,
            ..ctx
        };
        let mark = self.mark();
        self.push_list(inner, item.generics, Task::Generic);
        self.push_list(inner, item.where_clause, Task::Expr);
        self.push_list(inner, fields, Task::Expr);
        self.done(mark);
        Ok(())
    }

    /// A trait or trait alias item: its definition, its scope's `Self`
    /// type, and the generics, bounds, where clause and member tasks.
    fn trait_item(
        &mut self,
        ctx: Ctx,
        node: NodeId,
        item: crate::syntax::Item,
        (bounds, items, is_alias): (ListId, ListId, bool),
        (access, source): (u32, Option<(u32, u32)>),
        (member, lo, outer): (bool, u32, NodeId),
    ) -> Result<(), NameError> {
        // A trait alias is unstable (the reference's gate, at the
        // item); it has no members of its own.
        if is_alias && !self.trait_alias_feature(ctx.module) {
            return Err(NameError::new(
                ctx.file,
                lo,
                "trait alias requires trait_alias or exact item allowance",
            ));
        }
        let name = self.intern_span(ctx.file, item.name.get().expect("named"));
        let kind = if is_alias {
            DefKind::TraitAlias
        } else {
            DefKind::Trait
        };
        let def = self
            .krate
            .new_def(Ns::Type, kind, name, ctx.scope, access, source, NONE);
        self.bind_item(ctx, def, member, lo)?;
        self.record_lang_struct(ctx, outer != node, outer, def)?;
        let scope = self.open(ctx, node, ScopeKind::Trait, true);
        // An alias's `Self` (the next definition) has no members
        // either.
        let members = if is_alias { NONE } else { scope };
        self.krate.defs[def as usize].members = members;
        let self_name = self.self_type_name();
        let self_def = self.krate.new_def(
            Ns::Type,
            DefKind::SelfType,
            self_name,
            scope,
            ctx.module,
            source,
            members,
        );
        self.krate.bind_direct(scope, self_def, false);
        let inner = Ctx {
            scope,
            assoc: Assoc::None,
            ..ctx
        };
        let members = Ctx {
            assoc: Assoc::Trait(access),
            ..inner
        };
        let mark = self.mark();
        self.push_list(inner, item.generics, Task::Generic);
        self.push_list(inner, bounds, Task::Expr);
        self.push_list(inner, item.where_clause, Task::Expr);
        self.push_list(members, items, Task::Item);
        self.done(mark);
        Ok(())
    }

    /// An impl item: its scope's `Self` type, and the generics, trait,
    /// self type, where clause and member tasks.
    fn impl_item(
        &mut self,
        ctx: Ctx,
        node: NodeId,
        item: crate::syntax::Item,
        (trait_path, ty, items): (Option<NodeId>, NodeId, ListId),
        source: Option<(u32, u32)>,
    ) {
        let scope = self.open(ctx, node, ScopeKind::Impl, true);
        let self_name = self.self_type_name();
        let self_def = self.krate.new_def(
            Ns::Type,
            DefKind::SelfType,
            self_name,
            scope,
            ctx.module,
            source,
            scope,
        );
        self.krate.bind_direct(scope, self_def, false);
        let inner = Ctx {
            scope,
            assoc: Assoc::None,
            ..ctx
        };
        let members = Ctx {
            assoc: if trait_path.is_some() {
                Assoc::TraitImpl
            } else {
                Assoc::Impl
            },
            ..inner
        };
        let mark = self.mark();
        self.push_list(inner, item.generics, Task::Generic);
        self.push_opt(inner, trait_path);
        self.push(Task::Expr(inner, ty));
        self.push_list(inner, item.where_clause, Task::Expr);
        self.push_list(members, items, Task::Item);
        self.done(mark);
    }

    /// A module item: its planned (or generated) module, definition,
    /// scope and body task.
    #[allow(clippy::too_many_arguments)]
    fn module_item(
        &mut self,
        ctx: Ctx,
        outer: NodeId,
        node: NodeId,
        item: crate::syntax::Item,
        access: u32,
        source: Option<(u32, u32)>,
        lo: u32,
    ) -> Result<(), NameError> {
        let module = match self.plan_of.get(&node_key(ctx.unit, node.index())) {
            Some(&module) => module,
            None => self.plan_generated(ctx, node, item)?,
        };
        if self.pa8.is_some() {
            // Expansion interns module names in walk order.
            let name = self.intern_span(ctx.file, item.name.get().expect("named"));
            let plan = &mut self.plans[module as usize];
            plan.name = name;
            let (parent, file) = (plan.parent, plan.file);
            self.children.insert((parent, name), module);
            let (k, state) = self.state();
            state.reach_file(k, file);
        }
        let plan = self.plans[module as usize];
        debug_assert_eq!(module as usize, self.krate.modules.len());
        let def = self.krate.new_def(
            Ns::Type,
            DefKind::Module,
            plan.name,
            ctx.scope,
            access,
            source,
            NONE,
        );
        self.bind_item(ctx, def, false, lo)?;
        let scope = self.krate.new_scope(module, NONE, ScopeKind::Module, true);
        self.krate
            .scope_of
            .insert(node_key(ctx.unit, node.index()), scope);
        self.krate.defs[def as usize].members = scope;
        let krate = self.krate.modules[plan.parent as usize].krate;
        self.krate.modules.push(Module {
            name: plan.name,
            file: plan.file,
            unit: plan.unit,
            scope,
            parent: plan.parent,
            body: plan.body,
            def,
            no_implicit_prelude: plan.no_implicit_prelude
                || (plan.parent != NONE
                    && self.krate.modules[plan.parent as usize].no_implicit_prelude),
            krate,
        });
        let inner = Ctx {
            file: plan.file,
            unit: plan.unit,
            module,
            scope,
            assoc: Assoc::None,
            lint: ctx.lint,
        };
        if self.pa8.is_some() {
            let textual = self.textual;
            let (k, state) = self.state();
            // A file module's inner attributes are at its file's root.
            let own = match plan.body {
                Body::FileRoot => {
                    state.macro_use(k, plan.file, k.files[plan.file as usize].ast.root())
                }
                Body::Inline(_) => false,
            };
            if own || state.macro_use(k, ctx.file, outer) {
                state.open_modules.push(module);
            } else {
                self.push(Task::Leave(textual));
            }
        }
        self.push(Task::ModuleBody(inner, plan.body));
        Ok(())
    }

    /// A `macro_rules!` definition: textual scope in an expanded crate,
    /// else a direct binding.
    fn macro_rules_item(
        &mut self,
        ctx: Ctx,
        outer: NodeId,
        node: NodeId,
        item: crate::syntax::Item,
        source: Option<(u32, u32)>,
    ) -> Result<(), NameError> {
        let name = self.intern_span(ctx.file, item.name.get().expect("named"));
        // A `#[macro_use]` module's macros are its parent's as well.
        let open = (self.pa8.as_deref())
            .is_some_and(|state| state.open_modules.binary_search(&ctx.module).is_ok());
        let access = match open {
            true => self.krate.modules[ctx.module as usize].parent,
            false => ctx.module,
        };
        let def = self.krate.new_def(
            Ns::Macro,
            DefKind::Macro,
            name,
            ctx.scope,
            access,
            source,
            NONE,
        );
        if self.pa8.is_some() {
            let textual = self.textual;
            let (k, state) = self.state();
            self.textual = state.rules(k, ctx, outer, node, def, textual)?;
        } else {
            self.krate.bind_direct(ctx.scope, def, false);
        }
        Ok(())
    }

    /// A `macro` item (`decl_macro`): a module-scoped macro bound by
    /// its visibility, compiled by expansion
    /// ([`crate::expand::State::decl_rules`]).
    fn macro_def_item(
        &mut self,
        ctx: Ctx,
        (outer, node): (NodeId, NodeId),
        item: crate::syntax::Item,
        (access, source): (u32, Option<(u32, u32)>),
        lo: u32,
    ) -> Result<(), NameError> {
        let name = self.intern_span(ctx.file, item.name.get().expect("named"));
        let def = self.krate.new_def(
            Ns::Macro,
            DefKind::Macro,
            name,
            ctx.scope,
            access,
            source,
            NONE,
        );
        if self.pa8.is_some() {
            let (k, state) = self.state();
            state.decl_rules(k, ctx, outer, node, def)?;
        }
        self.bind_item(ctx, def, false, lo)
    }

    /// Plans an inline module that expansion generated.
    fn plan_generated(
        &mut self,
        ctx: Ctx,
        node: NodeId,
        item: crate::syntax::Item,
    ) -> Result<u32, NameError> {
        let span = self.ast(ctx.file).node(node).span;
        if !matches!(item.kind, ItemKind::Module { items: Some(_) }) {
            return Err(NameError::new(
                ctx.file,
                span.lo,
                "macro-generated file modules are not supported",
            ));
        }
        let name = self.intern_span(ctx.file, item.name.get().expect("named"));
        let id = self.plans.len() as u32;
        self.plans.push(load::ModPlan {
            name,
            file: ctx.file,
            unit: ctx.unit,
            parent: ctx.module,
            body: Body::Inline(node.index()),
            no_implicit_prelude: false,
        });
        if self.pa8.is_some() {
            let mut dir = self.module_dir(ctx.module);
            if let Some(relative) = dir.relative.take() {
                dir.dir.push(relative);
            }
            dir.dir
                .push(self.text(ctx.file, item.name.get().expect("named")));
            self.resume.dirs.push(dir);
        }
        self.plan_of.insert(node_key(ctx.unit, node.index()), id);
        self.children.insert((ctx.module, name), id);
        Ok(id)
    }

    fn self_type_name(&mut self) -> NameId {
        if self.self_name.0 == 0 {
            self.self_name = self.krate.names.intern("Self");
        }
        self.self_name
    }

    /// Rejects a `default` item (its keyword at `at`) as collection
    /// meets it: without a specialization feature; an associated type or
    /// constant, or a `default impl`, beyond `min_specialization`'s
    /// functions (`specialization` reports them unimplemented); a trait's
    /// bodiless `default fn`.
    fn default_gate(&self, ctx: Ctx, item: &crate::syntax::Item, at: u32) -> Result<(), NameError> {
        let level = match () {
            () if self.root_feature(ctx.module, "specialization") => 2,
            () if self.root_feature(ctx.module, "min_specialization") => 1,
            () => 0,
        };
        let value = matches!(
            item.kind,
            ItemKind::TypeAlias { .. } | ItemKind::Const { .. }
        );
        let imp = matches!(item.kind, ItemKind::Impl { .. });
        let bodiless = matches!(ctx.assoc, Assoc::Trait(_))
            && matches!(item.kind, ItemKind::Function(sig) if sig.body.is_none());
        let message = match level {
            0 => DEFAULT_GATE,
            1 if value || imp => DEFAULT_GATE,
            2 if value => DEFAULT_VALUE,
            2 if imp => DEFAULT_IMPL,
            _ if bodiless => DEFAULT_BODY,
            _ => return Ok(()),
        };
        Err(NameError::new(ctx.file, at, message))
    }

    /// Whether the crate root of `module` enables feature `word`.
    pub(crate) fn root_feature(&self, module: u32, word: &str) -> bool {
        let root = &self.krate.files
            [self.krate.modules[self.krate.crate_root(module) as usize].file as usize];
        let default = crate::configuration::Config::default();
        let config = self.pa8.as_ref().map_or(&default, |state| &state.config);
        walk::effective_attrs(&root.ast, &root.text, config, root.ast.root())
            .is_ok_and(|attrs| walk::lists_word(&root.ast, &root.text, &attrs, "feature", word))
    }

    /// Whether the crate root enables `trait_alias` (read at a trait
    /// alias, the only item it gates).
    fn trait_alias_feature(&self, module: u32) -> bool {
        let root = &self.krate.files
            [self.krate.modules[self.krate.crate_root(module) as usize].file as usize];
        let default = crate::configuration::Config::default();
        let config = self.pa8.as_ref().map_or(&default, |state| &state.config);
        walk::effective_attrs(&root.ast, &root.text, config, root.ast.root()).is_ok_and(|attrs| {
            walk::lists_word(&root.ast, &root.text, &attrs, "feature", "trait_alias")
        })
    }

    /// `#[macro_use]` on a root `extern crate`: the macros it takes from
    /// the crate join the macro-use prelude.
    fn macro_use_extern(&mut self, ctx: Ctx, outer: NodeId, item: crate::syntax::Item) {
        let span = item.name.get().expect("named");
        let id = self.intern_span(ctx.file, span);
        let name = self.text(ctx.file, span).to_owned();
        let k = &self.krate;
        let root = (k.imported.extern_root(&name)).or_else(|| k.procedural_root(ctx.module, id));
        // An earlier crate of a whole-graph build.
        let graph = k.graph_crate(id, ctx.module);
        if root.is_none() && graph.is_none() {
            return;
        }
        let (k, state) = self.state();
        let named = match state.macro_use_of(k, ctx.file, outer) {
            MacroUse::None => return,
            MacroUse::All => None,
            MacroUse::Named(spans) => Some(
                (spans.into_iter())
                    .map(|span| self.intern_span(ctx.file, span))
                    .collect::<Vec<_>>(),
            ),
        };
        let (k, state) = self.state();
        if let Some(root) = root {
            state.macro_use_crate(k, k.defs[root as usize].members, named.as_deref());
        }
        if let Some(scope) = graph {
            let root = k.scopes[scope as usize].module;
            state.macro_use_graph(k.modules[root as usize].krate, named.as_deref());
        }
    }

    fn extern_crate(
        &mut self,
        ctx: Ctx,
        node: NodeId,
        item: crate::syntax::Item,
        alias: crate::syntax::OptSpan,
        access: u32,
    ) -> Result<(), NameError> {
        let span = self.ast(ctx.file).node(node).span;
        let name_span = item.name.get().expect("named");
        let crate_name = self.text(ctx.file, name_span).to_owned();
        let crate_id = self.krate.names.intern_ident(&crate_name);
        let alias = alias.get();
        if crate_name == "self" && alias.is_none() {
            return Err(NameError::new(
                ctx.file,
                span.lo,
                "`extern crate self;` requires renaming",
            ));
        }
        let (bound, underscore) = match alias {
            Some(alias) => (
                self.intern_span(ctx.file, alias),
                self.text(ctx.file, alias) == "_",
            ),
            None => (crate_id, false),
        };
        // A source client's `--extern core=` is its source core.
        let graph_root = self.krate.imported.extern_root(&crate_name);
        if let Some(root) = graph_root {
            self.krate.imported.name_root(root);
        }
        // A whole-graph build's earlier crate.
        let in_graph = self.krate.graph_crate(crate_id, ctx.module);
        let members = match crate_name.as_str() {
            "self" => self.krate.modules[self.krate.crate_root(ctx.module) as usize].scope,
            _ if let Some(scope) = in_graph => scope,
            // `extern crate std` in a `no_std` crate links std, which
            // shares core's metadata.
            "core" | "std" if graph_root.is_none() => {
                self.krate.ensure_base();
                if let Some(alias) = alias.filter(|_| ctx.module == 0 && ctx.scope == 0) {
                    let alias = self.text(ctx.file, alias).to_owned();
                    self.library_aliases.push(alias);
                }
                self.krate.library.core_root
            }
            // A crate of the metadata graph or a procedural macro crate:
            // its root's members.
            _ => match graph_root.or_else(|| self.krate.procedural_root(ctx.module, crate_id)) {
                Some(root) => self.krate.defs[root as usize].members,
                None => {
                    let message = match self.krate.imported.unusable(&crate_name) {
                        Some(message) => message.to_owned(),
                        None => format!("can't find crate for `{crate_name}`"),
                    };
                    return self.withhold(NameError::new(ctx.file, span.lo, message));
                }
            },
        };
        let def = self.krate.new_def(
            Ns::Type,
            DefKind::ExternCrate,
            bound,
            ctx.scope,
            access,
            Some((ctx.file, node.index())),
            members,
        );
        // Like an anonymous import, `as _` keeps its declaration but
        // binds no name, in the scope or the extern prelude.
        if underscore {
            return Ok(());
        }
        self.bind_item(ctx, def, false, span.lo)?;
        if self.krate.is_root_scope(ctx.module, ctx.scope) {
            let prelude = self.krate.ensure_extern_prelude_of(ctx.module);
            let binding = super::Binding {
                scope: prelude,
                name: bound,
                def,
                access: PUBLIC,
                import: NONE,
                ns: Ns::Type,
                origin: super::Origin::Direct,
                ambiguous: false,
                member: false,
            };
            self.krate.bind(binding);
        }
        Ok(())
    }

    /// Flattens one use tree into import records, in leaf order.
    fn use_tree(
        &mut self,
        ctx: Ctx,
        tree: NodeId,
        mut absolute: bool,
        access: u32,
    ) -> Result<(), NameError> {
        let Kind::UseTree(id) = self.ast(ctx.file).node(tree).kind else {
            return Ok(());
        };
        let t = *self.ast(ctx.file).use_tree(id);
        let base = self.segs.len();
        if let Some(prefix) = t.prefix {
            match self.ast(ctx.file).node(prefix).kind {
                Kind::Path {
                    absolute: a,
                    segments,
                } => {
                    absolute |= a;
                    let list = self.list(ctx.file, segments);
                    self.segs.extend(list.iter().map(|n| n.index()));
                }
                _ => self.segs.push(prefix.index()),
            }
        }
        let offset = self.ast(ctx.file).node(tree).span.lo;
        let children = self.list(ctx.file, t.children);
        if t.glob {
            self.push_import(
                ctx,
                offset,
                absolute,
                ImportKind::Glob,
                (NameId(0), offset),
                false,
                access,
            );
        } else if t.nested && children.is_empty() {
            // As in rustc, an empty group `a::b::{}` is an anonymous
            // `a::b::{self as _}`: it binds nothing, but its prefix must
            // name a module, enum or trait. `use {};` names nothing.
            if let Some(&last) = self.segs.last() {
                let span = self.ast(ctx.file).node(node_id(last)).span;
                let name = self.intern_span(ctx.file, span);
                // The `self` leaf that `push_import` drops.
                self.segs.push(NONE);
                self.push_import(
                    ctx,
                    offset,
                    absolute,
                    ImportKind::SelfImport,
                    (name, span.lo),
                    true,
                    access,
                );
            }
        } else if t.nested || t.prefix.is_none() {
            for child in children {
                self.use_tree(ctx, child, absolute, access)?;
            }
        } else {
            let last = *self.segs.last().expect("a use path has a segment");
            let last_span = self.ast(ctx.file).node(node_id(last)).span;
            let is_self = self.text(ctx.file, last_span) == "self" && self.segs.len() > base;
            let (name, underscore) = match t.alias.get() {
                Some(alias) => {
                    let text = self.text(ctx.file, alias);
                    let underscore = text == "_";
                    ((self.intern_span(ctx.file, alias), alias.lo), underscore)
                }
                None if is_self && self.segs.len() >= 2 => {
                    let module = self.segs[self.segs.len() - 2];
                    let span = self.ast(ctx.file).node(node_id(module)).span;
                    ((self.intern_span(ctx.file, span), span.lo), false)
                }
                None => ((self.intern_span(ctx.file, last_span), last_span.lo), false),
            };
            let kind = if is_self && self.segs.len() >= 2 {
                ImportKind::SelfImport
            } else {
                ImportKind::Single
            };
            self.push_import(ctx, offset, absolute, kind, name, underscore, access);
        }
        self.segs.truncate(base);
        Ok(())
    }

    /// Records which segments of an import starting at `start` of
    /// [`Crate::import_segs`] a procedural macro spelled with def-site
    /// spans, and returns the context of its name at `name_at`.
    fn import_sites(&mut self, file: u32, start: u32, segs: &[u32], name_at: u32) -> u32 {
        let Some(state) = self.pa8.as_deref() else {
            return NONE;
        };
        if state
            .files
            .get(file as usize)
            .is_none_or(|f| f.def_site.is_empty())
        {
            return NONE;
        }
        let ast = &self.krate.files[file as usize].ast;
        for (i, &seg) in segs.iter().enumerate() {
            let lo = ast.node(node_id(seg)).span.lo;
            if let Some(site) = state.procedural_def_site(file, lo) {
                self.krate.import_sites.insert(start + i as u32, site);
            }
        }
        state
            .procedural_def_site(file, name_at)
            .map_or(NONE, |(_, context)| context)
    }

    #[allow(clippy::too_many_arguments)]
    fn push_import(
        &mut self,
        ctx: Ctx,
        offset: u32,
        absolute: bool,
        kind: ImportKind,
        (name, name_at): (NameId, u32),
        underscore: bool,
        access: u32,
    ) {
        let mut segs = self.segs.clone();
        if kind == ImportKind::SelfImport {
            segs.pop();
        }
        let start = self.krate.import_segs.len() as u32;
        self.krate.import_segs.extend_from_slice(&segs);
        let site = self.import_sites(ctx.file, start, &segs, name_at);
        // Edition 2015's import paths start at the crate root unless a
        // path keyword heads them, and so does an empty glob path (rustc's
        // `{{root}}`, by the first segment's or the tree's span edition).
        let crate_relative = match segs.first() {
            Some(&first) => {
                let span = self.ast(ctx.file).node(node_id(first)).span;
                let keyword = matches!(
                    self.text(ctx.file, span),
                    "crate" | "$crate" | "self" | "super" | "Self"
                );
                (absolute || !keyword) && self.legacy_at(ctx.file, span.lo)
            }
            None => kind == ImportKind::Glob && self.legacy_at(ctx.file, offset),
        };
        self.krate.imports.push(Import {
            file: ctx.file,
            offset,
            segs: (start, segs.len() as u32),
            absolute,
            crate_relative,
            kind,
            name,
            underscore,
            scope: ctx.scope,
            module: ctx.module,
            access,
            state: super::imports::State::Pending,
            lint: ctx.lint,
            site,
        });
        if self.pa8.is_some() {
            let id = self.krate.imports.len() as u32 - 1;
            let textual = self.textual;
            let (k, state) = self.state();
            state.import(k, id, textual);
            // A whole-graph crate's macro's `$crate` names its crate's
            // root.
            if let Some(&first) = segs.first()
                && !k.guests.is_empty()
            {
                let span = k.files[ctx.file as usize].ast.node(node_id(first)).span;
                if &k.files[ctx.file as usize].text[span.range()] == "$crate" {
                    let module = state.dollar_module(k, ctx.file, span.lo);
                    k.graph_dollar.insert(id, module);
                }
            }
            // An imported macro's `$crate` names its crate's root.
            if let Some(&first) = segs.first()
                && !k.imported.is_empty()
            {
                let span = k.files[ctx.file as usize].ast.node(node_id(first)).span;
                if &k.files[ctx.file as usize].text[span.range()] == "$crate"
                    && let Some(c) = state.dollar_crate(ctx.file, span.lo)
                {
                    k.imported.note_dollar_import(id, c);
                }
            }
        }
    }

    /// Use paths that start in `core` or `std` load the library modules
    /// they name as the declaration is collected.
    fn preload_library(&mut self, start: usize) {
        for at in start..self.krate.imports.len() {
            let import = self.krate.imports[at];
            let (first, len) = import.segs;
            if len == 0 {
                continue;
            }
            let file = import.file;
            let names: Vec<String> = (first..first + len)
                .map(|i| {
                    let node = node_id(self.krate.import_segs[i as usize]);
                    let span = self.ast(file).node(node).span;
                    self.text(file, span).to_owned()
                })
                .collect();
            if !matches!(names[0].as_str(), "core" | "std")
                && !self.library_aliases.contains(&names[0])
            {
                continue;
            }
            // (An `extern crate std` alias links `std` itself.)
            if names[0] == "std" && self.krate.no_std {
                continue;
            }
            // A whole graph's guest names the graph's own `core` and
            // `std`, and a `no_core` crate the source core it links
            // (libc's `use core::marker::Sync` must not publish the
            // builtin library's auto traits, which a source core's
            // statics would then owe).
            if self.krate.no_core
                && (self.krate.crate_of_file(file) != 0 || !self.krate.imported.is_empty())
            {
                continue;
            }
            self.krate.ensure_base();
            // An import naming the `panic` module itself (the module, a
            // glob of it or a group under it, whose leaves start after
            // the first segment) loads its auto traits too.
            let lead = self
                .ast(file)
                .node(node_id(self.krate.import_segs[first as usize]))
                .span
                .lo;
            let scope = if names.get(1).is_some_and(|m| m == "panic") {
                Some(self.krate.ensure_panic(len == 2 || lead < import.offset))
            } else if names.get(1).is_some_and(|m| m == "cmp") {
                // So does one naming `cmp` itself its items (the
                // reference's declaration order); a member import
                // publishes that member and what it names.
                Some(
                    self.krate
                        .ensure_cmp_module(len == 2 || lead < import.offset),
                )
            } else if names.get(1).is_some_and(|m| m == "sync") {
                // `sync::atomic` loads under `sync`; an import naming
                // `atomic` itself (alone, renamed, a glob of it or a
                // group directly under it) publishes its members,
                // `AtomicU32` first (the reference's names view).
                let sync = self.krate.ensure_sync();
                if names.get(2).is_some_and(|m| m == "atomic") {
                    let atomic = self.krate.ensure_atomic();
                    let published = self.krate.library.atomic_u32 != NONE;
                    if len == 3 || self.group_after(file, (first + 2, first + 3)) {
                        self.krate.ensure_atomic_u32();
                    }
                    if let Some(member) = names.get(3) {
                        let id = self.krate.names.intern_ident(member);
                        self.krate.ensure_library_member(atomic, id);
                    }
                    // The import that publishes `AtomicU32` (`atomic`
                    // itself or `atomic::AtomicU32`) is its methods' site
                    // (the reference's `source=`).
                    if !published && self.krate.library.atomic_u32 != NONE {
                        let segment = self.krate.import_segs[first as usize + 2];
                        self.krate.library.atomic_site = (file, segment);
                    }
                }
                Some(sync)
            } else if names.get(1).is_some_and(|m| m == "option_env") {
                // The builtin macro (with the `option` module it builds on).
                self.krate.ensure_option_env();
                None
            } else if let Some(module) = names.get(1).filter(|m| m.as_str() != "primitive") {
                // The `primitive` module loads at its first member lookup.
                let id = self.krate.names.intern_ident(module);
                self.krate.library_module(id)
            } else {
                None
            };
            // A builtin auto trait the import names publishes with it.
            if let (Some(scope), Some(member)) = (scope, names.get(2)) {
                let id = self.krate.names.intern_ident(member);
                self.krate.ensure_library_member(scope, id);
            }
        }
    }

    /// Whether import segments `a` and `b` (indices into the crate's
    /// import segments) have a group's brace between them.
    fn group_after(&self, file: u32, (a, b): (u32, u32)) -> bool {
        let segs = &self.krate.import_segs;
        let (Some(&x), Some(&y)) = (segs.get(a as usize), segs.get(b as usize)) else {
            return false;
        };
        let (x, y) = (
            self.ast(file).node(node_id(x)).span,
            self.ast(file).node(node_id(y)).span,
        );
        x.hi < y.lo
            && self
                .text(file, crate::lexer::Span { lo: x.hi, hi: y.lo })
                .contains('{')
    }

    /// A generic parameter: its definition, then its bounds, type and
    /// default.
    fn generic(&mut self, ctx: Ctx, param: NodeId) -> Result<(), NameError> {
        let outer = param;
        let Some(param) = self.active(ctx.file, param) else {
            return Ok(());
        };
        if self.pa8.is_some() && outer != param && self.macro_attr(ctx, outer, param)? {
            return Ok(());
        }
        let ctx = if outer != param {
            self.attributed(ctx, outer)?
        } else {
            ctx
        };
        let Kind::Generic(gid) = self.ast(ctx.file).node(param).kind else {
            return Ok(());
        };
        let g = *self.ast(ctx.file).generic(gid);
        let name = self.intern_span(ctx.file, g.name);
        let ns = match g.kind {
            GenericKind::Lifetime => Ns::Lifetime,
            GenericKind::Type => Ns::Type,
            GenericKind::Const => Ns::Value,
        };
        let lo = self.ast(ctx.file).node(param).span.lo;
        self.check_generic_name(ctx, ns, name, (lo, g.name.lo))?;
        // An expanded crate defines its parameters when resolution
        // enters their scope (`resolve::define_params`), after the
        // items; a listed one defines only the lifetimes there.
        let defined = match self.pa8.as_deref() {
            Some(state) => ns != Ns::Lifetime && state.config.lists_definitions,
            None => true,
        };
        if defined {
            let def = self.krate.new_def(
                ns,
                DefKind::Generic,
                name,
                ctx.scope,
                ctx.module,
                Some((ctx.file, param.index())),
                NONE,
            );
            self.krate.bind_direct(ctx.scope, def, false);
        }
        let mark = self.mark();
        self.push_list(ctx, g.bounds, Task::Expr);
        self.push_opt(ctx, g.ty);
        self.push_opt(ctx, g.default);
        self.done(mark);
        Ok(())
    }

    /// rustc's parameter-list rules: the parameters of one list need
    /// distinct names, a type and a const parameter included; an
    /// associated item's parameters cannot reuse its impl's or trait's;
    /// and a lifetime (a parameter or a `for<>` binder) cannot shadow
    /// one in scope up to the enclosing item, whose own nested items
    /// start afresh. The parameter starts at `offsets.0`, its name at
    /// `offsets.1`.
    fn check_generic_name(
        &mut self,
        ctx: Ctx,
        ns: Ns,
        name: NameId,
        offsets: (u32, u32),
    ) -> Result<(), NameError> {
        let expanding = self.pa8.is_some();
        if ns == Ns::Lifetime {
            if expanding {
                return Ok(());
            }
            let k = &self.krate;
            if binds_generic(k, ctx.scope, ns, name) {
                let message = format!("duplicate lifetime name `{}`", k.name(name));
                return Err(NameError::new(ctx.file, offsets.1, message));
            }
            return lifetime_shadow(k, ctx.scope, name, ctx.file, offsets.1);
        }
        let key = |scope: u32| (u64::from(scope) << 32) | u64::from(name.0);
        let scope = self.krate.scopes[ctx.scope as usize];
        let message = match self.parameters.insert(key(ctx.scope), ns) {
            Some(_) if expanding => "duplicate generic parameter".to_owned(),
            Some(first) if first == ns => {
                format!("duplicate {} name `{}`", ns.name(), self.krate.name(name))
            }
            None if scope.kind != ScopeKind::AssocItem
                || !self.parameters.contains_key(&key(scope.parent)) =>
            {
                return Ok(());
            }
            _ => format!(
                "generic parameter `{}` is already in scope",
                self.krate.name(name)
            ),
        };
        self.withhold(NameError::new(ctx.file, offsets.0, message))
    }

    /// A `for<'a>` binder lifetime: a definition in the binder's scope.
    fn binder(&mut self, ctx: Ctx, param: NodeId) -> Result<(), NameError> {
        let Kind::Generic(gid) = self.ast(ctx.file).node(param).kind else {
            return Ok(());
        };
        if self.pa8.is_some() {
            return Ok(());
        }
        let g = *self.ast(ctx.file).generic(gid);
        let name = self.intern_span(ctx.file, g.name);
        self.check_generic_name(ctx, Ns::Lifetime, name, (g.name.lo, g.name.lo))?;
        let def = self.krate.new_def(
            Ns::Lifetime,
            DefKind::Generic,
            name,
            ctx.scope,
            ctx.module,
            Some((ctx.file, param.index())),
            NONE,
        );
        self.krate.bind_direct(ctx.scope, def, false);
        Ok(())
    }

    /// Whether an enum names a type or const parameter of `generics` as
    /// one of its `variants`.
    fn shares_names(&self, file: u32, generics: ListId, variants: ListId) -> bool {
        let ast = self.ast(file);
        let text = |span| {
            let text = self.text(file, span);
            text.strip_prefix("r#").unwrap_or(text)
        };
        let bare = |raw: u32| {
            let mut node = NodeId::from_index(raw);
            while let Kind::Attributed { owned, .. } = ast.node(node).kind {
                node = owned;
            }
            ast.node(node).kind
        };
        let params: Vec<&str> = (ast.list(generics).iter())
            .filter_map(|&raw| match bare(raw) {
                Kind::Generic(id) => {
                    let g = ast.generic(id);
                    (g.kind != GenericKind::Lifetime).then(|| text(g.name))
                }
                _ => None,
            })
            .collect();
        !params.is_empty()
            && (ast.list(variants).iter()).any(|&raw| match bare(raw) {
                Kind::Variant(id) => params.contains(&text(ast.variant(id).name)),
                _ => false,
            })
    }

    /// An enum variant in the enum's scope: its type and value
    /// definitions, then its fields and discriminant.
    fn variant(&mut self, inner: Ctx, variant: NodeId) -> Result<(), NameError> {
        let outer = variant;
        let Some(variant) = self.active(inner.file, variant) else {
            return Ok(());
        };
        if self.pa8.is_some() && outer != variant && self.macro_attr(inner, outer, variant)? {
            return Ok(());
        }
        if outer != variant {
            self.attributed(inner, outer)?;
        }
        let Kind::Variant(vid) = self.ast(inner.file).node(variant).kind else {
            return Ok(());
        };
        let enum_def = self.krate.scopes[inner.scope as usize].owner;
        let d = self.krate.defs[enum_def as usize];
        let (access, scope) = (d.access, d.members);
        let v = *self.ast(inner.file).variant(vid);
        // A variant and its fields share the enum's visibility.
        if v.vis.get().is_some() {
            return Err(NameError::new(
                inner.file,
                self.ast(inner.file).node(variant).span.lo,
                VIS_HERE,
            ));
        }
        for field in self.list(inner.file, v.fields) {
            if let Some(field) = self.active(inner.file, field)
                && let Kind::FieldDef(fid) = self.ast(inner.file).node(field).kind
                && self.ast(inner.file).field(fid).vis.get().is_some()
            {
                return Err(NameError::new(
                    inner.file,
                    self.ast(inner.file).node(field).span.lo,
                    VIS_HERE,
                ));
            }
        }
        let vname = self.intern_span(inner.file, v.name);
        let vsource = Some((inner.file, variant.index()));
        let vspan = self.ast(inner.file).node(variant).span;
        let ty = self.krate.new_def(
            Ns::Type,
            DefKind::Variant,
            vname,
            scope,
            access,
            vsource,
            NONE,
        );
        self.bind_item(inner, ty, true, vspan.lo)?;
        // A language variant (`Continue`, `Break`: the `?` operator's).
        self.record_lang_struct(inner, outer != variant, outer, ty)?;
        let widest = self.record_open(inner, outer != variant, outer, ty)?;
        if v.shape != Shape::Record {
            let value = self.krate.new_def(
                Ns::Value,
                DefKind::Variant,
                vname,
                scope,
                self.krate.narrower(access, widest),
                vsource,
                NONE,
            );
            self.krate.defs[value as usize].flags = if v.shape == Shape::Unit {
                DEF_UNIT
            } else {
                DEF_TUPLE
            };
            self.bind_item(inner, value, true, vspan.lo)?;
        }
        let mark = self.mark();
        self.push_list(inner, v.fields, Task::Expr);
        self.push_opt(inner, v.discriminant);
        self.done(mark);
        Ok(())
    }

    /// A match arm: its scope, then its guard and body.
    fn arm(&mut self, ctx: Ctx, arm: NodeId) -> Result<(), NameError> {
        let outer = arm;
        let Some(arm) = self.active(ctx.file, arm) else {
            return Ok(());
        };
        if self.pa8.is_some() && outer != arm && self.macro_attr(ctx, outer, arm)? {
            return Ok(());
        }
        let ctx = if outer != arm {
            self.attributed(ctx, outer)?
        } else {
            ctx
        };
        let Kind::Arm { guard, body, .. } = self.ast(ctx.file).node(arm).kind else {
            return Ok(());
        };
        let scope = self.open(ctx, arm, ScopeKind::Rib, false);
        let inner = Ctx { scope, ..ctx };
        let mark = self.mark();
        if self.pa8.is_some()
            && let Kind::Arm { pat, .. } = self.ast(ctx.file).node(arm).kind
        {
            self.push(Task::Expr(inner, pat));
        }
        self.push_opt(inner, guard);
        self.push(Task::Expr(inner, body));
        self.done(mark);
        Ok(())
    }

    /// Opens the scopes of one syntax node and pushes its children.
    fn expr(&mut self, ctx: Ctx, node: NodeId) -> Result<(), NameError> {
        let original = node;
        let Some(node) = self.active(ctx.file, node) else {
            return Ok(());
        };
        let kind = self.ast(ctx.file).node(node).kind;
        // An attribute macro on a statement other than an item, or on a
        // block (a body's inner attributes), fails, as does one on a
        // field, parameter or expression, where a candidate is a derive
        // helper in scope or no attribute at all.
        let attributed =
            |at: NodeId| matches!(self.ast(ctx.file).node(at).kind, Kind::Attributed { .. });
        let stmt_attrs = match kind {
            Kind::Statement { expr, .. } => original != node || attributed(expr),
            // An item applies its own (`Collector::item`).
            Kind::Item(_) => false,
            _ => original != node,
        };
        if stmt_attrs && self.pa8.is_some() && self.stmt_macro_attr(ctx, original, node, kind)? {
            return Ok(());
        }
        let ctx = if original != node && !matches!(kind, Kind::Item(_)) {
            self.attributed(ctx, original)?
        } else {
            ctx
        };
        let mark = self.mark();
        match kind {
            Kind::Item(_) => return self.item(ctx, original),
            Kind::Block {
                flavor,
                stmts,
                tail,
            } => {
                let kind = match flavor.is_coroutine() {
                    true => ScopeKind::Async,
                    false => ScopeKind::Block,
                };
                let scope = self.open(ctx, node, kind, false);
                match flavor {
                    BlockFlavor::Async | BlockFlavor::AsyncMove => {
                        self.generated_body(ctx, scope, node, DefKind::AsyncBlock);
                    }
                    BlockFlavor::Gen | BlockFlavor::GenMove => {
                        self.generated_body(ctx, scope, node, DefKind::GeneratorBlock);
                    }
                    _ => {}
                }
                let inner = Ctx { scope, ..ctx };
                // As in rustc, a braced macro call ending a block is a
                // statement macro that may define items; `m!()` there is
                // an expression.
                let mut tail_stmt = false;
                if let Some(tail) = tail.and_then(|tail| self.active(ctx.file, tail))
                    && let Kind::Macro { capture, .. } = self.ast(ctx.file).node(tail).kind
                    && self.ast(ctx.file).capture(capture).delim() == crate::tree::Delim::Brace
                    && self.stmt_macro(ctx.file, tail)
                {
                    self.krate.scopes[scope as usize].pending = true;
                    tail_stmt = true;
                }
                self.push_list(inner, stmts, Task::Expr);
                match tail.and_then(|tail| self.active(ctx.file, tail)) {
                    // The invocation is the macro node under any attributes.
                    Some(mac) if tail_stmt && self.pa8.is_some() => {
                        let tail = tail.expect("an active tail");
                        let inner = if tail != mac {
                            self.attributed(inner, tail)?
                        } else {
                            inner
                        };
                        self.push(Task::Invocation(inner, mac, InvPos::Stmts));
                    }
                    _ => self.push_opt(inner, tail),
                }
                if self.pa8.is_some() {
                    self.push(Task::Leave(self.textual));
                }
            }
            Kind::Statement { expr: inner, .. } => {
                // An attributed macro statement is still a statement macro
                // (rustc's `StmtKind::MacCall` keeps its attributes).
                if let Some(mac) = self.active(ctx.file, inner)
                    && self.stmt_macro(ctx.file, mac)
                {
                    self.krate.scopes[ctx.scope as usize].pending = true;
                    if self.pa8.is_some() {
                        let ctx = if inner != mac {
                            self.attributed(ctx, inner)?
                        } else {
                            ctx
                        };
                        self.push(Task::Invocation(ctx, mac, InvPos::Stmts));
                        self.done(mark);
                        return Ok(());
                    }
                }
                self.push(Task::Expr(ctx, inner));
            }
            Kind::Expansion { items, tail } => {
                self.push_list(ctx, items, Task::Item);
                if let Some(tail) = tail {
                    // A final macro call of statement-position output keeps
                    // statement position.
                    if let Some(mac) = self.active(ctx.file, tail)
                        && self.stmt_macro(ctx.file, mac)
                    {
                        self.push(Task::Invocation(ctx, mac, InvPos::Stmts));
                    } else {
                        self.push(Task::Expr(ctx, tail));
                    }
                }
            }
            Kind::Closure {
                is_async,
                params,
                ret,
                body,
                ..
            } => {
                let scope = self.open(ctx, node, ScopeKind::Closure, false);
                if is_async {
                    // The closure's own body and the future it returns.
                    self.generated_body(ctx, scope, node, DefKind::AsyncBlock);
                    self.generated_body(ctx, scope, node, DefKind::AsyncBlock);
                } else if original != node && self.marks_coroutine(ctx, original)? {
                    self.generated_body(ctx, scope, node, DefKind::GeneratorBlock);
                }
                let inner = Ctx { scope, ..ctx };
                self.push_list(inner, params, Task::Expr);
                self.push_opt(inner, ret);
                self.push(Task::Expr(inner, body));
            }
            Kind::Match { scrutinee, arms } => {
                self.push(Task::Expr(ctx, scrutinee));
                self.push_list(ctx, arms, Task::Arm);
            }
            Kind::If { cond, then, els } => {
                let scope = self.open(ctx, node, ScopeKind::Rib, false);
                let inner = Ctx { scope, ..ctx };
                self.push(Task::Expr(inner, cond));
                self.push(Task::Expr(inner, then));
                self.push_opt(ctx, els);
            }
            Kind::While { cond, body } => {
                let scope = self.open(ctx, node, ScopeKind::Rib, false);
                let inner = Ctx { scope, ..ctx };
                self.push(Task::Expr(inner, cond));
                self.push(Task::Expr(inner, body));
            }
            Kind::For { pat, iter, body } => {
                if self.pa8.is_some() {
                    self.push(Task::Expr(ctx, pat));
                }
                self.push(Task::Expr(ctx, iter));
                self.push(Task::ForBody(ctx, node, body));
            }
            Kind::Label { body, .. } => {
                let scope = self.open(ctx, node, ScopeKind::Rib, false);
                self.push(Task::Expr(Ctx { scope, ..ctx }, body));
            }
            Kind::Let(id) => {
                let stmt = *self.ast(ctx.file).let_stmt(id);
                if self.pa8.is_some() {
                    self.push(Task::Expr(ctx, stmt.pat));
                }
                self.push_opt(ctx, stmt.ty);
                self.push_opt(ctx, stmt.init);
                self.push_opt(ctx, stmt.els);
            }
            Kind::LetCondition { pat, value } => {
                if self.pa8.is_some() {
                    self.push(Task::Expr(ctx, pat));
                }
                self.push(Task::Expr(ctx, value));
            }
            Kind::Parameter { pat, ty } => {
                if self.pa8.is_some() {
                    self.push(Task::Expr(ctx, pat));
                }
                self.push_opt(ctx, ty);
            }
            Kind::Macro { .. } if self.pa8.is_some() => {
                let pos = match self.ast(ctx.file).macro_pos(node) {
                    Some(crate::syntax::MacroPos::Ty) => InvPos::Ty,
                    Some(crate::syntax::MacroPos::Pat) => InvPos::Pat,
                    Some(crate::syntax::MacroPos::Expr) | None => InvPos::Expr,
                };
                self.push(Task::Invocation(ctx, node, pos));
            }
            Kind::Binding { .. }
            | Kind::Pattern { .. }
            | Kind::StructPattern { .. }
            | Kind::ReferencePattern { .. }
                if self.pa8.is_some() =>
            {
                let ast = &self.krate.files[ctx.file as usize].ast;
                self.scratch.clear();
                walk::children(ast, node, &mut self.scratch);
                self.tasks
                    .extend(self.scratch.iter().map(|&child| Task::Expr(ctx, child)));
            }
            Kind::Bound { binders, value, .. } => {
                let scope = self.open(ctx, node, ScopeKind::Rib, false);
                let inner = Ctx { scope, ..ctx };
                self.push_list(inner, binders, Task::Binder);
                self.push(Task::Expr(inner, value));
            }
            Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } => {
                let inner = if has_binder {
                    let scope = self.open(ctx, node, ScopeKind::Rib, false);
                    let inner = Ctx { scope, ..ctx };
                    self.push_list(inner, binders, Task::Binder);
                    inner
                } else {
                    ctx
                };
                self.push(Task::Expr(inner, subject));
                self.push_list(inner, bounds, Task::Expr);
            }
            Kind::FunctionType(id) => {
                let ty = *self.ast(ctx.file).fn_type(id);
                let inner = if ty.has_binder {
                    let scope = self.open(ctx, node, ScopeKind::Rib, false);
                    let inner = Ctx { scope, ..ctx };
                    self.push_list(inner, ty.binders, Task::Binder);
                    inner
                } else {
                    ctx
                };
                self.push_list(inner, ty.params, Task::Expr);
                self.push_opt(inner, ty.result);
            }
            // Patterns hold no scopes; macro input is opaque.
            Kind::Binding { .. }
            | Kind::Pattern { .. }
            | Kind::StructPattern { .. }
            | Kind::ReferencePattern { .. }
            | Kind::Macro { .. } => {}
            _ if chain_head(self.ast(ctx.file), node).is_some() => self.chain(ctx, node),
            _ => {
                let ast = &self.krate.files[ctx.file as usize].ast;
                self.scratch.clear();
                walk::children(ast, node, &mut self.scratch);
                self.tasks
                    .extend(self.scratch.iter().map(|&child| Task::Expr(ctx, child)));
            }
        }
        self.done(mark);
        Ok(())
    }

    /// Pushes a left-recursive chain along its spine: the innermost
    /// operand first, then each link's other operands, innermost first.
    fn chain(&mut self, ctx: Ctx, node: NodeId) {
        let ast = &self.krate.files[ctx.file as usize].ast;
        let configured = &self.krate.files[ctx.file as usize].configured;
        let mut spine = vec![node];
        let mut head = node;
        let mut first = None;
        while let Some(left) = chain_head(ast, head) {
            let Some(left) = walk::active(ast, configured, left) else {
                break;
            };
            if chain_head(ast, left).is_none() {
                first = Some(left);
                break;
            }
            spine.push(left);
            head = left;
        }
        if let Some(first) = first {
            self.tasks.push(Task::Expr(ctx, first));
        }
        let mut children = Vec::new();
        for &link in spine.iter().rev() {
            children.clear();
            walk::children(ast, link, &mut children);
            self.tasks
                .extend(children.iter().skip(1).map(|&child| Task::Expr(ctx, child)));
        }
    }
}

/// Whether `scope` binds a generic parameter `name` in `ns`.
pub(crate) fn binds_generic(k: &Crate, scope: u32, ns: Ns, name: NameId) -> bool {
    k.binding(scope, ns, name)
        .is_some_and(|b| k.defs[b.def as usize].kind == DefKind::Generic)
}

/// A lifetime (a parameter or a `for<>` binder) cannot shadow one in
/// scope up to the enclosing item, whose own nested items start afresh.
pub(crate) fn lifetime_shadow(
    k: &Crate,
    scope_id: u32,
    name: NameId,
    file: u32,
    offset: u32,
) -> Result<(), NameError> {
    let scope = k.scopes[scope_id as usize];
    if matches!(
        scope.kind,
        ScopeKind::Item | ScopeKind::Adt | ScopeKind::Trait | ScopeKind::Impl
    ) {
        return Ok(());
    }
    let mut at = scope.parent;
    while at != NONE {
        if binds_generic(k, at, Ns::Lifetime, name) {
            let message = format!(
                "lifetime `{}` shadows a lifetime already in scope",
                k.name(name)
            );
            return Err(NameError::new(file, offset, message));
        }
        let sc = k.scopes[at as usize];
        if !matches!(
            sc.kind,
            ScopeKind::AssocItem
                | ScopeKind::Block
                | ScopeKind::Closure
                | ScopeKind::Async
                | ScopeKind::Rib
        ) {
            break;
        }
        at = sc.parent;
    }
    Ok(())
}
