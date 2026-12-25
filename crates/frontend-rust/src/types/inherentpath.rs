//! Type-relative value paths to inherent members (`S::<u8>::f`,
//! `Self::C`, `<[T]>::len`): the prefix type, the member its inherent
//! impls define, and the impl's arguments (early evaluation readies the
//! owner's impls first).

use super::body::Body;
use super::infer::{T, View};
use super::semantic::region_pairs;
use super::ty::{Region, Subst, TyId, TyKind};
use super::{RegionRecord, TResult, UNSUPPORTED};
use crate::names::{DefKind, NONE, Ns, node_key};
use crate::syntax::{Kind, NodeId};

const PRIMITIVE_ARGS: &str = "primitive constants do not accept generic arguments";
const GENERIC_SELF: &str =
    "generic `Self` types are currently not permitted in anonymous constants";

impl Body<'_, '_> {
    /// Refuses `Self` of inherent impl `base` in this anonymous constant
    /// when the impl's type has parameters, lifetimes included, unless
    /// the constant is a repeat count. rustc's resolution allows generic
    /// type-namespace names in a repeat count only, and its type lowering
    /// refuses a generic `Self` elsewhere (`fn f() -> [u8; Self::N]` in
    /// `impl<T> S<T>`; the reference accepts it).
    fn anon_self(&self, node: NodeId, base: u32) -> TResult<()> {
        self.check_anon_self(node, self.cx.out.inherent.selfs[&base].template)
    }

    fn check_anon_self(&self, node: NodeId, template: TyId) -> TResult<()> {
        let key = node_key(self.file, self.root.index());
        let Some(&(_, false)) = self.cx.k.anon_scopes.get(&key) else {
            return Ok(());
        };
        let types = &self.cx.out.types;
        match types.has_params(template) || types.has_regions(template) {
            true => Err(self.error(node, GENERIC_SELF)),
            false => Ok(()),
        }
    }

    /// The `Self` type of trait impl `base`, lowering its target type on
    /// demand when an anonymous constant inside the impl's own header
    /// (`impl From<[u8; Self::MAX_LEN]> for AeadKey`) names `Self` before
    /// [`super::Cx::trait_impl_header`] records [`super::traits::Traits::selfs`].
    pub(super) fn trait_impl_self(&mut self, node: NodeId, base: u32) -> TResult<Option<TyId>> {
        if !self.cx.out.traits.impl_of.contains_key(&base) {
            return Ok(None);
        }
        let template = match self.cx.out.traits.selfs.get(&base) {
            Some(info) => info.template,
            None => {
                if self.def != self.cx.k.root_def {
                    return Ok(None);
                }
                let (file, _, item) = self.cx.item_of(base);
                let crate::syntax::ItemKind::Impl { ty: target, .. } = item.kind else {
                    return Ok(None);
                };
                let lifetimes = self.cx.lifetime_params(file, item.generics)?;
                let mut nodes = Vec::new();
                let mut lower =
                    super::elab::Lower::new(file, super::elab::Mode::Signature, None, &mut nodes);
                lower.push_impl_frame(lifetimes);
                let t = self.cx.lower(&mut lower, target)?;
                let Some(template) = t.as_canon() else {
                    return Ok(None);
                };
                template
            }
        };
        if self.def == self.cx.k.root_def {
            self.check_anon_self(node, template)?;
        }
        Ok(Some(template))
    }

    /// The inherent member function a type-relative value path
    /// `L::<..>::f` names, with its impl's arguments: the impl's target
    /// over fresh arguments unified with the path's prefix type.
    pub(super) fn inherent_member(&mut self, node: NodeId) -> TResult<Option<(u32, Vec<T>)>> {
        let key = crate::names::node_key(self.file, node.index());
        let Some(&base) = self.cx.drops.associated.get(&key) else {
            return Ok(None);
        };
        // `Self::Out::C` names a member of the projection.
        if self.cx.multi_associated(self.file, node) {
            return Ok(None);
        }
        let k = self.cx.k;
        // `Self` names the impl of the member whose body this is, or (an
        // anonymous constant's, owned by the crate root) the impl it
        // appears in, which resolution found lexically (zmij's `[0; if
        // Self::COMPRESS { .. }]` in an inherent `const fn`).
        let own_impl = k.defs[base as usize].kind == DefKind::SelfType
            && (self.cx.out.inherent.members.get(&self.def) == Some(&base)
                || self.def == k.root_def)
            && self.cx.out.inherent.selfs.contains_key(&base);
        if own_impl && self.def == k.root_def {
            self.anon_self(node, base)?;
        }
        // A trait impl's `Self::D` is type-relative too: an inherent
        // member of its `Self` type comes before the trait's
        // (`recursion/readiness/inherent-precedence`).
        let trait_impl = k.defs[base as usize].kind == DefKind::SelfType
            && self.cx.out.traits.impl_of.contains_key(&base);
        // A primitive's own members in a `rustc_coherence_is_core` crate
        // (`impl u8 { const BITS .. }`) are type-relative too.
        let primitive =
            k.defs[base as usize].kind == DefKind::Primitive && self.cx.out.inherent.primitive;
        if !own_impl
            && !trait_impl
            && !primitive
            && !matches!(
                k.defs[base as usize].kind,
                DefKind::Struct | DefKind::Enum | DefKind::Alias
            )
        {
            return Ok(None);
        }
        let Kind::Path { segments, .. } = self.ast.node(node).kind else {
            return Ok(None);
        };
        let Some(&last) = self.ast.list(segments).last() else {
            return Ok(None);
        };
        let last = NodeId::from_index(last);
        // A member's own generic arguments `f::<..>`.
        let name = match self.ast.node(last).kind {
            Kind::Name => last,
            Kind::Applied { base, .. } if matches!(self.ast.node(base).kind, Kind::Name) => base,
            _ => return Err(self.error(node, UNSUPPORTED)),
        };
        let t = match (own_impl, trait_impl) {
            (true, _) => T::canon(self.cx.out.inherent.selfs[&base].template),
            (false, true) => match self.trait_impl_self(node, base)? {
                Some(template) => T::canon(template),
                None => return Ok(None),
            },
            (false, false) if primitive => T::canon(self.cx.out.def_ty[base as usize]),
            (false, false) => {
                // An early evaluation declares the aggregate's inherent
                // impls once the prefix's arguments are lowered, before its
                // instance (`inherent-headers/generic-owner`,
                // `lookup-readiness/bounded-reference-owner`).
                let aggregate =
                    matches!(k.defs[base as usize].kind, DefKind::Struct | DefKind::Enum);
                if aggregate {
                    self.cx.ready.prefix_owner = Some(base);
                }
                let prefix =
                    match aggregate && self.cx.semantics && !self.cx.params_of(base).is_empty() {
                        true => self.deferred_prefix(node, base),
                        false => self.path_prefix(node, base),
                    };
                self.cx.ready.prefix_owner = None;
                let prefix = prefix?;
                let segs = self.ast.list(segments);
                let segment = NodeId::from_index(segs[segs.len().saturating_sub(2)]);
                if aggregate && matches!(self.ast.node(segment).kind, Kind::Applied { .. }) {
                    self.prefix_wf(segment, prefix);
                }
                prefix
            }
        };
        // An alias of a closed projection names its normal form's members
        // (std's `ValidRawFd::new(fd)` of `type ValidRawFd =
        // NotAllOnes<RawFd>`, `<i32 as NotAllOnesHelper>::Type`).
        let t = match k.defs[base as usize].kind == DefKind::Alias {
            true => self.closed_alias_prefix(t)?,
            false => t,
        };
        let deferred = matches!(&self.sem.deferred_prefix, Some((at, _)) if *at == node);
        if !deferred
            && let Some(def) =
                self.primitive_member(node, t, name, (name != last).then_some(last))?
        {
            return Ok(Some((def, Vec::new())));
        }
        let found = self.inherent_in(node, t, name)?;
        // A trait member's prefix lowers as written.
        if deferred && found.is_none() {
            self.sem.deferred_prefix = None;
        }
        if let Some((_, vars)) = &found
            && self.cx.semantics
            && !own_impl
            && !trait_impl
            && matches!(k.defs[base as usize].kind, DefKind::Struct | DefKind::Enum)
        {
            self.sem.prefix_vars = Some((node, vars.clone()));
        }
        if let Some((def, vars)) = &found
            && name != last
        {
            let written = self.cx.path_args(self.file, node);
            self.inherent_regions(node, *def, &written);
            self.own_args(node, last, *def, vars)?;
        }
        if let Some((def, _)) = &found
            && self.cx.semantics
        {
            let segs = self.ast.list(segments);
            let prefix = segs[segs.len().saturating_sub(2)];
            self.sem.paths.push(super::semantic::Path {
                source: (self.file, node.index()),
                method: *def,
                kind: super::semantic::PathKind::Inherent {
                    implementation: self.cx.out.inherent.members[def],
                    prefix: (self.file, prefix),
                    annotation: false,
                },
            });
        }
        Ok(found)
    }

    /// Prefix `t` of an alias path in normal form when it is a closed
    /// projection, pending or written; otherwise `t`.
    pub(super) fn closed_alias_prefix(&mut self, t: T) -> TResult<T> {
        if self.inf.shallow(t).as_canon().is_none()
            && self.inf.has_projection_work()
            && self.inf.holds_pending_projection(t, &self.cx.out.types)
        {
            self.normalize_projections()?;
        }
        let Some(ty) = self.inf.shallow(t).as_canon() else {
            return Ok(t);
        };
        // An aggregate's projected arguments (a defaulted `<View<&'a T> as
        // Storage>::Item`) are compared with an impl's target too
        // (`overlap-projections/associated-function`).
        let whole = matches!(
            self.cx.out.types.kind(ty),
            super::ty::TyKind::Projection { .. }
        );
        match (whole, self.cx.out.types.has_params(ty)) {
            (true, true) => Ok(t),
            (true, false) => Ok(T::canon(self.cx.normalize_in(ty, None))),
            (false, _) if !self.cx.out.types.has_projections(ty) => Ok(t),
            (false, _) => {
                let env = self.env();
                Ok(T::canon(self.cx.normalize_keeping(ty, &env)))
            }
        }
    }

    /// The published primitive constant `MAX` or `MIN` a type-relative
    /// path names on prefix type `t` (`u8::MAX`, `W::MAX` of `type W =
    /// u8`, `Self::Item::MAX`, `f64::MIN`), selected before any trait
    /// member as the library's inherent `impl u8` is (`primitive-
    /// constants/float-trait-priority`). Its member segment `applied`
    /// takes no generic arguments (`MAX::<>` is empty). An `f16` or
    /// `f128` prefix needs its type's feature (`float-wide-ungated`).
    pub(super) fn primitive_member(
        &mut self,
        node: NodeId,
        t: T,
        name: NodeId,
        applied: Option<NodeId>,
    ) -> TResult<Option<u32>> {
        let k = self.cx.k;
        let text = &k.files[self.file as usize].text[self.ast.node(name).span.range()];
        // A source core's `MAX` constants are its own inherent impls'
        // (`f32::MAX`, `impl u8 { pub const MAX: Self = !0; }`).
        let min = match text {
            "MAX" => false,
            "MIN" => true,
            _ => return Ok(None),
        };
        if k.no_core {
            return Ok(None);
        }
        // A projected prefix settles first: a pending one, or a closed
        // one an alias names (`W::<S>::MAX` of `type W<T> = <T as
        // K>::Out`).
        if self.inf.shallow(t).as_canon().is_none() {
            self.normalize_projections()?;
        }
        let Some(mut ty) = self.inf.shallow(t).as_canon() else {
            return Ok(None);
        };
        if matches!(
            self.cx.out.types.kind(ty),
            super::ty::TyKind::Projection { .. }
        ) {
            ty = self.cx.normalize_in(ty, None);
        }
        let Some(def) = self.cx.primitive_max_of(ty, min) else {
            return Ok(None);
        };
        if let Some(float) = super::ty::as_float(ty)
            && !self.cx.allows_float(self.file, node, float)
        {
            return Err(self.error(node, super::littype::WIDE_FLOAT));
        }
        if let Some(applied) = applied
            && let Kind::Applied { args, .. } = self.ast.node(applied).kind
            && !self.ast.list(args).is_empty()
        {
            return Err(self.error(applied, PRIMITIVE_ARGS));
        }
        self.cx
            .refs
            .insert(super::ref_key(self.file, node.index(), Ns::Value), def);
        Ok(Some(def))
    }

    /// The owner key of receiver step or prefix `t`'s primitive inherent
    /// members ([`super::inherent::primitive_owner`]), its head known.
    pub(super) fn primitive_step_owner(&mut self, t: T) -> Option<u32> {
        let base = super::inherent::PRIMITIVE_OWNERS;
        Some(match self.view(t) {
            View::Slice(_) => base,
            View::Array(..) | View::ArrayN(..) => base + 1,
            View::Pointer(mutable, _) => base + 2 + u32::from(mutable),
            View::Reference(mutable, ..) => base + 4 + u32::from(mutable),
            View::Never => base + 6,
            View::Tuple(_) => base + 7,
            View::Function { .. } => base + 8,
            View::Prim => {
                let c = self.known_canon(t)?;
                return super::inherent::primitive_owner(&self.cx.out.types, c);
            }
            _ => return None,
        })
    }

    /// The inherent member function named as `last` of prefix type `t`
    /// and its impl's arguments.
    pub(super) fn inherent_in(
        &mut self,
        node: NodeId,
        t: T,
        last: NodeId,
    ) -> TResult<Option<(u32, Vec<T>)>> {
        let k = self.cx.k;
        let text = &k.files[self.file as usize].text[self.ast.node(last).span.range()];
        let text = text.strip_prefix("r#").unwrap_or(text);
        // A slice prefix meets the published slice members (`<[T]>::len`).
        let found: Vec<(u32, u32)> = match self.inf.view(t, &self.cx.out.types) {
            View::Adt(adt_def, _) => {
                self.cx.ready_inherent(adt_def)?;
                self.cx.inherent_members(adt_def, text).to_vec()
            }
            // A primitive's own members before the published ones.
            View::Slice(_)
                if self.cx.out.inherent.primitive
                    && !self
                        .cx
                        .inherent_members(super::inherent::PRIMITIVE_OWNERS, text)
                        .is_empty() =>
            {
                self.cx
                    .inherent_members(super::inherent::PRIMITIVE_OWNERS, text)
                    .to_vec()
            }
            View::Slice(_) => self.cx.reach_slice_members(text).into_iter().collect(),
            _ if self.cx.out.inherent.primitive
                && let Some(owner) = self.primitive_step_owner(t) =>
            {
                self.cx.inherent_members(owner, text).to_vec()
            }
            // An object's inherent members are its principal's (`<dyn
            // Value>::forward`).
            View::Rigid => match self
                .inf
                .shallow(t)
                .as_canon()
                .map(|s| self.cx.out.types.kind(s))
            {
                Some(TyKind::Dynamic { shape, .. }) => {
                    let principal = self.cx.out.types.dyn_shape(shape).principal;
                    self.cx.ready_inherent(principal)?;
                    self.cx.inherent_members(principal, text).to_vec()
                }
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        // Trait members follow when no inherent member applies.
        let Some((def, self_def)) = self.select_inherent(node, &found, t, text)? else {
            return Ok(None);
        };
        // A private member steps aside for a trait's of its name, as a
        // method call's does.
        if !k.accessible(k.defs[def as usize].access, self.module) {
            return match self.trait_member_may_apply(t, text)? {
                true => Ok(None),
                false => Err(self.error(node, super::inherent::PRIVATE_METHOD)),
            };
        }
        if self.sets_aside(node, def) {
            return Ok(None);
        }
        let template = self.cx.out.inherent.selfs[&self_def].template;
        // An early evaluation may name a constant before its item type
        // (and parameters) are elaborated (readiness).
        if k.defs[def as usize].kind == DefKind::Const {
            self.cx.ensure_item_type(def)?;
        }
        let vars: Vec<T> = (0..self.cx.params_of(def).len())
            .map(|_| self.inf.new_var(super::infer::VarKind::General))
            .collect();
        let own = self
            .inf
            .instantiate(&mut self.cx.out.types, template, &vars);
        self.unify(node, own, t)?;
        // The impl's built-in bounds are the path's to meet once its
        // arguments are known (a sole member is named over them).
        let needs = self
            .cx
            .out
            .inherent
            .needs
            .get(&self_def)
            .cloned()
            .unwrap_or_default();
        for (term, flag) in needs {
            let traits = flag & (super::adt::IMPL_BUILTINS | super::generics::SIZED_BOUND);
            if traits != 0 {
                let v = self.inf.instantiate(&mut self.cx.out.types, term, &vars);
                self.member_needs.push((node, v, traits));
            }
        }
        self.cx
            .refs
            .insert(super::ref_key(self.file, node.index(), Ns::Value), def);
        Ok(Some((def, vars)))
    }
}

/// An inherent member path's written prefix, related to its impl's
/// `Self` as the body's types resolve ([`Body::prefix_checks_before`]):
/// the path's start, the impl's `Self` template, the item's early
/// regions (the impl's first), the impl's type arguments and the prefix.
pub(super) struct PrefixCheck {
    lo: u32,
    /// A constant's declared type naming its impl's parameters, which
    /// the check interns under the item's regions, then under its
    /// resolved arguments, before the impl's `Self` (`selected-scalar`:
    /// `<T as Pick<'1>>::Out`, `<Tag as Pick<'1>>::Out`, `S<'1, Tag>`).
    declared: Option<TyId>,
    template: TyId,
    regions: Vec<Region>,
    vars: Vec<T>,
    prefix: T,
}

/// A deferred prefix ([`Body::deferred_prefix`]): its aggregate, its
/// written lifetimes, its type arguments.
pub(super) type DeferredPrefix = (u32, Option<Vec<Region>>, Vec<T>);

impl Body<'_, '_> {
    /// The semantic view's prefix at path `node` of an aggregate `base`
    /// with type or const parameters (`S::<u8>::m`): its type arguments
    /// lower here, its lifetimes wait for the member's item, so the
    /// lookup's type is a local one that interns nothing
    /// ([`Body::inherent_path_item`]).
    fn deferred_prefix(&mut self, node: NodeId, base: u32) -> TResult<T> {
        let (lifetimes, targs) =
            self.in_body_lower_pub(node, |cx, lower| cx.prefix_targs(lower, node, base))?;
        let count = self.cx.out.generics_of(base).0.len() as u32;
        let identity: Vec<u32> = (0..count).map(|i| Region::bound(0, i).raw()).collect();
        let args = self.cx.out.types.intern_list(&identity);
        let t = self.inf.adt(base, args, &targs);
        self.sem.deferred_prefix = Some((node, (base, lifetimes, targs)));
        Ok(t)
    }

    /// The semantic view's item of an inherent member `def` named by a path
    /// at `node`. With a prefix naming an aggregate (`S::m`, `S::<u8>::m`
    /// probes): the impl's lifetimes and the member's early ones are fresh
    /// `item-argument` regions at `node`, its item over them, then the impl's
    /// `Self` under them, then a deferred prefix with fresh `item-argument`
    /// regions for its elided lifetimes; the prefix relates to the impl's
    /// `Self` as the body ends, after the item's predicates (`k1`, `j4`).
    /// Otherwise (`<S>::m`) as a dot call's ([`Body::inherent_item`]), the
    /// impl's `Self` under those regions equal to the prefix type here
    /// (`qualified-existential-captures`).
    pub(super) fn inherent_path_item(&mut self, node: NodeId, def: u32, ty: TyId) -> TyId {
        let self_def = self.cx.out.inherent.members[&def];
        let template = self.cx.out.inherent.selfs[&self_def].template;
        let vars = match self.sem.prefix_vars.take() {
            Some((at, vars)) if at == node => Some(vars),
            other => {
                self.sem.prefix_vars = other;
                None
            }
        };
        let deferred = match self.sem.deferred_prefix.take() {
            Some((at, d)) if at == node => Some(d),
            other => {
                self.sem.deferred_prefix = other;
                None
            }
        };
        let aggregate = vars.is_some();
        let (item, regions) = match self.cx.k.defs[def as usize].kind {
            DefKind::Const => match self.inherent_const(node, def, template, aggregate) {
                Some(regions) => (ty, regions),
                None if aggregate => (ty, Vec::new()),
                None => return ty,
            },
            _ => {
                let item = self.inherent_item_with(node, def, ty, !aggregate);
                let regions: Vec<Region> = match self.cx.out.types.kind(item) {
                    TyKind::FnItem { args, .. } if item != ty => self
                        .cx
                        .out
                        .types
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect(),
                    _ if aggregate => Vec::new(),
                    _ => return item,
                };
                if !regions.is_empty() {
                    self.region_outlives(node, def, &regions);
                    if aggregate {
                        self.cx.out.types.substitute(template, &regions);
                    }
                }
                (item, regions)
            }
        };
        let prefix = match deferred {
            Some(d) => Some(self.materialize_prefix(node, d)),
            None => self
                .prefix
                .filter(|p| p.0 == node)
                .and_then(|p| p.1.as_canon())
                .map(|p| T::canon(self.aliased_prefix(node, p))),
        };
        let Some(prefix) = prefix else {
            return item;
        };
        if let Some(mut vars) = vars {
            vars.truncate(self.cx.params_of(self_def).len());
            let lo = self.ast.node(node).span.lo;
            let declared = match self.cx.k.defs[def as usize].kind {
                DefKind::Const => Some(self.cx.out.def_ty[def as usize])
                    .filter(|&t| t != NONE && self.cx.out.types.has_params(t)),
                _ => None,
            };
            self.sem.prefix_checks.push(PrefixCheck {
                lo,
                declared,
                template,
                regions,
                vars,
                prefix,
            });
            return item;
        }
        let mut pairs = Vec::new();
        region_pairs(&self.cx.out.types, template, prefix.0, &mut pairs);
        let body = (self.file, self.root.index());
        for (left, right) in pairs {
            let left = match left.as_bound() {
                Some((0, index)) => regions.get(index as usize).copied().unwrap_or(left),
                _ => left,
            };
            if left != right && left.as_bound().is_none() && right.as_bound().is_none() {
                self.push_region(RegionRecord::Equal {
                    body,
                    left: left.raw(),
                    right: right.raw(),
                });
            }
        }
        item
    }

    /// A deferred prefix at path `node` under its written lifetimes, else
    /// fresh `item-argument` regions, interned when its type arguments are
    /// known (`S<'2, u8>` after the impl's `S<'1, T>`).
    fn materialize_prefix(&mut self, node: NodeId, (base, lifetimes, targs): DeferredPrefix) -> T {
        let count = self.cx.out.generics_of(base).0.len();
        let lifetimes = match lifetimes {
            Some(written) => self.aliased_lifetimes(node, written),
            None => (0..count)
                .map(|_| self.fresh_region(node, "item-argument"))
                .collect(),
        };
        let raws: Vec<u32> = lifetimes.iter().map(|r| r.raw()).collect();
        let args = self.cx.out.types.intern_list(&raws);
        let targs: Vec<T> = targs.into_iter().map(|t| self.inf.shallow(t)).collect();
        if !targs.iter().all(|t| t.as_canon().is_some()) {
            return self.inf.adt(base, args, &targs);
        }
        let items: Vec<TyId> = targs.iter().map(|t| t.0).collect();
        let targs = self.cx.out.types.intern_list(&items);
        let ty = self.cx.out.types.intern(TyKind::Adt {
            def: base,
            args,
            targs,
        });
        T::canon(self.aliased_prefix(node, ty))
    }

    /// Before node `node`'s type resolves (`u32::MAX` at the end): its
    /// equality goals' quantified projections ([`Body::quantified_equality_proof`]),
    /// then the prefix checks of the paths starting at or before it, in
    /// source order (the body's types resolve in preorder; `i4`: the
    /// impl's `Self` and the prefix resolved before the call's type): the
    /// impl's `Self` under the item's regions and resolved arguments,
    /// the prefix resolved, and an equality per pair of their regions
    /// that differ (`left` the impl's).
    pub(super) fn prefix_checks_before(&mut self, node: u32) {
        let lo = match node {
            u32::MAX => u32::MAX,
            _ => {
                self.ast
                    .node(crate::syntax::NodeId::from_index(node))
                    .span
                    .lo
            }
        };
        let mut tails: Vec<(u32, Vec<TyKind>)> = match node {
            u32::MAX => self.sem.equality_tails.drain().collect(),
            _ => self
                .sem
                .equality_tails
                .remove(&node)
                .map(|t| vec![(node, t)])
                .unwrap_or_default(),
        };
        tails.sort_by_key(|t| t.0);
        for kind in tails.into_iter().flat_map(|t| t.1) {
            self.cx.out.types.intern(kind);
        }
        while self.sem.prefix_checks.last().is_some_and(|c| c.lo <= lo) {
            let Some(c) = self.sem.prefix_checks.pop() else {
                return;
            };
            let Some(types) = c
                .vars
                .iter()
                .map(|&v| self.resolve(v))
                .collect::<Option<Vec<TyId>>>()
            else {
                continue;
            };
            if let Some(declared) = c.declared {
                let _ = self.cx.out.types.substitute(declared, &c.regions);
                let _ = self.cx.out.types.subst(
                    declared,
                    Subst {
                        regions: Some(&c.regions),
                        types: &types,
                    },
                );
            }
            let full = self.cx.out.types.subst(
                c.template,
                Subst {
                    regions: Some(&c.regions),
                    types: &types,
                },
            );
            let Some(prefix) = self.resolve(c.prefix) else {
                continue;
            };
            let mut pairs = Vec::new();
            region_pairs(&self.cx.out.types, full, prefix, &mut pairs);
            let body = (self.file, self.root.index());
            for (left, right) in pairs {
                if left != right && left.as_bound().is_none() && right.as_bound().is_none() {
                    self.push_region(RegionRecord::Equal {
                        body,
                        left: left.raw(),
                        right: right.raw(),
                    });
                }
            }
        }
    }

    /// Orders the prefix checks for [`Body::prefix_checks_before`]: the
    /// last to run at the end, ties in path order.
    pub(super) fn order_prefix_checks(&mut self) {
        let checks = &mut self.sem.prefix_checks;
        checks.reverse();
        checks.sort_by_key(|c| std::cmp::Reverse(c.lo));
    }

    /// The semantic view of a use at `node` of inherent constant `def` whose
    /// impl (`Self` type `template`) has lifetimes: fresh `item-argument`
    /// regions for them, the impl's `Self` under them (rustc's
    /// `instantiate_value_path` relates it to the path's user `Self` type),
    /// their outlives predicates, and the use's lifetime arguments. `None`
    /// without lifetimes. A path whose prefix names an aggregate
    /// (`aggregate`) interns the impl's `Self` under them, never its fields.
    fn inherent_const(
        &mut self,
        node: NodeId,
        def: u32,
        template: TyId,
        aggregate: bool,
    ) -> Option<Vec<Region>> {
        let early = self
            .cx
            .out
            .generics_of(def)
            .0
            .iter()
            .filter(|p| p.early)
            .count();
        if early == 0 {
            return None;
        }
        let regions: Vec<Region> = (0..early)
            .map(|_| self.fresh_region(node, "item-argument"))
            .collect();
        if !aggregate {
            self.intern_fields(template);
        }
        if aggregate || !self.cx.out.types.has_params(template) {
            self.cx.out.types.substitute(template, &regions);
        }
        self.region_outlives(node, def, &regions);
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let list = self.cx.out.types.intern_list(&raws);
        self.cx
            .out
            .const_regions
            .insert(node_key(self.file, node.index()), list);
        Some(regions)
    }

    /// A prefix's written lifetimes with the body's universal alias of
    /// each of its function's own: the reference interns the prefix under
    /// them, never under the parameters (`selected-scalar`).
    fn aliased_lifetimes(&mut self, node: NodeId, written: Vec<Region>) -> Vec<Region> {
        if !written
            .iter()
            .any(|r| r.as_bound().is_some_and(|(d, _)| d == 0))
        {
            return written;
        }
        if self.aliases.is_empty() {
            self.ensure_aliases(node);
            if self.lazy_aliases {
                self.alias_equalities();
                self.lazy_aliases = false;
            }
        }
        let aliases = &self.aliases;
        written
            .into_iter()
            .map(|r| match r.as_bound() {
                Some((0, k)) => aliases.get(k as usize).copied().unwrap_or(r),
                _ => r,
            })
            .collect()
    }

    /// The written prefix `prefix` of a qualified path at `node` under the
    /// universal aliases when it names the function's lifetimes (created
    /// here, their equalities recorded first), interned.
    fn aliased_prefix(&mut self, node: NodeId, prefix: TyId) -> TyId {
        if !super::declproof::escapes(&self.cx.out.types, prefix, 1) {
            return prefix;
        }
        if self.aliases.is_empty() {
            self.ensure_aliases(node);
            if self.lazy_aliases {
                self.alias_equalities();
                self.lazy_aliases = false;
            }
        }
        if self.aliases.is_empty() {
            return prefix;
        }
        let aliases = std::mem::take(&mut self.aliases);
        let aliased = self.cx.out.types.substitute(prefix, &aliases);
        self.aliases = aliases;
        aliased
    }
}
