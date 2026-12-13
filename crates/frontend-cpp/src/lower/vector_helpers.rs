//! Translation of dev/src/lower/vector_helpers.cpp.
#![forbid(unsafe_code)]
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Place, RValue};
use super::ir_symbol_model_h::IPK_FIELD;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, TypeKind, ValueKind, VectorOp,
};
use super::program_lowering_cpp::ReleaseFailure;
use super::program_lowering_h::LoweringError;
use crate::compat::cpp_try;

fn LaneBytes(operation: VectorOp) -> Result<u32, EmissionFailure> {
    Ok(match operation {
        VectorOp::Palignr | VectorOp::Pslldq | VectorOp::Psrldq => 1,
        VectorOp::Pblendw | VectorOp::Pshuflw | VectorOp::Pshufhw => 2,
        VectorOp::Blendpd | VectorOp::Shufpd | VectorOp::Pclmulqdq => 8,
        VectorOp::Blendps | VectorOp::Shufps | VectorOp::Pshufd => 4,
        _ => {
            let error = LoweringError::new(0, c"invalid deferred vector operation");
            return Err(cpp_try!(error).into());
        }
    })
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn deferred_vector(
        &self,
        operation: VectorOp,
        first: &RValue,
        second: &RValue,
        count: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let function = self.lowering_.source_vector_function(operation);
        let function = cpp_try!(function.map_err(ReleaseFailure::from));
        let base = self.arguments_.len();
        cpp_try!(self.arguments_.push(first.value));
        cpp_try!(self.arguments_.push(second.value));
        cpp_try!(self.arguments_.push(count.value));
        let ty = Type::scalar(TypeKind::V128);
        let value =
            cpp_try!(self.emit_call(ty, Value::symbol(function), base, kNoId, false, false));
        Ok(RValue { value, r#type: ty })
    }

    fn vector_helper_offset(
        &self,
        operation: VectorOp,
        lane: u32,
        count: &RValue,
        valid: &mut RValue,
    ) -> Result<RValue, EmissionFailure> {
        let word = count.r#type;
        let position = cpp_try!(self.integer(word, lane as u64));
        if operation == VectorOp::Palignr
            || operation == VectorOp::Psrldq
            || operation == VectorOp::Pslldq
        {
            let left = operation == VectorOp::Pslldq;
            let pair = operation == VectorOp::Palignr;
            let at = cpp_try!(self.binary(
                if left { BinaryOp::Sub } else { BinaryOp::Add },
                word,
                &position,
                count,
                0
            ));
            let limit = if left {
                *count
            } else {
                cpp_try!(self.integer(word, if pair { 32 } else { 16 }))
            };
            *valid = cpp_try!(self.compare(
                if left {
                    ComparePredicate::Uge
                } else {
                    ComparePredicate::Ult
                },
                word,
                if left { &position } else { &at },
                &limit,
            ));
            let mask = cpp_try!(self.integer(word, if pair { 31 } else { 15 }));
            let offset = cpp_try!(self.binary(BinaryOp::And, word, &at, &mask, 0));
            return if pair {
                let half = cpp_try!(self.integer(word, 16));
                self.binary(BinaryOp::Xor, word, &offset, &half, 0)
            } else {
                Ok(offset)
            };
        }
        let bytes = cpp_try!(LaneBytes(operation));
        if operation == VectorOp::Pblendw
            || operation == VectorOp::Blendps
            || operation == VectorOp::Blendpd
        {
            let one = cpp_try!(self.integer(word, 1));
            let shifted = cpp_try!(self.binary(BinaryOp::UShr, word, count, &position, 0));
            let selected = cpp_try!(self.binary(BinaryOp::And, word, &shifted, &one, 0));
            let half = cpp_try!(self.integer(word, 16));
            let source = cpp_try!(self.binary(BinaryOp::Mul, word, &selected, &half, 0));
            let lane = cpp_try!(self.integer(word, (lane * bytes) as u64));
            return self.binary(BinaryOp::Add, word, &lane, &source, 0);
        }
        let high = operation == VectorOp::Pshufhw;
        if (high && lane < 4) || (operation == VectorOp::Pshuflw && lane >= 4) {
            return Ok(cpp_try!(self.integer(word, (lane * bytes) as u64)));
        }
        let paired = operation == VectorOp::Shufps || operation == VectorOp::Shufpd;
        let shift = (lane - if high { 4 } else { 0 }) * if bytes == 8 { 1 } else { 2 };
        let mask = cpp_try!(self.integer(word, if bytes == 8 { 1 } else { 3 }));
        let shift = cpp_try!(self.integer(word, shift as u64));
        let shifted = cpp_try!(self.binary(BinaryOp::UShr, word, count, &shift, 0));
        let picked = cpp_try!(self.binary(BinaryOp::And, word, &shifted, &mask, 0));
        let start = cpp_try!(self.integer(
            word,
            if high {
                8
            } else if paired && lane >= 8 / bytes {
                16
            } else {
                0
            }
        ));
        let stride = cpp_try!(self.integer(word, bytes as u64));
        let offset = cpp_try!(self.binary(BinaryOp::Mul, word, &picked, &stride, 0));
        self.binary(BinaryOp::Add, word, &offset, &start, 0)
    }

    #[inline(never)]
    pub(super) fn lower_vector_helper(&self, operation: VectorOp) -> Result<(), EmissionFailure> {
        if cpp_try!(self.immediate_vector_helper(operation)) {
            return Ok(());
        }
        let vector = Type::scalar(TypeKind::V128);
        let word = Type::scalar(TypeKind::I64);
        let empty = RValue {
            value: Value::none(),
            r#type: Type::scalar(TypeKind::Void),
        };
        let mut inputs = [empty; 3];
        for i in 0..3 {
            inputs[i as usize].r#type = if i < 2 {
                vector
            } else {
                Type::scalar(TypeKind::I32)
            };
            inputs[i as usize].value = Value::temp(self.builder_.parameter(i));
        }
        let count = cpp_try!(self.convert_op(ConvertOp::ZExt, word, &inputs[2]));
        let pool = Place {
            untyped: true,
            storage: Value::slot(cpp_try!(
                self.generated_slot(SlotKind::Vector, Type::object(32, 4))
            )),
            is_volatile: false,
            has_known: false,
            known: empty,
            is_atomic: false,
            byte_object: false,
            bit_int_width: 0,
            bit_int_signed: false,
        };
        let base = cpp_try!(self.address_of(&pool));
        let at = |this: &Self, offset: &RValue| -> Result<Place, EmissionFailure> {
            Ok(Place {
                storage: cpp_try!(this.index(
                    Type::scalar(TypeKind::I8),
                    IPK_FIELD.0,
                    base,
                    offset
                ))
                .value,
                ..pool
            })
        };
        let first = cpp_try!(self.integer(word, 0));
        let first = cpp_try!(at(self, &first));
        cpp_try!(self.store(vector, &inputs[0], &first));
        let second = cpp_try!(self.integer(word, 16));
        let second = cpp_try!(at(self, &second));
        cpp_try!(self.store(vector, &inputs[1], &second));

        let result = if operation == VectorOp::Pclmulqdq {
            let eight = cpp_try!(self.integer(word, 8));
            let one = cpp_try!(self.integer(word, 1));
            let low = cpp_try!(self.binary(BinaryOp::And, word, &count, &one, 0));
            let low = cpp_try!(self.binary(BinaryOp::Mul, word, &low, &eight, 0));
            let one = cpp_try!(self.integer(word, 1));
            let sixteen = cpp_try!(self.integer(word, 16));
            let high = cpp_try!(self.binary(BinaryOp::And, word, &count, &sixteen, 0));
            let high = cpp_try!(self.binary(BinaryOp::UShr, word, &high, &one, 0));
            let sixteen = cpp_try!(self.integer(word, 16));
            let high = cpp_try!(self.binary(BinaryOp::Add, word, &sixteen, &high, 0));
            let a = cpp_try!(at(self, &low));
            let a = cpp_try!(self.load(word, &a));
            let b = cpp_try!(at(self, &high));
            let b = cpp_try!(self.load(word, &b));
            let av = cpp_try!(self.vector_instruction(
                VectorOp::Fromi64,
                Some(&a),
                None,
                None,
                -1,
                vector
            ));
            let bv = cpp_try!(self.vector_instruction(
                VectorOp::Fromi64,
                Some(&b),
                None,
                None,
                -1,
                vector
            ));
            cpp_try!(self.vector_instruction(operation, Some(&av), Some(&bv), None, 0, vector))
        } else {
            let bytes = cpp_try!(LaneBytes(operation));
            let lane = Type::scalar(if bytes == 1 {
                TypeKind::I8
            } else if bytes == 2 {
                TypeKind::I16
            } else if bytes == 4 {
                TypeKind::I32
            } else {
                TypeKind::I64
            });
            let out = Place {
                untyped: false,
                storage: Value::slot(cpp_try!(self.generated_slot(SlotKind::Vector, vector))),
                ..pool
            };
            let destination = cpp_try!(self.address_of(&out));
            for i in 0..16 / bytes {
                let mut valid = empty;
                let offset = cpp_try!(self.vector_helper_offset(operation, i, &count, &mut valid));
                let source = cpp_try!(at(self, &offset));
                let mut value = cpp_try!(self.load(lane, &source));
                if valid.value.kind != ValueKind::None {
                    let zero = cpp_try!(self.integer(lane, 0));
                    value = cpp_try!(self.select_value(&valid, &value, &zero));
                }
                let offset = cpp_try!(self.integer(word, (i * bytes) as u64));
                let element = Place {
                    storage: cpp_try!(self.index(
                        Type::scalar(TypeKind::I8),
                        IPK_FIELD.0,
                        destination,
                        &offset
                    ))
                    .value,
                    ..pool
                };
                cpp_try!(self.store(lane, &value, &element));
            }
            cpp_try!(self.load(vector, &out))
        };
        let mut ret = make_instruction(Opcode::Return, vector);
        ret.ops[0] = result.value;
        cpp_try!(self.terminate(&ret));
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }
}
