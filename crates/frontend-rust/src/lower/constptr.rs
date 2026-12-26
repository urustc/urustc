//! The constant machine's `ptr` transfers: `read` and `write`, their
//! unaligned forms, `copy`, `copy_nonoverlapping` and `write_bytes`,
//! over symbolic storage ([`super::machine`]).
//!
//! A pointer operand is a relocation: its storage object (a local's
//! snapshot or home, a promoted object, a static, a text), the byte
//! offset in it, and what it may write ([`Permit`]). Its alignment is the
//! lowest of its object's type's and its offset's. A transfer checks, as
//! the reference does:
//!
//! - `read` and `write`: the object is live, the range in bounds, the
//!   pointer aligned for the selected type (not the unaligned forms);
//!   the read honours static reads' rules and a scalar's validity, the
//!   write the storage's permission (a static's is refused, then a
//!   shared reference's or a read-only object's).
//! - The counted forms: the byte count fits an allocation, both
//!   pointers are aligned (even for zero elements); a transfer of zero
//!   bytes stops there. Then each range is live and in bounds, the
//!   source readable, `copy_nonoverlapping`'s regions disjoint (two
//!   objects of one local are one allocation), and the destination
//!   writable.
//!
//! Two addresses compare as far as they are known before the program is
//! linked (`ptr_guaranteed_cmp`, under `is_null` and `guaranteed_eq`): an
//! object's address is none of the integers outside of it, and two statics
//! are apart.
//!
//! Transfers move symbolic bytes: uninitialized runs and relocations
//! travel unchecked ([`super::image`]); a counted fill writes its byte
//! in sixteen-byte scalars. Each costs the writes it moves plus a binary
//! search in the destination.

use super::Lower;
use super::consteval::{Base, CPlace, EResult, Eval, Stop, Value, bits_of};
use super::data::{MAX_WRITES, Permit, Target, Write};
use crate::bodies::Rvalue;
use crate::configuration::Platform;
use crate::names::library::{
    PTR_COPY, PTR_COPY_NONOVERLAPPING, PTR_READ, PTR_READ_UNALIGNED, PTR_WRITE, PTR_WRITE_BYTES,
    PTR_WRITE_UNALIGNED,
};
use crate::types::ty::{TyId, TyKind, UNIT};

pub(super) const READ_UNALIGNED: &str = "constant raw pointer read is unaligned";
pub(super) const WRITE_UNALIGNED: &str = "constant raw pointer write is unaligned";
const COUNTED_UNALIGNED: &str = "constant counted pointer is unaligned";
const COPY_SIZE: &str = "constant copy byte count exceeds allocation size";
const FILL_SIZE: &str = "constant fill byte count exceeds allocation size";
const COUNTED_BOUNDS: &str = "constant counted transfer exceeds allocation bounds";
const COUNTED_NO_PROVENANCE: &str = "constant counted memory access has no allocation provenance";
pub(super) const ACCESS_BOUNDS: &str = "constant byte access is outside allocation bounds";
const OVERLAP: &str = "constant copy_nonoverlapping regions overlap";
pub(super) const SHARED_WRITE: &str =
    "constant raw pointer write is derived from a shared reference";
pub(super) const STATIC_WRITE: &str = "constant execution cannot write static storage";

/// A pointer operand: a relocation's object, offset and provenance, or
/// (no relocation) an address.
#[derive(Clone, Copy)]
enum Ptr {
    At {
        target: u32,
        addend: u64,
        permit: Permit,
    },
    Address(u64),
}

impl Lower<'_> {
    /// Executes call value `id` of `e`'s body, of `ptr` function `k`
    /// (a [`crate::names::library::PTR_FNS`] index), to its result.
    pub(super) fn ev_ptr_call(&mut self, e: &Eval, id: u32, k: usize) -> EResult<Value> {
        let Rvalue::Call { args, .. } = self.b.values[e.frame.values + id as usize].rvalue else {
            return Err(Stop::Unsupported);
        };
        let args = self.arg_list(args).to_vec();
        let get = |i: usize| -> EResult<Value> {
            let o = args.get(i).ok_or(Stop::Unsupported)?;
            e.vals.get(*o).cloned().ok_or(Stop::Unsupported)
        };
        // The selected type: the first pointer's pointee.
        let first_ty =
            self.b.values[e.frame.values + *args.first().ok_or(Stop::Unsupported)? as usize].ty;
        let TyKind::Pointer { pointee, .. } = self.typed.types.kind(first_ty) else {
            return Err(Stop::Unsupported);
        };
        let layout = self.typed.layouts.get(pointee);
        let (size, align) = (layout.size, u64::from(layout.align));
        let first = pointer(&get(0)?);
        let unit = Value::default();
        match k {
            PTR_READ | PTR_READ_UNALIGNED => {
                let need = if k == PTR_READ { align } else { 1 };
                let place = self.access(first, size, ACCESS_BOUNDS)?;
                self.check_align(first, need, READ_UNALIGNED)?;
                let Some(place) = place else {
                    return Ok(unit);
                };
                self.forge_view();
                let read = self.ev_read(e, place, size)?;
                let read = self.view_read(place, pointee, size, read);
                self.check_scalar(pointee, &read)?;
                Ok(read)
            }
            PTR_WRITE | PTR_WRITE_UNALIGNED => {
                let stored = get(1)?;
                let need = if k == PTR_WRITE { align } else { 1 };
                self.access(first, size, ACCESS_BOUNDS)?;
                self.check_align(first, need, WRITE_UNALIGNED)?;
                self.write_through(first, size, (pointee, stored))?;
                Ok(unit)
            }
            PTR_COPY | PTR_COPY_NONOVERLAPPING => {
                let (dst, count) = (pointer(&get(1)?), bits_of(&get(2)?));
                let bytes = byte_count(count, size, self.platform).ok_or(Stop::Fault(COPY_SIZE))?;
                self.check_align(first, align, COUNTED_UNALIGNED)?;
                self.check_align(dst, align, COUNTED_UNALIGNED)?;
                if bytes == 0 {
                    return Ok(unit);
                }
                let source = self
                    .access(first, bytes, COUNTED_BOUNDS)?
                    .ok_or(Stop::Unsupported)?;
                self.access(dst, bytes, COUNTED_BOUNDS)?;
                let read = self.ev_read(e, source, bytes)?;
                if k == PTR_COPY_NONOVERLAPPING && self.overlap(first, dst, bytes) {
                    return Err(Stop::Fault(OVERLAP));
                }
                // Between storage of one type, padding stays padding.
                // Elsewhere its bytes are moved uninitialized.
                let count = count as u64;
                let typed = self.holds_typed(first, (pointee, count))
                    && self.holds_typed(dst, (pointee, count));
                let (stored, read) = match typed {
                    true => (pointee, read),
                    false => {
                        self.forge_view();
                        (UNIT, self.view_read(source, UNIT, bytes, read))
                    }
                };
                self.write_through(dst, bytes, (stored, read))?;
                Ok(unit)
            }
            PTR_WRITE_BYTES => {
                let (byte, count) = (bits_of(&get(1)?) as u8, bits_of(&get(2)?));
                // rustc's `write_bytes_intrinsic` checks no alignment.
                let bytes = byte_count(count, size, self.platform).ok_or(Stop::Fault(FILL_SIZE))?;
                if bytes == 0 {
                    return Ok(unit);
                }
                self.access(first, bytes, COUNTED_BOUNDS)?;
                let stored = Value::new(self.fill(pointee, byte, bytes)?);
                self.write_through(first, bytes, (UNIT, stored))?;
                Ok(unit)
            }
            // The volatile pair is runtime-only (refused before
            // evaluation).
            _ => Err(Stop::Unsupported),
        }
    }

    /// The place of the `bytes` bytes pointer `p` addresses, once its
    /// object is live and holds them (`bounds` otherwise); `None` for no
    /// bytes. An address outside every object has no provenance (the
    /// reference's messages: a counted transfer's, a typed access's).
    fn access(&self, p: Ptr, bytes: u64, bounds: &'static str) -> EResult<Option<CPlace>> {
        let Ptr::At {
            target,
            addend,
            permit,
        } = p
        else {
            return match bytes {
                0 => Ok(None),
                _ if bounds == COUNTED_BOUNDS => Err(Stop::Fault(COUNTED_NO_PROVENANCE)),
                _ => Err(Stop::Fault(super::constplace::NO_PROVENANCE)),
            };
        };
        if self.expired(target) {
            return Err(Stop::Fault(super::consteval::EXPIRED));
        }
        let (size, _) = self.object_shape(target)?;
        if addend.checked_add(bytes).is_none_or(|end| end > size) {
            return Err(Stop::Fault(bounds));
        }
        Ok((bytes > 0).then_some(CPlace {
            base: Base::Target(target),
            offset: addend,
            len: u64::MAX,
            permit,
            raw: super::consteval::Raw::No,
        }))
    }

    /// Faults with `message` unless pointer value `ptr` is aligned to
    /// `need` (a masked SIMD access's base, [`super::constsimd`]).
    pub(super) fn check_pointer_align(
        &self,
        ptr: &[Write],
        need: u64,
        message: &'static str,
    ) -> EResult<()> {
        self.check_align(pointer(ptr), need, message)
    }

    /// The `size` bytes `offset` bytes past pointer value `ptr`, read as
    /// `read_unaligned` does (a masked SIMD lane's).
    pub(super) fn ev_read_lane(
        &mut self,
        e: &Eval,
        ptr: &[Write],
        offset: u64,
        size: u64,
    ) -> EResult<Value> {
        let p = moved(pointer(ptr), offset);
        self.forge_view();
        match self.access(p, size, ACCESS_BOUNDS)? {
            Some(place) => self.ev_read(e, place, size),
            None => Ok(Value::default()),
        }
    }

    /// Writes `stored` over the `size` bytes `offset` bytes past pointer
    /// value `ptr`, as `write_unaligned` does (a masked SIMD lane's).
    pub(super) fn ev_write_lane(
        &mut self,
        ptr: &[Write],
        offset: u64,
        size: u64,
        stored: Vec<Write>,
    ) -> EResult<()> {
        let p = moved(pointer(ptr), offset);
        self.access(p, size, ACCESS_BOUNDS)?;
        self.write_through(p, size, (UNIT, Value::new(stored)))
    }

    /// Faults with `message` unless pointer `p` is aligned to `need`.
    fn check_align(&self, p: Ptr, need: u64, message: &'static str) -> EResult<()> {
        if need <= 1 || self.pointer_align(p)? >= need {
            return Ok(());
        }
        Err(Stop::Fault(message))
    }

    /// The alignment pointer `p` guarantees: its object's, lowered by
    /// its offset's.
    fn pointer_align(&self, p: Ptr) -> EResult<u64> {
        let (object, addend) = match p {
            Ptr::At { target, addend, .. } => (self.object_shape(target)?.1, addend),
            Ptr::Address(address) => (1 << 63, address),
        };
        Ok(lowered(object, addend))
    }

    /// The alignment an address `addend` bytes into object `target`
    /// guarantees (1 for an object outside the machine's storage).
    pub(super) fn address_align(&self, target: u32, addend: u64) -> u64 {
        self.object_shape(target)
            .map_or(1, |(_, align)| lowered(align, addend))
    }

    /// What is known of whether pointer values `a` and `b` are equal, as
    /// `ptr_guaranteed_cmp` numbers it: 1 when they are, 0 when they are
    /// not and 2 when only the linked program tells (rustc's
    /// `guaranteed_cmp`).
    pub(super) fn guaranteed_cmp(&self, a: &[Write], b: &[Write]) -> EResult<u8> {
        const UNKNOWN: u8 = 2;
        let (s, x, t, y) = match (pointer(a), pointer(b)) {
            (Ptr::Address(a), Ptr::Address(b)) => return Ok(u8::from(a == b)),
            // `object + addend == address` is `object + (addend - address)`
            // being null, which nothing within the object is, nor what its
            // alignment keeps from zero.
            (Ptr::At { target, addend, .. }, Ptr::Address(address))
            | (Ptr::Address(address), Ptr::At { target, addend, .. }) => {
                let (size, align) = self.address_shape(target)?;
                let offset = addend.wrapping_sub(address);
                let apart = offset <= size || offset % align != 0;
                return Ok(if apart { 0 } else { UNKNOWN });
            }
            (
                Ptr::At {
                    target: s,
                    addend: x,
                    ..
                },
                Ptr::At {
                    target: t,
                    addend: y,
                    ..
                },
            ) => (s, x, t, y),
        };
        let (first, second) = (self.address_shape(s)?, self.address_shape(t)?);
        let align = first.1.min(second.1);
        if x % align != y % align {
            return Ok(0);
        }
        let targets = &self.data.targets;
        Ok(match (&targets[s as usize], &targets[t as usize]) {
            // (A static is never merged with another; anything else may be.)
            (Target::Static(a), Target::Static(b)) if a == b => u8::from(x == y),
            (Target::Static(_), Target::Static(_)) if x < first.0 && y < second.0 => 0,
            _ => UNKNOWN,
        })
    }

    /// The size and alignment of what target `t`'s address names, a
    /// function or a method table included.
    fn address_shape(&self, t: u32) -> EResult<(u64, u64)> {
        match &self.data.targets[t as usize] {
            Target::Function(_) => Ok((0, 1)),
            Target::Table(..) => Ok((super::object::HEADER * self.word_size(), self.word_size())),
            _ => self.object_shape(t),
        }
    }

    /// The size and alignment of object `t`.
    pub(super) fn object_shape(&self, t: u32) -> EResult<(u64, u64)> {
        let ty = match &self.data.targets[t as usize] {
            Target::Object(_, ty) => *ty,
            Target::Static(def) => self.static_ty(*def),
            Target::Text(bytes) => return Ok((bytes.len() as u64, 1)),
            Target::Function(_) | Target::Table(..) => return Err(Stop::Unsupported),
        };
        let layout = self.typed.layouts.get(ty);
        Ok((layout.size, u64::from(layout.align)))
    }

    /// Whether the `bytes`-byte ranges at `a` and `b` overlap in one
    /// allocation.
    fn overlap(&self, a: Ptr, b: Ptr, bytes: u64) -> bool {
        let (
            Ptr::At {
                target: s,
                addend: x,
                ..
            },
            Ptr::At {
                target: t,
                addend: y,
                ..
            },
        ) = (a, b)
        else {
            return false;
        };
        let origin = |t: u32| self.data.origin.get(&t).copied().unwrap_or(t);
        origin(s) == origin(t) && x < y.saturating_add(bytes) && y < x.saturating_add(bytes)
    }

    /// Whether pointer `p` addresses storage made with `count` values of
    /// type `t`.
    fn holds_typed(&self, p: Ptr, (t, count): (TyId, u64)) -> bool {
        let Ptr::At { target, addend, .. } = p else {
            return false;
        };
        let storage = self.object_ty(target);
        storage.is_some_and(|s| self.typed_elements(s, addend, (t, count), count == 1))
    }

    /// Writes `stored`, of type `t` ([`UNIT`]: bytes of any type), over the
    /// `size` bytes pointer `p` addresses: a static's storage is refused,
    /// then a shared reference's or a read-only object's.
    fn write_through(&mut self, p: Ptr, size: u64, (t, stored): (TyId, Value)) -> EResult<()> {
        let Ptr::At {
            target,
            addend,
            permit,
        } = p
        else {
            return Err(Stop::Unsupported);
        };
        self.check_store(target, permit, (addend, size))?;
        let stored = self.forge_store((target, addend), t, stored)?;
        let Target::Object(value, _) = &mut self.data.targets[target as usize] else {
            return Err(Stop::Unsupported);
        };
        super::image::splice(value.writes_mut(), addend, size, &stored).ok_or(Stop::Unsupported)
    }

    /// Refuses a store of `size` bytes at `offset` of object `t` through a
    /// pointer that may write what `permit` says: a static's, then outside
    /// the permit or to a read-only object.
    pub(super) fn check_store(
        &self,
        t: u32,
        permit: Permit,
        (offset, size): (u64, u64),
    ) -> EResult<()> {
        match &self.data.targets[t as usize] {
            Target::Static(_) => Err(Stop::Fault(STATIC_WRITE)),
            _ if self.expired(t) => Err(Stop::Fault(super::consteval::EXPIRED)),
            // A completed constant's or static's memory ([`Lower::freeze`]).
            _ if self.data.frozen.contains_key(&t) => Err(Stop::Fault(STATIC_WRITE)),
            Target::Object(..) if permit == Permit::ANY && self.data.writable.contains_key(&t) => {
                Ok(())
            }
            Target::Object(..) | Target::Text(_) => {
                self.check_permit(permit, offset, size)?;
                match self.data.writable.contains_key(&t) {
                    true => Ok(()),
                    false => Err(Stop::Fault(SHARED_WRITE)),
                }
            }
            Target::Function(_) | Target::Table(..) => Err(Stop::Unsupported),
        }
    }

    /// Whether object `t`'s storage has ended.
    pub(super) fn expired(&self, t: u32) -> bool {
        !self.data.dead.is_empty() && self.data.dead.contains_key(&t)
    }

    /// Whether static `def`'s type has interior mutability.
    pub(super) fn static_interior(&self, def: u32) -> bool {
        let t: TyId = self.static_ty(def);
        t != crate::names::NONE && self.typed.layouts.get(t).interior_mutable()
    }
}

/// Alignment `align` lowered by an offset of `addend` bytes.
pub(super) fn lowered(align: u64, addend: u64) -> u64 {
    if addend == 0 {
        align
    } else {
        align.min(1 << addend.trailing_zeros())
    }
}

/// Pointer `p` moved `offset` bytes within its object.
fn moved(p: Ptr, offset: u64) -> Ptr {
    match p {
        Ptr::At {
            target,
            addend,
            permit,
        } => Ptr::At {
            target,
            addend: addend.wrapping_add(offset),
            permit,
        },
        Ptr::Address(address) => Ptr::Address(address.wrapping_add(offset)),
    }
}

/// The pointer value `value` holds.
fn pointer(value: &[Write]) -> Ptr {
    match value.iter().find(|w| w.offset == 0) {
        Some(w) => match w.target() {
            Some((target, addend)) => Ptr::At {
                target,
                addend,
                permit: w.permit(),
            },
            None => Ptr::Address(w.bits as u64),
        },
        None => Ptr::Address(0),
    }
}

/// The bytes `count` elements of `size` bytes span, unless they exceed
/// an allocation's largest size (the target's `isize::MAX`).
fn byte_count(count: u128, size: u64, on: Platform) -> Option<u64> {
    let bytes = count.checked_mul(u128::from(size))?;
    (bytes < 1 << (8 * on.word() - 1)).then_some(bytes as u64)
}

impl Lower<'_> {
    /// `bytes` bytes of value `byte` over elements of type `t`, as the
    /// scalars of each element's leaves (so the data a constant holds is
    /// typed as the reference's: a `u32` field one `u32`); an element
    /// without leaves (an enum, a union) as sixteen-byte scalars.
    fn fill(&self, t: TyId, byte: u8, bytes: u64) -> EResult<Vec<Write>> {
        if byte == 0 {
            return Ok(Vec::new());
        }
        let size = self.typed.layouts.get(t).size.max(1);
        let mut leaves = Vec::new();
        let limit = MAX_WRITES as usize;
        if self.leaves(t, &mut leaves, limit).is_none() {
            leaves = (0..size.div_ceil(16))
                .map(|i| (16 * i, (size - 16 * i).min(16)))
                .collect();
        }
        let count = bytes / size;
        if count.saturating_mul(leaves.len() as u64) > MAX_WRITES {
            return Err(Stop::Unsupported);
        }
        let word = u128::from_le_bytes([byte; 16]);
        let mut out = Vec::with_capacity((count as usize) * leaves.len());
        for i in 0..count {
            out.extend(leaves.iter().map(|&(offset, width)| Write {
                offset: i * size + offset,
                bytes: width as u8,
                bits: if width == 16 {
                    word
                } else {
                    word & ((1u128 << (8 * width)) - 1)
                },
            }));
        }
        Ok(out)
    }

    /// Pushes to `out` the scalar leaves (offset, width) of a value of
    /// type `t`, by offset: its integers, floats, `bool`s, `char`s and
    /// thin pointers through tuple, struct and array fields; `None` with
    /// an enum, a union or another kind, or past `limit` leaves.
    fn leaves(&self, t: TyId, out: &mut Vec<(u64, u64)>, limit: usize) -> Option<()> {
        let (types, adts, layouts) = (&self.typed.types, &self.typed.adts, &self.typed.layouts);
        let mut stack = vec![(t, 0u64)];
        while let Some((t, at)) = stack.pop() {
            let fields: Vec<TyId> = match types.kind(t) {
                TyKind::Tuple(list) => types.list(list).to_vec(),
                TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                } => {
                    let (stride, len) = (
                        layouts.get(elem).size,
                        u64::from(len_lo) | u64::from(len_hi) << 32,
                    );
                    if len > limit as u64 {
                        return None;
                    }
                    stack.extend((0..len).rev().map(|i| (elem, at + i * stride)));
                    continue;
                }
                TyKind::Adt { .. } => match adts.of_ty(types, t).map(|a| &adts.adts[a as usize]) {
                    Some(a) if !a.is_enum && !a.is_union => {
                        adts.variant_fields(a.first).iter().map(|f| f.ty).collect()
                    }
                    _ => return None,
                },
                TyKind::Pointer { .. } | TyKind::Reference { .. } if !self.is_wide(t) => {
                    out.push((at, self.word_size()));
                    continue;
                }
                // A primitive but `str`.
                TyKind::Prim(_) if t != crate::types::ty::STR => {
                    out.push((at, layouts.get(t).size));
                    continue;
                }
                _ => return None,
            };
            let mut parts: Vec<(u64, TyId)> = fields
                .iter()
                .enumerate()
                .map(|(i, &f)| (at + layouts.offset(t, i as u32), f))
                .collect();
            parts.sort_unstable_by_key(|p| std::cmp::Reverse(p.0));
            stack.extend(parts.into_iter().map(|(offset, f)| (f, offset)));
            if out.len() + stack.len() > limit {
                return None;
            }
        }
        Some(())
    }
}
