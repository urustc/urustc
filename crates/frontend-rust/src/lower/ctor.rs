//! Constructor procedures (PA12): a tuple struct's or tuple variant's
//! constructor is the procedure `rg.<ctor>` when a call or a function
//! pointer demands it. Its parameters enter slots, each is read in order
//! (an aggregate field by snapshot), and the value is constructed in a
//! fresh slot (the tag first) and returned like any aggregate result. In
//! a whole graph an object field is read where it is passed and the value
//! is constructed in the caller's object ([`super::direct`]).

use super::aggr::Repr;
use super::direct::RESULT_SLOT;
use super::func::Frame;
use super::{LResult, Lower, Native, UNSUPPORTED};
use crate::lowir::{Inst, Operand, Term, Ty};
use crate::names::NONE;
use crate::types::layout::NULL_CARRIER;

impl Lower<'_> {
    /// Whether `def` is a tuple struct's or variant's constructor.
    pub(super) fn is_ctor(&self, def: u32) -> bool {
        let adts = &self.typed.adts;
        adts.variant_of
            .get(&def)
            .is_some_and(|&v| adts.variants[v as usize].ctor == def)
    }

    /// Lowers constructor `def` as procedure `rg.<def>`.
    pub(super) fn constructor(&mut self, def: u32) -> LResult<()> {
        let variant = self.typed.adts.variant_of[&def];
        self.constructor_of(def, variant)
    }

    /// Lowers instance `i`, a generic constructor's, as its procedure
    /// (PA18): the variant of its result type's instance record.
    pub(super) fn constructor_instance(&mut self, i: u32) -> LResult<()> {
        let instance = self.mono.instances[i as usize];
        let types = &self.typed.types;
        let crate::types::ty::TyKind::FnItem { sig, .. } = types.kind(instance.item) else {
            return Err(super::LowerError::new(0, 0, UNSUPPORTED));
        };
        let crate::types::ty::TyKind::Function { result, .. } = types.kind(sig) else {
            return Err(super::LowerError::new(0, 0, UNSUPPORTED));
        };
        let adts = &self.typed.adts;
        // A bodiless instance that is no constructor (a declared
        // intrinsic without a runtime kernel, PA31) is outside the
        // profile.
        let Some(&of) = adts.variant_of.get(&instance.def) else {
            return Err(super::LowerError::new(0, 0, UNSUPPORTED));
        };
        let variant = adts.variant_in(result, of);
        self.constructor_of(crate::lowir::SYM_INST + i, variant)
    }

    /// Lowers the constructor of `variant` as procedure `sym`.
    fn constructor_of(&mut self, def: u32, variant: u32) -> LResult<()> {
        let adts = &self.typed.adts;
        let v = adts.variants[variant as usize];
        let a = adts.adts[v.adt as usize];
        let adt_first = adts.variants[a.first as usize].first;
        let fields: Vec<_> = adts.variant_fields(variant).iter().map(|f| f.ty).collect();
        let frame = Frame {
            file: a.file,
            locals: 0,
            values: 0,
            blocks: 0,
            projections: 0,
            result: a.ty,
        };
        let node = v.node;
        self.begin();
        let result = self.repr_at(frame, a.ty, node)?;
        let params = self.p.types.len() as u32;
        if result.out_pointer() {
            self.push_result(a.ty);
        }
        let mut reprs = Vec::with_capacity(fields.len());
        for &t in &fields {
            let repr = self.repr_at(frame, t, node)?;
            if let Some(ty) = repr.abi() {
                self.state_param(t, repr);
                self.p.types.push(ty);
            }
            reprs.push(repr);
        }
        let param_count = self.p.types.len() as u32 - params;
        let whole = self.whole_graph();
        let mut param = u32::from(result.out_pointer());
        let mut slots = Vec::with_capacity(reprs.len());
        for repr in &reprs {
            slots.push(match *repr {
                Repr::Zero => NONE,
                Repr::Scalar(ty) => self.slot(ty),
                Repr::Obj { abi: None, .. } if whole => RESULT_SLOT - param,
                Repr::Obj { size, align, .. } => self.obj_slot(size, align),
            });
            param += u32::from(*repr != Repr::Zero);
        }
        param = u32::from(result.out_pointer());
        for (at, repr) in reprs.iter().enumerate() {
            let slot = slots[at];
            match *repr {
                Repr::Zero => continue,
                Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. } => self.emit(Inst::Store {
                    ty,
                    value: Operand::Param(param),
                    slot,
                }),
                Repr::Obj { abi: None, .. } if whole => {}
                Repr::Obj { abi: None, .. } => {
                    let dst = self.slot_addr(slot);
                    self.transfer(fields[at], Operand::Param(param), 1 << 29, dst, 1 << 29);
                }
            }
            param += 1;
        }
        // Each field is read (an aggregate by snapshot) before the value
        // is constructed.
        let mut values = Vec::with_capacity(fields.len());
        for (at, repr) in reprs.iter().enumerate() {
            let slot = slots[at];
            values.push(match *repr {
                Repr::Zero => (None, NONE),
                Repr::Scalar(ty) => (Some(self.load(ty, slot)), NONE),
                Repr::Obj { .. } if whole => (None, slot),
                Repr::Obj { size, align, .. } => {
                    let fresh = self.obj_slot(size, align);
                    let src = self.slot_addr(slot);
                    let dst = self.slot_addr(fresh);
                    self.transfer(fields[at], src, align, dst, align);
                    (None, fresh)
                }
            });
        }
        let out = match result {
            Repr::Obj { size, align, .. } => {
                let out = match whole && result.out_pointer() {
                    true => RESULT_SLOT,
                    false => self.obj_slot(size, align),
                };
                let layout = *self.typed.layouts.get(a.ty);
                // A niche-encoded enum's variant is its niche value; the
                // payload's field holds the niche.
                if layout.flags & NULL_CARRIER != 0
                    && let Some(carrier) = self.typed.layouts.carrier(a.ty)
                    && let Some(value) = carrier.value(self.typed.adts.variant_index(variant))
                {
                    let Native::Scalar(tag) = super::native(&self.typed.types, layout.tag) else {
                        return Err(self.error(frame, node, UNSUPPORTED));
                    };
                    let value = self.niche_operand(tag, value);
                    let at = self.slot_field(out, align, u64::from(layout.tag_offset));
                    self.store_scalar_at(frame, tag, value, at);
                }
                if layout.tag != NONE && layout.flags & NULL_CARRIER == 0 {
                    let Native::Scalar(tag) = super::native(&self.typed.types, layout.tag) else {
                        return Err(self.error(frame, node, UNSUPPORTED));
                    };
                    let bits = self.typed.adts.discrs[variant as usize]
                        & (u128::MAX >> (128 - tag.bits()));
                    let value = self.p.int(bits);
                    let at = self.slot_field(out, align, u64::from(layout.tag_offset));
                    self.store_scalar_at(frame, tag, value, at);
                }
                for (at, &(operand, snapshot)) in values.iter().enumerate() {
                    let t = fields[at];
                    let ordinal = v.first - adt_first + at as u32;
                    let offset = self.typed.layouts.offset(a.ty, ordinal);
                    if self.typed.layouts.get(t).size == 0 {
                        // A zero-sized field's address is formed; nothing
                        // is stored.
                        self.slot_field(out, align, offset);
                        continue;
                    }
                    let dst = self.slot_field(out, align, offset);
                    match (reprs[at], operand) {
                        (Repr::Scalar(ty), Some(value)) => {
                            self.store_scalar_at(frame, ty, value, dst)
                        }
                        _ => {
                            // A nonzero offset's address is already formed;
                            // a slot destination is addressed after the source.
                            let field_align = self.typed.layouts.get(t).align;
                            let src = self.slot_addr(snapshot);
                            let d = self.ptr(frame, dst);
                            self.transfer(t, src, field_align, d, dst.align);
                        }
                    }
                }
                out
            }
            _ => NONE,
        };
        let (term, ret) = match result {
            Repr::Zero => (Term::ReturnVoid, Ty::Void),
            Repr::Scalar(_) => return Err(self.error(frame, node, UNSUPPORTED)),
            Repr::Obj { abi: Some(ty), .. } => {
                let value = self.load(ty, out);
                (Term::Return { ty, value }, ty)
            }
            Repr::Obj { abi: None, .. } if whole => (Term::ReturnVoid, Ty::Void),
            Repr::Obj { abi: None, .. } => {
                let src = self.slot_addr(out);
                self.transfer(a.ty, src, 1 << 29, Operand::Param(0), 1 << 29);
                (Term::ReturnVoid, Ty::Void)
            }
        };
        self.terminate(term);
        self.finish(def, params, param_count, ret, false, false);
        Ok(())
    }
}
