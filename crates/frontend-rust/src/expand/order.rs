//! The definition order of the `--emit-expanded-crate` view (PA8).
//!
//! Expansion collects each output once it is made, depth first. The view
//! numbers definitions, scopes and imports as a walk of the finished
//! crate meets them: an item macro's output, and a statement macro's that
//! is items only, wait in a queue, and every other output stands where its
//! invocation is.

use std::collections::VecDeque;

use super::{InvPos, Pending, State};
use crate::names::{Crate, NONE, walk};
use crate::syntax::{Kind, NodeId};

/// How many definitions, scopes and imports there are.
pub(super) type Counts = [u32; 3];

/// Where collection found an invocation: in which output, and after what.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Mark {
    output: u32,
    at: Counts,
}

/// A collected output, or the crate's own source.
pub(super) struct Output {
    found: Mark,
    from: Counts,
    end: Counts,
    pos: InvPos,
    /// Its slot, and the scope it is collected in.
    slot: (u32, NodeId),
    scope: u32,
}

/// The view's numbers of what the crate numbers, and back.
pub struct Order {
    /// By kind and the crate's number, the view's number.
    view: [Vec<u32>; 3],
    /// By kind and the view's number, the crate's number.
    own: [Vec<u32>; 3],
}

/// The kinds an [`Order`] numbers.
pub const DEFS: usize = 0;
pub const SCOPES: usize = 1;
pub const IMPORTS: usize = 2;

impl Order {
    /// The view's number of `id`, which may be a marker past every number.
    pub fn view(&self, kind: usize, id: u32) -> u32 {
        self.view[kind].get(id as usize).copied().unwrap_or(id)
    }

    /// The crate's numbers in the view's order.
    pub(super) fn all(&self, kind: usize) -> impl Iterator<Item = u32> + '_ {
        self.own[kind].iter().copied()
    }

    /// The crate's number of the view's `id`.
    pub fn own(&self, kind: usize, id: usize) -> usize {
        self.own[kind][id] as usize
    }
}

fn counts(k: &Crate) -> Counts {
    [
        k.defs.len() as u32,
        k.scopes.len() as u32,
        k.imports.len() as u32,
    ]
}

impl State {
    /// Where an invocation found now stands.
    pub(super) fn mark(&self, k: &Crate) -> Mark {
        Mark {
            output: self.output,
            at: counts(k),
        }
    }

    /// Notes that the crate's own source is collected.
    pub(super) fn source_collected(&mut self, k: &Crate) {
        if self.config.lists_definitions {
            let source = Output {
                found: Mark::default(),
                from: Counts::default(),
                end: counts(k),
                pos: InvPos::Expr,
                slot: (0, k.files[0].ast.root()),
                scope: NONE,
            };
            self.outputs.push(source);
        }
    }

    /// Notes that invocation `p`'s output is collected from here on.
    pub(super) fn output_starts(&mut self, k: &Crate, p: &Pending) {
        if !self.config.lists_definitions {
            return;
        }
        self.output = self.outputs.len() as u32;
        self.outputs.push(Output {
            found: p.found,
            from: counts(k),
            end: counts(k),
            pos: p.pos,
            slot: (p.ctx.file, p.node),
            scope: p.ctx.scope,
        });
    }

    /// Notes that the output [`State::output_starts`] began is collected.
    pub(super) fn output_ends(&mut self, k: &Crate) {
        if self.config.lists_definitions
            && let Some(output) = self.outputs.last_mut()
        {
            output.end = counts(k);
        }
    }
}

/// Whether the statements of expanded syntax `node` are items only.
fn items_only(k: &Crate, file: u32, node: NodeId) -> bool {
    let source = &k.files[file as usize];
    let mut stack = vec![node];
    while let Some(node) = stack.pop() {
        let Some(node) = walk::active(&source.ast, &source.configured, node) else {
            continue;
        };
        match source.ast.node(node).kind {
            Kind::Item(_) | Kind::EmptyStatement => {}
            Kind::Expansion { items, tail } => {
                let items = source.ast.list(items).iter();
                stack.extend(items.map(|&raw| NodeId::from_index(raw)));
                stack.extend(tail);
            }
            Kind::Statement { expr, .. }
                if matches!(source.ast.node(expr).kind, Kind::Expansion { .. }) =>
            {
                stack.push(expr);
            }
            _ => return false,
        }
    }
    true
}

/// The view's order of the crate, or [`None`] when it is the crate's own.
pub(super) fn order(k: &Crate, state: &State) -> Option<Order> {
    let outputs = &state.outputs;
    // The outputs each output holds, where they stand.
    let mut held: Vec<Vec<u32>> = vec![Vec::new(); outputs.len()];
    for (id, output) in outputs.iter().enumerate().skip(1) {
        held[output.found.output as usize].push(id as u32);
    }
    for held in &mut held {
        held.sort_by_key(|&id| outputs[id as usize].found.at);
    }
    let waits = |id: u32| -> bool {
        let output = &outputs[id as usize];
        match output.pos {
            InvPos::Items(_) => true,
            InvPos::Stmts => items_only(k, output.slot.0, output.slot.1),
            _ => false,
        }
    };
    // What waits in the queue holds the items of its statement macros.
    let mut own: [Vec<u32>; 3] = Default::default();
    let take = |own: &mut [Vec<u32>; 3], from: Counts, to: Counts| {
        for (kind, own) in own.iter_mut().enumerate() {
            own.extend(from[kind]..to[kind]);
        }
    };
    let mut queue = VecDeque::from([0u32]);
    while let Some(first) = queue.pop_front() {
        let queued = &outputs[first as usize];
        let statements = queued.pos == InvPos::Stmts;
        // An output, where it is taken up to, and the next one it holds.
        let mut open = vec![(first, queued.from, 0)];
        while let Some((id, from, next)) = open.pop() {
            let Some(&child) = held[id as usize].get(next) else {
                take(&mut own, from, outputs[id as usize].end);
                continue;
            };
            let inner = &outputs[child as usize];
            take(&mut own, from, inner.found.at);
            open.push((id, inner.found.at, next + 1));
            let direct = statements && inner.pos == InvPos::Stmts && inner.scope == queued.scope;
            if !direct && waits(child) {
                queue.push_back(child);
            } else {
                open.push((child, inner.from, 0));
            }
        }
    }
    let mut view: [Vec<u32>; 3] = Default::default();
    for ((own, view), len) in own.iter_mut().zip(&mut view).zip(counts(k)) {
        view.resize(len as usize, NONE);
        for (at, &id) in own.iter().enumerate() {
            view[id as usize] = at as u32;
        }
        // What the session or resolution added follows.
        for (id, at) in view.iter_mut().enumerate() {
            if *at == NONE {
                *at = own.len() as u32;
                own.push(id as u32);
            }
        }
    }
    let kept = (own.iter()).all(|own| own.iter().enumerate().all(|(at, &id)| at as u32 == id));
    (!kept).then_some(Order { view, own })
}
