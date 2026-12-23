//! Destructuring assignments (PA32: core's `(left, right, dst) =
//! merge_up(..)` in `slice/sort/shared/smallsort.rs` and `(acc,
//! tmp_overflow) = acc.overflowing_mul(base)` in the integer `pow`s).
//!
//! rustc lowers `(a, [b, _]) = rhs` to `{ let (lhs0, [lhs1, _]) = rhs; a =
//! lhs0; b = lhs1; }` (`destructure_assign`), the right operand an
//! extending expression of that block. The reference keeps the assignment
//! whole (probes `student.tests/pa32/loop177/destructure/`):
//!
//! - an assignee is a tuple, an array or `_` (under groups), nested; its
//!   leaves are places. Another leaf (a literal, a call, a struct or
//!   tuple-struct expression) is "assignment requires a place" at the
//!   assignment, before any typing; a `..` is "rest assignees are not
//!   implemented" at itself;
//! - the leaves are typed as places left to right (an overloaded index
//!   leaf mutably), and the assignee's type — tuples of the leaves', an
//!   array of one element type, a fresh variable for `_` — is the right
//!   operand's expectation and coercion target, as a plain assignment's
//!   place type is: a mismatched element fails at the element, another
//!   mismatch at the right operand;
//! - each leaf records its own [`PFact::Assign`]; the assignment is `()`,
//!   or `!` when the right operand diverges.
//!
//! The body IR evaluates the right operand into a temporary, reads every
//! leaf's component, then forms each leaf's place, destroys its old value
//! and stores, left to right; the temporary's unassigned parts are
//! destroyed with the statement's temporaries (the block's end in rustc's
//! desugaring), after the stores (`bodies/build.rs`).

use super::body::{Body, Expect, PFact};
use super::infer::{Shape, T, VarKind};
use super::{TResult, ty};
use crate::names::{NONE, walk};
use crate::syntax::config::Configured;
use crate::syntax::{Ast, BinOp, Kind, NodeId};

/// The reference's error for a leaf that is not a place.
const PLACE: &str = "assignment requires a place";
/// The reference's error for a `..` assignee.
const REST: &str = "rest assignees are not implemented";

/// One node of a destructuring assignee, in pre-order.
#[derive(Clone, Copy, Debug)]
pub struct Assignee {
    /// The node as written (a group's outermost node).
    pub outer: NodeId,
    /// The node under its groups.
    pub node: NodeId,
    /// The parent's position in the list, or [`NONE`] for the root.
    pub parent: u32,
    /// The ordinal among the parent's components.
    pub at: u32,
    pub kind: AssigneeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssigneeKind {
    /// A tuple of this many components.
    Tuple(u32),
    /// An array of this many elements.
    Array(u32),
    Wildcard,
    /// `..`.
    Rest,
    /// A place expression (or a leaf the typer rejects).
    Place,
}

/// The node under `node`'s groups.
fn ungroup(ast: &Ast, mut node: NodeId) -> NodeId {
    while let Kind::Group(inner) = ast.node(node).kind {
        node = inner;
    }
    node
}

/// Whether assignment `node` destructures: its left operand is a
/// non-empty tuple, an array or `_`, under groups.
pub fn destructures(ast: &Ast, node: NodeId) -> Option<(NodeId, NodeId)> {
    let Kind::Binary {
        op: BinOp::Assign,
        left,
        right,
    } = ast.node(node).kind
    else {
        return None;
    };
    match ast.node(ungroup(ast, left)).kind {
        Kind::Tuple(items) if !ast.list(items).is_empty() => Some((left, right)),
        Kind::Array(_) | Kind::Wildcard => Some((left, right)),
        _ => None,
    }
}

/// The nodes of assignee `left`, in pre-order (a parent before its
/// components, which are in order).
pub fn assignees(ast: &Ast, configured: &Configured, left: NodeId) -> Vec<Assignee> {
    let mut out: Vec<Assignee> = Vec::new();
    // (outer node, parent, ordinal), last to be visited first.
    let mut stack: Vec<(NodeId, u32, u32)> = vec![(left, NONE, 0)];
    let mut items: Vec<NodeId> = Vec::new();
    while let Some((outer, parent, at)) = stack.pop() {
        let node = ungroup(ast, outer);
        let index = out.len() as u32;
        items.clear();
        let kind = match ast.node(node).kind {
            Kind::Tuple(list) | Kind::Array(list) => {
                items.extend(
                    ast.list(list)
                        .iter()
                        .filter_map(|&raw| walk::active(ast, configured, NodeId::from_index(raw))),
                );
                match ast.node(node).kind {
                    Kind::Tuple(_) => AssigneeKind::Tuple(items.len() as u32),
                    _ => AssigneeKind::Array(items.len() as u32),
                }
            }
            Kind::Wildcard => AssigneeKind::Wildcard,
            Kind::Range {
                start: None,
                end: None,
                inclusive: false,
            } => AssigneeKind::Rest,
            _ => AssigneeKind::Place,
        };
        out.push(Assignee {
            outer,
            node,
            parent,
            at,
            kind,
        });
        for (k, &item) in items.iter().enumerate().rev() {
            stack.push((item, index, k as u32));
        }
    }
    out
}

impl Body<'_, '_> {
    /// Destructuring assignment `node` of `right` to assignee `left` (the
    /// module's rules): `()`, or `!` when `right` diverges.
    pub(super) fn destructure(&mut self, node: NodeId, left: NodeId, right: NodeId) -> TResult<T> {
        let entries = assignees(self.ast, self.configured, left);
        for e in &entries {
            match e.kind {
                AssigneeKind::Rest => return Err(self.error(e.node, REST)),
                AssigneeKind::Place => {
                    if let Err(error) = self.local_place(e.outer) {
                        return Err(match error.message == PLACE {
                            true => self.error(node, PLACE),
                            false => error,
                        });
                    }
                }
                _ => {}
            }
        }
        let old = std::mem::replace(&mut self.div, false);
        // The leaves' types, left to right, then each component's from
        // the last.
        let mut types: Vec<T> = Vec::with_capacity(entries.len());
        for e in &entries {
            let t = match e.kind {
                AssigneeKind::Place => {
                    let t = self.expr(e.outer, Expect::None)?;
                    let def = self.local_place(e.outer)?;
                    if !self.place_calls_empty() {
                        self.index_mutably(e.outer)?;
                    }
                    self.fact(
                        e.outer,
                        PFact::Assign {
                            def,
                            op: None,
                            left: t,
                            right: t,
                        },
                    );
                    t
                }
                AssigneeKind::Wildcard => self.inf.new_var(VarKind::General),
                // Filled below.
                _ => T::canon(ty::UNIT),
            };
            types.push(t);
        }
        let mut parts: Vec<Vec<T>> = entries
            .iter()
            .map(|e| match e.kind {
                AssigneeKind::Tuple(n) | AssigneeKind::Array(n) => {
                    vec![T::canon(ty::UNIT); n as usize]
                }
                _ => Vec::new(),
            })
            .collect();
        for (i, e) in entries.iter().enumerate().rev() {
            let t = match e.kind {
                AssigneeKind::Tuple(0) => T::canon(ty::UNIT),
                AssigneeKind::Tuple(_) => self.inf.tuple(&parts[i]),
                AssigneeKind::Array(n) => {
                    let elem = self.inf.new_var(VarKind::General);
                    for &part in &parts[i] {
                        self.unify(e.node, part, elem)?;
                    }
                    self.inf.shape(Shape::Array(elem, u64::from(n)))
                }
                _ => types[i],
            };
            types[i] = t;
            if !matches!(e.kind, AssigneeKind::Place) {
                self.record_grouped(e.outer, t);
            }
            if e.parent != NONE {
                parts[e.parent as usize][e.at as usize] = t;
            }
        }
        let target = types[0];
        let value = self.expr(right, Expect::Has(target))?;
        let never = self.is_never(value);
        self.coerce(right, value, target)?;
        let t = T::canon(if never { ty::NEVER } else { ty::UNIT });
        self.record(node, t);
        self.div |= never || old;
        Ok(t)
    }

    /// Records `t` for `outer` and each group beneath it.
    fn record_grouped(&mut self, outer: NodeId, t: T) {
        let mut node = outer;
        loop {
            self.record(node, t);
            match self.ast.node(node).kind {
                Kind::Group(inner) => node = inner,
                _ => break,
            }
        }
    }
}
