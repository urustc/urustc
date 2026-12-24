//! Declaration lifetime requirements: the outlives requirements a
//! declaration's trait obligations carry, proved from the declaring
//! item's outlives assumptions.
//!
//! Declaration proofs ([`super::declproof`]) match up to regions; while
//! an owner's uses and predicates are checked they record what the match
//! requires of regions: an assumption's regions equal the goal's, an
//! impl's lifetime parameters take the goal's regions (each use of one
//! equal) and its outlives predicates hold under them. A trait argument
//! must also meet the trait's own outlives predicates and be well formed
//! (`T: A<&'a U>` needs `U: 'a`). The requirements hold when the owner's
//! assumptions imply them: its explicit outlives predicates (an
//! aggregate's include the inferred ones; a member's include its impl's
//! or trait's) and the implied bounds of its signature and impl header.
//! A requirement naming a region bound inside a function pointer never
//! fails; an impl lifetime the goal does not determine relates what it
//! outlives to what outlives it.

use std::borrow::Cow;

use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind, Types};
use super::{Cx, Predicate, Subject, TResult};
use crate::names::{DefKind, FxMap, FxSet, NONE};
use crate::short::Short;
use crate::syntax::{ItemKind, Kind, ListId, NodeId};

pub const ARGUMENT_LIFETIME: &str = "trait argument lifetime requirement is not satisfied: required lifetime does not outlive its target";
pub(super) const IMPL_LIFETIME: &str = "trait implementation lifetime requirement is not satisfied: required lifetime does not outlive its target";

/// A node of an owner's outlives relation: a region or a type parameter
/// (its term).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RNode {
    Region(Region),
    Param(TyId),
    /// A closure's or an opaque type, at a use: only the region walk of
    /// its body knows what such a type's values hold.
    Held(TyId),
}

/// A use's requirement only an impl header's normal forms give (its
/// written application named closed projections): the use's caller must
/// prove the header's lifetime alias equations
/// (`projected-caller-lifetime-debt`).
pub const ALIAS_EQUATIONS: &str = "source caller inputs do not prove its lifetime alias equations";
/// A use's trait selection whose impl's callable condition fails for a
/// function item subject (the reference: blamed at the body block).
pub const CLOSED_DISPATCH: &str = "closed dispatch lifetime requirement is not satisfied: required lifetime does not outlive its target";
/// [`super::Typed::use_needs`] kinds: a plain need, a header alias
/// equation ([`ALIAS_EQUATIONS`]), a closed dispatch condition
/// ([`CLOSED_DISPATCH`]).
pub const NEED_PLAIN: u8 = 0;
pub const NEED_ALIAS: u8 = 1;
pub const NEED_CLOSED: u8 = 2;
/// A need required at the use itself, not the body block: a library
/// comparison over one type relates its operands' regions there
/// ([`SAME_TYPE`]).
pub const NEED_USE: u8 = 3;
/// A need of an auto trait's selection, blamed at the argument that gives
/// the type even when an aggregate's region is needed ([`AUTO_TRAIT`]).
pub const NEED_AUTO: u8 = 4;
/// A need of a quantified bound (`for<'a> T: A<'a>`), blamed at the
/// argument whose formal names the parameter ([`QUANTIFIED_BOUND`]).
pub const NEED_QUANTIFIED: u8 = 5;
/// The site marker of [`NEED_QUANTIFIED`] needs (never reported as a
/// message).
pub const QUANTIFIED_BOUND: &str = "quantified bound selection";
/// The site marker of [`NEED_AUTO`] needs (never reported as a message).
pub const AUTO_TRAIT: &str = "auto trait selection";
/// A need an associated equality of a use gives: at the use, and the
/// caller's lifetimes an assumed equality names are its own.
pub const NEED_PREMISE: u8 = 6;
/// A lifetime of the caller's a qualified path writes for its trait: at
/// the path, met after what flows into the call.
pub const NEED_WRITTEN: u8 = 7;
/// A need of a selected implementation's own outlives predicate
/// (`impl<T: 'static> Tr for T`), which a use of the trait's member meets
/// itself ([`IMPL_OUTLIVES`]).
pub const NEED_IMPL: u8 = 8;
/// The site marker of [`NEED_IMPL`] needs (never reported).
pub const IMPL_OUTLIVES: &str = "implementation outlives predicate";
/// Set besides the kind of a need of the impl a trait member's use
/// selects that names a higher-ranked lifetime of its conditions.
pub const NEED_DISPATCH: u8 = 0x80;
/// The site marker of [`NEED_PREMISE`] needs (never reported).
pub const EQUATION: &str = "associated equality of a use";
/// The site marker of [`NEED_USE`] needs (never reported as a message).
pub const SAME_TYPE: &str = "library comparison operands of one type";

/// A recorded requirement `long: short` and the source its failure is
/// reported at.
#[derive(Clone, Copy, Debug)]
pub struct Need {
    pub long: RNode,
    pub short: RNode,
    pub file: u32,
    pub node: u32,
    pub message: &'static str,
    /// A family application's lifetime contract at a use, which the
    /// reference checks after every declaration's other needs and every
    /// owner's other needs ([`Cx::check_trait_uses`]).
    pub deferred: bool,
}

/// An owner's outlives assumptions: `long → short` edges over dense
/// node numbers.
#[derive(Default)]
pub struct RegionEnv {
    index: FxMap<RNode, u32>,
    edges: Vec<Vec<u32>>,
    /// Per node, the search that last reached it.
    seen: Vec<u32>,
    search: u32,
}

impl RegionEnv {
    fn number(&mut self, n: RNode) -> u32 {
        let next = self.edges.len() as u32;
        let at = *self.index.entry(n).or_insert(next);
        if at == next {
            self.edges.push(Vec::new());
            self.seen.push(0);
        }
        at
    }

    /// Assumes `long: short`. A quantified predicate's own region is no
    /// assumption's ([`assumed_pairs`] states what its predicate assumes).
    pub(super) fn add(&mut self, long: RNode, short: RNode) {
        if long != short && !local_node(long) && !local_node(short) {
            let (l, s) = (self.number(long), self.number(short));
            self.edges[l as usize].push(s);
        }
    }

    /// Whether `long: short` follows: equal regions, `'static`, an
    /// undetermined region, or a chain of assumptions (through
    /// `'static`, which outlives every region). A quantified predicate's
    /// own region is a placeholder that only itself and what outlives
    /// `'static` outlive (rustc instantiates the binder with
    /// placeholders).
    pub fn holds(&mut self, long: RNode, short: RNode) -> bool {
        let unknown = |n: RNode| match n {
            RNode::Region(r) => r.as_var().is_some(),
            RNode::Param(_) => false,
            RNode::Held(_) => true,
        };
        if long == short || long == RNode::Region(Region::STATIC) || unknown(long) || unknown(short)
        {
            return true;
        }
        if local_node(short) {
            return self.holds(long, RNode::Region(Region::STATIC));
        }
        let Some(&from) = self.index.get(&long) else {
            return false;
        };
        let target = self.index.get(&short).copied();
        let stat = self.index.get(&RNode::Region(Region::STATIC)).copied();
        self.search += 1;
        let search = self.search;
        let mut stack = vec![from];
        self.seen[from as usize] = search;
        while let Some(n) = stack.pop() {
            for &next in &self.edges[n as usize] {
                if Some(next) == target || Some(next) == stat {
                    return true;
                }
                if self.seen[next as usize] != search {
                    self.seen[next as usize] = search;
                    stack.push(next);
                }
            }
        }
        false
    }
}

/// Whether `n` is an existential region of a proof, an implementation's
/// lifetime that its header does not name.
pub(super) fn existential(n: RNode) -> bool {
    let own = |v: u32| v > super::quantified::EXISTENTIAL;
    matches!(n, RNode::Region(r) if r.as_var().is_some_and(own))
}

/// `needs` with what they require through the existential regions of their
/// proofs: `T: 'x` and `'x: 'static` require `T: 'static` (`impl<'x, T: 'x>
/// A for W<T> where 'x: 'static`). An existential's own needs hold.
pub(super) fn chained(needs: &[Need]) -> Cow<'_, [Need]> {
    let enters = |n: &Need| existential(n.short) && !existential(n.long);
    if !needs.iter().any(enters) {
        return Cow::Borrowed(needs);
    }
    let mut below: FxMap<RNode, Vec<RNode>> = FxMap::default();
    for n in needs.iter().filter(|n| existential(n.long)) {
        below.entry(n.long).or_default().push(n.short);
    }
    let mut all = Vec::with_capacity(needs.len());
    for n in needs {
        all.push(*n);
        if !enters(n) {
            continue;
        }
        let mut seen = FxSet::from_iter([n.short]);
        let mut open = vec![n.short];
        while let Some(through) = open.pop() {
            for &short in below.get(&through).into_iter().flatten() {
                if !seen.insert(short) {
                    continue;
                }
                match existential(short) {
                    true => open.push(short),
                    false => all.push(Need { short, ..*n }),
                }
            }
        }
    }
    Cow::Owned(all)
}

/// Whether `n` is a quantified predicate's own region.
pub(super) fn local_node(n: RNode) -> bool {
    matches!(n, RNode::Region(r) if super::quantified::is_local(r))
}

/// Pushes what outlives predicate `subject: bound` assumes as an owner's
/// where-clause: its components, except that a quantified predicate's
/// own bound (`for<'a> P: 'a`) makes a parameter or projection `P`
/// outlive every region and assumes nothing of another subject (rustc
/// elaborates no bound-region outlives clause and reads environment
/// bounds by their exact subject, `param_or_placeholder_bound`).
pub(super) fn assumed_pairs(
    types: &Types,
    subject: Subject,
    bound: Region,
    out: &mut Vec<(RNode, RNode)>,
) {
    match subject {
        _ if !super::quantified::is_local(bound) => match subject {
            Subject::Region(r) => out.push((RNode::Region(r), RNode::Region(bound))),
            Subject::Type(t) => components(types, t, 0, RNode::Region(bound), out),
        },
        Subject::Type(t)
            if matches!(
                types.kind(t),
                TyKind::Param { .. } | TyKind::Projection { .. }
            ) =>
        {
            out.push((RNode::Param(t), RNode::Region(Region::STATIC)));
        }
        _ => {}
    }
}

/// `r` as the owner's region when it is free `depth` function binders
/// down (`None` when one of those binders binds it).
pub(super) fn free(r: Region, depth: u32) -> Option<Region> {
    match r.as_bound() {
        Some((d, _)) if d < depth => None,
        Some((d, index)) => Some(Region::bound(d - depth, index)),
        None => Some(r),
    }
}

/// Pushes `(component, bound)` for each free region and type parameter
/// of `ty` (`depth` binders down): what `ty: bound` requires.
pub(super) fn components(
    types: &Types,
    ty: TyId,
    depth: u32,
    bound: RNode,
    out: &mut Vec<(RNode, RNode)>,
) {
    components_at(types, ty, (depth, false), bound, out);
}

/// [`components`], and, at a use whose requirements its body's region
/// walk replays (`at_use`), each closure's or opaque type outside
/// function binders ([`RNode::Held`]).
pub(super) fn components_at(
    types: &Types,
    ty: TyId,
    (depth, at_use): (u32, bool),
    bound: RNode,
    out: &mut Vec<(RNode, RNode)>,
) {
    let mut stack = vec![(ty, depth)];
    while let Some((ty, depth)) = stack.pop() {
        match types.kind(ty) {
            TyKind::Closure { .. } | TyKind::Opaque { .. } if at_use && depth == 0 => {
                out.push((RNode::Held(ty), bound));
            }
            TyKind::Reference {
                region, referent, ..
            } => {
                if let Some(r) = free(region, depth) {
                    out.push((RNode::Region(r), bound));
                }
                stack.push((referent, depth));
            }
            TyKind::Adt { args, targs, .. } => {
                for &raw in types.list(args) {
                    if let Some(r) = free(Region::from_raw(raw), depth) {
                        out.push((RNode::Region(r), bound));
                    }
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push((elem, depth))
            }
            TyKind::Pointer { pointee, .. } => stack.push((pointee, depth)),
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&t| (t, depth + 1)));
                stack.push((result, depth + 1));
            }
            TyKind::Param { .. } => out.push((RNode::Param(ty), bound)),
            // A projection is a node of its own ([`Cx::alias_outlives`]
            // decides what its environment does not state), inside
            // function binders where it names no lifetime.
            TyKind::Projection { .. } if depth == 0 || !types.has_regions(ty) => {
                out.push((RNode::Param(ty), bound));
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let inner = depth + types.object_level(types.list(shape));
                let named = types.list(args).iter().map(|&raw| (raw, inner));
                for (raw, depth) in std::iter::once((region.raw(), depth)).chain(named) {
                    if let Some(r) = free(Region::from_raw(raw), depth) {
                        out.push((RNode::Region(r), bound));
                    }
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
            }
            _ => {}
        }
    }
}

impl Cx<'_> {
    /// Records `long: short` (when recording) at the current site.
    pub(super) fn need(&mut self, long: RNode, short: RNode) {
        let (file, node, message) = self.proofs.site;
        if let Some(needs) = self.proofs.needs.as_mut() {
            needs.push(Need {
                long,
                short,
                file,
                node,
                message,
                deferred: false,
            });
        }
    }

    /// Records a family application's lifetime contract `long: short`
    /// at the current site: at a use's projection its failure is
    /// deferred ([`Need::deferred`]).
    pub(super) fn need_family(&mut self, long: RNode, short: RNode) {
        let deferred = self.proofs.site.2 == super::assoc::LIFETIME;
        self.need(long, short);
        if let Some(n) = self.proofs.needs.as_mut().and_then(|n| n.last_mut()) {
            n.deferred = deferred;
        }
    }

    /// Records that regions `a` and `b` (`depth` binders down) are equal.
    pub(super) fn need_equal(&mut self, a: Region, b: Region, depth: u32) {
        if let (Some(a), Some(b)) = (free(a, depth), free(b, depth))
            && a != b
        {
            self.need(RNode::Region(a), RNode::Region(b));
            self.need(RNode::Region(b), RNode::Region(a));
        }
    }

    /// Relates `template` to `actual`, which match up to regions: a
    /// parameter of `params` binds `types` (a second use is equal to the
    /// first), a region `bound(0, k)` binds `regions[k]` when `regions`
    /// is given, and every other pair of regions is equal.
    pub(super) fn relate(
        &mut self,
        template: TyId,
        actual: TyId,
        params: &[u32],
        types: &mut [TyId],
        mut regions: Option<&mut [Option<Region>]>,
    ) {
        let mut pairs = Short::<_, 16>::of(&[(template, actual, 0u32)], (template, actual, 0u32));
        while let Some((a, b, depth)) = pairs.pop() {
            // The same type still binds the template's region slots: an
            // impl's `&'b u8` and an owner's `&'b u8` share one id
            // (`bound(0, k)` is positional), yet the slot takes the
            // owner's region.
            if a == b
                && !self.out.types.has_params(a)
                && (regions.is_none() || !self.out.types.has_regions(a))
            {
                continue;
            }
            match (self.out.types.kind(a), self.out.types.kind(b)) {
                (TyKind::Param { def, index } | TyKind::ConstParam { def, index, .. }, _)
                    if params.contains(&def) =>
                {
                    // A part inside function binders binds the parameter
                    // shifted out of them (`impl<T> A<T> for fn(T)` takes
                    // `T = &'a u8` from `fn(&'a u8)`); a parameter never
                    // captures a region those binders bind.
                    let b = match depth {
                        0 => b,
                        _ if !self.out.types.has_regions(b) => b,
                        _ => super::declproof::shift_out(&mut self.out.types, b, depth),
                    };
                    let slot = &mut types[index as usize];
                    if *slot == NONE {
                        *slot = b;
                    } else if *slot != b {
                        pairs.push((*slot, b, 0));
                    }
                }
                (
                    TyKind::Reference {
                        region: r,
                        referent: x,
                        ..
                    },
                    TyKind::Reference {
                        region: s,
                        referent: y,
                        ..
                    },
                ) => {
                    self.relate_region(r, s, depth, regions.as_deref_mut());
                    pairs.push((x, y, depth));
                }
                (
                    TyKind::Adt {
                        args: r, targs: x, ..
                    },
                    TyKind::Adt {
                        args: s, targs: y, ..
                    },
                ) => {
                    let rs: Vec<(u32, u32)> = self
                        .out
                        .types
                        .list(r)
                        .iter()
                        .copied()
                        .zip(self.out.types.list(s).iter().copied())
                        .collect();
                    for (p, q) in rs {
                        self.relate_region(
                            Region::from_raw(p),
                            Region::from_raw(q),
                            depth,
                            regions.as_deref_mut(),
                        );
                    }
                    let ts = self
                        .out
                        .types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(self.out.types.list(y).iter().copied());
                    pairs.extend(ts.map(|(p, q)| (p, q, depth)).collect::<Vec<_>>());
                }
                (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                    let ts = self
                        .out
                        .types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(self.out.types.list(y).iter().copied());
                    pairs.extend(ts.map(|(p, q)| (p, q, depth)).collect::<Vec<_>>());
                }
                // An opaque application's captures are equal as an
                // aggregate's arguments are (`s.iter().map(id)` of an
                // `async fn id(x: &String)`), and so is the environment of
                // a closure that names it.
                (
                    TyKind::Opaque {
                        id: i,
                        args: r,
                        targs: x,
                    },
                    TyKind::Opaque {
                        id: j,
                        args: s,
                        targs: y,
                    },
                )
                | (
                    TyKind::Closure {
                        id: i,
                        args: r,
                        targs: x,
                    },
                    TyKind::Closure {
                        id: j,
                        args: s,
                        targs: y,
                    },
                ) if i == j => {
                    let types = &self.out.types;
                    let rs: Vec<(u32, u32)> = (types.list(r).iter().copied())
                        .zip(types.list(s).iter().copied())
                        .collect();
                    let ts: Vec<(TyId, TyId, u32)> = (types.list(x).iter())
                        .zip(types.list(y))
                        .map(|(&p, &q)| (p, q, depth))
                        .collect();
                    for (p, q) in rs {
                        let (p, q) = (Region::from_raw(p), Region::from_raw(q));
                        self.relate_region(p, q, depth, regions.as_deref_mut());
                    }
                    pairs.extend(ts);
                }
                // An object's bound relates as an aggregate's lifetime
                // (`impl B for dyn A` is `dyn A + 'static`'s, so a `dyn
                // A + 'a` use needs `'a: 'static`), its arguments under
                // its binder.
                (
                    TyKind::Dynamic {
                        shape,
                        args: r,
                        targs: x,
                        region: p,
                    },
                    TyKind::Dynamic {
                        args: s,
                        targs: y,
                        region: q,
                        ..
                    },
                ) => {
                    self.relate_region(p, q, depth, regions.as_deref_mut());
                    let types = &self.out.types;
                    let inner = depth + types.object_level(types.list(shape));
                    let rs: Vec<(u32, u32)> = types
                        .list(r)
                        .iter()
                        .copied()
                        .zip(types.list(s).iter().copied())
                        .collect();
                    for (p, q) in rs {
                        self.relate_region(
                            Region::from_raw(p),
                            Region::from_raw(q),
                            inner,
                            regions.as_deref_mut(),
                        );
                    }
                    let ts = self
                        .out
                        .types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(self.out.types.list(y).iter().copied());
                    pairs.extend(ts.map(|(p, q)| (p, q, inner)).collect::<Vec<_>>());
                }
                // One family's applications relate by their own
                // arguments; the trait part is matched as the trait's.
                (
                    TyKind::Projection {
                        def,
                        args: r,
                        targs: x,
                        ..
                    },
                    TyKind::Projection {
                        def: e,
                        args: s,
                        targs: y,
                        ..
                    },
                ) if def == e && self.out.types.family_counts(def) != (0, 0) => {
                    let (nr, np) = self.out.types.family_split(def, r, x);
                    let rs: Vec<(u32, u32)> = self
                        .out
                        .types
                        .list(r)
                        .iter()
                        .copied()
                        .zip(self.out.types.list(s).iter().copied())
                        .skip(nr)
                        .collect();
                    for (p, q) in rs {
                        self.relate_region(
                            Region::from_raw(p),
                            Region::from_raw(q),
                            depth,
                            regions.as_deref_mut(),
                        );
                    }
                    let ts = self
                        .out
                        .types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(self.out.types.list(y).iter().copied())
                        .skip(np);
                    pairs.extend(ts.map(|(p, q)| (p, q, depth)).collect::<Vec<_>>());
                }
                (
                    TyKind::Array { elem: x, .. }
                    | TyKind::ArrayN { elem: x, .. }
                    | TyKind::Slice(x),
                    TyKind::Array { elem: y, .. }
                    | TyKind::ArrayN { elem: y, .. }
                    | TyKind::Slice(y),
                )
                | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. }) => {
                    pairs.push((x, y, depth))
                }
                (
                    TyKind::Function {
                        params: x,
                        result: r,
                        ..
                    },
                    TyKind::Function {
                        params: y,
                        result: s,
                        ..
                    },
                ) => {
                    let ts = self
                        .out
                        .types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(self.out.types.list(y).iter().copied());
                    pairs.extend(ts.map(|(p, q)| (p, q, depth + 1)).collect::<Vec<_>>());
                    pairs.push((r, s, depth + 1));
                }
                _ => {}
            }
        }
    }

    /// Relates template region `x` to `y` (`depth` binders down): with
    /// `slots`, `bound(0, k)` binds slot `k` (a second use is equal);
    /// otherwise the two are equal.
    pub(super) fn relate_region(
        &mut self,
        x: Region,
        y: Region,
        depth: u32,
        slots: Option<&mut [Option<Region>]>,
    ) {
        let slot = match (free(x, depth).and_then(Region::as_bound), slots) {
            (Some((0, k)), Some(slots)) if (k as usize) < slots.len() => &mut slots[k as usize],
            _ => return self.need_equal(x, y, depth),
        };
        match (*slot, free(y, depth)) {
            (None, Some(y)) => *slot = Some(y),
            (Some(prev), Some(y)) => self.need_equal(prev, y, 0),
            _ => {}
        }
    }

    /// Pushes the outlives pairs `ty`'s well-formedness needs (`depth`
    /// binders down): a reference's referent outlives its region, an
    /// aggregate's outlives predicates hold under its arguments, an
    /// object's binding requirements hold ([`Cx::object_binding_pairs`]).
    pub(super) fn wf_pairs(&mut self, ty: TyId, depth: u32, out: &mut Vec<(RNode, RNode)>) {
        self.wf_pairs_of(ty, depth, true, out)
    }

    /// [`Cx::wf_pairs`], without `families` those of a family
    /// application's contract.
    fn wf_pairs_of(&mut self, ty: TyId, depth: u32, families: bool, out: &mut Vec<(RNode, RNode)>) {
        let mut stack = vec![(ty, depth)];
        while let Some((ty, depth)) = stack.pop() {
            match self.out.types.kind(ty) {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    if let Some(r) = free(region, depth) {
                        components(&self.out.types, referent, depth, RNode::Region(r), out);
                    }
                    stack.push((referent, depth));
                }
                TyKind::Adt { def, args, targs } => {
                    let regions: Vec<Region> = self
                        .out
                        .types
                        .list(args)
                        .iter()
                        .map(|&raw| Region::from_raw(raw))
                        .collect();
                    let types: Vec<TyId> = self.out.types.list(targs).to_vec();
                    let preds: Vec<Predicate> = self.out.generics_of(def).1.to_vec();
                    self.predicate_pairs(&preds, &regions, &types, depth, out);
                    let inferred = self.field_outlives(def);
                    self.predicate_pairs(&inferred, &regions, &types, depth, out);
                    stack.extend(types.iter().map(|&t| (t, depth)));
                }
                TyKind::Tuple(items) => {
                    stack.extend(self.out.types.list(items).iter().map(|&t| (t, depth)))
                }
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    stack.push((elem, depth))
                }
                TyKind::Pointer { pointee, .. } => stack.push((pointee, depth)),
                TyKind::Function { params, result, .. } => {
                    stack.extend(self.out.types.list(params).iter().map(|&t| (t, depth + 1)));
                    stack.push((result, depth + 1));
                }
                // A family application implies its outlives contract
                // (rustc's implied bounds include an alias's
                // well-formedness predicates).
                TyKind::Projection {
                    def, args, targs, ..
                } => {
                    // Implied bounds read the normalized type (rustc): a
                    // family application an impl defines implies its
                    // definition's, not its contract (`erased-late-type`).
                    if let Some(outlives) = self
                        .out
                        .traits
                        .families
                        .get(&def)
                        .filter(|_| families)
                        .map(|f| f.outlives.clone())
                        && !outlives.is_empty()
                    {
                        let normal = self.normalize_in(ty, None);
                        if normal != ty {
                            stack.push((normal, depth));
                            continue;
                        }
                        let regions: Vec<Region> = self
                            .out
                            .types
                            .list(args)
                            .iter()
                            .map(|&raw| Region::from_raw(raw))
                            .collect();
                        let types: Vec<TyId> = self.out.types.list(targs).to_vec();
                        self.predicate_pairs(&outlives, &regions, &types, depth, out);
                    }
                    stack.extend(self.out.types.list(targs).iter().map(|&t| (t, depth)));
                }
                // An object's principal's supertrait bindings, and its
                // arguments'.
                TyKind::Dynamic { shape, targs, .. } => {
                    self.object_binding_pairs(ty, depth, out);
                    let types = &self.out.types;
                    let inner = depth + types.object_level(types.list(shape));
                    stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
                }
                _ => {}
            }
        }
    }

    /// The outlives predicates aggregate `def`'s field types imply of its
    /// parameters in its own terms (rustc's `inferred_outlives_of`: a
    /// field `&'a T` makes `T: 'a`), computed once. The aggregates its
    /// fields name are computed first, post-order on an explicit stack
    /// (a 100000-deep nesting costs no host stack); one reached again
    /// while open contributes nothing.
    pub(super) fn field_outlives(&mut self, def: u32) -> std::rc::Rc<Vec<Predicate>> {
        if let Some(p) = self.proofs.field_outlives.get(&def) {
            return p.clone();
        }
        let empty = std::rc::Rc::new(Vec::new());
        let mut stack: Vec<(u32, bool)> = vec![(def, false)];
        while let Some((d, expanded)) = stack.pop() {
            if expanded {
                let preds = std::rc::Rc::new(self.own_field_outlives(d));
                self.proofs.field_outlives.insert(d, preds);
                continue;
            }
            if self.proofs.field_outlives.contains_key(&d) {
                continue;
            }
            // Open: a recursive use reads this placeholder.
            self.proofs.field_outlives.insert(d, empty.clone());
            stack.push((d, true));
            for nested in self.field_aggregates(d) {
                if !self.proofs.field_outlives.contains_key(&nested) {
                    stack.push((nested, false));
                }
            }
        }
        self.proofs
            .field_outlives
            .get(&def)
            .cloned()
            .unwrap_or(empty)
    }

    /// The field types of aggregate `def`, in variant and field order.
    pub(super) fn field_types(&self, def: u32) -> Vec<TyId> {
        let Some(&adt) = self.out.records.of_def.get(&def) else {
            return Vec::new();
        };
        let a = self.out.records.adts[adt as usize];
        (a.first..a.first + a.count)
            .flat_map(|v| self.out.records.variant_fields(v).iter().map(|f| f.ty))
            .collect()
    }

    /// The aggregates aggregate `def`'s field types name.
    fn field_aggregates(&self, def: u32) -> Vec<u32> {
        let types = &self.out.types;
        let mut out = Vec::new();
        let mut stack = self.field_types(def);
        while let Some(ty) = stack.pop() {
            match types.kind(ty) {
                TyKind::Adt { def, targs, .. } => {
                    out.push(def);
                    stack.extend_from_slice(types.list(targs));
                }
                TyKind::Reference { referent: t, .. } | TyKind::Pointer { pointee: t, .. } => {
                    stack.push(t)
                }
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    stack.push(elem)
                }
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                _ => {}
            }
        }
        out
    }

    /// Aggregate `def`'s field outlives predicates once those of the
    /// aggregates its fields name are known.
    fn own_field_outlives(&mut self, def: u32) -> Vec<Predicate> {
        let mut pairs = Vec::new();
        // (A family application's contract is not inferred: rustc infers
        // only its trait's clauses, `struct S<'a, T: Q>(T::Out<'a>)` of
        // `type Out<'a> where Self: 'a` must state `T: 'a`.)
        for ty in self.field_types(def) {
            self.wf_pairs_of(ty, 0, false, &mut pairs);
        }
        let mut preds: Vec<Predicate> = Vec::new();
        let mut seen: FxMap<(RNode, RNode), ()> = FxMap::default();
        for (long, short) in pairs {
            let RNode::Region(bound) = short else {
                continue;
            };
            if seen.insert((long, short), ()).is_some() {
                continue;
            }
            let subject = match long {
                RNode::Region(r) => Subject::Region(r),
                RNode::Param(t) | RNode::Held(t) => Subject::Type(t),
            };
            preds.push(Predicate { subject, bound });
        }
        preds
    }

    /// Checks that each aggregate's field types are well formed (rustc's
    /// `check_type_defn`): an outlives requirement between its own
    /// parameters is inferred of it, one to outlive `'static` is not
    /// (`struct S<'a>(&'static &'a u8)`, rustc's E0491), so its explicit
    /// predicates must imply it. Reported at the aggregate. A subject
    /// its trait bounds may say more of (`T: Z` with `trait Z: 'static`,
    /// a projection) waits for the crate's traits and impls (`late`). A
    /// family application's contract is checked at its use.
    pub(super) fn check_field_lifetimes(&mut self, late: bool) -> TResult<()> {
        for at in 0..self.out.records.adts.len() {
            let a = self.out.records.adts[at];
            // Its provider checked an imported aggregate's.
            let TyKind::Adt { def, .. } = self.out.types.kind(a.ty) else {
                continue;
            };
            if a.node == NONE {
                continue;
            }
            let mut needs: Vec<(RNode, RNode)> = Vec::new();
            for ty in self.field_types(def) {
                self.wf_pairs_of(ty, 0, false, &mut needs);
            }
            needs.retain(|&(long, short)| {
                (short == RNode::Region(Region::STATIC) || local_node(short))
                    && late == self.trait_bounded(def, long)
            });
            if needs.is_empty() {
                continue;
            }
            // What its trait bounds say of their subjects (`T: Z` with
            // `trait Z: 'static`).
            let mut implied = Vec::new();
            for p in self.implied_outlives(def) {
                assumed_pairs(&self.out.types, p.subject, p.bound, &mut implied);
            }
            if !self.pairs_hold(def, &implied, &needs) {
                let node = NodeId::from_index(a.node);
                return Err(self.error(a.file, node, super::quantified::REQUIRED));
            }
        }
        Ok(())
    }

    /// Whether trait bounds may decide what `subject` outlives: a
    /// projection's, or a parameter's of aggregate `owner` that writes
    /// bounds.
    fn trait_bounded(&self, owner: u32, subject: RNode) -> bool {
        let RNode::Param(subject) = subject else {
            return false;
        };
        let (file, _, item) = self.item_of(owner);
        let ast = &self.k.files[file as usize].ast;
        let written = |&raw: &u32| match ast.node(NodeId::from_index(raw)).kind {
            Kind::Generic(generic) => ast.generic(generic).bounds != ListId::EMPTY,
            _ => false,
        };
        !matches!(self.out.types.kind(subject), TyKind::Param { .. })
            || item.where_clause != ListId::EMPTY
            || ast.list(item.generics).iter().any(written)
    }

    /// Pushes the pairs of outlives predicates `preds` under `regions`
    /// and `types` (`depth` binders down).
    pub(super) fn predicate_pairs(
        &mut self,
        preds: &[Predicate],
        regions: &[Region],
        types: &[TyId],
        depth: u32,
        out: &mut Vec<(RNode, RNode)>,
    ) {
        let region = |r: Region| match r.as_bound() {
            Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        for p in preds {
            let Some(bound) = free(region(p.bound), depth) else {
                continue;
            };
            match p.subject {
                Subject::Region(r) => {
                    if let Some(r) = free(region(r), depth) {
                        out.push((RNode::Region(r), RNode::Region(bound)));
                    }
                }
                Subject::Type(t) => {
                    let s = Subst {
                        regions: Some(regions),
                        types,
                    };
                    let t = self.out.types.subst(t, s);
                    let at = (depth, self.out.marks_values);
                    components_at(&self.out.types, t, at, RNode::Region(bound), out);
                }
            }
        }
    }

    /// The outlives predicates `owner` declares: a trait's or impl's
    /// header's, else its recorded ones.
    pub(super) fn owner_outlives(&mut self, owner: u32) -> Vec<Predicate> {
        let (frame_def, self_term) = match self.out.traits.of_def.get(&owner) {
            Some(&t) => {
                let decl = &self.out.traits.decls[t as usize];
                (decl.self_def, Some(decl.self_term))
            }
            None => (owner, None),
        };
        let mut preds = match self.impl_frames.get(&frame_def).cloned() {
            Some(frame) if !self.is_function(owner) => self.frame_predicates(&frame, self_term),
            _ => self.out.generics_of(owner).1.to_vec(),
        };
        // An associated type's bounds assume its trait's clauses, a
        // family's its own outlives clauses too (over its frame, the
        // trait's lifetimes first).
        if let Some(&t) = self.out.traits.assoc_of.get(&owner) {
            let trait_def = self.out.traits.decls[t as usize].def;
            preds.extend(self.owner_outlives(trait_def));
        }
        if let Some(f) = self.out.traits.families.get(&owner) {
            preds.extend(f.outlives.iter().cloned());
        }
        preds
    }

    /// The outlives predicates a use of `def` lists in the semantic view. A
    /// use of a trait's function lists the lifetime bounds of the trait's
    /// header (`trait A: 'a`) between its own predicates and the trait's
    /// where-clauses; a use of its constant lists none on `Self`.
    pub(super) fn use_outlives_of(&mut self, def: u32) -> Vec<Predicate> {
        let mut preds = self.out.generics_of(def).1.to_vec();
        let Some(decl) = self.out.traits.trait_of_member(def) else {
            return preds;
        };
        let (term, self_def, owner) = (decl.self_term, decl.self_def, decl.def);
        if self.k.defs[def as usize].kind == DefKind::Const {
            preds.retain(|p| p.subject != Subject::Type(term));
            return preds;
        }
        let file = self.k.defs[owner as usize].file;
        let ast = &self.k.files[file as usize].ast;
        let bounded = matches!(self.item_of(owner).2.kind, ItemKind::Trait { bounds, .. }
            if ast.list(bounds).iter().any(|&b| !self.is_trait_bound(file, NodeId::from_index(b))));
        if bounded && let Some(frame) = self.impl_frames.get(&self_def).cloned() {
            let wheres = self.frame_predicates(&frame, None).len();
            let header = self.frame_predicates(&frame, Some(term)).split_off(wheres);
            let at = preds.len().saturating_sub(wheres);
            preds.splice(at..at, header);
        }
        preds
    }

    /// Records the outlives predicates of the crate's trait and impl
    /// headers for its metadata.
    pub(super) fn record_header_outlives(&mut self) {
        if self.semantics {
            return;
        }
        let traits = &self.out.traits;
        let owners: Vec<u32> = (traits.decls.iter().map(|t| t.def))
            .chain(traits.impls.iter().map(|i| i.self_def))
            .filter(|&def| self.k.defs[def as usize].file != crate::names::NONE)
            .collect();
        for owner in owners {
            let preds = self.owner_outlives(owner);
            if !preds.is_empty() {
                self.out.header_outlives.insert(owner, preds);
            }
        }
    }

    /// The outlives bounds trait application `tref` and its supertraits
    /// (transitively, each once) place on its `Self`, in the frame of
    /// `tref`'s arguments.
    pub(super) fn supertrait_outlives(&mut self, tref: TraitRef) -> Vec<Region> {
        let mut out = Vec::new();
        let mut seen: Vec<u32> = Vec::new();
        let mut work: Vec<(u32, Vec<Region>)> = vec![(
            tref.def,
            self.out
                .types
                .list(tref.args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect(),
        )];
        while let Some((def, args)) = work.pop() {
            let Some(&t) = self.out.traits.of_def.get(&def) else {
                continue;
            };
            if seen.contains(&def) || seen.len() > 64 {
                continue;
            }
            seen.push(def);
            let self_term = self.out.traits.decls[t as usize].self_term;
            let map = |r: Region| match r.as_bound() {
                Some((0, k)) => args.get(k as usize).copied().unwrap_or(r),
                _ => r,
            };
            for q in self.owner_outlives(def) {
                if q.subject == super::Subject::Type(self_term) {
                    out.push(map(q.bound));
                }
            }
            let supers: Vec<TraitRef> = self
                .out
                .traits
                .preds_of(def)
                .iter()
                .map(|q| q.tref)
                .filter(|q| self.out.types.list(q.targs).first() == Some(&self_term))
                .collect();
            for s in supers {
                let inner: Vec<Region> = self
                    .out
                    .types
                    .list(s.args)
                    .iter()
                    .map(|&r| map(Region::from_raw(r)))
                    .collect();
                work.push((s.def, inner));
            }
        }
        out
    }

    pub(super) fn is_function(&self, def: u32) -> bool {
        let ty = self.out.def_ty.get(def as usize).copied().unwrap_or(NONE);
        ty != NONE && matches!(self.out.types.kind(ty), TyKind::FnItem { .. })
    }

    /// The types an impl's header names (implied well formed): a trait
    /// impl's application, an inherent or Drop impl's `Self`.
    fn header_types(&mut self, self_def: u32) -> Vec<TyId> {
        if let Some(&i) = self.out.traits.impl_of.get(&self_def) {
            let targs = self.out.traits.impls[i as usize].tref.targs;
            let mut out = self.out.types.list(targs).to_vec();
            // A settled header's written types are well formed too (core's
            // `FlattenCompat<I, <&'a [T; N] as IntoIterator>::IntoIter>`
            // implies `T: 'a` before it is `Iter<'a, T>`).
            if let Some(&written) = self.out.traits.written_headers.get(&i) {
                out.extend_from_slice(self.out.types.list(written));
            }
            return out;
        }
        self.drop_self_type(0, self_def).into_iter().collect()
    }

    /// `owner`'s outlives assumptions: its explicit predicates and the
    /// implied bounds of its signature and enclosing impl header.
    pub(super) fn region_env(&mut self, owner: u32) -> RegionEnv {
        let mut pairs = Vec::new();
        let mut preds = self.owner_outlives(owner);
        // What a bound's trait and supertraits say of their `Self` holds of
        // its subject (rustc elaborates `T: Type<'a>` with `trait Type<'a>:
        // 'static` to `T: 'static`).
        preds.extend(self.implied_outlives(owner));
        for p in &preds {
            assumed_pairs(&self.out.types, p.subject, p.bound, &mut pairs);
        }
        for t in self.implied_types(owner) {
            self.wf_pairs(t, 0, &mut pairs);
        }
        let mut env = RegionEnv::default();
        for (long, short) in pairs {
            env.add(long, short);
        }
        env
    }

    /// The types that `owner` implies are well formed: its signature's and
    /// its or its impl's header's.
    fn implied_types(&mut self, owner: u32) -> Vec<TyId> {
        let mut implied: Vec<TyId> = Vec::new();
        if self.is_function(owner)
            && let TyKind::FnItem { sig, .. } = self.out.types.kind(self.out.def_ty[owner as usize])
            && let TyKind::Function { params, result, .. } = self.out.types.kind(sig)
        {
            implied.extend_from_slice(self.out.types.list(params));
            implied.push(result);
        }
        let parent = self
            .out
            .traits
            .impl_member
            .get(&owner)
            .map(|&i| self.out.traits.impls[i as usize].self_def)
            .or_else(|| self.out.inherent.members.get(&owner).copied())
            .or_else(|| self.drops.members.get(&owner).copied());
        let header = match parent {
            Some(p) => Some(p),
            None if self.out.traits.impl_of.contains_key(&owner)
                || self.out.inherent.selfs.contains_key(&owner)
                || self.drops.selfs.contains_key(&owner) =>
            {
                Some(owner)
            }
            None => None,
        };
        if let Some(h) = header {
            implied.extend(self.header_types(h));
        }
        implied
    }

    /// Adds to `out` the bounds that the types of body `def`'s signature
    /// imply of a projection that an impl or an equality decides, on what
    /// it is: `&A<'a, X>` for `struct A<'a, X: Ra>(&'a X::V)` implies `Y:
    /// 'a` under `X: Ra<V = Y>`. Its parts outlive the region then, unlike
    /// those of a clause's subject.
    pub(super) fn normal_implied_bounds(&mut self, def: u32, out: &mut Vec<Predicate>) {
        let mut pairs = Vec::new();
        for t in self.implied_types(def) {
            if self.implies_of_projections(t) {
                self.wf_pairs(t, 0, &mut pairs);
            }
        }
        let types = &self.out.types;
        pairs.retain(|&(long, _)| matches!(long, RNode::Param(t) if types.has_projections(t)));
        if pairs.is_empty() {
            return;
        }
        let env = self.assumptions(def);
        for (long, short) in pairs {
            let (RNode::Param(t), RNode::Region(bound)) = (long, short) else {
                continue;
            };
            let normal = self.normalize_keeping(t, &env);
            let subject = Subject::Type(normal);
            let p = Predicate { subject, bound };
            if normal != t && !out.contains(&p) {
                out.push(p);
            }
        }
    }

    /// Whether `ty` names an aggregate that requires a projection to outlive
    /// a region.
    fn implies_of_projections(&mut self, ty: TyId) -> bool {
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if !self.out.types.has_regions(t) {
                continue;
            }
            if let TyKind::Adt { def, args, .. } = self.out.types.kind(t)
                && args != super::ty::List::EMPTY
            {
                let inferred = self.field_outlives(def);
                let types = &self.out.types;
                let of_projection = |p: &Predicate| matches!(p.subject, Subject::Type(t) if types.has_projections(t));
                if inferred
                    .iter()
                    .chain(self.out.generics_of(def).1)
                    .any(of_projection)
                {
                    return true;
                }
            }
            self.out.types.parts(t, &mut stack);
        }
        false
    }

    /// Whether every pair of `needs` holds under `owner`'s outlives
    /// environment extended by the pairs `extra` (a family definition's
    /// own contract), through declared alias bounds where the
    /// environment does not state it.
    pub(super) fn pairs_hold(
        &mut self,
        owner: u32,
        extra: &[(RNode, RNode)],
        needs: &[(RNode, RNode)],
    ) -> bool {
        if needs.is_empty() {
            return true;
        }
        let mut env = self.region_env(owner);
        for &(long, short) in extra {
            env.add(long, short);
        }
        self.pairs_hold_in(&mut env, owner, needs)
    }

    /// [`Cx::pairs_hold`] under `owner`'s environment `env`, which many
    /// needs share.
    pub(super) fn pairs_hold_in(
        &mut self,
        env: &mut RegionEnv,
        owner: u32,
        needs: &[(RNode, RNode)],
    ) -> bool {
        needs.iter().all(|&(long, short)| {
            env.holds(long, short) || self.alias_outlives(env, owner, long, short, 0)
        })
    }

    /// `owner`'s outlives environment with the bounds its fields' types
    /// imply.
    pub(super) fn inferring_env(&mut self, owner: u32) -> RegionEnv {
        let mut env = self.region_env(owner);
        for (long, short) in self.inferred_pairs(owner) {
            env.add(long, short);
        }
        env
    }

    /// What an aggregate's clauses assume its fields' types say (rustc's
    /// inferred outlives: `struct S<'a, T, F: E<&'a T>>(&'a T, F)`); a
    /// `'static` bound is never inferred.
    fn inferred_pairs(&mut self, owner: u32) -> Vec<(RNode, RNode)> {
        let mut pairs = Vec::new();
        if matches!(
            self.k.defs[owner as usize].kind,
            crate::names::DefKind::Struct | crate::names::DefKind::Enum
        ) {
            for p in self.field_outlives(owner).iter() {
                assumed_pairs(&self.out.types, p.subject, p.bound, &mut pairs);
            }
            pairs.retain(|p| !matches!(p.1, RNode::Region(r) if r == Region::STATIC));
        }
        pairs
    }

    /// Checks the requirements recorded for `owner`, in record order; a
    /// deferred one's failure is kept for later (the crate's first,
    /// [`Cx::check_trait_uses`]).
    pub(super) fn check_needs(&mut self, owner: u32, needs: &[Need]) -> TResult<()> {
        if needs.is_empty() {
            return Ok(());
        }
        let mut env = self.inferring_env(owner);
        for n in &*chained(needs) {
            if n.deferred && self.family_lifetime.is_some() {
                continue;
            }
            if !env.holds(n.long, n.short)
                && !self.alias_outlives(&mut env, owner, n.long, n.short, 0)
            {
                let error = self.need_error(owner, n);
                if !n.deferred {
                    return Err(error);
                }
                self.family_lifetime = Some(error);
            }
        }
        Ok(())
    }

    /// The error of `owner`'s unmet requirement `n`. A trait impl method's
    /// signature is compared with its trait's before its projections'
    /// lifetimes are due: one over a lifetime of its own is no projection
    /// the comparison can normalize (`signature-binders/missing-premise`),
    /// one over the impl's breaks the method's contract; a definition for
    /// `'static` alone is the projection's to report.
    fn need_error(&self, owner: u32, n: &Need) -> super::TypeError {
        let method = n.message == super::assoc::LIFETIME
            && self.is_function(owner)
            && self.out.traits.impl_member.contains_key(&owner);
        let ends = [n.long, n.short];
        let fixed = |end: &RNode| matches!(end, RNode::Region(r) if *r == Region::STATIC);
        if !method || ends.iter().any(fixed) {
            return self.error(n.file, NodeId::from_index(n.node), n.message);
        }
        let own = &self.out.generics_of(owner).0;
        let late = ends.iter().any(|end| match end {
            RNode::Region(r) => (r.as_bound())
                .and_then(|(_, i)| own.get(i as usize))
                .is_some_and(|p| !p.early),
            _ => false,
        });
        let (file, node, _) = self.item_of(owner);
        let message = match late {
            true => super::conform::SIGNATURE,
            false => super::family::METHOD_CONTRACT,
        };
        self.error(file, node, message)
    }

    /// What a use or a body's annotation under `env` requires for the
    /// outlives pairs `pairs`: a projection's normal form's components
    /// (rustc normalizes the obligation), and one no impl defines as the
    /// region walk of the use's body relates it.
    pub(super) fn use_pairs(
        &mut self,
        env: &[TraitRef],
        pairs: Vec<(RNode, RNode)>,
    ) -> Vec<(RNode, RNode)> {
        let projected = |types: &Types, n: RNode| match n {
            RNode::Param(t) if types.has_projections(t) => Some(t),
            _ => None,
        };
        let at_use = self.proofs.use_site;
        let mut out = Vec::with_capacity(pairs.len());
        for (long, short) in pairs {
            let Some(t) = projected(&self.out.types, long) else {
                out.push((long, short));
                continue;
            };
            let normal = self.normalize_keeping(t, env);
            let from = out.len();
            components_at(&self.out.types, normal, (0, at_use), short, &mut out);
            for (long, _) in out[from..].iter_mut().filter(|_| at_use) {
                if let Some(rigid) = projected(&self.out.types, *long) {
                    *long = RNode::Held(rigid);
                }
            }
        }
        out
    }

    /// Whether projection node `long: short`, which the environment does
    /// not state, holds by rustc's `alias_ty_must_outlive`: a declared
    /// bound of the definition (`type Out: 'a`, a trait where-clause
    /// `Self::Out: 'a`, an outlives supertrait of a result bound) or
    /// every component (the self type, trait arguments and lifetimes).
    /// A projection an impl defines under `body`'s assumptions is its
    /// normal form first (rustc normalizes the obligation): `<T as
    /// Tr>::Out` of `impl<T> Tr for T { type Out = u16; }` holds.
    pub(super) fn alias_outlives(
        &mut self,
        env: &mut RegionEnv,
        body: u32,
        long: RNode,
        short: RNode,
        depth: u32,
    ) -> bool {
        let RNode::Param(t) = long else {
            return false;
        };
        let TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } = self.out.types.kind(t)
        else {
            return false;
        };
        if depth > 64 {
            return false;
        }
        // The normalization's scratch types are rolled back; its overflow
        // is not the owner's.
        let mark = self.out.types.mark();
        let overflow = std::mem::replace(&mut self.out.normalize_overflow, false);
        let assumptions = self.assumptions(body);
        let normal = self.normalize_keeping(t, &assumptions);
        self.out.normalize_overflow = overflow;
        if normal != t {
            let mut pairs = Vec::new();
            components(&self.out.types, normal, 0, short, &mut pairs);
            let held = pairs
                .into_iter()
                .all(|(l, s)| env.holds(l, s) || self.alias_outlives(env, body, l, s, depth + 1));
            self.out.types.rollback(mark);
            return held;
        }
        self.out.types.rollback(mark);
        let regions: Vec<Region> = self
            .out
            .types
            .list(args)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        let declared = self.declared_outlives(def, owner, &regions);
        if declared
            .into_iter()
            .any(|r| env.holds(RNode::Region(r), short))
        {
            return true;
        }
        let mut pairs: Vec<(RNode, RNode)> =
            regions.iter().map(|&r| (RNode::Region(r), short)).collect();
        for &x in self.out.types.list(targs) {
            components(&self.out.types, x, 0, short, &mut pairs);
        }
        pairs
            .into_iter()
            .all(|(l, s)| env.holds(l, s) || self.alias_outlives(env, body, l, s, depth + 1))
    }

    /// The declared outlives bounds of associated type `def` (of trait
    /// `owner`) under the trait's lifetime arguments `regions`: written
    /// on the declaration or a trait where-clause on its projection, and
    /// the `Self` outlives bounds of the traits bounding it (with their
    /// supertraits).
    fn declared_outlives(&mut self, def: u32, owner: u32, regions: &[Region]) -> Vec<Region> {
        let inst = |r: Region, space: &[Region]| match r.as_bound() {
            Some((0, k)) => space.get(k as usize).copied(),
            Some(_) => None,
            None => Some(r),
        };
        let traits = &self.out.traits;
        let mut out: Vec<Region> = [&traits.assoc_outlives, &traits.assoc_where_outlives]
            .iter()
            .flat_map(|m| m.get(&def).map_or(&[][..], Vec::as_slice))
            .filter_map(|&r| inst(r, regions))
            .collect();
        let self_term = traits
            .of_def
            .get(&owner)
            .map(|&t| traits.decls[t as usize].self_term);
        let types = &self.out.types;
        let on_def = |p: &&super::traits::TraitPred| {
            let subject = types.list(p.tref.targs).first().map(|&s| types.kind(s));
            matches!(subject, Some(TyKind::Projection { def: d, targs: t, .. })
                if d == def && types.list(t).first().copied() == self_term)
        };
        let work: Vec<(u32, Vec<Option<Region>>)> = traits
            .preds_of(def)
            .iter()
            .chain(traits.preds_of(owner))
            .filter(on_def)
            .map(|p| {
                let space = types
                    .list(p.tref.args)
                    .iter()
                    .map(|&raw| inst(Region::from_raw(raw), regions))
                    .collect();
                (p.tref.def, space)
            })
            .collect();
        out.extend(self.supertrait_self_outlives(work));
        out
    }

    /// The `Self` outlives bounds of trait applications `work` (trait,
    /// lifetime arguments; `None` for one bound by an inner binder) and
    /// of their supertraits, instantiated; each application once.
    pub(super) fn supertrait_self_outlives(
        &mut self,
        mut work: Vec<(u32, Vec<Option<Region>>)>,
    ) -> Vec<Region> {
        let inst = |r: Region, space: &[Option<Region>]| match r.as_bound() {
            Some((0, k)) => space.get(k as usize).copied().flatten(),
            Some(_) => None,
            None => Some(r),
        };
        let mut out = Vec::new();
        let mut seen: Vec<(u32, Vec<Option<Region>>)> = Vec::new();
        while let Some((t, space)) = work.pop() {
            if !self.out.traits.of_def.contains_key(&t)
                || seen.iter().any(|(d, s)| *d == t && *s == space)
            {
                continue;
            }
            for &r in self.self_outlives_of(t).iter() {
                out.extend(inst(r, &space));
            }
            for p in self.out.traits.supers_of(t) {
                let inner = self
                    .out
                    .types
                    .list(p.tref.args)
                    .iter()
                    .map(|&raw| inst(Region::from_raw(raw), &space))
                    .collect();
                work.push((p.tref.def, inner));
            }
            seen.push((t, space));
        }
        out
    }

    /// Whether `def` is a trait's or an impl's member.
    pub(super) fn has_owner(&self, def: u32) -> bool {
        self.out.traits.member_of.contains_key(&def)
            || self.out.traits.impl_member.contains_key(&def)
            || self.out.inherent.members.contains_key(&def)
    }

    /// The outlives bounds the trait assumptions of body `def` imply of
    /// their subjects (rustc elaborates `T: A` with `trait A: 'a`, or
    /// `where Self: 'a`, to `T: 'a`; an alias-`Self` clause is a
    /// requirement instead): the written bounds of `def` and its owners
    /// and a trait member's `Self: Trait`, closed under supertraits.
    /// Reads cached trait facts only.
    pub(super) fn implied_outlives(&mut self, def: u32) -> Vec<Predicate> {
        let traits = &self.out.traits;
        let mut owners = vec![def];
        let mut roots: Vec<(TyId, u32, Vec<Option<Region>>)> = Vec::new();
        if let Some(&t) = traits.member_of.get(&def) {
            let decl = &traits.decls[t as usize];
            owners.push(decl.def);
            roots.push((
                decl.self_term,
                decl.def,
                (0..decl.lifetimes)
                    .map(|i| Some(Region::bound(0, i)))
                    .collect(),
            ));
        }
        if let Some(&i) = traits.impl_member.get(&def) {
            owners.push(traits.impls[i as usize].self_def);
        }
        owners.extend(self.out.inherent.members.get(&def).copied());
        owners.extend(self.drops.members.get(&def).copied());
        for owner in owners {
            for p in self.out.traits.preds_of(owner) {
                let Some(&subject) = self.out.types.list(p.tref.targs).first() else {
                    continue;
                };
                if self.out.traits.is_equality(p.tref.def) {
                    continue;
                }
                let space = self
                    .out
                    .types
                    .list(p.tref.args)
                    .iter()
                    .map(|&raw| Some(Region::from_raw(raw)))
                    .collect();
                roots.push((subject, p.tref.def, space));
            }
        }
        let mut out: Vec<Predicate> = Vec::new();
        for (subject, t, space) in roots {
            for bound in self.supertrait_self_outlives(vec![(t, space)]) {
                let p = Predicate {
                    subject: Subject::Type(subject),
                    bound,
                };
                if !out.contains(&p) {
                    out.push(p);
                }
            }
        }
        self.normal_outlives(def, &mut out);
        out
    }

    /// Adds the lifetime clauses of `def` whose subject is a projection
    /// that an impl or an equality decides, on what it is: `<T as
    /// Same>::Out: 'static` is `T: 'static` for `impl<T> Same for T { type
    /// Out = T; }`. One that is neither a parameter nor a projection then
    /// says nothing more (the clauses are elaborated as written).
    fn normal_outlives(&mut self, def: u32, out: &mut Vec<Predicate>) {
        let projected = |types: &Types, p: &Predicate| match p.subject {
            Subject::Type(t) if types.has_projections(t) => Some((t, p.bound)),
            _ => None,
        };
        let own = self.out.generics_of(def).1.iter();
        let own: Vec<_> = own.filter_map(|p| projected(&self.out.types, p)).collect();
        if own.is_empty() {
            return;
        }
        let env = self.assumptions(def);
        for (t, bound) in own {
            let normal = self.normalize_keeping(t, &env);
            let subject = Subject::Type(normal);
            let p = Predicate { subject, bound };
            let named = matches!(
                self.out.types.kind(normal),
                TyKind::Param { .. } | TyKind::Projection { .. }
            );
            if named && normal != t && !out.contains(&p) {
                out.push(p);
            }
        }
    }

    /// Trait `def`'s outlives bounds on its written `Self` (header
    /// lifetime bounds, `where Self: 'a`), over its lifetimes; a clause
    /// naming `Self` through an alias is a requirement instead.
    pub(super) fn self_outlives_of(&mut self, def: u32) -> std::rc::Rc<[Region]> {
        if let Some(b) = self.proofs.self_outlives.get(&def) {
            return b.clone();
        }
        let decl = &self.out.traits.decls[self.out.traits.of_def[&def] as usize];
        let (term, self_def) = (decl.self_term, decl.self_def);
        let mut bounds: Vec<Region> = self
            .owner_outlives(def)
            .into_iter()
            .filter(|p| p.subject == Subject::Type(term))
            .map(|p| p.bound)
            .collect();
        for p in self.alias_self_outlives(def).iter() {
            if let Some(at) = bounds.iter().position(|&b| b == p.bound) {
                bounds.remove(at);
            }
        }
        let bounds: std::rc::Rc<[Region]> = bounds.into();
        // Once the trait's frame is declared its header no longer changes.
        if self.impl_frames.contains_key(&self_def) {
            self.proofs.self_outlives.insert(def, bounds.clone());
        }
        bounds
    }
}
