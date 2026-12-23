//! Associated-value argument identities (PA25): the `ARGS` of
//! `associated-value instance=D:ARGS`.
//!
//! The reference interns argument lists in two tables, each numbered from
//! one in first-interning order: a list that holds a type is `0x80000000 |
//! i`, a list of lifetimes only is `i`, and the empty list is `0`. A
//! lifetime is a raw region, and a body's region variables are numbered
//! per body, so `'1` of two bodies is one item. A row's identity is thus
//! the number of distinct lists of its table interned before it. This
//! module replays those internings from the typed facts, in the
//! reference's order (`student.tests/pa25/l213/`, reference traces as
//! evidence only):
//!
//! 1. declarations: each trait's own parameters, and each trait impl's
//!    header path (its trait's lifetime arguments as `'static`, then its
//!    type arguments), then step 3;
//! 2. the type table in printed order: each aggregate's and projection's
//!    arguments, with each anonymous constant's uses (`X<{S::<u8>::C}>`)
//!    before the first type interned after its typing, as the reference
//!    interns them while it lowers the holder's type;
//! 3. a lifetime-generic trait impl's constant typed through the trait's
//!    projection (`const V: Self::Out`) selects under `'1`, trying the
//!    impl at `'2`;
//! 4. each typed body's proof regions: its `item-argument` and
//!    `quantified-proof` variables and the inference regions its trial
//!    equalities name;
//! 5. each constant use's arguments, in typing order;
//! 6. the rows, in first-use order, each evaluation replayed
//!    ([`replay`]).
//!
//! An evaluated constant's initializer is numbered as the reference types
//! it: a projection that its declared type takes through an impl bound
//! gets an inference region after the universal alias the bound's
//! lifetime equals (`region-equal left=region:2 right=bound:0:0`), so the
//! initializer's later regions follow one higher per such equality.

use crate::names::FxMap;
use crate::types::ParamArg as Arg;
use crate::types::RegionRecord;
use crate::types::Typed;
use crate::types::assocrows::{AssocEntry, AssocEval, AssocFacts};
use crate::types::ty::{Region, TyId, TyKind};

/// The first region number no replayed list names: a selection trial
/// past a reserved block, which no earlier list can hold.
const FRESH: u32 = 1 << 29;

/// The two argument tables.
#[derive(Default)]
struct Table {
    lists: FxMap<Vec<u64>, u32>,
    regions: u32,
    types: u32,
    fresh: u32,
}

impl Table {
    /// The identity of `items` (lifetimes as raw regions, types tagged by
    /// [`ty_item`]), interning it on first sight.
    fn note(&mut self, items: &[u64]) -> u32 {
        if items.is_empty() {
            return 0;
        }
        if let Some(&id) = self.lists.get(items) {
            return id;
        }
        let id = if items.iter().any(|&i| i >> 32 != 0) {
            self.types += 1;
            0x8000_0000 | self.types
        } else {
            self.regions += 1;
            self.regions
        };
        self.lists.insert(items.to_vec(), id);
        id
    }

    /// Interns the singleton of region variable `id`.
    fn single(&mut self, id: u32) -> u32 {
        self.note(&[u64::from(id)])
    }

    /// A region no list names yet.
    fn fresh(&mut self) -> u32 {
        self.fresh += 1;
        FRESH + self.fresh
    }
}

/// A type item: its printed identity, tagged apart from regions.
fn ty_item(printed: u32) -> u64 {
    1 << 32 | u64::from(printed)
}

/// Region-var numbering per body: `(file, root)` to its records' facts.
#[derive(Default)]
struct BodyRegions {
    /// The highest variable number.
    count: u32,
    /// The universal-alias variables.
    aliases: Vec<u32>,
    /// The variables' origins by number.
    origins: FxMap<u32, &'static str>,
    /// `(alias, shift)`: the reference numbers variables above `alias`
    /// `shift` higher (an evaluated initializer's projection regions).
    shift: Option<(u32, u32)>,
}

impl BodyRegions {
    fn number(&self, id: u32) -> u32 {
        match self.shift {
            Some((alias, by)) if id > alias => id + by,
            _ => id,
        }
    }

    fn is_var(raw: u32) -> Option<u32> {
        Region::from_raw(raw).as_var()
    }
}

/// The numbered rows `(constant, identity)`, sorted and distinct.
pub fn number(typed: &Typed, facts: &AssocFacts, printed: &dyn Fn(TyId) -> u32) -> Vec<(u32, u32)> {
    let mut table = Table::default();
    let bodies = body_regions(typed, facts);
    declarations(typed, printed, &mut table);
    let items = |regions: &[u32], types: &[TyId], body: Option<&BodyRegions>| -> Vec<u64> {
        let mut out: Vec<u64> = regions
            .iter()
            .map(|&r| match (BodyRegions::is_var(r), body) {
                (Some(id), Some(b)) => u64::from(b.number(id)),
                _ => u64::from(r),
            })
            .collect();
        out.extend(types.iter().map(|&t| ty_item(printed(t))));
        out
    };
    let trait_consts: FxMap<u32, ()> = (typed.traits.decls.iter())
        .flat_map(|d| d.consts.iter().map(|&c| (c, ())))
        .collect();
    // A use's lists as its body is typed, and the list its body's finish
    // interns, if deferred: a trait constant's selection searches its
    // predicate as the use is typed, interning the trait's own type
    // arguments, and its use's arguments are interned once the body's
    // inference finishes (`<S as A<u16>>::C`: `[u16]`, then `[S, u16]`
    // after every use of the body; probes `l214/binder/m*`).
    let use_lists = |key: u64, body: (u32, u32)| -> (Vec<Vec<u64>>, Option<Vec<u64>>) {
        let Some(&(def, args)) = typed.const_uses.get(&key) else {
            return (Vec::new(), None);
        };
        let regions: Vec<u32> = typed
            .const_regions
            .get(&key)
            .map_or_else(Vec::new, |&l| typed.types.list(l).to_vec());
        let types = typed.types.list(args);
        let mut lists = Vec::with_capacity(2);
        let full = items(&regions, types, bodies.get(&body));
        if regions.is_empty() && types.len() > 1 && trait_consts.contains_key(&def) {
            lists.push(items(&[], &types[1..], None));
            // The search's shape key: the goal, its regions erased
            // (`for<'a> fn(&'a u8) -> &'a u8` as `fn(&'static u8) ->
            // &'static u8`, PA20 `local-callable-binder`).
            if let Some(&shape) = facts.shapes.get(&key) {
                let shape = typed.types.list(shape);
                if shape.len() == types.len() {
                    lists.push(items(&[], &shape[1..], None));
                }
            }
            // The selection's trial: the impl's arguments (`impl<T, U>
            // A<(T, U)>` for `A<(u8, u16)>`: `[u8, u16]`, probe
            // `l214/binder/b10`).
            if let Some(trial) = facts.trials.get(&key) {
                lists.push(items(&[], trial, None));
            }
            return (lists, Some(full));
        }
        lists.push(full);
        (lists, None)
    };
    // The lists of uses in typing order, each body's deferred ones at its
    // end, with the body.
    let ordered = |uses: &mut dyn Iterator<Item = (u64, (u32, u32))>| {
        let mut out: Vec<((u32, u32), Vec<u64>)> = Vec::new();
        let mut finish: Vec<Vec<u64>> = Vec::new();
        let mut current = None;
        for (key, body) in uses {
            if current != Some(body) {
                let last = current.unwrap_or(body);
                out.extend(finish.drain(..).map(|l| (last, l)));
                current = Some(body);
            }
            let (lists, deferred) = use_lists(key, body);
            out.extend(lists.into_iter().map(|l| (body, l)));
            finish.extend(deferred);
        }
        let last = current.unwrap_or_default();
        out.extend(finish.into_iter().map(|l| (last, l)));
        out
    };
    // An anonymous constant's uses, by the table's length as it was typed.
    let mut anon = (facts.uses.iter().copied()).filter(|u| typed.anon_marks.contains_key(&u.1));
    let mut early: Vec<(u32, Vec<u64>)> = ordered(&mut anon)
        .into_iter()
        .map(|(body, l)| (typed.anon_marks[&body], l))
        .collect();
    early.sort_by_key(|e| e.0);
    type_rows(typed, printed, &early, &mut table);
    proof_regions(typed, &bodies, &mut table);
    for (_, list) in ordered(&mut facts.uses.iter().copied()) {
        table.note(&list);
    }
    let mut rows = Vec::new();
    for entry in &facts.entries {
        match entry {
            AssocEntry::Row(row) => {
                let list = items(&row.regions, &row.types, None);
                rows.push((row.def, table.note(&list)));
            }
            AssocEntry::Eval(eval) => {
                replay(eval, &bodies, printed, &mut table, &mut rows);
            }
        }
    }
    rows.sort_unstable();
    rows.dedup();
    rows
}

/// Each body's region facts, the evaluated initializers' numbering
/// shifted.
fn body_regions(typed: &Typed, facts: &AssocFacts) -> FxMap<(u32, u32), BodyRegions> {
    let mut bodies: FxMap<(u32, u32), BodyRegions> = FxMap::default();
    for record in &typed.regions {
        if let RegionRecord::Var {
            id, body, origin, ..
        } = *record
        {
            let b = bodies.entry(body).or_default();
            b.count = b.count.max(id);
            b.origins.insert(id, origin);
            if origin == "universal-alias" {
                b.aliases.push(id);
            }
        }
    }
    for entry in &facts.entries {
        let AssocEntry::Eval(eval) = entry else {
            continue;
        };
        let Some(b) = bodies.get(&eval.initializer) else {
            continue;
        };
        let aliases = b.aliases.clone();
        let projected = typed
            .regions
            .iter()
            .filter(|r| match **r {
                RegionRecord::Equal { body, left, right } => {
                    body == eval.initializer
                        && BodyRegions::is_var(left).is_some_and(|l| aliases.contains(&l))
                        && Region::from_raw(right).as_bound().is_some()
                }
                _ => false,
            })
            .count() as u32;
        if let (Some(&alias), true) = (aliases.iter().max(), projected > 0)
            && let Some(b) = bodies.get_mut(&eval.initializer)
        {
            b.shift = Some((alias, projected));
        }
    }
    bodies
}

/// Step 1: the traits' own parameters and the trait impls' shapes.
fn declarations(typed: &Typed, printed: &dyn Fn(TyId) -> u32, table: &mut Table) {
    let traits: FxMap<u32, ()> = typed.traits.decls.iter().map(|d| (d.def, ())).collect();
    let mut owners: Vec<u32> = Vec::new();
    let mut lists: FxMap<u32, Vec<u64>> = FxMap::default();
    for p in &typed.semantic.params {
        if !traits.contains_key(&p.owner) {
            continue;
        }
        if !lists.contains_key(&p.owner) {
            owners.push(p.owner);
        }
        let item = match p.arg {
            Arg::Region(r) => u64::from(r.raw()),
            Arg::Type(t) => ty_item(printed(t)),
        };
        lists.entry(p.owner).or_default().push(item);
    }
    for owner in owners {
        table.note(&lists[&owner]);
    }
    // A trait impl's header path: its lifetimes as `'static`, then its
    // type and const parameter arguments (`impl A<u16> for u8`: `[u16]`).
    // A const value argument's anonymous constant is typed first, so its
    // header list follows that constant's uses, which this replay does not
    // order (`header-readiness/trait-argument`).
    for imp in &typed.semantic.impls {
        let targs = typed.types.list(imp.tref.targs);
        let types = targs.get(1..).unwrap_or_default();
        let value = |&t: &TyId| matches!(typed.types.kind(t), TyKind::ConstValue { .. });
        if types.iter().any(value) {
            continue;
        }
        let mut shape: Vec<u64> = typed.types.list(imp.tref.args).iter().map(|_| 0).collect();
        shape.extend(types.iter().map(|&t| ty_item(printed(t))));
        table.note(&shape);
    }
    // A lifetime-generic trait impl's constant typed through the trait's
    // projection (`const V: Self::Out`) selects it under the impl's
    // lifetime as `'1`, trying the impl at `'2`.
    let projected = typed.traits.impls.iter().any(|imp| {
        imp.lifetimes > 0 && !imp.consts_defined.is_empty() && !imp.assoc_defined.is_empty()
    });
    if projected {
        table.single(1);
        table.single(2);
    }
}

/// Step 2: the printed type table's argument lists.
fn type_rows(
    typed: &Typed,
    printed: &dyn Fn(TyId) -> u32,
    early: &[(u32, Vec<u64>)],
    table: &mut Table,
) {
    let mut order: Vec<(u32, TyId)> = (0..typed.types.len() as TyId)
        .map(|ty| (printed(ty), ty))
        .collect();
    order.sort_unstable();
    order.dedup_by_key(|&mut (id, _)| id);
    let mut next = 0;
    for (_, ty) in order {
        while let Some((mark, list)) = early.get(next)
            && *mark <= ty
        {
            table.note(list);
            next += 1;
        }
        let Some((regions, types)) = typed.types.row_arguments(ty, &typed.param_names) else {
            continue;
        };
        let mut list: Vec<u64> = regions.iter().map(|r| u64::from(r.raw())).collect();
        list.extend(types.iter().map(|&t| ty_item(printed(t))));
        table.note(&list);
    }
}

/// Step 4: each body's proof regions.
fn proof_regions(typed: &Typed, bodies: &FxMap<(u32, u32), BodyRegions>, table: &mut Table) {
    for record in &typed.regions {
        match *record {
            RegionRecord::Var {
                id, body, origin, ..
            } if origin == "item-argument" || origin == "quantified-proof" => {
                let number = bodies.get(&body).map_or(id, |b| b.number(id));
                table.single(number);
            }
            RegionRecord::Equal { body, right, .. } => {
                let Some(id) = BodyRegions::is_var(right) else {
                    continue;
                };
                let Some(b) = bodies.get(&body) else {
                    continue;
                };
                if b.origins.get(&id) == Some(&"inference") {
                    table.single(b.number(id));
                }
            }
            _ => {}
        }
    }
}

/// Step 6 for an evaluation: the reference's protocol for a
/// lifetime-generic instance whose declared type projects through its
/// impl's bounds (`selected-scalar`, `selected-nested-pattern`,
/// `constant-function`, probes `l213/v*`):
///
/// - the use's body (`F` regions) reserves the instance's `n` lifetimes
///   (`F+1..F+n`); an impl with bounds is then selected by a trial at
///   `F+n+1`, one without needs no trial (probe `l213/x/regonly.rs`);
/// - the source computation interns the impl's template over the
///   selected types, then the source instance, then each bound's premise
///   over the source lifetimes, and searches once per bound and once for
///   the constant's selection (when it has bounds) and twice per
///   projection of its declared type, each search trying the impl at the
///   next region;
/// - the initializer runs in a namespace holding its own regions (`c`)
///   then the use's body as parked (`F+n`, plus the trial): its
///   normalization interns the first region after them, then tries two
///   per projection;
/// - each trait constant the initializer reads is selected with a trial
///   past its reserved block, and its instance takes the block's first
///   regions: that list is the read's row.
fn replay(
    eval: &AssocEval,
    bodies: &FxMap<(u32, u32), BodyRegions>,
    printed: &dyn Fn(TyId) -> u32,
    table: &mut Table,
    rows: &mut Vec<(u32, u32)>,
) {
    let def = eval.row.def;
    let types: Vec<u64> = eval
        .row
        .types
        .iter()
        .map(|&t| ty_item(printed(t)))
        .collect();
    let with_types = |regions: &[u64]| -> Vec<u64> {
        let mut out = regions.to_vec();
        out.extend_from_slice(&types);
        out
    };
    if eval.pattern {
        let canonical: Vec<u64> = eval.row.regions.iter().map(|&r| u64::from(r)).collect();
        rows.push((def, table.note(&with_types(&canonical))));
    }
    let caller = bodies.get(&eval.caller).map_or(0, |b| b.count);
    let own = bodies
        .get(&eval.initializer)
        .map_or(0, |b| b.count + b.shift.map_or(0, |s| s.1));
    let n = eval.row.regions.len() as u32;
    let source: Vec<u64> = (caller + 1..=caller + n).map(u64::from).collect();
    // The selection proves the impl's bounds, trying the impl past the
    // reserved lifetimes; an impl without bounds needs no search.
    let block = u32::from(!eval.bounds.is_empty());
    let mut next = caller + n + block;
    if block > 0 {
        table.single(next);
    }
    let template: Vec<u64> = (0..n)
        .map(|i| u64::from(Region::bound(0, i).raw()))
        .collect();
    table.note(&with_types(&template));
    rows.push((def, table.note(&with_types(&source))));
    for bound in &eval.bounds {
        let premise: Vec<u64> = bound
            .iter()
            .map(|&r| match Region::from_raw(r).as_bound() {
                Some((0, i)) => source.get(i as usize).copied().unwrap_or(u64::from(r)),
                _ => u64::from(r),
            })
            .collect();
        table.note(&premise);
    }
    let selection = match eval.bounds.len() as u32 {
        0 => 0,
        bounds => bounds + 1,
    };
    let searches = selection + 2 * eval.projections;
    for _ in 0..searches {
        next += 1;
        table.single(next);
    }
    let parked = caller + n + block;
    let mut at = own + parked + 1;
    table.single(at);
    for _ in 0..2 * eval.projections {
        at += 1;
        table.single(at);
    }
    for read in &eval.reads {
        let trial = table.fresh();
        table.single(trial);
        let mut list: Vec<u64> = (at + 1..=at + read.lifetimes).map(u64::from).collect();
        list.extend(read.types.iter().map(|&t| ty_item(printed(t))));
        rows.push((read.def, table.note(&list)));
        at += read.lifetimes;
    }
}
