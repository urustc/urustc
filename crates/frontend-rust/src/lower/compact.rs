//! The register convention of small aggregates in a whole graph.
//!
//! In a build of a source core and its guests as one unit, an object of at
//! most 16 bytes crosses a Rust call as one scalar and not by its address: a
//! parameter loaded by the caller and stored to the callee's own slot, a
//! result returned in registers. Its bytes are the scalar's, so padding and
//! uninitialized bytes travel as they are; inside a body the value is held in
//! its slot as before, and only the boundary ([`Repr::abi`]) differs. Every
//! Rust caller and callee is lowered in that one unit, so they agree across
//! crates, through function pointers and through vtables.
//!
//! The scalar is the object's only leaf's where one fills it (a newtype
//! of an index is that index, `Unique<T>` a pointer, a wrapper of a
//! float the float), sixteen bytes of vector lanes are a `v128`, and any
//! other object is the unsigned integer of its size, or of the next
//! size there is one of: `&[T]`, `&str` and `&dyn Tr` are an `i128`,
//! `Option<u32>` an `i64`, `(u32, u32, u32)` an `i128`. The slot of a
//! value of such an odd size has the scalar's bytes
//! ([`compactlayout::held_size`]), so that it is loaded and stored
//! whole; one in memory of its own size is loaded and stored in parts
//! ([`Lower::load_whole`], [`Lower::store_whole`]).
//!
//! Any other unit passes every object by its address, the convention the
//! assignments teach: a program of the course's own prelude, and a crate
//! compiled apart from its source core, whose objects link with units
//! that were lowered without this one. The C convention's classes are
//! the platform's everywhere ([`super::cabi`]).

use std::cell::{Cell, RefCell};

use super::Lower;
use super::aggr::Repr;
use crate::lowered::{BinOp, ConvOp, Inst, Operand, Ty};
use crate::types::compactlayout;
use crate::types::ty::{TyId, TyKind};

/// The largest object that crosses a call as a scalar.
const LARGEST: u64 = 16;

/// What fills a type.
#[derive(Clone, Copy)]
enum Leaf {
    /// Nothing: the type is zero-sized.
    None,
    One(Ty),
    /// Several parts, or one whose bytes are not a scalar's.
    Many,
}

/// The representations found so far. Nothing makes a type or lays one out
/// while a unit is lowered, so a type's first answer holds; most of a
/// body's operations ask for the ones of their operands.
pub(super) struct Reprs {
    /// Per type, one past its place in `found`, or zero.
    of: Vec<Cell<u32>>,
    found: RefCell<Vec<Option<Repr>>>,
}

impl Reprs {
    /// None found of `types` types.
    pub(super) fn new(types: usize) -> Reprs {
        Reprs {
            of: vec![Cell::new(0); types],
            found: RefCell::default(),
        }
    }
}

/// The unsigned integer of `size` bytes, if there is one.
fn integer(size: u64) -> Option<Ty> {
    Some(match size {
        1 => Ty::U8,
        2 => Ty::U16,
        4 => Ty::U32,
        _ => return None,
    })
}

/// The shift that passes `bytes` bytes.
fn bits(bytes: u64) -> Operand {
    Operand::Int(bytes as u32 * 8)
}

impl Lower<'_> {
    /// How values of type `t` are represented, and pass between Rust
    /// functions; `None` when lowering does not support the type.
    pub(super) fn repr(&self, t: TyId) -> Option<Repr> {
        let known = &self.reprs.of[t as usize];
        if let Some(at) = known.get().checked_sub(1) {
            return self.reprs.found.borrow()[at as usize];
        }
        let repr = self.find_repr(t);
        let mut found = self.reprs.found.borrow_mut();
        found.push(repr);
        known.set(found.len() as u32);
        repr
    }

    fn find_repr(&self, t: TyId) -> Option<Repr> {
        match self.plain_repr(t)? {
            Repr::Obj {
                size,
                align,
                abi: None,
            } if size <= LARGEST && self.whole_graph() => Some(Repr::Obj {
                size,
                align,
                abi: self.compact_abi(t, size),
            }),
            repr => Some(repr),
        }
    }

    /// Whether the unit is the hosted toolchain's
    /// ([`crate::names::Crate::hosted`]).
    pub(super) fn whole_graph(&self) -> bool {
        self.typed.layouts.source && self.k.hosted
    }

    /// Whether ABI-preserving lowering optimizations (RVO, inline constructors,
    /// reference aliasing/nonnull facts, ordering/mul shapes) are active:
    /// whole-graph builds and `--emit-object` / `--object-view` builds.
    pub(super) fn rich_lowering(&self) -> bool {
        self.whole_graph() || self.p.object_view
    }

    /// The scalar an object of type `t` and `size` bytes crosses a Rust
    /// call as.
    fn compact_abi(&self, t: TyId, size: u64) -> Option<Ty> {
        let whole = match compactlayout::held_size(size) {
            1 => Some(Ty::U8),
            2 => Some(Ty::U16),
            4 => Some(Ty::U32),
            8 => Some(Ty::I64),
            16 => Some(Ty::I128),
            _ => None,
        };
        whole.map(|whole| match self.leaf(t) {
            Leaf::One(ty) if ty.size(self.platform) == size => ty,
            _ => whole,
        })
    }

    /// The bytes of the slot of an object of `size` bytes.
    pub(super) fn held_size(&self, size: u64) -> u64 {
        match self.whole_graph() {
            true => compactlayout::held_size(size),
            false => size,
        }
    }

    /// The object of type `t` at address `ptr` as the scalar `ty` it
    /// crosses a call as.
    pub(super) fn load_whole(&mut self, t: TyId, ty: Ty, ptr: Operand) -> Operand {
        let layout = *self.typed.layouts.get(t);
        match ty.size(self.platform) > layout.size {
            true => self.load_odd(layout.size, ty, ptr),
            false => self.load_ptr(ty, ptr),
        }
    }

    /// The `size` bytes at `ptr`, fewer than those of integer `ty`, as its
    /// low ones: two loads in registers, which overlap where the rest of
    /// the first is no integer's size. (A copy to a slot read whole would
    /// wait for its stores.)
    fn load_odd(&mut self, size: u64, ty: Ty, ptr: Operand) -> Operand {
        if ty == Ty::I128 {
            let low = self.load_ptr(Ty::I64, ptr);
            let rest = size - 8;
            let high = match integer(rest) {
                Some(part) => {
                    let ptr = self.offset_ptr(ptr, 8);
                    let high = self.load_ptr(part, ptr);
                    self.resize(part, false, Ty::I64, high)
                }
                None => {
                    let ptr = self.offset_ptr(ptr, rest);
                    let high = self.load_ptr(Ty::I64, ptr);
                    self.bin(BinOp::UShr, Ty::I64, high, bits(8 - rest))
                }
            };
            let low = self.convert(ConvOp::Zext, Ty::I128, Ty::I64, low);
            let high = self.convert(ConvOp::Zext, Ty::I128, Ty::I64, high);
            let high = self.bin(BinOp::Shl, Ty::I128, high, Operand::Int(64));
            return self.bin(BinOp::Or, Ty::I128, low, high);
        }
        let first = if size > 4 { Ty::U32 } else { Ty::U16 };
        let (part, at) = match integer(size - first.size(self.platform)) {
            Some(part) => (part, first.size(self.platform)),
            None => (first, size - first.size(self.platform)),
        };
        let low = self.load_ptr(first, ptr);
        let low = self.resize(first, false, ty, low);
        let ptr = self.offset_ptr(ptr, at);
        let high = self.load_ptr(part, ptr);
        let high = self.resize(part, false, ty, high);
        let high = self.bin(BinOp::Shl, ty, high, bits(at));
        self.bin(BinOp::Or, ty, low, high)
    }

    /// Stores `value`, the scalar `ty` an object of type `t` crossed a
    /// call as, at address `ptr`.
    pub(super) fn store_whole(&mut self, t: TyId, ty: Ty, value: Operand, ptr: Operand) {
        let layout = *self.typed.layouts.get(t);
        if ty.size(self.platform) <= layout.size {
            return self.emit(Inst::StorePtr { ty, value, ptr });
        }
        let (mut ty, mut value, mut ptr) = (ty, value, ptr);
        let mut left = layout.size;
        if ty == Ty::I128 {
            let [low, high] = self.halves(value);
            self.emit(Inst::StorePtr {
                ty: Ty::I64,
                value: low,
                ptr,
            });
            (ty, value, left) = (Ty::I64, high, left - 8);
            ptr = self.offset_ptr(ptr, 8);
        }
        // The largest integers first, each the low bytes of what is left.
        for part in [Ty::U32, Ty::U16, Ty::U8] {
            let size = part.size(self.platform);
            if left < size {
                continue;
            }
            let low = self.resize(ty, false, part, value);
            self.emit(Inst::StorePtr {
                ty: part,
                value: low,
                ptr,
            });
            left -= size;
            if left > 0 {
                value = self.bin(BinOp::UShr, ty, value, bits(size));
                ptr = self.offset_ptr(ptr, size);
            }
        }
    }

    /// What fills `t`, an inhabited or empty type of at most
    /// [`LARGEST`] bytes.
    fn leaf(&self, t: TyId) -> Leaf {
        let size = match self.plain_repr(t) {
            Some(Repr::Zero) => return Leaf::None,
            // A `bool`'s byte is a byte: one that is not initialized is
            // no truth value.
            Some(
                Repr::Scalar(Ty::I1)
                | Repr::Obj {
                    abi: Some(Ty::I1), ..
                },
            ) => {
                return Leaf::One(Ty::U8);
            }
            Some(Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. }) => return Leaf::One(ty),
            Some(Repr::Obj { size, .. }) => size,
            None => return Leaf::Many,
        };
        if self.vector_shape(t).is_some() {
            return match size {
                LARGEST => Leaf::One(Ty::V128),
                _ => Leaf::Many,
            };
        }
        let types = &self.typed.types;
        match types.kind(t) {
            TyKind::Tuple(items) => self.only_leaf(types.list(items).iter().copied()),
            TyKind::Array {
                elem,
                len_lo: 1,
                len_hi: 0,
            } => self.leaf(elem),
            TyKind::Adt { .. } => {
                let adts = &self.typed.adts;
                match adts.of_ty(types, t).map(|adt| &adts.adts[adt as usize]) {
                    Some(a) if !a.is_enum => {
                        self.only_leaf(adts.variant_fields(a.first).iter().map(|f| f.ty))
                    }
                    _ => Leaf::Many,
                }
            }
            _ => Leaf::Many,
        }
    }

    /// What fills an aggregate of `fields`.
    fn only_leaf(&self, fields: impl Iterator<Item = TyId>) -> Leaf {
        let mut found = Leaf::None;
        for field in fields {
            match (found, self.leaf(field)) {
                (_, Leaf::None) => {}
                (Leaf::None, leaf) => found = leaf,
                _ => return Leaf::Many,
            }
        }
        found
    }
}
