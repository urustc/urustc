//! Inherent impls (the subset of trait selection's methods): `impl<..>
//! L<..>` blocks of a local aggregate whose member functions a
//! type-relative value path `L::<..>::f` names.
//!
//! [`Cx::find_inherent_impls`] marks each impl without a trait and its
//! member functions before signatures are elaborated, so a member's
//! signature waits for its impl's header, as a Drop method's does. The
//! impl's type and const parameters are its members' (a member declares
//! none of its own in this profile) and its lifetimes are their first,
//! early-bound binder indices, so `Self` is the impl's target template.
//! [`Cx::check_inherent_impls`] checks each header in definition order:
//! a positive safe impl of a local aggregate whose type and const
//! parameters all appear in the target, whose typed receivers are `Self`
//! behind references, and none of whose member names an earlier
//! overlapping impl of the aggregate defines. A value path's member is the one
//! function of that name among the aggregate's impls; the body checker
//! unifies the impl's target over fresh arguments with the path's prefix
//! type, so `Wrap::<u8>::get` of `impl<T> Wrap<T>` takes `T = u8`.

use super::adt::{CLONE, COPY};
use super::drops::{ImplFrame, SelfInfo};
use super::elab::Lower;
use super::features::Feature;
use super::generics::SIZED_BOUND;
use super::infer::T;
use super::traitimpls::{Constrained, Equated};
use super::ty::{Region, TyId, TyKind};
use super::{Cx, Subject, TResult, UNSUPPORTED};
use crate::names::{DefKind, FxMap};
use crate::syntax::{ItemKind, Kind, NodeId};

pub(super) const LOCAL: &str = "inherent impl requires a local nominal type";
/// An inherent impl of an extern type (the reference's wording).
pub(super) const EXTERN_TARGET: &str =
    "inherent impl requires a nominal or authorized primitive target";
/// [`LOCAL`] for a library or imported nominal target.
pub(super) const FOREIGN_NOMINAL: &str =
    "inherent impl requires a local nominal type; foreign permissions require their wider profile";
/// An inherent impl of a marker-only object.
pub(super) const OBJECT_PRINCIPAL: &str = "inherent object impl requires a principal trait";
const QUALIFIED: &str = "inherent impls cannot be unsafe or negative";
const UNCONSTRAINED: &str = "impl type and const parameters must constrain its target";
pub const NO_METHOD: &str = "no applicable inherent method for this prefix";
pub const AMBIGUOUS: &str = "multiple applicable inherent methods";
pub const PRIVATE_METHOD: &str = "inherent method is private";
pub(super) const DUPLICATE: &str = "duplicate inherent method in overlapping implementations";
const TYPE_FEATURE: &str = "inherent associated types require their actual feature request";
const TYPE_BOUNDS: &str =
    "inherent associated type definitions require a type and cannot declare bounds";
pub(super) const TYPE_OWNER: &str = "inherent associated type requires an actual nominal owner";
const NO_TYPE: &str = "no applicable inherent associated type";
const RECEIVER_SHAPE: &str = "receiver must be Self or a reference to Self";
const RECEIVER_IDENTITY: &str =
    "receiver type does not match Self: invalid lifetime constraint identity";
const RECEIVER_OUTLIVES: &str =
    "receiver type does not match Self: required lifetime does not outlive its target";

/// The inherent impls of the crate.
#[derive(Default)]
pub struct InherentImpls {
    /// Each inherent impl's `Self` definition, in definition order.
    pub impls: Vec<u32>,
    /// The impls whose target leaves a parameter its bounds may
    /// constrain ([`Cx::check_inherent_constrained`]).
    pub unconstrained: Vec<u32>,
    /// The member functions and associated constants, to their impl's
    /// `Self` definition.
    pub members: FxMap<u32, u32>,
    /// Each impl's member functions, in definition order.
    pub of_impl: FxMap<u32, Vec<u32>>,
    /// The checked impls' `Self` templates.
    pub selfs: FxMap<u32, SelfInfo>,
    /// Each checked impl's built-in bounds on its type parameters
    /// (implicit `Sized` included): the parameter term and its bits.
    pub needs: FxMap<u32, Vec<(TyId, u8)>>,
    /// The checked member functions of a local aggregate definition's
    /// impls by name ID, with their impls, in definition order.
    pub by_name: FxMap<(u32, u32), Vec<(u32, u32)>>,
    /// The checked impls defining a member name of an aggregate, by the
    /// head of their target's first type argument ([`WILDCARD`] for a
    /// parameter): only equal heads or a wildcard can overlap (rustc's
    /// fast reject).
    pub heads: FxMap<(u32, u32, u64), Vec<u32>>,
    /// The inherent associated constants by name ID.
    pub const_names: FxMap<u32, Vec<u32>>,
    /// The inherent associated type aliases to their impl's `Self`
    /// definition.
    pub types: FxMap<u32, u32>,
    /// Each impl's type aliases, in definition order.
    pub types_of: FxMap<u32, Vec<u32>>,
    /// The checked impls' type aliases of a local aggregate definition
    /// by name ID, with their impls, in definition order.
    pub type_names: FxMap<(u32, u32), Vec<(u32, u32)>>,
    /// Those aliases by the head of their impl target's first type
    /// argument (see [`InherentImpls::heads`]): a use scans the impls
    /// its prefix type may meet.
    pub type_heads: FxMap<(u32, u32, u64), Vec<(u32, u32)>>,
    /// Whether every impl defining a type alias is declared.
    pub types_ready: bool,
    /// The impls an early evaluation declared over a duplicate member,
    /// reported by their definition-order check.
    pub duplicates: FxMap<u32, ()>,
    /// The imported members that declare a `self` receiver.
    pub receivers: FxMap<u32, ()>,
    /// The imported members of an aggregate by name ID that their
    /// provider could not transport (opaque declarations).
    pub refused: FxMap<(u32, u32), u32>,
    /// Whether a primitive target has members ([`primitive_owner`]).
    pub primitive: bool,
    /// Inherent impl pairs `(earlier, later)` whose headers overlapped
    /// before trait impls were indexed and whose bounds or projections may
    /// prove them disjoint in [`Cx::check_deferred_inherent_overlaps`].
    pub(super) deferred_overlaps: Vec<(u32, u32)>,
}

/// The head of a parameter (or an unkeyed type), which meets any head.
const WILDCARD: u64 = u64::MAX;

/// The first owner key of a primitive target's inherent members, above
/// every definition ([`primitive_owner`]).
pub const PRIMITIVE_OWNERS: u32 = u32::MAX - 64;

/// The owner key of a primitive target's inherent members in a crate
/// declaring `#![rustc_coherence_is_core]`: rustc's simplified type of
/// target `t` (`[T]` whatever its element, an array whatever its
/// length), keying the tables an aggregate's definition keys.
pub fn primitive_owner(types: &super::ty::Types, t: TyId) -> Option<u32> {
    let code = match types.kind(t) {
        TyKind::Slice(_) => 0,
        TyKind::Array { .. } | TyKind::ArrayN { .. } => 1,
        TyKind::Pointer { mutable, .. } => 2 + u32::from(mutable),
        TyKind::Reference { mutable, .. } => 4 + u32::from(mutable),
        TyKind::Never => 6,
        TyKind::Tuple(_) => 7,
        TyKind::Function { .. } => 8,
        TyKind::Prim(p) if p < 32 => 16 + u32::from(p),
        _ => return None,
    };
    Some(PRIMITIVE_OWNERS + code)
}

impl Cx<'_> {
    /// Marks the impls without a trait and their member functions.
    pub fn find_inherent_impls(&mut self) {
        let k = self.k;
        let mut by_scope = FxMap::default();
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if d.kind != DefKind::SelfType || d.file == crate::names::NONE {
                continue;
            }
            let ast = &k.files[d.file as usize].ast;
            let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
                continue;
            };
            if let ItemKind::Impl {
                trait_path: None,
                is_const,
                ..
            } = ast.item(id).kind
            {
                self.out.inherent.impls.push(def as u32);
                by_scope.insert(d.members, (def as u32, is_const));
            }
        }
        if by_scope.is_empty() {
            return;
        }
        // Member functions and associated constants share the value
        // namespace of their impl.
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if matches!(d.kind, DefKind::Function | DefKind::Const)
                && let Some(&(self_def, is_const)) = by_scope.get(&d.scope)
            {
                if is_const && d.kind == DefKind::Function {
                    self.out.traits.const_inherent.insert(def as u32, self_def);
                }
                self.out.inherent.members.insert(def as u32, self_def);
                self.out
                    .inherent
                    .of_impl
                    .entry(self_def)
                    .or_default()
                    .push(def as u32);
                if d.kind == DefKind::Const {
                    self.out
                        .inherent
                        .const_names
                        .entry(d.name.0)
                        .or_default()
                        .push(def as u32);
                }
            }
            // Type aliases (the inherent associated types).
            if d.kind == DefKind::Alias
                && let Some(&(self_def, _)) = by_scope.get(&d.scope)
            {
                self.out.inherent.types.insert(def as u32, self_def);
                self.out
                    .inherent
                    .types_of
                    .entry(self_def)
                    .or_default()
                    .push(def as u32);
            }
        }
    }

    /// Inherent associated type definitions need their crate feature and
    /// cannot declare bounds (rustc's feature gate and AST validation,
    /// before type checking), in definition order.
    pub fn check_inherent_types(&self) -> TResult<()> {
        let mut types: Vec<u32> = self.out.inherent.types.keys().copied().collect();
        types.sort_unstable();
        for def in types {
            let (file, node, item) = self.item_of(def);
            if !self.allows_inherent_types(file, node) {
                return Err(self.error(file, node, TYPE_FEATURE));
            }
            if let ItemKind::TypeAlias { bounds, .. } = item.kind
                && bounds != crate::syntax::ListId::EMPTY
            {
                return Err(self.error(file, node, TYPE_BOUNDS));
            }
        }
        Ok(())
    }

    /// Checks inherent impl `self_def`'s target `template` under the
    /// impl's predicates (`impl<T> W<T>` for `struct W<T: E>(T)`) and
    /// records it for its implicitly sized arguments' check once every
    /// aggregate's fields are complete (rustc E0277 for `impl
    /// P<S<[u8]>>`). Both are reported at the first member with a `self`
    /// receiver, as the reference checks them with that receiver's type,
    /// else at the impl.
    fn check_target_uses(
        &mut self,
        self_def: u32,
        file: u32,
        node: NodeId,
        template: super::ty::TyId,
        uses: &[super::elab::NominalUse],
    ) -> TResult<()> {
        let nominal = super::sizecheck::adt_uses(&self.out.types, template);
        if nominal.is_empty() && uses.is_empty() {
            return Ok(());
        }
        let members = self
            .out
            .inherent
            .of_impl
            .get(&self_def)
            .cloned()
            .unwrap_or_default();
        let receiver = members.into_iter().find_map(|m| {
            let (mfile, mnode, mitem) = self.item_of(m);
            let ItemKind::Function(sig) = mitem.kind else {
                return None;
            };
            let ast = &self.k.files[mfile as usize].ast;
            let first = ast
                .list(sig.params)
                .first()
                .map(|&raw| ast.node(NodeId::from_index(raw)).kind);
            matches!(first, Some(Kind::Parameter { ty: None, .. })).then_some(mnode)
        });
        let node = receiver.unwrap_or(node);
        for u in uses {
            self.nominal_obligation(self_def, file, node, u)?;
        }
        self.signature_sizes.push(super::sizecheck::SignatureSizes {
            def: self_def,
            file,
            node: node.index(),
            required: true,
            item: false,
            types: Box::new([]),
            nominal,
        });
        Ok(())
    }

    /// Rejects an inherent impl whose type or const parameter neither its
    /// target nor the fixed point of its associated equalities and
    /// callable bounds' outputs constrains (rustc's
    /// `setup_constraining_predicates`; `constrained-call-outputs/
    /// inherent-output`: `impl<F, U> Hold<F> where F: Fn() -> U`).
    pub fn check_inherent_constrained(&mut self) -> TResult<()> {
        for self_def in std::mem::take(&mut self.out.inherent.unconstrained) {
            let template = self.out.inherent.selfs[&self_def].template;
            let mut known = Constrained::default();
            self.params_in(template, &mut known.params);
            super::assoc::free_regions_at(&self.out.types, template, 0, &mut known.regions);
            let mut equalities = self.callable_equalities(self_def);
            self.constrain_by_equalities(&mut known, &equalities);
            if self.constrains_params(self_def, &known) {
                continue;
            }
            // The written associated equalities, lowered now as an early
            // evaluation's are ([`Cx::ready_inherent`]); a bound that fails
            // to lower leaves the impl unconstrained, as before.
            let (file, node, item) = self.item_of(self_def);
            if !self.early_bounds.contains_key(&self_def) {
                let lifetimes = self.declared_lifetimes(file, &item);
                let (done, (start, end)) = self.item_bounds(file, &item, &lifetimes);
                if done.is_err() {
                    self.drop_preds((start, end));
                    return Err(self.error(file, node, UNCONSTRAINED));
                }
                if end > start {
                    self.out.traits.pred_range.insert(self_def, (start, end));
                }
                self.early_bounds.insert(self_def, ());
            }
            for p in self.written_assumptions(self_def) {
                if self.out.traits.is_equality(p.def) {
                    equalities.push(Equated::of(&self.out.types, p));
                }
            }
            self.constrain_by_equalities(&mut known, &equalities);
            if !self.constrains_params(self_def, &known) {
                return Err(self.error(file, node, UNCONSTRAINED));
            }
        }
        Ok(())
    }

    /// Checks an inherent impl's header (at its definition, trait
    /// selection's declaration order) and keeps its members' frame.
    pub fn inherent_header(&mut self, self_def: u32) -> TResult<()> {
        self.declare_item_params(self_def)?;
        let (file, node, item) = self.item_of(self_def);
        let ItemKind::Impl {
            is_unsafe,
            negative,
            ty: target,
            ..
        } = item.kind
        else {
            unreachable!("an inherent impl item");
        };
        if is_unsafe || negative {
            return Err(self.error(file, node, QUALIFIED));
        }
        // A non-local target is reported at the target (Drop's at its impl).
        let (frame, template) = self.impl_target(file, target, target, &item, LOCAL)?;
        // An object's members are its principal trait's, a primitive's
        // its simplified type's.
        let adt_def = match self.out.types.kind(template) {
            TyKind::Adt { def, .. } => def,
            TyKind::Dynamic { shape, .. } => self.out.types.dyn_shape(shape).principal,
            _ => primitive_owner(&self.out.types, template).expect("a checked target"),
        };
        // Another crate's type has its members (rustc's E0116), except in
        // the library, whose crates declare members for each other's
        // (`#[rustc_has_incoherent_inherent_impls]`).
        if adt_def < PRIMITIVE_OWNERS
            && self.k.crate_of_def(adt_def) != self.k.crate_of_file(file)
            && !self.feature(file, Feature::RustcAttrs)
        {
            // An object needs a principal of this crate's.
            let message = match self.out.types.kind(template) {
                TyKind::Dynamic { .. } => OBJECT_PRINCIPAL,
                _ => LOCAL,
            };
            return Err(self.error(file, target, message));
        }
        let mut used = FxMap::default();
        self.params_in(template, &mut used);
        if self
            .params_of(self_def)
            .iter()
            .any(|p| !used.contains_key(&p.def))
        {
            // An associated equality or a callable bound's output may
            // constrain it, once the bounds are lowered
            // ([`Cx::check_inherent_constrained`]).
            if !self.has_bounds(file, &item) {
                return Err(self.error(file, node, UNCONSTRAINED));
            }
            self.out.inherent.unconstrained.push(self_def);
        }
        self.out.inherent.selfs.insert(
            self_def,
            SelfInfo {
                template,
                count: frame.count,
            },
        );
        let mut needs = self.impl_needs(file, &item, self_def)?;
        // Built-in where-clauses on other subjects (`where I::Out: Copy`)
        // bind the impl's uses too (`projected-method-inputs`).
        if !self.builtin_wheres(file, &item)?.is_empty() {
            let wheres = self.composite_wheres(self_def)?;
            needs.extend(
                wheres
                    .into_iter()
                    .filter(|&(t, _)| !matches!(self.out.types.kind(t), TyKind::Param { .. })),
            );
        }
        self.out.inherent.needs.insert(self_def, needs);
        self.check_target_uses(self_def, file, node, template, &frame.uses)?;
        let members = self
            .out
            .inherent
            .of_impl
            .get(&self_def)
            .cloned()
            .unwrap_or_default();
        let types = self
            .out
            .inherent
            .types_of
            .get(&self_def)
            .cloned()
            .unwrap_or_default();
        // A type alias and a function of one name conflict (rustc's
        // E0592 across namespaces), in one impl too.
        let name_of = |def: u32| self.k.defs[def as usize].name.0;
        if types
            .iter()
            .any(|&t| members.iter().any(|&m| name_of(m) == name_of(t)))
        {
            return Err(self.error(file, node, DUPLICATE));
        }
        // A member name an earlier overlapping impl of the aggregate
        // defines is a duplicate. Two wildcard-headed impls always
        // overlap, so a wildcard bucket holds one impl per name. A
        // primitive's impls are never compared (rustc checks the overlap
        // of nominal impls alone; the reference's `impl<T> [T]` twice
        // meets a call as ambiguous).
        let head = self.head(template);
        let checked = if adt_def >= PRIMITIVE_OWNERS {
            &[][..]
        } else {
            &members[..]
        };
        for &method in checked.iter().chain(&types) {
            let name = self.k.defs[method as usize].name.0;
            let earlier: Vec<u32> = match head {
                WILDCARD => {
                    let values = self
                        .out
                        .inherent
                        .by_name
                        .get(&(adt_def, name))
                        .map_or(&[][..], Vec::as_slice);
                    let aliases = self
                        .out
                        .inherent
                        .type_names
                        .get(&(adt_def, name))
                        .map_or(&[][..], Vec::as_slice);
                    values
                        .iter()
                        .chain(aliases)
                        .map(|&(_, other)| other)
                        .collect()
                }
                head => [head, WILDCARD]
                    .iter()
                    .filter_map(|&h| self.out.inherent.heads.get(&(adt_def, name, h)))
                    .flatten()
                    .copied()
                    .collect(),
            };
            let mut defer_self = false;
            let self_has_bounds =
                self.has_bounds(file, &item) || self.out.types.has_projections(template);
            for other in earlier {
                if !self.impls_overlap(other, self_def) {
                    continue;
                }
                // An early evaluation's lookup meets both members first
                // (rustc's header evaluation before coherence:
                // `overlapping-members`).
                if self.anon.depth > 0 && !self.ready.indexed {
                    self.out.inherent.duplicates.insert(self_def, ());
                    defer_self = true;
                    break;
                }
                let other_has_bounds = !self.out.traits.all_indexed && {
                    let (ofile, _, oitem) = self.item_of(other);
                    self.has_bounds(ofile, &oitem)
                        || self
                            .out
                            .inherent
                            .selfs
                            .get(&other)
                            .is_some_and(|s| self.out.types.has_projections(s.template))
                };
                if !self.out.traits.all_indexed && (self_has_bounds || other_has_bounds) {
                    let pair = (other, self_def);
                    if !self.out.inherent.deferred_overlaps.contains(&pair) {
                        self.out.inherent.deferred_overlaps.push(pair);
                    }
                    continue;
                }
                return Err(self.error(file, node, DUPLICATE));
            }
            if defer_self {
                break;
            }
        }
        self.out.inherent.primitive |= adt_def >= PRIMITIVE_OWNERS;
        for &method in &members {
            let name = self.k.defs[method as usize].name.0;
            self.out
                .inherent
                .by_name
                .entry((adt_def, name))
                .or_default()
                .push((method, self_def));
            self.out
                .inherent
                .heads
                .entry((adt_def, name, head))
                .or_default()
                .push(self_def);
        }
        for &alias in &types {
            let name = self.k.defs[alias as usize].name.0;
            self.out
                .inherent
                .type_names
                .entry((adt_def, name))
                .or_default()
                .push((alias, self_def));
            self.out
                .inherent
                .type_heads
                .entry((adt_def, name, head))
                .or_default()
                .push((alias, self_def));
            self.out
                .inherent
                .heads
                .entry((adt_def, name, head))
                .or_default()
                .push(self_def);
        }
        let frame = ImplFrame {
            lifetimes: frame.lifetimes,
            count: frame.count,
            self_def,
            item,
        };
        self.impl_frames.insert(self_def, frame);
        Ok(())
    }

    /// Elaborates an inherent member's signature after its impl header.
    pub fn inherent_member(&mut self, method: u32) -> TResult<()> {
        let self_def = self.out.inherent.members[&method];
        let prefix: Vec<super::generics::ParamDecl> = self.params_of(self_def).to_vec();
        let frame = self.impl_frames[&self_def].clone();
        self.intern_receiver_first(method, &frame);
        self.declare_params_after(method, &prefix)?;
        self.early_fn_bounds(method)?;
        let template = self.out.inherent.selfs[&self_def].template;
        // Its own built-in bounds on the impl's parameters hold in its
        // signature (`impl<T> [T] { fn as_simd(&self) -> &[Simd<T, N>]
        // where T: SimdElement }`), and only there.
        let own = self.own_param_bounds(method);
        let saved = self.assume_param_bounds(&own);
        let signed = self.drop_signature(method, &frame);
        self.restore_param_bounds(saved);
        signed?;
        self.check_receiver(method, template)?;
        self.member_bounds(method, self_def)
    }

    /// The built-in bounds member `def`'s own clauses put on its impl's
    /// or trait's parameters, a trait's `Self` included; none for an item
    /// that is no member.
    pub(super) fn own_param_bounds(&self, def: u32) -> Vec<(u32, u8)> {
        let traits = &self.out.traits;
        let decl = traits.trait_of_member(def);
        let imp = traits.impl_member.get(&def);
        let outer = (self.out.inherent.members.get(&def).copied())
            .or(imp.map(|&at| traits.impls[at as usize].self_def))
            .or(decl.map(|d| d.def));
        let Some(outer) = outer else {
            return Vec::new();
        };
        let (file, _, item) = self.item_of(def);
        let own = self.member_param_bounds(file, &item, outer);
        let mut own = own.unwrap_or_default();
        if let Some(decl) = decl
            && let Ok(bits) = self.self_member_bounds(file, &item, decl.self_def)
            && bits != 0
        {
            own.push((decl.self_def, bits));
        }
        own
    }

    /// Adds `own`'s bits to their parameters' built-in bounds, returning
    /// what to restore ([`Cx::restore_param_bounds`]).
    pub(super) fn assume_param_bounds(&mut self, own: &[(u32, u8)]) -> Vec<(u32, Option<u8>)> {
        let bounds = &mut self.out.records.param_bounds;
        own.iter()
            .map(|&(p, flag)| {
                (
                    p,
                    bounds.insert(p, bounds.get(&p).copied().unwrap_or(0) | flag),
                )
            })
            .collect()
    }

    pub(super) fn restore_param_bounds(&mut self, saved: Vec<(u32, Option<u8>)>) {
        for (p, before) in saved.into_iter().rev() {
            match before {
                Some(bits) => self.out.records.param_bounds.insert(p, bits),
                None => self.out.records.param_bounds.remove(&p),
            };
        }
    }

    /// The built-in bounds a member's own generics and where clauses put
    /// on its impl's type parameters, by parameter.
    pub(super) fn member_param_bounds(
        &self,
        file: u32,
        item: &crate::syntax::Item,
        self_def: u32,
    ) -> TResult<Vec<(u32, u8)>> {
        Ok(self
            .collect_bounds(file, item)?
            .into_iter()
            .filter(|&(pdef, flag)| {
                flag != 0 && self.params_of(self_def).iter().any(|p| p.def == pdef)
            })
            .collect())
    }

    /// The built-in bounds the impl item puts on its type parameters,
    /// with the implicit `Sized` of an unrelaxed one.
    fn impl_needs(
        &self,
        file: u32,
        item: &crate::syntax::Item,
        self_def: u32,
    ) -> TResult<Vec<(TyId, u8)>> {
        let bounds = self.collect_bounds(file, item)?;
        let mut needs = Vec::new();
        for p in self.params_of(self_def).iter().filter(|p| !p.is_const()) {
            let mut flag: u8 = bounds
                .iter()
                .filter(|b| b.0 == p.def)
                .fold(0, |f, b| f | b.1);
            if !self.out.types.is_unsized_param(p.def) {
                flag |= SIZED_BOUND;
            }
            if flag != 0 {
                needs.push((p.term, flag));
            }
        }
        Ok(needs)
    }

    /// A typed receiver `self: R` must be the impl's `Self` behind
    /// references, with equal arguments: equal regions up to mutual
    /// outlives predicates.
    fn check_receiver(&mut self, method: u32, template: TyId) -> TResult<()> {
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
        let TyKind::FnItem { sig, .. } = self.out.types.kind(self.out.def_ty[method as usize])
        else {
            return Ok(());
        };
        let TyKind::Function { params, .. } = self.out.types.kind(sig) else {
            return Ok(());
        };
        let t = self.receiver_referent(self.out.types.list(params)[0], template);
        // A primitive impl's `Self` (core's `impl<T> [T]`: `self: &mut &'a
        // Self`).
        if t == template {
            return Ok(());
        }
        let (
            TyKind::Adt { def, args, targs },
            TyKind::Adt {
                def: own,
                args: own_args,
                targs: own_targs,
            },
        ) = (self.out.types.kind(t), self.out.types.kind(template))
        else {
            return self.unproved_receiver(file, param, RECEIVER_SHAPE);
        };
        if def != own {
            return self.unproved_receiver(file, param, RECEIVER_SHAPE);
        }
        // Compared without interning the erased forms (the reference's
        // `'static` aggregates are not types of the view,
        // `equivalent-receiver-lifetimes`).
        if targs != own_targs && !super::assoc::same_erased(&self.out.types, t, template) {
            let types = &self.out.types;
            // The assumptions and implementations that decide a projection
            // are not elaborated yet.
            if types.has_projections(t) || types.has_projections(template) {
                self.late_receivers.push((param, method, t, template));
                return Ok(());
            }
            return self.unproved_receiver(file, param, RECEIVER_IDENTITY);
        }
        let pairs: Vec<(u32, u32)> = self
            .out
            .types
            .list(args)
            .iter()
            .copied()
            .zip(self.out.types.list(own_args).iter().copied())
            .filter(|(x, y)| x != y)
            .collect();
        let preds = self.out.generics_of(method).1;
        let outlives = |from: Region, to: Region| -> bool {
            let mut seen = vec![from];
            let mut at = 0;
            while at < seen.len() {
                let r = seen[at];
                at += 1;
                if r == to || r == Region::STATIC {
                    return true;
                }
                for p in preds {
                    if p.subject == Subject::Region(r) && !seen.contains(&p.bound) {
                        seen.push(p.bound);
                    }
                }
            }
            false
        };
        for (x, y) in pairs {
            let (x, y) = (Region::from_raw(x), Region::from_raw(y));
            if !outlives(x, y) || !outlives(y, x) {
                return Err(self.error(file, param, RECEIVER_OUTLIVES));
            }
        }
        Ok(())
    }

    /// Compares the typed receivers that name projections with their
    /// `Self` in normal form under their methods' assumptions (`self:
    /// &Bucket<S, A>` for `Bucket<S>`, whose defaulted argument is `<S as
    /// Storage>::Item`, with `S: Storage<Item = A>`).
    pub(super) fn check_late_receivers(&mut self) -> TResult<()> {
        self.check_deferred_inherent_overlaps()?;
        for (param, method, t, template) in std::mem::take(&mut self.late_receivers) {
            let env = self.assumptions(method);
            let t = self.normalize_assuming(t, &env);
            let own = self.normalize_assuming(template, &env);
            if !super::assoc::same_erased(&self.out.types, t, own) {
                let file = self.item_of(method).0;
                let message = match self.proves_receivers() {
                    true => super::receiver::CHAIN,
                    false => RECEIVER_IDENTITY,
                };
                return Err(self.error(file, param, message));
            }
        }
        Ok(())
    }

    /// A member's bounds on its impl's parameters are obligations of its
    /// calls; impl parameters are shared by every member, so they are no
    /// assumption of its body (a composite one is outside the profile).
    fn member_bounds(&mut self, method: u32, self_def: u32) -> TResult<()> {
        let (file, _, item) = self.item_of(method);
        let mut own: Vec<(TyId, u8)> = self
            .collect_bounds(file, &item)?
            .into_iter()
            .filter_map(|(pdef, flag)| {
                let p = self.params_of(self_def).iter().find(|p| p.def == pdef)?;
                Some((p.term, flag))
            })
            .collect();
        // Its built-in where clauses on composite subjects (`where
        // A::Item: Clone`, tinyvec's `extend_from_slice`) are recorded
        // with its signature and follow its parameters'.
        if let Some(composite) = self.out.records.fn_bounds.remove(&method) {
            for bound in composite {
                if !own.contains(&bound) {
                    own.push(bound);
                }
            }
        }
        if !own.is_empty() {
            self.out.records.fn_bounds.insert(method, own);
        }
        Ok(())
    }

    /// The fast-reject head of an impl target's first type argument: its
    /// outer constructor (a fixed array with its length), or
    /// [`WILDCARD`] for a parameter, a const length or no argument.
    fn head(&self, template: TyId) -> u64 {
        let types = &self.out.types;
        let TyKind::Adt { targs, .. } = types.kind(template) else {
            return WILDCARD;
        };
        let Some(&first) = types.list(targs).first() else {
            return WILDCARD;
        };
        let (tag, value): (u64, u64) = match types.kind(first) {
            TyKind::Prim(p) => (1, u64::from(p)),
            TyKind::Adt { def, .. } => (2, u64::from(def)),
            TyKind::Tuple(list) => (3, types.list(list).len() as u64),
            TyKind::Array { len_lo, len_hi, .. } => {
                (4, u64::from(len_lo) | u64::from(len_hi) << 32)
            }
            TyKind::Slice(_) => (5, 0),
            TyKind::Reference { mutable, .. } => (6, u64::from(mutable)),
            TyKind::Pointer { mutable, .. } => (7, u64::from(mutable)),
            TyKind::Function { params, .. } => (8, types.list(params).len() as u64),
            TyKind::Never => (9, 0),
            TyKind::ConstValue { value, .. } => (10, u64::from(value)),
            _ => return WILDCARD,
        };
        // A colliding key (a huge length) only costs comparisons.
        (tag << 56) ^ value
    }

    /// Re-checks inherent impl pairs deferred before trait indexing, now
    /// that trait impls are indexed and user-trait where-clauses can prove
    /// disjointness (`nalgebra`'s `OMatrix<T, R, C>` with `C: DimName` vs
    /// `OMatrix<T, R, Dyn>`).
    fn check_deferred_inherent_overlaps(&mut self) -> TResult<()> {
        for (other, self_def) in std::mem::take(&mut self.out.inherent.deferred_overlaps) {
            self.ensure_inherent_bounds(other);
            self.ensure_inherent_bounds(self_def);
            if self.impls_overlap_late(other, self_def) {
                let (file, node, _) = self.item_of(self_def);
                return Err(self.error(file, node, DUPLICATE));
            }
        }
        Ok(())
    }

    /// Lowers inherent impl `imp`'s trait predicates into `pred_range` on
    /// demand, matching [`Cx::check_inherent_constrained`].
    fn ensure_inherent_bounds(&mut self, imp: u32) {
        if self.early_bounds.contains_key(&imp) {
            return;
        }
        let (file, _, item) = self.item_of(imp);
        let lifetimes = self.declared_lifetimes(file, &item);
        let (done, (start, end)) = self.item_bounds(file, &item, &lifetimes);
        if done.is_ok() {
            if end > start {
                self.out.traits.pred_range.insert(imp, (start, end));
            }
            self.early_bounds.insert(imp, ());
        } else {
            self.drop_preds((start, end));
        }
    }

    /// [`Cx::impls_overlap`] once trait impls are indexed: checks
    /// user-trait and `Sized` disjointness in addition to header
    /// unification and built-in bounds.
    fn impls_overlap_late(&mut self, a: u32, b: u32) -> bool {
        let (ta, tb) = (
            self.out.inherent.selfs[&a].template,
            self.out.inherent.selfs[&b].template,
        );
        let mut subst = FxMap::default();
        self.ready_projections(ta);
        self.ready_projections(tb);
        let mark = self.out.types.mark();
        let none = Vec::new();
        let unified = self.unify_headers(&[ta], &[tb], &mut subst, &|_| true)
            && [a, b].iter().all(|imp| {
                let needs = self.out.inherent.needs.get(imp).unwrap_or(&none);
                needs
                    .iter()
                    .all(|&(term, flag)| !self.lacks(term, flag, &subst))
            });
        let overlap = unified
            && !self.where_disjoint([b, a], &subst)
            && self.sized_disjoint([b, a], &subst).is_none();
        self.out.types.rollback(mark);
        overlap
    }

    /// Whether two impls' targets can denote one type that meets both
    /// impls' bounds: the targets unify (regions never decide, a const
    /// length meets any length) and no impl bound definitely fails for
    /// the unified arguments (rustc's coherence: only a local aggregate's
    /// missing derive or a definitely unsized type is negative evidence).
    fn impls_overlap(&mut self, a: u32, b: u32) -> bool {
        let (ta, tb) = (
            self.out.inherent.selfs[&a].template,
            self.out.inherent.selfs[&b].template,
        );
        let mut subst = FxMap::default();
        self.ready_projections(ta);
        self.ready_projections(tb);
        // The comparison's scratch types are not the crate's.
        let mark = self.out.types.mark();
        let none = Vec::new();
        let overlap = self.unify_headers(&[ta], &[tb], &mut subst, &|_| true)
            && [a, b].iter().all(|imp| {
                let needs = self.out.inherent.needs.get(imp).unwrap_or(&none);
                needs
                    .iter()
                    .all(|&(term, flag)| !self.lacks(term, flag, &subst))
            });
        self.out.types.rollback(mark);
        overlap
    }

    /// Whether `t` under `subst` is a local aggregate behind references
    /// (rustc's orphan rules: references are fundamental).
    fn local_head(&self, mut t: TyId, subst: &FxMap<u32, TyId>) -> bool {
        loop {
            t = self.resolve_param(t, subst);
            match self.out.types.kind(t) {
                TyKind::Reference { referent, .. } => t = referent,
                TyKind::Adt { def, .. } => return self.out.records.of_def.contains_key(&def),
                _ => return false,
            }
        }
    }

    /// Follows a parameter's binding in `subst`.
    pub(super) fn resolve_param(&self, mut t: TyId, subst: &FxMap<u32, TyId>) -> TyId {
        while let TyKind::Param { def, .. } | TyKind::ConstParam { def, .. } =
            self.out.types.kind(t)
            && let Some(&to) = subst.get(&def)
        {
            t = to;
        }
        t
    }

    /// Whether parameter `def` occurs in `t` under `subst`.
    fn occurs(&self, def: u32, t: TyId, subst: &FxMap<u32, TyId>) -> bool {
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            let t = self.resolve_param(t, subst);
            match self.out.types.kind(t) {
                TyKind::Param { def: d, .. } | TyKind::ConstParam { def: d, .. } if d == def => {
                    return true;
                }
                _ => self.out.types.parts(t, &mut stack),
            }
        }
        false
    }

    /// Unifies two types whose `bindable` parameters are variables (two
    /// impls' targets, or an impl target and a prefix type whose own
    /// parameters are rigid) with an occurs check; regions never decide.
    pub(super) fn unify_templates(
        &mut self,
        a: TyId,
        b: TyId,
        subst: &mut FxMap<u32, TyId>,
        bindable: &dyn Fn(u32) -> bool,
    ) -> bool {
        self.unify_leaving(&[a], &[b], subst, bindable, &mut None)
    }

    /// [`Cx::unify_templates`] of each pair of two lists, leaving a
    /// projection's part in `open` when given: what it is depends on what
    /// the rest binds ([`Cx::unify_headers`]).
    pub(super) fn unify_leaving(
        &mut self,
        as_list: &[TyId],
        bs_list: &[TyId],
        subst: &mut FxMap<u32, TyId>,
        bindable: &dyn Fn(u32) -> bool,
        open: &mut Option<Vec<(TyId, TyId)>>,
    ) -> bool {
        if as_list.len() != bs_list.len() {
            return false;
        }
        let mut pairs: crate::short::Short<(TyId, TyId), 8> = crate::short::Short::new((0, 0));
        for (&a, &b) in as_list.iter().zip(bs_list) {
            pairs.push((a, b));
        }
        // A const-term array length against a known one, compared once
        // the term's parameters are bound (`[u8; N]` with `N = 2` never
        // meets `[u8; 3]`).
        let mut lengths: Vec<(TyId, u64)> = Vec::new();
        while let Some((a, b)) = pairs.pop() {
            let (a, b) = (self.resolve_param(a, subst), self.resolve_param(b, subst));
            if a == b {
                continue;
            }
            let (ka, kb) = (self.out.types.kind(a), self.out.types.kind(b));
            if let Some(open) = open
                && (matches!(ka, TyKind::Projection { .. })
                    || matches!(kb, TyKind::Projection { .. }))
            {
                open.push((a, b));
                continue;
            }
            let bind = match (ka, kb) {
                (TyKind::Param { def, .. } | TyKind::ConstParam { def, .. }, _)
                    if bindable(def) =>
                {
                    Some((def, b))
                }
                (_, TyKind::Param { def, .. } | TyKind::ConstParam { def, .. })
                    if bindable(def) =>
                {
                    Some((def, a))
                }
                _ => None,
            };
            if let Some((def, to)) = bind {
                if self.occurs(def, to, subst) {
                    return false;
                }
                subst.insert(def, to);
                continue;
            }
            let same_shape = match (ka, kb) {
                (TyKind::Adt { def: d, .. }, TyKind::Adt { def: e, .. }) => d == e,
                (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                    self.out.types.list(x).len() == self.out.types.list(y).len()
                }
                (TyKind::Reference { mutable: m, .. }, TyKind::Reference { mutable: n, .. })
                | (TyKind::Pointer { mutable: m, .. }, TyKind::Pointer { mutable: n, .. }) => {
                    m == n
                }
                (TyKind::Slice(_), TyKind::Slice(_))
                | (TyKind::ArrayN { .. }, TyKind::ArrayN { .. }) => true,
                // Objects of one shape by their arguments (`impl<T> K for
                // dyn A<T, T>` meets `dyn A<T, u32>`).
                (TyKind::Dynamic { shape: s, .. }, TyKind::Dynamic { shape: t, .. }) => s == t,
                (
                    TyKind::Array {
                        len_lo: l,
                        len_hi: h,
                        ..
                    },
                    TyKind::Array {
                        len_lo: m,
                        len_hi: i,
                        ..
                    },
                ) => (l, h) == (m, i),
                // A const length meets any length its term may take; bind
                // a bindable const parameter to the concrete length so
                // downstream where-clause refutation sees `N = 2`.
                (
                    TyKind::ArrayN { elem: x, len },
                    TyKind::Array {
                        elem: y,
                        len_lo,
                        len_hi,
                    },
                )
                | (
                    TyKind::Array {
                        elem: y,
                        len_lo,
                        len_hi,
                    },
                    TyKind::ArrayN { elem: x, len },
                ) => {
                    let n = u64::from(len_lo) | (u64::from(len_hi) << 32);
                    let term = self.resolve_param(len, subst);
                    if let TyKind::ConstParam { def, ty, .. } = self.out.types.kind(term)
                        && bindable(def)
                    {
                        let value = self.out.types.const_value(ty, u128::from(n));
                        subst.insert(def, value);
                    } else {
                        lengths.push((len, n));
                    }
                    pairs.push((x, y));
                    continue;
                }
                (
                    TyKind::Function {
                        is_unsafe: u,
                        c_abi: c,
                        params: x,
                        ..
                    },
                    TyKind::Function {
                        is_unsafe: v,
                        c_abi: d,
                        params: y,
                        ..
                    },
                ) => {
                    (u, c) == (v, d) && self.out.types.list(x).len() == self.out.types.list(y).len()
                }
                _ => false,
            };
            if !same_shape {
                return false;
            }
            let (mut xs, mut ys) = (Vec::new(), Vec::new());
            self.out.types.parts(a, &mut xs);
            self.out.types.parts(b, &mut ys);
            if xs.len() != ys.len() {
                return false;
            }
            pairs.extend(xs.into_iter().zip(ys));
        }
        // An unbound term takes one length (`([u8; N], [u16; N])` never
        // meets `([u8; 3], [u16; 2])`).
        let mut taken: FxMap<TyId, u64> = FxMap::default();
        lengths.into_iter().all(|(term, len)| {
            let term = self.resolve_param(term, subst);
            match self.out.types.as_value(term) {
                Some((_, bits)) => bits == u128::from(len),
                None => *taken.entry(term).or_insert(len) == len,
            }
        })
    }

    /// Whether `t` under `subst` definitely lacks a built-in trait of
    /// `need`: a local aggregate without the derive (a derived one needs
    /// it of its type arguments), a tuple or array of such, a mutable
    /// reference to a local aggregate, or an unsized `str` or slice for
    /// `Sized`. A parameter
    /// or foreign type may gain an impl, so it is no evidence.
    fn lacks(&self, t: TyId, need: u8, subst: &FxMap<u32, TyId>) -> bool {
        let types = &self.out.types;
        let mut stack = vec![(t, need)];
        while let Some((t, need)) = stack.pop() {
            let t = self.resolve_param(t, subst);
            let traits = need & (COPY | CLONE);
            match types.kind(t) {
                TyKind::Slice(_) if need & SIZED_BOUND != 0 => return true,
                // `&mut X` is never `Copy` or `Clone`, but only this
                // crate's aggregate under fundamental references rules out
                // another crate's impl.
                TyKind::Reference {
                    mutable: true,
                    referent,
                    ..
                } if traits != 0 && self.local_head(referent, subst) => return true,
                _ if t == super::ty::STR && need & SIZED_BOUND != 0 => return true,
                TyKind::Adt { def, targs, .. } if traits != 0 => {
                    let Some(&adt) = self.out.records.of_def.get(&def) else {
                        continue;
                    };
                    let derives = self.out.records.adts[adt as usize].derives;
                    if derives & traits != traits {
                        return true;
                    }
                    let owed = types
                        .list(targs)
                        .iter()
                        .enumerate()
                        .filter(|&(at, _)| self.out.records.owed_args(def, at));
                    stack.extend(owed.map(|(_, &arg)| (arg, traits)));
                }
                TyKind::Tuple(list) if traits != 0 => {
                    stack.extend(types.list(list).iter().map(|&e| (e, traits)));
                }
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } if traits != 0 => {
                    stack.push((elem, traits));
                }
                _ => {}
            }
        }
        false
    }

    /// The type and const parameter definitions `root` names.
    pub(super) fn params_in(&self, root: TyId, out: &mut FxMap<u32, ()>) {
        let types = &self.out.types;
        let mut stack = vec![root];
        while let Some(t) = stack.pop() {
            match types.kind(t) {
                TyKind::Param { def, .. } | TyKind::ConstParam { def, .. } => {
                    out.insert(def, ());
                }
                // A trait object's arguments and equality values
                // constrain (rustc visits existential predicates).
                TyKind::Adt { targs: list, .. }
                | TyKind::Dynamic { targs: list, .. }
                | TyKind::Tuple(list) => {
                    stack.extend_from_slice(types.list(list));
                }
                TyKind::ArrayN { elem, len } => stack.extend([elem, len]),
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                // A parameter of a projection constrains nothing
                // (rustc's `parameters_for` skips projections).
                TyKind::FnItem { .. }
                | TyKind::ConstValue { .. }
                | TyKind::Never
                | TyKind::Foreign { .. }
                | TyKind::Prim(_)
                | TyKind::Projection { .. }
                | TyKind::Opaque { .. }
                | TyKind::Closure { .. } => {}
            }
        }
    }

    /// The member functions named `name` of aggregate `adt_def`'s
    /// inherent impls, with their impls. The type an inherent associated
    /// type path names (the subset): among aggregate `adt_def`'s impls'
    /// aliases `name`, those accessible from `module`, the one whose
    /// closed target is the prefix type `prefix_ty`; generic or
    /// lifetime-bearing owners and members are beyond the subset. `None`
    /// without such an alias (the path is not one). `node` is the path,
    /// `prefix` its prefix syntax and `annotation` whether that is a
    /// qualified type (`<S>::A`); the semantic view records the
    /// selection.
    pub(super) fn inherent_type(
        &mut self,
        file: u32,
        (node, prefix, annotation): (NodeId, NodeId, bool),
        (adt_def, prefix_ty): (u32, TyId),
        (name, module): (&str, u32),
    ) -> TResult<Option<TyId>> {
        let k = self.k;
        let Some(id) = k.names.find(name) else {
            return Ok(None);
        };
        // An early use (a field or header) readies the impls defining
        // aliases first, once.
        if !self.out.inherent.types_ready {
            let mut owners: Vec<u32> = self.out.inherent.types_of.keys().copied().collect();
            owners.sort_unstable();
            for self_def in owners {
                self.declare_inherent_header(self_def)?;
            }
            self.out.inherent.types_ready = true;
        }
        if !self.out.inherent.type_names.contains_key(&(adt_def, id.0)) {
            return Ok(None);
        }
        // The accessible candidates whose closed target is the prefix
        // type, among those of its head and the wildcard's.
        let head = self.head(prefix_ty);
        let bucket = |h: u64| {
            self.out
                .inherent
                .type_heads
                .get(&(adt_def, id.0, h))
                .map_or(&[][..], Vec::as_slice)
        };
        let found = bucket(head).iter().chain(if head == WILDCARD {
            &[][..]
        } else {
            bucket(WILDCARD)
        });
        let generic =
            |def: u32| !self.params_of(def).is_empty() || !self.out.generics_of(def).0.is_empty();
        let mut accessible = false;
        let mut hits = Vec::new();
        for &(alias, self_def) in found {
            if !k.accessible(k.defs[alias as usize].access, module) {
                continue;
            }
            accessible = true;
            if generic(self_def) || generic(alias) || self.out.types.has_regions(prefix_ty) {
                return Err(self.error(file, node, UNSUPPORTED));
            }
            if self.out.inherent.selfs[&self_def].template == prefix_ty {
                hits.push((alias, self_def));
            }
        }
        if !accessible {
            return Err(self.error(file, node, NO_TYPE));
        }
        let &[(alias, self_def)] = hits.as_slice() else {
            let message = if hits.is_empty() { NO_TYPE } else { AMBIGUOUS };
            return Err(self.error(file, node, message));
        };
        let ty = self.alias_target(alias)?;
        if self.semantics {
            self.out.semantic.paths.push(super::semantic::Path {
                source: (file, node.index()),
                method: alias,
                kind: super::semantic::PathKind::Inherent {
                    implementation: self_def,
                    prefix: (file, prefix.index()),
                    annotation,
                },
            });
        }
        Ok(Some(ty))
    }

    /// The module of type use `node` naming an aggregate (recorded with
    /// the inherent associated types feature; the crate root otherwise).
    pub(super) fn type_use_module(&self, file: u32, node: NodeId) -> u32 {
        let key = crate::names::node_key(file, node.index());
        self.type_modules.get(&key).copied().unwrap_or(0)
    }

    /// An aggregate-relative type path `S::A` (`node`, its aggregate
    /// `base` and the use's `module`) naming an inherent associated type.
    pub(super) fn inherent_type_path(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        base: u32,
        module: u32,
    ) -> TResult<Option<T>> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Path { segments, .. } = ast.node(node).kind else {
            return Ok(None);
        };
        let segs = ast.list(segments);
        let (Some(&last), Some(at)) = (segs.last(), segs.len().checked_sub(2)) else {
            return Ok(None);
        };
        let (last, prefix) = (NodeId::from_index(last), NodeId::from_index(segs[at]));
        if self.out.inherent.types.is_empty() || !matches!(ast.node(last).kind, Kind::Name) {
            return Ok(None);
        }
        let prefix_ty = self.alias_prefix(lower, node, (base, 2))?;
        let Some(prefix_ty) = prefix_ty.as_canon() else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let text = &self.k.files[file as usize].text[self.span(file, last).range()];
        let text = text.strip_prefix("r#").unwrap_or(text);
        let found = self.inherent_type(
            file,
            (node, prefix, false),
            (base, prefix_ty),
            (text, module),
        )?;
        Ok(found.map(T::canon))
    }

    /// An impl's `Self::A` or `<Self>::A` (`node`, member name `last`)
    /// naming an inherent associated type of its target: a trait impl's
    /// too, before its trait's (rustc's inherent-first lookup, whose
    /// private or unmatched candidates are errors, not a fallback).
    pub(super) fn inherent_self_type(
        &mut self,
        file: u32,
        node: NodeId,
        base: u32,
        last: NodeId,
    ) -> TResult<Option<T>> {
        if self.out.inherent.types.is_empty() {
            return Ok(None);
        }
        let Some(template) = self
            .out
            .inherent
            .selfs
            .get(&base)
            .or_else(|| self.out.traits.selfs.get(&base))
            .map(|info| info.template)
        else {
            return Ok(None);
        };
        let TyKind::Adt { def: adt_def, .. } = self.out.types.kind(template) else {
            return Ok(None);
        };
        let ast = &self.k.files[file as usize].ast;
        let (prefix, annotation) = match ast.node(node).kind {
            Kind::Qualified { ty, .. } => (ty, true),
            Kind::Path { segments, .. } if ast.list(segments).len() >= 2 => {
                let segs = ast.list(segments);
                (NodeId::from_index(segs[segs.len() - 2]), false)
            }
            _ => return Ok(None),
        };
        let text = &self.k.files[file as usize].text[self.span(file, last).range()];
        let text = text.strip_prefix("r#").unwrap_or(text);
        let module = self.def_module(base);
        let found = self.inherent_type(
            file,
            (node, prefix, annotation),
            (adt_def, template),
            (text, module),
        )?;
        Ok(found.map(T::canon))
    }

    pub fn inherent_members(&self, adt_def: u32, name: &str) -> &[(u32, u32)] {
        self.k
            .names
            .find(name)
            .and_then(|name| self.out.inherent.by_name.get(&(adt_def, name.0)))
            .map_or(&[], Vec::as_slice)
    }
}
