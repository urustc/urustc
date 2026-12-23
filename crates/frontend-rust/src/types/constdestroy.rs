//! Values with a `const` destructor in the typer's evaluator (PA31).
//!
//! The evaluator runs no destructor: syntax holds no destruction
//! statements, and a template's are not elaborated before lowering. So
//! an evaluation that may owe one is outside it, and the lowering
//! machine, which runs them ([`crate::lower`]'s `constdrops`), decides an
//! initializer's value; an array length, a const argument or a
//! discriminant has no other evaluator and is an error, never the value
//! the program would have without the destructor.
//!
//! Such a value begins at its aggregate: a source body's is refused
//! there ([`Eval::construct_owned`]). A template may make one and give it
//! away (core's array guards end in `mem::forget`), so only its
//! destruction there, or its arrival in a source body, is refused. A
//! runtime-only destructor needs none of this: a constant body may not
//! run it, which the destruction checks report ([`super::constdrop`]).

use std::cell::RefCell;

use super::adt::Adts;
use super::discr::{EResult, Eval, NOT_CONSTANT, Value};
use super::traits::Traits;
use super::ty::{TyId, TyKind, Types};
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;

/// How many nested aggregates [`Destruct`] opens.
const DEPTH: u32 = 32;

/// The structural `Destruct` test of a constant body: which types its
/// evaluation can destroy.
pub struct Destruct<'a> {
    pub types: &'a Types,
    pub adts: &'a Adts,
    pub traits: &'a Traits,
    /// The types the body's `[const] Destruct` bounds name
    /// ([`super::const_destruct_params`], PA31): a parameter, or a
    /// composite (`Self: [const] Destruct`).
    pub bounded: Vec<TyId>,
    /// Whether only a type whose destruction runs nothing holds, as
    /// rustc's `needs_drop` judges it: the body's crate may run no `const`
    /// destructor and use no `[const] Destruct` bound.
    pub strict: bool,
    /// Whether a type's destruction runs nothing.
    pub inert: &'a dyn Fn(TyId) -> bool,
    /// The aggregates opened, by their arguments' answers.
    pub opened: RefCell<FxMap<(u32, Vec<bool>), bool>>,
}

/// Whether destructor `method` is a `const` impl's.
fn const_drop(traits: &Traits, method: u32) -> bool {
    traits.impl_member.get(&method).is_some_and(|&at| {
        let imp = &traits.impls[at as usize];
        traits.const_items.contains_key(&imp.self_def)
    })
}

impl Destruct<'_> {
    /// Whether evaluation can destroy a value of type `t` of the body.
    pub fn holds(&self, t: TyId) -> bool {
        self.destructs(t, None, DEPTH)
    }

    /// Whether the constant machine can destroy a value of type `t` (a
    /// template field's whose parameter `i` can when `args[i]`, else the
    /// body's): it needs no destruction, a `[const] Destruct` bound names
    /// it (a parameter, or a composite), or it is an aggregate without a
    /// custom destructor whose fields can, a tuple or array whose
    /// elements can (rustc's structural `Destruct`: core's `iter/traits/
    /// iterator.rs` `last`'s `some<T>(_: Option<T>, x: T)` under `T:
    /// [const] Destruct`). Each aggregate is opened once per pattern of
    /// its arguments' answers, to [`DEPTH`] deep.
    fn destructs(&self, t: TyId, args: Option<&[bool]>, depth: u32) -> bool {
        let types = self.types;
        if args.is_none() || !types.has_params(t) {
            if (self.inert)(t) {
                return true;
            }
            let bounded = |d: TyId| match (types.kind(d), types.kind(t)) {
                (TyKind::Param { def: a, .. }, TyKind::Param { def: b, .. }) => a == b,
                _ => d == t,
            };
            if !self.strict && self.bounded.iter().any(|&d| bounded(d)) {
                return true;
            }
        }
        if depth == 0 {
            return false;
        }
        match types.kind(t) {
            TyKind::Param { index, .. } => {
                args.is_some_and(|args| args.get(index as usize).copied().unwrap_or(false))
            }
            TyKind::Tuple(list) => types
                .list(list)
                .iter()
                .all(|&e| self.destructs(e, args, depth - 1)),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => self.destructs(elem, args, depth - 1),
            TyKind::Adt { def, targs, .. } => {
                let adts = self.adts;
                let Some(&adt) = adts.of_def.get(&def) else {
                    return false;
                };
                let a = adts.adts[adt as usize];
                // A source core's `const impl Drop` destructs in a const
                // context when its fields do (PA32 core's `array::Drain`).
                if a.drop != NONE && (self.strict || !const_drop(self.traits, a.drop)) {
                    return false;
                }
                if a.is_union || def == adts.manually_drop {
                    return true;
                }
                let inner: Vec<bool> = types
                    .list(targs)
                    .iter()
                    .map(|&x| self.destructs(x, args, depth - 1))
                    .collect();
                let key = (def, inner);
                if let Some(&known) = self.opened.borrow().get(&key) {
                    return known;
                }
                let can = (a.first..a.first + a.count).all(|v| {
                    adts.variant_fields(v)
                        .iter()
                        .all(|f| self.destructs(f.ty, Some(&key.1), depth - 1))
                });
                self.opened.borrow_mut().insert(key, can);
                can
            }
            TyKind::Reference { .. }
            | TyKind::Pointer { .. }
            | TyKind::Function { .. }
            | TyKind::FnItem { .. } => true,
            TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. }
            | TyKind::Prim(_)
            | TyKind::Never
            | TyKind::Foreign { .. } => true,
            TyKind::Projection { .. }
            | TyKind::Opaque { .. }
            | TyKind::Closure { .. }
            | TyKind::Dynamic { .. } => false,
        }
    }
}

impl Eval<'_, '_> {
    /// Whether variant `v`'s aggregate has a `const` destructor.
    fn const_destructor(&self, v: u32) -> bool {
        let adts = &self.cx.out.records;
        let drop = adts.adts[adts.variants[v as usize].adt as usize].drop;
        drop != NONE && const_drop(&self.cx.out.traits, drop)
    }

    /// Refuses variant `v`'s value, which a source body's expression
    /// `node` makes, when it has a `const` destructor.
    pub(super) fn construct_owned(&self, file: u32, node: NodeId, v: u32) -> EResult<()> {
        match self.const_destructor(v) && self.cx.destructs_const(file) {
            true => Err(self.error(file, node, NOT_CONSTANT)),
            false => Ok(()),
        }
    }

    /// Notes that a template makes variant `v`'s value.
    pub(super) fn template_owned(&self, v: u32) {
        if !self.owes.get() && self.const_destructor(v) {
            self.owes.set(true);
        }
    }

    /// Whether `def` is core's drop glue, whose written body is empty.
    pub(super) fn is_drop_glue(&self, def: u32) -> bool {
        let imported = &self.cx.k.imported;
        imported.source_role(crate::metadata::LANG_ROLE, "drop_glue") == Some(def)
    }

    /// Whether a source body of `file` that takes `values` may owe one of
    /// them a `const` destructor: its crate must run any.
    pub(super) fn takes_owned(&self, file: u32, values: &[Value]) -> bool {
        self.owes.get() && self.cx.destructs_const(file) && self.owes_destruction(values)
    }

    /// Whether one of `values`, in itself or in its parts, has a `const`
    /// destructor to run (none unless a template made one). A value inside
    /// a `ManuallyDrop`, or inside an aggregate whose own destructor is
    /// runtime only, is never destroyed with it.
    pub(super) fn owes_destruction(&self, values: &[Value]) -> bool {
        if !self.owes.get() {
            return false;
        }
        let adts = &self.cx.out.records;
        let manual = adts.of_def.get(&adts.manually_drop);
        let mut stack = values.to_vec();
        while let Some(value) = stack.pop() {
            let (first, len) = match value {
                Value::Adt(v, _) | Value::Variant(v) if self.const_destructor(v) => return true,
                Value::Tuple(first, len) | Value::Array(first, len) => (first, len),
                Value::Adt(v, first) => {
                    let variant = &adts.variants[v as usize];
                    let runtime = adts.adts[variant.adt as usize].drop != NONE;
                    if runtime || Some(&variant.adt) == manual {
                        continue;
                    }
                    (first, variant.count)
                }
                Value::Repeat(at, _) => (at, 1),
                _ => continue,
            };
            stack.extend((first..first + len).map(|at| self.get(at)));
        }
        false
    }
}
