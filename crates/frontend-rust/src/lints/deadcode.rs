//! `dead_code` (PA41), reported on request: allow by default here, warn
//! by default in rustc. The lint covers free functions, constants,
//! statics, enums and variants.
//!
//! The entry point, the items a public path of the crate names and the
//! native exports are live, and so is everything a live item names, in a
//! signature, an array length or a body; a pattern uses a constant, but
//! constructs no variant. The syntax around the items (modules, traits
//! and impls) is live, except an inherent method nothing calls, the impls
//! `#[derive]` writes, which rustc ignores but for `Default`'s, and an
//! enum's own impls while the enum is dead.
//!
//! What only items under `allow` or `expect` name is kept: it is not
//! reported, but an expectation of its own still holds, as those items'
//! own do (rustc's `ComesFromAllowExpect`). Each dead item is reported at
//! its name, in source order: a dead enum once, without its variants, an
//! item inside a dead one not at all, and never a name with a leading
//! `_`. An unnamed constant and a module are live inside a dead item too.

use super::expect::names_word;
use super::{LResult, Level, Lint, LintError, Linter};
use crate::attr::AttrKind;
use crate::names::{Crate, DefKind, FxMap, NONE, Ns, PUBLIC, ScopeKind, node_key, walk};
use crate::syntax::{Ast, ItemKind, Kind, NodeId};
use crate::types::{Fact, Typed, ty::TyKind};

/// Used by nothing.
const DEAD: u8 = 0;
/// Used by items under `allow` or `expect` alone.
const KEPT: u8 = 1;
const LIVE: u8 = 2;

/// A definition the lint covers, or an inherent method, which it follows
/// without reporting it.
struct Candidate {
    def: u32,
    file: u32,
    node: NodeId,
    /// The enum a variant belongs to, or [`NONE`]: an index of
    /// [`Marks::items`].
    parent: u32,
    method: bool,
    /// Whether it is [`DEAD`], [`KEPT`] or [`LIVE`].
    used: u8,
    /// What its syntax has been walked as.
    walked: u8,
    /// Whether live syntax holds it: not so inside a dead item, which is
    /// reported whole.
    met: bool,
}

/// The candidates and what is left to walk.
struct Marks<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    items: Vec<Candidate>,
    /// Each candidate by its syntax, `node_key(file, node)`.
    at: FxMap<u64, u32>,
    /// The impls of each enum, walked as the enum is used.
    impls: FxMap<u32, Vec<(u32, NodeId)>>,
    /// Syntax to walk: its file and node, whether it is a pattern, and
    /// what it is used as.
    work: Vec<(u32, NodeId, bool, u8)>,
}

/// Reports the crate's dead items when a level asks for them.
pub fn check(linter: &mut Linter<'_>, typed: &Typed) -> LResult<()> {
    if !linter.asks_dead_code {
        return Ok(());
    }
    let k = linter.k;
    let mut marks = Marks::collect(linter, typed);
    if marks.items.is_empty() {
        return Ok(());
    }
    marks.seed(linter)?;
    marks.run();
    let mut dead: Vec<(u32, u32, u32)> = Vec::new();
    for item in &marks.items {
        // A dead enum is reported whole.
        let hidden = match item.parent {
            NONE => !item.met,
            parent => marks.items[parent as usize].used == DEAD,
        };
        if item.used == LIVE
            || hidden
            || item.method
            || k.names.get(k.defs[item.def as usize].name).starts_with('_')
            || item.used == KEPT && linter.levels(item.def)?.level(Lint::DeadCode) != Level::Expect
        {
            continue;
        }
        let at = name_offset(&k.files[item.file as usize].ast, item.node);
        dead.push((item.file, at, item.def));
    }
    dead.sort_unstable();
    for (file, at, def) in dead {
        let levels = linter.levels(def)?;
        if levels.suppressed(Lint::DeadCode) {
            continue;
        }
        let d = k.defs[def as usize];
        let name = k.names.get(d.name);
        let message = match d.kind {
            DefKind::Variant => format!("variant `{name}` is never constructed"),
            DefKind::Enum => format!("enum `{name}` is never used"),
            DefKind::Const => format!("constant `{name}` is never used"),
            DefKind::Static => format!("static `{name}` is never used"),
            _ => format!("function `{name}` is never used"),
        };
        linter.report(&levels, Lint::DeadCode, LintError::new(file, at, message))?;
    }
    Ok(())
}

/// Whether scope `scope` is an inherent impl whose member of `access` no
/// other crate can call.
fn inherent(linter: &Linter<'_>, scope: u32, access: u32) -> bool {
    let k = linter.k;
    let Some(block) = linter.block_self(scope) else {
        return false;
    };
    let d = k.defs[block as usize];
    let ast = &k.files[d.file as usize].ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return false;
    };
    let inherent = matches!(
        ast.item(id).kind,
        ItemKind::Impl {
            trait_path: None,
            ..
        }
    );
    inherent && access != PUBLIC
}

/// Where an item's or a variant's name is written.
fn name_offset(ast: &Ast, node: NodeId) -> u32 {
    let start = ast.node(node).span.lo;
    match ast.node(node).kind {
        Kind::Item(id) => ast.item(id).name.get().map_or(start, |name| name.lo),
        Kind::Variant(id) => ast.variant(id).name.lo,
        _ => start,
    }
}

impl<'a> Marks<'a> {
    fn collect(linter: &Linter<'a>, typed: &'a Typed) -> Marks<'a> {
        let k = linter.k;
        let mut marks = Marks {
            k,
            typed,
            items: Vec::new(),
            at: FxMap::default(),
            impls: FxMap::default(),
            work: Vec::new(),
        };
        for def in k.own_defs() {
            let d = k.defs[def as usize];
            if d.file == NONE || d.node == NONE || d.scope == NONE || linter.silent_in(d.file) {
                continue;
            }
            let scope = k.scopes[d.scope as usize];
            let unnamed = d.kind == DefKind::Const && k.names.get(d.name) == "_";
            if (unnamed || d.kind == DefKind::Module) && scope.kind != ScopeKind::Module {
                let node = NodeId::from_index(d.node);
                marks.push_children(d.file, node, false, LIVE);
            }
            let mut method = false;
            let parent = match d.kind {
                DefKind::Variant if scope.owner != NONE => match marks.of(scope.owner) {
                    Some(parent) => parent,
                    None => continue,
                },
                DefKind::Function | DefKind::Const | DefKind::Static | DefKind::Enum
                    if !matches!(scope.kind, ScopeKind::Impl | ScopeKind::Trait) =>
                {
                    NONE
                }
                DefKind::Function if inherent(linter, d.scope, d.access) => {
                    method = true;
                    NONE
                }
                _ => continue,
            };
            // An unnamed constant is evaluated wherever it stands, and a
            // unit variant's value definition is its type's syntax.
            let key = node_key(d.file, d.node);
            if unnamed || marks.at.contains_key(&key) {
                continue;
            }
            marks.at.insert(key, marks.items.len() as u32);
            marks.items.push(Candidate {
                def,
                file: d.file,
                node: NodeId::from_index(d.node),
                parent,
                method,
                used: DEAD,
                walked: DEAD,
                met: false,
            });
        }
        marks
    }

    /// The candidate definition `def` is.
    fn of(&self, def: u32) -> Option<u32> {
        let d = self.k.defs.get(def as usize)?;
        self.at.get(&node_key(d.file, d.node)).copied()
    }

    /// Marks the roots, and leaves the syntax around the candidates and
    /// what `allow` and `expect` keep alive to walk.
    fn seed(&mut self, linter: &mut Linter<'_>) -> LResult<()> {
        let k = self.k;
        let mut level = vec![0; k.defs.len()];
        super::interface::exported(k, &mut level);
        let session = linter.expanded.state.config.session.as_ref();
        let entry = match session {
            Some(session) => session.program.then(|| session.entry()),
            None => Some("main"),
        };
        let root = k.modules[k.top_root() as usize].scope;
        let entry = (entry.and_then(|name| k.names.find(name)))
            .and_then(|name| k.binding(root, Ns::Value, name))
            .map(|binding| binding.def);
        for def in entry.into_iter().chain(linter.linkage.exported.clone()) {
            self.name(def, false, LIVE);
        }
        for at in 0..self.items.len() {
            let Candidate { def, file, .. } = self.items[at];
            let used = |attrs: &super::Attrs| {
                let source = &k.files[file as usize];
                let forest = source.ast.attr_forest();
                (attrs.iter()).any(|effect| {
                    matches!(effect.attr.kind, AttrKind::Normal(item)
                        if item.path.is_word(forest, &source.text, "used"))
                })
            };
            if level[def as usize] != 0
                || k.defs[def as usize].kind == DefKind::Static && used(&linter.item_attrs(def)?)
            {
                self.name(def, false, LIVE);
            } else if linter.levels(def)?.level(Lint::DeadCode) <= Level::Expect {
                self.walk_item(at, KEPT);
            }
        }
        // An exported enum's variants are its interface.
        for at in 0..self.items.len() {
            let parent = self.items[at].parent;
            if parent != NONE && level[self.items[parent as usize].def as usize] != 0 {
                self.items[at].used = LIVE;
            }
        }
        for (file, source) in k.files.iter().enumerate() {
            let file = file as u32;
            if !linter.silent_in(file) && source.ast.nodes().len() > 1 {
                self.work.push((file, source.ast.root(), false, LIVE));
            }
        }
        Ok(())
    }

    /// Marks what naming `def` uses: a variant's enum with it, and in a
    /// pattern the enum alone.
    fn name(&mut self, def: u32, pattern: bool, used: u8) {
        let Some(at) = self.of(def) else {
            return;
        };
        let parent = self.items[at as usize].parent;
        if parent != NONE {
            self.mark(parent, used);
            if pattern {
                return;
            }
        }
        self.mark(at, used);
    }

    fn mark(&mut self, at: u32, used: u8) {
        let item = &mut self.items[at as usize];
        if item.used >= used {
            return;
        }
        item.used = used;
        self.walk_item(at as usize, used);
        for (file, node) in self.impls.get(&at).cloned().unwrap_or_default() {
            self.push_children(file, node, false, used);
        }
    }

    /// Leaves candidate `at`'s own syntax to walk.
    fn walk_item(&mut self, at: usize, used: u8) {
        let item = &mut self.items[at];
        if item.walked < used {
            item.walked = used;
            let (file, node) = (item.file, item.node);
            self.push_children(file, node, false, used);
        }
    }

    fn run(&mut self) {
        while let Some((file, node, pattern, used)) = self.work.pop() {
            self.visit(file, node, pattern, used);
        }
    }

    fn visit(&mut self, file: u32, node: NodeId, pattern: bool, used: u8) {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        match ast.node(node).kind {
            Kind::Attributed { first, end, owned } => {
                if walk::is_disabled(&source.configured, node) {
                    return;
                }
                let forest = ast.attr_forest();
                let derived = (ast.attr_captures()[first as usize..end as usize].iter())
                    .any(|c| names_word(forest, &source.text, (c.first, c.after), DERIVED));
                if !derived || self.derives_default(file, owned) {
                    self.work.push((file, owned, pattern, used));
                }
                return;
            }
            Kind::Item(id) => {
                // A candidate is walked once it is live.
                if let Some(&at) = self.at.get(&node_key(file, node.index())) {
                    self.items[at as usize].met |= used == LIVE;
                    return;
                }
                match ast.item(id).kind {
                    ItemKind::Use(_) => return,
                    ItemKind::Impl { ty, .. } => {
                        let owner = self.typed.ref_of(file, ty, Ns::Type);
                        if let Some(at) = owner.and_then(|def| self.of(def)) {
                            self.impls.entry(at).or_default().push((file, node));
                            let used = self.items[at as usize].used;
                            if used != DEAD {
                                self.push_children(file, node, false, used);
                            }
                            return;
                        }
                    }
                    _ => {}
                }
            }
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } | Kind::Binding { .. } => {
                for ns in [Ns::Value, Ns::Type] {
                    if let Some(def) = self.typed.ref_of(file, node, ns) {
                        self.name(def, pattern, used);
                    }
                }
            }
            Kind::Struct { .. } | Kind::StructPattern { .. } => {
                if let Some(variant) = self.variant_at(file, node) {
                    let variant = self.typed.adts.variants[variant as usize];
                    let ty = self.typed.adts.adts[variant.adt as usize].ty;
                    if let TyKind::Adt { def, .. } = self.typed.types.kind(ty)
                        && let file = self.k.defs[def as usize].file
                        && let Some(&at) = self.at.get(&node_key(file, variant.node))
                    {
                        self.name(self.items[at as usize].def, pattern, used);
                    }
                }
            }
            Kind::MethodCall(_) | Kind::GenericMethodCall { .. } => {
                if let Some(def) = self.typed.method_callee(file, node) {
                    self.name(def, false, used);
                }
            }
            _ => {}
        }
        self.push_children(file, node, pattern, used);
    }

    /// The variant a struct expression or pattern names.
    fn variant_at(&self, file: u32, node: NodeId) -> Option<u32> {
        let key = node_key(file, node.index());
        let facts = &self.typed.facts;
        let first = facts.partition_point(|&(at, _)| at < key);
        (facts[first..].iter())
            .take_while(|&&(at, _)| at == key)
            .find_map(|&(_, fact)| match fact {
                Fact::Aggregate(variant) => Some(variant),
                _ => None,
            })
    }

    /// Whether `owned` is an impl of `Default`, whose derived body
    /// constructs the default variant.
    fn derives_default(&self, file: u32, owned: NodeId) -> bool {
        let source = &self.k.files[file as usize];
        let Kind::Item(id) = source.ast.node(owned).kind else {
            return true;
        };
        match source.ast.item(id).kind {
            ItemKind::Impl {
                trait_path: Some(path),
                ..
            } => source.text[source.ast.node(path).span.range()].ends_with("Default"),
            _ => true,
        }
    }

    /// Leaves `node`'s children to walk; the ones a pattern position
    /// holds are patterns.
    fn push_children(&mut self, file: u32, node: NodeId, pattern: bool, used: u8) {
        let ast = &self.k.files[file as usize].ast;
        let kind = ast.node(node).kind;
        let own = match kind {
            Kind::Let(id) => Some(ast.let_stmt(id).pat),
            Kind::LetCondition { pat, .. }
            | Kind::For { pat, .. }
            | Kind::Arm { pat, .. }
            | Kind::Parameter { pat, .. } => Some(pat),
            _ => None,
        };
        let mut children = Vec::new();
        walk::children(ast, node, &mut children);
        let item = matches!(kind, Kind::Block { .. } | Kind::Item(_));
        for child in children {
            let pattern = !item && (pattern || own == Some(child));
            self.work.push((file, child, pattern, used));
        }
    }
}

const DERIVED: &str = "automatically_derived";
