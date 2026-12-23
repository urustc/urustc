//! The generic-semantics view's callable bounds (PA21 `scoped-lookup`,
//! `callable-bound-item`): the reference lists `F: FnMut(&u8) -> R` as
//! the library traits' quantified predicates, where the typer keeps a
//! callable bound's signature ([`super::callable`]).
//!
//! Reference probes (`/tmp/l132/C/p/a*.rs`, `b*.rs`, `c*.rs`):
//!
//! - once the source names a callable trait, its records come first:
//!   `FnOnce`'s `Self`, `Args` and `<Self as FnOnce<Args>>::Output`,
//!   then `FnMut`'s and `Fn`'s `Self` and `Args` (the definitions' and
//!   parameters' rows, `Args` listed as its trait's parameter 0);
//! - a bound `K(I..) -> R` interns, where its owner's header lowers its
//!   bounds, its inputs and output (elided lifetimes the binder's own),
//!   the tuple `(I..,)` and `<F as FnOnce<(I..,)>>::Output`;
//! - it lists as quantified predicates (always, even without regions):
//!   `F: K<(I..,)>` at the bound, `Output == R` at its path, then by
//!   elaboration the supertraits (`Fn: FnMut: FnOnce`) and `Output:
//!   Sized` at the bound;
//! - after the constructors' types, each bound with regions is
//!   instantiated three times with the owner's next inference regions
//!   (the third with its projection).

use super::Cx;
use super::elab::{Lower, Mode};
use super::infer::{T, View};
use super::semantic::{Arg, Bound, Param, Pred};
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind};
use crate::names::{DefKind, NONE, node_key};
use crate::syntax::{Kind, NodeId};

/// The callable traits' view records: the first trait's definition
/// (`Fn`; `FnMut` and `FnOnce` follow three apart), each kind's `Self`
/// and `Args` types, and `FnOnce::Output`'s identity projection.
#[derive(Clone, Copy, Debug)]
pub struct FnRecords {
    pub first: u32,
    pub selfs: [TyId; 3],
    pub args: [TyId; 3],
    pub output: TyId,
}

impl FnRecords {
    /// The trait definition of callable kind `kind`.
    pub fn trait_of(&self, kind: u8) -> u32 {
        self.first + 3 * u32::from(kind)
    }

    /// `FnOnce::Output`'s definition.
    pub fn output_def(&self) -> u32 {
        self.trait_of(2) + 3
    }
}

/// One callable bound's view: its kind, subject, arguments tuple,
/// output, `Output` projection, binder region count and path node (the
/// equality row's source).
#[derive(Clone, Copy, Debug)]
pub struct CallableView {
    pub kind: u8,
    pub subject: TyId,
    pub tuple: TyId,
    pub output: TyId,
    pub proj: TyId,
    pub count: u32,
    pub path: u32,
}

impl Cx<'_> {
    /// Interns the callable traits' records first, when the generic
    /// view lists them (the source named one).
    pub(super) fn declare_fn_records(&mut self) {
        let first = self.k.library.fn_traits;
        if !(self.semantics && self.quantifiers) || first == NONE {
            return;
        }
        let types = &mut self.out.types;
        let (mut selfs, mut args, mut output) = ([NONE; 3], [NONE; 3], NONE);
        for kind in [2usize, 1, 0] {
            let def = first + 3 * kind as u32;
            selfs[kind] = types.param(def + 1, 0, false);
            args[kind] = types.param(def + 2, 1, true);
            if kind == 2 {
                let targs = types.intern_list(&[selfs[2], args[2]]);
                output = types.intern(TyKind::Projection {
                    def: def + 3,
                    owner: def,
                    args: List::EMPTY,
                    targs,
                });
            }
        }
        self.out.semantic.fn_records = Some(FnRecords {
            first,
            selfs,
            args,
            output,
        });
    }

    /// The callable kind of bound `bound` when the view lists callable
    /// bounds.
    pub(super) fn callable_view_kind(&self, file: u32, bound: NodeId) -> Option<u8> {
        self.out.semantic.fn_records?;
        self.callable_trait_of(file, bound)
    }

    /// Interns callable bound `bound`'s view types on `subject` under
    /// owner `owner`'s `lifetimes` and records it (once).
    pub(super) fn callable_header_types(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        subject: TyId,
        (bound, kind): (NodeId, u8),
    ) {
        let key = node_key(file, bound.index());
        let Some(records) = self.out.semantic.fn_records else {
            return;
        };
        if self.out.semantic.callables.contains_key(&key) {
            return;
        }
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound {
            value,
            has_binder,
            binders,
            ..
        } = ast.node(bound).kind
        else {
            return;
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
            return;
        };
        let inputs: Vec<NodeId> = ast
            .list(args)
            .iter()
            .map(|&a| NodeId::from_index(a))
            .collect();
        let late = match has_binder {
            true => self.binder_lifetimes(file, binders),
            false => Vec::new(),
        };
        let mut nodes = Vec::new();
        let parts = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.to_vec());
            self.lower_callable_parts(&mut lower, value, (&inputs, output), late)
        };
        let Ok((params, result, count)) = parts else {
            return;
        };
        let (Some(params), Some(output)) = (
            params
                .iter()
                .map(|t| t.as_canon())
                .collect::<Option<Vec<TyId>>>(),
            result.as_canon(),
        ) else {
            return;
        };
        let types = &mut self.out.types;
        let list = types.intern_list(&params);
        let tuple = types.intern(TyKind::Tuple(list));
        let targs = types.intern_list(&[subject, tuple]);
        let proj = types.intern(TyKind::Projection {
            def: records.output_def(),
            owner: records.trait_of(2),
            args: List::EMPTY,
            targs,
        });
        let view = CallableView {
            kind,
            subject,
            tuple,
            output,
            proj,
            count,
            path: value.index(),
        };
        let s = &mut self.out.semantic;
        s.callables.insert(key, view);
        s.callable_counts.insert(key, count);
        s.callable_counts
            .insert(node_key(file, value.index()), count);
    }

    /// The predicate rows owner `def`'s callable bound at `(file, raw)`
    /// writes: its trait application at the bound, its output equality
    /// at its path.
    pub(super) fn callable_pred_rows(
        &mut self,
        def: u32,
        (file, raw): (u32, u32),
    ) -> Option<[Pred; 2]> {
        let v = *self.out.semantic.callables.get(&node_key(file, raw))?;
        let records = self.out.semantic.fn_records?;
        let targs = self.out.types.intern_list(&[v.subject, v.tuple]);
        let tref = TraitRef {
            def: records.trait_of(v.kind),
            args: List::EMPTY,
            targs,
        };
        Some([
            Pred {
                owner: def,
                source: (file, raw),
                subject: v.subject,
                bound: Bound::Trait(tref),
            },
            Pred {
                owner: def,
                source: (file, v.path),
                subject: v.proj,
                bound: Bound::Equal(v.output),
            },
        ])
    }

    /// Instantiates each callable bound with regions three times with its
    /// owner's next inference regions (after the owner's lifetimes), its
    /// owners in definition order, after the constructors' types.
    pub(super) fn callable_instances(&mut self) {
        let Some(records) = self.out.semantic.fn_records else {
            return;
        };
        if self.out.semantic.callables.is_empty() {
            return;
        }
        let k = self.k;
        for def in k.own_defs() {
            let d = &k.defs[def as usize];
            if d.file == NONE || !matches!(d.kind, DefKind::Function | DefKind::SelfType) {
                continue;
            }
            let mut next = self.out.generics_of(def).0.len() as u32 + 1;
            for (_, bound, _) in self.callable_bound_nodes(def) {
                let Some(&v) = self
                    .out
                    .semantic
                    .callables
                    .get(&node_key(d.file, bound.index()))
                else {
                    continue;
                };
                if v.count == 0 {
                    continue;
                }
                for round in 0..3 {
                    let regions: Vec<Region> =
                        (0..v.count).map(|i| Region::var(next + i)).collect();
                    next += v.count;
                    let tuple = self.out.types.subst(
                        v.tuple,
                        Subst {
                            regions: Some(&regions),
                            types: &[],
                        },
                    );
                    if round == 2 {
                        let targs = self.out.types.intern_list(&[v.subject, tuple]);
                        self.out.types.intern(TyKind::Projection {
                            def: records.output_def(),
                            owner: records.trait_of(2),
                            args: List::EMPTY,
                            targs,
                        });
                    }
                }
            }
        }
    }

    /// The callable traits' parameter rows and definition types.
    pub(super) fn fn_param_records(&self, params: &mut Vec<Param>, defs: &mut Vec<(u32, TyId)>) {
        let Some(r) = self.out.semantic.fn_records else {
            return;
        };
        for kind in 0..3u8 {
            let def = r.trait_of(kind);
            let (s, a) = (r.selfs[kind as usize], r.args[kind as usize]);
            params.push(Param {
                owner: def,
                binding: def + 2,
                arg: Arg::Type(a),
                default: NONE,
            });
            params.push(Param {
                owner: def + 1,
                binding: def + 1,
                arg: Arg::Type(s),
                default: NONE,
            });
            defs.extend([(def + 1, s), (def + 2, a)]);
        }
        defs.push((r.output_def(), r.output));
    }
}

/// Names the callable traits' `Args` as their trait's parameter 0.
pub fn name_fn_params(records: Option<FnRecords>, names: &mut super::ty::ParamNames) {
    if let Some(r) = records {
        for kind in 0..3u8 {
            names
                .params
                .insert(r.trait_of(kind) + 2, (r.trait_of(kind), 0));
        }
    }
}

impl super::body::Body<'_, '_> {
    /// The generic view's proofs of callee `def`'s callable bounds (its
    /// own, then its inherent impl's) at use `node` under `targs`: one
    /// per predicate row the bound lists, each subject a function pointer
    /// or item (reference probes `/tmp/l132/C/p/q*.rs`, PA21
    /// `scoped-lookup/static-result-qualified`):
    ///
    /// - the goal's binder opens as `quantified-proof` regions, its
    ///   arguments tuple (and an equality's or `Sized`'s projection)
    ///   interned over them;
    /// - the goal's region-erased form interns next (`fn(&'static u8) ->
    ///   &'static u8`, `(&'static u8,)`, its projection);
    /// - the subject's signature opens its own binder as the candidate's
    ///   regions, its inputs and output interned over them;
    /// - the last block relates each candidate input region to the goal's
    ///   (candidate first), an equality's output to the bound's first.
    ///
    /// After them the bound's equality projection over the subject.
    pub(super) fn callable_use_proofs(&mut self, node: NodeId, def: u32, targs: &[T]) {
        self.callable_proofs_at(node, def, targs, false);
    }

    /// [`Body::callable_use_proofs`]; a `deferred` use's bound projections
    /// wait for its writeback ([`Body::callable_tail`]).
    fn callable_proofs_at(&mut self, node: NodeId, def: u32, targs: &[T], deferred: bool) {
        let Some(records) = self.cx.out.semantic.fn_records else {
            return;
        };
        if self.inf.probing() {
            return;
        }
        let mut bounds: Vec<super::callable::Callable> =
            self.cx.callables.get(&def).cloned().unwrap_or_default();
        if let Some(&s) = self.cx.out.inherent.members.get(&def) {
            bounds.extend(self.cx.callables.get(&s).into_iter().flatten().copied());
        }
        // A subject the use leaves unknown is proved at its goal's commit
        // (PA21 `split-pointer`: `split(predicate as fn(&u8) -> bool)`).
        let known = bounds.iter().all(|c| {
            let t = self
                .inf
                .instantiate(&mut self.cx.out.types, c.subject, targs);
            self.complete(t).is_some()
        });
        if !known {
            let proofs = &mut self.sem.proofs;
            proofs
                .callable_at
                .entry(node.index())
                .or_insert(proofs.callables.len());
            proofs
                .callables
                .push((node.index(), def, targs.to_vec(), false));
            return;
        }
        for c in bounds {
            let Some(&v) = self.cx.out.semantic.callables.get(&c.bound) else {
                continue;
            };
            let subject = self
                .inf
                .instantiate(&mut self.cx.out.types, c.subject, targs);
            let Some(subject) = self.complete(subject) else {
                continue;
            };
            let candidate = match self.cx.out.types.kind(subject) {
                TyKind::Function { .. } => Candidate::Sig(subject),
                TyKind::FnItem { sig, .. } => Candidate::Sig(sig),
                _ => match self.env_callable_view(subject, v.kind) {
                    Some(e) => Candidate::Env(e),
                    None => continue,
                },
            };
            // The rows' goals: the bound's trait, its equality, its
            // supertraits, `Output: Sized`.
            let mut goals: Vec<Goal> = vec![Goal::Trait, Goal::Equal];
            goals.extend((v.kind + 1..3).map(|_| Goal::Trait));
            goals.push(Goal::Sized);
            for goal in goals {
                match candidate {
                    Candidate::Sig(sig) => {
                        self.callable_goal_proof(node, &v, records, (subject, sig), goal)
                    }
                    Candidate::Env(e) => {
                        self.callable_env_proof(node, (&v, &e), records, subject, goal)
                    }
                }
            }
            if deferred {
                self.sem
                    .proofs
                    .callable_tails
                    .entry(node.index())
                    .or_default()
                    .push((subject, v.tuple));
                continue;
            }
            let types = &mut self.cx.out.types;
            let items = types.intern_list(&[subject, v.tuple]);
            types.intern(TyKind::Projection {
                def: records.output_def(),
                owner: records.trait_of(2),
                args: List::EMPTY,
                targs: items,
            });
        }
    }

    /// A deferred use's bound projections, after its instantiated
    /// signature and before its item as the writeback reaches it
    /// (reference probes `/tmp/l134/F4/p/m1`, `m2`, `k2`: `fn(fn(&u8) ->
    /// bool) -> Split<..>`, `<fn(&u8) -> bool as FnOnce<(&u8,)>>::Output`,
    /// then `split::<fn(&u8) -> bool>`).
    pub(super) fn callable_tail(&mut self, node: u32, t: T) {
        let Some(records) = self.cx.out.semantic.fn_records else {
            return;
        };
        let Some(tails) = self.sem.proofs.callable_tails.remove(&node) else {
            return;
        };
        if let View::FnItem(_, sig, _) = self.view(t) {
            let _ = self.resolve(sig);
        }
        for (subject, tuple) in tails {
            let types = &mut self.cx.out.types;
            let items = types.intern_list(&[subject, tuple]);
            types.intern(TyKind::Projection {
                def: records.output_def(),
                owner: records.trait_of(2),
                args: List::EMPTY,
                targs: items,
            });
        }
    }

    /// Marks the callable bounds use `node` left pending provable, once a
    /// callable goal of it commits: the body's end proves them
    /// ([`Body::callable_deferred_proofs`]).
    pub(super) fn callable_commit_proofs(&mut self, node: u32) {
        if let Some(&at) = self.sem.proofs.callable_at.get(&node) {
            self.sem.proofs.callables[at].3 = true;
        }
    }

    /// Proves the committed pending uses' callable bounds, in use order, as
    /// the body's typing ends (reference probes `/tmp/l134/F4/p/m*`: after
    /// a `let`'s value; PA21 `callable-bound-item`: `pick(&p.v, yes)`'s
    /// after `.get()`'s proof on its result).
    pub(super) fn callable_deferred_proofs(&mut self) {
        let pending = std::mem::take(&mut self.sem.proofs.callables);
        self.sem.proofs.callable_at.clear();
        for (node, def, targs, ready) in pending {
            if ready {
                self.callable_proofs_at(NodeId::from_index(node), def, &targs, true);
            }
        }
    }

    /// One callable goal's proof ([`Body::callable_use_proofs`]).
    fn callable_goal_proof(
        &mut self,
        node: NodeId,
        v: &CallableView,
        records: FnRecords,
        (subject, sig): (TyId, TyId),
        goal: Goal,
    ) {
        self.open_goal_proof(node.index(), v.count, false);
        let opened: Vec<Region> = self
            .sem
            .proofs
            .goal
            .as_ref()
            .map_or(Vec::new(), |g| g.opened.clone());
        let pairs = self.callable_goal_types(
            v,
            records,
            (subject, sig),
            goal,
            (&opened, &mut Own::Proof(node)),
        );
        if let Some(proof) = &mut self.sem.proofs.goal {
            proof.pairs.extend(
                pairs
                    .into_iter()
                    .filter(|(c, g)| c != g && c.as_bound().is_none()),
            );
        }
        self.close_goal_proof();
    }

    /// One callable goal of parameter `subject` proved by the body's own
    /// callable bound `e` of it (PA21 `scoped-lookup/static-result-self-path`:
    /// `Self::last()` under `impl<F: FnMut(&u8) -> &'static u8>`;
    /// `split-pointer`): the goal's types as at a signature's, then the
    /// assumption's instances ([`Body::env_candidate_proof`]).
    fn callable_env_proof(
        &mut self,
        node: NodeId,
        (v, e): (&CallableView, &CallableView),
        records: FnRecords,
        subject: TyId,
        goal: Goal,
    ) {
        self.open_goal_proof(node.index(), v.count, false);
        let opened: Vec<Region> = self
            .sem
            .proofs
            .goal
            .as_ref()
            .map_or(Vec::new(), |g| g.opened.clone());
        let _ = self.callable_goal_types(
            v,
            records,
            (subject, NONE),
            goal,
            (&opened, &mut Own::Proof(node)),
        );
        let tuple = self.cx.out.types.subst(
            v.tuple,
            Subst {
                regions: Some(&opened),
                types: &[],
            },
        );
        self.env_candidate_proof(node, (v, e), records, tuple, goal);
        self.close_goal_proof();
    }

    /// The types one callable goal interns, in the reference's order: the
    /// goal's tuple over its binder's openings `opened` (and for an
    /// equality or `Sized` its projection), the erased subject and tuple
    /// (and projection), then the subject's signature over its own
    /// binder's regions (`own` makes them). The candidate's region pairs
    /// with the goal's (candidate first).
    fn callable_goal_types(
        &mut self,
        v: &CallableView,
        records: FnRecords,
        (subject, sig): (TyId, TyId),
        goal: Goal,
        (opened, own): (&[Region], &mut Own),
    ) -> Vec<(Region, Region)> {
        let projection = |types: &mut super::ty::Types, s: TyId, tuple: TyId| {
            let targs = types.intern_list(&[s, tuple]);
            types.intern(TyKind::Projection {
                def: records.output_def(),
                owner: records.trait_of(2),
                args: List::EMPTY,
                targs,
            })
        };
        let types = &mut self.cx.out.types;
        let tuple = types.subst(
            v.tuple,
            Subst {
                regions: Some(opened),
                types: &[],
            },
        );
        if goal != Goal::Trait {
            projection(types, subject, tuple);
        }
        // A fn item is its own erased form: its signature's regions are
        // its binder's (`/tmp/l134/F3/p/v5`).
        let erased = match types.kind(subject) {
            TyKind::FnItem { .. } => subject,
            _ => types.erase_regions(subject),
        };
        let erased_tuple = types.erase_regions(tuple);
        if goal != Goal::Trait {
            projection(types, erased, erased_tuple);
        }
        if sig == NONE {
            return Vec::new();
        }
        let TyKind::Function {
            binders,
            params,
            result,
            ..
        } = types.kind(sig)
        else {
            return Vec::new();
        };
        let own: Vec<Region> = (0..binders)
            .map(|_| match own {
                Own::Proof(node) => self.fresh_region(*node, "quantified-proof"),
                Own::Probe(next) => {
                    **next += 1;
                    Region::var(**next - 1)
                }
            })
            .collect();
        let types = &mut self.cx.out.types;
        let s = Subst {
            regions: Some(&own),
            types: &[],
        };
        let inputs: Vec<TyId> = types.list(params).to_vec();
        let inputs: Vec<TyId> = inputs.into_iter().map(|t| types.subst(t, s)).collect();
        let output = types.subst(result, s);
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        if goal == Goal::Equal {
            super::semantic::region_pairs(types, output, v.output, &mut pairs);
        }
        let expected: Vec<TyId> = match types.kind(tuple) {
            TyKind::Tuple(items) => types.list(items).to_vec(),
            _ => Vec::new(),
        };
        for (&c, &g) in inputs.iter().zip(&expected) {
            super::semantic::region_pairs(types, c, g, &mut pairs);
        }
        pairs
    }

    /// A method probe's types for inherent candidate impl `self_def`
    /// (under its variables `vars`) with callable bounds: the reference
    /// proves each bound's goals in the probe, numbering their regions
    /// past every region a body has made so far (the open body's
    /// included), and keeps the types the proofs interned, up to a
    /// failing bound's equality (`fails`), after the impl's `Self`
    /// (PA21 `scoped-lookup/static-result-receiver`, `-fallback`;
    /// probes `/tmp/l134/F3/p/r2`–`r4`, `f2`, `f3`: a failed probe's
    /// regions do not count, a later body's do).
    pub(super) fn callable_probe_types(&mut self, self_def: u32, vars: &[T], fails: bool) {
        let Some(records) = self.cx.out.semantic.fn_records else {
            return;
        };
        let Some(bounds) = self.cx.callables.get(&self_def).cloned() else {
            return;
        };
        if let Some(info) = self.cx.out.inherent.selfs.get(&self_def) {
            let header = self
                .inf
                .instantiate(&mut self.cx.out.types, info.template, vars);
            let _ = self.complete(header);
        }
        let mut next = self.cx.region_high().max(self.cx.next_region - 1) + 1;
        for c in bounds {
            let Some(&v) = self.cx.out.semantic.callables.get(&c.bound) else {
                continue;
            };
            let subject = self
                .inf
                .instantiate(&mut self.cx.out.types, c.subject, vars);
            let Some(subject) = self.complete(subject) else {
                continue;
            };
            let sig = match self.cx.out.types.kind(subject) {
                TyKind::Function { .. } => subject,
                TyKind::FnItem { sig, .. } => sig,
                _ => continue,
            };
            let mut goals: Vec<Goal> = vec![Goal::Trait, Goal::Equal];
            goals.extend((v.kind + 1..3).map(|_| Goal::Trait));
            goals.push(Goal::Sized);
            for goal in goals {
                let opened: Vec<Region> = (next..next + v.count).map(Region::var).collect();
                next += v.count;
                self.callable_goal_types(
                    &v,
                    records,
                    (subject, sig),
                    goal,
                    (&opened, &mut Own::Probe(&mut next)),
                );
                if goal != Goal::Equal {
                    continue;
                }
                // The equality's own projection, then its verdict.
                let types = &mut self.cx.out.types;
                let items = types.intern_list(&[subject, v.tuple]);
                types.intern(TyKind::Projection {
                    def: records.output_def(),
                    owner: records.trait_of(2),
                    args: List::EMPTY,
                    targs: items,
                });
                if fails {
                    return;
                }
            }
        }
    }
}

/// Where a callable goal's candidate regions come from: its proof's
/// fresh `quantified-proof` regions at a use, or a method probe's
/// scratch numbers.
enum Own<'a> {
    Proof(NodeId),
    Probe(&'a mut u32),
}

impl super::body::Body<'_, '_> {
    /// The body's own callable bound view proving kind `kind` of
    /// parameter `subject` (`Fn` proves `FnMut` proves `FnOnce`).
    fn env_callable_view(&mut self, subject: TyId, kind: u8) -> Option<CallableView> {
        let env = self.cx.callable_env(self.def);
        env.iter()
            .filter(|c| c.kind <= kind && c.subject == subject)
            .find_map(|c| self.cx.out.semantic.callables.get(&c.bound).copied())
    }

    /// The candidate part of a callable goal's proof by the body's own
    /// callable bound `e` (PA21 `split-pointer`: `Split::new(f)` in `fn
    /// split<F: FnMut(&u8) -> bool>` for `impl<F: for<'a> FnMut(&'a u8)
    /// -> bool> Split<F>`; reference probes `/tmp/l134/F4/p/g*.rs`, the
    /// same rows for a user trait `for<'a> Tr<(&'a u8,), Output = bool>`):
    /// the assumption's trait instance opens the bound's binder as fresh
    /// `quantified-proof` regions (a block of its own), its arguments
    /// tuple interned over them; an equality or `Output: Sized` goal then
    /// normalizes by the assumption's equality, a second instance (its
    /// own block) with its tuple and projection. The goal's tuple relates
    /// to the equality instance's, then to the trait instance's (goal
    /// first).
    fn env_candidate_proof(
        &mut self,
        node: NodeId,
        (v, e): (&CallableView, &CallableView),
        records: FnRecords,
        tuple: TyId,
        goal: Goal,
    ) {
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        let first = self.env_instance(node, e, (None, "quantified-proof"));
        if goal != Goal::Trait {
            self.split_candidate_block();
            let second = self.env_instance(node, e, (Some(records), "quantified-proof"));
            super::semantic::region_pairs(&self.cx.out.types, tuple, second.0, &mut pairs);
            if goal == Goal::Equal {
                let opened: Vec<Region> = self
                    .sem
                    .proofs
                    .goal
                    .as_ref()
                    .map_or(Vec::new(), |g| g.opened.clone());
                let output = self.cx.out.types.subst(
                    v.output,
                    Subst {
                        regions: Some(&opened),
                        types: &[],
                    },
                );
                super::semantic::region_pairs(&self.cx.out.types, output, second.1, &mut pairs);
            }
        }
        super::semantic::region_pairs(&self.cx.out.types, tuple, first.0, &mut pairs);
        if let Some(proof) = &mut self.sem.proofs.goal {
            proof.pairs.extend(
                pairs
                    .into_iter()
                    .filter(|(g, c)| g != c && c.as_bound().is_none()),
            );
        }
    }

    /// One instance of callable bound view `e` over fresh regions of
    /// `origin`: its arguments tuple and (with `records`) its `Output`
    /// projection interned; the tuple and output.
    fn env_instance(
        &mut self,
        node: NodeId,
        e: &CallableView,
        (records, origin): (Option<FnRecords>, &'static str),
    ) -> (TyId, TyId) {
        let own: Vec<Region> = (0..e.count)
            .map(|_| self.fresh_region(node, origin))
            .collect();
        let types = &mut self.cx.out.types;
        let s = Subst {
            regions: Some(&own),
            types: &[],
        };
        let tuple = types.subst(e.tuple, s);
        if let Some(r) = records {
            let targs = types.intern_list(&[e.subject, tuple]);
            types.intern(TyKind::Projection {
                def: r.output_def(),
                owner: r.trait_of(2),
                args: List::EMPTY,
                targs,
            });
        }
        (tuple, types.subst(e.output, s))
    }

    /// Ends the open goal proof's candidate block at the current region
    /// and opens the next one.
    fn split_candidate_block(&mut self) {
        let Some(&(at, _)) = self.sem.proofs.open.last() else {
            return;
        };
        let end = self.cx.next_region;
        let proof = &mut self.cx.out.proofs[at];
        let Some(last) = proof.blocks.last_mut() else {
            return;
        };
        last.end = end;
        let (scope, source) = (last.scope, last.source);
        proof.blocks.push(super::proofrows::Block {
            scope,
            aliases: false,
            source,
            start: end,
            end,
            relations: Vec::new(),
            types: Vec::new(),
        });
    }
}

/// A call through one of the body's callable bounds: its node, the
/// bound's view, the call's arguments tuple over its opened inputs, and
/// the tuple over the first of the two instances the body's end makes
/// ([`Body::callable_open`]).
pub struct CallableHit {
    node: NodeId,
    view: CallableView,
    goal: TyId,
    first: TyId,
}

impl super::body::Body<'_, '_> {
    /// The semantic view's overloaded call `node` (callee `head`) through
    /// the body's callable bound `c`: its inputs open as fresh `inference`
    /// regions, `<F as FnOnce<(I..,)>>::Output` over them interned; an
    /// `Fn` or `FnMut` callee is borrowed (`expression-borrow`, its
    /// reference interned after the call's signature as the writeback
    /// reaches the callee); then the bound's trait instance and its
    /// equality instance (tuple and projection), each opening equal to
    /// itself, then to theirs (reference probes `/tmp/l134/F4/c/c1`-`c12`,
    /// PA21 `callable-bound-item`: `f(&v[0])` for `F: Fn(&u8) -> bool`).
    /// The signature and the borrow's type, or `None` outside the view.
    pub(super) fn callable_open(
        &mut self,
        node: NodeId,
        head: NodeId,
        c: super::callable::Callable,
    ) -> Option<(T, Option<T>)> {
        let records = self.cx.out.semantic.fn_records?;
        let v = *self.cx.out.semantic.callables.get(&c.bound)?;
        if !self.cx.semantics || self.inf.probing() {
            return None;
        }
        let n = match self.cx.out.types.kind(c.sig) {
            TyKind::Function { binders, .. } => binders,
            _ => return None,
        };
        let opened: Vec<Region> = (0..n)
            .map(|_| self.fresh_region(node, "inference"))
            .collect();
        let sig = self.instantiate_late_lazy(node, T::canon(c.sig), &opened);
        let types = &mut self.cx.out.types;
        let goal = types.subst(
            v.tuple,
            Subst {
                regions: Some(&opened),
                types: &[],
            },
        );
        let targs = types.intern_list(&[v.subject, goal]);
        types.intern(TyKind::Projection {
            def: records.output_def(),
            owner: records.trait_of(2),
            args: List::EMPTY,
            targs,
        });
        let receiver = match c.kind {
            2 => None,
            kind => {
                let region = self.fresh_region(node, "expression-borrow");
                Some(self.inf.shape(super::infer::Shape::Reference(
                    kind == 1,
                    region,
                    T::canon(c.subject),
                )))
            }
        };
        let trait_instance = self.env_instance(node, &v, (None, "inference")).0;
        let equality_instance = self.env_instance(node, &v, (Some(records), "inference")).0;
        let body = (self.file, self.root.index());
        let mut pairs: Vec<(Region, Region)> = opened.iter().map(|&r| (r, r)).collect();
        super::semantic::region_pairs(&self.cx.out.types, goal, trait_instance, &mut pairs);
        super::semantic::region_pairs(&self.cx.out.types, goal, equality_instance, &mut pairs);
        for (left, right) in pairs {
            self.push_region(super::RegionRecord::Equal {
                body,
                left: left.raw(),
                right: right.raw(),
            });
        }
        self.sem.proofs.callable_hits.push(CallableHit {
            node,
            view: v,
            goal,
            first: NONE,
        });
        self.sem
            .proofs
            .callable_heads
            .entry(head.index())
            .or_default()
            .push_back(receiver);
        Some((sig, receiver))
    }

    /// Records call `node`'s callee borrow through the body's callable
    /// bound of kind `kind`: shared for `Fn`, mutable for `FnMut`, a move
    /// for `FnOnce`; the view's borrow type `view` when it opened one.
    pub(super) fn callable_fact(
        &mut self,
        node: NodeId,
        (kind, derefs, subject): (u8, u8, T),
        view: Option<T>,
    ) {
        let borrow = [1, 2, 0][kind as usize];
        let receiver = match (borrow, view) {
            (0, _) => subject,
            (_, Some(r)) => r,
            (b, None) => {
                let region = match self.cx.semantics {
                    true => Region::STATIC,
                    false => Region::AUTOREF,
                };
                match subject.as_canon() {
                    Some(referent) => T::canon(self.cx.out.types.intern(TyKind::Reference {
                        mutable: b == 2,
                        region,
                        referent,
                    })),
                    None => self
                        .inf
                        .shape(super::infer::Shape::Reference(b == 2, region, subject)),
                }
            }
        };
        self.fact(
            node,
            super::body::PFact::Callable {
                borrow,
                derefs,
                receiver,
            },
        );
    }

    /// The first instance of each call's bound as the body's typing ends,
    /// before the writeback ([`Body::callable_open`]).
    pub(super) fn callable_first_instances(&mut self) {
        let mut hits = std::mem::take(&mut self.sem.proofs.callable_hits);
        for h in &mut hits {
            h.first = self.env_instance(h.node, &h.view, (None, "inference")).0;
        }
        self.sem.proofs.callable_hits = hits;
    }

    /// A callable call's callee as the writeback reaches it: its
    /// signature listed (a bound's own, the view's hidden one, too), then
    /// its borrow's type.
    pub(super) fn callable_head(&mut self, node: u32) {
        let heads = &mut self.sem.proofs.callable_heads;
        let Some(receiver) = heads.get_mut(&node).and_then(|q| q.pop_front()) else {
            return;
        };
        if heads.get(&node).is_some_and(|q| q.is_empty()) {
            heads.remove(&node);
        }
        if let Some(&sig) = self.sem.call_sigs.get(&node)
            && let Some(ty) = self.resolve(sig)
        {
            let kind = self.cx.out.types.kind(ty);
            self.cx.out.types.intern(kind);
        }
        if let Some(r) = receiver {
            let _ = self.resolve(r);
        }
    }

    /// The calls' second instances (each equal to its first), as
    /// [`Body::finish_hits`] makes the assumptions' ([`CallableHit`]).
    pub(super) fn callable_seconds(&mut self, hits: &[CallableHit]) {
        let body = (self.file, self.root.index());
        for h in hits {
            let second = self.env_instance(h.node, &h.view, (None, "inference")).0;
            let mut pairs: Vec<(Region, Region)> = Vec::new();
            if h.first != NONE {
                super::semantic::region_pairs(&self.cx.out.types, h.first, second, &mut pairs);
            }
            for (left, right) in pairs {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: left.raw(),
                    right: right.raw(),
                });
            }
        }
    }

    /// Each call's inputs equal to its first instance's (after the
    /// universal aliases' equalities).
    pub(super) fn callable_goal_equalities(&mut self, hits: &[CallableHit]) {
        let body = (self.file, self.root.index());
        for h in hits {
            let mut pairs: Vec<(Region, Region)> = Vec::new();
            if h.first != NONE {
                super::semantic::region_pairs(&self.cx.out.types, h.goal, h.first, &mut pairs);
            }
            for (left, right) in pairs {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: left.raw(),
                    right: right.raw(),
                });
            }
        }
    }
}

/// A callable goal's candidate: a function pointer or item's signature,
/// or the body's own callable bound.
#[derive(Clone, Copy)]
enum Candidate {
    Sig(TyId),
    Env(CallableView),
}

/// A callable bound's predicate row a use proves.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Goal {
    Trait,
    Equal,
    Sized,
}
