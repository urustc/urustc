//! Whether some instance of a generic type needs drop (rustc's
//! `needs_drop` of a type that names parameters).
//!
//! An aggregate does when its definition has a destructor or a field does,
//! each parameter the field names standing for the argument there (a
//! union's fields never do: rustc's `drop_tys_helper`). So a definition
//! either always does, or does where one of a set of its parameters does:
//! that set is decided once and answers for every application of it, as
//! core's `Option<DynMetadata<U>>` in `any.rs`' `try_as_dyn` holds a
//! pointer and a `PhantomData<U>`, so its `const fn` destroys nothing. A
//! projection or opaque part counts as needing drop, and so does a part
//! that names no parameter while its layout is not known: that answer is
//! not kept.

use super::adt::Adts;
use super::layout::Layout;
use super::ty::{TyId, TyKind, Types};
use crate::names::{FxMap, NONE};

/// What is known of a definition or a type.
#[derive(Clone, Copy)]
enum Known {
    /// A definition whose fields are being looked at.
    Open,
    Always,
    /// Where one of the parameters `lists[.0..].1` does.
    Where(u32, u32),
}

/// Why a type may need drop whatever its parameters stand for.
enum May {
    Always,
    /// For now: a layout is not known yet, or the type holds itself.
    Unsettled,
}

/// The answers of one layout pass.
#[derive(Default)]
pub(super) struct MayDrop {
    definitions: FxMap<u32, Known>,
    types: FxMap<TyId, Known>,
    lists: Vec<u32>,
    /// The parameters met in the types being looked at.
    met: Vec<u32>,
}

/// What the answers follow from.
#[derive(Clone, Copy)]
pub(super) struct Sources<'a> {
    pub types: &'a Types,
    pub adts: &'a Adts,
    pub layouts: &'a [Layout],
}

impl MayDrop {
    /// Whether some instance of `ty` needs drop.
    pub fn instance(&mut self, s: Sources, ty: TyId) -> bool {
        self.met.clear();
        self.part(s, ty).is_err() || !self.met.is_empty()
    }

    /// Notes the parameters by which a value of `ty` may need drop.
    fn part(&mut self, s: Sources, ty: TyId) -> Result<(), May> {
        let types = s.types;
        if !types.has_params(ty) && !types.has_projections(ty) {
            return match s.layouts.get(ty as usize) {
                Some(l) if l.needs_drop() => Err(May::Always),
                Some(l) if l.align != 0 || l.flags != 0 => Ok(()),
                _ => Err(May::Unsettled),
            };
        }
        match types.kind(ty) {
            TyKind::Param { index, .. } => {
                self.met.push(index);
                Ok(())
            }
            // (No element, no destructor.)
            TyKind::Array {
                len_lo: 0,
                len_hi: 0,
                ..
            } => Ok(()),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => self.part(s, elem),
            TyKind::Reference { .. }
            | TyKind::Pointer { .. }
            | TyKind::Function { .. }
            | TyKind::FnItem { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. }
            | TyKind::Prim(_)
            | TyKind::Never
            | TyKind::Foreign { .. } => Ok(()),
            TyKind::Tuple(_) | TyKind::Adt { .. } => {
                let start = self.met.len();
                let known = match self.types.get(&ty) {
                    Some(&known) => known,
                    None => {
                        let held = self.composite(s, ty);
                        let known = self.settle(start, held)?;
                        self.types.insert(ty, known);
                        known
                    }
                };
                let Known::Where(from, to) = known else {
                    return Err(May::Always);
                };
                self.met
                    .extend_from_slice(&self.lists[from as usize..to as usize]);
                Ok(())
            }
            TyKind::Projection { .. }
            | TyKind::Opaque { .. }
            | TyKind::Closure { .. }
            | TyKind::Dynamic { .. } => Err(May::Always),
        }
    }

    /// [`MayDrop::part`] of a tuple's items, or of the arguments by which an
    /// aggregate's definition may need drop.
    fn composite(&mut self, s: Sources, ty: TyId) -> Result<(), May> {
        match s.types.kind(ty) {
            TyKind::Tuple(items) => (s.types.list(items).iter()).try_for_each(|&t| self.part(s, t)),
            TyKind::Adt { def, targs, .. } => {
                let (from, to) = self.definition(s, def)?;
                let targs = s.types.list(targs);
                (from..to).try_for_each(|at| {
                    let param = self.lists[at as usize];
                    match targs.get(param as usize) {
                        Some(&t) => self.part(s, t),
                        None => Err(May::Always),
                    }
                })
            }
            _ => unreachable!("a tuple or an aggregate"),
        }
    }

    /// The parameters (of `lists`) by which a value of aggregate `def` may
    /// need drop.
    fn definition(&mut self, s: Sources, def: u32) -> Result<(u32, u32), May> {
        let known = match self.definitions.get(&def) {
            Some(&known) => known,
            None => {
                self.definitions.insert(def, Known::Open);
                let start = self.met.len();
                let held = self.fields(s, def);
                match self.settle(start, held) {
                    Ok(known) => {
                        self.definitions.insert(def, known);
                        known
                    }
                    Err(may) => {
                        self.definitions.remove(&def);
                        return Err(may);
                    }
                }
            }
        };
        match known {
            Known::Open => Err(May::Unsettled),
            Known::Always => Err(May::Always),
            Known::Where(from, to) => Ok((from, to)),
        }
    }

    /// [`MayDrop::part`] of aggregate `def`'s fields.
    fn fields(&mut self, s: Sources, def: u32) -> Result<(), May> {
        let adts = s.adts;
        let Some(&a) = adts.of_def.get(&def) else {
            return Err(May::Always);
        };
        let a = adts.adts[a as usize];
        if a.drop != NONE {
            return Err(May::Always);
        }
        // Nor does `ManuallyDrop<T>`'s value (core's
        // `ManuallyDrop::into_inner` is a `const fn` taking it by value).
        if a.is_union || def == adts.manually_drop {
            return Ok(());
        }
        (a.first..a.first + a.count)
            .flat_map(|v| adts.variant_fields(v))
            .try_for_each(|f| self.part(s, f.ty))
    }

    /// What `held` and the parameters met from `start` on say of the type or
    /// definition they were met in, which it takes back.
    fn settle(&mut self, start: usize, held: Result<(), May>) -> Result<Known, May> {
        let known = match held {
            Ok(()) => {
                self.met[start..].sort_unstable();
                let from = self.lists.len();
                for &param in &self.met[start..] {
                    if self.lists[from..].last() != Some(&param) {
                        self.lists.push(param);
                    }
                }
                Known::Where(from as u32, self.lists.len() as u32)
            }
            Err(May::Always) => Known::Always,
            Err(May::Unsettled) => return Err(May::Unsettled),
        };
        self.met.truncate(start);
        Ok(known)
    }
}
