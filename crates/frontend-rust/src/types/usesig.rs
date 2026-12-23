//! The semantic views' order of the types that a use with known type
//! arguments instantiates (`f::<u8>` for `fn f<T: A>(x: (T::O,)) -> [T; 2]`).
//!
//! The reference instantiates the signature as written: first the types
//! naming no projection, then each projection, its arguments first, then the
//! rest in normal form, the result before the inputs. A projection's
//! arguments are written and normal in turn, its application is over the
//! written ones and its value follows. Over arguments that name a parameter
//! or a region the application over the normal arguments follows instead,
//! and the value is met where the normal form holds it. A family's
//! application is over the normal arguments alone and is met as its value.
//! Where a declared equality decided a projection of the header, the whole
//! written signature comes first, and these steps take what it gave.

use super::body::Body;
use super::infer::T;
use super::traits::TraitRef;
use super::ty::{Given, List, Subst, TyId, TyKind};
use crate::names::{DefKind, FxMap};
use std::rc::Rc;

/// A use's instantiated types so far, by their templates.
struct UseTypes<'a> {
    args: &'a [TyId],
    env: Rc<Vec<TraitRef>>,
    /// As written, families normalized.
    written: Given,
    /// In normal form.
    normal: Given,
    /// The projections an equality decided, by what it gave.
    decided: FxMap<TyId, TyId>,
    /// Each projection's value.
    values: FxMap<TyId, TyId>,
    /// The templates whose types without projections are listed, and those
    /// whose projections are.
    plain: FxMap<TyId, ()>,
    seen: FxMap<TyId, ()>,
}

impl Body<'_, '_> {
    /// Lists the types of function or constructor `def`'s signature at type
    /// arguments `targs` in the reference's order, if they are known;
    /// whether it did.
    pub(super) fn list_known_use(&mut self, def: u32, targs: &[T]) -> bool {
        if !self.cx.semantics || self.inf.probing() {
            return false;
        }
        let args: Option<Vec<TyId>> = (targs.iter())
            .map(|&t| self.inf.shallow(t).as_canon())
            .collect();
        let Some(args) = args else {
            return false;
        };
        let function = self.cx.k.defs[def as usize].kind == DefKind::Function;
        // One with late lifetimes is instantiated as its header normalized it.
        let declared = self.cx.out.assoc.declared_fns.get(&def).copied();
        let declared = declared.filter(|&item| self.signature_types(item).is_some());
        let item = declared.unwrap_or(self.cx.out.def_ty[def as usize]);
        let types = &mut self.cx.out.types;
        let TyKind::FnItem { sig, .. } = types.kind(item) else {
            return false;
        };
        let TyKind::Function { params, result, .. } = types.kind(sig) else {
            return false;
        };
        let known = (def, types.intern_list(&args));
        if !types.has_params(sig) || self.names_region_projection(sig) {
            return false;
        }
        if self.sem.known_uses.insert(known, ()).is_some() {
            return true;
        }
        let inputs = self.cx.out.types.list(params).to_vec();
        let mut u = UseTypes {
            args: &args,
            env: self.env(),
            written: Given::default(),
            normal: Given::default(),
            decided: self.decided_projections(def).into_iter().collect(),
            values: FxMap::default(),
            plain: FxMap::default(),
            seen: FxMap::default(),
        };
        // What an equality decided is listed as written once.
        if !u.decided.is_empty() {
            self.list_written(def, &args);
        }
        // An `impl` over parameters of its own leaves them to the last step.
        let inherent = self.cx.out.inherent.members.contains_key(&def);
        if !inherent || self.cx.own_param_count(def) == args.len() {
            // (So is a result whose fields name projections.)
            let owing = match self.cx.out.types.kind(result) {
                TyKind::Adt { def, .. } => {
                    (self.cx.field_types(def).iter()).any(|&f| self.cx.out.types.has_projections(f))
                }
                _ => false,
            };
            for &ty in inputs.iter().chain((!owing).then_some(&result)) {
                self.list_plain(ty, &mut u);
            }
        }
        // A constructor's projections over open arguments follow its item.
        let types = &self.cx.out.types;
        if function
            || !args
                .iter()
                .any(|&t| types.has_params(t) || types.mentions_region(t))
        {
            for &ty in inputs.iter().chain([&result]) {
                self.list_projections(ty, &mut u);
            }
        }
        // Regions are proved before the normal form is met, an `impl` type
        // resolved.
        let types = &self.cx.out.types;
        if !types.has_opaques(sig) && !args.iter().any(|&t| types.mentions_region(t)) {
            self.normal_use(sig, &mut u);
        }
        true
    }

    /// Whether type `ty` names a projection with lifetime arguments.
    fn names_region_projection(&self, ty: TyId) -> bool {
        let types = &self.cx.out.types;
        types.has_projections(ty)
            && (self.cx.projections_in(vec![ty]).into_keys()).any(
                |t| matches!(types.kind(t), TyKind::Projection { args, .. } if args != List::EMPTY),
            )
    }

    /// Lists the parts of template `ty` that name no projection.
    fn list_plain(&mut self, ty: TyId, u: &mut UseTypes<'_>) {
        let ty = u.decided.get(&ty).copied().unwrap_or(ty);
        let types = &mut self.cx.out.types;
        if !types.has_params(ty) || u.plain.insert(ty, ()).is_some() {
            return;
        }
        if !types.has_projections(ty) {
            let under = Subst {
                regions: None,
                types: u.args,
            };
            types.subst_given(ty, under, &mut u.normal);
            return;
        }
        for part in types.parts_of(ty) {
            self.list_plain(part, u);
        }
    }

    /// Lists the projections template `ty` names.
    fn list_projections(&mut self, ty: TyId, u: &mut UseTypes<'_>) {
        let ty = u.decided.get(&ty).copied().unwrap_or(ty);
        let types = &self.cx.out.types;
        if !types.has_projections(ty) || u.seen.insert(ty, ()).is_some() {
            return;
        }
        if matches!(types.kind(ty), TyKind::Projection { .. }) {
            self.written_use(ty, u);
            return;
        }
        for part in types.parts_of(ty) {
            self.list_projections(part, u);
        }
    }

    /// Template `ty` at the use as written, listed.
    fn written_use(&mut self, ty: TyId, u: &mut UseTypes<'_>) -> TyId {
        if let Some(done) = u.written.get(ty) {
            return done;
        }
        if let Some(&given) = u.decided.get(&ty) {
            let done = self.written_use(given, u);
            u.written.set(ty, done);
            return done;
        }
        let types = &self.cx.out.types;
        let parts = match types.has_projections(ty) {
            true => types.parts_of(ty),
            false => Vec::new(),
        };
        let mut written = Vec::with_capacity(parts.len());
        for &part in &parts {
            written.push(self.written_use(part, u));
        }
        let kind = self.cx.out.types.kind(ty);
        let TyKind::Projection { def, owner, .. } = kind else {
            let under = Subst {
                regions: None,
                types: u.args,
            };
            return self.cx.out.types.subst_given(ty, under, &mut u.written);
        };
        let mut normal = Vec::with_capacity(parts.len());
        for &part in &parts {
            normal.push(self.normal_use(part, u));
        }
        let types = &mut self.cx.out.types;
        let family = types.family_counts(def) != (0, 0);
        let open = (normal.iter()).any(|&t| types.has_params(t) || types.mentions_region(t));
        let mut apply = |targs: &[TyId]| {
            let targs = types.intern_list(targs);
            types.intern(TyKind::Projection {
                def,
                owner,
                args: List::EMPTY,
                targs,
            })
        };
        let mut application = apply(if family { &normal } else { &written });
        if open && !family {
            apply(&normal);
        }
        let mark = self.cx.out.types.listing_mark();
        let targs = self.cx.out.types.intern_list(&normal);
        let over = self.cx.out.types.intern(TyKind::Projection {
            def,
            owner,
            args: List::EMPTY,
            targs,
        });
        let env = u.env.clone();
        let value = self.cx.normalize_keeping(over, &env);
        self.cx.out.types.unlist_normalized(over, mark);
        u.values.insert(ty, value);
        if family || !open {
            self.normal_use(ty, u);
        }
        if family {
            application = value;
        }
        u.written.set(ty, application);
        application
    }

    /// Template `ty` at the use in normal form, listed.
    fn normal_use(&mut self, ty: TyId, u: &mut UseTypes<'_>) -> TyId {
        if let Some(done) = u.normal.get(ty) {
            return done;
        }
        if let Some(&given) = u.decided.get(&ty) {
            let done = self.normal_use(given, u);
            u.normal.set(ty, done);
            return done;
        }
        if matches!(self.cx.out.types.kind(ty), TyKind::Projection { .. }) {
            if !u.values.contains_key(&ty) {
                self.written_use(ty, u);
            }
            let value = u.values[&ty];
            self.cx.out.types.reveal_parts(value);
            u.normal.set(ty, value);
            return value;
        }
        // A signature's result comes first.
        if let TyKind::Function { result, .. } = self.cx.out.types.kind(ty) {
            self.normal_use(result, u);
        }
        if self.cx.out.types.has_projections(ty) {
            for part in self.cx.out.types.parts_of(ty) {
                self.normal_use(part, u);
            }
        }
        let under = Subst {
            regions: None,
            types: u.args,
        };
        self.cx.out.types.subst_given(ty, under, &mut u.normal)
    }
}
