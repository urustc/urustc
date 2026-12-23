//! A `no_core` crate's range expressions (PA32): rustc lowers each form
//! to its language struct's literal, the crate's own `#[lang]` struct or
//! its source core's (`..` `RangeFull`, `a..` `RangeFrom { start }`,
//! `..b` `RangeTo { end }`, `a..b` `Range { start, end }`, `..=b`
//! `RangeToInclusive { end }`), and `a..=b` to the call
//! `RangeInclusive::new(a, b)` of `range_inclusive_new`.
//!
//! The reference's rules (probes `student.tests/pa32/loop177/range/`):
//! a missing struct is "range syntax requires its actual source language
//! struct", a missing `start`/`end` field "range construction has no
//! matching named field" and another field "range construction must
//! initialize all actual fields", each at the range; the fields' privacy
//! is not checked (a language item's construction); a missing
//! constructor is "inclusive syntax requires its actual source
//! constructor". The endpoints coerce to their fields' types in order,
//! as a struct literal's do. A `Range` declaring `end` before `start` is
//! outside the profile (the later phases build the record from `start`,
//! then `end`; the reference accepts it).
//!
//! The course library's `a..b` keeps PA26's `Range` ([`Body::range_expr`]).

use super::aggr::Head;
use super::body::{Body, Expect, PFact};
use super::imported::RANGE_INCLUSIVE_NEW;
use super::infer::{T, VarKind, View};
use super::ty::{List, TyKind};
use super::{TResult, UNSUPPORTED};
use crate::syntax::NodeId;

/// A range form whose language struct the crate and its graph lack.
const NO_STRUCT: &str = "range syntax requires its actual source language struct";
/// A language struct without the form's endpoint field.
const NO_FIELD: &str = "range construction has no matching named field";
/// A language struct with fields the form does not initialize.
const ALL_FIELDS: &str = "range construction must initialize all actual fields";
/// `a..=b` without `range_inclusive_new`.
const NO_CONSTRUCTOR: &str = "inclusive syntax requires its actual source constructor";
/// The language structs the other forms build.
pub(super) const RANGE_STRUCTS: [&str; 5] = [
    "RangeFull",
    "RangeFrom",
    "RangeTo",
    "Range",
    "RangeToInclusive",
];

impl Body<'_, '_> {
    /// Range expression `node` of a `no_core` crate.
    pub(super) fn source_range(
        &mut self,
        node: NodeId,
        (start, end, inclusive): (Option<NodeId>, Option<NodeId>, bool),
        expect: Expect,
    ) -> TResult<T> {
        let name = match (start, end, inclusive) {
            (Some(start), Some(end), true) => {
                let Some(new) = self.range_constructor() else {
                    return Err(self.error(node, NO_CONSTRUCTOR));
                };
                return self.range_inclusive(node, new, [start, end]);
            }
            (None, None, _) => "RangeFull",
            (Some(_), None, _) => "RangeFrom",
            (None, Some(_), false) => "RangeTo",
            (Some(_), Some(_), false) => "Range",
            (None, Some(_), true) => "RangeToInclusive",
        };
        let Some(def) = self.cx.k.lang_struct(name) else {
            return Err(self.error(node, NO_STRUCT));
        };
        let Some(&variant) = self.cx.out.records.variant_of.get(&def) else {
            return Err(self.error(node, UNSUPPORTED));
        };
        self.head_mismatch(node, Head::Adt(def), expect)?;
        self.cx.ready_variant(variant)?;
        let mut fields = Vec::with_capacity(2);
        let mut last = None;
        for (value, field) in [(start, "start"), (end, "end")] {
            let Some(value) = value else {
                continue;
            };
            let Some(at) = self.cx.out.records.field_named(variant, field) else {
                return Err(self.error(node, NO_FIELD));
            };
            // The later phases build the record's fields in declaration
            // order from `start`, then `end` (every pinned struct's).
            if last.is_some_and(|last| last > at) {
                return Err(self.error(node, UNSUPPORTED));
            }
            last = Some(at);
            fields.push((value, self.cx.out.records.fields[at as usize].ty));
        }
        if self.cx.out.records.variants[variant as usize].count as usize != fields.len() {
            return Err(self.error(node, ALL_FIELDS));
        }
        let count = self.cx.out.params_of(def).len();
        let targs: Vec<T> = (0..count)
            .map(|_| self.inf.new_var(VarKind::General))
            .collect();
        let adt_ty = self.inf.adt(def, List::EMPTY, &targs);
        self.region_fields(node, adt_ty, def);
        // An expected instance gives the endpoints their types first.
        if let Expect::Has(t) = expect
            && let View::Adt(want, _) = self.view(t)
            && want == def
        {
            self.inf.probe();
            let ok = self.inf.unify(adt_ty, t, &self.cx.out.types).is_ok();
            self.inf.rollback();
            if ok {
                let _ = self.inf.unify(adt_ty, t, &self.cx.out.types);
            }
        }
        for (value, ty) in fields {
            let target = self.inf.instantiate(&mut self.cx.out.types, ty, &targs);
            self.field_coerce(value, target)?;
        }
        self.fact(node, PFact::Aggregate(variant));
        self.struct_wf(node, adt_ty);
        if count != 0 {
            self.fact(node, PFact::Bounds(adt_ty));
        }
        Ok(adt_ty)
    }

    /// The `range_inclusive_new` constructor: the crate's own (an
    /// inherent member of its `RangeInclusive` language struct, found
    /// once), else its source core's.
    fn range_constructor(&mut self) -> Option<u32> {
        let k = self.cx.k;
        if let Some(known) = self.cx.range_new {
            return known.or_else(|| {
                k.imported
                    .source_role(crate::metadata::LANG_ROLE, RANGE_INCLUSIVE_NEW)
            });
        }
        let owner = k.lang_struct("RangeInclusive");
        let mut found = None;
        let impls = &self.cx.out.inherent.of_impl;
        let mut owned: Vec<u32> = (self.cx.out.inherent.selfs.iter())
            .filter(|(_, info)| matches!(self.cx.out.types.kind(info.template), TyKind::Adt { def, .. } if Some(def) == owner))
            .flat_map(|(imp, _)| impls.get(imp).into_iter().flatten().copied())
            .collect();
        owned.sort_unstable();
        for member in owned {
            if self
                .cx
                .item_lang_as(member, |s| (s == RANGE_INCLUSIVE_NEW).then_some(()))
                .is_some()
            {
                found = Some(member);
                break;
            }
        }
        self.cx.range_new = Some(found);
        found.or_else(|| {
            k.imported
                .source_role(crate::metadata::LANG_ROLE, RANGE_INCLUSIVE_NEW)
        })
    }
}
