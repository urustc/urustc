//! The `?` operator: rustc lowers `x?` to
//!
//! ```text
//! match Try::branch(x) {
//!     ControlFlow::Continue(v) => v,
//!     ControlFlow::Break(r) => return FromResidual::from_residual(r),
//! }
//! ```
//!
//! over a source core's language items: the `Try` trait and its
//! `branch` member, the `from_residual` member of a supertrait of `Try`
//! (core's `FromResidual`), and the `Continue` and `Break` variants of
//! the enum `branch` returns (core's `ControlFlow`). The typer records
//! the `branch` call as an overloaded unary operator's (its `Method` and
//! `Call` facts at the `?` node, the operand by value) and the
//! `from_residual` call as [`super::Fact::Residual`]; the later phases
//! read the protocol's variants from [`super::Typed::try_protocol`].
//!
//! The reference's rules: the operand is typed first; a crate without
//! the protocol is "source Try requires its actual tagged protocol
//! declarations" (a source core or its client) or "source Try requires
//! its actual provider catalog" (the course library), a `?` outside a
//! function "question mark has no function or Try target", and one in a
//! `const fn` an early (signature-time) evaluation types "source
//! control-flow role lost its actual constructor" (whether or not the
//! evaluation reaches it), each at the `?`. `branch`'s output normalizes
//! at the `?` (`u32?` is the projection's error there); the return type
//! owes `FromResidual<R>` for the residual `R` as a deferred goal at the
//! `?`, after the body's other errors.

use super::body::{Body, Expect, PFact};
use super::control::FrameKind;
use super::features::Feature;
use super::infer::{T, VarKind, View};
use super::traits::Lang;
use super::{Cx, TResult};
use crate::names::DefKind;
use crate::syntax::{Kind, NodeId};

/// A crate whose graph has no source core (the course library).
const NO_PROVIDER: &str = "source Try requires its actual provider catalog";
/// A source core or client without the tagged protocol declarations.
const NO_PROTOCOL: &str = "source Try requires its actual tagged protocol declarations";
/// A `?` in a constant or static initializer.
const NO_TARGET: &str = "question mark has no function or Try target";
/// A `?` in a `const fn` an early (signature-time) evaluation types.
const EARLY: &str = "source control-flow role lost its actual constructor";
/// A `try` block without the crate's `try_blocks` feature.
const GATE: &str = "try block requires try_blocks or its actual expression allowance";

/// A source core's `?` protocol (the crate's own or its graph's).
#[derive(Clone, Copy, Debug)]
pub struct TryProtocol {
    /// The `Try` trait and its `branch` member.
    pub try_def: u32,
    pub branch: u32,
    /// `FromResidual` and its `from_residual` member.
    pub residual: u32,
    pub from_residual: u32,
    /// The `Continue` and `Break` variants ([`super::adt::Adts::variants`]
    /// indices) of the enum `branch` returns.
    pub cont: u32,
    pub brk: u32,
    /// `Try`'s `from_output` member and the `into_try_type` function
    /// (core's `residual_into_try_type`), a `try` block's.
    pub from_output: Option<u32>,
    pub into_try_type: Option<u32>,
}

impl Cx<'_> {
    /// The crate's `?` protocol, found once.
    pub(super) fn try_protocol(&mut self) -> Option<TryProtocol> {
        if let Some(known) = self.try_known {
            return known;
        }
        let found = self.find_try_protocol();
        self.try_known = Some(found);
        self.out.try_protocol = found;
        found
    }

    fn find_try_protocol(&self) -> Option<TryProtocol> {
        let traits = &self.out.traits;
        let try_def = traits.lang_trait(Lang::Try)?;
        let tagged = |trait_def: u32, tag: &str| {
            let at = *traits.of_def.get(&trait_def)?;
            (traits.decls[at as usize].members.iter().copied())
                .find(|&m| self.item_lang_as(m, |s| (s == tag).then_some(())).is_some())
        };
        let branch = tagged(try_def, "branch")?;
        let (residual, from_residual) = traits
            .supers_of(try_def)
            .find_map(|p| Some((p.tref.def, tagged(p.tref.def, "from_residual")?)))?;
        let variant = |tag| {
            self.k
                .lang_struct(tag)
                .and_then(|def| self.out.records.variant_of.get(&def).copied())
        };
        let (cont, brk) = (variant("Continue")?, variant("Break")?);
        // Both of one enum.
        if self.out.records.variants[cont as usize].adt
            != self.out.records.variants[brk as usize].adt
        {
            return None;
        }
        let from_output = tagged(try_def, "from_output");
        let k = self.k;
        let name = k.names.find("residual_into_try_type");
        let into_try_type = name.and_then(|name| {
            (0..k.defs.len() as u32).find(|&def| {
                let d = &k.defs[def as usize];
                d.kind == DefKind::Function
                    && d.name == name
                    && self
                        .item_lang_as(def, |s| (s == "into_try_type").then_some(()))
                        .is_some()
            })
        });
        Some(TryProtocol {
            try_def,
            branch,
            residual,
            from_residual,
            cont,
            brk,
            from_output,
            into_try_type,
        })
    }
}

impl Body<'_, '_> {
    /// `operand?` at `node` once its operand is typed `t` (a chain step,
    /// [`Body::chain`]).
    pub(super) fn try_step(&mut self, node: NodeId, t: T) -> TResult<T> {
        if self.cx.leaks.early.contains_key(&self.def) {
            return Err(self.error(node, EARLY));
        }
        let Some(protocol) = self.cx.try_protocol() else {
            return Err(self.error(
                node,
                if self.cx.sourced() {
                    NO_PROTOCOL
                } else {
                    NO_PROVIDER
                },
            ));
        };
        // The innermost `try` block, else the function, is its target.
        let block = self.frames.iter().rposition(|f| f.kind == FrameKind::Try);
        let ret = match (block, self.ret) {
            (Some(_), _) => T::canon(super::ty::UNIT),
            (None, Some(ret)) => ret,
            (None, None) => return Err(self.error(node, NO_TARGET)),
        };
        // An operand the pending goals decide resolves first, as a method
        // receiver does (core `FlattenCompat::iter_try_fold`'s
        // `self.iter.try_fold(acc, flatten(..))?`: its `R` is the opaque
        // callable's output).
        if matches!(self.view(t), View::Var(_)) {
            self.process_goals()?;
        }
        // `Try::branch(operand)`: `ControlFlow<Residual, Output>`.
        let flow = self.trait_method_call(node, (protocol.try_def, protocol.branch), &[t], 0, 0)?;
        let cont = self.cx.out.records.variants[protocol.cont as usize];
        let brk = self.cx.out.records.variants[protocol.brk as usize];
        let (Some(output), Some(residual)) =
            (self.payload_type(flow, cont), self.payload_type(flow, brk))
        else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        // The `Break` arm's `return` (or `break`) is a never coercion into
        // the `match`'s type, which the `Continue` payload joins: an
        // unresolved output falls back to `!` (rustc's
        // `diverging_type_vars`; `Err(e)?;` is `Result<!, E>`).
        self.inf.mark_diverging(output);
        if let Some(at) = block {
            self.try_break(node, at, protocol, residual)?;
            return Ok(output);
        }
        // `return FromResidual::from_residual(residual)`: the return
        // type owes `FromResidual<Residual>` as typing ends.
        self.try_goals
            .push((node, protocol.residual, ret, residual));
        let item = self.cx.out.def_ty[protocol.from_residual as usize];
        let callee = self
            .inf
            .instantiate(&mut self.cx.out.types, item, &[ret, residual]);
        let View::FnItem(_, sig, _) = self.view(callee) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        let signature = self.instantiate_call(node, sig);
        self.residual_use(node, callee);
        self.fact(node, PFact::Residual { callee, signature });
        Ok(output)
    }

    /// Commits any deferred `FromResidual` goal in [`Body::try_goals`] that
    /// still names open inference variables and already proves uniquely in a
    /// probe, so later method lookups, coercions and `?` operands see the
    /// types it determines. Goals that fail or remain ambiguous, or that
    /// name no open variables, stay deferred until [`Body::finish`] so error
    /// ordering and semantic-view ordering are preserved.
    pub(super) fn progress_try_goals(&mut self) -> TResult<bool> {
        if self.try_goals.is_empty() || self.inf.probing() {
            return Ok(false);
        }
        let mut progressed = false;
        let mut at = 0;
        while at < self.try_goals.len() {
            let (node, residual, ret, r) = self.try_goals[at];
            if (ret.as_canon().is_some() && r.as_canon().is_some())
                || !(self.has_vars(ret) || self.has_vars(r))
                || matches!(self.view(ret), View::Var(_))
            {
                at += 1;
                continue;
            }
            let mark = self.cx.semantics.then(|| self.cx.out.types.mark());
            self.inf.probe();
            let outcome = self.select_goal(residual, &[ret, r], 0, None);
            self.inf.rollback();
            if let Some(mark) = mark {
                self.cx.out.types.rollback_grown(mark);
            }
            if matches!(outcome?, super::solve::Outcome::Proved) {
                self.try_goals.remove(at);
                self.push_member_goal(node, residual, vec![ret, r], None);
                progressed = true;
            } else {
                at += 1;
            }
        }
        Ok(progressed)
    }

    /// The exit call of `?` at `node` is a use of `callee` apart from the
    /// node's own `branch`: its predicates' lifetimes are the region
    /// check's (`&'a u8` returned as `Result<_, &'static u8>`'s error).
    fn residual_use(&mut self, node: NodeId, callee: T) {
        let step = super::useneeds::RegionUse::Step(callee, super::STEP_RESIDUAL);
        self.region_uses.push((node, step));
    }

    /// A `?` at `node` inside the `try` block of frame `at`: `break 'block
    /// residual_into_try_type(residual)` (rustc's homogeneous `try`
    /// lowering), its result `<R as Residual<O>>::TryType` the block's
    /// type, its where-clause `R: Residual<O>` a goal at the `?`.
    fn try_break(
        &mut self,
        node: NodeId,
        at: usize,
        protocol: TryProtocol,
        residual: T,
    ) -> TResult<()> {
        let Some(into) = protocol.into_try_type else {
            return Err(self.error(node, NO_PROTOCOL));
        };
        let target = self.frames[at].target.expect("a try block's type");
        let output = self.inf.new_var(VarKind::General);
        let item = self.cx.out.def_ty[into as usize];
        let callee = self
            .inf
            .instantiate(&mut self.cx.out.types, item, &[residual, output]);
        let View::FnItem(_, sig, _) = self.view(callee) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        let preds = self.cx.call_preds(self.cx.pred_owner(into));
        self.push_goals(node, &preds, &[residual, output]);
        let signature = self.instantiate_call(node, sig);
        let View::Function { result, .. } = self.view(signature) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        self.unify(node, result, target)?;
        self.residual_use(node, callee);
        self.fact(node, PFact::Residual { callee, signature });
        self.fact(node, PFact::Control(self.frames[at].node.index()));
        self.frames[at].may_break = true;
        Ok(())
    }

    /// `try { stmts; tail }` at `node` (`try_blocks`): rustc's homogeneous
    /// lowering, a block whose value is `Try::from_output(tail)` (`()`
    /// without a tail) and whose `?`s break to it ([`Body::try_break`]). The
    /// block's type is the expectation's, else inferred; `from_output`'s
    /// call facts are the `try` node's, its input the tail's expectation.
    pub(super) fn try_block(&mut self, node: NodeId, block: NodeId, expect: Expect) -> TResult<T> {
        if !self.cx.feature(self.file, Feature::TryBlocks) {
            return Err(self.error(node, GATE));
        }
        let Some(protocol) = self.cx.try_protocol() else {
            return Err(self.error(
                node,
                if self.cx.sourced() {
                    NO_PROTOCOL
                } else {
                    NO_PROVIDER
                },
            ));
        };
        let (Some(from_output), Kind::Block { stmts, tail, .. }) =
            (protocol.from_output, self.ast.node(block).kind)
        else {
            return Err(self.error(node, NO_PROTOCOL));
        };
        let target = match expect {
            Expect::Has(t) => t,
            _ => self.inf.new_var(VarKind::General),
        };
        // `Try::from_output` as an operator's method (`trait_method_call`)
        // whose input is kept: its output normalizes at the `try`.
        self.push_member_goal(node, protocol.try_def, vec![target], None);
        let first = self.inf.projections.len();
        let item = self.cx.out.def_ty[from_output as usize];
        let callee = self
            .inf
            .instantiate(&mut self.cx.out.types, item, &[target]);
        let View::FnItem(_, sig, _) = self.view(callee) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        let signature = self.instantiate_call(node, sig);
        let View::Function { params, result, .. } = self.view(signature) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        let own = self.projections_in(first..self.inf.projections.len(), signature);
        if !own.is_empty() {
            self.normalize_projections()?;
            self.reject_unnormalizable(&own, node)?;
        }
        self.call_facts(node, (signature, callee), (0, 0));
        let input = self.inf.child(params, &self.cx.out.types, 0);
        self.push_frame(node, FrameKind::Try, Some(target));
        let scope = self.block_scope(block);
        if let Some(s) = scope {
            self.scopes.push(s);
        }
        // The tail coerces to the input (its adjustments its own); a
        // mismatch is the block's (the reference's site, with or without
        // a tail). Without a tail the input is `()` even when the
        // statements diverge (rustc lowers `from_output(())`: `try {
        // return None; }` for `Option<u32>` is E0271).
        let typed = self
            .block(stmts, tail, Expect::Has(input))
            .and_then(|t| match tail {
                Some(tail) => self.coerce(tail, t, input).map_err(|e| match e.message {
                    super::INCOMPATIBLE => self.error(block, super::INCOMPATIBLE),
                    _ => e,
                }),
                None => self.coerce(block, T::canon(super::ty::UNIT), input),
            });
        if scope.is_some() {
            self.scopes.pop();
        }
        typed?;
        self.record(block, result);
        let frame = self.frames.pop().expect("the try frame");
        if frame.may_break {
            self.div = false;
        }
        self.unify(node, result, target)?;
        Ok(target)
    }

    /// The type of the single field of `variant` in `t`, an instance of
    /// its enum.
    pub(super) fn payload_type(&mut self, t: T, variant: super::adt::Variant) -> Option<T> {
        let View::Adt(def, children) = self.view(t) else {
            return None;
        };
        if variant.count != 1 || self.cx.out.records.of_def.get(&def) != Some(&variant.adt) {
            return None;
        }
        let field = self.cx.out.records.fields[variant.first as usize].ty;
        let types = &self.cx.out.types;
        let targs: Vec<T> = (0..self.inf.child_count(children, types))
            .map(|i| self.inf.child(children, types, i))
            .collect();
        Some(self.inf.instantiate(&mut self.cx.out.types, field, &targs))
    }
}
