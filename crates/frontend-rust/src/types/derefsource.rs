//! Overloaded dereferences of a source core: with the `deref` language
//! trait, rustc's `*operand` of a type other than a reference or raw
//! pointer is `*Deref::deref(&operand)` (`check_expr_unop`'s
//! `lookup_derefing`), and a field expression whose base lacks the field
//! takes an overloaded step of its autoderef (`Autoderef`'s
//! `overloaded_deref_ty`). A mutable use makes either
//! `*DerefMut::deref_mut(&mut operand)` (rustc's
//! `convert_place_derefs_to_mutable`; [`Body::index_mutably`], as an
//! overloaded index's `IndexMut`).
//!
//! The call is recorded at the dereference or field node as an
//! overloaded index's is ([`Body::index_calls`]): its `Method` fact's
//! dereferences are the base's references before the step, its result
//! the reference the node's place dereferences; a field node's
//! `AutoDeref` fact counts the references after the step.
//!
//! The reference's rules: `*n` of a type without a `Deref` implementation, or
//! a field missing from its base (any type but an unknown one, after an
//! overloaded step too), is the `Target` projection's error ("associated type
//! requires an unambiguous validated implementation"); a field through a type
//! without `DerefMut` assigned or borrowed mutably owes it ("trait obligation
//! requires ..."); a value moved out of `*w` is a move out of a reference. A
//! field's earlier steps (`w.inner` for `w: W<W<In>>`) are its node's
//! [`Fact::DerefStep`](super::Fact::DerefStep)s, as a receiver's.
//!
//! A method call's receiver autoderefs through `Deref` too (rustc's
//! probe over `Autoderef`'s steps, [`Body::receiver_deref`]): each
//! overloaded step is a [`Fact::DerefStep`](super::Fact::DerefStep) at
//! the call, `deref_mut` when the pick's autoref is mutable
//! ([`Body::mutable_steps`]; rustc's `apply_adjustments` converting the
//! receiver's derefs). Without `DerefMut` the call owes it ("trait
//! obligation requires ..."). An index base's steps are `DerefStep`s of
//! the index node ([`Body::index_step`]), a reference coercion's
//! [`Fact::CoerceStep`](super::Fact::CoerceStep)s of the coerced node
//! ([`Body::overloaded_coercion`], rustc's `coerce_borrowed_pointer`);.

use super::TResult;
use super::body::{Body, PFact};
use super::infer::{Projection, T, VarKind, View};
use super::method::{MAX_DEREFS, NO_METHOD};
use super::solve::{self, Outcome};
use super::traits::Lang;
use super::ty::{List, Subst, TyKind};
use super::useneeds::{RegionUse, STEP_COERCE};
use crate::edition::Edition;
use crate::names::NONE;
use crate::syntax::NodeId;

/// A join's branch ([`Body::deref_target_branch`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Branch {
    First,
    Later,
}

impl Body<'_, '_> {
    /// Overloaded dereference `node` of `base` (below `derefs` references)
    /// through a source core's `Deref`: the call's referent, or `None`
    /// without the language trait.
    pub(super) fn source_deref(&mut self, node: NodeId, base: T, derefs: u8) -> TResult<Option<T>> {
        let Some(member) = self.cx.lang_member(Lang::Deref, "deref") else {
            return Ok(None);
        };
        let at = (self.facts.len(), self.region_uses.len());
        let result = self.trait_method_call(node, member, &[base], derefs, 1)?;
        self.index_calls
            .insert(node.index(), (base, base, derefs, at));
        match self.view(result) {
            View::Reference(_, _, referent) => Ok(Some(referent)),
            _ => Err(self.error(node, super::UNSUPPORTED)),
        }
    }

    /// Whether a value of type `t` may take overloaded steps: a source
    /// core declares `Deref` and `t` is known.
    pub(super) fn derefs_overloaded(&mut self, t: T) -> bool {
        self.cx.sourced()
            && self.cx.out.traits.lang_trait(Lang::Deref).is_some()
            && !matches!(self.view(t), View::Var(_))
    }

    /// Whether field `text` of a value of type `t` takes an overloaded
    /// step: `t` lacks it, and `Deref` may hold for `t` (rustc's
    /// autoderef stops at a type without an implementation, whose missing
    /// field is the error: `r.1` for `r: Rule`).
    pub(super) fn field_steps(&mut self, t: T, text: &str) -> TResult<bool> {
        if !self.derefs_overloaded(t) || self.has_field(t, text)? {
            return Ok(false);
        }
        self.implements_deref(t)
    }

    /// The types a typed receiver's `Self` can be within receiver steps
    /// `steps` beyond the steps themselves: below each `Pin` step's
    /// references and `Pin`s, and below alloc's `Box`, `Rc` and `Arc`
    /// (the receiver shapes [`Cx::receiver_referent`] admits). rustc
    /// assembles candidates from every autoderef step before probing the
    /// first: core's `self.as_pin_mut()` on `self: Pin<&mut SyncView<T>>`
    /// picks `SyncView`'s `self: Pin<&mut Self>` method by value, before
    /// the `Pin`'s overloaded step; alloc's `self.into_vec()` on `Box<[I],
    /// A>` picks `[T]`'s `self: Box<Self, A>` method by value, before the
    /// `Box`'s.
    pub(super) fn pinned_referents(&mut self, steps: &[T]) -> Vec<T> {
        let mut out: Vec<T> = Vec::new();
        if !self.cx.k.no_core {
            return out;
        }
        for &step in steps {
            let mut t = step;
            let mut pinned = false;
            loop {
                match self.view(t) {
                    View::Reference(_, _, referent) if pinned => t = referent,
                    View::Adt(def, targs)
                        if self.receiver_adt(def)
                            && self.inf.child_count(targs, &self.cx.out.types) > 0 =>
                    {
                        (t, pinned) = (self.inf.child(targs, &self.cx.out.types, 0), true);
                    }
                    _ => break,
                }
            }
            if pinned && !steps.contains(&t) && !out.contains(&t) {
                out.push(t);
            }
        }
        out
    }

    /// Whether ADT `def` is a receiver step's struct: an imported one with
    /// a `LegacyReceiver` impl, the crate's own `pin` language struct, or
    /// alloc's own `owned_box`, `Rc` or `Arc`.
    fn receiver_adt(&mut self, def: u32) -> bool {
        if let Some(&pin) = self.cx.pin_memo.get(&def) {
            return pin;
        }
        let cx = &mut *self.cx;
        let pin = cx.imported_receiver(def)
            || cx
                .item_lang_as(def, |s| matches!(s, "pin" | "owned_box").then_some(()))
                .is_some()
            || cx
                .item_attr_value(def, "rustc_diagnostic_item", |s| {
                    matches!(s, "Rc" | "Arc").then_some(())
                })
                .is_some();
        self.cx.pin_memo.insert(def, pin);
        pin
    }

    /// Whether `t: Deref` may hold: autoderef takes the step of an
    /// implementation whose own bounds an argument still unknown leaves
    /// open (`Arr<?T, ?N>` under `impl<T, N: Size> Deref for Arr<T, N>`).
    pub(super) fn implements_deref(&mut self, t: T) -> TResult<bool> {
        let Some(def) = self.cx.out.traits.lang_trait(Lang::Deref) else {
            return Ok(false);
        };
        Ok(self.select_goal(def, &[t], 0, None)? != Outcome::Failed)
    }
}

impl Body<'_, '_> {
    /// Whether a value of type `t` has field `text` itself, accessible or
    /// where no further step applies.
    pub(super) fn has_field(&mut self, t: T, text: &str) -> TResult<bool> {
        Ok(match self.view(t) {
            View::Tuple(children) => {
                let n = self.inf.child_count(children, &self.cx.out.types) as u32;
                super::aggr::tuple_index(text).is_some_and(|at| at < n)
            }
            View::Adt(def, _) => {
                self.cx.ready_fields(def)?;
                let a = self.cx.out.records.adts[self.cx.out.records.of_def[&def] as usize];
                match self.variant_field(a.first, text).filter(|_| !a.is_enum) {
                    Some(f) if self.field_accessible(f) => true,
                    // An inaccessible field stops the steps only where no
                    // `Deref` continues them (rustc's autoderef skips it:
                    // alloc's `&self.0` of `Box<ByteStr>` reads
                    // `ByteStr`'s public field, not `Box`'s private one).
                    Some(_) => !self.implements_deref(t)?,
                    None => false,
                }
            }
            _ => false,
        })
    }

    /// Field expression `node`'s overloaded steps from `t` (its base below
    /// the references its `AutoDeref` fact, recorded from fact position
    /// `facts`, counts): each step's call, then the references below its
    /// referent, until a type with field `text` or without `Deref`; the type the field is selected from. The last
    /// step is the node's call ([`Body::source_deref`]); earlier ones
    /// become its [`PFact::DerefStep`]s (`w.inner` for `w: W<W<In>>`,
    /// rustc's autoderef taking two overloaded steps), in
    /// [`Body::index_steps`] for a mutable use.
    pub(super) fn field_deref(
        &mut self,
        node: NodeId,
        t: T,
        facts: usize,
        text: &str,
    ) -> TResult<T> {
        let mut derefs = self.take_autoderef(node, facts);
        let (mut base, mut steps) = (t, Vec::new());
        loop {
            let at = (self.facts.len(), self.region_uses.len());
            let Some(referent) = self.source_deref(node, base, derefs)? else {
                return Err(self.error(node, super::UNSUPPORTED));
            };
            if self.cx.types_view {
                self.types_view_deref_step(node, base);
            }
            let facts = self.facts.len();
            let inner = self.autoderef(node, referent)?;
            if steps.len() + 1 >= STEP_COERCE as usize || !self.field_steps(inner, text)? {
                if !steps.is_empty() {
                    self.index_steps.insert(node.index(), steps);
                }
                return Ok(inner);
            }
            steps.push(self.call_to_step(node, at, (base, derefs), steps.len() as u8));
            derefs = self.take_autoderef(node, facts);
            base = inner;
        }
    }

    /// The plain types view's overloaded step of field `node` from `base`
    /// (`source-field-autorefs/raw-warn`): `deref`'s late-bound lifetime
    /// at a fresh `call-argument` region, and the base borrowed at a
    /// fresh `expression-borrow` region meeting its formal by a
    /// same-shape coercion; the call itself prints no operation row. A
    /// body typed as the semantic view's has instantiated the formal.
    fn types_view_deref_step(&mut self, node: NodeId, base: T) {
        let call = match self.cx.semantics {
            true => self.deref_call(node),
            false => None,
        };
        let formal = match call {
            Some((callee, formal)) => {
                self.list_deref_call(callee, formal);
                formal
            }
            None => {
                let argument = self.fresh_region(node, "call-argument");
                self.reference(false, argument, base)
            }
        };
        let region = self.fresh_region(node, "expression-borrow");
        // The borrow interns as the body ends, after the call's types.
        let borrowed = self
            .inf
            .shape(super::infer::Shape::Reference(false, region, base));
        self.lazy_borrows.insert(borrowed, ());
        if let Some(expected) = self.complete(formal) {
            self.lazy_coercion(node, borrowed, expected, "same-shape");
        }
    }

    /// The callee and the formal receiver of the dereference call just
    /// recorded at `node`.
    fn deref_call(&mut self, node: NodeId) -> Option<(T, T)> {
        let (mut callee, mut signature) = (None, None);
        for &(n, ref fact) in self.facts.iter().rev() {
            match *fact {
                _ if n != node.index() => {}
                PFact::Method { callee: c, .. } => callee = callee.or(Some(c)),
                PFact::Call { signature: s } => signature = signature.or(Some(s)),
                _ => {}
            }
            if let (Some(callee), Some(signature)) = (callee, signature) {
                let View::Function { params, .. } = self.view(signature) else {
                    return None;
                };
                return Some((callee, self.inf.child(params, &self.cx.out.types, 0)));
            }
        }
        None
    }

    /// Lists the item `callee` of a dereference call and its declared
    /// result at the lifetime of the formal receiver `formal`, which the
    /// call instantiates before it normalizes it (`&'1 <Wrap as
    /// Deref>::Target`).
    fn list_deref_call(&mut self, callee: T, formal: T) {
        let (Some(item), View::Reference(_, region, _)) = (self.resolve(callee), self.view(formal))
        else {
            return;
        };
        let types = &mut self.cx.out.types;
        if let TyKind::FnItem { def, targs, .. } = types.kind(item)
            && let TyKind::FnItem { sig, .. } = types.kind(self.cx.out.def_ty[def as usize])
            && let TyKind::Function { result, .. } = types.kind(sig)
        {
            let targs = types.list(targs).to_vec();
            let at = Subst {
                regions: Some(&[region]),
                types: &targs,
            };
            types.subst(result, at);
        }
    }

    /// Field expression `node`'s builtin steps through alloc's `Box`
    /// (rustc's `builtin_deref` in autoderef) from `t`, its base below
    /// the references its `AutoDeref` fact (recorded from fact position
    /// `facts`) counts: a box without field `text` (its own `0` and `1`
    /// in `boxed.rs`) derefs to its pointee and on through references,
    /// one count of steps the place follows by type.
    pub(super) fn box_field_steps(
        &mut self,
        node: NodeId,
        mut t: T,
        facts: usize,
        text: &str,
    ) -> TResult<T> {
        let boxed = self.cx.k.owned_box_def();
        if boxed == crate::names::NONE {
            return Ok(t);
        }
        while let View::Adt(def, targs) = self.view(t) {
            if def != boxed
                || self.inf.child_count(targs, &self.cx.out.types) == 0
                || self.has_field(t, text)?
            {
                break;
            }
            let count = self.take_autoderef(node, facts) + 1;
            let mark = self.facts.len();
            t = self.autoderef(node, self.inf.child(targs, &self.cx.out.types, 0))?;
            let count = count + self.take_autoderef(node, mark);
            self.fact(node, super::body::PFact::AutoDeref(u32::from(count)));
        }
        Ok(t)
    }

    /// Index expression `node`'s builtin steps from its base of type `t`
    /// through references and at least one `Box` to an array or slice,
    /// counted as [`Body::box_field_steps`] counts a field's (distinct
    /// elements' fields are distinct places, as in rustc); its element.
    pub(super) fn box_index_steps(&mut self, node: NodeId, t: T) -> Option<T> {
        let boxed = self.cx.k.owned_box_def();
        let (mut at, mut count, mut through) = (t, 0, false);
        loop {
            at = match self.view(at) {
                View::Reference(_, _, referent) => referent,
                View::Adt(def, targs)
                    if def == boxed && self.inf.child_count(targs, &self.cx.out.types) > 0 =>
                {
                    through = true;
                    self.inf.child(targs, &self.cx.out.types, 0)
                }
                View::Array(elem, _) | View::ArrayN(elem, _) | View::Slice(elem) if through => {
                    self.fact(node, PFact::AutoDeref(count));
                    return Some(elem);
                }
                _ => return None,
            };
            count += 1;
        }
    }

    /// Removes field `node`'s `AutoDeref` fact recorded from fact
    /// position `facts`; its count (0 without one).
    fn take_autoderef(&mut self, node: NodeId, facts: usize) -> u8 {
        let at = (facts..self.facts.len()).find(|&i| {
            self.facts[i].0 == node.index() && matches!(self.facts[i].1, PFact::AutoDeref(_))
        });
        match at.map(|i| self.facts.remove(i).1) {
            Some(PFact::AutoDeref(n)) => n as u8,
            _ => 0,
        }
    }

    /// Makes `node`'s dereference call recorded from positions `at` (of
    /// `base` below `derefs` references) its step `k`: the `Method` fact
    /// becomes the [`PFact::DerefStep`], the `Call` fact is retracted and
    /// the callee's use is the step's; the step fact's position.
    fn call_to_step(
        &mut self,
        node: NodeId,
        (facts, uses): (usize, usize),
        (base, derefs): (T, u8),
        k: u8,
    ) -> usize {
        self.index_calls.remove(&node.index());
        let (mut method, mut signature) = (None, None);
        for i in facts..self.facts.len() {
            match self.facts[i] {
                (n, PFact::Method { callee, .. }) if n == node.index() && method.is_none() => {
                    method = Some((i, callee))
                }
                (n, PFact::Call { signature: s }) if n == node.index() && signature.is_none() => {
                    signature = Some(s);
                    self.facts[i].1 = PFact::Retracted;
                }
                _ => {}
            }
        }
        let (Some((at, callee)), Some(signature)) = (method, signature) else {
            unreachable!("a dereference call records its callee and signature");
        };
        self.facts[at].1 = PFact::DerefStep {
            callee,
            signature,
            derefs,
            base,
        };
        for u in &mut self.region_uses[uses..] {
            if u.0 == node
                && let RegionUse::Callee(c) = u.1
            {
                u.1 = RegionUse::Step(c, k);
            }
        }
        at
    }
}

impl Body<'_, '_> {
    /// A method call `node`'s overloaded autoderef step from `last`, the
    /// final type of its receiver's steps so far, `derefs` references
    /// below the receiver or the previous step's referent: when `last`
    /// implements a source core's `Deref`, the step's `deref` call,
    /// recorded as the call's next [`PFact::DerefStep`]; its referent.
    pub(super) fn receiver_deref(
        &mut self,
        node: NodeId,
        last: T,
        derefs: u8,
    ) -> TResult<Option<T>> {
        if self.receiver_derefs.len() >= STEP_COERCE as usize
            || !self.derefs_overloaded(last)
            || !self.implements_deref(last)?
        {
            return Ok(None);
        }
        let Some(member) = self.cx.lang_member(Lang::Deref, "deref") else {
            return Ok(None);
        };
        let k = self.receiver_derefs.len() as u8;
        let (at, result) = self.step_call(node, member, last, (derefs, 1), (k, false))?;
        self.receiver_derefs.push(at);
        match self.view(result) {
            View::Reference(_, _, referent) => Ok(Some(referent)),
            _ => Err(self.error(node, super::UNSUPPORTED)),
        }
    }

    /// Step `k` of call `node`'s receiver (of its coercion, `coerce`):
    /// trait member `member`'s call on `base` (below `derefs` references,
    /// borrowed per `borrow`), its `Method` and `Call` facts made the
    /// step's and its callee use the step's; the step fact's position and
    /// the call's result.
    pub(super) fn step_call(
        &mut self,
        node: NodeId,
        member: (u32, u32),
        base: T,
        (derefs, borrow): (u8, u8),
        (k, coerce): (u8, bool),
    ) -> TResult<(usize, T)> {
        let (facts, uses) = (self.facts.len(), self.region_uses.len());
        let result = self.trait_method_call(node, member, &[base], derefs, borrow)?;
        let (mut callee, mut signature) = (None, None);
        let added: Vec<(u32, PFact)> = self.facts.drain(facts..).collect();
        for (n, f) in added {
            match f {
                PFact::Method { callee: c, .. } if n == node.index() => callee = Some(c),
                PFact::Call { signature: s } if n == node.index() => signature = Some(s),
                _ => self.facts.push((n, f)),
            }
        }
        // A step's callee use is keyed apart from the node's own.
        let step = if coerce { STEP_COERCE + k } else { k };
        for u in &mut self.region_uses[uses..] {
            if u.0 == node
                && let RegionUse::Callee(c) = u.1
            {
                u.1 = RegionUse::Step(c, step);
            }
        }
        let (Some(callee), Some(signature)) = (callee, signature) else {
            unreachable!("a trait method call records its callee and signature");
        };
        let fact = match coerce {
            false => PFact::DerefStep {
                callee,
                signature,
                derefs,
                base,
            },
            true => PFact::CoerceStep {
                callee,
                signature,
                derefs,
            },
        };
        self.facts.push((node.index(), fact));
        Ok((self.facts.len() - 1, result))
    }

    /// Call `node`'s overloaded receiver steps (fact positions `steps`)
    /// under a mutable autoref: each `DerefMut::deref_mut(&mut place)`
    /// instead, in order (rustc's `convert_place_derefs_to_mutable` of
    /// the receiver's adjustments).
    pub(super) fn mutable_steps(&mut self, node: NodeId, steps: &[usize]) -> TResult<()> {
        let Some(member) = self.cx.lang_member(Lang::DerefMut, "deref_mut") else {
            return Err(self.error(node, super::solve::UNPROVED));
        };
        for (k, &at) in steps.iter().enumerate() {
            let PFact::DerefStep { derefs, base, .. } = self.facts[at].1 else {
                unreachable!("a receiver step");
            };
            self.facts[at].1 = PFact::Retracted;
            let k = k as u8;
            // The new call's use takes the shared one's place (later
            // positions, as an overloaded call's, stay put).
            let old = self
                .region_uses
                .iter()
                .position(|u| u.0 == node && matches!(u.1, RegionUse::Step(_, j) if j == k));
            let uses = self.region_uses.len();
            self.step_call(node, member, base, (derefs, 2), (k, false))?;
            if let Some(old) = old
                && self.region_uses.len() > uses
            {
                self.region_uses.swap_remove(old);
            }
        }
        Ok(())
    }
}

impl Body<'_, '_> {
    /// A reference coercion at `node` from `from` (whose referent is
    /// `x`) to `to` (whose referent is `y`) through a source core's
    /// `Deref` (rustc's `coerce_borrowed_pointer` over `Autoderef`'s
    /// overloaded steps): from `x`, builtin dereferences of references
    /// (mutable ones toward a mutable target) and overloaded steps until a
    /// step has `y`'s shape, each step a [`PFact::CoerceStep`] (`deref_mut`
    /// toward a mutable target), then the reborrow of the last step's
    /// referent. Whether it coerced: `false` when no step reaches `y`, which
    /// leaves none.
    pub(super) fn overloaded_coercion(
        &mut self,
        node: NodeId,
        (from, to): (T, T),
        (x, y): (T, T),
        mutable: bool,
    ) -> TResult<bool> {
        if !self.cx.sourced() || self.cx.out.traits.lang_trait(Lang::Deref).is_none() {
            return Ok(false);
        }
        // A shared reference already of the target's referent takes no
        // step: the caller coerces the value itself, as without `Deref`
        // (the reference: no reborrow of `*self` as `Self` in `impl<T>
        // Clone for &T`).
        if !mutable && self.same_shape(x, y) {
            return Ok(false);
        }
        // A partly inferred source or target meets the first step that
        // unifies with it ([`Body::derefs_toward`]).
        let x = self.resolve(x).map_or(x, T::canon);
        let y = self.resolve(y).map_or(y, T::canon);
        let open = x.as_canon().is_none() || y.as_canon().is_none();
        if matches!(self.view(x), View::Var(_)) || self.is_general(y) {
            return Ok(false);
        }
        // A block's tail or a group's operand takes the coercion (its
        // place); a failure is the outer node's.
        let mut outer = Vec::new();
        let mut node = node;
        while let crate::syntax::Kind::Block {
            tail: Some(inner), ..
        }
        | crate::syntax::Kind::Group(inner) = self.ast.node(node).kind
        {
            outer.push(node);
            node = inner;
        }
        let lang = if mutable {
            (Lang::DerefMut, "deref_mut")
        } else {
            (Lang::Deref, "deref")
        };
        let Some(member) = self.cx.lang_member(lang.0, lang.1) else {
            return Ok(false);
        };
        let (facts, uses) = (self.facts.len(), self.region_uses.len());
        let coerced = self.coercion_steps(node, member, (from, to), (x, y, open), mutable)?;
        if !coerced {
            self.retract_reborrows(facts..self.facts.len());
            self.region_uses.truncate(uses);
        }
        for n in outer.into_iter().filter(|_| coerced) {
            self.record(n, to);
        }
        Ok(coerced)
    }

    /// The steps of [`Body::overloaded_coercion`] from `x` to `y` through
    /// trait method `member`, one of them still `open`, and their reborrow.
    fn coercion_steps(
        &mut self,
        node: NodeId,
        member: (u32, u32),
        (from, to): (T, T),
        (x, y, open): (T, T, bool),
        mutable: bool,
    ) -> TResult<bool> {
        let (mut current, mut derefs) = (x, 1u8);
        for k in 0..STEP_COERCE {
            while !self.meets_target(current, y, open) {
                match self.view(current) {
                    View::Reference(m, _, inner) if (m || !mutable) && derefs < u8::MAX => {
                        current = inner;
                        derefs += 1;
                    }
                    _ => break,
                }
            }
            if self.meets_target(current, y, open) {
                let (mut from, mut current, mut y) = (from, current, y);
                if open {
                    self.unify(node, current, y)?;
                    // The unification may complete the source.
                    let known = |b: &mut Self, t: T| b.resolve(t).map_or(t, T::canon);
                    (from, current, y) = (known(self, from), known(self, current), known(self, y));
                }
                self.open_reborrow(node, (from, to), mutable, (current, y, derefs))?;
                return Ok(true);
            }
            if !self.derefs_overloaded(current) || !self.implements_deref(current)? {
                return Ok(false);
            }
            let (_, result) = self.step_call(
                node,
                member,
                current,
                (derefs, if mutable { 2 } else { 1 }),
                (k, true),
            )?;
            current = match self.view(result) {
                View::Reference(_, _, referent) => {
                    self.resolve(referent).map_or(referent, T::canon)
                }
                _ => return Err(self.error(node, super::UNSUPPORTED)),
            };
            derefs = 1;
        }
        Ok(false)
    }
}

impl Body<'_, '_> {
    /// Whether a deref coercion's step `current` is its target `y`: the
    /// same shape, or (an `open` target) one it unifies with.
    fn meets_target(&mut self, current: T, y: T, open: bool) -> bool {
        match open {
            true => self.referents_unify(current, y),
            false => self.same_shape(current, y),
        }
    }

    /// Whether `t` is an undecided type (a number's is known to be one,
    /// `&Box::new(1)` as `&{integer}`).
    fn is_general(&mut self, t: T) -> bool {
        matches!(self.view(t), View::Var(v) if self.inf.var_kind(v) == VarKind::General)
    }

    /// Which of reference branches `a` and `b` of a join, each its
    /// mutability and its referent, the other deref coerces to (rustc's
    /// `try_find_coercion_lub`): the first when the later branch reaches
    /// it, else the later (`if c { "a" } else { &string }` and its
    /// converse are `&str`).
    pub(super) fn deref_target_branch(
        &mut self,
        (m1, x): (bool, T),
        (m2, y): (bool, T),
    ) -> TResult<Option<Branch>> {
        if (m2 || !m1) && self.derefs_onto(y, x, m1)? {
            return Ok(Some(Branch::First));
        }
        let later = (m1 || !m2) && self.derefs_onto(x, y, m2)?;
        Ok(later.then_some(Branch::Later))
    }

    /// Whether dereferences of `x`, at least one, reach `y`: of references
    /// (mutable ones toward a `mutable` target) and through a source
    /// core's `Deref`. Nothing this infers stays.
    pub(super) fn derefs_onto(&mut self, x: T, y: T, mutable: bool) -> TResult<bool> {
        if matches!(self.view(x), View::Var(_)) || self.is_general(y) {
            return Ok(false);
        }
        self.inf.probe();
        let found = self.deref_steps_meet(x, y, mutable);
        self.inf.rollback();
        found
    }

    fn deref_steps_meet(&mut self, mut at: T, y: T, mutable: bool) -> TResult<bool> {
        for _ in 0..STEP_COERCE {
            at = match self.view(at) {
                View::Reference(m, _, inner) if m || !mutable => inner,
                View::Reference(..) | View::Var(_) => return Ok(false),
                _ => match self.deref_referent(at)? {
                    Some(target) => target,
                    None => return Ok(false),
                },
            };
            if self.same_shape(at, y) || self.referents_unify(at, y) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Refuses method call `node` of `name` while its receiver `recv`
    /// dereferences to a type still unknown once the pending goals and
    /// projections have been tried: whichever step would declare the
    /// method, the unknown type's own could come first (rustc's `opt_bad_ty`
    /// of the receiver's autoderef steps, E0282). An unknown receiver
    /// itself has the methods of the traits in scope, each an undecided
    /// obligation.
    pub(super) fn known_receiver(&mut self, node: NodeId, recv: T, name: &str) -> TResult<()> {
        if recv.as_canon().is_some()
            || self.has_pending_family_projection(recv)
            || !self.derefs_unknown(recv)?
        {
            return Ok(());
        }
        if !self.goals.is_empty() {
            self.process_goals()?;
        }
        if self.inf.has_projection_work() {
            self.normalize_projections()?;
        }
        if !self.derefs_unknown(recv)? {
            return Ok(());
        }
        let general = self.is_general(recv);
        let message = match general && !self.lexical_members(name, false).is_empty() {
            true => solve::UNPROVED,
            false => self.missing_method(name, &[recv]),
        };
        // (A course unit's words for a name no trait has stay.)
        let message = match message {
            NO_METHOD if !general => super::ANNOTATIONS_NEEDED,
            message => message,
        };
        Err(self.error(node, message))
    }

    /// Whether the dereferences of `t` end at an undecided type. Nothing
    /// this infers stays.
    fn derefs_unknown(&mut self, t: T) -> TResult<bool> {
        self.inf.probe();
        let unknown = self.ends_unknown(t);
        self.inf.rollback();
        unknown
    }

    /// [`Body::derefs_unknown`]'s walk. A raw pointer is dereferenced too,
    /// except that edition 2015 only warns of an undecided pointee
    /// (rustc's `tyvar_behind_raw_pointer`).
    fn ends_unknown(&mut self, mut t: T) -> TResult<bool> {
        for _ in 0..MAX_DEREFS {
            t = match self.view(t) {
                View::Var(_) => {
                    return Ok(self.is_general(t) && !self.has_pending_family_projection(t));
                }
                View::Reference(_, _, referent) => referent,
                View::Pointer(_, pointee) if self.cx.k.edition_of(self.file) != Edition::E2015 => {
                    pointee
                }
                _ if !self.has_vars(t) => return Ok(false),
                _ => match self.deref_referent(t)? {
                    Some(target) => target,
                    None => return Ok(false),
                },
            };
        }
        Ok(false)
    }

    /// `<t as Deref>::Target` of a type that implements a source core's
    /// `Deref`, looked up in a probe. The target may be another
    /// projection (`type Target = T::Target`), which no pass settles
    /// before the probe ends: its value is looked up here.
    fn deref_referent(&mut self, t: T) -> TResult<Option<T>> {
        if !self.derefs_overloaded(t) || !self.implements_deref(t)? {
            return Ok(None);
        }
        let traits = &self.cx.out.traits;
        let Some(owner) = traits.lang_trait(Lang::Deref) else {
            return Ok(None);
        };
        let decl = &traits.decls[traits.of_def[&owner] as usize];
        let Some(&def) = decl.assoc.first() else {
            return Ok(None);
        };
        let p = Projection {
            var: t,
            def,
            owner,
            args: List::EMPTY,
            targs: vec![t],
            done: false,
            depth: 0,
            node: NONE,
            site: NONE,
            bound: NONE,
            use_at: NONE,
            brought: NONE,
            origin: NONE,
            mapped: false,
            goal_at: NONE,
            equality: false,
            condition: false,
            given: false,
            quantified: false,
            equated: false,
            value: NONE,
            binder: 0,
            pointers: 0,
            scope: 0,
            placed: 0,
        };
        let mark = self.inf.projections.len();
        let mut target = self.normalize_one(&p);
        for _ in 0..MAX_DEREFS {
            let Some(t) = target else { break };
            let at = self.inf.shallow(t);
            if !matches!(self.view(at), View::Var(_)) {
                break;
            }
            let own = (mark..self.inf.projections.len())
                .find(|&k| self.inf.shallow(self.inf.projections[k].var) == at);
            let Some(k) = own else { break };
            let p = self.inf.projections[k].clone();
            match self.normalize_one(&p) {
                Some(value) if self.inf.shallow(value) != at => target = Some(value),
                _ => break,
            }
        }
        Ok(target)
    }

    /// Whether a reference coercion between referents `x` and `y` may take
    /// overloaded `Deref` steps: a source core's, both known and of
    /// different shapes (a target the inference built still: `&mut ?T`
    /// whose `T` the call's expected output decided, core `cell.rs`'s
    /// `mem::replace(&mut self.borrow_mut(), t)`).
    pub(super) fn derefs_toward(&mut self, x: T, y: T) -> bool {
        if !self.cx.sourced() || self.cx.out.traits.lang_trait(Lang::Deref).is_none() {
            return false;
        }
        match (self.resolve(x), self.resolve(y)) {
            (Some(x), Some(y)) => !self.same_shape(T::canon(x), T::canon(y)),
            // A partly inferred referent the other cannot meet (alloc's
            // `Hole::new(&mut self.data, pos)`: `&mut Vec<T, A>` as `&mut
            // [?T]`; `self.split_leaf_data(&mut new_node)`: `&mut
            // Box<LeafNode<?K, ?V>, A>` as `&mut LeafNode<K, V>`; rustc's
            // autoderef probes each step).
            _ => {
                !matches!(self.view(x), View::Var(_))
                    && !self.is_general(y)
                    && !self.referents_unify(x, y)
            }
        }
    }
}

impl Body<'_, '_> {
    /// Whether an index base of type `base` takes an overloaded `Deref`
    /// step (rustc's `lookup_indexing` over `Autoderef`'s steps): it
    /// implements a source core's `Deref` and has no `Index` of any key. A
    /// key that its own `Index` does not take is an error, not a reason to
    /// index what it dereferences to.
    pub(super) fn index_derefs(&mut self, base: T) -> TResult<bool> {
        if !self.derefs_overloaded(base) || !self.implements_deref(base)? {
            return Ok(false);
        }
        let Some(index) = self.cx.out.traits.lang_trait(Lang::Index) else {
            return Ok(false);
        };
        let key = self.inf.new_var(VarKind::General);
        self.inf.probe();
        let outcome = self.select_goal(index, &[base, key], 0, None);
        self.inf.rollback();
        Ok(outcome? == Outcome::Failed)
    }

    /// Whether no overloaded place operation (an index or dereference
    /// call, or an index base's `Deref` step) awaits a mutable use.
    pub(super) fn place_calls_empty(&self) -> bool {
        self.index_calls.is_empty() && self.index_steps.is_empty()
    }

    /// Index expression `node`'s overloaded base step from `base` (below
    /// `derefs` references of the previous place) as its `k`th; its
    /// fact's position and its referent.
    pub(super) fn index_step(
        &mut self,
        node: NodeId,
        base: T,
        derefs: u8,
        k: u8,
    ) -> TResult<(usize, T)> {
        let Some(member) = self.cx.lang_member(Lang::Deref, "deref") else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        let (at, result) = self.step_call(node, member, base, (derefs, 1), (k, false))?;
        match self.view(result) {
            View::Reference(_, _, referent) => {
                Ok((at, self.resolve(referent).map_or(referent, T::canon)))
            }
            _ => Err(self.error(node, super::UNSUPPORTED)),
        }
    }
}
