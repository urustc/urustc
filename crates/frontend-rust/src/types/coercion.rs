//! Value coercions in bodies: a coercion site coerces the type of the
//! value it checks to the site's target and records the adjustment on
//! the coerced node (never-to-any, function-item reification, reborrow,
//! unsizing), deciding a reference join's branches, deref coercions and
//! the reborrows the region check relates.

use super::body::{Body, Expect, PFact};
use super::infer::{T, VarKind, View};
use super::ty::{self, Region, TyKind};
use super::writeback::DeferredBorrow;
use super::{AdjustKind, INCOMPATIBLE, RegionRecord, SHARED_TO_MUTABLE, TResult, TypeError};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId, UnOp};

/// A reborrow whose referents the body's inference has yet to decide
/// ([`Body::open_reborrow`]).
pub(super) struct OpenReborrow {
    pub node: NodeId,
    pub from: T,
    pub to: T,
    pub mutable: bool,
    /// The actual referent, `.2` dereferences down, and the target's.
    pub referents: (T, T, u8),
}

impl<'c, 'a> Body<'c, 'a> {
    /// Coerces the value of `node`, of type `from`, to `to`; a pending
    /// projection's variable bound on the way records `node`
    /// ([`super::infer::Projection::bound`]).
    pub fn coerce(&mut self, node: NodeId, from: T, to: T) -> TResult<()> {
        let outer = self.open_source.take();
        let coerced = self.coerce_result(node, from, to);
        let open = std::mem::replace(&mut self.open_source, outer);
        coerced.map_err(|e| self.coercion_error((node, open), e, from, to))
    }

    /// [`Body::coerce`] of a body's result `node`, whose failure is an
    /// equality's wherever a projection meets another type.
    pub(super) fn coerce_result(&mut self, node: NodeId, from: T, to: T) -> TResult<()> {
        self.alias_coercion_rows(node, from, to);
        let outer = self.enter_site(node);
        let open = self.cx.semantics && self.open_borrow(node, from);
        let mark = self.cx.out.types.listing_mark();
        let coerced = self.coerce_at(node, from, to);
        if open {
            self.list_borrow_late(mark);
        }
        self.inf.site = outer;
        coerced.or_else(|e| self.decided_error(node, e, from, to))?;
        self.coerced_mutably(node, from, to)
    }

    /// Whether `node` borrows a value whose type `from`'s referent leaves
    /// open, but a literal's ([`Body::literal_borrow`]): the semantic view
    /// lists what coercing it opens as the body ends (`let w: &A<u8, T4> =
    /// &A([1, 2, 3, 4])` for `struct A<T, N: Z>(N::S<T>)`).
    fn open_borrow(&mut self, node: NodeId, from: T) -> bool {
        let borrows = matches!(
            self.ast.node(self.ungrouped(node)).kind,
            Kind::Unary {
                op: UnOp::Borrow | UnOp::BorrowMut,
                ..
            }
        );
        borrows
            && matches!(self.view(from), View::Reference(_, _, x) if self.has_vars(x))
            && !self.literal_borrow(node)
    }

    /// Lists the references listed since `mark` with the body's deferred
    /// borrows ([`Body::intern_borrows`]), and nothing else listed since.
    fn list_borrow_late(&mut self, mark: (usize, usize)) {
        for ty in self.cx.out.types.set_aside(mark) {
            if matches!(self.cx.out.types.kind(ty), TyKind::Reference { .. }) {
                self.sem.literal_borrows.push(ty);
            }
        }
    }

    /// The use that brought the projection whose normal form value type
    /// `from` is, while its implementation leaves a trait argument to later
    /// inference: a type `from` is not coerced to leaves the use's bound
    /// unmet (`method-outputs/repeated`: `(B, B)` of `impl<A, B>
    /// Change<B> for View<A>` for `(T, U)`).
    fn open_result(&mut self, from: T) -> Option<NodeId> {
        let value = self.inf.shallow(from);
        if value.as_canon().is_some() {
            return None;
        }
        let mut k = 0;
        while k < self.inf.open_results.len() {
            let at = self.inf.open_results[k] as usize;
            let count = self.inf.projections[at].targs.len();
            let open = (1..count).any(|i| {
                let t = self.inf.projections[at].targs[i];
                self.has_vars(t)
            });
            if !open && !self.inf.probing() {
                self.inf.open_results.remove(k);
                continue;
            }
            k += 1;
            let p = &self.inf.projections[at];
            let (var, brought) = (p.var, p.brought);
            if open && self.inf.shallow(var) == value {
                return Some(NodeId::from_index(brought));
            }
        }
        None
    }

    /// The use whose associated equality gave variable `from` its known
    /// type while the implementation's arguments are still open
    /// (`member-inference/seed-lifetime-mismatch` with the value inferred).
    fn open_equality(&mut self, from: T) -> Option<NodeId> {
        let root = self.inf.var_root(from)?;
        for at in 0..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            let (var, bound, count) = (p.var, p.bound, p.targs.len());
            if !(p.done && p.equality && bound != NONE) || self.inf.var_root(var) != Some(root) {
                continue;
            }
            for k in 0..count {
                let t = self.inf.projections[at].targs[k];
                if self.has_vars(t) {
                    return Some(NodeId::from_index(bound));
                }
            }
        }
        None
    }

    /// A coercion's failure `e` at `node`: a rigid projection against a
    /// type that is none needs an equality where the coercion compares
    /// the two themselves (or what the references and pointers left after
    /// its dereferences point to, an array's elements where it unsizes),
    /// and merely differs inside a type
    /// (`blanket-normalization/premise-wins`: `&Array<T::Size>` is no
    /// `&Array<u8>`). A body's result ([`Body::coerce_result`]) is not
    /// one.
    fn coercion_error(
        &mut self,
        (node, open): (NodeId, Option<NodeId>),
        e: TypeError,
        from: T,
        to: T,
    ) -> TypeError {
        if let Some(site) = open.or_else(|| self.open_equality(from)) {
            return self.error(site, super::solve::UNPROVED);
        }
        let refuted = [from, to].into_iter().find_map(|t| self.refuted_result(t));
        if let Some(error) = refuted {
            return error;
        }
        if node == self.root {
            return self.result_error(node, e, from);
        }
        if let Kind::Block { .. } = self.ast.node(node).kind
            && let Some(call) = self.inferred_result(node, from)
        {
            return self.error(call, INCOMPATIBLE);
        }
        if e.message != super::body::PROJECTION_EQUALITY && e != self.error(node, INCOMPATIBLE) {
            return e;
        }
        // A deref coercion strips the source's extra references first.
        let mut x = self.inf.shallow(from);
        let mut y = self.inf.shallow(to);
        if matches!(self.view(y), View::Reference(..)) {
            let extra = self.deref_depth(x, y);
            x = self.dereferenced(x, extra);
        }
        if let (
            View::Reference(_, _, a) | View::Pointer(_, a),
            View::Reference(_, _, b) | View::Pointer(_, b),
        ) = (self.view(x), self.view(y))
        {
            (x, y) = (self.inf.shallow(a), self.inf.shallow(b));
            if let (View::Array(a, _), View::Slice(b)) = (self.view(x), self.view(y)) {
                (x, y) = (self.inf.shallow(a), self.inf.shallow(b));
            }
        }
        let message = match self.projected(x) != self.projected(y) {
            true => super::body::PROJECTION_EQUALITY,
            false => INCOMPATIBLE,
        };
        self.error(node, message)
    }

    /// Whether `t` stands for a pending projection, or points to one of a
    /// type that has no implementation, a parameter or associated type.
    fn pending_source(&mut self, t: T) -> bool {
        let mut inner = t;
        while let View::Reference(_, _, x) | View::Pointer(_, x) = self.view(inner) {
            inner = x;
        }
        let View::Var(var) = self.view(inner) else {
            return false;
        };
        let Some(at) = self.inf.pending_projection_of(var) else {
            return false;
        };
        let subject = self.inf.projections[at].targs[0];
        inner == t
            || self.resolve(subject).is_some_and(|ty| {
                matches!(
                    self.cx.out.types.kind(ty),
                    TyKind::Param { .. } | TyKind::Projection { .. }
                )
            })
    }

    /// Whether type `t`, as far as it is known, is an associated type.
    fn projected(&mut self, t: T) -> bool {
        match (t.as_canon(), self.view(t)) {
            (Some(ty), _) => matches!(self.cx.out.types.kind(ty), TyKind::Projection { .. }),
            (None, View::Var(var)) => self.inf.pending_projection_of(var).is_some(),
            _ => false,
        }
    }

    /// Type `from` of a value to coerce to `to`, or to what the other
    /// branches of its `if` or `match` or elements of its array are. An unknown source takes what the
    /// pending goals decide first (rustc's coercion resolves its source with
    /// obligations: `U::m(7u8)` under `U: B<<T as A>::Out, _> + B<u8, u8>`
    /// is a `u8`, `conflicting-arguments`; `x.cast()` under a supertrait's
    /// `CastInto<i16>` is an `i16`, `projected-receivers/wrong-target`;
    /// `o.as_ref()` of a `Box<dyn A>` is a `&dyn A`).
    fn settle_source(&mut self, from: T, to: Option<T>) -> TResult<T> {
        if self.goals.is_empty() {
            return Ok(from);
        }
        let open = match (self.view(from), to) {
            (View::Var(var), _) => self.inf.var_kind(var) == VarKind::General,
            (View::Reference(_, _, x), None) => {
                matches!(self.view(x), View::Var(var) if self.inf.var_kind(var) == VarKind::General)
            }
            (_, Some(to)) => self.open_unsizing_source(from, to),
            _ => false,
        };
        if !open {
            return Ok(from);
        }
        self.progress_source_goals(from)?;
        let from = self.inf.shallow(from);
        // What they decided gives a referent's projection its form.
        if self.inf.has_projection_work() && matches!(self.view(from), View::Reference(..)) {
            self.normalize_projections()?;
        }
        Ok(from)
    }

    /// Settles type `t` of a branch or array element before it meets the
    /// other ones or the expected type ([`Body::settle_source`]): `&?T` would unify with
    /// the first other reference.
    pub(super) fn settle_branch(&mut self, t: T, expect: Expect) -> TResult<()> {
        let to = match expect {
            Expect::Has(to) if !self.has_vars(to) => Some(to),
            _ => None,
        };
        self.settle_source(t, to).map(|_| ())
    }

    /// Settles what the value `t` of a branch and the expected type leave
    /// open in each other, before the later branches are typed: rustc's
    /// `CoerceMany` coerces each branch to the expectation as it is typed
    /// (`state = match &state { Empty => Ready(next), Ready(old) =>
    /// Ready(old.add(next)) }` decides `Ready`'s argument, `if c { v }
    /// else { v.len() }` as `String` the type of `v`). A mismatch is left
    /// to the join's own coercion. The value of an associated type
    /// normalizes first, as at that coercion.
    pub(super) fn settle_expected(&mut self, t: T, expect: Expect) -> TResult<()> {
        let Expect::Has(target) = expect else {
            return Ok(());
        };
        if !self.has_vars(t) && !self.has_vars(target) {
            return Ok(());
        }
        if self.inf.has_projection_work()
            && (self.pending_source(t) || self.unsizes_pending(t, target))
        {
            self.normalize_projections()?;
        }
        let t = self.inf.shallow(t);
        let pairs = self.expected_pairs(t, target);
        self.inf.probe();
        let met = self.unify_pairs(&pairs);
        self.inf.rollback();
        if met {
            self.unify_pairs(&pairs);
        }
        Ok(())
    }

    /// Whether a coercion of reference `from` to `to` may unsize the value
    /// of an associated type still pending, or a value that holds one.
    fn unsizes_pending(&mut self, from: T, to: T) -> bool {
        let (View::Reference(_, _, x), View::Reference(_, _, y)) = (self.view(from), self.view(to))
        else {
            return false;
        };
        (self.pending_projection(x) || self.inf.holds_pending_projection(x, &self.cx.out.types))
            && self.unsized_tail(y)
    }

    /// Whether `x`, not known yet, may become the object `y`. rustc takes
    /// it for `y` itself if that is a slice.
    fn may_be_object(&mut self, x: T, y: T) -> bool {
        let y = self.inf.shallow(y);
        matches!(self.view(x), View::Var(_))
            && self.inf.object_targs(y, &self.cx.out.types).is_some()
    }

    /// The types that a coercion of `t` to `target` makes equal: the
    /// referents of pointers, but an array's element and a slice's, or the
    /// whole types. A referent or an argument (`Box<_>` for `Box<dyn A>`)
    /// that may become an object decides nothing.
    fn expected_pairs(&mut self, t: T, target: T) -> Vec<(T, T)> {
        match (self.view(t), self.view(target)) {
            // A branch has a sized value: an unsized expectation is a hint.
            (View::Var(_), _) if self.unsized_tail(target) => Vec::new(),
            (View::Reference(m, _, x) | View::Pointer(m, x), View::Pointer(n, y))
            | (View::Reference(m, _, x), View::Reference(n, _, y))
                if m || !n =>
            {
                if self.may_be_object(x, y) {
                    return Vec::new();
                }
                let derefs = self.deref_depth(x, y);
                let x = self.dereferenced(x, derefs);
                match self.tail_unsizing(x, y) {
                    Some((mut pairs, element, expected)) => {
                        pairs.push((element, expected));
                        pairs
                    }
                    None => vec![(y, x)],
                }
            }
            (View::Adt(d, xs), View::Adt(def, ys)) if d == def => {
                let types = &self.cx.out.types;
                let count = (self.inf.child_count(xs, types)).min(self.inf.child_count(ys, types));
                for at in 0..count {
                    let types = &self.cx.out.types;
                    let (x, y) = (self.inf.child(xs, types, at), self.inf.child(ys, types, at));
                    if self.may_be_object(x, y) {
                        return Vec::new();
                    }
                }
                vec![(target, t)]
            }
            _ => vec![(target, t)],
        }
    }

    fn coerce_at(&mut self, node: NodeId, from: T, to: T) -> TResult<()> {
        // A where-clause pick's path coerced as a value consults the
        // assumptions there (`bound-argument-function-value-accept`).
        if self.cx.semantics && self.sem.pin_nodes.contains_key(&node.index()) {
            self.ensure_aliases(node);
        }
        let given = from;
        let mut from = self.inf.shallow(given);
        // A source standing for a pending projection takes its normal
        // form first, as rustc resolves the source with its obligations
        // (std's `bufs.iter().for_each(|b| self.write_to_buffer_unchecked(
        // b))`: `b` is `<Iter<IoSlice> as Iterator>::Item`, `&IoSlice`,
        // which then derefs to `&[u8]`), as does the referent it compares
        // where only bounds give it one.
        if self.inf.has_projection_work() && self.pending_source(from) {
            self.normalize_projections()?;
            from = self.inf.shallow(from);
        }
        if !self.inf.open_results.is_empty() {
            self.open_source = self.open_result(from);
        }
        from = self.settle_source(from, Some(to))?;
        if from == T::canon(ty::NEVER) {
            self.inf.mark_diverging(to);
            self.adjust(node, AdjustKind::Never, to);
            return Ok(());
        }
        if self.cx.semantics && self.join_into_known(node, from, to)? {
            return Ok(());
        }
        // A target holding a pending projection normalizes it first when
        // its inputs are known (`let _: P<_> = (x, y)` for `type P<T> =
        // (T, <T as A>::Out)` reborrows `y` to the normal form).
        let mut to = to;
        if self.inf.has_projection_work()
            && self.inf.holds_pending_projection(to, &self.cx.out.types)
        {
            self.normalize_projections()?;
            // A normal form now known coerces as the written type would
            // (`let p: <u8 as A<T>>::Out = x;` defined `&'static u8`
            // copies `x`).
            to = self.inf.shallow(to);
        }
        // A reference join coerces each of its branches (fixture
        // `references/accept-lazy`) directly to the target: their
        // reborrows into the join's fresh type are withdrawn. A branch's
        // deref coercion is its own (`let r: &u8 = if c { &rb } else {
        // &rb }` with `rb: &u8` reads `*rb`: the join's `&&u8` reborrow
        // stored `&rb`); an identical determined reference type uses
        // value rules (`wide-native/slice-branch`,
        // `pattern-native/rest-return`: a parameter returned as its own
        // type is copied). An open variable takes the join's type instead
        // (rustc's coercion into a variable unifies: `let r; r = match b
        // { 0 => b"ab", _ => &v[..] }` as `&[u8]`, where the first arm
        // fixed it at `&[u8; 2]`).
        let open =
            matches!(self.view(to), View::Var(var) if self.inf.var_kind(var) == VarKind::General);
        if !open && self.coerce_join(node, to)? {
            return Ok(());
        }
        // A function item expected as a pending projection with a known
        // `Self` normalizes it first, as a join's branch does (rustc
        // normalizes the annotation: `let p: <W as A<_>>::Out = g`
        // coerces `g` to the definition's `fn(u8)`). Other sources keep
        // unifying first: normalization erases the projection's regions.
        if self.inf.has_projection_work()
            && matches!(self.view(to), View::Var(_))
            && matches!(self.view(from), View::FnItem(..))
        {
            self.normalize_projections()?;
        }
        // A reference expected at a pending projection's referent
        // (`let y: &Y::Item = &z` for `z: &Y::Item`) settles it first:
        // an open variable there would take the source's extra layer.
        if self.inf.has_projection_work()
            && let (View::Reference(_, _, x), View::Reference(_, _, y)) =
                (self.view(from), self.view(to))
            && matches!(self.view(x), View::Reference(..))
            && matches!(self.view(y), View::Var(_))
        {
            self.normalize_projections()?;
        }
        // A reference to a pending projection's value coerced to an
        // object's settles it first: its rigid normal form unsizes
        // through the declaration's item bounds, where the open variable
        // would take the object (core `Discriminant`'s `fmt`: `&self.0`
        // for `&dyn Debug`; plain crates too). So does one coerced to
        // any unsized referent: rustc normalized it as the call's
        // receiver was known (core `array::IntoIter::unsize`'s
        // `self.inner.deref()` for `&PolymorphicIter<[_]>`). So does one
        // holding it (core `FlatMap`'s `&self.inner` for `&dyn Debug`).
        if self.inf.has_projection_work() && self.unsizes_pending(from, to) {
            self.normalize_projections()?;
        }
        let mut source = self.view(from);
        let mut target = self.view(to);
        let lazy = self.is_lazy(from) || self.uninterned_let(from);
        // A known reference built during typing (a `ref` binding's local)
        // reborrows like its canonical type; a borrow whose referent is
        // still inferred takes the expected referent first (fixture
        // `references/reject-nan`: `&(0.0/0.0)` as `&f32`).
        if from.as_canon().is_none()
            && let (View::Reference(m1, r1, x), View::Reference(m2, r2, y)) = (source, target)
        {
            // Its resolution below interns the borrowed value's type, after
            // the closures it holds ([`Body::list_pending_closures`]).
            if self.cx.semantics && !self.sem.closure_exits.is_empty() {
                self.list_pending_closures();
            }
            // A deref coercion unifies the referent its dereferences
            // reach (`&&&3` as `&&u8`: `&{integer}` with `&u8`); toward
            // an object the unsizing comes first (rustc's
            // `coerce_unsized` before autoderef; core's
            // `.field(&self.as_slice())`: `&&[T]` as `&dyn Debug`).
            let object = y
                .as_canon()
                .is_some_and(|c| matches!(self.cx.out.types.kind(c), TyKind::Dynamic { .. }));
            let derefs = if object { 0 } else { self.deref_depth(x, y) };
            let x = self.dereferenced(x, derefs);
            // An inferred array referent unsizes to a slice of its
            // element, which unifies (rustc's `[T; N]: Unsize<[T]>`;
            // `wide-native/slice-return`: `&a` of `[3,7,9]` as
            // `&[u8]`). A struct whose tail parameter holds such an
            // array unsizes the same way (`factory-slice-context`:
            // `&make([7u8, 9u8])` as `&W<[u8]>`); its other arguments
            // unify.
            let tail = match x.as_canon().is_none() && (m1 == m2 || m1) && derefs == 0 {
                true => self.tail_unsizing(x, y),
                false => None,
            };
            let mut extent = 0;
            let unsizing = tail.is_some();
            if let Some((pairs, e, f)) = tail {
                for (a, b) in pairs {
                    self.unify_parts(node, a, b)?;
                }
                self.unify_parts(node, e, f)?;
                extent = self.cx.out.types.len();
                // An element still inferred (an integer literal's) is
                // known once numeric defaults apply (rustc's coercion
                // keeps the `Unsize` obligation pending).
                if self.resolve(from).is_none() {
                    return self.open_reborrow(node, (from, to), m2, (x, y, 1));
                }
            } else if (m1 == m2 && r1 != r2 || m1 && !m2 || derefs > 0)
                && x.as_canon().is_none()
                && (derefs > 0
                    || self.object_tail(x, y).is_none() && self.pending_tail(x, y).is_none())
                && !self.derefs_toward(x, y)
            {
                // (A struct whose tail unsizes to an object coerces as
                // [`Body::object_coercion`] decides; a known referent of
                // another shape may deref toward the target through a source
                // core's `Deref`, also below a reference: `&n` of a loop's
                // `n: &String` as `&str`.) A mutable source toward a shared
                // target unifies its referent the same way (rustc's autoderef
                // step: `&mut y` of `let mut y = 13` passed as `&u8`,
                // `shared-call-reborrow/native`).
                self.unify_parts(node, x, y)?;
            }
            if !unsizing {
                extent = self.cx.out.types.len();
            }
            if !lazy && let Some(ty) = self.resolve(from) {
                if self.cx.patterns_view {
                    self.cx.out.types.hide_since(extent);
                }
                from = T::canon(ty);
                source = self.view(from);
            } else if lazy
                && let View::Reference(m, r, x) = source
                && let Some(x) = self.resolve(x)
            {
                // A lazy borrow of a numeric variable the target decided.
                source = View::Reference(m, r, T::canon(x));
            }
            // The semantic view lists a borrow that waited for a literal's
            // type with its reborrow, as the body ends (`g(&[1, 2]); [m, 1,
            // 1]`: `[u8; 3]` before `[u8; 2]`).
            if self.cx.semantics
                && self.cx.out.types.len() > extent
                && self.literal_borrow(node)
                && let Some(ty) = self.resolve(given)
            {
                self.sem.literal_borrows.push(ty);
                self.cx.out.types.hide_since(extent);
            }
        }
        // A lazy expression borrow coerces as a known reference.
        let known = from.as_canon().is_some() || lazy;
        // A known array referent (or a struct whose tail holds one)
        // unsizes to an inferred slice of its element the same way
        // (`f(&[1u8, 2])` for `fn f<T>(_: &[T])`).
        if known
            && let (View::Reference(m1, _, x), View::Reference(m2, r2, y)) = (source, target)
            && y.as_canon().is_none()
            && (m1 == m2 || m1)
            && let Some((pairs, e, f)) = self.tail_unsizing(x, y)
        {
            for (a, b) in pairs {
                self.unify_parts(node, a, b)?;
            }
            self.unify_parts(node, e, f)?;
            if let Some(y) = self.resolve(y) {
                target = View::Reference(m2, r2, T::canon(y));
            }
        }
        if self
            .object_coercion(node, from, to, (source, target))?
            .is_some()
            || self.pending_object(node, from, to, (source, target))?
            || self.struct_unsizing(node, from, to, (source, target))?
        {
            return Ok(());
        }
        self.check_convention(node, source, target)?;
        let shallow_to = self.inf.shallow(to);
        match (source, target) {
            (View::Closure(id), View::Function { is_unsafe, .. }) => {
                self.closure_pointer(node, (id, from), to, is_unsafe)?;
                self.adjust(node, AdjustKind::FunctionPointer, to);
                Ok(())
            }
            (View::FnItem(def, sig, targs), View::Function { is_unsafe, .. }) => {
                self.reify_coercion(node, (from, to), (def, sig, targs), is_unsafe)
            }
            // `&mut T` as `&U` reborrows the referent shared.
            (View::Reference(true, _, x), View::Reference(false, _, y)) if known => {
                if y.as_canon().is_none() {
                    let derefs = self.deref_depth(x, y);
                    let inner = self.dereferenced(x, derefs);
                    // A referent that reaches the partly inferred target
                    // only through its `Deref` takes those steps, as the
                    // inferred source below does (`units.copy_from_slice(
                    // scratch)` for `scratch: &mut Vec<Unit>`: `&[?T]`).
                    if !self.referents_unify(inner, y)
                        && self.derefs_toward(x, y)
                        && self.overloaded_coercion(node, (from, to), (x, y), false)?
                    {
                        return Ok(());
                    }
                    self.unify_parts(node, inner, y)?;
                }
                let y = self.resolve(y).map_or(y, T::canon);
                if self.same_shape(x, y) || self.unsizes(x, y) {
                    return self.reborrow_at(node, from, to, false, (x, y, 1));
                }
                match self.deref_coercion(x, y, false) {
                    Some((x, derefs)) => self.reborrow_at(node, from, to, false, (x, y, derefs)),
                    // Through a source core's `Deref`.
                    None if self.overloaded_coercion(node, (from, to), (x, y), false)? => Ok(()),
                    None if self.deref_unsizes(x, y) => {
                        Err(self.error(node, super::unsize::UNSIZE_DEREF))
                    }
                    None => Err(self.error(node, INCOMPATIBLE)),
                }
            }
            // So does one whose referent is still inferred, and a shared
            // one through its references (`&mut v` and `&&v` of an integer
            // as `&{integer}`).
            (View::Reference(m1, _, x), View::Reference(false, _, y))
                if !known && (m1 || self.deref_depth(x, y) > 0) =>
            {
                let derefs = self.deref_depth(x, y);
                let inner = self.dereferenced(x, derefs);
                if !self.referents_unify(inner, y)
                    && self.derefs_toward(x, y)
                    && self.overloaded_coercion(node, (from, to), (x, y), false)?
                {
                    return Ok(());
                }
                self.unify_parts(node, inner, y)?;
                let referents = (inner, y, derefs as u8 + 1);
                self.open_reborrow(node, (from, to), false, referents)
            }
            (View::Reference(false, ..), View::Reference(true, ..)) => {
                Err(self.error(node, SHARED_TO_MUTABLE))
            }
            (View::Reference(m1, r1, x), View::Reference(m2, r2, y))
                if m1 == m2
                    && (r1 != r2 || x != y)
                    && known
                    && (self.same_shape(x, y) || self.unsizes(x, y)) =>
            {
                self.reborrow_at(node, from, to, m1, (x, y, 1))
            }
            // The semantic view reborrows a mutable reference coerced to
            // its own type too (rustc's `coerce_borrowed_pointer` skips
            // only a shared `&*x`): an inference region and its
            // same-shape coercion (`mutation`; tails, `return`,
            // annotated `let`).
            (View::Reference(true, r1, x), View::Reference(true, r2, y))
                if r1 == r2 && x == y && from.as_canon().is_some() =>
            {
                self.reborrow_at(node, from, to, true, (x, y, 1))
            }
            // The semantic view reborrows one that only literals leave
            // open as it does a known one (`selection/tuple-receiver/
            // inferred-key`: `&(3, b)` as `&'3 (?, &'1 T)`).
            (View::Reference(false, _, x), View::Reference(false, _, y))
                if !known && self.cx.semantics && self.open_numbers(x) && self.open_numbers(y) =>
            {
                self.reborrow_at(node, from, to, false, (x, y, 1))
            }
            // A partly inferred source's overloaded steps (alloc's
            // `&mut new_node` for `new_node: Box<LeafNode<?K, ?V>, A>` as
            // `&mut LeafNode<K, V>`).
            (View::Reference(m1, _, x), View::Reference(m2, _, y))
                if m1 == m2
                    && !known
                    && self.derefs_toward(x, y)
                    && self.overloaded_coercion(node, (from, to), (x, y), m2)? =>
            {
                Ok(())
            }
            (View::Reference(m1, _, x), View::Reference(m2, _, y)) if m1 == m2 && known => {
                match self.deref_coercion(x, y, m2) {
                    Some((x, derefs)) => self.reborrow_at(node, from, to, m2, (x, y, derefs)),
                    // A mutable reference coerced to a mutable reference type
                    // built during inference (an earlier coercion's
                    // resolution, or a partly inferred expectation) reborrows
                    // once the referents unify (rustc's
                    // `coerce_borrowed_pointer`;
                    // `method-selection/mutable-local-hole`); only an
                    // unresolved variable takes the value itself.
                    None if m1
                        && to.as_canon().is_none()
                        && self.derefs_toward(x, y)
                        && self.overloaded_coercion(node, (from, to), (x, y), m2)? =>
                    {
                        Ok(())
                    }
                    None if m1 && to.as_canon().is_none() => {
                        self.unify_parts(node, x, y)?;
                        self.reborrow_at(node, from, to, true, (x, y, 1))
                    }
                    // The semantic view reborrows a shared one the same way
                    // (`dispatch-captured-lifetimes`: `&3u8` as `&'r ?Self`).
                    None if self.cx.semantics
                        && to.as_canon().is_none()
                        && self.referents_unify(x, y) =>
                    {
                        self.unify_parts(node, x, y)?;
                        self.reborrow_at(node, from, to, false, (x, y, 1))
                    }
                    // A partly inferred referent (`&&[u8; 1]` as `&[?T;
                    // 1]`) takes the first deeper dereference that
                    // unifies, as rustc's autoderef probes each step
                    // (`reference-tail-inference`).
                    None if !m1
                        && y.as_canon().is_none()
                        && !self.referents_unify(x, y)
                        && !self.derefs_toward(x, y) =>
                    {
                        match self.deref_unifying(x, y) {
                            Some((x, derefs)) => {
                                self.unify_parts(node, x, y)?;
                                self.reborrow_at(node, from, to, false, (x, y, derefs))
                            }
                            None => self.unify_parts(node, from, to),
                        }
                    }
                    None if self.overloaded_coercion(node, (from, to), (x, y), m2)? => Ok(()),
                    None if self.deref_unsizes(x, y) => {
                        Err(self.error(node, super::unsize::UNSIZE_DEREF))
                    }
                    None => self.unify_parts(node, from, to),
                }
            }
            // A reference or raw pointer as a raw pointer (the safe
            // pointer coercions, [`Body::raw_coercion`]).
            (View::Reference(m1, _, x), View::Pointer(m2, y)) if m1 || !m2 => {
                self.raw_coercion(node, from, to, (m1, x, true), (m2, y))
            }
            (View::Pointer(m1, x), View::Pointer(m2, y)) if m1 || !m2 => {
                self.raw_coercion(node, from, to, (m1, x, false), (m2, y))
            }
            (View::Reference(false, ..) | View::Pointer(false, _), View::Pointer(true, _)) => {
                Err(self.error(node, super::foreign::RAW_STRENGTHEN))
            }
            (
                View::Function {
                    is_unsafe: false,
                    c_abi: a,
                    ..
                },
                View::Function {
                    is_unsafe: true,
                    c_abi: b,
                    ..
                },
            ) if a == b => self.unsafe_pointer(node, from, to),
            (_, View::Var(var))
                if self.cx.semantics && self.inf.var_kind(var) == VarKind::General =>
            {
                match self.generalized(node, from) {
                    Some(general) => self.unify_parts(node, general, to),
                    None => self.unify_parts(node, from, to),
                }
            }
            // So are tuples and arrays (`let s: (&u8, u8) = x` for `x:
            // (&'b u8, u8)`; `n9`: a tuple typed under the universal
            // aliases as its annotation).
            (View::Adt(..), View::Adt(..))
            | (View::Tuple(_), View::Tuple(_))
            | (View::Array(..) | View::ArrayN(..), View::Array(..) | View::ArrayN(..))
                if self.cx.semantics =>
            {
                self.unify_parts(node, from, to)?;
                self.aggregate_coercion(node, from, to);
                Ok(())
            }
            // Rigid projections under other regions: a same-shape
            // coercion proving the target's application
            // (`callable-projections/free-function`: `x: T::Out` as `f`'s
            // input `<T as A<'1>>::Out`).
            // A field's normalized type is its projection variable's
            // binding (`W::<'a, T> { v: x }` for field `T::Out`).
            (View::Rigid, View::Rigid)
                if self.cx.semantics && self.projection_pair(from, shallow_to) =>
            {
                self.projection_coercion(node, from, to, shallow_to)
            }
            // (A variable target is decided by what decided the source.)
            _ if self.inf.shallow(given) == from => self.unify_parts(node, given, to),
            _ => self.unify_parts(node, from, to),
        }
    }

    /// A same-shape coercion between rigid projections under other regions
    /// in the semantic view, `shallow_to` being `to` resolved one level
    /// ([`Body::coerce_at`]): it proves the target's application.
    fn projection_coercion(&mut self, node: NodeId, from: T, to: T, shallow_to: T) -> TResult<()> {
        self.unify(node, from, to)?;
        let (actual, expected) = (from.0, shallow_to.0);
        if actual != expected {
            self.regions.push(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected,
                kind: "same-shape",
            });
            // A declared source (the function's own lifetimes) is
            // proved under the aliases first, as is a value path's
            // written argument (`-> T::Out { require::<T::Out>() }`; a
            // function pointer's opened result is proved as it opens).
            let source = super::semantic::names_outer(&self.cx.out.types, actual)
                || self.sem.written_aliased.contains_key(&actual);
            if source {
                self.projection_rows(actual);
            }
            self.projection_rows(expected);
            // A field's own value does not ([`Pending::field_value`]).
            if self.sem.field_value.is_none_or(|f| f.value != node) {
                self.note_normal_forms(expected);
            }
            // A function pointer's argument computes its proved source's
            // too ([`Pending::proved_source`]).
            if source {
                self.sem.proved_source = Some((node, actual));
            }
            self.sem.formal_proved = true;
        }
        Ok(())
    }

    /// Coerces the branches of the reference join at `node` (an `if` or
    /// `match` joined through fresh reference regions) directly to `to`,
    /// withdrawing their reborrows into the join ([`Body::coerce_at`]);
    /// whether `node` is such a join.
    fn coerce_join(&mut self, node: NodeId, to: T) -> TResult<bool> {
        let Some(mut joined) = self.joins.remove(&node.index()) else {
            return Ok(false);
        };
        for facts in &joined.facts {
            self.retract_reborrows(facts.clone());
        }
        // Their borrows are the join's.
        let from = self.deferred_borrows.len();
        let start = self.facts.len();
        for &(branch, t) in &joined.branches {
            self.coerce(branch, t, to)?;
        }
        // The record stays: an outer join that moves again withdraws
        // these steps and re-coerces the construct, which redoes its
        // branches (`if c { &a2 } else if d { &[] } else if e { b"cd"
        // } else { s }`: the innermost `if`'s `b"cd"` lost its unsizing
        // when the next `if` out moved, and read a thin pointer).
        joined.facts.push(start..self.facts.len());
        self.joins.insert(node.index(), joined);
        // The join's value is the coerced branches' (rustc's
        // `CoerceMany` types the construct at the target): its merge
        // storage holds `&[u8]` when `&[u8; 3]` branches unsize to it.
        self.retype(node, to);
        if self.cx.semantics {
            for at in from..self.deferred_borrows.len() {
                self.sem.join_borrows.insert(at, node.index());
            }
        }
        Ok(true)
    }

    /// A function item `from` (`def` with signature `sig` under `targs`)
    /// reified to the function pointer type `to`, with the semantic
    /// view's coercion record ([`Body::coerce_at`]).
    fn reify_coercion(
        &mut self,
        node: NodeId,
        (from, to): (T, T),
        (def, sig, targs): (u32, T, super::infer::Children),
        is_unsafe: bool,
    ) -> TResult<()> {
        // A safe item reifies to an `unsafe` pointer as well (rustc's
        // `ReifyFnPointer` then `UnsafeFnPointer`;
        // `primitive-add/unsafe-call`). A safe function with target
        // features the body has reifies safe
        // ([`Body::check_convention`] rejected another).
        let sig = match is_unsafe {
            true => self.inf.as_unsafe(sig, &mut self.cx.out.types),
            false if self.reifies_safe(def) => {
                self.inf.with_safety(sig, &mut self.cx.out.types, false)
            }
            false => sig,
        };
        // A target still holding a variable (`let p: fn(_) =
        // take;`) meets the item's signature with its late-bound
        // lifetimes opened at the item: `fn(&'1 u8)`, not the
        // binder's region.
        let open = self.cx.semantics
            && self.inf.binders(sig, &self.cx.out.types) > 0
            && self.inf.holds_unbound(to, &self.cx.out.types);
        if open {
            let binders = self.inf.binders(sig, &self.cx.out.types);
            let vars: Vec<Region> = (0..binders)
                .map(|_| self.fresh_region(node, "inference"))
                .collect();
            let opened = self.instantiate_late(sig, &vars);
            self.unify(node, opened, to)?;
        } else {
            self.reify_item(node, (from, targs), sig, to)?;
        }
        self.adjust(node, AdjustKind::FunctionPointer, to);
        // A signature with region binders leaves a pending
        // obligation (fixture `text/accept-function-elision`).
        let sig = self.resolve(sig).unwrap_or(ty::NEVER);
        // The semantic view's lazy member item is patched in as
        // the body ends (`dispatch-constant-borrowed-method`).
        let mut binders = matches!(
            self.cx.out.types.kind(sig),
            TyKind::Function { binders: 1.., .. }
        );
        // The semantic view records the reification of an item
        // with regions in its arguments too, to the target
        // (`specialization/reified`, `free-function`).
        let mut expected = sig;
        if self.cx.semantics {
            binders |= match from.as_canon() {
                Some(item) => self.item_regions(item),
                // A lazy item has its early lifetimes' arguments,
                // and its type arguments' regions
                // (`captured-input-established-by-callable`).
                None => {
                    self.cx.out.generics_of(def).0.iter().any(|p| p.early)
                        || (0..self.inf.child_count(targs, &self.cx.out.types)).any(|i| {
                            let t = self.inf.child(targs, &self.cx.out.types, i);
                            self.inf.holds_regions(t, &self.cx.out.types)
                        })
                }
            };
            expected = self.resolve(to).unwrap_or(sig);
        }
        // A lazy item whose type arguments are inferred records
        // the reification tentatively (`b2`: `let g: fn(_) = take;
        // g(x)`), kept if its arguments name a region.
        let tentative = self.cx.semantics && !binders && from.as_canon().is_none();
        if tentative {
            self.sem.reified.push((self.regions.len(), to));
        }
        let actual = match from.as_canon() {
            None if self.cx.semantics && (binders || tentative) => {
                self.deferred_borrows.push(DeferredBorrow {
                    lazy: Some((self.regions.len(), from)),
                    late: None,
                    record: 0,
                    fact: 0,
                    under: None,
                    borrow: None,
                    target: None,
                    open: None,
                    pointer: None,
                });
                Some(NONE)
            }
            actual => actual,
        };
        if let (Some(actual), true) = (actual, binders || tentative) {
            if self.cx.semantics && !tentative && expected == sig && self.resolve(to).is_none() {
                self.sem.retarget.push((self.regions.len(), to));
            }
            self.regions.push(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected,
                kind: "function-pointer",
            });
        }
        Ok(())
    }

    /// The semantic view's coercion record of an aggregate value of type
    /// `from` at `node` to `to`, the same aggregate under other regions:
    /// a same-shape coercion (`body-equivalent`, `qualified-existential-
    /// captures`).
    fn aggregate_coercion(&mut self, node: NodeId, from: T, to: T) {
        // A copy of `from` under fresh regions its pending projections
        // delayed comes first ([`Body::delayed_copy`]).
        if !self.sem.aggregate_copies.is_empty() {
            self.delayed_copy(from);
        }
        // Unified types without regions are the same (their types are
        // interned as the body resolves them).
        let types = &self.cx.out.types;
        if !self.inf.holds_regions(from, types) && !self.inf.holds_regions(to, types)
            || self.inf.same_regions(from, to)
        {
            return;
        }
        // A `let`'s deferred general aggregate keeps its writeback place.
        let deferred = self.sem.deferred.contains_key(&self.inf.shallow(to));
        let (Some(actual), Some(expected)) = (
            self.resolve(from),
            if deferred {
                Some(NONE)
            } else {
                self.resolve(to)
            },
        ) else {
            return;
        };
        if actual == expected {
            return;
        }
        if deferred {
            self.sem.lazy_lets.push((self.regions.len() as u32, to));
        }
        self.regions.push(RegionRecord::Coercion {
            body: (self.file, self.root.index()),
            source: (self.file, node.index()),
            actual,
            expected,
            kind: "same-shape",
        });
    }

    /// Whether referents `x` and `y` unify (probed).
    /// The first dereference of shared referent `x` past itself (two or
    /// more) whose referent unifies with `y`, with its count.
    fn deref_unifying(&mut self, x: T, y: T) -> Option<(T, u8)> {
        let mut current = x;
        for derefs in 2..=u8::MAX {
            match self.view(current) {
                View::Reference(_, _, inner) => current = inner,
                _ => return None,
            }
            if self.referents_unify(current, y) {
                return Some((current, derefs));
            }
        }
        None
    }

    pub(super) fn referents_unify(&mut self, x: T, y: T) -> bool {
        self.inf.probe();
        let ok = self.inf.unify(x, y, &self.cx.out.types).is_ok();
        self.inf.rollback();
        ok
    }

    /// Whether every `(a, b)` in `pairs` and `tail` unify simultaneously in a
    /// single inference transaction (always rolled back).
    pub(super) fn all_unify(&mut self, pairs: &[(T, T)], (e, f): (T, T)) -> bool {
        self.inf.probe();
        let ok = pairs
            .iter()
            .all(|&(a, b)| self.inf.unify(a, b, &self.cx.out.types).is_ok())
            && self.inf.unify(e, f, &self.cx.out.types).is_ok();
        self.inf.rollback();
        ok
    }

    /// The dereferences of an inferred referent `x` that a deref coercion
    /// to referent `y` takes before unifying: rustc's autoderef unifies at
    /// the first step that succeeds, which through references alone is
    /// where the reference layers left of `x` equal `y`'s; none when `y`
    /// ends in a general variable (the first step unifies) or `x` has no
    /// more layers.
    fn deref_depth(&mut self, x: T, y: T) -> u32 {
        let (dx, _) = self.reference_layers(x);
        let (dy, open) = self.reference_layers(y);
        if open || dx <= dy { 0 } else { dx - dy }
    }

    /// `t` after `derefs` of its leading references.
    fn dereferenced(&mut self, mut t: T, derefs: u32) -> T {
        for _ in 0..derefs {
            if let View::Reference(_, _, inner) = self.view(t) {
                t = inner;
            }
        }
        t
    }

    /// The leading reference layers of `t`, and whether a general type
    /// variable (possibly a further reference) follows them.
    pub(super) fn reference_layers(&mut self, mut t: T) -> (u32, bool) {
        let mut layers = 0;
        loop {
            match self.view(t) {
                View::Reference(_, _, inner) => {
                    layers += 1;
                    t = inner;
                }
                View::Var(var) => return (layers, self.inf.var_kind(var) == VarKind::General),
                _ => return (layers, false),
            }
        }
    }

    /// A deref coercion's referent: the first dereference of `x`'s
    /// references whose referent has `y`'s shape, with the count of the
    /// source's dereferences (two or more). rustc's
    /// `coerce_borrowed_pointer` autoderefs the source (`&&&str` as
    /// `&&str` borrows `**source`) and only unifies, so it never unsizes
    /// (`&&[u8; 2]` as `&[u8]` is a mismatch); a mutable target
    /// dereferences only mutable references.
    pub(super) fn deref_coercion(&mut self, x: T, y: T, mutable: bool) -> Option<(T, u8)> {
        let y = self.resolve(y).map(T::canon)?;
        let mut current = x.as_canon()?;
        for derefs in 2..=u8::MAX {
            match self.cx.out.types.kind(current) {
                TyKind::Reference {
                    mutable: m,
                    referent,
                    ..
                } if m || !mutable => current = referent,
                _ => return None,
            }
            let referent = T::canon(current);
            if self.same_shape(referent, y) {
                return Some((referent, derefs));
            }
        }
        None
    }

    /// Withdraws the reborrows among `facts` (a join branch's coercion
    /// into the join); its region records stay.
    pub(super) fn retract_reborrows(&mut self, facts: std::ops::Range<usize>) {
        for (_, fact) in &mut self.facts[facts] {
            if matches!(
                fact,
                PFact::Reborrow { .. }
                    | PFact::CoerceStep { .. }
                    | PFact::Adjust {
                        kind: AdjustKind::Reborrow,
                        ..
                    }
            ) {
                *fact = PFact::Retracted;
            }
        }
    }

    /// A reborrow coercion at `node`. It needs the place: a block's tail
    /// or a group's operand takes it, and the block has the target type.
    pub(super) fn reborrow_at(
        &mut self,
        node: NodeId,
        from: T,
        to: T,
        mutable: bool,
        referents: (T, T, u8),
    ) -> TResult<()> {
        match self.ast.node(node).kind {
            Kind::Block {
                tail: Some(inner), ..
            }
            | Kind::Group(inner) => {
                self.coerce(inner, from, to)?;
                self.record(node, to);
                Ok(())
            }
            _ => self.reborrow(node, from, to, mutable, referents),
        }
    }

    /// [`Self::reborrow_at`] once the body's inference decides the types
    /// it reborrows, at once when it has ([`Body::finish_unsizings`]).
    pub(super) fn open_reborrow(
        &mut self,
        node: NodeId,
        (from, to): (T, T),
        mutable: bool,
        referents: (T, T, u8),
    ) -> TResult<()> {
        let (x, y, _) = referents;
        let known = (self.is_lazy(from) || from.as_canon().is_some())
            && x.as_canon().is_some()
            && self.resolve(y).is_some();
        // (A block's tail or a group's operand takes it, as there.)
        let place = matches!(
            self.ast.node(node).kind,
            Kind::Block { tail: Some(_), .. } | Kind::Group(_)
        );
        if known || place {
            return self.reborrow_at(node, from, to, mutable, referents);
        }
        self.deferred_reborrows.push(OpenReborrow {
            node,
            from,
            to,
            mutable,
            referents,
        });
        Ok(())
    }

    /// Whether `t` is a numeric literal's type still open.
    fn numeric(&mut self, t: T) -> bool {
        matches!(self.view(t), View::Var(v) if self.inf.var_kind(v) != VarKind::General)
    }

    /// The semantic view's [`Body::reborrow`] of a number's borrow while
    /// its type is open (`c(&x, &y)` for `let x = 7;` and `fn c<T>(a: &T,
    /// b: &T)`): the referents unify, and the reborrow's types are interned
    /// once writeback knows them.
    fn numeric_reborrow(
        &mut self,
        node: NodeId,
        from: T,
        to: T,
        mutable: bool,
        (x, referent, derefs): (T, T, u8),
    ) -> TResult<()> {
        self.unify(node, x, referent)?;
        // Referents around the number may name other regions.
        let under = match (self.numeric(x), self.view(to)) {
            (false, View::Reference(_, region, _)) => Some((region, x)),
            _ => None,
        };
        let region = self.fresh_region(node, "inference");
        let at = self.regions.len();
        self.deferred_borrows.push(DeferredBorrow {
            lazy: Some((at, from)),
            late: None,
            record: at + 1,
            fact: self.facts.len() + 1,
            under,
            borrow: Some((mutable, region, referent)),
            target: Some((at, to)),
            open: None,
            pointer: None,
        });
        for kind in ["reborrow", "same-shape"] {
            self.regions.push(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual: NONE,
                expected: NONE,
                kind,
            });
        }
        self.adjust(node, AdjustKind::Reborrow, to);
        self.fact(
            node,
            PFact::Reborrow {
                borrow: NONE,
                unsize: false,
                derefs,
            },
        );
        Ok(())
    }

    /// A reference coercion that relates two regions: a reborrow through
    /// a fresh region, whose obligations the region check checks.
    fn reborrow(
        &mut self,
        node: NodeId,
        from: T,
        to: T,
        mutable: bool,
        (actual_referent, referent, derefs): (T, T, u8),
    ) -> TResult<()> {
        // A target an earlier coercion resolved (`Pair<_>`'s second
        // element) reborrows as its type (rustc's `coerce_borrowed_pointer`
        // once the variable is known).
        let lazy = self.is_lazy(from) || self.uninterned_let(from);
        // The semantic view interns the target a lazy borrow's inference
        // built as the body ends too, with its call's signature
        // (`dispatch-borrowed-generic-self`: `&'1 ?T` of `g(&W(&x))` after
        // the callee's item).
        // So does a picked call's argument whose formal it completed.
        let open = (lazy || self.sem.arguments.picked)
            && to.as_canon().is_none()
            && !self.is_lazy(to)
            && !self.has_vars(to);
        let (Some(actual), Some(expected), Some(x), Some(referent)) = (
            from.as_canon().or(lazy.then_some(NONE)),
            if open { Some(NONE) } else { self.resolve(to) },
            actual_referent.as_canon(),
            self.resolve(referent),
        ) else {
            let number = self.is_lazy(from) && self.numeric(actual_referent);
            if self.cx.semantics
                && (number || self.open_numbers(actual_referent) && self.open_numbers(referent))
            {
                let referents = (actual_referent, referent, derefs);
                return self.numeric_reborrow(node, from, to, mutable, referents);
            }
            return self.unify(node, from, to);
        };
        // Referents equal up to regions compare the actual referent under
        // the expected region; the borrow holds the expected referent.
        let unsize = self.unsizes(actual_referent, T::canon(referent));
        let target_region = match (open, self.view(to)) {
            (true, View::Reference(_, region, _)) => Some(region),
            (true, _) => None,
            (false, _) => match self.cx.out.types.kind(expected) {
                TyKind::Reference { region, .. } => Some(region),
                _ => None,
            },
        };
        // The semantic view relates those behind `&mut` as they are.
        let relates = x != referent && !unsize && !(mutable && self.cx.semantics);
        let mut under = target_region.filter(|_| relates);
        // Under the universal aliases the semantic view interns the
        // actual referent under the expected region at the reborrow
        // (`alias_o1`).
        if let (true, false, Some(region)) = (self.cx.semantics, self.aliases.is_empty(), under) {
            self.cx.out.types.intern(TyKind::Reference {
                mutable,
                region,
                referent: x,
            });
            under = None;
        }
        self.reborrow_site_proofs()?;
        // Trait results the referent completed are proved again first
        // (`shared-method-input`: `'5`, `'6` before the borrow's `'7`).
        if self.cx.semantics {
            self.reprove_results();
            // The borrow copies its referent's projections under a new
            // region: their normal form needs the universal aliases,
            // created before the borrow's region (`nested-late-callable`).
            if self.cx.out.types.has_projections(referent) {
                self.ensure_aliases(node);
            }
        }
        let region = self.fresh_region(node, "inference");
        // A mutable reference's reborrow at its own type relates nothing
        // ([`Body::coerce`]): no `reborrow` row.
        let silent = actual == expected && actual != NONE;
        // A reborrow's types are interned as the body ends, after its node
        // types (`qualification-reference-self`): in the semantic view, and
        // in the others where its referents meet only up to regions
        // (`constructors/qualified/borrowed`: `f(&&A) && f(&&B)`) or its
        // source is listed late ([`Body::borrow`]).
        let late = self.cx.patterns_view && self.cx.out.types.is_hidden(actual);
        // One of an open call between known types is at once.
        let formal = to.as_canon().is_some() || !open && self.in_open_call(true);
        let known = self.cx.semantics && under.is_none() && formal && !lazy && {
            let region = |ty| match self.cx.out.types.kind(ty) {
                TyKind::Reference { region, .. } => Some(region),
                _ => None,
            };
            self.settled_reborrow(node) || self.reborrow_now(node, region(actual), region(expected))
        };
        let deferred = self.cx.semantics && !known || under.is_some() || late;
        if deferred {
            self.deferred_borrows.push(DeferredBorrow {
                lazy: lazy.then_some((self.regions.len(), from)),
                late: None,
                record: self.regions.len() + usize::from(!silent),
                // After the adjustment's fact.
                fact: self.facts.len() + 1,
                under: under.map(|r| (r, T::canon(x))),
                borrow: Some((mutable, region, T::canon(referent))),
                target: open.then_some((self.regions.len(), to)),
                open: None,
                pointer: None,
            });
        }
        let borrow = match deferred {
            true => NONE,
            false => self.cx.out.types.intern(TyKind::Reference {
                mutable,
                region,
                referent,
            }),
        };
        let body = (self.file, self.root.index());
        let source = (self.file, node.index());
        for (actual, kind) in [(actual, "reborrow"), (borrow, "same-shape")] {
            if kind == "reborrow" && silent {
                continue;
            }
            self.regions.push(RegionRecord::Coercion {
                body,
                source,
                actual,
                expected,
                kind,
            });
        }
        if self.cx.semantics && x != referent {
            self.reborrow_rows(actual, expected, referent);
            self.note_copies(referent);
        }
        self.adjust(node, AdjustKind::Reborrow, to);
        self.fact(
            node,
            PFact::Reborrow {
                borrow,
                unsize,
                derefs,
            },
        );
        Ok(())
    }
}
