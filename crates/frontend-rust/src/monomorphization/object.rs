//! Trait object uses of concrete bodies.
//!
//! The walk records each body value that unsizes a concrete referent to
//! an object (a borrow of a sized place at a reference or raw pointer
//! object type), upcasts an object (a borrow of an object place at
//! another object type) or calls a trait method through an object
//! receiver. A concrete type's table for an object (deduplicated by both
//! types with their regions erased) selects each method slot's callable
//! when the unsizing body's values are walked, in slot order: an impl's
//! member (an ordinary body walked once, or the instance of a generic
//! impl's) or the trait's default body instantiated at the concrete
//! type, then the type's destructor recipe and its cleanup dependencies.
//! An upcast first demanded there then selects its target's table for
//! each table of its source ([`Walk::object_end`]).
//!
//! An object's slot order is its principal's methods, then each
//! supertrait's, in the order rustc's supertrait walk pops them from a
//! stack (each supertrait marked when pushed); a method that opts out
//! of dispatch by `where Self: Sized` has no slot.

use super::views::{App, walk};
use super::{Event, Frame, Walk};
use crate::bodies::{Place, Rvalue};
use crate::lower::LResult;
use crate::names::NONE;
use crate::types::traits::Lang;
use crate::types::ty::{List, Subst, TyId, TyKind};

/// How many impls deep a vacant slot's where-clause selection checks
/// impl conditions.
const IMPL_DEPTH: u32 = 8;

/// What a body value does with an object.
#[derive(Clone, Copy, Debug)]
pub enum ObjectUse {
    /// Unsizes a concrete referent to an object: the table
    /// ([`super::Mono::tables`]).
    Coerce(u32),
    /// Upcasts object `from` (erased) to object `to`.
    Upcast { from: TyId, to: TyId },
    /// Calls slot `slot` of object `object` (erased) through a shim.
    Virtual { object: TyId, slot: u32 },
}

/// An object's method slot: the method, its trait's application in the
/// principal's closure ([`crate::types::objcoerce::ObjectClosure`]), and
/// that application's own type arguments (regions erased, `Self` the
/// object, without it): a supertrait applied twice with different
/// arguments has a slot per application.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub method: u32,
    pub app: u32,
    pub args: List,
    /// A source core callable trait's call result (the `Output` the
    /// object writes or its principal's bounds fix), or [`NONE`].
    pub output: TyId,
}

/// A concrete type's table for an object.
#[derive(Clone, Debug)]
pub struct ObjectTable {
    /// The concrete type and the object, regions erased.
    pub concrete: TyId,
    pub object: TyId,
    /// Per slot, its method and callable symbol (a definition, or
    /// `SYM_INST + i`); [`NONE`] for none.
    pub slots: Vec<(u32, u32)>,
    /// The concrete type's destructor recipe, or [`NONE`].
    pub drop: u32,
    /// Whether its selection started.
    pub selected: bool,
}

/// A body's object uses, selected once its values are walked.
#[derive(Default)]
pub(super) struct ObjectEnd {
    /// The tables to select, in order, and the next.
    tables: Vec<u32>,
    next: usize,
    /// The current table's next slot and, once its slots are selected,
    /// its pending cleanup recipes.
    cursor: Option<(usize, Option<Vec<u32>>)>,
    /// The upcasts first demanded, in demand order.
    demands: Vec<(TyId, TyId)>,
}

/// A table entry of [`ObjectEnd::tables`] that is a constant's key: the
/// tables its value names are selected there ([`super::trace`]).
const DEFERRED: u32 = 1 << 31;

/// Moves constant initializer frame `from`'s unselected object uses
/// (with `objects`) to its user `to`, after `to`'s own, behind the mark
/// of the constant it evaluates, if any.
pub(super) fn defer_objects(from: &mut Frame, to: &mut Frame, objects: bool) {
    let key = std::mem::replace(&mut from.constant, NONE);
    let to = to.objects.get_or_insert_default();
    if key != NONE {
        to.tables.push(key | DEFERRED);
    }
    let Some(from) = objects.then(|| from.objects.take()).flatten() else {
        return;
    };
    to.tables.extend_from_slice(&from.tables[from.next..]);
    to.demands.extend_from_slice(&from.demands);
}

impl ObjectEnd {
    /// Whether every use is selected.
    pub(super) fn done(&self) -> bool {
        self.next >= self.tables.len() && self.demands.is_empty()
    }
}

impl Walk<'_> {
    /// The referent of a reference or raw pointer type `t` that is an
    /// object or a struct whose tails reach one (`storage/tails`).
    fn object_referent(&self, t: TyId) -> Option<TyId> {
        let types = &self.typed.types;
        let referent = match types.kind(t) {
            TyKind::Reference { referent, .. }
            | TyKind::Pointer {
                pointee: referent, ..
            } => referent,
            _ => return None,
        };
        let tail = match types.kind(referent) {
            // (A sized referent, the most common, ends here.)
            TyKind::Adt { .. } if !types.is_sized(referent) => {
                self.typed.adts.sized_tail(types, referent)
            }
            _ => referent,
        };
        matches!(types.kind(tail), TyKind::Dynamic { .. }).then_some(referent)
    }

    /// The types referent `source` and object-tailed referent `target`
    /// hold at the target's object: through each struct's tail
    /// parameter, the same in both. `None` when they differ there.
    fn object_pair(&self, mut source: TyId, mut target: TyId) -> Option<(TyId, TyId)> {
        let types = &self.typed.types;
        loop {
            match (types.kind(source), types.kind(target)) {
                (_, TyKind::Dynamic { .. }) => return Some((source, target)),
                (
                    TyKind::Adt {
                        def: a, targs: x, ..
                    },
                    TyKind::Adt {
                        def: b, targs: y, ..
                    },
                ) if a == b => {
                    let at = self.typed.adts.tail_param(types, a)? as usize;
                    source = *types.list(x).get(at)?;
                    target = *types.list(y).get(at)?;
                }
                _ => return None,
            }
        }
    }

    /// The type of place `place` of body `body`.
    fn mono_place_ty(&self, body: u32, place: Place) -> TyId {
        let [locals, values, _, _, projections] = self.b.ranges(body as usize);
        match place {
            Place::Local(l) => self.b.locals[locals.start + l as usize].ty,
            Place::Temporary(v) => self.b.values[values.start + v as usize].ty,
            Place::Projection(p) => self.b.projections[projections.start + p as usize].ty,
            Place::Static(_) => NONE,
        }
    }

    /// Lists the table borrow value `v` of `place` unsizes to, if it
    /// is one: selected once the body's values are walked.
    pub(super) fn object_scan(&mut self, frame: &mut Frame, v: usize, place: Place) {
        let Some(object) = self.object_referent(self.b.values[v].ty) else {
            return;
        };
        let source = self.mono_place_ty(frame.body, place);
        self.object_unsize(frame, v, object, source);
    }

    /// Lists the table raw pointer conversion value `v` of operand
    /// `operand` unsizes to, if it is one.
    pub(super) fn object_cast(&mut self, frame: &mut Frame, v: usize, operand: u32) {
        let Some(object) = self.object_referent(self.b.values[v].ty) else {
            return;
        };
        let start = self.b.bodies[frame.body as usize].values as usize;
        let source = match self
            .typed
            .types
            .kind(self.b.values[start + operand as usize].ty)
        {
            TyKind::Reference { referent, .. }
            | TyKind::Pointer {
                pointee: referent, ..
            } => referent,
            _ => return,
        };
        self.object_unsize(frame, v, object, source);
    }

    /// Lists the table struct unsizing value `v` of operand `operand`
    /// needs (`CastKind::Unsize`): its changed pointer's, reached through
    /// each struct's changed argument, or the upcast of an object pointee
    /// (`Box<dyn Error + Send + Sync>` to `Box<dyn Error>`).
    pub(super) fn object_struct_cast(&mut self, frame: &mut Frame, v: usize, operand: u32) {
        let start = self.b.bodies[frame.body as usize].values as usize;
        let (mut x, mut y) = (
            self.b.values[start + operand as usize].ty,
            self.b.values[v].ty,
        );
        loop {
            let types = &self.typed.types;
            match (types.kind(x), types.kind(y)) {
                (
                    TyKind::Adt { def, targs: a, .. },
                    TyKind::Adt {
                        def: d, targs: b, ..
                    },
                ) if def == d => {
                    // Compared erased, interning: a region-only difference
                    // is none (two objects' erased forms may not be interned
                    // yet, `Box<dyn Sub>` to `Box<dyn Base>`).
                    let (a, b) = (types.list(a).to_vec(), types.list(b).to_vec());
                    let changed = a.into_iter().zip(b).find(|&(p, q)| {
                        p != q
                            && self.typed.types.erase_regions(p)
                                != self.typed.types.erase_regions(q)
                    });
                    let Some((p, q)) = changed else {
                        return;
                    };
                    (x, y) = (p, q);
                }
                (
                    TyKind::Reference { referent: p, .. } | TyKind::Pointer { pointee: p, .. },
                    TyKind::Reference { .. } | TyKind::Pointer { .. },
                ) => {
                    if let Some(object) = self.object_referent(y) {
                        self.object_unsize(frame, v, object, p);
                        if let Some((source, object)) = self.object_pair(p, object) {
                            self.object_upcast(frame, v, source, object);
                        }
                    }
                    return;
                }
                // A changed argument that is the pointee itself: the
                // struct's pointer field names the parameter (core's
                // `NonNull<T>` in alloc's `Box<T>`, `NonNull<u8>` to
                // `NonNull<dyn Tr>`).
                (_, TyKind::Dynamic { .. }) => {
                    self.object_unsize(frame, v, y, x);
                    self.object_upcast(frame, v, x, y);
                    return;
                }
                _ => return,
            }
        }
    }

    /// Records value `v`'s unsizing of a `source` referent to `object`
    /// and lists its table, unless `source` is unsized.
    fn object_unsize(&mut self, frame: &mut Frame, v: usize, target: TyId, source: TyId) {
        if source == NONE || !self.typed.types.is_sized(source) {
            return;
        }
        let Some((source, object)) = self.object_pair(source, target) else {
            return;
        };
        let object = self.typed.types.erase_regions(object);
        let concrete = self.typed.types.erase_regions(source);
        let table = match self.out.table_of.get(&(concrete, object)) {
            Some(&t) => t,
            None => self.new_table(concrete, object),
        };
        self.out.objects.insert(v as u32, ObjectUse::Coerce(table));
        // A table listed again is skipped once selected.
        if !self.out.tables[table as usize].selected {
            frame.objects.get_or_insert_default().tables.push(table);
        }
    }

    /// Records value `v` of `frame` when it upcasts an object: a borrow
    /// or a raw pointer conversion (`upcast-raw`). An upcast first
    /// demanded is selected when the body ends.
    pub(super) fn object_visit(&mut self, frame: &mut Frame, v: usize) {
        let value = self.b.values[v];
        if !matches!(value.rvalue, Rvalue::Borrow(_) | Rvalue::Cast { .. }) {
            return;
        }
        let Some(target) = self.object_referent(value.ty) else {
            return;
        };
        let source = match value.rvalue {
            Rvalue::Borrow(place) => self.mono_place_ty(frame.body, place),
            Rvalue::Cast {
                kind: crate::types::CastKind::PointerToPointer,
                value: operand,
            } => {
                let start = self.b.bodies[frame.body as usize].values as usize;
                match self
                    .typed
                    .types
                    .kind(self.b.values[start + operand as usize].ty)
                {
                    TyKind::Reference { referent, .. }
                    | TyKind::Pointer {
                        pointee: referent, ..
                    } => referent,
                    _ => return,
                }
            }
            _ => return,
        };
        if source == NONE {
            return;
        }
        if let Some((source, object)) = self.object_pair(source, target) {
            self.object_upcast(frame, v, source, object);
        }
    }

    /// Records value `v`'s upcast of object `source` to object `target`
    /// (a supertrait's or fewer auto traits'), unless `source` is no
    /// object or they are the same once erased.
    fn object_upcast(&mut self, frame: &mut Frame, v: usize, source: TyId, target: TyId) {
        if !matches!(self.typed.types.kind(source), TyKind::Dynamic { .. }) {
            return;
        }
        let object = self.typed.types.erase_regions(target);
        let from = self.typed.types.erase_regions(source);
        if from != object {
            self.object_layout(from);
            self.object_layout(object);
            self.out
                .objects
                .insert(v as u32, ObjectUse::Upcast { from, to: object });
            // A fixed table's upcasts are views of it.
            if self.k.separate() {
                return;
            }
            let targets = self.upcasts.entry(from).or_default();
            if !targets.contains(&object) {
                targets.push(object);
                frame
                    .objects
                    .get_or_insert_default()
                    .demands
                    .push((from, object));
            }
        }
    }

    /// A new table of `(concrete, object)` with its slots unselected.
    fn new_table(&mut self, concrete: TyId, object: TyId) -> u32 {
        let t = self.out.tables.len() as u32;
        let layout = self.object_layout(object);
        let slots = layout.iter().map(|s| (s.method, NONE)).collect();
        self.out.tables.push(ObjectTable {
            concrete,
            object,
            slots,
            drop: NONE,
            selected: false,
        });
        self.out.table_of.insert((concrete, object), t);
        self.tables_of.entry(object).or_default().push(t);
        t
    }

    /// Selects the tables body `frame` ends with: those it unsizes to in
    /// first-use order, then for each upcast it first demanded (the
    /// latest first) the target's table of each table of the source (the
    /// latest first), a new one with its own upcast tables (the latest
    /// demanded first). Returns the body to walk first, if any.
    pub(super) fn object_end(&mut self, frame: &mut Frame) -> LResult<Option<Frame>> {
        let body = frame.body;
        let Frame {
            objects,
            seg,
            table_seg,
            ..
        } = frame;
        let end = objects.as_mut().expect("the body's object uses");
        loop {
            if end.next >= end.tables.len() {
                if end.demands.is_empty() {
                    end.tables = Vec::new();
                    end.next = 0;
                    return Ok(None);
                }
                let demands = std::mem::take(&mut end.demands);
                let mut tables = Vec::new();
                for &(from, to) in demands.iter().rev() {
                    let sources = self.tables_of.get(&from).cloned().unwrap_or_default();
                    for &t in sources.iter().rev() {
                        let concrete = self.out.tables[t as usize].concrete;
                        self.upcast_tables(concrete, to, &mut tables);
                    }
                }
                end.tables = tables;
                end.next = 0;
                continue;
            }
            let table = end.tables[end.next];
            if table & DEFERRED != 0 {
                self.trace(Event::Deferred(table & !DEFERRED));
                end.next += 1;
                continue;
            }
            if end.cursor.is_none() {
                if self.out.tables[table as usize].selected {
                    end.next += 1;
                    continue;
                }
                self.out.tables[table as usize].selected = true;
                end.cursor = Some((0, None));
                // Its selection is a trace segment of its own.
                *table_seg = self.begin_segment();
                self.out.trace.table_seg.insert(table, *table_seg);
            }
            let (at, pending) = end.cursor.as_mut().expect("a table cursor");
            if let Some(next) = self.table_step(body, table, at, pending)? {
                return Ok(Some(next));
            }
            self.end_segment(*seg);
            *table_seg = NONE;
            end.cursor = None;
            end.next += 1;
        }
    }

    /// Creates the table of `(concrete, object)` if new, then its upcast
    /// tables (the latest demanded first), listing the new ones.
    fn upcast_tables(&mut self, concrete: TyId, object: TyId, list: &mut Vec<u32>) {
        if self.out.table_of.contains_key(&(concrete, object)) {
            return;
        }
        list.push(self.new_table(concrete, object));
        let targets = self.upcasts.get(&object).cloned().unwrap_or_default();
        for &to in targets.iter().rev() {
            self.upcast_tables(concrete, to, list);
        }
    }

    /// Selects table `table`'s slots from `at` on, then its destructor's
    /// cleanup dependencies, until a body must be walked.
    fn table_step(
        &mut self,
        body: u32,
        table: u32,
        at: &mut usize,
        pending: &mut Option<Vec<u32>>,
    ) -> LResult<Option<Frame>> {
        if pending.is_none() {
            // An erased reference concrete is a type of its own.
            self.lay_out(self.out.tables[table as usize].concrete)?;
            let count = self.out.tables[table as usize].slots.len();
            while *at < count {
                let (sym, next) = self.slot_callable(table, *at)?;
                self.out.tables[table as usize].slots[*at].1 = sym;
                *at += 1;
                if next.is_some() {
                    return Ok(next);
                }
            }
            let concrete = self.out.tables[table as usize].concrete;
            let mut recipes = Vec::new();
            let n = self.recipe_of(concrete)?;
            if n != NONE {
                self.out.tables[table as usize].drop = n;
                recipes.push(n);
            }
            *pending = Some(recipes);
        }
        let recipes = pending.as_mut().expect("the pending recipes");
        self.cleanup_step(body, recipes)
    }

    /// The callable of slot `at` of table `table`: its symbol, and the
    /// body to walk first when it is new.
    fn slot_callable(&mut self, table: u32, at: usize) -> LResult<(u32, Option<Frame>)> {
        let ObjectTable {
            concrete, object, ..
        } = self.out.tables[table as usize];
        let Slot { method, app, .. } = self.out.layouts[&object][at];
        // A callable object's slot.
        if let Some(kind) = self.k.callable_kind(method) {
            return self.callable_slot(concrete, kind);
        }
        // So is a source core's callable trait's method; its
        // `call_once` moves the object's data out.
        let traits = &self.typed.traits;
        let lang = traits
            .member_of
            .get(&method)
            .and_then(|&t| traits.lang_of(traits.decls[t as usize].def));
        let kind = lang.and_then(crate::types::traits::Lang::callable_kind);
        if self.table_apps.0 != table {
            let apps = self.concrete_apps(concrete, object);
            self.table_apps = (table, apps);
        }
        if let Some(kind) = kind {
            if let Some(&app) = self.table_apps.1.get(app as usize) {
                let targs: Vec<TyId> = self.typed.types.list(app).to_vec();
                if let Some(slot) = self.owning_slot(method, &targs, kind)? {
                    return Ok(slot);
                }
            }
            return match kind {
                2 => self.call_once_slot(concrete),
                _ => self.callable_slot(concrete, kind),
            };
        }
        let Some(&app) = self.table_apps.1.get(app as usize) else {
            return Ok((NONE, None));
        };
        if self.vacant(method, app) {
            return Ok((NONE, None));
        }
        let targs: Vec<TyId> = self.typed.types.list(app).to_vec();
        self.member_target(method, &targs)
    }

    /// The procedure of trait member `method` at the trait's arguments
    /// `targs` (regions erased): its impl's member or default body, an
    /// instance when generic or imported, and the body to walk first;
    /// `NONE` when none is selected.
    pub(super) fn member_target(
        &mut self,
        method: u32,
        targs: &[TyId],
    ) -> LResult<(u32, Option<Frame>)> {
        let Some(template) = self.typed.def_type(method) else {
            return Ok((NONE, None));
        };
        let item = self.typed.types.subst(
            template,
            Subst {
                regions: None,
                types: targs,
            },
        );
        let item = self.typed.types.erase_regions(item);
        if let Some(body) = self.resumed_body(method, item) {
            let (i, frame) = self.generated_instance(None, body)?;
            return Ok((crate::lowered::SYM_INST + i, frame));
        }
        let resolved = self.resolve_member(item)?;
        let resolved = resolved.or_else(|| self.callable_item_member(method, item));
        let Some(resolved) = resolved else {
            return Ok((NONE, None));
        };
        let TyKind::FnItem { def, targs, .. } = self.typed.types.kind(resolved) else {
            return Ok((NONE, None));
        };
        let (sym, frame) = self.item_target(resolved, def, targs)?;
        if self.typed.callers.tracked.contains_key(&def) {
            self.out.tracked_slots.insert(sym, resolved);
        }
        Ok((sym, frame))
    }

    /// The procedure of function item type `resolved` (definition `def`
    /// over `targs`), and the body to walk first.
    fn item_target(
        &mut self,
        resolved: TyId,
        def: u32,
        targs: List,
    ) -> LResult<(u32, Option<Frame>)> {
        // An imported member's body is its provider's template: each use
        // an instance, as a call's.
        if targs == crate::types::ty::List::EMPTY
            && !self.typed.reveals_result(def)
            && !self.imported_template(def)?
        {
            let body = self.body(def)?;
            if body == NONE || self.templated(body) || self.visited[body as usize] {
                return Ok((def, None));
            }
            self.visited[body as usize] = true;
            return Ok((def, Some(Frame::new(body, NONE))));
        }
        let ident = self.id.erased(self.typed, resolved);
        if let Some(&i) = self.items.get(&ident) {
            return Ok((crate::lowered::SYM_INST + i, self.again(i)?));
        }
        let i = self.out.instances.len() as u32;
        self.out.of_type.entry(resolved).or_insert(i);
        self.items.insert(ident, i);
        let (_, next) = self.reserve(def, targs, resolved)?;
        Ok((crate::lowered::SYM_INST + i, next))
    }

    /// Whether method `method`'s own where-clauses under its trait's
    /// application `app` cannot hold: a user trait's selects no impl
    /// whose own conditions hold, a concrete type misses an auto trait's
    /// (`auto-vacant-slot`) or a built-in Copy, Clone or Sized bound on a
    /// composite subject (`object-vacant-copy-method`). Its slot is then
    /// vacant (rustc's impossible predicates).
    fn vacant(&mut self, method: u32, app: List) -> bool {
        let targs: Vec<TyId> = self.typed.types.list(app).to_vec();
        if !self.preds_hold(method, &targs, IMPL_DEPTH) {
            return true;
        }
        let Some(bounds) = self.typed.adts.fn_bounds.get(&method) else {
            return false;
        };
        let builtin = crate::types::adt::IMPL_BUILTINS;
        for (subject, flag) in bounds.clone() {
            let list = self.typed.types.intern_list(&[subject]);
            let Some(goal) = self.concrete_goal(list, &targs) else {
                continue;
            };
            let types = &self.typed.types;
            if flag & builtin != 0 && !self.typed.adts.implements(types, goal[0], flag & builtin)
                || flag & crate::types::generics::SIZED_BOUND != 0 && !types.is_sized(goal[0])
            {
                return true;
            }
        }
        false
    }

    /// Whether item `item`'s source and auto trait predicates hold under
    /// its parameters' arguments `targs` (a library trait's, or one still
    /// naming a parameter or projection, is assumed to); a source
    /// trait's selected impl's own conditions `depth` levels deep.
    fn preds_hold(&mut self, item: u32, targs: &[TyId], depth: u32) -> bool {
        let (start, end) = self
            .typed
            .traits
            .pred_range
            .get(&item)
            .copied()
            .unwrap_or((0, 0));
        for at in start..end {
            let p = self.typed.traits.preds[at as usize].tref;
            let traits = &self.typed.traits;
            let d = &self.k.defs[p.def as usize];
            let auto = traits.is_auto(p.def) || self.k.library.auto_index(p.def).is_some();
            if traits.is_equality(p.def)
                || !auto && (d.kind != crate::names::DefKind::Trait || d.file == NONE)
            {
                continue;
            }
            let Some(goal) = self.concrete_goal(p.targs, targs) else {
                continue;
            };
            let holds = match auto {
                true => match self.autos.get(&(p.def, goal[0])) {
                    Some(&holds) => holds,
                    None => {
                        let holds = self.typed.auto_holds(p.def, goal[0], 0);
                        self.autos.insert((p.def, goal[0]), holds);
                        holds
                    }
                },
                false => self.trait_holds(p.def, &goal, depth),
            };
            if !holds {
                return false;
            }
        }
        true
    }

    /// Whether source trait `def`'s concrete goal `goal` may hold: by a
    /// builtin or object candidate, or an impl whose built-in Copy and
    /// Clone parameter bounds and own predicates hold, `depth` levels deep
    /// (`impl<T: Copy> F for (T, u8)` gives no `(N, u8): F`).
    fn trait_holds(&mut self, def: u32, goal: &[TyId], depth: u32) -> bool {
        let key = (def, self.typed.types.intern_list(goal), depth);
        if let Some(&holds) = self.holds.get(&key) {
            return holds;
        }
        let holds = self.select_holds(def, goal, depth);
        self.holds.insert(key, holds);
        holds
    }

    /// [`Walk::trait_holds`] of a goal not decided before.
    fn select_holds(&mut self, def: u32, goal: &[TyId], depth: u32) -> bool {
        if !self.typed.goal_may_hold(def, goal, 0, None) {
            return false;
        }
        let Some((imp, out)) = self.typed.select_concrete(def, goal) else {
            return true;
        };
        if depth == 0 {
            return true;
        }
        let self_def = self.typed.traits.impls[imp as usize].self_def;
        let builtin = crate::types::adt::IMPL_BUILTINS;
        for (at, p) in self.typed.params_of(self_def).iter().enumerate() {
            let flag = self
                .typed
                .adts
                .param_bounds
                .get(&p.def)
                .copied()
                .unwrap_or(0)
                & builtin;
            if flag != 0
                && out
                    .get(at)
                    .is_some_and(|&t| !self.typed.adts.implements(&self.typed.types, t, flag))
            {
                return false;
            }
        }
        self.preds_hold(self_def, &out, depth - 1)
    }

    /// Types `items` under trait arguments `targs`, regions erased and
    /// normalized; `None` when one still has a parameter or projection.
    fn concrete_goal(&mut self, items: List, targs: &[TyId]) -> Option<Vec<TyId>> {
        let items: Vec<TyId> = self.typed.types.list(items).to_vec();
        let mut goal = Vec::with_capacity(items.len());
        for t in items {
            let t = self.typed.types.subst(
                t,
                Subst {
                    regions: None,
                    types: targs,
                },
            );
            let t = self.typed.types.erase_regions(t);
            let t = self.typed.normalize(t);
            if self.typed.types.has_params(t) || self.typed.types.has_projections(t) {
                return None;
            }
            goal.push(t);
        }
        Some(goal)
    }

    /// The type arguments (`Self` the concrete type) of each application
    /// of object `object`'s closure.
    fn concrete_apps(&mut self, concrete: TyId, object: TyId) -> Vec<List> {
        let Some(o) = crate::types::objcoerce::open_object(&mut self.typed.types, object) else {
            return Vec::new();
        };
        let Some(c) = self.typed.object_closures.get(&o.principal).cloned() else {
            return Vec::new();
        };
        let mut targs = vec![concrete];
        targs.extend_from_slice(o.trait_targs());
        self.typed
            .closure_apps_of(&c, &o.regions, &targs, 0)
            .iter()
            .map(|a| a.targs)
            .collect()
    }

    /// A trait application's own type arguments (`targs` without `Self`),
    /// regions erased and normalized: a slot's key.
    fn slot_args(&mut self, targs: List) -> List {
        let items: Vec<TyId> = self
            .typed
            .types
            .list(targs)
            .iter()
            .skip(1)
            .copied()
            .collect();
        let items: Vec<TyId> = items
            .into_iter()
            .map(|t| {
                let t = self.typed.types.erase_regions(t);
                match self.typed.types.has_projections(t) {
                    true => self.typed.normalize(t),
                    false => t,
                }
            })
            .collect();
        self.typed.types.intern_list(&items)
    }

    /// Object `object`'s slot layout, computed once: the methods of each
    /// application of its principal's closure, in the order rustc's
    /// supertrait walk pops them from a stack (each application marked
    /// when pushed, by trait and type arguments).
    pub(super) fn object_layout(&mut self, object: TyId) -> &[Slot] {
        if self.out.layouts.contains_key(&object) {
            return &self.out.layouts[&object];
        }
        let mut layout: Vec<Slot> = Vec::new();
        let mut views = vec![super::views::View::NONE];
        let opened = crate::types::objcoerce::open_object(&mut self.typed.types, object);
        let closure = opened
            .as_ref()
            .and_then(|o| self.typed.object_closures.get(&o.principal).cloned());
        if let (Some(o), Some(c)) = (opened, closure) {
            let mut targs = vec![object];
            targs.extend_from_slice(o.trait_targs());
            let apps = self.typed.closure_apps_of(&c, &o.regions, &targs, 0);
            let keys: Vec<List> = apps.iter().map(|a| self.slot_args(a.targs)).collect();
            let outputs = self.callable_outputs(object);
            // Its table names every method, those too that nothing else does.
            for app in &apps {
                self.typed.demand_members(app.def);
            }
            let traits = &self.typed.traits;
            let apps: Vec<App> = apps.iter().map(|a| a.def).zip(keys).collect();
            for i in walk(&apps, &c.supers, 0) {
                let (def, args) = apps[i];
                let slot = |method: u32, output: TyId| Slot {
                    method,
                    app: i as u32,
                    args,
                    output,
                };
                // A callable trait's one method is its slot.
                if self.k.callable_kind(def).is_some() {
                    layout.push(slot(def, NONE));
                }
                let output = match traits.lang_of(def).and_then(Lang::callable_kind) {
                    Some(_) => outputs.iter().find(|o| o.0 == args).map_or(NONE, |o| o.1),
                    None => NONE,
                };
                if let Some(&t) = traits.of_def.get(&def) {
                    for &m in &traits.decls[t as usize].members {
                        if !self.typed.object_optouts.contains_key(&m) {
                            layout.push(slot(m, output));
                        }
                    }
                }
            }
            if self.k.separate() {
                views = super::views::views(&apps, &c.supers, &layout);
            }
        }
        if self.k.separate() {
            self.out.views.insert(object, views);
        }
        for (at, s) in layout.iter().enumerate() {
            self.slot_of.insert((object, s.method, s.args), at as u32);
        }
        self.out.layouts.insert(object, layout);
        &self.out.layouts[&object]
    }

    /// The call results object `object`'s equalities give a source core's
    /// callable traits, each under its argument list.
    fn callable_outputs(&mut self, object: TyId) -> Vec<(List, TyId)> {
        let refs = self.typed.object_refs(object);
        let mut found = Vec::new();
        for r in refs.iter() {
            let traits = &self.typed.traits;
            let Some(&owner) = traits.assoc_of.get(&r.def) else {
                continue;
            };
            let owner = traits.decls[owner as usize].def;
            if traits.lang_of(owner) != Some(Lang::FnOnce) {
                continue;
            }
            let Some((&value, args)) = self.typed.types.list(r.targs).split_last() else {
                continue;
            };
            let args = args.to_vec();
            let args = self.typed.types.intern_list(&args);
            found.push((self.slot_args(args), self.typed.types.erase_regions(value)));
        }
        found
    }

    /// Records a trait member call value `v` whose `Self` is an object:
    /// a call through a shim of its slot.
    pub(super) fn object_call(&mut self, v: usize, item: TyId) -> LResult<bool> {
        let TyKind::FnItem { def, targs, .. } = self.typed.types.kind(item) else {
            return Ok(false);
        };
        let Some(&first) = self.typed.types.list(targs).first() else {
            return Ok(false);
        };
        if !matches!(self.typed.types.kind(first), TyKind::Dynamic { .. }) {
            return Ok(false);
        }
        let object = self.typed.types.erase_regions(first);
        self.object_layout(object);
        let args = self.slot_args(targs);
        let Some(&slot) = self.slot_of.get(&(object, def, args)) else {
            return Ok(false);
        };
        self.out
            .objects
            .insert(v as u32, ObjectUse::Virtual { object, slot });
        if !self.out.receivers.contains_key(&(object, slot))
            && let Some(receiver) = self.thin_receiver(def, targs)
        {
            self.lay_out(receiver)?;
            self.out.receivers.insert((object, slot), receiver);
        }
        Ok(true)
    }

    /// The struct by which trait method `def` takes `self` at trait
    /// arguments `targs`, with `()` for the object: every sized `Self`'s
    /// has its representation, the struct being its one pointer
    /// (rustc's `receiver_is_dispatchable`).
    fn thin_receiver(&mut self, def: u32, targs: List) -> Option<TyId> {
        let item = self.typed.def_type(def)?;
        let TyKind::FnItem { sig, .. } = self.typed.types.kind(item) else {
            return None;
        };
        let TyKind::Function { params, .. } = self.typed.types.kind(sig) else {
            return None;
        };
        let receiver = *self.typed.types.list(params).first()?;
        if !matches!(self.typed.types.kind(receiver), TyKind::Adt { .. }) {
            return None;
        }
        let mut thin = self.typed.types.list(targs).to_vec();
        thin[0] = crate::types::ty::UNIT;
        Some(self.applied(receiver, &thin))
    }
}
