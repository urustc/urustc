//! Header rules of traits, trait members, trait impl members and
//! inherent impls, checked even when nothing uses them:
//!
//! - a trait method has inherited visibility, is not `safe` or `const`;
//!   a required one binds its parameters by plain identifiers or `_`
//!   and its receiver without `mut`; a typed receiver is `Self` behind
//!   references;
//! - a trait impl method has inherited visibility, a body, and no
//!   `const`, `async` or `safe` qualifier;
//! - a trait's supertraits cannot relax `Sized`; a trait's parameter
//!   defaults are well-formed, sized where their parameter is, and meet
//!   its built-in bounds;
//! - a closed where-clause subject of a trait or inherent impl has its
//!   built-in bounds (no trivial bounds).

use super::{Cx, TResult};
use crate::names::{DefKind, NONE};
use crate::syntax::{ItemKind, Kind, NodeId, Safety};

const TRAIT_QUALIFIERS: &str =
    "trait methods require inherited visibility and cannot be explicitly safe";
const CONST_METHOD: &str = "trait methods cannot be const";
const IMPL_QUALIFIERS: &str = "trait implementation methods require inherited visibility, a body, and supported function qualifiers";
const REQUIRED_PATTERN: &str = "required trait parameters must be identifiers or wildcards";
const REQUIRED_MUT_RECEIVER: &str = "required trait receivers cannot have mutable bindings";
const RECEIVER_SHAPE: &str = "receiver must be Self or a reference to Self";
pub(super) const RELAXED_SUPER: &str = "relaxed Sized bounds require a declared type parameter";
const DEFAULT_WF: &str = "parameter default must be well-formed and satisfy sizedness";
/// A trait impl's `Self` or trait argument fails the structural sizedness
/// obligations of a use (rustc E0277: `impl A for [str]`, `&[[u8]]`).
const HEADER_WF: &str = "trait implementation header must be well-formed";
/// An inherent impl's target fails the same obligations (`impl
/// S<[[u8]]> {}`).
const INHERENT_WF: &str = "inherent implementation target must be well-formed";

impl Cx<'_> {
    /// A trait member's qualifiers and, without a body, its parameter
    /// patterns.
    pub(super) fn check_member_header(&self, method: u32) -> TResult<()> {
        let (file, node, item) = self.item_of(method);
        let ItemKind::Function(sig) = item.kind else {
            return Ok(());
        };
        if item.vis.get().is_some() || sig.safety == Safety::Safe {
            return Err(self.error(file, node, TRAIT_QUALIFIERS));
        }
        if sig.is_const {
            let message = if sig.is_async {
                super::asyncfn::CONST
            } else {
                CONST_METHOD
            };
            return Err(self.error(file, node, message));
        }
        if sig.body.is_some() {
            return Ok(());
        }
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        for &raw in ast.list(sig.params) {
            let Kind::Parameter { pat, ty } = ast.node(NodeId::from_index(raw)).kind else {
                continue;
            };
            match ast.node(pat).kind {
                Kind::Binding {
                    mutable,
                    by_ref,
                    name,
                    sub,
                } => {
                    let is_self = &source.text[name.range()] == "self";
                    if mutable && is_self {
                        return Err(self.error(file, pat, REQUIRED_MUT_RECEIVER));
                    }
                    if mutable || by_ref || sub.is_some() {
                        return Err(self.error(file, pat, REQUIRED_PATTERN));
                    }
                }
                Kind::Wildcard => {}
                // `&self`, `&mut self`, `&'a self`.
                _ if ty.is_none() => {}
                _ => return Err(self.error(file, pat, REQUIRED_PATTERN)),
            }
        }
        Ok(())
    }

    /// A trait member's typed `self` receiver, once its signature is
    /// elaborated: the trait's `Self` behind references.
    pub(super) fn check_member_receiver(
        &self,
        method: u32,
        self_term: super::ty::TyId,
    ) -> TResult<()> {
        let (file, _, item) = self.item_of(method);
        let ItemKind::Function(sig) = item.kind else {
            return Ok(());
        };
        let ast = &self.k.files[file as usize].ast;
        let Some(&first) = ast.list(sig.params).first() else {
            return Ok(());
        };
        let param = NodeId::from_index(first);
        let Kind::Parameter { pat, ty: Some(_) } = ast.node(param).kind else {
            return Ok(());
        };
        if !self.is_self_binding(file, pat) {
            return Ok(());
        }
        let types = &self.out.types;
        let super::ty::TyKind::FnItem { sig, .. } = types.kind(self.out.def_ty[method as usize])
        else {
            return Ok(());
        };
        let super::ty::TyKind::Function { params, .. } = types.kind(sig) else {
            return Ok(());
        };
        let t = self.receiver_referent(types.list(params)[0], self_term);
        if t != self_term {
            return self.unproved_receiver(file, param, RECEIVER_SHAPE);
        }
        Ok(())
    }

    /// Typed receiver `param` reaches no `Self` by its shape: `message`,
    /// unless the crate's own receiver traits decide it
    /// ([`super::receiver`]).
    pub(super) fn unproved_receiver(
        &self,
        file: u32,
        param: NodeId,
        message: &'static str,
    ) -> TResult<()> {
        match self.proves_receivers() {
            true => Ok(()),
            false => Err(self.error(file, param, message)),
        }
    }

    /// A typed receiver's `Self` position: behind references and a source
    /// core's `Pin` (the `pin` language item, which rustc's
    /// `LegacyReceiver` impls admit: core's `self: Pin<&mut Self>`).
    /// It stops at `target` (an aggregate's up to its lifetimes: an impl
    /// on `Pin<Ptr>` takes `self: Pin<&mut Self>`).
    pub(super) fn receiver_referent(
        &self,
        mut t: super::ty::TyId,
        target: super::ty::TyId,
    ) -> super::ty::TyId {
        use super::ty::TyKind;
        let types = &self.out.types;
        let own = match types.kind(target) {
            TyKind::Adt { def, targs, .. } => Some((def, targs)),
            _ => None,
        };
        loop {
            let same = match (types.kind(t), own) {
                (TyKind::Adt { def, targs, .. }, Some((own, own_targs))) => {
                    def == own
                        && (targs == own_targs || super::assoc::same_erased(types, t, target))
                }
                _ => t == target,
            };
            if same {
                return t;
            }
            match types.kind(t) {
                super::ty::TyKind::Reference { referent, .. } => t = referent,
                // `Pin<P>`, and the receivers rustc's `Receiver` chain
                // reaches through alloc's `Box`, `Rc` and `Arc`.
                super::ty::TyKind::Adt { def, targs, .. }
                    if self
                        .item_lang_as(def, |s| matches!(s, "pin" | "owned_box").then_some(()))
                        .is_some()
                        || self
                            .item_attr_value(def, "rustc_diagnostic_item", |s| {
                                matches!(s, "Rc" | "Arc").then_some(())
                            })
                            .is_some() =>
                {
                    match types.list(targs).first() {
                        Some(&inner) => t = inner,
                        None => return t,
                    }
                }
                _ => return t,
            }
        }
    }

    /// A trait impl member's qualifiers and body.
    pub(super) fn check_impl_member_header(&self, method: u32) -> TResult<()> {
        let (file, node, item) = self.item_of(method);
        let ItemKind::Function(sig) = item.kind else {
            return Ok(());
        };
        if item.vis.get().is_some()
            || sig.is_const
            || sig.safety == Safety::Safe
            || sig.body.is_none()
        {
            return Err(self.error(file, node, IMPL_QUALIFIERS));
        }
        Ok(())
    }

    /// The header rules of every trait and impl, in definition order,
    /// once derives and trait predicates are known.
    pub(super) fn check_headers(&mut self) -> TResult<()> {
        for def in self.k.own_defs() {
            let d = &self.k.defs[def as usize];
            if d.file == NONE {
                continue;
            }
            match d.kind {
                DefKind::Trait | DefKind::TraitAlias
                    if self.out.traits.of_def.contains_key(&def) =>
                {
                    self.check_trait_header(def)?
                }
                // A trait impl's too (rustc's trivial where-clause
                // check; `header-demand/self-target-unbound` lowers its
                // `Self::Missing` subject here).
                DefKind::SelfType
                    if self.out.inherent.selfs.contains_key(&def)
                        || self.out.traits.impl_of.contains_key(&def) =>
                {
                    let (file, node, item) = self.item_of(def);
                    if let Some(&imp) = self.out.traits.impl_of.get(&def) {
                        let tref = self.out.traits.impls[imp as usize].tref;
                        let targs: Vec<super::ty::TyId> = self.out.types.list(tref.targs).to_vec();
                        for t in targs {
                            if !self.out.types.is_well_formed(t) || !self.tail_formed(t) {
                                return Err(self.error(file, node, HEADER_WF));
                            }
                        }
                    } else if let Some(info) = self.out.inherent.selfs.get(&def) {
                        // An inherent impl's target too (rustc E0277 for
                        // `impl S<[[u8]]> {}`; a member's signature reports
                        // it first when it names `Self`).
                        let t = info.template;
                        if !self.out.types.is_well_formed(t) || !self.tail_formed(t) {
                            return Err(self.error(file, node, INHERENT_WF));
                        }
                    }
                    let lifetimes = self
                        .impl_frames
                        .get(&def)
                        .map(|f| f.lifetimes.clone())
                        .unwrap_or_default();
                    self.check_closed_wheres(file, &item, &lifetimes)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// A trait's relaxed supertraits, parameter defaults and closed
    /// where-clauses.
    fn check_trait_header(&mut self, def: u32) -> TResult<()> {
        let (file, _, item) = self.item_of(def);
        for (bfile, bound) in self.self_bounds(def) {
            if let Kind::Bound { maybe: true, .. } =
                self.k.files[bfile as usize].ast.node(bound).kind
            {
                return Err(self.error(bfile, bound, RELAXED_SUPER));
            }
        }
        let params: Vec<super::generics::ParamDecl> = self.params_of(def).to_vec();
        for p in params.iter().filter(|p| p.default != NONE) {
            let default = self.param_default(def, p)?;
            if p.is_const() {
                continue;
            }
            let node = NodeId::from_index(p.node);
            let types = &self.out.types;
            if !types.has_params(default)
                && (!types.is_well_formed(default)
                    || (!types.is_unsized_param(p.def) && !types.is_sized(default)))
            {
                return Err(self.error(file, node, DEFAULT_WF));
            }
            self.check_default_bounds(p.def, default, node, file)?;
        }
        let self_def = self.out.traits.decls[self.out.traits.of_def[&def] as usize].self_def;
        let lifetimes = self
            .impl_frames
            .get(&self_def)
            .map(|f| f.lifetimes.clone())
            .unwrap_or_default();
        self.check_closed_wheres(file, &item, &lifetimes)?;
        Ok(())
    }
}
