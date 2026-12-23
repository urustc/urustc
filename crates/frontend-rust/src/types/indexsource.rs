//! A source core's index expressions (PA32): with the `index` language
//! trait, rustc's `check_expr_index` types the index without an
//! expectation and calls `Index::index(&base, index)` on the base below
//! its references; the place's type is the result's referent. Writeback's
//! `fix_index_builtin_expr` keeps an array or slice indexed by `usize`
//! builtin; a mutable use calls `IndexMut::index_mut` (`index_mut`, PA26's
//! [`Body::index_mutably`]).
//!
//! The reference's rules (probes `student.tests/pa32/loop177/ops/`):
//! the base is the value below every reference (`x[3]` for `x: &&S`
//! indexes `S`; an impl for `&S` is not selected), an array is not
//! unsized to its slice, and the type is `<B as Index<I>>::Output` for
//! the index's type `I` — a `u8` index of a slice whose `Index` covers
//! `usize` alone is the projection's error at the index. The student
//! types an array or slice indexed by `usize` (or an integer literal)
//! builtin at once; the reference also owes `B: Index<usize>` there
//! (known differences, `notes/pa32.md`).

use super::body::{Body, Expect};
use super::infer::{T, VarKind, View};
use super::traits::Lang;
use super::ty;
use super::{Cx, TResult};
use crate::literal::IntTy;
use crate::syntax::NodeId;

impl Cx<'_> {
    /// Source language trait `lang` (`Index`, `IndexMut` or a callable
    /// trait) and its method `method`, when the crate or its source core
    /// declares them.
    pub(super) fn lang_member(&self, lang: Lang, method: &str) -> Option<(u32, u32)> {
        let def = self.out.traits.lang_trait(lang)?;
        let name = self.k.names.find(method)?;
        let member = *self.out.traits.member_named.get(&(def, name.0))?;
        Some((def, member))
    }
}

impl Body<'_, '_> {
    /// Index expression `node` on a value of type `t` through the source
    /// `Index` trait; `None` without one (or for a base still unknown:
    /// [`Body::index`]'s builtin path reports it).
    pub(super) fn source_index(&mut self, node: NodeId, t: T, index: NodeId) -> TResult<Option<T>> {
        let Some(member) = self.cx.lang_member(Lang::Index, "index") else {
            return Ok(None);
        };
        let (mut base, mut derefs) = (t, 0u8);
        let mut progressed = false;
        loop {
            match self.view(base) {
                View::Reference(_, _, referent) => {
                    base = referent;
                    derefs += 1;
                }
                View::Var(_) if !progressed && self.has_pending_work() => {
                    self.progress_pending()?;
                    progressed = true;
                }
                View::Var(_) => return Ok(None),
                _ => break,
            }
        }
        let old = self.div;
        let ti = self.expr(index, Expect::None)?;
        self.div |= old;
        // The index's type as far as known: `cmp::min(self.0, slice.len()
        // - 1)`'s result variable is `usize` once its argument is (core's
        // `index.rs` `Clamp`'s `index_mut`; rustc's writeback keeps it
        // builtin, so the index is evaluated before the place is
        // borrowed).
        let usize_index = match self.view(ti) {
            View::Var(var) => self.inf.var_kind(var) == VarKind::Int,
            _ => self.inf.shallow(ti).as_canon() == Some(ty::int_ty(IntTy::Usize)),
        };
        // A reference coerces to the index type the base's `Index` takes,
        // selected first over an unknown one (rustc's `try_index_step`:
        // `table[key]` of `key: &String` for `impl Index<&str> for
        // Table`); another index is of that type.
        let input = match self.view(ti) {
            View::Reference(..) => self.inf.new_var(VarKind::General),
            _ => ti,
        };
        // The base below its references, then through overloaded `Deref`
        // steps while no `Index` applies (PA32, [`Body::index_derefs`]):
        // the dereferences count from the last step's referent.
        let (mut origin, mut steps) = (t, Vec::new());
        loop {
            if usize_index
                && let View::Array(elem, _) | View::ArrayN(elem, _) | View::Slice(elem) =
                    self.view(base)
            {
                self.autoderef(node, origin)?;
                return self.builtin_index(node, (index, ti), steps, elem);
            }
            if usize_index && let Some(elem) = self.box_index_steps(node, origin) {
                return self.builtin_index(node, (index, ti), steps, elem);
            }
            if steps.len() >= super::useneeds::STEP_COERCE as usize
                || !self.index_derefs(base, input)?
            {
                break;
            }
            let (at, referent) = self.index_step(node, base, derefs, steps.len() as u8)?;
            steps.push(at);
            (origin, base, derefs) = (referent, referent, 0);
            while let View::Reference(_, _, inner) = self.view(base) {
                base = inner;
                derefs += 1;
            }
        }
        let result = match input == ti {
            true => {
                let at = (self.facts.len(), self.region_uses.len());
                self.index_calls
                    .insert(node.index(), (base, ti, derefs, at));
                self.trait_method_call(node, member, &[base, ti], derefs, 1)?
            }
            false => {
                let key = self.key_input(node, member.0, base, input)?;
                self.coerce(index, ti, key)?;
                self.key_call(node, member, (base, derefs), key)?
            }
        };
        if !steps.is_empty() {
            self.index_steps.insert(node.index(), steps);
        }
        match self.view(result) {
            View::Reference(_, _, referent) => Ok(Some(referent)),
            _ => Err(self.error(node, super::UNSUPPORTED)),
        }
    }

    /// What selecting trait `index` for `base` over the unknown `input`
    /// makes of it. A known type is a coercion's target of its own, whose
    /// failure is the key's.
    pub(super) fn key_input(&mut self, node: NodeId, index: u32, base: T, input: T) -> TResult<T> {
        self.push_member_goal(node, index, vec![base, input], None);
        self.argument_target(input)?;
        Ok(self.resolve(input).map_or(input, T::canon))
    }

    /// The call of overloaded index `node` (its trait and `index` method
    /// `member`) on `base`, below `derefs` references, by a key coerced to
    /// `input`.
    pub(super) fn key_call(
        &mut self,
        node: NodeId,
        member: (u32, u32),
        (base, derefs): (T, u8),
        input: T,
    ) -> TResult<T> {
        let at = (self.facts.len(), self.region_uses.len());
        self.index_calls
            .insert(node.index(), (base, input, derefs, at));
        self.member_call(node, node, member.1, &[base, input], (derefs, 1))
    }

    /// Ends the array or slice index `node` by `index`, of type `ti`,
    /// after overloaded base steps `steps`: its place of type `elem`.
    fn builtin_index(
        &mut self,
        node: NodeId,
        (index, ti): (NodeId, T),
        steps: Vec<usize>,
        elem: T,
    ) -> TResult<Option<T>> {
        self.coerce(index, ti, T::canon(ty::int_ty(IntTy::Usize)))?;
        self.note_operand_constant(index);
        if !steps.is_empty() {
            self.index_steps.insert(node.index(), steps);
        }
        Ok(Some(elem))
    }

    /// Binds projection `p`'s integer variable `Self` to the one integer
    /// type an impl of its trait is for, as rustc's selection does with
    /// an integral variable (alloc's `&v[0]` for `v: Vec<T>` coerced to
    /// `&dyn Debug`: `<{integer} as SliceIndex<[T]>>::Output` is
    /// `usize`'s); whether it did. A blanket impl, or impls for two
    /// integer types, decide nothing.
    pub(super) fn int_self_settles(&mut self, p: &super::infer::Projection) -> TResult<bool> {
        let Some(&s) = p.targs.first() else {
            return Ok(false);
        };
        let View::Var(var) = self.view(s) else {
            return Ok(false);
        };
        if self.inf.var_kind(var) != VarKind::Int || !self.cx.k.no_core {
            return Ok(false);
        }
        let traits = &self.cx.out.traits;
        let mut found = None;
        for index in 3..=14 {
            let int = ty::prim(index);
            for imp in traits.candidates(&self.cx.out.types, p.owner, int) {
                match traits.impls[imp as usize].tref.targs {
                    targs if self.cx.out.types.list(targs).first() == Some(&int) => {}
                    _ => return Ok(false),
                }
                if found.is_some_and(|f| f != int) {
                    return Ok(false);
                }
                found = Some(int);
            }
        }
        let Some(int) = found else {
            return Ok(false);
        };
        Ok(self.inf.unify(s, T::canon(int), &self.cx.out.types).is_ok())
    }
}
