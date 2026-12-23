//! Destructor glue recipes (PA17): one `rg.drop.N` per selected type.
//!
//! A recipe is keyed by the identity of the destroyed type (PA18,
//! [`crate::regions::ident`]): an aggregate without type or const
//! parameters by its record alone, so all its lifetime instantiations
//! share it (its components are the declaration's fields); a generic
//! aggregate, a tuple or an array by its identity, regions included, as a
//! generic function's instance is. Construction is post-order on an
//! explicit stack: every component recipe is numbered before the recipe
//! that calls it, and each key is visited once. A recipe lists its
//! components' recipes in destruction order.

use crate::names::{FxMap, NONE};
use crate::regions::ident::Idents;
use crate::regions::rty::RTy;
use crate::types::Typed;
use crate::types::ty::{List, TyId, TyKind};

/// What a recipe destroys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecipeKind {
    /// Aggregate `adt`: its custom destructor first, then its fields
    /// (an enum's active variant's).
    Adt(u32),
    Tuple,
    /// Every element of a nonempty array.
    Array,
    /// Every element of a slice, whose length the glue takes after its
    /// address (PA40: `drop_in_place::<[T]>` under `--panic=unwind`).
    Slice,
    /// Struct `adt` with an unsized tail, whose metadata the glue takes
    /// after its address (PA44: `Rc<Mutex<[T]>>`,
    /// `Box<BufWriter<dyn Write>>`): its custom destructor, the fields
    /// before the tail, then the tail.
    Tailed(u32),
}

/// What a `Box`'s glue destroys behind its pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointee {
    /// A sized value.
    Value,
    /// Each element of a slice.
    Elements,
    /// A struct with an unsized tail ([`RecipeKind::Tailed`]).
    Tailed,
}

#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    /// The type whose layout the recipe follows (a nominal type's
    /// record type).
    pub ty: TyId,
    pub kind: RecipeKind,
    /// The destroyed type's identity.
    pub ident: RTy,
    /// The range of [`Recipes::parts`]: the recipes of the components
    /// whose destruction runs code, in order (an aggregate's over all its
    /// variants).
    pub parts: (u32, u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key {
    /// An aggregate record without type arguments.
    Record(u32),
    Ident(RTy),
}

/// A recipe under construction: `(type, identity, components, next)`.
type Frame = (TyId, RTy, Vec<(TyId, RTy)>, usize);

#[derive(Default)]
pub struct Recipes {
    pub list: Vec<Recipe>,
    pub parts: Vec<u32>,
    by_key: FxMap<Key, u32>,
    /// Alloc's `Box` (PA33), once known: its glue destroys its pointee
    /// first ([`Self::pointee_part`]).
    pub box_def: Option<u32>,
}

impl Recipes {
    /// The record of an aggregate type without type arguments: its
    /// recipe's key.
    fn record(typed: &Typed, ty: TyId) -> Option<u32> {
        match typed.types.kind(ty) {
            TyKind::Adt { targs, .. } if targs == List::EMPTY => typed.adts.of_ty(&typed.types, ty),
            _ => None,
        }
    }

    /// Whether a `ty` value's recipe is keyed by its record alone, so its
    /// identity is not needed.
    pub fn by_record(typed: &Typed, ty: TyId) -> bool {
        Self::record(typed, ty).is_some()
    }

    /// The recipe key of a `ty` value with identity `ident`.
    fn key(typed: &Typed, ty: TyId, ident: RTy) -> Key {
        match Self::record(typed, ty) {
            Some(adt) => Key::Record(adt),
            None => Key::Ident(ident),
        }
    }

    /// The component recipes of recipe `n`.
    pub fn parts_of(&self, n: u32) -> &[u32] {
        let (first, end) = self.list[n as usize].parts;
        &self.parts[first as usize..end as usize]
    }

    /// The components of a `ty` value with identity `ident` whose
    /// destruction runs code, in order, with their identities.
    fn components(
        (typed, box_def): (&Typed, Option<u32>),
        id: &mut Idents<'_>,
        ty: TyId,
        ident: RTy,
        out: &mut Vec<(TyId, RTy)>,
    ) {
        let types = &typed.types;
        // (An object tail's destructor is its table's, not a recipe.)
        let needs =
            |t: TyId| !matches!(types.kind(t), TyKind::Dynamic { .. }) && Self::destroys(typed, t);
        let mut part = |id: &mut Idents<'_>, t: TyId, i: RTy| {
            let i = match i == NONE && !Self::by_record(typed, t) {
                true => id.erased(typed, t),
                false => i,
            };
            out.push((t, i));
        };
        match types.kind(ty) {
            TyKind::Tuple(list) => {
                for (at, &t) in types.list(list).iter().enumerate() {
                    if needs(t) {
                        let i = id.component(ident, at as u32);
                        part(id, t, i);
                    }
                }
            }
            TyKind::Array { elem, .. } | TyKind::Slice(elem) if needs(elem) => {
                let i = id.component(ident, 0);
                part(id, elem, i);
            }
            // A closure's environment is destroyed as a tuple of its
            // fields, in capture order (PA24 `captures/drop-capture`).
            TyKind::Closure {
                id: closure, targs, ..
            } => {
                for (at, &t) in types
                    .closure_env(closure, targs)
                    .unwrap_or(&[])
                    .iter()
                    .enumerate()
                {
                    if needs(t) {
                        let i = id.component(ident, at as u32);
                        part(id, t, i);
                    }
                }
            }
            TyKind::Adt { def, targs, .. } => {
                let adts = &typed.adts;
                let Some(adt) = adts.of_ty(types, ty) else {
                    return;
                };
                if Some(def) == box_def
                    && let Some((t, at)) = Self::pointee_part(typed, ty)
                {
                    let i = match id.rt.kind(ident) {
                        TyKind::Adt { targs, .. } if at != Pointee::Elements => {
                            id.rt.list(targs).first().copied().unwrap_or(NONE)
                        }
                        _ => NONE,
                    };
                    part(id, t, i);
                } else if Some(def) == box_def
                    && let Some(&p) = types.list(targs).first()
                    && let Some(fields) = Self::object_tail_parts(typed, p)
                {
                    for t in fields {
                        part(id, t, NONE);
                    }
                }
                let a = &adts.adts[adt as usize];
                let start = adts.variants[a.first as usize].first;
                let sized = typed.layouts.get(ty).is_sized();
                for v in a.first..a.first + a.count {
                    let variant = adts.variants[v as usize];
                    for f in variant.first..variant.first + variant.count {
                        let t = match adts.fields[f as usize].ty {
                            t if sized => t,
                            t => Self::erased(typed, t),
                        };
                        if !needs(t) {
                            continue;
                        }
                        // A nominal type without type arguments destroys
                        // its declaration's fields.
                        let i = if Self::by_record(typed, t) {
                            NONE
                        } else if targs == List::EMPTY {
                            id.declared(typed, t)
                        } else {
                            id.field(typed, ident, f - start)
                        };
                        part(id, t, i);
                    }
                }
            }
            _ => {}
        }
    }

    /// The types destroying a laid out `ty` value goes on to, when that
    /// runs code: its components', whatever theirs does, and a `Box`'s
    /// (`box_def`) pointee.
    pub fn reached(typed: &Typed, box_def: u32, ty: TyId, out: &mut Vec<TyId>) {
        let types = &typed.types;
        if !Self::destroys(typed, ty) {
            return;
        }
        match types.kind(ty) {
            TyKind::Tuple(list) => out.extend_from_slice(types.list(list)),
            TyKind::Array { elem, .. } | TyKind::Slice(elem) => out.push(elem),
            TyKind::Closure { id, targs, .. } => {
                out.extend_from_slice(types.closure_env(id, targs).unwrap_or(&[]));
            }
            TyKind::Adt { def, targs, .. } => {
                if def == box_def {
                    out.extend(types.list(targs).first());
                }
                if let Some(adt) = typed.adts.of_ty(types, ty) {
                    let a = typed.adts.adts[adt as usize];
                    for v in a.first..a.first + a.count {
                        let fields = typed.adts.variant_fields(v);
                        out.extend(fields.iter().map(|f| Self::erased(typed, f.ty)));
                    }
                }
            }
            _ => {}
        }
    }

    /// The form of `ty` its layout is of.
    fn erased(typed: &Typed, ty: TyId) -> TyId {
        typed.types.find_erased(ty).unwrap_or(ty)
    }

    /// Whether destroying a `ty` value runs code. An unsized type's
    /// layout does not say: an object's table does, a slice's elements
    /// and a struct's destructor and fields do.
    pub fn destroys(typed: &Typed, ty: TyId) -> bool {
        let layout = typed.layouts.get(ty);
        if layout.is_sized() {
            return layout.needs_drop();
        }
        let (types, adts) = (&typed.types, &typed.adts);
        match types.kind(ty) {
            TyKind::Dynamic { .. } => true,
            TyKind::Slice(elem) => Self::destroys(typed, elem),
            TyKind::Adt { def, .. } if def != adts.manually_drop => {
                adts.of_ty(types, ty).is_some_and(|adt| {
                    let a = adts.adts[adt as usize];
                    let fields = adts.variant_fields(a.first);
                    let destroys = |t: TyId| Self::destroys(typed, Self::erased(typed, t));
                    a.drop != NONE || fields.iter().any(|f| destroys(f.ty))
                })
            }
            _ => false,
        }
    }

    /// The component a `Box<P, A>` (`ty`) destroys behind its pointer
    /// before its destructor runs (rustc's box drop elaboration): a
    /// pointee whose destruction runs code, or a slice's element; an
    /// object pointee has none (its destruction runs through its table),
    /// and an object-tailed struct's may be its fields
    /// ([`Self::object_tail_parts`]).
    pub fn pointee_part(typed: &Typed, ty: TyId) -> Option<(TyId, Pointee)> {
        let types = &typed.types;
        let TyKind::Adt { targs, .. } = types.kind(ty) else {
            return None;
        };
        let &p = types.list(targs).first()?;
        if !Self::destroys(typed, p) {
            return None;
        }
        match types.kind(p) {
            TyKind::Slice(elem) => Some((elem, Pointee::Elements)),
            TyKind::Dynamic { .. } => None,
            _ if types.is_sized(p) => Some((p, Pointee::Value)),
            _ => (Self::object_tail_parts(typed, p).is_none()).then_some((p, Pointee::Tailed)),
        }
    }

    /// The fields an object-tailed struct `ty` destroys before its tail
    /// object (PA33: alloc's `Rc<RefCell<dyn FnMut()>>`), in field order
    /// through each nested tail: the types of those whose destruction
    /// runs code. `None` unless `ty` is a struct whose tail ends in an
    /// object that it destroys and none of its structs has a destructor.
    pub fn object_tail_parts(typed: &Typed, mut ty: TyId) -> Option<Vec<TyId>> {
        let (types, adts) = (&typed.types, &typed.adts);
        let mut out = Vec::new();
        let mut nested = false;
        loop {
            match types.kind(ty) {
                TyKind::Dynamic { .. } if nested => return Some(out),
                TyKind::Adt { def, .. } if def != adts.manually_drop => {}
                _ => return None,
            }
            let adt = adts.of_ty(types, ty)?;
            let a = adts.adts[adt as usize];
            if a.is_enum || a.drop != NONE {
                return None;
            }
            // (Laid out under their erased types.)
            let (tail, prefix) = adts.variant_fields(a.first).split_last()?;
            for f in prefix {
                let t = types.find_erased(f.ty)?;
                if typed.layouts.get(t).needs_drop() {
                    out.push(t);
                }
            }
            (ty, nested) = (types.find_erased(tail.ty)?, true);
        }
    }

    /// The recipe of a `ty` value with identity `ident` ([`NONE`] when
    /// unknown or not needed), constructing it and its components
    /// post-order.
    pub fn construct(&mut self, typed: &Typed, id: &mut Idents<'_>, ty: TyId, ident: RTy) -> u32 {
        let ident = match ident == NONE && !Self::by_record(typed, ty) {
            true => id.erased(typed, ty),
            false => ident,
        };
        let root = Self::key(typed, ty, ident);
        if let Some(&n) = self.by_key.get(&root) {
            return n;
        }
        let mut stack: Vec<Frame> = Vec::new();
        let mut parts = Vec::new();
        Self::components((typed, self.box_def), id, ty, ident, &mut parts);
        stack.push((ty, ident, parts, 0));
        // The keys on the stack: only a `Box`'s pointee (PA33) closes a
        // cycle back to one, whose part is numbered once it is.
        let mut open: FxMap<Key, ()> = FxMap::default();
        open.insert(root, ());
        let mut cycles: Vec<(usize, Key)> = Vec::new();
        while let Some((_, _, parts, next)) = stack.last_mut() {
            if *next < parts.len() {
                let (child, inner) = parts[*next];
                *next += 1;
                let key = Self::key(typed, child, inner);
                if !self.by_key.contains_key(&key) && open.insert(key, ()).is_none() {
                    let mut grand = Vec::new();
                    Self::components((typed, self.box_def), id, child, inner, &mut grand);
                    stack.push((child, inner, grand, 0));
                }
                continue;
            }
            let (t, ident, parts, _) = stack.pop().expect("a constructed frame");
            let key = Self::key(typed, t, ident);
            if self.by_key.contains_key(&key) {
                continue;
            }
            let first = self.parts.len() as u32;
            for &(child, inner) in &parts {
                let child = Self::key(typed, child, inner);
                match self.by_key.get(&child) {
                    Some(&n) => self.parts.push(n),
                    None => {
                        cycles.push((self.parts.len(), child));
                        self.parts.push(NONE);
                    }
                }
            }
            let (ty, kind) = match (key, typed.adts.of_ty(&typed.types, t)) {
                (_, Some(adt)) => {
                    let kind = match typed.layouts.get(t).is_sized() {
                        true => RecipeKind::Adt(adt),
                        false => RecipeKind::Tailed(adt),
                    };
                    (typed.adts.adts[adt as usize].ty, kind)
                }
                _ => match typed.types.kind(t) {
                    TyKind::Array { .. } => (t, RecipeKind::Array),
                    TyKind::Slice(_) => (t, RecipeKind::Slice),
                    _ => (t, RecipeKind::Tuple),
                },
            };
            self.by_key.insert(key, self.list.len() as u32);
            self.list.push(Recipe {
                ty,
                kind,
                ident,
                parts: (first, self.parts.len() as u32),
            });
        }
        for (at, key) in cycles {
            self.parts[at] = self.by_key[&key];
        }
        self.by_key[&root]
    }
}
