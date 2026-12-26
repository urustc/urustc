//! Wide references: slice and `str` references are the course's
//! 16-byte, eight-aligned pointer/length object (the length counts
//! elements or UTF-8 bytes), handled like any other object value:
//! copied with `copyobj` and passed and returned by address.
//!
//! A slice or `str` place is only ever reached through a dereference or a
//! pattern's subslice, so each such projection records its length
//! ([`Meta`]): the dereference loads the pointer, then byte 8 of the wide
//! reference, once (`pattern-native/lengths`: an exact-length pattern's
//! captures still load it); a subslice computes its own. An index bound
//! check, a pattern's length test or from-end element and a reborrow use
//! that operand. A borrow whose type is wide builds a fresh pair: the
//! place's address, then its length (an array's constant length when the
//! borrow unsizes).
//!
//! Text literals address read-only data: one global per distinct byte
//! content, created at the first use. A `str` literal's value is a fresh
//! pair of that address and the byte length; a byte string literal's is
//! the thin address of its array.

use super::aggr::{Addr, At, align_at};
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::bodies::{Place, ProjKind};
use crate::lowered::{BinOp, ConvOp, Inst, Operand, Pred, Term, Ty};
use crate::names::NONE;
use crate::syntax::{LitId, LitValue};
use crate::types::ty::{TyId, TyKind};

/// Where a slice or `str` place's length comes from.
#[derive(Clone, Copy, Debug)]
pub enum Meta {
    /// Not a slice place (or not formed yet).
    None,
    /// The place's length, loaded or computed when it was projected.
    Len(Operand),
}

impl Lower<'_> {
    /// The bytes of a pointer, and where a wide one's metadata starts.
    pub(super) fn word_size(&self) -> u64 {
        self.platform.word()
    }

    pub(super) fn word_align(&self) -> u32 {
        self.platform.word() as u32
    }

    /// The word `offset` as a distance between addresses, which has a sign.
    pub(super) fn signed_word(&self, offset: u64) -> u64 {
        match self.word_size() {
            4 => i64::from(offset as i32) as u64,
            _ => offset,
        }
    }

    /// `address` within the address space.
    pub(super) fn wrapped_word(&self, address: u64) -> u64 {
        match self.word_size() {
            4 => u64::from(address as u32),
            _ => address,
        }
    }

    /// The value `word`, of type `usize`.
    pub(super) fn word_value(&self, word: u64) -> super::consteval::Value {
        super::consteval::Value::scalar(u128::from(word), self.word_align())
    }

    /// The size and the alignment of a wide pointer.
    pub(super) fn wide_shape(&self) -> (u64, u32) {
        (2 * self.word_size(), self.word_align())
    }

    /// A slot for a wide pointer.
    pub(super) fn wide_slot(&mut self) -> u32 {
        let (size, align) = self.wide_shape();
        self.obj_slot(size, align)
    }

    /// What a wide pointer that passes whole is ([`super::compact`]).
    pub(super) fn wide_scalar(&self) -> Ty {
        match self.word {
            Ty::I64 => Ty::I128,
            _ => Ty::I64,
        }
    }

    /// The result of a comparison, which LowIR says is an `i64`, as a word.
    pub(super) fn truth_word(&mut self, truth: Operand) -> Operand {
        let op = match self.word {
            Ty::I64 => ConvOp::Zext,
            _ => ConvOp::Trunc,
        };
        self.convert(op, self.word, Ty::I64, truth)
    }

    /// Whether `t` is a reference to an unsized referent: a slice or
    /// `str`, or a struct whose tail parameter is such
    /// (`factory-slice-context`). The pointee of alloc's `Box` type
    /// `t`, whose dereference is a builtin place.
    pub(super) fn box_pointee(&self, t: TyId) -> Option<TyId> {
        match self.typed.types.kind(t) {
            TyKind::Adt { def, targs, .. } if def == self.k.owned_box_def() => {
                self.typed.types.list(targs).first().copied()
            }
            _ => None,
        }
    }

    pub(super) fn is_wide(&self, t: TyId) -> bool {
        match self.typed.types.kind(t) {
            // A raw pointer to one carries the same metadata.
            TyKind::Reference { referent, .. }
            | TyKind::Pointer {
                pointee: referent, ..
            } => !self.typed.types.is_thin(referent),
            _ => false,
        }
    }

    /// The length of slice or `str` place `place`, recorded when it was
    /// projected.
    pub(super) fn place_len(&mut self, frame: Frame, place: Place, node: u32) -> LResult<Operand> {
        let meta = match place {
            Place::Projection(p) => self.f.proj_meta[p as usize],
            _ => Meta::None,
        };
        match meta {
            Meta::Len(len) => Ok(len),
            Meta::None => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    /// Loads the metadata of the wide reference at `wide` for the
    /// unsized place projection `id` (of type `referent`) dereferences:
    /// a slice's length, an object's vtable address.
    pub(super) fn deref_len(&mut self, frame: Frame, id: u32, wide: At, referent: TyId) {
        let at = self.offset_at(frame, wide, self.word_size());
        let len = self.load_at(frame, self.meta_ty(referent), at);
        self.f.proj_meta[id as usize] = Meta::Len(len);
    }

    /// The address and the metadata, of type `meta`, of wide pointer value
    /// `v`.
    pub(super) fn wide_words(
        &mut self,
        frame: Frame,
        v: u32,
        meta: Ty,
        node: u32,
    ) -> LResult<(Operand, Operand)> {
        let at = At {
            addr: Addr::Ptr(self.object_address(frame, v, node)?),
            align: self.word_align(),
        };
        let data = self.load_at(frame, Ty::Ptr, at);
        let at = self.offset_at(frame, at, self.word_size());
        Ok((data, self.load_at(frame, meta, at)))
    }

    /// The metadata type of a wide reference to unsized `t`: an object's
    /// (or an object-tailed struct's) vtable address, else a length.
    pub(super) fn meta_ty(&self, t: TyId) -> Ty {
        let types = &self.typed.types;
        let tail = match types.kind(t) {
            TyKind::Adt { .. } => self.typed.adts.sized_tail(types, t),
            _ => t,
        };
        match types.kind(tail) {
            TyKind::Dynamic { .. } => Ty::Ptr,
            _ => self.word,
        }
    }

    /// A slice pattern's selection `kind` from the slice place `place`
    /// at `base`: a constant element's byte offset; the element
    /// `offset` from the end at `(len - offset) * size`; a subslice at
    /// the prefix's byte offset, its length `len - prefix - suffix`
    /// computed first.
    pub(super) fn slice_select(
        &mut self,
        frame: Frame,
        (id, kind, place): (u32, ProjKind, Place),
        base: At,
        node: u32,
    ) -> LResult<At> {
        let elem = match self.typed.types.kind(self.place_type(frame, place)) {
            TyKind::Slice(elem) => self.typed.layouts.get(elem),
            _ => return Err(self.error(frame, node, UNSUPPORTED)),
        };
        let offset = match kind {
            ProjKind::Element(at) => Some(u64::from(at) * elem.size),
            ProjKind::FromEnd { offset, .. } => {
                let len = self.place_len(frame, place, node)?;
                let back = self.p.int(u128::from(offset));
                let index = self.bin(BinOp::Sub, self.word, len, back);
                let stride = self.p.int(u128::from(elem.size));
                let bytes = self.bin(BinOp::Mul, self.word, index, stride);
                let p = self.ptr(frame, base);
                let dst = self.temp();
                self.emit(Inst::Index {
                    dst,
                    base: p,
                    offset: bytes,
                });
                return Ok(At {
                    addr: Addr::Ptr(Operand::Temp(dst)),
                    align: base.align.min(elem.align),
                });
            }
            ProjKind::Subslice { prefix, suffix } => {
                let len = self.place_len(frame, place, node)?;
                let cut = self.p.int(u128::from(prefix) + u128::from(suffix));
                let rest = self.bin(BinOp::Sub, self.word, len, cut);
                self.f.proj_meta[id as usize] = Meta::Len(rest);
                Some(u64::from(prefix) * elem.size)
            }
            _ => None,
        };
        let Some(offset) = offset else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let align = align_at(base.align, offset);
        if offset == 0 {
            return Ok(At { align, ..base });
        }
        let p = self.ptr(frame, base);
        let dst = self.temp();
        let offset = self.p.int(u128::from(offset));
        self.emit(Inst::Index {
            dst,
            base: p,
            offset,
        });
        Ok(At {
            addr: Addr::Ptr(Operand::Temp(dst)),
            align,
        })
    }

    /// Projection `id`'s subslice of the array or slice place `place` at
    /// `base` between `bounds` ([`ProjKind::Range`]): one check of `start
    /// <= end <= len`, then the address `start` elements on and the
    /// length `end - start`.
    pub(super) fn range_select(
        &mut self,
        frame: Frame,
        (id, bounds, place): (u32, (u32, u32), Place),
        base: At,
        node: u32,
    ) -> LResult<At> {
        let (elem, len) = match self.typed.types.kind(self.place_type(frame, place)) {
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                (elem, self.p.int(u128::from(len)))
            }
            TyKind::Slice(elem) => (elem, self.place_len(frame, place, node)?),
            _ => return Err(self.error(frame, node, UNSUPPORTED)),
        };
        let (start, end) = match bounds {
            (range, NONE) => {
                let ty = self.place_type(frame, Place::Temporary(range));
                let range = self.place_at(frame, Place::Temporary(range), node)?;
                let [start, end] = [0, 1].map(|field| {
                    let offset = self.typed.layouts.offset(ty, field);
                    let at = self.offset_at(frame, range, offset);
                    self.load_at(frame, self.word, at)
                });
                (start, end)
            }
            (start, end) => {
                let start = self.operand(frame, start, node)?;
                (start, self.operand(frame, end, node)?)
            }
        };
        let reversed = self.cmp(Pred::Ugt, self.word, start, end);
        let past = self.cmp(Pred::Ugt, self.word, end, len);
        let out = self.bin(BinOp::Or, Ty::I1, reversed, past);
        self.guard(out, super::runtime::Check::Bounds(end, len));
        let rest = self.bin(BinOp::Sub, self.word, end, start);
        self.f.proj_meta[id as usize] = Meta::Len(rest);
        let elem = self.typed.layouts.get(elem);
        let stride = self.p.int(u128::from(elem.size));
        let offset = self.bin(BinOp::Mul, self.word, start, stride);
        let p = self.ptr(frame, base);
        let dst = self.temp();
        self.emit(Inst::Index {
            dst,
            base: p,
            offset,
        });
        Ok(At {
            addr: Addr::Ptr(Operand::Temp(dst)),
            align: base.align.min(elem.align),
        })
    }

    /// A fresh wide reference of `data` and `len`: the pointer, then the
    /// length.
    pub(super) fn wide(&mut self, frame: Frame, data: Operand, len: Operand) -> u32 {
        self.wide_with(frame, data, len, self.word)
    }

    /// A fresh wide reference of `data` and metadata `meta` of type `ty`.
    pub(super) fn wide_with(&mut self, frame: Frame, data: Operand, meta: Operand, ty: Ty) -> u32 {
        let slot = self.wide_slot();
        self.store_scalar_at(
            frame,
            Ty::Ptr,
            data,
            At {
                addr: Addr::Slot(slot),
                align: self.word_align(),
            },
        );
        let at = self.slot_field(slot, self.word_align(), self.word_size());
        self.store_scalar_at(frame, ty, meta, at);
        slot
    }

    /// The wide pointer `value` that a pointer conversion of `inner`
    /// builds: a wide source's own pair, or a thin source's address
    /// with the length of the array its pointee's struct tails hold.
    pub(super) fn wide_cast(
        &mut self,
        frame: Frame,
        value: u32,
        inner: u32,
        node: u32,
    ) -> LResult<Option<Operand>> {
        let (from, operand) = self.val(frame, inner);
        if self.is_wide(from) {
            let pair = self.f.val_slots[inner as usize];
            self.f.val_slots[value as usize] =
                self.object_cast_upcast(frame, value, pair).unwrap_or(pair);
            return Ok(operand);
        }
        let pointee = match self.typed.types.kind(from) {
            TyKind::Reference { referent, .. }
            | TyKind::Pointer {
                pointee: referent, ..
            } => referent,
            _ => return Err(self.error(frame, node, UNSUPPORTED)),
        };
        // An object's vtable.
        if let (Some(data), Some(meta)) = (operand, self.object_meta(frame, value)) {
            self.f.val_slots[value as usize] = self.wide_with(frame, data, meta, Ty::Ptr);
            return Ok(None);
        }
        let (Some(data), Some(len)) = (operand, self.tail_len(pointee)) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        self.f.val_slots[value as usize] = self.wide(frame, data, len);
        Ok(None)
    }

    /// The wide reference a reference cast's unsizing `value` of its
    /// operand `inner`'s address builds: the referent's constant tail
    /// length, or an object's vtable (`nominal-reference-casts`).
    pub(super) fn wide_retype(
        &mut self,
        frame: Frame,
        value: u32,
        inner: u32,
        node: u32,
    ) -> LResult<Option<Operand>> {
        let from = self.b.values[frame.values + inner as usize].ty;
        let TyKind::Reference { referent, .. } = self.typed.types.kind(from) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let data = self.operand(frame, inner, node)?;
        if let Some(meta) = self.object_meta(frame, value) {
            self.f.val_slots[value as usize] = self.wide_with(frame, data, meta, Ty::Ptr);
            return Ok(None);
        }
        let Some(len) = self.tail_len(referent) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        self.f.val_slots[value as usize] = self.wide(frame, data, len);
        Ok(None)
    }

    /// Comparison `op` of wide raw pointers `left` and `right`: each
    /// one's address, then its length, are loaded; equality is both
    /// parts', an ordering compares the address before the length.
    pub(super) fn wide_compare(
        &mut self,
        frame: Frame,
        op: crate::syntax::BinOp,
        (left, right): (u32, u32),
        node: u32,
    ) -> LResult<Operand> {
        use crate::syntax::BinOp as Op;
        let mut parts = [(Operand::Temp(0), Operand::Temp(0)); 2];
        for (part, value) in parts.iter_mut().zip([left, right]) {
            let slot = self.f.val_slots[value as usize];
            if slot == crate::names::NONE {
                return Err(self.error(frame, node, UNSUPPORTED));
            }
            let data = self.load(Ty::Ptr, slot);
            let at = self.slot_field(slot, self.word_align(), self.word_size());
            *part = (data, self.load_at(frame, self.word, at));
        }
        let [(a, m), (b, n)] = parts;
        let (len_pred, strict) = match op {
            Op::Eq => (Pred::Eq, None),
            Op::Ne => (Pred::Ne, None),
            Op::Lt => (Pred::Ult, Some(Pred::Ult)),
            Op::Le => (Pred::Ule, Some(Pred::Ult)),
            Op::Gt => (Pred::Ugt, Some(Pred::Ugt)),
            _ => (Pred::Uge, Some(Pred::Ugt)),
        };
        let lens = self.cmp(len_pred, self.word, m, n);
        let truth = match strict {
            None if op == Op::Ne => {
                let addrs = self.cmp(Pred::Ne, Ty::Ptr, a, b);
                self.bin(BinOp::Or, Ty::I64, addrs, lens)
            }
            None => {
                let addrs = self.cmp(Pred::Eq, Ty::Ptr, a, b);
                self.bin(BinOp::And, Ty::I64, addrs, lens)
            }
            Some(pred) => {
                let same = self.cmp(Pred::Eq, Ty::Ptr, a, b);
                let tie = self.bin(BinOp::And, Ty::I64, same, lens);
                let before = self.cmp(pred, Ty::Ptr, a, b);
                self.bin(BinOp::Or, Ty::I64, before, tie)
            }
        };
        Ok(self.convert(ConvOp::Trunc, Ty::I1, Ty::I64, truth))
    }

    /// The constant length of the array that sized type `t`'s struct
    /// tails hold, if any: an unsizing conversion's metadata.
    pub(super) fn tail_len(&mut self, t: TyId) -> Option<Operand> {
        let tail = self.typed.adts.sized_tail(&self.typed.types, t);
        match self.typed.types.kind(tail) {
            TyKind::Array { len_lo, len_hi, .. } => Some(
                self.p
                    .int(u128::from(u64::from(len_lo) | u64::from(len_hi) << 32)),
            ),
            _ => None,
        }
    }

    /// The wide reference a borrow of `place` with address `data` builds: an
    /// array's constant length when the borrow unsizes (the array a struct's
    /// actual final field holds), else the slice or `str` place's own length.
    pub(super) fn wide_borrow(
        &mut self,
        frame: Frame,
        place: Place,
        data: Operand,
        node: u32,
    ) -> LResult<u32> {
        let place_ty = self.place_type(frame, place);
        let tail = self.typed.adts.sized_tail(&self.typed.types, place_ty);
        let len = match self.typed.types.kind(tail) {
            TyKind::Array { len_lo, len_hi, .. } => self
                .p
                .int(u128::from(u64::from(len_lo) | u64::from(len_hi) << 32)),
            _ => self.place_len(frame, place, node)?,
        };
        let ty = self.meta_ty(place_ty);
        Ok(self.wide_with(frame, data, len, ty))
    }

    /// Whether the `str` place `place` holds exactly pattern checking's
    /// text value `text` (`pattern-native/text-bytes`): an empty text
    /// compares the length; another compares it, then each byte against
    /// the text's data global in a loop of fresh blocks over an index
    /// and a result slot, continuing in the block that loads the result.
    pub(super) fn text_eq(
        &mut self,
        frame: Frame,
        place: Place,
        text: u32,
        node: u32,
    ) -> LResult<Operand> {
        let len = self.place_len(frame, place, node)?;
        let bytes = self.typed.patterns.text(text);
        let n = bytes.len() as u64;
        if n == 0 {
            let zero = self.p.int(0);
            let same = self.cmp(Pred::Eq, self.word, len, zero);
            return Ok(self.convert(ConvOp::Trunc, Ty::I1, Ty::I64, same));
        }
        let at = self.place_at(frame, place, node)?;
        let data = self.ptr(frame, at);
        let count = self.p.int(u128::from(n));
        let same_len = self.cmp(Pred::Eq, self.word, len, count);
        let global = self.text_global(self.typed.patterns.text(text));
        let expected = self.temp();
        self.emit(Inst::DataAddr {
            dst: expected,
            data: global,
        });
        let (index, result) = (self.slot(self.word), self.slot(Ty::I1));
        let zero = self.p.int(0);
        self.emit(Inst::Store {
            ty: self.word,
            value: zero,
            slot: index,
        });
        let no = self.p.int(0);
        self.emit(Inst::Store {
            ty: Ty::I1,
            value: no,
            slot: result,
        });
        let (bytes_block, next, yes, done) =
            (self.label(), self.label(), self.label(), self.label());
        self.terminate(Term::Branch {
            cond: same_len,
            then: bytes_block,
            els: done,
        });
        self.start(bytes_block);
        let k = self.load(self.word, index);
        let left = self.byte_at(data, k);
        let right = self.byte_at(Operand::Temp(expected), k);
        let x = self.load_byte(left);
        let y = self.load_byte(right);
        let equal = self.cmp(Pred::Eq, Ty::U8, x, y);
        self.terminate(Term::Branch {
            cond: equal,
            then: next,
            els: done,
        });
        self.start(next);
        let one = self.p.int(1);
        let k1 = self.bin(BinOp::Add, self.word, k, one);
        self.emit(Inst::Store {
            ty: self.word,
            value: k1,
            slot: index,
        });
        let last = self.cmp(Pred::Eq, self.word, k1, count);
        self.terminate(Term::Branch {
            cond: last,
            then: yes,
            els: bytes_block,
        });
        self.start(yes);
        let yes_value = self.p.int(1);
        self.emit(Inst::Store {
            ty: Ty::I1,
            value: yes_value,
            slot: result,
        });
        self.terminate(Term::Jump(done));
        self.start(done);
        Ok(self.load(Ty::I1, result))
    }

    /// The address of byte `k` from `base`.
    fn byte_at(&mut self, base: Operand, k: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Index {
            dst,
            base,
            offset: k,
        });
        Operand::Temp(dst)
    }

    /// The byte at address `ptr`.
    fn load_byte(&mut self, ptr: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::LoadPtr {
            dst,
            ty: Ty::U8,
            ptr,
        });
        Operand::Temp(dst)
    }

    /// A text literal of type `t`: the address of its bytes' data global,
    /// paired with the byte length for a `str`. Returns the operand or
    /// the wide reference's slot.
    pub(super) fn text(
        &mut self,
        frame: Frame,
        t: TyId,
        lit: u32,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let bytes = match frame.file >= crate::bodies::IMPORTED_FILE {
            // An imported template's literal is a text value, a C
            // string's with its terminator (version 24).
            true => std::borrow::Cow::Borrowed(self.typed.patterns.text(lit)),
            false => {
                let source = &self.k.files[frame.file as usize];
                let (text, nul) = match *source.ast.literal(LitId(lit)) {
                    LitValue::Str(text) | LitValue::ByteStr(text) => (text, false),
                    // A C string's data and length include its terminator.
                    LitValue::CStr(text) => (text, true),
                    _ => return Err(self.error(frame, node, UNSUPPORTED)),
                };
                let mut bytes = std::borrow::Cow::Borrowed(source.ast.text(&source.text, text));
                if nul {
                    bytes.to_mut().push(0);
                }
                bytes
            }
        };
        self.text_value(frame, t, &bytes)
    }

    /// A text constant `bytes` as a `t` value: its data address, or a
    /// wide pointer with its length.
    pub(super) fn text_value(
        &mut self,
        frame: Frame,
        t: TyId,
        bytes: &[u8],
    ) -> LResult<(Option<Operand>, u32)> {
        let len = bytes.len() as u64;
        let data = self.text_global(bytes);
        let dst = self.temp();
        self.emit(Inst::DataAddr { dst, data });
        if !self.is_wide(t) {
            return Ok((Some(Operand::Temp(dst)), crate::names::NONE));
        }
        let len = self.p.int(u128::from(len));
        Ok((None, self.wide(frame, Operand::Temp(dst), len)))
    }
}
