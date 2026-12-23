//! The name IDs of the `--emit-expanded-crate` view (PA8).
//!
//! The view numbers a name when a walk of the finished crate first needs
//! it: the root's parse names and the builtin prelude, the module files'
//! parse names, every source `macro_rules!` definition (with the functions
//! that hold one), then the items in source order. An expansion's output
//! names its own tokens where its invocation stands, unless the invocation
//! waited: an undetermined one is named after the walk, as is an included
//! source. The session interns names as its worklist runs, so the view
//! renumbers them here.

use std::collections::BTreeMap;

use super::{Expanded, MacroKind, State};
use crate::lexer::{Lexer, Span, TokenKind};
use crate::macros::{Loc, TPiece};
use crate::names::intern::{Interner, NameId};
use crate::names::{Crate, FxMap, NONE, load, node_key, walk};
use crate::syntax::{ItemKind, Kind, NodeId};

/// The names of a view, in its order.
pub(super) struct Numbering {
    pub names: Interner,
    /// The view's ID of each of the crate's names.
    pub ids: Vec<u32>,
}

/// One step of the walk, on an explicit stack.
enum Step {
    Node(u32, NodeId),
    Name(u32, Span),
    /// The implicit `Self` of a trait or impl.
    SelfType,
    /// The name of an item around an eager builtin that waited for its
    /// arguments, which follows the walk.
    Late(u32, Span),
    /// The end of an expansion's output.
    Edge,
    /// A function's name, needed early only when its syntax defined a
    /// macro since `.2` definitions were seen.
    Holder(u32, Span, usize),
}

struct Walk<'a> {
    k: &'a Crate,
    state: &'a State,
    names: Interner,
    /// The invocations at each slot.
    slots: FxMap<u64, Vec<u32>>,
    /// The first invocation not expanded yet, as far as the walk shows.
    next: u32,
    /// The invocations the walk passed before they were expanded, with
    /// their slots.
    waiting: BTreeMap<u32, (u32, NodeId)>,
    /// The eager builtins that have invocations as arguments.
    eager: Vec<bool>,
    late: Vec<(u32, Span)>,
    /// The `include!`s the walk passed.
    included: Vec<(u32, (u32, NodeId))>,
    /// The file each `mod name;` item loads.
    bodies: FxMap<u64, u32>,
    /// The units whose parse names are in.
    parsed: Vec<bool>,
    stack: Vec<Step>,
    scratch: Vec<NodeId>,
}

/// Numbers the names of `expanded`.
pub(super) fn number(expanded: &Expanded) -> Numbering {
    let (k, state) = (&expanded.krate, &*expanded.state);
    let mut slots: FxMap<u64, Vec<u32>> = FxMap::default();
    for (id, inv) in state.invocations.iter().enumerate() {
        slots
            .entry(node_key(inv.file, inv.slot))
            .or_default()
            .push(id as u32);
    }
    let mut bodies = FxMap::default();
    for module in &k.modules {
        let Some(def) = k.defs.get(module.def as usize) else {
            continue;
        };
        if def.file != NONE && def.file != module.unit {
            bodies.insert(node_key(def.file, def.node), module.unit);
        }
    }
    let mut walk = Walk {
        k,
        state,
        names: Interner::new(),
        slots,
        next: 0,
        waiting: BTreeMap::new(),
        eager: eager(state),
        late: Vec::new(),
        included: Vec::new(),
        bodies,
        parsed: vec![false; k.files.len()],
        stack: Vec::new(),
        scratch: Vec::new(),
    };
    let known = |walk: &mut Walk, ids: std::ops::Range<usize>| {
        for id in ids {
            walk.names.intern(k.names.get(NameId(id as u32)));
        }
    };
    let prelude = state.prelude_names as usize;
    known(&mut walk, 0..prelude);
    walk.parsed[0] = true;
    walk.module_files();
    walk.definitions();
    walk.items();
    // Generic parameters follow the items, then the primitive types.
    let primitives = (k.primitives.iter())
        .map(|&def| k.defs[def as usize].name.0 as usize)
        .filter(|&id| id >= prelude)
        .fold((usize::MAX, 0), |(lo, hi), id| (lo.min(id), hi.max(id + 1)));
    let end = k.names.count();
    known(&mut walk, prelude..primitives.0.min(end));
    for &def in &k.primitives {
        walk.names.intern(k.name(k.defs[def as usize].name));
    }
    for file in 0..k.files.len() as u32 {
        walk.syntax_names(file, u32::MAX);
    }
    known(&mut walk, primitives.1..end);
    known(&mut walk, 0..end);
    let names = walk.names;
    let ids = (0..end)
        .map(|id| {
            let text = k.names.get(NameId(id as u32));
            names.find(text).map_or(NONE, |id| id.0)
        })
        .collect();
    Numbering { names, ids }
}

/// Whether each invocation is an eager builtin with an invocation among
/// its arguments, whose syntax expansion retired.
fn eager(state: &State) -> Vec<bool> {
    let mut arguments: Vec<(u32, Span)> = (state.invocations.iter())
        .filter(|inv| {
            let retired = &state.files[inv.file as usize].retired;
            retired.iter().any(|range| range.contains(&inv.slot))
        })
        .map(|inv| (inv.file, inv.original))
        .collect();
    arguments.sort_unstable_by_key(|&(file, span)| (file, span.lo));
    (state.invocations.iter())
        .map(|inv| {
            let at = arguments
                .partition_point(|&(file, span)| (file, span.lo) <= (inv.file, inv.original.lo));
            inv.rule == NONE
                && (arguments.get(at))
                    .is_some_and(|&(file, span)| file == inv.file && span.hi <= inv.original.hi)
        })
        .collect()
}

impl Walk<'_> {
    /// Whether `node` of unit `file` is the unit's own source.
    fn source(&self, file: u32, node: NodeId) -> bool {
        let at = self.k.files[file as usize].ast.node(node).span.lo;
        at < self.state.files[file as usize].src_len
    }

    fn name(&mut self, file: u32, span: Span) {
        let text = &self.k.files[file as usize].text;
        self.names.intern_ident(&text[span.range()]);
    }

    /// Schedules the children of `node` in source order.
    fn children(&mut self, file: u32, node: NodeId) {
        let mut scratch = std::mem::take(&mut self.scratch);
        scratch.clear();
        walk::children(&self.k.files[file as usize].ast, node, &mut scratch);
        let children = scratch.iter().rev().map(|&child| Step::Node(file, child));
        self.stack.extend(children);
        self.scratch = scratch;
    }

    fn active(&self, file: u32, node: NodeId) -> Option<NodeId> {
        let source = &self.k.files[file as usize];
        walk::active(&source.ast, &source.configured, node)
    }

    /// The parse names of unit `file`'s own source, once.
    fn parse_names(&mut self, file: u32) {
        if std::mem::replace(&mut self.parsed[file as usize], true) {
            return;
        }
        self.syntax_names(file, self.state.files[file as usize].src_len);
    }

    /// The parse names of unit `file` before offset `end`.
    fn syntax_names(&mut self, file: u32, end: u32) {
        let source = &self.k.files[file as usize];
        for node in source.ast.nodes() {
            if node.span.lo < end
                && let Some(name) = load::parse_name(node)
                && &source.text[name.range()] != "$crate"
            {
                self.names.intern_ident(&source.text[name.range()]);
            }
        }
    }

    /// The parse names of the module files the crate's own source loads,
    /// in module order.
    fn module_files(&mut self) {
        let mut loaded = vec![0];
        let mut at = 0;
        while let Some(&file) = loaded.get(at) {
            at += 1;
            let mut children: Vec<(u32, u32)> = (self.bodies.iter())
                .filter(|&(&key, _)| (key >> 32) as u32 == file)
                .map(|(&key, &body)| (key as u32, body))
                .collect();
            children.sort_unstable();
            for (node, body) in children {
                if self.source(file, NodeId::from_index(node)) {
                    loaded.push(body);
                }
            }
        }
        loaded.sort_unstable();
        for file in loaded {
            self.parse_names(file);
        }
    }

    /// Schedules the content of a module item.
    fn module_body(&mut self, file: u32, node: NodeId) {
        match self.bodies.get(&node_key(file, node.index())) {
            Some(&body) => {
                self.parse_names(body);
                let root = self.k.files[body as usize].ast.root();
                self.stack.push(Step::Node(body, root));
            }
            None => self.children(file, node),
        }
    }

    /// The names of the source's macro definitions, and of the functions
    /// around them.
    fn definitions(&mut self) {
        let mut seen = 0;
        self.start();
        while let Some(step) = self.stack.pop() {
            match step {
                Step::Node(file, node) => {
                    let Some(node) = self.active(file, node) else {
                        continue;
                    };
                    let ast = &self.k.files[file as usize].ast;
                    if !self.source(file, node) {
                        continue;
                    }
                    let Kind::Item(id) = ast.node(node).kind else {
                        self.children(file, node);
                        continue;
                    };
                    let item = ast.item(id);
                    match item.kind {
                        ItemKind::MacroRules(_) => {
                            seen += 1;
                            self.definition(file, node);
                        }
                        ItemKind::Module { .. } => self.module_body(file, node),
                        ItemKind::Function(_) => {
                            if let Some(name) = item.name.get() {
                                self.stack.push(Step::Holder(file, name, seen));
                            }
                            self.children(file, node);
                        }
                        _ => self.children(file, node),
                    }
                }
                Step::Holder(file, name, before) if seen > before => self.name(file, name),
                _ => {}
            }
        }
    }

    /// A `macro_rules!` definition: its name, then each rule's literal
    /// identifiers and variables and its template's unbound variables.
    fn definition(&mut self, file: u32, node: NodeId) {
        let Some(&mac) = (self.state.rules_at).get(&node_key(file, node.index())) else {
            return;
        };
        let rec = &self.state.macros[mac as usize];
        let MacroKind::Rules { pa7, .. } = rec.kind else {
            return;
        };
        self.names.intern(self.k.name(rec.name));
        let macros = &self.state.engine.macros;
        let text = &self.k.files[file as usize].text;
        let ident = |kind| matches!(kind, TokenKind::Ident | TokenKind::RawIdent);
        let (first, last) = macros.defs[pa7 as usize].rules;
        for rule in &macros.rules[first as usize..last as usize] {
            let vars = &macros.vars[rule.vars.0 as usize..rule.vars.1 as usize];
            for loc in &macros.locs[rule.matcher.0 as usize..rule.matcher.1 as usize] {
                match loc {
                    Loc::Token(token) | Loc::Sep(token) if ident(token.kind) => {
                        self.names.intern_ident(&text[token.span.range()]);
                    }
                    Loc::Var(var) => {
                        self.names.intern(self.k.name(vars[*var as usize].name));
                    }
                    _ => {}
                }
            }
            let mut dollar = false;
            for piece in &macros.template[rule.template.0 as usize..rule.template.1 as usize] {
                let TPiece::Token(token) = piece else {
                    dollar = false;
                    continue;
                };
                if dollar && ident(token.kind) {
                    self.names.intern_ident(&text[token.span.range()]);
                }
                dollar = token.kind == TokenKind::Punct(crate::lexer::Punct::Dollar);
            }
        }
    }

    fn start(&mut self) {
        let root = self.k.files[0].ast.root();
        self.stack.push(Step::Node(0, root));
    }

    /// The names of the items, with each expansion's output in place, then
    /// what the walk passed: the included sources, and the invocations
    /// that were undetermined where they stand.
    fn items(&mut self) {
        self.start();
        self.walk();
        loop {
            let included = std::mem::take(&mut self.included);
            for &(id, _) in &included {
                if let Some(unit) = self.unit(id) {
                    self.parse_names(unit);
                }
            }
            let source = !included.is_empty();
            for (id, (file, node)) in included {
                self.resume(id, file, node);
            }
            if source {
                continue;
            }
            let Some((id, (file, node))) = self.waiting.pop_first() else {
                break;
            };
            self.output(id);
            self.resume(id, file, node);
        }
        for (file, name) in std::mem::take(&mut self.late) {
            self.name(file, name);
        }
    }

    /// Walks the output of invocation `id` at slot `node`.
    fn resume(&mut self, id: u32, file: u32, node: NodeId) {
        if self.expansions(file, node, id + 1) {
            self.item(file, node);
        }
        self.walk();
    }

    fn walk(&mut self) {
        while let Some(step) = self.stack.pop() {
            match step {
                Step::Name(file, name) => self.name(file, name),
                Step::SelfType => {
                    self.names.intern("Self");
                }
                Step::Late(file, name) => self.late.push((file, name)),
                Step::Holder(..) | Step::Edge => {}
                Step::Node(file, node) => {
                    if !self.expansions(file, node, 0) {
                        continue;
                    }
                    let Some(owned) = self.active(file, node) else {
                        continue;
                    };
                    if owned == node || self.expansions(file, owned, 0) {
                        self.item(file, owned);
                    }
                }
            }
        }
    }

    /// Names the outputs of the invocations at slot `node`, from `from`
    /// on; false when one was not expanded yet.
    fn expansions(&mut self, file: u32, node: NodeId, from: u32) -> bool {
        let Some(invocations) = self.slots.get(&node_key(file, node.index())) else {
            return true;
        };
        for id in invocations.clone() {
            if id < from {
                continue;
            }
            if self.unit(id).is_some() {
                self.included.push((id, (file, node)));
                return false;
            }
            if !(self.next..id).all(|id| self.unseen(id)) {
                self.waiting.insert(id, (file, node));
                return false;
            }
            for passed in self.next..id {
                self.output(passed);
            }
            self.output(id);
            if self.eager[id as usize] {
                let around = self.stack.iter_mut().rev();
                for step in around.take_while(|step| !matches!(step, Step::Edge)) {
                    if let Step::Name(file, name) = *step {
                        *step = Step::Late(file, name);
                    }
                }
            }
            self.stack.push(Step::Edge);
        }
        true
    }

    /// Whether the walk shows nothing of invocation `id`: a builtin's
    /// output names nothing, and an eager builtin's arguments are gone.
    fn unseen(&self, id: u32) -> bool {
        let inv = &self.state.invocations[id as usize];
        let retired = &self.state.files[inv.file as usize].retired;
        inv.rule == NONE || retired.iter().any(|range| range.contains(&inv.slot))
    }

    /// The source `include!` invocation `id` copies.
    fn unit(&self, id: u32) -> Option<u32> {
        let inv = &self.state.invocations[id as usize];
        let info = &self.state.files[inv.file as usize];
        let origin = super::find_origin(info, inv.generated.lo)?;
        (inv.rule == NONE && self.state.files[origin.file as usize].template.is_some())
            .then_some(origin.file)
    }

    /// The tokens a `macro_rules!` expansion made, substituted fragments
    /// apart.
    fn output(&mut self, id: u32) {
        self.next = self.next.max(id + 1);
        let inv = &self.state.invocations[id as usize];
        if inv.rule == NONE {
            return;
        }
        let output = inv.generated;
        let info = &self.state.files[inv.file as usize];
        let first = info.metavars.partition_point(|m| m.lo < output.lo);
        let mut fragments = info.metavars[first..].iter().filter(|m| m.fragment);
        let mut fragment = fragments.next();
        let text = &self.k.files[inv.file as usize].text[..output.hi as usize];
        for token in Lexer::at(text, output.lo as usize) {
            let Ok(token) = token else {
                break;
            };
            while fragment.is_some_and(|m| m.hi <= token.span.lo) {
                fragment = fragments.next();
            }
            let spelled = &text[token.span.range()];
            if fragment.is_none_or(|m| token.span.lo < m.lo)
                && matches!(token.kind, TokenKind::Ident | TokenKind::RawIdent)
                && !matches!(spelled, "$crate" | "true" | "false")
            {
                self.names.intern_ident(spelled);
            }
        }
    }

    /// Schedules a node: an item is named after the syntax inside it, a
    /// module before.
    fn item(&mut self, file: u32, node: NodeId) {
        let ast = &self.k.files[file as usize].ast;
        let Kind::Item(id) = ast.node(node).kind else {
            return self.children(file, node);
        };
        let item = *ast.item(id);
        // A substituted `const _` is named with the definitions.
        let text = &self.k.files[file as usize].text;
        let name = (item.name.get())
            .filter(|name| self.source(file, node) || &text[name.range()] != "_")
            .map(|name| Step::Name(file, name));
        match item.kind {
            ItemKind::Module { .. } => {
                if let Some(name) = item.name.get() {
                    self.name(file, name);
                }
                self.module_body(file, node);
            }
            ItemKind::MacroRules(_) | ItemKind::Use(_) => {}
            ItemKind::ExternCrate { alias } => {
                self.stack.extend(name);
                (self.stack).extend(alias.get().map(|alias| Step::Name(file, alias)));
            }
            ItemKind::Enum { variants } => {
                for &variant in ast.list(variants).iter().rev() {
                    if let Some(variant) = self.active(file, NodeId::from_index(variant))
                        && let Kind::Variant(id) = ast.node(variant).kind
                    {
                        self.stack.push(Step::Name(file, ast.variant(id).name));
                    }
                }
                self.stack.extend(name);
                self.children(file, node);
            }
            ItemKind::Trait { .. } | ItemKind::Impl { .. } => {
                self.stack.extend(name);
                self.stack.push(Step::SelfType);
                self.children(file, node);
            }
            _ => {
                self.stack.extend(name);
                self.children(file, node);
            }
        }
    }
}
