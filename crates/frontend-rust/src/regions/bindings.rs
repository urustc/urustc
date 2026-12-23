//! Object binding requirements (PA23 `lifetimes/supertrait-bindings`).
//!
//! An object keeps the equalities its principal's supertraits bind for
//! `Self` (`trait P<'a, T>: It<Item = &'a T>`; [`ObjectClosure::fixed`]).
//! Their values' outlives requirements are the object's own: required
//! where its type is written and implied by a signature naming it, as
//! part of its well-formedness ([`Rx::dyn_wf`]), and required again at
//! each borrow of a place holding it ([`Rx::require_bindings`]) and at
//! each closure capturing one, after its body's other requirements
//! (`Walk::release_captures`). The principal's own where-clauses are
//! neither. Declarations read the same requirements in
//! `types::declbindings`.
//!
//! A value's requirements are not its well-formedness (the reference's,
//! probes `student.tests/pa23/probes/bindings/v*.rs`): each reference's
//! referent outlives its region, through tuples, arrays, slices,
//! aggregate arguments and referents ([`Rx::binding_pairs`]); a referent's
//! parts are its regions and type parameters through references, raw
//! pointers, tuples, arrays, slices and aggregate arguments, and an
//! object's own lifetime ([`Rx::binding_parts`]). A function pointer
//! requires nothing, nor does an aggregate's where-clause: `Item = fn(&'a
//! T)`, `*mut &'a T`, `&'a fn(T)`, `W<'a, T>` for `struct W<'a, T: 'a>`
//! and `&'a dyn It<Item = T>` imply no `T: 'a`. Nor does a projection of
//! the principal's value: `Item = &'a T::X` implies no `T::X: 'a`
//! (probes `student.tests/pa23/probes/review/d01`, `g07`, `g10`).
//!
//! A value is walked under its object's frame (the principal's lifetimes
//! and `Self` then its type arguments) without interning a substituted
//! copy: an object's binding requirements are read at every use of its
//! type, and each call's formal object has fresh regions.
//!
//! [`ObjectClosure::fixed`]: crate::types::objcoerce::ObjectClosure

use std::rc::Rc;

use super::rty::{self, RTy};
use super::{Rg, Rx};
use crate::types::binding_holds_reference;
use crate::types::ty::{Region, TyKind};

/// An equality a principal's supertrait bound fixes: its associated type,
/// its value over the principal's own parameters, and the principal
/// lifetimes the value names.
pub(super) struct Fixed {
    decl: u32,
    value: RTy,
    lifetimes: Vec<u32>,
}

/// An object's arguments: its principal's lifetimes (`None` for its own
/// binder's) and `Self` then its type arguments.
struct Frame {
    regions: Vec<Option<Rg>>,
    types: Vec<RTy>,
}

impl Frame {
    /// The graph region of `r` in a value under the frame; `None` for a
    /// bound one.
    fn region(&self, r: Region) -> Option<Rg> {
        match r.as_bound() {
            Some((0, i)) => self.regions.get(i as usize).copied().flatten(),
            Some(_) => None,
            None => rty::rg(r),
        }
    }
}

impl Rx<'_> {
    /// Pushes the binding requirements of object `ty` (those of the
    /// values it does not write itself; one naming a lifetime of its own
    /// binder is skipped); whether it has any value to walk.
    pub(super) fn object_bindings(&mut self, ty: RTy, out: &mut Vec<(Rg, Rg)>) -> bool {
        if !self.any_bindings {
            return false;
        }
        let TyKind::Dynamic {
            shape, args, targs, ..
        } = self.rt.kind(ty)
        else {
            return false;
        };
        let s = self.rt.t.dyn_shape(shape);
        let (principal, written) = (s.principal, s.assoc.to_vec());
        let Some(fixed) = self.principal_values(principal) else {
            return false;
        };
        let regions: Vec<Option<Rg>> = self
            .rt
            .list(args)
            .iter()
            .map(|&raw| rty::rg(Region::from_raw(raw)))
            .collect();
        let items = self.rt.list(targs);
        let mut types = Vec::with_capacity(items.len() + 1);
        types.push(ty);
        types.extend_from_slice(&items[..items.len() - written.len()]);
        let frame = Frame { regions, types };
        let start = out.len();
        for f in fixed.iter() {
            let own = f
                .lifetimes
                .iter()
                .any(|&i| frame.regions.get(i as usize).is_some_and(Option::is_none));
            if !written.contains(&f.decl) && !own {
                self.binding_pairs(f.value, Some(&frame), out);
            }
        }
        crate::types::dedup_from(out, start);
        true
    }

    /// The equalities trait `principal`'s supertrait bounds fix whose
    /// values hold a reference (the others require nothing:
    /// [`binding_holds_reference`]), imported once per trait; `None` without one.
    fn principal_values(&mut self, principal: u32) -> Option<Rc<[Fixed]>> {
        if let Some(found) = self.principal_fixed.get(&principal) {
            return found.clone();
        }
        let typed = self.typed;
        let mut values = Vec::new();
        for &(decl, _, v) in typed
            .object_closures
            .get(&principal)
            .map_or(&[][..], |c| &c.fixed)
        {
            if !binding_holds_reference(&typed.types, v) {
                continue;
            }
            let value = self.rt.import(&typed.types, v, &mut |r, _| r);
            let mut lifetimes = Vec::new();
            self.rt.visit(value, 0, &mut |r, depth| {
                if let Some((d, i)) = r.as_bound()
                    && d == depth
                    && !lifetimes.contains(&i)
                {
                    lifetimes.push(i);
                }
            });
            values.push(Fixed {
                decl,
                value,
                lifetimes,
            });
        }
        let values: Option<Rc<[Fixed]>> = (!values.is_empty()).then(|| values.into());
        self.principal_fixed.insert(principal, values.clone());
        values
    }

    /// The outlives requirements of binding value `ty` (under `frame`
    /// when it is a principal's): each reference's referent outlives its
    /// region ([`Rx::binding_parts`]), through tuples, arrays, slices,
    /// aggregate arguments and referents. A value never reaches its own
    /// object again (an object requires nothing here).
    fn binding_pairs(&mut self, ty: RTy, frame: Option<&Frame>, out: &mut Vec<(Rg, Rg)>) {
        match self.rt.kind(ty) {
            TyKind::Param { index, .. } => {
                if let Some(&t) = frame.and_then(|f| f.types.get(index as usize)) {
                    self.binding_pairs(t, None, out);
                }
            }
            TyKind::Reference {
                region, referent, ..
            } => {
                let short = match frame {
                    Some(f) => f.region(region),
                    None => rty::rg(region),
                };
                if let Some(short) = short {
                    self.binding_parts(referent, short, frame, out);
                }
                self.binding_pairs(referent, frame, out);
            }
            TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                for item in self.rt.list(items).to_vec() {
                    self.binding_pairs(item, frame, out);
                }
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                self.binding_pairs(elem, frame, out)
            }
            _ => {}
        }
    }

    /// The pairs `ty: short` needs of a binding value's referent `ty`: its
    /// regions and type parameters through references, raw pointers,
    /// tuples, arrays, slices and aggregate arguments; an object's own
    /// lifetime; nothing of a function pointer or of a projection of the
    /// principal's value. An object argument's other types are the
    /// general components' ([`Rx::outlives`]).
    fn binding_parts(
        &mut self,
        ty: RTy,
        short: Rg,
        frame: Option<&Frame>,
        out: &mut Vec<(Rg, Rg)>,
    ) {
        let region = |r: Region| match frame {
            Some(f) => f.region(r),
            None => rty::rg(r),
        };
        match self.rt.kind(ty) {
            TyKind::Param { index, .. } if frame.is_some() => {
                if let Some(&t) = frame.and_then(|f| f.types.get(index as usize)) {
                    self.binding_parts(t, short, None, out);
                }
            }
            TyKind::Reference {
                region: r,
                referent,
                ..
            } => {
                out.extend(region(r).map(|r| (r, short)));
                self.binding_parts(referent, short, frame, out);
            }
            TyKind::Adt { args, targs, .. } => {
                for raw in self.rt.list(args).to_vec() {
                    out.extend(region(Region::from_raw(raw)).map(|r| (r, short)));
                }
                for item in self.rt.list(targs).to_vec() {
                    self.binding_parts(item, short, frame, out);
                }
            }
            TyKind::Tuple(items) => {
                for item in self.rt.list(items).to_vec() {
                    self.binding_parts(item, short, frame, out);
                }
            }
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pointer { pointee: elem, .. } => self.binding_parts(elem, short, frame, out),
            TyKind::Dynamic { region: r, .. } => out.extend(region(r).map(|r| (r, short))),
            TyKind::Function { .. } | TyKind::Prim(_) | TyKind::Never => {}
            // A projection of the principal's own value requires nothing
            // (the reference's: `Item = &'a T::X` or `&'a <Self as O>::X`
            // implies and requires no `T::X: 'a`, nor `T: 'a`; probes
            // `student.tests/pa23/probes/review/d01`, `g07`, `g10`).
            _ if frame.is_some() => {}
            // An object argument's type parameter or projection: the
            // general components (`dyn Tr<'a, U::X>` of `Item = &'a T`
            // implies `U::X: 'a`, `g08`).
            _ => self.outlives(ty, short, out),
        }
    }

    /// Requires at `source` the binding requirements of the objects `ty`
    /// holds, as object binding requirements (a borrow of a place holding
    /// an object requires them again, where the reference blames them:
    /// `supertrait-bindings/required-at-use`; so does a closure's capture
    /// of one). Each part type is visited once.
    pub(super) fn require_bindings(&mut self, ty: RTy, source: u32) {
        if !self.any_bindings {
            return;
        }
        let mut pairs = std::mem::take(&mut self.pairs);
        pairs.clear();
        let mut stack = vec![ty];
        let mut seen = crate::names::FxSet::default();
        while let Some(t) = stack.pop() {
            if !seen.insert(t) {
                continue;
            }
            self.object_bindings(t, &mut pairs);
            self.rt.t.push_parts(t, &mut stack);
        }
        for &(long, short) in &pairs {
            self.g.require_as(long, short, source, true);
        }
        self.pairs = pairs;
    }
}
