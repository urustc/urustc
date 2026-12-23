//! Generic Drop impl headers (PA18): the type and const parameters of an
//! implementation of the language `Drop` trait.
//!
//! The target's type and const arguments must be distinct parameters of
//! the impl, and every impl parameter must appear there, so the target
//! is the aggregate's complete schema up to a permutation; the impl's
//! inverse mapping ([`DropImpls::inverse`]) recovers the impl's arguments
//! from a concrete instance's. The impl and its method may not require
//! more than the aggregate declares: a built-in Copy/Clone/Sized bound
//! on a parameter must be the aggregate's (Copy implies Clone), the
//! aggregate's bounds must be restated by the impl, and a parameter's
//! outlives requirement must be the aggregate's, explicit or implied by
//! a reference field, through the impl's unused lifetimes. Composite
//! bound subjects are not compared.

use super::drops::DropImpls;
use super::generics::SIZED_BOUND;
use super::ty::{Region, TyId, TyKind};
use super::{Cx, Predicate, Subject, TResult};
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;

const DISTINCT: &str =
    "Drop target requires distinct type and const parameters without specialization";
const UNCONSTRAINED: &str = "Drop impl has unconstrained type or const parameters";
const ADDS_TYPES: &str = "Drop impl adds type requirements to its nominal type";
const ADDS_LIFETIMES: &str = "Drop impl adds lifetime requirements to its nominal type";
const NOMINAL_COPY: &str = "nominal type argument must implement Copy";
const NOMINAL_CLONE: &str = "nominal type argument must implement Clone";
/// The target slot of `'static` in an outlives requirement.
const STATIC_SLOT: u32 = u32::MAX - 1;

impl DropImpls {
    /// Per impl type/const parameter, the aggregate parameter ordinal it
    /// names in the target.
    pub fn inverse_of(&self, self_def: u32) -> &[u32] {
        self.inverse.get(&self_def).map_or(&[], Vec::as_slice)
    }
}

impl Cx<'_> {
    /// The target's type and const arguments: distinct impl parameters
    /// covering every impl parameter.
    pub(super) fn check_target_params(
        &mut self,
        file: u32,
        node: NodeId,
        self_def: u32,
        template: TyId,
    ) -> TResult<()> {
        let TyKind::Adt { targs, .. } = self.out.types.kind(template) else {
            return Ok(());
        };
        let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        let mut inverse = vec![NONE; params.len()];
        let args: Vec<TyId> = self.out.types.list(targs).to_vec();
        for (at, &arg) in args.iter().enumerate() {
            let def = match self.out.types.kind(arg) {
                TyKind::Param { def, .. } | TyKind::ConstParam { def, .. } => def,
                _ => return Err(self.error(file, node, DISTINCT)),
            };
            let Some(j) = params.iter().position(|&p| p == def) else {
                return Err(self.error(file, node, DISTINCT));
            };
            if inverse[j] != NONE {
                return Err(self.error(file, node, DISTINCT));
            }
            inverse[j] = at as u32;
        }
        if inverse.contains(&NONE) {
            return Err(self.error(file, node, UNCONSTRAINED));
        }
        self.drops.inverse.insert(self_def, inverse);
        Ok(())
    }

    /// The impl's and method's parameter bounds against the aggregate's.
    pub(super) fn check_param_bounds(
        &mut self,
        file: u32,
        node: NodeId,
        self_def: u32,
        adt_def: u32,
        method: u32,
        region_args: &[u32],
    ) -> TResult<()> {
        let inverse = self.drops.inverse_of(self_def).to_vec();
        if inverse.is_empty() {
            return Ok(());
        }
        let impl_params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        let adt_params: Vec<u32> = self.params_of(adt_def).iter().map(|p| p.def).collect();
        let (_, impl_item) = {
            let (f, _, item) = self.item_of(self_def);
            (f, item)
        };
        let (method_file, method_node, method_item) = self.item_of(method);
        let mut bits: FxMap<u32, u8> = FxMap::default();
        for (pdef, flag) in self.collect_bounds(file, &impl_item)? {
            *bits.entry(pdef).or_default() |= flag;
        }
        let mut method_bits: FxMap<u32, u8> = FxMap::default();
        for (pdef, flag) in self.collect_bounds(method_file, &method_item)? {
            *method_bits.entry(pdef).or_default() |= flag;
        }
        let (adt_file, _, adt_item) = self.item_of(adt_def);
        let mut adt_bits: FxMap<u32, u8> = FxMap::default();
        for (pdef, flag) in self.collect_bounds(adt_file, &adt_item)? {
            *adt_bits.entry(pdef).or_default() |= flag;
        }
        let traits = super::adt::IMPL_BUILTINS;
        for (j, &pdef) in impl_params.iter().enumerate() {
            let apdef = adt_params[inverse[j] as usize];
            let own = bits.get(&pdef).copied().unwrap_or(0);
            let with_method = own | method_bits.get(&pdef).copied().unwrap_or(0);
            let declared = adt_bits.get(&apdef).copied().unwrap_or(0);
            if with_method & traits & !declared != 0 {
                return Err(self.error(file, node, ADDS_TYPES));
            }
            let impl_sized = !self.out.types.is_unsized_param(pdef) || own & SIZED_BOUND != 0;
            let adt_sized = !self.out.types.is_unsized_param(apdef) || declared & SIZED_BOUND != 0;
            if impl_sized && !adt_sized {
                return Err(self.error(file, node, ADDS_TYPES));
            }
            let missing = declared & traits & !with_method;
            if missing & super::adt::COPY != 0 {
                return Err(self.error(method_file, method_node, NOMINAL_COPY));
            }
            if missing & super::adt::CLONE != 0 {
                return Err(self.error(method_file, method_node, NOMINAL_CLONE));
            }
            // A comparison trait the aggregate declares (`struct S<T:
            // Ord>`, `impl<T> Drop for S<T>`): the reference's trait
            // message at the method.
            if missing != 0 {
                return Err(self.error(method_file, method_node, super::declproof::NOMINAL_TRAIT));
            }
        }
        self.check_type_outlives(file, node, adt_def, method, region_args, &inverse)
    }

    /// Every `P: 'r` requirement of the method's (impl-inclusive)
    /// predicates on an impl type parameter must be the aggregate's, with
    /// an unused impl lifetime replaced by what it must outlive.
    fn check_type_outlives(
        &mut self,
        file: u32,
        node: NodeId,
        adt_def: u32,
        method: u32,
        region_args: &[u32],
        inverse: &[u32],
    ) -> TResult<()> {
        let (_, preds) = self.out.generics_of(method);
        let preds = preds.to_vec();
        // An impl lifetime's target slot: the aggregate parameter it
        // instantiates, [`STATIC_SLOT`] for 'static, or NONE when unused.
        let slot = |r: Region| -> u32 {
            if r == Region::STATIC {
                return STATIC_SLOT;
            }
            match r.as_bound() {
                Some((0, index)) => region_args
                    .iter()
                    .position(|&raw| Region::from_raw(raw).as_bound() == Some((0, index)))
                    .map_or(NONE, |at| at as u32),
                _ => NONE,
            }
        };
        let edges: Vec<(Region, Region)> = preds
            .iter()
            .filter_map(|p| match p.subject {
                Subject::Region(s) => Some((s, p.bound)),
                Subject::Type(_) => None,
            })
            .collect();
        for p in &preds {
            let Subject::Type(t) = p.subject else {
                continue;
            };
            let TyKind::Param { index, .. } = self.out.types.kind(t) else {
                continue;
            };
            let Some(&at) = inverse.get(index as usize) else {
                continue;
            };
            // The lifetimes the bound must outlive, through unused ones.
            let mut targets = Vec::new();
            let mut stack = vec![p.bound];
            let mut seen: Vec<Region> = Vec::new();
            while let Some(r) = stack.pop() {
                if seen.contains(&r) {
                    continue;
                }
                seen.push(r);
                match slot(r) {
                    NONE => stack.extend(edges.iter().filter(|e| e.0 == r).map(|e| e.1)),
                    s => targets.push(s),
                }
            }
            for target in targets {
                if !self.adt_outlives(adt_def, at, target) {
                    return Err(self.error(file, node, ADDS_LIFETIMES));
                }
            }
        }
        Ok(())
    }

    /// Whether aggregate `adt_def` declares or implies that its type
    /// parameter `at` outlives its lifetime parameter `target` (or
    /// 'static for [`STATIC_SLOT`]): its fields' inferred requirements
    /// count, those inside a field aggregate's arguments too
    /// (`slot: Marker<&'a mut T>`, PA19 `destructor-field-traits`).
    fn adt_outlives(&mut self, adt_def: u32, at: u32, target: u32) -> bool {
        let wanted = match target {
            STATIC_SLOT => Region::STATIC,
            index => Region::bound(0, index),
        };
        let types = &self.out.types;
        let states = |p: &Predicate| {
            p.bound == wanted
                && matches!(p.subject, Subject::Type(t)
                    if matches!(types.kind(t), TyKind::Param { index, .. } if index == at))
        };
        let (_, preds) = self.out.generics_of(adt_def);
        if preds.iter().any(states) {
            return true;
        }
        let implied = self.field_outlives(adt_def);
        let types = &self.out.types;
        implied.iter().any(|p| {
            p.bound == wanted
                && matches!(p.subject, Subject::Type(t)
                    if matches!(types.kind(t), TyKind::Param { index, .. } if index == at))
        })
    }
}
