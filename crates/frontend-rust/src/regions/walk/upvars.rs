//! The places of a closure body's captured bindings.
//!
//! rustc gives each captured path a borrow, and so a region, of its own:
//! the body's place of the path is a dereference of it, behind the
//! receiver for a mutable capture of an `FnMut` closure ("captured
//! variable cannot escape"). `|| { p.1 += 1; &p.0 }` returns a borrow of
//! `p.0`'s loan alone, which the receiver does not bound. A binding
//! captured by one path is that dereference itself; the projections of
//! one captured by several follow their paths, a tree each closure body
//! adds to ([`Upvars::steps`]), to the capture that holds the place.

use super::{Place, Val, Walk};
use crate::names::{FxMap, NONE};
use crate::regions::graph::Rg;
use crate::regions::rty::{self, RTy};
use crate::syntax::NodeId;
use crate::types::closure::{Capture, CaptureMode, Step};
use crate::types::ty::{Region, TyKind};

/// What a body's place of a captured path dereferences.
#[derive(Clone, Copy)]
pub(super) struct Upvar {
    /// The capture's region (the receiver's for a by-value capture).
    region: Rg,
    mutable: bool,
    /// The region of the receiver it lies behind, or [`NONE`].
    receiver: Rg,
}

/// A captured binding in the closure bodies being walked.
#[derive(Clone, Copy)]
pub(super) struct Root {
    /// Its only capture; of several, one that every capture outlives.
    upvar: Upvar,
    /// The root of its captured paths when it has several, or [`NONE`].
    paths: u32,
}

/// A part of a binding captured by several paths, short of a capture.
#[derive(Clone, Copy)]
struct Part {
    def: u32,
    path: u32,
    /// Its dereferences after the binding ([`Walk::derefs`]).
    derefs: (u32, u32),
}

/// The captured bindings, and the paths of those captured by several.
#[derive(Default)]
pub(super) struct Upvars {
    roots: FxMap<u32, Root>,
    steps: FxMap<(u32, Step), u32>,
    /// Each path's capture, or `None` short of one.
    paths: Vec<Option<Upvar>>,
    parts: Vec<Part>,
}

/// The captured bindings a closure's body replaced, to restore after it.
pub(super) type Saved = Vec<(u32, Option<Root>)>;

impl Upvars {
    pub(super) fn holds(&self, def: u32) -> bool {
        self.roots.contains_key(&def)
    }

    fn path(&mut self) -> u32 {
        self.paths.push(None);
        self.paths.len() as u32 - 1
    }

    /// States that the captured path of `capture` from `at` is `upvar`.
    fn add_path(&mut self, mut at: u32, capture: &Capture, upvar: Upvar) {
        for &step in &capture.path {
            at = match self.steps.get(&(at, step)) {
                Some(&next) => next,
                None => {
                    let next = self.path();
                    self.steps.insert((at, step), next);
                    next
                }
            };
        }
        self.paths[at as usize] = Some(upvar);
    }

    fn part(&mut self, part: Part) -> Place {
        self.parts.push(part);
        Place::Upvar(self.parts.len() as u32 - 1)
    }

    pub(super) fn restore(&mut self, saved: Saved) {
        for (def, prior) in saved.into_iter().rev() {
            match prior {
                Some(root) => self.roots.insert(def, root),
                None => self.roots.remove(&def),
            };
        }
    }
}

impl Walk<'_, '_> {
    /// Enters the body of the closure at `node` with `captures`, its
    /// by-reference ones' regions `regions` in order, its mutable ones
    /// behind the receiver of region `receiver` (or [`NONE`]).
    pub(super) fn enter_upvars(
        &mut self,
        node: NodeId,
        captures: &[Capture],
        regions: &[Rg],
        receiver: Rg,
    ) -> Saved {
        let mut saved = Vec::new();
        let mut counts: FxMap<u32, u32> = FxMap::default();
        let borrowed = || (captures.iter()).filter(|c| c.mode != CaptureMode::ByValue);
        for c in borrowed() {
            *counts.entry(c.root).or_default() += 1;
        }
        let mut entered: FxMap<u32, ()> = FxMap::default();
        for (c, &region) in borrowed().zip(regions) {
            let mutable = c.mode >= CaptureMode::Unique;
            let upvar = Upvar {
                region,
                mutable,
                receiver: if mutable { receiver } else { NONE },
            };
            let several = counts[&c.root] > 1;
            if entered.insert(c.root, ()).is_none() {
                let (first, paths) = match several {
                    true => (self.var(), self.upvars.path()),
                    false => (region, NONE),
                };
                let root = Root {
                    upvar: Upvar {
                        region: first,
                        ..upvar
                    },
                    paths,
                };
                saved.push((c.root, self.upvars.roots.insert(c.root, root)));
            }
            if !several {
                continue;
            }
            let root = (self.upvars.roots.get_mut(&c.root)).expect("the capture's root is entered");
            if mutable {
                (root.upvar.mutable, root.upvar.receiver) = (true, receiver);
            }
            let root = *root;
            self.upvars.add_path(root.paths, c, upvar);
            self.require(region, root.upvar.region, node);
        }
        saved
    }

    /// The by-value captures of `captures` whose bindings no borrow
    /// captures lie in the environment, behind the receiver of region
    /// `receiver`, `mutable` or not.
    pub(super) fn enter_owned_upvars(
        &mut self,
        captures: &[Capture],
        (receiver, mutable): (Rg, bool),
        saved: &mut Saved,
    ) {
        let mut entered: FxMap<u32, ()> = saved.iter().map(|&(def, _)| (def, ())).collect();
        for c in captures {
            if c.mode == CaptureMode::ByValue && entered.insert(c.root, ()).is_none() {
                let root = Root {
                    upvar: Upvar {
                        region: receiver,
                        mutable,
                        receiver: NONE,
                    },
                    paths: NONE,
                };
                saved.push((c.root, self.upvars.roots.insert(c.root, root)));
            }
        }
    }

    /// The place of local `def`'s root: what its capture's is in the
    /// closure bodies being walked, else local storage.
    pub(super) fn root_place(&mut self, def: u32) -> Place {
        match self.upvars.roots.get(&def).copied() {
            None => Place::Local,
            Some(Root { upvar, paths: NONE }) => self.upvar_place(upvar, (0, 0)),
            Some(Root { paths, .. }) => self.upvars.part(Part {
                def,
                path: paths,
                derefs: (0, 0),
            }),
        }
    }

    /// The place `derefs` from the one `upvar` dereferences.
    fn upvar_place(&mut self, upvar: Upvar, (lo, hi): (u32, u32)) -> Place {
        let start = self.derefs.len() as u32;
        if upvar.receiver != NONE {
            self.derefs.push((upvar.receiver, true));
        }
        self.derefs.push((upvar.region, upvar.mutable));
        self.derefs.extend_from_within(lo as usize..hi as usize);
        Place::Derefs(start, self.derefs.len() as u32)
    }

    /// `part` projected by `step`, `derefs` from its binding: the
    /// capture's place where one holds it.
    fn part_step(&mut self, part: Part, step: Step, derefs: (u32, u32)) -> Place {
        let upvar = match self.upvars.steps.get(&(part.path, step)) {
            Some(&path) => match self.upvars.paths[path as usize] {
                Some(upvar) => upvar,
                None => {
                    return self.upvars.part(Part {
                        path,
                        derefs,
                        ..part
                    });
                }
            },
            None => self.upvars.roots[&part.def].upvar,
        };
        self.upvar_place(upvar, derefs)
    }

    /// The place of a dereference of the reference of `region` at `place`.
    pub(super) fn deref_place(&mut self, place: Place, region: Region, mutable: bool) -> Place {
        let start = self.derefs.len() as u32;
        let part = match place {
            Place::Upvar(at) => Some(self.upvars.parts[at as usize]),
            _ => None,
        };
        let before = match (part, place) {
            (Some(part), _) => part.derefs,
            (None, Place::Derefs(lo, hi)) => (lo, hi),
            _ => (0, 0),
        };
        (self.derefs).extend_from_within(before.0 as usize..before.1 as usize);
        if let Some(r) = rty::rg(region) {
            self.derefs.push((r, mutable));
        }
        let derefs = (start, self.derefs.len() as u32);
        match part {
            Some(part) => self.part_step(part, Step::Deref, derefs),
            None => Place::Derefs(derefs.0, derefs.1),
        }
    }

    /// The place `step` of the value at `place`, which holds it.
    pub(super) fn step_place(&mut self, place: Place, step: Step) -> Place {
        let Place::Upvar(at) = place else {
            return place;
        };
        let part = self.upvars.parts[at as usize];
        self.part_step(part, step, part.derefs)
    }

    /// What alloc's `Box` value `v` owns, at the box's own place as a
    /// field is (`&**self` in its `Deref` lives as long as `*self`);
    /// `None` for another type.
    pub(super) fn boxed_value(&mut self, v: Val) -> Option<Val> {
        let TyKind::Adt { def, targs, .. } = self.rx.rt.kind(v.ty) else {
            return None;
        };
        if def != self.rx.k.owned_box_def() {
            return None;
        }
        Some(Val {
            ty: *self.rx.rt.list(targs).first()?,
            place: self.step_place(v.place, Step::Deref),
        })
    }

    /// The place of field `index` ([`crate::types::Fact::Field`]) of the
    /// `ty` value at `place`.
    pub(super) fn field_place(&mut self, place: Place, ty: RTy, index: Option<u32>) -> Place {
        // The value of a union's field is not promoted (rustc's
        // `validate_place`), a borrow of the field is.
        if let Place::Const | Place::Static = place
            && let TyKind::Adt { def, .. } = self.rx.rt.kind(ty)
            && (self.rx.typed.adts.of_def.get(&def))
                .is_some_and(|&a| self.rx.typed.adts.adts[a as usize].is_union)
        {
            return match place {
                Place::Const => Place::ConstBase,
                _ => Place::StaticBase,
            };
        }
        let (Place::Upvar(_), Some(index)) = (place, index) else {
            return place;
        };
        let first = match self.rx.rt.kind(ty) {
            TyKind::Adt { def, .. } => {
                let adts = &self.rx.typed.adts;
                (adts.of_def.get(&def)).map_or(0, |&a| {
                    adts.variants[adts.adts[a as usize].first as usize].first
                })
            }
            _ => 0,
        };
        self.step_place(place, Step::Field(index.wrapping_sub(first)))
    }

    /// The place a borrow of `place` is of: a part no capture holds is
    /// its binding's.
    pub(super) fn whole_place(&mut self, place: Place) -> Place {
        let Place::Upvar(at) = place else {
            return place;
        };
        let part = self.upvars.parts[at as usize];
        let upvar = self.upvars.roots[&part.def].upvar;
        self.upvar_place(upvar, part.derefs)
    }
}
