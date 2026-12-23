//! Callable bounds at uses: a use of a function whose own bounds, or
//! whose inherent impl's, are `F: Fn(A..) -> R` (`FnMut`, `FnOnce`)
//! meets each under the use's arguments, at the path (an inherent
//! member's parameters continue its impl's).
//!
//! The subject's callable signature is a function item's (its late
//! regions its binder), a pointer's, a reference's referent's (`&F` is
//! `Fn` when `F` is, `&mut F` `FnMut` when `F` is), or for a parameter of
//! the body the body's own bound on it of a kind at least as strong
//! (rustc's where-clause candidate). It then equals the bound's signature
//! ([`crate::regions::Rx::callable_eq`]): its own regions fresh, the
//! bound's placeholders, inputs and output equal (rustc E0308 "one type
//! is more general than the other": `fn(&u8) -> &'static u8` for `F:
//! Fn(&u8) -> &u8`; "not general enough": `fn(&'static u8) -> bool` for
//! `impl<F: for<'a> FnMut(&'a u8) -> bool> Split<F>`).

use super::{NEVER, Place, Val, Walk};
use crate::regions::graph::{self, Rg};
use crate::regions::rty::{self, RTy};
use crate::syntax::{Kind, ListId, NodeId};
use crate::types::quantified::QDEPTH;
use crate::types::traits::{Lang, TraitRef};
use crate::types::ty::{self, Region, TyKind};
use crate::types::{Fact, FnRecord};

impl Walk<'_, '_> {
    /// An overloaded compound assignment (closure typing's `sum += value`
    /// on an inference variable, a call of the operator method): its left
    /// place is borrowed mutably for the call (the borrow's region is the
    /// node's), then the right operand is evaluated. The method's use is
    /// identified by the operands' own region types, as the reference
    /// keys its instance: `t &= r` twice is one instance, each `t &= &w`
    /// its own.
    pub(super) fn assign_call(&mut self, node: NodeId, left: NodeId, right: NodeId) -> Val {
        let v = self.eval(left, None);
        let place = self.borrowed(v.place, true, v.ty);
        let r = self.borrow_region(node, place);
        if let Some(n) = self.note(node) {
            n.borrow = r;
        }
        let rhs = self.operand(right);
        let method = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Method { callee, .. } => match self.rx.typed.types.kind(callee) {
                TyKind::FnItem { def, .. } => Some(def),
                _ => None,
            },
            _ => None,
        });
        if let Some(def) = method {
            let targs = self.rx.rt.t.intern_list(&[v.ty, rhs.ty]);
            let c = self.rx.rt.t.intern(TyKind::FnItem {
                def,
                sig: NEVER,
                args: ty::List::EMPTY,
                targs,
            });
            if let Some(rec) = self.rx.rec.as_mut() {
                rec.insert_callee(node.index(), c);
            }
        }
        Val {
            ty: ty::UNIT,
            place: Place::Local,
        }
    }

    /// A use of `def` under region arguments `full` and type arguments
    /// `targs` meets its callable bounds and its inherent impl's.
    pub(super) fn callable_uses(&mut self, node: NodeId, def: u32, full: &[Rg], targs: ty::List) {
        let typed = self.rx.typed;
        if targs == ty::List::EMPTY {
            return;
        }
        let own = typed.fn_callables.get(&def);
        let imp = typed
            .callable_members
            .get(&def)
            .and_then(|s| typed.impl_callables.get(s));
        if own.is_none() && imp.is_none() {
            return;
        }
        let normal = self.use_callable_sigs(node, full, targs);
        let bounds = own.into_iter().flatten().chain(imp.into_iter().flatten());
        for (c, at) in bounds.zip(0..) {
            let subject = self.rx.rt.import(&typed.types, c.subject, &mut |r, _| r);
            let subject = self.rx.rt.substitute_all(subject, full, targs);
            if !self.rx.decls.families.is_empty() && typed.types.has_projections(c.sig) {
                let sig = self.rx.rt.import(&typed.types, c.sig, &mut |r, _| r);
                let sig = self.rx.rt.substitute_all(sig, full, targs);
                self.family_inputs(sig);
            }
            let sig = match normal.iter().find(|n| n.0 == at) {
                Some(&(_, sig)) => sig,
                None => {
                    let sig = self.rx.rt.import(&typed.types, c.sig, &mut |r, _| r);
                    self.rx.rt.substitute_all(sig, full, targs)
                }
            };
            match self.callable_actual(subject, c.kind) {
                Some(actual) => {
                    let actual = self.closure_aliased(subject, actual);
                    self.rx.callable_eq(actual, sig, node.index())
                }
                None => {
                    if let Some(id) = self.unwalked_closure(subject, c.kind) {
                        self.pending_bounds
                            .entry(id)
                            .or_default()
                            .push((sig, node.index()));
                    }
                }
            }
        }
    }

    /// The family applications callable signature `sig` states at a use
    /// (`T::Item<'x>` of `F: for<'x> FnMut(T::Item<'x>)`) meet their
    /// declarations' clauses for every lifetime of its binder where they
    /// take an impl's definition: `where Self: 'x` holds of the use's `T`
    /// whatever `'x` a call takes, another input that implies it (`&'x
    /// T`) or not. That definition no longer names the clause, so it is
    /// met here, a universal's failure blamed at the body as the bound's
    /// own ([`Walk::closure_aliased`]); a parameter's stays as written,
    /// its clause unasked.
    fn family_inputs(&mut self, sig: RTy) {
        let TyKind::Function { binders, .. } = self.rx.rt.kind(sig) else {
            return;
        };
        if binders == 0 {
            return;
        }
        let sig = self.alias_universals(sig);
        self.rx.universe += 1;
        let universe = self.rx.universe;
        let own: Vec<Option<Rg>> = (0..binders)
            .map(|_| Some(self.rx.g.hidden(universe, true)))
            .collect();
        let mut stack = vec![self.rx.rt.open(sig, &own)];
        let mut needed = Vec::new();
        while let Some(ty) = stack.pop() {
            if let TyKind::Projection {
                def, args, targs, ..
            } = self.rx.rt.kind(ty)
                && self.selects_impl(targs)
            {
                let args = self.rx.rt.list(args).to_vec();
                self.rx.family_pairs(def, &args, targs, &mut needed);
            }
            self.rx.rt.t.parts(ty, &mut stack);
        }
        for (long, short) in needed {
            if own.contains(&Some(short)) {
                self.require(long, short, self.root);
            }
        }
    }

    /// Whether a projection over `targs` takes its definition from an
    /// impl: its `Self` is no parameter, nor what a bound alone tells of.
    fn selects_impl(&self, targs: ty::List) -> bool {
        let rt = &self.rx.rt;
        rt.list(targs).first().is_some_and(|&t| {
            !matches!(
                rt.kind(t),
                TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. }
            )
        })
    }

    /// The hidden types of `f`'s opaque results, in `result`, meet their
    /// opaque types' callable bounds at the body `root` (`impl Fn() ->
    /// &'static u8` of `let c = move || x; c`); a source core's meet them
    /// as any bound ([`crate::types::Typed::hidden_needs`]).
    pub fn hidden_callables(&mut self, f: &FnRecord, root: NodeId, result: RTy) {
        let universals: Vec<Rg> = (0..self.rx.g.universals).map(graph::universal).collect();
        for (id, hidden) in self.rx.opaque_results(f, result) {
            let decl = &self.rx.typed.opaques.decls[id as usize];
            if !(decl.refs.iter()).any(|r| self.rx.k.callable_kind(r.def).is_some()) {
                continue;
            }
            let Some((kind, sig)) = self.opaque_signature(id) else {
                continue;
            };
            let sig = self.rx.rt.substitute(sig, &universals);
            if let Some(actual) = self.callable_actual(hidden, kind) {
                let actual = self.closure_aliased(hidden, actual);
                let from = self.rx.g.edges.len() as u32;
                self.rx.callable_eq(actual, sig, root.index());
                if decl.source.0 == f.body.0 {
                    let made = self.rx.g.edges.len() as u32;
                    self.rx.g.stated.push((from, made, decl.source.1));
                }
            }
        }
    }

    /// The callable signature by which `subject` meets a bound of kind
    /// `kind` (`Fn` 0, `FnMut` 1, `FnOnce` 2), its own regions bound;
    /// `None` when no region-relevant candidate gives it.
    fn callable_actual(&mut self, subject: RTy, kind: u8) -> Option<RTy> {
        match self.rx.rt.kind(subject) {
            TyKind::FnItem {
                def, args, targs, ..
            } => {
                let args = self.rx.region_args(args);
                Some(self.rx.fn_view(def, &args, targs))
            }
            TyKind::Function { .. } => Some(subject),
            // A closure walked in this graph meets the bound by the
            // signature its body and calls share, so the bound's output
            // receives the body's result regions (`callable-results/
            // capture-local-escape`: `drive(||(&x,)).0` as `&'static T`).
            TyKind::Closure { id, .. } => {
                let &sig = self.closure_sigs.get(&id)?;
                Some(self.future_sig((id, subject), sig, (true, None)))
            }
            TyKind::Reference {
                mutable: false,
                referent,
                ..
            } => self.callable_actual(referent, 0),
            TyKind::Reference {
                mutable: true,
                referent,
                ..
            } if kind > 0 => self.callable_actual(referent, 1),
            TyKind::Param { .. } => self.env_callable(subject, kind),
            // An object's or an opaque application's, whose output names
            // lifetimes of its own (`&dyn Fn() -> &'a u8` as `F: FnMut()
            // -> B`).
            TyKind::Dynamic { .. } | TyKind::Opaque { .. } => {
                let (own, sig) = self.value_signature(subject)?;
                (own <= kind).then_some(sig)
            }
            _ => None,
        }
    }

    /// A coercion of pointer `actual` to pointer `target` unsizing a
    /// callable value (a closure, a function, a parameter with a callable
    /// bound, or a reference to one) to a callable object, directly or as
    /// struct tails: the value meets the object's strongest callable
    /// signature as a callable bound (rustc proves `C: Fn(A) -> R` of the
    /// unsizing: `&move|_|x` as `&dyn for<'b> Fn(&'b u8) -> &'static u8`
    /// needs `x: &'static u8`, `quantified-dispatch/capture-as-static`).
    pub(super) fn callable_unsize(&mut self, actual: RTy, target: RTy, source: u32) {
        let Some((a, b)) = self.rx.unsized_pair(actual, target) else {
            return;
        };
        let Some((kind, sig)) = self
            .object_signature(b, a)
            .or_else(|| self.source_object(b))
        else {
            return;
        };
        match self.callable_actual(a, kind) {
            Some(found) => {
                let found = self.closure_aliased(a, found);
                self.rx.callable_eq(found, sig, source);
            }
            None => {
                if let Some(id) = self.unwalked_closure(a, kind) {
                    self.pending_bounds
                        .entry(id)
                        .or_default()
                        .push((sig, source));
                }
            }
        }
    }

    /// The strongest callable kind and signature object `object` gives a
    /// value of type `this`: a callable principal's own, else the
    /// strongest callable application of its principal's closure (a
    /// user trait's callable supertrait) under the object's arguments.
    fn object_signature(&mut self, object: RTy, this: RTy) -> Option<(u8, RTy)> {
        let typed = self.rx.typed;
        let TyKind::Dynamic {
            shape, args, targs, ..
        } = self.rx.rt.kind(object)
        else {
            return None;
        };
        let s = self.rx.rt.t.dyn_shape(shape);
        let (principal, binders, assoc) = (s.principal, s.binders, s.assoc.len());
        if let Some(kind) = self.rx.k.callable_kind(principal) {
            return Some((kind, *self.rx.rt.list(targs).first()?));
        }
        if principal == crate::names::NONE || binders > 0 {
            return None;
        }
        let closure = typed.object_closures.get(&principal)?;
        let app = closure
            .apps
            .iter()
            .filter_map(|a| Some((self.rx.k.callable_kind(a.def)?, a)))
            .min_by_key(|&(k, _)| k)?;
        let (kind, app) = (app.0, *app.1);
        let sig = *typed.types.list(app.targs).get(1)?;
        let regions = self.rx.region_args(args);
        if regions.len() != self.rx.rt.list(args).len() {
            return None;
        }
        let items = self.rx.rt.list(targs).to_vec();
        let mut all = vec![this];
        all.extend_from_slice(&items[..items.len().saturating_sub(assoc)]);
        let all = self.rx.rt.t.intern_list(&all);
        let sig = self.rx.rt.import(&typed.types, sig, &mut |r, _| r);
        Some((kind, self.rx.rt.substitute_all(sig, &regions, all)))
    }

    /// A closure subject's signature `actual` over the universals'
    /// aliases (the reference proves the closure's bound under its
    /// aliased assumptions, blaming a universal's failure at the body:
    /// `|_: &'a u8| 7` as `dyn for<'b> Fn(&'b u8) -> u8`,
    /// `signature-slot-ownership/unowned-annotated-input`).
    fn closure_aliased(&mut self, subject: RTy, actual: RTy) -> RTy {
        let mut t = subject;
        while let TyKind::Reference { referent, .. } = self.rx.rt.kind(t) {
            t = referent;
        }
        match self.rx.rt.kind(t) {
            TyKind::Closure { .. } => self.alias_universals(actual),
            _ => actual,
        }
    }

    /// The closure by which `subject` meets a bound of kind `kind` when
    /// the walk has yet to visit its body (`drive(||(&n,))`).
    fn unwalked_closure(&self, subject: RTy, kind: u8) -> Option<u32> {
        match self.rx.rt.kind(subject) {
            TyKind::Closure { id, .. } => (!self.closure_sigs.contains_key(&id)).then_some(id),
            TyKind::Reference {
                mutable: false,
                referent,
                ..
            } => self.unwalked_closure(referent, 0),
            TyKind::Reference {
                mutable: true,
                referent,
                ..
            } if kind > 0 => self.unwalked_closure(referent, 1),
            _ => None,
        }
    }

    /// The callable bounds closure `id` met before the walk visited its
    /// body, related to its calls' signature `calls`.
    pub(super) fn pending_closure_bounds(&mut self, id: u32, calls: RTy) {
        for (sig, at) in self.pending_bounds.remove(&id).unwrap_or_default() {
            let calls = self.alias_universals(calls);
            self.rx.callable_eq(calls, sig, at);
        }
    }

    /// The signature of the body's own callable bound (its function's,
    /// then its impl's) on parameter `subject` of a kind at least as
    /// strong as `kind`, over the aliases of the body's universals (the
    /// reference proves a use under its aliased assumptions and blames a
    /// universal's failure at the body: `fn split<'x, F: Fn(&'x u8) ->
    /// bool>` calling `need(f)` for `G: for<'a> Fn(&'a u8) -> bool`).
    fn env_callable(&mut self, subject: RTy, kind: u8) -> Option<RTy> {
        let typed = self.rx.typed;
        let owner = self.owner?;
        let own = typed.fn_callables.get(&owner);
        let imp = typed
            .callable_members
            .get(&owner)
            .or_else(|| {
                typed
                    .traits
                    .impl_member
                    .get(&owner)
                    .map(|&i| &typed.traits.impls[i as usize].self_def)
            })
            .and_then(|s| typed.impl_callables.get(s));
        for c in own.into_iter().flatten().chain(imp.into_iter().flatten()) {
            if c.kind > kind || self.import_type(c.subject, &mut false) != subject {
                continue;
            }
            let universals = self.rx.g.universals;
            let mut aliases: Option<Vec<Rg>> = None;
            loop {
                let mut named = false;
                let sig =
                    self.rx
                        .rt
                        .import(&typed.types, c.sig, &mut |r, depth| match r.as_bound() {
                            Some((d, index)) if d == depth && index < universals => {
                                named = true;
                                aliases
                                    .as_ref()
                                    .map_or(r, |a| rty::region(a[index as usize]))
                            }
                            Some((d, _)) if d >= depth => Region::STATIC,
                            Some(_) => r,
                            None => Region::STATIC,
                        });
                if !named || aliases.is_some() {
                    return Some(sig);
                }
                aliases = Some(self.aliases());
            }
        }
        None
    }

    /// A call through a callable bound (closure typing's `Fn` family):
    /// the callee dereferenced, then borrowed as type checking recorded
    /// (a fresh loan region, not two-phase) or moved, then the arguments
    /// against the bound's signature, whose binder opens as a function
    /// pointer's does.
    pub(super) fn callable_call(
        &mut self,
        node: NodeId,
        callee: NodeId,
        args: ListId,
        (borrow, derefs): (u8, u8),
    ) -> Val {
        let signature = self
            .facts(node)
            .iter()
            .find_map(|&(_, f)| match f {
                Fact::Call { signature } => Some(signature),
                _ => None,
            })
            .expect("type checking recorded the call's signature");
        let stepped = self
            .facts(node)
            .iter()
            .any(|(_, f)| matches!(f, Fact::DerefStep { .. }));
        let mut lent = None;
        let subject = if borrow == 0 && derefs == 0 && !stepped {
            self.expr(callee, None)
        } else {
            let mut v = self.eval(callee, None);
            if v.ty == NEVER {
                self.reachable = false;
            }
            // An aggregate callee's overloaded `Deref` steps.
            if let Some((_, after)) = self.receiver_steps(node, v) {
                v = after;
            }
            for _ in 0..derefs {
                let TyKind::Reference {
                    mutable,
                    region,
                    referent,
                } = self.rx.rt.kind(v.ty)
                else {
                    break;
                };
                v = Val {
                    ty: referent,
                    place: self.deref_place(v.place, region, mutable),
                };
            }
            if borrow != 0 {
                let mut place = self.borrowed(v.place, borrow == 2, v.ty);
                // Interior-mutable constant storage is a fresh temporary,
                // as an autoref receiver's.
                if matches!(place, Place::Const | Place::ConstBase)
                    && derefs == 0
                    && self.interior_base(callee)
                {
                    place = Place::Local;
                }
                let r = self.borrow_region(node, place);
                if let Some(n) = self.note(node) {
                    n.borrow = r;
                    n.set_promoted(matches!(place, Place::Const | Place::ConstBase));
                }
                lent = Some(r);
            }
            v.ty
        };
        // A function behind references is called as it is, its lifetimes and
        // type arguments the call's (`let h = &g; h(x)`).
        if matches!(
            self.rx.rt.kind(subject),
            TyKind::FnItem { .. } | TyKind::Function { .. }
        ) {
            let mut path = callee;
            while let Kind::Group(inner) = self.ast.node(path).kind {
                path = inner;
            }
            self.sig_node = path.index();
            let args = self.arg_nodes(args);
            let (ty, _) = self.call_with(node, subject, &args, false, None, None);
            let place = Place::Local;
            return Val { ty, place };
        }
        // A closure's signature leaves its inferred regions to the call (an
        // annotated `&u8` input is not `'static`); a closure whose body
        // this graph walked shares that walk's signature. One an overloaded
        // step reached is the last step's referent (`r(x)` for `r: Rc<_>`
        // of a closure).
        let closure = match (stepped, self.rx.rt.kind(subject)) {
            (true, TyKind::Closure { id, .. }) => Some(id),
            _ => crate::regions::node_type(self.rx.typed, self.file, callee)
                .and_then(|t| self.rx.typed.types.closure_callee(t)),
        };
        let c = match closure {
            Some(id) => match self.closure_sigs.get(&id) {
                Some(&sig) => self.future_sig((id, subject), sig, (false, lent)),
                None => self.closure_sig_type(signature, false),
            },
            None => {
                let recorded = self.import_type(signature, &mut false);
                let own = match self.boxed_callee(subject) {
                    Some(inner) => self.callable_actual(inner, 2),
                    None => self.value_signature(subject).map(|(_, sig)| sig),
                };
                own.filter(|&own| {
                    let types = &mut self.rx.rt.t;
                    types.erase_regions(own) == types.erase_regions(recorded)
                })
                .unwrap_or(recorded)
            }
        };
        let c = self.lent_result(node, c, (subject, lent));
        let args = self.arg_nodes(args);
        let (ty, _) = self.call_with(node, c, &args, false, None, None);
        // A callable object's output names the function's lifetimes
        // themselves, not their aliases (the reference: the object
        // binding's output; `erased-callables/captured-output` returns
        // `f()` for `f: &dyn Fn() -> &'a u8` unreborrowed).
        let ty = match closure.is_none() && self.object_callee(callee, derefs) {
            true => self.unalias_universals(ty),
            false => ty,
        };
        Val {
            ty,
            place: Place::Local,
        }
    }

    /// The value a boxed callee holds, under any further boxes and
    /// references: alloc's `impl Fn<Args> for Box<F>` calls it under its
    /// own signature, whose regions the typer's record leaves out
    /// (`b(x)` for `b: Box<fn(&'a u8)>`).
    fn boxed_callee(&self, subject: RTy) -> Option<RTy> {
        let boxed = self.rx.k.owned_box_def();
        let (mut t, mut found) = (subject, None);
        loop {
            t = match self.rx.rt.kind(t) {
                TyKind::Reference { referent, .. } => referent,
                TyKind::Adt { def, targs, .. } if def == boxed => {
                    let inner = *self.rx.rt.list(targs).first()?;
                    found = Some(inner);
                    inner
                }
                _ => return found,
            };
            found = found.map(|_| t);
        }
    }

    /// The callable kind and signature of callable object or opaque
    /// application `value`, its regions the value's own: the typer records
    /// a call's signature only up to regions (`f()` for `f: impl Fn() ->
    /// &'1 u8` returns `&'1 u8`, which keeps the captured borrow live).
    fn value_signature(&mut self, value: RTy) -> Option<(u8, RTy)> {
        match self.rx.rt.kind(value) {
            TyKind::Dynamic { .. } => match self.object_signature(value, value) {
                None => self.source_object(value),
                found => found,
            },
            TyKind::Opaque { id, args, targs } => {
                let (kind, sig) = self.opaque_signature(id)?;
                let regions = self.opaque_args(id, args);
                Some((kind, self.rx.rt.substitute_all(sig, &regions, targs)))
            }
            _ => None,
        }
    }

    /// The signature of a source core's callable object: its principal's
    /// input tuple and `Output` binding under the object's binder.
    fn source_object(&mut self, object: RTy) -> Option<(u8, RTy)> {
        let TyKind::Dynamic { shape, targs, .. } = self.rx.rt.kind(object) else {
            return None;
        };
        let typed = self.rx.typed;
        let types = &mut self.rx.rt.t;
        let s = types.dyn_shape(shape);
        let kind = typed.traits.lang_of(s.principal)?.callable_kind()?;
        let binders = s.binders;
        let &[inputs, output] = types.list(targs) else {
            return None;
        };
        let TyKind::Tuple(inputs) = types.kind(inputs) else {
            return None;
        };
        let inputs = types.list(inputs).to_vec();
        Some((kind, types.function(binders, &inputs, output, false)))
    }

    /// The kind and signature of opaque type `id`'s strongest callable
    /// bound over its owner's lifetimes and type parameters.
    fn opaque_signature(&mut self, id: u32) -> Option<(u8, RTy)> {
        let typed = self.rx.typed;
        let refs = &typed.opaques.decls[id as usize].refs;
        let traits = &typed.traits;
        let library = (refs.iter())
            .filter_map(|r| Some((self.rx.k.callable_kind(r.def)?, r)))
            .min_by_key(|&(kind, _)| kind);
        if let Some((kind, r)) = library {
            let sig = *typed.types.list(r.targs).get(1)?;
            return Some((kind, self.rx.rt.import(&typed.types, sig, &mut |r, _| r)));
        }
        // A source core's: the bound's input tuple and its `Output`
        // equality's value, a quantified bound's own lifetimes the
        // signature's.
        let callable = |r: &TraitRef| traits.lang_of(r.def).and_then(Lang::callable_kind);
        let (kind, bound) = refs.iter().find_map(|r| Some((callable(r)?, r)))?;
        let &[_, inputs] = typed.types.list(bound.targs) else {
            return None;
        };
        let output = refs.iter().find_map(|r| match *typed.types.list(r.targs) {
            [_, given, output] if given == inputs && traits.is_equality(r.def) => Some(output),
            _ => None,
        })?;
        let mut binders = 0;
        let mut below = |r: Region, depth: u32| match r.as_bound() {
            Some((d, i)) if d >= QDEPTH => {
                binders = binders.max(i + 1);
                Region::bound(depth, i)
            }
            Some((d, i)) if d >= depth => Region::bound(d + 1, i),
            _ => r,
        };
        let inputs = self.rx.rt.import(&typed.types, inputs, &mut below);
        let output = self.rx.rt.import(&typed.types, output, &mut below);
        let types = &mut self.rx.rt.t;
        let TyKind::Tuple(inputs) = types.kind(inputs) else {
            return None;
        };
        let inputs = types.list(inputs).to_vec();
        Some((kind, types.function(binders, &inputs, output, false)))
    }

    /// The regions application arguments `args` of opaque type `id` give
    /// its owner's lifetimes, by index; an uncaptured one's is `'static`.
    fn opaque_args(&self, id: u32, args: ty::List) -> Vec<Rg> {
        let typed = self.rx.typed;
        let app = typed.opaques.decls[id as usize].app;
        let TyKind::Opaque { args: identity, .. } = typed.types.kind(app) else {
            return Vec::new();
        };
        let mut regions = Vec::new();
        for (&own, rg) in (typed.types.list(identity).iter()).zip(self.rx.region_args(args)) {
            if let Some((0, k)) = Region::from_raw(own).as_bound() {
                let k = k as usize;
                regions.resize(regions.len().max(k + 1), graph::STATIC);
                regions[k] = rg;
            }
        }
        regions
    }

    /// Whether `callee`, after `derefs` dereferences, is a trait object.
    fn object_callee(&self, callee: NodeId, derefs: u8) -> bool {
        let types = &self.rx.typed.types;
        let Some(mut ty) = crate::regions::node_type(self.rx.typed, self.file, callee) else {
            return false;
        };
        for _ in 0..derefs {
            match types.kind(ty) {
                TyKind::Reference { referent, .. } => ty = referent,
                _ => return false,
            }
        }
        matches!(types.kind(ty), TyKind::Dynamic { .. })
    }

    /// `ty` with each universal alias replaced by its universal
    /// ([`Walk::alias_universals`]'s inverse).
    fn unalias_universals(&mut self, ty: RTy) -> RTy {
        let Some(aliases) = self.aliases.clone() else {
            return ty;
        };
        self.rx
            .rt
            .fold(rty::Src::Own, ty, 0, &mut |r, _| match rty::rg(r) {
                Some(rg) => match aliases.iter().position(|&a| a == rg) {
                    Some(index) => rty::region(graph::universal(index as u32)),
                    None => r,
                },
                None => r,
            })
    }
}
