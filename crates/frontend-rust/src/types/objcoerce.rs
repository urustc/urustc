//! Trait object closures, unsizing coercions and object candidates.
//!
//! An object `dyn P<..> + Autos + 'r` implements its principal, the
//! principal's supertraits (the closure, instantiated at the object's
//! arguments with `Self` the object) and its auto traits; its associated
//! types normalize to the equalities it writes or that a supertrait bound
//! fixes (`trait B: A<V = u8>`). The closure is computed once per
//! principal over the trait's own parameters ([`Cx::object_closure`]) and
//! instantiated per object.
//!
//! A reference or raw pointer to a sized type coerces to one to an object
//! when the type implements the object's traits and meets its equalities
//! (pending goals of the body, [`Body::object_coercion`]); its lifetime
//! obligation (`T: 'r`) is the region check's. An object coerces to an
//! object of a supertrait in its closure with the same arguments, or with
//! fewer auto traits (trait upcasting).

use std::rc::Rc;

use super::body::Body;
use super::callsugar::Sugar;
use super::elab::{Lower, Mode};
use super::infer::{T, VarKind, View};
use super::solve::{Commit, Goal, Outcome};
use super::traits::TraitRef;
use super::ty::{DynShape, List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult, TypeError, Typed};
use crate::syntax::{Kind, NodeId};

/// A referent coerced to an object must be sized.
pub const UNSIZED_SOURCE: &str = "generic argument must be sized";
/// An object coerced to an object of a trait outside its closure.
pub const UPCAST: &str = "trait object upcast requires an intrinsic supertrait bound";

/// A principal trait's supertrait closure over its own parameters
/// (`Self` the trait's placeholder): the principal's identity
/// application first, each supertrait application once, and the
/// associated types supertrait bounds equate with their values.
#[derive(Default, Debug)]
pub struct ObjectClosure {
    pub apps: Vec<TraitRef>,
    /// `(associated type, owner application, value)`: a supertrait
    /// applied twice fixes each application's own (`trait B: A<u8, O =
    /// u8> + A<u16, O = u32>`).
    pub fixed: Vec<(u32, u32, TyId)>,
    /// Per application, its direct supertrait applications' indices in
    /// bound order (a vtable's segment walk: `object_layout`).
    pub supers: Vec<Vec<u32>>,
}

/// An object type opened at its binder: its shape words, principal
/// lifetime arguments, and principal type arguments then equality
/// values.
pub struct Opened {
    pub principal: u32,
    pub assoc: Vec<u32>,
    pub autos: Vec<u32>,
    pub regions: Vec<Region>,
    pub targs: Vec<TyId>,
}

impl Opened {
    /// The principal's own type arguments (without `Self`).
    pub fn trait_targs(&self) -> &[TyId] {
        &self.targs[..self.targs.len() - self.assoc.len()]
    }
}

/// Object type `ty` opened with its own binder's lifetimes `'static`
/// (regions never decide a selection); `None` for another type.
pub fn open_object(types: &mut Types, ty: TyId) -> Option<Opened> {
    open_object_in(types, ty, false)
}

/// [`open_object`], or with `local` its binder's lifetimes as a
/// quantified predicate's own regions ([`super::quantified`]'s
/// environment form: the object as the assumption `for<'a> dyn T<'a>:
/// T<'a>`).
pub fn open_object_in(types: &mut Types, ty: TyId, local: bool) -> Option<Opened> {
    let TyKind::Dynamic {
        shape, args, targs, ..
    } = types.kind(ty)
    else {
        return None;
    };
    let s: DynShape<'_> = types.dyn_shape(shape);
    let (principal, binders, assoc, autos) =
        (s.principal, s.binders, s.assoc.to_vec(), s.autos.to_vec());
    // A callable principal's signature has no binder to open.
    if types.object_level(types.list(shape)) == 0 {
        return Some(Opened {
            principal,
            assoc,
            autos,
            regions: Vec::new(),
            targs: types.list(targs).to_vec(),
        });
    }
    let opened = |i: u32| match local {
        true => Region::bound(super::quantified::QDEPTH, i),
        false => Region::STATIC,
    };
    let own: Vec<Region> = (0..binders).map(opened).collect();
    let regions = types
        .list(args)
        .iter()
        .map(|&raw| match Region::from_raw(raw).as_bound() {
            Some((0, i)) => opened(i),
            Some((d, i)) => Region::bound(d - 1, i),
            None => Region::from_raw(raw),
        })
        .collect();
    let items: Vec<TyId> = types.list(targs).to_vec();
    let targs = items
        .into_iter()
        .map(|t| types.open_binder(t, &own))
        .collect();
    Some(Opened {
        principal,
        assoc,
        autos,
        regions,
        targs,
    })
}

/// The types that one [`moved`] gave.
type Moved = crate::names::FxMap<(TyId, u32), TyId>;

/// A quantified supertrait's own region after `shift` of an enclosing
/// binder's; another as it is.
fn moved(shift: u32) -> impl Fn(Region, u32) -> Region {
    use super::quantified::{QDEPTH, local_slot};
    move |r, depth| match local_slot(r, depth) {
        Some(j) => Region::bound(QDEPTH + depth, j + shift),
        None => r,
    }
}

/// Whether an argument after the `Self` of one of `refs` names a projection.
fn names_projection(types: &Types, refs: &[TraitRef]) -> bool {
    let named = |r: &TraitRef| {
        let mut items = types.list(r.targs).iter().skip(1);
        items.any(|&t| types.has_projections(t))
    };
    refs.iter().any(named)
}

impl super::Cx<'_> {
    /// The bounds of object `ty` ([`Typed::object_refs_in`]) with the
    /// projections in their arguments normalized under the assumptions
    /// `env`: `&dyn B<X>` is an `A<u16>` for `X: Own<In = u16>`, and `where
    /// Vec<X>: Own` keeps `<Vec<X> as Own>::In` what it is.
    pub(super) fn object_bounds(
        &mut self,
        ty: TyId,
        local: bool,
        env: &[TraitRef],
    ) -> Rc<[TraitRef]> {
        let refs = self.out.object_refs_in(ty, local);
        if self.semantics || !names_projection(&self.out.types, &refs) {
            return refs;
        }
        let mut refs = refs.to_vec();
        for r in &mut refs {
            let mut items = self.out.types.list(r.targs).to_vec();
            for t in items.iter_mut().skip(1) {
                *t = self.normalize_keeping(*t, env);
            }
            r.targs = self.out.types.intern_list(&items);
        }
        refs.into()
    }
}

impl Typed {
    /// Closure `c`'s applications at lifetime arguments `regions` and type
    /// arguments `targs` (`Self` first).
    /// A quantified supertrait's own regions follow the object's `shift`
    /// own ones (an environment form's, [`open_object_in`]).
    pub fn closure_apps_of(
        &mut self,
        c: &ObjectClosure,
        regions: &[Region],
        targs: &[TyId],
        shift: u32,
    ) -> Vec<TraitRef> {
        let mut out = Vec::with_capacity(c.apps.len());
        let mut memo = crate::names::FxMap::default();
        for a in &c.apps {
            let args: Vec<u32> = self
                .types
                .list(a.args)
                .iter()
                .map(|&raw| match Region::from_raw(raw).as_bound() {
                    Some((0, k)) => regions
                        .get(k as usize)
                        .copied()
                        .unwrap_or(Region::STATIC)
                        .raw(),
                    _ => moved(shift)(Region::from_raw(raw), 0).raw(),
                })
                .collect();
            let items: Vec<TyId> = self.types.list(a.targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| self.placed(t, regions, targs, (shift, &mut memo)))
                .collect();
            out.push(TraitRef {
                def: a.def,
                args: self.types.intern_list(&args),
                targs: self.types.intern_list(&items),
            });
        }
        self.normal_refs(&mut out);
        out
    }

    /// Normalizes the projections among the arguments of a trait's or
    /// object's supertraits `refs`: `dyn B<K>` with `trait B<X: Own>:
    /// A<X::In>` is an `A<u32>` for `<K as Own>::In = u32`. One that names
    /// a parameter is what the assumptions of the code that asks make it
    /// ([`Body::object_bounds`]). Whether no other is left: an impl may not
    /// be indexed yet.
    fn normal_refs(&mut self, refs: &mut [TraitRef]) -> bool {
        let mut normal = true;
        for r in refs {
            let closed = |types: &Types, t| types.has_projections(t) && !types.has_params(t);
            let items = self.types.list(r.targs);
            if !(items.iter().skip(1)).any(|&t| closed(&self.types, t)) {
                continue;
            }
            let mut items = items.to_vec();
            for t in items.iter_mut().skip(1) {
                if closed(&self.types, *t) {
                    *t = self.normalize(*t);
                    normal &= !closed(&self.types, *t);
                }
            }
            r.targs = self.types.intern_list(&items);
        }
        normal
    }

    /// Type `t` of a closure's application at lifetime arguments `regions`
    /// and type arguments `targs`, its own regions moved by a `shift`
    /// ([`Typed::closure_apps_of`]) that `memo` is for.
    fn placed(
        &mut self,
        mut t: TyId,
        regions: &[Region],
        targs: &[TyId],
        (shift, memo): (u32, &mut Moved),
    ) -> TyId {
        if shift > 0 {
            let types = &mut self.types;
            t = super::declproof::map_outer::<true, true>(types, t, 0, &moved(shift), memo);
        }
        self.types.subst(
            t,
            Subst {
                regions: Some(regions),
                types: targs,
            },
        )
    }

    /// The value that the supertraits of closure `c`'s trait give the
    /// `Output` of its callable supertrait, with that one's inputs' tuple,
    /// at `regions` and `targs` as [`Typed::closure_apps_of`]'s: a source
    /// core's; an async one's with `is_async`.
    pub(super) fn callable_super(
        &mut self,
        c: &ObjectClosure,
        regions: &[Region],
        targs: &[TyId],
        (shift, is_async): (u32, bool),
    ) -> Option<(TyId, TyId)> {
        let traits = &self.traits;
        let &(_, app, output) = c.fixed.iter().find(|&&(decl, _, _)| {
            (traits.assoc_of.get(&decl))
                .and_then(|&at| traits.lang_of(traits.decls[at as usize].def))
                .is_some_and(|lang| match is_async {
                    true => lang.async_callable_kind().is_some(),
                    false => lang.callable_kind().is_some(),
                })
        })?;
        let &inputs = self.types.list(c.apps[app as usize].targs).get(1)?;
        let mut memo = Moved::default();
        let mut place = |t| self.placed(t, regions, targs, (shift, &mut memo));
        Some((place(inputs), place(output)))
    }

    /// Whether object type `ty` meets auto trait `def`: it lists it or
    /// its principal's closure names it (rustc's object candidate; no
    /// object meets an auto trait structurally).
    pub fn object_meets_auto(&mut self, def: u32, ty: TyId) -> bool {
        let Some(o) = open_object(&mut self.types, ty) else {
            return true;
        };
        o.autos.contains(&def)
            || self
                .object_closures
                .get(&o.principal)
                .is_some_and(|c| c.apps.iter().any(|a| a.def == def))
    }

    /// The bounds object type `ty` publishes, `Self` the object: its
    /// principal's closure applications, then each equality (definition
    /// the associated type, its owner's arguments then the value) it
    /// writes or a supertrait bound fixes. Auto traits are separate
    /// ([`Opened::autos`]).
    pub fn object_refs(&mut self, ty: TyId) -> Rc<[TraitRef]> {
        self.object_refs_in(ty, false)
    }

    /// [`Typed::object_refs`] in environment form with `local`
    /// ([`open_object_in`]), computed once per object type while the type
    /// table keeps its rollback generation (each method call, goal and
    /// upcast on one object read them: `gen_objects.py wide` was
    /// quadratic).
    pub fn object_refs_in(&mut self, ty: TyId, local: bool) -> Rc<[TraitRef]> {
        let generation = self.types.rollbacks();
        if self.object_refs.1 != generation {
            self.object_refs.0.clear();
            self.object_refs.1 = generation;
        }
        if let Some(found) = self.object_refs.0.get(&(ty, local)) {
            return found.clone();
        }
        let Some(o) = open_object_in(&mut self.types, ty, local) else {
            return Rc::from([]);
        };
        // A principal whose closure is not computed yet publishes none
        // for now (not memoized).
        let Some(c) = self.object_closures.get(&o.principal).cloned() else {
            return Rc::from([]);
        };
        let mut targs = vec![ty];
        targs.extend_from_slice(o.trait_targs());
        let shift = if local { self.types.dyn_binders(ty) } else { 0 };
        let mut out = self.closure_apps_of(&c, &o.regions, &targs, shift);
        let n = o.targs.len() - o.assoc.len();
        // A written equality is its trait's first application's.
        let mut values: Vec<(u32, u32, TyId)> = Vec::with_capacity(o.assoc.len() + c.fixed.len());
        for (&decl, &value) in o.assoc.iter().zip(&o.targs[n..]) {
            let Some(&owner) = self.traits.assoc_of.get(&decl) else {
                continue;
            };
            let owner = self.traits.decls[owner as usize].def;
            if let Some(k) = out.iter().position(|a| a.def == owner) {
                values.push((decl, k as u32, value));
            }
        }
        let mut memo = Moved::default();
        for &(decl, k, t) in &c.fixed {
            if !values.iter().any(|&(d, j, _)| d == decl && j == k) {
                let v = self.placed(t, &o.regions, &targs, (shift, &mut memo));
                values.push((decl, k, v));
            }
        }
        for (decl, k, value) in values {
            let Some(app) = out.get(k as usize).copied() else {
                continue;
            };
            let mut items: Vec<TyId> = self.types.list(app.targs).to_vec();
            items.push(value);
            let targs = self.types.intern_list(&items);
            out.push(TraitRef {
                def: decl,
                args: app.args,
                targs,
            });
        }
        let normal = self.normal_refs(&mut out);
        let out: Rc<[TraitRef]> = out.into();
        // Interning may itself have rolled nothing back; the generation
        // is the one read above.
        if normal && self.types.rollbacks() == generation {
            self.object_refs.0.insert((ty, local), out.clone());
        }
        out
    }
}

impl Cx<'_> {
    /// Adds imported application `r`'s (closure application `at - 1`)
    /// supertrait applications to closure `out`. A recorded predicate that
    /// is an equality fixes its associated type instead: it joins `fixed`
    /// with its application, which may itself be a supertrait's supertrait
    /// (`trait Rows: DoubleEndedIterator<Item = u32>`).
    fn imported_supers(
        &mut self,
        out: &mut ObjectClosure,
        r: TraitRef,
        at: usize,
        fixed: &mut Vec<(u32, TraitRef, TyId)>,
    ) {
        let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
        let regions: Vec<Region> = self
            .out
            .types
            .list(r.args)
            .iter()
            .map(|&x| Region::from_raw(x))
            .collect();
        let (a, b) = self
            .out
            .traits
            .supers
            .get(&r.def)
            .copied()
            .unwrap_or((0, 0));
        for p in a..b {
            let s = self.out.traits.preds[p as usize].tref;
            let mut goal = self.instantiate_pred(s, &targs, Some(&regions));
            let args: Vec<u32> = self
                .instantiate_regions(s.args, Some(&regions))
                .iter()
                .map(|r| r.raw())
                .collect();
            let owner = self.out.traits.assoc_of.get(&s.def);
            let owner = owner.map(|&t| self.out.traits.decls[t as usize].def);
            let value = owner.and_then(|_| goal.pop());
            let new = TraitRef {
                def: owner.unwrap_or(s.def),
                args: self.out.types.intern_list(&args),
                targs: self.out.types.intern_list(&goal),
            };
            if let Some(value) = value {
                fixed.push((s.def, new, value));
                continue;
            }
            let j = match out.apps.iter().position(|a| *a == new) {
                Some(j) => j,
                None => {
                    out.apps.push(new);
                    out.apps.len() - 1
                }
            };
            out.supers[at - 1].push(j as u32);
        }
    }

    /// Trait `def`'s [`ObjectClosure`], computed once.
    pub(super) fn object_closure(&mut self, def: u32) -> Rc<ObjectClosure> {
        if let Some(c) = self.out.object_closures.get(&def) {
            return c.clone();
        }
        self.out.objects.closing.insert(def, ());
        let c = Rc::new(self.compute_closure(def));
        self.out.objects.closing.remove(&def);
        self.out.object_closures.insert(def, c.clone());
        c
    }

    /// The closure of trait `def`'s object applications at `regions` and
    /// `targs` (`Self` first).
    pub(super) fn closure_apps(
        &mut self,
        def: u32,
        regions: &[Region],
        targs: &[TyId],
    ) -> Vec<TraitRef> {
        let c = self.object_closure(def);
        self.out.closure_apps_of(&c, regions, targs, 0)
    }

    fn compute_closure(&mut self, def: u32) -> ObjectClosure {
        if let Some(kind) = self.k.callable_kind(def) {
            return self.callable_closure(def, kind);
        }
        // A source trait's header is declared on demand: a closure
        // computed before it (a later crate's signature naming `dyn
        // Error` ahead of core's `trait Error: Debug + Display`) would
        // otherwise miss its supertraits for good.
        self.declare_trait_header(def);
        // An imported trait's lifetimes are its record's.
        let count = match self.out.traits.of_def.get(&def) {
            Some(&t) if self.k.imported.contains(def) => {
                self.out.traits.decls[t as usize].lifetimes
            }
            Some(&t) => self
                .impl_frames
                .get(&self.out.traits.decls[t as usize].self_def)
                .map_or(0, |f| f.count),
            None => 0,
        };
        let args: Vec<u32> = (0..count).map(|k| Region::bound(0, k).raw()).collect();
        let targs = self.identity_targs(def);
        let identity = TraitRef {
            def,
            args: self.out.types.intern_list(&args),
            targs,
        };
        let mut out = ObjectClosure {
            apps: vec![identity],
            fixed: Vec::new(),
            supers: Vec::new(),
        };
        // `(file, name node, value, application)` of each supertrait
        // bound's equality.
        let mut equalities: Vec<(u32, NodeId, TyId, usize)> = Vec::new();
        // `(value, application)` of each source callable supertrait's
        // parenthesized output (`trait Tr: Fn(i32) -> i32`).
        let mut outputs: Vec<(TyId, usize)> = Vec::new();
        // What imported supertraits' records fix ([`Self::imported_supers`]).
        let mut recorded: Vec<(u32, TraitRef, TyId)> = Vec::new();
        let mut at = 0;
        while at < out.apps.len() && out.apps.len() < 256 {
            let r = out.apps[at];
            at += 1;
            out.supers.resize(at, Vec::new());
            // A callable application's supertrait is the next weaker
            // kind's over its signature.
            if let Some(kind) = self.k.callable_kind(r.def) {
                if kind < 2 {
                    let j = super::callobj::closure_app(
                        &mut out,
                        TraitRef {
                            def: r.def + 3,
                            ..r
                        },
                    );
                    out.supers[at - 1].push(j);
                }
                continue;
            }
            let Some(&t) = self.out.traits.of_def.get(&r.def) else {
                continue;
            };
            // An imported trait's supertraits are its record's predicates.
            if self.k.imported.contains(r.def) {
                self.imported_supers(&mut out, r, at, &mut recorded);
                continue;
            }
            let (self_def, term) = (
                self.out.traits.decls[t as usize].self_def,
                self.out.traits.decls[t as usize].self_term,
            );
            if !self.impl_frames.contains_key(&self_def) {
                self.declare_trait_header(r.def);
            }
            let Some(lifetimes) = self.impl_frames.get(&self_def).map(|f| f.lifetimes.clone())
            else {
                continue;
            };
            let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
            let regions: Vec<Region> = self
                .out
                .types
                .list(r.args)
                .iter()
                .map(|&x| Region::from_raw(x))
                .collect();
            for (bfile, bound) in self.self_bounds(r.def) {
                if let Some(kind) = self.callable_trait_of(bfile, bound) {
                    if let Some(new) =
                        self.callable_super(bfile, (bound, kind), &lifetimes, (&regions, &targs))
                    {
                        let j = super::callobj::closure_app(&mut out, new);
                        out.supers[at - 1].push(j);
                    }
                    continue;
                }
                let Some(super_def) = self.user_trait_of(bfile, bound) else {
                    continue;
                };
                let Kind::Bound {
                    value,
                    has_binder,
                    binders,
                    ..
                } = self.k.files[bfile as usize].ast.node(bound).kind
                else {
                    continue;
                };
                let own = if has_binder {
                    self.binder_lifetimes(bfile, binders)
                } else {
                    Vec::new()
                };
                let mut nodes = Vec::new();
                let mut lower = Lower::new(bfile, Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.clone());
                // A callable supertrait's elided input lifetimes are its
                // binder's too (`trait Rule: Fn(&u32) -> bool`).
                lower.sugar = self
                    .callable_sugar(bfile, value, super_def)
                    .map(|_| Sugar::after(&lower, own.len()));
                lower.quantifier = Some((own, lower.frame_depth()));
                let Ok(s) = self.trait_ref(&mut lower, value, super_def, T::canon(term)) else {
                    continue;
                };
                let mut written: Vec<(u32, NodeId, TyId)> = Vec::new();
                for arg in self.path_args(bfile, value) {
                    let Kind::Constraint {
                        target,
                        eq: Some(eq),
                        ..
                    } = self.k.files[bfile as usize].ast.node(arg).kind
                    else {
                        continue;
                    };
                    let Some((name, _)) = self.constraint_member(bfile, target) else {
                        continue;
                    };
                    if let Ok(v) = self.lower(&mut lower, eq)
                        && let Some(v) = v.as_canon()
                    {
                        let v = self.out.types.subst(
                            v,
                            Subst {
                                regions: Some(&regions),
                                types: &targs,
                            },
                        );
                        written.push((bfile, name, v));
                    }
                }
                let output = self.sugar_result(&mut lower, value, super_def).ok();
                let output = output.flatten().and_then(T::as_canon);
                let output = output.map(|v| {
                    let s = Subst {
                        regions: Some(&regions),
                        types: &targs,
                    };
                    self.out.types.subst(v, s)
                });
                let goal = self.instantiate_pred(s, &targs, Some(&regions));
                let args: Vec<u32> = self
                    .instantiate_regions(s.args, Some(&regions))
                    .iter()
                    .map(|r| r.raw())
                    .collect();
                let new = TraitRef {
                    def: s.def,
                    args: self.out.types.intern_list(&args),
                    targs: self.out.types.intern_list(&goal),
                };
                let j = match out.apps.iter().position(|a| *a == new) {
                    Some(j) => j,
                    None => {
                        out.apps.push(new);
                        out.apps.len() - 1
                    }
                };
                out.supers[at - 1].push(j as u32);
                equalities.extend(written.into_iter().map(|(f, name, v)| (f, name, v, j)));
                outputs.extend(output.map(|v| (v, j)));
            }
        }
        out.supers.resize(out.apps.len(), Vec::new());
        for (v, j) in outputs {
            let decl = nearest_app(&out, j, |app| self.output_among(&[app]).map(|o| o.0));
            fix(&mut out, decl, v);
        }
        for (file, name, v, j) in equalities {
            let decl = nearest_app(&out, j, |app| self.assoc_named(app.def, file, name));
            fix(&mut out, decl, v);
        }
        for (decl, app, v) in recorded {
            let at = out.apps.iter().position(|a| *a == app);
            fix(&mut out, at.map(|k| (decl, k as u32)), v);
        }
        out
    }
}

/// What `find` gives of application `j` of closure `c` or of the nearest
/// of its supertrait applications it accepts, with that application: the
/// associated type a supertrait bound's equality names.
fn nearest_app(
    c: &ObjectClosure,
    j: usize,
    mut find: impl FnMut(TraitRef) -> Option<u32>,
) -> Option<(u32, u32)> {
    let mut queue = std::collections::VecDeque::from([j]);
    let mut visited = vec![false; c.apps.len()];
    while let Some(k) = queue.pop_front() {
        if std::mem::replace(&mut visited[k], true) {
            continue;
        }
        if let Some(decl) = find(c.apps[k]) {
            return Some((decl, k as u32));
        }
        queue.extend(c.supers[k].iter().map(|&x| x as usize));
    }
    None
}

/// Fixes associated type `at` of closure `c` as `value`, unless a bound
/// already fixed it.
fn fix(c: &mut ObjectClosure, at: Option<(u32, u32)>, value: TyId) {
    if let Some((decl, k)) = at
        && !c.fixed.iter().any(|&(d, x, _)| d == decl && x == k)
    {
        c.fixed.push((decl, k, value));
    }
}

/// How a quantified object use fails its placeholder proof
/// ([`Body::object_use`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ObjectFailure {
    /// An equality relates two of the object's placeholders: the
    /// reference reports the last such use first, at its coerced value
    /// (`inherited-root-wrong`: before region errors and
    /// other object failures).
    Placeholders,
    /// Any other: at the coercion, in use order.
    Required,
}

impl Body<'_, '_> {
    /// A reference or raw pointer coerced at `node` to one to an object:
    /// the source's referent unsizes to the object (its goals pending) or
    /// upcasts; `None` when the target is no object or the source's
    /// referent is still unknown or the same object.
    pub(super) fn object_coercion(
        &mut self,
        node: NodeId,
        mut from: T,
        to: T,
        (source, target): (View, View),
    ) -> TResult<Option<()>> {
        let (m1, x, reference, m2, y, raw) = match (source, target) {
            (View::Reference(m1, _, x), View::Reference(m2, _, y)) => (m1, x, true, m2, y, false),
            (View::Reference(m1, _, x), View::Pointer(m2, y)) => (m1, x, true, m2, y, true),
            (View::Pointer(m1, x), View::Pointer(m2, y)) => (m1, x, false, m2, y, true),
            _ => return Ok(None),
        };
        if !m1 && m2 {
            return Ok(None);
        }
        let Some((pairs, xt, yc)) = self.object_tail(x, y) else {
            return Ok(None);
        };
        match self.resolve(xt) {
            Some(xc) if matches!(self.cx.out.types.kind(xc), TyKind::Dynamic { .. }) => {
                // (One quantifying other lifetimes is an upcast, whose
                // region use proves them.)
                let types = &self.cx.out.types;
                if types.dyn_binders(xc) == types.dyn_binders(yc)
                    && self.same_shape(T::canon(xc), T::canon(yc))
                {
                    return Ok(None);
                }
                self.object_upcast(node, xc, yc)?;
            }
            Some(xc) if !self.cx.out.types.is_sized(xc) && !self.sized_by_clause(xc) => {
                return Err(self.error(node, UNSIZED_SOURCE));
            }
            _ => {
                self.object_goals(node, xt, yc);
                let open = self.has_vars(xt);
                let numeric = open && self.is_numeric(xt);
                if open && !numeric && !self.is_lazy(from) && !self.uninterned_let(from) {
                    // An open referent is inferred by the object's goals
                    // now (rustc keeps `E<?X>: Tr<u16>` pending; its
                    // member infers `?X`,
                    // `member-inference/object-binding`), which the
                    // reborrow needs.
                    self.progress_goals()?;
                    from = self.resolve(from).map_or(from, T::canon);
                }
                // A referent still open (`&1` or `&Some(2.5)` as `&dyn
                // Debug`; `&Id::new()` as `&dyn Evaluate<u32>`,
                // `object-arguments/ambiguous`) may be decided by a later
                // use (`let x: u8 = dbg!(1)`): its coercion completes as
                // the body ends, as rustc's unsizing does at fallback.
                if numeric || open && self.has_vars(xt) {
                    for (a, b) in pairs {
                        self.unify(node, a, b)?;
                    }
                    let (x, y) = ((m1, x, reference), (m2, y));
                    self.pending_objects.push((node, from, to, x, y, raw));
                    return Ok(Some(()));
                }
            }
        }
        self.object_region_use(node, xt, yc);
        // A struct's other arguments agree (rustc's `Unsize` for a
        // struct: only its tail parameter changes).
        for (a, b) in pairs {
            self.unify(node, a, b)?;
        }
        let y = self.resolve(y).map_or(y, T::canon);
        let x = self.resolve(x).map_or(x, T::canon);
        match raw {
            true => self.raw_coercion(node, from, to, (m1, x, reference), (m2, y))?,
            false => self.reborrow_at(node, from, to, m2, (x, y, 1))?,
        }
        Ok(Some(()))
    }

    /// Records that a value of type `x` unsizes to object `y` at `node`,
    /// for its region proofs ([`super::useneeds`]): only an object with a
    /// binder or equalities may quantify them.
    pub(super) fn object_region_use(&mut self, node: NodeId, x: T, y: TyId) {
        use super::useneeds::RegionUse;
        if self.cx.semantics || self.inf.probing() {
            return;
        }
        let item = match self.cx.out.types.dyn_quantifies(y) {
            true => RegionUse::Object(x, y),
            false => RegionUse::Unsize(x, y),
        };
        self.region_uses.push((node, item));
    }

    /// Whether `t` has open variables, all of them numeric.
    fn is_numeric(&mut self, t: T) -> bool {
        let (mut stack, mut found) = (vec![t], false);
        while let Some(t) = stack.pop() {
            let t = self.inf.shallow(t);
            if t.as_canon().is_some() {
                continue;
            }
            let types = &self.cx.out.types;
            match self.inf.view(t, types) {
                View::Var(v) if self.inf.var_kind(v) == VarKind::General => return false,
                View::Var(_) => found = true,
                View::Tuple(c) | View::Adt(_, c) => stack.extend(
                    (0..self.inf.child_count(c, types)).map(|at| self.inf.child(c, types, at)),
                ),
                View::Array(e, _)
                | View::Slice(e)
                | View::Pointer(_, e)
                | View::Reference(_, _, e) => stack.push(e),
                _ => return false,
            }
        }
        found
    }

    /// A reference or raw pointer cast to a raw pointer whose pointee's
    /// tail is another object is that coercion of operand `value`
    /// (rustc's coercion cast: an unsizing's goals, an upcast); a cast
    /// between pointers to the same object is a pointer cast
    /// ([`Body::classify_cast`]).
    pub(super) fn object_cast(&mut self, value: NodeId, from: T, to: T) -> TResult<()> {
        let (View::Reference(_, _, x) | View::Pointer(_, x), View::Pointer(_, y)) =
            (self.view(from), self.view(to))
        else {
            return Ok(());
        };
        let Some((_, xt, yc)) = self.object_tail(x, y) else {
            if self.pending_tail(x, y).is_some() {
                return self.coerce(super::refcast::cast_operand(self.ast, value), from, to);
            }
            // An assumed `Unsize` coerces too (alloc's
            // `ptr::dangling::<T>() as *const Dyn` under `T: Unsize<Dyn>`).
            if let (Some(a), Some(b)) = (self.resolve(x), self.resolve(y))
                && self.unsize_assumed(a, b)
            {
                return self.coerce(super::refcast::cast_operand(self.ast, value), from, to);
            }
            return Ok(());
        };
        let operand = super::refcast::cast_operand(self.ast, value);
        if let Some(xc) = self.resolve(xt) {
            let dynamic = matches!(self.cx.out.types.kind(xc), TyKind::Dynamic { .. });
            if dynamic && self.same_shape(T::canon(xc), T::canon(yc)) {
                return Ok(());
            }
            // An unsized pointee is no unsizing source: its goal fails
            // (the reference's cast diagnostic).
            if !dynamic && !self.cx.out.types.is_sized(xc) && !self.sized_by_clause(xc) {
                return Err(self.error(operand, super::solve::UNPROVED));
            }
        }
        self.coerce(operand, from, to)
    }

    /// Proves at `node` that resolved type `x` meets quantified object
    /// `y`'s principal and equalities with each of the object's own
    /// lifetimes a placeholder ([`Cx::prove_placeholders`]): `impl
    /// T<'static> for u8` gives no `dyn for<'a> T<'a>`
    /// (`quantified-static-only`, `quantified-associated-wrong`,
    /// `upcast-weakened-quantifier`), reported as the region phase does;
    /// how it fails, if it does.
    pub(super) fn object_use(
        &mut self,
        env: &[TraitRef],
        node: NodeId,
        x: T,
        y: TyId,
    ) -> TResult<Option<ObjectFailure>> {
        let Some(x) = self.resolve(x) else {
            return Ok(None);
        };
        let Some(o) = open_object_in(&mut self.cx.out.types, y, true) else {
            return Ok(None);
        };
        if o.principal == crate::names::NONE {
            return Ok(None);
        }
        let x = super::quantified::fill_static(&mut self.cx.out, x);
        let refs = self.object_bounds(y, true);
        let types = &self.cx.out.types;
        let mut goals: Vec<(u32, Vec<TyId>, Vec<Region>)> = Vec::new();
        for (at, r) in refs.iter().enumerate() {
            let equality = self.cx.out.traits.is_equality(r.def);
            if (at > 0 && !equality) || !super::quantified::ref_has_local(types, r) {
                continue;
            }
            let mut items: Vec<TyId> = types.list(r.targs).to_vec();
            items[0] = x;
            let regions: Vec<Region> = types
                .list(r.args)
                .iter()
                .map(|&a| Region::from_raw(a))
                .collect();
            goals.push((r.def, items, regions));
        }
        if goals.is_empty() {
            return Ok(None);
        }
        let traits = &self.cx.out.traits;
        let principal: Vec<_> = goals
            .iter()
            .filter(|g| !traits.is_equality(g.0))
            .cloned()
            .collect();
        let (proved, pairs) = self.cx.placeholder_pairs(env, goals, (self.file, node))?;
        if !proved || super::quantified::placeholders_hold(&pairs, &[]) {
            return Ok(None);
        }
        // An equality meeting two placeholders the principal does not
        // (a principal's own arguments are `Required`).
        if super::quantified::placeholders_meet(&pairs) {
            let (proved, own) = self
                .cx
                .placeholder_pairs(env, principal, (self.file, node))?;
            if !proved || super::quantified::placeholders_hold(&own, &[]) {
                return Ok(Some(ObjectFailure::Placeholders));
            }
        }
        Ok(Some(ObjectFailure::Required))
    }

    /// The value an object coercion at `node` converts: a block's tail
    /// through nested blocks and parentheses (`{ (x) }`'s `x`).
    pub(super) fn coerced_value(&self, mut node: NodeId) -> NodeId {
        loop {
            match self.ast.node(node).kind {
                Kind::Block {
                    tail: Some(tail), ..
                } => node = tail,
                Kind::Group(inner) => node = inner,
                _ => return node,
            }
        }
    }

    /// Whether `y` is a struct whose tail parameters (through each nested
    /// struct's) reach an object.
    pub(super) fn object_tailed(&mut self, mut y: T) -> bool {
        let mut nested = false;
        loop {
            match self.view(y) {
                View::Adt(def, cy) => {
                    let Some(at) = self.cx.out.records.tail_param(&self.cx.out.types, def) else {
                        return false;
                    };
                    let types = &self.cx.out.types;
                    if at as usize >= self.inf.child_count(cy, types) {
                        return false;
                    }
                    y = self.inf.child(cy, types, at as usize);
                    nested = true;
                }
                // (A local object's, [`super::infer::Shape::Dynamic`], too.)
                _ => {
                    let y = self.inf.shallow(y);
                    let local = self.inf.object_targs(y, &self.cx.out.types).is_some();
                    return nested
                        && (local
                            || self.resolve(y).is_some_and(|c| {
                                matches!(self.cx.out.types.kind(c), TyKind::Dynamic { .. })
                            }));
                }
            }
        }
    }

    /// Whether `y`'s struct tail (through each nested struct's tail
    /// parameter, rustc's `struct_tail_raw`) is a slice, `str` or an
    /// object: an unsized referent ([`Body::object_tailed`] without the
    /// struct).
    pub(super) fn unsized_tail(&mut self, mut y: T) -> bool {
        loop {
            match self.view(y) {
                View::Adt(def, cy) => {
                    let Some(at) = self.cx.out.records.tail_param(&self.cx.out.types, def) else {
                        return false;
                    };
                    let types = &self.cx.out.types;
                    if at as usize >= self.inf.child_count(cy, types) {
                        return false;
                    }
                    y = self.inf.child(cy, types, at as usize);
                }
                View::Slice(_) => return true,
                _ => {
                    let y = self.inf.shallow(y);
                    return self.inf.object_targs(y, &self.cx.out.types).is_some()
                        || self.resolve(y).is_some_and(|c| {
                            matches!(
                                self.cx.out.types.kind(c),
                                TyKind::Dynamic { .. } | TyKind::Slice(_)
                            ) || c == super::ty::STR
                        });
                }
            }
        }
    }

    /// The object a referent `x` unsizes to in referent `y`: `y` itself
    /// or the tail parameter (through each nested struct's, as
    /// unsizing's [`Body::tail_unsizing`] walks them) of the same
    /// struct as `x`, with the other argument pairs and `x`'s tail.
    /// `None` when `y` reaches no object, a local one
    /// ([`Body::tail_object`]) or `x`'s tail is still an unknown type.
    pub(super) fn object_tail(&mut self, x: T, y: T) -> Option<super::shape::Tails<TyId>> {
        let (pairs, x, y) = self.tail_object(x, y)?;
        let c = y.as_canon()?;
        Some((pairs, x, c))
    }

    /// [`Body::object_tail`]'s walk: the object canonical, or local
    /// ([`super::infer::Shape::Dynamic`]) over pending arguments.
    pub(super) fn tail_object(&mut self, mut x: T, mut y: T) -> Option<super::shape::Tails> {
        let mut pairs = Vec::new();
        loop {
            x = self.inf.shallow(x);
            let object = match self.resolve(y) {
                Some(c) => matches!(self.cx.out.types.kind(c), TyKind::Dynamic { .. })
                    .then_some(T::canon(c)),
                None => {
                    let y = self.inf.shallow(y);
                    self.inf.object_targs(y, &self.cx.out.types).map(|_| y)
                }
            };
            if let Some(object) = object {
                return match self.view(x) {
                    View::Var(var) if self.inf.var_kind(var) == VarKind::General => None,
                    _ => Some((pairs, x, object)),
                };
            }
            let (View::Adt(def, cx), View::Adt(d, cy)) = (self.view(x), self.view(y)) else {
                return None;
            };
            if def != d {
                return None;
            }
            let Some(at) = self.cx.out.records.tail_param(&self.cx.out.types, def) else {
                let (rx, ry) = (self.resolve(x)?, self.resolve(y)?);
                let types = &self.cx.out.types;
                let (
                    TyKind::Adt {
                        args: ra, targs: a, ..
                    },
                    TyKind::Adt {
                        args: rb, targs: b, ..
                    },
                ) = (types.kind(rx), types.kind(ry))
                else {
                    return None;
                };
                let (p, q) = self.struct_tails(def, (ra, a), (rb, b))?;
                (x, y) = (T::canon(p), T::canon(q));
                continue;
            };
            let at = at as usize;
            let types = &self.cx.out.types;
            let n = self.inf.child_count(cx, types);
            if at >= n || n != self.inf.child_count(cy, types) {
                return None;
            }
            for i in (0..n).filter(|&i| i != at) {
                pairs.push((self.inf.child(cx, types, i), self.inf.child(cy, types, i)));
            }
            (x, y) = (self.inf.child(cx, types, at), self.inf.child(cy, types, at));
        }
    }

    /// Pushes the goals that `x` implements object `y`'s traits and meets
    /// its equalities, at `node`.
    pub(super) fn object_goals(&mut self, node: NodeId, x: T, y: TyId) {
        let Some(o) = open_object(&mut self.cx.out.types, y) else {
            return;
        };
        let semantics = self.cx.semantics;
        if o.principal != crate::names::NONE {
            let raw: Vec<u32> = o.regions.iter().map(|r| r.raw()).collect();
            let regions = self.cx.out.types.intern_list(&raw);
            let mut targs = vec![x];
            targs.extend(o.trait_targs().iter().map(|&t| T::canon(t)));
            self.push_goal(goal(o.principal, targs, node, semantics.then_some(regions)));
            // A callable principal's signature is its goal's argument (no
            // equalities); its auto traits are goals still (`&(dyn Fn() ->
            // *const u8 + Send)` of `move || p`).
            if self.cx.k.callable_kind(o.principal).is_some() {
                for &auto in &o.autos {
                    if self.cx.out.traits.is_auto(auto) {
                        self.push_goal(goal(auto, vec![x], node, None));
                    }
                }
                return;
            }
            let self_term = self.cx.out.traits.decls
                [self.cx.out.traits.of_def[&o.principal] as usize]
                .self_term;
            let mut template = vec![self_term];
            template.extend_from_slice(o.trait_targs());
            let apps = self.cx.closure_apps(o.principal, &o.regions, &template);
            let n = o.targs.len() - o.assoc.len();
            for (k, &decl) in o.assoc.iter().enumerate() {
                let value = o.targs[n + k];
                let owner =
                    self.cx.out.traits.decls[self.cx.out.traits.assoc_of[&decl] as usize].def;
                let Some(app) = apps.iter().find(|a| a.def == owner).copied() else {
                    continue;
                };
                let mut goal: Vec<T> = vec![x];
                goal.extend(
                    self.cx.out.types.list(app.targs)[1..]
                        .iter()
                        .map(|&t| T::canon(t)),
                );
                goal.push(T::canon(value));
                self.push_equality(decl, app.args, &goal, node, (false, value));
            }
        }
        for auto in o.autos {
            if self.cx.out.traits.is_auto(auto) {
                self.push_goal(goal(auto, vec![x], node, None));
            }
        }
    }

    /// An object `x` coerced to object `y` of another shape at `node`:
    /// `y`'s principal is in `x`'s closure at the same arguments, its
    /// equalities agree with `x`'s and its auto traits are `x`'s.
    pub(super) fn object_upcast(&mut self, node: NodeId, x: TyId, y: TyId) -> TResult<()> {
        let types = &mut self.cx.out.types;
        let (Some(a), Some(b)) = (open_object(types, x), open_object(types, y)) else {
            return Ok(());
        };
        let none = crate::names::NONE;
        let refs = self.object_bounds(x, false);
        for auto in &b.autos {
            if !a.autos.contains(auto) && !refs.iter().any(|r| r.def == *auto) {
                return Err(self.error(node, super::solve::UNPROVED));
            }
        }
        if b.principal == none {
            return Ok(());
        }
        let found = refs
            .iter()
            .filter(|r| r.def == b.principal)
            .copied()
            .collect::<Vec<_>>();
        if found.is_empty() {
            return Err(self.no_upcast(node, x, b.principal));
        }
        let want = b.trait_targs().to_vec();
        let matched = found.into_iter().find(|r| {
            let have = self.cx.out.types.list(r.targs)[1..].to_vec();
            have.len() == want.len()
                && have
                    .iter()
                    .zip(&want)
                    .all(|(&p, &q)| self.same_shape(T::canon(p), T::canon(q)))
        });
        if matched.is_none() {
            return Err(self.error(node, super::solve::UNPROVED));
        }
        let n = b.targs.len() - b.assoc.len();
        for (k, &decl) in b.assoc.iter().enumerate() {
            let value = b.targs[n + k];
            let have = refs.iter().find(|r| r.def == decl).map(|r| {
                *self
                    .cx
                    .out
                    .types
                    .list(r.targs)
                    .last()
                    .expect("an equality's value")
            });
            match have {
                Some(v) if self.same_shape(T::canon(v), T::canon(value)) => {}
                _ => return Err(self.error(node, super::INCOMPATIBLE)),
            }
        }
        Ok(())
    }

    /// Object `x`, whose closure does not apply `principal`, coerced at
    /// `node` to an object of it.
    pub(super) fn no_upcast(&mut self, node: NodeId, x: TyId, principal: u32) -> TypeError {
        let impls = self.goal_candidates(principal, Some(T::canon(x)));
        let types = &mut self.cx.out.types;
        let named = open_object(types, x).is_some_and(|a| a.principal != crate::names::NONE);
        self.error(
            node,
            if named && !impls.is_empty() {
                UPCAST
            } else {
                super::solve::UNPROVED
            },
        )
    }

    /// The object candidate of goal `trait_def` over `targs` whose `Self`
    /// is an object type (rustc's `ObjectCandidate`): one of its auto
    /// traits, or an application of its closure the goal unifies with
    /// (committed when `commit`).
    pub(super) fn object_candidate(
        &mut self,
        trait_def: u32,
        targs: &[T],
        commit: Option<Commit>,
    ) -> Option<Outcome> {
        let Some(s) = self.known_object(*targs.first()?) else {
            return self
                .pending_object_meets(trait_def, targs, commit.is_some())
                .then_some(Outcome::Proved);
        };
        let o = open_object(&mut self.cx.out.types, s)?;
        if o.autos.contains(&trait_def) {
            return Some(Outcome::Proved);
        }
        let refs = self.object_bounds(s, false);
        let mut hit: Option<usize> = None;
        for (at, r) in refs.iter().enumerate().filter(|(_, r)| r.def == trait_def) {
            self.inf.probe();
            let ok = self.unify_list(r.targs, targs);
            self.inf.rollback();
            if !ok {
                continue;
            }
            // A supertrait applied twice (`trait B: A<u16> + A<u32>`) whose
            // applications the goal does not tell apart yet is ambiguous.
            if let Some(h) = hit {
                let types = &self.cx.out.types;
                let (x, y) = (types.list(refs[h].targs), types.list(r.targs));
                if !x
                    .iter()
                    .zip(y)
                    .all(|(&l, &r)| super::assoc::same_erased(types, l, r))
                {
                    return Some(Outcome::Ambiguous);
                }
                continue;
            }
            hit = Some(at);
        }
        let at = hit?;
        if let Some(c) = commit {
            self.unify_list(refs[at].targs, targs);
            if self.cx.semantics && !self.inf.probing() {
                let env = self.cx.out.object_refs_in(s, true)[at];
                self.object_assumption_regions(c, targs, env);
            }
            // What the object owes its trait's declared bounds
            // ([`super::objbounds`]); the semantic views keep the
            // reference's goals.
            if !self.cx.semantics
                && !self.inf.probing()
                && self.cx.k.callable_kind(o.principal).is_none()
                && self.object_member_bounds(c.node, s, trait_def) == Outcome::Failed
            {
                return Some(Outcome::Failed);
            }
        }
        Some(Outcome::Proved)
    }

    /// [`Cx::object_bounds`] under the body's assumptions.
    pub(super) fn object_bounds(&mut self, ty: TyId, local: bool) -> Rc<[TraitRef]> {
        let refs = self.cx.out.object_refs_in(ty, local);
        if self.cx.semantics || !names_projection(&self.cx.out.types, &refs) {
            return refs;
        }
        let env = self.env();
        self.cx.object_bounds(ty, local, &env)
    }

    /// The semantic view of committed goal `c` over `targs` met by an
    /// object's application `env` (environment form, its binder's
    /// lifetimes own regions): a quantified goal is proved under its
    /// binder by the application's instance, a goal met by a quantified
    /// object instantiates the object's binder, and one met by a plain
    /// object takes its lifetime arguments (the opaque bound's rules,
    /// [`Body::opaque_assumption_regions`]; `static-membership`,
    /// `quantified-static-only`).
    fn object_assumption_regions(&mut self, c: Commit, targs: &[T], env: TraitRef) {
        let count = super::quantified::local_count(&self.cx.out.types, &env);
        if self.goal_proof_due(c.binder) {
            self.counted_goal_proof(c, targs, (env, count));
            return;
        }
        if count > 0 {
            self.quantified_use_regions(c, env, Some(count));
            return;
        }
        let Some(goal) = c.regions else {
            return;
        };
        let body = (self.file, self.root.index());
        let pairs: Vec<(u32, u32)> = self
            .cx
            .out
            .types
            .list(goal)
            .iter()
            .copied()
            .zip(self.cx.out.types.list(env.args).iter().copied())
            .collect();
        for (g, a) in pairs {
            let (gr, ar) = (Region::from_raw(g), Region::from_raw(a));
            if g != a && gr.as_bound().is_none() && ar.as_bound().is_none() {
                match &mut self.sem.proofs.goal {
                    Some(proof) => proof.relate((gr, ar)),
                    None => self.push_region(super::RegionRecord::Equal {
                        body,
                        left: g,
                        right: a,
                    }),
                }
            }
        }
    }
}

pub(super) fn goal(def: u32, targs: Vec<T>, node: NodeId, regions: Option<List>) -> Goal {
    Goal {
        def,
        targs: targs.into(),
        node,
        regions,
        serial: 0,
        group: 0,
        binder: 0,
        elaborated: false,
    }
}
