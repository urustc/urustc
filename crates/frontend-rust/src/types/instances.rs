//! Generic aggregate instances (PA18): one aggregate record per concrete
//! instantiation of a generic struct or enum.
//!
//! A concrete type `S<u8>` (any region arguments) names the record of
//! its erased identity: the template's variants and fields with every
//! field type substituted and erased, its discriminants, derives and
//! representation. [`Adts::of_ty`] selects it, so layouts, cleanup and
//! lowering see the actual field types; [`Adts::variant_in`] maps a
//! template variant to the instance's. Records are created for the types
//! in the table when a pass starts and for the storage they hold by
//! value, so a reference to a growing instantiation is not followed.

use super::adt::{Adt, Adts, Field, Variant};
use super::ty::{List, Subst, TyId, TyKind, Types};
use super::{TResult, TypeError};
use crate::names::{FxSet, NONE};

/// The most aggregate instances.
pub const MAX_RECORDS: usize = 100_000;

const RECORD_LIMIT: &str = "generic aggregate instantiation exceeds its limit";
pub const RECURSIVE: &str = "recursive generic aggregate storage";

/// Adds the aggregates `roots` hold by value, through tuples and arrays,
/// to `work`, to be popped in the order walked: `roots` from the last, a
/// tuple's elements from the first, or from the last if `backward`. A
/// tuple or array met before is not walked again: `(T, T)` nested `n` deep
/// names `2^n` elements (PA45).
fn stored(types: &Types, mut roots: Vec<TyId>, backward: bool, work: &mut Vec<TyId>) {
    let from = work.len();
    let mut seen = FxSet::default();
    while let Some(t) = roots.pop() {
        match types.kind(t) {
            TyKind::Tuple(list) if list != List::EMPTY && seen.insert(t) => {
                let at = roots.len();
                roots.extend_from_slice(types.list(list));
                if !backward {
                    roots[at..].reverse();
                }
            }
            TyKind::Array { elem, .. } if seen.insert(t) => roots.push(elem),
            TyKind::Adt { .. } => work.push(t),
            _ => {}
        }
    }
    work[from..].reverse();
}

impl Adts {
    /// Creates the instance records of the concrete instantiated
    /// aggregate types interned since the last pass and of the storage
    /// they hold by value.
    pub fn instantiate(&mut self, types: &mut Types) -> TResult<()> {
        let (from, end) = (self.scanned, types.len());
        self.scanned = end;
        if from >= end {
            return Ok(());
        }
        let mut work = Vec::new();
        for at in (from as TyId..end as TyId).rev() {
            if let TyKind::Adt { targs, .. } = types.kind(at)
                && targs != List::EMPTY
                && !types.has_params(at)
                && !self.inst_of.contains_key(&at)
            {
                work.push(at);
            }
        }
        if work.is_empty() {
            return Ok(());
        }
        self.records_for(work, types)
    }

    /// Creates the instance records of the aggregates `tys` hold by value
    /// (a normalized projection field's storage, PA20): the types it
    /// names behind references wait for a later pass, as a substituted
    /// field's do, so a reference to a growing instantiation is not
    /// followed.
    pub fn instantiate_storage(&mut self, types: &mut Types, tys: &[TyId]) -> TResult<()> {
        let mut work = Vec::new();
        stored(types, tys.to_vec(), true, &mut work);
        self.records_for(work, types)
    }

    /// Creates the records of the aggregate types on `work` (popped from
    /// its end) and of the storage they hold by value.
    fn records_for(&mut self, mut work: Vec<TyId>, types: &mut Types) -> TResult<()> {
        while let Some(ty) = work.pop() {
            let TyKind::Adt { def, targs, .. } = types.kind(ty) else {
                continue;
            };
            if targs == List::EMPTY || types.has_params(ty) || self.inst_of.contains_key(&ty) {
                continue;
            }
            let Some(&template) = self.of_def.get(&def) else {
                continue;
            };
            let erased = types.erase_regions(ty);
            let TyKind::Adt {
                targs: erased_args, ..
            } = types.kind(erased)
            else {
                unreachable!("erasure keeps an aggregate");
            };
            if let Some(&record) = self.inst_key.get(&(def, erased_args)) {
                self.inst_of.insert(ty, record);
                self.recorded.push(ty);
                continue;
            }
            if self.inst_key.len() >= MAX_RECORDS {
                return Err(TypeError::new(0, 0, RECORD_LIMIT));
            }
            let record = self.copy_record(types, template, erased, erased_args);
            self.inst_key.insert((def, erased_args), record);
            self.inst_of.insert(ty, record);
            self.inst_of.insert(erased, record);
            self.recorded.extend([ty, erased]);
            // The fields' by-value storage needs records for its layout.
            let a = self.adts[record as usize];
            let first = self.variants[a.first as usize].first;
            let last = self.variants[(a.first + a.count - 1) as usize];
            let fields = &self.fields[first as usize..(last.first + last.count) as usize];
            stored(
                types,
                fields.iter().map(|f| f.ty).collect(),
                false,
                &mut work,
            );
        }
        Ok(())
    }

    /// Appends the record of template `template` instantiated by the
    /// erased arguments `targs`; `ty` is the erased instance type.
    fn copy_record(&mut self, types: &mut Types, template: u32, ty: TyId, targs: List) -> u32 {
        let args: Vec<TyId> = types.list(targs).to_vec();
        let t = self.adts[template as usize];
        let record = self.adts.len() as u32;
        let first_variant = self.variants.len() as u32;
        for v in t.first..t.first + t.count {
            let variant = self.variants[v as usize];
            let first = self.fields.len() as u32;
            for f in variant.first..variant.first + variant.count {
                let field = self.fields[f as usize];
                let s = Subst {
                    regions: None,
                    types: &args,
                };
                let substituted = types.subst(field.ty, s);
                self.fields.push(Field {
                    ty: types.erase_regions(substituted),
                    access: field.access,
                });
                self.field_names.push(self.field_names[f as usize]);
            }
            self.variants.push(Variant {
                adt: record,
                first,
                ..variant
            });
            self.discrs.push(self.discrs[v as usize]);
        }
        self.adts.push(Adt {
            ty,
            first: first_variant,
            ..t
        });
        self.template_of.push((record, template));
        record
    }

    /// The instance variant of template variant `variant` in concrete
    /// type `ty`'s record (the variant itself otherwise).
    pub fn variant_in(&self, ty: TyId, variant: u32) -> u32 {
        if variant == NONE {
            return variant;
        }
        let Some(&record) = self.inst_of.get(&ty) else {
            return variant;
        };
        let template = self.variants[variant as usize].adt;
        if template == record {
            return variant;
        }
        self.adts[record as usize].first + (variant - self.adts[template as usize].first)
    }

    /// The type of template field `field` in the instance record of the
    /// concrete type `ty` (regions erased), if `ty` has one.
    pub fn field_in(&self, types: &Types, ty: TyId, field: u32) -> Option<TyId> {
        // A type with its own record needs no erased form (an unsizing
        // target `NonNull<dyn Tr + '_>`, whose erased form is not
        // interned).
        let record = match self.inst_of.get(&ty) {
            Some(&record) => record,
            None => *self.inst_of.get(&types.find_erased(ty)?)?,
        };
        let template = self.template_of_ty(types, ty)?;
        let a = self.adts[template as usize];
        let v = (a.first..a.first + a.count).find(|&v| {
            let variant = self.variants[v as usize];
            (variant.first..variant.first + variant.count).contains(&field)
        })?;
        let iv = self.adts[record as usize].first + (v - a.first);
        let at = self.variants[iv as usize].first + (field - self.variants[v as usize].first);
        Some(self.fields[at as usize].ty)
    }

    /// The template of instance record `record` (the record itself
    /// otherwise).
    pub fn template_of(&self, record: u32) -> u32 {
        match self.template_of.binary_search_by_key(&record, |&(r, _)| r) {
            Ok(at) => self.template_of[at].1,
            Err(_) => record,
        }
    }

    /// Rejects a generic aggregate that holds itself by value through
    /// its fields, whatever its arguments.
    pub fn check_generic_recursion(
        &self,
        types: &Types,
        generic: impl Fn(u32) -> bool,
    ) -> Result<(), u32> {
        let n = self.adts.len();
        // 0 unvisited, 1 on the walk, 2 done.
        let mut state = vec![0u8; n];
        for root in 0..n as u32 {
            let def = match types.kind(self.adts[root as usize].ty) {
                TyKind::Adt { def, .. } => def,
                _ => NONE,
            };
            if state[root as usize] != 0 || !generic(def) {
                continue;
            }
            let mut stack: Vec<(u32, Vec<u32>)> = vec![(root, self.held(types, root))];
            state[root as usize] = 1;
            while let Some((adt, pending)) = stack.last_mut() {
                let adt = *adt;
                match pending.pop() {
                    Some(next) if state[next as usize] == 1 => return Err(next),
                    Some(next) if state[next as usize] == 0 => {
                        state[next as usize] = 1;
                        let held = self.held(types, next);
                        stack.push((next, held));
                    }
                    Some(_) => {}
                    None => {
                        state[adt as usize] = 2;
                        stack.pop();
                    }
                }
            }
        }
        Ok(())
    }

    /// The template records the fields of record `adt` hold by value.
    fn held(&self, types: &Types, adt: u32) -> Vec<u32> {
        let a = self.adts[adt as usize];
        let mut out = Vec::new();
        for v in a.first..a.first + a.count {
            for f in self.variant_fields(v) {
                let mut stack = vec![f.ty];
                while let Some(t) = stack.pop() {
                    match types.kind(t) {
                        TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
                        TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => {
                            stack.push(elem)
                        }
                        TyKind::Adt { def, .. } => {
                            if let Some(&inner) = self.of_def.get(&def) {
                                out.push(inner);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        out
    }
}
