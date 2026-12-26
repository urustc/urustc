//! Type and const parameters: declarations, built-in bounds and the
//! argument lists of generic uses.
//!
//! Every function, aggregate and alias declares its type and const
//! parameters once, before any signature is elaborated, so a use may name
//! an item whose signature is not elaborated yet. A parameter's identity is
//! its definition and its ordinal among its owner's type and const
//! parameters ([`TyKind::Param`], [`TyKind::ConstParam`]); a substitution
//! replaces parameters by ordinal ([`super::ty::Subst`]).
//!
//! A use's arguments are resolved in one simultaneous environment: written
//! arguments in order, then each omitted parameter's default substituted
//! with the arguments before it. A default is elaborated once, on first
//! use; one open on the elaboration path is a cycle.

use super::elab::{Lower, Mode};
use super::features::Feature;
use super::infer::{T, VarKind};
use super::traits::Lang;
use super::ty::{self, Region, Subst, TyId, TyKind};
use super::{Cx, TResult, UNSUPPORTED};
use crate::configuration::Platform;
use crate::literal::IntTy;
use crate::names::{DefKind, NONE, Ns, node_key, walk};
use crate::syntax::{GenericKind, Kind, LitValue, NodeId, TyFlavor, UnOp};

const LIFETIME_ORDER: &str = "lifetime parameters must precede type and const parameters";
const FN_DEFAULT: &str = "function generic parameters cannot have defaults";
/// A parameter's explicit `Sized` bound (beside [`super::adt::COPY`] and
/// [`super::adt::CLONE`] in a bound set).
pub const SIZED_BOUND: u8 = 16;
const IMPL_DEFAULT: &str = "impl generic parameters cannot have defaults";
const DEFAULT_ORDER: &str = "generic parameters with defaults must be trailing";
const CONST_TYPE: &str = "invalid const parameter type";
const AGGREGATE_FEATURE: &str =
    "aggregate const parameter types require min_adt_const_params or adt_const_params";
const PARAM_TY_MARKER: &str = "const parameter type must implement actual ConstParamTy";
const PARAM_TY_CHILD: &str =
    "ConstParamTy implementation requires every real child to implement actual ConstParamTy";
const PARAM_TY_SOURCE: &str =
    "aggregate const parameters require actual source marker declarations";
const PARAM_TY_MISSING: &str = "const parameter type requires actual ConstParamTy";
const DEFAULT_CYCLE: &str = "recursive generic default";
const MISSING: &str = "missing required generic argument";
pub(super) const EXTRA: &str = "too many generic arguments";
pub(super) const VALUE_COUNT: &str = "incorrect number of type and const arguments";
pub(super) const TYPE_KIND: &str = "unsupported type annotation";
pub const CONST_KIND: &str = "unsupported value declaration";
pub const CONST_GENERIC: &str = "constant expression cannot use an enclosing generic parameter";
pub const LENGTH_TYPE: &str = "array length term must have type usize";
const RELAXED_TWICE: &str = "type parameter has repeated relaxed Sized bounds";
pub(super) const TRAIT_ARGS: &str = "builtin traits do not accept generic arguments";
const UNUSED_ALIAS: &str = "unused type parameter in alias";
const INT_RANGE: &str = "integer literal is out of range for its type";

/// The default of a parameter being elaborated.
const DEFAULT_OPEN: TyId = NONE - 1;

/// One type or const parameter of an item.
#[derive(Clone, Copy, Debug)]
pub struct ParamDecl {
    pub def: u32,
    /// The parameter as a type: [`TyKind::Param`] or
    /// [`TyKind::ConstParam`].
    pub term: TyId,
    /// A const parameter's value type, or [`NONE`].
    pub ty: TyId,
    /// The parameter's generic node in its owner's file.
    pub node: u32,
    /// The default's syntax node, or [`NONE`].
    pub default: u32,
}

impl ParamDecl {
    pub fn is_const(&self) -> bool {
        self.ty != NONE
    }
}

/// Whether source parameter `param` is an argument-position `impl`
/// type's ([`crate::names::apit`]).
pub fn is_synthetic(k: &crate::names::Crate, param: &ParamDecl) -> bool {
    if param.node == NONE || param.ty != NONE {
        return false;
    }
    let Some(d) = k.defs.get(param.def as usize) else {
        return false;
    };
    let ast = &k.files[d.file as usize].ast;
    ast.has_impl_params()
        && ast
            .impl_param_source(NodeId::from_index(param.node))
            .is_some()
}

/// How a use supplies the arguments a path omits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Omitted {
    /// A type: each omitted parameter takes its default.
    Default,
    /// A value or pattern path: without written arguments every
    /// parameter is inferred, otherwise omitted ones take their default.
    Infer,
}

/// The built-in traits a bound may name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Builtin {
    Copy,
    Clone,
    Sized,
}

impl Cx<'_> {
    /// Declares the parameters of every aggregate, the type and const
    /// parameters of every trait, then every Drop impl's; functions and the
    /// other impls declare theirs in definition order with their
    /// signatures, and an alias with its target (the declaration order).
    pub fn declare_params(&mut self) -> TResult<()> {
        let k = self.k;
        for def in k.own_defs() {
            let d = &k.defs[def as usize];
            if d.file == NONE {
                continue;
            }
            // An alias declares its parameters as its target is
            // elaborated ([`Self::alias_target`]).
            if matches!(d.kind, DefKind::Struct | DefKind::Enum) {
                self.declare_item_params(def)?;
                // A header before its own may name it with its lifetimes
                // (`struct P<'a, I = Q<'a>>(&'a I);` before `Q`).
                let (file, _, item) = self.item_of(def);
                let lifetimes = self.declared_lifetimes(file, &item);
                if !lifetimes.is_empty() {
                    let params = (lifetimes.iter())
                        .map(|&(def, _)| super::LifetimeParam { def, early: true });
                    self.record_generics(def, params, Vec::new());
                }
            }
        }
        self.declare_trait_params()?;
        // A Drop impl's parameters are its method's (early, first).
        for self_def in self.drops.impls.clone() {
            self.declare_item_params(self_def)?;
            let range = self.out.generics.get(&self_def).map(|g| g.params);
            let Some(range) = range else {
                continue;
            };
            let members: Vec<u32> = self
                .drops
                .methods
                .get(&self_def)
                .cloned()
                .unwrap_or_default();
            for method in members {
                self.out.generics.entry(method).or_default().params = range;
            }
        }
        Ok(())
    }

    pub(super) fn declare_item_params(&mut self, def: u32) -> TResult<()> {
        self.declare_params_after(def, &[])
    }

    /// Declares `def`'s type and const parameters after its owner's
    /// `prefix` (a member's parameters follow its trait's or impl's,
    /// whose indices they continue).
    pub(super) fn declare_params_after(&mut self, def: u32, prefix: &[ParamDecl]) -> TResult<()> {
        let (file, _, item) = self.item_of(def);
        if item.generics == crate::syntax::ListId::EMPTY && prefix.is_empty() {
            return Ok(());
        }
        let kind = self.k.defs[def as usize].kind;
        let source = &self.k.files[file as usize];
        let ast = &source.ast;
        let nodes: Vec<NodeId> = ast
            .list(item.generics)
            .iter()
            .filter_map(|&raw| walk::active(ast, &source.configured, NodeId::from_index(raw)))
            .collect();
        let first = self.out.params.len() as u32;
        for p in prefix {
            self.out.params.push(*p);
            self.out.param_defaults.push(NONE);
        }
        let mut typed = false;
        let mut defaulted = false;
        let mut index = prefix.len() as u32;
        for node in nodes {
            let ast = &self.k.files[file as usize].ast;
            let Kind::Generic(id) = ast.node(node).kind else {
                continue;
            };
            let g = *ast.generic(id);
            if g.kind == GenericKind::Lifetime {
                if typed {
                    return Err(self.error(file, node, LIFETIME_ORDER));
                }
                continue;
            }
            typed = true;
            match g.default {
                Some(_) if kind == DefKind::Function => {
                    return Err(self.error(file, node, FN_DEFAULT));
                }
                Some(_) if kind == DefKind::SelfType => {
                    return Err(self.error(file, node, IMPL_DEFAULT));
                }
                Some(_) => defaulted = true,
                None if defaulted => return Err(self.error(file, node, DEFAULT_ORDER)),
                None => {}
            }
            let Some(&pdef) = self.def_at.get(&node_key(file, node.index())) else {
                return Err(self.error(file, node, UNSUPPORTED));
            };
            let (term, ty) = match g.kind {
                GenericKind::Const => {
                    let Some(ty_node) = g.ty else {
                        return Err(self.error(file, node, CONST_TYPE));
                    };
                    let ty = self.const_param_type(file, (node, pdef), ty_node)?;
                    let term = self.out.types.intern(TyKind::ConstParam {
                        def: pdef,
                        index,
                        ty,
                    });
                    (term, ty)
                }
                _ => {
                    let (written, implied) = self.relaxed(file, &item, node, pdef)?;
                    if written && implied {
                        self.out.types.note_resized(pdef);
                    }
                    (self.out.types.param(pdef, index, !written || implied), NONE)
                }
            };
            self.out.param_terms.insert(pdef, term);
            self.out.params.push(ParamDecl {
                def: pdef,
                term,
                ty,
                node: node.index(),
                default: g.default.map_or(NONE, NodeId::index),
            });
            self.out.param_defaults.push(NONE);
            index += 1;
        }
        let end = self.out.params.len() as u32;
        if end > first {
            self.out.generics.entry(def).or_default().params = (first, end);
        }
        // An inherent member's bounds on its impl's parameters are its
        // own call obligations ([`Self::inherent_member`]).
        if self.out.inherent.members.contains_key(&def) || self.is_trait_member(def) {
            let own = first as usize + prefix.len();
            for (pdef, flag) in self.collect_bounds(file, &item)? {
                if self.out.params[own..end as usize]
                    .iter()
                    .any(|p| p.def == pdef)
                {
                    *self.out.records.param_bounds.entry(pdef).or_default() |= flag;
                } else if flag & (super::adt::COPY | super::adt::CLONE | super::adt::CMP_TRAITS)
                    != 0
                {
                    // An owner parameter's: assumed in the member's body.
                    let flag =
                        flag & (super::adt::COPY | super::adt::CLONE | super::adt::CMP_TRAITS);
                    self.out
                        .records
                        .member_bounds
                        .entry(def)
                        .or_default()
                        .push((pdef, flag));
                }
            }
            // A trait member's where clauses on `Self` too (core's
            // `Iterator::cycle`: `Self: [const] Clone` for `Cycle::new`).
            if let Some(&t) = self.out.traits.member_of.get(&def) {
                let self_def = self.out.traits.decls[t as usize].self_def;
                let bits = self.self_member_bounds(file, &item, self_def)?
                    & (super::adt::COPY | super::adt::CLONE | super::adt::CMP_TRAITS);
                if bits != 0 {
                    self.out
                        .records
                        .member_bounds
                        .entry(def)
                        .or_default()
                        .push((self_def, bits));
                }
            }
            return Ok(());
        }
        self.param_bounds(file, &item)
    }

    /// A const parameter's type: an integer, `bool` or `char`, possibly
    /// through an alias, or under `adt_const_params` (or its `min_` form)
    /// a struct, enum, array or tuple. Whether it implements the
    /// `const_param_ty` language item is checked after every trait use
    /// ([`Cx::check_const_param_types`]): always for an aggregate, for a
    /// scalar when the crate declares the item (a `no_core` crate).
    fn const_param_type(
        &mut self,
        file: u32,
        (node, pdef): (NodeId, u32),
        ty_node: NodeId,
    ) -> TResult<TyId> {
        let mut nodes = Vec::new();
        let t = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            self.lower(&mut lower, ty_node)
        };
        let ty = match t {
            Ok(t) => t.as_canon().expect("declaration types are canonical"),
            Err(error) if error.message == UNSUPPORTED => {
                return Err(self.error(file, node, CONST_TYPE));
            }
            Err(error) => return Err(error),
        };
        let scalar = ty == ty::BOOL || ty == ty::CHAR || ty::as_int(ty).is_some();
        let aggregate = matches!(
            self.out.types.kind(ty),
            TyKind::Adt { .. } | TyKind::Array { .. } | TyKind::Tuple(_)
        );
        if !scalar && !aggregate {
            return Err(self.error(file, node, CONST_TYPE));
        }
        if aggregate && !self.feature(file, Feature::AdtConstParams) {
            return Err(self.error(file, node, AGGREGATE_FEATURE));
        }
        // Only a source core declares the marker (the reference; rustc
        // requires the library's `ConstParamTy` derive, which urustc's
        // library lacks).
        let marker = self.out.traits.lang_trait(Lang::ConstParamTy);
        if aggregate && marker.is_none() && !self.k.no_core {
            return Err(self.error(file, node, PARAM_TY_SOURCE));
        }
        self.record_nodes(file, &nodes);
        // A source core's scalar parameter needs the marker only where it
        // declares one or requests aggregate parameters.
        if aggregate
            || marker.is_some()
            || self.k.no_core && self.feature(file, Feature::AdtConstParams)
        {
            self.const_param_checks.push((pdef, file, node, ty));
        }
        Ok(ty)
    }

    /// Checks that each recorded const parameter type implements the
    /// `const_param_ty` language item, in definition order, after every
    /// trait use (the reference). A `no_core` crate without the item has
    /// no const parameter types.
    pub(super) fn check_const_param_types(&mut self) -> TResult<()> {
        let mut checks = std::mem::take(&mut self.const_param_checks);
        checks.sort_by_key(|c| c.0);
        checks.dedup_by_key(|c| c.0);
        let marker = self.out.traits.lang_trait(Lang::ConstParamTy);
        for (_, file, node, ty) in checks {
            let mark = self.out.types.mark();
            let Some(m) = marker else {
                return Err(self.error(file, node, PARAM_TY_MISSING));
            };
            let held = self.proves(&[], m, &[ty], &[], 0, file, node);
            self.out.types.rollback(mark);
            if !held? {
                return Err(self.error(file, node, PARAM_TY_MARKER));
            }
        }
        Ok(())
    }

    /// Checks a `const_param_ty` impl's children: every field of its
    /// aggregate `Self` (an array's element, a tuple's elements) meets
    /// the item too, under the impl's assumptions; else the error is at
    /// the impl (`invalid-child`), after its own requirements.
    pub(super) fn check_const_param_impl(&mut self, at: u32) -> TResult<()> {
        let imp = &self.out.traits.impls[at as usize];
        let (self_def, tref) = (imp.self_def, imp.tref);
        if self.out.traits.lang_of(tref.def) != Some(Lang::ConstParamTy) {
            return Ok(());
        }
        let mark = self.out.types.mark();
        let checked = self.const_param_children(self_def, tref);
        self.out.types.rollback(mark);
        if !checked? {
            let (file, node, _) = self.item_of(self_def);
            return Err(self.error(file, node, PARAM_TY_CHILD));
        }
        Ok(())
    }

    /// Whether every child of `tref`'s `Self` meets `tref`'s trait.
    fn const_param_children(
        &mut self,
        self_def: u32,
        tref: super::traits::TraitRef,
    ) -> TResult<bool> {
        let types = &self.out.types;
        let subject = types.list(tref.targs)[0];
        let mut children: Vec<TyId> = Vec::new();
        match types.kind(subject) {
            TyKind::Adt { def, args, targs } => {
                let Some(&index) = self.out.records.of_def.get(&def) else {
                    return Ok(true);
                };
                let adt = &self.out.records.adts[index as usize];
                let regions: Vec<Region> = types
                    .list(args)
                    .iter()
                    .map(|&raw| Region::from_raw(raw))
                    .collect();
                let targs: Vec<TyId> = types.list(targs).to_vec();
                for v in
                    &self.out.records.variants[adt.first as usize..(adt.first + adt.count) as usize]
                {
                    children.extend(
                        (v.first..v.first + v.count)
                            .map(|f| self.out.records.fields[f as usize].ty),
                    );
                }
                if !targs.is_empty() || !regions.is_empty() {
                    for child in &mut children {
                        *child = self.out.types.subst(
                            *child,
                            Subst {
                                regions: Some(&regions),
                                types: &targs,
                            },
                        );
                    }
                }
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => children.push(elem),
            TyKind::Tuple(list) => children.extend_from_slice(types.list(list)),
            _ => return Ok(true),
        }
        let env = self.assumptions(self_def);
        let (file, node, _) = self.item_of(self_def);
        for child in children {
            if !self.proves(&env, tref.def, &[child], &[], 0, file, node)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether a type parameter is relaxed by `?Sized` (or a bound on the
    /// `meta_sized`/`pointee_sized` language item), inline or in a
    /// where-clause, and whether a bound sizes it again ([`Cx::bound_sizes`]:
    /// `Sized`, Copy, Clone, or a trait whose `Self` is sized; rustc: `T:
    /// ?Sized + Sized`, `where T: Sized` after `T: ?Sized`, `T: ?Sized +
    /// Tr` with `trait Tr: Sized`); a second `?Sized` is an error.
    fn relaxed(
        &self,
        file: u32,
        item: &crate::syntax::Item,
        param: NodeId,
        pdef: u32,
    ) -> TResult<(bool, bool)> {
        let ast = &self.k.files[file as usize].ast;
        let mut count = 0;
        let mut hierarchy = false;
        let mut implied = false;
        let mut check = |bound: NodeId| -> TResult<()> {
            if let Kind::Bound { maybe: true, .. } = ast.node(bound).kind {
                count += 1;
                if count > 1 {
                    return Err(self.error(file, bound, RELAXED_TWICE));
                }
            } else if self.bound_sizes(file, bound) {
                implied = true;
            } else if let super::traits::Sizing::Trait(d) = self.sizing_bound(file, bound)
                && self.out.traits.lang_of(d) == Some(super::traits::Lang::Unsized)
            {
                // A source core's `T: MetaSized` or `T: PointeeSized`
                // replaces the default `Sized` (the sized hierarchy).
                hierarchy = true;
            }
            Ok(())
        };
        if let Kind::Generic(id) = ast.node(param).kind {
            for &raw in ast.list(ast.generic(id).bounds) {
                check(NodeId::from_index(raw))?;
            }
        }
        for &raw in ast.list(item.where_clause) {
            let Kind::Where {
                subject, bounds, ..
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            if self.reference(file, subject, Ns::Type) == Some(pdef) {
                for &bound in ast.list(bounds) {
                    check(NodeId::from_index(bound))?;
                }
            }
        }
        Ok((count > 0 || hierarchy, implied))
    }

    /// Records the built-in Copy and Clone bounds an item's inline
    /// bounds and where-clauses place on its type parameters.
    fn param_bounds(&mut self, file: u32, item: &crate::syntax::Item) -> TResult<()> {
        let builtin = super::adt::COPY | super::adt::CLONE;
        for (pdef, flag) in self.collect_bounds(file, item)? {
            *self.out.records.param_bounds.entry(pdef).or_default() |= flag;
            // Selection's view of them ([`Typed::where_closed`]).
            if self.semantics && flag & builtin != 0 {
                *self.out.param_caps.entry(pdef).or_default() |= flag & builtin;
            }
        }
        // So is a Copy/Clone where-clause on a composite subject, for each
        // parameter it names (`impl<X> A for W<X> where W<X>: Copy` is not
        // selected for an alias's `<W<T> as A>::Out`).
        if self.semantics {
            for (subject, flag, _) in self.builtin_wheres(file, item)? {
                if flag & builtin != 0 {
                    for pdef in self.named_params(file, subject) {
                        *self.out.param_caps.entry(pdef).or_default() |= flag & builtin;
                    }
                }
            }
        }
        Ok(())
    }

    /// The type parameters type node `node` names, by definition.
    fn named_params(&self, file: u32, node: NodeId) -> Vec<u32> {
        let ast = &self.k.files[file as usize].ast;
        let mut out = Vec::new();
        let (mut stack, mut kids) = (vec![node], Vec::new());
        while let Some(n) = stack.pop() {
            if matches!(ast.node(n).kind, Kind::Name | Kind::Path { .. })
                && let Some(d) = self.reference(file, n, crate::names::Ns::Type)
                && self.k.defs[d as usize].kind == crate::names::DefKind::Generic
                && !out.contains(&d)
            {
                out.push(d);
            }
            kids.clear();
            crate::names::walk::children(ast, n, &mut kids);
            stack.extend(kids.iter().copied());
        }
        out
    }

    /// The built-in bounds an item's generics and where-clauses put on
    /// parameters: [`super::adt::COPY`], [`super::adt::CLONE`],
    /// [`SIZED_BOUND`] and comparison trait ([`super::cmptraits`]) bits
    /// per parameter definition.
    pub fn collect_bounds(&self, file: u32, item: &crate::syntax::Item) -> TResult<Vec<(u32, u8)>> {
        let ast = &self.k.files[file as usize].ast;
        let mut found: Vec<(u32, NodeId)> = Vec::new();
        for &raw in ast.list(item.generics) {
            let Some(node) = walk::active(
                ast,
                &self.k.files[file as usize].configured,
                NodeId::from_index(raw),
            ) else {
                continue;
            };
            let Kind::Generic(id) = ast.node(node).kind else {
                continue;
            };
            let Some(&pdef) = self.def_at.get(&node_key(file, node.index())) else {
                continue;
            };
            for &bound in ast.list(ast.generic(id).bounds) {
                found.push((pdef, NodeId::from_index(bound)));
            }
        }
        for &raw in ast.list(item.where_clause) {
            let Kind::Where {
                subject, bounds, ..
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            let Some(pdef) = self.reference(file, subject, Ns::Type) else {
                continue;
            };
            if self.k.defs[pdef as usize].kind != DefKind::Generic {
                continue;
            }
            for &bound in ast.list(bounds) {
                found.push((pdef, NodeId::from_index(bound)));
            }
        }
        let mut out = Vec::new();
        for (pdef, bound) in found {
            let flag = self.bound_flag(file, bound)?;
            if flag == 0 {
                continue;
            }
            out.push((pdef, flag));
        }
        Ok(out)
    }

    /// The built-in bits bound node `bound` gives its subject.
    fn bound_flag(&self, file: u32, bound: NodeId) -> TResult<u8> {
        // `?Sized` relaxes rather than bounds.
        if let Kind::Bound { maybe: true, .. } = self.k.files[file as usize].ast.node(bound).kind {
            return Ok(0);
        }
        Ok(match self.builtin_bound(file, bound)? {
            Some(Builtin::Copy) => super::adt::COPY | super::adt::CLONE,
            Some(Builtin::Clone) => super::adt::CLONE,
            Some(Builtin::Sized) => SIZED_BOUND,
            None if let Some(bits) = self.cmp_bound(file, bound)? => bits,
            // A user trait's built-in supertraits hold for its
            // subjects. A source core's `copy` and `clone` language
            // traits are the built-in ones (`const-trait-transport`).
            _ => match self.user_trait_of(file, bound) {
                Some(t) => {
                    self.builtin_implied(t)
                        & (super::adt::COPY | super::adt::CLONE | super::adt::CMP_TRAITS)
                }
                None => 0,
            },
        })
    }

    /// The built-in bits a member's where clauses put on `Self` (named
    /// by `self_def`): `fn valid<const N: usize>(v: Simd<Self, N>) where
    /// Self: SimdElement` (portable SIMD's `Sealed`).
    pub(super) fn self_member_bounds(
        &self,
        file: u32,
        item: &crate::syntax::Item,
        self_def: u32,
    ) -> TResult<u8> {
        let ast = &self.k.files[file as usize].ast;
        let mut bits = 0;
        for &raw in ast.list(item.where_clause) {
            let Kind::Where {
                subject, bounds, ..
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            if self.reference(file, subject, Ns::Type) != Some(self_def) {
                continue;
            }
            for &bound in ast.list(bounds) {
                bits |= self.bound_flag(file, NodeId::from_index(bound))?;
            }
        }
        Ok(bits)
    }

    /// The built-in trait a trait bound names, if any.
    pub(super) fn builtin_bound(&self, file: u32, bound: NodeId) -> TResult<Option<Builtin>> {
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound { value, .. } = ast.node(bound).kind else {
            return Ok(None);
        };
        let Some(def) = self.reference(file, value, Ns::Type) else {
            return Ok(None);
        };
        let d = &self.k.defs[def as usize];
        if d.kind != DefKind::BuiltinTrait || d.file != NONE {
            return Ok(None);
        }
        let lib = &self.k.library;
        let builtin = match self.k.name(d.name) {
            "Copy" if d.scope == lib.marker => Builtin::Copy,
            "Sized" if d.scope == lib.marker => Builtin::Sized,
            "Clone" if d.scope == lib.clone => Builtin::Clone,
            _ => return Ok(None),
        };
        if !self.path_args(file, value).is_empty() {
            return Err(self.error(file, value, TRAIT_ARGS));
        }
        Ok(Some(builtin))
    }

    /// The type and const parameters of `def`, in declaration order.
    pub fn params_of(&self, def: u32) -> &[super::generics::ParamDecl] {
        self.out.params_of(def)
    }

    /// Whether `param` is an argument-position `impl` type's synthetic
    /// parameter ([`crate::names::apit`]), whose argument no path writes.
    pub fn is_synthetic(&self, param: &ParamDecl) -> bool {
        self.out.is_synthetic(self.k, param)
    }

    /// How many of `params` a path may write: all but the trailing
    /// synthetic ones (rustc: `f::<u8>` of `fn f<T>(_: T, _: impl Copy)`
    /// writes `T`, the `impl` type's is inferred).
    pub fn explicit_count(&self, params: &[ParamDecl]) -> usize {
        self.out.explicit_count(self.k, params)
    }

    /// The identity arguments of `def`: its own parameters.
    pub fn identity_targs(&mut self, def: u32) -> ty::List {
        let terms: Vec<TyId> = self.params_of(def).iter().map(|p| p.term).collect();
        self.out.types.intern_list(&terms)
    }

    /// The type of an aggregate over its own parameters.
    pub fn identity_type(&mut self, def: u32) -> TyId {
        let base = self.out.def_ty[def as usize];
        let targs = self.identity_targs(def);
        if targs == ty::List::EMPTY {
            return base;
        }
        let count = self.out.generics_of(def).0.len() as u32;
        let identity: Vec<u32> = (0..count).map(|i| Region::bound(0, i).raw()).collect();
        let args = self.out.types.intern_list(&identity);
        self.out.types.intern(TyKind::Adt { def, args, targs })
    }

    /// The type and const arguments a path segment writes for `def`,
    /// with omitted parameters supplied as `omitted` says. `node` is the
    /// path (the error position of a count mismatch).
    pub fn type_args(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        written: &[NodeId],
        def: u32,
        omitted: Omitted,
    ) -> TResult<Vec<T>> {
        self.type_args_with(lower, node, written, def, omitted, &[])
    }

    /// [`Self::type_args`] after the arguments `prefix` of `def`'s first
    /// parameters (a trait's `Self`).
    pub fn type_args_with(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        written: &[NodeId],
        def: u32,
        omitted: Omitted,
        prefix: &[T],
    ) -> TResult<Vec<T>> {
        let file = lower.file;
        let path = lower.path_lifetimes.take();
        let params: Vec<ParamDecl> = self.params_of(def)[prefix.len()..].to_vec();
        let written = self.positional_args(file, written);
        // A synthetic parameter's argument is never written.
        let explicit = match omitted {
            Omitted::Infer => self.explicit_count(&params),
            Omitted::Default => params.len(),
        };
        if written.len() > explicit {
            let message = match omitted {
                Omitted::Infer => VALUE_COUNT,
                Omitted::Default => EXTRA,
            };
            return Err(self.error(file, node, message));
        }
        let mut args = Vec::with_capacity(params.len() + prefix.len());
        args.extend_from_slice(prefix);
        // A container's object lifetime defaults reach the objects its
        // arguments write directly.
        let containers = lower.containers.take();
        for (param, &arg) in params.iter().zip(&written) {
            if let Some(c) = &containers {
                lower.object_default = c.get(args.len()).copied().flatten();
            }
            args.push(self.lower_arg(lower, param, arg)?);
            if let Some(k) = lower.container_hit.take() {
                lower.container_fixups.push((args.len() - 1, k));
            }
        }
        lower.object_default = None;
        let infer_all = omitted == Omitted::Infer && written.is_empty();
        for (at, param) in params.iter().enumerate().skip(written.len()) {
            if infer_all || at >= explicit {
                let infer = lower.infer.as_mut().expect("value paths are in bodies");
                args.push(infer.new_var(VarKind::General));
                continue;
            }
            if param.default == NONE {
                // An aggregate's, constructor's or variant's path tells too
                // few arguments from too many, as a type's does; an
                // alias's, trait's or function's value path does not.
                let one_message = matches!(
                    self.k.defs[def as usize].kind,
                    DefKind::Function | DefKind::Alias | DefKind::Trait
                );
                let message = match omitted {
                    Omitted::Infer if one_message => VALUE_COUNT,
                    _ => MISSING,
                };
                return Err(self.error(file, node, message));
            }
            let mut template = self.param_default(def, param)?;
            if let Some(path) = path
                && self.out.types.has_regions(template)
            {
                template = self.default_lifetimes(lower, template, path)?;
            }
            let arg = self.substitute_local(lower, template, &args);
            // A default's projections are written at the path
            // (`self-defaults/impl-missing`).
            if lower.nominal.is_some()
                && self.out.types.has_projections(template)
                && let Some(c) = arg.as_canon()
            {
                self.projection_uses_at(lower, node, c);
            }
            // A body's path writes them too (`A<Vec<u8>>` for `struct
            // A<U: Deref, V = <U as Deref>::Target>`).
            let normal = match arg.as_canon() {
                Some(c) => self.body_alias_projection(lower, file, node, (c, true), None),
                None => None,
            };
            args.push(normal.unwrap_or(arg));
        }
        Ok(args)
    }

    /// An aggregate's default over the lifetimes of the path that omits
    /// its argument: rustc instantiates a defaulted argument with the
    /// arguments before it, lifetimes included (`B<'x>` for `struct B<'a,
    /// C = Lent<'a, P>>` is `B<'x, Lent<'x, P>>`). The path's lifetimes
    /// lower here, once, after its written type arguments.
    fn default_lifetimes(
        &mut self,
        lower: &mut Lower<'_>,
        template: TyId,
        (path, def): (NodeId, u32),
    ) -> TResult<TyId> {
        let regions = match lower.path_regions.take() {
            Some(regions) => regions,
            None => self.lifetime_args(lower, path, def)?,
        };
        let template = self.out.types.substitute(template, &regions);
        lower.path_regions = Some(regions);
        Ok(template)
    }

    /// Whether a generic argument is lifetime syntax.
    /// Whether a written argument is an associated item constraint.
    pub(super) fn is_constraint(&self, file: u32, node: NodeId) -> bool {
        matches!(
            self.k.files[file as usize].ast.node(node).kind,
            Kind::Constraint { .. }
        )
    }

    /// The type and const arguments of `written`: associated item
    /// constraints (`Out = X`) are the bound's and the leading lifetimes
    /// the lifetime arguments; a lifetime after a type or const argument
    /// is one of them (the reference's arity error; rustc E0747 for
    /// `S<u8, 'static>`).
    pub(super) fn positional_args(&self, file: u32, written: &[NodeId]) -> Vec<NodeId> {
        let mut leading = true;
        written
            .iter()
            .copied()
            .filter(|&arg| {
                if self.is_constraint(file, arg) {
                    return false;
                }
                leading &= self.is_lifetime_arg(file, arg);
                !leading
            })
            .collect()
    }

    pub(super) fn is_lifetime_arg(&self, file: u32, node: NodeId) -> bool {
        let source = &self.k.files[file as usize];
        matches!(source.ast.node(node).kind, Kind::Name)
            && source.text[self.span(file, node).range()].starts_with('\'')
    }

    /// One written argument for `param`.
    pub(super) fn lower_arg(
        &mut self,
        lower: &mut Lower<'_>,
        param: &ParamDecl,
        arg: NodeId,
    ) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        if !param.is_const() {
            if self.is_const_syntax(file, arg) {
                return Err(self.error(file, arg, TYPE_KIND));
            }
            let t = self.lower(lower, arg)?;
            // A body's explicit argument is a written type: well formed
            // (`g::<[[u8]]>()` for `T: ?Sized`), as its annotations are;
            // an unsized one for a sized parameter fails the path's
            // obligation first (the reference's order).
            if lower.mode == Mode::Body
                && let Some(ty) = t.as_canon()
                && (self.out.types.is_unsized_param(param.def) || self.out.types.is_sized(ty))
                && !self.formed_in_body(lower.owner, ty)
            {
                return Err(self.error(file, arg, super::body::ILL_FORMED_BODY));
            }
            return Ok(t);
        }
        if let Kind::InferType = ast.node(arg).kind {
            return match lower.mode {
                Mode::Body => Ok(lower
                    .infer
                    .as_mut()
                    .expect("a body")
                    .new_var(VarKind::General)),
                _ => Err(self.error(file, arg, super::elab::PLACEHOLDER)),
            };
        }
        let term = self.const_arg(file, arg, param.ty)?;
        Ok(T::canon(term))
    }

    /// Whether an argument is const syntax rather than a type: a
    /// literal, a negation or a block, or a bare name name resolution
    /// resolved in the value namespace.
    fn is_const_syntax(&self, file: u32, arg: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        match ast.node(arg).kind {
            Kind::Literal(_)
            | Kind::DeferredLiteral(_)
            | Kind::Unary { .. }
            | Kind::Block { .. } => true,
            Kind::Name => {
                self.reference(file, arg, Ns::Type).is_none()
                    && self.reference(file, arg, Ns::Value).is_some()
            }
            _ => false,
        }
    }

    /// A const argument of type `ty`: a literal (possibly negated), a
    /// const parameter (bare or alone in a block), or a constant item. A
    /// legacy const call's operand is a braced one (rustc's anonymous
    /// constant).
    pub fn const_arg(&mut self, file: u32, arg: NodeId, ty: TyId) -> TResult<TyId> {
        let ast = &self.k.files[file as usize].ast;
        let braced = (self.k.legacy_operands).contains_key(&node_key(file, arg.index()));
        let mut node = arg;
        // `{N}`: a block whose only content is its tail.
        if let Kind::Block { .. } = ast.node(node).kind
            && let Some(tail) = self.lone_tail(file, node)
        {
            node = tail;
        }
        match ast.node(node).kind {
            Kind::Name | Kind::Path { .. } => {
                if node == arg && !braced && self.reference(file, node, Ns::Type).is_some() {
                    return Err(self.error(file, arg, CONST_KIND));
                }
                let Some(def) = self.reference(file, node, Ns::Value) else {
                    // A braced type-relative path names an associated
                    // constant: an anonymous constant.
                    if (node != arg || braced) && matches!(ast.node(node).kind, Kind::Path { .. }) {
                        return self.anon_value(file, arg, ty);
                    }
                    return Err(self.error(file, arg, CONST_KIND));
                };
                if let Some(&term) = self.out.param_terms.get(&def) {
                    let TyKind::ConstParam { ty: pty, .. } = self.out.types.kind(term) else {
                        return Err(self.error(file, arg, CONST_KIND));
                    };
                    if pty != ty {
                        return Err(self.error(file, arg, super::INCOMPATIBLE));
                    }
                    return Ok(term);
                }
                // A constant item, bare or braced, is evaluated, as is a
                // braced unit variant or struct (an `adt_const_params`
                // value, core's `{ AO::Relaxed }`; rustc's E0573 rejects a
                // bare one as a type).
                let kind = self.k.defs[def as usize].kind;
                if kind == DefKind::Const
                    || (node != arg || braced)
                        && matches!(kind, DefKind::Variant | DefKind::Constructor)
                {
                    return self.anon_value(file, arg, ty);
                }
                Err(self.error(file, arg, UNSUPPORTED))
            }
            Kind::Literal(lit) => self.literal_arg(file, node, *ast.literal(lit), ty, false),
            Kind::Unary {
                op: UnOp::Negate,
                operand,
            } if matches!(ast.node(operand).kind, Kind::Literal(_)) => {
                let Kind::Literal(lit) = ast.node(operand).kind else {
                    unreachable!("checked literal");
                };
                if ty::as_int(ty).is_some_and(|int| !int.is_signed()) {
                    return Err(self.error(file, node, super::body::UNARY));
                }
                self.literal_arg(file, operand, *ast.literal(lit), ty, true)
            }
            _ => {
                if self.names_const_param(file, node) {
                    return Err(self.error(file, self.first_param_use(file, node), CONST_GENERIC));
                }
                // Any other expression is an anonymous constant.
                self.anon_value(file, arg, ty)
            }
        }
    }

    /// The tail of a block with no statements.
    fn lone_tail(&self, file: u32, block: NodeId) -> Option<NodeId> {
        let ast = &self.k.files[file as usize].ast;
        let Kind::Block { stmts, tail, .. } = ast.node(block).kind else {
            return None;
        };
        (ast.list(stmts).is_empty()).then_some(tail?)
    }

    /// A literal const argument's value term.
    fn literal_arg(
        &mut self,
        file: u32,
        node: NodeId,
        lit: LitValue,
        ty: TyId,
        negated: bool,
    ) -> TResult<TyId> {
        let bits = match lit {
            LitValue::Bool(b) if ty == ty::BOOL => u128::from(b),
            LitValue::Char(c) if ty == ty::CHAR => u128::from(u32::from(c)),
            LitValue::Byte(b) if ty::as_int(ty) == Some(IntTy::U8) => u128::from(b),
            LitValue::Int(int) => {
                let Some(target) = ty::as_int(ty) else {
                    return Err(self.error(file, node, super::INCOMPATIBLE));
                };
                if int.ty.is_some_and(|t| t != target) {
                    return Err(self.error(file, node, super::INCOMPATIBLE));
                }
                int_bits(int.magnitude, target, negated, self.platform())
                    .ok_or_else(|| self.error(file, node, INT_RANGE))?
            }
            _ => return Err(self.error(file, node, super::INCOMPATIBLE)),
        };
        Ok(self.out.types.const_value(ty, bits))
    }

    /// Whether an expression names a const parameter anywhere.
    fn names_const_param(&self, file: u32, node: NodeId) -> bool {
        self.first_param_use_at(file, node).is_some()
    }

    /// The first path within `node` naming a const parameter, if any.
    pub fn first_param_use_at(&self, file: u32, node: NodeId) -> Option<NodeId> {
        self.param_use(file, node, false)
    }

    /// The generic parameter path `node` names: a const one, or (rustc
    /// rejects any generic parameter in an anonymous constant) a type
    /// or lifetime one (`{<S<T> as A>::C}`, `{<u8 as A<'a>>::C}`).
    fn named_param(&self, file: u32, node: NodeId) -> Option<u32> {
        let ast = &self.k.files[file as usize].ast;
        if !matches!(ast.node(node).kind, Kind::Name | Kind::Path { .. }) {
            return None;
        }
        if self.is_lifetime(file, node) {
            return self.reference(file, node, Ns::Lifetime).filter(|&def| {
                let d = &self.k.defs[def as usize];
                d.kind == DefKind::Generic && d.file == file
            });
        }
        [Ns::Value, Ns::Type].into_iter().find_map(|ns| {
            let def = self.reference(file, node, ns)?;
            self.out.param_terms.contains_key(&def).then_some(def)
        })
    }

    /// The first path within `node` that names a const parameter, or
    /// `node` itself.
    fn first_param_use(&self, file: u32, node: NodeId) -> NodeId {
        self.param_use(file, node, false).unwrap_or(node)
    }

    /// The first path within initializer `node` whose parameter its value
    /// may depend on: a pointer is the same whatever its cast's pointee
    /// (`8 as *mut T`).
    pub(super) fn value_param_use(&self, file: u32, node: NodeId) -> Option<NodeId> {
        self.param_use(file, node, true)
    }

    fn param_use(&self, file: u32, node: NodeId, value: bool) -> Option<NodeId> {
        let ast = &self.k.files[file as usize].ast;
        let mut stack = vec![node];
        let mut best: Option<NodeId> = None;
        // A parameter declared within `node` (`size_of::<for<'a> fn(&'a
        // u8)>()`, a nested function's) is no enclosing one.
        let root = self.span(file, node);
        let encloses = |def: u32| {
            let d = &self.k.defs[def as usize];
            let at = || self.span(d.file, NodeId::from_index(d.node)).lo;
            d.file != file || !(root.lo..root.hi).contains(&at())
        };
        while let Some(n) = stack.pop() {
            if value
                && let Kind::Cast { value, ty } = ast.node(n).kind
                && let Kind::Type { flavor, .. } = ast.node(ty).kind
                && matches!(flavor, TyFlavor::PointerConst | TyFlavor::PointerMut)
            {
                stack.push(value);
                continue;
            }
            if self.named_param(file, n).is_some_and(encloses) {
                let lo = self.span(file, n).lo;
                if best.is_none_or(|b| self.span(file, b).lo > lo) {
                    best = Some(n);
                }
                continue;
            }
            walk::children(ast, n, &mut stack);
        }
        best
    }

    /// The template of a parameter's default, elaborated on first use in
    /// its owner's parameter environment.
    pub(super) fn param_default(&mut self, owner: u32, param: &ParamDecl) -> TResult<TyId> {
        // The owner's own range first: a scan of every parameter per
        // default is quadratic in a crate of defaulted aggregates.
        let range = self.out.generics.get(&owner).map_or((0, 0), |g| g.params);
        let at = (range.0 as usize..range.1 as usize)
            .find(|&i| self.out.params[i].def == param.def)
            .or_else(|| self.out.params.iter().position(|p| p.def == param.def))
            .expect("a declared parameter");
        match self.out.param_defaults[at] {
            DEFAULT_OPEN => {
                let (file, node, _) = self.item_of(owner);
                let _ = node;
                return Err(self.error(file, NodeId::from_index(param.node), DEFAULT_CYCLE));
            }
            NONE => {}
            ty => return Ok(ty),
        }
        let (file, _, item) = self.item_of(owner);
        self.out.param_defaults[at] = DEFAULT_OPEN;
        let default = NodeId::from_index(param.default);
        let result = if param.is_const() {
            self.const_arg(file, default, param.ty)
        } else {
            // A trait's default may name its `Self`, declared with its
            // header: an impl of a later trait reaches the default first
            // (core's `impl PartialEq for NonZero<T>` precedes
            // `cmp.rs`).
            self.declare_trait_header(owner);
            let declared = self.declared_lifetimes(file, &item);
            let mut nodes = Vec::new();
            let t = {
                let mut lower = Lower::new(file, Mode::Alias, None, &mut nodes);
                lower.declare(declared);
                lower.default = true;
                self.lower(&mut lower, default)
            };
            t.map(|t| {
                self.record_nodes(file, &nodes);
                t.as_canon().expect("defaults are canonical")
            })
        };
        let ty = match result {
            Ok(ty) => ty,
            Err(error) => {
                self.out.param_defaults[at] = NONE;
                return Err(error);
            }
        };
        self.out.param_defaults[at] = ty;
        Ok(ty)
    }

    /// An item's lifetime parameters with their declaration indices.
    pub fn declared_lifetimes(&self, file: u32, item: &crate::syntax::Item) -> Vec<(u32, u32)> {
        self.lifetime_params(file, item.generics)
            .unwrap_or_default()
            .iter()
            .zip(0..)
            .map(|(&(d, _), index)| (d, index))
            .collect()
    }

    /// Validates every default of an item's parameters, used or not.
    pub fn check_defaults(&mut self, def: u32) -> TResult<()> {
        let params: Vec<ParamDecl> = self.params_of(def).to_vec();
        for param in params.iter().filter(|p| p.default != NONE) {
            let default = self.param_default(def, param)?;
            if !param.is_const() {
                let file = self.k.defs[def as usize].file;
                let node = NodeId::from_index(param.node);
                self.check_default_bounds(param.def, default, node, file)?;
            }
        }
        Ok(())
    }

    /// `template` with the parameters substituted by `args`, which may be
    /// local inference types: canonical when they all are.
    pub fn substitute_local(&mut self, lower: &mut Lower<'_>, template: TyId, args: &[T]) -> T {
        if !self.out.types.has_params(template) {
            return T::canon(template);
        }
        if args.iter().all(|t| t.as_canon().is_some()) {
            let types: Vec<TyId> = args.iter().map(|t| t.0).collect();
            let s = Subst {
                regions: None,
                types: &types,
            };
            return T::canon(self.out.types.subst(template, s));
        }
        let infer = lower
            .infer
            .as_mut()
            .expect("local arguments come from a body");
        infer.instantiate(&mut self.out.types, template, args)
    }

    /// Rejects an alias whose target leaves a type parameter unused.
    pub fn check_alias_uses(&mut self, def: u32, target: TyId) -> TResult<()> {
        let params: Vec<ParamDecl> = self.params_of(def).to_vec();
        if params.iter().all(|p| p.is_const()) {
            return Ok(());
        }
        let mut used = vec![false; params.len()];
        let types = &self.out.types;
        let mut stack = vec![target];
        while let Some(ty) = stack.pop() {
            if !types.has_params(ty) {
                continue;
            }
            match types.kind(ty) {
                TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                    used[index as usize] = true;
                }
                TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::ArrayN { elem, len } => stack.extend([elem, len]),
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                // A projection's inputs use the alias's parameters (rustc
                // walks them for E0091). An object's principal arguments
                // and equality values too (`type X<T> = dyn A<T>`).
                TyKind::Adt { targs, .. }
                | TyKind::FnItem { targs, .. }
                | TyKind::Projection { targs, .. }
                | TyKind::Dynamic { targs, .. } => {
                    stack.extend_from_slice(types.list(targs));
                }
                _ => {}
            }
        }
        for (param, used) in params.iter().zip(used) {
            if !param.is_const() && !used {
                let (file, node, _) = self.item_of(def);
                let _ = param;
                return Err(self.error(file, node, UNUSED_ALIAS));
            }
        }
        Ok(())
    }
}

/// The bits of an integer literal of type `int`, or `None` when it is out
/// of range.
fn int_bits(magnitude: u128, int: IntTy, negated: bool, on: Platform) -> Option<u128> {
    let bits = int.bits(on);
    if int.is_signed() {
        let limit = 1u128 << (bits - 1);
        if negated {
            if magnitude > limit {
                return None;
            }
            let mask = if bits == 128 {
                u128::MAX
            } else {
                (1 << bits) - 1
            };
            return Some(magnitude.wrapping_neg() & mask);
        }
        return (magnitude < limit).then_some(magnitude);
    }
    if negated && magnitude != 0 {
        return None;
    }
    (bits == 128 || magnitude < 1u128 << bits).then_some(magnitude)
}

/// The record names of every parameter: its owner (an impl's parameters
/// belong to the impl, not the method sharing them) and its index among
/// the owner's generics, an aggregate's, alias's or impl's lifetimes
/// first; and each generic aggregate's lifetime count and parameter
/// terms.
pub fn param_names(k: &crate::names::Crate, out: &super::Typed) -> ty::ParamNames {
    let mut names = ty::ParamNames {
        autos: k.library.autos,
        ..Default::default()
    };
    // In definition order.
    let mut generic: Vec<u32> = out.generics.keys().copied().collect();
    generic.sort_unstable();
    for def in generic {
        let g = &out.generics[&def];
        let function = k.defs[def as usize].kind == DefKind::Function;
        let lifetimes = g.lifetimes.1 - g.lifetimes.0;
        let params = out.params_of(def);
        // A trait's `Self` is its own definition's parameter 0 and the
        // trait's parameters count from its lifetimes.
        if let Some(&t) = out.traits.of_def.get(&def) {
            let decl = &out.traits.decls[t as usize];
            for (at, p) in params.iter().enumerate() {
                // A builtin auto trait's `Self` is the trait itself.
                let named = if p.def == decl.self_def || p.def == def {
                    (p.def, 0)
                } else {
                    (def, decl.lifetimes + at as u32 - 1)
                };
                names.params.insert(p.def, named);
            }
            continue;
        }
        let family = out.traits.families.get(&def);
        let base = match k.defs[def as usize].kind {
            DefKind::Function => 0,
            // A library impl's stated lifetimes (`T` of `impl<'a, T>
            // IntoIterator for &'a [T]` is its parameter 1).
            DefKind::SelfType if k.defs[def as usize].file == NONE => lifetimes,
            DefKind::SelfType => declared_lifetimes(k, def),
            // A family's own parameters follow its own lifetimes.
            _ if family.is_some() => family.map_or(0, |f| f.regions),
            _ => lifetimes,
        };
        // A member's own parameters follow its owner's, which name theirs.
        let inherited = match family {
            Some(f) => f.parent_params as usize,
            None if function => member_prefix(out, def),
            None => 0,
        };
        for (at, p) in params.iter().enumerate().skip(inherited) {
            let named = names.params.get(&p.def).map(|&(owner, _)| owner);
            let replaces = named
                .is_none_or(|owner| k.defs[owner as usize].kind == DefKind::Function && !function);
            if replaces {
                names
                    .params
                    .insert(p.def, (def, base + (at - inherited) as u32));
            }
        }
        if matches!(k.defs[def as usize].kind, DefKind::Struct | DefKind::Enum) {
            let terms: Vec<TyId> = params.iter().map(|p| p.term).collect();
            names.adts.insert(def, (lifetimes, terms));
        }
    }
    names
}

/// The number of lifetime parameters item `def` declares.
pub(super) fn declared_lifetimes(k: &crate::names::Crate, def: u32) -> u32 {
    let d = &k.defs[def as usize];
    // A published library owner declares none.
    if d.file == NONE {
        return 0;
    }
    let source = &k.files[d.file as usize];
    let ast = &source.ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return 0;
    };
    ast.list(ast.item(id).generics)
        .iter()
        .filter_map(|&raw| walk::active(ast, &source.configured, NodeId::from_index(raw)))
        .filter(|&n| matches!(ast.node(n).kind, Kind::Generic(g) if ast.generic(g).kind == GenericKind::Lifetime))
        .count() as u32
}

impl super::Typed {
    /// [`Cx::is_synthetic`].
    fn is_synthetic(&self, k: &crate::names::Crate, param: &ParamDecl) -> bool {
        is_synthetic(k, param) || self.decoding.synthetic.contains_key(&param.def)
    }

    /// [`Cx::explicit_count`].
    fn explicit_count(&self, k: &crate::names::Crate, params: &[ParamDecl]) -> usize {
        let last = params.iter().rev();
        params.len() - last.take_while(|p| self.is_synthetic(k, p)).count()
    }

    /// Which of the parameters of `def` its own path segment writes: not
    /// its trait's or impl's, nor the trailing synthetic ones.
    pub fn written_params(&self, k: &crate::names::Crate, def: u32) -> std::ops::Range<usize> {
        let params = self.params_of(def);
        let owner = match (
            self.traits.member_of.get(&def),
            self.traits.impl_member.get(&def),
            self.inherent.members.get(&def),
        ) {
            (Some(&t), ..) => self.traits.decls[t as usize].def,
            (_, Some(&i), _) => self.traits.impls[i as usize].self_def,
            (.., Some(&s)) => s,
            _ => return 0..self.explicit_count(k, params),
        };
        let inherited = self.params_of(owner).len().min(params.len());
        inherited..inherited + self.explicit_count(k, &params[inherited..])
    }
}

/// The number of parameters a member function inherits from its trait
/// or impl.
fn member_prefix(out: &super::Typed, def: u32) -> usize {
    let owner = match (
        out.traits.member_of.get(&def),
        out.traits.impl_member.get(&def),
    ) {
        (Some(&t), _) => out.traits.decls[t as usize].def,
        (_, Some(&i)) => out.traits.impls[i as usize].self_def,
        _ => match out.semantic.member_owner.get(&def) {
            Some(&s) => s,
            None => return 0,
        },
    };
    out.params_of(owner).len()
}
