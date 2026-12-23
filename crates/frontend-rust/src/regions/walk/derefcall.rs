//! A source core's overloaded dereferences
//! ([`crate::types::derefsource`]): `*w`, or a field's base without the
//! field, is the place `*deref(&w)` (`deref_mut(&mut w)`), the node's
//! method call of its operand (its `Method` fact's dereferences and
//! autoref), as an overloaded index's. The node's call value is the
//! reference; a field then dereferences the references its `AutoDeref`
//! fact counts below the referent. A builtin step of a field or index
//! base is [`Walk::auto_deref`].
//!
//! A dot call's overloaded receiver steps ([`Fact::DerefStep`]) are its
//! receiver's `deref(&place)` calls before its own autoref
//! ([`Walk::receiver_steps`]): each borrows its place with a fresh region
//! the call's signature relates to its result, whose referent is the next
//! place; their borrow regions and results are recorded apart from the
//! node's own ([`crate::regions::facts::BodyFacts::deref_steps`]).

use super::{Place, Val, Walk};
use crate::regions::graph::{Rg, STATIC};
use crate::regions::relate::Variance;
use crate::regions::rty::{self, RTy};
use crate::syntax::NodeId;
use crate::types::Fact;
use crate::types::ty::{self, TyId, TyKind};

impl Walk<'_, '_> {
    /// Whether `node` dereferences through its method call.
    pub(super) fn overloaded_deref(&self, node: NodeId) -> bool {
        self.facts(node)
            .iter()
            .any(|&(_, f)| matches!(f, Fact::Method { .. }))
    }

    /// The place `*deref(&base)` of overloaded dereference `node`; `chain`
    /// when it is in an extending borrow's place chain.
    pub(super) fn deref_call(&mut self, node: NodeId, base: NodeId, chain: bool) -> Val {
        let r = self.method_call(node, base, &[]);
        if let Some(n) = self.note(node) {
            n.value = r.ty;
            n.or_extended(chain);
        }
        match self.rx.rt.kind(r.ty) {
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => Val {
                ty: referent,
                place: self.deref_place(Place::Local, region, mutable),
            },
            _ => r,
        }
    }

    /// Field expression `node` whose base `value` dereferences through
    /// its method call: the call's place, its references below it, then
    /// the field.
    pub(super) fn field_through_deref(&mut self, node: NodeId, value: NodeId, chain: bool) -> Val {
        let mut v = self.deref_call(node, value, chain);
        let count = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::AutoDeref(count) => Some(count),
            _ => None,
        });
        for _ in 0..count.unwrap_or(0) {
            let TyKind::Reference {
                mutable,
                region,
                referent,
            } = self.rx.rt.kind(v.ty)
            else {
                break;
            };
            v = Val {
                ty: referent,
                place: self.deref_place(v.place, region, mutable),
            };
        }
        let index = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Field(index) => Some(index),
            _ => None,
        });
        Val {
            ty: self.select(node, v.ty, index),
            place: self.field_place(v.place, v.ty, index),
        }
    }

    /// The value of a field or index base after its automatic derefs (an
    /// index base's overloaded `Deref` steps first: in an extending
    /// borrow's place `chain` the first one's borrow extends the base's
    /// temporary, `&Rc::new([1, 2])[1]`).
    pub(super) fn auto_deref(&mut self, node: NodeId, value: NodeId, chain: bool) -> Val {
        self.ext_place = chain;
        let mut v = self.eval(value, None);
        if let Some((_, stepped)) = self.receiver_steps(node, v) {
            v = stepped;
            if let Some(n) = self.note(node) {
                n.or_extended(chain);
            }
        }
        let count = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::AutoDeref(count) => Some(count),
            _ => None,
        });
        for _ in 0..count.unwrap_or(0) {
            if let Some(pointee) = self.boxed_value(v) {
                v = pointee;
                continue;
            }
            let TyKind::Reference {
                mutable,
                region,
                referent,
            } = self.rx.rt.kind(v.ty)
            else {
                break;
            };
            v = Val {
                ty: referent,
                place: self.deref_place(v.place, region, mutable),
            };
        }
        v
    }
}

impl Walk<'_, '_> {
    /// Dot call `node`'s overloaded receiver steps from the receiver's
    /// value `v`, if it has any: the last step's referent type checking
    /// type and place.
    pub(super) fn receiver_steps(&mut self, node: NodeId, mut v: Val) -> Option<(TyId, Val)> {
        let steps: Vec<(TyId, TyId, u8)> = self
            .facts(node)
            .iter()
            .filter_map(|&(_, f)| match f {
                Fact::DerefStep {
                    callee,
                    signature,
                    derefs,
                } => Some((callee, signature, derefs)),
                _ => None,
            })
            .collect();
        let (_, last, _) = *steps.last()?;
        let mut records = Vec::with_capacity(steps.len());
        for (k, &(callee, _, derefs)) in steps.iter().enumerate() {
            for _ in 0..derefs {
                let TyKind::Reference {
                    mutable,
                    region,
                    referent,
                } = self.rx.rt.kind(v.ty)
                else {
                    break;
                };
                v = Val {
                    ty: referent,
                    place: self.deref_place(v.place, region, mutable),
                };
            }
            self.use_step = crate::types::step_key(0, 0, k as u8);
            let (r, result) = self.step_call(node, callee, v);
            self.use_step = 0;
            records.push((r, result));
            v = match self.rx.rt.kind(result) {
                TyKind::Reference {
                    mutable,
                    region,
                    referent,
                } => Val {
                    ty: referent,
                    place: self.deref_place(Place::Local, region, mutable),
                },
                _ => Val {
                    ty: result,
                    place: Place::Local,
                },
            };
        }
        if let Some(rec) = self.rx.rec.as_mut() {
            rec.deref_steps.insert(node.index(), records);
        }
        let referent = match self.rx.typed.types.kind(last) {
            TyKind::Function { result, .. } => match self.rx.typed.types.kind(result) {
                TyKind::Reference { referent, .. } => referent,
                _ => crate::names::NONE,
            },
            _ => crate::names::NONE,
        };
        Some((referent, v))
    }

    /// Node `node`'s reference coercion's overloaded steps from the
    /// coerced value `v`: the last step's reference (`v` without steps).
    pub(super) fn coercion_steps(&mut self, node: NodeId, mut v: Val) -> Val {
        let steps: Vec<(TyId, u8)> = self
            .facts(self.coerced_at(node))
            .iter()
            .filter_map(|&(_, f)| match f {
                Fact::CoerceStep { callee, derefs, .. } => Some((callee, derefs)),
                _ => None,
            })
            .collect();
        if steps.is_empty() {
            return v;
        }
        let mut records = Vec::with_capacity(steps.len());
        for (k, &(callee, derefs)) in steps.iter().enumerate() {
            for _ in 0..derefs {
                let TyKind::Reference {
                    mutable,
                    region,
                    referent,
                } = self.rx.rt.kind(v.ty)
                else {
                    break;
                };
                v = Val {
                    ty: referent,
                    place: self.deref_place(v.place, region, mutable),
                };
            }
            self.use_step = crate::types::step_key(0, 0, crate::types::STEP_COERCE + k as u8);
            let (r, result) = self.step_call(node, callee, v);
            self.use_step = 0;
            records.push((r, result));
            v = Val {
                ty: result,
                place: Place::Local,
            };
        }
        let at = self.coerced_at(node).index();
        if let Some(rec) = self.rx.rec.as_mut() {
            rec.coerce_steps.insert(at, records);
        }
        v
    }

    /// The `deref` (`deref_mut`) call of step callee `callee` on the
    /// place of `v`, borrowed with a fresh region: the region and the
    /// call's result.
    fn step_call(&mut self, node: NodeId, callee: TyId, v: Val) -> (Rg, RTy) {
        let TyKind::FnItem { def, targs, .. } = self.rx.typed.types.kind(callee) else {
            unreachable!("a `deref` item");
        };
        let c = self.method_item(node, def, targs);
        let sig = self.step_signature(node, c);
        let (formal, result) = match sig.map(|s| self.rx.rt.kind(s)) {
            Some(TyKind::Function { params, result, .. }) => {
                (self.rx.rt.list(params).first().copied(), result)
            }
            _ => (None, self.node_type(node)),
        };
        let mutable = formal
            .is_some_and(|f| matches!(self.rx.rt.kind(f), TyKind::Reference { mutable: true, .. }));
        let place = self.borrowed(v.place, mutable, v.ty);
        let r = self.borrow_region(node, place);
        let borrowed = self.rx.rt.t.intern(TyKind::Reference {
            mutable,
            region: rty::region(r),
            referent: v.ty,
        });
        if let Some(formal) = formal {
            self.rx.require_known_wf(formal, node.index());
            self.rx.relate(borrowed, formal, Variance::Co, node.index());
        }
        (r, result)
    }

    /// Step item `c`'s signature: its declared one opened with fresh late
    /// regions under its type arguments, or type checking's normalized at
    /// the use.
    fn step_signature(&mut self, node: NodeId, c: RTy) -> Option<RTy> {
        let TyKind::FnItem {
            def, args, targs, ..
        } = self.rx.rt.kind(c)
        else {
            return None;
        };
        if !self.rx.item_declared(def) {
            return None;
        }
        let item = self.rx.item(def);
        let early: Vec<bool> = self.rx.decls.early(item).to_vec();
        let args = self.rx.region_args(args);
        let mut next = args.iter();
        let map: Vec<Option<Rg>> = early
            .iter()
            .map(|&e| {
                if e {
                    next.next().copied()
                } else {
                    Some(self.rx.g.var())
                }
            })
            .collect();
        let opened = self.rx.rt.open(item.sig, &map);
        let full: Vec<Rg> = map.iter().map(|r| r.unwrap_or(STATIC)).collect();
        if let Some(normalized) = self.use_sig(node, &full, targs) {
            return Some(normalized);
        }
        Some(match targs {
            ty::List::EMPTY => opened,
            targs => {
                let items: Vec<RTy> = self.rx.rt.list(targs).to_vec();
                self.rx.rt.t.subst(
                    opened,
                    ty::Subst {
                        regions: None,
                        types: &items,
                    },
                )
            }
        })
    }
}
