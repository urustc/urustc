//! The semantic view's constructor and struct expression instances
//! (PA20 `field-normalization`): a constructor path's early regions, its
//! fields under them and its instantiated signature; a struct
//! expression's regions and fields. Moved from [`super::semantic`].

use super::body::Body;
use super::infer::T;
use super::semantic::alias;
use super::ty::{List, Region, Subst, TyId, TyKind};
use crate::names::NONE;
use crate::syntax::NodeId;

impl Body<'_, '_> {
    /// A tuple-struct constructor path's item `ty` of `def` in the
    /// semantic view. A constructor's generics are its aggregate's, so
    /// all its lifetimes are early (rustc's `instantiate_value_path`):
    /// the path's written lifetimes, else fresh `item-argument` regions
    /// at `node`. The aggregate is interned first when no type or const
    /// parameter is left, then its field types under those regions alone
    /// (`qualified-existential-captures`, `inherent-generic-
    /// environments`). Without type parameters the item is complete
    /// here; otherwise its regions and fields wait for its type arguments
    /// ([`Body::ctor_use`]).
    pub(super) fn ctor_item(&mut self, node: NodeId, def: u32, ty: TyId) -> TyId {
        let TyKind::FnItem { sig, .. } = self.cx.out.types.kind(ty) else {
            return ty;
        };
        let TyKind::Function {
            binders,
            params,
            result,
            is_unsafe,
            ..
        } = self.cx.out.types.kind(sig)
        else {
            return ty;
        };
        if binders == 0 {
            return ty;
        }
        let owner = self.cx.pred_owner(def);
        // Its goals need the assumptions first.
        if !self.aliases.is_empty() && !self.cx.use_preds(owner).is_empty() {
            self.aliased_env();
        }
        let written = self.written_lifetimes(node);
        let mut regions: Vec<Region> = Vec::with_capacity(binders as usize);
        for at in 0..binders as usize {
            let r = match written.get(at) {
                Some(&r) => r,
                None => self.fresh_region(node, "item-argument"),
            };
            regions.push(r);
        }
        if self.cx.out.types.has_params(result) {
            self.sem.ctor = Some((node, regions));
            return ty;
        }
        self.cx.out.types.substitute(result, &regions);
        for f in self.cx.field_types(owner) {
            self.cx.out.types.substitute(f, &regions);
        }
        let types = &mut self.cx.out.types;
        let items: Vec<TyId> = types.list(params).to_vec();
        let items: Vec<TyId> = items
            .into_iter()
            .map(|t| types.substitute(t, &regions))
            .collect();
        let result = types.substitute(result, &regions);
        let sig = types.function(0, &items, result, is_unsafe);
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let args = types.intern_list(&raws);
        types.intern(TyKind::FnItem {
            def,
            sig,
            args,
            targs: List::EMPTY,
        })
    }

    /// The semantic view's regions of struct expression `node`'s aggregate
    /// `def` named by `path` (PA20 `field-normalization`): the path's
    /// written lifetimes, else fresh `inference` regions at the path. An
    /// aggregate with projected fields ([`Body::literal_projected`])
    /// takes fresh `item-argument` regions at `node`, as a constructor's
    /// ([`Body::ctor_item`]), or those of an `expected` instance of it
    /// the body made (`nested-drop-zero`'s inner `W { .. }`). Empty
    /// without lifetimes.
    pub(super) fn struct_regions(
        &mut self,
        node: NodeId,
        path: NodeId,
        def: u32,
        expected: Option<List>,
    ) -> Vec<Region> {
        if !self.cx.semantics {
            return Vec::new();
        }
        let count = self.cx.out.generics_of(def).0.len();
        if count == 0 {
            return Vec::new();
        }
        if self.cx.params_of(def).is_empty()
            && self.def != NONE
            && let Some(closed) = self.closed_lifetimes(path, count)
        {
            return closed;
        }
        let mut written = self.written_lifetimes(path);
        // An expected instance of a type- or const-generic aggregate
        // gives its regions, the function's lifetimes through their
        // universal aliases, when its fields are projected (`-> S<'a, T>
        // { S { v: x } }` is `S<'1, T>`). Otherwise the regions are
        // fresh, an expectation met by a same-shape coercion.
        let projected = self.literal_projected(def);
        if written.is_empty()
            && projected
            && !self.cx.params_of(def).is_empty()
            && let Some(args) = expected
        {
            let given: Vec<Region> = self
                .cx
                .out
                .types
                .list(args)
                .iter()
                .map(|&r| alias(&self.aliases, Region::from_raw(r)))
                .collect();
            if given.len() == count && given.iter().all(|r| r.as_bound().is_none()) {
                written = given;
            }
        }
        let mut regions: Vec<Region> = Vec::with_capacity(count);
        for at in 0..count {
            let r = match written.get(at) {
                Some(&r) => r,
                None if projected => self.fresh_region(node, "item-argument"),
                None => self.fresh_region(path, "inference"),
            };
            regions.push(r);
        }
        regions
    }

    /// Whether the body's function names a lifetime: an early or late
    /// lifetime parameter, an elided one too (`fn f(r: &u8)`, `fn
    /// f(&self)`; `loop116/s/m8`, `m11`, `m12`; not `fn f<T>(t: T)`,
    /// `m2`). Its impl's lifetimes are not counted: under `impl<'c>` the
    /// reference also creates the body's universal aliases at the struct
    /// expression (`audit/review117/implife_*`, open).
    pub(super) fn names_lifetimes(&self) -> bool {
        if self.def == NONE {
            return false;
        }
        if !self.cx.out.generics_of(self.def).0.is_empty() {
            return true;
        }
        let TyKind::FnItem { sig, .. } = self
            .cx
            .out
            .types
            .kind(self.cx.out.def_ty[self.def as usize])
        else {
            return false;
        };
        matches!(self.cx.out.types.kind(sig), TyKind::Function { binders, .. } if binders > 0)
    }

    /// The semantic view's aggregate `def` of a struct expression under
    /// its `regions` ([`Body::struct_regions`], after the written type
    /// arguments): the aggregate is interned first when it has no type
    /// or const parameter, then its field types under those regions
    /// alone (`field-normalization/conditional-lifetimes`).
    pub(super) fn struct_fields(&mut self, def: u32, regions: &[Region]) {
        if self.cx.params_of(def).is_empty() {
            let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
            let args = self.cx.out.types.intern_list(&raws);
            self.cx.out.types.intern(TyKind::Adt {
                def,
                args,
                targs: List::EMPTY,
            });
        }
        for f in self.cx.field_types(def) {
            self.cx.out.types.substitute(f, regions);
        }
    }

    /// The semantic view's use at `node` of a generic constructor item
    /// `ty` at type arguments `targs`: its signature under the early
    /// regions [`Body::ctor_item`] made, interned once it resolves, and
    /// those regions (for its aggregate's predicates). `None` for another
    /// use.
    pub(super) fn ctor_use(
        &mut self,
        node: NodeId,
        ty: TyId,
        targs: &[T],
    ) -> Option<(T, Vec<Region>)> {
        let (at, regions) = self.sem.ctor.take()?;
        if at != node {
            return None;
        }
        let TyKind::FnItem { def, sig, .. } = self.cx.out.types.kind(ty) else {
            return None;
        };
        let written: Option<Vec<TyId>> = targs.iter().map(|t| t.as_canon()).collect();
        let known = regions.is_empty() && written.is_some() && self.list_known_use(def, targs);
        self.inf.quiet_closed = known;
        // Its fields under its regions; a projection field under its
        // known type arguments too (`loop116/e3`, `e8`).
        for f in self.cx.field_types(self.cx.pred_owner(def)) {
            match &written {
                Some(items) if matches!(self.cx.out.types.kind(f), TyKind::Projection { .. }) => {
                    let s = Subst {
                        regions: Some(&regions),
                        types: items,
                    };
                    self.cx.out.types.subst(f, s)
                }
                _ => self.cx.out.types.substitute(f, &regions),
            };
        }
        let sig = match written {
            Some(_) => self.written_ctor_sig(sig, targs, &regions),
            None => {
                let sig = self.inf.instantiate(&mut self.cx.out.types, sig, targs);
                self.instantiate_late(sig, &regions)
            }
        };
        self.inf.quiet_closed = false;
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let args = self.cx.out.types.intern_list(&raws);
        Some((self.inf.fn_item(def, sig, args, targs), regions))
    }

    /// Constructor signature `sig` at known type arguments `targs` and
    /// early `regions`, instantiated in one pass (the reference: no
    /// partly instantiated `W<'b, u8>` or `fn<'b>(..)`, `loop116/e1`,
    /// `e7`): each parameter under the regions (as its field), then under
    /// the type arguments, a projection there a variable; the aggregate
    /// stays local, interned with the signature as it resolves
    /// (`loop116/e5`), so a `let` of it does not generalize (`c1`).
    fn written_ctor_sig(&mut self, sig: TyId, targs: &[T], regions: &[Region]) -> T {
        let TyKind::Function {
            params,
            result,
            is_unsafe,
            c_abi,
            ..
        } = self.cx.out.types.kind(sig)
        else {
            return T::canon(sig);
        };
        let TyKind::Adt { def: adt, .. } = self.cx.out.types.kind(result) else {
            let sig = self.inf.instantiate(&mut self.cx.out.types, sig, targs);
            return self.instantiate_late(sig, regions);
        };
        let items: Vec<TyId> = self.cx.out.types.list(params).to_vec();
        let mut inputs: Vec<T> = Vec::with_capacity(items.len());
        for p in items {
            let p = self.cx.out.types.substitute(p, regions);
            inputs.push(self.inf.instantiate(&mut self.cx.out.types, p, targs));
        }
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let args = self.cx.out.types.intern_list(&raws);
        let result = self.inf.adt(adt, args, targs);
        self.inf.function_abi(0, &inputs, result, is_unsafe, c_abi)
    }
}
