//! Associated type paths: a qualified path `<T as Trait<..>>::Item` or
//! `<T>::Item`, and the shorthand `T::Item` / `Self::Item` of a bounded
//! parameter or a trait's `Self`, chosen through the declared bounds
//! (and the where-clause bound index of the methods around a use).
//! The declarations and normalization they name are [`super::assoc`]'s.

use super::assoc::{AMBIGUOUS, MEMBER_ARGS, NO_SUCH, SHORTHAND};
use super::elab::{Lower, Mode};
use super::infer::T;
use super::traits::TraitRef;
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, TResult, UNSUPPORTED};
use crate::names::{DefKind, NONE};
use crate::syntax::{Kind, NodeId};

const SELF_SHORTHAND: &str = "shorthand Self associated type requires a prepared trait owner";
const DEFAULT_SHORTHAND: &str = "generic defaults require explicit trait qualification";
const CYCLE: &str = "cycle in associated type normalization";
const HIGHER_RANKED_SHORTHAND: &str =
    "associated type requires explicit higher-ranked trait qualification";

const SHORTHAND_CYCLE: &str = "cycle in shorthand associated type inputs";

/// The supertrait lookups of `Self::Item` being resolved, by trait and
/// name, and whether one met itself.
#[derive(Default)]
pub struct AssocLookups {
    active: Vec<(u32, u32)>,
    cyclic: bool,
}

impl Cx<'_> {
    /// A qualified type path `<T as Trait<..>>::Item`, or `<T>::Item`:
    /// the shorthand `T::Item` of a parameter or `Self`.
    pub(super) fn lower_qualified_type(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
    ) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Qualified {
            ty,
            trait_path,
            rest,
        } = ast.node(node).kind
        else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let (name_node, segment) = match ast.node(rest).kind {
            Kind::Name => (rest, rest),
            Kind::Path { segments, .. } if ast.list(segments).len() == 1 => {
                let seg = NodeId::from_index(ast.list(segments)[0]);
                match ast.node(seg).kind {
                    Kind::Name => (seg, seg),
                    // A family's arguments (PA21).
                    Kind::Applied {
                        base, paren: false, ..
                    } if matches!(ast.node(base).kind, Kind::Name) => (base, seg),
                    Kind::Applied { .. } => return Err(self.error(file, seg, MEMBER_ARGS)),
                    _ => return Err(self.error(file, node, UNSUPPORTED)),
                }
            }
            _ => return Err(self.error(file, node, UNSUPPORTED)),
        };
        let saved = self.member_args.replace(segment);
        let lowered = self.lower_qualified_named(lower, node, trait_path.is_some(), ty, name_node);
        self.member_args = saved;
        lowered
    }

    /// [`Cx::lower_qualified_type`] once its member segment is known.
    fn lower_qualified_named(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        has_trait: bool,
        ty: NodeId,
        name_node: NodeId,
    ) -> TResult<T> {
        let file = lower.file;
        if has_trait {
            return self.qualified_named(lower, node, name_node);
        }
        let ast = &self.k.files[file as usize].ast;
        let base = match ast.node(ty).kind {
            Kind::Name | Kind::Path { .. } => self.reference(file, ty, crate::names::Ns::Type),
            _ => None,
        };
        match base {
            Some(base)
                if matches!(
                    self.k.defs[base as usize].kind,
                    DefKind::Generic | DefKind::SelfType
                ) =>
            {
                self.shorthand_named(lower, node, base, name_node)
            }
            // An aggregate's `<S>::A` (PA20's inherent associated types).
            Some(base)
                if matches!(
                    self.k.defs[base as usize].kind,
                    DefKind::Struct | DefKind::Enum
                ) && !self.out.inherent.types.is_empty() =>
            {
                let prefix_ty = self.lower(lower, ty)?;
                let Some(prefix_ty) = prefix_ty.as_canon() else {
                    return Err(self.error(file, node, UNSUPPORTED));
                };
                let text = &self.k.files[file as usize].text[self.span(file, name_node).range()];
                let text = text.strip_prefix("r#").unwrap_or(text);
                let module = self.type_use_module(file, ty);
                match self.inherent_type(
                    file,
                    (node, ty, true),
                    (base, prefix_ty),
                    (text, module),
                )? {
                    Some(t) => Ok(T::canon(t)),
                    None => Err(self.error(file, node, SHORTHAND)),
                }
            }
            _ if self.allows_inherent_types(file, node) => {
                Err(self.error(file, node, super::inherent::TYPE_OWNER))
            }
            _ => Err(self.error(file, node, SHORTHAND)),
        }
    }

    /// The projection `<T as Trait<..>>::Item` of qualified path `node`
    /// whose associated type is named by segment `name_node` (the type,
    /// or the prefix of a value path `<T as Trait>::Item::ZERO`).
    pub(super) fn qualified_named(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        name_node: NodeId,
    ) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Qualified {
            ty,
            trait_path: Some(path),
            rest,
        } = ast.node(node).kind
        else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let Some(trait_def) = self.reference(file, path, crate::names::Ns::Type) else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        if !self.out.traits.of_def.contains_key(&trait_def) {
            return Err(self.error(file, node, UNSUPPORTED));
        }
        let Some(def) = self.assoc_named(trait_def, file, name_node) else {
            let _ = self.lower(lower, ty)?;
            return Err(self.error(file, rest, NO_SUCH));
        };
        // The semantic view's body annotation lowers the trait path over
        // the trait's `Self` first, its regions then numbered again
        // (`result-contracts/member-explicit-outlives`: `<Self as
        // A<'1>>::Out`, then `S<'1>` at `S<'_>` and `A<'2>`).
        if self.semantics && lower.mode == Mode::Body && lower.as_written.is_none() {
            self.self_trait_probe(lower, path, trait_def, def);
        }
        let subject = self.lower(lower, ty)?;
        let written = self.path_args(file, path);
        let regions = self.trait_lifetime_args(lower, path, trait_def)?;
        let before = lower.nominal.as_ref().map_or(0, Vec::len);
        let targs = self.type_args_with(
            lower,
            path,
            &written,
            trait_def,
            super::generics::Omitted::Default,
            &[subject],
        )?;
        // A default argument's projections are the qualified type's
        // (`self-defaults/qualified-missing`).
        if let Some(uses) = &mut lower.nominal {
            for u in uses
                .iter_mut()
                .skip(before)
                .filter(|u| u.projection == path.index())
            {
                u.projection = node.index();
            }
        }
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let args = self.out.types.intern_list(&raws);
        self.projection_type(lower, node, def, trait_def, args, targs)
    }

    /// [`Cx::qualified_named`]'s first lowering of trait `path` over the
    /// trait's `Self`: the projection of associated type `def` under the
    /// trait's written or fresh lifetimes is interned, then the lowering
    /// is undone (its region numbering too). A trait with type
    /// parameters is not lowered twice.
    fn self_trait_probe(&mut self, lower: &mut Lower<'_>, path: NodeId, trait_def: u32, def: u32) {
        let Some(&decl) = self.out.traits.of_def.get(&trait_def) else {
            return;
        };
        let (lifetimes, self_term) = {
            let d = &self.out.traits.decls[decl as usize];
            (d.lifetimes, d.self_term)
        };
        // The annotation pass probed the body's annotations.
        if lifetimes == 0 || self.params_of(trait_def).len() > 1 || self.annotation_regions.active {
            return;
        }
        // Only the members with a result contract, each trait once per
        // body (PA20 loop 94 probes: `type Out: 'a` is probed, `type Out`
        // and `type Out: Copy` are not; `type O2: 'a` is probed for a
        // written `Out`).
        let members = match self.annotation_regions.probed.contains_key(&trait_def) {
            true => Vec::new(),
            false => self.contracted_members(trait_def),
        };
        let _ = def;
        let (nodes, fresh, next) = (lower.nodes.len(), lower.fresh.len(), self.next_region);
        if !members.is_empty()
            && let Ok(regions) = self.trait_lifetime_args(lower, path, trait_def)
        {
            self.annotation_regions.probed.insert(trait_def, ());
            let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
            let args = self.out.types.intern_list(&raws);
            let targs = self.out.types.intern_list(&[self_term]);
            for member in members {
                self.out.types.intern(TyKind::Projection {
                    def: member,
                    owner: trait_def,
                    args,
                    targs,
                });
            }
        }
        lower.nodes.truncate(nodes);
        lower.fresh.truncate(fresh);
        self.next_region = next;
        if let Some(recording) = &mut self.annotation_regions.recording {
            recording.forget_since(next);
        }
        self.drain_deferred_views(trait_def);
    }

    /// Trait `trait_def`'s associated type named by `name_node`'s text.
    pub(super) fn assoc_named(&self, trait_def: u32, file: u32, name_node: NodeId) -> Option<u32> {
        let text = &self.k.files[file as usize].text[self.span(file, name_node).range()];
        let id = self.k.names.find(text.strip_prefix("r#").unwrap_or(text))?;
        self.out.traits.assoc_named.get(&(trait_def, id.0)).copied()
    }

    /// A type-relative path `Base::Item` whose base is `base`: a trait's
    /// `Self` names the trait's associated type (its identity
    /// projection); a trait impl's `Self` names the impl's definition.
    pub(super) fn lower_shorthand(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        base: u32,
    ) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let Kind::Path { segments, .. } = ast.node(node).kind else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let segments = ast.list(segments);
        if segments.len() != 2 {
            return Err(self.error(file, node, UNSUPPORTED));
        }
        let segment = NodeId::from_index(segments[1]);
        let last = match ast.node(segment).kind {
            Kind::Name => segment,
            // A family's arguments (PA21).
            Kind::Applied {
                base: name,
                paren: false,
                ..
            } if matches!(ast.node(name).kind, Kind::Name) => name,
            Kind::Applied { .. } => return Err(self.error(file, segment, MEMBER_ARGS)),
            _ => return Err(self.error(file, node, UNSUPPORTED)),
        };
        // The types view types the shorthand's `Self` or parameter
        // segment as its base (PA41 probe `/tmp/pa41/recv/sp.rs`).
        if self.types_view
            && let Some(term) = self
                .out
                .param_terms
                .get(&base)
                .copied()
                .or_else(|| self.drop_self_type(lower.item_depth(), base))
        {
            lower.nodes.push((segments[0], T::canon(term)));
        }
        let saved = self.member_args.replace(segment);
        let lowered = self.shorthand_named(lower, node, base, last);
        self.member_args = saved;
        lowered
    }

    /// The shorthand projection `Base::Item` of path `node` whose base is
    /// `base` and whose associated type is named by segment `last` (the
    /// type `T::Item`, or the prefix of a value path `T::Item::ZERO`).
    pub(super) fn shorthand_named(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        base: u32,
        last: NodeId,
    ) -> TResult<T> {
        let file = lower.file;
        if self.k.defs[base as usize].kind == DefKind::Generic {
            return self.param_shorthand(lower, base, node, last);
        }
        if self.k.defs[base as usize].kind != DefKind::SelfType {
            return Err(self.error(file, node, SHORTHAND));
        }
        if lower.default {
            return Err(self.error(file, node, DEFAULT_SHORTHAND));
        }
        // A trait's `Self::Item`: the identity projection, its lifetimes
        // the member binder's first indices.
        if let Some(t) = self.out.traits.of_self.get(&base).map(|&t| t as usize) {
            let trait_def = self.out.traits.decls[t].def;
            if self.assoc_ambiguous(trait_def, file, last) {
                return Err(self.error(file, node, AMBIGUOUS));
            }
            // A method's `where Self: B` bounds name `B`'s too
            // (`trait-method-extra`), ambiguous beside the trait's own.
            let extra = self.method_self_bounds_at(base, file, node);
            let own = self
                .assoc_named(trait_def, file, last)
                .or_else(|| self.inherited_assoc(trait_def, file, last));
            let named = |cx: &Self, b: &(u32, u32, u32)| {
                cx.assoc_named(b.0, file, last)
                    .or_else(|| cx.inherited_assoc(b.0, file, last))
            };
            match own {
                Some(own)
                    if extra
                        .iter()
                        .any(|b| named(self, b).is_some_and(|d| d != own)) =>
                {
                    return Err(self.error(file, node, AMBIGUOUS));
                }
                None if extra.iter().any(|b| named(self, b).is_some()) => {
                    let term = self.out.traits.decls[t].self_term;
                    return self.bounds_shorthand(lower, node, last, term, extra);
                }
                _ => {}
            }
            let Some(def) = self.assoc_named(trait_def, file, last) else {
                // A supertrait's: its application over this trait's `Self`.
                let lifetimes = self.out.traits.decls[t].lifetimes;
                let terms: Vec<u32> = self.params_of(trait_def).iter().map(|p| p.term).collect();
                let regions: Vec<u32> = (0..lifetimes).map(|i| Region::bound(0, i).raw()).collect();
                let tref = TraitRef {
                    def: trait_def,
                    args: self.out.types.intern_list(&regions),
                    targs: self.out.types.intern_list(&terms),
                };
                let (def, app) = self.inherited_target(file, (node, last), tref)?;
                let (args, targs) = self.shifted_application(lower, app.args, app.targs);
                return self.projection_type(lower, node, def, app.def, args, targs);
            };
            let identity = self.out.def_ty[def as usize];
            let identity = match identity {
                NONE => {
                    self.trait_assoc_decl(def)?;
                    self.out.def_ty[def as usize]
                }
                ty => ty,
            };
            let TyKind::Projection { args, targs, .. } = self.out.types.kind(identity) else {
                unreachable!("a declaration's type is its projection");
            };
            let (args, targs) = self.shifted_application(lower, args, targs);
            let projection = self.projection_type(lower, node, def, trait_def, args, targs)?;
            // A bound that reaches the trait itself may apply it to other
            // arguments (`contracts/member-requirements/lowir/
            // ambiguous-parent`: `Source<u8>` beside `Source<I>`).
            let applied =
                self.params_of(trait_def).len() > 1 || self.out.traits.decls[t].lifetimes > 0;
            if applied && extra.iter().any(|b| named(self, b).is_some()) {
                let term = self.out.traits.decls[t].self_term;
                let nodes = lower.nodes.len();
                let given = self.bounds_shorthand(lower, node, last, term, extra)?;
                lower.nodes.truncate(nodes);
                if given != projection {
                    return Err(self.error(file, node, AMBIGUOUS));
                }
            }
            return Ok(projection);
        }
        // A trait impl's `Self::Item`: its own definition, unless its
        // trait's supertraits name another (`impl-supertrait`).
        if let Some(&at) = self.out.traits.impl_of.get(&base) {
            let trait_def = self.out.traits.impls[at as usize].tref.def;
            // The impl's own header names it (`impl Tr<Self::Out> for
            // u8`): rustc's cycle through `impl_trait_header`.
            if trait_def == NONE {
                return Err(self.error(file, node, super::readiness::HEADER_CYCLE));
            }
            if let Some(t) = self.inherent_self_type(file, node, base, last)? {
                return Ok(t);
            }
            if self.assoc_ambiguous(trait_def, file, last) {
                return Err(self.error(file, node, AMBIGUOUS));
            }
            let defined = self.out.traits.impls[at as usize].assoc_defined.clone();
            let text = &self.k.files[file as usize].text[self.span(file, last).range()];
            let name = self.k.names.find(text);
            let Some(&own) = defined
                .iter()
                .find(|&&d| Some(self.k.defs[d as usize].name) == name)
            else {
                // A supertrait's: its application over the impl's header.
                let tref = self.out.traits.impls[at as usize].tref;
                let Some((def, app)) = self.constraint_target(file, last, tref) else {
                    return Err(self.error(file, node, NO_SUCH));
                };
                let (args, targs) = self.shifted_application(lower, app.args, app.targs);
                return self.projection_type(lower, node, def, app.def, args, targs);
            };
            // A definition reaching itself (`type Out = Self::Out`) is
            // its projection, as `<Self as Tr>::Out` lowers: normalizing
            // it overflows (`check_assoc_overflow`).
            // The semantic view lowers it as the reference does, to the
            // projection its normal form then selects (PA20
            // `shorthand/impl-method`).
            // So does the plain types view a signature's, whose normal form
            // it interns first ([`super::elab::Firsts`], PA43).
            // A family definition takes its arguments through its
            // projection too (PA21).
            let family = Self::is_family_item(&self.item_of(own).2);
            if (self.semantics
                || (self.types_view && lower.firsts.is_some())
                || family
                || self.ready.definitions_open.contains_key(&own)
                || self.own_projections
                || self.method_assumes_impl(base, file, node, at))
                && let Some(def) = self.assoc_named(trait_def, file, last)
            {
                let tref = self.out.traits.impls[at as usize].tref;
                let (args, targs) = self.shifted_application(lower, tref.args, tref.targs);
                let projection = self.projection_type(lower, node, def, trait_def, args, targs)?;
                if family || lower.probe.is_none() {
                    return Ok(projection);
                }
                return Ok(self.signature_definition(own).unwrap_or(projection));
            }
            let ty = self.impl_assoc_def(own)?;
            let depth = lower.item_depth();
            let ty = match depth > 0 && self.out.types.has_regions(ty) {
                true => self.out.types.shift(ty, depth),
                false => ty,
            };
            // In a body the projections it is defined as are the body's to
            // normalize (`type Output = <u8 as P>::Out`).
            let settled = self.body_alias_projection(lower, file, node, (ty, true), None);
            return Ok(settled.unwrap_or(T::canon(ty)));
        }
        // An inherent impl's (PA20's inherent associated types).
        if let Some(t) = self.inherent_self_type(file, node, base, last)? {
            return Ok(t);
        }
        Err(self.error(file, node, SELF_SHORTHAND))
    }

    /// The definition `own` that an implementation member's signature
    /// takes for `Self::Item` in the semantic view: one that is or holds
    /// a projection, no function pointer, and names no lifetime (`type
    /// II = <U::A as In>::II`; `listing-rows/written.txt`). Any other's
    /// normal form is listed beside the written one.
    fn signature_definition(&mut self, own: u32) -> Option<T> {
        if !self.semantics || self.own_projections || self.ready.definitions_open.contains_key(&own)
        {
            return None;
        }
        let ty = self.impl_assoc_def(own).ok()?;
        let types = &self.out.types;
        let pointer = matches!(types.kind(ty), TyKind::Function { .. });
        (types.has_projections(ty) && !types.has_regions(ty) && !pointer).then_some(T::canon(ty))
    }

    /// The associated type trait `tref`'s `Self::Item` (`last`, of path
    /// `node`) names in a supertrait and the application declaring it. Its
    /// arguments naming it in turn (`trait S: R<Self::O>` for `R`'s `O`) is
    /// a cycle (rustc's E0391).
    fn inherited_target(
        &mut self,
        file: u32,
        (node, last): (NodeId, NodeId),
        tref: TraitRef,
    ) -> TResult<(u32, TraitRef)> {
        let text = &self.k.files[file as usize].text[self.span(file, last).range()];
        let name = self.k.names.find(text.strip_prefix("r#").unwrap_or(text));
        let Some(name) = name else {
            return Err(self.error(file, node, NO_SUCH));
        };
        let key = (tref.def, name.0);
        if self.assoc_lookups.active.contains(&key) {
            self.assoc_lookups.cyclic = true;
            return Err(self.error(file, node, SHORTHAND_CYCLE));
        }
        self.assoc_lookups.active.push(key);
        let outer = std::mem::replace(&mut self.assoc_lookups.cyclic, false);
        let found = self.constraint_target(file, last, tref);
        self.assoc_lookups.active.pop();
        match std::mem::replace(&mut self.assoc_lookups.cyclic, outer) {
            true if found.is_none() => Err(self.error(file, node, SHORTHAND_CYCLE)),
            _ => found.ok_or_else(|| self.error(file, node, NO_SUCH)),
        }
    }

    /// A trait or impl application over the item binder's regions
    /// (`Self::Item`'s) as written where `lower` is: inside a function
    /// pointer its bound regions shift under the pointer's binder, as a
    /// written `<Self as A<'a>>::Item` lowers (`nested-callable`).
    fn shifted_application(
        &mut self,
        lower: &Lower<'_>,
        args: List,
        targs: List,
    ) -> (List, Vec<T>) {
        let depth = lower.item_depth();
        let types = &mut self.out.types;
        if depth == 0 {
            return (
                args,
                types.list(targs).iter().map(|&t| T::canon(t)).collect(),
            );
        }
        let regions: Vec<u32> = types
            .list(args)
            .iter()
            .map(|&r| match Region::from_raw(r).as_bound() {
                Some((d, index)) => Region::bound(d + depth, index).raw(),
                None => r,
            })
            .collect();
        let items: Vec<TyId> = types.list(targs).to_vec();
        let targs = items
            .into_iter()
            .map(|t| {
                T::canon(if types.has_regions(t) {
                    types.shift(t, depth)
                } else {
                    t
                })
            })
            .collect();
        (types.intern_list(&regions), targs)
    }

    /// A parameter's `T::Item` (path `node`, name segment `last`): the
    /// projection through the one written bound of `T` whose trait
    /// declares `Item`, its trait arguments lowered from that bound. Its
    /// missing and ambiguous names are reported at the path.
    fn param_shorthand(
        &mut self,
        lower: &mut Lower<'_>,
        param: u32,
        node: NodeId,
        last: NodeId,
    ) -> TResult<T> {
        let file = lower.file;
        if lower.default {
            return Err(self.error(file, node, DEFAULT_SHORTHAND));
        }
        let Some(&term) = self.out.param_terms.get(&param) else {
            return Err(self.error(file, last, UNSUPPORTED));
        };
        if self.param_bounds.is_none() {
            self.index_param_bounds();
        }
        let mut bounds = self
            .param_bounds
            .as_ref()
            .and_then(|m| m.get(&param))
            .cloned()
            .unwrap_or_default();
        bounds.extend(self.method_self_bounds_at(param, file, node));
        // A callable bound's (PA24 `callable-output`): its written output.
        let is_call = |b: &(u32, u32, u32)| self.k.callable_kind(b.0).is_some();
        let callables: Vec<(u32, u32, u32)> = bounds.iter().copied().filter(is_call).collect();
        if !callables.is_empty()
            && &self.k.files[file as usize].text[self.span(file, last).range()] == "Output"
        {
            let named = |cx: &Self, def: u32| {
                cx.assoc_named(def, file, last).is_some()
                    || cx.inherited_assoc(def, file, last).is_some()
            };
            if bounds.iter().any(|b| named(self, b.0)) {
                return Err(self.error(file, node, AMBIGUOUS));
            }
            return self.callable_shorthand(lower, node, &callables);
        }
        self.bounds_shorthand(lower, node, last, term, bounds)
    }

    /// The output `F::Output` (path `node`) names through parameter `F`'s
    /// written callable bounds `(trait, file, bound)`: that of their one
    /// signature. An application under a binder leaves its input
    /// lifetimes unsaid (rustc's E0212), unless a body's use names an
    /// output without them.
    fn callable_shorthand(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        bounds: &[(u32, u32, u32)],
    ) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[file as usize].ast;
        let mark = lower.elision_mark();
        let (nodes, probe) = (lower.nodes.len(), lower.probe.take());
        let mut found: Option<TyId> = None;
        let mut failed = None;
        for &(_, bfile, bound) in bounds {
            if bfile != file {
                failed = Some(UNSUPPORTED);
                break;
            }
            let bound = NodeId::from_index(bound);
            let late = self
                .binder_bounds
                .get(&crate::names::node_key(file, bound.index()));
            let clause = match late.map(|&w| ast.node(NodeId::from_index(w)).kind) {
                Some(Kind::Where { binders, .. }) => self.binder_lifetimes(file, binders),
                _ => Vec::new(),
            };
            let sig = self.written_callable(lower, bound, clause)?;
            let Some(sig) = sig.as_canon() else {
                failed = Some(UNSUPPORTED);
                break;
            };
            if found.replace(sig).is_some_and(|first| first != sig) {
                failed = Some(AMBIGUOUS);
                break;
            }
        }
        lower.nodes.truncate(nodes);
        lower.probe = probe;
        lower.elision_restore(mark);
        let sig = match (found, failed) {
            (Some(sig), None) => sig,
            (_, reason) => return Err(self.error(file, node, reason.unwrap_or(UNSUPPORTED))),
        };
        let TyKind::Function {
            binders, result, ..
        } = self.out.types.kind(sig)
        else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let types = &self.out.types;
        let closed =
            lower.mode == Mode::Body && !super::sizecheck::names_bound(types, result, 0, 0);
        if binders > 0 && !closed {
            return Err(self.error(file, node, HIGHER_RANKED_SHORTHAND));
        }
        Ok(T::canon(super::declproof::shift_out_whole(
            &mut self.out.types,
            result,
        )))
    }

    /// The shorthand projection `X::Item` (path `node`, name segment
    /// `last`) of the type of term `term` through the one of its written
    /// bounds `(trait, file, bound)` whose trait declares `Item`.
    fn bounds_shorthand(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        last: NodeId,
        term: TyId,
        bounds: Vec<(u32, u32, u32)>,
    ) -> TResult<T> {
        let file = lower.file;
        let mut found: Option<(u32, u32, u32, u32)> = None;
        let mut again: Vec<(u32, u32, u32)> = Vec::new();
        // A body's one quantified candidate (PA21 `higher-ranked-source/
        // shorthand-local`).
        let mut quantified_one: Option<(u32, u32, u32, u32)> = None;
        let mut quantified_many = false;
        let at = self.span(file, node);
        for (trait_def, bfile, bound) in bounds {
            let Some(def) = self
                .assoc_named(trait_def, file, last)
                .or_else(|| self.inherited_assoc(trait_def, file, last))
            else {
                continue;
            };
            // A quantified bound's shorthand names no one application: a
            // signature must qualify it (rustc's E0212).
            // (A trait without arguments has no application a binder
            // varies: `T: for<'a> A`, `for<'b> F<Out<'b> = &'b u8>`.)
            let applied = self
                .out
                .traits
                .of_def
                .get(&trait_def)
                .is_some_and(|&i| self.out.traits.decls[i as usize].lifetimes > 0)
                || self.params_of(trait_def).len() > 1;
            let quantified = applied
                && (self
                    .binder_bounds
                    .contains_key(&crate::names::node_key(bfile, bound))
                    || matches!(
                        self.k.files[bfile as usize]
                            .ast
                            .node(NodeId::from_index(bound))
                            .kind,
                        Kind::Bound {
                            has_binder: true,
                            ..
                        }
                    ));
            if quantified {
                if lower.mode == super::elab::Mode::Body {
                    quantified_many |= quantified_one
                        .replace((def, trait_def, bfile, bound))
                        .is_some();
                    continue;
                }
                return Err(self.error(file, node, HIGHER_RANKED_SHORTHAND));
            }
            // Written inside a bound that declares its name, the
            // shorthand needs that bound to resolve (rustc's E0391).
            if bfile == file && self.lowered_with_bound(file, NodeId::from_index(bound), at) {
                return Err(self.error(file, node, CYCLE));
            }
            match found {
                Some((d, t, ..)) if t != trait_def && d != def => {
                    return Err(self.error(file, node, AMBIGUOUS));
                }
                Some(_) => again.push((trait_def, bfile, bound)),
                None => found = Some((def, trait_def, bfile, bound)),
            }
        }
        let Some((def, trait_def, bfile, bound)) = found else {
            return match quantified_one {
                Some(q) if !quantified_many => {
                    self.quantified_shorthand(lower, node, last, term, q)
                }
                _ => Err(self.error(file, node, NO_SUCH)),
            };
        };
        // A supertrait's: its application over the bound's. Bounds of
        // several traits that reach the name are one candidate only when
        // they give its trait one application (`T: A<u8> + B` with
        // `trait B: A<u16>` is rustc's E0221).
        if self.assoc_of_trait(def) != trait_def || again.iter().any(|a| a.0 != trait_def) {
            let first = (trait_def, bfile, bound);
            let (def, app) = self.shorthand_target(lower, node, last, term, first)?;
            for other in again {
                if self.shorthand_target(lower, node, last, term, other)? != (def, app) {
                    return Err(self.error(file, node, AMBIGUOUS));
                }
            }
            let targs: Vec<T> = self
                .out
                .types
                .list(app.targs)
                .iter()
                .map(|&t| T::canon(t))
                .collect();
            return self.projection_type(lower, node, def, app.def, app.args, targs);
        }
        // The same trait bound twice is one candidate only with the same
        // arguments (`T: Tr<u8> + Tr<u16>` is rustc's E0221).
        if !again.is_empty() {
            let (nodes, fresh) = (lower.nodes.len(), lower.fresh.len());
            let nominal = lower.nominal.as_ref().map(Vec::len);
            let first = self.shorthand_bound(lower, last, trait_def, bfile, bound, term)?;
            for (_, bfile, bound) in again {
                if self.shorthand_bound(lower, last, trait_def, bfile, bound, term)? != first {
                    return Err(self.error(file, node, AMBIGUOUS));
                }
            }
            lower.nodes.truncate(nodes);
            lower.fresh.truncate(fresh);
            if let (Some(uses), Some(len)) = (lower.nominal.as_mut(), nominal) {
                uses.truncate(len);
            }
        }
        let (regions, targs) = self.shorthand_bound(lower, last, trait_def, bfile, bound, term)?;
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let args = self.out.types.intern_list(&raws);
        self.projection_type(lower, node, def, trait_def, args, targs)
    }

    /// The associated type the shorthand at `node` (name segment `last`)
    /// names through bound `(trait, file, bound)` of `term`, and the
    /// application that declares it: the bound's own or, over it, the
    /// first of its supertraits' that declares the name.
    fn shorthand_target(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        last: NodeId,
        term: TyId,
        (trait_def, bfile, bound): (u32, u32, u32),
    ) -> TResult<(u32, TraitRef)> {
        let file = lower.file;
        let (regions, targs) = self.shorthand_bound(lower, last, trait_def, bfile, bound, term)?;
        let Some(items) = targs
            .iter()
            .map(|t| t.as_canon())
            .collect::<Option<Vec<TyId>>>()
        else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let tref = TraitRef {
            def: trait_def,
            args: self.out.types.intern_list(&raws),
            targs: self.out.types.intern_list(&items),
        };
        match self.constraint_target(file, last, tref) {
            Some(target) => Ok(target),
            None => Err(self.error(file, node, NO_SUCH)),
        }
    }

    /// Whether span `at` lies in trait bound `bound` outside its
    /// associated type bounds `Item: B`: lowered with the bound's trait
    /// application (its arguments and equalities).
    fn lowered_with_bound(&self, file: u32, bound: NodeId, at: crate::lexer::Span) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let inside = |n: NodeId| {
            let span = ast.node(n).span;
            span.lo <= at.lo && at.hi <= span.hi
        };
        if !inside(bound) {
            return false;
        }
        let Kind::Bound { value, .. } = ast.node(bound).kind else {
            return true;
        };
        let Kind::Path { segments, .. } = ast.node(value).kind else {
            return true;
        };
        for &seg in ast.list(segments) {
            let Kind::Applied { args, .. } = ast.node(NodeId::from_index(seg)).kind else {
                continue;
            };
            for &arg in ast.list(args) {
                let arg = NodeId::from_index(arg);
                if matches!(ast.node(arg).kind, Kind::Constraint { eq: None, .. }) && inside(arg) {
                    return false;
                }
            }
        }
        true
    }

    /// The lifetime and type arguments `(regions, targs)` of trait bound
    /// `bound` (in `bfile`) on a parameter of term `term`, for a shorthand
    /// projection written at `last`.
    pub(super) fn shorthand_bound(
        &mut self,
        lower: &mut Lower<'_>,
        last: NodeId,
        trait_def: u32,
        bfile: u32,
        bound: u32,
        term: TyId,
    ) -> TResult<(Vec<Region>, Vec<T>)> {
        let file = lower.file;
        let ast = &self.k.files[bfile as usize].ast;
        let Kind::Bound { value: path, .. } = ast.node(NodeId::from_index(bound)).kind else {
            return Err(self.error(file, last, UNSUPPORTED));
        };
        if bfile != file {
            return Err(self.error(file, last, UNSUPPORTED));
        }
        let written = self.path_args(file, path);
        // The bound's lifetimes are not written in the shorthand's type,
        // nor are its types signature nodes.
        let mark = lower.elision_mark();
        let probe = lower.probe.take();
        let lowered = self
            .trait_lifetime_args(lower, path, trait_def)
            .and_then(|regions| {
                // `F: FnOnce(u8) -> T`: its written inputs' tuple.
                if let Some(segment) = self.callable_sugar(file, path, trait_def) {
                    let inputs = self.shorthand_inputs(lower, last, segment)?;
                    return Ok((regions, vec![T::canon(term), inputs]));
                }
                let targs = self.type_args_with(
                    lower,
                    path,
                    &written,
                    trait_def,
                    super::generics::Omitted::Default,
                    &[T::canon(term)],
                )?;
                Ok((regions, targs))
            });
        lower.probe = probe;
        lower.elision_restore(mark);
        lowered
    }

    /// The input tuple of a callable bound's parenthesized segment, for a
    /// shorthand projection written at `last`: an elided lifetime among
    /// them is the bound's own binder's (rustc's E0212).
    fn shorthand_inputs(
        &mut self,
        lower: &mut Lower<'_>,
        last: NodeId,
        segment: NodeId,
    ) -> TResult<T> {
        let state = self.sugar_state(lower);
        let saved = lower.sugar.replace(state);
        let inputs = self.sugar_inputs(lower, segment);
        let elided = lower.sugar.map_or(0, |s| s.count);
        lower.sugar = saved;
        let inputs = inputs?;
        if elided > 0 {
            return Err(self.error(lower.file, last, HIGHER_RANKED_SHORTHAND));
        }
        Ok(inputs)
    }

    /// The trait of written bound `bound` whose associated types a
    /// shorthand may name: a user's, or the library's `Fn` family.
    fn shorthand_trait(&self, file: u32, bound: NodeId) -> Option<u32> {
        self.user_trait_of(file, bound).or_else(|| {
            let kind = self.callable_trait_of(file, bound)?;
            Some(self.k.library.fn_traits + 3 * u32::from(kind))
        })
    }

    /// Indexes every type parameter's written user-trait bounds: its
    /// declaration's and its owner's where-clauses' (subject the bare
    /// parameter). A member's clauses on `Self` or on a parameter of its
    /// impl or trait are indexed apart, under the member's span
    /// ([`Cx::method_self_bounds_at`]).
    pub(super) fn index_param_bounds(&mut self) {
        let mut index: super::FxMap<u32, Vec<(u32, u32, u32)>> = Default::default();
        let mut methods: super::FxMap<u32, Vec<super::MethodBound>> = Default::default();
        let mut typed: Vec<super::MethodBound> = Vec::new();
        let mut seen: super::FxMap<u64, ()> = Default::default();
        for d in &self.k.defs {
            if d.file == NONE || d.node == NONE {
                continue;
            }
            let file = d.file;
            let source = &self.k.files[file as usize];
            let ast = &source.ast;
            let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
                continue;
            };
            if seen
                .insert(crate::names::node_key(file, d.node), ())
                .is_some()
            {
                continue;
            }
            let item = *ast.item(id);
            for &raw in ast.list(item.generics) {
                let Some(node) =
                    crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
                else {
                    continue;
                };
                let Kind::Generic(g) = ast.node(node).kind else {
                    continue;
                };
                let Some(&pdef) = self.def_at.get(&crate::names::node_key(file, node.index()))
                else {
                    continue;
                };
                for &bound in ast.list(ast.generic(g).bounds) {
                    if let Some(t) = self.shorthand_trait(file, NodeId::from_index(bound)) {
                        index.entry(pdef).or_default().push((t, file, bound));
                    }
                }
            }
            for &raw in ast.list(item.where_clause) {
                let Kind::Where {
                    has_binder,
                    subject,
                    bounds,
                    ..
                } = ast.node(NodeId::from_index(raw)).kind
                else {
                    continue;
                };
                let pdef = self.reference(file, subject, crate::names::Ns::Type);
                // A member's clause on another type, which may be its
                // implementation's ([`Cx::method_assumes_impl`]).
                if d.kind == DefKind::Function
                    && !has_binder
                    && pdef.is_none_or(|p| {
                        let kind = self.k.defs[p as usize].kind;
                        !matches!(kind, DefKind::Generic | DefKind::SelfType)
                    })
                {
                    let span = ast.node(NodeId::from_index(d.node)).span;
                    for &bound in ast.list(bounds) {
                        if let Some(t) = self.user_trait_of(file, NodeId::from_index(bound)) {
                            typed.push((file, span.lo, span.hi, t, subject.index()));
                        }
                    }
                }
                let Some(pdef) = pdef else {
                    continue;
                };
                if has_binder {
                    for &bound in ast.list(bounds) {
                        self.binder_bounds
                            .insert(crate::names::node_key(file, bound), raw);
                    }
                }
                let within = ast.node(NodeId::from_index(d.node)).span;
                let subject_def = &self.k.defs[pdef as usize];
                let method = match subject_def.kind {
                    // A clause on a parameter another item declares (a
                    // member's on its impl's or trait's) holds in the
                    // item that writes it alone.
                    DefKind::Generic
                        if subject_def.file == file
                            && subject_def.node != NONE
                            && !{
                                let at = ast.node(NodeId::from_index(subject_def.node)).span;
                                within.lo <= at.lo && at.hi <= within.hi
                            } =>
                    {
                        Some(within)
                    }
                    DefKind::Generic => None,
                    DefKind::SelfType if d.kind == DefKind::Function => Some(within),
                    _ => continue,
                };
                for &bound in ast.list(bounds) {
                    let Some(t) = self.shorthand_trait(file, NodeId::from_index(bound)) else {
                        continue;
                    };
                    match method {
                        None => index.entry(pdef).or_default().push((t, file, bound)),
                        Some(span) => methods
                            .entry(pdef)
                            .or_default()
                            .push((span.lo, span.hi, t, file, bound)),
                    }
                }
            }
        }
        for bounds in methods.values_mut() {
            bounds.sort_by_key(|b| b.0);
        }
        typed.sort_unstable();
        self.method_type_bounds = typed;
        self.param_bounds = Some(index);
        self.method_self_bounds = methods;
    }

    /// The where-clause bounds `Self: Tr` `(trait, file, bound)` of the
    /// method enclosing `node` whose `Self` is `self_def`, or its bounds
    /// `T: Tr` on its owner's parameter `self_def`.
    fn method_self_bounds_at(
        &mut self,
        self_def: u32,
        file: u32,
        node: NodeId,
    ) -> Vec<(u32, u32, u32)> {
        if self.param_bounds.is_none() {
            self.index_param_bounds();
        }
        let Some(bounds) = self.method_self_bounds.get(&self_def) else {
            return Vec::new();
        };
        let lo = self.span(file, node).lo;
        let end = bounds.partition_point(|b| b.0 <= lo);
        let mut out: Vec<(u32, u32, u32)> = bounds[..end]
            .iter()
            .rev()
            .take_while(|b| b.1 > lo)
            .filter(|b| b.3 == file)
            .map(|b| (b.2, b.3, b.4))
            .collect();
        out.reverse();
        out
    }

    /// Whether the method around `node` of impl `at` (its `Self` is
    /// `self_def`) has a where-clause `Self: B`, or one on the type `Self`
    /// is, whose trait or one of its
    /// supertraits is the impl's trait, over a type with parameters: in
    /// its body rustc's where-clause candidate shadows the impl, so
    /// `Self::Item` is the rigid projection `<Self as Tr>::Item` (core's
    /// `iterator!` `rposition` under `Self: Sized + ExactSizeIterator +
    /// DoubleEndedIterator`, its bound `P: FnMut(Self::Item) -> bool`).
    /// A global type's where-clause does not shadow (rustc discards it).
    fn method_assumes_impl(&mut self, self_def: u32, file: u32, node: NodeId, at: u32) -> bool {
        let tref = self.out.traits.impls[at as usize].tref;
        let bounds = self.method_self_bounds_at(self_def, file, node);
        let lo = self.span(file, node).lo;
        let typed = &self.method_type_bounds;
        let end = typed.partition_point(|b| (b.0, b.1) <= (file, lo));
        let typed: Vec<(u32, u32)> = (typed[..end].iter().rev())
            .take_while(|b| b.0 == file && b.2 > lo)
            .map(|b| (b.3, b.4))
            .collect();
        if bounds.is_empty() && typed.is_empty()
            || !self
                .out
                .types
                .list(tref.targs)
                .iter()
                .any(|&t| self.out.types.has_params(t))
        {
            return false;
        }
        if self.reaches_trait(bounds.iter().map(|b| b.0).collect(), tref.def) {
            return true;
        }
        // (The subject's own `Self::Item` is the definition.)
        if self.own_subject || typed.is_empty() {
            return false;
        }
        self.own_subject = true;
        let own = self.out.types.list(tref.targs)[0];
        let same = typed.into_iter().any(|(bound, subject)| {
            self.reaches_trait(vec![bound], tref.def)
                && self.clause_subject(file, NodeId::from_index(subject)) == Some(own)
        });
        self.own_subject = false;
        same
    }

    /// Whether one of traits `work` is `def` or has it as a supertrait.
    fn reaches_trait(&mut self, mut work: Vec<u32>, def: u32) -> bool {
        let mut seen: super::FxMap<u32, ()> = Default::default();
        while let Some(at) = work.pop() {
            if at == def {
                return true;
            }
            if seen.insert(at, ()).is_none() {
                work.extend(self.written_super_defs(at));
            }
        }
        false
    }

    /// The type where-clause subject `node` is, if it names no lifetime.
    fn clause_subject(&mut self, file: u32, node: NodeId) -> Option<TyId> {
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        let ty = self.lower(&mut lower, node).ok()?.as_canon()?;
        (!self.out.types.has_regions(ty)).then_some(ty)
    }
}
