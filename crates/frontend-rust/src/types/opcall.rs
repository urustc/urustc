//! Overloaded operators: an operator whose operand is not a primitive
//! is the call of its library trait's method, as rustc's
//! `check_overloaded_binop` makes it.
//!
//! The reference's rule: a binary operator is overloaded once its `ops`
//! trait is published (an import or path names it) and its left
//! operand's type is not a primitive or a numeric variable; otherwise it
//! keeps attribute checking's builtin rules (`&a + 2u8` without `Add`
//! named is a type mismatch, `a + &2u8` for `a: u8` too). An overloaded
//! operator owes `L: Add<R>` at the operator, its value is `<L as
//! Add<R>>::Output`, and it is recorded as a method call whose receiver
//! is the left operand (by value) and whose argument is the right one:
//! the call facts body construction lowers, the ownership check moves
//! and the region check relates as any method call's.
//!
//! A `no_core` crate's builtin operation owes its operator's language
//! trait ([`SOURCE_LANGS`]), declared by the crate or a source core of
//! its graph. The reference's order: an arithmetic, bitwise or shift
//! operator's after both operands are typed and before they meet (`a +
//! true` is the operator's error); a comparison's once its operands meet
//! (`a == true` is a type mismatch); a negation's (a negative literal
//! pattern's too) after its operand; an index's after the index is typed,
//! before the base's array test.

use super::body::{Body, OpClass, PFact};
use super::infer::{Projection, T, VarKind, View};
use super::solve::Outcome;
use super::ty::{TyId, TyKind};
use super::{Cx, TResult};
use crate::names::NONE;
use crate::names::library::{self, LibTrait};
use crate::syntax::{Kind, NodeId};

/// A mutable use, through a dereference or a mutable adjustment, of an
/// overloaded index whose `IndexMut` no path publishes (the reference's).
const LIBRARY_IMPL: &str = "operator requires its library trait implementation";
/// A place written mutably whose overloaded index has no `IndexMut`.
const MUTABLE_INDEX: &str = "mutable indexing requires an IndexMut implementation";

/// The language traits a `no_core` crate's builtin operations and
/// statics owe, by [`super::traits::Traits::source_langs`] bit: each
/// binary operator's in [`crate::names::library::op_index`] order, each
/// compound assignment's from [`LANG_ASSIGN`], then `neg`, `not`,
/// `index`, `eq`, `partial_ord` and `sync` (a non-`mut` static's).
pub(super) const SOURCE_LANGS: [&str; 26] = [
    "add",
    "sub",
    "mul",
    "div",
    "rem",
    "bitand",
    "bitor",
    "bitxor",
    "shl",
    "shr",
    "add_assign",
    "sub_assign",
    "mul_assign",
    "div_assign",
    "rem_assign",
    "bitand_assign",
    "bitor_assign",
    "bitxor_assign",
    "shl_assign",
    "shr_assign",
    "neg",
    "not",
    "index",
    "eq",
    "partial_ord",
    "sync",
];
pub(super) const LANG_ASSIGN: usize = 10;
pub(super) const LANG_NEG: usize = 20;
pub(super) const LANG_NOT: usize = 21;
pub(super) const LANG_INDEX: usize = 22;
pub(super) const LANG_EQ: usize = 23;
pub(super) const LANG_ORD: usize = 24;
pub(super) const LANG_SYNC: usize = 25;
/// A static's `Sync` obligation without the `sync` language item
/// (rustc's `require_lang_item` message).
pub(super) const SYNC_MISSING: &str = "requires `sync` lang_item";

/// The [`SOURCE_LANGS`] item comparison `op` owes.
pub(super) fn comparison_lang(op: crate::syntax::BinOp) -> usize {
    use crate::syntax::BinOp::{Eq, Ne};
    if matches!(op, Eq | Ne) {
        LANG_EQ
    } else {
        LANG_ORD
    }
}

/// Comparison `op`'s [`SOURCE_LANGS`] item and its method.
pub(super) fn comparison_method(op: crate::syntax::BinOp) -> (usize, &'static str) {
    use crate::syntax::BinOp::*;
    let name = match op {
        Eq => "eq",
        Ne => "ne",
        Lt => "lt",
        Le => "le",
        Gt => "gt",
        _ => "ge",
    };
    (comparison_lang(op), name)
}

/// An overloaded binary operator with an operand of unknown type
/// ([`Body::settle_open_operators`]).
pub(super) struct OpenOperator {
    node: NodeId,
    operands: (T, T),
    /// Where its call's facts start.
    facts: usize,
    /// Its callee's region use.
    region_use: Option<usize>,
}

/// The [`SOURCE_LANGS`] bit of language item `spelling` (0 for others).
pub(super) fn source_lang_bit(spelling: &str) -> u32 {
    SOURCE_LANGS
        .iter()
        .position(|&s| s == spelling)
        .map_or(0, |at| 1 << at)
}

/// The [`SOURCE_LANGS`] bits of the operators file `ast` writes (a
/// source client's operator traits, declared from its source core).
pub(super) fn written_operators(ast: &crate::syntax::Ast) -> u32 {
    use crate::syntax::{BinOp, UnOp};
    let mut bits = 0u32;
    for n in ast.nodes() {
        let at = match n.kind {
            Kind::Binary { op, .. } => match op {
                BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                    comparison_lang(op)
                }
                BinOp::And | BinOp::Or | BinOp::Assign => continue,
                op => match (library::op_index(op), library::assign_index(op)) {
                    (Some(at), _) => at,
                    (None, Some(at)) => LANG_ASSIGN + at,
                    (None, None) => continue,
                },
            },
            Kind::Unary {
                op: UnOp::Negate, ..
            } => LANG_NEG,
            Kind::Unary { op: UnOp::Not, .. } => LANG_NOT,
            Kind::Index { .. } => LANG_INDEX,
            _ => continue,
        };
        bits |= 1 << at;
    }
    bits
}

impl Cx<'_> {
    /// Whether a `no_core` crate lacks [`SOURCE_LANGS`] item `lang`.
    pub(super) fn lacks_source_lang(&self, lang: usize) -> bool {
        self.k.no_core && self.out.traits.source_langs & 1 << lang == 0
    }

    /// A `no_core` crate's own [`SOURCE_LANGS`] trait `lang` and its
    /// method `method`.
    pub(super) fn source_op_member(&self, lang: usize, method: &str) -> Option<(u32, u32)> {
        let def = *self.out.traits.source_defs.get(&(lang as u32))?;
        let name = self.k.names.find(method)?;
        self.out
            .traits
            .member_named
            .get(&(def, name.0))
            .map(|&m| (def, m))
    }
}

impl Body<'_, '_> {
    /// The source trait method operator `lang` of [`SOURCE_LANGS`] calls
    /// when one of its operands' types `operands` is not a primitive or
    /// variable (rustc's `is_builtin_binop`: `a / b` for `T: Div`, `a + b`
    /// for `b: &u32`), as the library's; primitive operands keep the
    /// builtin operation. The reference owes the trait for those too (`u32
    /// / u32` without an impl fails; known differences). An operand of
    /// unknown type is decided by what is pending first, as rustc resolves
    /// it before the test; one that stays unknown is no primitive either:
    /// `|a, b| a + b` calls the trait of whatever the operands become
    /// ([`Body::open_operators`]), and a pending projection is rigid
    /// (`bits >> n` for `bits: <F as Float>::Int`).
    pub(super) fn source_overload(
        &mut self,
        lang: usize,
        operands: &[T],
    ) -> TResult<Option<(u32, u32)>> {
        if self.cx.out.traits.source_defs.is_empty() {
            return Ok(None);
        }
        for &t in operands {
            if self.is_type_var(t) {
                self.progress_goals_for(t)?;
                self.normalize_projections()?;
            }
        }
        let primitive = |b: &mut Self, t: T| match b.view(t) {
            View::Prim | View::Never => true,
            View::Var(var) => b.inf.var_kind(var) != VarKind::General,
            _ => false,
        };
        if operands.iter().all(|&t| primitive(self, t)) {
            return Ok(None);
        }
        Ok(self.cx.source_op_member(lang, SOURCE_LANGS[lang]))
    }

    /// A `no_core` crate's builtin operation `node` owes [`SOURCE_LANGS`]
    /// item `lang`.
    pub(super) fn source_operator(&self, node: NodeId, lang: usize) -> TResult<()> {
        if !self.cx.lacks_source_lang(lang) {
            return Ok(());
        }
        Err(self.error(
            node,
            match lang {
                LANG_NEG => "source - requires its actual Neg language declaration",
                LANG_NOT => "source ! requires its actual Not language declaration",
                LANG_EQ | LANG_ORD => "source comparison requires its actual language declaration",
                _ => "source binary operator requires its actual language declaration",
            },
        ))
    }

    /// The published operator trait overloading binary operator `op`
    /// for a left operand of type `tl`, if any.
    pub(super) fn overloaded_binop(&mut self, op: crate::syntax::BinOp, tl: T) -> Option<LibTrait> {
        let index = library::op_index(op)?;
        let t = self.cx.k.library.op_trait(index)?;
        let primitive = matches!(self.view(tl), View::Prim | View::Never | View::Var(_));
        (!primitive).then_some(t)
    }

    /// The published operator trait overloading binary operator `op` of
    /// a primitive left operand for a right operand of type `tr` that is
    /// not one (`1u32 << &3usize`, `2 * W(1)`: `borrowed-shifts`).
    pub(super) fn overloaded_right(&mut self, op: crate::syntax::BinOp, tr: T) -> Option<LibTrait> {
        match self.view(tr) {
            View::Prim | View::Never | View::Var(_) => None,
            _ => {
                let index = library::op_index(op)?;
                self.cx.k.library.op_trait(index)
            }
        }
    }

    /// The method call of binary operator `op` of trait `t` over the
    /// typed operands `args`, the left a primitive: a number of open type
    /// takes the builtin operator's result ([`Self::relate_numbers`]).
    pub(super) fn primitive_binary(
        &mut self,
        node: NodeId,
        op: crate::syntax::BinOp,
        t: LibTrait,
        args: (T, T),
    ) -> TResult<T> {
        let result = self.operator_call(node, t, &[args.0, args.1], 0)?;
        self.relate_numbers(node, op, args, Some(result))?;
        Ok(result)
    }

    /// The published operator trait overloading unary operator `op` (`-`
    /// or `!`) for an operand of type `t`, if any: as a binary
    /// operator's left operand.
    pub(super) fn overloaded_unop(&mut self, negate: bool, t: T) -> Option<LibTrait> {
        use crate::names::library::{OP_NEG, OP_NOT};
        let lt = self
            .cx
            .k
            .library
            .op_trait(if negate { OP_NEG } else { OP_NOT })?;
        let primitive = matches!(self.view(t), View::Prim | View::Never | View::Var(_));
        (!primitive).then_some(lt)
    }

    /// The compound assignment trait overloading compound assignment `op`
    /// of a place of type `tp` by a value of type `tv`, if either is not
    /// a primitive, a variable or (the value) a reference (those keep
    /// attribute checking's and closure typing's rules). The reference
    /// owes the trait then whether or not an import or path names it (`c
    /// += 4u32` for a struct, tuple or array `c`, `x += C(4)` for `x:
    /// u32`); one no path names has no typed records, nor so any
    /// implementation.
    pub(super) fn overloaded_assign(
        &mut self,
        node: NodeId,
        op: crate::syntax::BinOp,
        tp: T,
        tv: T,
    ) -> TResult<Option<LibTrait>> {
        let Some(index) = library::assign_index(op) else {
            return Ok(None);
        };
        let builtin = |b: &mut Self, t: T, by_ref: bool| match b.view(t) {
            View::Prim | View::Never | View::Var(_) => true,
            View::Reference(..) => by_ref,
            _ => false,
        };
        if builtin(self, tp, false) && builtin(self, tv, true) {
            if matches!(self.view(tv), View::Reference(..)) {
                self.cx.assign_typed |= 1 << index;
            }
            return Ok(None);
        }
        let library = &self.cx.k.library;
        match library.assign_trait(index) {
            Some(t) if library.assign_looked & (1 << index) != 0 => Ok(Some(t)),
            _ => Err(self.error(node, super::solve::UNPROVED)),
        }
    }

    /// Types overloaded binary operator `node` of trait `t`: the right
    /// operand, then the method call over `[tl, tr]`.
    pub(super) fn overloaded_binary(
        &mut self,
        node: NodeId,
        t: LibTrait,
        tl: T,
        right: NodeId,
    ) -> TResult<T> {
        let tr = self.expr(right, super::body::Expect::None)?;
        self.operator_call(node, t, &[tl, tr], 0)
    }

    /// Types index expression `node` on a value of type `base` (its
    /// references peeled `derefs` times) whose type the published `Index`
    /// overloads: the index, then the call `Index::index(&base, index)`,
    /// whose result's referent is the place's type. A mutable use makes
    /// it `IndexMut::index_mut` ([`Body::index_mutably`]).
    pub(super) fn overloaded_index(
        &mut self,
        node: NodeId,
        base: T,
        derefs: u8,
        index: NodeId,
    ) -> TResult<Option<T>> {
        use crate::names::library::OP_INDEX;
        let Some(t) = self.cx.k.library.op_trait(OP_INDEX) else {
            return Ok(None);
        };
        if matches!(self.view(base), View::Prim | View::Never | View::Var(_)) {
            return Ok(None);
        }
        let ti = self.expr(index, super::body::Expect::None)?;
        // A borrowed key no implementation takes exactly coerces to the
        // shared reference they agree on, or the indexing is a mismatch.
        let mut key = ti;
        if matches!(self.view(ti), View::Reference(..))
            && self.query_goal(node, t.def, &[base, ti])? == Outcome::Failed
        {
            let input = self.inf.new_var(VarKind::General);
            key = self.key_input(node, t.def, base, input)?;
        }
        let result = if key != ti && matches!(self.view(key), View::Reference(false, ..)) {
            let coerced = self.coerce(index, ti, key);
            coerced.map_err(|e| self.error(node, e.message))?;
            self.key_call(node, (t.def, t.method), (base, derefs), key)?
        } else {
            let at = (self.facts.len(), self.region_uses.len());
            let result = self.operator_call_at(node, t, &[base, ti], derefs, 1)?;
            // An open literal stays recorded as its variable
            // ([`Body::open_index`]).
            let ti = self.inf.shallow(ti);
            self.index_calls
                .insert(node.index(), (base, ti, derefs, at));
            result
        };
        match self.view(result) {
            View::Reference(_, _, referent) => Ok(Some(referent)),
            _ => Err(self.error(node, super::UNSUPPORTED)),
        }
    }

    /// Whether the failed `Index` obligation of overloaded index `node` was
    /// owed for an integer literal that no single implementation accepts,
    /// so its `Output` had no complete input (`index-mut/literal-index-
    /// ambiguous`, `-mismatch`).
    pub(super) fn open_index(&mut self, node: NodeId, targs: &[T]) -> bool {
        let Some(&(_, ti, ..)) = self.index_calls.get(&node.index()) else {
            return false;
        };
        ti.as_canon().is_none()
            && targs.get(1) == Some(&ti)
            && match self.view(ti) {
                View::Var(var) => self.inf.var_kind(var) == VarKind::Int,
                View::Prim => {
                    let known = self.inf.shallow(ti).as_canon();
                    known.is_some_and(|t| super::ty::as_int(t).is_some())
                }
                _ => false,
            }
    }

    /// Makes the overloaded indexes of place `place`, written as a
    /// mutable place (an assignment's or compound assignment's target,
    /// `&mut`, `&raw mut`, a destructuring or `asm!` output), mutable
    /// ([`Body::index_mutably_as`]).
    pub(super) fn index_mutably(&mut self, place: NodeId) -> TResult<()> {
        self.index_mutably_as(place, true)
    }

    /// Makes the overloaded indexes of place `place` mutable: through
    /// groups, fields, indexes and dereferences of references (not of
    /// raw pointers: `index-mut/raw-deref-shared`), each calls
    /// `IndexMut::index_mut(&mut base, index)` and owes `IndexMut`
    /// (rustc's `convert_place_derefs_to_mutable`). Without a published
    /// `IndexMut`, a place written mutably (`written`) indexed directly
    /// is "mutable indexing requires an IndexMut implementation"
    /// (`index-mut/missing-mut`, `lookalike`: a lookalike trait is no
    /// exception); one reached through a dereference or adjusted
    /// mutably (a method receiver's autoref or reborrow, a coercion to
    /// `&mut`) lacks the operator's implementation
    /// (`reference-deref-missing`).
    pub(super) fn index_mutably_as(&mut self, place: NodeId, written: bool) -> TResult<()> {
        use crate::syntax::UnOp;
        let mut node = place;
        let mut through_deref = !written;
        loop {
            match self.ast.node(node).kind {
                Kind::Group(inner) => node = inner,
                // A source core's overloaded dereference is its
                // `deref_mut` language trait's.
                Kind::Field { value: operand, .. }
                | Kind::Unary {
                    op: UnOp::Deref,
                    operand,
                } if self.index_calls.contains_key(&node.index()) => {
                    // A field's earlier steps first.
                    if let Some(steps) = self.index_steps.remove(&node.index()) {
                        self.mutable_steps(node, &steps)?;
                    }
                    let (base, _, derefs, at) = self
                        .index_calls
                        .remove(&node.index())
                        .expect("a dereference call");
                    let Some(member) = self
                        .cx
                        .lang_member(super::traits::Lang::DerefMut, "deref_mut")
                    else {
                        return Err(self.error(node, super::solve::UNPROVED));
                    };
                    self.make_index_mut(node, member, &[base], derefs, at)?;
                    through_deref = true;
                    node = operand;
                }
                Kind::Field { value, .. } => node = value,
                Kind::Unary {
                    op: UnOp::Deref,
                    operand,
                } => {
                    // The operand was typed just before its place (its
                    // record is among the newest).
                    let key = operand.index();
                    let t = self.nodes.iter().rev().find(|r| r.0 == key).map(|r| r.1);
                    if t.is_some_and(|t| matches!(self.view(t), View::Pointer(..))) {
                        return Ok(());
                    }
                    through_deref = true;
                    node = operand;
                }
                Kind::Index { value, .. } => {
                    // Its base's overloaded `Deref` steps use
                    // `deref_mut` too.
                    if let Some(steps) = self.index_steps.remove(&node.index()) {
                        self.mutable_steps(node, &steps)?;
                    }
                    if let Some(&(base, ti, derefs, at)) = self.index_calls.get(&node.index()) {
                        if matches!(
                            self.view(base),
                            View::Array(..) | View::ArrayN(..) | View::Slice(_)
                        ) && self.is_range(ti)
                            && !self.cx.k.no_core
                        {
                            let call = (base, ti, derefs, at);
                            self.index_calls.remove(&node.index());
                            self.mutable_range(node, call);
                            node = value;
                            continue;
                        }
                        // A source core's is its `index_mut` language
                        // trait's ([`super::indexsource`]).
                        let Some(member) = self.cx.index_mut_member() else {
                            let message = match through_deref {
                                true => LIBRARY_IMPL,
                                false => MUTABLE_INDEX,
                            };
                            return Err(self.error(node, message));
                        };
                        self.index_calls.remove(&node.index());
                        self.make_index_mut(node, member, &[base, ti], derefs, at)?;
                    }
                    node = value;
                }
                _ => return Ok(()),
            }
        }
    }

    /// Records method call `node`'s `Method` fact. A mutable autoref of
    /// its receiver, after any dereferences, or the reborrow of a `&mut`
    /// receiver passed by value (`reborrow`; rustc's
    /// `pick_by_value_method` makes it `&mut *recv`) makes an overloaded
    /// index there use `IndexMut` (rustc's `apply_adjustments`
    /// `autoborrow_mut`: `w[0].bump()` for `Output = &mut C`).
    pub(super) fn method_fact(
        &mut self,
        node: NodeId,
        callee: T,
        (derefs, borrow): (u8, u8),
        unsize: bool,
        reborrow: bool,
    ) -> TResult<()> {
        if (borrow == 2 || reborrow) && !self.place_calls_empty() {
            let receiver = match self.ast.node(node).kind {
                Kind::MethodCall(id) => Some(self.ast.method(id).receiver),
                Kind::GenericMethodCall { receiver, .. } => Some(receiver),
                _ => None,
            };
            if let Some(receiver) = receiver {
                self.index_mutably_as(receiver, false)?;
            }
        }
        let method = PFact::Method {
            callee,
            derefs,
            borrow,
            unsize,
        };
        self.fact(node, method);
        Ok(())
    }

    /// A coercion of `node` from `from` to `to`: a `&mut` value coerced
    /// to a mutable reference type is reborrowed (rustc's
    /// `coerce_borrowed_pointer`), a mutable autoborrow whose place's
    /// overloaded indexes use `IndexMut` (`take(w[0])`, `let r: &mut C =
    /// w[0]`). A target still unknown takes the value itself.
    pub(super) fn coerced_mutably(&mut self, node: NodeId, from: T, to: T) -> TResult<()> {
        if self.place_calls_empty() || !matches!(self.view(from), View::Reference(true, ..)) {
            return Ok(());
        }
        match self.view(to) {
            View::Reference(true, ..) => self.index_mutably_as(node, false),
            _ => Ok(()),
        }
    }

    /// An initializer or scrutinee `value` matched against `pats`, one of
    /// which has an explicit `ref mut` binding, is a mutable place
    /// (rustc's `Needs::maybe_mut_place` of
    /// `contains_explicit_ref_binding`): its overloaded indexes use
    /// `IndexMut` (`let ref mut y = g[0]`, `match g[0] { ref mut y =>
    /// .. }`), which must be implemented
    /// (`index-mut/ref-mut-binding-shared`).
    pub(super) fn ref_mut_scrutinee(&mut self, value: NodeId, pats: &[NodeId]) -> TResult<()> {
        if self.place_calls_empty() {
            return Ok(());
        }
        let mut stack = pats.to_vec();
        while let Some(p) = stack.pop() {
            match self.ast.node(p).kind {
                Kind::Binding {
                    by_ref: true,
                    mutable: true,
                    ..
                } => return self.index_mutably(value),
                Kind::Binding { sub, .. } => stack.extend(sub),
                _ => crate::names::walk::children(self.ast, p, &mut stack),
            }
        }
        Ok(())
    }

    /// Rewrites overloaded index `node`'s facts and region use (from
    /// positions `at`) to the call of `IndexMut` trait `member`'s `index_mut`
    /// (its trait and method) over `targs`; an overloaded dereference's to
    /// `DerefMut::deref_mut`. The shared call's records lie at their
    /// positions, so a chain of n indexes is rewritten in O(n).
    fn make_index_mut(
        &mut self,
        node: NodeId,
        member: (u32, u32),
        targs: &[T],
        derefs: u8,
        (at, use_at): (usize, usize),
    ) -> TResult<()> {
        let end = self.facts.len();
        let uses = self.region_uses.len();
        self.trait_method_call(node, member, targs, derefs, 2)?;
        // The new region use takes the shared call's place.
        if self.region_uses.len() > uses
            && self.region_uses.get(use_at).is_some_and(|u| u.0 == node)
        {
            self.region_uses.swap_remove(use_at);
        }
        // So do its `Call` and `Method` facts.
        let new: Vec<(u32, PFact)> = self
            .facts
            .drain(end..)
            .filter(|f| matches!(f.1, PFact::Call { .. } | PFact::Method { .. }))
            .collect();
        let mut k = 0;
        for entry in &mut self.facts[at..end] {
            if k == new.len() {
                break;
            }
            if entry.0 == node.index()
                && matches!(entry.1, PFact::Call { .. } | PFact::Method { .. })
            {
                *entry = new[k];
                k += 1;
            }
        }
        Ok(())
    }

    /// Records operator `node` as the call of library trait `t`'s method
    /// over trait arguments `targs` (`Self` first), its receiver adjusted
    /// by `borrow` (0 by value, 1 shared, 2 mutable), owing `Self:
    /// Trait<..>` at the operator; the call's result type.
    pub(super) fn operator_call(
        &mut self,
        node: NodeId,
        t: LibTrait,
        targs: &[T],
        borrow: u8,
    ) -> TResult<T> {
        self.operator_call_at(node, t, targs, 0, borrow)
    }

    /// [`Body::operator_call`] whose receiver is dereferenced `derefs`
    /// times first.
    fn operator_call_at(
        &mut self,
        node: NodeId,
        t: LibTrait,
        targs: &[T],
        derefs: u8,
        borrow: u8,
    ) -> TResult<T> {
        self.trait_method_call(node, (t.def, t.method), targs, derefs, borrow)
    }

    /// Types comparison `node` (`==`, `!=`, `<`, `<=`, `>`, `>=`) of a
    /// left operand of type `tl`: the right operand, then the builtin
    /// comparison when both are primitives (or variables or `!`), else
    /// the call of `PartialEq::eq(&left, &right)` (`ne`, or
    /// `PartialOrd`'s `lt`, `le`, `gt`, `ge`), both operands borrowed
    /// (rustc's `check_overloaded_binop`; the reference overloads a
    /// comparison either of whose operands is not a primitive,: `3u32 ==
    /// S(1)` selects `impl PartialEq<S> for u32`, `1u8 == &1u8` owes `u8:
    /// PartialEq<&u8>`, `() == ()` owes `(): PartialEq`). An operand of
    /// unknown type (a general inference variable, not `{integer}` or
    /// `{float}`) is not a primitive either: `|a, b| a == b` calls `eq`
    /// whatever `a` becomes (rustc's lookup of an unresolved operand; the
    /// reference's call). The trait is typed at its first such use
    /// ([`Cx::ensure_cmp_typed`]).
    pub(super) fn comparison(
        &mut self,
        node: NodeId,
        op: crate::syntax::BinOp,
        tl: T,
        right: NodeId,
    ) -> TResult<Option<T>> {
        use crate::names::library::{CMP_PARTIAL_EQ, CMP_PARTIAL_ORD};
        use crate::syntax::BinOp::*;
        // A source core's comparison of a left operand that is no primitive
        // is rustc's `check_overloaded_binop`: the goal over a fresh right
        // type first, then the right operand coerced to what it decides
        // (std's `before == Some(b"")` for `before: Option<&[u8]>`, alloc's
        // `&key <= prev` for `prev: &mut K`, `f == item` for `f: fn(u8)`).
        if self.cx.k.no_core && !matches!(self.view(tl), View::Prim | View::Never | View::Var(_)) {
            let (lang, name) = comparison_method(op);
            self.source_operator(node, lang)?;
            if let Some(member) = self.cx.source_op_member(lang, name) {
                return self
                    .source_operator_call(node, member, tl, right, 1)
                    .map(|(_, result)| Some(result));
            }
        }
        let tr = self.expr(right, super::body::Expect::None)?;
        // An operand the pending goals or projections decide is resolved
        // with them first (rustc's `resolve_vars_with_obligations`:
        // `9u8.sub(2u8) == 7`, `w.v == 7` for `v: <u8 as A>::Out`).
        let general = |b: &mut Self, t: T| matches!(b.view(t), View::Var(var) if b.inf.var_kind(var) == VarKind::General);
        for t in [tl, tr] {
            if general(self, t) {
                self.progress_goals_for(t)?;
                self.normalize_projections()?;
            }
        }
        let lang = comparison_lang(op);
        if self.is_scalar(tl) && self.is_scalar(tr) {
            if let Err(e) = self.meet_operands(node, tl, tr) {
                return Err(self.unmet_operands(e, (lang, comparison_method(op).1), &[tl, tr]));
            }
            self.source_operator(node, lang)?;
            return Ok(None);
        }
        self.inf.guess(tl);
        self.inf.guess(tr);
        self.source_operator(node, lang)?;
        let (bit, index) = match op {
            Eq => (CMP_PARTIAL_EQ, 0),
            Ne => (CMP_PARTIAL_EQ, 1),
            Lt => (CMP_PARTIAL_ORD, 1),
            Le => (CMP_PARTIAL_ORD, 2),
            Gt => (CMP_PARTIAL_ORD, 3),
            _ => (CMP_PARTIAL_ORD, 4),
        };
        // A source core's own `eq` or `partial_ord` trait's method (the
        // library's comparison traits are declared in a `no_core` crate
        // too).
        let member = match self.cx.source_op_member(lang, comparison_method(op).1) {
            Some(member) => Some(member),
            None => self
                .cx
                .ensure_cmp_typed(bit)
                .map(|t| (t.def, t.method + index)),
        };
        let Some(member) = member else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        self.push_member_goal(node, member.0, vec![tl, tr], None);
        self.source_operator_result(node, member.1, (tl, tr), 1)
            .map(Some)
    }

    /// Whether `t` is a scalar or an open number, whose operators are
    /// builtin. `str` is none: it compares through its `PartialEq` impl, as
    /// rustc's (`text[a] == text[b]`, `*x == *y` for `x: &str`).
    pub(super) fn is_scalar(&mut self, t: T) -> bool {
        match self.view(t) {
            View::Prim => self.inf.shallow(t).as_canon() != Some(super::ty::STR),
            View::Never => true,
            View::Var(var) => self.inf.var_kind(var) != VarKind::General,
            _ => false,
        }
    }

    /// The mismatch `e` of the builtin operator whose trait and method a
    /// source core gives by `operator`, with what the trait says of the
    /// operands' types `targs`.
    #[cold]
    pub(super) fn unmet_operands(
        &mut self,
        e: super::TypeError,
        operator: (usize, &str),
        targs: &[T],
    ) -> super::TypeError {
        match self.cx.source_op_member(operator.0, operator.1) {
            Some((def, _)) => self.with_operands(e, def, targs),
            None => e,
        }
    }

    /// The mismatch of operator `node`'s operands `targs`, which its trait
    /// `def` does not take, when they are scalars: the operator is builtin
    /// though their types were known after it (`(|i| stride * i)(1u32)`).
    #[cold]
    pub(super) fn unmet_scalars(
        &mut self,
        node: NodeId,
        def: u32,
        targs: &[T],
    ) -> Option<super::TypeError> {
        if !targs.iter().all(|&t| self.is_scalar(t)) {
            return None;
        }
        let e = self.error(node, super::INCOMPATIBLE);
        Some(self.with_operands(e, def, targs))
    }

    /// The error of projection `p`, whose application over complete
    /// arguments fails, when it is the `Output` of an operator: the
    /// operator's, though a call may take it as its closure's result.
    #[cold]
    pub(super) fn unmet_output(&mut self, p: &Projection) -> Option<super::TypeError> {
        if p.brought == NONE {
            return None;
        }
        let node = NodeId::from_index(p.brought);
        if !self.owes_output(node, p.owner) {
            return None;
        }
        self.unmet_scalars(node, p.owner, &p.targs).or_else(|| {
            let message = self.refused(p);
            Some(self.error(node, message))
        })
    }

    /// Records operator `node` as the call of trait `trait_def`'s method
    /// `method` over trait arguments `targs` (`Self` first), its receiver
    /// dereferenced `derefs` times and adjusted by `borrow`, owing the
    /// trait at the operator; the call's result type.
    pub(super) fn trait_method_call(
        &mut self,
        node: NodeId,
        member: (u32, u32),
        targs: &[T],
        derefs: u8,
        borrow: u8,
    ) -> TResult<T> {
        self.trait_method_call_at(node, node, member, targs, (derefs, borrow))
    }

    /// [`Self::trait_method_call`] whose unnormalizable output reports
    /// at `site` (a `for` loop's `next`: its facts are the pattern's, its
    /// `Item` error the loop's, as the reference's, `integer-ranges/
    /// generic-no-step`).
    pub(super) fn trait_method_call_at(
        &mut self,
        node: NodeId,
        site: NodeId,
        (trait_def, method): (u32, u32),
        targs: &[T],
        adjust: (u8, u8),
    ) -> TResult<T> {
        self.push_member_goal(node, trait_def, targs.to_vec(), None);
        self.member_call(node, site, method, targs, adjust)
    }

    /// A source core's overloaded binary operator or compound assignment
    /// `node` of `member` over left operand type `tl`, in rustc's
    /// `check_overloaded_binop` order: the goal over a fresh right
    /// operand type first, which the pending goals decide where they can
    /// (`String += &String` selects `impl AddAssign<&str> for String`),
    /// then `right` checked coercible to it (a deref coercion), then the
    /// method's call. The right operand's type and the call's result.
    pub(super) fn source_operator_call(
        &mut self,
        node: NodeId,
        member: (u32, u32),
        tl: T,
        right: NodeId,
        borrow: u8,
    ) -> TResult<(T, T)> {
        let tr = self.inf.new_var(VarKind::General);
        self.push_member_goal(node, member.0, vec![tl, tr], None);
        self.argument_target(tr)?;
        if let Err(e) = self.expr_coerce(right, tr) {
            return Err(self.refused_operand(e, (node, member.0), tl, right));
        }
        let result = self.source_operator_result(node, member.1, (tl, tr), borrow)?;
        Ok((tr, result))
    }

    /// The method call of binary operator or compound assignment `node`
    /// over operand types `tl` and `tr`, its trait owed already.
    pub(super) fn source_operator_result(
        &mut self,
        node: NodeId,
        method: u32,
        (tl, tr): (T, T),
        borrow: u8,
    ) -> TResult<T> {
        let start = self.facts.len();
        let uses = self.region_uses.len();
        let result = self.member_call(node, node, method, &[tl, tr], (0, borrow))?;
        // Its own pending result fails before a goal of its pass, as a
        // written call's ([`Body::failed_projection`]).
        if let Some(at) = self.own_projection(result) {
            self.inf.projections[at as usize].brought = node.index();
            self.result_projections.push(at);
        }
        // The views keep an operator's call as it was typed.
        let views = self.cx.semantics || self.cx.types_view;
        if !views && (self.is_type_var(tl) || self.is_type_var(tr)) {
            self.open_operators.push(OpenOperator {
                node,
                operands: (tl, tr),
                facts: start,
                region_use: (self.region_uses.len() > uses).then_some(uses),
            });
        }
        Ok(result)
    }

    /// Whether `node` is a binary operator whose `Output` the expression
    /// takes and trait `def` is its source core's: its failed goal is the
    /// projection's error, which the reference reports first.
    pub(super) fn owes_output(&self, node: NodeId, def: u32) -> bool {
        let Kind::Binary { op, .. } = self.ast.node(node).kind else {
            return false;
        };
        library::op_index(op)
            .and_then(|at| self.cx.source_op_member(at, SOURCE_LANGS[at]))
            .is_some_and(|member| member.0 == def)
    }

    /// Types binary operator `node` with both operands typed whose trait
    /// `member` takes them.
    pub(super) fn source_operator_over(
        &mut self,
        node: NodeId,
        op: crate::syntax::BinOp,
        member: (u32, u32),
        operands: (T, T),
    ) -> TResult<T> {
        self.push_member_goal(node, member.0, vec![operands.0, operands.1], None);
        let result = self.source_operator_result(node, member.1, operands, 0)?;
        self.relate_numbers(node, op, operands, Some(result))?;
        Ok(result)
    }

    /// Makes the overloaded operators whose operands turned out to be
    /// scalars of the builtin operation that operation (rustc's
    /// `fix_scalar_builtin_expr`), once the body's types are known.
    pub(super) fn settle_open_operators(&mut self) {
        // The last first: a removed region use's place is taken by the
        // last one, never by an earlier operator's.
        for open in std::mem::take(&mut self.open_operators).into_iter().rev() {
            let Kind::Binary { op, .. } = self.ast.node(open.node).kind else {
                continue;
            };
            let (left, right) = open.operands;
            let (Some(tl), Some(tr)) = (self.resolve(left), self.resolve(right)) else {
                continue;
            };
            let compound = op.is_compound();
            let base = op.compound_base().unwrap_or(op);
            let class = super::control::binary_class(base);
            let builtin = match base {
                crate::syntax::BinOp::Shl | crate::syntax::BinOp::Shr => {
                    super::ty::as_int(tl).is_some() && super::ty::as_int(tr).is_some()
                }
                _ => tl == tr && super::body::class_admits(class, tl),
            };
            if !builtin {
                continue;
            }
            // (Holds: what the operation takes. A compound assignment
            // has a fact of its own.)
            let holds = PFact::Check {
                ty: left,
                class: match base {
                    crate::syntax::BinOp::Shl | crate::syntax::BinOp::Shr => OpClass::Logical,
                    _ => class,
                },
                op: super::body::Operator::Binary,
            };
            let own = open.node.index();
            for (node, fact) in &mut self.facts[open.facts..] {
                match fact {
                    _ if *node != own => {}
                    PFact::Call { .. } if !compound => {
                        *fact = PFact::Binary { op, left, right };
                    }
                    PFact::Call { .. } => *fact = holds,
                    PFact::Method { .. } => {
                        *fact = holds;
                        break;
                    }
                    _ => {}
                }
            }
            if let Some(at) = open.region_use {
                self.region_uses.swap_remove(at);
            }
        }
    }

    /// Relates the types of overloaded operator `op` at `node` as the
    /// builtin one does when its operands `tl` and `tr`, each behind at
    /// most one reference, are numbers and one's type is open (rustc's
    /// `enforce_builtin_binop_types` after the call): the operands have
    /// one type, shifts aside, and `result` is the left's (`x * 2` for
    /// `x: &{integer}`, which no implementation decides).
    pub(super) fn relate_numbers(
        &mut self,
        node: NodeId,
        op: crate::syntax::BinOp,
        (tl, tr): (T, T),
        result: Option<T>,
    ) -> TResult<()> {
        use crate::syntax::BinOp::{Shl, ShlAssign, Shr, ShrAssign};
        let shift = matches!(op, Shl | Shr | ShlAssign | ShrAssign);
        let mut open = false;
        let mut number = |b: &mut Self, t: T| {
            let t = match b.view(t) {
                View::Reference(_, _, referent) => referent,
                _ => t,
            };
            let held = match b.view(t) {
                View::Var(var) => {
                    open = true;
                    b.inf.var_kind(var) != VarKind::General
                }
                view => matches!(view, View::Prim),
            };
            held.then_some(t)
        };
        let (Some(left), Some(right)) = (number(self, tl), number(self, tr)) else {
            return Ok(());
        };
        if !open {
            return Ok(());
        }
        self.inf.probe();
        let pairs = match shift {
            true => {
                let mut int = || self.inf.new_var(VarKind::Int);
                vec![(left, int()), (right, int())]
            }
            false => vec![(left, right)],
        };
        let one = self.unify_pairs(&pairs);
        self.inf.rollback();
        if !one {
            return Ok(());
        }
        if !shift {
            self.unify(node, left, right)?;
        }
        match result {
            Some(result) => self.unify(node, result, left),
            None => Ok(()),
        }
    }

    /// The call of trait method `method` over `targs` at `node` whose goal
    /// is owed already ([`Self::trait_method_call_at`]).
    pub(super) fn member_call(
        &mut self,
        node: NodeId,
        site: NodeId,
        method: u32,
        targs: &[T],
        (derefs, borrow): (u8, u8),
    ) -> TResult<T> {
        let first = self.inf.projections.len();
        let item = self.cx.out.def_ty[method as usize];
        let callee = self.inf.instantiate(&mut self.cx.out.types, item, targs);
        let View::FnItem(_, sig, _) = self.view(callee) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        let signature = self.instantiate_call(node, sig);
        let View::Function { result, .. } = self.view(signature) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        // Its output normalizes at the operator: an operand pair no
        // implementation covers is the projection's error there, before
        // the obligation's, as a method call's (the reference's;
        // `operators/wrong-rhs`).
        let own = self.projections_in(first..self.inf.projections.len(), signature);
        if !own.is_empty() {
            self.normalize_projections()?;
            self.reject_unnormalizable(&own, site)?;
        }
        self.call_facts(node, (signature, callee), (derefs, borrow));
        Ok(result)
    }

    /// The semantic view's call of a `for` loop's `into_iter` or `next`
    /// (trait `trait_def`'s `method` over `targs`) at the loop `node`: its
    /// goal is owed at the loop, and its signature's projections are
    /// proved there under quantified proofs before the call's regions
    /// (reference fixtures: `slice-iter-mut`'s `IM<'3, T>` and `&'4 mut
    /// u8` proofs, then `next`'s `call-argument` region and the goals'
    /// `inference` regions, all at the loop). Its facts are recorded at
    /// `facts` (`next`'s at the pattern, as
    /// [`Self::trait_method_call_at`]'s).
    pub(super) fn for_call(
        &mut self,
        (node, facts): (NodeId, NodeId),
        (trait_def, method): (u32, u32),
        targs: &[T],
        adjust: (u8, u8),
    ) -> TResult<T> {
        self.push_member_goal(node, trait_def, targs.to_vec(), None);
        let first = self.inf.projections.len();
        let item = self.cx.out.def_ty[method as usize];
        // A parameter's declared type names the function's binder: the
        // signature takes it one binder in (`fn(&'b1 mut [u8]) -> <&'b1
        // mut [u8] as IntoIterator>::IntoIter`, operator typing).
        let known: Vec<T> = targs.iter().map(|&t| self.inf.shallow(t)).collect();
        let types = &self.cx.out.types;
        let shift = known
            .iter()
            .any(|t| t.as_canon().is_some_and(|c| types.binds_within(c, 1)));
        self.inf.shift_args = shift;
        let callee = self.inf.instantiate(
            &mut self.cx.out.types,
            item,
            if shift { &known } else { targs },
        );
        self.inf.shift_args = false;
        let View::FnItem(_, sig, _) = self.view(callee) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        let own = self.projections_in(first..self.inf.projections.len(), sig);
        // Each closed projection, then its proof (`<IM<'1, u8> as
        // Iterator>::Item`, then `&'4 mut u8`).
        for &at in &own {
            let p = &self.inf.projections[at];
            let (def, owner, args, targs) = (p.def, p.owner, p.args, p.targs.clone());
            if let Some(items) = targs
                .iter()
                .map(|&t| self.complete(t))
                .collect::<Option<Vec<TyId>>>()
            {
                let targs = self.cx.out.types.intern_list(&items);
                self.cx.out.types.intern(TyKind::Projection {
                    def,
                    owner,
                    args,
                    targs,
                });
            }
        }
        // Each loop proves its own (operator typing: a second loop over
        // a parameter of the same type proves again).
        if !own.is_empty() && self.inf.has_projection_work() {
            let each = std::mem::replace(&mut self.sem.site_each, true);
            let proved = self.method_site_proofs(node, &own, false, callee);
            self.sem.site_each = each;
            proved?;
        }
        let signature = self.instantiate_call(node, sig);
        let View::Function { result, .. } = self.view(signature) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        if !own.is_empty() {
            self.normalize_projections()?;
            self.reject_unnormalizable(&own, node)?;
        }
        self.call_facts(facts, (signature, callee), adjust);
        Ok(result)
    }

    /// The semantic view's unsizing of a `for` loop's source `&'r [T; N]`
    /// (either mutability) to `&'r [T]` (operator typing: `for x in &mut
    /// a` interns `[u8]` and `&'1 mut [u8]` as the body ends, a user
    /// trait's by-value array receiver nothing).
    pub(super) fn for_source_unsize(&mut self, source: T) {
        let Some(mut src) = self.complete(source) else {
            return;
        };
        // A parameter's declared type unsizes as the body sees it, under
        // the universal aliases (`&'1 mut [u8]` for `a: &mut [u8; 2]`,
        // operator typing).
        if !self.aliases.is_empty() && self.cx.out.types.binds_within(src, 1) {
            let aliases = self.aliases.clone();
            src = self.cx.out.types.substitute(src, &aliases);
        }
        let TyKind::Reference {
            mutable,
            region,
            referent,
        } = self.cx.out.types.kind(src)
        else {
            return;
        };
        let elem = match self.cx.out.types.kind(referent) {
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => elem,
            _ => return,
        };
        let slice = self.cx.out.types.intern(TyKind::Slice(elem));
        self.cx.out.types.intern(TyKind::Reference {
            mutable,
            region,
            referent: slice,
        });
    }

    /// An operator or loop call's signature, callee and method facts.
    pub(super) fn call_facts(
        &mut self,
        node: NodeId,
        (signature, callee): (T, T),
        (derefs, borrow): (u8, u8),
    ) {
        self.fact(node, PFact::Call { signature });
        self.region_use(node, callee);
        self.fact(
            node,
            PFact::Method {
                callee,
                derefs,
                borrow,
                unsize: false,
            },
        );
    }
}

impl Cx<'_> {
    /// The `IndexMut` trait and its `index_mut` method: a source core's
    /// language item ([`super::indexsource`]) or the published library
    /// trait; `None` while neither exists.
    pub(super) fn index_mut_member(&self) -> Option<(u32, u32)> {
        match self.lang_member(super::traits::Lang::IndexMut, "index_mut") {
            Some(member) => Some(member),
            None => self
                .k
                .library
                .op_trait(crate::names::library::OP_INDEX_MUT)
                .map(|t| (t.def, t.method)),
        }
    }
}
