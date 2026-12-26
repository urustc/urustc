//! The compact layout of default-representation types in a whole graph.
//!
//! A build of a source core and its guests as one unit lays out its own
//! types, so it may place fields and variants as it likes; this model
//! places them as rustc's does, to its sizes. The runtime layouts
//! ([`super::layout`]) and the typer's constant layouts
//! ([`super::constlayout`]) both ask it, so that `size_of` in a constant
//! is the size a value has.
//!
//! - A struct's or tuple's fields are placed by descending alignment,
//!   among equals the one with the most niche values first; one whose
//!   last field may be unsized keeps that field last, after the others in
//!   an order that does not depend on it, so that the struct unsizes in
//!   place.
//! - An enum of several variants has either a tag, the smallest integer
//!   that holds its discriminants, before the fields of each variant by
//!   ascending alignment (widened to the bytes before the first field: a
//!   whole word is written and read); or no tag of its own, when the
//!   largest variant has a field with enough invalid values and every
//!   other variant fits before or after that field: each other variant is
//!   then one of those values. The smaller is chosen, on a tie the one
//!   that leaves more invalid values, then the tag.
//! - A variant that no value has and whose fields have no size takes no
//!   part: `Result<Infallible, E>`, which `?` passes an error in, is
//!   placed as `E`. When it leaves one variant, that one is laid out as
//!   a struct and nothing tells it apart.
//! - A type's niche is its fields' (or its tag's) with the most invalid
//!   values left: a `bool`'s, a `char`'s, a reference's or function
//!   pointer's null, a range pattern's, a tag's. An `UnsafeCell` hides
//!   its contents' (a shared reference may write there), a union, an
//!   array and a packed struct have none.
//!
//! An explicit representation (`C`, an integer, `transparent`, `simd`,
//! `packed`) keeps the layout it states, and any other unit the course's.

use super::adt::Adts;
use super::layout::Niche;
use super::niche::{NicheKind, width_mask};
use super::ty::{self, TyId, TyKind, Types};
use crate::configuration::Platform;
use crate::literal::IntTy;
use crate::names::Crate;

/// The invalid values of a `char`'s four bytes.
pub const CHAR: NicheKind = NicheKind::Below(char::MAX as u128);

/// The deepest path of last fields walked.
const TAIL_DEPTH: u32 = 64;

/// Whether crate `k` is compiled for the hosted toolchain
/// ([`Crate::hosted`]).
pub fn applies(k: &Crate) -> bool {
    k.source_layout && k.hosted
}

/// The bytes kept for a value of `size` bytes outside an aggregate: a
/// whole scalar's when it crosses calls as one ([`crate::lower`]'s
/// `compact`), so that it is read and written at once.
pub fn held_size(size: u64) -> u64 {
    match size {
        3..=15 => size.next_power_of_two(),
        _ => size,
    }
}

/// A field's storage.
#[derive(Clone, Copy, Debug, Default)]
pub struct Part {
    pub size: u64,
    pub align: u64,
    pub niche: Option<Niche>,
    /// Whether it is of a type without size that has no value.
    pub never: bool,
}

impl Part {
    /// How many values the field's niche has left.
    fn free(&self) -> u128 {
        self.niche.map_or(0, |n| n.kind.available(n.used))
    }
}

/// The one of two niches with more values left, `a` on a tie.
pub fn larger(a: Option<Niche>, b: Option<Niche>) -> Option<Niche> {
    let left = |n: &Option<Niche>| n.map_or(0, |n| n.kind.available(n.used));
    if left(&b) > left(&a) { b } else { a }
}

/// Discriminant bits `bits` of type `int` as a value.
pub fn discriminant(bits: u128, int: IntTy, on: Platform) -> Option<i128> {
    let width = int.bits(on);
    if width >= 128 {
        let value = bits as i128;
        return (int.is_signed() || value >= 0).then_some(value);
    }
    let shift = 128 - width;
    Some(match int.is_signed() {
        true => ((bits << shift) as i128) >> shift,
        false => ((bits << shift) >> shift) as i128,
    })
}

/// How the end of a type's storage may lack a size.
enum End {
    Sized,
    Unsized,
    /// As the type argument at this position does.
    Argument(u32),
}

/// Whether some instance of struct definition `def` has an unsized last
/// field: every one keeps that field last. `index` gives a definition's
/// record; `None` when one is not known yet.
pub fn may_be_unsized(
    types: &Types,
    adts: &Adts,
    index: &dyn Fn(u32) -> Option<u32>,
    def: u32,
) -> Option<bool> {
    Some(!matches!(end_of(types, adts, index, def, 0)?, End::Sized))
}

/// How definition `def`'s last field may lack a size.
fn end_of(
    types: &Types,
    adts: &Adts,
    index: &dyn Fn(u32) -> Option<u32>,
    def: u32,
    depth: u32,
) -> Option<End> {
    let a = &adts.adts[index(def)? as usize];
    if a.is_enum || a.is_union {
        return Some(End::Sized);
    }
    let Some(last) = adts.variant_fields(a.first).last() else {
        return Some(End::Sized);
    };
    end_of_type(types, adts, index, last.ty, depth + 1)
}

fn end_of_type(
    types: &Types,
    adts: &Adts,
    index: &dyn Fn(u32) -> Option<u32>,
    ty: TyId,
    depth: u32,
) -> Option<End> {
    if depth > TAIL_DEPTH {
        return Some(End::Unsized);
    }
    Some(match types.kind(ty) {
        TyKind::Param { def, index } if types.is_unsized_param(def) => End::Argument(index),
        TyKind::Prim(_) if ty == ty::STR => End::Unsized,
        TyKind::Slice(_)
        | TyKind::Dynamic { .. }
        | TyKind::Foreign { .. }
        | TyKind::Projection { .. }
        | TyKind::Opaque { .. } => End::Unsized,
        TyKind::Tuple(items) => match types.list(items).last() {
            Some(&last) => end_of_type(types, adts, index, last, depth + 1)?,
            None => End::Sized,
        },
        TyKind::Adt { def, targs, .. } => match end_of(types, adts, index, def, depth + 1)? {
            End::Argument(at) => match types.list(targs).get(at as usize) {
                Some(&arg) => end_of_type(types, adts, index, arg, depth + 1)?,
                None => End::Unsized,
            },
            end => end,
        },
        _ => End::Sized,
    })
}

/// What a run of placed fields comes to.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub end: u64,
    pub align: u64,
    pub niche: Option<Niche>,
}

/// The order a run's fields are placed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// By descending alignment: a struct's.
    Struct,
    /// By descending alignment, the last field last: a struct's whose
    /// last field may be unsized.
    Tailed,
    /// By ascending alignment: a variant's after its tag.
    Tagged,
}

pub fn round_up(value: u64, align: u64) -> u64 {
    let align = align.max(1);
    value.saturating_add(align - 1) / align * align
}

/// Places `parts` from `start`, pushing their offsets in declaration
/// order.
pub fn place(parts: &[Part], start: u64, order: Order, offsets: &mut Vec<u64>) -> Run {
    let first = offsets.len();
    offsets.resize(first + parts.len(), 0);
    let mut by: Vec<u32> = (0..parts.len() as u32).collect();
    let sorted = match order {
        Order::Tailed => parts.len().saturating_sub(1),
        _ => parts.len(),
    };
    let free = |i: u32| std::cmp::Reverse(parts[i as usize].free());
    let align = |i: u32| parts[i as usize].align.max(1);
    match order {
        Order::Tagged => by.sort_by_key(|&i| (align(i), free(i))),
        _ => by[..sorted].sort_by_key(|&i| (std::cmp::Reverse(align(i)), free(i))),
    }
    let mut run = Run {
        end: start,
        align: 1,
        niche: None,
    };
    let mut most = 0;
    for i in by {
        let part = &parts[i as usize];
        let offset = round_up(run.end, part.align);
        offsets[first + i as usize] = offset;
        run.end = offset.saturating_add(part.size);
        run.align = run.align.max(part.align);
        if part.free() > most
            && let Some(niche) = part.niche.and_then(|n| n.at(offset))
        {
            most = part.free();
            run.niche = Some(niche);
        }
    }
    run
}

/// How an enum's variants are told apart.
#[derive(Clone, Copy, Debug)]
pub enum Tag {
    /// They are not: a value is always the one at this index.
    Sole(u32),
    /// Its discriminant, at offset zero.
    Discriminant(IntTy),
    /// A niche of its `carrier`'s payload.
    Niche(Niche, Carrier),
}

/// An enum whose variants but `payload` (by index) are consecutive
/// values, from `start`, of a niche of that variant's payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Carrier {
    pub payload: u32,
    pub start: u128,
    /// How many the others are.
    pub others: u32,
}

impl Carrier {
    /// The variant at index `payload` as an enum's only one with a value.
    pub fn sole(payload: u32) -> Carrier {
        Carrier {
            payload,
            start: 0,
            others: 0,
        }
    }

    /// Whether the payload's variant is the only one with a value.
    pub fn is_sole(&self) -> bool {
        self.others == 0
    }

    /// The value of the variant at index `v`; `None` for the payload's,
    /// and for every one beside a sole one.
    pub fn value(&self, v: u32) -> Option<u128> {
        (v != self.payload && !self.is_sole())
            .then(|| self.start + u128::from(v - u32::from(v > self.payload)))
    }

    /// The index of the variant whose value `bits` are, the payload's
    /// when they are none's.
    pub fn variant(&self, bits: u128) -> u32 {
        match bits.checked_sub(self.start) {
            Some(at) if at < u128::from(self.others) => {
                at as u32 + u32::from(at as u32 >= self.payload)
            }
            _ => self.payload,
        }
    }
}

/// An enum's layout; its fields' offsets are in declaration order over
/// all variants.
#[derive(Clone, Debug)]
pub struct Enum {
    pub size: u64,
    pub align: u64,
    pub offsets: Vec<u64>,
    pub tag: Tag,
    pub niche: Option<Niche>,
}

/// The layout of a default-representation enum of at least two variants,
/// each its fields, whose discriminants lie in `lo..=hi`.
pub fn enumerate(
    variants: &[Vec<Part>],
    (lo, hi): (i128, i128),
    min_align: u64,
    on: Platform,
) -> Enum {
    let mut present = (0..variants.len()).filter(|&v| !absent(&variants[v]));
    match (present.next(), present.next()) {
        (Some(v), None) => return sole(variants, v, min_align),
        (None, _) => return sole(variants, 0, min_align),
        _ => {}
    }
    let tagged = tagged(variants, (lo, hi), min_align, on);
    match carried(variants, min_align) {
        Some(carried) => {
            let left = |e: &Enum| e.niche.map_or(0, |n| n.kind.available(n.used));
            let key = |e: &Enum| (e.size, std::cmp::Reverse(left(e)));
            match key(&carried) < key(&tagged) {
                true => carried,
                false => tagged,
            }
        }
        None => tagged,
    }
}

/// Whether a variant of these fields takes no part in its enum's layout.
fn absent(parts: &[Part]) -> bool {
    parts.iter().any(|p| p.never) && parts.iter().all(|p| p.size == 0 && p.align <= 1)
}

/// The layout of the variant at index `v`, the others being absent.
fn sole(variants: &[Vec<Part>], v: usize, min_align: u64) -> Enum {
    let before = variants[..v].iter().map(Vec::len).sum();
    let after = variants[v + 1..].iter().map(Vec::len).sum::<usize>();
    let mut offsets = vec![0; before];
    let run = place(&variants[v], 0, Order::Struct, &mut offsets);
    offsets.resize(offsets.len() + after, 0);
    let align = run.align.max(min_align);
    Enum {
        size: round_up(run.end, align),
        align,
        offsets,
        tag: Tag::Sole(v as u32),
        niche: run.niche,
    }
}

/// The smallest integer of at least `bytes` bytes that holds `lo..=hi`.
fn tag_of((lo, hi): (i128, i128), bytes: u64, on: Platform) -> IntTy {
    let unsigned = [IntTy::U8, IntTy::U16, IntTy::U32, IntTy::U64];
    let signed = [IntTy::I8, IntTy::I16, IntTy::I32, IntTy::I64];
    let holds = |int: &&IntTy| {
        let bits = int.bits(on);
        u64::from(bits / 8) >= bytes
            && match lo < 0 {
                true => lo >= -(1i128 << (bits - 1)) && hi < 1i128 << (bits - 1),
                false => hi < 1i128 << bits,
            }
    };
    let among = if lo < 0 { &signed } else { &unsigned };
    let widest = among[3];
    among.iter().find(holds).copied().unwrap_or(widest)
}

/// The invalid values of tag `int`, whose valid ones lie in `lo..=hi`.
pub fn tag_niche(int: IntTy, (lo, hi): (i128, i128), on: Platform) -> Option<Niche> {
    let width = (int.bits(on) / 8) as u8;
    let start = (hi + 1) as u128 & width_mask(width);
    // Up to the first negative one's bits, or the last value.
    let end = match lo < 0 {
        true => lo as u128 & width_mask(width),
        false => width_mask(width).wrapping_add(1),
    };
    let count = match (lo < 0, width) {
        (false, 16..) => return None,
        _ if hi < 0 => return None,
        _ => end.checked_sub(start)?,
    };
    (count != 0).then_some(Niche {
        offset: 0,
        width,
        kind: NicheKind::Run { start, count },
        used: 0,
        tag: ty::int_ty(int),
    })
}

/// The layout with a tag first.
fn tagged(variants: &[Vec<Part>], range: (i128, i128), min_align: u64, on: Platform) -> Enum {
    let narrow = tag_of(range, 1, on);
    let start = u64::from(narrow.bits(on) / 8);
    let mut offsets = Vec::new();
    let (mut end, mut align) = (start, min_align.max(start));
    // The bytes before every field.
    let mut room = 8;
    for parts in variants {
        let first = offsets.len();
        let run = place(parts, start, Order::Tagged, &mut offsets);
        end = end.max(run.end);
        align = align.max(run.align);
        for (part, &offset) in parts.iter().zip(&offsets[first..]) {
            if part.size != 0 {
                room = room.min(offset);
            }
        }
    }
    let mut wide = start;
    while wide * 2 <= room.min(align) {
        wide *= 2;
    }
    let int = tag_of(range, wide, on);
    Enum {
        size: round_up(end.max(wide), align),
        align,
        offsets,
        tag: Tag::Discriminant(int),
        niche: tag_niche(int, range, on),
    }
}

/// The layout over the largest variant's niche, when it has one.
fn carried(variants: &[Vec<Part>], min_align: u64) -> Option<Enum> {
    let others = u32::try_from(variants.len()).ok()?.checked_sub(1)?;
    let mut offsets = Vec::new();
    let mut runs = Vec::with_capacity(variants.len());
    for parts in variants {
        let first = offsets.len();
        runs.push((first, place(parts, 0, Order::Struct, &mut offsets)));
    }
    let align = runs.iter().fold(min_align, |a, (_, run)| a.max(run.align));
    let payload = (0..runs.len()).max_by_key(|&v| runs[v].1.end)?;
    let niche = runs[payload].1.niche?;
    let (start, left) = niche.take(others)?;
    let size = round_up(runs[payload].1.end, align);
    let (lo, hi) = (
        u64::from(niche.offset),
        u64::from(niche.offset) + u64::from(niche.width),
    );
    for (v, &(first, run)) in runs.iter().enumerate() {
        if v == payload || run.end <= lo {
            continue;
        }
        let shift = round_up(hi, run.align);
        if shift.saturating_add(run.end) > size {
            return None;
        }
        for offset in &mut offsets[first..first + variants[v].len()] {
            *offset += shift;
        }
    }
    let carrier = Carrier {
        payload: payload as u32,
        start,
        others,
    };
    Some(Enum {
        size,
        align,
        offsets,
        tag: Tag::Niche(niche, carrier),
        niche: Some(left),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enumerate(variants: &[Vec<Part>], range: (i128, i128), min_align: u64) -> Enum {
        super::enumerate(variants, range, min_align, Platform::default())
    }

    fn int(size: u64) -> Part {
        Part {
            size,
            align: size,
            ..Part::default()
        }
    }

    fn with(size: u64, width: u8, start: u128, count: u128) -> Part {
        let kind = NicheKind::Run { start, count };
        let niche = Some(Niche {
            offset: 0,
            width,
            kind,
            used: 0,
            tag: ty::U8,
        });
        Part {
            size,
            align: size,
            niche,
            never: false,
        }
    }

    fn placed(parts: &[Part], start: u64, order: Order) -> (Vec<u64>, u64, u64) {
        let mut offsets = Vec::new();
        let run = place(parts, start, order, &mut offsets);
        (offsets, run.end, run.align)
    }

    #[test]
    fn structs() {
        // (u8, u32, u8): the word first, then the bytes.
        let parts = [int(1), int(4), int(1)];
        assert_eq!(placed(&parts, 0, Order::Struct), (vec![4, 0, 5], 6, 4));
        // A tail that may be unsized stays last.
        let parts = [int(1), int(4), int(8)];
        assert_eq!(placed(&parts, 0, Order::Tailed), (vec![4, 0, 8], 16, 8));
        // After a byte tag the narrow field comes first.
        let parts = [int(4), int(1)];
        assert_eq!(placed(&parts, 1, Order::Tagged), (vec![4, 1], 8, 4));
        assert_eq!(placed(&[], 0, Order::Tailed), (vec![], 0, 1));
        // Of two words the one with the niche is first.
        let parts = [int(8), with(8, 8, 1 << 63, 1 << 63)];
        assert_eq!(placed(&parts, 0, Order::Struct).0, [8, 0]);
    }

    #[test]
    fn tags() {
        // Unit variants: a byte, whose other values are a niche.
        let e = enumerate(&[vec![], vec![], vec![]], (0, 2), 1);
        assert_eq!((e.size, e.align), (1, 1));
        let niche = e.niche.unwrap();
        assert_eq!(niche.take(2).unwrap().0, 3);
        assert_eq!(niche.kind.available(0), 253);
        // The tag widens to the word before the payload.
        let e = enumerate(&[vec![], vec![int(4)]], (0, 1), 1);
        assert_eq!((e.size, e.align, &e.offsets[..]), (8, 4, &[4][..]));
        assert!(matches!(e.tag, Tag::Discriminant(IntTy::U32)));
        // Not past a field beside it.
        let e = enumerate(&[vec![int(1), int(4)], vec![int(2)]], (0, 1), 1);
        assert_eq!((e.size, &e.offsets[..]), (8, &[1, 4, 2][..]));
        assert!(matches!(e.tag, Tag::Discriminant(IntTy::U8)));
        // Negative discriminants: `Ordering`, whose niche is 2 to 254.
        let e = enumerate(&[vec![], vec![], vec![]], (-1, 1), 1);
        assert!(matches!(e.tag, Tag::Discriminant(IntTy::I8)));
        let niche = e.niche.unwrap();
        assert_eq!(
            (niche.take(1).unwrap().0, niche.kind.available(0)),
            (2, 253)
        );
        // 300 variants need two bytes.
        let e = enumerate(&vec![vec![]; 300], (0, 299), 1);
        assert!(matches!(e.tag, Tag::Discriminant(IntTy::U16)));
    }

    #[test]
    fn absent_variants() {
        let never = Part {
            never: true,
            align: 1,
            ..Part::default()
        };
        // `Result<Infallible, String>`: the string's, niche and all.
        let string = vec![int(8), with(8, 8, 1 << 63, 1 << 63), int(8)];
        let e = enumerate(&[vec![never], string.clone()], (0, 1), 1);
        assert_eq!((e.size, &e.offsets[..]), (24, &[0, 8, 0, 16][..]));
        assert!(matches!(e.tag, Tag::Sole(1)));
        assert_eq!(e.niche.unwrap().take(1).unwrap().0, 1 << 63);
        // One with a sized field beside the empty one keeps its place.
        let e = enumerate(&[vec![never, int(4)], vec![int(4)]], (0, 1), 1);
        assert_eq!((e.size, &e.offsets[..]), (8, &[1, 4, 4][..]));
        // Two others: told apart as ever.
        let e = enumerate(&[vec![never], vec![int(4)], vec![]], (0, 2), 1);
        assert_eq!(e.size, 8);
        // None left.
        let e = enumerate(&[vec![never], vec![never]], (0, 1), 1);
        assert_eq!((e.size, e.align), (0, 1));
        let carrier = Carrier::sole(1);
        assert_eq!((carrier.value(0), carrier.value(2)), (None, None));
        assert_eq!((carrier.variant(0), carrier.variant(7)), (1, 1));
    }

    #[test]
    fn niches() {
        // A string's capacity carries four variants, one with a word.
        let string = [with(8, 8, 1 << 63, 1 << 63), int(8), int(8)];
        let e = enumerate(&[string.to_vec(), vec![], vec![], vec![int(4)]], (0, 3), 1);
        assert_eq!((e.size, &e.offsets[..]), (24, &[0, 8, 16, 8][..]));
        let Tag::Niche(niche, carrier) = e.tag else {
            panic!("a tag");
        };
        assert_eq!((niche.offset, carrier.payload), (0, 0));
        let values: Vec<_> = (0..4).map(|v| carrier.value(v)).collect();
        assert_eq!(
            values,
            [
                None,
                Some(1 << 63),
                Some((1 << 63) + 1),
                Some((1 << 63) + 2)
            ]
        );
        for v in 1..4 {
            assert_eq!(carrier.variant(carrier.value(v).unwrap()), v);
        }
        assert_eq!(carrier.variant(5), 0);
        assert_eq!(carrier.variant((1 << 63) + 3), 0);
        assert_eq!(e.niche.unwrap().take(1).unwrap().0, (1 << 63) + 3);
        // A payload in the middle: the others skip it.
        let carrier = Carrier {
            payload: 1,
            start: 2,
            others: 2,
        };
        assert_eq!((carrier.value(0), carrier.value(2)), (Some(2), Some(3)));
        assert_eq!(
            (carrier.variant(2), carrier.variant(3), carrier.variant(0)),
            (0, 2, 1)
        );
        // One invalid value does not carry two variants.
        let pointer = Part {
            niche: Some(Niche {
                offset: 0,
                width: 8,
                kind: NicheKind::NonZero,
                used: 0,
                tag: ty::USIZE,
            }),
            ..int(8)
        };
        let e = enumerate(&[vec![pointer], vec![]], (0, 1), 1);
        assert_eq!(e.size, 8);
        assert!(e.niche.unwrap().take(1).is_none());
        let e = enumerate(&[vec![pointer], vec![], vec![]], (0, 2), 1);
        assert_eq!(e.size, 16);
        // Another variant that fits on neither side of the niche.
        let e = enumerate(&[string.to_vec(), vec![int(8), int(8), int(4)]], (0, 1), 1);
        assert_eq!(e.size, 32);
    }
}
