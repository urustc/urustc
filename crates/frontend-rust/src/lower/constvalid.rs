//! The validity of a finished constant's or static's value.
//!
//! Safe code only makes valid values, so a run is not checked at all until
//! it makes one from bytes of another type: a transmute, a union, or a
//! read, write or reference through a raw pointer ([`Forged`]). The value
//! of such a run is checked when it is finished, as rustc checks every
//! one: each scalar is initialized, holds no pointer's bytes and is in its
//! type's range, each enum has a variant's tag, and each reference is
//! aligned, in bounds and leads to a value valid for its referent's type.
//!
//! Storage read at the type it was made with needs no check of its own:
//! only its pointers are followed. Its other bytes are checked where a
//! reference views it at another type or where a forged run made it.
//!
//! A static's reference into a static is not followed, as in rustc, unless
//! the static is on a cycle of references: the content of a cyclic
//! reference is not known when it is made, so it is checked, with all it
//! leads to, when its statics are finished
//! (`hosted-cyclic-transitive`). A reference into a static that has no
//! value yet waits for the end of evaluation ([`Lower::check_deferred`]).
//!
//! A value records no padding: the bytes between fields, and those of an
//! enum's inactive variants, are absent as zero scalars are. Where bytes
//! are viewed at another type than their storage's, the absent ones are
//! looked up in the storage's type ([`Lower::uninit_runs`]). A run that
//! may have initialized padding (a zeroed struct) is marked, and its
//! absent bytes are zeros.

use std::rc::Rc;

use super::Lower;
use super::consteval::{Base, CPlace, EResult, NO_LEN, POINTER_BYTES, Stop, Value, bits_of};
use super::data::{MAX_WRITES, Target, Write};
use crate::names::{FxMap, FxSet, NONE};
use crate::types::layout::NULL_CARRIER;
use crate::types::ty::{self, TyId, TyKind};

const INVALID_BOOL: &str = "constant has an invalid bool representation";
const INVALID_CHAR: &str = "constant has an invalid char representation";
const INVALID_TAG: &str = "constant has an invalid enum tag";
const INVALID_RANGE: &str = "constant is outside the valid range of its type";
const INVALID_FUNCTION: &str = "constant function pointer does not address a function";
const INVALID_TABLE: &str = "constant object pointer has no vtable";
const INVALID_TEXT: &str = "constant string is not valid UTF-8";
const UNINIT: &str = "constant uses uninitialized bytes";
const CYCLIC_UNINIT: &str = "cyclic reference uses uninitialized bytes";
const CYCLIC_POINTER: &str = "cyclic numeric reference uses symbolic pointer bytes";

/// What a run made of other bytes.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Forged {
    /// Values, which may be invalid.
    pub(super) values: bool,
    /// Values whose padding may be initialized.
    pub(super) padding: bool,
}

impl Forged {
    const VALUES: Forged = Forged {
        values: true,
        padding: false,
    };

    pub(super) fn add(&mut self, other: Forged) {
        self.values |= other.values;
        self.padding |= other.padding;
    }
}

/// The forged runs, and what of their values is checked.
#[derive(Default)]
pub(super) struct Validity {
    /// The running body's run so far.
    pub(super) run: Forged,
    /// The finished runs that forged: per definition, and the disjoint
    /// ranges of targets they made, ascending.
    defs: FxMap<u32, Forged>,
    targets: Vec<(u32, u32, Forged)>,
    /// The finished targets viewed, whose writes are sorted, and whether
    /// they hold pointers or uninitialized bytes.
    images: FxMap<u32, bool>,
    /// The referents checked or being checked, and whether references
    /// from them into statics were followed.
    seen: FxSet<(Referent, bool)>,
    /// The references into statics without a value yet, and the
    /// definition each is a part of.
    deferred: Vec<(u32, Referent)>,
    /// The forged statics not yet known to be on a cycle.
    statics: Vec<u32>,
    /// Whether a type has padding.
    padded: FxMap<TyId, bool>,
}

/// A referent: its target, offset, type and metadata.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Referent {
    target: u32,
    at: u64,
    ty: TyId,
    meta: u64,
}

/// The bytes a walk checks: the writes, sorted.
struct Image {
    writes: Value,
    /// Whether some are a pointer's or uninitialized.
    special: bool,
    /// The type whose padding the absent bytes may be, when they are not
    /// zeros.
    padded: Option<TyId>,
    /// Whether every scalar is checked, or only pointers are followed.
    full: bool,
    /// Whether a cyclic reference led here.
    cyclic: bool,
}

type Checked<V = ()> = Result<V, &'static str>;

impl Image {
    /// The writes that cover bytes of `[from, to)`.
    fn range(&self, from: u64, to: u64) -> &[Write] {
        let lo = self.writes.partition_point(|w| w.offset < from);
        let hi = self.writes.partition_point(|w| w.offset < to);
        let straddles = lo > 0 && self.writes[lo - 1].offset + self.writes[lo - 1].width() > from;
        &self.writes[lo - usize::from(straddles)..hi]
    }

    /// Whether a pointer's bytes or uninitialized ones are in `[from, to)`.
    fn is_special(&self, from: u64, to: u64) -> bool {
        self.special && self.range(from, to).iter().any(special)
    }

    fn window(&self, at: u64, size: u64) -> Vec<Write> {
        super::image::window(&self.writes, true, at, size).unwrap_or_default()
    }
}

fn special(w: &Write) -> bool {
    w.is_uninit() || w.pointer_bytes().is_some()
}

impl Lower<'_> {
    /// Marks the running body's run as making a value of type `to` of other
    /// bytes, those of its padding too.
    pub(super) fn forge(&mut self, to: TyId) {
        let padding = self.has_padding(to);
        self.data.validity.run.add(Forged {
            values: true,
            padding,
        });
    }

    /// Marks the run as making a union, or a reference or pointer of
    /// another type than its storage's: what is read there may be invalid.
    pub(super) fn forge_view(&mut self) {
        self.data.validity.run.values = true;
    }

    /// Marks the run as selecting a field of type `field` of a place of type
    /// `base`, if that is a union.
    pub(super) fn forge_field(&mut self, base: TyId, field: TyId) {
        let adts = &self.typed.adts;
        if self.data.validity.run == Forged::VALUES
            && let Some(a) = adts.of_ty(&self.typed.types, base)
            && adts.adts[a as usize].is_union
        {
            self.forge(field);
        }
    }

    /// What a store of `stored`, of type `t` ([`ty::UNIT`]: of no one
    /// type), at `offset` of object `target` through a raw pointer writes:
    /// over storage of another type, the padding of `t` as uninitialized
    /// runs. Marks the run.
    pub(super) fn forge_store(
        &mut self,
        (target, offset): (u32, u64),
        t: TyId,
        stored: Value,
    ) -> EResult<Value> {
        self.data.validity.run.values = true;
        let Some(storage) = self.object_ty(target) else {
            return Ok(stored);
        };
        let (from, over) = (self.has_padding(t), self.has_padding(storage));
        if !(from || over) || self.typed_view(storage, offset, (t, NO_LEN)) {
            return Ok(stored);
        }
        let mut out = Rc::unwrap_or_clone(stored);
        self.push_padding(t, &mut out)?;
        self.data.validity.run.padding |= over;
        Ok(Rc::new(out))
    }

    /// Marks the run as making a mutable reference to raw place `p` as type
    /// `t`, whose stores may initialize the storage's padding.
    pub(super) fn forge_mutable(&mut self, p: CPlace, t: TyId) {
        self.forge_view();
        if let Base::Target(target) = p.base
            && let Some(storage) = self.object_ty(target)
            && self.has_padding(storage)
            && !self.typed_view(storage, p.offset, (t, p.len))
        {
            self.data.validity.run.padding = true;
        }
    }

    /// What the run of constant or static `def` forged, which a read of its
    /// value brings to the running one.
    pub(super) fn forged_by(&mut self, def: u32) {
        if !self.data.validity.defs.is_empty() || self.k.imported.contains(def) {
            let forged = self.forged_def(def);
            self.data.validity.run.add(forged);
        }
    }

    /// What the finished run of `def` forged: an imported value does not
    /// state it, and may be a union's.
    fn forged_def(&self, def: u32) -> Forged {
        let imported = self.k.imported.contains(def);
        let known = self.data.validity.defs.get(&def).copied();
        known.unwrap_or(Forged {
            values: imported,
            padding: imported,
        })
    }

    /// Records what the finished run of `def`, which made the targets from
    /// `first`, forged, and checks its value.
    pub(super) fn finish_run(&mut self, def: u32, first: u32, forged: Forged) -> Checked {
        if !forged.values {
            return Ok(());
        }
        let validity = &mut self.data.validity;
        validity.defs.insert(def, forged);
        let end = self.data.targets.len() as u32;
        // The runs that ended inside this one join it.
        let mut range = (first, end, forged);
        while let Some(&(lo, _, inner)) = validity.targets.last()
            && lo >= first
        {
            range.2.add(inner);
            validity.targets.pop();
        }
        if first < end {
            validity.targets.push(range);
        }
        let mut follow = true;
        if self.is_static(def) {
            follow = (self.data.values[&def].iter())
                .filter_map(Write::target)
                .any(
                    |(t, _)| matches!(self.data.targets[t as usize], Target::Static(d) if d == def),
                );
            if !follow {
                self.data.validity.statics.push(def);
            }
        }
        self.check_value(def, follow)
    }

    fn is_static(&self, def: u32) -> bool {
        (self.k.defs.get(def as usize)).is_some_and(|d| d.kind == crate::names::DefKind::Static)
    }

    /// Checks finished value `def` of a forged run and what its references
    /// lead to, those into statics if `follow`.
    fn check_value(&mut self, def: u32, follow: bool) -> Checked {
        let ty = self.b.bodies[self.init_of[def as usize] as usize].result;
        let mut writes = Vec::clone(&self.data.values[&def]);
        writes.sort_unstable_by_key(|w| w.offset);
        let forged = self.data.validity.defs.get(&def).copied();
        let forged = forged.unwrap_or_default();
        let image = Image {
            special: writes.iter().any(special),
            writes: Rc::new(writes),
            padded: None,
            full: forged.values,
            cyclic: false,
        };
        let mut found = Vec::new();
        self.check(&image, ty, (0, NO_LEN), &mut found)?;
        self.check_referents(def, follow, found)
    }

    /// Checks referents `work` of `def`'s value, and those they lead to.
    fn check_referents(&mut self, def: u32, follow: bool, mut work: Vec<Referent>) -> Checked {
        let cyclic = follow && self.is_static(def);
        while let Some(referent) = work.pop() {
            let Referent {
                target,
                at,
                ty,
                meta,
            } = referent;
            if let Target::Static(d) = self.data.targets[target as usize] {
                // A mutable static's content is the program's.
                if !follow || self.static_mutable(d) || self.static_interior(d) {
                    continue;
                }
                if !self.data.values.contains_key(&d) {
                    self.data.validity.deferred.push((def, referent));
                    continue;
                }
            }
            if !self.data.validity.seen.insert((referent, follow)) {
                continue;
            }
            if let Some(image) = self.image(referent, cyclic) {
                self.check(&image, ty, (at, meta), &mut work)?;
            }
        }
        Ok(())
    }

    /// The bytes of a referent's target, as a check of the referent reads
    /// them; `None` for a target without any.
    fn image(&mut self, referent: Referent, cyclic: bool) -> Option<Image> {
        let Referent { target, at, .. } = referent;
        let (storage, forged) = match &self.data.targets[target as usize] {
            Target::Object(_, ty) => (*ty, self.forged_target(target)),
            &Target::Static(def) => (self.static_ty(def), self.forged_target(target)),
            Target::Text(bytes) => {
                return Some(Image {
                    writes: Rc::new(super::consteval::byte_writes(bytes)),
                    special: false,
                    padded: None,
                    full: true,
                    cyclic,
                });
            }
            Target::Function(_) | Target::Table(..) => return None,
        };
        let writes = self.sorted_value(target)?;
        let special = match self.data.validity.images.get(&target) {
            Some(&known) => known,
            None => {
                let known = writes.iter().any(special);
                self.data.validity.images.insert(target, known);
                known
            }
        };
        let full = forged.values || !self.typed_view(storage, at, (referent.ty, referent.meta));
        Some(Image {
            writes,
            special,
            padded: (full && !forged.padding && self.has_padding(storage)).then_some(storage),
            full,
            cyclic,
        })
    }

    /// What the finished run that made target `t`, an object or a static,
    /// forged.
    fn forged_target(&self, t: u32) -> Forged {
        let validity = &self.data.validity;
        match self.data.targets[t as usize] {
            // (An imported one's provider checked its value.)
            Target::Static(def) => Forged {
                values: validity.defs.contains_key(&def),
                ..self.forged_def(def)
            },
            _ => {
                let range = validity.targets.partition_point(|r| r.1 <= t);
                let range = validity.targets.get(range).filter(|r| r.0 <= t);
                range.map_or(Forged::default(), |r| r.2)
            }
        }
    }

    /// The writes of target `t`, an object or a static with a value, by
    /// offset: sorted once.
    fn sorted_value(&mut self, t: u32) -> Option<Value> {
        let value = match &self.data.targets[t as usize] {
            Target::Object(value, _) => value,
            Target::Static(def) => self.data.values.get(def)?,
            _ => return None,
        };
        let mut value = Rc::clone(value);
        if !self.is_sorted(t, &value) {
            Rc::make_mut(&mut value).sort_unstable_by_key(|w| w.offset);
            match &mut self.data.targets[t as usize] {
                Target::Object(held, _) => *held = Rc::clone(&value),
                &mut Target::Static(def) => {
                    self.data.values.insert(def, Rc::clone(&value));
                }
                _ => {}
            }
            self.data.sorted.insert(t, true);
        }
        Some(value)
    }

    /// Checks the references into statics that had no value when a value
    /// holding them was finished, and the forged statics on cycles of
    /// several: the definition of the first invalid value, and why.
    pub(super) fn check_deferred(&mut self) -> Result<(), (u32, &'static str)> {
        for (def, referent) in std::mem::take(&mut self.data.validity.deferred) {
            let checked = self.check_referents(def, true, vec![referent]);
            checked.map_err(|message| (def, message))?;
        }
        let statics = std::mem::take(&mut self.data.validity.statics);
        for def in self.on_cycles(statics) {
            let checked = self.check_value(def, true);
            checked.map_err(|message| (def, message))?;
        }
        Ok(())
    }

    /// Those of `statics` whose values' pointers lead back to them, in
    /// order: Tarjan's strongly connected components over the targets,
    /// linear in the writes reached.
    fn on_cycles(&mut self, statics: Vec<u32>) -> Vec<u32> {
        let mut order: FxMap<u32, u32> = FxMap::default();
        let mut open: Vec<u32> = Vec::new();
        let mut cyclic: FxSet<u32> = FxSet::default();
        let mut wanted = Vec::with_capacity(statics.len());
        for def in statics {
            let target = self.target(Target::Static(def));
            wanted.push((def, target));
        }
        for &(_, root) in &wanted {
            if order.contains_key(&root) {
                continue;
            }
            // A target, its next target to visit, and the lowest open one
            // it reaches (a finished component's are `NONE`).
            let mut path = vec![(root, self.led_to(root), order.len() as u32)];
            order.insert(root, order.len() as u32);
            open.push(root);
            while let Some((at, next, low)) = path.last_mut() {
                if let Some(to) = next.pop() {
                    match order.get(&to) {
                        Some(&seen) if seen != NONE => *low = seen.min(*low),
                        Some(_) => {}
                        None => {
                            let index = order.len() as u32;
                            order.insert(to, index);
                            open.push(to);
                            path.push((to, self.led_to(to), index));
                        }
                    }
                    continue;
                }
                let (at, low) = (*at, *low);
                path.pop();
                if let Some((_, _, outer)) = path.last_mut() {
                    *outer = low.min(*outer);
                }
                if order[&at] == low {
                    let first = open.iter().rposition(|&t| t == at).unwrap_or(0);
                    let several = open.len() - first > 1;
                    for t in open.drain(first..) {
                        order.insert(t, NONE);
                        if several {
                            cyclic.insert(t);
                        }
                    }
                }
            }
        }
        wanted.retain(|(_, target)| cyclic.contains(target));
        wanted.into_iter().map(|(def, _)| def).collect()
    }

    /// The targets with values that target `t`'s value points to.
    fn led_to(&self, t: u32) -> Vec<u32> {
        let value = match &self.data.targets[t as usize] {
            Target::Object(value, _) => Some(value),
            Target::Static(def) => self.data.values.get(def),
            _ => None,
        };
        let targets = value.into_iter().flat_map(|v| v.iter());
        let mut out: Vec<u32> = targets
            .filter_map(|w| Some(w.target()?.0))
            .filter(|&t| {
                matches!(
                    self.data.targets[t as usize],
                    Target::Object(..) | Target::Static(_)
                )
            })
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// One value's bytes.
impl Lower<'_> {
    /// Checks the value of type `t` at `at` of `image`, of length or vtable
    /// `meta` when unsized, adding the referents it holds to `found`.
    fn check(
        &self,
        image: &Image,
        t: TyId,
        (at, meta): (u64, u64),
        found: &mut Vec<Referent>,
    ) -> Checked {
        let (types, layouts) = (&self.typed.types, &self.typed.layouts);
        let layout = layouts.get(t);
        if layout.is_sized() {
            if !image.full && !image.is_special(at, at + layout.size) {
                return Ok(());
            }
            if image.full && !layout.is_inhabited() {
                return Err(super::constplace::UNINHABITED);
            }
        }
        match types.kind(t) {
            TyKind::Prim(_) if t == ty::STR => self.check_text(image, at, meta),
            TyKind::Prim(_) => self.check_scalar_value(image, t, at),
            TyKind::Pattern { base, pat } => {
                if pat == ty::NOT_NULL {
                    if image.full && image.range(at, at + 8).is_empty() {
                        return Err(INVALID_RANGE);
                    }
                    return self.check(image, base, (at, meta), found);
                }
                if image.full {
                    let bits = self.number(image, at, layout.size)?;
                    if !types.pattern_has(pat, bits) {
                        return Err(INVALID_RANGE);
                    }
                }
                Ok(())
            }
            TyKind::Pointer { pointee, .. } => self.check_pointer(image, pointee, at).map(|_| ()),
            TyKind::Reference { referent, .. } => {
                let meta = self.check_pointer(image, referent, at)?;
                let size = layout.size;
                let value = image.window(at, size);
                let valid = self.check_reference_value(t, &value);
                let valid = valid.and_then(|()| self.check_inhabited(referent, meta));
                if let Err(Stop::Fault(message)) = valid {
                    return Err(message);
                }
                let word = value.iter().find(|w| w.offset == 0);
                if let Some((target, at)) = word.and_then(Write::target) {
                    found.push(Referent {
                        target,
                        at,
                        ty: types.find_erased(referent).unwrap_or(referent),
                        meta,
                    });
                }
                Ok(())
            }
            TyKind::Function { .. } => {
                let word = image.range(at, at + 8);
                let target = word
                    .first()
                    .filter(|w| w.offset == at)
                    .and_then(Write::target);
                match target.map(|(t, _)| &self.data.targets[t as usize]) {
                    Some(Target::Function(_)) => Ok(()),
                    _ if !image.full => Ok(()),
                    _ => Err(INVALID_FUNCTION),
                }
            }
            TyKind::Array { elem, .. } => {
                let stride = layouts.get(elem).size;
                let count = layout.size.checked_div(stride).unwrap_or(0);
                self.check_elements(image, elem, (at, count), found)
            }
            TyKind::Slice(elem) => self.check_elements(image, elem, (at, meta), found),
            TyKind::Dynamic { .. } => match self.table_type(meta) {
                Some(concrete) => self.check(image, concrete, (at, NO_LEN), found),
                None => Ok(()),
            },
            _ if let Some(fields) = self.product_fields(t) => {
                for (i, field) in (0..).zip(fields) {
                    let Some(offset) = self.field_place(t, i, field, meta) else {
                        continue;
                    };
                    self.check(image, field, (at + offset, meta), found)?;
                }
                Ok(())
            }
            _ => self.check_enum(image, t, at, found),
        }
    }

    /// Checks `count` elements of type `elem` from `at`.
    fn check_elements(
        &self,
        image: &Image,
        elem: TyId,
        (at, count): (u64, u64),
        found: &mut Vec<Referent>,
    ) -> Checked {
        let stride = self.typed.layouts.get(elem).size;
        if stride == 0 || count == 0 {
            return Ok(());
        }
        let end = at.saturating_add(stride.saturating_mul(count));
        if image.full {
            // Numbers are valid whatever their bits.
            if self.is_number(elem) {
                return self.check_numbers(image, at, end);
            }
            if elem == ty::BOOL {
                self.check_numbers(image, at, end)?;
                return match image.range(at, end).iter().all(|w| {
                    let bytes = (0..w.width()).filter(|i| (at..end).contains(&(w.offset + i)));
                    { bytes }.all(|i| w.bits >> (8 * i) & 0xff <= 1)
                }) {
                    true => Ok(()),
                    false => Err(INVALID_BOOL),
                };
            }
            return (0..count)
                .try_for_each(|i| self.check(image, elem, (at + i * stride, NO_LEN), found));
        }
        if !image.special {
            return Ok(());
        }
        // The elements that hold pointers.
        let mut last = u64::MAX;
        for w in image.range(at, end).iter().filter(|w| special(w)) {
            let i = w.offset.saturating_sub(at) / stride;
            if i != last {
                self.check(image, elem, (at + i * stride, NO_LEN), found)?;
            }
            last = i;
        }
        Ok(())
    }

    /// Whether `t` is an integer or float, or an array of them.
    fn is_number(&self, mut t: TyId) -> bool {
        while let TyKind::Array { elem, .. } = self.typed.types.kind(t) {
            t = elem;
        }
        ty::as_int(t).is_some() || ty::as_float(t).is_some()
    }

    /// Faults if a byte in `[from, to)` is uninitialized or a pointer's.
    fn check_numbers(&self, image: &Image, from: u64, to: u64) -> Checked {
        self.check_initialized(image, from, to)?;
        if image.special
            && image
                .range(from, to)
                .iter()
                .any(|w| w.pointer_bytes().is_some())
        {
            return Err(match image.cyclic {
                true => CYCLIC_POINTER,
                false => POINTER_BYTES,
            });
        }
        Ok(())
    }

    /// Faults if a byte in `[from, to)` is uninitialized.
    fn check_initialized(&self, image: &Image, from: u64, to: u64) -> Checked {
        let explicit = image.special && image.range(from, to).iter().any(Write::is_uninit);
        let padding = |storage| {
            let runs = self.uninit_runs((storage, &image.writes, 0), (from, to), 1);
            !runs.is_empty()
        };
        match explicit || image.padded.is_some_and(padding) {
            true if image.cyclic => Err(CYCLIC_UNINIT),
            true => Err(UNINIT),
            false => Ok(()),
        }
    }

    /// The bits of the scalar of `size` bytes at `at`.
    fn number(&self, image: &Image, at: u64, size: u64) -> Checked<u128> {
        if let [w] = image.range(at, at + size)
            && w.offset == at
            && u64::from(w.bytes) == size
        {
            return Ok(w.bits);
        }
        self.check_numbers(image, at, at + size)?;
        Ok(bits_of(&image.window(at, size)))
    }

    fn check_scalar_value(&self, image: &Image, t: TyId, at: u64) -> Checked {
        let size = self.typed.layouts.get(t).size;
        if !image.full || size == 0 {
            return Ok(());
        }
        let bits = self.number(image, at, size)?;
        if t == ty::BOOL && bits > 1 {
            return Err(INVALID_BOOL);
        }
        if t == ty::CHAR && u32::try_from(bits).ok().and_then(char::from_u32).is_none() {
            return Err(INVALID_CHAR);
        }
        Ok(())
    }

    /// Checks a string's bytes.
    fn check_text(&self, image: &Image, at: u64, len: u64) -> Checked {
        if !image.full {
            return Ok(());
        }
        let end = at.saturating_add(len);
        self.check_numbers(image, at, end)?;
        let writes = image.range(at, end);
        // (Zeros are absent, and ASCII.)
        if writes.iter().all(|w| w.bytes == 1 && w.bits < 0x80) {
            return Ok(());
        }
        let mut bytes = vec![0u8; len as usize];
        for w in writes {
            for i in 0..w.width() {
                if let Some(byte) = (w.offset + i)
                    .checked_sub(at)
                    .and_then(|i| bytes.get_mut(i as usize))
                {
                    *byte = (w.bits >> (8 * i)) as u8;
                }
            }
        }
        match std::str::from_utf8(&bytes) {
            Ok(_) => Ok(()),
            Err(_) => Err(INVALID_TEXT),
        }
    }

    /// Checks the words of a pointer to `pointee` at `at`: its metadata.
    fn check_pointer(&self, image: &Image, pointee: TyId, at: u64) -> Checked<u64> {
        let wide = !self.typed.types.is_thin(pointee);
        let size = if wide { 16 } else { 8 };
        if image.full {
            self.check_initialized(image, at, at + size)?;
        }
        if !wide {
            return Ok(NO_LEN);
        }
        let word = image.range(at + 8, at + 16);
        let meta = match word.first() {
            Some(w) if word.len() == 1 && w.offset == at + 8 && w.width() == 8 => w.meta(),
            _ => bits_of(&image.window(at + 8, 8)) as u64,
        };
        let object = self.meta_ty(pointee) == crate::lowered::Ty::Ptr;
        match object == self.table_type(meta).is_some() {
            true => Ok(meta),
            false if object => Err(INVALID_TABLE),
            false => Err(POINTER_BYTES),
        }
    }

    /// Checks an enum's tag and its variant's fields (a union may hold
    /// anything).
    fn check_enum(&self, image: &Image, t: TyId, at: u64, found: &mut Vec<Referent>) -> Checked {
        let adts = &self.typed.adts;
        let Some(a) = adts.of_ty(&self.typed.types, t) else {
            return Ok(());
        };
        let a = &adts.adts[a as usize];
        if !a.is_enum || a.count == 0 {
            return Ok(());
        }
        let layout = self.typed.layouts.get(t);
        if image.full && layout.tag != NONE {
            let (at, size) = (
                at + u64::from(layout.tag_offset),
                self.typed.layouts.get(layout.tag).size,
            );
            // (A niche may be a pointer's word.)
            if layout.flags & NULL_CARRIER == 0 {
                self.number(image, at, size)?;
            } else {
                self.check_initialized(image, at, at + size)?;
            }
        }
        let Some(variant) = self.active_variant(t, &image.writes, at) else {
            return Err(INVALID_TAG);
        };
        let first = adts.variants[a.first as usize].first;
        let v = adts.variants[(a.first + variant) as usize];
        let types = &self.typed.types;
        for (i, field) in (v.first - first..).zip(adts.variant_fields(a.first + variant)) {
            let field = types.find_erased(field.ty).unwrap_or(field.ty);
            let offset = self.typed.layouts.offset(t, i);
            self.check(image, field, (at + offset, NO_LEN), found)?;
        }
        Ok(())
    }

    /// The index of the variant that the enum of type `t` at `at` of sorted
    /// `writes` holds, unless its tag is no variant's.
    fn active_variant(&self, t: TyId, writes: &[Write], at: u64) -> Option<u32> {
        let (adts, layouts) = (&self.typed.adts, &self.typed.layouts);
        let layout = layouts.get(t);
        if layout.tag == NONE {
            return Some(layouts.carrier(t).map_or(0, |c| c.payload));
        }
        let size = layouts.get(layout.tag).size;
        let tag = at + u64::from(layout.tag_offset);
        let tag = super::image::window(writes, true, tag, size)?;
        if layout.flags & NULL_CARRIER != 0 {
            return Some(self.carried_variant(layout.tag, &tag, layouts.carrier(t)?));
        }
        let bits = bits_of(&tag);
        let mask = super::consteval::mask(size as u32);
        let a = &adts.adts[adts.of_ty(&self.typed.types, t)? as usize];
        (0..a.count).find(|&v| adts.discrs[(a.first + v) as usize] & mask == bits)
    }
}

/// Padding.
impl Lower<'_> {
    /// Whether some value of type `t` has uninitialized bytes: between a
    /// struct's or tuple's fields, or beside an enum's active variant.
    pub(super) fn has_padding(&mut self, t: TyId) -> bool {
        if let Some(&known) = self.data.validity.padded.get(&t) {
            return known;
        }
        let layouts = &self.typed.layouts;
        let size = layouts.get(t).size;
        let padded =
            if let TyKind::Array { elem, .. } | TyKind::Slice(elem) = self.typed.types.kind(t) {
                self.has_padding(elem)
            } else if size == 0 {
                false
            } else if let Some(fields) = self.product_fields(t) {
                let used: u64 = fields.iter().map(|&f| layouts.get(f).size).sum();
                // (Each field is looked at, so that all are known.)
                (fields.into_iter()).fold(used < size, |padded, f| self.has_padding(f) | padded)
            } else {
                let adts = &self.typed.adts;
                let tag = layouts.get(t).tag;
                match adts.of_ty(&self.typed.types, t) {
                    Some(a) if adts.adts[a as usize].is_enum => {
                        tag == NONE || layouts.get(tag).size < size
                    }
                    _ => false,
                }
            };
        self.data.validity.padded.insert(t, padded);
        padded
    }

    /// Pushes to `out`, the writes of a value of type `t`, its padding as
    /// uninitialized runs.
    pub(super) fn push_padding(&mut self, t: TyId, out: &mut Vec<Write>) -> EResult<()> {
        if self.data.validity.run.padding || !self.has_padding(t) {
            return Ok(());
        }
        out.sort_unstable_by_key(|w| w.offset);
        let size = self.typed.layouts.get(t).size;
        let runs = self.uninit_runs((t, out, 0), (0, size), MAX_WRITES as usize);
        if runs.len() as u64 >= MAX_WRITES {
            return Err(Stop::Unsupported);
        }
        out.extend(runs.iter().map(|&(lo, hi)| Write::uninit(lo, hi - lo)));
        Ok(())
    }

    /// The uninitialized runs in bytes `[from, to)` of a value of type `t`
    /// at `at`, whose storage's sorted writes are `writes`: the first
    /// `most` or a few more.
    fn uninit_runs(
        &self,
        value: (TyId, &[Write], u64),
        range: (u64, u64),
        most: usize,
    ) -> Vec<(u64, u64)> {
        let mut out = Vec::new();
        self.push_uninit(value, range, most, &mut out);
        out
    }

    /// Pushes [`Self::uninit_runs`] to `out`, until it holds `most`.
    fn push_uninit(
        &self,
        (t, writes, at): (TyId, &[Write], u64),
        (from, to): (u64, u64),
        most: usize,
        out: &mut Vec<(u64, u64)>,
    ) {
        let layouts = &self.typed.layouts;
        let size = layouts.get(t).size;
        let (from, to) = (from.max(at), to.min(at + size));
        if from >= to || out.len() >= most || self.data.validity.padded.get(&t) == Some(&false) {
            return;
        }
        if let TyKind::Array { elem, .. } = self.typed.types.kind(t) {
            let stride = layouts.get(elem).size;
            for i in (from - at) / stride..=(to - 1 - at) / stride {
                self.push_uninit((elem, writes, at + i * stride), (from, to), most, out);
                if out.len() >= most {
                    return;
                }
            }
            return;
        }
        // The parts that hold a value: a type's, or a tag.
        let mut parts: Vec<(u64, u64, TyId)> = Vec::new();
        if let Some(fields) = self.product_fields(t) {
            parts.extend(
                (0..)
                    .zip(fields)
                    .map(|(i, field)| (at + layouts.offset(t, i), layouts.get(field).size, field)),
            );
        } else {
            let adts = &self.typed.adts;
            let a = adts.of_ty(&self.typed.types, t);
            let Some(a) = a.map(|a| &adts.adts[a as usize]).filter(|a| a.is_enum) else {
                return;
            };
            let layout = layouts.get(t);
            if layout.tag != NONE {
                let tag = at + u64::from(layout.tag_offset);
                parts.push((tag, layouts.get(layout.tag).size, NONE));
            }
            let Some(variant) = self.active_variant(t, writes, at) else {
                return;
            };
            let first = adts.variants[a.first as usize].first;
            let v = adts.variants[(a.first + variant) as usize];
            let fields = adts.variant_fields(a.first + variant);
            parts.extend(
                (v.first - first..)
                    .zip(fields)
                    .map(|(i, f)| (at + layouts.offset(t, i), layouts.get(f.ty).size, f.ty)),
            );
        }
        parts.retain(|p| p.1 > 0);
        parts.sort_unstable_by_key(|p| p.0);
        let mut end = at;
        for &(offset, size, field) in &parts {
            if end.max(from) < offset.min(to) {
                out.push((end.max(from), offset.min(to)));
            }
            if field != NONE {
                self.push_uninit((field, writes, offset), (from, to), most, out);
            }
            end = end.max(offset + size);
        }
        if end.max(from) < to {
            out.push((end.max(from), to));
        }
    }

    /// The `size` bytes `read` at place `p` as type `t`: where its storage
    /// was made with another type, with that one's padding as uninitialized
    /// runs. Storage is viewed at another type only in a run that forged.
    #[inline]
    pub(super) fn view_read(&mut self, p: CPlace, t: TyId, size: u64, read: Value) -> Value {
        match p.base {
            Base::Target(target) if self.data.validity.run == Forged::VALUES => {
                self.view_other(target, p, (t, size), read)
            }
            _ => read,
        }
    }

    /// [`Self::view_read`] of object `target` in a run that forged.
    #[inline(never)]
    fn view_other(&mut self, target: u32, p: CPlace, (t, size): (TyId, u64), read: Value) -> Value {
        let Some(storage) = self.object_ty(target) else {
            return read;
        };
        let (from, to) = (self.has_padding(storage), self.has_padding(t));
        if !(from || to) || self.typed_view(storage, p.offset, (t, p.len)) {
            return read;
        }
        self.data.validity.run.padding = to;
        let whole = read.iter().map(Write::width).sum::<u64>() >= size;
        if whole || !from || self.forged_target(target).padding {
            return read;
        }
        let Some(writes) = self.sorted_value(target) else {
            return read;
        };
        let range = (p.offset, p.offset + size);
        let runs = self.uninit_runs((storage, &writes, 0), range, MAX_WRITES as usize);
        if runs.is_empty() {
            return read;
        }
        let mut read = Rc::unwrap_or_clone(read);
        read.sort_unstable_by_key(|w| w.offset);
        let held = read.len();
        for (from, to) in runs {
            let (at, bytes) = (from - p.offset, to - from);
            // (Moving a value keeps its padding's own uninitialized runs.)
            let next = read[..held].partition_point(|w| w.offset <= at);
            if next == 0 || read[next - 1].offset + read[next - 1].width() <= at {
                read.push(Write::uninit(at, bytes));
            }
        }
        Rc::new(read)
    }
}
