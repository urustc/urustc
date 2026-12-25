//! Range expressions: `start..end` is a `core::ops::Range` record,
//! walked as the struct literal `Range { start, end }` is.

use super::{NEVER, Place, Val, Walk, constant};
use crate::syntax::NodeId;
use crate::types::Fact;
use crate::types::ty::TyKind;

impl Walk<'_, '_> {
    /// Whether index `node` is the builtin range index
    /// ([`crate::types::rangeindex`]), whose place is a slice.
    pub(super) fn ranged(&self, node: NodeId) -> bool {
        let ty = crate::regions::node_type(self.rx.typed, self.file, node);
        if !ty.is_some_and(|t| matches!(self.rx.typed.types.kind(t), TyKind::Slice(_))) {
            return false;
        }
        self.facts(node).iter().any(|&(_, f)| {
            matches!(f, Fact::Method { callee, .. }
                if crate::types::rangeindex::is_builtin(&self.rx.typed.types, callee))
        })
    }

    /// The builtin range index `node` of `value` by `index`: the base's
    /// autoref, then the index, then the subslice behind that borrow. In
    /// an extending borrow's place chain (`chain`) the autoref extends
    /// the base's temporary, as an overloaded index's does.
    pub(super) fn range_index(
        &mut self,
        node: NodeId,
        value: NodeId,
        index: NodeId,
        chain: bool,
    ) -> Val {
        let (_, borrow, _) = self.method_receiver(node, value);
        if let Some(n) = self.note(node) {
            n.or_extended(chain);
        }
        self.expr(index, None);
        let TyKind::Reference {
            mutable,
            region,
            referent,
        } = self.rx.rt.kind(borrow.ty)
        else {
            return Val {
                ty: self.node_type(node),
                place: Place::Local,
            };
        };
        let ty = match self.rx.rt.kind(referent) {
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => {
                self.rx.rt.t.intern(TyKind::Slice(elem))
            }
            _ => referent,
        };
        Val {
            ty,
            place: self.deref_place(Place::Local, region, mutable),
        }
    }

    /// A source client's `start..=end`: the call
    /// `RangeInclusive::new(start, end)` its range node's facts select,
    /// its values coerced to the formals as a call's arguments are.
    pub(super) fn range_call(&mut self, node: NodeId, [start, end]: [NodeId; 2]) -> Val {
        let (c, v, direct) = self.method_receiver(node, start);
        let first = self.constant_use(v.place);
        self.sig_node = node.index();
        let (ty, rest) = self.call_with(node, c, &[end], false, Some((start, v, direct)), None);
        Val {
            ty,
            place: constant(first && rest && self.promoted_call(c)),
        }
    }

    /// A range other than a source client's `start..=end`: its record's
    /// fields (`start`, then `end`, those it has), each coerced to the
    /// fresh parameter's type (extending when the range is), as `Range {
    /// start, end }` (a source core's language structs).
    pub(super) fn range_expr(
        &mut self,
        node: NodeId,
        values: [Option<NodeId>; 2],
        ext: bool,
    ) -> Val {
        let ty = self.node_type(node);
        let variant = match self.rx.rt.kind(ty) {
            TyKind::Adt { def, .. } => self.rx.typed.adts.variant_of.get(&def).map(|&v| (def, v)),
            _ => None,
        };
        let Some((def, variant)) = variant else {
            return Val {
                ty,
                place: Place::Local,
            };
        };
        let first = self.rx.typed.adts.variants[variant as usize].first;
        let targs = self.fresh_targs(node);
        let mut all_constant = true;
        for (at, value) in values.into_iter().flatten().enumerate() {
            let target = self.field_at(node, first + at as u32, &[], targs);
            self.extending = ext;
            let v = self.eval(value, Some(target));
            if v.ty == NEVER {
                self.reachable = false;
            }
            all_constant &= self.constant_use(v.place);
        }
        Val {
            ty: self.adt(def, &[], targs),
            place: constant(all_constant),
        }
    }
}
