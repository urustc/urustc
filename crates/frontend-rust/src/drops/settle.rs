//! The records and layouts destruction reads (PA45).
//!
//! An aggregate instance's record is made when its type is first named or
//! held by value, so a type named only behind a `Box` has none until a
//! later pass. A destructor is not stopped by the `Box`: its recipe
//! ([`Recipes`]) holds the pointee's fields, and those
//! fields' boxes' pointees. Each body's types are followed here before its
//! destructions are planned, and a destroyed type before its recipe is
//! constructed. A type is followed once, nearest first, and one behind
//! more than [`MAX_DEPTH`] boxes is refused: rustc's drop check stops
//! there too, as it must for a type that grows without end.

use super::Recipes;
use crate::bodies::Bodies;
use crate::lower::{LResult, LowerError};
use crate::names::{Crate, NONE};
use crate::types::ty::{List, TyId, TyKind};
use crate::types::{TypeError, Typed};
use std::collections::VecDeque;

/// The boxes a destruction passes through (rustc's default
/// `recursion_limit`).
const MAX_DEPTH: u32 = 128;
const TOO_DEEP: &str = "overflow while adding drop-check rules";

/// The types followed so far.
#[derive(Default)]
pub struct Settled {
    seen: Vec<bool>,
    /// The types to follow, with the boxes each is behind.
    work: VecDeque<(TyId, u32)>,
}

impl Settled {
    fn push(&mut self, ty: TyId, depth: u32) {
        let at = ty as usize;
        if at >= self.seen.len() {
            self.seen.resize(at + 1, false);
        }
        if !std::mem::replace(&mut self.seen[at], true) {
            self.work.push_back((ty, depth));
        }
    }

    /// Follows the types of body `at`'s places and values.
    pub fn body(&mut self, k: &Crate, typed: &mut Typed, b: &Bodies, at: usize) -> LResult<()> {
        if k.owned_box_def() == NONE {
            return Ok(());
        }
        let [locals, values, _, _, projections] = b.ranges(at);
        for l in &b.locals[locals] {
            self.push(l.ty, 0);
        }
        for v in &b.values[values] {
            self.push(v.ty, 0);
        }
        for p in &b.projections[projections] {
            self.push(p.ty, 0);
        }
        let refused = || LowerError::at_body(k, b, at, TOO_DEEP);
        self.follow(k, typed, refused)
    }

    /// Follows type `ty`.
    pub fn ty(&mut self, k: &Crate, typed: &mut Typed, ty: TyId) -> LResult<()> {
        if k.owned_box_def() == NONE {
            return Ok(());
        }
        self.push(ty, 0);
        self.follow(k, typed, || LowerError::new(0, 0, TOO_DEEP))
    }

    /// Follows the types on the work list; `refused` is the error of one
    /// too many boxes deep.
    fn follow(
        &mut self,
        k: &Crate,
        typed: &mut Typed,
        refused: impl Fn() -> LowerError,
    ) -> LResult<()> {
        // Without alloc's `Box` no type is reached but by value, whose
        // record its holder's made.
        let box_def = k.owned_box_def();
        if box_def == NONE {
            self.work.clear();
            return Ok(());
        }
        let mut parts = Vec::new();
        while let Some((ty, depth)) = self.work.pop_front() {
            if typed.types.has_params(ty) {
                continue;
            }
            let recorded = match typed.types.kind(ty) {
                TyKind::Adt { targs, .. } => {
                    targs == List::EMPTY || typed.adts.inst_of.contains_key(&ty)
                }
                _ => true,
            };
            if !recorded || ty as usize >= typed.layouts.layouts.len() {
                extend(k, typed).map_err(|e| LowerError::new(e.file, e.offset, e.message))?;
            }
            Recipes::reached(typed, box_def, ty, &mut parts);
            let boxed = matches!(typed.types.kind(ty), TyKind::Adt { def, .. } if def == box_def);
            let depth = depth + u32::from(boxed);
            if depth > MAX_DEPTH && !parts.is_empty() {
                return Err(refused());
            }
            for part in parts.drain(..) {
                self.push(part, depth);
            }
        }
        Ok(())
    }
}

/// Makes the records of the types interned since the last pass, then
/// their layouts.
pub fn extend(k: &Crate, typed: &mut Typed) -> Result<(), TypeError> {
    typed.instantiate_own_records()?;
    crate::types::layout::extend(&typed.types, &typed.adts, k, &mut typed.layouts)
}
