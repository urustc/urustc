//! Coercions to trait objects over pending arguments.
//!
//! A generic signature's `&dyn A<T>` (or a body annotation's `&dyn
//! A<_>`) instantiates to a local object ([`super::infer::Shape::Dynamic`])
//! whose arguments inference decides. A source referent that is no object
//! unsizes to it as to a known object, its goals over the pending
//! arguments (rustc's `u8: Unsize<dyn A<?T>>` registers `u8: A<?T>`, which
//! selects `u8`'s implementation); the reborrow or raw conversion completes
//! once they are known ([`Body::finish_unsizings`]). An object source
//! upcasts by its closure's one application of the target's principal.

use super::body::Body;
use super::infer::{T, VarKind, View};
use super::objcoerce::goal;
use super::solve::{Goal, Outcome};
use super::ty::{List, Region, TyId, TyKind};
use super::{TResult, TypeError};
use crate::names::NONE;
use crate::syntax::NodeId;

/// A coercion [`Body::pending_object`] completes as the body ends: its
/// node, source and target types, the source pointer's mutability,
/// referent and whether it is a reference, the target's mutability and
/// referent, and whether the target is a raw pointer.
pub(super) type PendingObject = (NodeId, T, T, (bool, T, bool), (bool, T), bool);

impl Body<'_, '_> {
    /// A reference or raw pointer coerced at `node` to one to an object
    /// over pending arguments (or a struct whose tail is one): the
    /// source's referent unsizes to it, its goals pending, or upcasts
    /// ([`Body::pending_upcast`]). `false` when the target is no such
    /// object or the source's referent is unknown.
    pub(super) fn pending_object(
        &mut self,
        node: NodeId,
        from: T,
        to: T,
        (source, target): (View, View),
    ) -> TResult<bool> {
        let (m1, x, reference, m2, y, raw) = match (source, target) {
            (View::Reference(m1, _, x), View::Reference(m2, _, y)) => (m1, x, true, m2, y, false),
            (View::Reference(m1, _, x), View::Pointer(m2, y)) => (m1, x, true, m2, y, true),
            (View::Pointer(m1, x), View::Pointer(m2, y)) => (m1, x, false, m2, y, true),
            _ => return Ok(false),
        };
        if !m1 && m2 {
            return Ok(false);
        }
        if self.callable_output(node, x, y)? {
            if self.resolve(y).is_none() {
                self.callable_objects.push((node, from, to));
                return Ok(true);
            }
            return Ok(self
                .object_coercion(node, from, to, (source, target))?
                .is_some());
        }
        let Some((pairs, xt, yt)) = self.pending_tail(x, y) else {
            return Ok(false);
        };
        if let Some(xc) = self.known_object(xt) {
            return self.pending_upcast(node, (from, to), (xc, yt), (source, target));
        }
        self.pending_goals(node, xt, yt);
        for (a, b) in pairs {
            self.unify(node, a, b)?;
        }
        self.pending_objects
            .push((node, from, to, (m1, x, reference), (m2, y), raw));
        Ok(true)
    }

    /// A smart pointer's pointee `x` unsizing to one whose object `y` is
    /// over pending arguments (`run(Box::pin(f))` for `fn run<T>(_:
    /// Pin<Box<dyn Future<Output = T>>>)`): its goals, pending, infer
    /// them. Whether it is such a pair.
    pub(super) fn pending_pointee(&mut self, node: NodeId, x: T, y: T) -> TResult<bool> {
        let Some((pairs, xt, yt)) = self.pending_tail(x, y) else {
            return Ok(false);
        };
        // (A known opaque type's item bounds decide the arguments.)
        let xt = self.resolve(xt).map_or(xt, T::canon);
        self.pending_goals(node, xt, yt);
        for (a, b) in pairs {
            self.unify(node, a, b)?;
        }
        self.pending_pointees.push((node, xt, yt));
        Ok(true)
    }

    /// Whether built-in callable `x` (a function item, safe function
    /// pointer or closure) decides the pending output of callable object
    /// `y` whose binder its inputs name, which [`Body::pending_tail`]
    /// leaves: the output takes the callable's result, after which `y`
    /// is known and the coercion an ordinary one (rustc's `Unsize`
    /// obligation projects the source's `FnOnce::Output`: std's
    /// `with_native_path(path, &imp::unlink)` as `&dyn Fn(&CStr) ->
    /// io::Result<T>`).
    pub(super) fn callable_output(&mut self, node: NodeId, x: T, y: T) -> TResult<bool> {
        if y.as_canon().is_some() {
            return Ok(false);
        }
        let types = &self.cx.out.types;
        let Some((shape, children)) = self.inf.object_targs(y, types) else {
            return Ok(false);
        };
        let s = types.dyn_shape(shape);
        let callable = self
            .cx
            .out
            .traits
            .lang_of(s.principal)
            .and_then(|l| l.callable_kind())
            .is_some();
        if !callable || s.binders == 0 || s.assoc.len() != 1 || children.len() != 2 {
            return Ok(false);
        }
        let output = s.assoc[0];
        let x = self.inf.shallow(x);
        if let Some((sig, _)) = self.builtin_callable_sig(x) {
            let View::Function { result, .. } = self.view(sig) else {
                return Ok(false);
            };
            self.unify(node, children[1], result)?;
            return Ok(true);
        }
        let Some(result) = self.assumed_callable_output(x, output, children[0]) else {
            return Ok(false);
        };
        self.unify(node, children[1], result)?;
        Ok(true)
    }

    /// The unambiguous `FnOnce::Output` (`output`) of `x` for input tuple
    /// `args` from the current body's assumed equalities (for example,
    /// `where C: FnMut(&str, &Entry<'_>) -> T` coerced to
    /// `&mut dyn FnMut(&str, &Entry<'_>) -> ?T`).
    fn assumed_callable_output(&mut self, x: T, output: u32, args: T) -> Option<T> {
        let env = self.env();
        let mut found: Option<TyId> = None;
        for a in env.iter() {
            if a.def != output {
                continue;
            }
            let items = self.cx.out.types.list(a.targs);
            if items.len() != 3 {
                continue;
            }
            let (subject, inputs, result) = (items[0], items[1], items[2]);
            self.inf.probe();
            let ok = self
                .inf
                .unify(T::canon(subject), x, &self.cx.out.types)
                .is_ok()
                && self
                    .inf
                    .unify(T::canon(inputs), args, &self.cx.out.types)
                    .is_ok();
            self.inf.rollback();
            if !ok {
                continue;
            }
            match found {
                None => found = Some(result),
                Some(prev) if prev == result => {}
                Some(_) => return None,
            }
        }
        found.map(T::canon)
    }

    /// The tail object over pending arguments that referent `x` coerces
    /// to in `y` ([`Body::tail_object`]), with the struct's other argument
    /// pairs and `x`'s tail: `x`'s tail is known (or a numeric literal's)
    /// and nothing names the object's binder (`&dyn for<'a> Apply<T>`
    /// reads as `&dyn Apply<T>`, `pending-object-inputs/
    /// unused-public-binder`).
    pub(super) fn pending_tail(&mut self, x: T, y: T) -> Option<super::shape::Tails> {
        let (pairs, x, y) = self.tail_object(x, y)?;
        if y.as_canon().is_some() {
            return None;
        }
        let types = &self.cx.out.types;
        let (shape, children) = self.inf.object_targs(y, types)?;
        if types.dyn_shape(shape).binders > 0 {
            let TyKind::Dynamic { args, .. } = self.inf.rigid_kind(y, types) else {
                return None;
            };
            // Conservatively, any region bound at the object's depth
            // (a nested binder's too) names it.
            let mut regions: Vec<Region> = types
                .list(args)
                .iter()
                .map(|&raw| Region::from_raw(raw))
                .collect();
            for child in children {
                self.inf.regions_in(child, types, &mut regions);
            }
            if regions
                .iter()
                .any(|r| r.as_bound().is_some_and(|(d, _)| d == 0))
            {
                return None;
            }
        }
        // (A local object source unifies.)
        let pending = match (self.view(x), x.as_canon()) {
            (View::Var(var), _) => self.inf.var_kind(var) != VarKind::General,
            (_, None) => self.inf.object_targs(x, &self.cx.out.types).is_none(),
            (_, Some(c)) => {
                self.cx.out.types.is_sized(c)
                    || matches!(self.cx.out.types.kind(c), TyKind::Dynamic { .. })
            }
        };
        pending.then_some((pairs, x, y))
    }

    /// The canonical type `t` is: canonical, or a local object
    /// ([`super::infer::Shape::Dynamic`]) whose arguments are known.
    pub(super) fn known_canon(&mut self, t: T) -> Option<TyId> {
        let t = self.inf.shallow(t);
        if t.as_canon().is_none() && self.inf.object_targs(t, &self.cx.out.types).is_some() {
            return self.resolve(t);
        }
        t.as_canon()
    }

    /// The object type `t` is, when it is a known one.
    pub(super) fn known_object(&mut self, t: T) -> Option<TyId> {
        self.known_canon(t)
            .filter(|&c| matches!(self.cx.out.types.kind(c), TyKind::Dynamic { .. }))
    }

    /// The one application of `trait_def` in the closure of local object
    /// `t`, when nothing is quantified and some argument is still unknown:
    /// its arguments after `Self`. An application that names a lifetime
    /// waits for the arguments.
    fn pending_application(&mut self, t: T, trait_def: u32) -> Option<Vec<T>> {
        let t = self.inf.shallow(t);
        if t.as_canon().is_some() {
            return None;
        }
        let types = &self.cx.out.types;
        let (shape, mut children) = self.inf.object_targs(t, types)?;
        let s = types.dyn_shape(shape);
        if s.binders > 0 || s.principal == NONE {
            return None;
        }
        children.truncate(children.len() - s.assoc.len());
        if s.principal == trait_def {
            return Some(children);
        }
        let closure = self.cx.object_closure(s.principal);
        let mut found = closure.apps.iter().filter(|a| a.def == trait_def);
        let (Some(app), None) = (found.next(), found.next()) else {
            return None;
        };
        let items = self.cx.out.types.list(app.targs)[1..].to_vec();
        let plain =
            app.args == List::EMPTY && !(items.iter()).any(|&i| self.cx.out.types.has_regions(i));
        children.insert(0, t);
        plain.then(|| {
            let types = &mut self.cx.out.types;
            (items.iter())
                .map(|&item| self.inf.instantiate(types, item, &children))
                .collect()
        })
    }

    /// Whether object `targs[0]`, over pending arguments, meets goal
    /// `trait_def` over `targs` by its closure, the goal's arguments
    /// unified with the application's when `commit`.
    pub(super) fn pending_object_meets(
        &mut self,
        trait_def: u32,
        targs: &[T],
        commit: bool,
    ) -> bool {
        let Some(own) = self.pending_application(targs[0], trait_def) else {
            return false;
        };
        let pairs: Vec<(T, T)> = targs[1..].iter().copied().zip(own).collect();
        self.inf.probe();
        let met = self.unify_pairs(&pairs);
        self.inf.rollback();
        met && (!commit || self.unify_pairs(&pairs))
    }

    pub(super) fn unify_pairs(&mut self, pairs: &[(T, T)]) -> bool {
        (pairs.iter()).all(|&(a, b)| self.inf.unify(a, b, &self.cx.out.types).is_ok())
    }

    /// The value an object over pending arguments gives associated type
    /// `def` of `owner` over `targs`: the one it writes (`Box<dyn
    /// Iterator<Item = &?int>>` as an iterator), or a supertrait bound
    /// does.
    pub(super) fn pending_object_value(
        &mut self,
        (def, owner): (u32, u32),
        targs: &[T],
    ) -> Option<T> {
        if !self.pending_object_meets(owner, targs, false) {
            return None;
        }
        let t = self.inf.shallow(targs[0]);
        let (shape, mut children) = self.inf.object_targs(t, &self.cx.out.types)?;
        let s = self.cx.out.types.dyn_shape(shape);
        let (principal, first) = (s.principal, children.len() - s.assoc.len());
        if let Some(at) = s.assoc.iter().position(|&a| a == def) {
            return Some(children[first + at]);
        }
        let closure = self.cx.object_closure(principal);
        let &(_, _, value) = closure.fixed.iter().find(|f| f.0 == def)?;
        children.truncate(first);
        children.insert(0, t);
        let types = &mut self.cx.out.types;
        (!types.has_regions(value)).then(|| self.inf.instantiate(types, value, &children))
    }

    /// An object `xc` coerced to local object `y` of a principal its
    /// closure applies once: the application's arguments and the
    /// equalities `xc` writes decide `y`'s, and the coercion is then an
    /// ordinary one ([`Body::object_coercion`]). `false` (the types
    /// unify) for any other.
    fn pending_upcast(
        &mut self,
        node: NodeId,
        (from, to): (T, T),
        (xc, y): (TyId, T),
        views: (View, View),
    ) -> TResult<bool> {
        Ok(self.upcast_arguments(node, xc, y)?
            && self.object_coercion(node, from, to, views)?.is_some())
    }

    /// Decides local object `y`'s arguments by the one application of its
    /// principal in object `xc`'s closure and the equalities `xc` writes:
    /// whether it is then known.
    pub(super) fn upcast_arguments(&mut self, node: NodeId, xc: TyId, y: T) -> TResult<bool> {
        let types = &self.cx.out.types;
        let Some((shape, children)) = self.inf.object_targs(y, types) else {
            return Ok(false);
        };
        let s = types.dyn_shape(shape);
        let (principal, assoc) = (s.principal, s.assoc.to_vec());
        if principal == NONE || shape == object_shape(types, xc) {
            return Ok(false);
        }
        let refs = self.object_bounds(xc, false);
        let mut found = refs.iter().filter(|r| r.def == principal);
        let app = match (found.next(), found.next()) {
            (Some(app), None) => app,
            (None, _) => return Err(self.no_upcast(node, xc, principal)),
            _ => return Ok(false),
        };
        let types = &self.cx.out.types;
        let n = children.len() - assoc.len();
        let mut pairs: Vec<(T, T)> = types.list(app.targs)[1..]
            .iter()
            .zip(&children[..n])
            .map(|(&a, &b)| (T::canon(a), b))
            .collect();
        for (k, &decl) in assoc.iter().enumerate() {
            if let Some(r) = refs.iter().find(|r| r.def == decl) {
                let value = *types.list(r.targs).last().expect("an equality's value");
                pairs.push((T::canon(value), children[n + k]));
            }
        }
        for (a, b) in pairs {
            self.unify(node, a, b)?;
        }
        Ok(self.resolve(y).is_some())
    }

    /// Pushes the goals that `x` implements local object `y`'s traits and
    /// meets its equalities, at `node` (as [`Body::object_goals`]).
    fn pending_goals(&mut self, node: NodeId, x: T, y: T) {
        let types = &self.cx.out.types;
        let Some((shape, children)) = self.inf.object_targs(y, types) else {
            return;
        };
        let s = types.dyn_shape(shape);
        let (principal, assoc, autos) = (s.principal, s.assoc.to_vec(), s.autos.to_vec());
        let TyKind::Dynamic { args, .. } = self.inf.rigid_kind(y, types) else {
            return;
        };
        // No binder of its own, or one nothing names ([`Body::pending_tail`]):
        // the written lifetimes sit one binder up.
        let raws: Vec<u32> = types
            .list(args)
            .iter()
            .map(|&raw| match Region::from_raw(raw).as_bound() {
                Some((d, i)) if d > 0 => Region::bound(d - 1, i).raw(),
                _ => raw,
            })
            .collect();
        let regions: Vec<Region> = raws.iter().map(|&raw| Region::from_raw(raw)).collect();
        let list = self.cx.out.types.intern_list(&raws);
        let semantics = self.cx.semantics;
        if principal != NONE {
            let n = children.len() - assoc.len();
            let mut targs = vec![x];
            targs.extend_from_slice(&children[..n]);
            self.push_goal(goal(
                principal,
                targs.clone(),
                node,
                semantics.then_some(list),
            ));
            // The equalities' owners in the closure over the trait's own
            // parameters, instantiated at the object's arguments.
            let identity = self.cx.identity_targs(principal);
            let template = self.cx.out.types.list(identity).to_vec();
            let apps = self.cx.closure_apps(principal, &regions, &template);
            for (k, &decl) in assoc.iter().enumerate() {
                let value = children[n + k];
                let owner =
                    self.cx.out.traits.decls[self.cx.out.traits.assoc_of[&decl] as usize].def;
                let Some(app) = apps.iter().find(|a| a.def == owner).copied() else {
                    continue;
                };
                let mut inputs: Vec<T> = vec![x];
                for i in 1..self.cx.out.types.list(app.targs).len() {
                    let t = self.cx.out.types.list(app.targs)[i];
                    inputs.push(self.inf.instantiate(&mut self.cx.out.types, t, &targs));
                }
                inputs.push(value);
                self.push_equality(
                    decl,
                    app.args,
                    &inputs,
                    node,
                    (false, value.as_canon().unwrap_or(NONE)),
                );
            }
        }
        for auto in autos {
            if self.cx.out.traits.is_auto(auto) {
                self.push_goal(goal(auto, vec![x], node, None));
            }
        }
    }

    /// The failure of a coercion to an object whose source was open, before
    /// that of a use's `goal` the same argument decided: the reference
    /// selects a coercion's implementation where it is written, so its
    /// conditions come first (`open-storage/bad-bound`: `let c =
    /// Cell::empty(); let d: &dyn Count = &c; c.check(false)`).
    #[cold]
    pub(super) fn failed_unsizing(&mut self, goal: &Goal) -> Option<TypeError> {
        if self.pending_objects.is_empty() || !goal.top() || self.inf.probing() {
            return None;
        }
        let nodes: Vec<NodeId> = self.pending_objects.iter().map(|p| p.0).collect();
        if nodes.contains(&goal.node) {
            return None;
        }
        let goals: Vec<Goal> = (self.goals.iter())
            .filter(|g| nodes.contains(&g.node))
            .cloned()
            .collect();
        for g in goals {
            self.inf.probe();
            let outcome = self.select_goal(g.def, &g.targs, 0, None);
            self.inf.rollback();
            if matches!(outcome, Ok(Outcome::Failed)) {
                return Some(self.goal_failure(&g));
            }
        }
        None
    }

    /// Whether a coercion to an object still has an open source or object:
    /// the body needs annotations, whatever its goals lack
    /// (`object-arguments/ambiguous`, `open-storage/ambiguous`).
    pub(super) fn open_unsizing(&mut self) -> bool {
        let sides: Vec<(T, T)> = (self.pending_objects.iter())
            .map(|p| (p.3.1, p.4.1))
            .collect();
        (sides.into_iter()).any(|(x, y)| self.has_vars(x) || self.has_vars(y))
    }

    /// Completes the deferred reborrows (a number's type inferred,
    /// [`Body::open_reborrow`]) and then the coercions to objects whose
    /// arguments the body's goals decided, as [`Body::object_coercion`]
    /// does; one still unknown needs annotations (`root_error`).
    pub(super) fn finish_unsizings(&mut self, root_error: &TypeError) -> TResult<()> {
        for open in std::mem::take(&mut self.deferred_reborrows) {
            let (x, y, derefs) = open.referents;
            let (Some(from), Some(x), Some(y)) =
                (self.resolve(open.from), self.resolve(x), self.resolve(y))
            else {
                return Err(root_error.clone());
            };
            let referents = (T::canon(x), T::canon(y), derefs);
            let from = T::canon(from);
            self.reborrow_at(open.node, from, open.to, open.mutable, referents)?;
        }
        for (node, from, to, (m1, x, reference), (m2, y), raw) in
            std::mem::take(&mut self.pending_objects)
        {
            let (Some(_), Some(xc), Some(yc)) =
                (self.resolve(to), self.resolve(x), self.resolve(y))
            else {
                return Err(root_error.clone());
            };
            if let Some((_, xt, object)) = self.object_tail(T::canon(xc), T::canon(yc)) {
                self.object_region_use(node, xt, object);
            }
            let (x, y) = (T::canon(xc), T::canon(yc));
            // A lazy borrow coerces as itself, another source as resolved
            // (as [`Body::finish`]'s deferred unsizings).
            let from = match self.is_lazy(from) {
                true => from,
                false => self.resolve(from).map_or(from, T::canon),
            };
            match raw {
                true => self.raw_coercion(node, from, to, (m1, x, reference), (m2, y))?,
                false => self.reborrow_at(node, from, to, m2, (x, y, 1))?,
            }
        }
        for (node, x, y) in std::mem::take(&mut self.pending_pointees) {
            let Some(object) = self.resolve(y) else {
                return Err(root_error.clone());
            };
            self.object_region_use(node, x, object);
        }
        for (node, from, to) in std::mem::take(&mut self.callable_objects) {
            let (Some(fc), Some(tc)) = (self.resolve(from), self.resolve(to)) else {
                return Err(root_error.clone());
            };
            let (from, to) = (T::canon(fc), T::canon(tc));
            let views = (self.view(from), self.view(to));
            if self.object_coercion(node, from, to, views)?.is_none()
                && !self.struct_unsizing(node, from, to, views)?
            {
                return Err(self.error(node, super::INCOMPATIBLE));
            }
        }
        Ok(())
    }
}

/// The shape of object type `ty`.
fn object_shape(types: &super::ty::Types, ty: TyId) -> super::ty::List {
    match types.kind(ty) {
        TyKind::Dynamic { shape, .. } => shape,
        _ => super::ty::List::EMPTY,
    }
}
