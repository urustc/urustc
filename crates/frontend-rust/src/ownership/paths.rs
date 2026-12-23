//! The move paths an ownership inspection shows.
//!
//! Every local has a root path, in local order. Each body projection then
//! demands, in projection order, the path of its place: a field of a tuple
//! or nominal (the enum-wide field ordinal), or a selected constant
//! element or subarray (pattern checking's `Element` projections). A
//! temporary gets its root path when a projection first selects from it.
//! Projections of the same parent and selection share a path. Ordinary
//! indexing keeps the array indivisible, so neither an index projection
//! nor anything below it has a path, and a dereference has none either,
//! except a guard view's: the view is the binding it views, so its fields
//! are its own paths.
//!
//! A path's subtree is a half-open bit interval laid out depth first:
//! roots in ID order, children in creation order, each path's own
//! (shallow) bit first. Unmentioned fields stay in their parent's shallow
//! bit. The layout keeps an explicit stack, so nesting costs no host
//! stack.

use super::protect::Protection;
use crate::bodies::{Place, ProjKind, Role};
use crate::names::{FxMap, NONE};
use crate::types::ty::{TyId, TyKind};

/// Marks a path root that is a temporary value rather than a local.
pub const TEMP: u32 = 1 << 31;

/// How a path selects from its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    Root,
    TupleField(u32),
    /// A struct's or enum's field, by its enum-wide ordinal.
    NominalField(u32),
    ArrayIndex(u64),
    /// The elements `start..end`.
    Subarray(u64, u64),
}

/// One move path: 24 bytes plus its step.
#[derive(Clone, Copy, Debug)]
pub struct PathRec {
    pub ty: TyId,
    /// The root local, or a temporary value marked [`TEMP`].
    pub root: u32,
    /// The parent path (body-relative), or [`NONE`].
    pub parent: u32,
    pub step: Step,
    /// The subtree's bits `lo..hi`.
    pub lo: u32,
    pub hi: u32,
}

/// Reusable storage for building each body's paths.
#[derive(Default)]
pub(super) struct PathScratch {
    /// Per body projection, its path or [`NONE`].
    proj: Vec<u32>,
    temps: FxMap<u32, u32>,
    children: FxMap<(u32, Step), u32>,
    first: Vec<u32>,
    last: Vec<u32>,
    next: Vec<u32>,
    stack: Vec<(u32, u32)>,
}

impl PathScratch {
    /// Appends the paths of body `res` (`locals` locals, `projections`
    /// projections) to `out`.
    pub(super) fn build(
        &mut self,
        res: &Protection<'_>,
        locals: usize,
        projections: usize,
        out: &mut Vec<PathRec>,
    ) {
        let base = out.len();
        self.temps.clear();
        self.children.clear();
        for local in 0..locals as u32 {
            let ty = res.b.locals[res.locals + local as usize].ty;
            out.push(root(ty, local));
        }
        self.proj.clear();
        self.proj.resize(projections, NONE);
        for p in 0..projections {
            let proj = res.b.projections[res.projections + p];
            let parent = match proj.base {
                Place::Local(local) => local,
                Place::Temporary(v) => {
                    let next = (out.len() - base) as u32;
                    *self.temps.entry(v).or_insert_with(|| {
                        out.push(root(res.b.values[res.values + v as usize].ty, v | TEMP));
                        next
                    })
                }
                Place::Projection(q) if (q as usize) < p => self.proj[q as usize],
                Place::Projection(_) | Place::Static(_) => NONE,
            };
            if parent == NONE {
                continue;
            }
            let parent_ty = out[base + parent as usize].ty;
            // A union's fields share its own path: a move out of one
            // moves the union, a read of any needs all of it (rustc's
            // `MoveError::UnionMove`).
            if matches!(proj.kind, ProjKind::Field(_))
                && res
                    .typed
                    .adts
                    .of_ty(&res.typed.types, parent_ty)
                    .is_some_and(|a| res.typed.adts.adts[a as usize].is_union)
            {
                self.proj[p] = parent;
                continue;
            }
            let step = match proj.kind {
                ProjKind::Field(at) => match res.typed.types.kind(parent_ty) {
                    TyKind::Tuple(_) => Step::TupleField(at),
                    _ => Step::NominalField(at),
                },
                ProjKind::Element(at) => element(res, parent_ty, proj.ty, at),
                ProjKind::Deref { .. } => {
                    let view = matches!(proj.base, Place::Local(local)
                        if res.b.locals[res.locals + local as usize].role == Role::View);
                    if view {
                        self.proj[p] = parent;
                    }
                    continue;
                }
                // Slice selections are behind a dereference.
                ProjKind::Index(_)
                | ProjKind::FromEnd { .. }
                | ProjKind::Subslice { .. }
                | ProjKind::Range { .. } => {
                    continue;
                }
            };
            let next = (out.len() - base) as u32;
            let id = *self.children.entry((parent, step)).or_insert_with(|| {
                let r = out[base + parent as usize].root;
                out.push(PathRec {
                    ty: proj.ty,
                    root: r,
                    parent,
                    step,
                    lo: 0,
                    hi: 0,
                });
                next
            });
            self.proj[p] = id;
        }
        self.layout(&mut out[base..]);
    }

    /// Assigns each path's subtree interval, depth first.
    fn layout(&mut self, paths: &mut [PathRec]) {
        let n = paths.len();
        for list in [&mut self.first, &mut self.last, &mut self.next] {
            list.clear();
            list.resize(n, NONE);
        }
        for id in 0..n as u32 {
            let parent = paths[id as usize].parent;
            if parent == NONE {
                continue;
            }
            match self.last[parent as usize] {
                NONE => self.first[parent as usize] = id,
                last => self.next[last as usize] = id,
            }
            self.last[parent as usize] = id;
        }
        let mut bit = 0;
        for start in 0..n as u32 {
            if paths[start as usize].parent != NONE {
                continue;
            }
            paths[start as usize].lo = bit;
            bit += 1;
            self.stack.push((start, self.first[start as usize]));
            while let Some(top) = self.stack.last_mut() {
                let (id, child) = *top;
                if child == NONE {
                    paths[id as usize].hi = bit;
                    self.stack.pop();
                    continue;
                }
                top.1 = self.next[child as usize];
                paths[child as usize].lo = bit;
                bit += 1;
                self.stack.push((child, self.first[child as usize]));
            }
        }
    }
}

fn root(ty: TyId, root: u32) -> PathRec {
    PathRec {
        ty,
        root,
        parent: NONE,
        step: Step::Root,
        lo: 0,
        hi: 0,
    }
}

/// The selection of constant element `at` of an array of type `base`:
/// one element, or a subarray of `ty`'s length.
fn element(res: &Protection<'_>, base: TyId, ty: TyId, at: u32) -> Step {
    let types = &res.typed.types;
    let at = u64::from(at);
    match (types.kind(base), types.kind(ty)) {
        (TyKind::Array { elem, .. }, TyKind::Array { len_lo, len_hi, .. }) if ty != elem => {
            Step::Subarray(at, at + (u64::from(len_lo) | u64::from(len_hi) << 32))
        }
        _ => Step::ArrayIndex(at),
    }
}
