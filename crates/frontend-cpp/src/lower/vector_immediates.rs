//! Translation of dev/src/lower/vector_immediates.cpp.
#![forbid(unsafe_code)]
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Place, RValue};
use super::function_records_h::Intrinsic;
use super::intrinsic_lowering_cpp::VectorCallInput;
use super::ir_symbol_model_h::IPK_FIELD;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, TypeKind, VectorOp, VectorShape, shape_of,
};
use super::program_lowering_cpp::ReleaseFailure;
use crate::compat::{cpp_try, vector};

impl<'p, 'a, 'u> VectorCallInput<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn immediate_vector(self) -> Result<RValue, EmissionFailure> {
        let input = self;
        let lower = input.lowering();
        let operations = [
            VectorOp::Dpps,
            VectorOp::Dppd,
            VectorOp::Insertps,
            VectorOp::Roundps,
            VectorOp::Roundpd,
            VectorOp::Roundss,
            VectorOp::Roundsd,
        ];
        let facts = input.facts().word();
        let operation = operations[((facts >> 8) & 255) as usize];
        let unary = shape_of(operation) == VectorShape::UnaryImmediate;
        let first = cpp_try!(input.operand(0));
        let second = if unary {
            first
        } else {
            cpp_try!(input.operand(1))
        };
        let selector = input.argument_count() - 1;
        if facts & (1 << 24) != 0 {
            let mut given = cpp_try!(input.operand(selector));
            if facts & (1 << 25) != 0 {
                let mask = cpp_try!(lower.integer(given.r#type, 255));
                given = cpp_try!(lower.binary(BinaryOp::And, given.r#type, &given, &mask, 0));
            }
            let guard = cpp_try!(input.immediate_guard().map_err(ReleaseFailure::from));
            cpp_try!(lower.builder_.call(
                Type::scalar(TypeKind::Void),
                Value::symbol(guard),
                std::slice::from_ref(&given.value),
                kNoId,
                0,
                0
            ));
            return lower.deferred_vector(operation, &first, &second, &given);
        }
        cpp_try!(input.discard(selector));
        lower.vector_instruction(
            operation,
            Some(&first),
            if unary { None } else { Some(&second) },
            None,
            ((facts >> 16) & 255) as i32,
            Type::scalar(TypeKind::V128),
        )
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn immediate_vector_helper(
        &self,
        operation: VectorOp,
    ) -> Result<bool, EmissionFailure> {
        if operation < VectorOp::Dpps || operation > VectorOp::Roundsd {
            return Ok(false);
        }
        self.begin_unit();
        let vector = Type::scalar(TypeKind::V128);
        let word = Type::scalar(TypeKind::I32);
        let first = RValue {
            value: Value::temp(self.builder_.parameter(0)),
            r#type: vector,
        };
        let second = RValue {
            value: Value::temp(self.builder_.parameter(1)),
            r#type: vector,
        };
        let mut selector = RValue {
            value: Value::temp(self.builder_.parameter(2)),
            r#type: word,
        };
        let rounding = operation >= VectorOp::Roundps;
        let packed_double = operation == VectorOp::Dppd;
        let count = if rounding || packed_double { 16 } else { 256 };
        if rounding || packed_double {
            let mask = cpp_try!(self.integer(word, if rounding { 15 } else { 51 }));
            selector = cpp_try!(self.binary(BinaryOp::And, word, &selector, &mask, 0));
        }
        let invalid = cpp_try!(self.new_block(BlockKind::Unreachable));
        let mut blocks = Vec::new();
        let mut cases = Vec::new();
        for i in 0..count {
            let block = cpp_try!(self.new_block(BlockKind::SwitchCase));
            cpp_try!(vector::push(&mut blocks, block));
            let key = cpp_try!(self.integer(
                word,
                if packed_double {
                    (i & 3) | ((i & 12) << 2)
                } else {
                    i
                }
            ));
            cpp_try!(vector::push(&mut cases, key.value));
            cpp_try!(vector::push(&mut cases, Value::block(block)));
        }
        let mut branch = make_instruction(Opcode::Switch, Type::scalar(TypeKind::Void));
        branch.ops[0] = selector.value;
        branch.ops[1] = Value::block(invalid);
        let first_case = self.builder_.add_operands(&cases);
        branch.extra_first = cpp_try!(first_case);
        branch.extra_count = cases.len() as u32;
        cpp_try!(self.terminate(&branch));
        let unary = shape_of(operation) == VectorShape::UnaryImmediate;
        for i in 0..count {
            cpp_try!(self.place(blocks[i as usize]));
            let immediate = if packed_double {
                (i & 3) | ((i & 12) << 2)
            } else {
                i
            };
            let result = cpp_try!(self.vector_instruction(
                operation,
                Some(&first),
                if unary { None } else { Some(&second) },
                None,
                immediate as i32,
                vector
            ));
            let mut returned = make_instruction(Opcode::Return, vector);
            returned.ops[0] = result.value;
            cpp_try!(self.terminate(&returned));
        }
        cpp_try!(self.place(invalid));
        cpp_try!(self.terminate(&make_instruction(
            Opcode::Unreachable,
            Type::scalar(TypeKind::Void)
        )));
        self.builder_.finish();
        Ok(true)
    }
}

impl<'p, 'a, 'u> VectorCallInput<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn binary_immediate_vector(self) -> Result<RValue, EmissionFailure> {
        let input = self;
        let lower = input.lowering();
        let facts = input.facts().word();
        let multiply = Intrinsic((facts & 255) as u8) == Intrinsic::VectorCarrylessMultiply;
        let first = cpp_try!(input.operand(0));
        let second = cpp_try!(input.operand(1));
        let word = Type::scalar(TypeKind::I64);
        let ptr = lower.program_.pointer_type();
        let vector = Type::scalar(TypeKind::V128);
        let deferred = (facts >> 16 & 1) != 0;
        let immediate = (facts >> 8) & 255;
        let mut count = cpp_try!(lower.integer(word, immediate));
        if deferred {
            let given = cpp_try!(input.operand(2));
            let guard = cpp_try!(input.immediate_guard().map_err(ReleaseFailure::from));
            cpp_try!(lower.builder_.call(
                Type::scalar(TypeKind::Void),
                Value::symbol(guard),
                std::slice::from_ref(&given.value),
                kNoId,
                0,
                0
            ));
            if multiply && first.r#type.is_vector() && lower.lowering_.host_objects() {
                return lower.deferred_vector(VectorOp::Pclmulqdq, &first, &second, &given);
            }
            count = cpp_try!(lower.convert_op(ConvertOp::ZExt, word, &given));
        } else {
            cpp_try!(input.discard(2));
        }
        if multiply && !deferred {
            return lower.vector_instruction(
                VectorOp::Pclmulqdq,
                Some(&first),
                Some(&second),
                None,
                immediate as i32,
                vector,
            );
        }
        let insertion = (facts >> 17 & 1) != 0;
        let a = cpp_try!(lower.vector_storage(&first));
        let b = cpp_try!(lower.vector_storage(&second));
        let read_word = |this: FunctionLowering<'p, 'a, 'u>, base: Value, offset: &RValue| {
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.untyped = true;
            place.storage =
                cpp_try!(this.index(Type::scalar(TypeKind::I8), IPK_FIELD.0, base, offset)).value;
            this.load(word, &place)
        };
        if multiply {
            let eight = cpp_try!(lower.integer(word, 8));
            let one = cpp_try!(lower.integer(word, 1));
            let low = cpp_try!(lower.binary(BinaryOp::And, word, &count, &one, 0));
            let low = cpp_try!(lower.binary(BinaryOp::Mul, word, &low, &eight, 0));
            let one = cpp_try!(lower.integer(word, 1));
            let sixteen = cpp_try!(lower.integer(word, 16));
            let high = cpp_try!(lower.binary(BinaryOp::And, word, &count, &sixteen, 0));
            let high = cpp_try!(lower.binary(BinaryOp::UShr, word, &high, &one, 0));
            let av = cpp_try!(read_word(lower, a, &low));
            let bv = cpp_try!(read_word(lower, b, &high));
            let packed_a = cpp_try!(lower.vector_instruction(
                VectorOp::Fromi64,
                Some(&av),
                None,
                None,
                -1,
                vector
            ));
            let packed_b = cpp_try!(lower.vector_instruction(
                VectorOp::Fromi64,
                Some(&bv),
                None,
                None,
                -1,
                vector
            ));
            return lower.vector_instruction(
                VectorOp::Pclmulqdq,
                Some(&packed_a),
                Some(&packed_b),
                None,
                0,
                vector,
            );
        }
        let (_, layout) = input.facts_and_result();
        let lanes = cpp_try!(layout.zeroed());
        if insertion {
            let one = cpp_try!(lower.integer(word, 1));
            let selected = cpp_try!(lower.binary(BinaryOp::And, word, &count, &one, 0));
            for half in 0..2 {
                let half_value = cpp_try!(lower.integer(word, half));
                let replace =
                    cpp_try!(lower.compare(ComparePredicate::Eq, word, &selected, &half_value));
                for lane in 0..2 {
                    let index = half * 2 + lane;
                    // The frozen host evaluates the last select operand first.
                    let original_offset = cpp_try!(lower.integer(word, index * 8));
                    let original = cpp_try!(read_word(lower, a, &original_offset));
                    let replacement_offset = cpp_try!(lower.integer(word, lane * 8));
                    let replacement = cpp_try!(read_word(lower, b, &replacement_offset));
                    let value = cpp_try!(lower.select_value(&replace, &replacement, &original));
                    cpp_try!(lanes.write(index, &value));
                }
            }
            return lanes.read_address();
        }
        let first_address = RValue {
            value: a,
            r#type: ptr,
        };
        let second_address = RValue {
            value: b,
            ..first_address
        };
        for half in 0..2 {
            let shift = cpp_try!(lower.integer(word, half * 4));
            let selector = cpp_try!(lower.binary(BinaryOp::UShr, word, &count, &shift, 0));
            let zero = cpp_try!(lower.integer(word, 0));
            let two = cpp_try!(lower.integer(word, 2));
            let choose_second = cpp_try!(lower.binary(BinaryOp::And, word, &selector, &two, 0));
            let choose_second =
                cpp_try!(lower.compare(ComparePredicate::Ne, word, &choose_second, &zero));
            let base =
                cpp_try!(lower.select_value(&choose_second, &second_address, &first_address));
            let sixteen = cpp_try!(lower.integer(word, 16));
            let one = cpp_try!(lower.integer(word, 1));
            let offset = cpp_try!(lower.binary(BinaryOp::And, word, &selector, &one, 0));
            let offset = cpp_try!(lower.binary(BinaryOp::Mul, word, &offset, &sixteen, 0));
            let zero = cpp_try!(lower.integer(word, 0));
            let eight = cpp_try!(lower.integer(word, 8));
            let zero_mask = cpp_try!(lower.binary(BinaryOp::And, word, &selector, &eight, 0));
            let zero = cpp_try!(lower.compare(ComparePredicate::Ne, word, &zero_mask, &zero));
            for lane in 0..2 {
                let displacement = cpp_try!(lower.integer(word, lane * 8));
                let at = cpp_try!(lower.binary(BinaryOp::Add, word, &offset, &displacement, 0));
                let at = cpp_try!(read_word(lower, base.value, &at));
                let zero_lane = cpp_try!(lower.integer(word, 0));
                let value = cpp_try!(lower.select_value(&zero, &zero_lane, &at));
                cpp_try!(lanes.write(half * 2 + lane, &value));
            }
        }
        lanes.read_slot()
    }

    #[inline(never)]
    pub(super) fn ternary_vector(self) -> Result<RValue, EmissionFailure> {
        let input = self;
        let lower = input.lowering();
        let (facts, layout) = input.facts_and_result();
        let word = Type::scalar(TypeKind::I32);
        let zero = cpp_try!(lower.integer(word, 0));
        let ones = cpp_try!(lower.integer(word, u32::MAX as u64));
        let mut args = [Value::none(); 3];
        for (i, arg) in args.iter_mut().enumerate() {
            let value = cpp_try!(input.operand(i as u32));
            *arg = cpp_try!(lower.vector_storage(&value));
        }
        let deferred = (facts.word() >> 16 & 1) != 0;
        let immediate = (facts.word() >> 8 & 255) as u32;
        let selector = if deferred {
            let selector = cpp_try!(input.operand(3));
            let guard = cpp_try!(input.immediate_guard().map_err(ReleaseFailure::from));
            cpp_try!(lower.builder_.call(
                Type::scalar(TypeKind::Void),
                Value::symbol(guard),
                std::slice::from_ref(&selector.value),
                kNoId,
                0,
                0,
            ));
            selector
        } else {
            cpp_try!(input.discard(3));
            RValue {
                value: Value::none(),
                r#type: Type::scalar(TypeKind::Void),
            }
        };
        let lanes = cpp_try!(input.operand(4));
        let lanes = cpp_try!(lower.convert_op(ConvertOp::ZExt, word, &lanes));
        let mut table = [zero; 8];
        if deferred {
            for (i, entry) in table.iter_mut().enumerate() {
                let one = cpp_try!(lower.integer(word, 1));
                let shift = cpp_try!(lower.integer(word, i as u64));
                let bit = cpp_try!(lower.binary(BinaryOp::UShr, word, &selector, &shift, 0));
                let bit = cpp_try!(lower.binary(BinaryOp::And, word, &bit, &one, 0));
                *entry = cpp_try!(lower.binary(BinaryOp::Sub, word, &zero, &bit, 0));
            }
        }
        let destination = cpp_try!(layout.zeroed());
        for lane in 0..layout.bound() {
            let a = cpp_try!(layout.read_lane(args[0], lane));
            let b = cpp_try!(layout.read_lane(args[1], lane));
            let c = cpp_try!(layout.read_lane(args[2], lane));
            let inputs = [c, b, a];
            let mut result = zero;
            if !deferred && immediate == 0x96 {
                let xor = cpp_try!(lower.binary(BinaryOp::Xor, word, &a, &b, 0));
                result = cpp_try!(lower.binary(BinaryOp::Xor, word, &xor, &c, 0));
            } else {
                for (i, entry) in table.iter().enumerate() {
                    if !deferred && (immediate & (1 << i)) == 0 {
                        continue;
                    }
                    let mut term = if deferred { *entry } else { ones };
                    for (bit, input) in inputs.into_iter().enumerate() {
                        let value = if (i & (1 << bit)) != 0 {
                            input
                        } else {
                            cpp_try!(lower.binary(BinaryOp::Xor, word, &input, &ones, 0))
                        };
                        term = cpp_try!(lower.binary(BinaryOp::And, word, &term, &value, 0));
                    }
                    result = cpp_try!(lower.binary(BinaryOp::Or, word, &result, &term, 0));
                }
            }
            let bit = cpp_try!(lower.integer(word, 1u64 << lane));
            let mask = cpp_try!(lower.binary(BinaryOp::And, word, &lanes, &bit, 0));
            let enabled = cpp_try!(lower.compare(ComparePredicate::Ne, word, &mask, &zero));
            let value = cpp_try!(lower.select_value(&enabled, &result, &a));
            cpp_try!(destination.write(lane, &value));
        }
        destination.read_address()
    }
}
