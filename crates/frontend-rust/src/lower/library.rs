//! Published library procedures (the slice length, which trait
//! selection's method calls reach): an instance of a library member
//! without a body is lowered from its signature.
//!
//! `<[T]>::len` takes its receiver `&[T]` by address like any wide
//! reference: the parameter is copied into its slot, the dereference
//! reads the data pointer (the place `*self`), and the result is the
//! reference's metadata word, read at offset 8 of the slot.
//!
//! A compound assignment trait's method on primitives (`<u8 as
//! AddAssign>::add_assign`, which an overloaded `+=` calls) is `*self =
//! *self op rhs`: its parameters spill to slots, then the place `*self`
//! is read, the right operand read, and the builtin operator's result
//! (with its checks) stored back.
//!
//! `<P as Ord>::cmp` for a primitive `P` (an integer, `char` or `bool`;
//! closure typing's `Ord::cmp` as a callable value) is the reference's:
//! both references spill to slots, both values are read, then `a < b`
//! (signed or unsigned as `P`) returns `Less` (`-1`, bits 255) and else
//! `a == b` returns `Equal`, else `Greater`, each built in its own
//! `Ordering` slot and read back as the `i8` result.

use super::aggr::Repr;
use super::{LResult, Lower, LowerError, Native, UNSUPPORTED};
use crate::lowered::{Inst, Operand, Term, Ty};
use crate::syntax::BinOp;
use crate::types::ty::{self, TyKind};

/// The builtin operator of each compound assignment trait, in
/// [`crate::names::library::ASSIGN_TRAITS`] order.
const ASSIGN_OPS: [BinOp; 10] = [
    BinOp::Add,
    BinOp::Sub,
    BinOp::Mul,
    BinOp::Div,
    BinOp::Rem,
    BinOp::BitAnd,
    BinOp::BitOr,
    BinOp::BitXor,
    BinOp::Shl,
    BinOp::Shr,
];

impl Lower<'_> {
    /// Whether instance `i` is a published library member's.
    pub(super) fn is_library_instance(&self, i: u32) -> bool {
        let def = self.mono.instances[i as usize].def;
        def == self.k.library.slice_len
            || def == self.k.library.ord_cmp()
            || self.is_cmp_instance(i)
            || self.k.library.assign_method_index(def).is_some()
            || self.k.library.op_method_index(def).is_some()
    }

    /// Lowers operator method instance `i` of
    /// [`crate::names::library::OP_TRAITS`] index `index` for primitives
    /// (`<u8 as Add>::add`, `<i8 as Neg>::neg`), the reference's: each
    /// parameter spills to its slot, both are read (a shared reference right
    /// operand through its pointer), then the builtin operator's result (with
    /// its checks) is returned.
    fn op_instance(&mut self, i: u32, index: usize) -> LResult<()> {
        use crate::names::library::{OP_NEG, OP_NOT};
        let instance = self.mono.instances[i as usize];
        let types = &self.typed.types;
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let TyKind::FnItem { sig, .. } = types.kind(instance.item) else {
            return Err(unsupported());
        };
        let TyKind::Function { params, .. } = types.kind(sig) else {
            return Err(unsupported());
        };
        let params = types.list(params).to_vec();
        let lt = params[0];
        let Native::Scalar(lty) = self.native_of(lt) else {
            return Err(unsupported());
        };
        if matches!(index, OP_NEG | OP_NOT) {
            self.begin();
            let first = self.p.types.len() as u32;
            self.p.types.push(lty);
            let slot = self.slot(lty);
            self.store(lty, Operand::Param(0), slot);
            let a = self.load(lty, slot);
            let value = self.unary_scalar(lt, lty, a, index == OP_NEG);
            self.terminate(Term::Return { ty: lty, value });
            self.panic_block();
            self.finish(crate::lowered::SYM_INST + i, first, 1, lty, false, false);
            return Ok(());
        }
        let &[_, rt] = params.as_slice() else {
            return Err(unsupported());
        };
        let types = &self.typed.types;
        let (rt, by_ref) = match types.kind(rt) {
            TyKind::Reference {
                referent,
                mutable: false,
                ..
            } => (referent, true),
            _ => (rt, false),
        };
        let Native::Scalar(rty) = self.native_of(rt) else {
            return Err(unsupported());
        };
        let param = if by_ref { Ty::Ptr } else { rty };
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([lty, param]);
        let (lslot, rslot) = (self.slot(lty), self.slot(param));
        self.store(lty, Operand::Param(0), lslot);
        self.store(param, Operand::Param(1), rslot);
        let a = self.load(lty, lslot);
        let mut b = self.load(param, rslot);
        if by_ref {
            let dst = self.temp();
            self.emit(Inst::LoadPtr {
                dst,
                ty: rty,
                ptr: b,
            });
            b = Operand::Temp(dst);
        }
        let value = self
            .scalar_op(ASSIGN_OPS[index], (lt, lty, a), (rt, rty, b))
            .ok_or_else(unsupported)?;
        self.terminate(Term::Return { ty: lty, value });
        self.panic_block();
        self.finish(crate::lowered::SYM_INST + i, first, 2, lty, false, false);
        Ok(())
    }

    /// Lowers `<P as Ord>::cmp` instance `i` for primitive `P`.
    pub(super) fn ord_cmp_instance(&mut self, i: u32) -> LResult<()> {
        let instance = self.mono.instances[i as usize];
        let types = &self.typed.types;
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let TyKind::FnItem { sig, .. } = types.kind(instance.item) else {
            return Err(unsupported());
        };
        let TyKind::Function { params, result, .. } = types.kind(sig) else {
            return Err(unsupported());
        };
        let Some(&first_param) = types.list(params).first() else {
            return Err(unsupported());
        };
        let TyKind::Reference { referent: t, .. } = types.kind(first_param) else {
            return Err(unsupported());
        };
        let primitive = ty::as_int(t).is_some() || t == ty::CHAR || t == ty::BOOL;
        let abi = Some(Repr::Obj {
            size: 1,
            align: 1,
            abi: Some(Ty::I8),
        });
        if !primitive || self.repr(result) != abi {
            return Err(unsupported());
        }
        self.scalar_cmp(i, t)
    }

    /// Lowers compound assignment method instance `i` (trait `index`).
    fn assign_instance(&mut self, i: u32, index: usize) -> LResult<()> {
        let instance = self.mono.instances[i as usize];
        let types = &self.typed.types;
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let TyKind::FnItem { sig, .. } = types.kind(instance.item) else {
            return Err(unsupported());
        };
        let TyKind::Function { params, .. } = types.kind(sig) else {
            return Err(unsupported());
        };
        let &[receiver, rt] = types.list(params) else {
            return Err(unsupported());
        };
        let TyKind::Reference { referent: lt, .. } = types.kind(receiver) else {
            return Err(unsupported());
        };
        // A shared reference right operand (`impl AddAssign<&u8> for u8`)
        // is read through.
        let (rt, by_ref) = match types.kind(rt) {
            TyKind::Reference {
                referent,
                mutable: false,
                ..
            } => (referent, true),
            _ => (rt, false),
        };
        let (Native::Scalar(lty), Native::Scalar(rty)) = (self.native_of(lt), self.native_of(rt))
        else {
            return Err(unsupported());
        };
        let param = if by_ref { Ty::Ptr } else { rty };
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, param]);
        let place_slot = self.slot(Ty::Ptr);
        let rhs_slot = self.slot(param);
        self.store(Ty::Ptr, Operand::Param(0), place_slot);
        self.store(param, Operand::Param(1), rhs_slot);
        let ptr = self.load(Ty::Ptr, place_slot);
        let current = self.temp();
        self.emit(Inst::LoadPtr {
            dst: current,
            ty: lty,
            ptr,
        });
        let rhs = self.load(param, rhs_slot);
        let rhs = match by_ref {
            true => {
                let dst = self.temp();
                self.emit(Inst::LoadPtr {
                    dst,
                    ty: rty,
                    ptr: rhs,
                });
                Operand::Temp(dst)
            }
            false => rhs,
        };
        let value = self
            .scalar_op(
                ASSIGN_OPS[index],
                (lt, lty, Operand::Temp(current)),
                (rt, rty, rhs),
            )
            .ok_or_else(unsupported)?;
        self.emit(Inst::StorePtr {
            ty: lty,
            value,
            ptr,
        });
        self.terminate(Term::ReturnVoid);
        self.panic_block();
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            2,
            Ty::Void,
            false,
            false,
        );
        Ok(())
    }

    /// The value of published primitive constant `def` (`u8::MAX`): its
    /// bits in the primitive's width; of an imported constant or static,
    /// its provider's.
    pub(super) fn primitive_value(&mut self, def: u32) -> Option<super::consteval::Value> {
        // An imported static's value is its packed leaves, laid out
        // here; the typer read it first, so it has one. A pointer leaf
        // (version 32) is a shared reference into its target static.
        if let Some((
            c,
            crate::metadata::Decl::Static {
                value: Some(packed),
                mutable: false,
                ..
            },
        )) = self.k.imported.decl(def)
        {
            let mut writes = Vec::new();
            let mut pointers = Vec::new();
            let mut rest = Some(packed);
            let plain = crate::metadata::value::pointer_leaves(
                self.typed,
                self.static_ty(def),
                0,
                &mut |offset, size, _| {
                    if size == 0 {
                        let leaf = rest.and_then(crate::metadata::value::read_pointer);
                        rest = leaf.as_ref().map(|&(.., tail)| tail);
                        if let Some((identity, addend, ..)) = leaf {
                            pointers.push((offset, identity, addend));
                        }
                        return;
                    }
                    let Some((leaf, tail)) = rest.and_then(|r| r.split_at_checked(size as usize))
                    else {
                        rest = None;
                        return;
                    };
                    rest = Some(tail);
                    let mut word = [0u8; 16];
                    word[..leaf.len()].copy_from_slice(leaf);
                    let word = u128::from_le_bytes(word);
                    writes.extend(
                        super::consteval::write(word, size)
                            .into_iter()
                            .map(|w| super::data::Write { offset, ..w }),
                    );
                },
            );
            if !plain || rest != Some(&[][..]) {
                return None;
            }
            for (offset, (krate, ordinal), addend) in pointers {
                let target = self.k.imported.def_in(c, krate, ordinal);
                let t = self.target(super::data::Target::Static(target));
                writes.push(
                    super::data::Write::reloc(offset, t, addend)
                        .permitted(super::data::Permit::NONE),
                );
            }
            writes.sort_unstable_by_key(|w| w.offset);
            return Some(super::consteval::Value::new(writes));
        }
        // An imported constant's value is its provider's image.
        if let Some((
            _,
            crate::metadata::Decl::Const {
                value: Some(value), ..
            },
        )) = self.k.imported.decl(def)
        {
            let mut word = [0u8; 16];
            word[..value.len().min(16)].copy_from_slice(&value[..value.len().min(16)]);
            let writes = match value.len() {
                0 => Vec::new(),
                len => super::consteval::write(u128::from_le_bytes(word), len as u32),
            };
            return Some(super::consteval::Value::new(writes));
        }
        let (index, min) = self.k.primitive_const_index(def)?;
        let ty = crate::types::ty::prim(index as u32);
        let bits = crate::types::library::max_bits(ty, min)?;
        let bytes = crate::types::library::const_bytes(ty);
        Some(super::consteval::Value::new(super::consteval::write(
            bits, bytes,
        )))
    }

    /// Lowers library instance `i` (`<[T]>::len`, a compound assignment
    /// method) as its procedure.
    pub(super) fn library_instance(&mut self, i: u32) -> LResult<()> {
        let instance = self.mono.instances[i as usize];
        if self.is_cmp_instance(i) {
            return self.cmp_instance(i);
        }
        if let Some(index) = self.k.library.assign_method_index(instance.def) {
            return self.assign_instance(i, index);
        }
        if let Some(index) = self.k.library.op_method_index(instance.def) {
            return self.op_instance(i, index);
        }
        if instance.def == self.k.library.ord_cmp() {
            return self.ord_cmp_instance(i);
        }
        let types = &self.typed.types;
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let TyKind::FnItem { sig, .. } = types.kind(instance.item) else {
            return Err(unsupported());
        };
        let TyKind::Function { params, .. } = types.kind(sig) else {
            return Err(unsupported());
        };
        let receiver = types.list(params)[0];
        let Some(Repr::Obj {
            size,
            align,
            abi: None,
        }) = self.repr(receiver)
        else {
            return Err(unsupported());
        };
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.push(Ty::Ptr);
        let slot = self.obj_slot(size, align);
        let dst = self.copy_slot(slot);
        self.transfer(receiver, Operand::Param(0), 1 << 29, dst, 1 << 29);
        // The place `*self`: its base pointer is read, its length is the
        // reference's metadata.
        let _ = self.load(Ty::Ptr, slot);
        let at = self.slot_field(slot, align, 8);
        let ptr = match at.addr {
            super::aggr::Addr::Ptr(p) => p,
            _ => return Err(unsupported()),
        };
        let value = self.temp();
        self.emit(Inst::LoadPtr {
            dst: value,
            ty: Ty::I64,
            ptr,
        });
        self.terminate(Term::Return {
            ty: Ty::I64,
            value: Operand::Temp(value),
        });
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            1,
            Ty::I64,
            false,
            false,
        );
        Ok(())
    }
}
