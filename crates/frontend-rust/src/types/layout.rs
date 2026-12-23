//! Cached layouts of the canonical types (PA12).
//!
//! One record per canonical type, computed once the declarations and
//! discriminants are complete. Types are interned children first, except
//! nominal identities, which are reserved before their fields: the query
//! is an explicit-stack depth-first walk in which each stack entry keeps a
//! cursor over its children, so every child is visited once and a child
//! that is still open is a by-value cycle (pointers do not depend on their
//! pointee's layout). Field offsets live in one flat arena; a type's
//! offsets are its tuple elements or its aggregate's fields across all
//! variants, in declaration order.
//!
//! The course layout: source field order (C and Rust alike), each field
//! at its aligned offset and the total padded to the alignment; packed
//! fields are aligned to at most the packing; transparent fields all sit
//! at offset zero; a `repr(simd)` struct aligns to its array's size
//! rounded up to a power of two (PA32). A default enum has no tag with
//! one variant and an `i64` tag first in every variant otherwise; an
//! integer representation puts its tag first in every variant; a C enum
//! puts its tag before a payload union aligned to the largest payload
//! alignment.
//!
//! A source core or client (PA32) follows the reference's source model
//! for a default-representation enum of two variants, one without fields
//! (or with one zero-sized field) and one with exactly one: over its
//! payload's next niche value when the payload has one ([`super::niche`]:
//! `bool`, thin references, function pointers, `!null` and range pattern
//! types, through transparent structs and such enums), the field-less
//! variant that value at the niche's offset ([`Layouts::units`], flagged
//! [`NULL_CARRIER`] with the niche's scalar as its tag); else, when the
//! field-less variant has no field, a `u8` tag first and the payload at
//! its alignment (`Option<u32>` is 8 bytes). Every other enum keeps the
//! course's layout.
//!
//! A source core and its guests built as one unit take the compact model
//! instead ([`super::compactlayout`]): fields of default-representation
//! types by alignment, the smallest tag, and the variants beside the
//! largest over any niche that has room for them all ([`Layouts::units`]).
//!
//! A generated body's value (PA43) is its frame: its captures as a tuple,
//! the `u32` state it continues at, its drop flags, then what a suspension
//! saves ([`Frame`]). What it saves is known once its instance is planned
//! ([`crate::frames`]): [`Layouts::frames`] states it before the types are
//! laid out again, and until then the frame holds only the captures and
//! the state.

use super::adt::Adts;
use super::compactlayout::{self, Carrier, Order, Part, Tag};
use super::niche::{NicheKind, range_niche};
use super::ty::{self, TyId, TyKind, Types};
use super::{TResult, TypeError};
use crate::literal::IntTy;
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;

/// The type of a node, and the definition it names, by file and node.
pub type NodeFacts<'a> = (
    &'a dyn Fn(u32, NodeId) -> TyId,
    &'a dyn Fn(u32, NodeId) -> Option<u32>,
);

/// The layout has no size.
pub const UNSIZED: u8 = 1;
/// Some value of the type exists.
pub const INHABITED: u8 = 2;
/// A value contains a reference by value.
pub const REFERENCES: u8 = 4;
/// A value holds interior-mutable storage by value: an `AtomicU32`
/// (PA28; rustc's `!Freeze`). Its constant data is writable.
pub const INTERIOR: u8 = 8;
/// Destroying a value runs code: the type owns a value whose nominal
/// type has a custom destructor (PA17). A zero-length array owns none.
pub const NEEDS_DROP: u8 = 16;
/// The tag is a thin reference field: the library `Option<&T>`'s
/// authenticated non-null pointer carrier (PA12's source-owned nullable
/// policy). The field-less variant is the null pointer and the value
/// passes as that pointer.
pub const NULL_CARRIER: u8 = 64;
/// The type names a type or const parameter (PA18): its layout is
/// known only for a concrete instance.
pub const GENERIC: u8 = 32;

const RECURSIVE: &str = "recursive type has infinite size";
const RECURSIVE_FRAME: &str = "recursion in a generated body requires boxing";
const TRANSPARENT: &str = "transparent aggregate has more than one nontrivial field";
const PACKED_ALIGNED: &str = "packed aggregate transitively contains an explicitly aligned type";

/// The layout of one type: 32 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: u64,
    pub align: u32,
    pub flags: u8,
    /// The tag's primitive type, or [`NONE`] when untagged.
    pub tag: TyId,
    pub tag_offset: u32,
    /// The first of the type's field offsets in [`Layouts::offsets`].
    pub offsets: u32,
    /// The kind of record: scalar, array or aggregate.
    pub kind: LayoutKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutKind {
    Scalar,
    Array,
    Aggregate,
}

impl Layout {
    const PENDING: Layout = Layout {
        size: 0,
        align: 0,
        flags: 0,
        tag: NONE,
        tag_offset: 0,
        offsets: 0,
        kind: LayoutKind::Scalar,
    };

    fn scalar(size: u64) -> Layout {
        Layout {
            size,
            align: size.max(1) as u32,
            flags: INHABITED,
            ..Layout::PENDING
        }
    }

    pub fn is_sized(&self) -> bool {
        self.flags & UNSIZED == 0
    }

    pub fn is_inhabited(&self) -> bool {
        self.flags & INHABITED != 0
    }

    pub fn needs_drop(&self) -> bool {
        self.flags & NEEDS_DROP != 0
    }

    /// Whether a value holds interior-mutable storage by value.
    pub fn interior_mutable(&self) -> bool {
        self.flags & INTERIOR != 0
    }
}

/// A type's niche under the source layout model (PA32): its scalar of
/// `width` bytes at `offset`, read as type `tag`, with `used` of its
/// invalid values taken by enclosing enums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Niche {
    pub offset: u32,
    pub width: u8,
    pub kind: NicheKind,
    pub used: u32,
    pub tag: TyId,
}

impl Niche {
    /// The next niche value, if one remains.
    pub fn value(&self) -> Option<u128> {
        self.kind.value(self.width, self.used)
    }

    /// The first of the next `count` consecutive values and the niche
    /// without them, when the compact model has them.
    pub fn take(&self, count: u32) -> Option<(u128, Niche)> {
        if self.kind.available(self.used) < u128::from(count) {
            return None;
        }
        let used = self.used.checked_add(count)?;
        Some((self.value()?, Niche { used, ..*self }))
    }

    /// The niche in a field `offset` bytes into its aggregate.
    pub fn at(&self, offset: u64) -> Option<Niche> {
        let offset = u32::try_from(u64::from(self.offset) + offset).ok()?;
        Some(Niche { offset, ..*self })
    }
}

/// What a generated body's frame saves beside its captures (PA43).
#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// The bytes of its drop flags.
    pub flags: u32,
    pub saved: Vec<Saved>,
}

/// One local or value a frame saves.
#[derive(Clone, Debug)]
pub struct Saved {
    /// Its type, or [`NONE`] for an address.
    pub ty: TyId,
    /// The others needed while it is, whose storage it may not share.
    pub conflicts: Vec<u32>,
}

/// The offsets of a generated body's frame.
#[derive(Clone, Debug, Default)]
pub struct FrameOffsets {
    /// The `u32` state.
    pub state: u64,
    /// The first drop flag.
    pub flags: u64,
    /// Each of [`Frame::saved`].
    pub saved: Vec<u64>,
}

/// The layouts of a crate's canonical types.
pub struct Layouts {
    pub layouts: Vec<Layout>,
    pub offsets: Vec<u64>,
    /// The source layout model (PA32).
    pub source: bool,
    /// The compact model of a whole graph ([`super::compactlayout`]).
    pub compact: bool,
    /// Under the source model, the niche of each type that has one.
    pub niches: FxMap<TyId, Niche>,
    /// Each enum laid out over its payload's niche (a course null
    /// carrier too): which of its variants (an instance's own or its
    /// template's alike) holds the payload, and the others' values.
    pub units: FxMap<TyId, Carrier>,
    /// What each instantiated generated body's frame saves, by its erased
    /// closure type (PA43).
    pub frames: FxMap<TyId, Frame>,
    /// Each generated body type's frame offsets.
    pub frame_offsets: FxMap<TyId, FrameOffsets>,
    /// How many of [`Adts::recorded`] the passes have seen.
    recorded: usize,
    /// Each type laid out before its instance record, or from such a
    /// type's layout, with the types laid out from it: they follow when
    /// the record changes it ([`relayout_recorded`]).
    holders: FxMap<TyId, Vec<TyId>>,
}

impl Layouts {
    pub fn new() -> Layouts {
        Layouts {
            layouts: Vec::new(),
            offsets: Vec::new(),
            source: false,
            compact: false,
            niches: FxMap::default(),
            units: FxMap::default(),
            frames: FxMap::default(),
            frame_offsets: FxMap::default(),
            recorded: 0,
            holders: FxMap::default(),
        }
    }

    /// Forgets every layout, keeping the model and the frames, so that the next
    /// [`extend`] lays out every type again: after revealed opaque fields
    /// change aggregates laid out before (a type alias's `impl Trait`
    /// field, [`crate::types::Typed::reveal_fields`]).
    pub fn reset(&mut self) {
        let frames = std::mem::take(&mut self.frames);
        *self = self.renewed();
        self.frames = frames;
    }

    /// No layouts, under the same model.
    pub fn renewed(&self) -> Layouts {
        Layouts {
            source: self.source,
            compact: self.compact,
            ..Layouts::new()
        }
    }

    /// How niche-encoded enum `ty`'s variants are told apart.
    pub fn carrier(&self, ty: TyId) -> Option<Carrier> {
        self.units.get(&ty).copied()
    }

    /// Records that `ty` was laid out from `children`'s layouts, where one
    /// may change ([`Layouts::holders`]).
    fn held_by(&mut self, types: &Types, adts: &Adts, ty: TyId, children: &[TyId]) {
        if adts.awaits_record(types, ty) {
            self.holders.entry(ty).or_default();
        }
        for child in children {
            if let Some(holders) = self.holders.get_mut(child) {
                holders.push(ty);
                self.holders.entry(ty).or_default();
            }
        }
    }

    /// The niche of `ty` (or none), recorded with its layout.
    fn set_niche(&mut self, ty: TyId, niche: Option<Niche>) {
        match niche {
            Some(niche) => self.niches.insert(ty, niche),
            None => self.niches.remove(&ty),
        };
    }

    pub fn get(&self, ty: TyId) -> &Layout {
        &self.layouts[ty as usize]
    }

    /// Whether a value of `ty` may need drop: an unsized one's type does
    /// not say, nor does one not laid out.
    pub fn may_drop(&self, ty: TyId) -> bool {
        (self.layouts.get(ty as usize))
            .is_none_or(|l| *l == Layout::PENDING || !l.is_sized() || l.needs_drop())
    }

    /// What the frame of `ty` saves, a generated body's type (PA43).
    pub fn frame(&self, types: &Types, ty: TyId) -> Option<&Frame> {
        if self.frames.is_empty() {
            return None;
        }
        self.frames.get(&types.find_erased(ty)?)
    }

    /// The offset of a tuple element or of an aggregate field (`at` from
    /// the aggregate's first field).
    pub fn offset(&self, ty: TyId, at: u32) -> u64 {
        self.offsets[(self.layouts[ty as usize].offsets + at) as usize]
    }
}

impl Layouts {
    /// The end of the fields before the last of struct `ty`, whose fields
    /// are `fields` as they are laid out.
    pub fn prefix_end(&self, ty: TyId, fields: impl DoubleEndedIterator<Item = TyId>) -> u64 {
        let mut fields: Vec<TyId> = fields.collect();
        fields.pop();
        let ends = fields.iter().enumerate();
        let ends = ends.map(|(at, &f)| self.offset(ty, at as u32) + self.get(f).size);
        ends.max().unwrap_or(0)
    }
}

/// The state of a type during the walk.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Pending,
    Open,
    Done,
}

/// Computes every type's layout; declaration checks that need field
/// layouts (by-value cycles, transparent and packed contents) fail here.
pub fn compute(types: &Types, adts: &Adts, k: &crate::names::Crate) -> TResult<Layouts> {
    let mut out = Layouts::new();
    out.source = k.source_layout;
    out.compact = compactlayout::applies(k);
    extend(types, adts, k, &mut out)?;
    // Generic definitions are laid out per instance; their transparency
    // is checked once over the field templates.
    let mut generic: Vec<u32> = adts
        .of_def
        .values()
        .copied()
        .filter(|&a| adts.adts[a as usize].repr.transparent)
        .collect();
    generic.sort_unstable();
    for a in generic {
        transparent_definition(types, adts, k, &out, a)?;
    }
    Ok(out)
}

/// Computes the layouts of the types interned after `out`'s (PA18's
/// concrete instances).
pub fn extend(
    types: &Types,
    adts: &Adts,
    k: &crate::names::Crate,
    out: &mut Layouts,
) -> TResult<()> {
    let n = types.len();
    let from = out.layouts.len();
    out.layouts.resize(n, Layout::PENDING);
    // The new types' states; an earlier type is done.
    let mut state = vec![State::Pending; n - from];
    let at = |ty: TyId| (ty as usize).checked_sub(from);
    // `(type, next child)`; the open types' children, each listed once
    // when opened (a wide aggregate's are not listed again on each return
    // to it: PA26 audit 164, `student.tests/pa26/audit164/perf`), the top
    // one's last, from `starts`' last.
    let mut stack: Vec<(TyId, u32)> = Vec::new();
    let mut starts: Vec<usize> = Vec::new();
    let mut children = Vec::new();
    for root in from as TyId..n as TyId {
        if state[root as usize - from] != State::Pending {
            continue;
        }
        state[root as usize - from] = State::Open;
        stack.push((root, 0));
        starts.push(children.len());
        storage_children(types, adts, out, root, &mut children);
        while let Some(&mut (ty, ref mut cursor)) = stack.last_mut() {
            let start = *starts.last().expect("a frame per open type");
            let mut pending = None;
            while start + (*cursor as usize) < children.len() {
                let child = children[start + *cursor as usize];
                match at(child).map_or(State::Done, |i| state[i]) {
                    State::Done => *cursor += 1,
                    State::Open => return Err(cycle(types, adts, k, &stack, child)),
                    State::Pending => {
                        pending = Some(child);
                        break;
                    }
                }
            }
            if let Some(child) = pending {
                state[child as usize - from] = State::Open;
                stack.push((child, 0));
                starts.push(children.len());
                storage_children(types, adts, out, child, &mut children);
                continue;
            }
            let layout = layout_of(types, adts, k, out, ty)?;
            out.layouts[ty as usize] = layout;
            if out.source
                && let Some(niche) = niche_of(types, adts, out, ty)
            {
                out.niches.insert(ty, niche);
            }
            state[ty as usize - from] = State::Done;
            out.held_by(types, adts, ty, &children[start..]);
            children.truncate(start);
            starts.pop();
            stack.pop();
        }
    }
    relayout_recorded(types, adts, k, out, from)
}

/// Lays out again each earlier type whose instance record was created
/// after its layout, which followed its template's (PA33: alloc's
/// `RcInner<u32>`, first named behind `Rc<u32>`'s `NonNull`, was
/// unsized until `Rc::new` stored one by value), then the types laid out
/// from one that changed (PA46: `(u8, Node<Count>)` behind a `Box`, before
/// anything stored a `Node<Count>`). Its fields' layouts are earlier or
/// this pass's; linear in the new records and their changed holders.
fn relayout_recorded(
    types: &Types,
    adts: &Adts,
    k: &crate::names::Crate,
    out: &mut Layouts,
    from: usize,
) -> TResult<()> {
    let seen = std::mem::replace(&mut out.recorded, adts.recorded.len());
    let new = &adts.recorded[seen.min(adts.recorded.len())..];
    let mut work: Vec<TyId> = new.iter().rev().copied().collect();
    work.retain(|&ty| (ty as usize) < from);
    while let Some(ty) = work.pop() {
        let shape = |out: &Layouts| {
            let offsets = 0;
            let layout = out.layouts[ty as usize];
            (Layout { offsets, ..layout }, out.niches.get(&ty).copied())
        };
        let before = shape(out);
        let layout = layout_of(types, adts, k, out, ty)?;
        out.layouts[ty as usize] = layout;
        if out.source && !(out.compact && placed(types, adts, ty)) {
            let niche = niche_of(types, adts, out, ty);
            out.set_niche(ty, niche);
        }
        if before != shape(out)
            && let Some(holders) = out.holders.get(&ty)
        {
            work.extend(holders.iter().rev());
        }
    }
    for ty in new {
        out.holders.remove(ty);
    }
    Ok(())
}

/// The types whose layouts `ty`'s layout needs.
fn storage_children(types: &Types, adts: &Adts, layouts: &Layouts, ty: TyId, out: &mut Vec<TyId>) {
    match types.kind(ty) {
        TyKind::Tuple(list) => out.extend_from_slice(types.list(list)),
        TyKind::Array { elem, .. }
        | TyKind::ArrayN { elem, .. }
        | TyKind::Pattern { base: elem, .. } => out.push(elem),
        // A closure's environment is laid out as a tuple of its fields
        // (PA24), a generic one's too (its open fields' offsets).
        TyKind::Closure { id, targs, .. } => {
            if let Some(fields) = types.closure_env(id, targs) {
                out.extend_from_slice(fields);
            }
            if let Some(frame) = layouts.frame(types, ty) {
                out.extend(frame.saved.iter().map(|s| s.ty).filter(|&t| t != NONE));
            }
        }
        TyKind::Adt { .. } if types.has_params(ty) => {}
        TyKind::Adt { .. } => {
            if let Some(a) = adts.of_ty(types, ty) {
                let a = &adts.adts[a as usize];
                for v in a.first..a.first + a.count {
                    for f in adts.variant_fields(v) {
                        out.push(f.ty);
                        // A slice tail aligns as its element, which an
                        // instance's region-erased field may intern after
                        // the aggregate (PA18 struct unsizing).
                        if let TyKind::Slice(elem) = types.kind(f.ty) {
                            out.push(elem);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// The by-value cycle error at the first aggregate on the cycle.
fn cycle(
    types: &Types,
    adts: &Adts,
    k: &crate::names::Crate,
    stack: &[(TyId, u32)],
    open: TyId,
) -> TypeError {
    let from = stack.iter().position(|&(ty, _)| ty == open).unwrap_or(0);
    let adt = stack[from..]
        .iter()
        .find_map(|&(ty, _)| adts.of_ty(types, ty));
    match adt {
        Some(adt) => adt_error(adts, k, adt, RECURSIVE),
        // Generated bodies that hold each other's frames (rustc's E0733).
        None => TypeError::new(0, 0, RECURSIVE_FRAME),
    }
}

fn adt_error(adts: &Adts, k: &crate::names::Crate, adt: u32, message: &'static str) -> TypeError {
    let a = &adts.adts[adt as usize];
    let ast = &k.files[a.file as usize].ast;
    TypeError::new(
        a.file,
        ast.node(NodeId::from_index(a.node)).span.lo,
        message,
    )
}

fn round_up(value: u64, align: u32) -> u64 {
    let align = u64::from(align.max(1));
    value.saturating_add(align - 1) / align * align
}

/// The layout of `ty`, whose storage children are complete.
fn layout_of(
    types: &Types,
    adts: &Adts,
    k: &crate::names::Crate,
    out: &mut Layouts,
    ty: TyId,
) -> TResult<Layout> {
    Ok(match types.kind(ty) {
        TyKind::Never => Layout {
            flags: 0,
            ..Layout::scalar(0)
        },
        TyKind::Prim(_) => match ty {
            ty::STR => Layout {
                flags: UNSIZED,
                ..Layout::PENDING
            },
            _ => Layout::scalar(prim_size(ty)),
        },
        TyKind::Slice(_) | TyKind::Dynamic { .. } | TyKind::Foreign { .. } => Layout {
            flags: UNSIZED,
            ..Layout::PENDING
        },
        TyKind::Pointer { pointee, .. } => pointer(types, pointee, 0),
        // A pattern type is laid out as its base, without a niche (the
        // reference's `Option`-shaped enum of one keeps its tag).
        TyKind::Pattern { base, .. } => out.layouts[base as usize],
        TyKind::Reference { referent, .. } => pointer(types, referent, REFERENCES),
        TyKind::Function { .. } => Layout::scalar(8),
        TyKind::FnItem { .. } => Layout::scalar(0),
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => {
            let len = u64::from(len_lo) | u64::from(len_hi) << 32;
            let e = out.layouts[elem as usize];
            let (inhabited, owned) = if len == 0 {
                (INHABITED, 0)
            } else {
                (e.flags & INHABITED, e.flags & NEEDS_DROP)
            };
            Layout {
                size: e.size.saturating_mul(len),
                align: e.align,
                flags: inhabited | owned | e.flags & (REFERENCES | INTERIOR),
                kind: LayoutKind::Array,
                ..Layout::PENDING
            }
        }
        TyKind::Tuple(list) => {
            let first = out.offsets.len() as u32;
            let fields: Vec<TyId> = types.list(list).to_vec();
            let group = Group::product(types, out, ty, &fields);
            let layout = group.finish(first, 0);
            // An unsized tuple keeps its item offsets, as an unsized
            // struct its fields'.
            match layout.flags & UNSIZED {
                0 => layout,
                _ => Layout {
                    flags: UNSIZED,
                    size: 0,
                    ..layout
                },
            }
        }
        TyKind::Closure { id, targs, .. } => match types.closure_env(id, targs) {
            Some(fields) => {
                let first = out.offsets.len() as u32;
                let fields: Vec<TyId> = fields.to_vec();
                let mut group = Group::product(types, out, ty, &fields);
                if types.generated(ty).is_some() {
                    group.frame(types, out, ty);
                }
                group.finish(first, 0)
            }
            None => generic(types, ty),
        },
        TyKind::Adt { .. } if types.has_params(ty) => generic_adt(types, adts, out, ty),
        TyKind::Adt { .. } => {
            let a = adts.of_ty(types, ty).expect("a reserved aggregate");
            aggregate(types, adts, k, out, (ty, a))?
        }
        // A rigid projection is laid out only after its instance
        // normalizes it; generic until then, as a parameter is.
        // So is an opaque type until revealed (PA21).
        // One its declarations make `Copy` needs no drop (rustc's
        // `needs_drop` under the parameter environment: PA25
        // `inline-query-context/siblings`' `type Out: Copy`).
        TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. } => {
            let layout = generic(types, ty);
            match adts.implements(types, ty, super::adt::COPY) {
                true => Layout {
                    flags: layout.flags & !NEEDS_DROP,
                    ..layout
                },
                false => layout,
            }
        }
        // A symbolic length owns its elements' destructors (PA18).
        TyKind::ArrayN { elem, .. } => {
            let e = out.layouts[elem as usize];
            Layout {
                flags: generic(types, ty).flags & !NEEDS_DROP
                    | e.flags & (NEEDS_DROP | REFERENCES | INTERIOR),
                ..generic(types, ty)
            }
        }
        TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => Layout::scalar(0),
    })
}

/// Whether `ty` (naming parameters) is laid out as a zero-sized type of
/// alignment one whatever its arguments (rustc computes its layout under
/// the definition's parameters): `!`, a tuple of such, a struct or
/// single-variant enum of such fields without an alignment or `simd`
/// representation (`PhantomData<T>` has none), or an empty array of such.
/// `args` binds the parameters of `ty`'s context, innermost last (a field
/// template's are its aggregate's arguments): an unbound parameter is
/// not known to be one.
fn generic_unit(
    types: &Types,
    adts: &Adts,
    ty: TyId,
    args: &mut Vec<TyId>,
    frames: &mut Vec<(usize, usize)>,
) -> bool {
    if frames.len() > 64 {
        return false;
    }
    match types.kind(ty) {
        TyKind::Never => true,
        TyKind::Param { index, .. } => {
            let Some(&(start, len)) = frames.last() else {
                return false;
            };
            if index as usize >= len {
                return false;
            }
            let arg = args[start + index as usize];
            let frame = frames.pop().expect("a bound frame");
            let unit = generic_unit(types, adts, arg, args, frames);
            frames.push(frame);
            unit
        }
        TyKind::Tuple(list) => types
            .list(list)
            .iter()
            .all(|&t| generic_unit(types, adts, t, args, frames)),
        TyKind::Array {
            elem,
            len_lo: 0,
            len_hi: 0,
        } => generic_unit(types, adts, elem, args, frames),
        TyKind::Adt { def, targs, .. } => {
            let Some(&a) = adts.of_def.get(&def) else {
                return false;
            };
            let d = adts.adts[a as usize];
            if d.repr.align > 1 || d.repr.simd || d.is_enum && d.count != 1 {
                return false;
            }
            let start = args.len();
            args.extend_from_slice(types.list(targs));
            frames.push((start, args.len() - start));
            let unit = (d.first..d.first + d.count).all(|v| {
                adts.variant_fields(v)
                    .iter()
                    .all(|f| generic_unit(types, adts, f.ty, args, frames))
            });
            frames.pop();
            args.truncate(start);
            unit
        }
        _ => false,
    }
}

/// The layout of a type that names a parameter: possibly owning a
/// destructor, sized as declared.
/// Rejects a generic transparent aggregate with more than one field
/// that may be nontrivial: a field naming a parameter or a projection
/// (rustc: its layout is unknown, so not a 1-ZST) unless it is a 1-ZST
/// whatever its arguments ([`generic_unit`]: core's `Unique<T>` holds a
/// `PhantomData<T>`), or a laid out one of nonzero size or alignment
/// (rustc E0690 on the definition, PA20 `transparent-two-projected`). A
/// field not laid out yet is not counted.
fn transparent_definition(
    types: &Types,
    adts: &Adts,
    k: &crate::names::Crate,
    out: &Layouts,
    a: u32,
) -> TResult<()> {
    let def = adts.adts[a as usize];
    if !def.repr.transparent {
        return Ok(());
    }
    let mut nontrivial = 0;
    for v in def.first..def.first + def.count {
        for f in adts.variant_fields(v) {
            if generic_unit(types, adts, f.ty, &mut Vec::new(), &mut Vec::new()) {
                continue;
            }
            let open = types.has_params(f.ty) || types.has_projections(f.ty);
            let l = out
                .layouts
                .get(f.ty as usize)
                .copied()
                .unwrap_or(Layout::PENDING);
            if open || l.align != 0 && (l.size != 0 || l.align > 1 || l.flags & GENERIC != 0) {
                nontrivial += 1;
            }
        }
    }
    match nontrivial > 1 {
        true => Err(adt_error(adts, k, a, TRANSPARENT)),
        false => Ok(()),
    }
}

/// The layout of a generic aggregate type: [`generic`], owning a
/// destructor only when an instance may (rustc's `needs_drop` of a
/// generic type; PA22 `borrowed-generic-repeat`: `S<[u8; N]>` without a
/// `Drop` impl holds only `u8`s, so its borrow is promoted).
fn generic_adt(types: &Types, adts: &Adts, out: &Layouts, ty: TyId) -> Layout {
    let base = generic(types, ty);
    match generic_may_drop(types, adts, out, ty) {
        true => base,
        false => Layout {
            flags: base.flags & !NEEDS_DROP,
            ..base
        },
    }
}

/// Whether some instance of generic aggregate type `ty` needs drop: its
/// definition has a destructor, or a field may, each parameter the
/// field names standing for `ty`'s argument there (a union's fields
/// never: rustc's `drop_tys_helper`). A nested generic aggregate is
/// opened the same way, its parameters standing for its arguments (PA32:
/// core's `Option<DynMetadata<U>>` in `any.rs`' `try_as_dyn` holds a
/// pointer and a `PhantomData<U>`, so its `const fn` destroys nothing),
/// to [`MAY_DROP_DEPTH`] aggregates deep; a projection or opaque field
/// counts as needing drop.
fn generic_may_drop(types: &Types, adts: &Adts, out: &Layouts, ty: TyId) -> bool {
    let TyKind::Adt { def, targs, .. } = types.kind(ty) else {
        return true;
    };
    let mut m = MayDrop {
        types,
        adts,
        out,
        memo: FxMap::default(),
    };
    let args: Vec<bool> = types
        .list(targs)
        .iter()
        .map(|&t| m.part(t, &[], MAY_DROP_DEPTH))
        .collect();
    m.adt(def, args, MAY_DROP_DEPTH)
}

/// How many nested generic aggregates [`generic_may_drop`] opens.
const MAY_DROP_DEPTH: u32 = 32;

/// One [`generic_may_drop`] query: each aggregate is opened once per
/// pattern of its parameters' answers, so the work is bounded by the
/// distinct aggregate uses, not by the nesting's fan-out.
struct MayDrop<'a> {
    types: &'a Types,
    adts: &'a Adts,
    out: &'a Layouts,
    memo: FxMap<(u32, Vec<bool>), bool>,
}

impl MayDrop<'_> {
    /// Whether aggregate `def` may need drop when each of its parameters
    /// may as `args` says.
    fn adt(&mut self, def: u32, args: Vec<bool>, depth: u32) -> bool {
        let adts = self.adts;
        let Some(&a) = adts.of_def.get(&def) else {
            return true;
        };
        let a = adts.adts[a as usize];
        if a.drop != crate::names::NONE {
            return true;
        }
        // A union's fields never drop (rustc's `drop_tys_helper`), nor
        // does `ManuallyDrop<T>`'s value (core's `ManuallyDrop::into_inner`
        // is a `const fn` taking it by value).
        if a.is_union || def == adts.manually_drop {
            return false;
        }
        if depth == 0 {
            return true;
        }
        let key = (def, args);
        if let Some(&known) = self.memo.get(&key) {
            return known;
        }
        let may = (a.first..a.first + a.count).any(|v| {
            adts.variant_fields(v)
                .iter()
                .any(|f| self.part(f.ty, &key.1, depth - 1))
        });
        self.memo.insert(key, may);
        may
    }

    /// Whether a value of `ty` may need drop; parameter `i` may when
    /// `args[i]` (a parameter beyond `args`, the body's own, may).
    fn part(&mut self, ty: TyId, args: &[bool], depth: u32) -> bool {
        let types = self.types;
        if !types.has_params(ty) && !types.has_projections(ty) {
            return self
                .out
                .layouts
                .get(ty as usize)
                .is_none_or(|l| l.align == 0 && l.flags == 0 || l.needs_drop());
        }
        match types.kind(ty) {
            TyKind::Param { index, .. } => args.get(index as usize).copied().unwrap_or(true),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => self.part(elem, args, depth),
            TyKind::Tuple(list) => types.list(list).iter().any(|&t| self.part(t, args, depth)),
            TyKind::Reference { .. }
            | TyKind::Pointer { .. }
            | TyKind::Function { .. }
            | TyKind::FnItem { .. } => false,
            TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. }
            | TyKind::Prim(_)
            | TyKind::Never
            | TyKind::Foreign { .. } => false,
            TyKind::Adt { def, targs, .. } => {
                let inner: Vec<bool> = types
                    .list(targs)
                    .iter()
                    .map(|&t| self.part(t, args, depth))
                    .collect();
                self.adt(def, inner, depth)
            }
            TyKind::Projection { .. }
            | TyKind::Opaque { .. }
            | TyKind::Closure { .. }
            | TyKind::Dynamic { .. } => true,
        }
    }
}

fn generic(types: &Types, ty: TyId) -> Layout {
    let unsized_ = if types.is_sized(ty) { 0 } else { UNSIZED };
    Layout {
        size: 0,
        align: 1,
        flags: INHABITED | NEEDS_DROP | GENERIC | unsized_,
        ..Layout::PENDING
    }
}

fn prim_size(ty: TyId) -> u64 {
    match ty {
        ty::BOOL | 5 | 11 => 1,
        6 | 12 | 19 => 2,
        ty::CHAR | 7 | 13 | 17 => 4,
        8 | 10 | 14 | 16 | 18 => 8,
        _ => 16,
    }
}

/// A pointer: a thin 8-byte address, or for an unsized pointee the
/// course's 16-byte, eight-aligned address/length pair (PA16 wide
/// references: the length counts elements or UTF-8 bytes; PA18: a
/// struct whose tail parameter is a slice, the slice's length).
fn pointer(types: &Types, pointee: TyId, references: u8) -> Layout {
    let thin = types.is_thin(pointee);
    Layout {
        flags: INHABITED | references,
        size: if thin { 8 } else { 16 },
        ..Layout::scalar(8)
    }
}

/// One sequential field group: a tuple, a struct or one enum variant.
struct Group {
    end: u64,
    align: u32,
    flags: u8,
    /// The packing, or 0.
    packed: u32,
}

impl Group {
    fn new(start: u64, packed: u32) -> Group {
        Group {
            end: start,
            align: 1,
            flags: INHABITED,
            packed,
        }
    }

    /// The fields of tuple or closure type `ty`.
    fn product(types: &Types, out: &mut Layouts, ty: TyId, fields: &[TyId]) -> Group {
        if out.compact {
            let tail = fields.last().map(|&t| out.layouts[t as usize].flags);
            let order = match tail.is_some_and(|flags| flags & UNSIZED != 0) {
                true => Order::Tailed,
                false => Order::Struct,
            };
            return Group::placed(types, out, ty, fields, order);
        }
        let mut group = Group::new(0, 0);
        for &field in fields {
            // A slice tail aligns as its element.
            if let TyKind::Slice(elem) = types.kind(field) {
                group.align_to(out.layouts[elem as usize].align);
            }
            group.field(out, field, 0);
        }
        group
    }

    /// The fields of `ty` placed by the compact model, whose niche is
    /// recorded.
    fn placed(types: &Types, out: &mut Layouts, ty: TyId, fields: &[TyId], order: Order) -> Group {
        let parts: Vec<Part> = fields.iter().map(|&f| part(types, out, f)).collect();
        let run = compactlayout::place(&parts, 0, order, &mut out.offsets);
        out.set_niche(ty, run.niche);
        let mut group = Group::new(0, 0);
        group.end = run.end;
        group.align = u32::try_from(run.align).unwrap_or(1 << 29);
        for &field in fields {
            group.hold(out.layouts[field as usize].flags);
        }
        group
    }

    /// Adds a field of flags `flags`.
    fn hold(&mut self, flags: u8) {
        self.flags = (self.flags & flags & INHABITED)
            | (self.flags & !INHABITED)
            | (flags & (REFERENCES | UNSIZED | NEEDS_DROP | INTERIOR));
    }

    /// Aligns the next field's offset to at least `align` (a slice
    /// field, whose own layout has none).
    fn align_to(&mut self, align: u32) {
        let align = match self.packed {
            0 => align.max(1),
            packed => align.max(1).min(packed),
        };
        self.end = round_up(self.end, align);
        self.align = self.align.max(align);
    }

    /// Places the next field; a nonzero `at_zero` pins it at offset zero
    /// (transparent fields).
    fn field(&mut self, out: &mut Layouts, field: TyId, at_zero: u8) -> u64 {
        let f = out.layouts[field as usize];
        let mut align = f.align.max(1);
        if self.packed != 0 {
            align = align.min(self.packed);
        }
        let offset = if at_zero != 0 {
            0
        } else {
            round_up(self.end, align)
        };
        self.end = self.end.max(offset.saturating_add(f.size));
        self.align = self.align.max(align);
        self.hold(f.flags);
        out.offsets.push(offset);
        offset
    }

    /// Places the rest of generated body type `ty`'s frame after its
    /// captures: the state, the drop flags, and what it saves, each where
    /// nothing needed with it is, the largest first. A frame is
    /// destroyed by its state.
    fn frame(&mut self, types: &Types, out: &mut Layouts, ty: TyId) {
        self.flags |= INHABITED | NEEDS_DROP;
        let state = round_up(self.end, 4);
        self.align = self.align.max(4);
        let flags = state + 4;
        let mut offsets = FrameOffsets {
            state,
            flags,
            saved: Vec::new(),
        };
        self.end = flags;
        if let Some(frame) = out.frame(types, ty) {
            let start = flags + u64::from(frame.flags);
            self.end = start;
            let of = |s: &Saved| match s.ty {
                NONE => (8, 8),
                t => {
                    let l = out.layouts[t as usize];
                    let size = match out.compact {
                        true => compactlayout::held_size(l.size),
                        false => l.size,
                    };
                    (size, l.align.max(1))
                }
            };
            let mut order: Vec<u32> = (0..frame.saved.len() as u32).collect();
            order.sort_by_key(|&i| std::cmp::Reverse(of(&frame.saved[i as usize]).0));
            offsets.saved = vec![u64::MAX; frame.saved.len()];
            let mut taken: Vec<(u64, u64)> = Vec::new();
            for i in order {
                let saved = &frame.saved[i as usize];
                let (size, align) = of(saved);
                self.align = self.align.max(align);
                taken.clear();
                taken.extend((saved.conflicts.iter()).filter_map(|&c| {
                    let at = offsets.saved[c as usize];
                    let size = of(&frame.saved[c as usize]).0;
                    (at != u64::MAX && size != 0).then(|| (at, at.saturating_add(size)))
                }));
                taken.sort_unstable();
                let mut at = round_up(start, align);
                for &(lo, hi) in &taken {
                    if at.saturating_add(size) <= lo {
                        break;
                    }
                    at = at.max(round_up(hi, align));
                }
                offsets.saved[i as usize] = at;
                self.end = self.end.max(at.saturating_add(size));
            }
        }
        out.frame_offsets.insert(ty, offsets);
    }

    fn finish(&self, first: u32, min_align: u32) -> Layout {
        let align = self.align.max(min_align);
        Layout {
            size: round_up(self.end, align),
            align,
            flags: self.flags,
            offsets: first,
            kind: LayoutKind::Aggregate,
            ..Layout::PENDING
        }
    }
}

/// A `repr(simd)` struct's vector alignment (PA32, rustc's `simd_type`
/// with the natural `vector_align`): its array's size rounded up to a
/// power of two, which pads the size too (`[u32; 3]` is 16 bytes); a
/// packed one of a lane count that is not a power of two keeps its size,
/// aligned to its largest power-of-two factor (`[u32; 3]`: 12 bytes, 4).
/// 1 for any other struct. An instance's lane count is not checked: every
/// canonical type is laid out, and the reference checks only a demanded
/// layout.
fn vector_align(types: &Types, adts: &Adts, out: &Layouts, adt: u32) -> u32 {
    let a = adts.adts[adt as usize];
    let [field] = adts.variant_fields(a.first) else {
        return 1;
    };
    let size = out.layouts[field.ty as usize].size.max(1);
    let lanes = match types.kind(field.ty) {
        TyKind::Array { len_lo, len_hi, .. } => u64::from(len_lo) | u64::from(len_hi) << 32,
        _ => 0,
    };
    let align = match a.repr.packed != 0 && !lanes.is_power_of_two() {
        true => size.isolate_lowest_one(),
        false => size.next_power_of_two(),
    };
    match a.repr.simd {
        true => u32::try_from(align).unwrap_or(1 << 29),
        false => 1,
    }
}

/// A struct or enum layout.
fn aggregate(
    types: &Types,
    adts: &Adts,
    k: &crate::names::Crate,
    out: &mut Layouts,
    (ty, adt): (TyId, u32),
) -> TResult<Layout> {
    let a = adts.adts[adt as usize];
    let repr = a.repr;
    let first = out.offsets.len() as u32;
    let variants = a.first..a.first + a.count;
    if repr.transparent {
        let mut nontrivial = 0;
        for v in variants.clone() {
            for f in adts.variant_fields(v) {
                // An unsized field is never a 1-ZST (PA22).
                let l = out.layouts[f.ty as usize];
                if l.size != 0 || l.align > 1 || l.flags & UNSIZED != 0 {
                    nontrivial += 1;
                }
            }
        }
        if nontrivial > 1 {
            return Err(adt_error(adts, k, adt, TRANSPARENT));
        }
    }
    // rustc checks a packed definition, not its instances: `P<A>` of
    // `struct P<T> { b: T }` holds an aligned `A` but is permitted.
    if repr.packed != 0
        && let TyKind::Adt { def, .. } = types.kind(a.ty)
        && adts.of_def.get(&def) == Some(&adt)
        && adts.reaches_aligned(types, def)
    {
        return Err(adt_error(adts, k, adt, PACKED_ALIGNED));
    }
    let explicit = if a.drop != NONE { NEEDS_DROP } else { 0 };
    // A union's fields all start at offset zero (PA27).
    let at_zero = (repr.transparent || a.is_union) as u8;
    if !a.is_enum {
        let group = match out.compact && placed(types, adts, ty) {
            true => {
                let fields: Vec<TyId> = adts.variant_fields(a.first).iter().map(|f| f.ty).collect();
                let index = |def: u32| adts.of_def.get(&def).copied();
                let tailed = match types.kind(a.ty) {
                    TyKind::Adt { def, .. } => {
                        compactlayout::may_be_unsized(types, adts, &index, def)
                    }
                    _ => None,
                };
                let order = match tailed {
                    Some(false) => Order::Struct,
                    _ => Order::Tailed,
                };
                Group::placed(types, out, ty, &fields, order)
            }
            false => {
                let mut group = Group::new(0, repr.packed);
                for f in adts.variant_fields(a.first) {
                    // A slice tail aligns as its element (PA18 struct
                    // unsizing), a storage child of the aggregate and so
                    // laid out first.
                    if let TyKind::Slice(elem) = types.kind(f.ty) {
                        group.align_to(out.layouts[elem as usize].align);
                    }
                    group.field(out, f.ty, at_zero);
                }
                group
            }
        };
        let mut layout = group.finish(first, repr.align.max(vector_align(types, adts, out, adt)));
        layout.flags |= explicit;
        // A union is inhabited whatever its fields (rustc never treats
        // one as uninhabited) and destroys none of them: only its own
        // destructor runs.
        if a.is_union {
            layout.flags = (layout.flags & !NEEDS_DROP) | INHABITED | explicit;
        }
        // `ManuallyDrop<T>` never destroys its value (PA26); `AtomicU32`
        // (PA28) and a source core's `UnsafeCell<T>` (PA32) are
        // interior-mutable.
        if let TyKind::Adt { def, .. } = types.kind(a.ty) {
            if def == adts.manually_drop {
                layout.flags &= !NEEDS_DROP;
            }
            if def == k.library.atomic_u32 || def == adts.unsafe_cell && def != NONE {
                layout.flags |= INTERIOR;
            }
        }
        // An unsized struct keeps its field offsets and alignment: a
        // place reached through a wide reference projects its fields.
        if layout.flags & UNSIZED != 0 {
            layout = Layout {
                flags: UNSIZED,
                size: 0,
                ..layout
            };
        }
        return Ok(layout);
    }
    if a.count == 0 {
        return Ok(Layout {
            size: 0,
            align: repr.align.max(1),
            flags: explicit,
            offsets: first,
            kind: LayoutKind::Aggregate,
            ..Layout::PENDING
        });
    }
    if out.compact && placed(types, adts, ty) {
        return Ok(compact_enum(types, adts, out, (ty, adt), explicit));
    }
    if out.source
        && !out.compact
        && let Some(layout) = source_pair(adts, out, (ty, adt), explicit)
    {
        return Ok(layout);
    }
    if let Some(layout) = null_carrier(types, adts, k, out, (ty, adt)) {
        return Ok(layout);
    }
    let tag = enum_tag(adts, adt);
    let (tag_size, tag_ty) = match tag {
        Some(int) => {
            let t = ty::int_ty(int);
            (prim_size(t), t)
        }
        None => (0, NONE),
    };
    // A C enum's payload union starts after the tag at the largest payload
    // alignment.
    let start = if repr.c {
        let mut payload_align = 1;
        for v in variants.clone() {
            for f in adts.variant_fields(v) {
                payload_align = payload_align.max(out.layouts[f.ty as usize].align);
            }
        }
        round_up(tag_size, payload_align)
    } else {
        tag_size
    };
    let mut size = 0;
    let mut align = repr.align.max(tag_size as u32).max(1);
    let mut flags = explicit;
    for v in variants {
        let mut group = Group::new(start, 0);
        for f in adts.variant_fields(v) {
            group.field(out, f.ty, at_zero);
        }
        size = size.max(group.end);
        align = align.max(group.align);
        flags |= group.flags;
    }
    Ok(Layout {
        size: round_up(size, align),
        align,
        flags,
        tag: tag_ty,
        tag_offset: 0,
        offsets: first,
        kind: LayoutKind::Aggregate,
    })
}

/// The nullable pointer carrier of a library `Option` whose payload is a
/// thin reference or a function pointer (PA30, as the reference lays
/// out `Option<extern "C" fn()>`): one pointer, the payload at offset 0
/// and null for `None` (pa26 `generic-storage`). A wide reference
/// (`Option<&str>`, pa26 `environment`) keeps the default tagged layout;
/// no general niche selection is implied.
fn null_carrier(
    types: &Types,
    adts: &Adts,
    k: &crate::names::Crate,
    out: &mut Layouts,
    (ty, adt): (TyId, u32),
) -> Option<Layout> {
    let a = adts.adts[adt as usize];
    let TyKind::Adt { def, .. } = types.kind(a.ty) else {
        return None;
    };
    if def != k.library.option_enum || a.count != 2 {
        return None;
    }
    let [field] = adts.variant_fields(a.first + 1) else {
        return None;
    };
    let payload = out.layouts[field.ty as usize];
    if !matches!(
        types.kind(field.ty),
        TyKind::Reference { .. } | TyKind::Function { .. }
    ) || payload.size != 8
    {
        return None;
    }
    let first = out.offsets.len() as u32;
    out.offsets.push(0);
    out.units.insert(
        ty,
        Carrier {
            payload: 1,
            start: 0,
            others: 1,
        },
    );
    Some(Layout {
        size: 8,
        align: 8,
        flags: INHABITED | NULL_CARRIER | payload.flags & REFERENCES,
        tag: field.ty,
        tag_offset: 0,
        offsets: first,
        kind: LayoutKind::Aggregate,
    })
}

/// The niche of `ty` under the source model, its layout complete: a
/// `bool`'s, a thin reference's or function pointer's, a pattern
/// type's, or a transparent struct's one nontrivial field's (an enum
/// records its own in [`source_pair`]).
fn niche_of(types: &Types, adts: &Adts, out: &Layouts, ty: TyId) -> Option<Niche> {
    if out.compact {
        return compact_niche(types, adts, out, ty);
    }
    let pointer = |tag: TyId| Niche {
        offset: 0,
        width: 8,
        kind: NicheKind::NonZero,
        used: 0,
        tag,
    };
    match types.kind(ty) {
        TyKind::Prim(_) if ty == ty::BOOL => Some(Niche {
            offset: 0,
            width: 1,
            kind: NicheKind::Bool,
            used: 0,
            tag: ty::U8,
        }),
        TyKind::Reference { referent, .. } if types.is_thin(referent) => Some(pointer(ty)),
        TyKind::Function { .. } => Some(pointer(ty)),
        // A wide `!null` pointer's niche is its data word.
        TyKind::Pattern { base, pat } if pat == ty::NOT_NULL => {
            Some(pointer(if out.layouts[base as usize].size == 8 {
                base
            } else {
                ty::USIZE
            }))
        }
        TyKind::Pattern { base, pat } => {
            let width = out.layouts[base as usize].size as u8;
            let kind = range_niche(types.pattern_ranges(pat), width)?;
            Some(Niche {
                offset: 0,
                width,
                kind,
                used: 0,
                tag: base,
            })
        }
        TyKind::Adt { .. } => {
            let a = &adts.adts[adts.of_ty(types, ty)? as usize];
            if !a.repr.transparent || a.is_enum || a.is_union {
                return None;
            }
            let fields = adts.variant_fields(a.first);
            let at = fields.iter().position(|f| {
                let l = out.layouts[f.ty as usize];
                l.size != 0 || l.align > 1
            })?;
            let niche = *out.niches.get(&fields[at].ty)?;
            let offset = out.offset(ty, at as u32) as u32;
            Some(Niche {
                offset: niche.offset + offset,
                ..niche
            })
        }
        _ => None,
    }
}

/// Whether the compact model places the parts of `ty` and records its
/// niche: a tuple, a closure's environment or an aggregate of default
/// representation.
fn placed(types: &Types, adts: &Adts, ty: TyId) -> bool {
    match types.kind(ty) {
        TyKind::Tuple(_) | TyKind::Closure { .. } => true,
        TyKind::Adt { .. } => adts.of_ty(types, ty).is_some_and(|a| {
            let a = &adts.adts[a as usize];
            a.repr.is_default() && !a.is_union
        }),
        _ => false,
    }
}

/// Field type `ty`'s storage for the compact model; a slice's is its
/// element's alignment.
fn part(types: &Types, out: &Layouts, ty: TyId) -> Part {
    let layout = &out.layouts[ty as usize];
    let align = match types.kind(ty) {
        TyKind::Slice(elem) => out.layouts[elem as usize].align,
        _ => layout.align,
    };
    Part {
        size: layout.size,
        align: u64::from(align.max(1)),
        niche: out.niches.get(&ty).copied(),
        never: layout.size == 0 && layout.flags & (INHABITED | UNSIZED) == 0,
    }
}

/// The niche of `ty` in the compact model: a scalar's, a stated
/// layout's field's or tag's, or what its placement recorded.
fn compact_niche(types: &Types, adts: &Adts, out: &Layouts, ty: TyId) -> Option<Niche> {
    let scalar = |width: u8, kind: NicheKind, tag: TyId| {
        Some(Niche {
            offset: 0,
            width,
            kind: kind.compact(width)?,
            used: 0,
            tag,
        })
    };
    // A wide pointer's niche is its data word.
    let pointer = |pointer: TyId| match out.layouts[pointer as usize].size {
        8 => scalar(8, NicheKind::NonZero, pointer),
        _ => scalar(8, NicheKind::NonZero, ty::USIZE),
    };
    match types.kind(ty) {
        TyKind::Prim(_) if ty == ty::BOOL => scalar(1, NicheKind::Bool, ty::U8),
        TyKind::Prim(_) if ty == ty::CHAR => scalar(4, compactlayout::CHAR, ty::U32),
        TyKind::Reference { .. } | TyKind::Function { .. } => pointer(ty),
        TyKind::Pattern { base, pat } if pat == ty::NOT_NULL => pointer(base),
        TyKind::Pattern { base, pat } => {
            let width = out.layouts[base as usize].size as u8;
            scalar(width, range_niche(types.pattern_ranges(pat), width)?, base)
        }
        // An array offers its first element's.
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } if len_lo | len_hi != 0 => out.niches.get(&elem).copied(),
        _ if placed(types, adts, ty) => out.niches.get(&ty).copied(),
        TyKind::Adt { def, .. } => {
            let adt = adts.of_ty(types, ty)?;
            let a = &adts.adts[adt as usize];
            if a.is_enum {
                let int = enum_tag(adts, adt)?;
                return compactlayout::tag_niche(int, adts.discr_range(adt)?);
            }
            if a.is_union || a.repr.simd || a.repr.packed != 0 || def == adts.unsafe_cell {
                return None;
            }
            let mut best = None;
            for (at, f) in adts.variant_fields(a.first).iter().enumerate() {
                let niche = out.niches.get(&f.ty).copied();
                let niche = niche.and_then(|n| n.at(out.offset(ty, at as u32)));
                best = compactlayout::larger(best, niche);
            }
            best
        }
        _ => None,
    }
}

/// The compact layout of default-representation enum `ty`, which has a
/// variant.
fn compact_enum(
    types: &Types,
    adts: &Adts,
    out: &mut Layouts,
    (ty, adt): (TyId, u32),
    explicit: u8,
) -> Layout {
    let a = adts.adts[adt as usize];
    let first = out.offsets.len() as u32;
    out.units.remove(&ty);
    if a.count == 1 {
        let fields: Vec<TyId> = adts.variant_fields(a.first).iter().map(|f| f.ty).collect();
        let group = Group::placed(types, out, ty, &fields, Order::Struct);
        let layout = group.finish(first, a.repr.align);
        return Layout {
            flags: layout.flags | explicit,
            ..layout
        };
    }
    let mut variants = Vec::with_capacity(a.count as usize);
    let mut flags = explicit;
    for v in a.first..a.first + a.count {
        let fields = adts.variant_fields(v);
        let mut group = Group::new(0, 0);
        for f in fields {
            group.hold(out.layouts[f.ty as usize].flags);
        }
        flags |= group.flags;
        variants.push(fields.iter().map(|f| part(types, out, f.ty)).collect());
    }
    let range = adts.discr_range(adt).unwrap_or((0, i128::from(i64::MAX)));
    let e = compactlayout::enumerate(&variants, range, u64::from(a.repr.align.max(1)));
    out.offsets.extend_from_slice(&e.offsets);
    out.set_niche(ty, e.niche);
    let (tag, tag_offset) = match e.tag {
        Tag::Discriminant(int) => (ty::int_ty(int), 0),
        // A niche of no bytes: whatever it holds is the payload's.
        Tag::Sole(v) => {
            out.units.insert(ty, Carrier::sole(v));
            flags |= NULL_CARRIER;
            (ty::UNIT, 0)
        }
        Tag::Niche(niche, carrier) => {
            out.units.insert(ty, carrier);
            flags |= NULL_CARRIER;
            (niche.tag, niche.offset)
        }
    };
    Layout {
        size: e.size,
        align: u32::try_from(e.align).unwrap_or(1 << 29),
        flags,
        tag,
        tag_offset,
        offsets: first,
        kind: LayoutKind::Aggregate,
    }
}

/// A source crate's default-representation enum of two variants, one
/// without fields (or with one zero-sized field) and one with exactly
/// one (PA32): over the payload's next niche value, else with a `u8` tag
/// first when the field-less variant has no field; `None` for the
/// course's layout.
fn source_pair(
    adts: &Adts,
    out: &mut Layouts,
    (ty, adt): (TyId, u32),
    explicit: u8,
) -> Option<Layout> {
    let a = adts.adts[adt as usize];
    if a.count != 2
        || a.repr.int.is_some()
        || a.repr.c
        || a.repr.align != 0
        || a.repr.packed != 0
        || a.is_union
    {
        return None;
    }
    let (v0, v1) = (a.first, a.first + 1);
    let count = |v: u32| adts.variants[v as usize].count;
    let zero_sized = |v: u32| {
        adts.variant_fields(v)
            .first()
            .is_some_and(|f| out.layouts[f.ty as usize].size == 0)
    };
    let (payload, held) = match (count(v0), count(v1)) {
        (0, 1) => (v1, false),
        (1, 0) => (v0, false),
        (1, 1) if zero_sized(v0) => (v1, true),
        (1, 1) if zero_sized(v1) => (v0, true),
        _ => return None,
    };
    let field = adts.variant_fields(payload)[0].ty;
    let p = out.layouts[field as usize];
    if p.flags & UNSIZED != 0 {
        return None;
    }
    let first = out.offsets.len() as u32;
    let niche = out
        .niches
        .get(&field)
        .copied()
        .and_then(|n| Some((n, n.value()?)));
    if niche.is_none() && held {
        return None;
    }
    // Every field at zero over a niche; after a byte tag otherwise.
    let start = u64::from(niche.is_none());
    let (mut end, mut align, mut flags) = (start, 1, explicit);
    for v in [v0, v1] {
        let mut group = Group::new(start, 0);
        for f in adts.variant_fields(v) {
            group.field(out, f.ty, 0);
        }
        end = end.max(group.end);
        align = align.max(group.align);
        flags |= group.flags;
    }
    Some(match niche {
        Some((niche, value)) => {
            out.units.insert(
                ty,
                Carrier {
                    payload: payload - a.first,
                    start: value,
                    others: 1,
                },
            );
            out.niches.insert(
                ty,
                Niche {
                    used: niche.used + 1,
                    ..niche
                },
            );
            Layout {
                size: p.size,
                align: p.align.max(1),
                flags: flags | NULL_CARRIER,
                tag: niche.tag,
                tag_offset: niche.offset,
                offsets: first,
                kind: LayoutKind::Aggregate,
            }
        }
        None => Layout {
            size: round_up(end, align),
            align,
            flags,
            tag: ty::U8,
            tag_offset: 0,
            offsets: first,
            kind: LayoutKind::Aggregate,
        },
    })
}

/// The physical tag of an enum with at least one variant: none for a
/// single default-representation variant, `i64` for the default
/// representation, the integer representation, or for C the smallest
/// integer at least as wide as `i32` holding every discriminant.
pub fn enum_tag(adts: &Adts, adt: u32) -> Option<IntTy> {
    let a = &adts.adts[adt as usize];
    if let Some(int) = a.repr.int {
        return Some(int);
    }
    if a.repr.c {
        let values = (a.first..a.first + a.count).map(|v| adts.discrs[v as usize] as u64 as i64);
        let (lo, hi) = values.fold((0i64, 0i64), |(lo, hi), v| (lo.min(v), hi.max(v)));
        return Some(if lo < 0 {
            if lo >= i64::from(i32::MIN) && hi <= i64::from(i32::MAX) {
                IntTy::I32
            } else {
                IntTy::I64
            }
        } else if hi as u64 <= u64::from(u32::MAX) {
            IntTy::U32
        } else {
            IntTy::U64
        });
    }
    if a.count == 1 || a.repr.transparent {
        return None;
    }
    Some(IntTy::I64)
}

const PACKED_CONSTANT: &str = "constant reference to packed storage is unaligned";
const PACKED_REFERENCE: &str = "reference to an unaligned packed field";

/// A reference formed at node `node` of `file` that may address packed
/// storage (PA16): a borrow or autoref of field or element place `place`,
/// or (PA27) a by-reference pattern binding of a place selected from
/// scrutinee place `place` ([`NONE`] past a dereference or without one)
/// through fields packed at most `pattern` (`0`: none).
#[derive(Clone, Copy, Debug)]
pub struct PlaceBorrow {
    pub file: u32,
    pub node: u32,
    pub place: u32,
    /// Whether an unaligned one reports as a reference rather than as a
    /// constant's ([`super::body::Body::packed_reference_site`]).
    pub function: bool,
    pub binding: bool,
    pub pattern: u32,
}

impl super::Cx<'_> {
    /// Rejects each borrow of a place that needs more alignment than the
    /// packing it lies in (rustc's `is_disaligned`): the smallest packing
    /// of the aggregates the place selects fields from after its last
    /// dereference, against the borrowed type's alignment. Every body is
    /// checked, unused functions and unevaluated branches included.
    pub fn check_packed_borrows(&self, layouts: &Layouts) -> TResult<()> {
        for b in &self.place_borrows {
            let (file, function) = (b.file, b.function);
            let mut pack = (b.place != NONE)
                .then(|| self.place_packing(file, NodeId::from_index(b.place)))
                .flatten();
            if b.pattern != 0 {
                pack = Some(pack.map_or(b.pattern, |p| p.min(b.pattern)));
            }
            let Some(pack) = pack else {
                continue;
            };
            let types = &self.out.types;
            // A binding's type is the place it borrows.
            let at = if b.binding { b.node } else { b.place };
            let ty = self.out.node_types[file as usize][at as usize];
            if ty == NONE {
                continue;
            }
            let align = match types.kind(ty) {
                TyKind::Slice(elem) => layouts.get(elem).align,
                _ if ty == ty::STR => 1,
                _ => layouts.get(ty).align,
            };
            if align > pack {
                let message = if function {
                    PACKED_REFERENCE
                } else {
                    PACKED_CONSTANT
                };
                return Err(self.error(file, NodeId::from_index(b.node), message));
            }
        }
        Ok(())
    }

    /// The smallest packing of the aggregates `place` selects fields
    /// from, up to its first dereference (an automatic one included).
    fn place_packing(&self, file: u32, mut place: NodeId) -> Option<u32> {
        use crate::syntax::Kind;
        let ast = &self.k.files[file as usize].ast;
        let types = &self.out.types;
        let mut pack: Option<u32> = None;
        loop {
            let (value, field) = match ast.node(place).kind {
                Kind::Group(inner) => {
                    place = inner;
                    continue;
                }
                Kind::Field { value, .. } => (value, true),
                Kind::Index { value, .. } => (value, false),
                _ => return pack,
            };
            let mut base = self.out.node_types[file as usize][value.index() as usize];
            if base == NONE {
                return pack;
            }
            let mut deref = false;
            while let TyKind::Reference { referent, .. } = types.kind(base) {
                base = referent;
                deref = true;
            }
            if field && let Some(adt) = self.out.records.of_ty(types, base) {
                let packed = self.out.records.adts[adt as usize].repr.packed;
                if packed != 0 {
                    pack = Some(pack.map_or(packed, |p| p.min(packed)));
                }
            }
            if deref {
                return pack;
            }
            place = value;
        }
    }
}

/// Whether the value of expression `root` (a file and node) may hold
/// interior-mutable storage (PA28, rustc's value-based `HasMutInterior`):
/// its type's interior mutability, narrowed through groups, tuples,
/// arrays, repeats, struct literals and constructor calls to their
/// operands, and through a free constant's name to its initializer
/// (rustc's `mir_const_qualif`: `&C` for `const C: Option<AtomicU32> =
/// None` holds none), and through a block of plain bindings to its tail
/// (`{ let x = None; x }`, [`plain_bindings`]). A unit variant or unit constructor, or a
/// zero-length array, holds none; an `AtomicU32` holds some however it is
/// built. `ty_of` and `def_of` read the typing's node types and value
/// references by file and node. `memo` keeps each constant's answer
/// across calls: a walk that leaves a constant's initializer without
/// finding storage records `false`, one that finds it `true` for each
/// constant it is inside (a chain of `n` constants named `u` times walks
/// `n + u` nodes, PA28 audit `audit170/perf/genchain.py`).
pub fn value_interior(
    k: &crate::names::Crate,
    (layouts, types): (&Layouts, &Types),
    root: (u32, NodeId),
    (ty_of, def_of): NodeFacts<'_>,
    memo: &mut crate::names::FxMap<u32, bool>,
) -> bool {
    use crate::names::{DefKind, ScopeKind};
    use crate::syntax::{ItemKind, Kind};
    let ctor = |file: u32, mut n: NodeId| {
        let ast = &k.files[file as usize].ast;
        while let Kind::Group(inner) = ast.node(n).kind {
            n = inner;
        }
        def_of(file, n).is_some_and(|d| {
            matches!(
                k.defs[d as usize].kind,
                DefKind::Constructor | DefKind::Variant
            ) || k.library_new(d)
        })
    };
    // A free constant's initializer.
    let initializer = |def: u32| {
        let d = k.defs[def as usize];
        if d.kind != DefKind::Const
            || d.file == NONE
            || !matches!(
                k.scopes[d.scope as usize].kind,
                ScopeKind::Module | ScopeKind::Block
            )
        {
            return None;
        }
        let ast = &k.files[d.file as usize].ast;
        match ast.node(NodeId::from_index(d.node)).kind {
            Kind::Item(id) => match ast.item(id).kind {
                ItemKind::Const {
                    value: Some(value), ..
                } => Some((d.file, value)),
                _ => None,
            },
            _ => None,
        }
    };
    // Nodes to check, and `(NONE, def)` marking the end of constant
    // `def`'s initializer: every marker below a node is a constant the
    // node is inside.
    let mut stack = vec![root];
    // The bindings of the plain blocks walked: file, pattern, value.
    let mut bound: Vec<(u32, NodeId, NodeId)> = Vec::new();
    let found = |stack: &[(u32, NodeId)], memo: &mut crate::names::FxMap<u32, bool>| {
        for &(file, def) in stack {
            if file == NONE {
                memo.insert(def.index(), true);
            }
        }
        true
    };
    while let Some((file, node)) = stack.pop() {
        if file == NONE {
            memo.insert(node.index(), false);
            continue;
        }
        let t = ty_of(file, node);
        if t == NONE {
            return found(&stack, memo);
        }
        match types.kind(t) {
            _ if !layouts.get(t).interior_mutable() => continue,
            TyKind::Array {
                len_lo: 0,
                len_hi: 0,
                ..
            } => continue,
            TyKind::Adt { def, .. } if def == k.library.atomic_u32 => return found(&stack, memo),
            _ => {}
        }
        let ast = &k.files[file as usize].ast;
        let list = |list| {
            ast.list(list)
                .iter()
                .map(move |&raw| (file, NodeId::from_index(raw)))
        };
        match ast.node(node).kind {
            Kind::Group(inner) => stack.push((file, inner)),
            Kind::Name | Kind::Path { .. } if ctor(file, node) => {}
            Kind::Name
                if let Some(d) = def_of(file, node).map(|d| k.defs[d as usize])
                    && let Some(&(.., value)) = bound
                        .iter()
                        .find(|&&(f, pat, _)| (f, pat.index()) == (d.file, d.node)) =>
            {
                stack.push((file, value));
            }
            Kind::Block {
                tail: Some(tail), ..
            } if plain_bindings(ast, node, &ctor, (file, &mut bound)) => stack.push((file, tail)),
            Kind::Name | Kind::Path { .. } => {
                match def_of(file, node).and_then(|d| Some((d, initializer(d)?))) {
                    // A constant being checked (a cycle, rustc E0391) adds
                    // nothing.
                    Some((def, value)) => match memo.get(&def) {
                        Some(true) => return found(&stack, memo),
                        Some(false) => {}
                        None => {
                            memo.insert(def, false);
                            stack.push((NONE, NodeId::from_index(def)));
                            stack.push(value);
                        }
                    },
                    None => return found(&stack, memo),
                }
            }
            Kind::Call { callee, args } if ctor(file, callee) => stack.extend(list(args)),
            Kind::Tuple(items) | Kind::Array(items) => stack.extend(list(items)),
            Kind::Repeat { value, .. } => stack.push((file, value)),
            Kind::Struct { fields, base, .. } => {
                for (_, field) in list(fields) {
                    match ast.node(field).kind {
                        Kind::FieldInit { value, .. } => stack.push((file, value)),
                        _ => return found(&stack, memo),
                    }
                }
                stack.extend(base.map(|b| (file, b)));
            }
            _ => return found(&stack, memo),
        }
    }
    false
}

/// Whether block `node` is plain bindings and a tail (`{ let x = None; x
/// }`) built of names, literals, constructors, tuples and arrays alone:
/// a binding is neither assigned nor borrowed, so a use of it is its
/// initializer's value. Its bindings join `bound`.
fn plain_bindings(
    ast: &crate::syntax::Ast,
    node: NodeId,
    ctor: &dyn Fn(u32, NodeId) -> bool,
    (file, bound): (u32, &mut Vec<(u32, NodeId, NodeId)>),
) -> bool {
    use crate::syntax::Kind;
    let Kind::Block {
        stmts,
        tail: Some(tail),
        ..
    } = ast.node(node).kind
    else {
        return false;
    };
    let mut values = vec![tail];
    for &stmt in ast.list(stmts) {
        let Kind::Let(id) = ast.node(NodeId::from_index(stmt)).kind else {
            return false;
        };
        let stmt = ast.let_stmt(id);
        let (Some(value), None) = (stmt.init, stmt.els) else {
            return false;
        };
        let Kind::Binding {
            mutable: false,
            by_ref: false,
            sub: None,
            ..
        } = ast.node(stmt.pat).kind
        else {
            return false;
        };
        bound.push((file, stmt.pat, value));
        values.push(value);
    }
    while let Some(value) = values.pop() {
        let items = match ast.node(value).kind {
            Kind::Literal(_) | Kind::Name | Kind::Path { .. } => continue,
            Kind::Group(inner) => {
                values.push(inner);
                continue;
            }
            Kind::Call { callee, args } if ctor(file, callee) => args,
            Kind::Tuple(items) | Kind::Array(items) => items,
            _ => return false,
        };
        values.extend(ast.list(items).iter().map(|&n| NodeId::from_index(n)));
    }
    true
}
