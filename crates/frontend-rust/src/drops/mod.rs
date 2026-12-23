//! The drop plan: the elaboration of every BodyIR `drop` statement of a
//! body built for LowIR.
//!
//! Each owning local (and, with [`temps`], each owning temporary) is the
//! root of move paths: the places under it, through fields and constant
//! elements only, that the body moves out of, stores to or destroys, and
//! their prefixes. Paths are numbered in root order and then
//! lexicographically by selection, so a path's subtree is the interval
//! `path..end`. A forward worklist computes, per block entry, the maybe
//! initialized and the maybe uninitialized paths (both united at a join,
//! imaginary edges included, as rustc's dataflow does), then the reached
//! blocks are replayed in execution order to decide each `drop`:
//!
//! - nothing when no path of the subtree may be initialized;
//! - the whole value through its glue when none may be uninitialized;
//! - the whole value under its path's flag when the subtree is one path;
//! - otherwise open: field by field (an enum by its tag, an array by
//!   element intervals), each part decided by its own path or by the
//!   nearest enclosing path's flag.
//!
//! A hosted unit's flow also follows the branches on an enum's variant
//! ([`variants`]).
//!
//! A destruction of a place no path reaches exactly (behind an index, or
//! through a reference) destroys the whole initialized value.
//!
//! Flags are created in decision order. Their events follow rustc's drop
//! flag effects: all flags clear at entry and parameters' paths set; a
//! `live` or storage end clears a local's flagged paths, a store sets the
//! stored path's subtree, a move clears it, and a flagged destruction
//! clears it after the destruction (its reset, then its move). A clear that
//! another write of the same flag follows, with only storage markers or a
//! store to a whole local between them, is left out ([`Planner::events`]).
//!
//! Glue recipes ([`recipe`]) are keyed by the destroyed type's identity
//! (its regions from the region check's facts,
//! [`crate::regions::ident`]) and constructed post-order (components
//! first), per body in root order: each recipe root's whole type (an
//! owning local, or a call argument's temporary before its coercion,
//! moved or not), then the root's decided destructions in path order,
//! then the untracked destructions in statement order.

mod arrays;
mod constfn;
mod dropck;
mod live;
mod precise;
mod rebase;
mod recipe;
pub mod settle;
mod variants;

pub use constfn::{check_const_fn_drops, is_const_checked_body};
pub use dropck::{Dropck, Required};
pub use recipe::{Pointee, RecipeKind, Recipes};

use crate::bodies::{Block, Bodies, Place, ProjKind, Role, Rvalue, StmtKind, Term};
use crate::lower::{LResult, LowerError};
use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::ownership::CopyTable;
use crate::regions::facts::Retained;
use crate::regions::ident::Idents;
use crate::regions::rty::RTy;
use crate::types::ty::{List, TyId};
use crate::types::{InitKind, Typed};

/// The most dataflow and replay work units one body's plan may charge.
pub const MAX_WORK: u64 = 32_000_000;
/// The most bytes the selected plans and recipes may hold.
pub const MAX_STORAGE: u64 = 64 << 20;

const LIMIT: &str = "destruction plan exceeds its work limit";
const STATE_LIMIT: &str = "destruction plan exceeds its state limit";
const STORAGE_LIMIT: &str = "destruction plan exceeds its storage limit";

/// A selection of a move path below its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Sel {
    Field(u32),
    /// The array elements `lo..hi`: one, or a run of them that a pattern's
    /// rest binding moves out ([`arrays`]).
    Elements(u32, u32),
    /// A `Box`'s pointee (rustc's box move paths).
    Deref,
}

/// One move path of a body.
#[derive(Clone, Copy, Debug)]
pub struct Path {
    pub ty: TyId,
    /// The identity of the path's type, once needed, or [`NONE`].
    pub ident: RTy,
    /// The parent path, or [`NONE`] for a root.
    pub parent: u32,
    /// The root key of the local or temporary it is a part of.
    pub root: u32,
    pub sel: Sel,
    /// The end of the subtree interval `self..end`.
    pub end: u32,
    /// The drop flag, or [`NONE`].
    pub flag: u32,
    /// Whether only variant tests name the path ([`variants`]): it moves
    /// and is stored with its parent.
    pub tested: bool,
}

/// How one destruction runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    /// The whole value through glue `recipe`, under `flag` when it is
    /// not [`NONE`].
    Whole { recipe: u32, flag: u32 },
    /// Field by field: [`Plan::parts`] `first..end`, in order.
    Fields { first: u32, end: u32 },
    /// A field of an open destruction with nothing initialized: only
    /// its address is formed.
    Nothing,
    /// An enum by its tag, under `flag` (tested before the tag load)
    /// when it is not [`NONE`]: [`Plan::parts`] `first..end` are its
    /// variants in order, each part's `offset` the variant and its op the
    /// variant's fields.
    Variants { first: u32, end: u32, flag: u32 },
    /// An array element by element: [`Plan::parts`] `first..end` are its
    /// tracked elements and untracked intervals in index order; a part's
    /// address is formed after its flag test.
    Elements { first: u32, end: u32 },
    /// The array elements `lo..hi` by one counted loop through glue
    /// `recipe`, under `flag` (tested once) when it is not [`NONE`].
    Interval {
        lo: u64,
        hi: u64,
        recipe: u32,
        flag: u32,
    },
    /// A `Box` whose pointee was moved out or may have been, under `flag`
    /// when it is not [`NONE`]: [`Plan::parts`] `first` destroys what
    /// remains of the pointee through the box's pointer, then the box's
    /// glue `recipe` runs without its pointee.
    Box { first: u32, recipe: u32, flag: u32 },
}

/// One destroyed field of an open destruction.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    /// The field's offset in its parent.
    pub offset: u64,
    pub op: Op,
}

/// The fields of a tuple or struct type: absolute index, type and
/// offset, of those whose destruction runs code.
pub fn fields_of(typed: &Typed, ty: TyId, out: &mut Vec<(u32, TyId, u64)>) {
    use crate::types::ty::TyKind;
    let types = &typed.types;
    let needs = |t: TyId| typed.layouts.get(t).needs_drop();
    match types.kind(ty) {
        TyKind::Tuple(list) => {
            for (i, &t) in types.list(list).iter().enumerate() {
                if needs(t) {
                    out.push((i as u32, t, typed.layouts.offset(ty, i as u32)));
                }
            }
        }
        TyKind::Adt { .. } => {
            let adts = &typed.adts;
            if let Some(adt) = adts.of_ty(types, ty) {
                let a = &adts.adts[adt as usize];
                for (i, f) in adts.variant_fields(a.first).iter().enumerate() {
                    if needs(f.ty) {
                        out.push((i as u32, f.ty, typed.layouts.offset(ty, i as u32)));
                    }
                }
            }
        }
        // A closure's environment fields.
        TyKind::Closure { id, targs, .. } => {
            for (i, &t) in types
                .closure_env(id, targs)
                .unwrap_or(&[])
                .iter()
                .enumerate()
            {
                if needs(t) {
                    out.push((i as u32, t, typed.layouts.offset(ty, i as u32)));
                }
            }
        }
        _ => {}
    }
}

/// A flag store: `value` into `flag` after statement `stmt` (a global
/// statement index; entry stores use [`ENTRY`]).
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub stmt: u32,
    pub flag: u32,
    pub value: bool,
}

/// The statement index of a body's entry stores.
pub const ENTRY: u32 = u32::MAX;

/// One body's plan: ranges of [`Plan`]'s arenas.
#[derive(Clone, Copy, Debug, Default)]
pub struct BodyPlan {
    pub flags: u32,
    pub drops: (u32, u32),
    /// The entry events, then the statement events up to `events.1`.
    pub events: (u32, u32),
    pub entry_end: u32,
    /// The range of [`Plan::live`].
    pub live: (u32, u32),
}

/// The checked program's destruction plans.
#[derive(Default)]
pub struct Plan {
    pub bodies: Vec<BodyPlan>,
    /// `(global statement, op)`, sorted per body by statement.
    pub drops: Vec<(u32, Op)>,
    /// The parts of open destructions.
    pub parts: Vec<Part>,
    /// Per body: its entry events, then its statement events in
    /// statement order.
    pub events: Vec<Event>,
    pub recipes: Recipes,
    pub dropck: Dropck,
    /// Per body, `(entity, runs)`: the loan check's entity (values, then
    /// locals) whose destruction requires its regions over the point
    /// intervals `runs` of [`Plan::runs`].
    pub live: Vec<(u32, u32, u32)>,
    pub runs: Vec<(u32, u32)>,
    /// The bodies the first planning saw: below it, a generic body is a
    /// template, never lowered, whose ops construct no recipe; instance
    /// bodies follow.
    pub base_bodies: usize,
    /// The templates among the later bodies: an imported body decoded
    /// when an instance demanded it ([`crate::monomorphization`]).
    pub late_templates: crate::names::FxMap<usize, ()>,
    /// The types whose destructions' records are made.
    pub settled: settle::Settled,
}

impl Plan {
    /// The bytes the plans and recipes hold.
    fn storage(&self) -> usize {
        use std::mem::size_of;
        self.bodies.len() * size_of::<BodyPlan>()
            + self.drops.len() * size_of::<(u32, Op)>()
            + self.parts.len() * size_of::<Part>()
            + self.events.len() * size_of::<Event>()
            + self.recipes.list.len() * size_of::<recipe::Recipe>()
            + self.recipes.parts.len() * size_of::<u32>()
            + self.live.len() * size_of::<(u32, u32, u32)>()
            + self.runs.len() * size_of::<(u32, u32)>()
    }

    /// Makes the records and layouts the destructions of the bodies not
    /// yet planned read.
    pub fn settle(&mut self, k: &Crate, typed: &mut Typed, b: &Bodies) -> LResult<()> {
        (self.bodies.len()..b.planned()).try_for_each(|at| self.settled.body(k, typed, b, at))
    }

    /// The op of `drop` statement `stmt` of body `at`, if it destroys
    /// anything.
    pub fn op(&self, at: usize, stmt: u32) -> Option<Op> {
        let (lo, hi) = self.bodies.get(at)?.drops;
        let drops = &self.drops[lo as usize..hi as usize];
        let i = drops.partition_point(|&(s, _)| s < stmt);
        drops.get(i).filter(|&&(s, _)| s == stmt).map(|&(_, op)| op)
    }

    /// The events of body `at` after statement `stmt` (or its entry).
    /// The drop-live entities of body `at` with their point intervals.
    pub fn drop_live(&self, at: usize) -> impl Iterator<Item = (u32, &[(u32, u32)])> {
        let (lo, hi) = self.bodies.get(at).map_or((0, 0), |b| b.live);
        self.live[lo as usize..hi as usize]
            .iter()
            .map(|&(e, lo, hi)| (e, &self.runs[lo as usize..hi as usize]))
    }

    /// Releases the drop liveness once the loan check consumed it.
    pub fn release_liveness(&mut self) {
        self.live = Vec::new();
        self.runs = Vec::new();
        for body in &mut self.bodies {
            body.live = (0, 0);
        }
    }

    pub fn events_at(&self, at: usize, stmt: u32) -> &[Event] {
        let Some(body) = self.bodies.get(at) else {
            return &[];
        };
        if stmt == ENTRY {
            return &self.events[body.events.0 as usize..body.entry_end as usize];
        }
        let events = &self.events[body.entry_end as usize..body.events.1 as usize];
        let lo = events.partition_point(|e| e.stmt < stmt);
        let hi = lo + events[lo..].partition_point(|e| e.stmt == stmt);
        &events[lo..hi]
    }
}

/// Where a destroyed value's identity comes from (computed only for a
/// recipe keyed by it).
#[derive(Clone, Copy, Debug)]
enum Want {
    Root(u32),
    Path(u32),
    /// The untracked part of a path.
    Part(u32, Sel),
    Place(Place),
}

/// Reusable per-body scratch.
#[derive(Default)]
pub struct Scratch {
    paths: Vec<Path>,
    /// A path's part to that part's path.
    parts_of: FxMap<(u32, Sel), u32>,
    /// The `(root key, selections)` of the paths being collected.
    keys: Vec<(u32, Vec<Sel>)>,
    /// Per root key, its root path or [`NONE`].
    roots: Vec<u32>,
    /// Per block, the entry state words: maybe-initialized then maybe
    /// uninitialized.
    entry: Vec<u64>,
    reached: Vec<bool>,
    queued: Vec<bool>,
    queue: std::collections::VecDeque<u32>,
    /// The reached blocks in reverse postorder, and its walk's scratch.
    order: Vec<u32>,
    visited: Vec<bool>,
    stack: Vec<(u32, u8)>,
    cur: Vec<u64>,
    sels: Vec<Sel>,
    /// `(sort key, global statement, op)`; a decided op's whole recipes
    /// hold their [`Scratch::wants`] until resolved.
    decisions: Vec<(u32, u32, Op)>,
    /// The type of each destruction a decided op runs glue for, and where
    /// its identity comes from.
    wants: Vec<(TyId, Want)>,
    /// Per root key, its identity once needed, or [`NONE`].
    idents: Vec<RTy>,
    /// Per value, its source node (once a root identity needs it).
    sources: Vec<u32>,
    parts: Vec<Part>,
    entry_end: u32,
    flags: u32,
    /// Per flag, its last event once a statement stored it.
    last: Vec<u32>,
    /// The first event since a statement lowered to an instruction.
    run: usize,
    /// `(entity, block, point)`: the maybe-initialized whole destructions
    /// whose values require regions.
    drop_points: Vec<(u32, u32, u32)>,
    /// The locals whose opaque types may hide their destruction,
    /// ascending: tracked for the drop liveness alone.
    hidden: Vec<u32>,
    /// Per block, its first CFG point (the loan check's numbering), then
    /// the point count.
    first: Vec<u32>,
    live: live::LiveScratch,
    /// Per static, its storage type, built at the first destruction of a
    /// static place (a store into a `static mut` whose type has drop
    /// glue).
    statics: std::cell::OnceCell<FxMap<u32, TyId>>,
    /// The variant tests the flow follows, by block.
    tests: Vec<variants::Test>,
}

/// Plans every body of a crate built with destruction.
pub fn plan_crate(
    k: &Crate,
    typed: &mut Typed,
    b: &Bodies,
    retained: Option<&mut Retained>,
) -> LResult<Plan> {
    let mut plan = Plan {
        dropck: Dropck::new(k, typed),
        ..Plan::default()
    };
    plan.settle(k, typed, b)?;
    let mut own = None;
    let retained = match retained {
        Some(retained) => retained,
        None => own.insert(Retained::empty()),
    };
    let copy = CopyTable::new(typed);
    let mut scratch = Scratch::default();
    plan_bodies_into(
        k,
        typed,
        b,
        &mut plan,
        &copy,
        &mut retained.idents(),
        List::EMPTY,
        &mut scratch,
        true,
    )?;
    Ok(plan)
}

/// Plans the bodies after those `plan` holds (the concrete instances).
pub fn plan_bodies(
    k: &Crate,
    typed: &Typed,
    b: &Bodies,
    plan: &mut Plan,
    retained: Option<&mut Retained>,
) -> LResult<()> {
    let mut own = None;
    let retained = match retained {
        Some(retained) => retained,
        None => own.insert(Retained::empty()),
    };
    let copy = CopyTable::new(typed);
    let mut scratch = Scratch::default();
    plan_bodies_into(
        k,
        typed,
        b,
        plan,
        &copy,
        &mut retained.idents(),
        List::EMPTY,
        &mut scratch,
        false,
    )
}

/// [`plan_bodies`] with a Copy table of the types interned earlier; the
/// new bodies' values have identities `id` (an instance's under its
/// identity arguments `args`).
#[allow(clippy::too_many_arguments)]
pub fn plan_bodies_into(
    k: &Crate,
    typed: &Typed,
    b: &Bodies,
    plan: &mut Plan,
    copy: &CopyTable,
    id: &mut Idents<'_>,
    args: List,
    s: &mut Scratch,
    need_liveness: bool,
) -> LResult<()> {
    if plan.bodies.is_empty() {
        plan.base_bodies = b.planned();
    }
    if plan.recipes.box_def.is_none() {
        plan.recipes.box_def = Some(k.owned_box_def());
    }
    // Checked-only bodies (discriminants) are neither planned nor
    // lowered.
    for at in plan.bodies.len()..b.planned() {
        let template = (at < plan.base_bodies || plan.late_templates.contains_key(&at))
            && !typed.params_of(b.bodies[at].def).is_empty();
        let facts = id.facts_of(b.bodies[at].source).unwrap_or(NONE);
        let mut body = Planner {
            template,
            k,
            typed,
            b,
            at,
            ranges: b.ranges(at),
            copy,
            s,
            plan,
            work: 0,
            drops_start: 0,
            id: &mut *id,
            facts,
            args,
            precise: false,
            follows_tests: !template && typed.layouts.source && k.hosted,
            need_liveness,
        };
        typed.adts.enter_body(b.bodies[at].def);
        let record = body
            .plan_body()
            .and_then(|record| body.check_storage().map(|()| record));
        typed.adts.enter_body(NONE);
        plan.bodies.push(record?);
        plan.note_interior(typed, b, at);
    }
    Ok(())
}

struct Planner<'a, 'r> {
    /// Whether the body is a template, whose glue is never emitted.
    template: bool,
    k: &'a Crate,
    typed: &'a Typed,
    b: &'a Bodies,
    at: usize,
    /// The body's arena ranges ([`Bodies::ranges`]), asked per place.
    ranges: [std::ops::Range<usize>; 5],
    copy: &'a CopyTable,
    s: &'a mut Scratch,
    plan: &'a mut Plan,
    work: u64,
    /// The body's first entry of `plan.drops`.
    drops_start: usize,
    /// The identities of the body's values: its facts body (or
    /// [`NONE`]) and an instance's identity arguments.
    id: &'a mut Idents<'r>,
    facts: u32,
    args: List,
    /// rustc's flow for the precise live drops ([`precise`]): a variant
    /// test's edges uninitialize the paths of the variants it excludes,
    /// a mutable borrow initializes; the plan's flags follow neither.
    precise: bool,
    /// Whether the flow follows variant tests ([`variants`]): a concrete
    /// body's of a hosted unit.
    follows_tests: bool,
    /// Whether the loan checker will read `plan.live` for these bodies.
    need_liveness: bool,
}

impl Planner<'_, '_> {
    fn ranges(&self) -> [std::ops::Range<usize>; 5] {
        self.ranges.clone()
    }

    /// Fails once the plan and this body's pending parts exceed
    /// [`MAX_STORAGE`].
    fn check_storage(&self) -> LResult<()> {
        let pending = self.s.parts.len() * std::mem::size_of::<Part>();
        if (self.plan.storage() + pending) as u64 > self.k.room(MAX_STORAGE) {
            return Err(self.limit_error(STORAGE_LIMIT));
        }
        Ok(())
    }

    #[inline]
    fn charge(&mut self, units: u64) -> LResult<()> {
        self.work += units;
        if self.work > self.k.room(MAX_WORK) {
            return Err(self.limit_error(LIMIT));
        }
        Ok(())
    }

    /// A limit diagnostic at the body's source.
    fn limit_error(&self, message: &'static str) -> LowerError {
        LowerError::at_body(self.k, self.b, self.at, message)
    }

    fn needs_drop(&self, ty: TyId) -> bool {
        ty != NONE && self.typed.layouts.get(ty).needs_drop()
    }

    fn plan_body(&mut self) -> LResult<BodyPlan> {
        let [locals, _, stmts, blocks, _] = self.ranges();
        let drops_start = self.plan.drops.len() as u32;
        self.drops_start = drops_start as usize;
        let events_start = self.plan.events.len() as u32;
        let live_start = self.plan.live.len() as u32;
        let mut record = BodyPlan {
            flags: 0,
            drops: (drops_start, drops_start),
            events: (events_start, events_start),
            entry_end: events_start,
            live: (live_start, live_start),
        };
        let mut drops = self.b.stmts[stmts.clone()]
            .iter()
            .filter_map(|s| match s.kind {
                StmtKind::Drop { place, .. } => Some(place),
                _ => None,
            })
            .peekable();
        if drops.peek().is_none() {
            self.root_recipes();
            return Ok(record);
        }
        // Destroying a local that needs none: its opaque type hid whether
        // it does. An instance's copy keeps such statements too.
        self.s.hidden.clear();
        if self.at < self.plan.base_bodies && !self.typed.opaques.decls.is_empty() {
            let base = locals.start;
            let hidden = drops.filter_map(|place| match place {
                Place::Local(l) if !self.needs_drop(self.b.locals[base + l as usize].ty) => Some(l),
                _ => None,
            });
            let mut hidden: Vec<u32> = hidden.collect();
            hidden.sort_unstable();
            hidden.dedup();
            self.s.hidden = hidden;
        }
        self.s.wants.clear();
        self.s.sources.clear();
        self.s.idents.clear();
        self.s
            .idents
            .resize(locals.len() + self.ranges()[1].len(), NONE);
        self.collect_paths(locals.len())?;
        self.flow(blocks.len())?;
        self.decide(blocks.len())?;
        if self.need_liveness {
            self.drop_live(blocks.len())?;
            record.live.1 = self.plan.live.len() as u32;
        }
        self.events(blocks.len())?;
        record.flags = self.s.flags;
        record.drops.1 = self.plan.drops.len() as u32;
        record.events.1 = self.plan.events.len() as u32;
        record.entry_end = self.s.entry_end;
        Ok(record)
    }

    // ----- paths -----

    /// The root key and selections of `place` up to its first projection
    /// a path cannot follow, and whether that is all of it; `None`
    /// through a dereference or outside any owner.
    fn place_key(&mut self, mut place: Place) -> Option<(u32, bool)> {
        let [locals, _, _, _, projections] = self.ranges();
        self.s.sels.clear();
        let mut exact = true;
        let root = loop {
            match place {
                Place::Local(local) => break local,
                Place::Temporary(v) => break (locals.len() + v as usize) as u32,
                Place::Static(_) => return None,
                Place::Projection(p) => {
                    let proj = self.b.projections[projections.start + p as usize];
                    match proj.kind {
                        ProjKind::Deref { .. } if self.is_box(self.place_ty(proj.base)) => {
                            self.s.sels.push(Sel::Deref)
                        }
                        ProjKind::Deref { .. } => return None,
                        ProjKind::Field(at) => self.s.sels.push(Sel::Field(at)),
                        ProjKind::Element(at) => {
                            match self.run_length(self.place_ty(proj.base), proj.ty) {
                                // An empty rest binding moves nothing.
                                0 => {
                                    self.s.sels.clear();
                                    exact = false;
                                }
                                n => self.s.sels.push(Sel::Elements(at, at + n)),
                            }
                        }
                        ProjKind::Index(_)
                        | ProjKind::FromEnd { .. }
                        | ProjKind::Subslice { .. }
                        | ProjKind::Range { .. } => {
                            self.s.sels.clear();
                            exact = false;
                        }
                    }
                    place = proj.base;
                }
            }
        };
        self.s.sels.reverse();
        Some((root, exact))
    }

    fn root_ty(&self, root: u32) -> TyId {
        let [locals, values, _, _, _] = self.ranges();
        if (root as usize) < locals.len() {
            self.b.locals[locals.start + root as usize].ty
        } else {
            self.b.values[values.start + root as usize - locals.len()].ty
        }
    }

    /// Whether root key `root` owns its value: a non-view local or a
    /// temporary whose type needs destruction.
    fn is_owner(&self, root: u32) -> bool {
        let [locals, values, _, _, _] = self.ranges();
        if (root as usize) < locals.len() {
            let l = self.b.locals[locals.start + root as usize];
            l.role != Role::View && self.needs_drop(l.ty)
        } else {
            self.needs_drop(self.b.values[values.start + root as usize - locals.len()].ty)
        }
    }

    /// Whether reading `place`, of type `ty`, moves it. A revealed type of
    /// a hidden owner's does though it may be `Copy`: the opaque type it
    /// was is not (hashbrown's `HashMap::insert` moves an `impl Fn(&K) ->
    /// bool` that only holds a reference).
    fn moves(&self, mut place: Place, ty: TyId) -> bool {
        if !self.copy.is_copy(self.typed, ty) {
            return true;
        }
        if self.s.hidden.is_empty() || !self.typed.opaques.concealing.contains_key(&ty) {
            return false;
        }
        let projections = self.ranges()[4].start;
        while let Place::Projection(p) = place {
            place = self.b.projections[projections + p as usize].base;
        }
        matches!(place, Place::Local(l) if self.s.hidden.binary_search(&l).is_ok())
    }

    /// Whether root key `root` has paths: an owner, or a local whose
    /// opaque type may hide that it is one.
    fn is_tracked(&self, root: u32) -> bool {
        self.is_owner(root) || self.s.hidden.binary_search(&root).is_ok()
    }

    /// Records the key of `place` and its prefixes, when an owner roots it.
    fn note(&mut self, place: Place) {
        let Some((root, _)) = self.place_key(place) else {
            return;
        };
        if !self.is_tracked(root) {
            return;
        }
        if self.s.roots[root as usize] == NONE {
            // Its number follows once all are sorted.
            self.s.roots[root as usize] = 0;
            self.s.keys.push((root, Vec::new()));
        }
        for len in 1..=self.s.sels.len() {
            self.s.keys.push((root, self.s.sels[..len].to_vec()));
        }
    }

    /// Collects the body's paths and numbers them.
    fn collect_paths(&mut self, local_count: usize) -> LResult<()> {
        let [_, values, stmts, _, _] = self.ranges();
        self.s.parts_of.clear();
        self.s.keys.clear();
        self.s.paths.clear();
        self.s.roots.clear();
        self.s.roots.resize(values.len() + local_count, NONE);
        for local in 0..local_count as u32 {
            self.note(Place::Local(local));
        }
        for at in stmts.clone() {
            let stmt = self.b.stmts[at];
            match stmt.kind {
                StmtKind::Store { place, .. } | StmtKind::Drop { place, .. } => self.note(place),
                StmtKind::Value(v) => {
                    let value = self.b.values[values.start + v as usize];
                    if let Rvalue::Read(place) = value.rvalue
                        && self.moves(place, value.ty)
                    {
                        self.note(place);
                    }
                }
                _ => {}
            }
        }
        self.charge(stmts.len() as u64)?;
        let mut keys = std::mem::take(&mut self.s.keys);
        keys.sort_unstable();
        keys.dedup();
        let tested = match self.follows_tests {
            true => self.note_tests(&keys)?,
            false => Vec::new(),
        };
        if !tested.is_empty() {
            keys.extend_from_slice(&tested);
            keys.sort_unstable();
        }
        let mut tested = tested.iter().peekable();
        if arrays::split_runs(&mut keys) {
            keys.sort_unstable();
        }
        let mut stack: Vec<u32> = Vec::new();
        for (id, key) in keys.iter().enumerate() {
            let id = id as u32;
            // The open ancestors of this path are its prefixes.
            while let Some(&top) = stack.last() {
                let (root, sels) = &keys[top as usize];
                if *root == key.0 && key.1.starts_with(sels) {
                    break;
                }
                self.s.paths[top as usize].end = id;
                stack.pop();
            }
            let (sel, ty, parent) = match stack.last() {
                None => {
                    self.s.roots[key.0 as usize] = id;
                    (Sel::Field(0), self.root_ty(key.0), NONE)
                }
                Some(&parent) => {
                    let sel = *key.1.last().expect("a child selects");
                    let ty = self.select_ty(self.s.paths[parent as usize].ty, sel);
                    self.s.parts_of.insert((parent, sel), id);
                    (sel, ty, parent)
                }
            };
            self.s.paths.push(Path {
                ty,
                ident: NONE,
                parent,
                root: key.0,
                sel,
                end: id + 1,
                flag: NONE,
                tested: tested.next_if_eq(&key).is_some(),
            });
            stack.push(id);
        }
        let count = keys.len() as u32;
        for top in stack {
            self.s.paths[top as usize].end = count;
        }
        self.s.keys = keys;
        if self.follows_tests {
            self.number_tests();
        }
        Ok(())
    }

    /// The type a selection makes from a value of type `ty` ([`NONE`]
    /// when unknown). A generic aggregate's field is its template's type,
    /// a bare parameter's being the aggregate's argument (a template
    /// body's `Poll<Option<Result<T, E>>>` path through `Ready.0`,
    /// `Some.0` and `Ok.0`: core's `task/poll.rs` `map_ok`).
    fn select_ty(&self, ty: TyId, sel: Sel) -> TyId {
        use crate::types::ty::TyKind;
        let types = &self.typed.types;
        if ty == NONE {
            return NONE;
        }
        match (types.kind(ty), sel) {
            (TyKind::Tuple(list), Sel::Field(at)) => types.list(list)[at as usize],
            (TyKind::Closure { id, targs, .. }, Sel::Field(at)) => types
                .closure_env(id, targs)
                .and_then(|f| f.get(at as usize).copied())
                .unwrap_or(NONE),
            (TyKind::Array { elem, .. }, Sel::Elements(..)) => elem,
            (TyKind::Adt { targs, .. }, Sel::Deref) => {
                types.list(targs).first().copied().unwrap_or(NONE)
            }
            (TyKind::Adt { targs, .. }, Sel::Field(at)) => {
                let adts = &self.typed.adts;
                let adt = adts.of_ty(types, ty).expect("an aggregate");
                let first = adts.variants[adts.adts[adt as usize].first as usize].first;
                let field = adts.fields[(first + at) as usize].ty;
                match types.kind(field) {
                    TyKind::Param { index, .. } if types.has_params(ty) => types
                        .list(targs)
                        .get(index as usize)
                        .copied()
                        .unwrap_or(field),
                    _ => field,
                }
            }
            _ => NONE,
        }
    }

    // ----- identities -----

    /// The identity of root key `root`'s value: its binding's or its
    /// node's region type in the body's facts (under an instance's
    /// identity arguments), else its erased type.
    fn root_ident(&mut self, root: u32) -> RTy {
        let known = self.s.idents[root as usize];
        if known != NONE {
            return known;
        }
        let [locals, values, stmts, _, _] = self.ranges();
        let mut found = None;
        if self.facts != NONE {
            if (root as usize) < locals.len() {
                let l = self.b.locals[locals.start + root as usize];
                if l.def != NONE {
                    found = self.id.local(self.facts, l.def);
                }
                if found.is_none() {
                    found = self.id.node(self.facts, l.source);
                }
            } else {
                if self.s.sources.is_empty() {
                    self.s.sources.resize(values.len(), NONE);
                    for stmt in &self.b.stmts[stmts] {
                        if let StmtKind::Value(v) = stmt.kind {
                            self.s.sources[v as usize] = stmt.source;
                        }
                    }
                }
                let node = self.s.sources[root as usize - locals.len()];
                if node != NONE {
                    found = self.id.node(self.facts, node);
                }
            }
        }
        let ty = self.root_ty(root);
        // A node's identity of another shape is not the value's (a
        // by-value receiver's temporary is sourced at its call:
        // `v.clone().try_into().unwrap_or(..)` keyed the vector's glue
        // by the call's `Result` identity, and the `Result`'s by it).
        let ident = match found.map(|ident| self.id.subst(ident, self.args)) {
            Some(ident) if same_head(&self.typed.types, ty, &self.id.rt.t, ident) => {
                self.constructed_ident(root, ident)
            }
            _ => self.id.erased(self.typed, ty),
        };
        self.s.idents[root as usize] = ident;
        ident
    }

    /// Identity `ident` of root `root`'s value, whose type arguments a
    /// constructor's arguments gave: the first one passed for a parameter
    /// is the parameter's (`Pair(Count(&mut a), Count(&mut b))` holds the
    /// first count's lifetimes; `repeated-cleanup`).
    fn constructed_ident(&mut self, root: u32, ident: RTy) -> RTy {
        use crate::types::ty::TyKind;
        let [locals, values, _, _, _] = self.ranges();
        let TyKind::Adt { def, args, targs } = self.id.rt.kind(ident) else {
            return ident;
        };
        let value = match (root as usize).checked_sub(locals.len()) {
            Some(value) if targs != List::EMPTY => self.b.values[values.start + value],
            _ => return ident,
        };
        let Rvalue::Call {
            callee, args: list, ..
        } = value.rvalue
        else {
            return ident;
        };
        let typed = self.typed;
        let variant = match self.b.values[values.start + callee as usize].rvalue {
            Rvalue::Function(def) => typed.adts.variant_of.get(&def).copied(),
            _ => None,
        };
        let Some(variant) = variant else {
            return ident;
        };
        let mut items: Vec<RTy> = self.id.rt.list(targs).to_vec();
        let mut given = vec![false; items.len()];
        let first = list as usize + 1;
        for (at, field) in typed.adts.variant_fields(variant).iter().enumerate() {
            let TyKind::Param { index, .. } = typed.types.kind(field.ty) else {
                continue;
            };
            let index = index as usize;
            if given.get(index).is_none_or(|&given| given) {
                continue;
            }
            given[index] = true;
            let mut value = self.b.args[first + at] as usize;
            if let Rvalue::Constrain(inner) = self.b.values[values.start + value].rvalue {
                value = inner as usize;
            }
            items[index] = self.root_ident((locals.len() + value) as u32);
        }
        let targs = self.id.rt.t.intern_list(&items);
        self.id.rt.t.intern(TyKind::Adt { def, args, targs })
    }

    /// The identity of path `path`'s value, memoized along its prefixes.
    fn path_ident(&mut self, path: u32) -> RTy {
        let mut chain = Vec::new();
        let mut q = path;
        while q != NONE && self.s.paths[q as usize].ident == NONE {
            chain.push(q);
            q = self.s.paths[q as usize].parent;
        }
        for &q in chain.iter().rev() {
            let Path {
                ty,
                sel,
                parent,
                root,
                ..
            } = self.s.paths[q as usize];
            let ident = match parent {
                NONE => self.root_ident(root),
                parent => {
                    let base = self.s.paths[parent as usize].ident;
                    self.select_ident(base, sel, ty)
                }
            };
            self.s.paths[q as usize].ident = ident;
        }
        self.s.paths[path as usize].ident
    }

    /// The identity a destruction of a `ty` value wants.
    fn want_ident(&mut self, ty: TyId, want: Want) -> RTy {
        match want {
            Want::Root(root) => self.root_ident(root),
            Want::Path(path) => self.path_ident(path),
            Want::Part(path, sel) => {
                let base = self.path_ident(path);
                self.select_ident(base, sel, ty)
            }
            Want::Place(place) => self.place_ident(place),
        }
    }

    /// The identity of the part `sel` (of type `ty`) of a value with
    /// identity `ident`.
    fn select_ident(&mut self, ident: RTy, sel: Sel, ty: TyId) -> RTy {
        use crate::types::ty::TyKind;
        let out = match (self.id.rt.kind(ident), sel) {
            (TyKind::Adt { .. }, Sel::Field(at)) => self.id.field(self.typed, ident, at),
            (_, Sel::Field(at)) => self.id.component(ident, at),
            (_, Sel::Elements(..)) => self.id.component(ident, 0),
            (TyKind::Adt { targs, .. }, Sel::Deref) => {
                self.id.rt.list(targs).first().copied().unwrap_or(NONE)
            }
            (_, Sel::Deref) => NONE,
        };
        match out {
            NONE => self.id.erased(self.typed, ty),
            out => out,
        }
    }

    /// The identity of the value at `place`.
    fn place_ident(&mut self, place: Place) -> RTy {
        let [locals, _, _, _, projections] = self.ranges();
        let mut chain = Vec::new();
        let mut at = place;
        let root = loop {
            match at {
                Place::Local(l) => break l,
                Place::Temporary(v) => break (locals.len() + v as usize) as u32,
                Place::Static(_) => {
                    let ty = self.place_ty(place);
                    return self.id.erased(self.typed, ty);
                }
                Place::Projection(p) => {
                    chain.push(p);
                    at = self.b.projections[projections.start + p as usize].base;
                }
            }
        };
        let mut ident = self.root_ident(root);
        for &p in chain.iter().rev() {
            let proj = self.b.projections[projections.start + p as usize];
            ident = match proj.kind {
                ProjKind::Field(at) => self.select_ident(ident, Sel::Field(at), proj.ty),
                ProjKind::Element(_) | ProjKind::Index(_) | ProjKind::FromEnd { .. } => {
                    self.select_ident(ident, arrays::ELEMENT, proj.ty)
                }
                ProjKind::Deref { .. } => match self.id.referent(ident) {
                    NONE => self.id.erased(self.typed, proj.ty),
                    referent => referent,
                },
                ProjKind::Subslice { .. } | ProjKind::Range { .. } => {
                    self.id.erased(self.typed, proj.ty)
                }
            };
        }
        ident
    }

    /// The path `place` names exactly, or its nearest enclosing path and
    /// `false`.
    fn path_of(&mut self, place: Place) -> Option<(u32, bool)> {
        let (root, exact) = self.place_key(place)?;
        let path = self.path_at(root, &self.s.sels)?;
        Some((path, exact))
    }

    /// The path of the part `sels` select from root key `root`.
    fn path_at(&self, root: u32, sels: &[Sel]) -> Option<u32> {
        let whole = self.s.roots[root as usize];
        if whole == NONE {
            return None;
        }
        let part = |path, sel: &Sel| self.s.parts_of.get(&(path, *sel)).copied();
        sels.iter().try_fold(whole, part)
    }

    // ----- dataflow -----

    fn words(&self) -> usize {
        self.s.paths.len().div_ceil(64)
    }

    /// Sets the subtree `path..end` initialized or uninitialized in
    /// `state`, a word at a time.
    fn set_subtree(state: &mut [u64], words: usize, path: u32, end: u32, init: bool) {
        let (lo, hi) = (path as usize, end as usize);
        let mut w = lo / 64;
        while w * 64 < hi {
            let from = lo.max(w * 64) - w * 64;
            let to = hi.min(w * 64 + 64) - w * 64;
            let mask = (u64::MAX >> (64 - (to - from))) << from;
            let (set, clear) = if init { (w, words + w) } else { (words + w, w) };
            state[set] |= mask;
            state[clear] &= !mask;
            w += 1;
        }
    }

    /// Sets the subtree of the path `place` names exactly, charging its
    /// words.
    fn apply(&mut self, state: &mut [u64], place: Place, init: bool) -> LResult<()> {
        if let Some((path, end)) = self.subtree_of(place) {
            self.charge(u64::from(end - path) / 64 + 1)?;
            Self::set_subtree(state, self.words(), path, end, init);
        }
        Ok(())
    }

    /// Applies statement `at` to `state`.
    fn transfer(&mut self, at: usize, state: &mut [u64]) -> LResult<()> {
        let [locals, values, _, _, _] = self.ranges();
        let stmt = self.b.stmts[at];
        match stmt.kind {
            StmtKind::Live(local) => {
                let role = self.b.locals[locals.start + local as usize].role;
                let init = matches!(role, Role::Parameter(_));
                self.apply(state, Place::Local(local), init)?;
            }
            StmtKind::Dead(local) => self.apply(state, Place::Local(local), false)?,
            StmtKind::EndStorage { first, last } => {
                let mut local = last;
                loop {
                    self.apply(state, Place::Local(local), false)?;
                    if local == first {
                        break;
                    }
                    local = self.b.locals[locals.start + local as usize].parent;
                    if local == NONE {
                        break;
                    }
                }
            }
            StmtKind::Store { place, .. } => self.apply(state, place, true)?,
            StmtKind::Drop {
                place,
                replace: false,
            } => self.apply(state, place, false)?,
            StmtKind::Value(v) => {
                let value = self.b.values[values.start + v as usize];
                if let Rvalue::Read(place) = value.rvalue
                    && self.moves(place, value.ty)
                {
                    self.apply(state, place, false)?;
                }
                // rustc's flow for the precise live drops: a mutable or raw
                // borrow may initialize the place (rust-lang/rust#90752).
                if self.precise
                    && let Rvalue::Borrow(place) = value.rvalue
                    && matches!(
                        self.typed.types.kind(value.ty),
                        crate::types::ty::TyKind::Reference { mutable: true, .. }
                            | crate::types::ty::TyKind::Pointer { .. }
                    )
                {
                    self.apply(state, place, true)?;
                }
                // An owning temporary is initialized by its evaluation.
                let root = self.s.roots[locals.len() + v as usize];
                if root != NONE {
                    let end = self.s.paths[root as usize].end;
                    self.charge(u64::from(end - root) / 64 + 1)?;
                    Self::set_subtree(state, self.words(), root, end, true);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn successors(term: Term) -> [u32; 2] {
        match term {
            Term::Jump(t) => [t, NONE],
            Term::FalseEdge { real, imaginary } => [real, imaginary],
            Term::Branch { then, els, .. } => [then, els],
            Term::Unwind { next, cleanup, .. } | Term::Cleanup { next, cleanup, .. } => {
                [next, cleanup]
            }
            Term::Suspend { next, cancel, .. } => [next, cancel],
            Term::Return(_) | Term::Unreachable | Term::Open | Term::Resume | Term::Cancelled => {
                [NONE, NONE]
            }
        }
    }

    /// The maybe-initialized and maybe-uninitialized paths at each
    /// reached block's entry.
    fn flow(&mut self, count: usize) -> LResult<()> {
        let [_, _, _, blocks, _] = self.ranges();
        let words = self.words();
        let cells = 2 * words;
        // The entry states are body construction's 16-byte cells (a
        // block's two words per 64 paths), under the initialization
        // analysis's bound.
        if count as u64 * words as u64 > self.k.room(crate::ownership::MAX_CELLS) {
            return Err(self.limit_error(STATE_LIMIT));
        }
        self.s.entry.clear();
        self.s.entry.resize(count * cells, 0);
        self.s.reached.clear();
        self.s.reached.resize(count, false);
        self.s.queued.clear();
        self.s.queued.resize(count, false);
        self.s.queue.clear();
        // Everything is uninitialized at entry.
        for p in 0..self.s.paths.len() {
            self.s.entry[words + p / 64] |= 1u64 << (p % 64);
        }
        self.s.reached[0] = true;
        self.s.queued[0] = true;
        self.s.queue.push_back(0);
        let mut cur = std::mem::take(&mut self.s.cur);
        let mut edge = Vec::new();
        while let Some(block) = self.s.queue.pop_front() {
            self.s.queued[block as usize] = false;
            cur.clear();
            cur.extend_from_slice(
                &self.s.entry[block as usize * cells..(block as usize + 1) * cells],
            );
            let record = self.b.blocks[blocks.start + block as usize];
            self.charge(u64::from(record.end - record.first) + cells as u64)?;
            for at in record.first..record.end {
                self.transfer(at as usize, &mut cur)?;
            }
            let tested = if self.precise {
                self.tested_variant(record.term)
            } else if self.follows_tests {
                self.test_of(block)
            } else {
                None
            };
            let unmade = self.unmade_result(record);
            for (succ, then) in Self::successors(record.term).into_iter().zip([true, false]) {
                if succ == NONE {
                    continue;
                }
                if let (Some(root), false) = (unmade, then) {
                    let end = self.s.paths[root as usize].end;
                    Self::set_subtree(&mut cur, words, root, end, false);
                }
                let out = match tested {
                    Some((path, variant)) => {
                        edge.clone_from(&cur);
                        if self.precise {
                            self.exclude_variants(&mut edge, path, variant, then)?;
                        } else {
                            self.leave_variants(&mut edge, (path, variant), then)?;
                        }
                        &edge
                    }
                    None => &cur,
                };
                let base = succ as usize * cells;
                let target = &mut self.s.entry[base..base + cells];
                let first = !self.s.reached[succ as usize];
                let mut changed = first;
                for (t, &c) in target.iter_mut().zip(out.iter()) {
                    let joined = if first { c } else { *t | c };
                    changed |= joined != *t;
                    *t = joined;
                }
                self.s.reached[succ as usize] = true;
                if changed && !self.s.queued[succ as usize] {
                    self.s.queued[succ as usize] = true;
                    self.s.queue.push_back(succ);
                }
            }
        }
        self.s.cur = cur;
        Ok(())
    }

    /// The root path of the owning result of the call that ends `block`,
    /// which is not made when the call unwinds.
    fn unmade_result(&self, block: Block) -> Option<u32> {
        let (Term::Unwind { .. }, true) = (block.term, block.first < block.end) else {
            return None;
        };
        let StmtKind::Value(v) = self.b.stmts[block.end as usize - 1].kind else {
            return None;
        };
        let locals = self.ranges[0].len();
        Some(self.s.roots[locals + v as usize]).filter(|&root| root != NONE)
    }

    /// The tracked enum path and variant a branch's condition tests
    /// (rustc's discriminant switch), if any.
    fn tested_variant(&mut self, term: Term) -> Option<(u32, u32)> {
        let Term::Branch { cond, .. } = term else {
            return None;
        };
        let values = self.ranges()[1].start;
        let Rvalue::IsVariant { variant, place } = self.b.values[values + cond as usize].rvalue
        else {
            return None;
        };
        match self.path_of(place) {
            Some((path, true)) if self.s.paths[path as usize].end > path + 1 => {
                Some((path, variant))
            }
            _ => None,
        }
    }

    /// rustc's switch edge effect: uninitializes the children of enum
    /// path `path` that belong to the variants the edge excludes (all but
    /// `variant` on its `then` edge, `variant` on the other).
    fn exclude_variants(
        &mut self,
        state: &mut [u64],
        path: u32,
        variant: u32,
        then: bool,
    ) -> LResult<()> {
        let adts = &self.typed.adts;
        let Some(adt) = adts.of_ty(&self.typed.types, self.s.paths[path as usize].ty) else {
            return Ok(());
        };
        let a = adts.adts[adt as usize];
        if !a.is_enum || !(a.first..a.first + a.count).contains(&variant) {
            return Ok(());
        }
        let start = adts.variants[a.first as usize].first;
        let v = adts.variants[variant as usize];
        let active = v.first - start..v.first + v.count - start;
        let (words, end) = (self.words(), self.s.paths[path as usize].end);
        self.charge(u64::from(end - path))?;
        let mut next = path + 1;
        while next < end {
            let child = self.s.paths[next as usize];
            if let Sel::Field(index) = child.sel
                && active.contains(&index) != then
            {
                Self::set_subtree(state, words, next, child.end, false);
            }
            next = child.end;
        }
        Ok(())
    }

    // ----- decisions -----

    /// Replays the reached blocks in execution order, which numbers the
    /// flags, and decides each destruction.
    fn decide(&mut self, count: usize) -> LResult<()> {
        let [_, _, _, blocks, _] = self.ranges();
        let words = self.words();
        let cells = 2 * words;
        self.s.flags = 0;
        self.s.decisions.clear();
        self.s.parts.clear();
        self.s.drop_points.clear();
        self.s.first.clear();
        let mut point = 0u32;
        for block in 0..count {
            self.s.first.push(point);
            let record = self.b.blocks[blocks.start + block];
            point += record.end - record.first + 1;
        }
        self.s.first.push(point);
        let mut cur = std::mem::take(&mut self.s.cur);
        let mut order = std::mem::take(&mut self.s.order);
        crate::bodies::reverse_postorder_all(
            &self.b.blocks[blocks.clone()],
            &mut self.s.visited,
            &mut self.s.stack,
            &mut order,
        );
        for &block in &order {
            let block = block as usize;
            if !self.s.reached[block] {
                continue;
            }
            cur.clear();
            cur.extend_from_slice(&self.s.entry[block * cells..(block + 1) * cells]);
            let record = self.b.blocks[blocks.start + block];
            self.charge(u64::from(record.end - record.first))?;
            for at in record.first..record.end {
                if let StmtKind::Drop { place, .. } = self.b.stmts[at as usize].kind {
                    self.decide_drop(at, place, &cur)?;
                    if self.need_liveness {
                        let point = self.s.first[block] + (at - record.first);
                        self.note_drop_point(block as u32, point, place, &cur);
                    }
                }
                self.transfer(at as usize, &mut cur)?;
            }
            // The entry's uninitialized half is consumed: it holds the
            // block's exit initialization for the drop liveness.
            let exit = block * cells + words;
            self.s.entry[exit..exit + words].copy_from_slice(&cur[..words]);
        }
        self.s.order = order;
        self.s.cur = cur;
        // Recipes are constructed in root order: each recipe root's whole
        // type, then the root's decided destructions in path order; the
        // untracked destructions follow in statement order.
        let mut decisions = std::mem::take(&mut self.s.decisions);
        decisions.sort_unstable_by_key(|&(key, stmt, _)| (key, stmt));
        let roots = self.recipe_roots();
        let calls = self.call_initializers();
        let first = self.plan.drops.len();
        let mut next = 0;
        for root in roots.into_iter().chain([u32::MAX]) {
            // An untracked destruction's key is `u32::MAX`.
            while let Some(&(key, stmt, op)) = decisions.get(next)
                && match key {
                    u32::MAX => root == u32::MAX,
                    path => self.s.paths[path as usize].root < root,
                }
            {
                let op = self.resolve(op);
                self.plan.drops.push((stmt, op));
                next += 1;
            }
            if root != u32::MAX {
                self.root_recipe(root, &calls);
            }
        }
        self.plan.drops[first..].sort_unstable_by_key(|&(stmt, _)| stmt);
        self.s.decisions = decisions;
        // The resolved parts are the plan's now.
        self.s.parts.clear();
        Ok(())
    }

    /// The recipes of a body without destructions, all of whose values
    /// move out: those of its roots.
    fn root_recipes(&mut self) {
        if self.template || self.facts == NONE {
            return;
        }
        let roots = self.recipe_roots();
        if roots.is_empty() {
            return;
        }
        let [locals, values, _, _, _] = self.ranges();
        self.s.sources.clear();
        self.s.idents.clear();
        self.s.idents.resize(locals.len() + values.len(), NONE);
        let calls = self.call_initializers();
        for root in roots {
            self.root_recipe(root, &calls);
        }
    }

    /// The recipe of root `root`'s whole type, then, for a local a call
    /// initializes (`calls`), of the call result's own identity (the
    /// reference: `hidden-projected-field`'s `f` and `g` are 1 and 3). A
    /// value that only moves has one only where its lifetimes tell it from
    /// the glue another body destroys it by (`moved-offsets`).
    fn root_recipe(&mut self, root: u32, calls: &FxMap<u32, u32>) {
        for root in [Some(root), calls.get(&root).copied()]
            .into_iter()
            .flatten()
        {
            let ty = self.root_ty(root);
            if !Recipes::by_record(self.typed, ty)
                && self.root_ident(root) != self.id.erased(self.typed, ty)
            {
                self.recipe(ty, Want::Root(root));
            }
        }
    }

    /// Each owning local's initializing call: the value root of the call
    /// (before its coercion) its first store writes, when the call's
    /// type is keyed by identity.
    fn call_initializers(&self) -> FxMap<u32, u32> {
        let [locals, values, stmts, _, _] = self.ranges();
        let mut out = FxMap::default();
        let mut stored: FxMap<u32, ()> = FxMap::default();
        for stmt in &self.b.stmts[stmts] {
            let StmtKind::Store {
                place: Place::Local(l),
                value,
            } = stmt.kind
            else {
                continue;
            };
            if stored.insert(l, ()).is_some() || !self.is_owner(l) {
                continue;
            }
            let mut v = value as usize;
            if let Rvalue::Constrain(inner) = self.b.values[values.start + v].rvalue {
                v = inner as usize;
            }
            let value = self.b.values[values.start + v];
            let Rvalue::Call { callee, .. } = value.rvalue else {
                continue;
            };
            // A constructor's result is the local itself
            // (`partly-moved-generic-wrapper`).
            let constructor = match self.b.values[values.start + callee as usize].rvalue {
                Rvalue::Function(def) => matches!(
                    self.k.defs[def as usize].kind,
                    DefKind::Constructor | DefKind::Variant
                ),
                _ => false,
            };
            if !constructor && !Recipes::by_record(self.typed, value.ty) {
                out.insert(l, (locals.len() + v) as u32);
            }
        }
        out
    }

    /// The roots whose whole types have recipes, in root order: each
    /// owning local and each call argument's temporary (the value before
    /// the argument's coercion) whose type needs destruction.
    fn recipe_roots(&mut self) -> Vec<u32> {
        let [locals, values, _, _, _] = self.ranges();
        let mut roots: Vec<u32> = (0..locals.len() as u32)
            .filter(|&l| self.is_owner(l))
            .collect();
        let first = roots.len();
        for v in values.clone() {
            let Rvalue::Call { args, .. } = self.b.values[v].rvalue else {
                continue;
            };
            let n = self.b.args[args as usize] as usize;
            for &a in &self.b.args[args as usize + 1..args as usize + 1 + n] {
                let mut a = a as usize;
                if let Rvalue::Constrain(inner) = self.b.values[values.start + a].rvalue {
                    a = inner as usize;
                }
                if self.needs_drop(self.b.values[values.start + a].ty) {
                    roots.push((locals.len() + a) as u32);
                }
            }
        }
        roots[first..].sort_unstable();
        roots.dedup();
        roots
    }

    /// The glue recipe of a `ty` value whose identity `want` names,
    /// constructed for a lowered body only (a template's has none, so glue
    /// numbers follow concrete bodies).
    fn recipe(&mut self, ty: TyId, want: Want) -> u32 {
        if self.template {
            return NONE;
        }
        let ident = match Recipes::by_record(self.typed, ty) {
            true => NONE,
            false => self.want_ident(ty, want),
        };
        self.plan.recipes.construct(self.typed, self.id, ty, ident)
    }

    /// Records a destruction's type and identity source until its recipe
    /// is constructed.
    fn want(&mut self, ty: TyId, want: Want) -> u32 {
        self.s.wants.push((ty, want));
        (self.s.wants.len() - 1) as u32
    }

    /// Constructs the recipes of a decided op in part order and copies
    /// its parts into the plan.
    fn resolve(&mut self, op: Op) -> Op {
        match op {
            Op::Whole { recipe: want, flag } => {
                let (ty, want) = self.s.wants[want as usize];
                Op::Whole {
                    recipe: self.recipe(ty, want),
                    flag,
                }
            }
            Op::Nothing => Op::Nothing,
            Op::Interval {
                lo,
                hi,
                recipe: want,
                flag,
            } => {
                let (ty, want) = self.s.wants[want as usize];
                Op::Interval {
                    lo,
                    hi,
                    recipe: self.recipe(ty, want),
                    flag,
                }
            }
            Op::Box {
                first,
                recipe: want,
                flag,
            } => {
                let (ty, want) = self.s.wants[want as usize];
                let recipe = self.recipe(ty, want);
                let part = self.s.parts[first as usize];
                let op = self.resolve(part.op);
                let first = self.plan.parts.len() as u32;
                self.plan.parts.push(Part { offset: 0, op });
                Op::Box {
                    first,
                    recipe,
                    flag,
                }
            }
            Op::Fields { first, end }
            | Op::Variants { first, end, .. }
            | Op::Elements { first, end } => {
                let start = self.plan.parts.len() as u32;
                self.plan.parts.resize(
                    start as usize + (end - first) as usize,
                    Part {
                        offset: 0,
                        op: Op::Fields { first: 0, end: 0 },
                    },
                );
                for (k, at) in (first..end).enumerate() {
                    let part = self.s.parts[at as usize];
                    let op = self.resolve(part.op);
                    self.plan.parts[start as usize + k] = Part {
                        offset: part.offset,
                        op,
                    };
                }
                let (first, end) = (start, start + (end - first));
                match op {
                    Op::Variants { flag, .. } => Op::Variants { first, end, flag },
                    Op::Elements { .. } => Op::Elements { first, end },
                    _ => Op::Fields { first, end },
                }
            }
        }
    }

    fn decide_drop(&mut self, at: u32, place: Place, state: &[u64]) -> LResult<()> {
        // An instance's copy keeps its template's destructions of
        // parameter-typed places that its arguments make trivial.
        if !self.typed.layouts.get(self.place_ty(place)).needs_drop() {
            return Ok(());
        }
        let (path, exact) = self.path_of(place).unwrap_or((NONE, false));
        if path == NONE || !exact {
            // An untracked place is initialized whole.
            let ty = self.place_ty(place);
            let op = Op::Whole {
                recipe: self.want(ty, Want::Place(place)),
                flag: NONE,
            };
            self.s.decisions.push((u32::MAX, at, op));
            return Ok(());
        }
        if let Some(op) = self.elaborate(path, state)? {
            self.s.decisions.push((path, at, op));
        }
        Ok(())
    }

    fn bit(&self, state: &[u64], path: u32, half: usize) -> bool {
        let words = self.words();
        state[half * words + path as usize / 64] >> (path % 64) & 1 != 0
    }

    fn flag_of(&mut self, path: u32) -> u32 {
        if self.s.paths[path as usize].flag == NONE {
            self.s.paths[path as usize].flag = self.s.flags;
            self.s.flags += 1;
        }
        self.s.paths[path as usize].flag
    }

    /// The destruction of path `path`'s value in `state` (rustc's
    /// `drop_style`): nothing, whole, whole under its flag, or open. An
    /// open destruction none of whose parts is destroyed is nothing (the
    /// reference forms no address or tag load for it: a matched
    /// temporary's moved-out payload, a struct moved out field by field).
    /// A part moved out that has no destruction of its own (`x.t`, a
    /// reference beside a droppable field) leaves the value whole.
    fn elaborate(&mut self, path: u32, state: &[u64]) -> LResult<Option<Op>> {
        let end = self.s.paths[path as usize].end;
        self.charge(u64::from(end - path))?;
        let live = (path..end).any(|p| self.bit(state, p, 0));
        // (`*b` of a `Box<dyn FnOnce()>` is unsized.)
        let dead = (path..end).any(|p| {
            let ty = self.s.paths[p as usize].ty;
            self.bit(state, p, 1) && (ty == NONE || Recipes::destroys(self.typed, ty))
        });
        let ty = self.s.paths[path as usize].ty;
        if !live {
            return Ok(None);
        }
        if !dead && !self.is_own_frame(path) {
            return self.elaborate_rest(path, NONE, state);
        }
        if let Some(op) = self.elaborate_box(path, state)? {
            return Ok(op);
        }
        // A maybe-moved value with no tracked part has one state: it is
        // destroyed whole under its flag (`if c { take(t) }`). One with
        // tracked parts opens, each untracked part under the path's flag
        // and not opened further.
        if dead && !self.is_divided(path) && !self.is_own_frame(path) {
            let owner = self.flag_owner(path);
            let fresh = self.s.paths[owner as usize].flag == NONE;
            let flag = self.flag_of(owner);
            let op = self.elaborate_rest(path, flag, state)?;
            if op.is_none() && fresh {
                self.s.paths[owner as usize].flag = NONE;
                self.s.flags -= 1;
            }
            return Ok(op);
        }
        if let Some(adt) = self.open_enum(ty) {
            return self.elaborate_enum(path, adt, state);
        }
        if end != path + 1
            && let crate::types::ty::TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } = self.typed.types.kind(ty)
        {
            let len = u64::from(len_lo) | u64::from(len_hi) << 32;
            return self.elaborate_array(path, elem, len, state);
        }
        if !self.is_open_type(ty) {
            let flag = self.flag_of(path);
            let recipe = self.want(ty, Want::Path(path));
            return Ok(Some(Op::Whole { recipe, flag }));
        }
        // Open: each field by its own path, or by this path's own state.
        let mut fields = Vec::new();
        crate::drops::fields_of(self.typed, ty, &mut fields);
        self.charge(fields.len() as u64)?;
        let mut parts = Vec::new();
        let mut next = path + 1;
        let mut live = false;
        for (index, field, offset) in fields {
            let op = match self.child(&mut next, end, Sel::Field(index)) {
                Some(child) => self.elaborate(child, state)?,
                None => self.shallow(path, Sel::Field(index), field, state),
            };
            live |= op.is_some();
            parts.push(Part {
                offset,
                op: op.unwrap_or(Op::Nothing),
            });
        }
        if !live {
            return Ok(None);
        }
        let first = self.s.parts.len() as u32;
        self.s.parts.extend_from_slice(&parts);
        self.check_storage()?;
        Ok(Some(Op::Fields {
            first,
            end: self.s.parts.len() as u32,
        }))
    }

    /// Whether `path` is a generated body's own environment: its exits
    /// destroy the captures it still holds, where destroying a value of
    /// its type goes by the state of the frame.
    fn is_own_frame(&self, path: u32) -> bool {
        let Path { ty, parent, .. } = self.s.paths[path as usize];
        parent == NONE
            && self.b.bodies[self.at].closure != NONE
            && self.s.roots.first() == Some(&path)
            && self.typed.types.generated(ty).is_some()
    }

    /// An enum's open destruction: per variant, its fields.
    fn elaborate_enum(&mut self, path: u32, adt: u32, state: &[u64]) -> LResult<Option<Op>> {
        let ty = self.s.paths[path as usize].ty;
        let a = self.typed.adts.adts[adt as usize];
        let start = self.typed.adts.variants[a.first as usize].first;
        let last = self.typed.adts.variants[(a.first + a.count - 1) as usize];
        self.charge(u64::from(last.first + last.count - start + a.count))?;
        let end = self.s.paths[path as usize].end;
        let mut next = path + 1;
        let mut variants = Vec::new();
        let (mark, mut live) = (self.s.parts.len(), false);
        // The enum's own maybe-moved state is tested before its tag.
        let own = self.bit(state, path, 0) && self.bit(state, path, 1);
        let fresh = self.s.paths[path as usize].flag == NONE;
        let flag = if own { self.flag_of(path) } else { NONE };
        for v in a.first..a.first + a.count {
            let variant = self.typed.adts.variants[v as usize];
            let mut parts = Vec::new();
            let mut holds = false;
            for i in variant.first..variant.first + variant.count {
                let field = self.typed.adts.fields[i as usize].ty;
                if !self.needs_drop(field) {
                    continue;
                }
                let index = i - start;
                let offset = self.typed.layouts.offset(ty, index);
                let op = match self.child(&mut next, end, Sel::Field(index)) {
                    Some(child) => self.elaborate(child, state)?,
                    None => self.shallow(path, Sel::Field(index), field, state),
                };
                holds |= op.is_some();
                parts.push(Part {
                    offset,
                    op: op.unwrap_or(Op::Nothing),
                });
            }
            live |= holds;
            if self.follows_tests && !holds {
                continue;
            }
            let first = self.s.parts.len() as u32;
            self.s.parts.extend_from_slice(&parts);
            self.check_storage()?;
            let end = self.s.parts.len() as u32;
            variants.push(Part {
                offset: u64::from(v),
                op: Op::Fields { first, end },
            });
        }
        if !live {
            // Nothing is destroyed: a flag created here is unused (the
            // last one: a dead part creates none).
            if own && fresh {
                self.s.paths[path as usize].flag = NONE;
                self.s.flags -= 1;
            }
            self.s.parts.truncate(mark);
            return Ok(None);
        }
        let first = self.s.parts.len() as u32;
        self.s.parts.extend_from_slice(&variants);
        Ok(Some(Op::Variants {
            first,
            end: self.s.parts.len() as u32,
            flag,
        }))
    }

    /// Whether `ty` is alloc's `Box`.
    fn is_box(&self, ty: TyId) -> bool {
        use crate::types::ty::TyKind;
        matches!(self.typed.types.kind(ty), TyKind::Adt { def, .. } if Some(def) == self.plan.recipes.box_def)
    }

    /// The open destruction of `Box` path `path` with a pointee path
    /// (`Some(None)` when nothing remains): the pointee's own, then the
    /// box's glue without it under the box's flag (rustc's box drop
    /// elaboration: `let s = *b;` frees `b`'s allocation only). `None`
    /// for another path.
    fn elaborate_box(&mut self, path: u32, state: &[u64]) -> LResult<Option<Option<Op>>> {
        let Path { ty, end, .. } = self.s.paths[path as usize];
        if end == path + 1 || !self.is_box(ty) {
            return Ok(None);
        }
        let mut next = path + 1;
        let Some(child) = self.child(&mut next, end, Sel::Deref) else {
            return Ok(None);
        };
        if !self.bit(state, path, 0) {
            return Ok(Some(None));
        }
        let flag = if self.bit(state, path, 1) {
            self.flag_of(path)
        } else {
            NONE
        };
        let op = self.elaborate(child, state)?.unwrap_or(Op::Nothing);
        let first = self.s.parts.len() as u32;
        self.s.parts.push(Part { offset: 0, op });
        self.check_storage()?;
        let recipe = self.want(ty, Want::Path(path));
        Ok(Some(Some(Op::Box {
            first,
            recipe,
            flag,
        })))
    }

    /// The aggregate of an enum type without a custom destructor whose
    /// values carry a tag.
    fn open_enum(&self, ty: TyId) -> Option<u32> {
        let adts = &self.typed.adts;
        let adt = adts.of_ty(&self.typed.types, ty)?;
        let a = &adts.adts[adt as usize];
        (a.is_enum && a.drop == NONE && self.typed.layouts.get(ty).tag != NONE).then_some(adt)
    }

    /// The destruction of the untracked part `sel` (of type `ty`) of
    /// `path` by the path's own state (rustc's shallow drop style).
    fn shallow(&mut self, path: u32, sel: Sel, ty: TyId, state: &[u64]) -> Option<Op> {
        let (live, dead) = (self.bit(state, path, 0), self.bit(state, path, 1));
        if !live {
            return None;
        }
        let flag = if dead { self.flag_of(path) } else { NONE };
        let recipe = self.want(ty, Want::Part(path, sel));
        Some(Op::Whole { recipe, flag })
    }

    /// The child path selecting `sel`, searching a parent's children
    /// (ending at `end`) from `next` in selection order: `sel` ascends
    /// across calls, so one parent's walk is linear.
    fn child(&self, next: &mut u32, end: u32, sel: Sel) -> Option<u32> {
        while *next < end {
            let p = self.s.paths[*next as usize];
            if p.sel > sel {
                return None;
            }
            let q = *next;
            *next = p.end;
            if p.sel == sel {
                return Some(q);
            }
        }
        None
    }

    /// Whether a value of type `ty` is destroyed field by field when
    /// partly initialized: a tuple, a closure's environment, or a struct
    /// or tagless one-variant enum without a custom destructor (rustc's
    /// `open_drop_for_adt_contents` opens an enum's sole variant: `match
    /// command { Command::Emit { input, cfg, .. } => .. }` moves out of
    /// `cli::main`'s `command`, which a whole drop under its flag
    /// destroyed again under a self build's stage 1).
    fn is_open_type(&self, ty: TyId) -> bool {
        use crate::types::ty::TyKind;
        match self.typed.types.kind(ty) {
            TyKind::Tuple(_) | TyKind::Closure { .. } => true,
            TyKind::Adt { .. } => {
                let adts = &self.typed.adts;
                adts.of_ty(&self.typed.types, ty).is_some_and(|adt| {
                    let a = &adts.adts[adt as usize];
                    a.drop == NONE
                        && (!a.is_enum || a.count == 1 && self.typed.layouts.get(ty).tag == NONE)
                })
            }
            _ => false,
        }
    }

    fn place_ty(&self, place: Place) -> TyId {
        let [locals, values, _, _, projections] = self.ranges();
        match place {
            Place::Local(l) => self.b.locals[locals.start + l as usize].ty,
            Place::Temporary(v) => self.b.values[values.start + v as usize].ty,
            Place::Projection(p) => self.b.projections[projections.start + p as usize].ty,
            Place::Static(def) => {
                let statics = self.s.statics.get_or_init(|| {
                    self.typed
                        .initializers
                        .iter()
                        .filter(|i| i.kind != InitKind::Const)
                        .map(|i| (i.def, i.storage))
                        .collect()
                });
                statics.get(&def).copied().unwrap_or(NONE)
            }
        }
    }

    // ----- events -----

    /// Records the flag stores of the reached blocks' statements. Between
    /// two stores to one flag that only storage markers and stores to whole
    /// locals separate (`let held = Held(value);` clears its flag, stores
    /// the value and sets the flag), no path reads the first: it is
    /// dropped. The entry's stores are the flags' initialization and stay
    /// (the reference stores a parameter's flag twice there).
    fn events(&mut self, count: usize) -> LResult<()> {
        self.s.entry_end = self.plan.events.len() as u32;
        if self.s.flags == 0 {
            return Ok(());
        }
        let [locals, values, _, blocks, _] = self.ranges();
        let first = self.plan.events.len();
        for flag in 0..self.s.flags {
            self.plan.events.push(Event {
                stmt: ENTRY,
                flag,
                value: false,
            });
        }
        for local in 0..locals.len() as u32 {
            let l = self.b.locals[locals.start + local as usize];
            if matches!(l.role, Role::Parameter(_)) {
                self.flag_subtree(ENTRY, Place::Local(local), true)?;
            }
        }
        let entry_end = self.plan.events.len();
        self.s.entry_end = entry_end as u32;
        self.s.last.clear();
        self.s.last.resize(self.s.flags as usize, 0);
        for block in 0..count {
            if !self.s.reached[block] {
                continue;
            }
            let record = self.b.blocks[blocks.start + block];
            self.charge(u64::from(record.end - record.first))?;
            self.check_storage()?;
            self.s.run = self.plan.events.len();
            for at in record.first..record.end {
                let stmt = self.b.stmts[at as usize];
                if !self.passes_flags(at, stmt.kind) {
                    self.s.run = self.plan.events.len();
                }
                match stmt.kind {
                    StmtKind::Live(local) => {
                        let role = self.b.locals[locals.start + local as usize].role;
                        if !matches!(role, Role::Parameter(_)) {
                            self.flag_subtree(at, Place::Local(local), false)?;
                        }
                    }
                    StmtKind::Dead(local) => self.flag_subtree(at, Place::Local(local), false)?,
                    StmtKind::EndStorage { first, last } => {
                        let mut local = last;
                        loop {
                            self.flag_subtree(at, Place::Local(local), false)?;
                            if local == first {
                                break;
                            }
                            local = self.b.locals[locals.start + local as usize].parent;
                            if local == NONE {
                                break;
                            }
                        }
                    }
                    StmtKind::Store { place, .. } => self.flag_subtree(at, place, true)?,
                    // A flagged destruction resets its flags, then moves
                    // the value out; an assignment's reinitializes it. A
                    // temporary's only moves (the reference: one store
                    // after a guarded arm's scrutinee temporary).
                    StmtKind::Drop {
                        place,
                        replace: false,
                    } => {
                        let reset = !matches!(place, Place::Temporary(_))
                            && match self.plan_op(at) {
                                Some(Op::Whole { flag, .. } | Op::Interval { flag, .. }) => {
                                    flag != NONE
                                }
                                Some(
                                    Op::Fields { .. }
                                    | Op::Variants { .. }
                                    | Op::Elements { .. }
                                    | Op::Box { .. },
                                ) => true,
                                _ => false,
                            };
                        if reset {
                            self.flag_subtree(at, place, false)?;
                        }
                        self.flag_subtree(at, place, false)?;
                    }
                    StmtKind::Value(v) => {
                        let value = self.b.values[values.start + v as usize];
                        if let Rvalue::Read(place) = value.rvalue
                            && !self.copy.is_copy(self.typed, value.ty)
                        {
                            self.flag_subtree(at, place, false)?;
                        }
                        // An owning temporary is initialized by its
                        // evaluation (one only some paths evaluate is
                        // flagged: an extended branch temporary).
                        if self.s.roots[locals.len() + v as usize] != NONE {
                            self.flag_subtree(at, Place::Temporary(v), true)?;
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut kept = entry_end;
        for at in entry_end..self.plan.events.len() {
            let event = self.plan.events[at];
            if event.flag != NONE {
                self.plan.events[kept] = event;
                kept += 1;
            }
        }
        self.plan.events.truncate(kept);
        self.plan.events[entry_end..].sort_by_key(|e| e.stmt);
        debug_assert!(first <= entry_end);
        Ok(())
    }

    /// Whether no flag is read, and nothing can unwind to a cleanup that
    /// reads one, at statement `stmt` of kind `kind`: it only marks storage
    /// or scopes, or stores an evaluated value into a local.
    fn passes_flags(&self, stmt: u32, kind: StmtKind) -> bool {
        match kind {
            StmtKind::Store { place, .. } => matches!(place, Place::Local(_)),
            StmtKind::Live(_)
            | StmtKind::Dead(_)
            | StmtKind::EndStorage { .. }
            | StmtKind::GuardStart
            | StmtKind::GuardSuccess { .. }
            | StmtKind::Mention(_)
            | StmtKind::FakeRead(_) => true,
            StmtKind::Drop { .. } => self.plan_op(stmt).is_none(),
            _ => false,
        }
    }

    /// The decided op of this body's `drop` statement `stmt`.
    fn plan_op(&self, stmt: u32) -> Option<Op> {
        let drops = &self.plan.drops[self.drops_start..];
        let i = drops.partition_point(|&(s, _)| s < stmt);
        drops.get(i).filter(|&&(s, _)| s == stmt).map(|&(_, op)| op)
    }

    /// Records `value` stores into the flagged paths of `place`'s subtree.
    fn flag_subtree(&mut self, stmt: u32, place: Place, value: bool) -> LResult<()> {
        let Some((path, end)) = self.subtree_of(place) else {
            return Ok(());
        };
        self.charge(u64::from(end - path))?;
        for p in path..end {
            let flag = self.s.paths[p as usize].flag;
            if flag == NONE {
                continue;
            }
            let at = self.plan.events.len();
            if stmt != ENTRY {
                let last = std::mem::replace(&mut self.s.last[flag as usize], at as u32) as usize;
                if last >= self.s.run {
                    self.plan.events[last].flag = NONE;
                }
            }
            self.plan.events.push(Event { stmt, flag, value });
        }
        Ok(())
    }
}

/// Whether type `ty` and identity `ident` (of the identities' table `rt`)
/// have the same shape: kind, aggregate or tuple arity, and so their
/// aggregates' and tuples' type arguments in turn (a by-value receiver's
/// temporary is sourced at its call, `Err::<String,
/// Rc<String>>(rc).map_err(..)`'s `Result<String, usize>` is not its
/// receiver's identity). An unresolved or opaque side meets any
/// (`hidden-projected-field`: an opaque result's identity names its hidden
/// type).
fn same_head(
    types: &crate::types::ty::Types,
    ty: TyId,
    rt: &crate::types::ty::Types,
    ident: RTy,
) -> bool {
    use crate::types::ty::TyKind;
    let mut stack = vec![(ty, ident)];
    // Types nest at most the expression parser's nesting budget; beyond
    // it the heads agree.
    let mut budget = 4096u32;
    while let Some((t, i)) = stack.pop() {
        budget = budget.saturating_sub(1);
        if budget == 0 {
            break;
        }
        let (a, b) = match (types.kind(t), rt.kind(i)) {
            (TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. }, _)
            | (_, TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. }) => {
                continue;
            }
            (
                TyKind::Adt {
                    def: a, targs: x, ..
                },
                TyKind::Adt {
                    def: b, targs: y, ..
                },
            ) if a == b => (x, y),
            (TyKind::Tuple(x), TyKind::Tuple(y)) => (x, y),
            (a, b)
                if std::mem::discriminant(&a) == std::mem::discriminant(&b)
                    && !matches!(a, TyKind::Adt { .. }) =>
            {
                continue;
            }
            _ => return false,
        };
        let (a, b) = (types.list(a), rt.list(b));
        if a.len() != b.len() {
            return false;
        }
        stack.extend(a.iter().copied().zip(b.iter().copied()));
    }
    true
}
