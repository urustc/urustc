//! The semantic view's generalization of coerced values (moved out of
//! [`super::body`]): rustc's generalizer for a known type holding
//! references coerced into an unresolved variable.

use super::body::Body;
use super::infer::{Children, T, View};
use super::semantic::Arguments;
use super::ty::TyKind;
use super::{AdjustKind, RegionRecord};
use crate::names::{DefKind, NONE};
use crate::syntax::{Kind, NodeId, UnOp};

impl Body<'_, '_> {
    /// Whether a call of `callee` normalizes its declared result under
    /// type arguments that are all known (the semantic view).
    pub(super) fn projects_result(&mut self, callee: T) -> bool {
        let View::FnItem(def, _, targs) = self.view(callee) else {
            return false;
        };
        if !self.cx.semantics {
            return false;
        }
        let (types, out) = (&self.cx.out.types, &self.cx.out);
        let declared = out.assoc.declared_fns.get(&def);
        let projects = match types.kind(*declared.unwrap_or(&out.def_ty[def as usize])) {
            TyKind::FnItem { sig, .. } => matches!(types.kind(sig),
                TyKind::Function { result, .. } if types.has_projections(result)),
            _ => false,
        };
        projects
            && !(0..self.inf.child_count(targs, &self.cx.out.types)).any(|at| {
                let t = self.inf.child(targs, &self.cx.out.types, at);
                self.has_vars(t)
            })
    }

    /// How the arguments of a call of `callee` meet their formals in the
    /// semantic view, `receiver` saying it of the first.
    pub(super) fn arguments_of(&mut self, callee: T) -> Arguments {
        if !self.cx.semantics {
            return Arguments::default();
        }
        let View::FnItem(def, ..) = self.view(callee) else {
            return Arguments::default();
        };
        if self.cx.k.defs[def as usize].kind != DefKind::Function {
            return Arguments::default();
        }
        let member = self.cx.out.traits.member_of.contains_key(&def);
        let obliged = member || self.cx.has_use_preds(def) || self.cx.obliging_signature(def);
        Arguments {
            obliged,
            assigned: false,
            picked: false,
            plain: !obliged && self.cx.params_of(def).is_empty(),
            receiver: member && self.by_value_self(def) && self.cx.has_receiver(def),
        }
    }

    /// Whether `node` (through parentheses) reads a local's place.
    fn reads_place(&self, mut node: NodeId) -> bool {
        loop {
            node = match self.ast.node(node).kind {
                Kind::Group(inner) => inner,
                Kind::Field { value, .. } | Kind::Index { value, .. } => value,
                Kind::Unary {
                    op: UnOp::Deref, ..
                } => return true,
                _ => return self.local_path(node),
            };
        }
    }

    /// Whether a value's type is known to hold an opaque type, which
    /// PA21's view always generalizes.
    fn holds_opaque(&mut self, t: T) -> bool {
        self.cx.generic_semantics && self.inf.holds_opaque(t, &self.cx.out.types)
    }

    /// Whether aggregate `def` over `args` is a pinned reference, `Pin<&T>`
    /// or `Pin<&mut T>` of the `pin` language struct.
    fn pinned_reference(&mut self, def: u32, args: Children) -> bool {
        self.inf.child_count(args, &self.cx.out.types) == 1
            && matches!(
                self.view(self.inf.child(args, &self.cx.out.types, 0)),
                View::Reference(..)
            )
            && (self.cx)
                .item_lang_as(def, |s| (s == "pin").then_some(()))
                .is_some()
    }

    /// [`Body::keeps_regions`] for a `let`'s initializer.
    pub(super) fn let_keeps_regions(&mut self, init: NodeId, from: T) -> bool {
        if matches!(self.view(from), View::Reference(..))
            || self.sem.projected_result == Some(self.ungrouped(init))
            || self.holds_opaque(from)
        {
            return false;
        }
        match self.view(from) {
            View::Adt(def, args) => {
                self.inf
                    .adt_args(from, &self.cx.out.types)
                    .is_none_or(|args| args == super::ty::List::EMPTY)
                    && !self.pinned_reference(def, args)
            }
            View::Tuple(_) => !self.cx.generic_semantics,
            View::Array(..) | View::ArrayN(..) | View::Pointer(..) | View::Function { .. } => true,
            _ => false,
        }
    }

    /// Whether a value of type `from` at `node` keeps its regions as it
    /// decides an unresolved variable. A reference generalizes as a `let`'s
    /// initializer and as an argument of a callee with trait predicates,
    /// an aggregate as a `let`'s when it has lifetimes of its own (`Y<'a>`,
    /// not `W<&'a u8>`) or is a pinned reference (`Pin<&'a mut T>`), a
    /// tuple as a `let`'s in PA21's view, any other type as an argument
    /// read from a place; one holding an opaque type, a call's normalized
    /// result bound by a `let` and a value decided elsewhere always do.
    fn keeps_regions(&mut self, node: NodeId, from: T, argument: Option<Arguments>) -> bool {
        if self.sem.let_coercion {
            return self.let_keeps_regions(node, from);
        }
        if self.holds_opaque(from) {
            return false;
        }
        let reference = matches!(self.view(from), View::Reference(..));
        match argument {
            Some(a) if reference => !a.obliged,
            Some(a) => a.assigned || !self.reads_place(node),
            None => false,
        }
    }

    /// The semantic view's generalization of a known type `from` holding
    /// references coerced into an unresolved variable (rustc's
    /// generalizer): `from` with a fresh region at `node` per reference,
    /// which `from` meets by a same-shape coercion. A place's value read
    /// as an argument takes `annotation` regions, the others `inference`
    /// ones; a trait member's `self` argument and a function pointer
    /// passed to a callee with predicates also create the universal
    /// aliases of the lifetimes they name (`dispatch-reference-self`,
    /// `impl-selection-callable-outer`).
    pub(super) fn generalized(&mut self, node: NodeId, from: T) -> Option<T> {
        let argument = self.sem.argument.take();
        if self.sem.array_single
            || self.built_aggregate(node)
                && !(self.sem.let_coercion && self.known_literal(node, from))
            || self.keeps_regions(node, from, argument)
        {
            self.binder_regions_value(from);
            return None;
        }
        let Some(argument) = argument else {
            return self.generalized_value(node, from);
        };
        let first = self.region_count();
        let general = self.generalized_value(node, from)?;
        let (reference, callable) = match self.view(from) {
            View::Reference(..) => (true, false),
            View::Function { .. } => (false, argument.obliged),
            _ => (false, false),
        };
        if !reference && !callable && !self.holds_opaque(from) {
            self.annotated_from(first);
        }
        if (reference && argument.receiver || callable)
            && from
                .as_canon()
                .is_some_and(|t| super::declproof::escapes(&self.cx.out.types, t, 1))
        {
            self.ensure_aliases(node);
        }
        Some(general)
    }

    fn generalized_value(&mut self, node: NodeId, from: T) -> Option<T> {
        self.item_argument_proofs(from);
        if let Some((mutable, x)) = self.lazy_parts(from) {
            let region = self.fresh_region(node, "inference");
            let referent = self.generalize(node, x, 0);
            // Uninterned until writeback reaches the coerced node or an
            // earlier use (a generic callee's item; `student.tests/pa28/
            // l169/g12`: `g(&n)` after a `read` keeps `read`'s id; PA21
            // `static-reference`: an opaque body's `&7u8` interns it at
            // the body, before the borrow), its record patched then.
            // A probe's shapes roll back: interned now.
            if self.inf.probing() {
                let general = self.cx.out.types.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                });
                self.lazy_coercion(node, from, general, "same-shape");
                self.adjust(node, AdjustKind::Equality, T::canon(general));
                return Some(T::canon(general));
            }
            let target = self.inf.shape(super::infer::Shape::Reference(
                mutable,
                region,
                T::canon(referent),
            ));
            let at = self.regions.len();
            self.lazy_coercion(node, from, NONE, "same-shape");
            self.sem.lazy_lets.push((at as u32, target));
            self.sem.pattern_opens.push((node.index(), target));
            self.adjust(node, AdjustKind::Equality, target);
            return Some(target);
        }
        if let Some(general) = self.lazy_numeric(node, from) {
            return Some(general);
        }
        if let Some(general) = self.lazy_opaque(node, from) {
            return Some(general);
        }
        let Some(actual) = from.as_canon() else {
            let general = self.deferred_local(node, from);
            if general.is_none() {
                self.binder_regions_value(from);
            }
            return general;
        };
        if !self.cx.out.types.has_regions(actual) && !self.cx.out.types.names_lifetime(actual) {
            return None;
        }
        // A rigid projection generalizes to itself under the aliases,
        // proved there (`generic-call-after`: `let y = f(x)`). A `let`
        // of a local keeps its type until the body typed an instantiating
        // use ([`Pending::item_uses`](super::semantic::Pending);
        // `loop120/tc_h1`: `let y = x;` for `x: T::Out`; `tc_h3`, `tc_h4`:
        // after `take::<T::Out>`, it generalizes; `review121/let_*`).
        if self.cx.semantics
            && matches!(self.cx.out.types.kind(actual), TyKind::Projection { .. })
            && self.cx.out.types.has_params(actual)
        {
            if self.sem.let_coercion && self.local_path(node) && !self.sem.item_uses {
                return None;
            }
            let general = self.generalize(node, actual, 0);
            self.projection_rows(general);
            if general == actual {
                return None;
            }
            self.note_copies(general);
            self.regions.push(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected: general,
                kind: "same-shape",
            });
            let target = T::canon(general);
            self.adjust(node, AdjustKind::Equality, target);
            return Some(target);
        }
        // An aggregate's lifetimes named by a projection in its fields
        // stay the value's (PA20 `field-normalization/generic-lifetime-
        // explicit`: `W<'a, T>` with field `<T as A<'a>>::Out`), its
        // others generalize (`let w = C` for `C: W<'static>` with field
        // `&'b u8`). A `let`'s aggregate is interned at writeback, but a
        // local's (`let r = p;` for `p: W<&'q u8>`, `audit/review117/
        // localpath_*`) as it generalizes.
        if self.sem.let_coercion
            && matches!(self.cx.out.types.kind(actual), TyKind::Adt { .. })
            && !self.local_path(node)
            && !self.known_literal(node, from)
        {
            return self.deferred_aggregate(node, actual);
        }
        let general = self.generalize(node, actual, 0);
        if general == actual {
            return None;
        }
        // Its rigid projections generalize under the aliases as a whole
        // value's does (`semrows/r12`: `keep(x)` for `x: &'a T::Out`).
        if self.cx.semantics && self.cx.out.types.has_projections(actual) {
            self.projection_rows(general);
            self.note_copies(general);
        }
        self.regions.push(RegionRecord::Coercion {
            body: (self.file, self.root.index()),
            source: (self.file, node.index()),
            actual,
            expected: general,
            kind: "same-shape",
        });
        let target = T::canon(general);
        self.adjust(node, AdjustKind::Equality, target);
        Some(target)
    }
}
