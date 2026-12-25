//! Value paths in bodies: the definition a path names (a local, an item,
//! a `Self` constructor, a variant through an alias, an inherent or trait
//! member) and its type under the path's arguments, with the uses' goals;
//! the inherent member a type-relative prefix selects; and the body
//! lowering of the types and arguments paths write.

use super::body::{Body, PFact, SELF_ARGS};
use super::elab::{Lower, Mode};
use super::infer::{T, View};
use super::ty::{self, Region, TyId, TyKind};
use super::{Cx, RegionRecord, TResult, TypeError, UNSUPPORTED};
use crate::names::{DefKind, NONE, Ns};
use crate::syntax::{Kind, NodeId};

const SELF_TRAIT: &str = "trait Self has no concrete constructor";
const SELF_CAPTURE: &str = "Self constructor cannot capture outer implementation parameters";
const SELF_STRUCT: &str = "Self value requires a tuple or unit struct";
const SELF_CTOR: &str = "Self value requires a tuple or unit constructor";
const SELF_PRIVATE: &str = "Self constructor is private";
const NO_ASSOCIATED: &str = "no associated item of this name";
const CONST_THREAD_LOCAL: &str = "thread-local static cannot be used in a constant context";

/// How an inherent impl's bounds fail under a candidate's arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    Holds,
    /// A failure the use of the member reports: only a built-in
    /// where-clause on a projected subject, or a quantified or callable
    /// one's lifetimes.
    AtUse,
    /// A built-in where-clause on a parameter.
    BuiltIn,
    Direct,
}

impl<'c, 'a> Body<'c, 'a> {
    /// The offset of the name that ends value path `node` (its last
    /// segment, or a qualified path's member).
    fn path_name_at(&self, node: NodeId) -> Option<u32> {
        let last = match self.ast.node(node).kind {
            Kind::Path { segments, .. } => *self.ast.list(segments).last()?,
            Kind::Qualified { rest, .. } => match self.ast.node(rest).kind {
                Kind::Path { segments, .. } => *self.ast.list(segments).last()?,
                _ => rest.index(),
            },
            _ => return None,
        };
        let last = NodeId::from_index(last);
        match self.ast.node(last).kind {
            Kind::Applied { base, .. } => Some(self.ast.node(base).span.lo),
            _ => Some(self.ast.node(last).span.lo),
        }
    }

    pub(super) fn path(&mut self, node: NodeId) -> TResult<T> {
        let mark = self.goals.len();
        self.unready_path = None;
        let (def, prefix) = match self.path_item(node) {
            Ok(item) => item,
            // No stable item applies after the unstable inherent one.
            Err(error) => match self.unready_path.take() {
                Some((at, message)) if at == node => return Err(self.error(node, message)),
                _ => return Err(error),
            },
        };
        if prefix.is_some() {
            self.stable_path(node, def)?;
        }
        // An associated item or variant a procedural macro named at
        // another expansion's def site is not found.
        if prefix.is_some()
            && let Some(at) = self.path_name_at(node)
            && self.cx.hides_member(def, self.file, at)
        {
            return Err(self.error(node, NO_ASSOCIATED));
        }
        if self.cx.k.defs[def as usize].kind == DefKind::Static {
            // A constant's value is the same in every thread, and it is known
            // before any runs.
            if self.cx.k.is_thread_local(def) && self.const_context() {
                return Err(self.error(node, CONST_THREAD_LOCAL));
            }
            self.static_access(node, def);
        }
        self.deprecated_path(node, def)?;
        match self.cx.k.defs[def as usize].kind {
            DefKind::Local | DefKind::Parameter => match self.locals.get(&def) {
                Some(&t) => Ok(t),
                None => Err(self.error(node, UNSUPPORTED)),
            },
            DefKind::Function
            | DefKind::Const
            | DefKind::Static
            | DefKind::Constructor
            | DefKind::Variant => match self.item_ty(def)? {
                NONE => Err(self.unready_item(node, def)),
                ty => self.item_value(node, def, ty, prefix, mark),
            },
            // A const parameter is a value of its type.
            DefKind::Generic => match self.cx.out.param_terms.get(&def) {
                Some(&term) => match self.cx.out.types.kind(term) {
                    TyKind::ConstParam { ty, .. } => Ok(T::canon(ty)),
                    _ => Err(self.error(node, UNSUPPORTED)),
                },
                None => Err(self.error(node, UNSUPPORTED)),
            },
            _ => Err(self.error(node, UNSUPPORTED)),
        }
    }

    /// A qualified value path without an explicit trait whose suffix names
    /// an associated type of a type parameter or `Self` followed by a member
    /// (`<M>::I::rc_for_type`, `<Self>::Item::ZERO`): lowers the shorthand
    /// projection `<M>::I` and resolves the final member against it.
    fn qualified_shorthand_member(&mut self, node: NodeId) -> TResult<Option<(u32, Vec<T>)>> {
        let Kind::Qualified {
            mut ty,
            trait_path: None,
            rest,
        } = self.ast.node(node).kind
        else {
            return Ok(None);
        };
        let Kind::Path { segments, .. } = self.ast.node(rest).kind else {
            return Ok(None);
        };
        let segs = self.ast.list(segments);
        if segs.len() < 2 {
            return Ok(None);
        }
        while let Kind::Group(inner) = self.ast.node(ty).kind {
            ty = inner;
        }
        let Some(base) = self.cx.reference(self.file, ty, Ns::Type) else {
            return Ok(None);
        };
        if !matches!(
            self.cx.k.defs[base as usize].kind,
            DefKind::Generic | DefKind::SelfType
        ) {
            return Ok(None);
        }
        let mid = NodeId::from_index(segs[0]);
        if !matches!(self.ast.node(mid).kind, Kind::Name) {
            return Ok(None);
        }
        if segs.len() > 2 {
            return Err(self.error(NodeId::from_index(segs[1]), super::assoc::AMBIGUOUS));
        }
        let last = NodeId::from_index(segs[1]);
        let (name_node, generic) = match self.ast.node(last).kind {
            Kind::Name => (last, None),
            Kind::Applied { base: inner, .. } => (inner, Some(last)),
            _ => return Ok(None),
        };
        let t =
            self.in_body_lower_pub(node, |cx, lower| cx.shorthand_named(lower, node, base, mid))?;
        self.normalize_projections()?;
        let t = self.closed_alias_prefix(t)?;
        self.qualified_prefix_member(node, t, (last, name_node, generic), mid)
            .map(Some)
    }

    /// Resolves member `last` (`name_node`, optional `generic`) on prefix
    /// type `t` (lowered from `prefix`) for [`Self::qualified_shorthand_member`].
    fn qualified_prefix_member(
        &mut self,
        node: NodeId,
        t: T,
        (rest, name_node, generic): (NodeId, NodeId, Option<NodeId>),
        prefix: NodeId,
    ) -> TResult<(u32, Vec<T>)> {
        let span = self.ast.node(name_node).span;
        let raw = &self.cx.k.files[self.file as usize].text[span.range()];
        let name = raw.strip_prefix("r#").unwrap_or(raw).to_owned();
        if let Some(def) = self.primitive_member(node, t, name_node, generic)? {
            return Ok((def, Vec::new()));
        }
        let finish_inherent = |this: &mut Self, found: (u32, Vec<T>)| -> TResult<(u32, Vec<T>)> {
            if let Some(g) = generic {
                this.own_args(node, g, found.0, &found.1)?;
            }
            if this.cx.semantics {
                this.sem.paths.push(super::semantic::Path {
                    source: (this.file, node.index()),
                    method: found.0,
                    kind: super::semantic::PathKind::Inherent {
                        implementation: this.cx.out.inherent.members[&found.0],
                        prefix: (this.file, prefix.index()),
                        annotation: true,
                    },
                });
                this.prefix = Some((node, t));
            }
            Ok(found)
        };
        if let View::Adt(def, _) = self.view(t) {
            if self.cx.k.defs[def as usize].kind == DefKind::Enum
                && self.names_variant_strict(t, name_node)
            {
                if generic.is_some() {
                    return Err(self.error(rest, super::pattern::QUALIFIED_ARGS));
                }
                return self.enum_member(node, t, rest);
            }
            if let Some(found) = self.inherent_in(node, t, name_node)? {
                return finish_inherent(self, found);
            }
        }
        if let Some(object) = self
            .known_canon(t)
            .filter(|&s| matches!(self.cx.out.types.kind(s), TyKind::Dynamic { .. }))
            && let Some(found) = self.inherent_in(node, t, name_node)?
        {
            if self
                .cx
                .out
                .object_refs(object)
                .iter()
                .any(|r| self.cx.trait_member_named(r.def, &name).is_some())
            {
                return Err(self.error(node, super::method::AMBIGUOUS_METHOD));
            }
            return finish_inherent(self, found);
        }
        if matches!(self.view(t), View::Slice(_))
            && let Some(found) = self.inherent_in(node, t, name_node)?
        {
            if let Some(g) = generic {
                self.own_args(node, g, found.0, &found.1)?;
            }
            return Ok(found);
        }
        if self.cx.out.inherent.primitive
            && self.primitive_step_owner(t).is_some()
            && let Some(found) = self.inherent_in(node, t, name_node)?
        {
            return finish_inherent(self, found);
        }
        let (def, vars) = self.qualified_trait_member(node, t, &name, prefix)?;
        if let Some(g) = generic {
            self.own_args(node, g, def, &vars)?;
        }
        self.cx
            .refs
            .insert(super::ref_key(self.file, node.index(), Ns::Value), def);
        Ok((def, vars))
    }

    /// Resolves a trait value member named `name` on projected prefix `self_ty`
    /// for [`Self::qualified_prefix_member`].
    fn qualified_trait_member(
        &mut self,
        node: NodeId,
        self_ty: T,
        name: &str,
        subject: NodeId,
    ) -> TResult<(u32, Vec<T>)> {
        let mut hits: Vec<u32> = Vec::new();
        for (trait_def, method) in self.lexical_members(name, true) {
            let n = self.cx.trait_param_count(method);
            self.inf.probe();
            let mut targs = vec![self_ty];
            targs.extend((1..n).map(|_| self.inf.new_var(super::infer::VarKind::General)));
            self.sem.selected = NONE;
            let outcome = self.query_goal(node, trait_def, &targs)?;
            let probed = self
                .cx
                .annotation_regions
                .probed_paths
                .contains_key(&crate::names::node_key(self.file, node.index()));
            if outcome != super::solve::Outcome::Failed
                && self.cx.semantics
                && self.sem.selected != NONE
                && !probed
            {
                let base = match self.def == self.cx.k.root_def {
                    true => self.cx.region_high() + 1,
                    false => self.cx.next_region,
                };
                self.probe_instance_at(self.sem.selected, &targs, base);
            }
            self.inf.rollback();
            if outcome != super::solve::Outcome::Failed {
                hits.push(method);
            }
        }
        if hits.len() > 1 {
            self.prefer_stable(node, &mut hits);
        }
        let method = match hits.as_slice() {
            [] if !std::mem::take(&mut self.leak_rejected)
                && !self.trait_value_declared(name)
                && matches!(self.view(self_ty), View::Adt(adt, _) if self.cx.inherent_members(adt, name).iter().any(|&(m, _)| self.cx.k.defs[m as usize].kind == DefKind::Function)) =>
            {
                return Err(self.error(node, super::inherent::NO_METHOD));
            }
            [] if self.trait_value_declared(name) => {
                return Err(self.error(node, super::method::NO_TRAIT_METHOD));
            }
            [] => return Err(self.error(node, super::aggr::NO_CONSTRUCTOR)),
            &[one] => one,
            _ => return Err(self.error(node, super::method::AMBIGUOUS_TRAIT)),
        };
        let trait_def = self
            .cx
            .out
            .traits
            .trait_of_member(method)
            .expect("a trait member")
            .def;
        let n = self.cx.trait_param_count(method);
        let total = self.cx.params_of(method).len();
        let mut vars = vec![self_ty];
        vars.extend((1..total).map(|_| self.inf.new_var(super::infer::VarKind::General)));
        let own_args = self.member_segment_args(node);
        let regions = self.member_regions(node, method, &[], &own_args);
        vars[0] = self.aliased_written(node, vars[0]);
        self.push_member_goal(node, trait_def, vars[..n].to_vec(), regions);
        if self.cx.semantics {
            let env = self.env();
            let bound = self
                .complete(vars[0])
                .is_some_and(|t| matches!(self.cx.out.types.kind(t), TyKind::Projection { .. }))
                && !self.env_matches(&env, trait_def, &vars[..n]).is_empty();
            let ready = self.cx.anon.depth == 0
                || self
                    .cx
                    .out
                    .traits
                    .trait_of_member(self.def)
                    .is_some_and(|t| t.def == trait_def);
            self.sem.paths.push(super::semantic::Path {
                source: (self.file, node.index()),
                method,
                kind: super::semantic::PathKind::Trait {
                    trait_def,
                    explicit: false,
                    bound: bound && ready,
                    subject: Some((self.file, subject.index())),
                },
            });
        }
        Ok((method, vars))
    }

    /// The item value path `node` names and, through a type prefix or a
    /// trait, the arguments the prefix gives.
    fn path_item(&mut self, node: NodeId) -> TResult<(u32, Option<Vec<T>>)> {
        Ok(match self.ast.node(node).kind {
            Kind::Qualified { .. } => match self.qualified_member(node)? {
                Some((def, targs)) => (def, Some(targs)),
                None => match self.qualified_shorthand_member(node)? {
                    Some((def, targs)) => (def, Some(targs)),
                    None => {
                        let (def, targs) = self.qualified_variant(node)?;
                        (def, Some(targs))
                    }
                },
            },
            _ => match self.cx.reference(self.file, node, Ns::Value) {
                // A trait member named through its trait.
                Some(def) if self.cx.out.traits.member_of.contains_key(&def) => {
                    (def, Some(self.trait_member_targs(node, def)?))
                }
                Some(def) => (def, None),
                None if self
                    .cx
                    .self_ctors
                    .contains_key(&crate::names::node_key(self.file, node.index())) =>
                {
                    let (def, targs) = self.self_ctor(node)?;
                    (def, Some(targs))
                }
                None if self.cx.is_destructor_path(self.file, node) => {
                    return Err(self.error(node, super::drops::EXPLICIT_CALL));
                }
                // `T::Out::f`: a member of the projection, not of `T`.
                None if self.cx.multi_associated(self.file, node) => {
                    match self.relative_member(node)? {
                        Some((def, targs)) => (def, Some(targs)),
                        None => return Err(self.error(node, UNSUPPORTED)),
                    }
                }
                None => match self.alias_variant(node)? {
                    Some((def, targs)) => (def, Some(targs)),
                    None => match self.inherent_member(node)? {
                        Some((def, targs)) => (def, Some(targs)),
                        None => match self.relative_member(node)? {
                            Some((def, targs)) => (def, Some(targs)),
                            None => return Err(self.error(node, super::method::MISSING_VALUE)),
                        },
                    },
                },
            },
        })
    }

    /// The type of value path `node` to item `def` (a function, constant,
    /// static, constructor or variant) of declared type `ty`, under the
    /// arguments its `prefix` gave or its own, with the use's goals and
    /// proofs; `mark` counts the goals before the path resolved
    /// ([`Body::path`]).
    fn item_value(
        &mut self,
        node: NodeId,
        def: u32,
        ty: TyId,
        prefix: Option<Vec<T>>,
        mark: usize,
    ) -> TResult<T> {
        self.explicit_lifetimes(node, def)?;
        self.contract_path(node, def);
        if self.cx.semantics && !self.sem.item_uses {
            self.sem.item_uses = self.instantiating_use(def, prefix.is_some());
        }
        self.list_qualified_args(node, def);
        let item = self.early_item(node, def, ty);
        let const_goal = self.member_goal_for(def);
        // A function without parameters still proves (and records) its
        // closed predicates (`where u8: A`). Its projections are
        // normalized: lowering reads the item's signature.
        if self.cx.params_of(def).is_empty()
            && (self.cx.k.defs[def as usize].kind != DefKind::Function
                || self.cx.use_preds(def).is_empty())
        {
            return self.closed_item_value(node, def, item);
        }
        let targs = match prefix {
            // The semantic view instantiates a member's
            // arguments as resolved: its written types' closed
            // projections are proved once (`specialization/
            // inherent`: `T::Out` in `take`'s input and result).
            Some(targs)
                if self.cx.semantics && self.cx.k.defs[def as usize].kind == DefKind::Function =>
            {
                targs.into_iter().map(|t| self.inf.shallow(t)).collect()
            }
            Some(targs) => targs,
            None => self.value_targs(node, def)?,
        };
        let mut written = 0;
        for (at, &t) in targs.iter().enumerate() {
            written |= u32::from(self.names_region(t)) << at.min(31);
        }
        if written != 0 {
            self.fact(node, PFact::WrittenArgs(written));
        }
        // An early item's goals are instantiated before its
        // type (the semantic view's interning order).
        let first_projection = self.inf.projections.len();
        let early = self.early_regions(def, item);
        if let Some(regions) = &early {
            let preds = self.cx.use_preds(def);
            if !preds.is_empty() {
                let own = self.goals.len();
                let first = self.inf.projections.len();
                self.push_goals_at(node, &preds, &targs, regions);
                self.goal_subjects(node, first, own);
                self.member_goal_last(node, mark, own);
            }
        }
        // The semantic view interns a trait member's item once
        // it resolves ([`Body::early_use`]).
        let member = self.cx.semantics && self.cx.out.traits.member_of.contains_key(&def);
        // A generic constructor's early regions ([`Body::ctor_item`]).
        let ctor = match self.cx.semantics {
            true => self.ctor_use(node, ty, &targs),
            false => None,
        };
        // The semantic view interns a function's closed
        // instantiated predicates before its item, as the
        // reference adds a use's obligations first
        // (`independent-assumptions/dispatch-run`).
        let known = early.is_none() && ctor.is_none() && self.list_known_use(def, &targs);
        if self.cx.semantics
            && early.is_none()
            && ctor.is_none()
            && self.cx.k.defs[def as usize].kind == DefKind::Function
            && targs.iter().all(|t| t.as_canon().is_some())
        {
            self.closed_use_preds(def, &targs);
        }
        let mut listed = Vec::new();
        if !member && self.cx.k.defs[def as usize].kind == DefKind::Function {
            self.listed_use(node, def, &targs, early.as_deref());
            listed = self.listed_at_path(node, ty)?;
            self.listed_value(node);
        }
        // So is its written signature, closed ([`Body::written_item`]'s
        // else).
        if self.cx.semantics && !known && self.cx.out.assoc.declared_fns.contains_key(&def) {
            let closed: Option<Vec<TyId>> = targs.iter().map(|t| t.as_canon()).collect();
            if let Some(closed) = closed {
                self.written_signature(def, &closed);
            }
        }
        let brought = self.inf.projections.len();
        let opaques = self.inf.opaques.len();
        self.inf.quiet_closed = known;
        let t = match (&ctor, item == ty && !member) {
            (Some((t, _)), _) => *t,
            // The semantic view interns a generic function's or
            // constructor's item as the body's types are written back
            // (`generic-call-trigger`: `marker::<u8>` after the
            // later call's opened signature).
            (None, true)
                if self.cx.semantics
                    && !targs.is_empty()
                    && matches!(self.cx.out.types.kind(ty), TyKind::FnItem { .. }) =>
            {
                self.early_use(ty, &targs)
            }
            (None, true) => self.inf.instantiate(&mut self.cx.out.types, ty, &targs),
            (None, false) => self.early_use(item, &targs),
        };
        self.inf.quiet_closed = false;
        if self.cx.semantics
            && self.cx.k.defs[def as usize].kind == DefKind::Function
            && let View::FnItem(_, sig, _) = self.view(t)
        {
            self.proof_use(node.index(), def, sig, opaques);
            // Its trait results settle at the path, its signature's
            // binder-free form interned under them (`reference`:
            // `fn(&'b0 u8) -> &'b0 u8`).
            if self.settle_opaques_of(opaques, node.index())?
                && let Some(full) = self.complete(sig)
                && let TyKind::Function {
                    binders: 1..,
                    is_unsafe,
                    c_abi,
                    params,
                    result,
                } = self.cx.out.types.kind(full)
            {
                self.cx.out.types.intern(TyKind::Function {
                    binders: 0,
                    is_unsafe,
                    c_abi,
                    params,
                    result,
                });
            }
        }
        // Its signature's projections are proved at the path (a
        // trait constant's type's there at once).
        for p in &mut self.inf.projections[brought..] {
            p.brought = node.index();
        }
        if let Some(goal) = const_goal {
            self.const_use_proofs(node, brought, goal)?;
        } else if self.cx.semantics && self.inf.projections.len() > brought {
            for p in &mut self.inf.projections[brought..] {
                p.use_at = node.index();
            }
            let pending = (self.inf.projections.len() - brought) as u32;
            if let View::FnItem(_, sig, _) = self.view(t) {
                self.sem
                    .proof_sigs
                    .insert(node.index(), (sig, pending, false));
            }
        }
        if member {
            self.member_where_proofs(node, def, item, &targs, brought);
        }
        // A generic associated constant's use keeps its complete
        // arguments for its selection.
        if self.cx.const_owner(def).is_some() {
            self.const_value_use(node, def, &targs, early.as_deref());
        }
        if self.cx.semantics && self.cx.k.defs[def as usize].kind == DefKind::Function {
            self.use_outlives(node, def, &targs, early.as_deref());
            self.sem.use_outlives.append(&mut listed);
        }
        // An associated constant's too, over the lifetimes its use
        // lists.
        if self.cx.semantics
            && self.cx.k.defs[def as usize].kind == DefKind::Const
            && self.cx.const_owner(def).is_some()
        {
            let key = crate::names::node_key(self.file, node.index());
            let regions: Option<Vec<Region>> = self.cx.out.const_regions.get(&key).map(|&l| {
                self.cx
                    .out
                    .types
                    .list(l)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect()
            });
            self.use_outlives(node, def, &targs, regions.as_deref());
        }
        self.constant_wf(node, def, t)?;
        // A function's bounds, or a constructor's or
        // variant's aggregate bounds.
        if matches!(
            self.cx.k.defs[def as usize].kind,
            DefKind::Function | DefKind::Constructor | DefKind::Variant
        ) {
            let ctor_regions = ctor.as_ref().map(|(_, regions)| regions.as_slice());
            self.item_bounds(
                node,
                def,
                (ty, t),
                &targs,
                (early.as_deref(), ctor_regions),
                mark,
            );
            self.equate_results(first_projection);
        }
        Ok(t)
    }

    /// Whether type argument `t` is known to name a region, `'static`
    /// included; an inference variable does not yet.
    fn names_region(&mut self, t: T) -> bool {
        match self.inf.shallow(t).as_canon() {
            Some(t) => self.cx.out.types.mentions_region(t),
            None => !matches!(self.view(t), View::Var(_)),
        }
    }

    /// The type of a path to item `def` without parameters (nor, for a
    /// function, predicates), of early-instantiated type `item`: its
    /// closed predicates are proved and its projections normalized
    /// ([`Body::item_value`]).
    fn closed_item_value(&mut self, node: NodeId, def: u32, item: TyId) -> TResult<T> {
        // A non-generic associated constant's use is evaluated with the
        // others.
        if self.cx.const_owner(def).is_some() {
            let first = self.const_args.len() as u32;
            self.fact(
                node,
                PFact::Constant {
                    def,
                    first,
                    count: 0,
                },
            );
            if self.cx.projects_const(def) {
                self.region_const(node, def, first, 0);
            }
        }
        // Its closed quantified built-in clauses are owed (`where
        // for<'a> &'a mut u8: Copy`).
        let given = super::envbounds::Given {
            aliases: &self.aliases,
            ..Default::default()
        };
        if let Some(message) = self.cx.quantified_obligation(def, &[], given) {
            return Err(self.error(node, message));
        }
        let mut t = T::canon(self.cx.normalize_in_kept(item));
        // A defining body's own opaque types there are its hidden
        // variables.
        if !self.inf.defining.is_empty() && self.cx.out.types.has_opaques(t.0) {
            t = self.inf.instantiate(&mut self.cx.out.types, t.0, &[]);
        }
        self.constant_wf(node, def, t)?;
        Ok(t)
    }

    /// A generic associated constant's use at `node` under `targs`: the
    /// arguments its selection needs, and its owner's predicates unless
    /// its `early` regions pushed them ([`Body::item_value`]).
    fn const_value_use(&mut self, node: NodeId, def: u32, targs: &[T], early: Option<&[Region]>) {
        let first = self.const_args.len() as u32;
        self.const_args.extend_from_slice(targs);
        let count = targs.len() as u32;
        self.fact(node, PFact::Constant { def, first, count });
        // Its owner's predicates hold at the use (an
        // inherent impl's `T: P`, `missing-owner-bound`).
        let preds = self.cx.use_preds(def);
        if !preds.is_empty() && early.is_none() {
            match self
                .cx
                .semantics
                .then(|| self.const_early_regions(node, def))
                .flatten()
            {
                Some(regions) => self.push_goals_at(node, &preds, targs, &regions),
                None => self.push_goals(node, &preds, targs),
            }
        }
        let owner = self.cx.pred_owner(def);
        if !self.cx.use_preds(owner).is_empty()
            || self.cx.out.traits.member_of.contains_key(&def)
            || self.cx.projects_const(def)
        {
            self.region_const(node, def, first, count);
        }
    }

    /// A function's bounds, or a constructor's or variant's aggregate
    /// bounds, at path `node` to `def` of declared type `ty` used as `t`
    /// under `targs`: its user-trait predicates (at a generic
    /// constructor's `ctor` regions) unless its `early` regions pushed
    /// them, its callable bounds and its region use ([`Body::item_value`]).
    fn item_bounds(
        &mut self,
        node: NodeId,
        def: u32,
        (ty, t): (TyId, T),
        targs: &[T],
        (early, ctor): (Option<&[Region]>, Option<&[Region]>),
        mark: usize,
    ) {
        self.fact(node, PFact::Bounds(t));
        // The user-trait predicates of the item.
        let owner = self.cx.pred_owner(def);
        let preds = self.cx.call_preds(owner);
        let pre = self.goals.len();
        if !preds.is_empty() && early.is_none() {
            let own = self.goals.len();
            let first = self.inf.projections.len();
            match ctor {
                Some(regions) => self.push_goals_at(node, &preds, targs, regions),
                None => self.push_goals(node, &preds, targs),
            }
            self.goal_subjects(node, first, own);
            self.member_goal_last(node, mark, own);
        }
        if early.is_none() && self.cx.semantics {
            self.push_quantified_extras(node, owner, targs, pre);
        }
        // Its callable bounds (closure typing's `F: FnMut(A) -> B`).
        let stated = self.cx.trait_source_callables(def);
        if !stated.is_empty() {
            self.push_goals(node, &stated, targs);
        }
        let callables = self.cx.use_callables(def);
        if !callables.is_empty() {
            self.push_goals(node, &callables, targs);
            self.callable_use_proofs(node, def, targs);
        }
        if !preds.is_empty()
            || self.cx.out.traits.member_of.contains_key(&def)
            || self.cx.out.types.has_projections(ty)
            || self.cx.projects_callables(def)
        {
            self.region_use(node, t);
        } else if !targs.is_empty()
            && !self.cx.semantics
            && !self.cx.out.traits.quantified.is_empty()
        {
            // Its type arguments' quantified needs only.
            self.region_uses
                .push((node, super::useneeds::RegionUse::Args(t)));
        }
    }

    /// The type an impl's `Self` (`self_def`) denotes; `None` for a
    /// trait's.
    fn impl_self(&self, self_def: u32) -> Option<TyId> {
        (self.cx.self_info(self_def))
            .map(|info| info.template)
            .filter(|_| !self.cx.out.traits.of_self(self_def))
    }

    /// Rejects a use of impl `Self` `self_def` (denoting `template`) from
    /// a nested item when the impl is generic (rustc's E0401).
    fn self_reach(&mut self, node: NodeId, self_def: u32, template: TyId) -> TResult<()> {
        let own_impl = [
            self.cx.out.inherent.members.get(&self.def).copied(),
            self.cx.drops.members.get(&self.def).copied(),
            self.cx
                .out
                .traits
                .impl_member
                .get(&self.def)
                .map(|&i| self.cx.out.traits.impls[i as usize].self_def),
        ]
        .contains(&Some(self_def));
        if !own_impl
            && (!self.cx.params_of(self_def).is_empty() || self.cx.out.types.has_regions(template))
        {
            return Err(self.error(node, SELF_CAPTURE));
        }
        Ok(())
    }

    /// The constructor a `Self`-rooted path names in an impl: `Self` as
    /// the struct its `Self` type is (a value path recorded by name
    /// resolution, or a struct path in the type namespace), or `Self::V`
    /// as the variant `V` of the enum it is (in `ns`: a record variant
    /// has no value constructor); with that type. `None` when the path is
    /// not `Self`-rooted or names no constructor.
    pub(super) fn self_constructor(
        &mut self,
        path: NodeId,
        ns: Ns,
    ) -> TResult<Option<(u32, TyId)>> {
        let key = crate::names::node_key(self.file, path.index());
        let k = self.cx.k;
        let is_self = |d: u32| k.defs[d as usize].kind == DefKind::SelfType;
        if let Some(self_def) = self.cx.self_ctors.get(&key).copied().or_else(|| {
            self.cx
                .reference(self.file, path, Ns::Type)
                .filter(|&d| is_self(d))
        }) {
            let Some(template) = self.impl_self(self_def) else {
                return Ok(None);
            };
            let TyKind::Adt { def, .. } = self.cx.out.types.kind(template) else {
                return Ok(None);
            };
            if k.defs[def as usize].kind != DefKind::Struct {
                return Ok(None);
            }
            self.self_reach(path, self_def, template)?;
            return Ok(Some((def, template)));
        }
        let relative = match ns {
            Ns::Type => self.cx.self_paths.get(&key),
            _ if self.cx.multi_associated(self.file, path) => None,
            _ => self.cx.drops.associated.get(&key),
        };
        let Some(&self_def) = relative else {
            return Ok(None);
        };
        if !is_self(self_def) {
            return Ok(None);
        }
        let Some((def, template)) = self.self_variant(path, self_def, ns) else {
            return Ok(None);
        };
        self.self_reach(path, self_def, template)?;
        Ok(Some((def, template)))
    }

    /// The variant `Self::V` names when impl `Self` `self_def` is an enum
    /// with a variant `V`, and the enum type.
    fn self_variant(&self, path: NodeId, self_def: u32, ns: Ns) -> Option<(u32, TyId)> {
        let template = self.impl_self(self_def)?;
        let TyKind::Adt { def: enum_def, .. } = self.cx.out.types.kind(template) else {
            return None;
        };
        let k = self.cx.k;
        if k.defs[enum_def as usize].kind != DefKind::Enum {
            return None;
        }
        let Kind::Path { segments, .. } = self.ast.node(path).kind else {
            return None;
        };
        let &[_, last] = self.ast.list(segments) else {
            return None;
        };
        let last = NodeId::from_index(last);
        if !matches!(self.ast.node(last).kind, Kind::Name) {
            return None;
        }
        let text = &k.files[self.file as usize].text[self.ast.node(last).span.range()];
        let text = text.strip_prefix("r#").unwrap_or(text);
        let def = k
            .members_of(enum_def)
            .zip(k.names.find(text))
            .and_then(|(scope, name)| k.binding(scope, ns, name))
            .map(|binding| binding.def)
            .filter(|&def| {
                matches!(
                    k.defs[def as usize].kind,
                    DefKind::Constructor | DefKind::Variant
                )
            })?;
        Some((def, template))
    }

    /// The constructor a path through a type alias names, and the aliased
    /// type with its omitted arguments inferred: the struct itself in the
    /// type namespace (`type S4<U> = S3<U, char>`: `S4::<u8> { .. }`), or
    /// a variant of the enum (`AlwaysBreak::Break(b)` for core's `type
    /// AlwaysBreak<B> = ControlFlow<B, Infallible>`, `slice/cmp.rs`), as
    /// rustc's type-relative path (the value path's
    /// [`Body::alias_variant`]). `None` for a path that names neither.
    pub(super) fn alias_constructor(&mut self, path: NodeId, ns: Ns) -> TResult<Option<(u32, T)>> {
        let is_alias = |cx: &Cx<'_>, def: u32| cx.k.defs[def as usize].kind == DefKind::Alias;
        if ns == Ns::Type
            && let Some(alias) = self.cx.reference(self.file, path, ns)
        {
            if !is_alias(self.cx, alias) {
                return Ok(None);
            }
            let template = self.cx.alias_target(alias)?;
            let TyKind::Adt { def, .. } = self.cx.out.types.kind(template) else {
                // `type A = <u8 as P>::Out`: the struct its normal form is.
                let projection = self.cx.out.types.has_projections(template);
                return if projection {
                    self.annotated_constructor(path)
                } else {
                    Ok(None)
                };
            };
            if self.cx.k.defs[def as usize].kind != DefKind::Struct {
                return Ok(None);
            }
            // One with lifetimes takes those written (the walk infers others).
            let written = !self.cx.semantics
                && !self.cx.out.generics_of(alias).0.is_empty()
                && self.applied_segment(path, 1).is_some();
            let t = if written {
                self.in_body_lower(path, |cx, lower| cx.alias_prefix(lower, path, (alias, 1)))?
            } else {
                let args = match self.cx.params_of(alias).is_empty() {
                    true => Vec::new(),
                    false => self.value_targs(path, alias)?,
                };
                self.inf
                    .instantiate(&mut self.cx.out.types, template, &args)
            };
            self.note_aliased(path, 1, t);
            return Ok(Some((def, t)));
        }
        let key = crate::names::node_key(self.file, path.index());
        let alias = match ns {
            Ns::Type => self.cx.alias_paths.get(&key),
            _ => self.cx.drops.associated.get(&key),
        };
        let Some(&alias) = alias.filter(|&&def| is_alias(self.cx, def)) else {
            return Ok(None);
        };
        let Kind::Path { segments, .. } = self.ast.node(path).kind else {
            return Ok(None);
        };
        let Some(&last) = self.ast.list(segments).last() else {
            return Ok(None);
        };
        let last = NodeId::from_index(last);
        let (name, applied) = match self.ast.node(last).kind {
            Kind::Name => (last, false),
            Kind::Applied { base, .. } => (base, true),
            _ => return Ok(None),
        };
        let t = self.path_prefix(path, alias)?;
        let t = self.closed_alias_prefix(t)?;
        let found = self.enum_member_in(path, t, name, ns);
        // `Alias::V::<A>`: rustc's E0109 on the variant segment.
        if applied && found.is_some() {
            return Err(self.error(last, super::pattern::QUALIFIED_ARGS));
        }
        Ok(found.map(|(def, _)| (def, t)))
    }

    /// The struct a record path names through an associated type of
    /// `Self` or of a type parameter (`Self::Record { .. }`, `T::Record {
    /// .. }`, `record-literals`), and its type: the projection normalized
    /// as an annotation's. `None` when it stays abstract or is no struct.
    pub(super) fn projected_constructor(&mut self, path: NodeId) -> TResult<Option<(u32, T)>> {
        let key = crate::names::node_key(self.file, path.index());
        if !self.cx.self_paths.contains_key(&key) && !self.cx.param_paths.contains_key(&key) {
            return Ok(None);
        }
        self.annotated_constructor(path)
    }

    /// The struct type path `path` names once its projections settle, and
    /// its type.
    fn annotated_constructor(&mut self, path: NodeId) -> TResult<Option<(u32, T)>> {
        let t = self.annotation(path)?;
        if matches!(self.view(t), View::Var(_)) {
            self.normalize_projections()?;
        }
        Ok(match self.view(t) {
            View::Adt(def, _) if self.cx.k.defs[def as usize].kind == DefKind::Struct => {
                Some((def, t))
            }
            _ => None,
        })
    }

    /// The constructor a value path `Self` names: the tuple or unit
    /// struct an impl's `Self` type is, under the impl's own
    /// parameters. A nested item reaches only a non-generic impl's.
    fn self_ctor(&mut self, node: NodeId) -> TResult<(u32, Vec<T>)> {
        let self_def = self.cx.self_ctors[&crate::names::node_key(self.file, node.index())];
        if let Kind::Path { segments, .. } = self.ast.node(node).kind
            && self.ast.list(segments).iter().any(|&s| {
                matches!(
                    self.ast.node(NodeId::from_index(s)).kind,
                    Kind::Applied { .. }
                )
            })
        {
            return Err(self.error(node, SELF_ARGS));
        }
        if self.cx.out.traits.of_self(self_def) {
            return Err(self.error(node, SELF_TRAIT));
        }
        let Some(template) = self.impl_self(self_def) else {
            return Err(self.error(node, UNSUPPORTED));
        };
        self.self_reach(node, self_def, template)?;
        let TyKind::Adt {
            def: adt_def,
            targs,
            ..
        } = self.cx.out.types.kind(template)
        else {
            return Err(self.error(node, SELF_STRUCT));
        };
        if self.cx.k.defs[adt_def as usize].kind != DefKind::Struct {
            return Err(self.error(node, SELF_STRUCT));
        }
        let adt = self.cx.out.records.of_def[&adt_def];
        let v = self.cx.out.records.variants[self.cx.out.records.adts[adt as usize].first as usize];
        if v.ctor == NONE {
            return Err(self.error(node, SELF_CTOR));
        }
        if !(v.first..v.first + v.count).all(|f| self.field_accessible(f)) {
            return Err(self.error(node, SELF_PRIVATE));
        }
        self.cx
            .refs
            .insert(super::ref_key(self.file, node.index(), Ns::Value), v.ctor);
        let targs: Vec<T> = self
            .cx
            .out
            .types
            .list(targs)
            .iter()
            .map(|&t| T::canon(t))
            .collect();
        Ok((v.ctor, targs))
    }

    /// A value item's type; a constant or static a const argument names
    /// before its own elaboration gets it on demand.
    fn item_ty(&mut self, def: u32) -> TResult<TyId> {
        let kind = self.cx.k.defs[def as usize].kind;
        if matches!(kind, DefKind::Const | DefKind::Static) {
            // An early evaluation readies what its initializer names
            // before its declared type.
            if self.cx.anon.depth > 0 && self.cx.initializer_unready(def) {
                self.cx.ready_initializer(def, self.file, self.root)?;
            }
            if self.cx.out.def_ty[def as usize] == NONE {
                self.cx.ensure_item_type(def)?;
            }
            self.cx.ready_const_type(def)?;
        }
        if matches!(kind, DefKind::Constructor | DefKind::Variant) {
            self.cx.ready_constructor(def)?;
        }
        if kind == DefKind::Function
            && self.cx.out.def_ty[def as usize] == NONE
            && self.cx.anon.depth > 0
        {
            self.cx.ready_function(def)?;
        }
        let ty = self.cx.out.def_ty[def as usize];
        // A const argument reading a constant whose type names a lifetime
        // proves it (counted as an ordinary body).
        if self.def == self.cx.k.root_def
            && kind == DefKind::Const
            && self.cx.out.types.names_lifetime(ty)
        {
            self.cx.anon.lifetimes = true;
        }
        Ok(ty)
    }

    /// The error for path `node` to item `def`, whose type is not ready.
    /// An early evaluation readies only free functions
    /// ([`Cx::ready_function`]): a member function it names is a call no
    /// constant argument may make, reported at the evaluated root as the
    /// constant check reports it after typing (the reference types `<S
    /// as A>::m()` in an impl header's argument, then rejects the call).
    fn unready_item(&self, node: NodeId, def: u32) -> TypeError {
        match self.cx.anon.depth > 0 && self.cx.k.defs[def as usize].kind == DefKind::Function {
            true => self.error(self.root, super::discr::CALL),
            false => self.error(node, UNSUPPORTED),
        }
    }

    /// The variant a value path through a type alias names (`A::V`,
    /// `A::<u8>::V`), with the arguments of the enum the alias denotes;
    /// omitted alias arguments are inferred.
    fn alias_variant(&mut self, node: NodeId) -> TResult<Option<(u32, Vec<T>)>> {
        let key = crate::names::node_key(self.file, node.index());
        let Some(&alias) = self.cx.drops.associated.get(&key) else {
            return Ok(None);
        };
        if self.cx.k.defs[alias as usize].kind == DefKind::SelfType {
            // `Self::V` of an impl's enum.
            let Some((def, template)) = self.self_constructor(node, Ns::Value)? else {
                return Ok(None);
            };
            let TyKind::Adt { targs, .. } = self.cx.out.types.kind(template) else {
                return Ok(None);
            };
            let targs: Vec<T> = self
                .cx
                .out
                .types
                .list(targs)
                .iter()
                .map(|&t| T::canon(t))
                .collect();
            self.cx
                .refs
                .insert(super::ref_key(self.file, node.index(), Ns::Value), def);
            return Ok(Some((def, targs)));
        }
        if self.cx.k.defs[alias as usize].kind != DefKind::Alias {
            return Ok(None);
        }
        let Kind::Path { segments, .. } = self.ast.node(node).kind else {
            return Ok(None);
        };
        let segments = self.ast.list(segments);
        let Some(&last) = segments.last() else {
            return Ok(None);
        };
        let last = NodeId::from_index(last);
        // A member's own arguments (`A::f::<..>`) are the inherent or
        // trait member's; a variant takes none through an alias.
        let applied = match self.ast.node(last).kind {
            Kind::Applied { base, .. } => Some(base),
            _ => None,
        };
        let name = applied.unwrap_or(last);
        if !matches!(self.ast.node(name).kind, Kind::Name) {
            return Err(self.error(node, UNSUPPORTED));
        }
        let t = self.path_prefix(node, alias)?;
        let t = self.closed_alias_prefix(t)?;
        match (applied, self.names_variant_strict(t, name)) {
            (None, true) => self.enum_member(node, t, name).map(Some),
            (None, false) => self.inherent_in(node, t, name),
            (Some(_), true) => Err(self.error(last, super::pattern::QUALIFIED_ARGS)),
            (Some(_), false) => Ok(None),
        }
    }

    pub(super) fn names_variant_pub(&mut self, t: T, name: NodeId) -> bool {
        self.names_variant(t, name)
    }

    /// Whether `t` is an enum with a variant named as `name`, or an enum
    /// without an inherent member of that name (whose lookup reports the
    /// missing variant).
    fn names_variant(&mut self, t: T, name: NodeId) -> bool {
        self.enum_variant_named(t, name)
            .is_some_and(|(variant, text, def)| {
                variant || self.cx.inherent_members(def, text).is_empty()
            })
    }

    /// Whether enum `t` has a variant named `name` (a qualified prefix's
    /// member, `<E>::V`; another name is an inherent or trait member:
    /// `<Option<&str>>::from`).
    pub(super) fn names_variant_strict(&mut self, t: T, name: NodeId) -> bool {
        self.enum_variant_named(t, name)
            .is_some_and(|(variant, ..)| variant)
    }

    /// Whether enum `t` has a variant named `name`, with the name's text
    /// and the enum; `None` for another type.
    fn enum_variant_named(&mut self, t: T, name: NodeId) -> Option<(bool, &'a str, u32)> {
        let View::Adt(def, _) = self.inf.view(t, &self.cx.out.types) else {
            return None;
        };
        let k = self.cx.k;
        if k.defs[def as usize].kind != DefKind::Enum {
            return None;
        }
        let text = &k.files[self.file as usize].text[self.ast.node(name).span.range()];
        let text = text.strip_prefix("r#").unwrap_or(text);
        let variant = k
            .members_of(def)
            .zip(k.names.find(text))
            .and_then(|(scope, name)| k.binding(scope, Ns::Value, name))
            .is_some_and(|binding| self.variant_of_def(binding.def).is_some());
        Some((variant, text, def))
    }

    /// Among the impls defining a member `name`, the one prefix type `t`
    /// selects (rustc's path probe): with several, the accessible ones if
    /// any; those whose target unifies with `t` in a probe and whose impl
    /// bounds do not definitely fail. `None` when none applies (trait
    /// members follow). A sole member whose target does not fit is named
    /// (its mismatch reported as such) only when no trait member of that
    /// name may apply to `t`.
    pub(super) fn select_inherent(
        &mut self,
        node: NodeId,
        found: &[(u32, u32)],
        t: T,
        name: &str,
    ) -> TResult<Option<(u32, u32)>> {
        self.leak_rejected = false;
        let k = self.cx.k;
        let accessible: Vec<(u32, u32)> = found
            .iter()
            .copied()
            .filter(|&(m, _)| k.accessible(k.defs[m as usize].access, self.module))
            .collect();
        let pool = if found.len() == 1 || accessible.is_empty() {
            found.to_vec()
        } else {
            accessible
        };
        let mut viable = Vec::new();
        let mut unfit = false;
        for (member, self_def) in pool {
            let template = self.cx.out.inherent.selfs[&self_def].template;
            let n = self.cx.params_of(self_def).len();
            self.inf.probe();
            let vars: Vec<T> = (0..n)
                .map(|_| self.inf.new_var(super::infer::VarKind::General))
                .collect();
            let own = self
                .inf
                .instantiate(&mut self.cx.out.types, template, &vars);
            // A sole function is named whatever its target unless a
            // trait member applies; its bounds still decide.
            let fits = self.inf.unify(own, t, &self.cx.out.types).is_ok();
            // A sole constant of another instance is not the prefix's
            // (`omitted-owner-arguments/type-path-default`). A header
            // constant's names its sole one over failing bounds, which its
            // use then reports, unless a trait declares a value of that
            // name (`missing-owner-bound`).
            let sole = found.len() == 1;
            let constant = k.defs[member as usize].kind == DefKind::Const;
            let header = constant && self.def == k.root_def;
            let ok = (fits || sole && !constant)
                && (sole && header && !self.trait_value_declared(name)
                    || match self.bounds_failure(self_def, &vars)? {
                        Failure::Holds => true,
                        // A sole function whose use reports its failure
                        // (`explicit-noncopy-no-fallback`,
                        // `universal-inherent/static-unique`,
                        // `scoped-lookup/static-unavailable`).
                        Failure::AtUse => sole && !self.trait_value_declared(name),
                        // (`pattern/missing-copy` names the constant.)
                        Failure::BuiltIn => constant && sole && !self.trait_value_declared(name),
                        // One a known prefix definitely lacks is not its
                        // (`constructor-prefix/missing`).
                        Failure::Direct => false,
                    });
            self.inf.rollback();
            if ok {
                unfit |= !fits;
                viable.push((member, self_def));
            }
        }
        match viable.as_slice() {
            &[_] if unfit && self.trait_member_may_apply(t, name)? => Ok(None),
            &[one] => Ok(Some(one)),
            [] => Ok(None),
            _ => Err(self.error(node, super::inherent::AMBIGUOUS)),
        }
    }

    /// Whether inherent impl `self_def`'s bounds definitely fail under
    /// its arguments `vars` (a prefix of them): a built-in bound they
    /// definitely lack, or a trait predicate no assumption or impl can
    /// prove (rustc's probe rejects such a candidate). Run in a probe.
    /// The trait predicates go first: an assumption they select infers
    /// the arguments the built-in bounds then judge
    /// (`builtin-after-trait-inference`: `T: A<U>` from `T: A<N>` makes
    /// `U: Copy` fail).
    pub(super) fn impl_bounds_fail(&mut self, self_def: u32, vars: &[T]) -> TResult<bool> {
        let saved = std::mem::replace(&mut self.sem.method_probe, true);
        let failure = self.bounds_failure(self_def, vars);
        self.sem.method_probe = saved;
        Ok(failure? != Failure::Holds)
    }

    /// [`Body::impl_bounds_fail`] telling a failing built-in where-clause
    /// on a projected subject (`where I::Out: Copy`, normalized in the
    /// probe) from the others, which it checks first.
    fn bounds_failure(&mut self, self_def: u32, vars: &[T]) -> TResult<Failure> {
        let preds: Vec<super::traits::TraitRef> = self
            .cx
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        for p in preds {
            let items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
            let mark = self.inf.projections.len();
            let goal: Vec<T> = items
                .into_iter()
                .map(|t| self.inf.instantiate(&mut self.cx.out.types, t, vars))
                .collect();
            if self.inf.projections.len() > mark {
                self.normalize_in_probe(mark);
            }
            let outcome = match self.cx.out.traits.is_equality(p.def) {
                true => self.equality_outcome(&p, &goal),
                false => self.select_goal(p.def, &goal, 0, None)?,
            };
            if outcome == super::solve::Outcome::Failed {
                return Ok(Failure::Direct);
            }
            if self.quantified_fails(p, &goal) {
                self.leak_rejected = true;
                return Ok(Failure::AtUse);
            }
        }
        if self.cx.callables.contains_key(&self_def) {
            if self.callables_fail(self_def, vars) {
                self.leak_rejected = true;
                return Ok(Failure::AtUse);
            }
            if self.callables_refuted(self_def, vars) {
                return Ok(Failure::Direct);
            }
        }
        let needs = self
            .cx
            .out
            .inherent
            .needs
            .get(&self_def)
            .cloned()
            .unwrap_or_default();
        let (projected, direct): (Vec<_>, Vec<_>) = needs
            .into_iter()
            .partition(|&(term, _)| self.cx.out.types.has_projections(term));
        for (term, flag) in direct {
            let v = self.inf.instantiate(&mut self.cx.out.types, term, vars);
            let unsized_ = flag & super::generics::SIZED_BOUND != 0 && self.definitely_unsized(v);
            if unsized_ || self.definitely_lacks(v, flag) {
                return Ok(Failure::BuiltIn);
            }
        }
        for (term, flag) in projected {
            let mark = self.inf.projections.len();
            let v = self.inf.instantiate(&mut self.cx.out.types, term, vars);
            self.normalize_in_probe(mark);
            let unsized_ = flag & super::generics::SIZED_BOUND != 0 && self.definitely_unsized(v);
            if unsized_ || self.definitely_lacks(v, flag) {
                return Ok(Failure::AtUse);
            }
        }
        Ok(Failure::Holds)
    }

    /// Whether `v` is definitely unsized: a slice or `str`, or a complete
    /// type whose sized bit or completed storage tail shows it unsized
    /// (an impl's `where S<T>: Sized` at `S<[u8]>`, a `?Sized`
    /// parameter) and no where-clause sizes it.
    fn definitely_unsized(&mut self, v: T) -> bool {
        if matches!(self.inf.view(v, &self.cx.out.types), View::Slice(_)) {
            return true;
        }
        let Some(t) = self.complete(v) else {
            return false;
        };
        if t == ty::STR {
            return true;
        }
        if self.cx.out.types.is_sized(t) && !self.cx.tail_unsized(t) {
            return false;
        }
        !self.sized_by_clause(t)
    }

    /// Whether a where clause sizes `t`, which its type leaves open, in
    /// this body: an assumption of the type, or a clause of the body's
    /// owner on a parameter (std's `Mutex::into_inner(self) -> T where T:
    /// Sized` on a `?Sized` impl parameter calls `UnsafeCell<T>::
    /// into_inner`; a trait's own `fn boxed(self) -> Box<dyn Svc> where
    /// Self: Sized` unsizes `Self`).
    pub(super) fn sized_by_clause(&mut self, t: TyId) -> bool {
        if self.cx.out.records.sized_assumed(&self.cx.out.types, t) {
            return true;
        }
        let sized = self.cx.sized_params(self.def);
        self.cx.out.types.sized_given(t, &sized)
    }

    /// Normalizes, in a probe, the projections from `mark` on that their
    /// `Self` decides (an unbound one stays a variable, deciding nothing).
    /// Whether each normal form agrees with what the projection's
    /// variable already is.
    pub(super) fn normalize_in_probe(&mut self, mark: usize) -> bool {
        let saved = self.projection_pick.take();
        let mut at = mark;
        let mut agrees = true;
        while at < self.inf.projections.len() && at < mark + super::assoc::PROJECTION_DEPTH as usize
        {
            let p = self.inf.projections[at].clone();
            if let Some(t) = self.normalize_one(&p) {
                agrees &= self.inf.unify(p.var, t, &self.cx.out.types).is_ok();
                self.inf.projections[at].done = true;
            }
            at += 1;
        }
        self.projection_pick = saved;
        agrees
    }

    /// Whether `t` lacks the built-in traits `flag` whatever its unknown
    /// parts become: Copy and Clone, then the comparison traits (an
    /// inherent `impl<T: Ord>` is no candidate for `W<f32>`, as `impl<T:
    /// Copy>` is none for `W<&mut u8>`).
    fn definitely_lacks(&mut self, t: T, flag: u8) -> bool {
        let copy = flag & (super::adt::COPY | super::adt::CLONE);
        let cmp = flag & super::adt::CMP_TRAITS;
        copy != 0 && self.lacks_walk(t, copy, false) || cmp != 0 && self.lacks_walk(t, cmp, true)
    }

    /// [`Body::definitely_lacks`] of Copy and Clone `traits`, or of
    /// comparison `traits` (`cmp`: a reference or slice has them when its
    /// referent or element does; a function item or a tuple of more than
    /// twelve elements has none).
    fn lacks_walk(&mut self, t: T, traits: u8, cmp: bool) -> bool {
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            if let Some(ty) = self.complete(t) {
                // A closed projection (an unnormalized assumption's
                // argument, `T: A<<Byte as Family>::Out>`) is its normal
                // form (`late-method-properties`).
                let ty = match self.cx.out.types.has_projections(ty)
                    && !self.cx.out.types.has_params(ty)
                {
                    true => self.cx.normalize_in(ty, None),
                    false => ty,
                };
                if !self
                    .cx
                    .out
                    .records
                    .implements(&self.cx.out.types, ty, traits)
                {
                    return true;
                }
                continue;
            }
            let types = &self.cx.out.types;
            match self.inf.view(t, types) {
                View::Adt(def, c) => {
                    let derives = self
                        .cx
                        .out
                        .records
                        .of_def
                        .get(&def)
                        .map_or(0, |&a| self.cx.out.records.adts[a as usize].derives);
                    if derives & traits != traits {
                        return true;
                    }
                    for at in 0..self.inf.child_count(c, types) {
                        if cmp || self.cx.out.records.owed_args(def, at) {
                            stack.push(self.inf.child(c, types, at));
                        }
                    }
                }
                View::Tuple(c) => {
                    let count = self.inf.child_count(c, types);
                    if cmp && count > 12 {
                        return true;
                    }
                    for at in 0..count {
                        stack.push(self.inf.child(c, types, at));
                    }
                }
                View::Array(e, _) | View::ArrayN(e, _) => stack.push(e),
                View::Reference(_, _, e) | View::Slice(e) if cmp => stack.push(e),
                View::FnItem(..) if cmp => return true,
                View::Reference(true, _, _) | View::Slice(_) => return true,
                _ => {}
            }
        }
        false
    }

    /// The type and const arguments of a value path to generic `def`:
    /// those its selected segment writes, or fresh variables.
    pub(super) fn value_targs(&mut self, node: NodeId, def: u32) -> TResult<Vec<T>> {
        self.value_targs_of(node, def, def)
    }

    /// [`Self::value_targs`] for a path to `def` taking the parameters of
    /// `owner` (a struct-form variant takes its enum's).
    pub(super) fn value_targs_of(&mut self, node: NodeId, def: u32, owner: u32) -> TResult<Vec<T>> {
        let written = self.selected_args(node, def);
        self.argument_annotations(def, &written);
        let first = self.inf.projections.len();
        let targs = self.in_body_lower(node, |cx, lower| {
            cx.type_args(
                lower,
                node,
                &written,
                owner,
                super::generics::Omitted::Infer,
            )
        })?;
        // The semantic view's written types name the body's lifetimes
        // under its universal aliases (`impl-selection-conditional-outlives`).
        Ok(self.written_targs(node, def, &written, targs, first))
    }

    /// Runs `f` with a body lowering whose function lifetimes are in
    /// scope; elided lifetimes become fresh annotation regions. The
    /// aggregate uses it lowers meet their bounds, reported at `node`.
    /// The type of a type-relative value path's prefix `base` at path
    /// `node` (an aggregate or alias segment with its arguments), lowered
    /// once per path.
    pub(super) fn path_prefix(&mut self, node: NodeId, base: u32) -> TResult<T> {
        if let Some((at, t)) = self.prefix
            && at == node
        {
            return Ok(t);
        }
        let t = self.in_body_lower(node, |cx, lower| cx.alias_prefix(lower, node, (base, 2)))?;
        self.prefix = Some((node, t));
        if self.cx.k.defs[base as usize].kind == DefKind::Alias {
            self.note_aliased(node, 2, t);
        }
        Ok(t)
    }

    /// Records type `t` that a type alias of value path `path` denotes at
    /// the alias's segment, `back` from the end, when that writes arguments:
    /// they are the alias's, and the region walk relates what they make.
    fn note_aliased(&mut self, path: NodeId, back: usize, t: T) {
        if !self.cx.semantics
            && let Some(segment) = self.applied_segment(path, back)
        {
            self.nodes.push((segment.index(), t));
        }
    }

    /// The segment of path `path`, `back` from the end, when it writes
    /// arguments.
    fn applied_segment(&self, path: NodeId, back: usize) -> Option<NodeId> {
        let Kind::Path { segments, .. } = self.ast.node(path).kind else {
            return None;
        };
        let segments = self.ast.list(segments);
        let segment = NodeId::from_index(segments[segments.len().checked_sub(back)?]);
        matches!(self.ast.node(segment).kind, Kind::Applied { .. }).then_some(segment)
    }

    pub(super) fn in_body_lower_pub<R>(
        &mut self,
        node: NodeId,
        f: impl FnOnce(&mut Cx<'_>, &mut Lower<'_>) -> TResult<R>,
    ) -> TResult<R> {
        self.in_body_lower_as(node, true, f)
    }

    fn in_body_lower<R>(
        &mut self,
        node: NodeId,
        f: impl FnOnce(&mut Cx<'_>, &mut Lower<'_>) -> TResult<R>,
    ) -> TResult<R> {
        self.in_body_lower_as(node, true, f)
    }

    /// [`Body::in_body_lower`] of `node`'s written arguments (`args`) or
    /// of type syntax `node` itself, the site of its aggregates' late
    /// built-in failures ([`Body::defer_written`]).
    pub(super) fn in_body_lower_as<R>(
        &mut self,
        node: NodeId,
        args: bool,
        f: impl FnOnce(&mut Cx<'_>, &mut Lower<'_>) -> TResult<R>,
    ) -> TResult<R> {
        let (first, written) = (self.inf.projections.len(), self.nodes.len());
        let (rows, types) = (
            self.cx.out.assoc.nodes.len(),
            self.cx.out.types.listing_mark(),
        );
        let mut lower = Lower::new(self.file, Mode::Body, Some(&mut *self.inf), self.nodes);
        lower.owner = self.def;
        let (params, _) = self.cx.out.generics_of(self.def);
        let declared: Vec<(u32, u32)> = params
            .iter()
            .enumerate()
            .filter(|(_, p)| p.def != NONE)
            .map(|(index, p)| (p.def, index as u32))
            .collect();
        lower.declare(declared);
        lower.nominal = Some(Vec::new());
        let targs = f(self.cx, &mut lower)?;
        self.sem.last_queried = std::mem::take(&mut lower.queried);
        let late = self
            .cx
            .check_body_uses_late(self.def, &mut lower, (self.file, node))?;
        let fresh = std::mem::take(&mut lower.fresh);
        let open_uses = std::mem::take(&mut lower.open_uses);
        let sites = std::mem::take(&mut lower.sites);
        if lower.projected {
            self.retain_written(super::writtennode::Lowered {
                nodes: written,
                rows,
                types,
                fresh: &fresh,
                annotation: false,
            });
        }
        self.written_wf(written, &sites);
        self.defer_written(node, late, args);
        self.defer_open(node, args, (first, open_uses));
        for (source, id) in fresh {
            self.push_var(RegionRecord::Var {
                id,
                body: (self.file, self.root.index()),
                source: (self.file, source),
                origin: "annotation",
            });
        }
        Ok(targs)
    }

    /// Whether the segment of path `node` that selects `def` writes
    /// generic arguments.
    pub(super) fn writes_args(&self, node: NodeId, def: u32) -> bool {
        !self.selected_args(node, def).is_empty()
    }

    /// The generic arguments written on a value path's selected segment:
    /// the last one, or a variant's enum segment; a legacy const call's
    /// callee's are its const operands ([`crate::names::legacy`]).
    pub(super) fn selected_args(&self, node: NodeId, def: u32) -> Vec<NodeId> {
        let key = crate::names::node_key(self.file, node.index());
        if let Some(args) = self.cx.k.legacy_args.get(&key) {
            return args.iter().map(|&raw| NodeId::from_index(raw)).collect();
        }
        let ast = self.ast;
        let Kind::Path { segments, .. } = ast.node(node).kind else {
            return Vec::new();
        };
        let segments = ast.list(segments);
        let args = |at: usize| match ast.node(NodeId::from_index(segments[at])).kind {
            Kind::Applied { args, .. } => Some(
                ast.list(args)
                    .iter()
                    .map(|&raw| NodeId::from_index(raw))
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        };
        let last = segments.len() - 1;
        let kind = self.cx.k.defs[def as usize].kind;
        if let Some(a) = args(last) {
            return a;
        }
        if kind == DefKind::Variant && last > 0 {
            return args(last - 1).unwrap_or_default();
        }
        Vec::new()
    }
}
