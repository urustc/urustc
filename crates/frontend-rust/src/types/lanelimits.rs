//! SIMD lane limits of concrete aggregates (PA42).
//!
//! A `repr(simd)` struct with a valid
//! `#[rustc_simd_monomorphize_lane_limit = "N"]`
//! ([`crate::lints::lanelimits`] checks the attribute) has at most `N`
//! lanes in every instance. The reference checks the layouts of the
//! concrete aggregate declarations once every aggregate's fields are
//! elaborated (after every lane count check: probes
//! `student.tests/pa42/lanelimits/o20.rs`), in definition order: a
//! concrete limited struct whose lanes exceed its limit, or a concrete
//! struct or enum that holds such an instance by value (through tuples,
//! arrays and other instances' fields; `struct W(S<u8>)` where `S<T>([T;
//! 9])` is limited to 8: `o17.rs`), is an error at that declaration. A
//! generic declaration is not checked (`o16.rs`); its instances in bodies
//! and constants are a monomorphizer's demand the course profile leaves
//! open. Crates without a limited struct skip the pass.

use super::ty::{TyId, TyKind};
use super::{Cx, TResult};
use crate::names::{DefKind, FxSet};
use crate::syntax::NodeId;

impl Cx<'_> {
    /// Checks the concrete aggregate declarations' lane limits.
    pub(super) fn check_lane_limits(&mut self) -> TResult<()> {
        if self.out.records.lane_limits.is_empty() {
            return Ok(());
        }
        let k = self.k;
        let mut seen: FxSet<TyId> = FxSet::default();
        for def in k.own_defs() {
            let d = k.defs[def as usize];
            if d.file == crate::names::NONE
                || !matches!(d.kind, DefKind::Struct | DefKind::Enum)
                || !self.out.params_of(def).is_empty()
            {
                continue;
            }
            let Some(&template) = self.out.records.of_def.get(&def) else {
                continue;
            };
            let a = self.out.records.adts[template as usize];
            let mut stack: Vec<TyId> = (a.first..a.first + a.count)
                .flat_map(|v| self.out.records.variant_fields(v).iter().map(|f| f.ty))
                .collect();
            let mut exceeded = self.exceeds_limit(template, &stack);
            while let Some(t) = stack.pop().filter(|_| !exceeded) {
                if self.out.types.has_params(t) {
                    continue;
                }
                match self.out.types.kind(t) {
                    TyKind::Tuple(items) => stack.extend_from_slice(self.out.types.list(items)),
                    TyKind::Array { elem, .. } => stack.push(elem),
                    TyKind::Adt { def: of, .. } if seen.insert(t) => {
                        let fields = self.instance_fields(t, of);
                        if let Some(&at) = self.out.records.of_def.get(&of) {
                            exceeded = self.exceeds_limit(at, &fields);
                        }
                        stack.extend(fields);
                    }
                    _ => {}
                }
            }
            if exceeded {
                let error = crate::lints::lanelimits::EXCEEDED;
                return Err(self.error(a.file, NodeId::from_index(a.node), error));
            }
        }
        Ok(())
    }

    /// Whether the record `at` is a limited `repr(simd)` struct whose
    /// (substituted) field `fields` has more lanes than its limit.
    fn exceeds_limit(&self, at: u32, fields: &[TyId]) -> bool {
        let Some(&limit) = self.out.records.lane_limits.get(&at) else {
            return false;
        };
        let (true, [field]) = (self.out.records.adts[at as usize].repr.simd, fields) else {
            return false;
        };
        match self.out.types.kind(*field) {
            TyKind::Array { len_lo, len_hi, .. } => {
                (u64::from(len_lo) | u64::from(len_hi) << 32) > limit
            }
            _ => false,
        }
    }
}
