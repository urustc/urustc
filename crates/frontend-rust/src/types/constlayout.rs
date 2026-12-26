//! Constant layouts and byte images of the typer's constant machine:
//! `size_of`, `align_of` and `transmute` over machine types
//! ([`super::consttype::MTy`]).
//!
//! The reference's constant layouts are the course's: fields in source
//! order at their aligned offsets, a transparent aggregate's at zero, a
//! default enum's `i64` tag (an integer representation's tag) first in
//! every variant, one variant untagged; except the nullable shape: a
//! default-representation enum of two variants, one without fields and
//! one with exactly one, is
//!
//! - its payload with the field-less variant at the payload's next niche
//!   value, when the payload is a scalar with one: `bool` (2, then 255
//!   down), a thin reference or function pointer, a `!null` pattern or
//!   a range pattern excluding just zero (0, once), a range pattern `0..=N`
//!   (the base's maximum down); a transparent aggregate's or a nullable
//!   one's niche passes through, no other aggregate's does (`char` has
//!   none). Another range pattern is "scalar pattern enum niches require
//!   their complete ABI profile", at the crate root;
//! - otherwise a byte tag (the variant's discriminant) at zero and the
//!   payload at its alignment.
//!
//! A whole graph's are the compact model's ([`super::compactlayout`]), as
//! its runtime layouts are.
//!
//! An image is the value's bytes with each byte's state: uninitialized
//! (padding, an absent payload), a number, or part of a pointer, whose
//! value the image keeps. Reads fault as the reference's: uninitialized
//! bytes, pointer bytes read as a number, an invalid `bool`, `char` or
//! discriminant, a value outside its pattern type, a reference from a
//! number.

use super::compactlayout::{self, Order, Part, Tag};
use super::consttype::MTy;
use super::discr::{Eval, NOT_CONSTANT, Stop, Value};
use super::layout::Niche;
use super::niche::{NicheKind, range_niche, width_mask};
use super::ty::{self, List, NOT_NULL, TyId, TyKind};
use crate::configuration::Platform;
use crate::literal::{FloatTy, IntTy};
use crate::names::NONE;

pub(super) const UNINIT: &str = "constant union scalar read uses uninitialized bytes";
pub(super) const INVALID_BOOL: &str = "constant union scalar read has invalid bool representation";
pub(super) const INVALID_CHAR: &str = "constant union scalar read has invalid char representation";
pub(super) const INVALID_DISCR: &str = "constant enum read has an invalid discriminant";
pub(super) const PATTERN_RANGE: &str = "value is outside its scalar pattern range";
pub(super) const DANGLING: &str = "constant reference is dangling without allocation provenance";
pub(super) const SYMBOLIC: &str =
    "constant scalar read cannot turn symbolic pointer bytes into a number";
/// A layout's error, reported at the crate root.
pub(super) const NICHE_PROFILE: &str =
    "scalar pattern enum niches require their complete ABI profile";

/// The deepest type nesting a layout walks.
const LAYOUT_DEPTH: u32 = 64;

/// A layout's or an image's failure: a message, or the solver's stop
/// (a discriminant it solves first).
pub(super) enum LErr {
    Fail(&'static str),
    Stop(Stop),
}

impl From<&'static str> for LErr {
    fn from(message: &'static str) -> LErr {
        LErr::Fail(message)
    }
}

type LResult<T> = Result<T, LErr>;

/// A type's constant layout.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lay {
    pub size: u64,
    pub align: u64,
    niche: Option<Niche>,
}

impl Lay {
    fn plain(size: u64, align: u64) -> Lay {
        Lay {
            size,
            align,
            niche: None,
        }
    }
}

/// The niche of a `width`-byte scalar (whose type a constant's bytes do
/// not need).
fn niche(width: u8, kind: NicheKind) -> Niche {
    Niche {
        offset: 0,
        width,
        kind,
        used: 0,
        tag: NONE,
    }
}

fn round_up(value: u64, align: u64) -> u64 {
    value.div_ceil(align.max(1)) * align.max(1)
}

/// How an enum's variants are laid out.
#[derive(Clone)]
enum Form {
    /// The compact model's (its fields' offsets are over all variants).
    Compact(compactlayout::Enum),
    Empty,
    /// One variant, untagged.
    Single(u32),
    /// The nullable shape over its payload's niche: `unit` is `value`.
    /// (`lay` is the payload's layout, laid out once: nested nullable
    /// enums stay linear.)
    Niche {
        unit: u32,
        payload: u32,
        field: MTy,
        lay: Lay,
        niche: Niche,
        value: u128,
    },
    /// The nullable shape with a byte tag at zero, the payload at
    /// `offset`.
    Byte {
        unit: u32,
        payload: u32,
        field: MTy,
        lay: Lay,
        offset: u64,
    },
    /// The course's tag first, every variant's fields from `start`.
    Tagged {
        tag: IntTy,
        start: u64,
    },
}

/// How a run of fields is placed.
#[derive(Clone, Copy, Debug)]
enum Placing {
    /// In declaration order from `start`, aligned to at most `packed`
    /// unless it is 0; at zero when `transparent`.
    Run {
        start: u64,
        packed: u64,
        transparent: bool,
    },
    /// As the compact model places them.
    Compact(Order),
}

impl Placing {
    /// A tuple's.
    fn product(compact: bool) -> Placing {
        match compact {
            true => Placing::Compact(Order::Struct),
            false => Placing::from(0),
        }
    }
}

impl From<u64> for Placing {
    fn from(start: u64) -> Placing {
        Placing::Run {
            start,
            packed: 0,
            transparent: false,
        }
    }
}

/// One run of fields: their offsets, its end, alignment and niche (a
/// transparent run's one nontrivial field's; in the compact model the
/// largest).
struct Group {
    offsets: Vec<u64>,
    end: u64,
    align: u64,
    niche: Option<Niche>,
}

/// A value's bytes, each uninitialized (0), a number (1) or part of a
/// pointer (2), whose values are kept by offset.
pub(super) struct Image {
    bytes: Vec<u8>,
    state: Vec<u8>,
    pointers: Vec<(u64, Value)>,
    /// The bytes of a pointer.
    word: usize,
}

impl Image {
    pub(super) fn new(size: u64, on: Platform) -> Image {
        Image {
            bytes: vec![0; size as usize],
            state: vec![0; size as usize],
            pointers: Vec::new(),
            word: on.word() as usize,
        }
    }

    pub(super) fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    /// Plain initialized bytes `at..at + len` (none uninitialized or symbolic).
    pub(super) fn raw_bytes(&self, at: u64, len: u64) -> Option<&[u8]> {
        let start = usize::try_from(at).ok()?;
        let end = start.checked_add(usize::try_from(len).ok()?)?;
        let states = self.state.get(start..end)?;
        if states.iter().any(|&s| s != 1) {
            return None;
        }
        self.bytes.get(start..end)
    }

    /// Sets the `len` bytes from `at` to `byte` (`write_bytes`).
    pub(super) fn fill(&mut self, at: u64, len: u64, byte: u8) {
        let range = at as usize..(at + len) as usize;
        self.bytes[range.clone()].fill(byte);
        self.state[range].fill(1);
    }

    fn write(&mut self, at: u64, bits: u128, width: u64) {
        let at = at as usize;
        let width = width as usize;
        self.bytes[at..at + width].copy_from_slice(&bits.to_le_bytes()[..width]);
        self.state[at..at + width].fill(1);
    }

    fn write_pointer(&mut self, at: u64, value: Value) {
        let at_ = at as usize;
        self.state[at_..at_ + self.word].fill(2);
        self.pointers.push((at, value));
    }

    /// The number in `width` bytes at `at`.
    fn read(&self, at: u64, width: u64) -> Result<u128, &'static str> {
        let range = at as usize..(at + width) as usize;
        if self.state[range.clone()].contains(&0) {
            return Err(UNINIT);
        }
        if self.state[range.clone()].contains(&2) {
            return Err(SYMBOLIC);
        }
        let mut word = [0u8; 16];
        word[..width as usize].copy_from_slice(&self.bytes[range]);
        Ok(u128::from_le_bytes(word))
    }

    /// The pointer at `at`: `Ok(None)` for a number there.
    fn read_pointer(&self, at: u64) -> Result<Option<Value>, &'static str> {
        let range = at as usize..at as usize + self.word;
        if self.state[range.clone()].contains(&0) {
            return Err(UNINIT);
        }
        if self.state[range].iter().all(|&s| s == 1) {
            return Ok(None);
        }
        match self
            .pointers
            .iter()
            .rev()
            .find(|&&(offset, _)| offset == at)
        {
            Some(&(_, value)) => Ok(Some(value)),
            None => Err(SYMBOLIC),
        }
    }
}

impl Eval<'_, '_> {
    /// The bytes of a pointer.
    fn word(&self) -> u64 {
        self.cx.platform().word()
    }

    /// The constant layout of `m`.
    pub(super) fn layout(&self, m: MTy, depth: u32) -> LResult<Lay> {
        self.walk(|| self.layout_in(m, depth))
    }

    /// Runs one layout walk: it releases the environments the walk
    /// pushes, and remembers the layouts under environments that outlive
    /// it (a generic frame's) for the walk's duration only.
    fn walk<R>(&self, run: impl FnOnce() -> R) -> R {
        let mark = self.env_mark();
        let floor = std::mem::replace(&mut self.machine.borrow_mut().layout_floor, mark.envs());
        let result = run();
        let mut machine = self.machine.borrow_mut();
        machine.envs.release(mark);
        machine.layout_floor = floor;
        match floor {
            0 => machine.scoped_layouts.clear(),
            floor => machine.scoped_layouts.retain(|&(_, env), _| env < floor),
        }
        result
    }

    /// A type is laid out once per evaluation outside any environment,
    /// once per walk under one that outlives the walk (`P<P<..P<T>..>>`
    /// with `struct P<T>(T, T)` is linear in its depth, not in its
    /// 2^depth leaves).
    fn layout_in(&self, m: MTy, depth: u32) -> LResult<Lay> {
        if depth > LAYOUT_DEPTH {
            return Err(NOT_CONSTANT.into());
        }
        let m = self.resolve(m).ok_or(NOT_CONSTANT)?;
        let (closed, scoped) = {
            let machine = self.machine.borrow();
            let lay = match m.env {
                NONE => machine.layouts.get(&m.ty),
                env => machine.scoped_layouts.get(&(m.ty, env)),
            };
            if let Some(&lay) = lay {
                return Ok(lay);
            }
            (m.env == NONE, m.env < machine.layout_floor)
        };
        let lay = self.layout_of(m, depth)?;
        let mut machine = self.machine.borrow_mut();
        if closed {
            machine.layouts.insert(m.ty, lay);
        } else if scoped {
            machine.scoped_layouts.insert((m.ty, m.env), lay);
        }
        Ok(lay)
    }

    /// Whether the layouts are the compact model's.
    fn compact(&self) -> bool {
        compactlayout::applies(self.cx.k)
    }

    /// The layout of resolved type `m`.
    fn layout_of(&self, m: MTy, depth: u32) -> LResult<Lay> {
        let lay = self.stated_layout(m, depth)?;
        if !self.compact() {
            return Ok(lay);
        }
        // Every niche of the compact model is a run of values.
        let niche = lay.niche.and_then(|n| {
            let kind = n.kind.compact(n.width)?;
            Some(Niche { kind, ..n })
        });
        Ok(Lay { niche, ..lay })
    }

    fn stated_layout(&self, m: MTy, depth: u32) -> LResult<Lay> {
        let types = &self.cx.out.types;
        let env = m.env;
        Ok(match types.kind(m.ty) {
            TyKind::Never => Lay::plain(0, 1),
            TyKind::Prim(_) if m.ty == ty::STR => return Err(NOT_CONSTANT.into()),
            TyKind::Prim(_) => {
                let size = prim_size(m.ty, self.cx.platform());
                let niche = match m.ty {
                    ty::BOOL => Some(niche(1, NicheKind::Bool)),
                    ty::CHAR if self.compact() => Some(niche(4, compactlayout::CHAR)),
                    _ => None,
                };
                Lay {
                    size,
                    align: size,
                    niche,
                }
            }
            TyKind::Tuple(list) => {
                let fields: Vec<MTy> = types.list(list).iter().map(|&ty| MTy { ty, env }).collect();
                let group = self.group(&fields, Placing::product(self.compact()), depth)?;
                Lay {
                    size: round_up(group.end, group.align),
                    align: group.align,
                    niche: group.niche,
                }
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => self.array_layout(
                MTy { ty: elem, env },
                u64::from(len_lo) | u64::from(len_hi) << 32,
                depth,
            )?,
            TyKind::ArrayN { elem, len } => {
                let term = self.const_term(MTy { ty: len, env }).ok_or(NOT_CONSTANT)?;
                let (_, bits) = types.as_value(term).ok_or(NOT_CONSTANT)?;
                self.array_layout(
                    MTy { ty: elem, env },
                    u64::try_from(bits).map_err(|_| NOT_CONSTANT)?,
                    depth,
                )?
            }
            TyKind::Reference {
                referent: pointee, ..
            }
            | TyKind::Pointer { pointee, .. } => {
                let word = self.word();
                let thin = self.is_thin(MTy { ty: pointee, env });
                let reference = matches!(types.kind(m.ty), TyKind::Reference { .. });
                Lay {
                    size: if thin { word } else { 2 * word },
                    align: word,
                    niche: (reference && (thin || self.compact()))
                        .then(|| niche(word as u8, NicheKind::NonZero)),
                }
            }
            TyKind::Function { .. } => Lay {
                size: self.word(),
                align: self.word(),
                niche: Some(niche(self.word() as u8, NicheKind::NonZero)),
            },
            TyKind::FnItem { .. } => Lay::plain(0, 1),
            TyKind::Pattern { base, pat } => {
                let lay = self.layout_in(MTy { ty: base, env }, depth + 1)?;
                let (width, kind) = match pat {
                    NOT_NULL => {
                        let whole = lay.size == self.word() || self.compact();
                        (self.word() as u8, whole.then_some(NicheKind::NonZero))
                    }
                    _ => {
                        let width = lay.size as u8;
                        (width, range_niche(types.pattern_ranges(pat), width))
                    }
                };
                Lay {
                    niche: kind.map(|kind| niche(width, kind)),
                    ..lay
                }
            }
            TyKind::Adt { def, targs, .. } => {
                let mark = self.env_mark();
                let lay = self.adt_layout(def, targs, env, depth);
                self.env_release(mark);
                lay?
            }
            _ => return Err(NOT_CONSTANT.into()),
        })
    }

    fn array_layout(&self, elem: MTy, len: u64, depth: u32) -> LResult<Lay> {
        let e = self.layout_in(elem, depth + 1)?;
        let size = e.size.checked_mul(len).ok_or(NOT_CONSTANT)?;
        // The compact model's array offers its first element's niche.
        let niche = e.niche.filter(|_| self.compact() && len != 0);
        Ok(Lay {
            niche,
            ..Lay::plain(size, e.align)
        })
    }

    /// Whether pointers to `pointee` are thin.
    pub(super) fn is_thin(&self, pointee: MTy) -> bool {
        let types = &self.cx.out.types;
        match self.resolve(pointee) {
            Some(m) => match types.kind(m.ty) {
                TyKind::Slice(_) | TyKind::Dynamic { .. } => false,
                _ if m.ty == ty::STR => false,
                _ => types.is_thin(m.ty),
            },
            None => true,
        }
    }

    /// The field types of variant `v` under `env`.
    fn variant_fields(&self, v: u32, env: u32) -> Vec<MTy> {
        let adts = &self.cx.out.records;
        let variant = adts.variants[v as usize];
        (variant.first..variant.first + variant.count)
            .map(|f| MTy {
                ty: adts.fields[f as usize].ty,
                env,
            })
            .collect()
    }

    /// The storage of each of `fields`.
    fn parts(&self, fields: &[MTy], depth: u32) -> LResult<Vec<Part>> {
        let mut parts = Vec::with_capacity(fields.len());
        for &field in fields {
            let lay = self.layout_in(field, depth + 1)?;
            parts.push(Part {
                size: lay.size,
                align: lay.align.max(1),
                niche: lay.niche,
                never: lay.size == 0 && !self.inhabited(field, depth + 1)?,
            });
        }
        Ok(parts)
    }

    /// Lays out `fields` as `placing` says.
    fn group(&self, fields: &[MTy], placing: Placing, depth: u32) -> LResult<Group> {
        let (start, packed, transparent) = match placing {
            Placing::Compact(order) => {
                let mut offsets = Vec::with_capacity(fields.len());
                let parts = self.parts(fields, depth)?;
                let run = compactlayout::place(&parts, 0, order, &mut offsets);
                return Ok(Group {
                    offsets,
                    end: run.end,
                    align: run.align,
                    niche: run.niche,
                });
            }
            Placing::Run {
                start,
                packed,
                transparent,
            } => (start, packed, transparent),
        };
        let mut group = Group {
            offsets: Vec::with_capacity(fields.len()),
            end: start,
            align: 1,
            niche: None,
        };
        for &field in fields {
            let lay = self.layout_in(field, depth + 1)?;
            let align = match packed {
                0 => lay.align.max(1),
                packed => lay.align.max(1).min(packed),
            };
            let offset = if transparent {
                0
            } else {
                round_up(group.end, align)
            };
            group.end = group.end.max(offset + lay.size);
            group.align = group.align.max(align);
            group.offsets.push(offset);
            if transparent && (lay.size != 0 || lay.align > 1) {
                group.niche = lay.niche;
            } else if self.compact() && packed == 0 {
                let inner = lay.niche.and_then(|n| n.at(offset));
                group.niche = compactlayout::larger(group.niche, inner);
            }
        }
        Ok(group)
    }

    /// How struct (or one-variant enum) `a`'s fields are placed.
    fn placing(&self, a: u32) -> LResult<Placing> {
        let adts = &self.cx.out.records;
        let adt = adts.adts[a as usize];
        if !self.compact() || !adt.repr.is_default() {
            return Ok(Placing::Run {
                start: 0,
                packed: u64::from(adt.repr.packed),
                transparent: adt.repr.transparent,
            });
        }
        if adt.is_enum {
            return Ok(Placing::Compact(Order::Struct));
        }
        let types = &self.cx.out.types;
        let TyKind::Adt { def, .. } = types.kind(adt.ty) else {
            return Err(NOT_CONSTANT.into());
        };
        let index = |def: u32| self.adt_index(def).ok();
        let tailed = compactlayout::may_be_unsized(types, adts, &index, def);
        Ok(Placing::Compact(match tailed.ok_or(NOT_CONSTANT)? {
            true => Order::Tailed,
            false => Order::Struct,
        }))
    }

    /// The layout of aggregate `def` applied to `targs` under `env`.
    fn adt_layout(&self, def: u32, targs: List, env: u32, depth: u32) -> LResult<Lay> {
        let adts = &self.cx.out.records;
        let a = self.adt_index(def)?;
        let adt = adts.adts[a as usize];
        let env = self.push_env(targs, env);
        let min_align = u64::from(adt.repr.align).max(1);
        let single = |v: u32| -> LResult<Lay> {
            let fields = self.variant_fields(v, env);
            let group = self.group(&fields, self.placing(a)?, depth)?;
            let align = group.align.max(min_align);
            let hidden = self.compact() && def == adts.unsafe_cell;
            Ok(Lay {
                size: round_up(group.end, align),
                align,
                niche: group.niche.filter(|_| !hidden),
            })
        };
        if adt.is_union {
            // Every field at offset zero; a union has no niche.
            let mut lay = Lay::plain(0, min_align);
            for field in self.variant_fields(adt.first, env) {
                let f = self.layout_in(field, depth + 1)?;
                lay.size = lay.size.max(f.size);
                lay.align = lay.align.max(match adt.repr.packed {
                    0 => f.align.max(1),
                    packed => f.align.max(1).min(u64::from(packed)),
                });
            }
            return Ok(Lay::plain(round_up(lay.size, lay.align), lay.align));
        }
        if adt.repr.simd {
            return self.vector_layout(
                adt.first,
                env,
                u64::from(adt.repr.packed),
                min_align,
                depth,
            );
        }
        if !adt.is_enum {
            return single(adt.first);
        }
        Ok(match self.enum_form(a, env, depth)? {
            Form::Empty => Lay::plain(0, min_align),
            Form::Single(v) if self.compact() => single(v)?,
            Form::Single(v) => Lay {
                niche: None,
                ..single(v)?
            },
            Form::Compact(e) => Lay {
                size: e.size,
                align: e.align,
                niche: e.niche,
            },
            Form::Niche { lay, niche, .. } => Lay {
                niche: Some(Niche {
                    used: niche.used + 1,
                    ..niche
                }),
                ..lay
            },
            Form::Byte { lay, offset, .. } => {
                let align = lay.align.max(1);
                Lay::plain(round_up(offset + lay.size, align), align)
            }
            Form::Tagged { tag, start } => {
                let mut end = start;
                let mut align = min_align.max(u64::from(tag.bits(self.cx.platform()) / 8));
                for v in adt.first..adt.first + adt.count {
                    let group =
                        self.group(&self.variant_fields(v, env), Placing::from(start), depth)?;
                    end = end.max(group.end);
                    align = align.max(group.align);
                }
                Lay {
                    niche: match self.compact() {
                        true => {
                            compactlayout::tag_niche(tag, self.discr_range(a)?, self.cx.platform())
                        }
                        false => None,
                    },
                    ..Lay::plain(round_up(end, align), align)
                }
            }
        })
    }

    /// The range enum `a`'s discriminants lie in: a default enum's with
    /// a field are its declaration order.
    fn discr_range(&self, a: u32) -> LResult<(i128, i128)> {
        let adts = &self.cx.out.records;
        let adt = adts.adts[a as usize];
        let variants = adt.first..adt.first + adt.count;
        if adt.repr.is_default()
            && variants
                .clone()
                .any(|v| adts.variants[v as usize].count != 0)
        {
            return Ok((0, i128::from(adt.count) - 1));
        }
        let (mut lo, mut hi) = (i128::MAX, i128::MIN);
        for v in variants {
            let d = compactlayout::discriminant(
                self.discriminant(v)?,
                adts.discr_ty(a),
                self.cx.platform(),
            );
            let d = d.ok_or(NOT_CONSTANT)?;
            (lo, hi) = (lo.min(d), hi.max(d));
        }
        Ok((lo, hi))
    }

    /// Default-representation enum `a`'s compact layout under `env`.
    fn compact_enum(&self, a: u32, env: u32, depth: u32) -> LResult<compactlayout::Enum> {
        let adt = self.cx.out.records.adts[a as usize];
        let mut variants = Vec::with_capacity(adt.count as usize);
        for v in adt.first..adt.first + adt.count {
            variants.push(self.parts(&self.variant_fields(v, env), depth)?);
        }
        let min_align = u64::from(adt.repr.align).max(1);
        Ok(compactlayout::enumerate(
            &variants,
            self.discr_range(a)?,
            min_align,
            self.cx.platform(),
        ))
    }

    /// A `repr(simd)` struct's layout (variant `v`'s one array field):
    /// the array's size rounded up to its vector alignment, the size's
    /// next power of two (a packed one of a lane count that is not a
    /// power of two: the size's largest power-of-two factor), as the
    /// runtime layout's ([`super::layout`]'s `vector_align`).
    fn vector_layout(
        &self,
        v: u32,
        env: u32,
        packed: u64,
        min_align: u64,
        depth: u32,
    ) -> LResult<Lay> {
        let types = &self.cx.out.types;
        let [field] = self.variant_fields(v, env)[..] else {
            return Err(NOT_CONSTANT.into());
        };
        let size = self.layout_in(field, depth + 1)?.size;
        let lanes = match self.resolve(field).map(|m| types.kind(m.ty)) {
            Some(TyKind::Array { len_lo, len_hi, .. }) => {
                u64::from(len_lo) | u64::from(len_hi) << 32
            }
            Some(TyKind::ArrayN { len, .. }) => {
                let term = self
                    .const_term(MTy {
                        ty: len,
                        env: field.env,
                    })
                    .ok_or(NOT_CONSTANT)?;
                u64::try_from(types.as_value(term).ok_or(NOT_CONSTANT)?.1)
                    .map_err(|_| NOT_CONSTANT)?
            }
            _ => 0,
        };
        let size1 = size.max(1);
        let align = match packed != 0 && !lanes.is_power_of_two() {
            true => size1.isolate_lowest_one(),
            false => size1.next_power_of_two(),
        };
        let align = align.max(min_align);
        Ok(Lay::plain(round_up(size, align), align))
    }

    /// The offset of field `field` of variant ordinal `variant` of tuple
    /// or aggregate `m` (`offset_of`'s step, [`super::offsetof`]).
    pub(super) fn field_offset(&self, m: MTy, variant: u32, field: u32) -> LResult<u64> {
        self.walk(|| {
            let types = &self.cx.out.types;
            let m = self.resolve(m).ok_or(NOT_CONSTANT)?;
            let (fields, run) = match types.kind(m.ty) {
                TyKind::Tuple(list) if variant == 0 => (
                    types
                        .list(list)
                        .iter()
                        .map(|&ty| MTy { ty, env: m.env })
                        .collect(),
                    Placing::product(self.compact()),
                ),
                TyKind::Adt { def, targs, .. } => {
                    let a = self.adt_index(def)?;
                    let adt = self.cx.out.records.adts[a as usize];
                    if variant >= adt.count {
                        return Err(NOT_CONSTANT.into());
                    }
                    let env = self.push_env(targs, m.env);
                    let fields = self.variant_fields(adt.first + variant, env);
                    if field as usize >= fields.len() {
                        return Err(super::constintrinsic::FIELD_BOUNDS.into());
                    }
                    if adt.is_union {
                        return Ok(0);
                    }
                    let run = match adt.is_enum {
                        false => self.placing(a)?,
                        true => match self.enum_form(a, env, 0)? {
                            Form::Empty => return Err(NOT_CONSTANT.into()),
                            Form::Compact(e) => {
                                let first = self.first_field(a, adt.first + variant);
                                return Ok(e.offsets[first + field as usize]);
                            }
                            Form::Single(_) => self.placing(a)?,
                            // The payload variant's one field.
                            Form::Niche { .. } => return Ok(0),
                            Form::Byte { offset, .. } => return Ok(offset),
                            Form::Tagged { start, .. } => Placing::from(start),
                        },
                    };
                    (fields, run)
                }
                _ => return Err(NOT_CONSTANT.into()),
            };
            if field as usize >= fields.len() {
                return Err(super::constintrinsic::FIELD_BOUNDS.into());
            }
            let group = self.group(&fields, run, 0)?;
            Ok(group.offsets[field as usize])
        })
    }

    /// The position of variant `v`'s first field among enum `a`'s.
    fn first_field(&self, a: u32, v: u32) -> usize {
        let adts = &self.cx.out.records;
        let first = adts.adts[a as usize].first;
        (adts.variants[v as usize].first - adts.variants[first as usize].first) as usize
    }

    /// Variant `v`'s discriminant bits, solved on demand.
    fn discriminant(&self, v: u32) -> LResult<u128> {
        match self.variant_discr(v) {
            Ok(Value::Int(bits, _)) => Ok(bits),
            Ok(_) => Err(NOT_CONSTANT.into()),
            Err(stop) => Err(LErr::Stop(stop)),
        }
    }

    /// Aggregate `def`'s index, when its fields are elaborated (else the
    /// early evaluation elaborates them and resumes,
    /// [`super::anon`]'s `missing_fields`).
    pub(super) fn adt_index(&self, def: u32) -> LResult<u32> {
        if self.cx.pending_fields.contains_key(&def) {
            self.cx.anon.missing_fields.set(Some(def));
            return Err(NOT_CONSTANT.into());
        }
        let &a = self.cx.out.records.of_def.get(&def).ok_or(NOT_CONSTANT)?;
        Ok(a)
    }

    /// How enum `a`'s variants are laid out under `env`.
    fn enum_form(&self, a: u32, env: u32, depth: u32) -> LResult<Form> {
        let adts = &self.cx.out.records;
        let adt = adts.adts[a as usize];
        if adt.count == 0 {
            return Ok(Form::Empty);
        }
        if adt.repr.c {
            return Err(NOT_CONSTANT.into());
        }
        let default = adt.repr.int.is_none();
        if default && adt.count == 1 {
            return Ok(Form::Single(adt.first));
        }
        if self.compact() && adt.repr.is_default() {
            return Ok(Form::Compact(self.compact_enum(a, env, depth)?));
        }
        let (v0, v1) = (adt.first, adt.first + 1);
        // The unit variant may hold one zero-sized field (`Ok(())` of
        // `Result<(), Repr>`, core's `io/error/repr_bitpacked.rs`), for
        // the niche form only.
        let zero_sized = |v: u32| -> LResult<bool> {
            let field = MTy {
                ty: adts.fields[adts.variants[v as usize].first as usize].ty,
                env,
            };
            Ok(self.layout_in(field, depth + 1)?.size == 0)
        };
        let pair = match (
            adt.count,
            adts.variants[v0 as usize].count,
            adts.variants.get(v1 as usize).map(|v| v.count),
        ) {
            (2, 0, Some(1)) => Some((v0, v1, false)),
            (2, 1, Some(0)) => Some((v1, v0, false)),
            (2, 1, Some(1)) if default && zero_sized(v0)? => Some((v0, v1, true)),
            (2, 1, Some(1)) if default && zero_sized(v1)? => Some((v1, v0, true)),
            _ => None,
        };
        if let (true, Some((unit, payload, held))) = (default, pair) {
            let field = MTy {
                ty: adts.fields[adts.variants[payload as usize].first as usize].ty,
                env,
            };
            let lay = self.layout_in(field, depth + 1)?;
            if let Some(niche) = lay.niche {
                if niche.kind == NicheKind::Unsupported {
                    return Err(NICHE_PROFILE.into());
                }
                if let Some(value) = niche.value() {
                    return Ok(Form::Niche {
                        unit,
                        payload,
                        field,
                        lay,
                        niche,
                        value,
                    });
                }
            }
            if !held {
                return Ok(Form::Byte {
                    unit,
                    payload,
                    field,
                    lay,
                    offset: round_up(1, lay.align),
                });
            }
        }
        let tag = super::layout::enum_tag(adts, a).unwrap_or(IntTy::I64);
        Ok(Form::Tagged {
            tag,
            start: u64::from(tag.bits(self.cx.platform()) / 8),
        })
    }

    /// Writes `value` of type `m` into `image` at `at`.
    pub(super) fn encode(
        &self,
        value: Value,
        m: MTy,
        image: &mut Image,
        at: u64,
        depth: u32,
    ) -> LResult<()> {
        self.walk(|| self.encode_in(value, m, image, at, depth))
    }

    fn encode_in(
        &self,
        value: Value,
        m: MTy,
        image: &mut Image,
        at: u64,
        depth: u32,
    ) -> LResult<()> {
        if depth > LAYOUT_DEPTH {
            return Err(NOT_CONSTANT.into());
        }
        let types = &self.cx.out.types;
        let m = self.resolve(m).ok_or(NOT_CONSTANT)?;
        let env = m.env;
        match (types.kind(m.ty), value) {
            (TyKind::Prim(_), Value::Int(bits, int)) => {
                image.write(at, bits, u64::from(int.bits(self.cx.platform()) / 8))
            }
            (TyKind::Prim(_), Value::Bool(b)) => image.write(at, u128::from(b), 1),
            (TyKind::Prim(_), Value::Char(c)) => image.write(at, u128::from(c), 4),
            (TyKind::Prim(_), Value::Float(x, FloatTy::F32)) => {
                image.write(at, u128::from((x as f32).to_bits()), 4)
            }
            (TyKind::Prim(_), Value::Float(x, FloatTy::F64)) => {
                image.write(at, u128::from(x.to_bits()), 8)
            }
            (TyKind::Pattern { base, .. }, value) => {
                self.encode_in(value, MTy { ty: base, env }, image, at, depth + 1)?
            }
            (TyKind::Tuple(list), Value::Tuple(first, len)) => {
                let fields: Vec<MTy> = types.list(list).iter().map(|&ty| MTy { ty, env }).collect();
                self.encode_fields(
                    &fields,
                    (first, len),
                    image,
                    at,
                    Placing::product(self.compact()),
                    depth,
                )?;
            }
            (
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem),
                Value::Array(first, len),
            ) => {
                let stride = self.layout_in(MTy { ty: elem, env }, depth + 1)?.size;
                for i in 0..len {
                    self.encode_in(
                        self.get(first + i),
                        MTy { ty: elem, env },
                        image,
                        at + u64::from(i) * stride,
                        depth + 1,
                    )?;
                }
            }
            (
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem),
                Value::Repeat(item, count),
            ) => {
                let stride = self.layout_in(MTy { ty: elem, env }, depth + 1)?.size;
                let item = self.get(item);
                for i in 0..count {
                    self.encode_in(
                        item,
                        MTy { ty: elem, env },
                        image,
                        at + i * stride,
                        depth + 1,
                    )?;
                }
            }
            (
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem),
                Value::Str(start, len),
            ) if self
                .resolve(MTy { ty: elem, env })
                .is_some_and(|e| e.ty == super::ty::U8) =>
            {
                let arena = self.arena.borrow();
                for (i, &b) in arena.bytes[start as usize..(start + len) as usize]
                    .iter()
                    .enumerate()
                {
                    image.write(at + i as u64, u128::from(b), 1);
                }
            }
            (_, Value::Str(start, len)) if m.ty == super::ty::STR => {
                let arena = self.arena.borrow();
                for (i, &b) in arena.bytes[start as usize..(start + len) as usize]
                    .iter()
                    .enumerate()
                {
                    image.write(at + i as u64, u128::from(b), 1);
                }
            }
            (
                TyKind::Adt { def, targs, .. },
                Value::Adt(..) | Value::Variant(_) | Value::Union(..),
            ) => {
                let mark = self.env_mark();
                let done = self.encode_adt(value, (def, targs, env), image, at, depth);
                self.env_release(mark);
                done?
            }
            (
                TyKind::Reference {
                    referent: pointee, ..
                }
                | TyKind::Pointer { pointee, .. },
                Value::Ref(_) | Value::Ptr | Value::Mut(_),
            ) if self.is_thin(MTy { ty: pointee, env }) => image.write_pointer(at, value),
            (TyKind::Pointer { .. }, Value::Address(bits)) => {
                image.write(at, u128::from(bits), self.word())
            }
            (TyKind::Function { .. }, Value::Fn(_)) => image.write_pointer(at, value),
            _ => return Err(NOT_CONSTANT.into()),
        }
        Ok(())
    }

    /// Writes the `len` field values from arena `first` of a run laid
    /// out from `at` as `run` says.
    fn encode_fields(
        &self,
        fields: &[MTy],
        (first, len): (u32, u32),
        image: &mut Image,
        at: u64,
        run: Placing,
        depth: u32,
    ) -> LResult<()> {
        if fields.len() != len as usize {
            return Ok(());
        }
        let group = self.group(fields, run, depth)?;
        for (i, (&field, &offset)) in fields.iter().zip(&group.offsets).enumerate() {
            self.encode_in(
                self.get(first + i as u32),
                field,
                image,
                at + offset,
                depth + 1,
            )?;
        }
        Ok(())
    }

    fn encode_adt(
        &self,
        value: Value,
        (def, targs, env): (u32, List, u32),
        image: &mut Image,
        at: u64,
        depth: u32,
    ) -> LResult<()> {
        let adts = &self.cx.out.records;
        let a = self.adt_index(def)?;
        let adt = adts.adts[a as usize];
        let env = self.push_env(targs, env);
        let (v, first) = match value {
            Value::Adt(v, first) => (v, first),
            Value::Variant(v) => (v, NONE),
            // A union's held field's bytes, at offset zero.
            Value::Union(_, NONE, _) => return Ok(()),
            Value::Union(v, held, cell) => {
                let field = self.variant_fields(v, env)[held as usize];
                return self.encode_in(self.get(cell), field, image, at, depth + 1);
            }
            _ => return Err(NOT_CONSTANT.into()),
        };
        let count = adts.variants[v as usize].count;
        let run = self.placing(a)?;
        if !adt.is_enum {
            return self.encode_fields(
                &self.variant_fields(v, env),
                (first, count),
                image,
                at,
                run,
                depth,
            );
        }
        match self.enum_form(a, env, depth)? {
            Form::Empty => Err(NOT_CONSTANT.into()),
            Form::Compact(e) => {
                match e.tag {
                    Tag::Discriminant(int) => {
                        let bits =
                            self.discriminant(v)? & super::discr::mask(int, self.cx.platform());
                        image.write(at, bits, u64::from(int.bits(self.cx.platform()) / 8));
                    }
                    Tag::Sole(_) => {}
                    Tag::Niche(niche, carrier) => {
                        if let Some(bits) = carrier.value(v - adt.first) {
                            let at = at + u64::from(niche.offset);
                            image.write(at, bits, u64::from(niche.width));
                        }
                    }
                }
                let offsets = &e.offsets[self.first_field(a, v)..];
                for (i, field) in self.variant_fields(v, env).into_iter().enumerate() {
                    let value = self.get(first + i as u32);
                    self.encode_in(value, field, image, at + offsets[i], depth + 1)?;
                }
                Ok(())
            }
            Form::Single(_) => self.encode_fields(
                &self.variant_fields(v, env),
                (first, count),
                image,
                at,
                run,
                depth,
            ),
            Form::Niche {
                unit,
                niche,
                value: bits,
                field,
                ..
            } => match v == unit {
                true => {
                    image.write(at + u64::from(niche.offset), bits, u64::from(niche.width));
                    Ok(())
                }
                false => self.encode_in(self.get(first), field, image, at, depth + 1),
            },
            Form::Byte {
                payload,
                field,
                offset,
                ..
            } => {
                image.write(at, u128::from(v - adt.first), 1);
                match v == payload {
                    true => self.encode_in(self.get(first), field, image, at + offset, depth + 1),
                    false => Ok(()),
                }
            }
            Form::Tagged { tag, start } => {
                image.write(
                    at,
                    self.discriminant(v)? & super::discr::mask(tag, self.cx.platform()),
                    u64::from(tag.bits(self.cx.platform()) / 8),
                );
                self.encode_fields(
                    &self.variant_fields(v, env),
                    (first, count),
                    image,
                    at,
                    Placing::from(start),
                    depth,
                )
            }
        }
    }

    /// The value of type `m` in `image` at `at`.
    pub(super) fn decode(&self, m: MTy, image: &Image, at: u64, depth: u32) -> LResult<Value> {
        self.walk(|| self.decode_in(m, image, at, depth))
    }

    fn decode_in(&self, m: MTy, image: &Image, at: u64, depth: u32) -> LResult<Value> {
        if depth > LAYOUT_DEPTH {
            return Err(NOT_CONSTANT.into());
        }
        let types = &self.cx.out.types;
        let m = self.resolve(m).ok_or(NOT_CONSTANT)?;
        let env = m.env;
        Ok(match types.kind(m.ty) {
            TyKind::Prim(_) => self.decode_prim(m.ty, image, at)?,
            TyKind::Pattern { base, pat } => {
                let value = self.decode_in(MTy { ty: base, env }, image, at, depth + 1)?;
                let holds = match (pat, value) {
                    // A pointer's provenance is never null.
                    (NOT_NULL, _) => {
                        image.read_pointer(at)?.is_some() || image.read(at, self.word())? != 0
                    }
                    (_, Value::Int(bits, int)) => {
                        types.pattern_has(pat, bits & super::discr::mask(int, self.cx.platform()))
                    }
                    (_, Value::Char(c)) => types.pattern_has(pat, u128::from(c)),
                    _ => return Err(NOT_CONSTANT.into()),
                };
                if !holds {
                    return Err(PATTERN_RANGE.into());
                }
                value
            }
            TyKind::Tuple(list) => {
                let fields: Vec<MTy> = types.list(list).iter().map(|&ty| MTy { ty, env }).collect();
                if fields.is_empty() {
                    return Ok(Value::Tuple(self.push(Value::Unit), 0));
                }
                let values = self.decode_fields(
                    &fields,
                    image,
                    at,
                    Placing::product(self.compact()),
                    depth,
                )?;
                Value::Tuple(self.push_all(&values), values.len() as u32)
            }
            TyKind::Array { .. } | TyKind::ArrayN { .. } => {
                let (elem, len) = match types.kind(m.ty) {
                    TyKind::Array {
                        elem,
                        len_lo,
                        len_hi,
                    } => (elem, u64::from(len_lo) | u64::from(len_hi) << 32),
                    TyKind::ArrayN { elem, len } => {
                        let term = self.const_term(MTy { ty: len, env }).ok_or(NOT_CONSTANT)?;
                        (
                            elem,
                            u64::try_from(types.as_value(term).ok_or(NOT_CONSTANT)?.1)
                                .map_err(|_| NOT_CONSTANT)?,
                        )
                    }
                    _ => unreachable!("an array type"),
                };
                let elem = MTy { ty: elem, env };
                let stride = self.layout_in(elem, depth + 1)?.size;
                let mut items = Vec::with_capacity(len as usize);
                for i in 0..len {
                    items.push(self.decode_in(elem, image, at + i * stride, depth + 1)?);
                }
                Value::Array(self.push_all(&items), len as u32)
            }
            TyKind::Adt { def, targs, .. } => {
                let mark = self.env_mark();
                let value = self.decode_adt((def, targs, env), image, at, depth);
                self.env_release(mark);
                value?
            }
            TyKind::Reference {
                referent: pointee, ..
            }
            | TyKind::Pointer { pointee, .. }
                if self.is_thin(MTy { ty: pointee, env }) =>
            {
                let reference = matches!(types.kind(m.ty), TyKind::Reference { .. });
                match image.read_pointer(at)? {
                    Some(value) => value,
                    None if reference => return Err(DANGLING.into()),
                    None => Value::Address(image.read(at, self.word())? as u64),
                }
            }
            _ => return Err(NOT_CONSTANT.into()),
        })
    }

    fn decode_prim(&self, t: TyId, image: &Image, at: u64) -> LResult<Value> {
        if let Some(int) = ty::as_int(t) {
            return Ok(Value::Int(
                image.read(at, u64::from(int.bits(self.cx.platform()) / 8))?,
                int,
            ));
        }
        Ok(match t {
            ty::BOOL => match image.read(at, 1)? {
                bits @ (0 | 1) => Value::Bool(bits == 1),
                _ => return Err(INVALID_BOOL.into()),
            },
            ty::CHAR => match char::from_u32(image.read(at, 4)? as u32) {
                Some(c) => Value::Char(u32::from(c)),
                None => return Err(INVALID_CHAR.into()),
            },
            _ => match ty::as_float(t) {
                Some(FloatTy::F32) => Value::Float(
                    f64::from(f32::from_bits(image.read(at, 4)? as u32)),
                    FloatTy::F32,
                ),
                Some(FloatTy::F64) => {
                    Value::Float(f64::from_bits(image.read(at, 8)? as u64), FloatTy::F64)
                }
                _ => return Err(NOT_CONSTANT.into()),
            },
        })
    }

    fn decode_fields(
        &self,
        fields: &[MTy],
        image: &Image,
        at: u64,
        run: Placing,
        depth: u32,
    ) -> LResult<Vec<Value>> {
        let group = self.group(fields, run, depth)?;
        let mut values = Vec::with_capacity(fields.len());
        for (&field, &offset) in fields.iter().zip(&group.offsets) {
            values.push(self.decode_in(field, image, at + offset, depth + 1)?);
        }
        Ok(values)
    }

    /// A union (variant `v` under `env`) read from `image` at `at`: the
    /// largest field (the first of equal sizes) its bytes are a value of,
    /// or none.
    fn decode_union(&self, v: u32, env: u32, image: &Image, at: u64, depth: u32) -> LResult<Value> {
        let fields = self.variant_fields(v, env);
        let mut order = Vec::with_capacity(fields.len());
        for (i, &field) in fields.iter().enumerate() {
            order.push((std::cmp::Reverse(self.layout_in(field, depth + 1)?.size), i));
        }
        order.sort_unstable();
        for (_, i) in order {
            match self.decode_in(fields[i], image, at, depth + 1) {
                Ok(value) => return Ok(Value::Union(v, i as u32, self.push(value))),
                Err(LErr::Stop(stop)) => return Err(LErr::Stop(stop)),
                Err(LErr::Fail(_)) => {}
            }
        }
        Ok(Value::Union(v, NONE, NONE))
    }

    /// Variant `v`'s value from its field values.
    pub(super) fn variant_value(&self, v: u32, values: &[Value]) -> Value {
        match values.is_empty() {
            true => Value::Variant(v),
            false => Value::Adt(v, self.push_all(values)),
        }
    }

    fn decode_adt(
        &self,
        (def, targs, env): (u32, List, u32),
        image: &Image,
        at: u64,
        depth: u32,
    ) -> LResult<Value> {
        let adts = &self.cx.out.records;
        let a = self.adt_index(def)?;
        let adt = adts.adts[a as usize];
        let env = self.push_env(targs, env);
        let run = self.placing(a)?;
        let fields_of = |v: u32, run: Placing| -> LResult<Value> {
            let values = self.decode_fields(&self.variant_fields(v, env), image, at, run, depth)?;
            Ok(self.variant_value(v, &values))
        };
        if adt.is_union {
            return self.decode_union(adt.first, env, image, at, depth);
        }
        if !adt.is_enum {
            return fields_of(adt.first, run);
        }
        match self.enum_form(a, env, depth)? {
            Form::Empty => Err(NOT_CONSTANT.into()),
            Form::Compact(e) => {
                let v = self.compact_variant(a, &e, image, at)?;
                let offsets = &e.offsets[self.first_field(a, v)..];
                let mut values = Vec::new();
                for (field, offset) in self.variant_fields(v, env).into_iter().zip(offsets) {
                    values.push(self.decode_in(field, image, at + offset, depth + 1)?);
                }
                Ok(self.variant_value(v, &values))
            }
            Form::Single(v) => fields_of(v, run),
            Form::Niche {
                unit,
                payload,
                field,
                niche,
                value,
                ..
            } => {
                if image.read(at + u64::from(niche.offset), u64::from(niche.width))? == value {
                    // A unit variant's zero-sized field reads no bytes.
                    return fields_of(unit, run);
                }
                let inner = self.decode_in(field, image, at, depth + 1)?;
                Ok(self.variant_value(payload, &[inner]))
            }
            Form::Byte {
                unit,
                payload,
                field,
                offset,
                ..
            } => {
                // A default enum with a field has its declaration order's
                // discriminants.
                let tag = image.read(at, 1)?;
                if tag == u128::from(unit - adt.first) {
                    return Ok(Value::Variant(unit));
                }
                if tag != u128::from(payload - adt.first) {
                    return Err(INVALID_DISCR.into());
                }
                let inner = self.decode_in(field, image, at + offset, depth + 1)?;
                Ok(self.variant_value(payload, &[inner]))
            }
            Form::Tagged { tag, start } => {
                let bits = image.read(at, u64::from(tag.bits(self.cx.platform()) / 8))?;
                let mask = super::discr::mask(tag, self.cx.platform());
                let mut found = None;
                for v in adt.first..adt.first + adt.count {
                    if self.discriminant(v)? & mask == bits {
                        found = Some(v);
                        break;
                    }
                }
                fields_of(found.ok_or(INVALID_DISCR)?, Placing::from(start))
            }
        }
    }
}

impl Eval<'_, '_> {
    /// The variant the value of enum `a`, laid out as `e`, in `image` at
    /// `at` is.
    fn compact_variant(
        &self,
        a: u32,
        e: &compactlayout::Enum,
        image: &Image,
        at: u64,
    ) -> LResult<u32> {
        let adt = self.cx.out.records.adts[a as usize];
        match e.tag {
            Tag::Discriminant(int) => {
                let bits = image.read(at, u64::from(int.bits(self.cx.platform()) / 8))?;
                let mask = super::discr::mask(int, self.cx.platform());
                for v in adt.first..adt.first + adt.count {
                    if self.discriminant(v)? & mask == bits {
                        return Ok(v);
                    }
                }
                Err(INVALID_DISCR.into())
            }
            Tag::Sole(v) => Ok(adt.first + v),
            Tag::Niche(niche, carrier) => {
                let at = at + u64::from(niche.offset);
                // An address is no niche value.
                if u64::from(niche.width) == self.word()
                    && image.read_pointer(at).is_ok_and(|p| p.is_some())
                {
                    return Ok(adt.first + carrier.payload);
                }
                let bits = image.read(at, u64::from(niche.width))?;
                Ok(adt.first + carrier.variant(bits))
            }
        }
    }

    /// Whether some value of `m` exists (rustc's layout inhabitedness: a
    /// never type, an empty enum, an enum of uninhabited variants, a
    /// struct, tuple or nonempty array with an uninhabited element is
    /// not; a union and a pointer are).
    pub(super) fn inhabited(&self, m: MTy, depth: u32) -> LResult<bool> {
        if depth > LAYOUT_DEPTH {
            return Err(NOT_CONSTANT.into());
        }
        let types = &self.cx.out.types;
        let m = self.resolve(m).ok_or(NOT_CONSTANT)?;
        let env = m.env;
        Ok(match types.kind(m.ty) {
            TyKind::Never => false,
            TyKind::Tuple(list) => {
                for &ty in types.list(list) {
                    if !self.inhabited(MTy { ty, env }, depth + 1)? {
                        return Ok(false);
                    }
                }
                true
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => {
                self.array_lanes(m).ok_or(NOT_CONSTANT)? == 0
                    || self.inhabited(MTy { ty: elem, env }, depth + 1)?
            }
            TyKind::Pattern { base, .. } => self.inhabited(MTy { ty: base, env }, depth + 1)?,
            TyKind::Adt { def, targs, .. } => {
                let mark = self.env_mark();
                let inhabited = self.adt_inhabited((def, targs, env), depth);
                self.env_release(mark);
                inhabited?
            }
            _ => true,
        })
    }

    fn adt_inhabited(&self, (def, targs, env): (u32, List, u32), depth: u32) -> LResult<bool> {
        let a = self.adt_index(def)?;
        let adt = self.cx.out.records.adts[a as usize];
        if adt.is_union {
            return Ok(true);
        }
        let env = self.push_env(targs, env);
        'variants: for v in adt.first..adt.first + adt.count {
            for field in self.variant_fields(v, env) {
                if !self.inhabited(field, depth + 1)? {
                    continue 'variants;
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// The length of array type `m` (resolved).
    pub(super) fn array_lanes(&self, m: MTy) -> Option<u64> {
        let types = &self.cx.out.types;
        match types.kind(m.ty) {
            TyKind::Array { len_lo, len_hi, .. } => {
                Some(u64::from(len_lo) | u64::from(len_hi) << 32)
            }
            TyKind::ArrayN { len, .. } => {
                let term = self.const_term(MTy {
                    ty: len,
                    env: m.env,
                })?;
                u64::try_from(types.as_value(term)?.1).ok()
            }
            _ => None,
        }
    }

    /// Whether every byte `fill` is a valid value of `m` by rustc's lax
    /// initialization check (`check_validity_requirement_lax`:
    /// `assert_zero_valid` with zero, `assert_mem_uninitialized_valid`
    /// with `0x01`): it is inhabited, each scalar's valid range holds the
    /// filled bits (a reference or function pointer is not null, a `bool`
    /// at most one, a pattern type's ranges), a reference's referent is
    /// zero-sized with alignment one, and the fields of a struct, tuple or
    /// enum variant are valid too; an array's elements and a union's
    /// fields are not checked.
    pub(super) fn init_valid(&self, m: MTy, fill: u8, depth: u32) -> LResult<bool> {
        if depth > LAYOUT_DEPTH {
            return Err(NOT_CONSTANT.into());
        }
        let types = &self.cx.out.types;
        let m = self.resolve(m).ok_or(NOT_CONSTANT)?;
        let env = m.env;
        let bits =
            |width: u64| (0..width.min(16)).fold(0u128, |acc, _| acc << 8 | u128::from(fill));
        Ok(match types.kind(m.ty) {
            TyKind::Never => false,
            TyKind::Prim(_) if m.ty == ty::BOOL => fill <= 1,
            TyKind::Prim(_) if m.ty == ty::CHAR => bits(4) <= 0x10_FFFF,
            TyKind::Prim(_) if m.ty == ty::STR => return Err(NOT_CONSTANT.into()),
            TyKind::Prim(_) | TyKind::FnItem { .. } => true,
            // A raw pointer to an object holds a vtable, never null.
            TyKind::Pointer { pointee, .. } => {
                fill != 0 || !self.is_object(MTy { ty: pointee, env })
            }
            TyKind::Reference { referent, .. } => {
                let referent = MTy { ty: referent, env };
                fill != 0
                    && match self.is_thin(referent) {
                        true => {
                            let lay = self.layout_in(referent, depth + 1)?;
                            lay.size == 0 && lay.align <= 1
                        }
                        false => !self.is_object(referent),
                    }
            }
            TyKind::Function { .. } => fill != 0,
            TyKind::Tuple(list) => {
                for &ty in types.list(list) {
                    if !self.init_valid(MTy { ty, env }, fill, depth + 1)? {
                        return Ok(false);
                    }
                }
                true
            }
            TyKind::Array { .. } | TyKind::ArrayN { .. } => self.inhabited(m, depth)?,
            TyKind::Pattern { base, pat } => {
                let width = self.layout_in(MTy { ty: base, env }, depth + 1)?.size;
                match pat {
                    NOT_NULL => fill != 0,
                    _ => types.pattern_has(pat, bits(width) & width_mask(width as u8)),
                }
            }
            TyKind::Adt { def, targs, .. } => {
                let mark = self.env_mark();
                let valid = self.adt_init_valid((def, targs, env), fill, depth);
                self.env_release(mark);
                valid?
            }
            _ => return Err(NOT_CONSTANT.into()),
        })
    }

    fn adt_init_valid(
        &self,
        (def, targs, env): (u32, List, u32),
        fill: u8,
        depth: u32,
    ) -> LResult<bool> {
        let a = self.adt_index(def)?;
        let adt = self.cx.out.records.adts[a as usize];
        if adt.is_union {
            return Ok(true);
        }
        if !self.adt_inhabited((def, targs, env), depth)? {
            return Ok(false);
        }
        let env = self.push_env(targs, env);
        let fields_valid = |v: u32| -> LResult<bool> {
            for field in self.variant_fields(v, env) {
                if !self.init_valid(field, fill, depth + 1)? {
                    return Ok(false);
                }
            }
            Ok(true)
        };
        if adt.repr.simd {
            // A vector's lanes: valid when it has none or the element is.
            let [field] = self.variant_fields(adt.first, env)[..] else {
                return Err(NOT_CONSTANT.into());
            };
            let field = self.resolve(field).ok_or(NOT_CONSTANT)?;
            let (TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. }) =
                self.cx.out.types.kind(field.ty)
            else {
                return Err(NOT_CONSTANT.into());
            };
            return Ok(self.array_lanes(field) == Some(0)
                || self.init_valid(
                    MTy {
                        ty: elem,
                        env: field.env,
                    },
                    fill,
                    depth + 1,
                )?);
        }
        if !adt.is_enum {
            return fields_valid(adt.first);
        }
        let width = |tag: IntTy| u64::from(tag.bits(self.cx.platform()) / 8);
        let pattern = |w: u64| (0..w.min(16)).fold(0u128, |acc, _| acc << 8 | u128::from(fill));
        Ok(match self.enum_form(a, env, depth)? {
            Form::Empty => false,
            Form::Compact(e) => match e.tag {
                Tag::Discriminant(int) => {
                    let bits = pattern(width(int)) & super::discr::mask(int, self.cx.platform());
                    let d = compactlayout::discriminant(bits, int, self.cx.platform())
                        .ok_or(NOT_CONSTANT)?;
                    let (lo, hi) = self.discr_range(a)?;
                    (lo..=hi).contains(&d)
                }
                Tag::Sole(v) => fields_valid(adt.first + v)?,
                Tag::Niche(niche, carrier) => {
                    let v = carrier.variant(pattern(u64::from(niche.width)));
                    v != carrier.payload || fields_valid(adt.first + v)?
                }
            },
            Form::Single(v) => fields_valid(v)?,
            // The niche value names the unit variant; other bits are
            // the payload's.
            Form::Niche {
                niche,
                value,
                field,
                ..
            } => {
                value == pattern(u64::from(niche.width))
                    || self.init_valid(field, fill, depth + 1)?
            }
            // A byte tag's valid values are its two positions.
            Form::Byte { .. } => fill <= 1,
            // A tag's valid range spans the discriminants.
            Form::Tagged { tag, .. } => {
                let int = tag;
                let value = |bits: u128| match int.is_signed() {
                    true => super::discr::signed(bits, int, self.cx.platform()),
                    false => (bits & super::discr::mask(int, self.cx.platform())) as i128,
                };
                let (mut lo, mut hi) = (i128::MAX, i128::MIN);
                for v in adt.first..adt.first + adt.count {
                    let d = value(self.discriminant(v)?);
                    lo = lo.min(d);
                    hi = hi.max(d);
                }
                (lo..=hi).contains(&value(pattern(width(int))))
            }
        })
    }

    /// Whether `pointee` is a trait object.
    fn is_object(&self, pointee: MTy) -> bool {
        self.resolve(pointee)
            .is_some_and(|m| matches!(self.cx.out.types.kind(m.ty), TyKind::Dynamic { .. }))
    }
}

/// A primitive's size: `bool` 1, `char` 4, an integer's or float's width.
fn prim_size(t: TyId, on: Platform) -> u64 {
    match (ty::as_int(t), ty::as_float(t)) {
        (Some(int), _) => u64::from(int.bits(on) / 8),
        (_, Some(FloatTy::F16)) => 2,
        (_, Some(FloatTy::F32)) => 4,
        (_, Some(FloatTy::F64)) => 8,
        (_, Some(FloatTy::F128)) => 16,
        _ if t == ty::CHAR => 4,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn niche_sequences() {
        let at = |kind, width, used| {
            Niche {
                used,
                ..niche(width, kind)
            }
            .value()
        };
        assert_eq!(at(NicheKind::Bool, 1, 0), Some(2));
        assert_eq!(at(NicheKind::Bool, 1, 1), Some(255));
        assert_eq!(at(NicheKind::Bool, 1, 2), Some(254));
        assert_eq!(at(NicheKind::Bool, 1, 253), Some(3));
        assert_eq!(at(NicheKind::Bool, 1, 254), None);
        assert_eq!(at(NicheKind::NonZero, 4, 0), Some(0));
        assert_eq!(at(NicheKind::NonZero, 4, 1), None);
        assert_eq!(at(NicheKind::Below(5), 1, 0), Some(255));
        assert_eq!(at(NicheKind::Below(253), 1, 1), Some(254));
        assert_eq!(at(NicheKind::Below(254), 1, 1), None);
    }

    #[test]
    fn range_niches() {
        assert_eq!(
            range_niche(&[(1, 0xffff_ffff)], 4),
            Some(NicheKind::NonZero)
        );
        // `i8 is ..0 | 1..`.
        assert_eq!(
            range_niche(&[(0x80, 0xff), (1, 0x7f)], 1),
            Some(NicheKind::NonZero)
        );
        assert_eq!(range_niche(&[(0, 5)], 1), Some(NicheKind::Below(5)));
        assert_eq!(range_niche(&[(0, 0xff)], 1), None);
        assert_eq!(range_niche(&[(3, 5)], 1), Some(NicheKind::Unsupported));
        // `char is '\u{1}'..='\u{10ffff}'`: zero first, then above.
        let kind = range_niche(&[(1, 253)], 1).unwrap();
        assert_eq!(
            kind,
            NicheKind::ZeroAndRun {
                start: 254,
                count: 2
            }
        );
        assert_eq!(kind.available(0), 3);
        let values = [0, 1, 2, 3].map(|used| kind.value(1, used));
        assert_eq!(values, [Some(0), Some(255), Some(254), None]);
        let (first, rest) = niche(1, kind).take(1).unwrap();
        assert_eq!((first, rest.take(2).unwrap().0), (0, 254));
        assert_eq!(niche(1, kind).take(2).unwrap().0, 254);
        assert!(niche(1, kind).take(3).is_none());
    }
}
