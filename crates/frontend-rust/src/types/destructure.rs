//! Destructuring assignments (core's `(left, right, dst) =
//! merge_up(..)` in `slice/sort/shared/smallsort.rs` and `(acc,
//! tmp_overflow) = acc.overflowing_mul(base)` in the integer `pow`s).
//!
//! rustc lowers `(a, [b, _]) = rhs` to `{ let (lhs0, [lhs1, _]) = rhs; a =
//! lhs0; b = lhs1; }` (`destructure_assign`), the right operand an
//! extending expression of that block. The reference keeps the assignment
//! whole:
//!
//! - an assignee is a tuple, an array, a tuple constructor's `Path(..)`, a
//!   struct's `Path { field: .. }` or `_` (under groups), nested; its
//!   leaves are places. Another leaf (a literal, a call, a variant of an
//!   enum with others) is "assignment requires a place" at the assignment;
//! - one `..` among its components ignores the parts they leave, as in a
//!   pattern; `(..)` is a tuple's;
//! - the leaves are typed as places left to right (an overloaded index
//!   leaf mutably), and the assignee's type — tuples of the leaves', an
//!   array of one element type and an open length, the constructor's
//!   type, a fresh variable for `_` — is the right operand's expectation
//!   and coercion target, as a plain assignment's place type is: a
//!   mismatched element fails at the element, another mismatch at the
//!   right operand. A tuple with a `..` has the right operand's type, whose
//!   elements the components then meet;
//! - an array's length is then its number of components, as a `let`
//!   pattern's is: an open one takes it (`[x] = make()`), and a value of
//!   another length fails at the assignee;
//! - each leaf records its own [`PFact::Assign`]; the assignment is `()`,
//!   or `!` when the right operand diverges.
//!
//! The body IR evaluates the right operand into a temporary, reads every
//! leaf's component, destroys the temporary's unassigned parts, then forms
//! each leaf's place, destroys its old value and stores, left to right
//! (`bodies/destructure.rs`).

use super::body::{Body, Expect, PFact};
use super::infer::{Shape, T, VarKind, View};
use super::select::FieldSel;
use super::ty::{TyId, TyKind, Types};
use super::{TResult, UNSUPPORTED, ty};
use crate::names::{NONE, walk};
use crate::syntax::config::Configured;
use crate::syntax::{Ast, BinOp, Kind, ListId, NodeId};

/// The reference's error for a leaf that is not a place.
const PLACE: &str = "assignment requires a place";
const RECORD_UPDATE: &str =
    "functional record updates are not allowed in destructuring assignments";

/// One node of a destructuring assignee, in pre-order.
#[derive(Clone, Copy, Debug)]
pub struct Assignee {
    /// The node as written (a group's outermost node).
    pub outer: NodeId,
    /// The node under its groups.
    pub node: NodeId,
    /// The parent's position in the list, or [`NONE`] for the root.
    pub parent: u32,
    /// The parent's component it is, as written: a struct's initializer of
    /// the field, or [`Self::outer`].
    pub written: NodeId,
    /// The ordinal among the parent's components, a `..` not counted.
    pub at: u32,
    /// After a `..`, its one-based ordinal from the last component; else 0.
    pub back: u32,
    pub kind: AssigneeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssigneeKind {
    /// A tuple of `count` components, or `open` with a `..` too.
    Tuple {
        count: u32,
        open: bool,
    },
    /// An array of `count` elements, or `open` with a `..` too.
    Array {
        count: u32,
        open: bool,
    },
    /// The constructor `path` names, of its fields in order.
    Constructor {
        path: NodeId,
        args: ListId,
    },
    /// The struct `path` names, of the fields `fields` initialize; its
    /// `base` is a `..` that ignores the others.
    Record {
        path: NodeId,
        fields: ListId,
        base: Option<NodeId>,
    },
    Wildcard,
    /// A second `..` of one assignee.
    Rest,
    /// A place expression (or a leaf the typer rejects).
    Place,
}

impl Assignee {
    /// The part it takes of the value of `parent`, of type `ty`; `field` is
    /// the field a struct's initializer names.
    pub fn part(
        &self,
        parent: &Assignee,
        ty: TyId,
        (types, adts): (&Types, &super::adt::Adts),
        field: impl FnOnce(NodeId) -> Option<u32>,
    ) -> Option<FieldSel> {
        let position = |count: u32| match self.back {
            0 => self.at,
            back => count.saturating_sub(back),
        };
        Some(match (parent.kind, types.kind(ty)) {
            (AssigneeKind::Record { .. }, _) => FieldSel::Nominal(field(self.written)?),
            (_, TyKind::Tuple(items)) => FieldSel::Tuple(position(types.list(items).len() as u32)),
            (_, TyKind::Array { len_lo, .. }) => FieldSel::Index(position(len_lo)),
            (_, TyKind::Adt { .. }) => {
                let adt = adts.adts[adts.template_of_ty(types, ty)? as usize];
                let variant = adts.variants[adt.first as usize];
                FieldSel::Nominal(variant.first + position(variant.count))
            }
            _ => return None,
        })
    }
}

/// The node under `node`'s groups; `(..)` is a tuple's.
fn ungroup(ast: &Ast, mut node: NodeId) -> NodeId {
    while let Kind::Group(inner) = ast.node(node).kind
        && !is_rest(ast, inner)
    {
        node = inner;
    }
    node
}

/// Whether expression `node` is `..`.
pub(super) fn is_rest(ast: &Ast, node: NodeId) -> bool {
    matches!(
        ast.node(node).kind,
        Kind::Range {
            start: None,
            end: None,
            inclusive: false,
        }
    )
}

/// Whether assignment `node` destructures: its left operand is a
/// non-empty tuple, an array, a call of a path, a struct expression or `_`,
/// under groups.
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
        // (A group left is `(..)`.)
        Kind::Array(_) | Kind::Struct { .. } | Kind::Wildcard | Kind::Group(_) => {
            Some((left, right))
        }
        Kind::Call { callee, .. } if names_constructor(ast, callee) => Some((left, right)),
        _ => None,
    }
}

/// Whether `callee`, a call's in an assignee, may name a constructor.
fn names_constructor(ast: &Ast, callee: NodeId) -> bool {
    matches!(
        ast.node(callee).kind,
        Kind::Name | Kind::Path { .. } | Kind::Qualified { .. }
    )
}

/// The nodes of assignee `left`, in pre-order (a parent before its
/// components, which are in order).
pub fn assignees(ast: &Ast, configured: &Configured, left: NodeId) -> Vec<Assignee> {
    let mut out: Vec<Assignee> = Vec::new();
    // (written node, parent, ordinals), last to be visited first.
    let mut stack: Vec<(NodeId, u32, u32, u32)> = vec![(left, NONE, 0, 0)];
    let mut items: Vec<NodeId> = Vec::new();
    while let Some((written, parent, at, back)) = stack.pop() {
        let outer = match ast.node(written).kind {
            Kind::FieldInit { value, .. } => value,
            _ => written,
        };
        let node = ungroup(ast, outer);
        let index = out.len() as u32;
        items.clear();
        let mut rest = None;
        // Its components but for the first `..`, and whether it has one.
        let mut components = |list| {
            let nodes = ast.list(list).iter();
            for item in
                nodes.filter_map(|&raw| walk::active(ast, configured, NodeId::from_index(raw)))
            {
                match rest.is_none() && is_rest(ast, item) {
                    true => rest = Some(items.len()),
                    false => items.push(item),
                }
            }
            (items.len() as u32, rest.is_some())
        };
        let kind = match ast.node(node).kind {
            Kind::Tuple(list) => {
                let (count, open) = components(list);
                AssigneeKind::Tuple { count, open }
            }
            Kind::Group(_) => AssigneeKind::Tuple {
                count: 0,
                open: true,
            },
            Kind::Array(list) => {
                let (count, open) = components(list);
                AssigneeKind::Array { count, open }
            }
            Kind::Call { callee, args } if names_constructor(ast, callee) => {
                components(args);
                AssigneeKind::Constructor { path: callee, args }
            }
            Kind::Struct { path, fields, base } => {
                components(fields);
                AssigneeKind::Record { path, fields, base }
            }
            Kind::Wildcard => AssigneeKind::Wildcard,
            _ if parent != NONE && is_rest(ast, node) => AssigneeKind::Rest,
            _ => AssigneeKind::Place,
        };
        out.push(Assignee {
            outer,
            node,
            parent,
            written,
            at,
            back,
            kind,
        });
        for (k, &item) in items.iter().enumerate().rev() {
            let back = match rest {
                Some(rest) if rest <= k => (items.len() - k) as u32,
                _ => 0,
            };
            stack.push((item, index, k as u32, back));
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
                AssigneeKind::Rest => {
                    return Err(self.error(e.node, super::pattern::MULTIPLE_RESTS));
                }
                AssigneeKind::Record {
                    base: Some(base), ..
                } if self.ast.node(base).kind != Kind::RestPattern => {
                    return Err(self.error(base, RECORD_UPDATE));
                }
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
        // The leaves' and constructors' types, left to right, then each
        // component's from the last.
        let mut types: Vec<T> = Vec::with_capacity(entries.len());
        let mut parts: Vec<Vec<T>> = Vec::with_capacity(entries.len());
        for e in &entries {
            let mut held = Vec::new();
            let t = match e.kind {
                AssigneeKind::Place => self.leaf_place(e.outer)?,
                AssigneeKind::Constructor { path, args } => {
                    let components = self.active_list(args);
                    let found = self.constructor_assignee(e.node, path, &components)?;
                    let Some((t, fields)) = found else {
                        return Err(self.error(node, PLACE));
                    };
                    held = fields;
                    t
                }
                AssigneeKind::Record { path, fields, base } => {
                    let found = self.record_assignee(e.node, path, fields, base.is_some())?;
                    let Some((t, fields)) = found else {
                        return Err(self.error(node, PLACE));
                    };
                    held = fields;
                    t
                }
                AssigneeKind::Wildcard => self.inf.new_var(VarKind::General),
                // Filled below.
                AssigneeKind::Tuple { count, .. } | AssigneeKind::Array { count, .. } => {
                    held = vec![T::canon(ty::UNIT); count as usize];
                    T::canon(ty::UNIT)
                }
                AssigneeKind::Rest => T::canon(ty::UNIT),
            };
            types.push(t);
            parts.push(held);
        }
        // The arrays' lengths, and whether some tuple's type is the value's.
        let mut lengths: Vec<(usize, T)> = Vec::new();
        let mut opened = false;
        for (i, e) in entries.iter().enumerate().rev() {
            let t = match e.kind {
                AssigneeKind::Tuple { open: true, .. } => {
                    opened = true;
                    self.inf.new_var(VarKind::General)
                }
                AssigneeKind::Tuple { count: 0, .. } => T::canon(ty::UNIT),
                AssigneeKind::Tuple { .. } => self.inf.tuple(&parts[i]),
                AssigneeKind::Array { .. } => {
                    let elem = self.inf.new_var(VarKind::General);
                    for &part in &parts[i] {
                        self.unify(e.node, part, elem)?;
                    }
                    let len = self.inf.new_var(VarKind::General);
                    lengths.push((i, len));
                    self.inf.shape(Shape::ArrayN(elem, len))
                }
                _ => types[i],
            };
            types[i] = t;
            if !matches!(e.kind, AssigneeKind::Place) {
                self.record_grouped(e.outer, t);
            }
            if e.parent == NONE {
                continue;
            }
            let part = parts[e.parent as usize][e.at as usize];
            match entries[e.parent as usize].kind {
                AssigneeKind::Constructor { .. } | AssigneeKind::Record { .. } => {
                    self.unify(e.outer, t, part)?;
                }
                _ => parts[e.parent as usize][e.at as usize] = t,
            }
        }
        let target = types[0];
        let value = self.expr(right, Expect::Has(target))?;
        self.coerce(right, value, target)?;
        if opened {
            self.open_tuples(&entries, &types)?;
        }
        for &(at, len) in lengths.iter().rev() {
            self.assignee_length(&entries, at, len)?;
        }
        let never = self.is_never(value);
        let t = T::canon(if never { ty::NEVER } else { ty::UNIT });
        self.record(node, t);
        self.div |= never || old;
        Ok(t)
    }

    /// The type of assignee leaf `leaf`, a place it assigns.
    fn leaf_place(&mut self, leaf: NodeId) -> TResult<T> {
        let t = self.expr(leaf, Expect::None)?;
        let def = self.local_place(leaf)?;
        if !self.place_calls_empty() {
            self.index_mutably(leaf)?;
        }
        self.fact(
            leaf,
            PFact::Assign {
                def,
                op: None,
                left: t,
                right: t,
            },
        );
        Ok(t)
    }

    /// Meets the components of each tuple with a `..` with the elements
    /// they take of its value, whose type `types` has by now.
    fn open_tuples(&mut self, entries: &[Assignee], types: &[T]) -> TResult<()> {
        // A parent precedes its components.
        for (e, &t) in entries.iter().zip(types) {
            if let Some(parent) = entries.get(e.parent as usize)
                && let AssigneeKind::Tuple { open: true, .. } = parent.kind
                && let View::Tuple(items) = self.view(types[e.parent as usize])
            {
                let known = &self.cx.out.types;
                let at = match e.back {
                    0 => e.at as usize,
                    back => self.inf.child_count(items, known) - back as usize,
                };
                let element = self.inf.child(items, known, at);
                self.unify(e.outer, t, element)?;
            }
            if let AssigneeKind::Tuple { count, open: true } = e.kind {
                match self.view(t) {
                    View::Tuple(items) => {
                        if self.inf.child_count(items, &self.cx.out.types) < count as usize {
                            return Err(self.error(e.node, super::pattern::TUPLE_COUNT));
                        }
                    }
                    View::Var(_) => {
                        return Err(self.error(e.node, super::ANNOTATIONS_NEEDED));
                    }
                    _ => return Err(self.error(e.node, super::pattern::TUPLE_TYPE)),
                }
            }
        }
        Ok(())
    }

    /// Requires length `len` of the value that the array at `at` takes to
    /// be its components' number, or no less with a `..`.
    fn assignee_length(&mut self, entries: &[Assignee], at: usize, len: T) -> TResult<()> {
        let array = entries[at].node;
        let AssigneeKind::Array { count, open } = entries[at].kind else {
            unreachable!("an array's length");
        };
        let n = u64::from(count);
        let len = self.inf.shallow(len);
        match self.view(len) {
            // (An element's number is 32 bits wide.)
            View::Len(m) if open && m > u64::from(u32::MAX) => Err(self.error(array, UNSUPPORTED)),
            View::Len(m) if m == n || open && m > n => Ok(()),
            View::Len(_) => Err(self.error(array, super::pattern::ARRAY_LENGTH)),
            View::Var(_) if open => Err(self.error(array, super::ANNOTATIONS_NEEDED)),
            View::Var(_) => {
                let written = self.inf.shape(Shape::Len(n));
                self.unify(array, len, written)
            }
            _ => Err(self.error(array, super::pattern::ARRAY_TYPE)),
        }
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
