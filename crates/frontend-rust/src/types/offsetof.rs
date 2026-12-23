//! `builtin # offset_of(T, path)` (PA32), the expansion of `offset_of!`:
//! rustc 1.98 desugars it to calls of the `offset_of` language intrinsic
//! (`offset_of::<C>(variant, field)`, one per step of the path, the field
//! of variant `variant` of container `C`, summed). The expression is a
//! `usize`; each step is recorded as an [`Fact::OffsetStep`] at the node,
//! whose calls body IR builds (`bodies/offsetof.rs`). The typer's
//! constant machine evaluates the node from the facts by its constant
//! layouts (`constintrinsic.rs`), the lowering's machine and the runtime
//! the calls by kernel (`lower/srcintrinsic.rs`, `declintrinsic.rs`).
//!
//! A step's container is a struct or union (its named or indexed field),
//! a tuple (its element) or, with the crate's `offset_of_enum` feature, an
//! enum (`Variant.field`, one step); the next step's container is the
//! field's type. The reference's rules (probes
//! `student.tests/pa32/loop177/offsetof/`): any other container (a
//! primitive, a reference: no autoderef) is "offset container must be
//! nominal without autoderef", a field the container lacks "unknown
//! offset field", an enum without the feature "enum offset requires the
//! crate's offset_of_enum feature", a private field the field access's
//! error. A step's field has a statically known alignment: it is sized,
//! or a slice (or ends in one) with the crate's `offset_of_slice` feature
//! ([`Body::offset_field`], checked once the body's types are known).
//! The reference also refuses a tuple container, a nested path
//! and a use in a constant item's initializer, which rustc accepts and
//! the student keeps (known differences, `notes/pa32.md`).
//!
//! [`Fact::OffsetStep`]: super::Fact::OffsetStep

use super::body::{Body, PFact};
use super::features::Feature;
use super::infer::{T, View};
use super::tails::Tail;
use super::ty::{self, TyKind};
use super::{Cx, TResult};
use crate::literal::IntTy;
use crate::names::{DefKind, NONE};
use crate::syntax::{Kind, ListId, NodeId};

const NOT_NOMINAL: &str = "offset container must be nominal without autoderef";
const UNKNOWN: &str = "unknown offset field";
const ENUM_FEATURE: &str = "enum offset requires the crate's offset_of_enum feature";
const SLICE_FEATURE: &str = "offset of a slice field requires the crate's offset_of_slice feature";
const NO_ALIGNMENT: &str = "offset field requires a statically known alignment";
const NO_INTRINSIC: &str = "offset_of requires its actual language intrinsic";

impl Cx<'_> {
    /// The crate's `offset_of` language intrinsic, found once.
    fn offset_intrinsic(&mut self) -> Option<u32> {
        if let Some(known) = self.offset_known {
            return known;
        }
        let k = self.k;
        let name = k.names.find("offset_of");
        let found = (0..k.defs.len() as u32).find(|&def| {
            let d = &k.defs[def as usize];
            d.kind == DefKind::Function
                && Some(d.name) == name
                && self
                    .item_lang_as(def, |s| (s == "offset_of").then_some(()))
                    .is_some()
        });
        self.offset_known = Some(found);
        found
    }
}

impl Body<'_, '_> {
    /// `builtin # offset_of(ty, fields)` at `node`.
    pub(super) fn offset_of(&mut self, node: NodeId, ty: NodeId, fields: ListId) -> TResult<T> {
        let Some(intrinsic) = self.cx.offset_intrinsic() else {
            return Err(self.error(node, NO_INTRINSIC));
        };
        self.cx.declare_import(intrinsic)?;
        let mut container = self.annotation(ty)?;
        let names: Vec<NodeId> = self
            .ast
            .list(fields)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .collect();
        let mut steps = Vec::new();
        let mut at = 0;
        while at < names.len() {
            let container_t = self.inf.shallow(container);
            let text = self.field_text(self.ast.node(names[at]).span).to_owned();
            let (variant, field, next) = match self.view(container_t) {
                View::Tuple(children) => {
                    let n = self.inf.child_count(children, &self.cx.out.types) as u32;
                    let Some(index) = super::aggr::tuple_index(&text).filter(|&i| i < n) else {
                        return Err(self.error(node, UNKNOWN));
                    };
                    (
                        0,
                        index,
                        self.inf.child(children, &self.cx.out.types, index as usize),
                    )
                }
                View::Adt(def, targs) => {
                    self.cx.ready_fields(def)?;
                    let a = self.cx.out.records.adts[self.cx.out.records.of_def[&def] as usize];
                    let variant = match a.is_enum {
                        false => 0,
                        true if !self.cx.feature(self.file, Feature::OffsetOfEnum) => {
                            return Err(self.error(node, ENUM_FEATURE));
                        }
                        true => {
                            let Some(v) = self.variant_named(a.first, a.count, &text) else {
                                return Err(self.error(node, UNKNOWN));
                            };
                            at += 1;
                            v
                        }
                    };
                    let Some(&name) = names.get(at) else {
                        return Err(self.error(node, UNKNOWN));
                    };
                    let text = self.field_text(self.ast.node(name).span).to_owned();
                    let Some(field) = self.variant_field(a.first + variant, &text) else {
                        return Err(self.error(node, UNKNOWN));
                    };
                    if !self.field_accessible(field) {
                        return Err(self.error(node, super::aggr::PRIVATE_FIELD));
                    }
                    let template = self.cx.out.records.fields[field as usize].ty;
                    let first = self.cx.out.records.variants[(a.first + variant) as usize].first;
                    (
                        variant,
                        field - first,
                        self.instantiate_with(template, targs),
                    )
                }
                _ => return Err(self.error(node, NOT_NOMINAL)),
            };
            steps.push((container_t, next, variant, field));
            container = next;
            at += 1;
        }
        let item = self.cx.out.def_ty[intrinsic as usize];
        for (c, ty, variant, field) in steps {
            let callee = self.inf.instantiate(&mut self.cx.out.types, item, &[c]);
            let step = self.offset_fields.len() as u32;
            self.offset_fields.push((variant, field, ty));
            self.fact(node, PFact::OffsetStep { callee, step });
        }
        Ok(T::canon(ty::int_ty(IntTy::Usize)))
    }

    /// Checks that a step's field, of type `ty`, has an alignment the
    /// layout knows without a value's metadata.
    pub(super) fn offset_field(&mut self, node: NodeId, ty: T) -> TResult<()> {
        let ty = self.resolved(ty)?;
        if self.storage_sized(ty, &mut None) {
            return Ok(());
        }
        let types = &self.cx.out.types;
        let direct = types.kind(ty);
        if matches!(direct, TyKind::Dynamic { .. }) {
            return Err(self.error(node, NO_ALIGNMENT));
        }
        match self.cx.storage_tail(ty) {
            Tail::Slice(_) if self.cx.requests(self.file, "offset_of_slice") => Ok(()),
            Tail::Slice(_) if matches!(direct, TyKind::Slice(_)) => {
                Err(self.error(node, SLICE_FEATURE))
            }
            _ => Err(self.unsized_local()),
        }
    }

    /// The variant of the enum whose variants are `first..first + count`
    /// that `text` names, as an ordinal.
    fn variant_named(&self, first: u32, count: u32, text: &str) -> Option<u32> {
        let k = self.cx.k;
        (0..count).find(|&i| {
            let v = self.cx.out.records.variants[(first + i) as usize];
            let a = self.cx.out.records.adts[v.adt as usize];
            if a.file == NONE {
                return false;
            }
            let source = &k.files[a.file as usize];
            match source.ast.node(NodeId::from_index(v.node)).kind {
                Kind::Variant(id) => {
                    let name = &source.text[source.ast.variant(id).name.range()];
                    name.strip_prefix("r#").unwrap_or(name) == text
                }
                _ => false,
            }
        })
    }
}
