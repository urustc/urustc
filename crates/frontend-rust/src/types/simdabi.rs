//! SIMD declarations across the C ABI (PA42).
//!
//! A foreign function's parameter or result of a `repr(simd)` type needs
//! `#![feature(simd_ffi)]` (rustc's `SIMDFFIHighlyExperimental` in
//! `compute_sig_of_foreign_fn_decl`), reported at the first such type
//! written, parameters first, against the declaring crate's features (a
//! whole-graph guest's own). A SIMD type nested in another aggregate, or
//! a C-ABI definition's, is not checked.

use super::features::Feature;
use super::ty::{TyId, TyKind};
use super::{Cx, TResult, TypeError};
use crate::syntax::{FnSig, Kind, NodeId};

const SIMD_FFI: &str = "foreign SIMD declaration requires simd_ffi";

impl Cx<'_> {
    /// Whether `ty` is a `repr(simd)` aggregate.
    fn is_simd(&self, ty: TyId) -> bool {
        match self.out.types.kind(ty) {
            TyKind::Adt { def, .. } => self
                .out
                .records
                .of_def
                .get(&def)
                .is_some_and(|&at| self.out.records.adts[at as usize].repr.simd),
            _ => false,
        }
    }

    /// Checks foreign function `def`'s signature (`sig` in unit `file`,
    /// its lowered parameter and result types) against `simd_ffi`.
    pub(super) fn check_simd_ffi(
        &self,
        def: u32,
        file: u32,
        sig: FnSig,
        param_types: &[TyId],
        result: TyId,
    ) -> TResult<()> {
        if !self.k.foreign.contains_key(&def) {
            return Ok(());
        }
        let ast = &self.k.files[file as usize].ast;
        let written = ast.list(sig.params).iter().filter_map(|&raw| {
            match ast.node(NodeId::from_index(raw)).kind {
                Kind::Parameter { ty: Some(t), .. }
                    if !matches!(ast.node(t).kind, Kind::Variadic) =>
                {
                    Some(t)
                }
                _ => None,
            }
        });
        let sites = written
            .zip(param_types.iter().copied())
            .chain(sig.result.map(|r| (r, result)));
        for (node, ty) in sites {
            if self.is_simd(ty) && !self.feature_of(def, Feature::SimdFfi) {
                return Err(TypeError::new(file, ast.node(node).span.lo, SIMD_FFI));
            }
        }
        Ok(())
    }
}
