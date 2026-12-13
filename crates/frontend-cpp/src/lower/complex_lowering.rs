#![forbid(unsafe_code)]
//! Source-order translation of dev/src/lower/complex_lowering.cpp.
use super::fundamental_type_h::FundamentalType;
use super::ir_symbol_model_h::*;
use super::program_lowering_h::{ComplexHelper, UnitLowering};
use super::semantic_types_h::{Type, TypeKind};
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::node::{Must as _, Node};

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn complex_classes(&self, r#type: &'u Type) -> Result<u8, SymbolFailure> {
        if !self.object_mode_.get() {
            return Ok(0);
        }
        let part = r#type
            .unqualified_type()
            .element_type()
            .must()
            .unqualified_type();
        if part.kind == TypeKind::Fundamental
            && (part.fundamental == FundamentalType::LongDouble
                || part.fundamental == FundamentalType::Float64x)
        {
            return Ok(OC_STATED.0 | OC_COMPLEX_X87.0);
        }
        let bytes = crate::compat::cpp_try!(self.size_of(part, 0));
        if 2u64.wrapping_mul(bytes) > 16 {
            return Ok(OC_STATED.0 | OC_MEMORY.0);
        }
        let mut classes = [EB_NONE.0; 2];
        crate::compat::cpp_try!(self.classify_eightbytes(part, 0, &mut classes));
        crate::compat::cpp_try!(self.classify_eightbytes(part, bytes, &mut classes));
        Ok(OC_STATED.0 | classes[0] | (classes[1] << 2))
    }
}

use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, FunctionLowering, Place, RValue};
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{SignatureId, SymbolId, Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::{Parameter, Signature, SymbolKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, Opcode, Type as IrType, TypeKind as IrKind, UnaryOp, VectorOp,
};
use super::program_lowering_h::{LoweringError, SoftFloat, SoftFloatOf};
use super::target_model_h::needs_aggregate_shape;
use super::token_kind_h::TokenKind;
use crate::compat::byte_string::ByteString;

fn SignedPart(part: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    IntegralKindOf(part, &mut kind) && kind.is_signed
}

pub fn ObjectValueType(ty: &Type) -> bool {
    (ty.unqualified_type().kind == TypeKind::MemberPointer
        && ty.unqualified_type().element_type().must().kind == TypeKind::Function)
        || SoftFloatOf(ty) != SoftFloat::None
        || ty.unqualified_type().kind == TypeKind::Complex
        || ty.unqualified_type().kind == TypeKind::Vector
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn complex_helper(
        &self,
        divide: bool,
        part: &'u Type,
        fenv_signature: Option<&mut SignatureId>,
    ) -> Result<SymbolId, SymbolFailure> {
        let bare = part.unqualified_type();
        let soft = SoftFloatOf(bare);
        let storage = crate::compat::cpp_try!(self.storage_type(bare));
        let mode = if soft == SoftFloat::Half {
            b'h'
        } else if soft == SoftFloat::Quad {
            b't'
        } else if storage.kind() == IrKind::F32 {
            b's'
        } else if storage.kind() == IrKind::F64 {
            b'd'
        } else {
            b'x'
        };
        let index = b"sdxht".iter().position(|&x| x == mode).must() + if divide { 5 } else { 0 };
        if self.complex_helpers_.is_empty() {
            crate::compat::cpp_try!(self.complex_helpers_.resize(10, ComplexHelper::default()));
        }
        if self.complex_helpers_.at(index).symbol == kNoId {
            let mut name = crate::compat::cpp_try!(ByteString::from_bytes(if divide {
                b"__div"
            } else {
                b"__mul"
            }));
            crate::compat::cpp_try!(name.push_back(mode));
            crate::compat::cpp_try!(name.append(b"c3"));
            let symbol = {
                let mut spelling =
                    crate::compat::cpp_try!(ByteString::from_bytes(&name.as_bytes()[2..]));
                crate::compat::cpp_try!(spelling.insert_prefix(b"__cppgm_libgcc_"));
                crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()))
            };
            let mut signature = Signature {
                first_parameter: self.program_.parameters_len() as u32,
                parameter_count: 0,
                result: IrType::scalar(IrKind::Void),
                boundary: Default::default(),
            };
            for i in 0..4 {
                let mut parameter = Parameter {
                    name: crate::compat::cpp_try!(self.argument_name(i)),
                    r#type: storage,
                    metadata: Default::default(),
                };
                parameter.metadata.classes = self.soft_float_classes(soft);
                if needs_aggregate_shape(self.program_.target()) && soft == SoftFloat::Quad {
                    parameter.metadata.shape =
                        crate::compat::cpp_try!(self.aggregate_shape(Some(bare)));
                }
                crate::compat::cpp_try!(self.program_.push_parameter(parameter));
            }
            signature.parameter_count = 4;
            let complex = crate::compat::cpp_try!(self.unit_graph().types.complex(bare));
            signature.result = crate::compat::cpp_try!(self.storage_type(complex));
            signature.boundary.result_classes =
                crate::compat::cpp_try!(self.complex_classes(complex));
            if needs_aggregate_shape(self.program_.target()) {
                signature.boundary.result_shape =
                    crate::compat::cpp_try!(self.aggregate_shape(Some(complex)));
            }
            signature.boundary.unwind = CUM_NO;
            if mode == b's' || mode == b'd' {
                signature.boundary.effects = CFXM_READNONE;
            }
            let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
            crate::compat::cpp_try!(self.program_.declare_function(
                symbol,
                SymbolKind::FunctionDeclaration,
                id,
            ));
            self.program_.set_symbol_linkage(symbol as usize, LLM_C);
            self.program_
                .set_symbol_binding(symbol as usize, SBM_STRONG);
            let object = crate::compat::cpp_try!(self.intern_bytes(name.as_bytes()));
            self.program_.set_symbol_object(symbol as usize, object);
            {
                let mut updated = self.complex_helpers_.at(index);
                updated.symbol = symbol;
                self.complex_helpers_.set_at(index, updated);
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .declarations
                    .set(self.counters_.declarations.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.declarations.get();
                    counter.pre_increment();
                    self.counters_.declarations.set(counter);
                }
            }
        }
        if let Some(fenv_signature) = fenv_signature
            && (mode == b's' || mode == b'd')
        {
            if self.complex_helpers_.at(index).fenv_signature == kNoId {
                let symbol = self.complex_helpers_.at(index).symbol;
                let detail = self.program_.symbol(symbol as usize).detail;
                let declared = self.program_.function_signature(detail as usize);
                let mut signature = self.program_.signature(declared as usize);
                signature.boundary.effects = CFXM_DEFAULT;
                let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
                {
                    let mut updated = self.complex_helpers_.at(index);
                    updated.fenv_signature = id;
                    self.complex_helpers_.set_at(index, updated);
                }
            }
            *fenv_signature = self.complex_helpers_.at(index).fenv_signature;
        }
        Ok(self.complex_helpers_.at(index).symbol)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn zero_object_value(&self, ty: IrType) -> Result<RValue, EmissionFailure> {
        if ty.is_vector() {
            let mut zero = make_instruction(Opcode::Vector, ty);
            zero.sub = VectorOp::Pzero.0;
            return Ok(RValue {
                r#type: ty,
                value: crate::compat::cpp_try!(self.emit_value(zero, ty)),
            });
        }
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Complex, ty)
        ));
        let mut zero = make_instruction(Opcode::ZeroInit, IrType::scalar(IrKind::Void));
        zero.ops[0] = storage.storage;
        zero.immediate = ty.bytes() as i64;
        zero.sub = ty.align_log2() as u8;
        crate::compat::cpp_try!(self.emit(&zero));
        self.load(ty, &storage)
    }

    #[inline(never)]
    pub fn complex_value(
        &self,
        ty: &'u Type,
        real: &RValue,
        imaginary: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let part = ty.unqualified_type().element_type().must();
        let part_type = crate::compat::cpp_try!(self.lowering_.storage_type(part));
        let whole = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Complex, whole)
        ));
        let address = crate::compat::cpp_try!(self.address_of(&storage));
        let mut half: Place = crate::compat::zeroed::zeroed();
        half.storage = address;
        crate::compat::cpp_try!(self.store(part_type, real, &half));
        let i64 = IrType::scalar(IrKind::I64);
        let size = crate::compat::cpp_try!(self.lowering_.size_of(part, 0));
        let offset = crate::compat::cpp_try!(self.integer(i64, size));
        half.storage = crate::compat::cpp_try!(self.index(
            IrType::scalar(IrKind::I8),
            IPK_FIELD.0,
            address,
            &offset,
        ))
        .value;
        crate::compat::cpp_try!(self.store(part_type, imaginary, &half));
        self.load(whole, &storage)
    }

    fn complex_storage(&self, value: &RValue) -> Result<Place, EmissionFailure> {
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Complex, value.r#type)
        ));
        crate::compat::cpp_try!(self.store(value.r#type, value, &storage));
        let mut parts: Place = crate::compat::zeroed::zeroed();
        parts.storage = crate::compat::cpp_try!(self.address_of(&storage));
        Ok(parts)
    }

    #[inline(never)]
    pub fn complex_parts(
        &self,
        value: &RValue,
        ty: &'u Type,
        real: &mut RValue,
        imaginary: &mut RValue,
    ) -> Result<(), EmissionFailure> {
        let part = ty.unqualified_type().element_type().must();
        let part_type = crate::compat::cpp_try!(self.lowering_.storage_type(part));
        let mut half = crate::compat::cpp_try!(self.complex_storage(value));
        *real = crate::compat::cpp_try!(self.load(part_type, &half));
        let i64 = IrType::scalar(IrKind::I64);
        let size = crate::compat::cpp_try!(self.lowering_.size_of(part, 0));
        let offset = crate::compat::cpp_try!(self.integer(i64, size));
        half.storage = crate::compat::cpp_try!(self.index(
            IrType::scalar(IrKind::I8),
            IPK_FIELD.0,
            half.storage,
            &offset,
        ))
        .value;
        *imaginary = crate::compat::cpp_try!(self.load(part_type, &half));
        Ok(())
    }

    #[inline(never)]
    pub fn complex_convert(
        &self,
        value: &RValue,
        from: &'u Type,
        to: &'u Type,
        context: ConversionContext,
    ) -> Result<RValue, EmissionFailure> {
        if to.unqualified_type().kind != TypeKind::Complex {
            let source = from.unqualified_type().element_type().must();
            let storage = crate::compat::cpp_try!(self.complex_storage(value));
            let source_type = crate::compat::cpp_try!(self.lowering_.storage_type(source));
            let real = crate::compat::cpp_try!(self.load(source_type, &storage));
            return self.convert(&real, source, to, context, false);
        }
        let part = to.unqualified_type().element_type().must();
        if from.unqualified_type().kind != TypeKind::Complex {
            let zero = crate::compat::cpp_try!(self.zero_value(part));
            let converted =
                crate::compat::cpp_try!(self.convert(value, from, part, context, false));
            let converted = crate::compat::cpp_try!(self.fit(&converted, part));
            return self.complex_value(to, &converted, &zero);
        }
        let source = from.unqualified_type().element_type().must();
        let mut real: RValue = crate::compat::zeroed::zeroed();
        let mut imaginary: RValue = crate::compat::zeroed::zeroed();
        crate::compat::cpp_try!(self.complex_parts(value, from, &mut real, &mut imaginary));
        let imaginary_part =
            crate::compat::cpp_try!(self.convert(&imaginary, source, part, context, false));
        let imaginary_part = crate::compat::cpp_try!(self.fit(&imaginary_part, part));
        let real = crate::compat::cpp_try!(self.convert(&real, source, part, context, false));
        let real = crate::compat::cpp_try!(self.fit(&real, part));
        self.complex_value(to, &real, &imaginary_part)
    }

    pub fn complex_truth(&self, value: &RValue, from: &'u Type) -> Result<RValue, EmissionFailure> {
        let part = from.unqualified_type().element_type().must();
        let mut real: RValue = crate::compat::zeroed::zeroed();
        let mut imaginary: RValue = crate::compat::zeroed::zeroed();
        crate::compat::cpp_try!(self.complex_parts(value, from, &mut real, &mut imaginary));
        let a = crate::compat::cpp_try!(self.to_bool_truth(&real, part));
        let b = crate::compat::cpp_try!(self.to_bool_truth(&imaginary, part));
        self.binary(BinaryOp::Or, a.r#type, &a, &b, 0)
    }

    #[inline(never)]
    pub fn complex_equal(
        &self,
        equal: bool,
        ty: &'u Type,
        left: &RValue,
        right: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let part = ty.unqualified_type().element_type().must();
        let part_type = crate::compat::cpp_try!(self.lowering_.storage_type(part));
        let predicate = if equal {
            ComparePredicate::Eq
        } else {
            ComparePredicate::Ne
        };
        let mut a: RValue = crate::compat::zeroed::zeroed();
        let mut b: RValue = crate::compat::zeroed::zeroed();
        let mut c: RValue = crate::compat::zeroed::zeroed();
        let mut d: RValue = crate::compat::zeroed::zeroed();
        crate::compat::cpp_try!(self.complex_parts(left, ty, &mut a, &mut b));
        crate::compat::cpp_try!(self.complex_parts(right, ty, &mut c, &mut d));
        let soft = if part_type.is_object() {
            SoftFloatOf(part)
        } else {
            SoftFloat::None
        };
        let reals = if soft != SoftFloat::None {
            crate::compat::cpp_try!(self.soft_compare(predicate, soft, &a, &c))
        } else {
            crate::compat::cpp_try!(self.compare(predicate, part_type, &a, &c))
        };
        let imaginaries = if soft != SoftFloat::None {
            crate::compat::cpp_try!(self.soft_compare(predicate, soft, &b, &d))
        } else {
            crate::compat::cpp_try!(self.compare(predicate, part_type, &b, &d))
        };
        if reals.r#type != imaginaries.r#type {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"complex part comparisons of different truth types",
            ))
            .into());
        }
        self.binary(
            if equal { BinaryOp::And } else { BinaryOp::Or },
            reals.r#type,
            &reals,
            &imaginaries,
            0,
        )
    }

    pub fn part_negate(&self, part: &'u Type, value: &RValue) -> Result<RValue, EmissionFailure> {
        if value.r#type.is_object() && SoftFloatOf(part) != SoftFloat::None {
            return self.soft_negate(SoftFloatOf(part), value);
        }

        self.unary(UnaryOp::Neg, value)
    }

    #[inline(never)]
    pub fn complex_unary(
        &self,
        op: TokenKind,
        ty: &'u Type,
        value: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let part = ty.unqualified_type().element_type().must();
        let mut real: RValue = crate::compat::zeroed::zeroed();
        let mut imaginary: RValue = crate::compat::zeroed::zeroed();
        crate::compat::cpp_try!(self.complex_parts(value, ty, &mut real, &mut imaginary));
        if op == TokenKind::OP_MINUS {
            real = crate::compat::cpp_try!(self.part_negate(part, &real));
        }
        let imaginary = crate::compat::cpp_try!(self.part_negate(part, &imaginary));
        self.complex_value(ty, &real, &imaginary)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn complex_arithmetic(
        &self,
        op: TokenKind,
        ty: &'u Type,
        left: &RValue,
        left_complex: bool,
        right: &RValue,
        right_complex: bool,
    ) -> Result<RValue, EmissionFailure> {
        let part = ty.unqualified_type().element_type().must();
        let token = op.0 as u32;
        let mut a = *left;
        let mut b: RValue = crate::compat::zeroed::zeroed();
        let mut c = *right;
        let mut d: RValue = crate::compat::zeroed::zeroed();
        if left_complex {
            crate::compat::cpp_try!(self.complex_parts(left, ty, &mut a, &mut b));
        }
        if right_complex {
            crate::compat::cpp_try!(self.complex_parts(right, ty, &mut c, &mut d));
        }
        let (real, imaginary);
        match op {
            TokenKind::OP_PLUS | TokenKind::OP_MINUS => {
                real = crate::compat::cpp_try!(self.arithmetic_op(token, part, &a, &c));
                imaginary = if !right_complex {
                    b
                } else if !left_complex {
                    if op == TokenKind::OP_MINUS {
                        crate::compat::cpp_try!(self.part_negate(part, &d))
                    } else {
                        d
                    }
                } else {
                    crate::compat::cpp_try!(self.arithmetic_op(token, part, &b, &d))
                };
            }
            TokenKind::OP_STAR => {
                if left_complex && right_complex {
                    return self.complex_product(ty, &a, &b, &c, &d);
                }
                real = crate::compat::cpp_try!(self.arithmetic_op(token, part, &a, &c));
                imaginary = if left_complex {
                    crate::compat::cpp_try!(self.arithmetic_op(token, part, &b, &c))
                } else {
                    crate::compat::cpp_try!(self.arithmetic_op(token, part, &a, &d))
                };
            }
            _ => {
                if !right_complex {
                    real = crate::compat::cpp_try!(self.arithmetic_op(token, part, &a, &c));
                    imaginary = crate::compat::cpp_try!(self.arithmetic_op(token, part, &b, &c));
                } else {
                    let imaginary = if left_complex {
                        b
                    } else {
                        crate::compat::cpp_try!(self.zero_value(part))
                    };
                    return self.complex_quotient(ty, &a, &imaginary, &c, &d);
                }
            }
        }
        self.complex_value(ty, &real, &imaginary)
    }

    pub fn complex_helper_call(
        &self,
        divide: bool,
        ty: &'u Type,
        a: &RValue,
        b: &RValue,
        c: &RValue,
        d: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(a.value));
        crate::compat::cpp_try!(self.arguments_.push(b.value));
        crate::compat::cpp_try!(self.arguments_.push(c.value));
        crate::compat::cpp_try!(self.arguments_.push(d.value));
        let ty_ir = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        let mut signature = kNoId;
        let fenv_signature = if self.fenv_access() {
            Some(&mut signature)
        } else {
            None
        };
        let helper = crate::compat::cpp_try!(self.lowering_.complex_helper(
            divide,
            ty.unqualified_type().element_type().must(),
            fenv_signature,
        ));
        let value = crate::compat::cpp_try!(self.emit_call(
            ty_ir,
            Value::symbol(helper),
            base,
            signature,
            false,
            false,
        ));
        Ok(RValue {
            r#type: ty_ir,
            value,
        })
    }

    pub fn complex_product(
        &self,
        ty: &'u Type,
        a: &RValue,
        b: &RValue,
        c: &RValue,
        d: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let part = ty.unqualified_type().element_type().must();
        let part_type = crate::compat::cpp_try!(self.lowering_.storage_type(part));
        if part_type.is_object() {
            return self.complex_helper_call(false, ty, a, b, c, d);
        }
        let times = TokenKind::OP_STAR.0 as u32;
        let bd = crate::compat::cpp_try!(self.arithmetic_op(times, part, b, d));
        let ac = crate::compat::cpp_try!(self.arithmetic_op(times, part, a, c));
        let real = crate::compat::cpp_try!(self.arithmetic_op(
            TokenKind::OP_MINUS.0 as u32,
            part,
            &ac,
            &bd,
        ));
        let bc = crate::compat::cpp_try!(self.arithmetic_op(times, part, b, c));
        let ad = crate::compat::cpp_try!(self.arithmetic_op(times, part, a, d));
        let imaginary = crate::compat::cpp_try!(self.arithmetic_op(
            TokenKind::OP_PLUS.0 as u32,
            part,
            &ad,
            &bc,
        ));
        let product = crate::compat::cpp_try!(self.complex_value(ty, &real, &imaginary));
        if !part_type.is_float()
            || self.c_float_settings_.get() & super::ast_statements_h::Stmt::ComplexLimitedRange
                != 0
        {
            return Ok(product);
        }
        let whole = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Complex, whole)
        ));
        crate::compat::cpp_try!(self.store(whole, &product, &result));
        let real_nan = crate::compat::cpp_try!(self.new_block(BlockKind::ComplexNan));
        let recompute = crate::compat::cpp_try!(self.new_block(BlockKind::ComplexRecompute));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::ComplexEnd));
        let nan =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, part_type, &real, &real,));
        crate::compat::cpp_try!(self.branch(&nan, real_nan, end));
        crate::compat::cpp_try!(self.place(real_nan));
        let nan = crate::compat::cpp_try!(self.compare(
            ComparePredicate::Ne,
            part_type,
            &imaginary,
            &imaginary,
        ));
        crate::compat::cpp_try!(self.branch(&nan, recompute, end));
        crate::compat::cpp_try!(self.place(recompute));
        let recovered = crate::compat::cpp_try!(self.complex_helper_call(false, ty, a, b, c, d));
        crate::compat::cpp_try!(self.store(whole, &recovered, &result));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(end));
        self.load(whole, &result)
    }

    pub fn complex_quotient(
        &self,
        ty: &'u Type,
        a: &RValue,
        b: &RValue,
        c: &RValue,
        d: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let part = ty.unqualified_type().element_type().must();
        let part_type = crate::compat::cpp_try!(self.lowering_.storage_type(part));
        if part_type.is_float()
            && self.c_float_settings_.get() & super::ast_statements_h::Stmt::ComplexLimitedRange
                != 0
        {
            let cc = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, part_type, c, c, 0));
            let dd = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, part_type, d, d, 0));
            let denominator =
                crate::compat::cpp_try!(self.binary(BinaryOp::Add, part_type, &cc, &dd, 0));
            let ac = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, part_type, a, c, 0));
            let bd = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, part_type, b, d, 0));
            let bc = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, part_type, b, c, 0));
            let ad = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, part_type, a, d, 0));
            let real = crate::compat::cpp_try!(self.binary(BinaryOp::Add, part_type, &ac, &bd, 0));
            let imaginary =
                crate::compat::cpp_try!(self.binary(BinaryOp::Sub, part_type, &bc, &ad, 0));
            let quotient_real = crate::compat::cpp_try!(self.binary(
                BinaryOp::Div,
                part_type,
                &real,
                &denominator,
                0
            ));
            let quotient_imaginary = crate::compat::cpp_try!(self.binary(
                BinaryOp::Div,
                part_type,
                &imaginary,
                &denominator,
                0
            ));
            return self.complex_value(ty, &quotient_real, &quotient_imaginary);
        }
        if super::conversions_h::IsFloating(part) {
            return self.complex_helper_call(true, ty, a, b, c, d);
        }
        let plus = TokenKind::OP_PLUS.0 as u32;
        let minus = TokenKind::OP_MINUS.0 as u32;
        let times = TokenKind::OP_STAR.0 as u32;
        let over = TokenKind::OP_DIV.0 as u32;
        let whole = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Complex, whole)
        ));
        let magnitude = |this: &Self, x: &RValue| -> Result<RValue, EmissionFailure> {
            if !SignedPart(part) {
                return Ok(*x);
            }
            let shift = crate::compat::cpp_try!(this.integer(
                part_type,
                super::lowir_types_h::integer_bits(part_type.kind()).wrapping_sub(1) as u64,
            ));
            let sign = crate::compat::cpp_try!(this.binary(BinaryOp::Shr, part_type, x, &shift, 0));
            let bits = crate::compat::cpp_try!(this.binary(BinaryOp::Xor, part_type, x, &sign, 0));
            this.binary(BinaryOp::Sub, part_type, &bits, &sign, 0)
        };
        let magnitude_c = crate::compat::cpp_try!(magnitude(self, c));
        let magnitude_d = crate::compat::cpp_try!(magnitude(self, d));
        let by_d = crate::compat::cpp_try!(self.new_block(BlockKind::ComplexByD));
        let by_c = crate::compat::cpp_try!(self.new_block(BlockKind::ComplexByC));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::ComplexEnd));
        let test = crate::compat::cpp_try!(self.compare(
            if SignedPart(part) {
                ComparePredicate::Lt
            } else {
                ComparePredicate::Ult
            },
            part_type,
            &magnitude_c,
            &magnitude_d,
        ));
        crate::compat::cpp_try!(self.branch(&test, by_d, by_c));
        crate::compat::cpp_try!(self.place(by_d));
        {
            let ratio = crate::compat::cpp_try!(self.arithmetic_op(over, part, c, d));
            let cr = crate::compat::cpp_try!(self.arithmetic_op(times, part, c, &ratio));
            let divisor = crate::compat::cpp_try!(self.arithmetic_op(plus, part, &cr, d));
            let ar = crate::compat::cpp_try!(self.arithmetic_op(times, part, a, &ratio));
            let real = crate::compat::cpp_try!(self.arithmetic_op(plus, part, &ar, b));
            let br = crate::compat::cpp_try!(self.arithmetic_op(times, part, b, &ratio));
            let imaginary = crate::compat::cpp_try!(self.arithmetic_op(minus, part, &br, a));
            let imaginary_quotient =
                crate::compat::cpp_try!(self.arithmetic_op(over, part, &imaginary, &divisor));
            let real_quotient =
                crate::compat::cpp_try!(self.arithmetic_op(over, part, &real, &divisor));
            let value = crate::compat::cpp_try!(self.complex_value(
                ty,
                &real_quotient,
                &imaginary_quotient,
            ));
            crate::compat::cpp_try!(self.store(whole, &value, &result));
            crate::compat::cpp_try!(self.jump(end));
        }
        crate::compat::cpp_try!(self.place(by_c));
        {
            let ratio = crate::compat::cpp_try!(self.arithmetic_op(over, part, d, c));
            let dr = crate::compat::cpp_try!(self.arithmetic_op(times, part, d, &ratio));
            let divisor = crate::compat::cpp_try!(self.arithmetic_op(plus, part, &dr, c));
            let br = crate::compat::cpp_try!(self.arithmetic_op(times, part, b, &ratio));
            let real = crate::compat::cpp_try!(self.arithmetic_op(plus, part, &br, a));
            let ar = crate::compat::cpp_try!(self.arithmetic_op(times, part, a, &ratio));
            let imaginary = crate::compat::cpp_try!(self.arithmetic_op(minus, part, b, &ar));
            let imaginary_quotient =
                crate::compat::cpp_try!(self.arithmetic_op(over, part, &imaginary, &divisor));
            let real_quotient =
                crate::compat::cpp_try!(self.arithmetic_op(over, part, &real, &divisor));
            let value = crate::compat::cpp_try!(self.complex_value(
                ty,
                &real_quotient,
                &imaginary_quotient,
            ));
            crate::compat::cpp_try!(self.store(whole, &value, &result));
            crate::compat::cpp_try!(self.jump(end));
        }
        crate::compat::cpp_try!(self.place(end));
        self.load(whole, &result)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn make_complex(
        &self,
        expr: Node<'u, super::ast_expressions_h::CallExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let real = crate::compat::cpp_try!(self.operand(
            expr.get().arguments.get(0).must().get().must(),
            ConversionContext::Argument
        ));
        let imaginary = crate::compat::cpp_try!(self.operand(
            expr.get().arguments.get(1).must().get().must(),
            ConversionContext::Argument
        ));
        self.complex_value(
            expr.get().base_.facts.get().must().r#type.get().must(),
            &real,
            &imaginary,
        )
    }

    #[inline(never)]
    pub fn complex_part_place(
        &self,
        operand: Node<'u, super::ast_expressions_h::Expr>,
        imaginary: bool,
    ) -> Result<Place, EmissionFailure> {
        let ty = operand.get().facts.get().must().r#type.get().must();
        let place = crate::compat::cpp_try!(self.glvalue(operand));
        let address = crate::compat::cpp_try!(self.address_of(&place));
        let mut part: Place = crate::compat::zeroed::zeroed();
        part.storage = address;
        if imaginary {
            let i64 = IrType::scalar(IrKind::I64);
            let bytes = crate::compat::cpp_try!(self.lowering_.size_of(
                ty.unqualified_type().element_type().must(),
                operand.location
            ));
            let offset = crate::compat::cpp_try!(self.integer(i64, bytes));
            part.storage = crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                IPK_FIELD.0,
                address,
                &offset,
            ))
            .value;
        }
        Self::qualify(&mut part, ty);
        Ok(part)
    }

    #[inline(never)]
    pub fn complex_part(
        &self,
        operand: Node<'u, super::ast_expressions_h::Expr>,
        imaginary: bool,
    ) -> Result<RValue, EmissionFailure> {
        let ty = operand.get().facts.get().must().r#type.get().must();
        let part_type = crate::compat::cpp_try!(
            self.lowering_
                .storage_type(ty.unqualified_type().element_type().must())
        );
        if operand.get().facts.get().must().category()
            != super::expression_facts_h::ValueCategory::PRValue
        {
            let place = crate::compat::cpp_try!(self.complex_part_place(operand, imaginary));
            return self.load(part_type, &place);
        }
        let value = crate::compat::cpp_try!(self.rvalue(operand));
        let mut part = crate::compat::cpp_try!(self.complex_storage(&value));
        if imaginary {
            let i64 = IrType::scalar(IrKind::I64);
            let bytes = crate::compat::cpp_try!(self.lowering_.size_of(
                ty.unqualified_type().element_type().must(),
                operand.location
            ));
            let offset = crate::compat::cpp_try!(self.integer(i64, bytes));
            part.storage = crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                IPK_FIELD.0,
                part.storage,
                &offset,
            ))
            .value;
        }
        self.load(part_type, &part)
    }
}
