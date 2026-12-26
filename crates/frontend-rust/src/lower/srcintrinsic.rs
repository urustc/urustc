//! Declared intrinsics in the constant machine: a source core's
//! bodiless `#[rustc_intrinsic]` functions a client's constants call,
//! executed by kernel name over the call's selected type arguments.
//!
//! `offset_of::<T>(variant, field)` is the byte offset of field `field` of
//! variant `variant` of aggregate `T` in its layout; `size_of::<T>()` and
//! `align_of::<T>()` a sized type's size and alignment; `ctpop`, `ctlz` and
//! `cttz` an integer's bit counts over its width; `type_id::<T>()` `T`'s
//! identity hash; `size_of_val` and `align_of_val` the referent's, an unsized
//! one's from its pointer's metadata; `ptr_metadata::<P, M>(ptr)` a slice or
//! `str` pointer's length word (a thin pointer's `()`) and
//! `aggregate_raw_ptr` the pointer of a data pointer and that word;
//! `transmute` its operand's bytes; the integer arithmetic intrinsics are
//! [`super::intintrinsic`]'s; `read_via_copy`, `write_via_move`, `copy`,
//! `copy_nonoverlapping` and `write_bytes` the course `ptr` transfers
//! ([`super::constptr`]); `assert_zero_valid`,
//! `assert_mem_uninitialized_valid` and `assert_inhabited` of an inhabited
//! type nothing; `simd_splat::<V, E>(x)` `x`'s bits in each lane;
//! `needs_drop::<T>()` whether destroying a `T` runs code; the `f32`/`f64`
//! rounding, `fma`, `fabs`, `copysign` and number min/max kernels
//! [`super::floatintrinsic::const_float`]'s; `offset::<P, D>(ptr, count)` and
//! `arith_offset::<T>(ptr, count)` (zmij's `POW10_MINOR.as_ptr().add(i)`
//! tables) the pointer moved by `count` elements, its relocation's addend or
//! its address (bounds are a read's to check); `ptr_guaranteed_cmp` what is
//! known of two addresses ([`super::constptr`]); the `simd_*` lane kernels
//! [`super::constsimd`]'s. Any other intrinsic stops the evaluation as
//! outside the profile.

use super::Lower;
use super::consteval::{EResult, Eval, Stop, Value, bits_of, float_binary, float_bytes, push_len};
use super::data::{Target, Write};
use crate::bodies::Rvalue;
use crate::names::library::{
    PTR_COPY, PTR_COPY_NONOVERLAPPING, PTR_READ, PTR_WRITE, PTR_WRITE_BYTES,
};
use crate::types::constintrinsic::algebraic;
use crate::types::layout::INHABITED;
use crate::types::ty::{TyId, TyKind};

/// The reference's fault for a field ordinal past the variant's.
const FIELD_BOUNDS: &str = "source offset_of field ordinal is out of bounds";

impl Lower<'_> {
    /// The value of call `id` of `e`'s body, a call of the declared
    /// intrinsic function item `item`.
    pub(super) fn ev_source_intrinsic(&mut self, e: &Eval, id: u32, item: TyId) -> EResult<Value> {
        let TyKind::FnItem { def, targs, .. } = self.typed.types.kind(item) else {
            return Err(Stop::Unsupported);
        };
        let Rvalue::Call { args, .. } = self.b.values[e.frame.values + id as usize].rvalue else {
            return Err(Stop::Unsupported);
        };
        let name = self.k.name(self.k.defs[def as usize].name);
        match (name, self.arg_list(args)) {
            ("ptr_metadata", _) => return self.ev_ptr_metadata(e, targs, args),
            ("aggregate_raw_ptr", &[data, meta]) => {
                return self.ev_aggregate_raw_ptr(e, targs, data, meta);
            }
            // A transmute keeps its operand's bytes (the typer checked the
            // sizes; `usize::from_ne_bytes`).
            ("transmute" | "transmute_unchecked", &[x]) => {
                let from = self.b.values[e.frame.values + x as usize].ty;
                let to = self.b.values[e.frame.values + id as usize].ty;
                let x = e.vals.get(x).cloned().ok_or(Stop::Unsupported)?;
                return self.ev_transmute(from, to, x);
            }
            // The pointer transfers are the course `ptr` functions'
            // (core's `ptr::write_bytes` in `mem::zeroed`).
            ("read_via_copy", _) => return self.ev_ptr_call(e, id, PTR_READ),
            ("write_via_move", _) => return self.ev_ptr_call(e, id, PTR_WRITE),
            ("copy", _) => return self.ev_ptr_call(e, id, PTR_COPY),
            ("copy_nonoverlapping", _) => return self.ev_ptr_call(e, id, PTR_COPY_NONOVERLAPPING),
            ("write_bytes", _) => return self.ev_ptr_call(e, id, PTR_WRITE_BYTES),
            ("offset" | "arith_offset", &[ptr, count]) => {
                let list = self.typed.types.list(targs);
                let t = *list.first().ok_or(Stop::Unsupported)?;
                let delta_ty = list.get(1).copied();
                let pointee = match (name, self.typed.types.kind(t)) {
                    ("offset", TyKind::Pointer { pointee, .. }) => pointee,
                    ("offset", _) => return Err(Stop::Unsupported),
                    _ => t,
                };
                let (ptr, count) = (
                    e.vals.get(ptr).ok_or(Stop::Unsupported)?,
                    e.vals.get(count).ok_or(Stop::Unsupported)?,
                );
                if name == "offset" {
                    return self.ev_checked_offset(pointee, delta_ty, ptr, bits_of(count) as u64);
                }
                return self.ev_offset(pointee, ptr, bits_of(count) as u64);
            }
            ("ptr_guaranteed_cmp", &[a, b]) => {
                let (a, b) = (
                    e.vals.get(a).ok_or(Stop::Unsupported)?,
                    e.vals.get(b).ok_or(Stop::Unsupported)?,
                );
                let known = self.guaranteed_cmp(a, b)?;
                return Ok(Value::scalar(u128::from(known), 1));
            }
            // The enum behind the reference's tag (`mem::discriminant`).
            ("discriminant_value", &[p]) => {
                let t = self.typed.types.list(targs).first().copied();
                let t = t.ok_or(Stop::Unsupported)?;
                let p = e.vals.get(p).ok_or(Stop::Unsupported)?;
                let place = self.raw_place(p, t, u64::MAX).ok_or(Stop::Unsupported)?;
                let result = self.b.values[e.frame.values + id as usize].ty;
                let bytes = self.typed.layouts.get(result).size as u32;
                return self.ev_discriminant_value(e, (t, place), bytes);
            }
            ("size_of_val" | "align_of_val", &[p]) => {
                let t = self.typed.types.list(targs).first().copied();
                let p = e.vals.get(p).ok_or(Stop::Unsupported)?;
                let (size, align) = self.ev_value_shape(t.ok_or(Stop::Unsupported)?, p)?;
                let value = if name == "size_of_val" { size } else { align };
                return Ok(self.word_value(value));
            }
            // The lane kernels ([`super::constsimd`]).
            (n, _) if n.starts_with("simd_") => {
                let targs = self.typed.types.list(targs).to_vec();
                let result = self.b.values[e.frame.values + id as usize].ty;
                let args = self.arg_list(args).to_vec();
                if let Some(value) = self.ev_simd_intrinsic(e, n, (&targs, result), &args)? {
                    return Ok(value);
                }
            }
            _ => {}
        }
        let args: Vec<u128> = (self.arg_list(args).iter())
            .map(|o| e.vals.get(*o).map(|v| bits_of(v)).ok_or(Stop::Unsupported))
            .collect::<EResult<_>>()?;
        let targs = self.typed.types.list(targs).to_vec();
        let result = self.b.values[e.frame.values + id as usize].ty;
        if let Some(value) = self.ev_int_intrinsic(name, (&targs, result), &args)? {
            return Ok(value);
        }
        // core's `const fn` float methods.
        if let (Some(op), &[t], &[x, y]) = (algebraic(name), &targs[..], &args[..]) {
            let bytes = float_bytes(t).ok_or(Stop::Unsupported)?;
            let value = float_binary(op, bytes, x, y, bytes);
            return value.ok_or(Stop::Unsupported);
        }
        if let Some((bits, bytes)) = super::floatintrinsic::const_float(name, &targs, &args) {
            return Ok(Value::scalar(bits, bytes));
        }
        match (name, targs.as_slice(), args.as_slice()) {
            ("overflow_checks", [], []) => Ok(Value::scalar(1, 1)),
            ("offset_of", &[t], &[variant, field]) => {
                Ok(self.word_value(self.field_offset(t, variant, field)?))
            }
            // An integer's bit counts over its width (`u32::BITS`).
            ("ctpop" | "ctlz" | "cttz", &[t], &[x]) => {
                let width = crate::types::ty::as_int(t)
                    .ok_or(Stop::Unsupported)?
                    .bits(self.platform);
                let x = if width == 128 {
                    x
                } else {
                    x & ((1u128 << width) - 1)
                };
                let count = match self.k.name(self.k.defs[def as usize].name) {
                    "ctpop" => x.count_ones(),
                    "ctlz" => x.leading_zeros() - (128 - width),
                    _ => x.trailing_zeros().min(width),
                };
                Ok(Value::scalar(u128::from(count), 4))
            }
            // A validity assertion of an inhabited type holds
            // (`mem::zeroed`); an uninhabited one's is outside the
            // machine.
            (
                "assert_zero_valid" | "assert_mem_uninitialized_valid" | "assert_inhabited",
                &[t],
                &[],
            ) if self.typed.layouts.get(t).flags & INHABITED != 0 => Ok(Value::default()),
            // A vector of one scalar lane value (core's `Simd::splat`
            // constants).
            ("simd_splat", &[v, lane], &[x]) => {
                let (size, width) = (
                    self.typed.layouts.get(v).size,
                    self.typed.layouts.get(lane).size,
                );
                if width == 0 || width > 16 || size % width != 0 {
                    return Err(Stop::Unsupported);
                }
                let lanes = (0..size / width).filter(|_| x != 0);
                Ok(Value::new(
                    lanes
                        .map(|i| Write {
                            offset: i * width,
                            bytes: width as u8,
                            bits: x,
                        })
                        .collect(),
                ))
            }
            // A type's name, a `&'static str` ([`super::typename`]).
            ("type_name", &[t], &[]) => {
                let name = self.type_name(t).into_bytes();
                let len = name.len() as u64;
                let text = self.target(Target::Text(name.into()));
                let mut out = vec![Write::reloc(0, text, 0, self.platform)];
                push_len(&mut out, len, self.platform);
                Ok(Value::new(out))
            }
            // A type's identity as `TypeId`'s two words
            // ([`super::typename`]).
            ("type_id", &[t], &[]) => {
                let Rvalue::Call { callee, .. } =
                    self.b.values[e.frame.values + id as usize].rvalue
                else {
                    return Err(Stop::Unsupported);
                };
                let bits = self.type_id_bits(e.frame.values as u32 + callee, t);
                let words = [(0, bits as u64), (8, (bits >> 64) as u64)]
                    .into_iter()
                    .filter(|w| w.1 != 0);
                Ok(Value::new(
                    words
                        .map(|(offset, w)| Write {
                            offset,
                            bytes: 8,
                            bits: u128::from(w),
                        })
                        .collect(),
                ))
            }
            // Whether destroying a value runs code (`mem::needs_drop`'s
            // inline constant, hashbrown's `T::NEEDS_DROP`).
            ("needs_drop", &[t], &[]) => {
                let needs = self.type_needs_drop(t).ok_or(Stop::Unsupported)?;
                Ok(Value::scalar(u128::from(needs), 1))
            }
            // A sized type's size and alignment (`SizedTypeProperties`).
            ("size_of" | "align_of", &[t], &[]) => {
                let layout = self.typed.layouts.get(t);
                if !layout.is_sized() {
                    return Err(Stop::Unsupported);
                }
                let value = if self.k.name(self.k.defs[def as usize].name) == "size_of" {
                    layout.size
                } else {
                    u64::from(layout.align)
                };
                Ok(self.word_value(value))
            }
            _ => Err(Stop::Unsupported),
        }
    }

    /// The bytes `x` of a value of type `from` as a value of type `to`:
    /// the padding of `from` is uninitialized.
    fn ev_transmute(&mut self, from: TyId, to: TyId, x: Value) -> EResult<Value> {
        let types = &self.typed.types;
        let erased = |t: TyId| types.find_erased(t).unwrap_or(t);
        if erased(from) == erased(to) {
            return Ok(x);
        }
        let mut out = x.into_writes();
        self.push_padding(from, &mut out)?;
        self.forge(to);
        Ok(Value::new(out))
    }

    /// Whether destroying a value of concrete type `t` runs code, as
    /// rustc's `needs_drop` answers ([`crate::drops::Recipes::destroys`]):
    /// none while `t` is still generic.
    pub(super) fn type_needs_drop(&self, t: TyId) -> Option<bool> {
        if let TyKind::Slice(elem) = self.typed.types.kind(t) {
            return self.type_needs_drop(elem);
        }
        let generic = self.typed.layouts.get(t).flags & crate::types::layout::GENERIC != 0;
        (!generic).then(|| crate::drops::Recipes::destroys(self.typed, t))
    }

    /// `offset_of::<t>(variant, field)`'s kernel, at compile time and at
    /// runtime ([`super::declintrinsic`]): the byte offset of field
    /// `field` of variant `variant` of tuple or aggregate `t` in its
    /// layout (a tuple's fields are its elements, variant 0).
    pub(super) fn field_offset(&self, t: TyId, variant: u128, field: u128) -> EResult<u64> {
        if let TyKind::Tuple(items) = self.typed.types.kind(t) {
            if variant != 0 {
                return Err(Stop::Unsupported);
            }
            if field >= self.typed.types.list(items).len() as u128 {
                return Err(Stop::Fault(FIELD_BOUNDS));
            }
            return Ok(self.typed.layouts.offset(t, field as u32));
        }
        let adts = &self.typed.adts;
        let at = adts.of_ty(&self.typed.types, t).ok_or(Stop::Unsupported)?;
        let a = adts.adts[at as usize];
        let (variant, field) = (
            u32::try_from(variant).map_err(|_| Stop::Unsupported)?,
            u32::try_from(field).map_err(|_| Stop::Unsupported)?,
        );
        if variant >= a.count {
            return Err(Stop::Unsupported);
        }
        let v = adts.variants[(a.first + variant) as usize];
        if field >= v.count {
            return Err(Stop::Fault(FIELD_BOUNDS));
        }
        let first = adts.variants[a.first as usize].first;
        Ok(self.typed.layouts.offset(t, v.first - first + field))
    }

    /// `ptr_metadata::<P, M>(ptr)`: a wide pointer's second word, a thin
    /// pointer's `()`.
    fn ev_ptr_metadata(
        &self,
        e: &Eval,
        targs: crate::types::ty::List,
        args: u32,
    ) -> EResult<Value> {
        let types = &self.typed.types;
        let (&[_, metadata], &[ptr]) = (types.list(targs), self.arg_list(args)) else {
            return Err(Stop::Unsupported);
        };
        if self.typed.layouts.get(metadata).size == 0 {
            return Ok(Value::default());
        }
        let value = e.vals.get(ptr).ok_or(Stop::Unsupported)?;
        // (An empty slice's length may be unwritten.)
        let word = value.iter().find(|w| w.offset == self.word_size());
        Ok(word.map_or_else(Value::default, |&w| Value::one(Write { offset: 0, ..w })))
    }

    /// The size and alignment of the value of type `t` pointer `ptr`
    /// addresses: an unsized one's from its metadata
    /// (`Lower::dst_size_align` at compile time).
    fn ev_value_shape(&self, t: TyId, ptr: &[Write]) -> EResult<(u64, u64)> {
        let meta = ptr.iter().find(|w| w.offset == self.word_size());
        self.referent_shape(t, meta.map_or(0, Write::meta))
            .ok_or(Stop::Unsupported)
    }

    /// Whether `distance` is an `isize`.
    fn is_distance(&self, distance: i128) -> bool {
        match self.word_size() {
            4 => i32::try_from(distance).is_ok(),
            _ => i64::try_from(distance).is_ok(),
        }
    }

    /// Checked in-bounds thin pointer offset (`intrinsics::offset`): checks
    /// signed byte-delta overflow and allocation bounds before delegating to
    /// [`Self::ev_offset`].
    fn ev_checked_offset(
        &self,
        pointee: TyId,
        delta_ty: Option<TyId>,
        ptr: &Value,
        count: u64,
    ) -> EResult<Value> {
        let layout = self.typed.layouts.get(pointee);
        if !layout.is_sized() || ptr.iter().any(|w| w.offset >= self.word_size()) {
            return Err(Stop::Unsupported);
        }
        let signed = delta_ty
            .and_then(crate::types::ty::as_int)
            .is_none_or(crate::literal::IntTy::is_signed);
        let step = if signed {
            i128::from(self.signed_word(count) as i64)
        } else {
            i128::from(count)
        };
        if step == 0 {
            return Ok(ptr.clone());
        }
        if layout.size == 0 {
            if !self.is_distance(step) {
                return Err(Stop::Fault(super::constplace::ADDRESS_BOUNDS));
            }
            return Ok(ptr.clone());
        }
        let byte_delta = step
            .checked_mul(i128::from(layout.size))
            .filter(|&d| self.is_distance(d))
            .ok_or(Stop::Fault(super::constplace::ADDRESS_BOUNDS))?;
        if let Some(w) = ptr.iter().find(|w| w.offset == 0)
            && let Some((target, addend)) = w.target()
        {
            let size = self.object_shape(target)?.0;
            let next = i128::from(addend)
                .checked_add(byte_delta)
                .ok_or(Stop::Fault(super::constplace::ADDRESS_BOUNDS))?;
            if next < 0 || next > i128::from(size) {
                return Err(Stop::Fault(super::constplace::ADDRESS_BOUNDS));
            }
        }
        self.ev_offset(pointee, ptr, count)
    }

    /// Thin pointer `ptr` moved by `count` (wrapping) elements of type
    /// `pointee`: a relocation's addend, or an address.
    pub(super) fn ev_offset(&self, pointee: TyId, ptr: &Value, count: u64) -> EResult<Value> {
        let layout = self.typed.layouts.get(pointee);
        if !layout.is_sized() || ptr.iter().any(|w| w.offset >= self.word_size()) {
            return Err(Stop::Unsupported);
        }
        let delta = count.wrapping_mul(layout.size);
        let word = self.word_align() as u8;
        let moved = match ptr.iter().find(|w| w.offset == 0) {
            Some(w) => match w.target() {
                Some((_, addend)) => Write {
                    bits: w.bits & u128::from(u64::MAX)
                        | u128::from(self.signed_word(addend.wrapping_add(delta))) << 64,
                    ..*w
                },
                None if w.bytes == word => Write {
                    bits: u128::from(self.wrapped_word((w.bits as u64).wrapping_add(delta))),
                    ..*w
                },
                None => return Err(Stop::Unsupported),
            },
            None if delta == 0 => return Ok(ptr.clone()),
            None => Write {
                offset: 0,
                bytes: word,
                bits: u128::from(self.wrapped_word(delta)),
            },
        };
        Ok(Value::new(match moved.bits {
            0 if moved.bytes == word => Vec::new(),
            _ => vec![moved],
        }))
    }

    /// `aggregate_raw_ptr::<P, D, M>(data, meta)`'s pointer: a thin
    /// pointer is its data pointer; a wide one its data pointer's word
    /// and the metadata word after it (`ptr::from_raw_parts` in core's
    /// constants), the shape [`Self::ev_ptr_metadata`] reads.
    fn ev_aggregate_raw_ptr(
        &self,
        e: &Eval,
        targs: crate::types::ty::List,
        data: u32,
        meta: u32,
    ) -> EResult<Value> {
        let &[pointer, ..] = self.typed.types.list(targs) else {
            return Err(Stop::Unsupported);
        };
        let (data, meta) = (
            e.vals.get(data).ok_or(Stop::Unsupported)?,
            e.vals.get(meta).ok_or(Stop::Unsupported)?,
        );
        let word = self.word_size();
        match self.typed.layouts.get(pointer).size {
            size if size == word => Ok(data.clone()),
            size if size == 2 * word => {
                let words = data.iter().filter(|w| w.offset < word).copied();
                Ok(Value::new(
                    words
                        .chain(meta.iter().map(|w| Write {
                            offset: w.offset + word,
                            ..*w
                        }))
                        .collect(),
                ))
            }
            _ => Err(Stop::Unsupported),
        }
    }
}
