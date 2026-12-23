//! The plain types view's inherent method calls (PA41): the call's forms
//! at the call, and its autoref types where the reference's writeback
//! interns them, as the walk leaves the call's receiver.
//!
//! For `l.get()` with `fn get(&self)` the reference lists `&'1 L` and the
//! instantiated signature at the call, then, after every type typing
//! interned eagerly (a later call's signature), its probe's `&'static L`
//! steps and the `&'2 L` borrow (PA41 audit probes: two calls list both
//! signatures first; a `&mut self` pick lists `&'static L`, `&'static
//! mut L`, then `&'2 mut L`; a tuple between two calls lists between
//! their borrows). A reference receiver's reborrow `&*r` is interned at
//! the call.

use super::RegionRecord;
use super::body::Body;
use super::infer::{Shape, T, View};
use super::ty::{Region, Subst, TyId, TyKind};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId};

/// An inherent pick's deferred autoref types: its probe's autoref'd
/// steps, its own adjusted receiver, and the borrow meeting its formal
/// receiver with the coercion record that names it.
pub(super) struct ViewCall {
    steps: Vec<(T, u8)>,
    adjusted: Option<(T, u8)>,
    borrowed: Option<(T, u32)>,
}

/// A source core's builtin operation, whose language trait's method the
/// plain types view lists where the writeback walk writes it
/// ([`Body::view_operator`]).
pub(super) struct ViewOperator {
    node: NodeId,
    method: u32,
    /// The trait's arguments, `Self` first.
    targs: Vec<T>,
    /// The method's formal receiver and input under the operation's
    /// `call-argument` regions.
    late: Vec<Region>,
    /// The borrowed operands: each one's mutability and region.
    borrows: Vec<(bool, Region)>,
}

impl Body<'_, '_> {
    /// A source core's builtin operation `node` on `targs` is its
    /// language trait `lang`'s method `name` in the plain types view,
    /// whose item the reference lists as it writes the operation; one
    /// taking its operands by reference (`borrows`, each one's
    /// mutability) states its regions at the operation (PA43 probes
    /// `student.tests/pa43/operators`).
    pub(super) fn view_operator(
        &mut self,
        node: NodeId,
        (lang, name): (usize, &str),
        targs: &[T],
        borrows: &[bool],
    ) {
        if !self.cx.types_view || !self.cx.source_core() {
            return;
        }
        let Some((_, method)) = self.cx.source_op_member(lang, name) else {
            return;
        };
        let late = (borrows.iter())
            .map(|_| self.fresh_region(node, "call-argument"))
            .collect();
        let borrows = (borrows.iter())
            .map(|&mutable| (mutable, self.fresh_region(node, "expression-borrow")))
            .collect();
        self.view_operators.push(ViewOperator {
            node,
            method,
            targs: targs.to_vec(),
            late,
            borrows,
        });
    }

    /// Orders the recorded operations by node, last first.
    pub(super) fn order_view_operators(&mut self) {
        self.view_operators
            .sort_by_key(|o| std::cmp::Reverse(o.node.index()));
    }

    /// Lists the method items of the operations [`Body::view_operator`]
    /// recorded up to `node`.
    pub(super) fn list_view_operators(&mut self, node: u32) {
        while (self.view_operators.last()).is_some_and(|o| o.node.index() <= node) {
            let o = self.view_operators.pop().expect("a recorded operation");
            self.list_view_operator(o);
        }
    }

    fn list_view_operator(&mut self, o: ViewOperator) -> Option<()> {
        let targs: Vec<TyId> = (o.targs.iter())
            .map(|&t| self.resolve(t))
            .collect::<Option<_>>()?;
        let TyKind::FnItem { def, sig, args, .. } =
            (self.cx.out.types).kind(self.cx.out.def_ty[o.method as usize])
        else {
            return None;
        };
        let applied = Subst {
            regions: None,
            types: &targs,
        };
        let sig = self.cx.out.types.subst(sig, applied);
        let sig = self.cx.normalize_in(sig, None);
        let list = self.cx.out.types.intern_list(&targs);
        self.cx.out.types.intern(TyKind::FnItem {
            def,
            sig,
            args,
            targs: list,
        });
        let mut last = None;
        for (&(mutable, region), &referent) in o.borrows.iter().zip(&targs) {
            last = Some(self.cx.out.types.intern(TyKind::Reference {
                mutable,
                region,
                referent,
            }));
        }
        // A comparison's right operand meets its formal input.
        if let (Some(actual), [_, formal]) = (last, o.late.as_slice()) {
            let expected = self.cx.out.types.intern(TyKind::Reference {
                mutable: false,
                region: *formal,
                referent: *targs.last()?,
            });
            self.push_region(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, o.node.index()),
                actual,
                expected,
                kind: "same-shape",
            });
        }
        Some(())
    }

    /// The plain types view's inherent method call `node` (PA41
    /// `lint-expectations/atomic-order-*`): the callee's late-bound
    /// lifetimes as fresh `call-argument` regions and the call's
    /// signature instantiated, then the receiver `step` (autoref'd, or a
    /// reference reborrowed) borrowed at a fresh `expression-borrow`
    /// region meeting the formal receiver by a same-shape coercion. The
    /// probe's autoref'd steps `probes` (of the semantic state's list),
    /// the adjusted receiver and the borrow wait for the writeback.
    pub(super) fn types_view_call(
        &mut self,
        node: NodeId,
        signature: T,
        (step, borrow): (T, u8),
        probes: (u32, u32),
    ) -> T {
        let to = (probes.1 as usize).min(self.sem.probe_steps.len());
        let from = (probes.0 as usize).min(to);
        let mut call = ViewCall {
            steps: self.sem.probe_steps.drain(from..to).collect(),
            adjusted: (borrow > 0).then_some((step, borrow)),
            borrowed: None,
        };
        let signature = self.view_call_signature(node, signature, (step, borrow), &mut call);
        if !call.steps.is_empty() || call.adjusted.is_some() || call.borrowed.is_some() {
            let receiver = match self.ast.node(node).kind {
                Kind::MethodCall(id) => self.ast.method(id).receiver.index(),
                _ => node.index(),
            };
            self.view_calls.push((receiver, call));
        }
        signature
    }

    /// [`Body::types_view_call`]'s signature and borrow.
    fn view_call_signature(
        &mut self,
        node: NodeId,
        signature: T,
        (step, borrow): (T, u8),
        call: &mut ViewCall,
    ) -> T {
        let binders = self.inf.binders(signature, &self.cx.out.types);
        if binders == 0 {
            return signature;
        }
        let late: Vec<Region> = (0..binders)
            .map(|_| self.fresh_region(node, "call-argument"))
            .collect();
        let signature = self.instantiate_late(signature, &late);
        // An autoref, or a by-value reference receiver's reborrow
        // (`&*r`).
        let (mutable, base) = match (borrow, self.view(step)) {
            (0, View::Reference(mutable, _, referent)) => (mutable, referent),
            (0, _) => return signature,
            (borrow, _) => (borrow == 2, step),
        };
        let View::Function { params, .. } = self.view(signature) else {
            return signature;
        };
        let formal = self.inf.child(params, &self.cx.out.types, 0);
        let region = self.fresh_region(node, "expression-borrow");
        // A reborrow is interned at the call (PA41 audit `r4`: `self.get()`
        // in a `&self` method lists `&'2 L` before the next call's forms).
        let borrowed = match borrow {
            0 => self.reference(mutable, region, base),
            _ => self.inf.shape(Shape::Reference(mutable, region, base)),
        };
        let actual = match borrow {
            0 => self.complete(borrowed),
            _ => Some(NONE),
        };
        if let (Some(actual), Some(expected)) = (actual, self.complete(formal)) {
            let at = self.push_region_at(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected,
                kind: "same-shape",
            });
            if borrow > 0 {
                call.borrowed = Some((borrowed, at));
            }
        }
        signature
    }

    /// Interns the deferred calls' autoref types: as the writeback walk
    /// reaches a node after their receivers (`below`, in receiver
    /// order), or all of them in typing order before a `let` interns its
    /// borrow (`below` = [`NONE`] with `sorted` false; PA41 `let`
    /// borrows, `s3`: a call's types, then the local's).
    pub(super) fn flush_view_calls(&mut self, below: u32, sorted: bool) {
        if !sorted {
            for (_, call) in std::mem::take(&mut self.view_calls) {
                self.intern_view_call(call);
            }
            return;
        }
        // Sorted by receiver, last first.
        while self.view_calls.last().is_some_and(|c| c.0 < below) {
            let (_, call) = self.view_calls.pop().expect("a deferred call");
            self.intern_view_call(call);
        }
    }

    fn intern_view_call(&mut self, call: ViewCall) {
        for (step, borrow) in call.steps.into_iter().chain(call.adjusted) {
            let adjusted = self.adjusted(step, borrow);
            let _ = self.complete(adjusted);
        }
        if let Some((borrowed, at)) = call.borrowed
            && let Some(actual) = self.complete(borrowed)
        {
            self.set_coercion_actual(at, actual);
        }
    }
}
