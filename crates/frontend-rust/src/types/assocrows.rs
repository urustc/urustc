//! The associated-value rows' argument facts (PA25 constants view).
//!
//! The constants view names an associated value `instance=D:ARGS`, where
//! `ARGS` is the identity the reference's argument interner gives the
//! instance's argument list ([`crate::constants::argids`] replays that
//! numbering). This module gathers, once typing ends, the facts the
//! numbering reads (reference traces `student.tests/pa25/l213/`, evidence
//! only):
//!
//! - Each closed use reads its selected constant's instance. An inherent
//!   or free constant's items are the use's own lifetimes (its region
//!   variables) and the selected types; a trait constant's, the selected
//!   impl's types.
//! - An inherent constant whose instance names a region variable and
//!   whose initializer is a computation ([`Cx::is_computation`]) is
//!   computed from source for the use, unless every lifetime the use
//!   names is `'static` (`selected-scalar`: `const C:
//!   T::Out = { let n = T::V; n }` under `T: Pick<'a>`). The evaluation
//!   instantiates the impl's lifetimes afresh in the use's body, proves
//!   the impl's bounds there, then reads the initializer in a namespace
//!   that takes the body's regions. Its rows are the source instance and
//!   each trait constant the initializer reads, after the pattern's own
//!   instance. A folded initializer (`const C: u8 = 7`, PA20
//!   `lifetime-only`) is read without one.

use super::discr::Dep;
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, RegionRecord};
use crate::names::{DefKind, FxMap, NONE, Ns, walk};
use crate::syntax::{ItemKind, Kind, NodeId};

/// An associated-value row before numbering: its constant and argument
/// items in the reference's order (lifetimes, then types).
#[derive(Clone, Debug)]
pub struct AssocRow {
    pub def: u32,
    /// The lifetimes as [`Region::raw`] words.
    pub regions: Vec<u32>,
    pub types: Vec<TyId>,
}

/// A trait constant an evaluated initializer reads: the selected impl
/// constant, its impl's lifetime count and its type arguments.
#[derive(Clone, Debug)]
pub struct EvalRead {
    pub def: u32,
    pub lifetimes: u32,
    pub types: Vec<TyId>,
}

/// The evaluation of a lifetime-generic instance for one use.
#[derive(Clone, Debug)]
pub struct AssocEval {
    /// The use's own instance (a pattern prints it).
    pub row: AssocRow,
    pub pattern: bool,
    /// The body holding the use and the constant's initializer body, as
    /// `(file, root)`.
    pub caller: (u32, u32),
    pub initializer: (u32, u32),
    /// The lifetime arguments of each of the impl's trait bounds that has
    /// some, as raw regions over the impl's `bound(0, i)`.
    pub bounds: Vec<Vec<u32>>,
    /// The projections the constant's declared type names.
    pub projections: u32,
    pub reads: Vec<EvalRead>,
}

/// A row, or an evaluation whose rows the numbering makes.
#[derive(Clone, Debug)]
pub enum AssocEntry {
    Row(AssocRow),
    Eval(AssocEval),
}

/// The lookups the evaluation checks share, built once per view
/// (one scan each, so many evaluated uses stay linear).
struct UseIndex {
    /// Each typed use's first body `(file, root)`.
    bodies: FxMap<u64, (u32, u32)>,
    /// The `(body, region)` pairs a `region-equal` makes `'static`.
    statics: FxMap<((u32, u32), u32), ()>,
}

/// The facts of the associated-value rows.
#[derive(Default)]
pub struct AssocFacts {
    pub entries: Vec<AssocEntry>,
    /// Every typed use in typing order: its key and body `(file, root)`.
    pub uses: Vec<(u64, (u32, u32))>,
    /// Per use key, the region-erased goal its selection searched.
    pub shapes: FxMap<u64, List>,
    /// Per trait constant use selecting a lifetime-free impl's constant,
    /// the impl's arguments its selection's trial instantiates.
    pub trials: FxMap<u64, Vec<TyId>>,
}

impl Cx<'_> {
    /// The associated-value rows' facts, in first-use order.
    pub(super) fn assoc_facts(&self) -> AssocFacts {
        let pattern: FxMap<u64, ()> = self.consts.pattern_keys.iter().map(|&k| (k, ())).collect();
        let mut facts = AssocFacts {
            entries: Vec::new(),
            uses: self.consts.typed_uses().collect(),
            shapes: self.consts.shapes.clone(),
            trials: FxMap::default(),
        };
        let mut index = UseIndex {
            bodies: FxMap::default(),
            statics: FxMap::default(),
        };
        for &(key, body) in &facts.uses {
            index.bodies.entry(key).or_insert(body);
        }
        for record in &self.out.regions {
            if let RegionRecord::Equal { body, left, right } = *record
                && right == Region::STATIC.raw()
            {
                index.statics.insert((body, left), ());
            }
        }
        for (key, def, args, inst) in self.used_instances() {
            let mut types: Vec<TyId> = self.out.types.list(args).to_vec();
            let (use_def, goal) = self
                .out
                .const_uses
                .get(&key)
                .copied()
                .unwrap_or((NONE, List::EMPTY));
            let regions: Vec<u32> = match self.out.const_regions.get(&key) {
                Some(&l) if use_def == def => self.out.types.list(l).to_vec(),
                _ => Vec::new(),
            };
            self.late_bound_arguments(def, goal, &mut types);
            if use_def != def
                && let Some(super::assocconst::ConstOwner::Impl(at)) = self.const_owner(def)
                && self.out.traits.impls[at as usize].lifetimes == 0
            {
                facts.trials.insert(key, types.clone());
            }
            let row = AssocRow {
                def,
                regions,
                types,
            };
            let entry = match self.assoc_eval(&index, key, &row, inst, pattern.contains_key(&key)) {
                Some(eval) => AssocEntry::Eval(eval),
                None => AssocEntry::Row(row),
            };
            facts.entries.push(entry);
        }
        facts
    }

    /// Restores in trait constant `def`'s selected arguments `types` the
    /// late-bound regions that selection's erasure cleared, read from the
    /// use's goal `goal`: the reference certifies the impl against the
    /// goal itself, so a row's `for<'a> fn(&'a u8) -> &'a u8` stays
    /// itself (PA20 `independent-selections/local-callable-binder`). An
    /// argument the goal spells with a free region other than `'static`
    /// stays erased.
    fn late_bound_arguments(&self, def: u32, goal: List, types: &mut [TyId]) {
        use super::assocconst::ConstOwner;
        let tys = &self.out.types;
        let goal = tys.list(goal);
        // A trait default's instance is the goal; an impl constant's, the
        // impl's parameters as its header matches the goal.
        let (templates, params): (&[TyId], Vec<u32>) = match self.const_owner(def) {
            Some(ConstOwner::Impl(at)) => {
                let imp = &self.out.traits.impls[at as usize];
                let params = self.out.params_of(imp.self_def).iter();
                (tys.list(imp.tref.targs), params.map(|p| p.def).collect())
            }
            Some(ConstOwner::Trait(_)) if goal.len() == types.len() => (&[], Vec::new()),
            _ => return,
        };
        for (at, slot) in types.iter_mut().enumerate() {
            let found = match params.get(at) {
                Some(&param) => {
                    (templates.iter().zip(goal)).find_map(|(&t, &g)| param_value(tys, t, g, param))
                }
                None if params.is_empty() => Some(goal[at]),
                None => None,
            };
            let Some(found) = found.filter(|&f| f != *slot) else {
                continue;
            };
            let mut free = Vec::new();
            super::sigprobe::free_regions_of(tys, found, &mut free);
            if free.iter().all(|&r| r == Region::STATIC)
                && super::assoc::same_erased(tys, found, *slot)
            {
                *slot = found;
            }
        }
    }

    /// The evaluation use `key` of `row`'s constant (instance `inst`)
    /// runs from source, if any.
    fn assoc_eval(
        &self,
        index: &UseIndex,
        key: u64,
        row: &AssocRow,
        inst: u32,
        pattern: bool,
    ) -> Option<AssocEval> {
        let def = row.def;
        let Some(super::assocconst::ConstOwner::Inherent(owner)) = self.const_owner(def) else {
            return None;
        };
        if !row
            .regions
            .iter()
            .any(|&r| Region::from_raw(r).as_var().is_some())
        {
            return None;
        }
        let (file, _, item) = self.item_of(def);
        let ItemKind::Const {
            value: Some(value), ..
        } = item.kind
        else {
            return None;
        };
        if !self.is_computation(file, value) {
            return None;
        }
        let projections = count_projections(&self.out.types, *self.out.def_ty.get(def as usize)?);
        let caller = *index.bodies.get(&key)?;
        // Every lifetime `'static` (`S::<'static, Tag>::C`): the instance
        // is closed, read without a source computation.
        if row
            .regions
            .iter()
            .all(|&r| index.statics.contains_key(&(caller, r)))
        {
            return None;
        }
        let (from, to) = self
            .out
            .traits
            .pred_range
            .get(&owner)
            .copied()
            .unwrap_or((0, 0));
        let bounds: Vec<Vec<u32>> = self.out.traits.preds[from as usize..to as usize]
            .iter()
            .filter(|p| p.tref.args != List::EMPTY)
            .map(|p| self.out.types.list(p.tref.args).to_vec())
            .collect();

        let mut reads = Vec::new();
        for &use_key in self.consts.uses_of(def) {
            let Some(&(read_def, _)) = self.out.const_uses.get(&use_key) else {
                continue;
            };
            if !self.out.traits.member_of.contains_key(&read_def) {
                continue;
            }
            let (selected, types) = match self.consts.dep_of(inst, use_key) {
                Some(Dep::Def(d)) => (d, Vec::new()),
                Some(Dep::Inst(j)) => {
                    let (d, args) = self.consts.insts[j as usize];
                    (d, self.out.types.list(args).to_vec())
                }
                _ => continue,
            };
            let Some(&imp) = self.out.traits.impl_member.get(&selected) else {
                continue;
            };
            reads.push(EvalRead {
                def: selected,
                lifetimes: self.out.traits.impls[imp as usize].lifetimes,
                types,
            });
        }
        Some(AssocEval {
            row: row.clone(),
            pattern,
            caller,
            initializer: (file, value.index()),
            bounds,
            projections,
            reads,
        })
    }
}

impl Cx<'_> {
    /// Whether call callee `callee` names a struct or variant constructor
    /// (`W(7)` builds a value; it calls nothing).
    fn is_constructor(&self, file: u32, callee: NodeId) -> bool {
        let ctor = |d: u32| {
            matches!(
                self.k.defs[d as usize].kind,
                DefKind::Struct | DefKind::Constructor | DefKind::Variant
            )
        };
        if self.reference(file, callee, Ns::Value).is_some_and(ctor) {
            return true;
        }
        let ty = self.out.node_types[file as usize]
            .get(callee.index() as usize)
            .copied()
            .unwrap_or(NONE);
        ty != NONE && matches!(self.out.types.kind(ty), TyKind::FnItem { def, .. } if ctor(def))
    }

    /// Whether the initializer at `root` is computed from source rather
    /// than folded (reference probes `l213/w`): it has a block statement
    /// (a `let`, an expression or an item), a call or a `match`. A
    /// literal, an operator, a cast, an index or field, an `if` or a
    /// statement-free block is folded.
    fn is_computation(&self, file: u32, root: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let mut stack = vec![root];
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            match ast.node(node).kind {
                Kind::Block { stmts, .. } if !ast.list(stmts).is_empty() => return true,
                Kind::Call { callee, .. } if !self.is_constructor(file, callee) => return true,
                Kind::MethodCall(_) | Kind::Match { .. } => return true,
                Kind::Item(_) => continue,
                _ => {}
            }
            children.clear();
            walk::children(ast, node, &mut children);
            stack.extend_from_slice(&children);
        }
        false
    }
}

/// The projections type `ty` names (a projection's own arguments
/// aside).
fn count_projections(types: &super::ty::Types, ty: TyId) -> u32 {
    let mut count = 0;
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Projection { .. } => count += 1,
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e)
            | TyKind::Array { elem: e, .. } => stack.push(e),
            TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
            TyKind::Adt { targs, .. } => stack.extend_from_slice(types.list(targs)),
            _ => {}
        }
    }
    count
}

/// The part of `goal` that parameter `param` (its definition) of
/// `template` stands for, matched through constructors that bind no
/// region.
fn param_value(types: &super::ty::Types, template: TyId, goal: TyId, param: u32) -> Option<TyId> {
    let mut pairs = vec![(template, goal)];
    let zip = |x: List, y: List, pairs: &mut Vec<(TyId, TyId)>| {
        let (x, y) = (types.list(x), types.list(y));
        if x.len() == y.len() {
            pairs.extend(x.iter().copied().zip(y.iter().copied()));
        }
    };
    while let Some((a, b)) = pairs.pop() {
        match (types.kind(a), types.kind(b)) {
            (TyKind::Param { def, .. }, _) if def == param => return Some(b),
            (
                TyKind::Adt {
                    def: d, targs: x, ..
                },
                TyKind::Adt {
                    def: e, targs: y, ..
                },
            ) if d == e => zip(x, y, &mut pairs),
            (TyKind::Tuple(x), TyKind::Tuple(y)) => zip(x, y, &mut pairs),
            (TyKind::Reference { referent: x, .. }, TyKind::Reference { referent: y, .. })
            | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. })
            | (TyKind::ArrayN { elem: x, .. }, TyKind::ArrayN { elem: y, .. }) => {
                pairs.push((x, y))
            }
            _ => {}
        }
    }
    None
}
