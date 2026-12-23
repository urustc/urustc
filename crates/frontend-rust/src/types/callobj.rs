//! Callable trait objects (PA24): `dyn Fn(A) -> R`, `dyn FnMut(..)` and
//! `dyn FnOnce(..)`.
//!
//! A callable principal's parenthesized arguments lower as a callable
//! bound's do ([`Cx::lower_callable_sig`]): a function pointer signature
//! whose binder holds the object's `for<..>` lifetimes and the inputs'
//! elided ones. The object is `TyKind::Dynamic` with the callable trait
//! as its principal, no binder of its own, no equalities, and the
//! signature as its one type argument, so `dyn Fn(A) -> R` is the
//! application `Fn<Self, fn(A) -> R>` the callable goals use
//! ([`super::callable`]).
//!
//! Its closure is the callable family below its kind: `Fn` then `FnMut`
//! then `FnOnce`, each over the object's signature (rustc's supertraits
//! `Fn: FnMut: FnOnce`), so an object of a stronger kind meets a weaker
//! callable goal and upcasts to a weaker object.
//!
//! A user trait's callable supertrait (`trait Apply: Fn(u8) -> u8`)
//! joins its object closure the same way: the callable application over
//! the bound's signature (the trait's parameters substituted by the
//! application's arguments), then the weaker kinds. A call of such an
//! object takes the strongest callable application of its closure.

use super::elab::Lower;
use super::infer::T;
use super::objcoerce::ObjectClosure;
use super::solve::Outcome;
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult, UNSUPPORTED};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId};

/// The callable kind and signature of object type `ty`, when its
/// principal is a callable trait.
pub fn callable_object(k: &crate::names::Crate, types: &Types, ty: TyId) -> Option<(u8, TyId)> {
    let TyKind::Dynamic { shape, targs, .. } = types.kind(ty) else {
        return None;
    };
    let kind = k.callable_kind(types.dyn_shape(shape).principal)?;
    Some((kind, *types.list(targs).first()?))
}

/// The index of application `new` in closure `out`, pushed when new.
pub(super) fn closure_app(out: &mut ObjectClosure, new: TraitRef) -> u32 {
    match out.apps.iter().position(|a| *a == new) {
        Some(j) => j as u32,
        None => {
            out.apps.push(new);
            (out.apps.len() - 1) as u32
        }
    }
}

impl Cx<'_> {
    /// The callable application of callable supertrait bound `bound`
    /// (kind `kind`, in file `file`) of a trait whose lifetimes are
    /// `lifetimes`, at an application's `regions` and `targs` (`Self`
    /// first).
    pub(super) fn callable_super(
        &mut self,
        file: u32,
        (bound, kind): (NodeId, u8),
        lifetimes: &[(u32, u32)],
        (regions, targs): (&[Region], &[TyId]),
    ) -> Option<TraitRef> {
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound {
            value,
            has_binder,
            binders,
            ..
        } = ast.node(bound).kind
        else {
            return None;
        };
        let last = match ast.node(value).kind {
            Kind::Path { segments, .. } => {
                ast.list(segments).last().map(|&s| NodeId::from_index(s))
            }
            _ => Some(value),
        };
        let Some(Kind::Applied {
            args,
            output,
            paren: true,
            ..
        }) = last.map(|s| ast.node(s).kind)
        else {
            return None;
        };
        let inputs: Vec<NodeId> = ast
            .list(args)
            .iter()
            .map(|&a| NodeId::from_index(a))
            .collect();
        let late = if has_binder {
            self.binder_lifetimes(file, binders)
        } else {
            Vec::new()
        };
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, super::elab::Mode::Signature, None, &mut nodes);
        lower.declare(lifetimes.to_vec());
        let sig = self
            .lower_callable_sig(&mut lower, value, (&inputs, output), late)
            .ok()?
            .as_canon()?;
        let sig = self.out.types.subst(
            sig,
            Subst {
                regions: Some(regions),
                types: targs,
            },
        );
        let targs = self.out.types.intern_list(&[*targs.first()?, sig]);
        Some(TraitRef {
            def: self.k.library.fn_traits + 3 * u32::from(kind),
            args: List::EMPTY,
            targs,
        })
    }

    /// The callable kind and signature a call of object type `ty` takes:
    /// its callable principal's, or the strongest callable application
    /// of its principal's closure.
    /// A source core's callable object's kind and signature (PA33): its
    /// `Fn`-family principal's input tuple and its `Output` binding under
    /// the object's binder (`dyn Fn(i32, i32) -> i32` gives `fn(i32, i32)
    /// -> i32`), the signature a closure under it deduces.
    pub(super) fn source_object_sig(&mut self, ty: TyId) -> Option<(u8, TyId)> {
        let TyKind::Dynamic { shape, targs, .. } = self.out.types.kind(ty) else {
            return None;
        };
        let s = self.out.types.dyn_shape(shape);
        let (principal, binders, assoc) = (s.principal, s.binders, s.assoc.to_vec());
        let kind = self.out.traits.lang_of(principal)?.callable_kind()?;
        let items = self.out.types.list(targs).to_vec();
        let n = items.len().checked_sub(assoc.len())?;
        let TyKind::Tuple(inputs) = self.out.types.kind(*items[..n].first()?) else {
            return None;
        };
        let at = assoc
            .iter()
            .position(|&d| self.k.name(self.k.defs[d as usize].name) == "Output")?;
        let params = self.out.types.list(inputs).to_vec();
        Some((
            kind,
            self.out
                .types
                .function(binders, &params, items[n + at], false),
        ))
    }

    pub(super) fn object_callable(&mut self, ty: TyId) -> Option<(u8, TyId)> {
        if let Some(found) = callable_object(self.k, &self.out.types, ty) {
            return Some(found);
        }
        let TyKind::Dynamic { shape, .. } = self.out.types.kind(ty) else {
            return None;
        };
        let principal = self.out.types.dyn_shape(shape).principal;
        if principal == NONE {
            return None;
        }
        let closure = self.object_closure(principal);
        let kind = closure
            .apps
            .iter()
            .filter_map(|a| self.k.callable_kind(a.def))
            .min()?;
        let opened = super::objcoerce::open_object(&mut self.out.types, ty)?;
        let mut targs = vec![ty];
        targs.extend_from_slice(opened.trait_targs());
        let apps = self
            .out
            .closure_apps_of(&closure, &opened.regions, &targs, 0);
        let app = apps
            .iter()
            .find(|a| self.k.callable_kind(a.def) == Some(kind))?;
        Some((kind, *self.out.types.list(app.targs).get(1)?))
    }

    /// Lowers callable principal `def` (kind `kind`) of the object at
    /// `node`, written `value` under bound `bound`, with auto traits
    /// `autos` and object lifetime `region`: the object type.
    pub(super) fn lower_callable_object(
        &mut self,
        lower: &mut Lower<'_>,
        (bound, value): (NodeId, NodeId),
        def: u32,
        autos: &[u32],
        region: Region,
    ) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let late: Vec<u32> = match ast.node(bound).kind {
            Kind::Bound {
                has_binder: true,
                binders,
                ..
            } => self.binder_lifetimes(file, binders),
            _ => Vec::new(),
        };
        let last = match ast.node(value).kind {
            Kind::Path { segments, .. } => {
                ast.list(segments).last().map(|&s| NodeId::from_index(s))
            }
            _ => Some(value),
        };
        let Some(Kind::Applied {
            args,
            output,
            paren: true,
            ..
        }) = last.map(|s| ast.node(s).kind)
        else {
            return Err(self.error(file, value, UNSUPPORTED));
        };
        let inputs: Vec<NodeId> = ast
            .list(args)
            .iter()
            .map(|&a| NodeId::from_index(a))
            .collect();
        let mark = self.out.types.len() as TyId;
        let sig = self.lower_callable_sig(lower, value, (&inputs, output), late)?;
        let Some(sig) = sig.as_canon() else {
            return Err(self.error(file, value, UNSUPPORTED));
        };
        // Its closure, which mono's slot layout reads.
        self.object_closure(def);
        let view = self
            .types_view
            .then(|| self.callable_object_view(def, sig, mark));
        let shape = self.out.types.intern_dyn_shape(def, 0, &[], autos);
        let ty = self.out.types.dynamic(shape, &[], &[sig], region);
        if let Some(Some(parts)) = view {
            self.out.callable_objects.insert(sig, parts);
        }
        Ok(T::canon(ty))
    }

    /// The plain types view's library callable traits (PA41
    /// `edition-tokens/bare-bounds-2018`), as the reference declares them
    /// before the crate's items: `FnOnce`'s `Self`, `Args` and `Output`
    /// projection, then `FnMut`'s and `Fn`'s `Self` and `Args`, each with
    /// its definition row.
    pub(super) fn declare_callable_view(&mut self) {
        let first = self.k.library.fn_traits;
        if !self.types_view || first == NONE {
            return;
        }
        for kind in [2u32, 1, 0] {
            let def = first + 3 * kind;
            let types = &mut self.out.types;
            let this = types.intern(TyKind::Param {
                def: def + 1,
                index: 0,
            });
            let args = types.intern(TyKind::Param {
                def: def + 2,
                index: 1,
            });
            self.out
                .callable_rows
                .extend([(def + 1, this), (def + 2, args)]);
            if kind == 2 {
                let targs = self.out.types.intern_list(&[this, args]);
                let output = self.out.types.intern(TyKind::Projection {
                    def: def + 3,
                    owner: def,
                    args: List::EMPTY,
                    targs,
                });
                self.out.callable_rows.push((def + 3, output));
            }
        }
    }

    /// The plain types view's forms of a library callable object over
    /// signature `sig` (interned from `mark`, which the view hides): the
    /// principal's `<Self as FnOnce<Args>>::Output` over its own `Self`
    /// and `Args`, the arguments tuple, and the projection over it, as the
    /// reference lowers the parenthesized sugar. The tuple and output.
    fn callable_object_view(&mut self, def: u32, sig: TyId, mark: TyId) -> Option<(TyId, TyId)> {
        let TyKind::Function { params, result, .. } = self.out.types.kind(sig) else {
            return None;
        };
        if sig >= mark {
            self.out.types.seal(sig);
        }
        let once = self.k.library.fn_traits + 6;
        let types = &mut self.out.types;
        let this = types.intern(TyKind::Param {
            def: def + 1,
            index: 0,
        });
        let args = types.intern(TyKind::Param {
            def: def + 2,
            index: 1,
        });
        let output = |types: &mut super::ty::Types, a: TyId| {
            let targs = types.intern_list(&[this, a]);
            types.intern(TyKind::Projection {
                def: once + 3,
                owner: once,
                args: List::EMPTY,
                targs,
            })
        };
        output(types, args);
        let inputs: Vec<TyId> = types.list(params).to_vec();
        let tuple = types.tuple(&inputs);
        output(types, tuple);
        Some((tuple, result))
    }

    /// The object closure of callable trait `def` of kind `kind`: its
    /// family from its kind down, each over `[Self, signature]`.
    pub(super) fn callable_closure(&mut self, def: u32, kind: u8) -> ObjectClosure {
        let types = &mut self.out.types;
        let this = types.intern(TyKind::Param {
            def: def + 1,
            index: 0,
        });
        let sig = types.intern(TyKind::Param {
            def: def + 2,
            index: 1,
        });
        let targs = types.intern_list(&[this, sig]);
        let base = def - 3 * u32::from(kind);
        let mut out = ObjectClosure::default();
        for k in kind..3 {
            let at = out.apps.len() as u32;
            out.apps.push(TraitRef {
                def: base + 3 * u32::from(k),
                args: List::EMPTY,
                targs,
            });
            out.supers
                .push(if k < 2 { vec![at + 1] } else { Vec::new() });
        }
        out
    }
}

impl super::body::Body<'_, '_> {
    /// Selects callable goal `object: Kind(sig)` for a callable object:
    /// its kind is at least as strong and its signature meets `sig`.
    pub(super) fn select_callable_object(
        &mut self,
        kind: u8,
        subject: T,
        sig: T,
    ) -> Option<Outcome> {
        let ty = self.resolve(subject)?;
        let (own, object_sig) = self.cx.object_callable(ty)?;
        if own > kind {
            return Some(Outcome::Failed);
        }
        let opened = self.instantiate_call(self.root, T::canon(object_sig));
        self.inf.probe();
        let ok = self.inf.unify(opened, sig, &self.cx.out.types).is_ok();
        self.inf.rollback();
        if !ok {
            return Some(Outcome::Failed);
        }
        let _ = self.inf.unify(opened, sig, &self.cx.out.types);
        Some(Outcome::Proved)
    }
}
