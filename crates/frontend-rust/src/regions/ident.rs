//! Region identities (PA18): the canonical region types that select
//! function instances, destructor instances and glue recipes.
//!
//! PA9's types are region-insensitive, so a value's regions come from the
//! region type PA15 recorded for it ([`super::facts`]): a binding's type,
//! or the value its expression node evaluated. A graph region that a
//! requirement path makes outlive `'static` is `'static`; any other is the
//! token of its graph number. Two values of a body share an identity
//! exactly when PA15 gave them the same region variables, or both
//! `'static`; two uses when their regions are equal (one strongly
//! connected component of requirements). The token names no body: uses of
//! two bodies whose regions have equal numbers are one identity, as in
//! the reference.

use super::facts::{BodyFacts, BodyView, EMPTY_ARENAS, FactsArenas, Retained};
use super::rty::{self, RTy, RTypes, Src};
use crate::names::{FxMap, NONE};
use crate::types::Typed;
use crate::types::ty::{List, Region, Subst, TyId, TyKind};

/// The canonical regions of a crate's retained facts.
#[derive(Default)]
pub struct Canon {
    /// Per facts body, once needed, each graph region's canonical class
    /// ([`classes`]).
    statics: Vec<Vec<u32>>,
    /// A body's source to its facts.
    facts_of: FxMap<(u32, u32), u32>,
}

impl Canon {
    pub fn new(bodies: &[BodyFacts]) -> Canon {
        Canon {
            statics: vec![Vec::new(); bodies.len()],
            facts_of: bodies
                .iter()
                .enumerate()
                .map(|(at, f)| (f.source, at as u32))
                .collect(),
        }
    }
}

/// A view of a crate's retained facts that canonicalizes region types.
pub struct Idents<'a> {
    pub rt: &'a mut RTypes,
    pub bodies: &'a [BodyFacts],
    pub arenas: &'a FactsArenas,
    canon: &'a mut Canon,
}

impl Retained {
    pub fn idents(&mut self) -> Idents<'_> {
        Idents {
            rt: &mut self.rt,
            bodies: &self.bodies,
            arenas: &self.arenas,
            canon: &mut self.canon,
        }
    }

    /// [`Self::idents`] without the bodies' facts: identities are erased
    /// types, interned in the facts' table so recipes the drop plan keyed
    /// by them stay valid (a source crate's instances, PA32).
    pub fn erased_idents<'a>(&'a mut self, canon: &'a mut Canon) -> Idents<'a> {
        Idents {
            rt: &mut self.rt,
            bodies: &[],
            arenas: &EMPTY_ARENAS,
            canon,
        }
    }
}

impl<'a> Idents<'a> {
    /// The facts of the body whose root node is `source`.
    pub fn facts_of(&self, source: (u32, u32)) -> Option<u32> {
        self.canon.facts_of.get(&source).copied()
    }

    #[inline]
    pub fn facts(&self, at: u32) -> BodyView<'a> {
        self.bodies[at as usize].view(self.arenas)
    }

    /// Region type `ty` of facts body `at` with canonical regions: a
    /// value's identity, each local region its own token.
    pub fn canonical(&mut self, at: u32, ty: RTy) -> RTy {
        self.canonical_as(at, ty, false, false)
    }

    /// [`Self::canonical`] of a use's region type (an instance's
    /// identity): equal local regions are one token ([`classes`]); a
    /// fresh early lifetime argument its own unless `'static`
    /// ([`BodyFacts::per_use`]).
    pub fn canonical_use(&mut self, at: u32, ty: RTy) -> RTy {
        self.canonical_as(at, ty, true, false)
    }

    /// The closures among the type arguments of use `ty` (a function
    /// item's region type in facts body `at`, under identity arguments
    /// `args`) whose inherited type arguments name a region, or whose
    /// environment regions are not all the first region of the use's
    /// arguments up to them: the reference keys such a closure's
    /// instance under that use apart from a call adapter's demand of it
    /// (PA24). A first region is read through references, tuples, arrays
    /// and aggregates' own lifetime arguments, not through their type
    /// arguments, and not through the references to the closure itself
    /// (probes `/tmp/l141/gap`, `/tmp/l142/g3`, `/tmp/l142/g4`:
    /// `drive<R, F>` with `R = &'r T` before a closure capturing
    /// `x: &'a T`; a closure capturing two borrows; a closure of
    /// `take::<&u32>`).
    pub fn split_closures(&mut self, at: u32, ty: RTy, args: List) -> Vec<u32> {
        let mut out = Vec::new();
        let item = self.canonical_as(at, ty, true, true);
        let mut item = self.subst(item, args);
        while let TyKind::Reference { referent, .. } = self.rt.kind(item) {
            item = referent;
        }
        let TyKind::FnItem { targs, .. } = self.rt.kind(item) else {
            return out;
        };
        let mut first = None;
        for t in self.rt.list(targs).to_vec() {
            let mut inner = t;
            while let TyKind::Reference { referent, .. } = self.rt.kind(inner) {
                inner = referent;
            }
            match self.rt.kind(inner) {
                TyKind::Closure { id, args, targs } => {
                    if self
                        .rt
                        .list(targs)
                        .iter()
                        .any(|&t| self.first_region(t).is_some())
                    {
                        out.push(id);
                        continue;
                    }
                    let env = self.rt.list(args);
                    let Some(&head) = env.first() else { continue };
                    let pivot = *first.get_or_insert(head);
                    if env.iter().any(|&r| r != pivot) {
                        out.push(id);
                    }
                }
                _ if first.is_none() => first = self.first_region(t),
                _ => {}
            }
        }
        out
    }

    /// The first free region of `ty` ([`Self::split_closures`]).
    fn first_region(&self, ty: RTy) -> Option<u32> {
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            match self.rt.kind(t) {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    if region.as_bound().is_none() {
                        return Some(region.raw());
                    }
                    stack.push(referent);
                }
                TyKind::Tuple(items) => stack.extend(self.rt.list(items).iter().rev().copied()),
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::Adt { args, .. } => {
                    if let Some(&r) = self.rt.list(args).first() {
                        return Some(r);
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn canonical_as(&mut self, at: u32, ty: RTy, merge: bool, keep_env: bool) -> RTy {
        if ty == NONE {
            return ty;
        }
        let facts = self.bodies[at as usize].view(self.arenas);
        let statics = &mut self.canon.statics[at as usize];
        if statics.is_empty() {
            *statics = classes(facts);
        }
        let class = &*statics;
        // A function item's arguments name closures as PA9 does, without
        // their environments' regions (an instance's identity).
        let mut item = ty;
        while let TyKind::Reference { referent, .. } = self.rt.kind(item) {
            item = referent;
        }
        self.rt.strip = !keep_env && matches!(self.rt.kind(item), TyKind::FnItem { .. });
        let per_use = facts.per_use();
        let out = self.rt.fold(Src::Own, ty, 0, &mut |r, _| {
            let Some(rg) = rty::rg(r) else {
                return r;
            };
            let n = facts.number(rg);
            match class[n as usize] {
                STATIC_CLASS => Region::STATIC,
                _ if merge && per_use.binary_search(&n).is_ok() => Region::var(LOCAL_TOKENS + n),
                local if local & LOCAL_FLAG != 0 => match merge {
                    true => Region::var(LOCAL_TOKENS + (local & !LOCAL_FLAG)),
                    false => Region::var(LOCAL_TOKENS + n),
                },
                universal => Region::var(UNIVERSAL_TOKENS + universal),
            }
        });
        self.rt.strip = false;
        out
    }

    /// The canonical type of binding `def` of facts body `at`.
    pub fn local(&mut self, at: u32, def: u32) -> Option<RTy> {
        let ty = self.bodies[at as usize].view(self.arenas).local(def)?;
        Some(self.canonical(at, ty))
    }

    /// The canonical type of the value expression node `node` of facts
    /// body `at` evaluated, before any coercion.
    pub fn node(&mut self, at: u32, node: u32) -> Option<RTy> {
        let ty = self.bodies[at as usize].view(self.arenas).node(node)?.value;
        (ty != NONE).then(|| self.canonical(at, ty))
    }

    /// PA9 type `ty` with its free regions `'static`: the identity of a
    /// value without facts.
    pub fn erased(&mut self, typed: &Typed, ty: TyId) -> RTy {
        if let Some(&done) = self.rt.erased_of.get(&ty) {
            return done;
        }
        self.rt.strip = true;
        let out = self
            .rt
            .import(&typed.types, ty, &mut |r, depth| match r.as_bound() {
                Some((d, _)) if d < depth => r,
                _ => Region::STATIC,
            });
        self.rt.strip = false;
        self.rt.erased_of.insert(ty, out);
        out
    }

    /// PA9 type `ty` with its regions as written (item parameters stay
    /// bound): an aggregate declaration's field.
    pub fn declared(&mut self, typed: &Typed, ty: TyId) -> RTy {
        self.rt.strip = true;
        let out = self.rt.import(&typed.types, ty, &mut |r, _| r);
        self.rt.strip = false;
        out
    }

    /// `ty` with its type and const parameters replaced by `args` (an
    /// instance's identity arguments).
    pub fn subst(&mut self, ty: RTy, args: List) -> RTy {
        if args == List::EMPTY || ty == NONE {
            return ty;
        }
        let items: Vec<RTy> = self.rt.list(args).to_vec();
        self.rt.t.subst(
            ty,
            Subst {
                regions: None,
                types: &items,
            },
        )
    }

    /// Field `index` (counted from the first variant's first field) of
    /// aggregate identity `ty`: the declaration's field type under the
    /// identity's region and type arguments.
    pub fn field(&mut self, typed: &Typed, ty: RTy, index: u32) -> RTy {
        let TyKind::Adt { def, args, targs } = self.rt.kind(ty) else {
            return NONE;
        };
        let Some(field) = declared_field(typed, def, index) else {
            return NONE;
        };
        let template = self.declared(typed, field);
        let regions: Vec<Region> = self
            .rt
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let items: Vec<RTy> = self.rt.list(targs).to_vec();
        self.rt.t.subst(
            template,
            Subst {
                regions: Some(&regions),
                types: &items,
            },
        )
    }

    /// The element or component `index` of tuple or array identity `ty`.
    pub fn component(&self, ty: RTy, index: u32) -> RTy {
        match self.rt.kind(ty) {
            TyKind::Tuple(items) => self
                .rt
                .list(items)
                .get(index as usize)
                .copied()
                .unwrap_or(NONE),
            TyKind::Array { elem, .. } | TyKind::Slice(elem) | TyKind::ArrayN { elem, .. } => elem,
            _ => NONE,
        }
    }

    /// The referent of reference or pointer identity `ty`.
    pub fn referent(&self, ty: RTy) -> RTy {
        match self.rt.kind(ty) {
            TyKind::Reference { referent, .. } => referent,
            TyKind::Pointer { pointee, .. } => pointee,
            _ => NONE,
        }
    }
}

/// The declared type of field `index` (from the first variant's first
/// field) of the aggregate declared by `def`.
pub fn declared_field(typed: &Typed, def: u32, index: u32) -> Option<TyId> {
    let adts = &typed.adts;
    let record = *adts.of_def.get(&def)?;
    let a = &adts.adts[record as usize];
    let first = adts.variants[a.first as usize].first;
    adts.fields.get((first + index) as usize).map(|f| f.ty)
}

/// [`classes`]: a region a requirement path makes outlive `'static`.
const STATIC_CLASS: u32 = u32::MAX;
/// [`classes`]: a region of its own body's token, before its component's
/// is known.
const LOCAL_CLASS: u32 = u32::MAX - 1;
/// [`classes`]: the token of a local region's component (its first
/// region's graph number), with this flag.
const LOCAL_FLAG: u32 = 1 << 30;
/// The token of a body's local region of graph number 0 (token 0 has
/// `'static`'s [`Region::raw`] word); the next numbers' follow.
const LOCAL_TOKENS: u32 = 1;
/// The token of universal 0, above every body's local tokens; the next
/// universals' follow.
const UNIVERSAL_TOKENS: u32 = 1 << 29;

/// Per graph region of `facts`, its canonical class: `'static` when a
/// requirement path makes it outlive `'static`; else universal `i` (the
/// smallest) when it is equal to one (in its strongly connected
/// component of requirements); else, flagged, its local component's
/// token. A use's identity takes the component's ([`Idents::canonical_use`]),
/// as the reference's: `id(&mut x)` twice is one instance of
/// `fn id<T>(_: &mut T)` (`T` is `x`'s type, equal to it under `&mut`),
/// `id(x)` twice for `fn id<T>(_: T)` two (each `T` only outlived by
/// `x`'s region; probes `/tmp/l142/op/e*.rs`,
/// `method-path-callables/opaque-iterator-receiver`). A value's keeps the
/// region's own token: `let w = mk(&mut x)` numbers the call result's
/// glue apart from `w`'s though their regions are equal (probe
/// `/tmp/l142/id/p1.rs`, pa21 `hidden-projected-field`).
pub fn classes(facts: BodyView<'_>) -> Vec<u32> {
    let reach = outlives_static(facts);
    let count = facts.count();
    let mut class: Vec<u32> = reach
        .iter()
        .map(|&r| if r { STATIC_CLASS } else { LOCAL_CLASS })
        .collect();
    let edges = facts.edges();
    let comp = components(count, edges);
    let mut owner = vec![LOCAL_CLASS; count];
    for i in (0..facts.universals() as usize).rev() {
        owner[comp[2 + i] as usize] = i as u32;
    }
    // Each local component's first region is its token. Every region
    // live in the body is equal to its local region (`g1`), so local
    // components are taken without its requirements.
    let own: Vec<(u32, u32)> = edges
        .iter()
        .copied()
        .filter(|&(long, short)| long > 1 && short > 1)
        .collect();
    let local = components(count, &own);
    let mut first = vec![u32::MAX; count];
    for n in (0..count).rev() {
        first[local[n] as usize] = n as u32;
    }
    for n in 0..count {
        if class[n] == LOCAL_CLASS {
            class[n] = match owner[comp[n] as usize] {
                LOCAL_CLASS => LOCAL_FLAG | first[local[n] as usize],
                universal => universal,
            };
        }
    }
    class
}

/// The strongly connected component of each of `count` regions under
/// `edges` (long, short), iteratively (Tarjan).
fn components(count: usize, edges: &[(u32, u32)]) -> Vec<u32> {
    let mut start = vec![0u32; count + 1];
    for &(long, _) in edges {
        start[long as usize + 1] += 1;
    }
    for at in 0..count {
        start[at + 1] += start[at];
    }
    let mut adj = vec![0u32; edges.len()];
    let mut fill = start.clone();
    for &(long, short) in edges {
        adj[fill[long as usize] as usize] = short;
        fill[long as usize] += 1;
    }
    let mut index = vec![u32::MAX; count];
    let mut low = vec![0u32; count];
    let mut on = vec![false; count];
    let mut comp = vec![u32::MAX; count];
    let mut stack: Vec<u32> = Vec::new();
    let mut work: Vec<(u32, u32)> = Vec::new();
    let mut next = 0u32;
    let mut comps = 0u32;
    for root in 0..count as u32 {
        if index[root as usize] != u32::MAX {
            continue;
        }
        work.push((root, start[root as usize]));
        index[root as usize] = next;
        low[root as usize] = next;
        next += 1;
        stack.push(root);
        on[root as usize] = true;
        while let Some(&mut (v, ref mut e)) = work.last_mut() {
            if *e < start[v as usize + 1] {
                let w = adj[*e as usize];
                *e += 1;
                if index[w as usize] == u32::MAX {
                    index[w as usize] = next;
                    low[w as usize] = next;
                    next += 1;
                    stack.push(w);
                    on[w as usize] = true;
                    work.push((w, start[w as usize]));
                } else if on[w as usize] {
                    low[v as usize] = low[v as usize].min(index[w as usize]);
                }
                continue;
            }
            work.pop();
            if let Some(&(parent, _)) = work.last() {
                low[parent as usize] = low[parent as usize].min(low[v as usize]);
            }
            if low[v as usize] == index[v as usize] {
                while let Some(w) = stack.pop() {
                    on[w as usize] = false;
                    comp[w as usize] = comps;
                    if w == v {
                        break;
                    }
                }
                comps += 1;
            }
        }
    }
    comp
}

/// Per graph region of `facts`, whether a requirement path makes it
/// outlive `'static` (a backward walk from `'static` over the edges),
/// or it is a dot call's impl region whose receiver region does
/// ([`BodyFacts::receivers`], walked as edges), or an operator's type
/// argument region whose operand's region does ([`BodyFacts::operands`],
/// which propagate no further).
pub fn outlives_static(facts: BodyView<'_>) -> Vec<bool> {
    let count = facts.count();
    let mut reach = vec![false; count];
    reach[0] = true;
    let mut head = vec![NONE; count];
    let f_edges = facts.edges();
    let f_receivers = facts.receivers();
    let edges = |e: usize| {
        f_edges
            .get(e)
            .unwrap_or_else(|| &f_receivers[e - f_edges.len()])
            .0
    };
    let mut next = vec![NONE; f_edges.len() + f_receivers.len()];
    for (e, &(_, short)) in f_edges.iter().chain(f_receivers).enumerate() {
        next[e] = head[short as usize];
        head[short as usize] = e as u32;
    }
    let mut stack = vec![0u32];
    while let Some(r) = stack.pop() {
        let mut e = head[r as usize];
        while e != NONE {
            let long = edges(e as usize);
            if !reach[long as usize] {
                reach[long as usize] = true;
                stack.push(long);
            }
            e = next[e as usize];
        }
    }
    for &(a, r) in facts.operands() {
        reach[a as usize] |= reach[r as usize];
    }
    reach
}
