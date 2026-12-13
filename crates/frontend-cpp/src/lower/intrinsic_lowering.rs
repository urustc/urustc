#![forbid(unsafe_code)]
//! Source-order translation of dev/src/lower/intrinsic_lowering.cpp.
use super::function_lowering_h::FunctionLowering;
use super::lowir_types_h::{Type, TypeKind};
use crate::compat::node::{Must as _, Node};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn truth_i32(
        &self,
        truth: &super::function_lowering_h::RValue,
    ) -> Result<super::function_lowering_h::RValue, super::function_lowering_cpp::EmissionFailure>
    {
        self.convert_op(
            super::lowir_types_h::ConvertOp::Trunc,
            Type::scalar(TypeKind::I32),
            truth,
        )
    }
}

use super::ast_expressions_h::WithoutParentheses;
use super::ast_expressions_h::{BinaryExpr, CastExpr, Expr, ExprKind, MemberExpr, UnaryExpr};
use super::conversions_h::IsIntegralOrUnscopedEnum;
use super::entity_records_h::{ClassEntity, EntityKind, VariableEntity};
use super::expression_facts_h::{kFolded, kOverflowPredicate, kOverflowResultWidthShift};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, Place, RValue};
use super::function_records_h::{
    FunctionEntity, Intrinsic, kAtomicBufferedCall, kAtomicRuntimeCall,
};
use super::fundamental_type_h::{FloatingRepresentationForTarget, FundamentalType};
use super::gnu_builtins_h::StdcBitOp;
use super::ir_symbol_model_h::{CRM_NORETURN, CUM_NO, SBM_STRONG};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::{Signature, SymbolKind};
use super::lowir_types_h::{
    BinaryOp, ConvertOp, MemoryOrder, Opcode, UnaryOp, ValueKind, VectorOp, integer_bits,
    storage_bytes,
};
use super::member_pointer_representation_cpp::AbiWordType;
use super::program_lowering_h::ProgramLowering;
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::{TypeKind as SemanticKind, kAtomic, kVolatile};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::{is_aarch64, is_wasm};

fn probe_operand(expr: Node<'_, Expr>, depth: u32) -> bool {
    let e = WithoutParentheses(expr);
    if depth >= 64 {
        return false;
    }
    let Some(facts) = e.facts.get() else {
        return false;
    };
    let Some(ty) = facts.r#type.get() else {
        return false;
    };
    if !IsIntegralOrUnscopedEnum(ty)
        || super::integral_arithmetic_h::IsWideIntegral(ty)
        || ty.cv & (kVolatile | kAtomic) != 0
    {
        return false;
    }
    match e.kind {
        ExprKind::Literal => true,
        ExprKind::Id => {
            let Some(entity) = facts.entity.handle() else {
                return false;
            };
            if let Some(variable) = entity.downcast::<VariableEntity>() {
                return entity.owner.get().must().kind == ScopeKind::Block
                    && !variable.is_static.get()
                    && !variable.is_extern.get()
                    && !variable.is_thread_local().get()
                    && !variable.c_stack_pointer().get();
            }
            entity.kind() == EntityKind::Parameter || facts.flags() & kFolded != 0
        }
        ExprKind::Cast => probe_operand(e.cast::<CastExpr>().get().operand.get().must(), depth + 1),
        ExprKind::Unary => {
            let unary = e.cast::<UnaryExpr>();
            matches!(
                unary.op,
                TokenKind::OP_PLUS | TokenKind::OP_LNOT | TokenKind::OP_COMPL
            ) && probe_operand(unary.get().operand.get().must(), depth + 1)
        }
        ExprKind::Binary => {
            let binary = e.cast::<BinaryExpr>();
            match binary.op {
                TokenKind::OP_EQ
                | TokenKind::OP_NE
                | TokenKind::OP_LT
                | TokenKind::OP_LE
                | TokenKind::OP_GT
                | TokenKind::OP_GE
                | TokenKind::OP_AMP
                | TokenKind::OP_BOR
                | TokenKind::OP_XOR => {
                    probe_operand(binary.get().left.get().must(), depth + 1)
                        && probe_operand(binary.get().right.get().must(), depth + 1)
                }
                _ => false,
            }
        }
        _ => false,
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn defer_constant_probe(
        &self,
        expr: Node<'u, Expr>,
        result: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        let Some(facts) = expr.get().facts.get() else {
            return Ok(false);
        };
        if !self.lowering_.optimized_c_source_.get()
            || expr.kind != ExprKind::Call
            || facts.value() != 0
            || facts.entity.get_as::<FunctionEntity>().is_none_or(|func| {
                func.gnu_builtin.get() != super::gnu_builtins_h::GnuBuiltin::ConstantP
            })
        {
            return Ok(false);
        }
        let call = expr.cast::<CallExpr>();
        let operand = call.get().arguments.get(0).must().get().must();
        if !probe_operand(operand, 0) {
            return Ok(false);
        }
        let mut value = self.rvalue(operand)?;
        if storage_bytes(value.r#type) < 4 {
            value = self.convert_op(ConvertOp::ZExt, Type::scalar(TypeKind::I32), &value)?;
        }
        let query = self.unary(UnaryOp::IsConstant, &value)?;
        *result = self.fit(&query, facts.r#type.get().must())?;
        self.program_.set_deferred_constant_probes(true);
        Ok(true)
    }

    fn object_size(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let mode = (facts.value() >> 8) as u32;
        let arg = WithoutParentheses(expr.get().arguments.get(0).must().get().must());
        if self.lowering_.optimized_c_source_.get() && mode & 1 != 0 && arg.kind == ExprKind::Member
        {
            let member = arg.cast::<MemberExpr>();
            let arg_facts = arg.get().facts.get().must();
            let ty = arg_facts.r#type.get().must();
            let mut base = member
                .get()
                .base
                .get()
                .must()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type();
            if member.op == TokenKind::OP_ARROW && base.kind == SemanticKind::Pointer {
                base = base.pointee().must();
            }
            let record = base.unqualified_type().class_entity();
            if ty.kind == SemanticKind::Array
                && ty.bound != 0
                && !ty.runtime_array()
                && record.is_some_and(|record| {
                    record.key.get() != TokenKind::KW_UNION
                        && record.last_member.get().is_some_and(|last| {
                            last.variable.get().map(std::ptr::from_ref)
                                != arg_facts.entity.get().map(std::ptr::from_ref)
                        })
                })
                && Self::side_effect_free(arg, false, 0)
            {
                let size = self.lowering_.size_of(ty, arg.location)?;
                return self.integer_semantic(facts.r#type.get().must(), size);
            }
        }
        self.integer_semantic(
            facts.r#type.get().must(),
            if mode & 2 != 0 { 0 } else { u64::MAX },
        )
    }

    #[inline(never)]
    pub fn absolute_float(&self, value: &RValue) -> Result<RValue, EmissionFailure> {
        let single = value.r#type.kind() == TypeKind::F32;
        let word = Type::scalar(if single { TypeKind::I32 } else { TypeKind::I64 });
        let mut copy = make_instruction(Opcode::Copy, word);
        copy.ops[0] = value.value;
        let mut bits = RValue {
            r#type: word,
            value: crate::compat::cpp_try!(self.emit_value(copy, word)),
        };
        let mask = crate::compat::cpp_try!(self.integer(
            word,
            if single {
                0x7fffffff
            } else {
                0x7fffffffffffffff
            },
        ));
        bits = crate::compat::cpp_try!(self.binary(BinaryOp::And, word, &bits, &mask, 0));
        copy = make_instruction(Opcode::Copy, value.r#type);
        copy.ops[0] = bits.value;
        let mut result = *value;
        result.value = crate::compat::cpp_try!(self.emit_value(copy, value.r#type));
        Ok(result)
    }
    pub fn va_list_tag(&self, list: Node<'u, Expr>) -> Result<Value, EmissionFailure> {
        if !super::target_model_h::pointer_va_list(self.program_.target())
            && list.get().facts.get().must().r#type.get().must().kind == SemanticKind::Pointer
        {
            return Ok(
                crate::compat::cpp_try!(self.operand(list, ConversionContext::Operand)).value,
            );
        }
        self.address(list)
    }
}
impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn trap_function(&self) -> Result<u32, SymbolFailure> {
        if self.trap_.get() != kNoId {
            return Ok(self.trap_.get());
        }
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_builtin_trap"));
        self.trap_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        signature.boundary.unwind = CUM_NO;
        signature.boundary.returns = CRM_NORETURN;
        let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            self.trap_.get(),
            SymbolKind::FunctionDeclaration,
            id,
        ));
        self.program_
            .set_symbol_binding(self.trap_.get() as usize, SBM_STRONG);
        let name = crate::compat::cpp_try!(self.intern_bytes(&b"cppgm_builtin_trap"[..18]));
        self.program_
            .set_symbol_object(self.trap_.get() as usize, name);
        Ok(self.trap_.get())
    }
}

use super::ast_expressions_h::{CallExpr, ParenExpr};
use super::expression_facts_h::ConversionForm;
use super::lowir_literals_h::float_literal;
use super::lowir_types_h::ComparePredicate;
use super::program_lowering_h::{SoftFloat, SoftFloatOf};
use super::soft_float_lowering_cpp::SoftFloatOfValue;
use super::token_kind_h::TokenKind;
use crate::compat::long_double::LongDouble;
/// The three immediate-vector dispatches lend only their own checked
/// arguments, result layout and runtime guard. No unrelated AST can be fed
/// through this view.
pub(super) struct VectorCallInput<'p, 'a, 'u> {
    lower: FunctionLowering<'p, 'a, 'u>,
    expr: Node<'u, CallExpr>,
}

pub(super) struct VectorCallFacts<'u>(&'u super::expression_facts_h::ExprFacts);

impl VectorCallFacts<'_> {
    pub(super) fn word(&self) -> u64 {
        self.0.value()
    }
}

impl<'p, 'a, 'u> VectorCallInput<'p, 'a, 'u> {
    #[inline(always)]
    pub(super) fn lowering(&self) -> FunctionLowering<'p, 'a, 'u> {
        self.lower
    }

    pub(super) fn facts(&self) -> VectorCallFacts<'u> {
        VectorCallFacts(self.expr.get().base_.facts.get().must())
    }

    pub(super) fn argument_count(&self) -> u32 {
        self.expr.arguments.len()
    }

    pub(super) fn operand(&self, index: u32) -> Result<RValue, EmissionFailure> {
        let arg = self.expr.get().arguments.get(index).must().get().must();
        self.lower.operand(arg, ConversionContext::Argument)
    }

    pub(super) fn discard(&self, index: u32) -> Result<(), EmissionFailure> {
        let arg = self.expr.get().arguments.get(index).must().get().must();
        self.lower.discard(arg)
    }

    pub(super) fn facts_and_result(
        &self,
    ) -> (
        VectorCallFacts<'u>,
        super::vector_lowering_cpp::VectorLayout<'p, 'a, 'u>,
    ) {
        let facts = self.facts();
        let ty = facts.0.r#type.get().must();
        let layout = super::vector_lowering_cpp::VectorLayout::new(self.lower, ty);
        (facts, layout)
    }

    pub(super) fn immediate_guard(
        &self,
    ) -> Result<
        super::lowir_instruction_h::SymbolId,
        super::source_inlining_cpp::SourceInliningFailure,
    > {
        self.lower.lowering_.source_immediate_guard()
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn classify_nan(&self, x: &RValue) -> Result<RValue, EmissionFailure> {
        let soft = SoftFloatOfValue(x.r#type);
        if soft == SoftFloat::Quad {
            return self.quad_classify(Intrinsic::IsNan, x, None);
        }
        let truth = if soft == SoftFloat::Half {
            crate::compat::cpp_try!(self.soft_compare(ComparePredicate::Ne, soft, x, x))
        } else {
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, x.r#type, x, x))
        };
        self.truth_i32(&truth)
    }
    pub fn classify_infinite(&self, x: &RValue) -> Result<RValue, EmissionFailure> {
        if SoftFloatOfValue(x.r#type) == SoftFloat::Half {
            return self.half_magnitude_at_least(x, 0x7c00);
        }
        let positive = crate::compat::cpp_try!(self.floating(
            x.r#type,
            &crate::compat::cpp_try!(float_literal(
                x.r#type.kind(),
                LongDouble::from_words(0x8000000000000000, 0x7fff),
            )),
        ));
        let negative = crate::compat::cpp_try!(self.unary(UnaryOp::Neg, &positive));
        let truth =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, x.r#type, x, &positive));
        let is_positive = crate::compat::cpp_try!(self.truth_i32(&truth));
        let truth =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, x.r#type, x, &negative));
        let is_negative = crate::compat::cpp_try!(self.truth_i32(&truth));
        self.binary(
            BinaryOp::Or,
            Type::scalar(TypeKind::I32),
            &is_positive,
            &is_negative,
            0,
        )
    }
    pub fn classify_finite(&self, x: &RValue) -> Result<RValue, EmissionFailure> {
        let i32 = Type::scalar(TypeKind::I32);
        let nan = crate::compat::cpp_try!(self.classify_nan(x));
        let one = crate::compat::cpp_try!(self.integer(i32, 1));
        let not_nan = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i32, &one, &nan, 0));
        let infinite = crate::compat::cpp_try!(self.classify_infinite(x));
        let one = crate::compat::cpp_try!(self.integer(i32, 1));
        let not_infinite =
            crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i32, &one, &infinite, 0));
        self.binary(BinaryOp::And, i32, &not_nan, &not_infinite, 0)
    }
    pub fn classify_normal(&self, x: &RValue) -> Result<RValue, EmissionFailure> {
        if SoftFloatOfValue(x.r#type) == SoftFloat::Half {
            let large = crate::compat::cpp_try!(self.half_magnitude_at_least(x, 0x0400));
            let finite = crate::compat::cpp_try!(self.classify_finite(x));
            return self.binary(
                BinaryOp::And,
                Type::scalar(TypeKind::I32),
                &finite,
                &large,
                0,
            );
        }
        // Rust has no long double scalar: the x87 minimum normal's exact words;
        // float/double minima widened as the original implicit conversion does.
        let mut least = LongDouble::from_words(0x8000000000000000, 1);
        if x.r#type.kind() == TypeKind::F64 {
            least = LongDouble::from_double(f64::MIN_POSITIVE);
        } else if x.r#type.kind() == TypeKind::F32 {
            least = LongDouble::from_float(f32::MIN_POSITIVE);
        }
        let i32 = Type::scalar(TypeKind::I32);
        let positive = crate::compat::cpp_try!(self.floating(
            x.r#type,
            &crate::compat::cpp_try!(float_literal(x.r#type.kind(), least))
        ));
        let negative = crate::compat::cpp_try!(self.unary(UnaryOp::Neg, &positive));
        let truth =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ge, x.r#type, x, &positive));
        let above = crate::compat::cpp_try!(self.truth_i32(&truth));
        let truth =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Le, x.r#type, x, &negative));
        let below = crate::compat::cpp_try!(self.truth_i32(&truth));
        let large = crate::compat::cpp_try!(self.binary(BinaryOp::Or, i32, &above, &below, 0));
        let finite = crate::compat::cpp_try!(self.classify_finite(x));
        self.binary(BinaryOp::And, i32, &finite, &large, 0)
    }
    pub fn bfloat_float(
        &self,
        expr: Node<'u, Expr>,
        value: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let mut e = expr;
        while let Some(paren) = e.downcast::<ParenExpr>() {
            e = paren.get().inner.get();
        }
        let facts = e.get().facts.get().must();
        let ty = if let Some(conversion) = facts.conversion.borrow()
            && conversion.constructor.borrow().is_none()
            && conversion.form != ConversionForm::Reference
            && let Some(result) = conversion.result.borrow()
        {
            result
        } else {
            facts.r#type.get().must()
        };
        if value.r#type.is_object() && SoftFloatOf(ty) == SoftFloat::BFloat {
            self.bfloat_widened(value)
        } else {
            Ok(*value)
        }
    }
    pub fn sign_bit(&self, x: &RValue) -> Result<RValue, EmissionFailure> {
        let ty = x.r#type;
        let mut value: Place = crate::compat::zeroed::zeroed();
        value.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::FloatingSignbit, ty)
        ));
        crate::compat::cpp_try!(self.store(ty, x, &value));
        let soft = SoftFloatOfValue(ty);
        let extended = ty.kind() == TypeKind::F80;
        let bits = Type::scalar(if ty.kind() == TypeKind::F32 {
            TypeKind::I32
        } else if extended || soft == SoftFloat::Half {
            TypeKind::I16
        } else {
            TypeKind::I64
        });
        let mut word: Place = crate::compat::zeroed::zeroed();
        word.storage = if extended {
            let address = crate::compat::cpp_try!(self.address_of(&value));
            crate::compat::cpp_try!(self.element_address(address, 4, 2))
        } else if soft == SoftFloat::Quad {
            let address = crate::compat::cpp_try!(self.address_of(&value));
            crate::compat::cpp_try!(self.element_address(address, 1, 8))
        } else {
            crate::compat::cpp_try!(self.address_of(&value))
        };
        let zero = crate::compat::cpp_try!(self.integer(bits, 0));
        let value = crate::compat::cpp_try!(self.load(bits, &word));
        let truth =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Lt, bits, &value, &zero));
        self.truth_i32(&truth)
    }
    pub fn quiet_bit(&self, x: &RValue) -> Result<RValue, EmissionFailure> {
        let ty = x.r#type;
        let mut value: Place = crate::compat::zeroed::zeroed();
        value.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::FloatingSignbit, ty)
        ));
        crate::compat::cpp_try!(self.store(ty, x, &value));
        let soft = SoftFloatOfValue(ty);
        let bits = Type::scalar(if ty.kind() == TypeKind::F32 {
            TypeKind::I32
        } else if soft == SoftFloat::Half {
            TypeKind::I16
        } else {
            TypeKind::I64
        });
        let position = if ty.kind() == TypeKind::F32 {
            22
        } else if ty.kind() == TypeKind::F64 {
            51
        } else if ty.kind() == TypeKind::F80 {
            62
        } else if soft == SoftFloat::Half {
            9
        } else {
            47
        };
        let mut word: Place = crate::compat::zeroed::zeroed();
        word.storage = if soft == SoftFloat::Quad {
            let address = crate::compat::cpp_try!(self.address_of(&value));
            crate::compat::cpp_try!(self.element_address(address, 1, 8))
        } else {
            crate::compat::cpp_try!(self.address_of(&value))
        };
        let one = crate::compat::cpp_try!(self.integer(bits, 1));
        let amount = crate::compat::cpp_try!(self.integer(bits, position));
        let read = crate::compat::cpp_try!(self.load(bits, &word));
        let shifted = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, bits, &read, &amount, 0));
        let bit = crate::compat::cpp_try!(self.binary(BinaryOp::And, bits, &shifted, &one, 0));
        let i32 = Type::scalar(TypeKind::I32);
        if bits.kind() == TypeKind::I32 {
            Ok(bit)
        } else {
            self.convert_op(
                if bits.kind() == TypeKind::I16 {
                    ConvertOp::ZExt
                } else {
                    ConvertOp::Trunc
                },
                i32,
                &bit,
            )
        }
    }
    pub fn flt_rounds(&self) -> Result<RValue, EmissionFailure> {
        let i32 = Type::scalar(TypeKind::I32);
        if is_wasm(self.program_.target()) {
            return self.constant(i32, 1);
        }

        let callee = crate::compat::cpp_try!(self.lowering_.fegetround_function());
        let mode = RValue {
            r#type: i32,
            value: crate::compat::cpp_try!(self.emit_call(
                i32,
                Value::symbol(callee),
                self.arguments_.len(),
                kNoId,
                false,
                false,
            )),
        };
        if is_aarch64(self.program_.target()) {
            let step = crate::compat::cpp_try!(self.integer(i32, 1 << 22));
            let next = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i32, &mode, &step, 0));
            let amount = crate::compat::cpp_try!(self.integer(i32, 22));
            let shifted =
                crate::compat::cpp_try!(self.binary(BinaryOp::Shr, i32, &next, &amount, 0));
            let mask = crate::compat::cpp_try!(self.integer(i32, 3));
            return self.binary(BinaryOp::And, i32, &shifted, &mask, 0);
        }

        let six = crate::compat::cpp_try!(self.integer(i32, 6));
        let nine = crate::compat::cpp_try!(self.integer(i32, 9));
        let shifted = crate::compat::cpp_try!(self.binary(BinaryOp::Shr, i32, &mode, &nine, 0));
        let shift = crate::compat::cpp_try!(self.binary(BinaryOp::And, i32, &shifted, &six, 0));
        let three = crate::compat::cpp_try!(self.integer(i32, 3));
        let forty_five = crate::compat::cpp_try!(self.integer(i32, 45));
        let shifted =
            crate::compat::cpp_try!(self.binary(BinaryOp::Shr, i32, &forty_five, &shift, 0));
        self.binary(BinaryOp::And, i32, &shifted, &three, 0)
    }
    pub fn memory_order(
        &self,
        order: Node<'u, Expr>,
        value: Option<&mut RValue>,
    ) -> Result<MemoryOrder, EmissionFailure> {
        let mut bits = 0;
        let lowered = crate::compat::cpp_try!(self.operand(order, ConversionContext::Argument));
        if self.is_integer_literal(&lowered, &mut bits) {
            return Ok(if bits < super::lowir_types_h::kMemoryOrderCount as u64 {
                MemoryOrder(bits as u8)
            } else {
                MemoryOrder::SeqCst
            });
        }
        if let Some(value) = value
            && lowered.r#type.is_integer()
        {
            *value = lowered;
        }
        Ok(MemoryOrder::SeqCst)
    }

    #[inline(never)]
    pub fn emit_ordered(
        &self,
        mut inst: Instruction,
        order: &RValue,
    ) -> Result<(), EmissionFailure> {
        use crate::compat::cpp_try;

        if order.value.kind == ValueKind::None {
            cpp_try!(self.emit(&inst));
            return Ok(());
        }
        let weak = cpp_try!(self.new_block(BlockKind::OrderWeak));
        let seq_cst = cpp_try!(self.new_block(BlockKind::OrderSeqCst));
        let end = cpp_try!(self.new_block(BlockKind::OrderEnd));
        let limit = cpp_try!(self.integer(order.r#type, u64::from(MemoryOrder::SeqCst.0)));
        let test = cpp_try!(self.compare(ComparePredicate::Ult, order.r#type, order, &limit));
        cpp_try!(self.branch(&test, weak, seq_cst));
        cpp_try!(self.place(weak));
        inst.order = if inst.op == Opcode::AtomicStore {
            MemoryOrder::Release
        } else {
            MemoryOrder::AcqRel
        };
        cpp_try!(self.emit(&inst));
        cpp_try!(self.jump(end));
        cpp_try!(self.place(seq_cst));
        inst.order = MemoryOrder::SeqCst;
        cpp_try!(self.emit(&inst));
        cpp_try!(self.jump(end));
        self.place(end)
    }
    #[inline(never)]
    pub fn source_location(
        &self,
        kind: Intrinsic,
        mut location: u32,
    ) -> Result<RValue, EmissionFailure> {
        if self.source_site_.get() != Self::kNoSourceSite {
            location = self.source_site_.get();
        }
        let i32 = Type::scalar(TypeKind::I32);
        if kind == Intrinsic::SourceLine {
            let line = crate::compat::cpp_try!(
                self.lowering_
                    .source_line(location)
                    .map_err(SymbolFailure::from)
            );
            return Ok(crate::compat::cpp_try!(self.integer(i32, line)));
        }
        if kind == Intrinsic::SourceColumn {
            return Ok(crate::compat::cpp_try!(self.integer(i32, 0)));
        }
        let mut function = self.function_.get();
        let closure = function.and_then(|function| {
            if !function.member.get() {
                return None;
            }
            let owner = function.base.owner.get()?;
            if owner.kind != ScopeKind::Class {
                return None;
            }
            let class = owner.entity.get_as::<ClassEntity>()?;
            self.lowering_
                .unit_graph()
                .closure_facts_ref(std::ptr::from_ref(class))
        });
        if let Some(closure) = closure
            && let Some(invoker) = closure.invoker.get()
            && function.is_some_and(|current| std::ptr::eq(invoker, current))
            && let Some(call) = closure.call.get()
        {
            function = Some(call);
        }
        let mut text: Place = crate::compat::zeroed::zeroed();
        let name = if kind == Intrinsic::SourceFile {
            let file = crate::compat::cpp_try!(
                self.lowering_
                    .source_file(location)
                    .map_err(SymbolFailure::from)
            );
            crate::compat::cpp_try!(self.lowering_.predefined_name(file.as_bytes()))
        } else if let Some(function) = function {
            let name = crate::compat::cpp_try!(
                super::pretty_function_h::PredefinedFunctionName(function)
                    .map_err(SymbolFailure::from)
            );
            crate::compat::cpp_try!(self.lowering_.predefined_name(name.as_bytes()))
        } else {
            crate::compat::cpp_try!(self.lowering_.predefined_name(b""))
        };
        text.storage = Value::symbol(name);
        Ok(RValue {
            r#type: self.program_.pointer_type(),
            value: crate::compat::cpp_try!(self.address_of(&text)),
        })
    }
}
impl ProgramLowering<'_> {
    pub fn fegetround_function(&self) -> Result<u32, SymbolFailure> {
        if self.fegetround_.get() != kNoId {
            return Ok(self.fegetround_.get());
        }
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_libc_fegetround",));
        self.fegetround_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        let signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::I32),
            boundary: Default::default(),
        };
        let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            self.fegetround_.get(),
            SymbolKind::FunctionDeclaration,
            id,
        ));
        self.program_.set_symbol_linkage(
            self.fegetround_.get() as usize,
            super::ir_symbol_model_h::LLM_C,
        );
        self.program_
            .set_symbol_binding(self.fegetround_.get() as usize, SBM_STRONG);
        let name = crate::compat::cpp_try!(self.intern_bytes(&b"fegetround"[..10]));
        self.program_
            .set_symbol_object(self.fegetround_.get() as usize, name);
        Ok(self.fegetround_.get())
    }
    #[inline(never)]
    pub fn memset_function(&self) -> Result<u32, SymbolFailure> {
        if self.memset_.get() != kNoId {
            return Ok(self.memset_.get());
        }
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_builtin_memset"));
        self.memset_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        let types = [
            self.program_.pointer_type(),
            Type::scalar(TypeKind::I32),
            AbiWordType(self.program_.target()),
        ];
        for i in 0..3 {
            let name = crate::compat::cpp_try!(self.argument_name(i));
            let parameter = super::lowir_program_h::Parameter {
                metadata: Default::default(),
                name,
                r#type: types[i as usize],
            };
            crate::compat::cpp_try!(self.program_.push_parameter(parameter,));
        }
        signature.parameter_count = 3;
        signature.result = types[0];
        signature.boundary.unwind = CUM_NO;
        let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            self.memset_.get(),
            SymbolKind::FunctionDeclaration,
            id,
        ));
        self.program_
            .set_symbol_binding(self.memset_.get() as usize, SBM_STRONG);
        let name = crate::compat::cpp_try!(self.intern_bytes(&b"cppgm_builtin_memset"[..20]));
        self.program_
            .set_symbol_object(self.memset_.get() as usize, name);
        Ok(self.memset_.get())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn bit_count(&self, kind: Intrinsic, mut x: RValue) -> Result<RValue, EmissionFailure> {
        let ty = x.r#type;
        let width = if ty.kind() == TypeKind::I64 { 64 } else { 32 };
        let i32 = Type::scalar(TypeKind::I32);
        // Preserve the original zero-literal emission before either branch; its
        // POD assignment is overwritten on every branch and has no destructor.
        let _ = crate::compat::cpp_try!(self.integer(ty, 0));
        let mut count;
        if kind == Intrinsic::FindFirstSet {
            let one = crate::compat::cpp_try!(self.integer(i32, 1));
            let trailing =
                crate::compat::cpp_try!(self.bit_count(Intrinsic::CountTrailingZeros, x));
            count = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i32, &trailing, &one, 0));
            let zero = crate::compat::cpp_try!(self.integer(ty, 0));
            let nonzero =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, ty, &x, &zero));
            let mut choice = make_instruction(Opcode::Select, i32);
            choice.ops[0] = nonzero.value;
            choice.ops[1] = count.value;
            choice.ops[2] = crate::compat::cpp_try!(self.integer(i32, 0)).value;
            count.value = crate::compat::cpp_try!(self.emit_value(choice, i32));
            count.r#type = i32;
            return Ok(count);
        }
        if kind == Intrinsic::PopCount && self.lowering_.popcnt() {
            count = crate::compat::cpp_try!(self.unary(UnaryOp::CountOnes, &x));
        } else if kind == Intrinsic::PopCount {
            let m1 = 0x5555555555555555;
            let m2 = 0x3333333333333333;
            let m4 = 0x0f0f0f0f0f0f0f0f;
            let h01 = 0x0101010101010101;
            let mask = crate::compat::cpp_try!(self.integer(ty, m1));
            let one = crate::compat::cpp_try!(self.integer(ty, 1));
            let shifted = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, ty, &x, &one, 0));
            let pairs = crate::compat::cpp_try!(self.binary(BinaryOp::And, ty, &shifted, &mask, 0));
            x = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, ty, &x, &pairs, 0));
            let mask = crate::compat::cpp_try!(self.integer(ty, m2));
            let two = crate::compat::cpp_try!(self.integer(ty, 2));
            let shifted = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, ty, &x, &two, 0));
            let high_pairs =
                crate::compat::cpp_try!(self.binary(BinaryOp::And, ty, &shifted, &mask, 0));
            let mask = crate::compat::cpp_try!(self.integer(ty, m2));
            let low_pairs = crate::compat::cpp_try!(self.binary(BinaryOp::And, ty, &x, &mask, 0));
            x = crate::compat::cpp_try!(self.binary(BinaryOp::Add, ty, &low_pairs, &high_pairs, 0));
            let mask = crate::compat::cpp_try!(self.integer(ty, m4));
            let four = crate::compat::cpp_try!(self.integer(ty, 4));
            let shifted = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, ty, &x, &four, 0));
            let added = crate::compat::cpp_try!(self.binary(BinaryOp::Add, ty, &x, &shifted, 0));
            x = crate::compat::cpp_try!(self.binary(BinaryOp::And, ty, &added, &mask, 0));
            let shift = crate::compat::cpp_try!(self.integer(ty, width - 8));
            let multiplier = crate::compat::cpp_try!(self.integer(ty, h01));
            let bytes = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, ty, &x, &multiplier, 0));
            count = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, ty, &bytes, &shift, 0));
        } else {
            count = crate::compat::cpp_try!(self.unary(
                if kind == Intrinsic::CountLeadingZeros {
                    UnaryOp::CountLeadingZeros
                } else {
                    UnaryOp::CountTrailingZeros
                },
                &x,
            ));
        }
        if width != 32 {
            return self.convert_op(ConvertOp::Trunc, i32, &count);
        }
        if count.r#type == i32 || self.lowering_.object_mode() {
            Ok(count)
        } else {
            self.copy(i32, &count)
        }
    }

    fn bit_count_precision(
        &self,
        kind: Intrinsic,
        mut x: RValue,
        precision: u32,
    ) -> Result<RValue, EmissionFailure> {
        use crate::compat::cpp_try;

        let i32 = Type::scalar(TypeKind::I32);
        let mut width = integer_bits(x.r#type.kind());
        if width < 32 {
            width = 32;
            x = cpp_try!(self.convert_op(ConvertOp::ZExt, Type::scalar(TypeKind::U32), &x));
        }

        let leading = kind == Intrinsic::CountLeadingZeros;
        let mut count = if width == 128 {
            let i64 = Type::scalar(TypeKind::I64);
            let low = cpp_try!(self.convert_op(ConvertOp::Trunc, i64, &x));
            let shift = cpp_try!(self.integer_bits(x.r#type, &Literal { low: 64, high: 0 }));
            let shifted = cpp_try!(self.binary(BinaryOp::UShr, x.r#type, &x, &shift, 0));
            let high = cpp_try!(self.convert_op(ConvertOp::Trunc, i64, &shifted));
            let low_count = cpp_try!(self.bit_count(kind, low));
            let high_count = cpp_try!(self.bit_count(kind, high));
            if kind == Intrinsic::PopCount {
                return self.binary(BinaryOp::Add, i32, &low_count, &high_count, 0);
            }
            let first = if leading { high_count } else { low_count };
            let sixty_four = cpp_try!(self.integer(i32, 64));
            let second = cpp_try!(self.binary(
                BinaryOp::Add,
                i32,
                &sixty_four,
                if leading { &low_count } else { &high_count },
                0,
            ));
            let zero = cpp_try!(self.integer(i64, 0));
            let nonzero = cpp_try!(self.compare(
                ComparePredicate::Ne,
                i64,
                if leading { &high } else { &low },
                &zero,
            ));
            cpp_try!(self.select_value(&nonzero, &first, &second))
        } else {
            cpp_try!(self.bit_count(kind, x))
        };
        if leading && precision != width {
            let widening = cpp_try!(self.integer(i32, u64::from(width - precision)));
            count = cpp_try!(self.binary(BinaryOp::Sub, i32, &count, &widening, 0));
        }
        Ok(count)
    }

    fn stdc_bit_builtin(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        use crate::compat::cpp_try;

        let facts = expr.get().base_.facts.get().must();
        let packed = facts.value();
        let op = StdcBitOp((packed >> 8) as u8);
        let argument = expr.get().arguments.get(0).must().get().must();
        let x = cpp_try!(self.operand(argument, ConversionContext::Argument));
        let i32 = Type::scalar(TypeKind::I32);
        let ty = x.r#type;
        let width = (packed >> 16) as u32;
        let zero = cpp_try!(self.integer(ty, 0));
        let result_type = facts.r#type.get().must();
        let count_result = |this: &Self, count: &RValue| {
            let result = cpp_try!(this.lowering_.storage_type(result_type));
            if count.r#type == result {
                Ok(*count)
            } else {
                this.copy(result, count)
            }
        };

        if matches!(
            op,
            StdcBitOp::CountOnes | StdcBitOp::CountZeros | StdcBitOp::HasSingleBit
        ) {
            let count = cpp_try!(self.bit_count_precision(Intrinsic::PopCount, x, width));
            if op == StdcBitOp::HasSingleBit {
                let one = cpp_try!(self.integer(i32, 1));
                return self.compare(ComparePredicate::Eq, i32, &count, &one);
            }
            let count = if op == StdcBitOp::CountOnes {
                count
            } else {
                let width = cpp_try!(self.integer(i32, u64::from(width)));
                cpp_try!(self.binary(BinaryOp::Sub, i32, &width, &count, 0))
            };
            return count_result(self, &count);
        }
        if matches!(op, StdcBitOp::BitCeil | StdcBitOp::BitFloor) {
            let ceil = op == StdcBitOp::BitCeil;
            let one = cpp_try!(self.integer(ty, 1));
            let mut value = x;
            if ceil {
                value = cpp_try!(self.binary(BinaryOp::Sub, ty, &x, &one, 0));
                value = cpp_try!(self.normalize_bit_int_width(&value, width, false));
            }
            value = cpp_try!(self.binary(BinaryOp::Or, ty, &value, &one, 0));
            let count =
                cpp_try!(self.bit_count_precision(Intrinsic::CountLeadingZeros, value, width));
            let top = cpp_try!(self.integer(i32, u64::from(width - 1)));
            let mut index = cpp_try!(self.binary(BinaryOp::Sub, i32, &top, &count, 0));
            let active = cpp_try!(self.compare(
                ComparePredicate::Ugt,
                ty,
                &x,
                if ceil { &one } else { &zero }
            ));
            let storage_width = integer_bits(ty.kind());
            let mut base = cpp_try!(self.integer(ty, if ceil { 2 } else { 1 }));
            if storage_width == 128 {
                let inactive_base = cpp_try!(self.integer(i32, u64::from(ceil)));
                let active_base = cpp_try!(self.integer(i32, if ceil { 2 } else { 1 }));
                let chosen = cpp_try!(self.select_value(&active, &active_base, &inactive_base));
                base = cpp_try!(self.convert_op(ConvertOp::ZExt, ty, &chosen));
                if ceil {
                    let zero = cpp_try!(self.integer(i32, 0));
                    index = cpp_try!(self.select_value(&active, &index, &zero));
                }
            }
            let shift = if storage_width == 32 {
                index
            } else {
                cpp_try!(self.convert_op(
                    if storage_width < 32 {
                        ConvertOp::Trunc
                    } else {
                        ConvertOp::ZExt
                    },
                    ty,
                    &index,
                ))
            };
            let power = cpp_try!(self.binary(BinaryOp::Shl, ty, &base, &shift, 0));
            let power = cpp_try!(self.normalize_bit_int_width(&power, width, false));
            let result = if storage_width == 128 {
                power
            } else {
                cpp_try!(self.select_value(&active, &power, if ceil { &one } else { &zero }))
            };
            return self.convert(
                &result,
                argument.get().facts.get().must().r#type.get().must(),
                result_type,
                ConversionContext::Cast,
                false,
            );
        }
        let trailing = matches!(
            op,
            StdcBitOp::TrailingZeros
                | StdcBitOp::TrailingOnes
                | StdcBitOp::FirstTrailingZero
                | StdcBitOp::FirstTrailingOne
        );
        let complement = matches!(
            op,
            StdcBitOp::LeadingOnes
                | StdcBitOp::TrailingOnes
                | StdcBitOp::FirstLeadingZero
                | StdcBitOp::FirstTrailingZero
        );
        let first = matches!(
            op,
            StdcBitOp::FirstLeadingZero
                | StdcBitOp::FirstTrailingZero
                | StdcBitOp::FirstLeadingOne
                | StdcBitOp::FirstTrailingOne
        );
        let value = if complement {
            let inverted = cpp_try!(self.unary(UnaryOp::BitNot, &x));
            cpp_try!(self.normalize_bit_int_width(&inverted, width, false))
        } else {
            x
        };
        let nonzero = cpp_try!(self.compare(ComparePredicate::Ne, ty, &value, &zero));
        let kind = if trailing {
            Intrinsic::CountTrailingZeros
        } else {
            Intrinsic::CountLeadingZeros
        };
        let mut count = cpp_try!(self.bit_count_precision(kind, value, width));
        if first {
            let one = cpp_try!(self.integer(i32, 1));
            count = cpp_try!(self.binary(BinaryOp::Add, i32, &count, &one, 0));
        } else if op == StdcBitOp::BitWidth {
            let width = cpp_try!(self.integer(i32, u64::from(width)));
            count = cpp_try!(self.binary(BinaryOp::Sub, i32, &width, &count, 0));
        }
        let empty = if first || op == StdcBitOp::BitWidth {
            0
        } else {
            u64::from(width)
        };
        let empty = cpp_try!(self.integer(i32, empty));
        let selected = cpp_try!(self.select_value(&nonzero, &count, &empty));
        count_result(self, &selected)
    }
}

use super::binary128_cpp as binary128;
use super::lowir_literals_h::{SpecialFloat, special_float};
use super::string_literals_h::{BuiltinNan, BuiltinNanPayload};
impl ProgramLowering<'_> {
    fn noop_coroutine_frame(&self) -> Result<u32, EmissionFailure> {
        use super::ir_symbol_model_h::SBM_INTERNAL;
        use super::lowir_instruction_h::Constant;
        use super::lowir_program_h::{DataItem, Global, Parameter};
        use super::lowir_types_h::{DataItemKind, GlobalInit};
        use crate::compat::cpp_try;

        if self.noop_coroutine_.get() != kNoId {
            return Ok(self.noop_coroutine_.get());
        }
        let zero_constant = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let program = &self.program_;
        let pointer = program.pointer_type();
        let spelling = cpp_try!(
            ByteString::from_bytes(b"cppgm_noop_coroutine_entry").map_err(SymbolFailure::from)
        );
        let entry = cpp_try!(
            self.new_symbol(spelling.as_bytes())
                .map_err(SymbolFailure::from)
        );
        drop(spelling);
        let mut signature = Signature {
            first_parameter: program.parameters_len() as u32,
            parameter_count: 1,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        signature.boundary.unwind = CUM_NO;
        let parameter = Parameter {
            metadata: Default::default(),
            name: cpp_try!(self.intern_bytes(&b"frame"[..5])),
            r#type: pointer,
        };
        cpp_try!(program.push_parameter(parameter));
        let signature_id = cpp_try!(program.add_signature(&signature));
        cpp_try!(program.declare_function(entry, SymbolKind::FunctionDefinition, signature_id));
        program.set_symbol_binding(entry as usize, SBM_INTERNAL);
        cpp_try!(
            program.with_temporary_builder::<_, crate::compat::BadAlloc>(entry, |builder| {
                let start = cpp_try!(builder.add_block(self.entry_name(), BlockKind::Plain));
                cpp_try!(builder.place_block(start));
                builder.set_insertion_block(start);
                cpp_try!(builder.ret(signature.result, Value::none()));
                if !self.streaming() {
                    builder.finish();
                }
                Ok(())
            },)
        );
        cpp_try!(self.release_definition(entry));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .functions
                .set(self.counters_.functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.functions.get();
                counter.pre_increment();
                self.counters_.functions.set(counter);
            }
        }

        let spelling = cpp_try!(
            ByteString::from_bytes(b"cppgm_noop_coroutine_frame").map_err(SymbolFailure::from)
        );
        self.noop_coroutine_.set(cpp_try!(
            self.new_symbol(spelling.as_bytes())
                .map_err(SymbolFailure::from)
        ));
        drop(spelling);
        let mut global = Global {
            typed: false,
            r#type: Type::scalar(TypeKind::Void),
            init: GlobalInit::Data,
            constant: zero_constant,
            address: 0,
            addend: 0,
            first_item: program.data_items_len() as u32,
            item_count: 3,
        };
        let address = DataItem {
            kind: DataItemKind::Address,
            r#type: pointer,
            constant: zero_constant,
            address: entry,
            amount: 0,
        };
        cpp_try!(self.data_item(&address));
        cpp_try!(self.data_item(&address));
        let promise = DataItem {
            kind: DataItemKind::Zero,
            r#type: Type::scalar(TypeKind::Void),
            constant: zero_constant,
            address: 0,
            amount: 1,
        };
        cpp_try!(self.data_item(&promise));
        let word = u64::from(pointer.pointer_bytes());
        cpp_try!(self.state_storage_type(&mut global, 2 * word + 1, word));
        cpp_try!(program.declare_global(
            self.noop_coroutine_.get(),
            SymbolKind::GlobalDefinition,
            &global,
        ));
        program.set_symbol_binding(self.noop_coroutine_.get() as usize, SBM_INTERNAL);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .globals
                .set(self.counters_.globals.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        Ok(self.noop_coroutine_.get())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    fn coroutine_handle(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
    ) -> Result<RValue, EmissionFailure> {
        use crate::compat::cpp_try;

        let pointer = self.program_.pointer_type();
        if kind == Intrinsic::CoroNoop {
            return Ok(RValue {
                value: Value::symbol(cpp_try!(self.lowering_.noop_coroutine_frame())),
                r#type: pointer,
            });
        }
        let invokes = kind == Intrinsic::CoroResume || kind == Intrinsic::CoroDestroy;
        let base = self.arguments_.len();
        let arguments = expr.get().arguments.as_nodes();
        if invokes {
            cpp_try!(self.note_call_arguments(None, arguments));
            cpp_try!(self.begin_call(true));
        }
        let frame = cpp_try!(self.operand(arguments[0].must(), ConversionContext::Argument));
        let facts = expr.get().base_.facts.get().must();
        if kind == Intrinsic::CoroPromise {
            let offset = facts.value() >> 9;
            let from_promise = facts.value() & (1 << 8) != 0;
            let delta = if from_promise {
                0u64.wrapping_sub(offset)
            } else {
                offset
            };
            let address = cpp_try!(self.element_address(frame.value, delta, 1));
            return Ok(RValue {
                value: address,
                r#type: pointer,
            });
        }
        let mut entry: Place = crate::compat::zeroed::zeroed();
        entry.storage = if kind == Intrinsic::CoroDestroy {
            cpp_try!(self.element_address(frame.value, u64::from(pointer.pointer_bytes()), 1))
        } else {
            frame.value
        };
        entry.untyped = true;
        let function = cpp_try!(self.load(pointer, &entry));
        if !invokes {
            let zero = cpp_try!(self.integer(pointer, 0));
            return self.compare(ComparePredicate::Eq, pointer, &function, &zero);
        }
        cpp_try!(self.arguments_.push(frame.value));
        let result = Type::scalar(TypeKind::Void);
        let signature = cpp_try!(
            self.lowering_
                .call_signature(facts.entity.get().must().r#type.get().must(), false)
        );
        let call = cpp_try!(self.emit_call(result, function.value, base, signature, true, false));
        self.end_call(true);
        Ok(RValue {
            value: call,
            r#type: result,
        })
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn wasm_float_builtin(
        &self,
        expr: Node<'u, CallExpr>,
        function: &'u FunctionEntity,
        result: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        use crate::compat::cpp_try;

        let ty = cpp_try!(
            self.lowering_
                .storage_type(expr.get().base_.facts.get().must().r#type.get().must())
        );
        if (ty.kind() != TypeKind::F32 && ty.kind() != TypeKind::F64) || expr.arguments.len() != 1 {
            return Ok(false);
        }
        let name = function
            .base
            .name
            .borrow()
            .must()
            .spelling_suffix_cstr(10)
            .to_bytes();
        let root = name == b"sqrt" || name == b"sqrtf";
        let direction = match name {
            b"floor" | b"floorf" => 1,
            b"ceil" | b"ceilf" => 2,
            b"trunc" | b"truncf" => 3,
            b"rint" | b"rintf" | b"nearbyint" | b"nearbyintf" => 0,
            _ => -1,
        };
        if !root && direction < 0 {
            return Ok(false);
        }
        let argument = cpp_try!(self.operand(
            expr.get().arguments.get(0).must().get().must(),
            ConversionContext::Argument
        ));
        let argument = cpp_try!(
            self.fit(
                &argument,
                function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .param_list()[0]
            )
        );
        if root {
            *result = cpp_try!(self.unary(UnaryOp::Sqrt, &argument));
            return Ok(true);
        }
        let wide = ty.kind() == TypeKind::F64;
        let packed = cpp_try!(self.vector_instruction(
            if wide {
                VectorOp::Fromf64
            } else {
                VectorOp::Fromf32
            },
            Some(&argument),
            None,
            None,
            -1,
            Type::scalar(TypeKind::V128),
        ));
        let rounded = cpp_try!(self.vector_instruction(
            if wide {
                VectorOp::Roundpd
            } else {
                VectorOp::Roundps
            },
            Some(&packed),
            None,
            None,
            direction,
            Type::scalar(TypeKind::V128),
        ));
        *result = cpp_try!(self.vector_instruction(
            if wide {
                VectorOp::Tof64
            } else {
                VectorOp::Tof32
            },
            Some(&rounded),
            None,
            None,
            -1,
            ty,
        ));
        Ok(true)
    }

    pub fn wasm_float_minmax(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        use crate::compat::cpp_try;

        let args = expr.get().arguments.as_nodes();
        let first = cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let second = cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
        let maximum = (expr.get().base_.facts.get().must().value() >> 8 & 1) != 0;
        let choose = |this: &Self, test: &RValue, yes: &RValue, no: &RValue| {
            let mut select = make_instruction(Opcode::Select, yes.r#type);
            select.ops[0] = test.value;
            select.ops[1] = yes.value;
            select.ops[2] = no.value;
            let mut result = *yes;
            result.value = cpp_try!(this.emit_value(select, yes.r#type));
            Ok::<RValue, EmissionFailure>(result)
        };
        let better = cpp_try!(self.compare(
            if maximum {
                ComparePredicate::Gt
            } else {
                ComparePredicate::Lt
            },
            first.r#type,
            &first,
            &second,
        ));
        let ordered = cpp_try!(choose(self, &better, &first, &second));
        let bits = self
            .lowering_
            .unit_graph()
            .types
            .fundamental_ref(if first.r#type.kind() == TypeKind::F32 {
                FundamentalType::Int
            } else {
                FundamentalType::LongLongInt
            })
            .must();
        let word = cpp_try!(self.reinterpret_bytes(&first, bits));
        let zero = cpp_try!(self.integer(word.r#type, 0));
        let negative = cpp_try!(self.compare(ComparePredicate::Lt, word.r#type, &word, &zero));
        let tied = cpp_try!(choose(
            self,
            &negative,
            if maximum { &second } else { &first },
            if maximum { &first } else { &second },
        ));
        let equal = cpp_try!(self.compare(ComparePredicate::Eq, first.r#type, &first, &second));
        let finite = cpp_try!(choose(self, &equal, &tied, &ordered));
        // The pinned GCC build evaluates the second compare before the first.
        let second_nan =
            cpp_try!(self.compare(ComparePredicate::Ne, second.r#type, &second, &second));
        let first_nan = cpp_try!(self.compare(ComparePredicate::Ne, first.r#type, &first, &first));
        let unordered = cpp_try!(self.binary(
            BinaryOp::Or,
            Type::scalar(TypeKind::I64),
            &first_nan,
            &second_nan,
            0
        ));
        let sum = cpp_try!(self.binary(BinaryOp::Add, first.r#type, &first, &second, 0));
        choose(self, &unordered, &sum, &finite)
    }

    #[inline(never)]
    pub fn intrinsic(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let semantic_type = facts.r#type.get().must();
        let kind = Intrinsic((facts.value() & 0xff) as u8);
        let args = expr.get().arguments.as_nodes();
        if SoftFloatOf(semantic_type) == SoftFloat::Quad
            && (kind == Intrinsic::Nan || kind == Intrinsic::NanSignaling || kind == Intrinsic::Inf)
        {
            if kind != Intrinsic::Inf {
                crate::compat::cpp_try!(self.discard(args[0].must()));
            }
            let payload = if kind == Intrinsic::Inf {
                0
            } else {
                crate::compat::cpp_try!(
                    BuiltinNanPayload(args[0].must()).map_err(SymbolFailure::from)
                )
            };
            let bits = if kind == Intrinsic::Inf {
                binary128::infinity()
            } else if kind == Intrinsic::Nan {
                binary128::quiet_nan(payload)
            } else {
                binary128::signaling_nan(payload)
            };
            return self.soft_constant(SoftFloat::Quad, bits.low, bits.high);
        }
        if kind == Intrinsic::Nan || kind == Intrinsic::Inf {
            let ty = crate::compat::cpp_try!(self.lowering_.storage_type(semantic_type));
            let value = if kind == Intrinsic::Nan {
                crate::compat::cpp_try!(
                    BuiltinNan(
                        FloatingRepresentationForTarget(
                            semantic_type.unqualified_type().fundamental,
                            semantic_type.layout_flags.target(),
                        ),
                        args[0].must(),
                    )
                    .map_err(SymbolFailure::from)
                )
            } else {
                LongDouble::from_words(0x8000000000000000, 0x7fff)
            };
            return Ok(crate::compat::cpp_try!(self.floating(
                ty,
                &crate::compat::cpp_try!(float_literal(ty.kind(), value))
            )));
        }
        if kind == Intrinsic::NanSignaling {
            crate::compat::cpp_try!(self.discard(args[0].must()));
            let ty = crate::compat::cpp_try!(self.lowering_.storage_type(semantic_type));
            let payload = crate::compat::cpp_try!(
                BuiltinNanPayload(args[0].must()).map_err(SymbolFailure::from)
            );
            let mut bits = special_float(ty.kind(), SpecialFloat::SignalingNaN, false);
            if ty.kind() == TypeKind::F32
                || ty.kind() == TypeKind::F64
                || ty.kind() == TypeKind::F80
            {
                let width = if ty.kind() == TypeKind::F32 {
                    22
                } else if ty.kind() == TypeKind::F64 {
                    51
                } else {
                    62
                };
                let mask = (1u64 << width) - 1;
                let fraction = if payload & mask != 0 {
                    payload & mask
                } else {
                    1u64 << (width - 1)
                };
                bits.low = if ty.kind() == TypeKind::F32 {
                    0x7f800000 | fraction
                } else if ty.kind() == TypeKind::F64 {
                    0x7ff0000000000000 | fraction
                } else {
                    0x8000000000000000 | fraction
                };
                bits.high = if ty.kind() == TypeKind::F80 {
                    0x7fff
                } else {
                    0
                };
            }
            return Ok(crate::compat::cpp_try!(self.floating(ty, &bits)));
        }
        if kind.0 >= Intrinsic::AddressOf.0 {
            return self.gnu_intrinsic(expr, kind);
        }
        if kind.0 >= Intrinsic::IsGreater.0 {
            let arg0 = args[0].must();
            let operand = crate::compat::cpp_try!(self.operand(arg0, ConversionContext::Operand));
            let x = crate::compat::cpp_try!(self.bfloat_float(arg0, &operand));
            let arg1 = args[1].must();
            let operand = crate::compat::cpp_try!(self.operand(arg1, ConversionContext::Operand));
            let y = crate::compat::cpp_try!(self.bfloat_float(arg1, &operand));
            let predicates = [
                ComparePredicate::Gt,
                ComparePredicate::Ge,
                ComparePredicate::Lt,
                ComparePredicate::Le,
            ];
            let i32 = Type::scalar(TypeKind::I32);
            let soft = SoftFloatOfValue(x.r#type);
            if soft == SoftFloat::Quad && kind != Intrinsic::IsUnordered {
                let predicate = if kind == Intrinsic::IsLessGreater {
                    ComparePredicate::Ne
                } else {
                    predicates[kind.0.wrapping_sub(Intrinsic::IsGreater.0) as usize]
                };
                let ordered = crate::compat::cpp_try!(self.quad_compare(predicate, &x, &y, false));
                return self.truth_i32(&ordered);
            }
            let ordered =
                |this: &Self, predicate: ComparePredicate| -> Result<RValue, EmissionFailure> {
                    let truth = if soft != SoftFloat::None {
                        crate::compat::cpp_try!(this.soft_compare(predicate, soft, &x, &y))
                    } else {
                        crate::compat::cpp_try!(this.compare(predicate, x.r#type, &x, &y))
                    };
                    this.truth_i32(&truth)
                };
            if kind == Intrinsic::IsLessGreater {
                let greater = crate::compat::cpp_try!(ordered(self, ComparePredicate::Gt));
                let less = crate::compat::cpp_try!(ordered(self, ComparePredicate::Lt));
                return self.binary(BinaryOp::Or, i32, &less, &greater, 0);
            }
            if kind == Intrinsic::IsUnordered {
                let y_nan = crate::compat::cpp_try!(self.classify_nan(&y));
                let x_nan = crate::compat::cpp_try!(self.classify_nan(&x));
                return self.binary(BinaryOp::Or, i32, &x_nan, &y_nan, 0);
            }
            return ordered(
                self,
                predicates[kind.0.wrapping_sub(Intrinsic::IsGreater.0) as usize],
            );
        }
        let operand_expr = args[args.len().wrapping_sub(1)].must();
        let value = crate::compat::cpp_try!(self.operand(operand_expr, ConversionContext::Operand));
        let x = crate::compat::cpp_try!(self.bfloat_float(operand_expr, &value));
        let i32 = Type::scalar(TypeKind::I32);
        let soft = SoftFloatOfValue(x.r#type);
        if soft == SoftFloat::Quad && kind != Intrinsic::FpClassify {
            return self.quad_classify(kind, &x, None);
        }
        match kind {
            Intrinsic::SignBit => return self.sign_bit(&x),
            Intrinsic::IsNan => return self.classify_nan(&x),
            Intrinsic::IsInf => return self.classify_infinite(&x),
            Intrinsic::IsSignaling => {
                let one = crate::compat::cpp_try!(self.integer(i32, 1));
                let quiet = crate::compat::cpp_try!(self.quiet_bit(&x));
                let signaling =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Xor, i32, &quiet, &one, 0));
                let nan = crate::compat::cpp_try!(self.classify_nan(&x));
                return self.binary(BinaryOp::And, i32, &nan, &signaling, 0);
            }
            Intrinsic::IsInfSign => {
                let infinite = crate::compat::cpp_try!(self.classify_infinite(&x));
                let sign = crate::compat::cpp_try!(self.sign_bit(&x));
                let negative =
                    crate::compat::cpp_try!(self.binary(BinaryOp::And, i32, &infinite, &sign, 0));
                let twice = crate::compat::cpp_try!(self.binary(
                    BinaryOp::Add,
                    i32,
                    &negative,
                    &negative,
                    0,
                ));
                return self.binary(BinaryOp::Sub, i32, &infinite, &twice, 0);
            }
            Intrinsic::IsFinite => return self.classify_finite(&x),
            Intrinsic::IsNormal => return self.classify_normal(&x),
            _ => {}
        }
        let mut codes = [RValue {
            value: Value::none(),
            r#type: Type::scalar(TypeKind::Void),
        }; 5];
        for i in 0..5 {
            codes[i] =
                crate::compat::cpp_try!(self.operand(args[i].must(), ConversionContext::Argument));
        }
        if soft == SoftFloat::Quad {
            return self.quad_classify(kind, &x, Some(&codes));
        }
        let nan = crate::compat::cpp_try!(self.classify_nan(&x));
        let infinite = crate::compat::cpp_try!(self.classify_infinite(&x));
        let one = crate::compat::cpp_try!(self.integer(i32, 1));
        let not_nan = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i32, &one, &nan, 0));
        let one = crate::compat::cpp_try!(self.integer(i32, 1));
        let not_infinite =
            crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i32, &one, &infinite, 0));
        let finite =
            crate::compat::cpp_try!(self.binary(BinaryOp::And, i32, &not_nan, &not_infinite, 0));
        let truth = if soft != SoftFloat::None {
            let zero = crate::compat::cpp_try!(self.soft_zero(soft));
            crate::compat::cpp_try!(self.soft_compare(ComparePredicate::Eq, soft, &x, &zero))
        } else {
            let zero = crate::compat::cpp_try!(self.floating(
                x.r#type,
                &crate::compat::cpp_try!(float_literal(
                    x.r#type.kind(),
                    LongDouble::from_words(0, 0)
                )),
            ));
            crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, x.r#type, &x, &zero))
        };
        let zero = crate::compat::cpp_try!(self.truth_i32(&truth));
        let normal = crate::compat::cpp_try!(self.classify_normal(&x));
        let one = crate::compat::cpp_try!(self.integer(i32, 1));
        let not_zero = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i32, &one, &zero, 0));
        let one = crate::compat::cpp_try!(self.integer(i32, 1));
        let not_normal = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i32, &one, &normal, 0));
        let nonnormal =
            crate::compat::cpp_try!(self.binary(BinaryOp::And, i32, &not_zero, &not_normal, 0));
        let subnormal =
            crate::compat::cpp_try!(self.binary(BinaryOp::And, i32, &finite, &nonnormal, 0));
        let truths = [nan, infinite, normal, subnormal, zero];
        let mut sum = crate::compat::cpp_try!(self.integer(i32, 0));
        for i in 0..5 {
            let weighted =
                crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i32, &codes[i], &truths[i], 0,));
            sum = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i32, &sum, &weighted, 0));
        }
        Ok(sum)
    }
    #[inline(never)]
    pub fn gnu_intrinsic(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
    ) -> Result<RValue, EmissionFailure> {
        if kind.0 >= Intrinsic::AtomicLoadN.0 && kind.0 <= Intrinsic::SyncValCompareSwap.0 {
            return self.atomic_intrinsic(expr, kind);
        }
        let pointer = self.program_.pointer_type();
        let none = RValue {
            value: Value::none(),
            r#type: Type::scalar(TypeKind::Void),
        };
        let facts = expr.get().base_.facts.get().must();
        let args = expr.get().arguments.as_nodes();
        match kind {
            Intrinsic::AtomicIsLockFree => return self.atomic_lock_free(expr),
            Intrinsic::AddressOf => {
                return Ok(RValue {
                    value: crate::compat::cpp_try!(self.address(args[0].must())),
                    r#type: pointer,
                });
            }
            Intrinsic::FrameAddress | Intrinsic::ReturnAddress => {
                let inst = make_instruction(Opcode::FrameAddress, pointer);
                let mut result = RValue {
                    value: crate::compat::cpp_try!(self.emit_value(inst, pointer)),
                    r#type: pointer,
                };
                let mut level = facts.value() >> 8;
                while level != 0 {
                    let mut frame: Place = crate::compat::zeroed::zeroed();
                    frame.storage = result.value;
                    frame.untyped = true;
                    result = crate::compat::cpp_try!(self.load(pointer, &frame));
                    level -= 1;
                }
                if kind == Intrinsic::FrameAddress {
                    return Ok(result);
                }
                let mut slot: Place = crate::compat::zeroed::zeroed();
                let offset = crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I64), 1));
                slot.storage = crate::compat::cpp_try!(self.index(
                    pointer,
                    super::ir_symbol_model_h::IPK_NONE.0,
                    result.value,
                    &offset,
                ))
                .value;
                slot.untyped = true;
                return self.load(pointer, &slot);
            }
            Intrinsic::WasmFloatMinMax => return self.wasm_float_minmax(expr),
            Intrinsic::CoroDestroy
            | Intrinsic::CoroDone
            | Intrinsic::CoroNoop
            | Intrinsic::CoroPromise
            | Intrinsic::CoroResume => return self.coroutine_handle(expr, kind),
            Intrinsic::WasmMemorySize | Intrinsic::WasmMemoryGrow => {
                let grow = kind == Intrinsic::WasmMemoryGrow;
                let size = self.program_.wasm_page_type();
                let mut inst = make_instruction(
                    if grow {
                        Opcode::MemoryGrow
                    } else {
                        Opcode::MemorySize
                    },
                    size,
                );
                if grow {
                    inst.ops[0] = crate::compat::cpp_try!(
                        self.operand(args[1].must(), ConversionContext::Argument)
                    )
                    .value;
                }
                return Ok(RValue {
                    value: crate::compat::cpp_try!(self.emit_value(inst, size)),
                    r#type: size,
                });
            }
            Intrinsic::Alloca => {
                let alignment = facts.value() >> 8;
                let bytes = crate::compat::cpp_try!(
                    self.operand(args[0].must(), ConversionContext::Argument)
                );
                return self.dynamic_stack_allocate(bytes, alignment);
            }
            Intrinsic::VaStart => {
                let mut inst = make_instruction(Opcode::VaStart, Type::scalar(TypeKind::Void));
                inst.ops[0] = crate::compat::cpp_try!(self.va_list_tag(args[0].must()));
                crate::compat::cpp_try!(self.emit(&inst));
                return Ok(none);
            }
            Intrinsic::VaEnd => {
                crate::compat::cpp_try!(self.address(args[0].must()));
                return Ok(none);
            }
            Intrinsic::VaCopy => {
                let arg0 = args[0].must();
                let destination = crate::compat::cpp_try!(self.va_list_tag(arg0));
                let source = crate::compat::cpp_try!(self.va_list_tag(args[1].must()));
                let mut list = arg0.get().facts.get().must().r#type.get().must();
                if !super::target_model_h::pointer_va_list(self.program_.target()) {
                    while list.kind == SemanticKind::Array || list.kind == SemanticKind::Pointer {
                        list = list.element_type().must();
                    }
                }
                crate::compat::cpp_try!(self.copy_object(
                    Some(list),
                    source,
                    destination,
                    expr.base_.location,
                ));
                return Ok(none);
            }
            Intrinsic::BitReverse => {
                use crate::compat::cpp_try;

                let mut value = cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
                let ty = value.r#type;
                let width = super::lowir_types_h::integer_bits(ty.kind());
                let width_mask = u64::MAX >> (64 - width);
                const MASKS: [u64; 3] =
                    [0x5555555555555555, 0x3333333333333333, 0x0f0f0f0f0f0f0f0f];
                for (i, bits) in MASKS.into_iter().enumerate() {
                    let mask = cpp_try!(self.integer(ty, bits & width_mask));
                    let shift = cpp_try!(self.integer(ty, 1u64 << i));
                    let low = cpp_try!(self.binary(BinaryOp::And, ty, &value, &mask, 0));
                    let shifted = cpp_try!(self.binary(BinaryOp::Shr, ty, &value, &shift, 0));
                    let high = cpp_try!(self.binary(BinaryOp::And, ty, &shifted, &mask, 0));
                    let shifted = cpp_try!(self.binary(BinaryOp::Shl, ty, &low, &shift, 0));
                    value = cpp_try!(self.binary(BinaryOp::Or, ty, &shifted, &high, 0));
                }
                return if ty.kind() == TypeKind::U8 {
                    Ok(value)
                } else {
                    self.unary(UnaryOp::ByteSwap, &value)
                };
            }
            Intrinsic::ByteSwap => {
                let value = crate::compat::cpp_try!(
                    self.operand(args[0].must(), ConversionContext::Argument)
                );
                return self.unary(UnaryOp::ByteSwap, &value);
            }
            Intrinsic::Prefetch => {
                use crate::compat::cpp_try;

                cpp_try!(self.discard(args[0].must()));
                for argument in &args[1..] {
                    let argument = argument.must();
                    if facts.value() >> 8 != 0 {
                        let control = cpp_try!(self.operand(argument, ConversionContext::Argument));
                        let guard = cpp_try!(
                            self.lowering_
                                .source_immediate_guard()
                                .map_err(super::program_lowering_cpp::ReleaseFailure::from)
                        );
                        cpp_try!(self.builder_.call(
                            Type::scalar(TypeKind::Void),
                            Value::symbol(guard),
                            std::slice::from_ref(&control.value),
                            kNoId,
                            0,
                            0,
                        ));
                    } else {
                        cpp_try!(self.discard(argument));
                    }
                }
                return Ok(none);
            }
            Intrinsic::Launder => {
                return self.operand(args[0].must(), ConversionContext::Argument);
            }
            Intrinsic::ExtractReturnAddress => {
                return self.operand(args[0].must(), ConversionContext::Argument);
            }
            Intrinsic::AssumeAligned => {
                let value = crate::compat::cpp_try!(
                    self.operand(args[0].must(), ConversionContext::Argument)
                );
                for arg in &args[1..] {
                    crate::compat::cpp_try!(self.discard(arg.must()));
                }
                return Ok(value);
            }
            Intrinsic::ReadMxcsr | Intrinsic::WriteMxcsr => {
                let word = Type::scalar(TypeKind::U32);
                let write = kind == Intrinsic::WriteMxcsr;
                let mut inst = make_instruction(
                    if write {
                        Opcode::WriteMxcsr
                    } else {
                        Opcode::ReadMxcsr
                    },
                    word,
                );
                if write {
                    inst.ops[0] = crate::compat::cpp_try!(
                        self.operand(args[0].must(), ConversionContext::Argument)
                    )
                    .value;
                    crate::compat::cpp_try!(self.builder_.append(inst));
                    return Ok(none);
                }
                return Ok(RValue {
                    value: crate::compat::cpp_try!(self.emit_value(inst, word)),
                    r#type: word,
                });
            }
            Intrinsic::FltRounds => return self.flt_rounds(),
            Intrinsic::ObjectSize => return self.object_size(expr),
            Intrinsic::MakeComplex => return self.make_complex(expr),
            Intrinsic::ReduceAnd
            | Intrinsic::ReduceOr
            | Intrinsic::ReduceXor
            | Intrinsic::ReduceAdd
            | Intrinsic::ReduceMul
            | Intrinsic::ReduceMax
            | Intrinsic::ReduceMin => return self.reduce_vector(expr, kind),
            Intrinsic::VectorInit | Intrinsic::VectorExtract | Intrinsic::VectorInsert => {
                return self.vector_lanes(expr, kind);
            }
            Intrinsic::VectorShiftLeftBytes | Intrinsic::VectorShiftRightBytes => {
                return self.shift_vector_bytes(expr, kind);
            }
            Intrinsic::VectorTruncate => return self.truncate_vector(expr),
            Intrinsic::VectorSignMask => return self.vector_sign_mask(expr),
            Intrinsic::VectorByteMinMax => return self.vector_byte_minmax(expr),
            Intrinsic::ElementwiseMinMax => return self.elementwise_minmax(expr),
            Intrinsic::VectorAndNot => return self.vector_andnot(expr),
            Intrinsic::VectorPack => return self.pack_vector(expr),
            Intrinsic::VectorPermute => return self.permute_vector(expr),
            Intrinsic::VectorUnpack => return self.unpack_vector(expr),
            Intrinsic::VectorShiftLanes => return self.shift_vector_lanes(expr),
            Intrinsic::VectorShuffle => return self.shuffle_vector(expr),
            Intrinsic::VectorTernary => {
                return VectorCallInput { lower: *self, expr }.ternary_vector();
            }
            Intrinsic::VectorCarrylessMultiply | Intrinsic::VectorPermuteHalves => {
                return VectorCallInput { lower: *self, expr }.binary_immediate_vector();
            }
            Intrinsic::VectorLanewise => return self.lanewise_vector(expr),
            Intrinsic::VectorImmediate => {
                return VectorCallInput { lower: *self, expr }.immediate_vector();
            }
            Intrinsic::SourceFile
            | Intrinsic::SourceLine
            | Intrinsic::SourceFunction
            | Intrinsic::SourceColumn => {
                return self.source_location(kind, expr.base_.location);
            }
            Intrinsic::SourceLocationRecord => {
                let location = if self.source_site_.get() != Self::kNoSourceSite {
                    self.source_site_.get()
                } else {
                    expr.base_.location
                };
                let ty = facts.r#type.get().must();
                let value = crate::compat::cpp_try!(
                    self.lowering_
                        .analyzer()
                        .source_location_value(ty, location, self.function_.get())
                        .map_err(SymbolFailure::from)
                );
                let mut result: RValue = crate::compat::zeroed::zeroed();
                if !crate::compat::cpp_try!(self.constant_rvalue(&value, ty, &mut result, location))
                {
                    return Err(crate::compat::cpp_try!(
                        super::program_lowering_h::LoweringError::new(
                            location,
                            c"invalid constant source location",
                        )
                    )
                    .into());
                }
                return Ok(result);
            }
            Intrinsic::IsConstantEvaluated => {
                return Ok(crate::compat::cpp_try!(
                    self.integer(Type::scalar(TypeKind::I64), 0)
                ));
            }
            Intrinsic::AddOverflow | Intrinsic::SubOverflow | Intrinsic::MulOverflow => {
                return self.overflow_intrinsic(expr, kind);
            }
            Intrinsic::AddCarry | Intrinsic::SubBorrow => {
                return self.carry_intrinsic(expr, kind == Intrinsic::SubBorrow);
            }
            Intrinsic::StdcBit => return self.stdc_bit_builtin(expr),
            Intrinsic::GenericCountLeadingZeros
            | Intrinsic::GenericCountTrailingZeros
            | Intrinsic::GenericPopCount => {
                return self.lower_generic_bit_count(kind, facts, args);
            }
            Intrinsic::NondeterministicValue => {
                return self.zero_value(facts.r#type.get().must());
            }
            Intrinsic::ClassifyType => {
                if args.len() > 1 {
                    for arg in args {
                        crate::compat::cpp_try!(self.discard(arg.must()));
                    }
                }
                let storage =
                    crate::compat::cpp_try!(self.lowering_.storage_type(facts.r#type.get().must()));
                return Ok(crate::compat::cpp_try!(
                    self.integer(storage, facts.value() >> 8)
                ));
            }
            _ => {}
        }
        let value =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        self.bit_count(kind, value)
    }

    fn lower_generic_bit_count(
        &self,
        kind: Intrinsic,
        facts: &'u crate::expression_facts_h::ExprFacts,
        args: &[Option<Node<'u, Expr>>],
    ) -> Result<RValue, EmissionFailure> {
        let arg0 = args[0].must();
        let given = crate::compat::cpp_try!(self.operand(arg0, ConversionContext::Argument));
        let width_for_zero = (facts.value() >> 8 & 1) != 0;
        let mut integer_kind = IntegralKind::new(0, false, false, false);
        IntegralKindOf(
            if width_for_zero {
                facts.r#type.get().must()
            } else {
                arg0.get().facts.get().must().r#type.get().must()
            },
            &mut integer_kind,
        );
        let bits = integer_kind.bits;
        let base = Intrinsic(
            kind.0
                .wrapping_sub(Intrinsic::GenericCountLeadingZeros.0)
                .wrapping_add(Intrinsic::CountLeadingZeros.0),
        );
        let i32 = Type::scalar(TypeKind::I32);
        let mut count = crate::compat::cpp_try!(self.bit_count_precision(base, given, bits));
        if args.len() == 2 {
            let zero = crate::compat::cpp_try!(self.integer(given.r#type, 0));
            let nonzero = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Ne,
                given.r#type,
                &given,
                &zero,
            ));
            let zero =
                crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
            let mut choice = make_instruction(Opcode::Select, i32);
            choice.ops[0] = nonzero.value;
            choice.ops[1] = count.value;
            choice.ops[2] = zero.value;
            count.value = crate::compat::cpp_try!(self.emit_value(choice, i32));
            count.r#type = i32;
        }
        if width_for_zero {
            use crate::compat::cpp_try;

            let zero = cpp_try!(self.integer(given.r#type, 0));
            let nonzero = cpp_try!(self.compare(ComparePredicate::Ne, given.r#type, &given, &zero));
            let width = cpp_try!(self.integer(i32, u64::from(bits)));
            count = cpp_try!(self.select_value(&nonzero, &count, &width));
            let int_type = self
                .lowering_
                .unit_graph()
                .types
                .fundamental_ref(FundamentalType::Int)
                .must();
            return self.convert(
                &count,
                int_type,
                facts.r#type.get().must(),
                ConversionContext::Cast,
                false,
            );
        }
        Ok(count)
    }
}

struct AtomicOperands<'u> {
    arguments: &'u [Option<Node<'u, Expr>>],
    expr: Node<'u, CallExpr>,
    pointer: &'u super::semantic_types_h::Type,
    stored: Type,
    object_type: Type,
    ty: Type,
    reinterpreted: bool,
    is_pointer: bool,
}
impl<'u> AtomicOperands<'u> {
    fn value_operand(
        &self,
        this: &FunctionLowering<'_, '_, 'u>,
        i: u32,
        through_pointer: bool,
    ) -> Result<RValue, EmissionFailure> {
        let argument = self.arguments[i as usize].must();
        let arg_facts = argument.get().facts.get().must();
        let operand_type = arg_facts.r#type.get().must();

        let value = if through_pointer {
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage =
                crate::compat::cpp_try!(this.operand(argument, ConversionContext::Argument)).value;
            crate::compat::cpp_try!(this.load(self.stored, &place))
        } else if !through_pointer && operand_type.unqualified_type().kind == SemanticKind::Class {
            let mut temporary: Place = crate::compat::zeroed::zeroed();
            let storage = crate::compat::cpp_try!(
                this.lowering_.storage_type(operand_type.unqualified_type())
            );
            temporary.storage = Value::slot(crate::compat::cpp_try!(
                this.generated_slot(SlotKind::Argobj, storage)
            ));
            let address = crate::compat::cpp_try!(this.address_of(&temporary));
            crate::compat::cpp_try!(this.initialize_from(
                argument,
                arg_facts.conversion.borrow(),
                address,
                self.expr.base_.location,
            ));
            crate::compat::cpp_try!(this.load(self.stored, &temporary))
        } else {
            let mut operand =
                crate::compat::cpp_try!(this.operand(argument, ConversionContext::Argument));
            if self.reinterpreted {
                operand = crate::compat::cpp_try!(this.reinterpret_atomic(&operand, self.ty));
            }
            operand
        };
        if value.r#type.kind() == TypeKind::Ptr {
            this.copy(self.ty, &value)
        } else {
            Ok(value)
        }
    }
    fn stored_bits(
        &self,
        this: &FunctionLowering<'_, '_, 'u>,
        value: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        if self.is_pointer {
            this.copy(self.stored, value)
        } else {
            Ok(*value)
        }
    }
    fn result_of(
        &self,
        this: &FunctionLowering<'_, '_, 'u>,
        value: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        if self.reinterpreted {
            this.reinterpret_atomic(value, self.object_type)
        } else {
            let stored = self.stored_bits(this, value)?;
            this.normalize_bit_int(
                &stored,
                self.pointer.element_type().must().unqualified_type(),
            )
        }
    }
    fn store_through(
        &self,
        this: &FunctionLowering<'_, '_, 'u>,
        i: u32,
        value: &RValue,
    ) -> Result<(), EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = crate::compat::cpp_try!(this.operand(
            self.arguments[i as usize].must(),
            ConversionContext::Argument
        ))
        .value;
        let value = crate::compat::cpp_try!(self.stored_bits(this, value));
        this.store(self.stored, &value, &place)
    }
}
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn atomic_intrinsic(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
    ) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        if facts.value() & kAtomicBufferedCall != 0 {
            return self.atomic_buffered(expr, kind);
        }
        if facts.value() & kAtomicRuntimeCall != 0 {
            return self.atomic_runtime_call(expr, kind);
        }
        let arguments = expr.get().arguments.as_nodes();
        let void_type = Type::scalar(TypeKind::Void);
        let none = RValue {
            value: Value::none(),
            r#type: void_type,
        };
        let implied = facts.value() >> 8;
        let order_at = |this: &Self, index: u32, value: Option<&mut RValue>| {
            if implied != 0 {
                Ok(MemoryOrder(implied.wrapping_sub(1) as u8))
            } else {
                this.memory_order(arguments[index as usize].must(), value)
            }
        };
        if kind == Intrinsic::AtomicThreadFence || kind == Intrinsic::AtomicSignalFence {
            let mut inst = make_instruction(
                if kind == Intrinsic::AtomicThreadFence {
                    Opcode::AtomicThreadFence
                } else {
                    Opcode::AtomicSignalFence
                },
                void_type,
            );
            let mut order = none;
            inst.order = if kind == Intrinsic::AtomicThreadFence {
                crate::compat::cpp_try!(order_at(self, 0, Some(&mut order)))
            } else {
                crate::compat::cpp_try!(order_at(self, 0, None))
            };
            crate::compat::cpp_try!(self.emit_ordered(inst, &order));
            return Ok(none);
        }
        let byte = kind == Intrinsic::AtomicTestAndSet || kind == Intrinsic::AtomicClear;
        let (operands, target) =
            crate::compat::cpp_try!(self.atomic_operands(expr, arguments, byte));
        let AtomicOperands {
            ty,
            stored,
            is_pointer,
            pointer,
            ..
        } = operands;
        match kind {
            Intrinsic::AtomicLoadN | Intrinsic::AtomicLoad => {
                let mut inst = make_instruction(Opcode::AtomicLoad, ty);
                inst.ops[0] = target;
                let destination = if kind == Intrinsic::AtomicLoad {
                    crate::compat::cpp_try!(
                        self.operand(arguments[1].must(), ConversionContext::Argument)
                    )
                    .value
                } else {
                    Value::none()
                };
                inst.order = crate::compat::cpp_try!(order_at(
                    self,
                    (arguments.len() as u32).wrapping_sub(1),
                    None
                ));
                let value = RValue {
                    value: crate::compat::cpp_try!(self.emit_value(inst, ty)),
                    r#type: ty,
                };
                if kind == Intrinsic::AtomicLoadN {
                    return operands.result_of(self, &value);
                }
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = destination;
                let value = crate::compat::cpp_try!(operands.stored_bits(self, &value));
                crate::compat::cpp_try!(self.store(stored, &value, &place));
                return Ok(none);
            }
            Intrinsic::AtomicStoreN | Intrinsic::AtomicStore | Intrinsic::AtomicClear => {
                let value = if byte || (implied != 0 && arguments.len() < 2) {
                    crate::compat::cpp_try!(self.integer(ty, 0))
                } else {
                    crate::compat::cpp_try!(operands.value_operand(
                        self,
                        1,
                        kind == Intrinsic::AtomicStore,
                    ))
                };
                let mut inst = make_instruction(Opcode::AtomicStore, ty);
                inst.ops[0] = value.value;
                inst.ops[1] = target;
                let mut order = none;
                inst.order = crate::compat::cpp_try!(order_at(
                    self,
                    (arguments.len() as u32).wrapping_sub(1),
                    Some(&mut order),
                ));
                crate::compat::cpp_try!(self.emit_ordered(inst, &order));
                return Ok(none);
            }
            Intrinsic::AtomicExchangeN
            | Intrinsic::AtomicExchange
            | Intrinsic::AtomicTestAndSet => {
                let value = if byte {
                    crate::compat::cpp_try!(self.integer(ty, 1))
                } else {
                    crate::compat::cpp_try!(operands.value_operand(
                        self,
                        1,
                        kind == Intrinsic::AtomicExchange,
                    ))
                };
                let mut inst = make_instruction(Opcode::AtomicExchange, ty);
                inst.ops[0] = target;
                inst.ops[1] = value.value;
                inst.order = crate::compat::cpp_try!(order_at(
                    self,
                    (arguments.len() as u32).wrapping_sub(1),
                    None
                ));
                let previous = RValue {
                    value: crate::compat::cpp_try!(self.emit_value(inst, ty)),
                    r#type: ty,
                };
                if kind == Intrinsic::AtomicTestAndSet {
                    let zero = crate::compat::cpp_try!(self.integer(ty, 0));
                    return self.compare(ComparePredicate::Ne, ty, &previous, &zero);
                }
                if kind == Intrinsic::AtomicExchangeN {
                    return operands.result_of(self, &previous);
                }
                crate::compat::cpp_try!(operands.store_through(self, 2, &previous));
                return Ok(none);
            }
            Intrinsic::AtomicCompareExchangeN | Intrinsic::AtomicCompareExchange => {
                let expected = crate::compat::cpp_try!(
                    self.operand(arguments[1].must(), ConversionContext::Argument)
                )
                .value;
                let desired = crate::compat::cpp_try!(operands.value_operand(
                    self,
                    2,
                    kind == Intrinsic::AtomicCompareExchange,
                ));
                crate::compat::cpp_try!(
                    self.operand(arguments[3].must(), ConversionContext::Argument)
                );
                let mut inst = make_instruction(Opcode::AtomicCompareExchange, ty);
                inst.ops[0] = target;
                inst.ops[1] = expected;
                inst.ops[2] = desired.value;
                inst.order = crate::compat::cpp_try!(self.memory_order(arguments[4].must(), None));
                inst.sub = crate::compat::cpp_try!(self.memory_order(arguments[5].must(), None)).0;
                let result_type = Type::scalar(TypeKind::I64);
                return Ok(RValue {
                    r#type: result_type,
                    value: crate::compat::cpp_try!(self.emit_value(inst, result_type)),
                });
            }
            Intrinsic::SyncBoolCompareSwap | Intrinsic::SyncValCompareSwap => {
                let mut expected: Place = crate::compat::zeroed::zeroed();
                expected.storage = Value::slot(crate::compat::cpp_try!(
                    self.generated_slot(SlotKind::AtomicExpected, ty)
                ));
                let value = crate::compat::cpp_try!(operands.value_operand(self, 1, false));
                crate::compat::cpp_try!(self.store(ty, &value, &expected));
                let desired = crate::compat::cpp_try!(operands.value_operand(self, 2, false));
                let mut inst = make_instruction(Opcode::AtomicCompareExchange, ty);
                inst.ops[0] = target;
                inst.ops[1] = crate::compat::cpp_try!(self.address_of(&expected));
                inst.ops[2] = desired.value;
                inst.order = MemoryOrder::SeqCst;
                inst.sub = MemoryOrder::SeqCst.0;
                let result_type = Type::scalar(TypeKind::I64);
                let result = RValue {
                    r#type: result_type,
                    value: crate::compat::cpp_try!(self.emit_value(inst, result_type)),
                };
                if kind == Intrinsic::SyncBoolCompareSwap {
                    return Ok(result);
                }
                let value = crate::compat::cpp_try!(self.load(ty, &expected));
                return operands.result_of(self, &value);
            }
            _ => {}
        }
        let mut value = crate::compat::cpp_try!(operands.value_operand(self, 1, false));
        let element = pointer.element_type().must();
        let pointee = if is_pointer {
            Some(
                element
                    .unqualified_type()
                    .element_type()
                    .must()
                    .unqualified_type(),
            )
        } else {
            None
        };
        let additive = kind == Intrinsic::AtomicFetchAdd
            || kind == Intrinsic::AtomicFetchSub
            || kind == Intrinsic::AtomicAddFetch
            || kind == Intrinsic::AtomicSubFetch;
        if additive
            && let Some(pointee) = pointee
            && element.cv & super::semantic_types_h::kAtomic != 0
            && pointee.kind != SemanticKind::Function
            && !(pointee.kind == SemanticKind::Fundamental
                && pointee.fundamental == FundamentalType::Void)
        {
            let size =
                crate::compat::cpp_try!(self.lowering_.size_of(pointee, expr.base_.location));
            let size = crate::compat::cpp_try!(self.integer(ty, size));
            value = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, ty, &value, &size, 0));
        }
        let order = crate::compat::cpp_try!(order_at(self, 2, None));
        let updated = crate::compat::cpp_try!(self.atomic_update(
            kind,
            ty,
            (target, &value),
            order,
            expr.base_.location,
            Some(element.unqualified_type()),
        ));
        operands.result_of(self, &updated)
    }

    fn reinterpret_atomic(&self, value: &RValue, to: Type) -> Result<RValue, EmissionFailure> {
        let mut bits: Place = crate::compat::zeroed::zeroed();
        bits.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Bits, value.r#type)
        ));
        bits.untyped = true;
        crate::compat::cpp_try!(self.store(value.r#type, value, &bits));
        self.load(to, &bits)
    }

    fn atomic_operands(
        &self,
        expr: Node<'u, CallExpr>,
        arguments: &'u [Option<Node<'u, Expr>>],
        byte: bool,
    ) -> Result<(AtomicOperands<'u>, Value), EmissionFailure> {
        let pointer_argument = arguments[0].must();
        let pointer = pointer_argument
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let object_type = if byte {
            Type::scalar(TypeKind::U8)
        } else {
            crate::compat::cpp_try!(self.lowering_.storage_type(pointer.element_type().must()))
        };
        let mut stored = object_type;
        let reinterpreted = !stored.is_integer()
            && stored.kind() != TypeKind::Ptr
            && pointer.element_type().must().unqualified_type().kind != SemanticKind::Class;
        if !stored.is_integer() && stored.kind() != TypeKind::Ptr {
            let size = crate::compat::cpp_try!(
                self.lowering_
                    .size_of(pointer.element_type().must(), expr.base_.location)
            );
            stored = Type::scalar(if size == 1 {
                TypeKind::I8
            } else if size == 2 {
                TypeKind::I16
            } else if size == 4 {
                TypeKind::I32
            } else {
                TypeKind::I64
            });
        }
        let is_pointer = stored.kind() == TypeKind::Ptr;
        let ty = if is_pointer {
            Type::scalar(if self.program_.pointer_type().pointer_bytes() == 4 {
                TypeKind::I32
            } else {
                TypeKind::I64
            })
        } else {
            stored
        };
        let target =
            crate::compat::cpp_try!(self.operand(pointer_argument, ConversionContext::Argument))
                .value;

        Ok((
            AtomicOperands {
                expr,
                arguments,
                pointer,
                stored,
                object_type,
                ty,
                reinterpreted,
                is_pointer,
            },
            target,
        ))
    }
}

use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lowir_instruction_h::Literal;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn overflow_intrinsic(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
    ) -> Result<RValue, EmissionFailure> {
        let args = expr.get().arguments.as_nodes();
        let left = args[0].must();
        let right = args[1].must();
        let left_facts = left.get().facts.get().must();
        let right_facts = right.get().facts.get().must();
        let left_type = left_facts.conversion.borrow().map_or_else(
            || left_facts.r#type.get().must(),
            |conversion| conversion.result.borrow().must(),
        );
        let right_type = right_facts.conversion.borrow().map_or_else(
            || right_facts.r#type.get().must(),
            |conversion| conversion.result.borrow().must(),
        );
        let a = crate::compat::cpp_try!(self.operand(left, ConversionContext::Argument));
        let b = crate::compat::cpp_try!(self.operand(right, ConversionContext::Argument));
        let packed = expr.get().base_.facts.get().must().value();
        let predicate = packed & kOverflowPredicate != 0;
        let argument = args[2].must();
        let result_facts = argument.get().facts.get().must();
        let converted = match result_facts.conversion.borrow() {
            None => result_facts.r#type.get().must(),
            Some(conversion) => conversion.result.borrow().must(),
        };
        let mut result_type = converted.unqualified_type();
        let mut target: Place = crate::compat::zeroed::zeroed();
        if predicate {
            crate::compat::cpp_try!(self.discard(argument));
        } else {
            target.storage =
                crate::compat::cpp_try!(self.operand(argument, ConversionContext::Argument)).value;
            result_type = result_type.element_type().must().unqualified_type();
        }
        let mut left_kind = IntegralKind::new(0, false, false, false);
        let mut right_kind = left_kind;
        let mut result_kind = left_kind;
        IntegralKindOf(left_type, &mut left_kind);
        IntegralKindOf(right_type, &mut right_kind);
        IntegralKindOf(result_type, &mut result_kind);
        let width = packed >> kOverflowResultWidthShift;
        if width != 0 && width < u64::from(result_kind.bits) {
            result_kind.bits = width as u32;
        }
        let stored = crate::compat::cpp_try!(self.lowering_.storage_type(result_type));
        let i64 = Type::scalar(TypeKind::I64);
        let same = width == 0
            && std::ptr::eq(left_type.unqualified_type(), result_type)
            && std::ptr::eq(right_type.unqualified_type(), result_type);
        if same
            && (kind != Intrinsic::MulOverflow || result_kind.bits == 32)
            && result_kind.bits >= 32
        {
            let ty = a.r#type;
            if kind == Intrinsic::MulOverflow {
                let widen = if result_kind.is_signed {
                    ConvertOp::SExt
                } else {
                    ConvertOp::ZExt
                };
                let wide_b = crate::compat::cpp_try!(self.convert_op(widen, i64, &b));
                let wide_a = crate::compat::cpp_try!(self.convert_op(widen, i64, &a));
                let wide =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &wide_a, &wide_b, 0));
                let narrow = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, ty, &wide));
                if !predicate {
                    crate::compat::cpp_try!(self.store(stored, &narrow, &target));
                }
                let lifted = crate::compat::cpp_try!(self.convert_op(widen, i64, &narrow));
                return self.compare(ComparePredicate::Ne, i64, &wide, &lifted);
            }
            let add = kind == Intrinsic::AddOverflow;
            let r = crate::compat::cpp_try!(self.binary(
                if add { BinaryOp::Add } else { BinaryOp::Sub },
                ty,
                &a,
                &b,
                0,
            ));
            if !predicate {
                crate::compat::cpp_try!(self.store(stored, &r, &target));
            }
            if !result_kind.is_signed {
                return if add {
                    self.compare(ComparePredicate::Ult, ty, &r, &a)
                } else {
                    self.compare(ComparePredicate::Ult, ty, &a, &b)
                };
            }
            let result_sign = crate::compat::cpp_try!(self.binary(
                BinaryOp::Xor,
                ty,
                if add { &b } else { &a },
                &r,
                0,
            ));
            let changed = crate::compat::cpp_try!(self.binary(
                BinaryOp::Xor,
                ty,
                &a,
                if add { &r } else { &b },
                0,
            ));
            let signs =
                crate::compat::cpp_try!(self.binary(BinaryOp::And, ty, &changed, &result_sign, 0));
            let zero = crate::compat::cpp_try!(self.integer(ty, 0));
            return self.compare(ComparePredicate::Lt, ty, &signs, &zero);
        }
        if left_kind.bits > 64 || right_kind.bits > 64 || result_kind.bits > 64 {
            return self.wide_overflow(
                kind,
                (&a, &left_kind),
                (&b, &right_kind),
                if predicate { None } else { Some(&target) },
                (stored, &result_kind),
            );
        }
        let i128 = Type::scalar(TypeKind::I128);
        let widen = |this: &Self, value: &RValue, kind: &IntegralKind| {
            this.convert_op(
                if kind.is_signed {
                    ConvertOp::SExt
                } else {
                    ConvertOp::ZExt
                },
                i128,
                value,
            )
        };
        let op = if kind == Intrinsic::AddOverflow {
            BinaryOp::Add
        } else if kind == Intrinsic::SubOverflow {
            BinaryOp::Sub
        } else {
            BinaryOp::Mul
        };
        let wide_b = crate::compat::cpp_try!(widen(self, &b, &right_kind));
        let wide_a = crate::compat::cpp_try!(widen(self, &a, &left_kind));
        let r = crate::compat::cpp_try!(self.binary(op, i128, &wide_a, &wide_b, 0));
        if !predicate {
            let narrow = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, stored, &r));
            crate::compat::cpp_try!(self.store(stored, &narrow, &target));
        }
        let bits = result_kind.bits;
        let max = if result_kind.is_signed {
            (1u64 << (bits - 1)) - 1
        } else if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        };
        let high = crate::compat::cpp_try!(self.integer(i64, max));
        let high = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, i128, &high));
        if kind == Intrinsic::MulOverflow && !left_kind.is_signed && !right_kind.is_signed {
            return self.compare(ComparePredicate::Ugt, i128, &r, &high);
        }
        let low = if result_kind.is_signed {
            let value = crate::compat::cpp_try!(self.integer(i64, !max));
            crate::compat::cpp_try!(self.convert_op(ConvertOp::SExt, i128, &value))
        } else {
            crate::compat::cpp_try!(self.integer(i128, 0))
        };
        let below = crate::compat::cpp_try!(self.compare(ComparePredicate::Lt, i128, &r, &low));
        let above = crate::compat::cpp_try!(self.compare(ComparePredicate::Gt, i128, &r, &high));
        self.binary(BinaryOp::Or, i64, &above, &below, 0)
    }

    fn carry_intrinsic(
        &self,
        expr: Node<'u, CallExpr>,
        subtract: bool,
    ) -> Result<RValue, EmissionFailure> {
        use crate::compat::cpp_try;

        let arguments = expr.get().arguments.as_nodes();
        let input = cpp_try!(self.operand(arguments[0].must(), ConversionContext::Argument));
        let left = cpp_try!(self.operand(arguments[1].must(), ConversionContext::Argument));
        let right = cpp_try!(self.operand(arguments[2].must(), ConversionContext::Argument));
        let mut target: Place = crate::compat::zeroed::zeroed();
        target.storage =
            cpp_try!(self.operand(arguments[3].must(), ConversionContext::Argument)).value;
        let word = left.r#type;
        let zero = cpp_try!(self.integer(input.r#type, 0));
        let flag = cpp_try!(self.compare(ComparePredicate::Ne, input.r#type, &input, &zero));
        let carry = if word == flag.r#type {
            flag
        } else {
            cpp_try!(self.convert_op(ConvertOp::Trunc, word, &flag))
        };
        let op = if subtract {
            BinaryOp::Sub
        } else {
            BinaryOp::Add
        };
        let partial = cpp_try!(self.binary(op, word, &left, &right, 0));
        let result = cpp_try!(self.binary(op, word, &partial, &carry, 0));
        cpp_try!(self.store(word, &result, &target));
        let first = if subtract {
            cpp_try!(self.compare(ComparePredicate::Ult, word, &left, &right))
        } else {
            cpp_try!(self.compare(ComparePredicate::Ult, word, &partial, &left))
        };
        let second = if subtract {
            cpp_try!(self.compare(ComparePredicate::Ult, word, &partial, &carry))
        } else {
            cpp_try!(self.compare(ComparePredicate::Ult, word, &result, &partial))
        };
        let out = cpp_try!(self.binary(BinaryOp::Or, first.r#type, &first, &second, 0));
        let storage = cpp_try!(
            self.lowering_
                .storage_type(expr.get().base_.facts.get().must().r#type.get().must())
        );
        self.convert_op(ConvertOp::Trunc, storage, &out)
    }

    pub fn wide_overflow(
        &self,
        kind: Intrinsic,
        (a, left_kind): (&RValue, &IntegralKind),
        (b, right_kind): (&RValue, &IntegralKind),
        target: Option<&Place>,
        (stored, result_kind): (Type, &IntegralKind),
    ) -> Result<RValue, EmissionFailure> {
        let i128 = Type::scalar(TypeKind::I128);
        let zero = crate::compat::cpp_try!(self.integer_bits(i128, &Literal { low: 0, high: 0 }));
        let one = crate::compat::cpp_try!(self.integer_bits(i128, &Literal { low: 1, high: 0 }));
        let truth = |this: &Self, value: &RValue| this.convert_op(ConvertOp::ZExt, i128, value);
        let select =
            |this: &Self, c: &RValue, x: &RValue, y: &RValue| -> Result<RValue, EmissionFailure> {
                let mask = crate::compat::cpp_try!(this.binary(BinaryOp::Sub, i128, &zero, c, 0));
                let changed = crate::compat::cpp_try!(this.binary(BinaryOp::Xor, i128, x, y, 0));
                let selected =
                    crate::compat::cpp_try!(this.binary(BinaryOp::And, i128, &changed, &mask, 0,));
                this.binary(BinaryOp::Xor, i128, y, &selected, 0)
            };

        let mut negative_a = zero;
        let mut negative_b = zero;
        let magnitude_a = crate::compat::cpp_try!(self.overflow_operand_magnitude(
            a,
            left_kind,
            &mut negative_a,
            i128,
            zero
        ));
        let magnitude_b = crate::compat::cpp_try!(self.overflow_operand_magnitude(
            b,
            right_kind,
            &mut negative_b,
            i128,
            zero
        ));
        let negative;
        let result;

        let carry = if kind == Intrinsic::MulOverflow {
            negative = crate::compat::cpp_try!(self.binary(
                BinaryOp::Xor,
                i128,
                &negative_a,
                &negative_b,
                0,
            ));
            let shift =
                crate::compat::cpp_try!(self.integer_bits(i128, &Literal { low: 64, high: 0 }));
            let low_mask = crate::compat::cpp_try!(self.integer_bits(
                i128,
                &Literal {
                    low: u64::MAX,
                    high: 0,
                },
            ));
            let a1 =
                crate::compat::cpp_try!(
                    self.binary(BinaryOp::UShr, i128, &magnitude_a, &shift, 0,)
                );
            let a0 = crate::compat::cpp_try!(self.binary(
                BinaryOp::And,
                i128,
                &magnitude_a,
                &low_mask,
                0,
            ));
            let b1 =
                crate::compat::cpp_try!(
                    self.binary(BinaryOp::UShr, i128, &magnitude_b, &shift, 0,)
                );
            let b0 = crate::compat::cpp_try!(self.binary(
                BinaryOp::And,
                i128,
                &magnitude_b,
                &low_mask,
                0,
            ));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i128, &b1, &zero,));
            let b_high = crate::compat::cpp_try!(truth(self, &test));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i128, &a1, &zero,));
            let a_high = crate::compat::cpp_try!(truth(self, &test));
            let both_high =
                crate::compat::cpp_try!(self.binary(BinaryOp::And, i128, &a_high, &b_high, 0,));
            let a0_b1 = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i128, &a0, &b1, 0));
            let a1_b0 = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i128, &a1, &b0, 0));
            let cross =
                crate::compat::cpp_try!(self.binary(BinaryOp::Add, i128, &a1_b0, &a0_b1, 0,));
            let shifted =
                crate::compat::cpp_try!(self.binary(BinaryOp::UShr, i128, &cross, &shift, 0,));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i128, &shifted, &zero,));
            let cross_high = crate::compat::cpp_try!(truth(self, &test));
            let low = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i128, &a0, &b0, 0));
            let shifted =
                crate::compat::cpp_try!(self.binary(BinaryOp::Shl, i128, &cross, &shift, 0,));
            result = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i128, &low, &shifted, 0,));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ult, i128, &result, &low,));
            let low_carry = crate::compat::cpp_try!(truth(self, &test));
            let overflow = crate::compat::cpp_try!(self.binary(
                BinaryOp::Or,
                i128,
                &both_high,
                &cross_high,
                0,
            ));
            crate::compat::cpp_try!(self.binary(BinaryOp::Or, i128, &overflow, &low_carry, 0,))
        } else {
            let sign_b = if kind == Intrinsic::SubOverflow {
                crate::compat::cpp_try!(self.binary(BinaryOp::Xor, i128, &negative_b, &one, 0,))
            } else {
                negative_b
            };
            let test = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Eq,
                i128,
                &negative_a,
                &sign_b,
            ));
            let alike = crate::compat::cpp_try!(truth(self, &test));
            let sum = crate::compat::cpp_try!(self.binary(
                BinaryOp::Add,
                i128,
                &magnitude_a,
                &magnitude_b,
                0,
            ));
            let test = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Uge,
                i128,
                &magnitude_a,
                &magnitude_b,
            ));
            let a_larger = crate::compat::cpp_try!(truth(self, &test));
            let b_minus_a = crate::compat::cpp_try!(self.binary(
                BinaryOp::Sub,
                i128,
                &magnitude_b,
                &magnitude_a,
                0,
            ));
            let a_minus_b = crate::compat::cpp_try!(self.binary(
                BinaryOp::Sub,
                i128,
                &magnitude_a,
                &magnitude_b,
                0,
            ));
            let difference =
                crate::compat::cpp_try!(select(self, &a_larger, &a_minus_b, &b_minus_a));
            result = crate::compat::cpp_try!(select(self, &alike, &sum, &difference));
            let sign = crate::compat::cpp_try!(select(self, &a_larger, &negative_a, &sign_b));
            negative = crate::compat::cpp_try!(select(self, &alike, &negative_a, &sign));
            let test = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Ult,
                i128,
                &sum,
                &magnitude_a,
            ));
            let overflow = crate::compat::cpp_try!(truth(self, &test));
            crate::compat::cpp_try!(self.binary(BinaryOp::And, i128, &alike, &overflow, 0,))
        };
        if let Some(target) = target {
            let mask =
                crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i128, &zero, &negative, 0));
            let changed =
                crate::compat::cpp_try!(self.binary(BinaryOp::Xor, i128, &result, &mask, 0));
            let value =
                crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i128, &changed, &mask, 0));
            let to_store = if result_kind.bits == 128 {
                value
            } else {
                crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, stored, &value))
            };
            crate::compat::cpp_try!(self.store(stored, &to_store, target));
        }
        let bits = result_kind.bits - u32::from(result_kind.is_signed);
        let limit_bits = if bits >= 128 {
            Literal {
                low: u64::MAX,
                high: u64::MAX,
            }
        } else if bits >= 64 {
            Literal {
                low: u64::MAX,
                high: (1u64 << (bits - 64)) - 1,
            }
        } else {
            Literal {
                low: (1u64 << bits) - 1,
                high: 0,
            }
        };
        let limit = crate::compat::cpp_try!(self.integer_bits(i128, &limit_bits));
        let test =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ule, i128, &result, &limit,));
        let mut fits = crate::compat::cpp_try!(truth(self, &test));
        if result_kind.is_signed {
            let edge = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i128, &limit, &one, 0));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, i128, &result, &edge,));
            let exact = crate::compat::cpp_try!(truth(self, &test));
            let signed_edge =
                crate::compat::cpp_try!(self.binary(BinaryOp::And, i128, &negative, &exact, 0,));
            fits =
                crate::compat::cpp_try!(self.binary(BinaryOp::Or, i128, &fits, &signed_edge, 0,));
        } else {
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, i128, &result, &zero,));
            let is_zero = crate::compat::cpp_try!(truth(self, &test));
            let not_negative =
                crate::compat::cpp_try!(self.binary(BinaryOp::Xor, i128, &negative, &one, 0,));
            let nonnegative = crate::compat::cpp_try!(self.binary(
                BinaryOp::Or,
                i128,
                &not_negative,
                &is_zero,
                0,
            ));
            fits =
                crate::compat::cpp_try!(self.binary(BinaryOp::And, i128, &fits, &nonnegative, 0,));
        }
        let no_carry = crate::compat::cpp_try!(self.binary(BinaryOp::Xor, i128, &carry, &one, 0));
        fits = crate::compat::cpp_try!(self.binary(BinaryOp::And, i128, &fits, &no_carry, 0));
        self.compare(ComparePredicate::Eq, i128, &fits, &zero)
    }

    fn overflow_operand_magnitude(
        &self,
        value: &RValue,
        operand: &IntegralKind,
        negative: &mut RValue,
        i128: Type,
        zero: RValue,
    ) -> Result<RValue, EmissionFailure> {
        let wide = if operand.bits == 128 {
            *value
        } else {
            crate::compat::cpp_try!(self.convert_op(
                if operand.is_signed {
                    ConvertOp::SExt
                } else {
                    ConvertOp::ZExt
                },
                i128,
                value,
            ))
        };
        if !operand.is_signed {
            *negative = zero;
            return Ok(wide);
        }
        let test = crate::compat::cpp_try!(self.compare(ComparePredicate::Lt, i128, &wide, &zero,));
        *negative = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, i128, &test));
        let mask = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i128, &zero, negative, 0,));
        let changed = crate::compat::cpp_try!(self.binary(BinaryOp::Xor, i128, &wide, &mask, 0));
        self.binary(BinaryOp::Sub, i128, &changed, &mask, 0)
    }
}

use crate::compat::byte_string::ByteString;
