//! Promotion qualifications of a borrowed operand: whether its storage is
//! a variable, and whether its projection base may hold interior-mutable
//! storage (rustc's `validate_ref`) or a value that needs destruction
//! (`validate_local`); and which calls of constants are constant
//! (`validate_call`).

use super::{Place, Walk};
use crate::names::DefKind;
use crate::regions::rty::RTy;
use crate::syntax::{Kind, NodeId};
use crate::types::ty::TyKind;

impl Walk<'_, '_> {
    /// Whether a call of item `c` with constant arguments is constant, and
    /// so promoted where it is borrowed: a `#[rustc_promotable]` `const
    /// fn`'s always, any `const fn`'s in a constant's or static's
    /// initializer (`initializer-call-borrows/table`) unless a branch may
    /// skip it, since the promoted call runs in any case (rustc's
    /// `promotion_safe_blocks`).
    pub(super) fn promoted_call(&self, c: RTy) -> bool {
        let TyKind::FnItem { def, .. } = self.rx.rt.kind(c) else {
            return false;
        };
        let (k, typed) = (self.rx.k, self.rx.typed);
        self.promotes_calls && crate::types::is_const_fn(k, typed, def)
            || typed.is_promotable(k, def)
    }

    /// Whether the value a use reads from `place` is constant: a
    /// constant's, or in a static's initializer another static's
    /// (`Row::new().with(&[A])` of a static `A`), which rustc promotes as
    /// the evaluation of a static may read one.
    pub(super) fn constant_use(&self, place: Place) -> bool {
        place == Place::Const || self.reads_statics && place == Place::Static
    }

    /// Whether borrowed operand `node` is a field or element: a mutable
    /// borrow of one is not promoted (`&mut ([], 1).0`; only a whole
    /// empty array's is).
    pub(super) fn projects(&self, mut node: NodeId) -> bool {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        matches!(
            self.ast.node(node).kind,
            Kind::Field { .. } | Kind::Index { .. }
        )
    }

    /// Whether the projection base of borrowed operand `node` (its
    /// fields' and elements' base) may hold interior-mutable storage.
    pub(super) fn interior_base(&mut self, mut node: NodeId) -> bool {
        while let Kind::Group(inner)
        | Kind::Field { value: inner, .. }
        | Kind::Index { value: inner, .. } = self.ast.node(node).kind
        {
            node = inner;
        }
        let typed = self.rx.typed;
        crate::types::layout::value_interior(
            self.rx.k,
            (&typed.layouts, &typed.types),
            (self.file, node),
            (
                &|f, n| typed.node_types[f as usize][n.index() as usize],
                &|f, n| typed.value_ref(f, n),
            ),
            &mut self.rx.interior,
        )
    }

    /// Whether the temporary of borrowed operand `node` needs destruction
    /// by its value (rustc's `validate_local` `NeedsDrop` test of a
    /// candidate's base temporary): its fields' and elements' base value
    /// is qualified ([`crate::types::constdrop::value_needs_drop`]), so
    /// `&A.0` of a constant `A` holding a destructor is not promoted.
    pub(super) fn drop_base(&self, mut node: NodeId) -> bool {
        while let Kind::Group(inner)
        | Kind::Field { value: inner, .. }
        | Kind::Index { value: inner, .. } = self.ast.node(node).kind
        {
            node = inner;
        }
        let typed = self.rx.typed;
        crate::types::constdrop::value_needs_drop(
            self.rx.k,
            (&typed.layouts, &typed.types, &typed.adts),
            (self.file, node),
            (
                &|f, n| typed.node_types[f as usize][n.index() as usize],
                &|f, n| typed.value_ref(f, n),
            ),
            &|def| typed.const_drops.get(&def).copied().unwrap_or(true),
        )
    }

    /// Whether a place expression's storage is a local variable (or a
    /// parameter) rather than a temporary.
    pub(super) fn names_variable(&self, mut node: NodeId) -> bool {
        loop {
            match self.ast.node(node).kind {
                Kind::Group(inner) => node = inner,
                Kind::Field { value, .. } | Kind::Index { value, .. } => node = value,
                Kind::Name | Kind::Path { .. } => {
                    let def = self.rx.typed.value_ref(self.file, node);
                    return def.is_some_and(|def| {
                        matches!(
                            self.rx.k.defs[def as usize].kind,
                            DefKind::Local | DefKind::Parameter
                        )
                    });
                }
                _ => return false,
            }
        }
    }
}
