//! Constant destruction: a constant or static initializer cannot
//! destroy a value that needs destruction.
//!
//! One explicit-stack walk per initializer visits every branch (taken or
//! not) once, as rustc's const checker sees every drop of its MIR. Each
//! evaluated expression yields its value's qualification (rustc's
//! `NeedsDrop`): a nominal type with a custom destructor, or any operand
//! of an aggregate that needs one; a repeat has its operand's; a unit
//! variant of an enum without a custom destructor needs none; a local's
//! value has its binding's current qualification; any other value whose
//! type needs destruction does. A binding's qualification is set by its
//! initialization or assignment and cleared only by a move of the whole
//! binding (a partial move keeps it, the pinned compiler's restriction);
//! branches unite.
//!
//! A named constant's value has its initializer's qualification (rustc's
//! `mir_const_qualif`, the reference's "determined based on the value
//! where possible") when the walk may look inside it: a free constant's
//! or an inherent impl's; a trait's associated constant has its type's.
//! The walk records these qualifications ([`super::Typed::const_drops`])
//! for the `const fn` check and the region check's promotion. A constant
//! named before its own walk is evaluated first, as a frame of the naming
//! walk whose errors are left to its own walk; one named again while it
//! is being evaluated (a cycle) has its type's.
//!
//! Destroying a qualified value is an error here when a value expression
//! used as a place (a field or index base, a borrow operand, an update
//! base, a destructuring or wildcard `let` initializer, a match scrutinee
//! no arm moves whole) is materialized into a temporary, destroyed at the
//! end of its statement unless it is lifetime-extended to static storage.
//! An expression statement's value, an assignment's replaced value and a
//! block's bindings are destroyed in the initializer body's flow, checked
//! with a `const fn`'s ([`crate::drops::check_const_fn_drops`]: the
//! reference's "constant evaluation cannot run destructors" at the root).
//! So is a temporary a pattern matches (a match or `if let` scrutinee or
//! one it projects, a `let` initializer bound in place). A call's result
//! is qualified by its type alone, as rustc's.
//!
//! The walk also rejects a raw pointer comparison and a pointer cast to
//! an integer (rustc's const checker: evaluation cannot know an
//! address).
//!
//! A zero-length repeat destroys its evaluated operand at once unless the
//! operand names a constant; the operand's constants are evaluated before
//! it is judged. Extension follows edition 2024: the
//! initializer, extending borrow, cast, aggregate and constructor
//! operands, and the tails and branches of extending blocks and `if`s; a
//! `let` initializer's extension ends with its block, so it is destroyed.

use super::adt::Adts;
use super::layout::Layouts;
use super::select::{Capture, PatKind};
use super::ty::{TyId, TyKind, Types};
use super::{Cx, TResult};
use crate::names::{Crate, DefKind, FxMap, NONE, Ns, ScopeKind};
use crate::syntax::{BinOp, ItemKind, Kind, NodeId, UnOp};

const DESTROY: &str = "constant expression cannot destroy this temporary";
const RUN_DESTRUCTORS: &str = "constant evaluation cannot run destructors";
const INTERIOR_ESCAPE: &str =
    "constant reference cannot escape with interior mutable allocation backing";
pub(super) const POINTER_COMPARE: &str = "pointers cannot be compared during const eval";
pub(super) const POINTER_INTEGER: &str = "pointers cannot be cast to integers during const eval";

/// The value is used as a place.
const PLACE: u8 = 1;
/// The place's temporary lives in static storage.
const EXTENDED: u8 = 2;
/// The expression is extending: a borrow here extends its operand.
const EXTENDING: u8 = 4;
/// A pattern matches the place, so its temporary outlives the bindings
/// and is destroyed in the body's flow.
const MATCHED: u8 = 8;

/// One step of the walk. Every `Expr` leaves one qualification result.
#[derive(Clone, Copy)]
enum Task {
    Expr(NodeId, u8),
    /// A value used as a place: its temporary is destroyed unless
    /// extended (the result stays the value's).
    Temp(NodeId, u8),
    /// Ands the top result (a projection of a value of a type that
    /// needs destruction or not).
    And(bool),
    /// Ors the top `n` results, and `own`.
    Or(u32, bool),
    /// Replaces the top result.
    Set(bool),
    Discard,
    Stmt(NodeId),
    /// An expression statement's value is destroyed (checked in the
    /// body's flow).
    StmtEnd,
    /// A block's bindings from `mark` end (its result stays on top).
    ScopeEnd(u32),
    /// A `let` whose initializer was evaluated.
    LetEnd(NodeId),
    /// A `let`-`else` whose initializer was evaluated: its diverging
    /// else block runs from the state after the initializer.
    LetElse(NodeId),
    /// An assignment whose value was evaluated.
    Assign(NodeId),
    IfThen(NodeId, u8),
    IfElse(NodeId, u8),
    IfJoin,
    /// A match whose scrutinee was evaluated.
    Match(NodeId, u8),
    /// A diverging block was evaluated: the state before it returns.
    Restore,
    /// Arm `at` of match record `rec`, with the scrutinee's
    /// qualification, local and place-ness, and whether every arm so far
    /// moves it whole.
    Arm(Arm),
    ArmEnd(Arm, u32),
    MatchEnd(Arm),
    /// A loop body was evaluated from the state saved on entry.
    LoopEnd(NodeId),
    /// A named constant's initializer was evaluated: its qualification is
    /// recorded and the naming walk's frame resumes.
    ConstEnd(Frame),
}

/// The walk a constant's frame interrupted ([`Task::ConstEnd`]).
#[derive(Clone, Copy)]
struct Frame {
    def: u32,
    file: u32,
    quiet: bool,
    mutable: bool,
}

#[derive(Clone, Copy)]
struct Arm {
    ctx: u8,
    rec: u32,
    at: u32,
    qualified: bool,
    local: u32,
    place: bool,
    whole: bool,
}

/// The bindings of a `let` pattern.
enum LetShape {
    /// One by-value binding of the whole value, at its node.
    Whole(u32, NodeId),
    /// A selected pattern root.
    Pattern(u32),
    Nothing,
}

/// One initializer's walk state.
#[derive(Default)]
struct Walk {
    tasks: Vec<Task>,
    results: Vec<bool>,
    /// The qualified bindings.
    qualified: Vec<u32>,
    /// Branch states.
    saved: Vec<Vec<u32>>,
    /// The bindings of open scopes and their nodes.
    declared: Vec<(u32, NodeId)>,
    /// A mutable static's initializer, whose extended temporaries may be
    /// borrowed mutably.
    mutable: bool,
    /// The constants whose values hold interior-mutable storage
    /// ([`super::layout::value_interior`]).
    interior: FxMap<u32, bool>,
    /// The file of the initializer being walked.
    file: u32,
    /// A constant's frame evaluated before its own walk: errors are its
    /// own walk's.
    quiet: bool,
    /// The constant whose qualification the expression just scheduled
    /// needs first.
    need: Option<u32>,
    /// The constants' qualifications so far; one being evaluated has its
    /// type's.
    known: FxMap<u32, bool>,
    /// The initializer being walked.
    root: Option<NodeId>,
}

impl Walk {
    fn is_qualified(&self, def: u32) -> bool {
        self.qualified.contains(&def)
    }

    fn set(&mut self, def: u32, qualified: bool) {
        self.qualified.retain(|&d| d != def);
        if qualified {
            self.qualified.push(def);
        }
    }

    fn pop(&mut self) -> bool {
        self.results.pop().expect("an evaluated expression")
    }

    /// Unites the saved state on top into the current one.
    fn unite(&mut self) {
        let other = self.saved.pop().expect("a saved branch state");
        for def in other {
            if !self.qualified.contains(&def) {
                self.qualified.push(def);
            }
        }
    }
}

impl Cx<'_> {
    /// Checks every constant and static initializer, in definition order,
    /// then every anonymous (a length or discriminant) and inline constant.
    /// Returns the qualifications of the constants the walk looks inside
    /// (see the module documentation).
    pub fn check_constant_drops(&self, layouts: &Layouts) -> TResult<FxMap<u32, bool>> {
        self.record_imported_interior(layouts);
        let mut walk = Walk::default();
        for def in self.k.own_defs() {
            let Some((file, mutable, value)) = self.initializer_of(def) else {
                continue;
            };
            let qualified = self.root_drops(layouts, &mut walk, (file, mutable, value))?;
            if self.looks_inside(def) {
                walk.known.insert(def, qualified);
            }
        }
        for anon in self.out.anon_bodies_of(self.k, &self.out.records) {
            let value = NodeId::from_index(anon.node);
            self.root_drops(layouts, &mut walk, (anon.file, false, value))?;
        }
        for site in &self.out.inline_sites {
            let value = NodeId::from_index(site.node);
            self.root_drops(layouts, &mut walk, (site.file, false, value))?;
        }
        Ok(walk.known)
    }

    /// Computes value-based interior mutability for imported free and
    /// inherent-impl constants whose decoded BodyIR templates are present,
    /// storing the table on `layouts` for both constant checking and
    /// region promotion.
    fn record_imported_interior(&self, layouts: &Layouts) {
        let mut trait_consts: FxMap<u32, ()> = FxMap::default();
        for &def in self.out.traits.member_of.keys() {
            trait_consts.insert(def, ());
        }
        for &def in self.out.traits.impl_member.keys() {
            trait_consts.insert(def, ());
        }
        for imp in &self.out.traits.impls {
            for &(_, c) in &imp.consts {
                if c != NONE {
                    trait_consts.insert(c, ());
                }
            }
        }
        let mut map: FxMap<u32, bool> = FxMap::default();
        let mut defs: Vec<u32> = self
            .out
            .template_of
            .keys()
            .copied()
            .filter(|&def| {
                self.k.defs[def as usize].kind == DefKind::Const
                    && self.k.defs[def as usize].file == NONE
                    && !trait_consts.contains_key(&def)
            })
            .collect();
        defs.sort_unstable();
        for def in defs {
            let ty = self.out.def_ty[def as usize];
            if ty == NONE || !layouts.get(ty).interior_mutable() {
                continue;
            }
            self.imported_const_interior(layouts, &trait_consts, &mut map, def);
        }
        let _ = layouts.imported_interior.set(map);
    }

    fn imported_const_interior(
        &self,
        layouts: &Layouts,
        trait_consts: &FxMap<u32, ()>,
        memo: &mut FxMap<u32, bool>,
        def: u32,
    ) -> bool {
        if let Some(&known) = memo.get(&def) {
            return known;
        }
        let ty = self.out.def_ty[def as usize];
        if ty != NONE && !layouts.get(ty).interior_mutable() {
            memo.insert(def, false);
            return false;
        }
        if trait_consts.contains_key(&def) {
            return true;
        }
        let Some(&at) = self.out.template_of.get(&def) else {
            return true;
        };
        // Guard against cycles while evaluating this constant's template.
        memo.insert(def, false);
        let result = self.template_interior(
            layouts,
            trait_consts,
            memo,
            &self.out.imported_templates[at as usize],
        );
        memo.insert(def, result);
        result
    }

    /// Monotone value-based interior-mutability check (rustc's
    /// `HasMutInterior` const-qualif) over an imported constant's BodyIR
    /// template.
    fn template_interior(
        &self,
        layouts: &Layouts,
        trait_consts: &FxMap<u32, ()>,
        memo: &mut FxMap<u32, bool>,
        t: &crate::bodies::Template,
    ) -> bool {
        use crate::bodies::{Place, Rvalue, StmtKind, Term};
        let types = &self.out.types;
        let adts = &self.out.records;
        let mut local_int = vec![false; t.locals.len()];
        let mut val_int = vec![false; t.values.len()];
        let arg_slice = |args: u32| -> &[u32] {
            let n = t.args[args as usize] as usize;
            &t.args[args as usize + 1..args as usize + 1 + n]
        };
        let place_root = |mut p: Place| -> Option<Place> {
            for _ in 0..64 {
                match p {
                    Place::Projection(idx) => p = t.projections[idx as usize].base,
                    other => return Some(other),
                }
            }
            None
        };
        let is_cell_ty = |ty: TyId| -> bool {
            matches!(
                types.kind(ty),
                TyKind::Adt { def, .. }
                    if def == self.k.library.atomic_u32
                        || (layouts.unsafe_cell != NONE && def == layouts.unsafe_cell)
            )
        };
        let mut changed = true;
        let mut pass = 0usize;
        while changed && pass <= t.locals.len() + 2 {
            changed = false;
            pass += 1;
            for b in &t.blocks {
                for s in &t.stmts[b.first as usize..b.end as usize] {
                    match s.kind {
                        StmtKind::Value(v) => {
                            if val_int[v as usize] {
                                continue;
                            }
                            let val = t.values[v as usize];
                            if val.ty == NONE || !layouts.get(val.ty).interior_mutable() {
                                continue;
                            }
                            if matches!(
                                types.kind(val.ty),
                                TyKind::Array {
                                    len_lo: 0,
                                    len_hi: 0,
                                    ..
                                }
                            ) {
                                continue;
                            }
                            let has = if is_cell_ty(val.ty) {
                                true
                            } else {
                                match val.rvalue {
                                    Rvalue::Unit
                                    | Rvalue::Scalar(_)
                                    | Rvalue::Text(_)
                                    | Rvalue::Function(_)
                                    | Rvalue::IsVariant { .. }
                                    | Rvalue::Len(_)
                                    | Rvalue::TextEq { .. }
                                    | Rvalue::Validate(_)
                                    | Rvalue::Borrow(_) => false,
                                    Rvalue::Constrain(o) | Rvalue::Reify(o) | Rvalue::Repeat(o) => {
                                        val_int[o as usize]
                                    }
                                    Rvalue::Aggregate { variant, args } => {
                                        let is_union = variant != NONE
                                            && adts.adts
                                                [adts.variants[variant as usize].adt as usize]
                                                .is_union;
                                        is_union
                                            || arg_slice(args).iter().any(|&o| val_int[o as usize])
                                    }
                                    Rvalue::Call { callee, args, .. } => {
                                        let ctor = matches!(
                                            t.values[callee as usize].rvalue,
                                            Rvalue::Function(_)
                                        ) && matches!(
                                            types.kind(t.values[callee as usize].ty),
                                            TyKind::FnItem { def, .. }
                                                if matches!(
                                                    self.k.defs[def as usize].kind,
                                                    DefKind::Constructor | DefKind::Variant
                                                )
                                        );
                                        !ctor
                                            || arg_slice(args).iter().any(|&o| val_int[o as usize])
                                    }
                                    Rvalue::Read(place) => match place_root(place) {
                                        Some(Place::Local(l)) => local_int[l as usize],
                                        Some(Place::Temporary(o)) => val_int[o as usize],
                                        _ => true,
                                    },
                                    Rvalue::Constant(cdef) => self.imported_const_interior(
                                        layouts,
                                        trait_consts,
                                        memo,
                                        cdef,
                                    ),
                                    _ => true,
                                }
                            };
                            if has {
                                val_int[v as usize] = true;
                                changed = true;
                            }
                        }
                        StmtKind::Store { place, value } => {
                            if val_int[value as usize]
                                && let Some(Place::Local(l)) = place_root(place)
                                && !local_int[l as usize]
                            {
                                local_int[l as usize] = true;
                                changed = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        t.blocks
            .iter()
            .any(|b| matches!(b.term, Term::Return(v) if val_int[v as usize]))
    }

    /// Walks the body of root `value`; its value's qualification.
    fn root_drops(
        &self,
        layouts: &Layouts,
        walk: &mut Walk,
        (file, mutable, value): (u32, bool, NodeId),
    ) -> TResult<bool> {
        walk.mutable = mutable;
        walk.file = file;
        walk.root = Some(value);
        walk.quiet = false;
        walk.tasks.clear();
        walk.results.clear();
        walk.qualified.clear();
        walk.saved.clear();
        walk.declared.clear();
        walk.tasks.push(Task::Expr(value, EXTENDING));
        self.initializer_drops(layouts, walk)?;
        Ok(walk.pop())
    }

    /// The file, mutability and initializer of constant or static `def`.
    fn initializer_of(&self, def: u32) -> Option<(u32, bool, NodeId)> {
        let d = &self.k.defs[def as usize];
        if d.file == NONE || !matches!(d.kind, DefKind::Const | DefKind::Static) {
            return None;
        }
        let (file, _, item) = self.item_of(def);
        match item.kind {
            ItemKind::Const {
                value: Some(value), ..
            } => Some((file, false, value)),
            ItemKind::Static {
                mutable,
                value: Some(value),
                ..
            } => Some((file, mutable, value)),
            _ => None,
        }
    }

    /// Whether a use of constant `def` has its initializer's
    /// qualification: a free constant's or an inherent impl's (rustc does
    /// not look inside a trait's associated constants).
    fn looks_inside(&self, def: u32) -> bool {
        let d = &self.k.defs[def as usize];
        d.kind == DefKind::Const
            && (matches!(
                self.k.scopes[d.scope as usize].kind,
                ScopeKind::Module | ScopeKind::Block
            ) || self.out.inherent.members.contains_key(&def))
            && self.initializer_of(def).is_some()
    }

    /// Interrupts the walk with a frame evaluating constant `def`'s
    /// initializer ([`Task::ConstEnd`]).
    fn enter_constant(&self, w: &mut Walk, def: u32) {
        let (file, _, value) = self.initializer_of(def).expect("a constant's initializer");
        w.known.insert(def, true);
        w.tasks.push(Task::ConstEnd(Frame {
            def,
            file: w.file,
            quiet: w.quiet,
            mutable: w.mutable,
        }));
        w.tasks.push(Task::Expr(value, EXTENDING));
        w.file = file;
        w.quiet = true;
        w.mutable = false;
    }

    /// An error at `node`, unless the walk is a constant's frame.
    fn fail(&self, w: &Walk, node: NodeId, message: &'static str) -> TResult<()> {
        if w.quiet {
            return Ok(());
        }
        Err(self.error(w.file, node, message))
    }

    /// The error of the body destroying the value at `node`, unless
    /// evaluation may run its destructor (rustc's `const_destruct`).
    fn destroyed(&self, w: &Walk, node: NodeId) -> TResult<()> {
        match !w.quiet && self.runs_destructor(w.file, node) {
            true => Ok(()),
            false => self.fail(w, node, DESTROY),
        }
    }

    /// Whether constant evaluation can destroy the value at `node`, whose
    /// type's destruction runs something.
    fn runs_destructor(&self, file: u32, node: NodeId) -> bool {
        if !self.feature(file, super::features::Feature::ConstDestruct) {
            return false;
        }
        let out = &self.out;
        let inert = |t: TyId| out.records.is_copy(&out.types, t);
        super::constdestroy::Destruct {
            types: &out.types,
            adts: &out.records,
            traits: &out.traits,
            bounded: Vec::new(),
            strict: false,
            inert: &inert,
            opened: Default::default(),
        }
        .holds(self.node_type(file, node))
    }

    /// The error of a pattern that tests text, at the constant tested or,
    /// for a literal, at its body's root.
    fn text_match(&self, w: &Walk, pat: NodeId) -> TResult<()> {
        let patterns = &self.out.patterns;
        match super::constpat::text_pattern(self.k, patterns, (w.file, pat)) {
            Some((node, literal)) if !w.quiet => {
                let ast = &self.k.files[w.file as usize].ast;
                let root = w.root.expect("the initializer being walked");
                let node = match literal {
                    true => innermost_body(ast, root, node),
                    false => node,
                };
                self.fail(w, node, super::constpat::TEXT_PATTERN)
            }
            _ => Ok(()),
        }
    }

    /// The error of a temporary at `node` a pattern matches, at the root
    /// of the body whose flow destroys it.
    fn fail_matched(&self, w: &Walk, node: NodeId) -> TResult<()> {
        let ast = &self.k.files[w.file as usize].ast;
        let root = w.root.expect("the initializer being walked");
        match !w.quiet && self.runs_destructor(w.file, node) {
            true => Ok(()),
            false => self.fail(w, innermost_body(ast, root, node), RUN_DESTRUCTORS),
        }
    }

    fn initializer_drops(&self, layouts: &Layouts, w: &mut Walk) -> TResult<()> {
        while let Some(task) = w.tasks.pop() {
            let file = w.file;
            match task {
                Task::Expr(node, ctx) => {
                    self.const_expr(layouts, file, w, node, ctx)?;
                    if let Some(def) = w.need.take() {
                        self.enter_constant(w, def);
                    }
                }
                Task::ConstEnd(frame) => {
                    let qualified = w.pop();
                    w.known.insert(frame.def, qualified);
                    w.file = frame.file;
                    w.quiet = frame.quiet;
                    w.mutable = frame.mutable;
                }
                Task::Temp(node, ctx) => {
                    let qualified = w.pop();
                    if qualified && ctx & EXTENDED == 0 && !w.quiet {
                        match ctx & MATCHED {
                            0 => self.destroyed(w, node)?,
                            _ => self.fail_matched(w, node)?,
                        }
                    }
                    w.results.push(qualified);
                }
                Task::And(typed) => {
                    let qualified = w.pop() && typed;
                    w.results.push(qualified);
                }
                Task::Or(n, own) => {
                    let mut any = own;
                    for _ in 0..n {
                        any |= w.pop();
                    }
                    w.results.push(any);
                }
                Task::Set(value) => {
                    w.pop();
                    w.results.push(value);
                }
                Task::Discard => {
                    w.pop();
                }
                Task::Stmt(node) => {
                    if let Kind::Let(id) = self.k.files[file as usize].ast.node(node).kind {
                        self.text_match(w, self.k.files[file as usize].ast.let_stmt(id).pat)?;
                    }
                    self.const_stmt(file, w, node);
                }
                Task::LetElse(node) => {
                    let Kind::Let(id) = self.k.files[file as usize].ast.node(node).kind else {
                        unreachable!("a let statement");
                    };
                    let els = self.k.files[file as usize].ast.let_stmt(id).els;
                    w.saved.push(w.qualified.clone());
                    w.tasks.push(Task::LetEnd(node));
                    w.tasks.push(Task::Restore);
                    w.tasks.push(Task::Expr(els.expect("a let-else"), 0));
                }
                // An expression statement's value is destroyed in its
                // body's flow ([`crate::drops::check_const_fn_drops`]).
                Task::StmtEnd => {
                    w.pop();
                }
                Task::ScopeEnd(mark) => self.scope_end(file, w, mark)?,
                Task::LetEnd(node) => {
                    let value = w.pop();
                    let Kind::Let(id) = self.k.files[file as usize].ast.node(node).kind else {
                        unreachable!("a let statement");
                    };
                    let pat = self.k.files[file as usize].ast.let_stmt(id).pat;
                    self.declare(layouts, file, w, pat, value);
                }
                Task::Assign(node) => self.assign_end(file, w, node)?,
                Task::IfThen(node, ctx) => {
                    w.pop();
                    let Kind::If { then, .. } = self.k.files[file as usize].ast.node(node).kind
                    else {
                        unreachable!("an if");
                    };
                    w.saved.push(w.qualified.clone());
                    w.tasks.push(Task::IfElse(node, ctx));
                    w.tasks.push(Task::Expr(then, ctx));
                }
                Task::IfElse(node, ctx) => {
                    let Kind::If { els, .. } = self.k.files[file as usize].ast.node(node).kind
                    else {
                        unreachable!("an if");
                    };
                    let before = w.saved.pop().expect("the state before the branches");
                    w.saved.push(std::mem::replace(&mut w.qualified, before));
                    w.tasks.push(Task::IfJoin);
                    match els {
                        Some(els) => w.tasks.push(Task::Expr(els, ctx)),
                        None => w.results.push(false),
                    }
                }
                Task::IfJoin => {
                    let (els, then) = (w.pop(), w.pop());
                    w.unite();
                    w.results.push(then | els);
                }
                Task::Match(node, ctx) => self.match_start(file, w, node, ctx),
                Task::Arm(arm) => self.arm_start(layouts, w, arm),
                Task::ArmEnd(arm, mark) => {
                    let value = w.pop();
                    self.scope_end(file, w, mark)?;
                    // The joined state is saved below the entry state.
                    let at = w.saved.len() - 2;
                    for &def in &w.qualified {
                        if !w.saved[at].contains(&def) {
                            w.saved[at].push(def);
                        }
                    }
                    let any = w.pop() | value;
                    w.results.push(any);
                    w.tasks.push(Task::Arm(Arm {
                        at: arm.at + 1,
                        ..arm
                    }));
                }
                Task::MatchEnd(arm) => {
                    w.saved.pop();
                    w.qualified = w.saved.pop().expect("the joined arm states");
                    if arm.qualified && !arm.place && !arm.whole && !w.quiet {
                        let rec = self.out.patterns.matches[arm.rec as usize];
                        self.fail_matched(w, NodeId::from_index(rec.scrutinee))?;
                    }
                }
                Task::Restore => {
                    w.pop();
                    w.qualified = w.saved.pop().expect("the state before the block");
                }
                Task::LoopEnd(node) => {
                    w.pop();
                    w.unite();
                    let ty = self.node_type(file, node);
                    w.results.push(ty != NONE && layouts.get(ty).needs_drop());
                }
            }
        }
        Ok(())
    }

    /// Schedules expression `node` in context `ctx`.
    fn const_expr(
        &self,
        layouts: &Layouts,
        file: u32,
        w: &mut Walk,
        node: NodeId,
        mut ctx: u8,
    ) -> TResult<()> {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let kind = ast.node(node).kind;
        if ctx & PLACE != 0 && !self.is_place_expr(file, node) {
            // A value used as a place: its temporary's operands are
            // extending when it is extended.
            w.tasks.push(Task::Temp(node, ctx));
            ctx = if ctx & EXTENDED != 0 { EXTENDING } else { 0 };
        }
        // A place's base shares its temporary scope.
        let base = PLACE | ctx & (EXTENDED | MATCHED);
        let extended = ctx & EXTENDING;
        let needs = |ty: TyId| ty != NONE && layouts.get(ty).needs_drop();
        let typed = needs(self.node_type(file, node));
        let list = |list| ast.list(list).iter().map(|&raw| NodeId::from_index(raw));
        match kind {
            Kind::Group(inner) => w.tasks.push(Task::Expr(inner, ctx)),
            Kind::Name | Kind::Path { .. } => {
                let def = self.reference(file, node, Ns::Value).unwrap_or(NONE);
                let value = match self.k.defs.get(def as usize).map(|d| d.kind) {
                    Some(DefKind::Local | DefKind::Parameter) => {
                        let qualified = w.is_qualified(def);
                        let ty = self.node_type(file, node);
                        if ctx & PLACE == 0 && !self.out.records.is_copy(&self.out.types, ty) {
                            w.set(def, false);
                        }
                        qualified
                    }
                    Some(DefKind::Constructor | DefKind::Variant) => {
                        typed && self.custom_drop(file, node)
                    }
                    // A constant first evaluated here resumes this
                    // expression (in its context, its temporary scheduled).
                    Some(DefKind::Const) if typed => match w.known.get(&def) {
                        Some(&qualified) => qualified,
                        None if self.looks_inside(def) => {
                            w.tasks.push(Task::Expr(node, ctx));
                            w.need = Some(def);
                            return Ok(());
                        }
                        None => true,
                    },
                    _ => typed,
                };
                w.results.push(value);
            }
            // A projection is qualified when its type needs destruction
            // and its base is (rustc's `in_place`).
            Kind::Field { value, .. } => {
                w.tasks.push(Task::And(typed));
                w.tasks.push(Task::Expr(value, base));
            }
            Kind::Index { value, index } => {
                w.tasks.push(Task::And(typed));
                w.tasks.push(Task::Discard);
                w.tasks.push(Task::Expr(index, 0));
                w.tasks.push(Task::Expr(value, base));
            }
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => {
                let scope = if ctx & EXTENDED != 0 { EXTENDING } else { 0 };
                w.tasks.push(Task::Set(typed));
                w.tasks.push(Task::Expr(operand, scope));
            }
            Kind::Unary {
                op: op @ (UnOp::Borrow | UnOp::BorrowMut | UnOp::RawConst | UnOp::RawMut),
                operand,
            } => {
                // A mutable borrow of a temporary extended to static
                // storage would leave mutable memory in the constant's
                // value (rustc E0764; unsizing pointer constants:
                // `const P: *mut u8 = &mut 7`).
                if op == UnOp::BorrowMut
                    && extended != 0
                    && !w.mutable
                    && self.is_temporary(file, operand)
                {
                    self.fail(w, node, super::discr::MUT_REFERENCE)?;
                }
                // So would a shared borrow of an extended temporary with
                // interior mutability (rustc E0492: `&AtomicU32::new(0)` or a
                // named constant's `&A`; a borrowed `u32` field of one is
                // frozen).
                if op == UnOp::Borrow
                    && extended != 0
                    && !w.mutable
                    && self.is_temporary(file, operand)
                    && super::layout::value_interior(
                        self.k,
                        (layouts, &self.out.types),
                        (file, operand),
                        (&|f, n| self.node_type(f, n), &|f, n| {
                            self.reference(f, n, Ns::Value)
                        }),
                        &mut w.interior,
                    )
                {
                    self.fail(w, node, INTERIOR_ESCAPE)?;
                }
                let scope = if extended != 0 {
                    EXTENDED | EXTENDING
                } else {
                    0
                };
                w.tasks.push(Task::Set(false));
                w.tasks.push(Task::Expr(operand, PLACE | scope));
            }
            Kind::Unary { operand, .. } => {
                w.tasks.push(Task::Set(typed));
                w.tasks.push(Task::Expr(operand, 0));
            }
            Kind::Binary {
                op: BinOp::Assign,
                left,
                right,
            } => {
                w.tasks.push(Task::Assign(left));
                w.tasks.push(Task::Expr(right, 0));
            }
            Kind::Binary { op, left, right } => {
                // Raw pointers compare only at run time (rustc's const
                // checker, every branch).
                if op.is_comparison()
                    && matches!(
                        self.out.types.kind(self.node_type(file, left)),
                        TyKind::Pointer { .. }
                    )
                {
                    self.fail(w, node, POINTER_COMPARE)?;
                }
                w.tasks.push(Task::Or(2, false));
                w.tasks.push(Task::Expr(right, 0));
                w.tasks.push(Task::Expr(left, 0));
            }
            Kind::Cast { value, .. } => {
                // So do pointers cast to integers.
                if super::ty::as_int(self.node_type(file, node)).is_some()
                    && matches!(
                        self.out.types.kind(self.node_type(file, value)),
                        TyKind::Pointer { .. } | TyKind::Function { .. } | TyKind::FnItem { .. }
                    )
                {
                    self.fail(w, node, POINTER_INTEGER)?;
                }
                w.tasks.push(Task::Set(typed));
                w.tasks.push(Task::Expr(value, extended));
            }
            Kind::Tuple(items) | Kind::Array(items) => {
                let items: Vec<NodeId> = list(items).collect();
                w.tasks.push(Task::Or(items.len() as u32, false));
                w.tasks
                    .extend(items.iter().rev().map(|&item| Task::Expr(item, extended)));
            }
            Kind::Call { callee, args } => {
                let ctor = self.ctor_callee(file, callee);
                let args: Vec<NodeId> = list(args).collect();
                // A call's result is qualified by its type alone (rustc's
                // `NeedsDrop` of a call), a constructor's by its operands.
                let scope = if ctor { extended } else { 0 };
                if ctor {
                    w.tasks.push(Task::Or(
                        args.len() as u32,
                        typed && self.custom_drop(file, node),
                    ));
                } else {
                    w.tasks.push(Task::Set(typed));
                    w.tasks.push(Task::Or(args.len() as u32, false));
                }
                w.tasks
                    .extend(args.iter().rev().map(|&arg| Task::Expr(arg, scope)));
            }
            Kind::MethodCall(id) => {
                let m = *ast.method(id);
                self.method_call(file, w, node, (m.receiver, m.args), typed);
            }
            Kind::GenericMethodCall { receiver, args, .. } => {
                self.method_call(file, w, node, (receiver, args), typed);
            }
            Kind::Repeat { value, .. } => {
                let empty = matches!(
                    self.out.types.kind(self.node_type(file, node)),
                    TyKind::Array {
                        len_lo: 0,
                        len_hi: 0,
                        ..
                    }
                );
                if empty && !self.names_constant(file, value) {
                    // A constant the operand names is evaluated first; this
                    // repeat resumes (in its context, as a name does).
                    let unknown = std::cell::Cell::new(None);
                    let qualified = value_needs_drop(
                        self.k,
                        (layouts, &self.out.types, &self.out.records),
                        (file, value),
                        (&|f, n| self.node_type(f, n), &|f, n| {
                            self.reference(f, n, Ns::Value)
                        }),
                        &|def| match w.known.get(&def) {
                            Some(&qualified) => qualified,
                            None => {
                                if self.looks_inside(def) {
                                    unknown.set(Some(def));
                                }
                                true
                            }
                        },
                    );
                    if let Some(def) = unknown.get() {
                        w.tasks.push(Task::Expr(node, ctx));
                        w.need = Some(def);
                        return Ok(());
                    }
                    if qualified {
                        self.destroyed(w, value)?;
                    }
                }
                // A repeat has its operand's qualification (rustc's
                // `in_rvalue`: `[N; 2]` of a drop-free constant `N`); an
                // empty one holds nothing.
                w.tasks.push(match empty {
                    true => Task::Set(false),
                    false => Task::And(typed),
                });
                w.tasks.push(Task::Expr(value, extended));
            }
            Kind::Struct { fields, base, .. } => {
                let inits: Vec<NodeId> =
                    crate::names::walk::field_inits(ast, &source.configured, fields)
                        .map(|(_, value)| value)
                        .collect();
                // An update's remaining fields are moved out of its base:
                // the base's value qualifies it (rustc's aggregate
                // operands), as the field values do.
                let own = typed && self.custom_drop(file, node);
                w.tasks.push(Task::Or(inits.len() as u32 + 1, own));
                match base {
                    Some(base) => w.tasks.push(Task::Expr(base, PLACE)),
                    None => w.results.push(false),
                }
                w.tasks
                    .extend(inits.iter().rev().map(|&value| Task::Expr(value, extended)));
            }
            Kind::Block { stmts, tail, .. } | Kind::Expansion { items: stmts, tail } => {
                w.tasks.push(Task::ScopeEnd(w.declared.len() as u32));
                match tail {
                    Some(tail) => w.tasks.push(Task::Expr(tail, ctx)),
                    None => w.tasks.push(Task::Or(0, false)),
                }
                w.tasks.extend(list(stmts).rev().map(Task::Stmt));
            }
            Kind::If { cond, .. } => {
                w.tasks.push(Task::IfThen(node, ctx));
                w.tasks.push(Task::Expr(cond, 0));
            }
            Kind::LetCondition { value, pat } => {
                self.text_match(w, pat)?;
                // The scrutinee is a place; the condition's bindings are
                // not tracked.
                w.tasks.push(Task::Set(false));
                w.tasks.push(Task::Expr(value, PLACE | MATCHED));
            }
            Kind::Match { scrutinee, arms } => {
                for arm in list(arms) {
                    self.text_match(w, arm)?;
                }
                w.tasks.push(Task::Match(node, ctx));
                let place = self.is_place_expr(file, scrutinee);
                w.tasks.push(Task::Expr(
                    scrutinee,
                    if place { PLACE | MATCHED } else { 0 },
                ));
            }
            Kind::Loop(body) | Kind::While { body, .. } => {
                w.saved.push(w.qualified.clone());
                w.tasks.push(Task::LoopEnd(node));
                w.tasks.push(Task::Expr(body, 0));
                if let Kind::While { cond, .. } = kind {
                    w.tasks.push(Task::Discard);
                    w.tasks.push(Task::Expr(cond, 0));
                }
            }
            Kind::Range {
                start: Some(start),
                end: Some(end),
                inclusive: true,
            } => {
                w.tasks.push(Task::Set(typed));
                w.tasks.push(Task::Or(2, false));
                w.tasks.push(Task::Expr(end, 0));
                w.tasks.push(Task::Expr(start, 0));
            }
            Kind::Range { start, end, .. } => {
                let count = u32::from(start.is_some()) + u32::from(end.is_some());
                let own = typed && self.custom_drop(file, node);
                w.tasks.push(Task::Or(count, own));
                if let Some(end) = end {
                    w.tasks.push(Task::Expr(end, extended));
                }
                if let Some(start) = start {
                    w.tasks.push(Task::Expr(start, extended));
                }
            }
            Kind::Attributed { .. } => {
                match crate::names::walk::active(ast, &source.configured, node) {
                    Some(owned) => w.tasks.push(Task::Expr(owned, ctx)),
                    None => w.results.push(false),
                }
            }
            // Literals and constructs outside the constant subset
            // (rejected by the evaluator) destroy nothing here.
            _ => w
                .results
                .push(typed && !matches!(kind, Kind::Literal { .. })),
        }
        Ok(())
    }

    /// Schedules method call `node` (qualified `typed` by its type, as a
    /// call): a receiver type checking borrows as is is used as a place,
    /// so a value receiver's temporary is destroyed (rustc E0493 for
    /// `[K(1)].len()`); a dereferenced or moved receiver and the
    /// arguments are operands.
    fn method_call(
        &self,
        file: u32,
        w: &mut Walk,
        node: NodeId,
        (receiver, args): (NodeId, crate::syntax::ListId),
        typed: bool,
    ) {
        let place = self.facts_at(file, node).iter().any(|&(_, fact)| {
            matches!(fact, super::Fact::Method { derefs: 0, borrow, .. } if borrow != 0)
        });
        let ast = &self.k.files[file as usize].ast;
        let args = ast.list(args);
        w.tasks.push(Task::Set(typed));
        w.tasks.push(Task::Or(args.len() as u32 + 1, false));
        w.tasks.extend(
            args.iter()
                .rev()
                .map(|&raw| Task::Expr(NodeId::from_index(raw), 0)),
        );
        w.tasks
            .push(Task::Expr(receiver, if place { PLACE } else { 0 }));
    }

    /// Schedules statement `node`.
    fn const_stmt(&self, file: u32, w: &mut Walk, node: NodeId) {
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        match ast.node(node).kind {
            Kind::Let(id) => {
                let stmt = *ast.let_stmt(id);
                let Some(init) = stmt.init else {
                    w.tasks.push(Task::LetEnd(node));
                    w.results.push(false);
                    return;
                };
                // A destructuring, by-reference or wildcard pattern binds
                // in place: an initializer value is its temporary.
                let whole = stmt.els.is_none()
                    && matches!(self.let_shape(file, stmt.pat), LetShape::Whole(..));
                let end = if stmt.els.is_some() {
                    Task::LetElse(node)
                } else {
                    Task::LetEnd(node)
                };
                w.tasks.push(end);
                // A temporary the initializer projects is destroyed with
                // the statement.
                let place = match self.is_place_expr(file, init) {
                    true => PLACE,
                    false => PLACE | MATCHED,
                };
                w.tasks
                    .push(Task::Expr(init, if whole { 0 } else { place }));
            }
            Kind::Statement { expr, .. } => {
                w.tasks.push(Task::StmtEnd);
                w.tasks.push(Task::Expr(expr, 0));
            }
            Kind::Item(_) | Kind::EmptyStatement => {}
            Kind::Attributed { .. } => {
                if let Some(owned) = crate::names::walk::active(ast, &source.configured, node) {
                    w.tasks.push(Task::Stmt(owned));
                }
            }
            _ => {
                w.tasks.push(Task::StmtEnd);
                w.tasks.push(Task::Expr(node, 0));
            }
        }
    }

    /// The bindings a `let` pattern makes.
    fn let_shape(&self, file: u32, pat: NodeId) -> LetShape {
        if let Some(root) = self.out.patterns.root(file, pat.index()) {
            let p = self.out.patterns.pats[root as usize];
            return match p.kind {
                PatKind::Bind {
                    def,
                    capture: Capture::Value,
                    sub: NONE,
                    ..
                } => LetShape::Whole(def, NodeId::from_index(p.node)),
                _ => LetShape::Pattern(root),
            };
        }
        // A plain binding has no selected pattern.
        let ast = &self.k.files[file as usize].ast;
        let mut bare = pat;
        while let Kind::Group(inner) = ast.node(bare).kind {
            bare = inner;
        }
        let key = crate::names::node_key(file, bare.index());
        match (ast.node(bare).kind, self.def_at.get(&key)) {
            (Kind::Binding { .. }, Some(&def)) => LetShape::Whole(def, bare),
            _ => LetShape::Nothing,
        }
    }

    /// Declares the bindings of `let` pattern `pat`: a whole by-value
    /// binding takes `value`'s qualification, the others their types'.
    fn declare(&self, layouts: &Layouts, file: u32, w: &mut Walk, pat: NodeId, value: bool) {
        match self.let_shape(file, pat) {
            LetShape::Whole(def, node) => {
                w.declared.push((def, node));
                w.set(def, value);
            }
            LetShape::Pattern(root) => self.declare_pat(layouts, w, root, value),
            LetShape::Nothing => {}
        }
    }

    /// Declares the bindings of selected pattern `root` over a value of
    /// qualification `source`: a by-value binding is qualified when its
    /// type needs destruction and the source is.
    fn declare_pat(&self, layouts: &Layouts, w: &mut Walk, root: u32, source: bool) {
        let patterns = &self.out.patterns;
        let mut stack = vec![root];
        while let Some(pat) = stack.pop() {
            let p = patterns.pats[pat as usize];
            match p.kind {
                PatKind::Bind {
                    def,
                    local,
                    capture,
                    sub,
                    ..
                } => {
                    let qualified = capture == Capture::Value
                        && source
                        && local != NONE
                        && layouts.get(local).needs_drop();
                    w.declared.push((def, NodeId::from_index(p.node)));
                    w.set(def, qualified);
                    if sub != NONE {
                        stack.push(sub);
                    }
                }
                PatKind::Deref { pat, .. } => stack.push(pat),
                PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                    for field in patterns.fields_of(first, end).iter().rev() {
                        stack.push(field.pat);
                    }
                }
                // Every alternative binds the same names.
                PatKind::Or { first, end } if first < end => {
                    stack.push(patterns.alts[first as usize]);
                }
                _ => {}
            }
        }
    }

    /// Ends the bindings of a scope from `mark` (their destruction is
    /// checked in the body's flow).
    fn scope_end(&self, _file: u32, w: &mut Walk, mark: u32) -> TResult<()> {
        for i in mark as usize..w.declared.len() {
            let def = w.declared[i].0;
            w.set(def, false);
        }
        w.declared.truncate(mark as usize);
        Ok(())
    }

    /// Ends an assignment to `target` once its value was evaluated: the
    /// replaced value is destroyed.
    fn assign_end(&self, file: u32, w: &mut Walk, target: NodeId) -> TResult<()> {
        let value = w.pop();
        let ast = &self.k.files[file as usize].ast;
        let mut place = target;
        let mut projected = false;
        loop {
            match ast.node(place).kind {
                Kind::Group(inner) => place = inner,
                Kind::Field { value, .. } | Kind::Index { value, .. } => {
                    projected = true;
                    place = value;
                }
                _ => break,
            }
        }
        let def = self.reference(file, place, Ns::Value).unwrap_or(NONE);
        let local = self
            .k
            .defs
            .get(def as usize)
            .is_some_and(|d| matches!(d.kind, DefKind::Local | DefKind::Parameter));
        // A replaced local's value is destroyed in the body's flow.
        if local && !projected {
            w.set(def, value);
        } else if local {
            if value {
                w.set(def, true);
            }
        } else if matches!(ast.node(place).kind, Kind::Wildcard) && value {
            self.destroyed(w, target)?;
        }
        w.results.push(false);
        Ok(())
    }

    /// Starts the arms of match `node` once its scrutinee was evaluated.
    fn match_start(&self, file: u32, w: &mut Walk, node: NodeId, ctx: u8) {
        let qualified = w.pop();
        let key = crate::names::node_key(file, node.index());
        let Some(&rec) = self.out.patterns.match_of.get(&key) else {
            w.results.push(false);
            return;
        };
        let scrutinee = NodeId::from_index(self.out.patterns.matches[rec as usize].scrutinee);
        let ast = &self.k.files[file as usize].ast;
        let mut bare = scrutinee;
        while let Kind::Group(inner) = ast.node(bare).kind {
            bare = inner;
        }
        let local = match ast.node(bare).kind {
            Kind::Name | Kind::Path { .. } => self.reference(file, bare, Ns::Value).unwrap_or(NONE),
            _ => NONE,
        };
        let place = self.is_place_expr(file, scrutinee);
        // The joined state, then the entry state.
        w.saved.push(Vec::new());
        w.saved.push(w.qualified.clone());
        w.results.push(false);
        let first = self.out.patterns.matches[rec as usize].first;
        w.tasks.push(Task::Arm(Arm {
            ctx,
            rec,
            at: first,
            qualified,
            local,
            place,
            whole: true,
        }));
    }

    /// Starts arm `arm.at` (or ends the match).
    fn arm_start(&self, layouts: &Layouts, w: &mut Walk, mut arm: Arm) {
        let end = self.out.patterns.matches[arm.rec as usize].end;
        if arm.at == end {
            w.tasks.push(Task::MatchEnd(arm));
            return;
        }
        w.qualified = w.saved.last().expect("the entry state").clone();
        let a = self.out.patterns.arms[arm.at as usize];
        let p = self.out.patterns.pats[a.pat as usize];
        let whole = matches!(
            p.kind,
            PatKind::Bind {
                capture: Capture::Value,
                sub: NONE,
                ..
            }
        );
        arm.whole &= whole;
        let mark = w.declared.len() as u32;
        if whole && arm.local != NONE {
            // The arm moves the scrutinee's local whole.
            w.set(arm.local, false);
        }
        self.declare_pat(layouts, w, a.pat, arm.qualified);
        w.tasks.push(Task::ArmEnd(arm, mark));
        w.tasks
            .push(Task::Expr(NodeId::from_index(a.value), arm.ctx));
        if a.guard != NONE {
            w.tasks.push(Task::Discard);
            w.tasks.push(Task::Expr(NodeId::from_index(a.guard), 0));
        }
    }

    fn node_type(&self, file: u32, node: NodeId) -> super::ty::TyId {
        self.out.node_types[file as usize][node.index() as usize]
    }

    /// Whether `node` is a place: a static, a binding, or a projection.
    /// Whether place operand `node` is a temporary: a value expression, or
    /// a field or index of one.
    fn is_temporary(&self, file: u32, mut node: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        loop {
            match ast.node(node).kind {
                Kind::Group(inner)
                | Kind::Field { value: inner, .. }
                | Kind::Index { value: inner, .. } => node = inner,
                _ => return !self.is_place_expr(file, node),
            }
        }
    }

    fn is_place_expr(&self, file: u32, node: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        match ast.node(node).kind {
            Kind::Name | Kind::Path { .. } => {
                self.reference(file, node, Ns::Value).is_some_and(|def| {
                    matches!(
                        self.k.defs[def as usize].kind,
                        DefKind::Static | DefKind::Local | DefKind::Parameter
                    )
                })
            }
            Kind::Field { .. }
            | Kind::Index { .. }
            | Kind::Unary {
                op: UnOp::Deref, ..
            } => true,
            Kind::Group(inner) => self.is_place_expr(file, inner),
            _ => false,
        }
    }

    /// Whether `node` (parentheses aside) names a constant item.
    fn names_constant(&self, file: u32, mut node: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        while let Kind::Group(inner) = ast.node(node).kind {
            node = inner;
        }
        matches!(ast.node(node).kind, Kind::Name | Kind::Path { .. })
            && self
                .reference(file, node, Ns::Value)
                .is_some_and(|def| self.k.defs[def as usize].kind == DefKind::Const)
    }

    /// Whether the nominal type of `node`'s value has a custom destructor.
    fn custom_drop(&self, file: u32, node: NodeId) -> bool {
        let ty = self.node_type(file, node);
        self.out
            .records
            .of_ty(&self.out.types, ty)
            .is_some_and(|adt| self.out.records.adts[adt as usize].drop != NONE)
    }
}

/// Whether the value expression `root` is qualified `NeedsDrop` (see the
/// module documentation) before it is placed or bound: rustc's
/// `in_rvalue` over its operands, for a zero-length repeat's evaluated
/// operand and a promotion candidate's temporary (rustc's
/// `validate_local`). A constructor or aggregate is qualified by a custom
/// destructor of its type or by an operand, a named constant by
/// `constant` (its recorded qualification, else its type's), and any
/// other value of a type that needs destruction is qualified.
pub fn value_needs_drop(
    k: &Crate,
    (layouts, types, adts): (&Layouts, &Types, &Adts),
    (file, root): (u32, NodeId),
    (ty_of, def_of): super::layout::NodeFacts<'_>,
    constant: &dyn Fn(u32) -> bool,
) -> bool {
    let source = &k.files[file as usize];
    let ast = &source.ast;
    let custom = |ty: TyId| {
        adts.of_ty(types, ty)
            .is_some_and(|adt| adts.adts[adt as usize].drop != NONE)
    };
    let kind_of = |node: NodeId| def_of(file, node).map(|def| (def, k.defs[def as usize].kind));
    let ctor = |mut callee: NodeId| {
        while let Kind::Group(inner) = ast.node(callee).kind {
            callee = inner;
        }
        matches!(
            kind_of(callee),
            Some((_, DefKind::Constructor | DefKind::Variant))
        )
    };
    let list = |list| ast.list(list).iter().map(|&raw| NodeId::from_index(raw));
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let ty = ty_of(file, node);
        if ty == NONE || !layouts.get(ty).needs_drop() {
            continue;
        }
        match ast.node(node).kind {
            Kind::Group(inner) => stack.push(inner),
            Kind::Block { tail, .. } | Kind::Expansion { tail, .. } => stack.extend(tail),
            Kind::If { then, els, .. } => stack.extend([Some(then), els].into_iter().flatten()),
            Kind::Tuple(items) | Kind::Array(items) => stack.extend(list(items)),
            Kind::Repeat { value, .. } => stack.push(value),
            Kind::Call { callee, args } if ctor(callee) => {
                if custom(ty) {
                    return true;
                }
                stack.extend(list(args));
            }
            Kind::Struct { fields, base, .. } => {
                if custom(ty) {
                    return true;
                }
                stack.extend(base);
                let inits = crate::names::walk::field_inits(ast, &source.configured, fields);
                stack.extend(inits.map(|(_, value)| value));
            }
            Kind::Name | Kind::Path { .. } => {
                let qualified = match kind_of(node) {
                    Some((_, DefKind::Constructor | DefKind::Variant)) => custom(ty),
                    Some((def, DefKind::Const)) => constant(def),
                    _ => true,
                };
                if qualified {
                    return true;
                }
            }
            Kind::Range {
                start,
                end,
                inclusive,
            } if !(inclusive && start.is_some() && end.is_some()) => {
                if custom(ty) {
                    return true;
                }
                stack.extend(start);
                stack.extend(end);
            }
            Kind::Attributed { .. } => {
                match crate::names::walk::active(ast, &source.configured, node) {
                    Some(owned) => stack.push(owned),
                    None => return true,
                }
            }
            _ => return true,
        }
    }
    false
}

/// The innermost body of initializer `root` holding `node`: an inline
/// constant or the initializer (read for a failure only).
fn innermost_body(ast: &crate::syntax::Ast, root: NodeId, node: NodeId) -> NodeId {
    let mut stack = vec![(root, root)];
    let mut children = Vec::new();
    while let Some((at, body)) = stack.pop() {
        if at == node {
            return body;
        }
        let body = match ast.node(at).kind {
            Kind::Block {
                flavor: crate::syntax::BlockFlavor::Const,
                ..
            } => at,
            _ => body,
        };
        children.clear();
        crate::names::walk::children(ast, at, &mut children);
        stack.extend(children.iter().map(|&child| (child, body)));
    }
    root
}
