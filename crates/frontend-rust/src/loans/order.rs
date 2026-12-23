//! The error a crate's borrow checks report. Lifetimes (PA15), moves
//! (PA14) and loans are each checked over every body before the next
//! begins, so the first failure met is not the first in the order they
//! are reported in, which goes body by body: functions in source order,
//! then closures, one before those it holds, then constants; in a body
//! its lifetimes, then its moves, then its loans. Only a crate that fails
//! is ordered (`student.tests/pa16/check-order.txt`).

use super::{Context, live};
use crate::bodies::{Bodies, BodyKind};
use crate::names::{Crate, FxMap, NONE};
use crate::ownership::CopyTable;
use crate::regions::Unmet;
use crate::regions::facts::Retained;
use crate::syntax::NodeId;
use crate::types::{TypeError, Typed};

/// The first error of the crate's bodies, given the lifetimes `unmet`; or
/// `None` when the failure met is of no body here.
#[cold]
pub fn first_error(
    k: &Crate,
    typed: &Typed,
    bodies: &Bodies,
    (retained, unmet): (&mut Retained, &[Unmet]),
    drops: Option<&crate::drops::Plan>,
    const_drops: &crate::sysroot::stability::ConstDrops,
) -> Option<TypeError> {
    let copy = CopyTable::new(typed);
    let cx = Context {
        k,
        typed,
        bodies,
        copy: &copy,
        drops,
    };
    let owners = owners(bodies);
    let mut unmet = by_body(k, typed, bodies, &owners, unmet);
    let sources = retained.bodies.iter().enumerate();
    let facts_of: FxMap<(u32, u32), usize> = sources
        .map(|(i, facts)| (facts.view(&retained.arenas).source(), i))
        .collect();
    let mut order: Vec<usize> = (0..bodies.bodies.len()).collect();
    order.sort_by_key(|&at| match bodies.bodies[at] {
        body if body.closure != NONE => (1, body.def),
        body if matches!(body.kind, BodyKind::Function { .. }) => (0, 0),
        _ => (2, 0),
    });
    // The regions the owner of the last closure reaches.
    let mut reached: Option<(usize, live::Reach)> = None;
    for at in order {
        if let Some(error) = unmet.remove(&at) {
            return Some(error);
        }
        let moved = crate::ownership::check_one(k, typed, bodies, at, &copy, const_drops);
        if let Err(e) = moved {
            return Some(TypeError::new(e.file, e.offset, e.message));
        }
        let Some(&facts) = facts_of.get(&bodies.bodies[owners[at]].source) else {
            continue;
        };
        let facts = retained.bodies[facts].view(&retained.arenas);
        let closure = bodies.bodies[at].closure;
        if closure != NONE && typed.owns_closure(closure) {
            continue;
        }
        if closure != NONE && reached.as_ref().is_none_or(|r| r.0 != owners[at]) {
            reached = Some((owners[at], live::Reach::new(facts)));
        }
        let reach = reached.as_ref().filter(|_| closure != NONE).map(|r| &r.1);
        let checked = cx.check_body(facts, reach, &mut retained.rt, at, false);
        let checked = checked.map(drop);
        if let Err(error) =
            checked.and_then(|()| crate::lower::reified_tracked(k, typed, bodies, at))
        {
            return Some(error);
        }
    }
    None
}

/// Each body's owner: a closure's is the body it follows.
fn owners(bodies: &Bodies) -> Vec<usize> {
    let mut owner = 0;
    let bodies = bodies.bodies.iter().enumerate();
    bodies
        .map(|(at, body)| {
            if body.closure == NONE {
                owner = at;
            }
            owner
        })
        .collect()
}

/// The body each lifetime error of `unmet` is of: its own, or the outermost
/// closure there that it is reported in.
fn by_body(
    k: &Crate,
    typed: &Typed,
    bodies: &Bodies,
    owners: &[usize],
    unmet: &[Unmet],
) -> FxMap<usize, TypeError> {
    let bodies = &bodies.bodies;
    let own = (0..bodies.len()).filter(|&at| owners[at] == at);
    let by_source: FxMap<(u32, u32), usize> = own.map(|at| (bodies[at].source, at)).collect();
    let mut found = FxMap::default();
    for Unmet {
        body,
        error,
        in_closure,
    } in unmet
    {
        let Some(&owner) = by_source.get(body) else {
            continue;
        };
        let holds = |at: &usize| {
            let rec = &typed.closures.recs[bodies[*at].closure as usize];
            let ast = &k.files[rec.file as usize].ast;
            let span = ast.node(NodeId::from_index(rec.node)).span;
            rec.file == error.file && (span.lo..span.hi).contains(&error.offset)
        };
        let mut closures = (owner + 1..bodies.len()).take_while(|&at| owners[at] == owner);
        let at = closures.find(holds).filter(|_| *in_closure);
        found.insert(at.unwrap_or(owner), error.clone());
    }
    found
}
