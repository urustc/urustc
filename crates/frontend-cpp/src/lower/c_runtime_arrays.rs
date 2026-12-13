//! Translation of dev/src/lower/c_runtime_arrays.cpp.
#![forbid(unsafe_code)]

use super::declaration_records_h::RepeatedTypeEvaluation;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Local, Place, RValue, RuntimeArrayStride};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_types_h::{BinaryOp, Opcode};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::LoweringError;
use super::semantic_types_h::Type;
use super::statement_lowering_cpp::{RuntimeArrays, RuntimeLocal, RuntimePlan, RuntimeStep};
use crate::compat::{cpp_try, node::Must as _};

impl<'p, 'a, 'u> RuntimeArrays<'p, 'a, 'u> {
    fn runtime_array_stride(&self, ty: &'u Type) -> Result<RuntimeArrayStride, EmissionFailure> {
        let bound = ty.runtime_bound();
        if !bound.is_null() {
            return Ok(RuntimeArrayStride {
                bound,
                multiplier: 1,
            });
        }
        let lower = self.lower();
        let identity = std::ptr::from_ref(ty);
        if let Some(retained) = lower.runtime_strides_.find(&identity) {
            return Ok(retained);
        }
        let mut stride = cpp_try!(self.runtime_array_stride(ty.element_type().must()));
        stride.multiplier = stride.multiplier.wrapping_mul(ty.bound);
        cpp_try!(lower.runtime_strides_.insert(&identity, &stride));
        Ok(stride)
    }

    #[inline(never)]
    pub(super) fn array_size(
        &self,
        ty: &'u Type,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        let lower = self.lower();
        let stride = cpp_try!(self.runtime_array_stride(ty));
        let slot = lower.runtime_sizes_.find(stride.bound.cast());
        if slot == PointerMap::kMissing {
            return Err(cpp_try!(LoweringError::new(
                location,
                c"a runtime array extent without an evaluated declaration",
            ))
            .into());
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let size_type = self.size_type();
        let size = cpp_try!(self.size_storage(size_type));
        let bytes = cpp_try!(lower.load(size, &place));
        if stride.multiplier == 1 {
            Ok(bytes)
        } else {
            let factor = cpp_try!(lower.integer(size, stride.multiplier));
            lower.binary(BinaryOp::Mul, size, &bytes, &factor, 0)
        }
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn dynamic_stack_allocate(
        &self,
        bytes: RValue,
        alignment: u64,
    ) -> Result<RValue, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let size = bytes.r#type;
        let mut allocate = make_instruction(Opcode::StackAlloc, pointer);
        allocate.ops[0] = if alignment > 16 {
            let padding = crate::compat::cpp_try!(self.integer(size, alignment - 1));
            crate::compat::cpp_try!(self.binary(BinaryOp::Add, size, &bytes, &padding, 0)).value
        } else {
            bytes.value
        };
        let mut address = RValue {
            value: crate::compat::cpp_try!(self.emit_value(allocate, pointer)),
            r#type: pointer,
        };
        if alignment > 16 {
            let types = cpp_try!(self.runtime_arrays().stack_types());
            let mut bits = cpp_try!(types.cast(&address, false));
            let padding = crate::compat::cpp_try!(self.integer(size, alignment - 1));
            bits = crate::compat::cpp_try!(self.binary(BinaryOp::Add, size, &bits, &padding, 0));
            let mask = crate::compat::cpp_try!(self.integer(size, 0u64.wrapping_sub(alignment)));
            bits = crate::compat::cpp_try!(self.binary(BinaryOp::And, size, &bits, &mask, 0));
            address = cpp_try!(types.cast(&bits, true));
        }
        Ok(address)
    }

    #[inline(never)]
    pub(super) fn initialize_repeated_type(
        &self,
        evaluation: &RepeatedTypeEvaluation,
    ) -> Result<(), EmissionFailure> {
        let arrays = self.runtime_arrays();
        let size_type = arrays.size_type();
        let size = cpp_try!(arrays.size_storage(size_type));
        for bound in evaluation.bounds.iter() {
            let bound_ptr = bound.ptr().cast();
            cpp_try!(self.replayed_type_bounds_.set(bound_ptr, 0));
            let mut slot = self.runtime_sizes_.find(bound_ptr);
            if slot == PointerMap::kMissing {
                slot = cpp_try!(self.generated_slot(SlotKind::Tmpobj, size));
                cpp_try!(self.runtime_sizes_.set(bound_ptr, slot));
            }
            let mut capture: Place = crate::compat::zeroed::zeroed();
            capture.storage = Value::slot(slot);
            let zero = cpp_try!(self.integer(size, 0));
            cpp_try!(self.store(size, &zero, &capture));
        }
        Ok(())
    }

    pub(super) fn reuse_repeated_type_bounds(
        &self,
        evaluation: &RepeatedTypeEvaluation,
    ) -> Result<(), EmissionFailure> {
        for bound in evaluation.bounds.iter() {
            cpp_try!(self.replayed_type_bounds_.set(bound.ptr().cast(), 1));
        }
        Ok(())
    }
}

impl<'p, 'a, 'u> RuntimeArrays<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn evaluate_bounds(
        &self,
        bounds: Option<RuntimePlan<'u>>,
        result: Option<&'u Type>,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        let Some(bounds) = bounds else {
            return match result {
                Some(ty) => self.array_size(ty, location),
                None => Ok(crate::compat::zeroed::zeroed()),
            };
        };
        let lower = self.lower();
        let size_type = self.size_type();
        let size = cpp_try!(self.size_storage(size_type));
        let mut result_bytes: RValue = crate::compat::zeroed::zeroed();
        let mut computed = false;
        let mut current = Some(bounds);
        while let Some(step) = current {
            'evaluate: {
                let bound = match step.step() {
                    RuntimeStep::Operand(operand) => {
                        cpp_try!(self.discard_operand(operand));
                        break 'evaluate;
                    }
                    RuntimeStep::Sequence(sequence) => {
                        cpp_try!(self.evaluate_bounds(sequence, None, location));
                        break 'evaluate;
                    }
                    RuntimeStep::Repeated => {
                        return Err(cpp_try!(LoweringError::new(
                            location,
                            c"a repeated type evaluation needs a declaration",
                        ))
                        .into());
                    }
                    RuntimeStep::Bound(bound) => bound,
                };
                let identity = bound.identity();
                if lower.replayed_type_bounds_.find(identity.cast()) == 1 {
                    break 'evaluate;
                }
                let (count, expr) = cpp_try!(self.bound_count(&bound, size_type));
                let array = bound.array();
                let element = array.element_type().must();
                let stride = if element.runtime_array() {
                    cpp_try!(self.array_size(element, expr.location))
                } else {
                    let bytes = cpp_try!(self.element_bytes(element, expr.location));
                    cpp_try!(lower.integer(size, bytes))
                };
                let bytes = cpp_try!(lower.binary(BinaryOp::Mul, size, &count, &stride, 0));
                let mut slot = lower.runtime_sizes_.find(identity.cast());
                if slot == PointerMap::kMissing {
                    slot = cpp_try!(lower.generated_slot(SlotKind::Tmpobj, size));
                    cpp_try!(lower.runtime_sizes_.set(identity.cast(), slot));
                }
                let mut saved: Place = crate::compat::zeroed::zeroed();
                saved.storage = Value::slot(slot);
                cpp_try!(lower.store(size, &bytes, &saved));
                if result.is_some_and(|ty| std::ptr::eq(ty, array)) {
                    result_bytes = bytes;
                    computed = true;
                }
            }
            current = step.next();
        }
        match result {
            Some(ty) if !computed => self.array_size(ty, location),
            _ => Ok(result_bytes),
        }
    }
}

impl<'p, 'a, 'u> RuntimeLocal<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn emit_local(
        &self,
        zero_initialize: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let arrays = self.arrays();
        let lower = arrays.lower();
        let ty = self.r#type();
        let variable = self.variable();
        let bytes = cpp_try!(arrays.evaluate_bounds(self.bounds(), Some(ty), location));
        let pointer = lower.program_.pointer_type();
        let natural = cpp_try!(self.alignment(location));
        let alignment = u64::from(variable.alignment_request.get()).max(natural);
        let save = make_instruction(Opcode::StackSave, pointer);
        let mark = cpp_try!(lower.emit_value(save, pointer));
        let address = cpp_try!(lower.dynamic_stack_allocate(bytes, alignment));
        if zero_initialize {
            if lower.lowering_.zero_automatic_variables_.get()
                && FunctionLowering::<'_, '_, '_>::volatile_auto_init(ty)
            {
                cpp_try!(lower.zero_volatile_range(address.value, &bytes));
            } else {
                cpp_try!(lower.zero_bytes_dynamic(&address, &bytes));
            }
        }
        cpp_try!(lower.cleanups_.push(self.stack_cleanup(mark)));
        let local = Local {
            slot: kNoId,
            reference: false,
            captured: false,
            address: address.value,
            depth: lower.cleanups_.len(),
        };
        cpp_try!(lower.local_index_.set(
            std::ptr::from_ref(variable).cast(),
            lower.locals_.len() as u32
        ));
        cpp_try!(lower.locals_.push(local));
        Ok(())
    }
}
