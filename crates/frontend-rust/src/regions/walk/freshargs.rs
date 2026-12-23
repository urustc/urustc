//! A use's type arguments with fresh regions: type checking's arguments
//! carry the regions of whichever values they were unified with, so a
//! use reads its own, a bound region beyond the item's depth or any
//! free one a fresh variable, `'static` kept except among a method
//! call's receiver items ([`crate::types::fresh_statics`]).

use super::Walk;
use crate::names::{DefKind, NONE};
use crate::regions::graph::{Rg, Shared};
use crate::regions::rty::{self, RTy};
use crate::types::traits::Lang;
use crate::types::ty::{self, Region, TyKind};

impl Walk<'_, '_> {
    /// Type checking's type arguments `targs` with fresh regions.
    pub(super) fn fresh_list(&mut self, targs: ty::List) -> ty::List {
        self.fresh_list_with(NONE, targs, (0, 0), &mut Vec::new())
    }

    /// Whether a use of function `def` proves a trait predicate that a
    /// value may flow into: one it or its impl declares but `Copy`,
    /// `Clone` and `Sized`, or a generic trait member's own trait.
    fn proves_traits(&self, def: u32) -> bool {
        let typed = self.rx.typed;
        if def == NONE || self.rx.k.defs[def as usize].kind != DefKind::Function {
            return false;
        }
        let traits = &typed.traits;
        let declares = |def: u32| {
            traits.preds_of(def).iter().any(|p| {
                !matches!(
                    traits.lang_of(p.tref.def),
                    Some(Lang::Copy | Lang::Clone | Lang::Sized)
                )
            })
        };
        let owner = match (
            traits.impl_member.get(&def),
            typed.inherent.members.get(&def),
        ) {
            (Some(&at), _) => traits.impls[at as usize].self_def,
            (_, Some(&owner)) => owner,
            _ => NONE,
        };
        declares(def)
            || typed.fn_callables.contains_key(&def)
            || owner != NONE && (declares(owner) || typed.impl_callables.contains_key(&owner))
            || traits.member_of.contains_key(&def) && !typed.params_of(def).is_empty()
    }

    /// [`Walk::fresh_list`] of a use of `def`, `'static` regions fresh too in the plain
    /// items among the first `receiver` (a method call's receiver ones,
    /// as its use needs' slots are, [`crate::types::fresh_statics`]) but
    /// the `written` ones;
    /// the variables that replaced a `'static` pushed to `statics`.
    pub(super) fn fresh_list_with(
        &mut self,
        def: u32,
        targs: ty::List,
        (receiver, written): (usize, u32),
        statics: &mut Vec<Rg>,
    ) -> ty::List {
        let known = std::mem::replace(&mut self.result_known, false);
        let typed = self.rx.typed;
        if targs == ty::List::EMPTY {
            return targs;
        }
        let items: Vec<ty::TyId> = typed.types.list(targs).to_vec();
        let mut out = Vec::with_capacity(items.len());
        let mut proves = None;
        let member = def != NONE && typed.traits.member_of.contains_key(&def);
        // A closure argument's result another argument names before either
        // value (`G` of `f: impl FnOnce() -> G`) has that value's regions.
        for &item in &items {
            if let TyKind::Closure { id, .. } = typed.types.kind(item) {
                self.returned_closures(typed.written_signature(id));
            }
            self.future_makers(item);
        }
        // A closure argument has its environment's regions (its value's
        // once formed): a bound's outlives requirement reaches them.
        self.rx.rt.fill = true;
        self.rx.rt.fill_adts = true;
        for (at, item) in items.into_iter().enumerate() {
            let keep_static = at >= receiver
                || crate::types::writes_argument(written, at)
                || !crate::types::fresh_statics(&typed.types, item);
            // A reference, pointer or aggregate that gives a parameter its
            // type is the argument; what gives it another type, or flows
            // into an expected one or an argument of a use that proves a
            // trait, reaches it.
            let gives = match typed.types.kind(item) {
                TyKind::Reference { .. } | TyKind::Pointer { .. } => true,
                TyKind::Adt { .. } => !member,
                _ => false,
            };
            let by = match known {
                true => Shared::View,
                false if member && at == 0 => Shared::Both,
                false if gives && !*proves.get_or_insert_with(|| self.proves_traits(def)) => {
                    Shared::Both
                }
                false => Shared::Flow,
            };
            let g = &mut self.rx.g;
            let mut var = || g.shared_var(NONE, by);
            let imported = self.rx.rt.fold(
                rty::Src::Typer(&typed.types),
                item,
                0,
                &mut |r, depth| match r.as_bound() {
                    Some((d, _)) if d >= depth => rty::region(var()),
                    Some(_) => r,
                    None if keep_static && r == Region::STATIC => r,
                    None => {
                        let var = var();
                        if r == Region::STATIC {
                            statics.push(var);
                        }
                        rty::region(var)
                    }
                },
            );
            out.push(imported);
        }
        self.rx.rt.fill = false;
        self.rx.rt.fill_adts = false;
        self.rx.rt.t.intern_list(&out)
    }

    /// Annotation `template` with its `_` parts those of a value of type
    /// `from` coerced to it: a function item or closure gives a pointer's
    /// its signature's, a reference a raw pointer's its referent's.
    pub(super) fn fill_holes(&mut self, template: RTy, from: RTy) -> RTy {
        let rt = &self.rx.rt;
        let from = match (rt.kind(from), rt.kind(template)) {
            (
                TyKind::FnItem {
                    def, args, targs, ..
                },
                TyKind::Function { .. },
            ) => {
                let args = self.rx.region_args(args);
                self.rx.fn_view(def, &args, targs)
            }
            (TyKind::Closure { id, .. }, TyKind::Function { .. }) => {
                self.closure_sigs.get(&id).copied().unwrap_or(from)
            }
            (TyKind::Reference { referent, .. }, TyKind::Pointer { mutable, .. }) => {
                self.rx.rt.t.intern(TyKind::Pointer {
                    mutable,
                    pointee: referent,
                })
            }
            _ => from,
        };
        let g = &mut self.rx.g;
        let source = self.rx.rt.instantiate_all(from, &mut || g.var());
        self.rx.rt.fill(template, source)
    }
}
