//! Region-keeping normal forms of body annotations (PA20, lowir).
//!
//! A `let` annotation's projections are inference variables the body
//! normalizes with regions erased (selection matches up to regions), so
//! its node type loses what the selected impls say of its regions:
//! `for<'a> fn(<W<u8> as A<'a>>::Out)` reads `for<'a> fn(&'static u8)`,
//! and `<W<_> as Q<'a, _>>::Out` under `for<'a>` hides that `impl
//! Q<'static, u16>` makes `'a` `'static`. Once the body's types resolve,
//! the written type is rebuilt (its projections over their resolved
//! arguments, an inferred `_` with fresh regions, as rustc's user type
//! takes them) and normalized keeping regions
//! ([`super::Typed::region_definition`]), collecting the region
//! equations its selections meet ([`super::Typed::region_eqs`]) under the
//! annotation's function pointer binders. PA15 relates the annotation
//! through that type and requires the equations at the projection: a
//! bound region of an enclosing pointer is a placeholder, so `'a ==
//! 'static` fails (`inferred-parents/direct-static`). An inferred `_` a
//! selection fills with such a bound region cannot name it (`incompatible
//! types`, `partial-projection-selection/cannot-capture-local-slot`).

use super::body::Body;
use super::infer::{Shape, T};
use super::traits::TraitRef;
use super::ty::{List, Region, TyId, TyKind, Types};
use super::{Cx, INCOMPATIBLE, TResult};
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;

/// The first region variable standing for an impl lifetime its header
/// does not name ([`Cx::annotation_impl_needs`]); body regions number far
/// fewer.
const UNBOUND: u32 = 0x3fff_0000;

/// A region an annotation's selections relate ([`AnnotationNorm::needs`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeedRegion {
    /// A region of the annotation's own frame: an owner lifetime
    /// `bound(0, i)`, `'static` or a body region.
    Free(Region),
    /// Bound region `index` of the function pointer `level` binders deep
    /// (0 the outermost) above the annotation's projection `group`.
    Placeholder { group: u32, level: u32, index: u32 },
}

/// A `let` annotation's region-keeping normal form
/// ([`super::Typed::annotation_norms`]).
#[derive(Clone, Debug)]
pub struct AnnotationNorm {
    pub ty: TyId,
    /// The region equations `(a, b, node)` its selections meet, blamed at
    /// the written projection (an alias's at the annotation).
    pub needs: Vec<(NeedRegion, NeedRegion, u32)>,
    /// How many of [`Self::needs`], listed first, are a closed projection's
    /// written under a fn pointer: the projection's own lifetime
    /// requirement (the reference's message for it, checked before the
    /// annotation's other equations).
    pub projected: u32,
    /// The region variables `(id, index)` standing for the body's
    /// universal alias of the function's lifetime `index` in an open
    /// projection's goal.
    pub aliased: Vec<(u32, u32)>,
}

/// One annotation's rebuilding: its projections' variables (by local
/// shape word) with their pending index, the shapes rebuilt, the written
/// node of each rebuilt projection, and the region ids an inferred `_`
/// took.
#[derive(Default)]
struct Build {
    vars: FxMap<u32, u32>,
    memo: FxMap<u32, TyId>,
    blames: FxMap<TyId, u32>,
    holes: Vec<u32>,
    /// The rebuilt projections whose written inputs hold an inferred `_`.
    open: FxMap<TyId, ()>,
}

/// The keeping walk's position: the assumptions, the function binders
/// above the type walked, the projection count so far, the annotation's
/// node, and the equations met.
struct Keep<'e> {
    env: &'e [TraitRef],
    file: u32,
    depth: u32,
    group: u32,
    node: u32,
    needs: Vec<(NeedRegion, NeedRegion, u32)>,
    /// The needs of closed projections written under a fn pointer
    /// ([`AnnotationNorm::projected`]).
    projected: Vec<(NeedRegion, NeedRegion, u32)>,
    aliases: Vec<(u32, u32)>,
}

impl Keep<'_> {
    /// `r` met `depth` binders below the annotation's root.
    fn need(&self, r: Region) -> NeedRegion {
        match r.as_bound() {
            Some((d, index)) if d < self.depth => NeedRegion::Placeholder {
                group: self.group,
                level: self.depth - 1 - d,
                index,
            },
            Some((d, index)) => NeedRegion::Free(Region::bound(d - self.depth, index)),
            None => NeedRegion::Free(r),
        }
    }
}

impl Body<'_, '_> {
    /// Records `let` annotation `node`, lowered to `t`, whose lowering
    /// pushed the pending projections from `first` (lowir only).
    pub(super) fn record_user_type(&mut self, node: NodeId, t: T, first: u32) {
        let end = self.inf.projections.len() as u32;
        if !self.cx.semantics && end > first {
            self.user_types.push((node.index(), t, first, end));
        }
    }

    /// The recorded annotations' region-keeping normal forms, once the
    /// body's types resolve.
    pub(super) fn annotation_norms(&mut self) -> TResult<()> {
        if self.user_types.is_empty() {
            return Ok(());
        }
        let env = self.env();
        for (node, t, first, end) in std::mem::take(&mut self.user_types) {
            let mut b = Build::default();
            for at in first..end {
                b.vars.insert(self.inf.projections[at as usize].var.0, at);
            }
            let Some(user) = self.user_type(t, &mut b) else {
                continue;
            };
            let mut k = Keep {
                env: &env,
                file: self.file,
                depth: 0,
                group: 0,
                node,
                needs: Vec::new(),
                projected: Vec::new(),
                aliases: Vec::new(),
            };
            let ty = self.cx.keep_annotation(user, &mut k, &b);
            let projected = k.projected.len() as u32;
            let mut needs = std::mem::take(&mut k.projected);
            needs.append(&mut k.needs);
            // An inferred `_` cannot name a binder's region: equal to one
            // (required both ways). One way it may outlive it, as
            // `'static` (`impl<'a, T: 'a> A<'a> for W<T>` with `_ = &u8`).
            let hole = |r: NeedRegion| matches!(r, NeedRegion::Free(r) if r.as_var().is_some_and(|id| b.holes.contains(&id)));
            let bound = |r: NeedRegion| matches!(r, NeedRegion::Placeholder { .. });
            let both =
                |x: NeedRegion, y: NeedRegion| needs.iter().any(|&(p, q, _)| p == y && q == x);
            if needs
                .iter()
                .any(|&(x, y, _)| hole(x) && bound(y) && both(x, y))
            {
                return Err(self.error(NodeId::from_index(node), INCOMPATIBLE));
            }
            let key = crate::names::node_key(self.file, node);
            self.cx.out.annotation_norms.insert(
                key,
                AnnotationNorm {
                    ty,
                    needs,
                    projected,
                    aliased: k.aliases,
                },
            );
        }
        Ok(())
    }

    /// The written type `t` over the resolved body: a projection
    /// variable of the annotation is its projection, an inferred `_` its
    /// type with fresh regions.
    fn user_type(&mut self, t: T, b: &mut Build) -> Option<TyId> {
        if let Some(ty) = t.as_canon() {
            return Some(ty);
        }
        if let Some(&at) = b.vars.get(&t.0) {
            let p = self.inf.projections[at as usize].clone();
            let mut items = Vec::with_capacity(p.targs.len());
            for &a in &p.targs {
                items.push(self.user_type(a, b)?);
            }
            let targs = self.cx.out.types.intern_list(&items);
            let ty = self.cx.out.types.intern(TyKind::Projection {
                def: p.def,
                owner: p.owner,
                args: p.args,
                targs,
            });
            if p.node != NONE {
                b.blames.entry(ty).or_insert(p.node);
            }
            if p.targs.iter().any(|&a| self.holds_hole(a, b)) {
                b.open.insert(ty, ());
            }
            return Some(ty);
        }
        if let Some(&done) = b.memo.get(&t.0) {
            return Some(done);
        }
        let list = |this: &mut Self, b: &mut Build, range: (u32, u32)| -> Option<Vec<TyId>> {
            let items = this.inf.local_children(range);
            items.into_iter().map(|c| this.user_type(c, b)).collect()
        };
        let kind = match self.inf.local_shape(t)? {
            Shape::Var(_) => {
                let ty = self.resolve(t)?;
                let next = &mut self.cx.next_region;
                let holes = &mut b.holes;
                let mut fresh = |r: Region, depth: u32| match r.as_bound() {
                    Some((d, _)) if d < depth => r,
                    _ => {
                        holes.push(*next);
                        *next += 1;
                        Region::var(*next - 1)
                    }
                };
                let ty = map_regions(&mut self.cx.out.types, ty, 0, &mut fresh);
                b.memo.insert(t.0, ty);
                return Some(ty);
            }
            Shape::Tuple(start, end) => {
                let items = list(self, b, (start, end))?;
                let ty = self.cx.out.types.tuple(&items);
                b.memo.insert(t.0, ty);
                return Some(ty);
            }
            Shape::Array(elem, len) => TyKind::array(self.user_type(elem, b)?, len),
            Shape::ArrayN(elem, len) => {
                let elem = self.user_type(elem, b)?;
                let len = self.resolve(len)?;
                let ty = self.cx.out.types.array_of(elem, len);
                b.memo.insert(t.0, ty);
                return Some(ty);
            }
            Shape::Slice(elem) => TyKind::Slice(self.user_type(elem, b)?),
            Shape::Pattern(base, pat) => TyKind::Pattern {
                base: self.user_type(base, b)?,
                pat,
            },
            Shape::Pointer(mutable, pointee) => TyKind::Pointer {
                mutable,
                pointee: self.user_type(pointee, b)?,
            },
            Shape::Reference(mutable, region, referent) => TyKind::Reference {
                mutable,
                region,
                referent: self.user_type(referent, b)?,
            },
            Shape::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let params = list(self, b, params)?;
                let result = self.user_type(result, b)?;
                let ty = self
                    .cx
                    .out
                    .types
                    .function_abi(binders, &params, result, is_unsafe, c_abi);
                b.memo.insert(t.0, ty);
                return Some(ty);
            }
            Shape::Adt { def, args, targs } => {
                let targs = list(self, b, targs)?;
                TyKind::Adt {
                    def,
                    args,
                    targs: self.cx.out.types.intern_list(&targs),
                }
            }
            Shape::Len(_)
            | Shape::FnItem { .. }
            | Shape::Opaque { .. }
            | Shape::Closure { .. }
            | Shape::Dynamic { .. } => {
                return self.resolve(t);
            }
        };
        let ty = self.cx.out.types.intern(kind);
        b.memo.insert(t.0, ty);
        Some(ty)
    }
}

impl Cx<'_> {
    /// What the where-clauses of impl `imp`, selected by an annotation's
    /// projection under the goal's lifetimes and types, require of the
    /// annotation's regions under the body's assumptions (`U: B<'b>`
    /// from `U: B<'a>` makes `'a` and `'b` equal:
    /// `partial-projection-selection/caller-bound-other-lifetime`).
    fn annotation_impl_needs(
        &mut self,
        imp: u32,
        (bound, types): (&[Option<Region>], &[TyId]),
        k: &mut Keep<'_>,
        blame: u32,
    ) {
        let self_def = self.out.traits.impls[imp as usize].self_def;
        let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        // A lifetime the header does not name is any region (rustc's
        // fresh variable, `impl<'a, T: 'a> A for W<T>`): a stand-in no
        // body names, eliminated from what the proof requires.
        let count = (self.impl_lifetime_count(self_def) as usize).max(bound.len());
        let free = |at: usize| Region::var(UNBOUND + at as u32);
        let regions: Vec<Region> = (0..count)
            .map(|at| bound.get(at).copied().flatten().unwrap_or(free(at)))
            .collect();
        let saved = self.proofs.needs.replace(Vec::new());
        self.proofs.work = 0;
        let held = self.impl_holds(
            k.env,
            self_def,
            &params,
            (types, &regions),
            0,
            k.file,
            NodeId::from_index(k.node),
        );
        let needs = std::mem::replace(&mut self.proofs.needs, saved).unwrap_or_default();
        if !matches!(held, Ok(true)) {
            return;
        }
        let mut pairs: Vec<(Region, Region)> = needs
            .into_iter()
            .filter_map(|n| match (n.long, n.short) {
                (super::declregions::RNode::Region(a), super::declregions::RNode::Region(b)) => {
                    Some((a, b))
                }
                _ => None,
            })
            .collect();
        for u in (0..count)
            .filter(|&at| bound.get(at).copied().flatten().is_none())
            .map(free)
        {
            // `'x: 'u` and `'u: 'y` require `'x: 'y`.
            let (through, rest): (Vec<_>, Vec<_>) =
                pairs.into_iter().partition(|&(a, b)| a == u || b == u);
            pairs = rest;
            for &(x, _) in through.iter().filter(|p| p.1 == u && p.0 != u) {
                pairs.extend(
                    through
                        .iter()
                        .filter(|p| p.0 == u && p.1 != u)
                        .map(|&(_, y)| (x, y)),
                );
            }
        }
        for (a, b) in pairs {
            k.needs.push((k.need(a), k.need(b), blame));
        }
    }

    /// `ty` with each projection normalized keeping regions, the region
    /// equations its selection meets recorded in `k` at its written node
    /// (`blames`, else the annotation's).
    fn keep_annotation(&mut self, ty: TyId, k: &mut Keep<'_>, b: &Build) -> TyId {
        if !self.out.types.has_projections(ty) {
            return ty;
        }
        let list = |cx: &mut Self, k: &mut Keep<'_>, list: List| -> List {
            let items: Vec<TyId> = cx.out.types.list(list).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| cx.keep_annotation(t, k, b))
                .collect();
            cx.out.types.intern_list(&items)
        };
        let kind = match self.out.types.kind(ty) {
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                // Its arguments' projections first, each at its own binder
                // depth (`<W<for<'b> fn(<X as A<'b>>::Out)> as B>::Out`:
                // the inner selection's `'b` is the pointer's, not the
                // annotation's first lifetime).
                let nested = self
                    .out
                    .types
                    .list(targs)
                    .iter()
                    .any(|&t| self.out.types.has_projections(t));
                let inner = match nested {
                    true => {
                        let targs = list(self, k, targs);
                        self.out.types.intern(TyKind::Projection {
                            def,
                            owner,
                            args,
                            targs,
                        })
                    }
                    false => ty,
                };
                // A projection's equations are the written projection's, an
                // alias's the annotation's (`inferred-parents/
                // direct-static`). A closed one written under a fn pointer
                // is its own lifetime requirement, checked first
                // (`audit/review108/blame_*`: `fn(<X as A<'p>>::Out)` with
                // `impl A<'static> for X`).
                let open = b.open.contains_key(&ty);
                let written = b.blames.get(&ty).copied();
                let blame = written.unwrap_or(k.node);
                let projected = !open && k.depth > 0 && written.is_some();
                let start = k.needs.len();
                let (mut normal, mut eqs, mut impls) = self.keep_selection(inner, k.env);
                // An open projection whose impl's where-clauses relate its
                // regions to the body's assumptions names the body's
                // universal aliases in its goal (a coerced value meets
                // them first: `P<'b, _, U>`'s `x`, `caller-bound-other-
                // lifetime`); without such where-clauses the goal keeps
                // the function's lifetimes (`captured-outer-cannot-be-
                // static` blames the reified `g`).
                if open && self.selections_relate(&impls, k) {
                    let aliased = self.alias_goal(inner, k);
                    (normal, eqs, impls) = self.keep_selection(aliased, k.env);
                }
                for (a, b) in eqs {
                    let (a, b) = (k.need(a), k.need(b));
                    k.needs.push((a, b, blame));
                    k.needs.push((b, a, blame));
                }
                for (imp, regions, types) in impls {
                    self.annotation_impl_needs(imp, (&regions, &types), k, blame);
                }
                if projected {
                    let own: Vec<_> = k.needs.drain(start..).collect();
                    k.projected.extend(own);
                }
                k.group += 1;
                return normal;
            }
            TyKind::Tuple(items) => TyKind::Tuple(list(self, k, items)),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.keep_annotation(elem, k, b),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => {
                let elem = self.keep_annotation(elem, k, b);
                return self.out.types.array_of(elem, len);
            }
            TyKind::Slice(elem) => TyKind::Slice(self.keep_annotation(elem, k, b)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.keep_annotation(base, k, b),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.keep_annotation(pointee, k, b),
            },
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => TyKind::Reference {
                mutable,
                region,
                referent: self.keep_annotation(referent, k, b),
            },
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                k.depth += 1;
                let params = list(self, k, params);
                let result = self.keep_annotation(result, k, b);
                k.depth -= 1;
                TyKind::Function {
                    binders,
                    is_unsafe,
                    c_abi,
                    params,
                    result,
                }
            }
            TyKind::Adt { def, args, targs } => TyKind::Adt {
                def,
                args,
                targs: list(self, k, targs),
            },
            TyKind::Opaque { id, args, targs } => TyKind::Opaque {
                id,
                args,
                targs: list(self, k, targs),
            },
            TyKind::Closure { id, args, targs } => TyKind::Closure {
                id,
                args,
                targs: list(self, k, targs),
            },
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                k.depth += 1;
                let targs = list(self, k, targs);
                k.depth -= 1;
                TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region,
                }
            }
            TyKind::FnItem { .. }
            | TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => return ty,
        };
        self.out.types.intern(kind)
    }
}

/// A selection's impl, its lifetimes and its types
/// ([`super::Typed::region_impls`]).
type Selected = (u32, Vec<Option<Region>>, Vec<TyId>);

impl Cx<'_> {
    /// Projection `ty`'s region-keeping normal form, the region equations
    /// its selections meet and the impls they select.
    fn keep_selection(
        &mut self,
        ty: TyId,
        env: &[TraitRef],
    ) -> (TyId, Vec<(Region, Region)>, Vec<Selected>) {
        let outer = self.out.region_eqs.replace(Vec::new());
        let outer_impls = std::mem::take(&mut self.out.region_impls);
        let normal = self.normalize_keeping(ty, env);
        let eqs = std::mem::replace(&mut self.out.region_eqs, outer).unwrap_or_default();
        let impls = std::mem::replace(&mut self.out.region_impls, outer_impls);
        (normal, eqs, impls)
    }

    /// Whether the where-clauses of the impls `impls` select relate
    /// regions under the body's assumptions.
    fn selections_relate(&mut self, impls: &[Selected], k: &mut Keep<'_>) -> bool {
        let len = k.needs.len();
        for (imp, regions, types) in impls {
            self.annotation_impl_needs(*imp, (regions, types), k, NONE);
        }
        let relate = k.needs.len() > len;
        k.needs.truncate(len);
        relate
    }

    /// Projection `ty` with each lifetime of the annotation's owner
    /// replaced by the variable standing for its universal alias.
    fn alias_goal(&mut self, ty: TyId, k: &mut Keep<'_>) -> TyId {
        let base = k.depth;
        let next = &mut self.next_region;
        let aliases = &mut k.aliases;
        map_regions(
            &mut self.out.types,
            ty,
            0,
            &mut |r, depth| match r.as_bound() {
                Some((d, index)) if d == depth + base => {
                    let id = match aliases.iter().find(|&&(_, i)| i == index) {
                        Some(&(id, _)) => id,
                        None => {
                            *next += 1;
                            aliases.push((*next - 1, index));
                            *next - 1
                        }
                    };
                    Region::var(id)
                }
                _ => r,
            },
        )
    }
}

impl Body<'_, '_> {
    /// Whether local type `t` holds an inferred `_` (a variable other
    /// than a projection's), as written.
    fn holds_hole(&self, t: T, b: &Build) -> bool {
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            if b.vars.contains_key(&t.0) {
                continue;
            }
            let Some(shape) = self.inf.local_shape(t) else {
                continue;
            };
            match shape {
                Shape::Var(_) => return true,
                Shape::Tuple(start, end) => stack.extend(self.inf.local_children((start, end))),
                Shape::Adt { targs, .. } | Shape::Dynamic { targs, .. } => {
                    stack.extend(self.inf.local_children(targs))
                }
                Shape::Function { params, result, .. } => {
                    stack.extend(self.inf.local_children(params));
                    stack.push(result);
                }
                Shape::Array(elem, _)
                | Shape::ArrayN(elem, _)
                | Shape::Slice(elem)
                | Shape::Pointer(_, elem)
                | Shape::Reference(_, _, elem)
                | Shape::Pattern(elem, _) => stack.push(elem),
                Shape::Len(_)
                | Shape::FnItem { .. }
                | Shape::Opaque { .. }
                | Shape::Closure { .. } => {}
            }
        }
        false
    }
}

/// `ty` with each region `f` maps (given its depth below `ty`'s function
/// binders).
fn map_regions(
    types: &mut Types,
    ty: TyId,
    depth: u32,
    f: &mut dyn FnMut(Region, u32) -> Region,
) -> TyId {
    if !types.has_regions(ty) {
        return ty;
    }
    let kind = match types.kind(ty) {
        TyKind::Tuple(items) => TyKind::Tuple(map_list(types, items, depth, f)),
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => TyKind::Array {
            elem: map_regions(types, elem, depth, f),
            len_lo,
            len_hi,
        },
        TyKind::ArrayN { elem, len } => TyKind::ArrayN {
            elem: map_regions(types, elem, depth, f),
            len,
        },
        TyKind::Slice(elem) => TyKind::Slice(map_regions(types, elem, depth, f)),
        TyKind::Pattern { base, pat } => TyKind::Pattern {
            base: map_regions(types, base, depth, f),
            pat,
        },
        TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
            mutable,
            pointee: map_regions(types, pointee, depth, f),
        },
        TyKind::Reference {
            mutable,
            region,
            referent,
        } => {
            let region = f(region, depth);
            TyKind::Reference {
                mutable,
                region,
                referent: map_regions(types, referent, depth, f),
            }
        }
        TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } => {
            let params = map_list(types, params, depth + 1, f);
            let result = map_regions(types, result, depth + 1, f);
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            }
        }
        TyKind::Adt { def, args, targs } => {
            let args = map_raws(types, args, depth, f);
            TyKind::Adt {
                def,
                args,
                targs: map_list(types, targs, depth, f),
            }
        }
        TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } => {
            let args = map_raws(types, args, depth, f);
            TyKind::Projection {
                def,
                owner,
                args,
                targs: map_list(types, targs, depth, f),
            }
        }
        _ => return ty,
    };
    types.intern(kind)
}

fn map_list(
    types: &mut Types,
    list: List,
    depth: u32,
    f: &mut dyn FnMut(Region, u32) -> Region,
) -> List {
    let items: Vec<TyId> = types.list(list).to_vec();
    let items: Vec<TyId> = items
        .into_iter()
        .map(|t| map_regions(types, t, depth, f))
        .collect();
    types.intern_list(&items)
}

fn map_raws(
    types: &mut Types,
    list: List,
    depth: u32,
    f: &mut dyn FnMut(Region, u32) -> Region,
) -> List {
    let items: Vec<u32> = types
        .list(list)
        .iter()
        .map(|&r| f(Region::from_raw(r), depth).raw())
        .collect();
    types.intern_list(&items)
}
