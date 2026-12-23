//! The semantic view's result contracts under a body's regions (PA20).
//!
//! The reference instantiates a trait's contracts (its associated types'
//! result bounds and its header where-clauses on them) whose bounds name
//! the trait's lifetimes under a body's regions in two steps: the
//! lifetimes first, interning each subject over the trait's own `Self`
//! (`<Self as A<'1>>::Out`), then `Self` (`<T as A<'1>>::Out`). A
//! contract that names no lifetime (`type Out: Copy`) is not instantiated
//! (`specialization/result-copy` against `result-outlives`).

use super::Cx;
use super::assoc_view::ResultKind;
use super::infer::T;
use super::semantic::Bound;
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind};
use super::{Subject, declproof};
use crate::names::DefKind;
use crate::names::FxMap;
use crate::syntax::NodeId;

/// The traits one instantiation reached whose contracts name their
/// lifetimes (`list`), and the traits it walked (`walked`, in `order`).
#[derive(Default)]
pub(super) struct Reached {
    list: Vec<u32>,
    walked: FxMap<u32, ()>,
    order: Vec<u32>,
}

/// A trait with lifetimes' first step: whether a contract names its
/// lifetimes, the traits its trait bounds name, the subjects and
/// equality values to intern under its own lifetimes, and whether they
/// are.
struct ContractNode {
    any: bool,
    children: Vec<u32>,
    templates: Vec<TyId>,
    interned: bool,
}

/// The semantic view's first-step instantiations per trait (`nodes`),
/// and the traits whose every reached trait is instantiated (`closed`).
/// Each holds while the type table keeps the types interned before its
/// extent (`order`, `closures`: increasing extents, the entries above a
/// rollback's extent forgotten), so the step interns each trait's
/// contracts once rather than per impl and body, and walks a trait's
/// closure again only while impls' views wait for a drain.
#[derive(Default)]
pub struct ContractMemo {
    nodes: FxMap<u32, ContractNode>,
    order: Vec<(usize, u32)>,
    closed: FxMap<u32, ()>,
    closures: Vec<(usize, u32)>,
}

impl ContractMemo {
    /// Forgets the entries whose types a rollback to `extent` removed.
    fn forget_from(&mut self, extent: usize) {
        while let Some(&(len, t)) = self.order.last()
            && len > extent
        {
            self.order.pop();
            self.nodes.remove(&t);
        }
        while let Some(&(len, t)) = self.closures.last()
            && len > extent
        {
            self.closures.pop();
            self.closed.remove(&t);
        }
    }
}

impl Cx<'_> {
    /// The first step's reach from `trait_def`: the traits its contracts'
    /// trait bounds name, transitively, those whose contracts name their
    /// lifetimes added to `done` ([`Cx::intern_reached`] instantiates
    /// them). A closed trait's closure is skipped while no impl's views
    /// wait for a drain.
    fn contract_reach(&mut self, trait_def: u32, done: &mut Reached) {
        if let Some(extent) = self.out.types.take_rolled_contracts() {
            self.contract_memo.forget_from(extent);
        }
        let idle = self.ready.deferred_members.is_empty();
        let mut queue: Vec<u32> = vec![trait_def];
        let mut next = 0;
        while next < queue.len() {
            let t = queue[next];
            next += 1;
            if done.walked.insert(t, ()).is_some() {
                continue;
            }
            done.order.push(t);
            if idle && self.contract_memo.closed.contains_key(&t) {
                continue;
            }
            if !self.contract_memo.nodes.contains_key(&t) {
                self.contract_node(t);
            }
            let Some(node) = self.contract_memo.nodes.get(&t) else {
                continue;
            };
            if node.any {
                done.list.push(t);
            }
            queue.extend_from_slice(&node.children);
        }
    }

    /// [`Cx::contract_reach`]'s record of trait `t` with lifetimes: its
    /// contracts naming its lifetimes, memoized.
    fn contract_node(&mut self, t: u32) {
        if self.trait_lifetimes(t) == 0 {
            return;
        }
        let (mut any, mut children, mut templates) = (false, Vec::new(), Vec::new());
        for (subject, bound) in self.contracts_of(t) {
            // A quantified one's instances are its quantifier rows' (PA21
            // `result-captured-owner`: `f::<&u8>` under `T: Family<'x>`
            // interns no `<Self as Family<'1>>::Item`).
            if !self.names_lifetimes(subject, &bound) || self.quantified_contract(subject, &bound) {
                continue;
            }
            any = true;
            templates.push(subject);
            match bound {
                ContractBound::Trait(b) => children.push(b.def),
                // An equality's value follows its projection
                // (`equations/lifetime-result`: `&'1 u8`).
                ContractBound::Equal(v) => templates.push(v),
                ContractBound::Outlives(_) => {}
            }
        }
        let memo = &mut self.contract_memo;
        memo.order.push((self.out.types.len(), t));
        memo.nodes.insert(
            t,
            ContractNode {
                any,
                children,
                templates,
                interned: false,
            },
        );
    }

    /// The first step: each trait `done` reached, in declaration order,
    /// its contracts naming its lifetimes interned over its `Self` under
    /// its own lifetimes `'1..'k` (the reference: `trait A<'x, 'y> {
    /// type O: 'y; }` assumed as `A<'a, 'a>` or `A<'a, 'static>` gives
    /// `<Self as A<'1, '2>>::O`; a bound naming its own trait with
    /// permuted lifetimes gives its contracts once; a trait declared
    /// before the assumption's comes first, across assumptions too).
    /// Every trait walked is closed then.
    fn intern_reached(&mut self, done: &mut Reached) {
        done.list.sort_unstable();
        for &t in &done.list {
            let Some(node) = self.contract_memo.nodes.get(&t) else {
                continue;
            };
            if node.interned {
                continue;
            }
            let templates = node.templates.clone();
            let own: Vec<Region> = (1..=self.trait_lifetimes(t)).map(Region::var).collect();
            for template in templates {
                self.out.types.subst(
                    template,
                    Subst {
                        regions: Some(&own),
                        types: &[],
                    },
                );
            }
            let memo = &mut self.contract_memo;
            memo.order.push((self.out.types.len(), t));
            if let Some(node) = memo.nodes.get_mut(&t) {
                node.interned = true;
            }
        }
        if let Some(extent) = self.out.types.take_rolled_contracts() {
            self.contract_memo.forget_from(extent);
            return;
        }
        let len = self.out.types.len();
        let memo = &mut self.contract_memo;
        for &t in &done.order {
            if memo.nodes.contains_key(&t) && memo.closed.insert(t, ()).is_none() {
                memo.closures.push((len, t));
            }
        }
    }

    /// The second step: assumption `r`'s trait's header where-clauses
    /// its elaboration lists (an outlives clause naming the trait's
    /// lifetimes, a built-in bound, a trait bound with a built-in
    /// supertrait) on their subjects, under `r`'s arguments put under
    /// `aliases` and its lifetimes `regions`, interned in written order
    /// with or without a rigid signature (`header-second-lifetime`; loop
    /// 102 `pq/z6`: `fn f<'a, T: A<'a>>(y: u8)` interns `<T as
    /// A<'1>>::Out` for `where Self::Out: 'a`, `x2` for `Self::Out:
    /// Need` with `trait Need: Sized`). A trait bound without one or a
    /// member's result bound interns nothing here (no `<T as
    /// A<'1>>::Out` for `where Self::Out: B<'a>` or `type Out: B<'a>`);
    /// the nested projections those prove are the signature's
    /// ([`Cx::signature_selves`]). Without `outlives`, the outlives
    /// clauses are skipped ([`Body::contract_instances`]).
    fn header_selves(
        &mut self,
        r: TraitRef,
        regions: &[Region],
        aliases: &[Region],
        outlives: bool,
    ) {
        if self.trait_lifetimes(r.def) == 0 {
            return;
        }
        let mut targs: Vec<TyId> = Vec::new();
        for &(_, subject, bound) in self.assoc_wheres(r.def).iter() {
            if !self.listed_where(bound) || (!outlives && matches!(bound, Bound::Outlives(_))) {
                continue;
            }
            if targs.is_empty() {
                let items: Vec<TyId> = self.out.types.list(r.targs).to_vec();
                targs = items
                    .into_iter()
                    .map(|t| self.out.types.substitute(t, aliases))
                    .collect();
            }
            self.out.types.subst(
                subject,
                Subst {
                    regions: Some(regions),
                    types: &targs,
                },
            );
        }
    }

    /// Whether a trait's header where-clause of bound `bound` is one the
    /// reference proves as it proves the trait's application (see
    /// [`Cx::header_selves`]).
    fn listed_where(&self, bound: Bound) -> bool {
        match bound {
            Bound::Outlives(r) => r.as_bound().is_some_and(|(d, _)| d == 0),
            Bound::Copy | Bound::Clone | Bound::Sized => true,
            Bound::Trait(t) => self.builtin_supers(t.def) & !super::adt::CMP_TRAITS != 0,
            Bound::Equal(_) => false,
        }
    }

    /// Whether trait `def` has lifetimes and a listed header where-clause
    /// ([`Cx::listed_where`]) other than an outlives one: a body's proof
    /// of its application at a parameter or qualified `Self` interns the
    /// application under the proof's regions
    /// ([`super::body::Body::qualified_self_proof`]; none for `where
    /// Self::Out: 'b`, `result-contracts/header-second-lifetime`).
    pub(super) fn header_listed(&mut self, def: u32) -> bool {
        if self.trait_lifetimes(def) == 0 {
            return false;
        }
        let wheres = self.assoc_wheres(def);
        wheres
            .iter()
            .any(|&(_, _, b)| !matches!(b, Bound::Outlives(_)) && self.listed_where(b))
    }

    /// Whether trait `def` (a default body's trait) lists a header
    /// where-clause ([`Cx::listed_where`], not an outlives one) on another
    /// trait's projection `projection` (over `def`'s lifetimes, or
    /// their `aliases`): the body's signature proof interns it under the
    /// proof's regions as [`Cx::header_listed`] does (`loop103/p_i1`:
    /// `A`'s `where Self::Out: Copy` on `B`'s `Out` interns `<Self as
    /// B<'2>>::Out` for `x: Self::Out`).
    pub(super) fn lists_other_subject(
        &mut self,
        def: u32,
        projection: TyId,
        aliases: &[Region],
    ) -> bool {
        let TyKind::Projection {
            def: member,
            owner,
            args,
            targs,
        } = self.out.types.kind(projection)
        else {
            return false;
        };
        if owner == def {
            return false;
        }
        let wheres = self.assoc_wheres(def);
        let types = &self.out.types;
        let given = types.list(args);
        wheres.iter().any(|&(_, subject, b)| {
            !matches!(b, Bound::Outlives(_))
                && self.listed_where(b)
                && match types.kind(subject) {
                    TyKind::Projection {
                        def: d,
                        owner: o,
                        args: a,
                        targs: t,
                    } => {
                        let a = types.list(a);
                        d == member
                            && o == owner
                            && t == targs
                            && a.len() == given.len()
                            && a.iter().zip(given).all(|(&x, &y)| {
                                x == y || alias_of(aliases, Region::from_raw(x)).raw() == y
                            })
                    }
                    _ => false,
                }
        })
    }

    /// The second step's nested projections: each projection of `types`
    /// (a body's normalized signature, an impl's header; outside function
    /// pointers) whose `Self` is a projection, that `Self` under
    /// `aliases`, then the projection itself when its trait has lifetimes
    /// and the `Self`'s member contract proves its trait application
    /// (`member-nested-lifetime`: `<<T as A<'1>>::Out as B<'1>>::Out`;
    /// the reference interns `<T as A<'1>>::Out` alone for `type Out: B`
    /// or a where-clause's `B<'static>`, and nothing of a signature whose
    /// projections are on parameters).
    fn signature_selves(&mut self, types: &[TyId], aliases: &[Region]) {
        let mut stack: Vec<TyId> = types.iter().rev().copied().collect();
        while let Some(t) = stack.pop() {
            let kind = self.out.types.kind(t);
            match kind {
                TyKind::Projection {
                    owner, args, targs, ..
                } => {
                    let q = self.out.types.list(targs).first().copied();
                    if let Some(q) = q
                        && let TyKind::Projection {
                            def: member,
                            owner: q_owner,
                            args: q_args,
                            ..
                        } = self.out.types.kind(q)
                    {
                        self.out.types.substitute(q, aliases);
                        if self.trait_lifetimes(owner) > 0
                            && self.contract_proves(member, q_owner, q_args, owner, args)
                        {
                            self.out.types.substitute(t, aliases);
                        }
                    }
                    stack.extend(self.out.types.list(targs).iter().rev().copied());
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e) => stack.push(e),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend(self.out.types.list(items).iter().rev().copied())
                }
                _ => {}
            }
        }
    }

    /// Whether a contract of associated type `member` of trait `owner`
    /// (its result bounds, its trait's header where-clauses on its formal
    /// projection) is a bound on trait `goal` whose lifetimes under the
    /// projection's `args` are `goal_args`.
    fn contract_proves(
        &self,
        member: u32,
        owner: u32,
        args: super::ty::List,
        goal: u32,
        goal_args: super::ty::List,
    ) -> bool {
        let regions: Vec<Region> = self
            .out
            .types
            .list(args)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        let want = self.out.types.list(goal_args);
        let matches = |t: &TraitRef| {
            t.def == goal
                && self
                    .instantiate_regions(t.args, Some(&regions))
                    .iter()
                    .map(|r| r.raw())
                    .eq(want.iter().copied())
        };
        let results = self
            .out
            .assoc
            .results
            .get(&member)
            .map_or(&[][..], Vec::as_slice);
        if results
            .iter()
            .any(|b| matches!(b.bound, ResultKind::Pred(Bound::Trait(ref t)) if matches(t)))
        {
            return true;
        }
        let formal = self.out.def_ty[member as usize];
        self.out
            .traits
            .preds_of(owner)
            .iter()
            .any(|p| self.out.types.list(p.tref.targs).first() == Some(&formal) && matches(&p.tref))
    }

    /// Every contract of trait `trait_def`: its associated types' result
    /// bounds, then its header where-clauses on other subjects than
    /// `Self` (trait bounds, then outlives).
    fn contracts_of(&mut self, trait_def: u32) -> Vec<(TyId, ContractBound)> {
        let mut out = self.member_contracts(trait_def);
        out.extend(self.header_contracts(trait_def));
        out
    }

    /// Trait `trait_def`'s associated types with a result contract (an
    /// outlives, trait or equality bound), in declaration order.
    pub(super) fn contracted_members(&self, trait_def: u32) -> Vec<u32> {
        let Some(&decl) = self.out.traits.of_def.get(&trait_def) else {
            return Vec::new();
        };
        let contracted = |b: &super::assoc_view::ResultBound| {
            matches!(
                b.bound,
                ResultKind::Pred(Bound::Outlives(_) | Bound::Trait(_)) | ResultKind::Equal(_)
            )
        };
        let decls = &self.out.traits.decls[decl as usize].assoc;
        decls
            .iter()
            .copied()
            .filter(|a| {
                self.out
                    .assoc
                    .results
                    .get(a)
                    .is_some_and(|bs| bs.iter().any(contracted))
            })
            .collect()
    }

    /// Trait `trait_def`'s associated types' result bounds, in declaration
    /// order.
    fn member_contracts(&self, trait_def: u32) -> Vec<(TyId, ContractBound)> {
        let Some(&decl) = self.out.traits.of_def.get(&trait_def) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for &assoc in &self.out.traits.decls[decl as usize].assoc {
            for b in self
                .out
                .assoc
                .results
                .get(&assoc)
                .map_or(&[][..], Vec::as_slice)
            {
                let bound = match b.bound {
                    ResultKind::Pred(Bound::Outlives(r)) => ContractBound::Outlives(r),
                    ResultKind::Pred(Bound::Trait(t)) => ContractBound::Trait(t),
                    ResultKind::Equal(v) => ContractBound::Equal(v),
                    ResultKind::Pred(_) => continue,
                };
                out.push((b.subject, bound));
            }
        }
        out
    }

    /// Trait `trait_def`'s header where-clauses on subjects other than its
    /// `Self`: trait bounds, then outlives.
    fn header_contracts(&mut self, trait_def: u32) -> Vec<(TyId, ContractBound)> {
        let Some(&decl) = self.out.traits.of_def.get(&trait_def) else {
            return Vec::new();
        };
        let self_term = self.out.traits.decls[decl as usize].self_term;
        let mut out = Vec::new();
        for p in self.out.traits.preds_of(trait_def) {
            let Some(&subject) = self.out.types.list(p.tref.targs).first() else {
                continue;
            };
            if subject == self_term || self.out.traits.is_equality(p.tref.def) {
                continue;
            }
            out.push((subject, ContractBound::Trait(p.tref)));
        }
        for p in self.owner_outlives(trait_def) {
            if let Subject::Type(subject) = p.subject
                && subject != self_term
                && matches!(self.out.types.kind(subject), TyKind::Projection { .. })
            {
                out.push((subject, ContractBound::Outlives(p.bound)));
            }
        }
        out
    }

    /// Whether a contract is quantified (it names its binder's own
    /// lifetimes): no trait or impl probe interns it.
    fn quantified_contract(&self, subject: TyId, bound: &ContractBound) -> bool {
        let types = &self.out.types;
        match *bound {
            ContractBound::Trait(r) => super::quantified::ref_has_local(types, &r),
            ContractBound::Equal(v) => {
                super::quantified::has_local(types, subject)
                    || super::quantified::has_local(types, v)
            }
            ContractBound::Outlives(_) => false,
        }
    }

    /// Whether a contract's bound names its trait's lifetimes: an
    /// equality's through its projection's trait arguments too
    /// (`canonical-queries/result-equality`: `Out: A<'a, Out = u8>`).
    fn names_lifetimes(&self, subject: TyId, bound: &ContractBound) -> bool {
        let types = &self.out.types;
        let depth0 = |r: Region| r.as_bound().is_some_and(|(d, _)| d == 0);
        match *bound {
            ContractBound::Outlives(r) => depth0(r),
            ContractBound::Trait(t) => {
                types
                    .list(t.args)
                    .iter()
                    .any(|&raw| depth0(Region::from_raw(raw)))
                    || types
                        .list(t.targs)
                        .iter()
                        .skip(1)
                        .any(|&a| declproof::escapes(types, a, 1))
            }
            ContractBound::Equal(v) => {
                declproof::escapes(types, v, 1)
                    || matches!(types.kind(subject), TyKind::Projection { args, .. } if types.list(args).iter().any(|&raw| depth0(Region::from_raw(raw))))
            }
        }
    }
}

impl super::body::Body<'_, '_> {
    /// [`Cx::contracts_under`] of the body's listed assumptions
    /// ([`Cx::direct_assumptions`]) under its universal aliases, in
    /// order, its second step's built-in header
    /// where-clauses alone: the rest ran under `'1..'k` before the
    /// impls' requirement goals ([`Cx::function_contracts`]; `loop123/k15`:
    /// `where Self::Out: Copy` interns `<T as A<'2, '3>>::Out` under an
    /// annotation's `'1`, `k16`'s `where Self::Out: 'b` and `k17`'s nested
    /// projection nothing).
    pub(super) fn contract_instances(&mut self) {
        if !self.cx.semantics || self.aliases.is_empty() {
            return;
        }
        let env = self.cx.direct_assumptions(self.def);
        let aliases = self.aliases.clone();
        self.cx.contracts_under(&env, &aliases, Selves::Body);
    }
}

impl super::body::Body<'_, '_> {
    /// Records the semantic view's path `node` to function `def` (not a
    /// trait member) at type arguments `targs` and its lifetimes' regions
    /// `early`: its listed predicates are proved at its call
    /// ([`Body::listed_proofs`]).
    pub(super) fn listed_use(
        &mut self,
        node: NodeId,
        def: u32,
        targs: &[T],
        early: Option<&[Region]>,
    ) {
        // A function whose header elaboration never ran (elided
        // lifetimes) has no listed set: its paths keep their header
        // contracts' proofs (twelfth audit, `review125/elided_r11`: `fn
        // u0<'a, T: A<'a>>(_x: T::Out, _y: &u8)`'s `type-outlives` row).
        if !self.cx.semantics || !self.cx.assoc_wheres.listed.contains_key(&def) {
            return;
        }
        self.sem.plain_paths.insert(node.index(), ());
        if self
            .cx
            .assoc_wheres
            .listed
            .get(&def)
            .is_some_and(|l| !l.is_empty())
        {
            self.sem.listed_uses.insert(
                node.index(),
                (def, targs.to_vec(), early.unwrap_or_default().to_vec()),
            );
        }
    }

    /// A function path `node` no call applies (a function item value,
    /// `let _ = [use_it::<u8>];`) whose listed predicates did not prove
    /// at the path ([`Body::listed_at_path`]) keeps its header contracts'
    /// proofs and its signature's completion at its quantified proof,
    /// as before the listed proofs (twelfth audit, `review125/value_u09`).
    pub(super) fn listed_value(&mut self, node: NodeId) {
        if !self.cx.semantics || self.sem.callee == Some(node.index()) {
            return;
        }
        if self.sem.listed_uses.remove(&node.index()).is_some() {
            self.sem.plain_paths.remove(&node.index());
        }
    }

    /// Proves path `node`'s listed predicates ([`Body::listed_proofs`])
    /// at once when its type arguments are closed and its callee's item
    /// type `item` has a signature naming no projection: before that
    /// signature is instantiated (`loop123/w1`: `<u8 as A0<'1>>::Out`,
    /// `&'2 u8`, `&'1 u8`, then `fn(u8)`; `o1`: then `fn(&'1 u8)`). Its
    /// outlives rows are returned, recorded after the path's written
    /// ones ([`Body::use_outlives`]; `o4`: `T: 'a`'s first).
    pub(super) fn listed_at_path(
        &mut self,
        node: NodeId,
        item: TyId,
    ) -> super::TResult<Vec<(NodeId, T, Region)>> {
        let Some((_, targs, _)) = self.sem.listed_uses.get(&node.index()) else {
            return Ok(Vec::new());
        };
        let targs = targs.clone();
        if targs.iter().any(|&t| self.has_vars(t)) {
            return Ok(Vec::new());
        }
        if let TyKind::FnItem { sig, .. } = self.cx.out.types.kind(item)
            && self.cx.out.types.has_projections(sig)
        {
            return Ok(Vec::new());
        }
        let at = self.sem.use_outlives.len();
        self.listed_proofs(node, false)?;
        Ok(self.sem.use_outlives.split_off(at))
    }

    /// The semantic view's proofs, at the call of path `head`, of its
    /// callee's listed built-in and outlives predicates on projections
    /// (written or implied by its bounds' traits), in listed order once
    /// its type arguments are known: after its signature's projections
    /// are normalized, else (`late`) after the arguments. Each subject
    /// is instantiated once, in order, then all are proved at the path
    /// as an annotation's ([`Body::site_proof_at`]: an `inference`
    /// region per impl lifetime; `loop123/w2`: `<u8 as A0<'4>>::Out`,
    /// `<u8 as A1<'4>>::Out`, then `&'5 u8`, `&'4 u8`, `&'6 u8`); an
    /// outlives one then requires its normal form to outlive the bound,
    /// as a written one of the use does (`loop123/c1`: `<u8 as A<'1,
    /// '2>>::Out`, `&'4 u8`, `&'2 u8`, then `&'2 u8: '2`; `c7`: both
    /// signature projections' quantified proofs first; `c9`: after the
    /// arguments decided `T`; `header-nested-lifetime`: none for `T:
    /// A<'a>` whose `A` lists none).
    pub(super) fn listed_proofs(&mut self, head: NodeId, late: bool) -> super::TResult<()> {
        let Some((def, targs, regions)) = self.sem.listed_uses.get(&head.index()).cloned() else {
            return Ok(());
        };
        let open = targs.iter().any(|&t| self.has_vars(t));
        if open && !late {
            return Ok(());
        }
        self.sem.listed_uses.remove(&head.index());
        let sig = self.sem.listed_sigs.remove(&head.index());
        let listed = match open {
            true => Vec::new().into(),
            false => self
                .cx
                .assoc_wheres
                .listed
                .get(&def)
                .cloned()
                .unwrap_or_else(|| Vec::new().into()),
        };
        let written: Vec<super::Predicate> = self.cx.out.generics_of(def).1.to_vec();
        let mut proved: Vec<(TyId, T)> = Vec::new();
        let mut rows: Vec<(NodeId, T, Region)> = Vec::new();
        for &(subject, bound) in listed.iter() {
            // A written outlives predicate is its use's
            // ([`Body::use_outlives`]; `inherited-explicit`: `T::Out:
            // 'static` also implied by `T: A`).
            if let Bound::Outlives(r) = bound
                && written
                    .iter()
                    .any(|p| p.subject == Subject::Type(subject) && p.bound == r)
            {
                continue;
            }
            let subject = match regions.is_empty() {
                true => subject,
                false => self.cx.out.types.subst(
                    subject,
                    Subst {
                        regions: Some(&regions),
                        types: &[],
                    },
                ),
            };
            if declproof::escapes(&self.cx.out.types, subject, 1) {
                continue;
            }
            let t = match proved.iter().find(|&&(s, _)| s == subject) {
                Some(&(_, t)) => t,
                None => {
                    let t = self
                        .inf
                        .instantiate(&mut self.cx.out.types, subject, &targs);
                    proved.push((subject, t));
                    t
                }
            };
            if let Bound::Outlives(r) = bound {
                let shorter = match r.as_bound() {
                    Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
                    _ => r,
                };
                rows.push((head, t, shorter));
            }
        }
        if !proved.is_empty() {
            let outer = self.sem.proof_site.replace(head);
            let each = std::mem::replace(&mut self.sem.site_each, true);
            let done = self.normalize_projections();
            self.sem.site_each = each;
            self.sem.proof_site = outer;
            done?;
        }
        self.sem.use_outlives.append(&mut rows);
        if let Some(sig) = sig {
            let _ = self.complete(sig);
        }
        Ok(())
    }
}

/// [`Cx::contracts_under`]'s second step: the assumptions' header
/// where-clauses with the nested projections of these types (`Some`) or
/// without (`None`), or a body's built-in where-clauses alone
/// ([`Body::contract_instances`]).
#[derive(Clone, Copy)]
pub(super) enum Selves<'a> {
    Types(Option<&'a [TyId]>),
    Body,
}

impl Cx<'_> {
    /// Instantiates the contracts of the assumptions of `env` (over
    /// lifetimes `aliases` stand for) at a generic body's start: the
    /// traits they reach ([`Cx::intern_reached`]), then each assumption's
    /// header outlives where-clauses under its `Self`, then the nested
    /// projections of `selves` ([`Cx::signature_selves`]), then the
    /// reached traits' deferred impl views
    /// (`result-contracts/header-second-lifetime`: `<Self as A<'1,
    /// '2>>::Out`, `<T as A<'1, '2>>::Out`, `<u8 as A<'^0, '^1>>::Out`).
    ///
    /// Without `selves` (a body whose normalized signature names no
    /// projection) only the first step runs
    /// (`canonical-queries/result-equality`: no `<T as A<'1>>::Out`).
    fn contracts_under(&mut self, env: &[TraitRef], aliases: &[Region], selves: Selves<'_>) {
        let alias = |r: Region| alias_of(aliases, r);
        let mut roots: Vec<(TraitRef, Vec<Region>)> = Vec::new();
        for r in env {
            if self.out.traits.is_equality(r.def) {
                continue;
            }
            let regions: Vec<Region> = self
                .out
                .types
                .list(r.args)
                .iter()
                .map(|&raw| alias(Region::from_raw(raw)))
                .collect();
            if regions.iter().any(|r| r.as_var().is_some()) {
                roots.push((*r, regions));
            }
        }
        let mut done = Reached::default();
        for (r, _) in &roots {
            self.contract_reach(r.def, &mut done);
        }
        self.intern_reached(&mut done);
        let outlives = matches!(selves, Selves::Types(_));
        for (r, regions) in &roots {
            self.header_selves(*r, regions, aliases, outlives);
        }
        if let Selves::Types(Some(types)) = selves {
            self.signature_selves(types, aliases);
        }
        for t in done.list {
            self.drain_deferred_views(t);
        }
    }

    /// The semantic view's function contracts, after the impls' member
    /// checks and before their requirement goals: each function with a
    /// body, in definition order, has the second step of
    /// [`Cx::contracts_under`] its body's universal aliases would take,
    /// under `'1..'k` for its lifetimes whatever its body numbers them
    /// (`loop123/k1`: `<T as A<'1, '2>>::Out` before the impl's `<u8 as
    /// A<'^0, '^1>>::Out`, though the body's aliases are `'2`, `'3`
    /// after an annotation's `'1`; `loop122/nest_f12`, `nest_f13`).
    pub(super) fn function_contracts(&mut self) {
        if !self.semantics {
            return;
        }
        for def in self.k.own_defs() {
            let d = &self.k.defs[def as usize];
            if d.file == super::NONE
                || d.kind != DefKind::Function
                || self.k.foreign.contains_key(&def)
                || !self.has_body(def)
            {
                continue;
            }
            let count = self.out.generics_of(def).0.len() as u32;
            let item_ty = self.out.def_ty[def as usize];
            if count == 0 || item_ty == super::NONE {
                continue;
            }
            // Its listed assumptions alone: a trait's where-clause or a
            // member's bound on a projection is no root (`loop123/n4`,
            // `n7`, `n8`: nothing for `T: A<'a>` whose `A` has `where
            // Self::Out: B<'a>`; `n6`: a written `T::Out: B<'a>` is).
            // Their result contracts (which name no lifetime the roots
            // do not) are closed only to normalize a projected signature,
            // one level as its declaration's probes close them (PA20 loop
            // 124 `x1`: no `<T as A<'^0>>::Out` for `fn f<'a, T:
            // A<'a>>(x: &'a T)` with `type Out: B<'a>`; `r3`: no `<<T as
            // A<'^1>>::Out as A<'^1>>::Out` for `type Out: A<'a>`).
            let env = self.direct_assumptions(def);
            if !self.names_own_lifetimes(def, &env) {
                continue;
            }
            let signature = super::elab::signature_of(&self.out.types, item_ty);
            let normal = match self.out.types.has_projections(signature) {
                true => {
                    let closed = self.close_results_to(env.clone(), 1);
                    self.normalize_keeping(signature, &closed)
                }
                false => signature,
            };
            let selves: Option<Vec<TyId>> = match self.out.types.kind(normal) {
                TyKind::Function { params, result, .. }
                    if self.out.types.has_projections(normal) =>
                {
                    Some(
                        self.out
                            .types
                            .list(params)
                            .iter()
                            .copied()
                            .chain([result])
                            .collect(),
                    )
                }
                _ => None,
            };
            let aliases: Vec<Region> = (1..=count).map(Region::var).collect();
            self.contracts_under(&env, &aliases, Selves::Types(selves.as_deref()));
        }
    }

    /// Whether function `def`'s assumptions `env` (or its composite
    /// built-in bounds) name its lifetimes: its body has universal
    /// aliases from its start ([`Body::universal_aliases`]).
    pub(super) fn names_own_lifetimes(&self, def: u32, env: &[TraitRef]) -> bool {
        let types = &self.out.types;
        env.iter().any(|r| {
            // A quantified predicate's own lifetimes are not the item's.
            types.list(r.args).iter().any(|&raw| {
                Region::from_raw(raw)
                    .as_bound()
                    .is_some_and(|(d, _)| d < super::quantified::QDEPTH)
            }) || types
                .list(r.targs)
                .iter()
                .any(|&t| declproof::escapes(types, t, 1))
        }) || self.out.records.fn_bounds.get(&def).is_some_and(|bounds| {
            bounds
                .iter()
                .any(|&(t, _)| declproof::escapes_deep(types, t, 1))
        })
    }

    /// The semantic view's contracts at a use of function `def` whose
    /// early lifetimes are `regions` (the use's), before its item: those
    /// of its trait predicates, then of its declared signature's
    /// projections, under its lifetimes alone (its type arguments are
    /// not known yet; `result-contracts/member-concrete-conditional-
    /// valid`: `<Self as A<'1>>::Out` for `use_it`'s `<(T,) as
    /// A<'a>>::Out`).
    pub(super) fn use_contracts(&mut self, def: u32, regions: &[Region]) {
        if !self.semantics {
            return;
        }
        let early: Vec<bool> = self
            .out
            .generics_of(def)
            .0
            .iter()
            .map(|p| p.early)
            .collect();
        let mut given = regions.iter().copied();
        let subst: Vec<Region> = early
            .iter()
            .map(|&e| {
                if e {
                    given.next().unwrap_or(Region::STATIC)
                } else {
                    Region::STATIC
                }
            })
            .collect();
        let mut trefs: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let declared = self
            .out
            .assoc
            .declared_fns
            .get(&def)
            .copied()
            .unwrap_or(super::NONE);
        if declared != super::NONE && self.out.types.has_projections(declared) {
            let mut stack = vec![declared];
            while let Some(t) = stack.pop() {
                let types = &self.out.types;
                match types.kind(t) {
                    TyKind::Projection {
                        owner, args, targs, ..
                    } => {
                        trefs.push(TraitRef {
                            def: owner,
                            args,
                            targs,
                        });
                        stack.extend(types.list(targs).iter().rev().copied());
                    }
                    TyKind::FnItem { sig, .. } => stack.push(sig),
                    TyKind::Function { params, result, .. } => {
                        stack.push(result);
                        stack.extend(types.list(params).iter().rev().copied());
                    }
                    TyKind::Reference { referent: e, .. }
                    | TyKind::Pointer { pointee: e, .. }
                    | TyKind::Slice(e) => stack.push(e),
                    TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                    TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                        stack.extend(types.list(items).iter().rev().copied())
                    }
                    _ => {}
                }
            }
        }
        let mut done = Reached::default();
        for r in trefs {
            if self.out.traits.is_equality(r.def) {
                continue;
            }
            let rs: Vec<Region> = self
                .out
                .types
                .list(r.args)
                .iter()
                .map(|&raw| alias_of(&subst, Region::from_raw(raw)))
                .collect();
            if !rs.iter().any(|r| r.as_var().is_some()) || rs.iter().any(|r| r.as_bound().is_some())
            {
                continue;
            }
            self.contract_reach(r.def, &mut done);
        }
        self.intern_reached(&mut done);
        for t in done.list {
            self.drain_deferred_views(t);
        }
    }

    /// The semantic view's trait checks, before any impl's: each trait
    /// with lifetimes, in declaration order, interns the subjects of its
    /// predicates on subjects other than `Self` (its header where-clauses
    /// of every kind, its members' trait and lifetime bounds; a member's
    /// built-in bound is no predicate) under its own lifetimes `'1..'k`,
    /// an equality's value after its subject.
    pub(super) fn trait_probes(&mut self) {
        if !self.semantics {
            return;
        }
        let mut traits: Vec<u32> = self
            .out
            .traits
            .decls
            .iter()
            .filter(|d| d.lifetimes > 0)
            .map(|d| d.def)
            .collect();
        traits.sort_unstable();
        for t in traits {
            let mut templates: Vec<TyId> = Vec::new();
            for (subject, bound) in self.contracts_of(t) {
                // A quantified bound probes nothing (PA21 `result-captured-
                // owner`: `type Item: for<'a> A<'a, Out = (&'a u8, &'x
                // u8)>` interns no `<Self as Family<'1>>::Item`; probe
                // student.tests/pa21/semantic/captured-trait.rs).
                if self.quantified_contract(subject, &bound) {
                    continue;
                }
                templates.push(subject);
                if let ContractBound::Equal(v) = bound {
                    templates.push(v);
                }
            }
            for &(_, subject, bound) in self.assoc_wheres(t).iter() {
                if matches!(bound, Bound::Copy | Bound::Clone | Bound::Sized) {
                    templates.push(subject);
                }
            }
            // Then its implied predicates' (`loop123/a5`, `a10`).
            if let Some(implied) = self.assoc_wheres.elaborated.get(&t) {
                templates.extend_from_slice(implied);
            }
            if templates.is_empty() {
                continue;
            }
            let own: Vec<Region> = (1..=self.trait_lifetimes(t)).map(Region::var).collect();
            for template in templates {
                self.out.types.subst(
                    template,
                    Subst {
                        regions: Some(&own),
                        types: &[],
                    },
                );
            }
        }
    }

    /// The semantic view's contract probes at trait impl `at`'s check
    /// (before its members map) when its trait and the impl have
    /// lifetimes and the trait's member contracts prove a trait or an
    /// equality naming them: the probes under the trait's own lifetimes
    /// in declaration order (`impl<'b, 'a> A<'a>` probes under `'1`), then
    /// the trait's deferred outlives subjects. A trait whose member
    /// contracts are outlives bounds alone probes nothing at its impls
    /// (`<Self as B<'1>>::Out` only under `A`'s `type Out: B<'a>`).
    pub(super) fn impl_probes(&mut self, at: u32) {
        let (tref, count) = {
            let i = &self.out.traits.impls[at as usize];
            (i.tref, i.lifetimes)
        };
        let lifetimes = self.trait_lifetimes(tref.def);
        if !self.semantics || count == 0 || lifetimes == 0 {
            return;
        }
        // Not a quantified one's (PA21 `result-captured-owner`).
        let proves = self.member_contracts(tref.def).iter().any(|(subject, b)| {
            !matches!(b, ContractBound::Outlives(_))
                && self.names_lifetimes(*subject, b)
                && !self.quantified_contract(*subject, b)
        });
        if proves {
            let mut done = Reached::default();
            self.contract_reach(tref.def, &mut done);
            self.intern_reached(&mut done);
            self.drain_deferred_views(tref.def);
        }
    }

    /// The semantic view's conformance of trait impl `at` whose trait and
    /// impl have lifetimes, at its result-bound check (every impl
    /// indexed: `<u8 as A<'1>>::Out` normalizes through a later `impl
    /// B<'a> for u16`), under `'1..'k` for its lifetimes: the impl's
    /// member equality views, then each member bound on the declaration's
    /// projection proved of the definition, the selections' fresh regions
    /// counting from `k`: a trait bound selects its impl (its header
    /// under fresh regions), an equality interns its subject, projection
    /// and value, then its normal form (`equations/lifetime-result`: `<u8
    /// as A<'1>>::Out`, `<<u8 as A<'1>>::Out as B<'1>>::Out`, `&'4 u8`).
    pub(super) fn impl_conformance(&mut self, at: u32) {
        let (tref, count) = {
            let i = &self.out.traits.impls[at as usize];
            (i.tref, i.lifetimes)
        };
        if !self.semantics || !self.conforms_with_lifetimes(at) {
            return;
        }
        let aliases: Vec<Region> = (1..=count).map(Region::var).collect();
        let regions: Vec<Region> = self
            .out
            .types
            .list(tref.args)
            .iter()
            .map(|&raw| alias_of(&aliases, Region::from_raw(raw)))
            .collect();
        let assoc = self.out.traits.impls[at as usize].assoc.clone();
        // Without trait lifetimes the impl's own check lists its
        // equalities ([`Cx::impl_bound_views`]) and its other bounds list
        // nothing.
        let lent = self.trait_lifetimes(tref.def) > 0;
        if lent {
            for &(decl, own) in &assoc {
                self.member_bound_views(at, decl, own);
            }
        }
        let impl_args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        // The header's types intern under the aliases only once a member
        // bound needs them (`e5`: no `&'2 u16` at `impl<'a, 'b> B<'a> for
        // &'b u16`).
        let mut targs: Vec<TyId> = Vec::new();
        let mut counter = count;
        for (decl, own) in assoc {
            let Some(&defined) = self.out.traits.assoc_ty.get(&own) else {
                continue;
            };
            let own_projection = self.out.def_ty[decl as usize];
            // Its quantified bounds' canonical instances first.
            let item_regions = self.instantiate_regions(tref.args, None);
            self.result_instances(decl, defined, (&impl_args, &item_regions));
            let preds: Vec<super::traits::TraitPred> = self.out.traits.preds_of(decl).to_vec();
            for super::traits::TraitPred {
                tref: p,
                file,
                node,
            } in preds
            {
                if self.out.types.list(p.targs).first() != Some(&own_projection) {
                    continue;
                }
                if self.quantified_member_proof(at, (file, node, p), defined, &mut counter) || !lent
                {
                    continue;
                }
                // A trait bound without other type arguments substitutes
                // nothing into the header (PA20 loop 124 `z1`..`z4`: no
                // `&'2 T` for `type Value: A<'a>` at `impl<'a, 'b, T:
                // A<'a>> P<'a> for &'b T`).
                let header =
                    self.out.traits.is_equality(p.def) || self.out.types.list(p.targs).len() > 1;
                if targs.is_empty() && header {
                    let items: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
                    targs = items
                        .into_iter()
                        .map(|t| self.out.types.substitute(t, &aliases))
                        .collect();
                }
                let s = Subst {
                    regions: Some(&regions),
                    types: &targs,
                };
                if self.out.traits.is_equality(p.def) {
                    self.intern_equality_instance(p, &targs, Some(&regions));
                    let mut inputs: Vec<TyId> = self.out.types.list(p.targs).to_vec();
                    inputs.pop();
                    let inputs: Vec<TyId> = inputs
                        .into_iter()
                        .map(|t| self.out.types.subst(t, s))
                        .collect();
                    let raws: Vec<u32> = self
                        .instantiate_regions(p.args, Some(&regions))
                        .iter()
                        .map(|r| r.raw())
                        .collect();
                    let owner = self.assoc_of_trait(p.def);
                    let (args, list) = (
                        self.out.types.intern_list(&raws),
                        self.out.types.intern_list(&inputs),
                    );
                    let projection = self.out.types.intern(TyKind::Projection {
                        def: p.def,
                        owner,
                        args,
                        targs: list,
                    });
                    // Its projection's normal form, then its value's (PA26
                    // loop 157 `an2`: `&'5 [T]`, `&'5 T` for `Item =
                    // Self::Item` at `impl<'a, T> IntoTr for &'a [T]`).
                    let value = self
                        .out
                        .types
                        .list(p.targs)
                        .last()
                        .copied()
                        .unwrap_or(super::NONE);
                    let value = match value == super::NONE {
                        true => value,
                        false => self.out.types.subst(value, s),
                    };
                    // A declaration probe: its goals naming type parameters
                    // open every candidate of their heads ([`Typed::open_header`];
                    // PA26 loop 157: `&'3 [T; N]`, then `&'3 mut I` through
                    // the blanket impl, for `<&'1 [T] as IntoIterator>::IntoIter`).
                    let base = self.out.fresh_base.replace(counter);
                    let open = std::mem::replace(&mut self.out.open_candidates, true);
                    self.normalize_keeping(projection, &[]);
                    if value != super::NONE && self.out.types.has_projections(value) {
                        self.normalize_keeping(value, &[]);
                    }
                    self.out.open_candidates = open;
                    counter = std::mem::replace(&mut self.out.fresh_base, base).unwrap_or(counter);
                } else if self.out.traits.of_def.contains_key(&p.def) {
                    let definition = self.out.types.substitute(defined, &aliases);
                    let rest: Vec<TyId> = self
                        .out
                        .types
                        .list(p.targs)
                        .iter()
                        .skip(1)
                        .copied()
                        .collect();
                    let mut goal = vec![definition];
                    goal.extend(rest.into_iter().map(|t| self.out.types.subst(t, s)));
                    self.fresh_header(p.def, &goal, &mut counter);
                }
            }
        }
    }

    /// The semantic view's proof of member bound `p` (sourced at `(file,
    /// node)`) of trait impl `at`'s definition `defined` when quantified,
    /// at the impl's conformance under `'1..'k` for its `k` lifetimes
    /// (an impl with lifetimes, whatever its trait's; PA21
    /// `result-captured-owner`, probes student.tests/pa21/semantic/
    /// captured-impl*.rs): a trait bound's row over the definition under
    /// them, then its selection's fresh regions after `counter` and the
    /// binder's; an equality's rows under them ([`Cx::quantified_conformance`]),
    /// then its opened projection normalized. Whether `p` is quantified.
    pub(super) fn quantified_member_proof(
        &mut self,
        at: u32,
        (file, node, p): (u32, u32, TraitRef),
        defined: TyId,
        counter: &mut u32,
    ) -> bool {
        let key = crate::names::node_key(file, node);
        let Some(&binder) = self.out.traits.quantified.get(&key) else {
            return false;
        };
        let (tref, count) = {
            let i = &self.out.traits.impls[at as usize];
            (i.tref, i.lifetimes)
        };
        let impl_args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        if self.out.traits.is_equality(p.def) {
            let item_regions = self.instantiate_regions(tref.args, None);
            if let Some(opened) =
                self.quantified_conformance(key, binder, (&impl_args, &item_regions), count)
            {
                let base = self.out.fresh_base.replace(*counter);
                self.normalize_keeping(opened, &[]);
                *counter = std::mem::replace(&mut self.out.fresh_base, base).unwrap_or(*counter);
            }
            return true;
        }
        if !self.out.traits.of_def.contains_key(&p.def) {
            return true;
        }
        let aliases: Vec<Region> = (1..=count).map(Region::var).collect();
        let definition = self.out.types.substitute(defined, &aliases);
        self.out
            .quantified_instances
            .push((binder, definition, super::semantic::Bound::Trait(p)));
        *counter += binder;
        let mut goal = vec![definition];
        let rest: Vec<TyId> = self
            .out
            .types
            .list(p.targs)
            .iter()
            .skip(1)
            .copied()
            .collect();
        if !rest.is_empty() {
            let regions: Vec<Region> = self
                .out
                .types
                .list(tref.args)
                .iter()
                .map(|&raw| alias_of(&aliases, Region::from_raw(raw)))
                .collect();
            let targs: Vec<TyId> = impl_args
                .iter()
                .map(|&t| self.out.types.substitute(t, &aliases))
                .collect();
            let s = Subst {
                regions: Some(&regions),
                types: &targs,
            };
            goal.extend(rest.into_iter().map(|t| self.out.types.subst(t, s)));
        }
        self.fresh_header(p.def, &goal, counter);
        true
    }

    /// Whether trait impl `at` has lifetimes: its members' bounds are
    /// viewed at its conformance ([`Cx::impl_conformance`]), whatever its
    /// trait's (PA26 loop 157 `v/d`: `It<'1>`, `It<'2>` for `impl<'a>
    /// IntoTr for &'a u8 { type IntoIter = It<'a>; }` and `type IntoIter:
    /// Tr`).
    pub(super) fn conforms_with_lifetimes(&self, at: u32) -> bool {
        self.out.traits.impls[at as usize].lifetimes > 0
    }

    /// The semantic view's conformance of trait impl `at` to its trait's
    /// where-clauses on its members' projections (`trait A<'a> where
    /// Self::Out: Need`), after their requirement goals interned
    /// `<X as A<'^0>>::Out` ([`Cx::impl_requirement_goals`]): as a member
    /// bound's ([`Cx::impl_conformance`]), under `'1..'k` for the impl's
    /// lifetimes each trait bound proved of the member's definition
    /// selects its impl, its header under fresh regions counting from `k`
    /// (`captured-result-generic`: `&'1 u8`, then `&'2 u8` for `impl<'a>
    /// Need for &'a u8`; a built-in bound selects nothing).
    pub(super) fn header_conformance(&mut self, at: u32) {
        let (tref, count) = {
            let i = &self.out.traits.impls[at as usize];
            (i.tref, i.lifetimes)
        };
        if !self.semantics || count == 0 || self.trait_lifetimes(tref.def) == 0 {
            return;
        }
        let assoc = self.out.traits.impls[at as usize].assoc.clone();
        let mut defined: Vec<(TyId, TyId)> = Vec::new();
        for (decl, own) in assoc {
            if let Some(&d) = self.out.traits.assoc_ty.get(&own) {
                defined.push((self.out.def_ty[decl as usize], d));
            }
        }
        let preds: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(tref.def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let aliases: Vec<Region> = (1..=count).map(Region::var).collect();
        let regions: Vec<Region> = self
            .out
            .types
            .list(tref.args)
            .iter()
            .map(|&raw| alias_of(&aliases, Region::from_raw(raw)))
            .collect();
        let mut targs: Vec<TyId> = Vec::new();
        let mut counter = count;
        for p in preds {
            if self.out.traits.is_equality(p.def) || !self.out.traits.of_def.contains_key(&p.def) {
                continue;
            }
            let subject = self.out.types.list(p.targs).first().copied();
            let Some(&(_, definition)) =
                defined.iter().find(|(formal, _)| Some(*formal) == subject)
            else {
                continue;
            };
            let rest: Vec<TyId> = self
                .out
                .types
                .list(p.targs)
                .iter()
                .skip(1)
                .copied()
                .collect();
            if targs.is_empty() && !rest.is_empty() {
                let items: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
                targs = items
                    .into_iter()
                    .map(|t| self.out.types.substitute(t, &aliases))
                    .collect();
            }
            let s = Subst {
                regions: Some(&regions),
                types: &targs,
            };
            let definition = self.out.types.substitute(definition, &aliases);
            let mut goal = vec![definition];
            goal.extend(rest.into_iter().map(|t| self.out.types.subst(t, s)));
            self.fresh_header(p.def, &goal, &mut counter);
        }
    }

    /// The unique impl of `trait_def` over `goal` (up to regions) proved
    /// under fresh regions after `counter`: its header's types interned
    /// under them, its own type parameters kept, as a candidate opens
    /// ([`Typed::open_header`]; PA26 loop 157 `v/e`: `It<'2, T>` of `impl<'a,
    /// T> Tr for It<'a, T>` for the goal `It<'1, U>`)
    /// ([`Cx::impl_conformance`]).
    fn fresh_header(&mut self, trait_def: u32, goal: &[TyId], counter: &mut u32) {
        let erased: Vec<TyId> = goal
            .iter()
            .map(|&t| self.out.types.erase_regions(t))
            .collect();
        let Some(&self_ty) = erased.first() else {
            return;
        };
        let mut found: Option<(u32, Vec<TyId>)> = None;
        for candidate in self
            .out
            .traits
            .candidates(&self.out.types, trait_def, self_ty)
        {
            let (self_def, header) = {
                let i = &self.out.traits.impls[candidate as usize];
                (i.self_def, i.tref.targs)
            };
            let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
            let mut out = vec![super::NONE; params.len()];
            let templates: Vec<TyId> = self.out.types.list(header).to_vec();
            if templates.len() == erased.len()
                && templates.iter().zip(&erased).all(|(&t, &g)| {
                    super::traits::match_concrete(&mut self.out.types, t, g, &params, &mut out)
                })
            {
                if found.is_some() {
                    return;
                }
                found = Some((candidate, out));
            }
        }
        let Some((imp, _)) = found else {
            return;
        };
        let count = self.out.traits.impls[imp as usize].lifetimes;
        let fresh: Vec<Region> = (*counter + 1..=*counter + count).map(Region::var).collect();
        *counter += count;
        let header: Vec<TyId> = self
            .out
            .types
            .list(self.out.traits.impls[imp as usize].tref.targs)
            .to_vec();
        for t in header {
            if self.out.types.has_regions(t) {
                self.out.types.subst(
                    t,
                    Subst {
                        regions: Some(&fresh),
                        types: &[],
                    },
                );
            }
        }
    }

    /// The semantic view's contracts of trait impl `at`'s assumptions
    /// before its members conform: under `'1..'k` for its lifetimes, as
    /// the reference's conformance does (`overrides/trait-lifetime`:
    /// `<Self as A<'1>>::Out` before the impl method's view), its header's
    /// nested projections last.
    pub(super) fn impl_contracts(&mut self, at: u32) {
        let (self_def, header) = {
            let i = &self.out.traits.impls[at as usize];
            (i.self_def, i.tref.targs)
        };
        if !self.semantics {
            return;
        }
        let count = self.impl_lifetime_count(self_def);
        if count == 0 {
            return;
        }
        let aliases: Vec<Region> = (1..=count).map(Region::var).collect();
        let env = self.assumptions(self_def);
        let header: Vec<TyId> = self.out.types.list(header).to_vec();
        self.contracts_under(&env, &aliases, Selves::Types(Some(&header)));
    }
}

impl Cx<'_> {
    /// The views deferred for trait `trait_def` with lifetimes, at its
    /// first contract instantiation: its impls' member bound views
    /// ([`Cx::member_bound_views`]).
    pub(super) fn drain_deferred_views(&mut self, trait_def: u32) {
        if let Some(members) = self.ready.deferred_members.remove(&trait_def) {
            for (at, decl, own) in members {
                self.member_bound_views(at, decl, own);
            }
        }
    }

    /// Trait impl `at`'s trait's outlives where-clause subjects but `Self`
    /// under the impl's arguments, interned ([`Cx::impl_requirement_goals`]).
    pub(super) fn impl_outlives_subjects(&mut self, at: u32) {
        let tref = self.out.traits.impls[at as usize].tref;
        let args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let regions = self.instantiate_regions(tref.args, None);
        let self_term = self
            .out
            .traits
            .of_def
            .get(&tref.def)
            .map(|&t| self.out.traits.decls[t as usize].self_term);
        for p in self.owner_outlives(tref.def) {
            if let Subject::Type(subject) = p.subject
                && Some(subject) != self_term
            {
                let s = Subst {
                    regions: Some(&regions),
                    types: &args,
                };
                self.out.types.subst(subject, s);
            }
        }
    }
}

/// Region `r` with the item's lifetime `k` (depth 0) as `aliases[k]`.
fn alias_of(aliases: &[Region], r: Region) -> Region {
    match r.as_bound() {
        Some((0, k)) => aliases.get(k as usize).copied().unwrap_or(r),
        _ => r,
    }
}

/// A contract's bound.
#[derive(Clone, Copy, Debug)]
enum ContractBound {
    Outlives(Region),
    Trait(TraitRef),
    Equal(TyId),
}

impl super::body::Body<'_, '_> {
    /// The semantic view's proofs at trait member path `node` (item
    /// `item` over its trait's arguments `targs`, `Self` first) of its
    /// trait's built-in where-clauses on projection subjects (`where
    /// Self::Out: Copy`), instantiated under the item's trait lifetimes:
    /// a subject the instantiated signature brought (`brought..`) is
    /// proved again after its quantified proof ([`Body::member_where_again`];
    /// `loop103/p_i1`, `inherited-lifetime`: `&'3 u8` after the proof's
    /// `&'2 u8`, `&'1 u8`), another at once at the path as an annotation's
    /// (`p_i5`, `p_i7`: `1 = 1`, `1 = 2`). Nothing while a member's
    /// arguments are open.
    pub(super) fn member_where_proofs(
        &mut self,
        node: NodeId,
        def: u32,
        item: TyId,
        targs: &[T],
        brought: usize,
    ) {
        if !self.cx.semantics || self.inf.probing() {
            return;
        }
        let Some((trait_def, count)) = self
            .cx
            .out
            .traits
            .trait_of_member(def)
            .map(|d| (d.def, d.lifetimes as usize))
        else {
            return;
        };
        let subjects: Vec<TyId> = self
            .cx
            .assoc_wheres(trait_def)
            .iter()
            .filter(|&&(_, _, b)| matches!(b, Bound::Copy | Bound::Clone | Bound::Sized))
            .map(|&(_, subject, _)| subject)
            .collect();
        if subjects.is_empty() {
            return;
        }
        let TyKind::FnItem { args, .. } = self.cx.out.types.kind(item) else {
            return;
        };
        let own = self.cx.params_of(trait_def).len();
        let Some(closed) = targs
            .iter()
            .take(own)
            .map(|&t| self.complete(t))
            .collect::<Option<Vec<TyId>>>()
        else {
            return;
        };
        let regions: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .take(count)
            .map(|&r| Region::from_raw(r))
            .collect();
        let mut seen: Vec<TyId> = Vec::with_capacity(subjects.len());
        for subject in subjects {
            let t = self.cx.out.types.subst(
                subject,
                Subst {
                    regions: Some(&regions),
                    types: &closed,
                },
            );
            if seen.contains(&t) || !self.cx.out.types.has_projections(t) {
                continue;
            }
            seen.push(t);
            if self.brought_projection(brought, t) {
                self.sem
                    .member_wheres
                    .entry(node.index())
                    .or_default()
                    .push(t);
                continue;
            }
            let first = self.inf.projections.len();
            self.inf.instantiate(&mut self.cx.out.types, t, &[]);
            let outer = self.sem.proof_site.replace(node);
            for at in first..self.inf.projections.len() {
                if self.settle_projection(at as u32, true).is_err() {
                    break;
                }
            }
            self.sem.proof_site = outer;
        }
    }

    /// Whether projection type `t` is one of the projections from
    /// `brought` on, its arguments known.
    fn brought_projection(&mut self, brought: usize, t: TyId) -> bool {
        let TyKind::Projection {
            def, args, targs, ..
        } = self.cx.out.types.kind(t)
        else {
            return false;
        };
        let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        for at in brought..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            if p.def != def || p.args != args || p.targs.len() != items.len() {
                continue;
            }
            let vars = p.targs.clone();
            if vars
                .into_iter()
                .zip(&items)
                .all(|(v, &i)| self.complete(v) == Some(i))
            {
                return true;
            }
        }
        false
    }
}
