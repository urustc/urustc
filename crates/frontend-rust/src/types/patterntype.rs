//! Pattern types (PA31, PA32): `core::pat::pattern_type!(BASE is PAT)`.
//!
//! A source core binds `pattern_type!` with `#[rustc_builtin_macro]`
//! ([`crate::expand`]). `BASE is !null` (PA31, `NonNull`'s field) is a
//! [`TyFlavor::NotNull`] type node over the base, lowered here to
//! [`TyKind::Pattern`] with pattern [`super::ty::NOT_NULL`]. `BASE is
//! RANGES` (PA32, `num/niche_types.rs`' `NonZero` and `Nanoseconds`
//! inners) is a [`TyFlavor::PatRange`] node over the base and a range or
//! two range alternatives, lowered to the interned inclusive ranges
//! ([`super::ty::Types::range_pattern`]) in the base's bits, so equal
//! value sets are one type (`1..=5` is `1..=0x5`).
//!
//! A pattern type is its own: it unifies only with an equal pattern type,
//! it is `Copy` when its base is and it has its base's layout (without a
//! niche, as the reference lays out an `Option`-shaped enum of a `!null`
//! one). An `as` cast reads a `!null` one as its base.
//!
//! The range rules are rustc's AST lowering (`lower_ty_pat`: an open
//! start or end is the base's `RangeMin`/`RangeMax`, an exclusive end
//! `RangeSub` of it) with the reference's checks and messages (probes
//! `student.tests/pa32/loop177/pattern_ranges`), in its order: the base
//! (an integer or `char`), the family's language items (alternatives from
//! the last, an open end at the alternative, an exclusive end at the
//! end), the ends as anonymous constants of the base, reversed ends, then
//! the alternatives (a signed base, one starting at the minimum, the
//! other ending at the maximum, no overlap: rustc's layout's wrapping
//! valid range).
//!
//! [`TyFlavor::NotNull`]: crate::syntax::TyFlavor::NotNull
//! [`TyFlavor::PatRange`]: crate::syntax::TyFlavor::PatRange
//! [`TyKind::Pattern`]: super::ty::TyKind::Pattern

use super::infer::T;
use super::select::ScalarClass;
use super::ty::TyKind;
use super::{Cx, TResult};
use crate::names::{DefKind, NONE, node_key};
use crate::syntax::{Kind, NodeId, PatFlavor};

/// The reference's message for a `!null` pattern over another base.
const NOT_NULL_BASE: &str = "non-null pattern base must be a raw pointer or type parameter";
const SCALAR_BASE: &str = "scalar pattern requires a concrete integer or char base";
/// An open or exclusive end without its language item.
const FAMILY: &str = "source range family declaration contract is pending or requires transport";
const REVERSED: &str = "scalar pattern endpoints are reversed in source value order";
/// An exclusive end at the base's minimum (core's `RangeSub` panics).
const SUB_MIN: &str = "exclusive range end at minimum value of type";
const SIGNED_ALTERNATIVES: &str = "scalar alternatives require a signed integer base";
const DISCONNECTED: &str = "disconnected scalar alternatives require their wider source profile";
const CONNECT: &str = "scalar alternatives must connect at signed overflow";
const OVERLAP: &str = "scalar alternatives overlap";

/// The range pattern family's language items (rustc's `RangeMin`,
/// `RangeMax`, `RangeSub`).
const FAMILY_LANGS: [&str; 3] = ["RangeMin", "RangeMax", "RangeSub"];

impl Cx<'_> {
    /// Checks the base `base` (node `node` of unit `file`) of a `!null`
    /// pattern type: a raw pointer or a type parameter.
    pub(super) fn not_null(&self, file: u32, node: NodeId, base: T) -> TResult<()> {
        let fits = base.as_canon().is_none_or(|ty| {
            matches!(
                self.out.types.kind(ty),
                TyKind::Pointer { .. } | TyKind::Param { .. }
            )
        });
        match fits {
            true => Ok(()),
            false => Err(self.error(file, node, NOT_NULL_BASE)),
        }
    }

    /// The pattern of range pattern type node `pat` over base `base` (node
    /// `base_node`) of unit `file`: its interned inclusive ranges.
    pub(super) fn range_pattern(
        &mut self,
        file: u32,
        base_node: NodeId,
        pat: NodeId,
        base: T,
    ) -> TResult<u32> {
        let scalar = base
            .as_canon()
            .and_then(|ty| Some((ty, ScalarClass::of(ty)?)));
        let Some((
            base_ty,
            class @ (ScalarClass::Char | ScalarClass::Unsigned(_) | ScalarClass::Signed(_)),
        )) = scalar
        else {
            return Err(self.error(file, base_node, SCALAR_BASE));
        };
        let ast = &self.k.files[file as usize].ast;
        let alts: Vec<NodeId> = match ast.node(pat).kind {
            Kind::Pattern {
                flavor: PatFlavor::Or,
                children,
                ..
            } => ast
                .list(children)
                .iter()
                .map(|&raw| NodeId::from_index(raw))
                .collect(),
            _ => vec![pat],
        };
        let ends: Vec<(NodeId, Option<NodeId>, Option<NodeId>, bool)> = (alts.iter())
            .filter_map(|&alt| match ast.node(alt).kind {
                Kind::PatternRange {
                    start,
                    end,
                    inclusive,
                } => Some((alt, start, end, inclusive)),
                _ => None,
            })
            .collect();
        let family = self.range_family();
        for &(alt, start, end, inclusive) in ends.iter().rev() {
            if (start.is_none() && !family[0]) || (end.is_none() && !family[1]) {
                return Err(self.error(file, alt, FAMILY));
            }
            if let Some(end) = end.filter(|_| !inclusive && !family[2]) {
                return Err(self.error(file, end, FAMILY));
            }
        }
        let (min, max) = (class.bits(0), class.bits(class.max_rank()));
        let mut ranges: Vec<(u128, u128)> = Vec::with_capacity(ends.len());
        for &(_, start, end, inclusive) in &ends {
            let lo = match start {
                Some(start) => self.range_end(file, start, base_ty)?,
                None => min,
            };
            let hi = match end {
                Some(end) => {
                    let value = self.range_end(file, end, base_ty)?;
                    match (inclusive, class.rank(value)) {
                        (true, _) => value,
                        (false, Some(0)) => return Err(self.error(file, end, SUB_MIN)),
                        (false, rank) => class.bits(rank.unwrap_or(0) - 1),
                    }
                }
                None => max,
            };
            ranges.push((lo, hi));
        }
        let rank = |bits: u128| class.rank(bits).unwrap_or(0);
        if ranges.iter().any(|&(lo, hi)| rank(lo) > rank(hi)) {
            return Err(self.error(file, base_node, REVERSED));
        }
        if let [a, b] = ranges[..] {
            if !matches!(class, ScalarClass::Signed(_)) {
                return Err(self.error(file, base_node, SIGNED_ALTERNATIVES));
            }
            let ((first, second), top) = match (a.0 == min, b.0 == min) {
                (true, _) => ((a, b), max),
                (_, true) => ((b, a), max),
                _ => return Err(self.error(file, base_node, DISCONNECTED)),
            };
            if second.1 != top {
                return Err(self.error(file, base_node, CONNECT));
            }
            if rank(first.1) >= rank(second.0) {
                return Err(self.error(file, base_node, OVERLAP));
            }
            ranges = vec![first, second];
        }
        Ok(self.out.types.range_pattern(&ranges))
    }

    /// The value of range end `end`, an anonymous constant of `base`.
    fn range_end(&mut self, file: u32, end: NodeId, base: super::ty::TyId) -> TResult<u128> {
        let term = self.anon_value(file, end, base)?;
        Ok(self.out.types.as_value(term).map_or(0, |(_, bits)| bits))
    }

    /// Which of [`FAMILY_LANGS`] the crate or its source core declares,
    /// found once: a definition whose attributes mention `lang` is read.
    fn range_family(&mut self) -> [bool; 3] {
        if let Some(family) = self.anon.range_family {
            return family;
        }
        let k = self.k;
        let mut family = FAMILY_LANGS.map(|name| {
            k.imported
                .source_role(crate::metadata::LANG_ROLE, name)
                .is_some()
        });
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if d.file == NONE || !matches!(d.kind, DefKind::Const | DefKind::Function) {
                continue;
            }
            let Some(&wrapper) = self.wrappers.get(&node_key(d.file, d.node)) else {
                continue;
            };
            let source = &k.files[d.file as usize];
            if !crate::sysroot::roles::mentions_lang(&source.ast, &source.text, wrapper) {
                continue;
            }
            if let Some(at) = self.item_lang_as(def as u32, |lang| {
                FAMILY_LANGS.iter().position(|&name| name == lang)
            }) {
                family[at] = true;
            }
        }
        self.anon.range_family = Some(family);
        family
    }
}
