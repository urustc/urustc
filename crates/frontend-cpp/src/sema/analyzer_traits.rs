use super::aggregates_h::IsAggregateClass;
use super::analysis_records_h::BodyContext;
use super::analyzer_h::{Analyzer, AnalyzerFailure, DeclaratorUse, Message};
use super::ast_expressions_h::{
    BinaryExpr, BuiltinTraitExpr, CallExpr, Expr, ExprKind, MemberExpr, ParenExpr, SubscriptExpr,
};
use super::ast_names_h::TemplateArgument;
use super::ast_types_h::InitializerKind;
use super::conversions_h::{ClassOfRef, IsArithmetic, IsFloating, IsScalar, IsVoid};
use super::declaration_records_h::RuntimeTypeEvaluation;
use super::entity_records_h::{
    AnonymousFieldOf, ClassEntity, DataMember, Entity, EntityKind, VariableEntity,
};
use super::expression_facts_h::{
    ConversionForm, ExprFacts, OffsetofPlan, OffsetofTerm, ValueCategory, kBitField, kFolded,
    kIntrinsic, kOperatorCall,
};
use super::function_records_h::{CopyKind, FunctionEntity, Intrinsic};
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::{GnuTrait, GnuTraitNeedsComplete, IsGnuTypeTransform, IsTypeofOperand};
use super::instantiation_context_h::SoftSubstitution;
use super::integral_arithmetic_h::{
    IntegralKind, IntegralKindOf, IsIntegralType, IsScopedEnumeration, IsSignedConstant,
};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Scope, VisitAnonymousFieldRef};
use super::semantic_types_h::{
    Constant, RefQualifier, Type, TypeKind, kAtomic, kConst, kRestrict, kVolatile,
};
use super::small_list_h::SmallList;
use super::template_records_h::TypeList;
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::cpp_try;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, OptChild};
use std::ptr;

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn integer_pack_argument(
        &self,
        argument: &'a TemplateArgument,
        scope: ArenaNode<'a, Scope>,
        out: &mut TypeList<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut pattern = argument.expression.get();
        while let Some(paren) = pattern.and_then(Node::downcast::<ParenExpr>) {
            pattern = Some(paren.get().inner.get());
        }
        let Some(pattern) = pattern.and_then(Node::downcast::<BuiltinTraitExpr>) else {
            return Ok(false);
        };
        if pattern.r#trait != GnuTrait::IntegerPack {
            return Ok(false);
        }
        let count = pattern.get().operand.get().must();
        let Some(value) = cpp_try!(self.template_value(count, scope, None, false)) else {
            return Ok(true);
        };
        if value.kind != TypeKind::Value {
            let expansion: Option<&'a Type> = Some(cpp_try!(self.types_.expansion(value)));
            cpp_try!(out.push(expansion));
            return Ok(true);
        }
        let r#type = value.element_type();
        let bound = value.bound;
        if IsSignedConstant(&Constant {
            bits: bound,
            r#type,
        }) && (bound as i64) < 0
        {
            cpp_try!(Self::substitution_error(
                self,
                count.location,
                Message::new(c"__integer_pack of a negative count"),
                false,
            ));
            return Ok(true);
        }
        for i in 0..bound {
            let element: Option<&'a Type> = Some(cpp_try!(self.types_.value(r#type.must(), i)));
            cpp_try!(out.push(element));
        }
        Ok(true)
    }
}

fn SignedCounterpart(ty: FundamentalType, size: u64, to_signed: bool) -> FundamentalType {
    const SIGNED: [FundamentalType; 6] = [
        FundamentalType::SignedChar,
        FundamentalType::ShortInt,
        FundamentalType::Int,
        FundamentalType::LongInt,
        FundamentalType::LongLongInt,
        FundamentalType::Int128,
    ];
    const UNSIGNED: [FundamentalType; 6] = [
        FundamentalType::UnsignedChar,
        FundamentalType::UnsignedShortInt,
        FundamentalType::UnsignedInt,
        FundamentalType::UnsignedLongInt,
        FundamentalType::UnsignedLongLongInt,
        FundamentalType::UnsignedInt128,
    ];
    for i in 0..6 {
        if ty == SIGNED[i] || ty == UNSIGNED[i] {
            return if to_signed { SIGNED[i] } else { UNSIGNED[i] };
        }
    }
    match size {
        1 => {
            if to_signed {
                FundamentalType::SignedChar
            } else {
                FundamentalType::UnsignedChar
            }
        }
        2 => {
            if to_signed {
                FundamentalType::ShortInt
            } else {
                FundamentalType::UnsignedShortInt
            }
        }
        4 => {
            if to_signed {
                FundamentalType::Int
            } else {
                FundamentalType::UnsignedInt
            }
        }
        8 => {
            if to_signed {
                FundamentalType::LongInt
            } else {
                FundamentalType::UnsignedLongInt
            }
        }
        _ => {
            if to_signed {
                FundamentalType::Int128
            } else {
                FundamentalType::UnsignedInt128
            }
        }
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn trait_type(
        &self,
        tr: GnuTrait,
        ty: &'a Type,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if tr != GnuTrait::UnderlyingType {
            return self.transformed_type(tr, ty, location);
        }
        if let Some(entity) = ty.unqualified_type().enum_entity()
            && let Some(underlying) = entity.underlying.get()
        {
            if entity.fixed.get() || entity.negative.get() {
                return Ok(Some(underlying));
            }
            return Ok(self.types_.fundamental_ref(SignedCounterpart(
                underlying.fundamental,
                0,
                false,
            )));
        }
        cpp_try!(Self::substitution_error(
            self,
            location,
            Message::new(c"__underlying_type of a type that is no complete enumeration"),
            false,
        ));
        Ok(None)
    }

    pub(super) fn transformed_type(
        &self,
        tr: GnuTrait,
        original: &'a Type,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let unqualified = original.unqualified_type();
        let abominable = unqualified.kind == TypeKind::Function
            && (unqualified.function_cv != 0 || unqualified.r#ref != RefQualifier::None);
        let void = self.types_.fundamental_ref(FundamentalType::Void).must();
        let referenceable = !abominable && !ptr::eq(unqualified, void);
        let referee = if original.is_reference() {
            original.element_type().must()
        } else {
            original
        };
        Ok(Some(match tr {
            GnuTrait::AddLvalueReference | GnuTrait::AddRvalueReference => {
                if referenceable {
                    cpp_try!(
                        self.types_
                            .reference(original, tr == GnuTrait::AddRvalueReference)
                    )
                } else {
                    original
                }
            }
            GnuTrait::AddPointer => {
                if referenceable || ptr::eq(unqualified, void) {
                    cpp_try!(self.types_.pointer(referee))
                } else {
                    original
                }
            }
            GnuTrait::Decay => {
                if let Some(element) = referee.array_element() {
                    cpp_try!(self.types_.pointer(element))
                } else if referee.unqualified_type().kind == TypeKind::Function {
                    if abominable {
                        original
                    } else {
                        cpp_try!(self.types_.pointer(referee.unqualified_type()))
                    }
                } else {
                    referee.unqualified_type()
                }
            }
            GnuTrait::RemoveAllExtents => WithoutArrays(original),
            GnuTrait::RemoveExtent => {
                if original.kind == TypeKind::Array {
                    original.element_type().must()
                } else {
                    original
                }
            }
            GnuTrait::RemoveConst => cpp_try!(self.without_cv(original, kConst)),
            GnuTrait::RemoveVolatile => cpp_try!(self.without_cv(original, kVolatile)),
            GnuTrait::RemoveCv => cpp_try!(self.without_cv(original, kConst | kVolatile)),
            GnuTrait::RemoveCvref => cpp_try!(self.without_cv(referee, kConst | kVolatile)),
            GnuTrait::RemovePointer => {
                if unqualified.kind == TypeKind::Pointer {
                    unqualified.element_type().must()
                } else {
                    original
                }
            }
            GnuTrait::RemoveReference | GnuTrait::RemoveReferenceGnu => referee,
            GnuTrait::RemoveRestrict => {
                if original.cv & kRestrict != 0 {
                    cpp_try!(self.without_cv(original, kRestrict))
                } else {
                    original
                }
            }
            GnuTrait::AddAtomic => {
                if original.kind == TypeKind::Array
                    || original.kind == TypeKind::Function
                    || original.is_reference()
                    || original.cv != 0
                    || IsVoid(original)
                {
                    cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(
                            c"_Atomic of an array, function, reference, void or qualified type",
                        ),
                        false,
                    ));
                    return Ok(None);
                }
                cpp_try!(self.types_.qualified(original, kAtomic))
            }
            GnuTrait::MakeSigned | GnuTrait::MakeUnsigned => {
                let mut integral: Option<&'a Type> = Some(unqualified);
                if let Some(entity) = unqualified.enum_entity() {
                    integral = entity.underlying.get();
                }
                let mut size = 0;
                let mut alignment = 0;
                let Some(integral) = integral else {
                    cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(
                            c"make_signed or make_unsigned of a type that is no integral or enumeration type",
                        ),
                        false,
                    ));
                    return Ok(None);
                };
                if !IsIntegralType(integral)
                    || integral.fundamental == FundamentalType::Bool
                    || !cpp_try!(self.type_size(integral, &mut size, &mut alignment, location))
                {
                    cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(
                            c"make_signed or make_unsigned of a type that is no integral or enumeration type",
                        ),
                        false,
                    ));
                    return Ok(None);
                }
                let from = if unqualified.kind == TypeKind::Enum {
                    FundamentalType::Bool
                } else {
                    integral.fundamental
                };
                let result = self
                    .types_
                    .fundamental_ref(SignedCounterpart(from, size, tr == GnuTrait::MakeSigned))
                    .must();
                cpp_try!(self.types_.qualified(result, original.cv))
            }
            _ => original,
        }))
    }
}

fn ScalarLike(mut ty: &Type) -> bool {
    ty = ty.unqualified_type();
    IsScalar(ty) || ty.kind == TypeKind::Vector || ty.kind == TypeKind::Complex
}

fn WithoutArrays(mut ty: &Type) -> &Type {
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    ty
}

fn ClassType(ty: &Type) -> Option<&ClassEntity> {
    ty.unqualified_type().class_entity()
}

fn IsNullptrType(mut ty: &Type) -> bool {
    ty = ty.unqualified_type();
    ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT
}

fn IsUnion(entity: &ClassEntity) -> bool {
    entity.key.get() == TokenKind::KW_UNION
}

fn TypeClass(ty: &Type) -> i32 {
    let ty = ty.unqualified_type();
    match ty.kind {
        TypeKind::Fundamental => {
            if IsVoid(ty) {
                return 0;
            }
            if ty.fundamental == FundamentalType::Bool {
                return 4;
            }
            if IsIntegralType(ty) {
                return 1;
            }
            if IsFloating(ty) { 8 } else { -1 }
        }
        TypeKind::BitInt => 1,
        TypeKind::Enum => 3,
        TypeKind::Pointer | TypeKind::BlockPointer => 5,
        TypeKind::LValueReference | TypeKind::RValueReference => 6,
        TypeKind::MemberPointer => {
            if ty.element_type().must().kind == TypeKind::Function {
                12
            } else {
                7
            }
        }
        TypeKind::Complex => 9,
        TypeKind::Function => 10,
        TypeKind::Class => {
            if IsUnion(ty.unqualified_type().class_entity().must()) {
                13
            } else {
                12
            }
        }
        TypeKind::Array => 14,
        TypeKind::Vector => 19,
        _ => -1,
    }
}

fn UserProvidedConstructor(constructor: &FunctionEntity) -> bool {
    !constructor.implicit.get() && !constructor.defaulted.get() && !constructor.deleted.get()
}

impl<'a> Analyzer<'a> {
    fn type_classification(
        &self,
        expr: Node<'a, BuiltinTraitExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<Constant<'a>>, AnalyzerFailure> {
        let operand = expr.get().types.get_node(0).must().get();
        let ty = if self.c_source_.get() {
            cpp_try!(self.c_type_query(operand, scope))
        } else {
            cpp_try!(self.type_id(operand, scope))
        };
        let Some(ty) = ty else {
            return Ok(None);
        };
        if self.dependent_type(ty) {
            return Ok(None);
        }
        Ok(Some(Constant {
            bits: TypeClass(ty) as u64,
            r#type: self.types_.fundamental_ref(FundamentalType::Int),
        }))
    }

    #[inline(never)]
    pub(super) fn classify_type_call(
        &self,
        call: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let arguments = call.get().arguments.as_slice();
        let query = arguments.len() <= 1;
        let mut first: Option<&'a Type> = None;
        for argument in arguments {
            let argument = argument.get();
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(u32::from(query)));
            let facts = cpp_try!(self.typed_value(argument, scope));
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(u32::from(query)));
            let Some(facts) = facts else {
                return Ok(None);
            };
            let ty = cpp_try!(self.decayed(facts));
            if IsVoid(ty) {
                return Err(Self::error(
                    self,
                    argument.must().location,
                    Message::new(c"a void expression in __builtin_classify_type"),
                ));
            }
            let entity = ClassType(ty);
            if entity.is_some()
                && !self.dependent_type(ty)
                && !cpp_try!(self.require_complete(entity))
            {
                return Err(Self::error(
                    self,
                    argument.must().location,
                    Message::new(c"__builtin_classify_type of an expression with incomplete type"),
                ));
            }
            if first.is_none() {
                first = Some(ty);
            }
        }
        let mut classification = match first {
            None => -1,
            Some(first) => TypeClass(first),
        };
        if self.c_source_.get() && (classification == 3 || classification == 4) {
            classification = 1;
        }
        let int = self.types_.fundamental_ref(FundamentalType::Int).must();
        let facts =
            cpp_try!(self.new_facts_node(call.upcast(), Some(int), ValueCategory::PRValue,));
        if query && (self.c_source_.get() || first.is_none()) {
            facts.or_flags(kFolded);
            facts.set_value(classification as u64);
        } else if !first.is_some_and(|ty| self.dependent_type(ty)) {
            facts.or_flags(kIntrinsic);
            facts.set_value(
                u64::from(Intrinsic::ClassifyType.0) | (u64::from(classification as u32) << 8),
            );
        }
        Ok(Some(facts.as_ref()))
    }

    #[inline(never)]
    pub(super) fn builtin_trait(
        &self,
        expr: Option<Node<'a, BuiltinTraitExpr>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let Some(expr) = expr else {
            return Ok(None);
        };
        let tr = expr.r#trait;
        if tr == GnuTrait::ClassifyType {
            let folded = cpp_try!(self.type_classification(expr, scope));
            if self.failed() {
                return Ok(None);
            }
            let int = self.types_.fundamental_ref(FundamentalType::Int).must();
            let facts =
                cpp_try!(self.new_facts_node(expr.upcast(), Some(int), ValueCategory::PRValue,));
            if let Some(value) = folded {
                facts.or_flags(kFolded);
                facts.set_value(value.bits);
            }
            return Ok(Some(facts.as_ref()));
        }
        if tr == GnuTrait::DeclvalPrvalue {
            let facts = cpp_try!(self.new_facts_node(
                expr.upcast(),
                expr.get().r#type.get(),
                ValueCategory::PRValue,
            ));
            return Ok(Some(facts.as_ref()));
        }
        if tr == GnuTrait::OffsetofBase {
            let ty = cpp_try!(self.type_id(expr.get().types.get_node(0).must().get(), scope,));
            return match ty {
                None => Ok(None),
                Some(ty) => {
                    let facts = cpp_try!(self.new_facts_node(
                        expr.upcast(),
                        Some(ty),
                        ValueCategory::LValue,
                    ));
                    Ok(Some(facts.as_ref()))
                }
            };
        }
        if tr == GnuTrait::Offsetof {
            let mut offset = 0;
            let mut terms: Option<&'a OffsetofTerm> = None;
            let terms_out = if self.c_source_.get() {
                Some(&mut terms)
            } else {
                None
            };
            if !cpp_try!(self.offsetof_value(expr, scope, &mut offset, terms_out)) {
                return Ok(None);
            }
            let ty = self
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt)
                .must();
            let facts =
                cpp_try!(self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue,));
            if terms.is_some() {
                let plan = cpp_try!(OffsetofPlan::alloc_in(self.arena_, offset, terms));
                facts.set_tagged_p6(|f| &f.data, Some(plan.as_ref()));
            } else {
                facts.set_value(offset);
                facts.or_flags(kFolded);
            }
            return Ok(Some(facts.as_ref()));
        }
        if tr == GnuTrait::Declval {
            let mut ty = expr.get().r#type.get().must();
            let mut category = ValueCategory::XValue;
            if ty.kind == TypeKind::LValueReference
                || ty.kind == TypeKind::Function
                || (ty.kind == TypeKind::RValueReference
                    && ty.element_type().must().kind == TypeKind::Function)
            {
                category = ValueCategory::LValue;
            }
            if let Some(referee) = ty.referee() {
                ty = referee;
            }
            let facts = cpp_try!(self.new_facts_node(expr.upcast(), Some(ty), category));
            return Ok(Some(facts.as_ref()));
        }
        let c_atomic = self.c_source_.get() && tr == GnuTrait::AddAtomic;
        let typeof_unqual = tr == GnuTrait::TypeofUnqualOperand;
        if (IsTypeofOperand(tr) && expr.operand.is_null()) || c_atomic {
            let mut bounds: Option<ArenaNode<'a, RuntimeTypeEvaluation>> = None;
            let mut ty = self.type_id_for_use(
                expr.get().types.get_node(0).must().get(),
                scope,
                false,
                self.c_source_.get().then_some(&mut bounds),
                DeclaratorUse::TypeId,
            )?;
            if c_atomic && let Some(current) = ty {
                ty = self.trait_type(tr, current, expr.base_.location)?;
            }
            let Some(mut ty) = ty else {
                return Ok(None);
            };
            if typeof_unqual {
                ty = cpp_try!(self.types_.c_typeof_unqualified(ty));
            }
            if let Some(bounds) = bounds {
                self.graph_
                    .set_runtime_bounds(expr.as_ptr().cast_const().cast(), bounds.as_ref())?;
            }
            let mut category = ValueCategory::PRValue;
            if ty.kind == TypeKind::LValueReference {
                category = ValueCategory::LValue;
            } else if ty.kind == TypeKind::RValueReference {
                category = ValueCategory::XValue;
            }
            let result_ty = if ty.is_reference() {
                ty.element_type()
            } else {
                Some(ty)
            };
            let facts = cpp_try!(self.new_facts_node(expr.upcast(), result_ty, category));
            return Ok(Some(facts.as_ref()));
        }
        if IsTypeofOperand(tr) {
            let operand = if self.c_source_.get() {
                self.runtime_type_operand(expr.get().operand.get(), scope, true)?
            } else {
                self.typed_value(expr.get().operand.get(), scope)?
            };
            let Some(facts) = operand else {
                return Ok(None);
            };
            if self.c_source_.get() && facts.flags() & kBitField != 0 {
                cpp_try!(Self::substitution_error(
                    self,
                    expr.base_.location,
                    Message::new(c"typeof cannot be applied to a bit-field"),
                    false,
                ));
                return Ok(None);
            }
            if self.c_source_.get() && facts.r#type.get().must().layout_flags.c_variably_modified()
            {
                let step = RuntimeTypeEvaluation::alloc_operand(
                    self.arena_,
                    expr.get().operand.get().must(),
                    None,
                )?;
                self.graph_
                    .set_runtime_bounds(expr.as_ptr().cast_const().cast(), step.as_ref())?;
            }
            cpp_try!(self.check_temporary_destruction(Some(facts), expr.base_.location));
            let ty = if typeof_unqual {
                Some(cpp_try!(
                    self.types_.c_typeof_unqualified(facts.r#type.get().must())
                ))
            } else {
                facts.r#type.get()
            };
            let published =
                cpp_try!(self.new_facts_node(expr.upcast(), ty, ValueCategory::PRValue,));
            return Ok(Some(published.as_ref()));
        }
        self.evaluate_builtin_trait(expr, tr, scope)
    }

    fn evaluate_builtin_trait(
        &self,
        expr: Node<'a, BuiltinTraitExpr>,
        tr: GnuTrait,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if tr == GnuTrait::ConvertVector {
            let vector = cpp_try!(self.typed_value(expr.get().operand.get(), scope));
            let ty = cpp_try!(self.type_id(expr.get().types.get_node(0).must().get(), scope,));
            let (Some(vector), Some(ty)) = (vector, ty) else {
                return Ok(None);
            };
            let from = vector.r#type.get().must().unqualified_type();
            let to = ty.unqualified_type();
            if self.dependent_type(from) || self.dependent_type(to) {
                let facts =
                    cpp_try!(self.new_facts_node(expr.upcast(), Some(to), ValueCategory::PRValue,));
                return Ok(Some(facts.as_ref()));
            }
            if from.kind != TypeKind::Vector
                || to.kind != TypeKind::Vector
                || from.bound != to.bound
            {
                cpp_try!(Self::substitution_error(
                    self,
                    expr.base_.location,
                    Message::new(
                        c"__builtin_convertvector of no vector, or to a vector of other lanes",
                    ),
                    false,
                ));
                return Ok(None);
            }
            cpp_try!(self.convert_node(expr.get().operand.get().must(), from, false, false,));
            let facts =
                cpp_try!(self.new_facts_node(expr.upcast(), Some(to), ValueCategory::PRValue,));
            return Ok(Some(facts.as_ref()));
        }
        if tr == GnuTrait::BitCast {
            let operand = cpp_try!(self.typed_value(expr.get().operand.get(), scope));
            let ty = cpp_try!(self.type_id(expr.get().types.get_node(0).must().get(), scope,));
            let (Some(operand), Some(ty)) = (operand, ty) else {
                return Ok(None);
            };
            let to = ty.unqualified_type();
            let from = operand.r#type.get().must().unqualified_type();
            if self.dependent_type(from) || self.dependent_type(to) {
                let facts =
                    cpp_try!(self.new_facts_node(expr.upcast(), Some(to), ValueCategory::PRValue,));
                return Ok(Some(facts.as_ref()));
            }
            let (mut to_size, mut from_size, mut alignment) = (0, 0, 0);
            if to.is_reference()
                || to.kind == TypeKind::Array
                || to.kind == TypeKind::Function
                || !cpp_try!(self.object_layout(to, &mut to_size, &mut alignment))
                || !cpp_try!(self.object_layout(from, &mut from_size, &mut alignment))
                || to_size != from_size
                || !cpp_try!(self.trivially_copyable(to))
                || !cpp_try!(self.trivially_copyable(from))
            {
                cpp_try!(Self::substitution_error(
                    self,
                    expr.base_.location,
                    Message::new(
                        c"__builtin_bit_cast between types of different sizes or not trivially copyable",
                    ),
                    false,
                ));
                return Ok(None);
            }
            if from.kind != TypeKind::Array {
                cpp_try!(self.convert_node(expr.get().operand.get().must(), from, false, false,));
            }
            let facts =
                cpp_try!(self.new_facts_node(expr.upcast(), Some(to), ValueCategory::PRValue,));
            return Ok(Some(facts.as_ref()));
        }
        if tr == GnuTrait::VaArg {
            let list = cpp_try!(self.typed_value(expr.get().operand.get(), scope));
            let ty = cpp_try!(self.type_id(expr.get().types.get_node(0).must().get(), scope,));
            let (Some(list), Some(ty)) = (list, ty) else {
                return Ok(None);
            };
            if !super::variadic_h::IsVaList(list.r#type.get().must()) {
                return Err(Self::error(
                    self,
                    expr.get().operand.get().must().location,
                    Message::new(c"a variadic argument builtin's operand is no __builtin_va_list"),
                ));
            }
            let (mut size, mut alignment) = (0, 0);
            if self.template_depth_.get() == 0
                && !IsScalar(ty.unqualified_type())
                && (ClassOfRef(ty).is_none()
                    || !cpp_try!(self.object_layout(
                        ty.unqualified_type(),
                        &mut size,
                        &mut alignment,
                    ))
                    || !cpp_try!(self.trivially_copyable(ty.unqualified_type())))
            {
                return Err(Self::error(
                    self,
                    expr.base_.location,
                    Message::new(
                        c"__builtin_va_arg of a type that is no scalar or trivially copyable class type",
                    ),
                ));
            }
            let facts = cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty.unqualified_type()),
                ValueCategory::PRValue,
            ));
            return Ok(Some(facts.as_ref()));
        }
        if tr == GnuTrait::RealPart || tr == GnuTrait::ImagPart {
            let Some(operand) = cpp_try!(self.typed(expr.get().operand.get(), scope)) else {
                return Ok(None);
            };
            let ty = operand.r#type.get().must().unqualified_type();
            if ty.kind == TypeKind::Complex {
                let part = cpp_try!(
                    self.types_
                        .qualified(ty.element_type().must(), operand.r#type.get().must().cv,)
                );
                let facts =
                    cpp_try!(self.new_facts_node(expr.upcast(), Some(part), operand.category(),));
                return Ok(Some(facts.as_ref()));
            }
            if !IsArithmetic(ty) {
                return Err(Self::error(
                    self,
                    expr.base_.location,
                    Message::new(
                        c"__real__ or __imag__ of an operand that is no arithmetic or complex value",
                    ),
                ));
            }
            let facts = cpp_try!(self.new_facts_node(
                expr.upcast(),
                operand.r#type.get(),
                if tr == GnuTrait::RealPart {
                    operand.category()
                } else {
                    ValueCategory::PRValue
                },
            ));
            return Ok(Some(facts.as_ref()));
        }
        if tr == GnuTrait::BitInt {
            cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"a _BitInt type is not supported"),
                false,
            ));
            return Ok(None);
        }
        if tr == GnuTrait::IntegerPack {
            cpp_try!(Self::substitution_error(
                self,
                expr.base_.location,
                Message::new(c"__integer_pack outside a template argument pack expansion"),
                false,
            ));
            return Ok(None);
        }
        let mut types = SmallList::<&'a Type, 4>::new();
        if !cpp_try!(self.trait_types(expr, scope, &mut types)) {
            return Ok(None);
        }
        if IsGnuTypeTransform(tr) {
            let Some(ty) = cpp_try!(self.trait_type(tr, types[0], expr.base_.location)) else {
                return Ok(None);
            };
            let mut category = ValueCategory::PRValue;
            if ty.kind == TypeKind::LValueReference {
                category = ValueCategory::LValue;
            } else if ty.kind == TypeKind::RValueReference {
                category = ValueCategory::XValue;
            }
            let result_ty = if ty.is_reference() {
                ty.element_type()
            } else {
                Some(ty)
            };
            let facts = cpp_try!(self.new_facts_node(expr.upcast(), result_ty, category));
            return Ok(Some(facts.as_ref()));
        }
        let mut value = 0;
        if !cpp_try!(
            self.trait_value(tr, types.as_slice(), expr.base_.location, scope, &mut value,)
        ) {
            return Ok(None);
        }
        let ty = self.trait_result_type(tr);
        let facts = cpp_try!(self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue,));
        facts.set_value(value);
        facts.or_flags(kFolded);
        Ok(Some(facts.as_ref()))
    }

    pub(super) fn trait_result_type(&self, tr: GnuTrait) -> &'a Type {
        self.types_
            .fundamental_ref(if tr == GnuTrait::ArrayRank {
                FundamentalType::UnsignedLongInt
            } else if tr == GnuTrait::TypesCompatible {
                FundamentalType::Int
            } else {
                FundamentalType::Bool
            })
            .must()
    }

    fn trait_types(
        &self,
        expr: Node<'a, BuiltinTraitExpr>,
        scope: ArenaNode<'a, Scope>,
        out: &mut SmallList<&'a Type, 4>,
    ) -> Result<bool, AnalyzerFailure> {
        let type_query = self.c_source_.get() && expr.r#trait == GnuTrait::TypesCompatible;
        for i in 0..expr.types.len() {
            let id = expr.get().types.get_node(i).must().get();
            let ty = if type_query {
                self.c_type_query(id, scope)?
            } else {
                self.type_id(id, scope)?
            };
            let Some(ty) = ty else {
                return Ok(false);
            };
            cpp_try!(out.push(ty));
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn trait_constant(
        &self,
        expr: Node<'a, BuiltinTraitExpr>,
        scope: ArenaNode<'a, Scope>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if expr.r#trait == GnuTrait::ClassifyType {
            let Some(result) = self.type_classification(expr, scope)? else {
                return Ok(false);
            };
            *value = result;
            return Ok(true);
        }
        if expr.r#trait >= GnuTrait::UnderlyingType {
            return Ok(false);
        }
        let mut types = SmallList::<&'a Type, 4>::new();
        if !cpp_try!(self.trait_types(expr, scope, &mut types)) {
            return Ok(false);
        }
        for &ty in types.as_slice() {
            if self.dependent_type(ty) {
                return Ok(false);
            }
        }
        if expr.r#trait == GnuTrait::Offsetof {
            let mut offset = 0;
            if !self.semantic()
                || self.template_depth_.get() != 0
                || !cpp_try!(self.offsetof_value(expr, scope, &mut offset, None))
            {
                return Ok(false);
            }
            *value = Constant {
                bits: offset,
                r#type: self
                    .types_
                    .fundamental_ref(FundamentalType::UnsignedLongInt),
            };
            return Ok(true);
        }
        let mut result = 0;
        if !cpp_try!(self.trait_value(
            expr.r#trait,
            types.as_slice(),
            expr.base_.location,
            scope,
            &mut result,
        )) {
            return Ok(false);
        }
        *value = Constant {
            bits: result,
            r#type: Some(self.trait_result_type(expr.r#trait)),
        };
        Ok(true)
    }
}

impl<'a> Analyzer<'a> {
    fn trait_value(
        &self,
        tr: GnuTrait,
        types: &[&'a Type],
        location: u32,
        scope: ArenaNode<'a, Scope>,
        out: &mut u64,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = types[0];
        let entity = ClassType(ty);
        if GnuTraitNeedsComplete(tr) {
            let unknown_bound =
                ty.kind == TypeKind::Array && !ty.has_array_bound() && ty.owner.is_null();
            let element_unasked = tr <= GnuTrait::IsAggregate
                || (unknown_bound
                    && tr >= GnuTrait::IsDestructible
                    && tr <= GnuTrait::IsTriviallyDestructible);
            let object = ClassType(if element_unasked {
                ty
            } else {
                WithoutArrays(ty)
            });
            if object.is_some() && !cpp_try!(self.require_complete(object)) {
                return Self::substitution_error(
                    self,
                    location,
                    Message::new(c"a type trait of an incomplete class type"),
                    false,
                );
            }
        }
        if tr < GnuTrait::IsEmpty {
            *out = u64::from(Self::shape_trait(tr, ty));
            return Ok(true);
        }
        let mut value = false;
        match tr {
            GnuTrait::IsEmpty => {
                value = entity.is_some_and(|entity| !IsUnion(entity) && entity.empty.get())
            }
            GnuTrait::IsPolymorphic => {
                value = entity.is_some_and(|entity| entity.polymorphic.get())
            }
            GnuTrait::IsAbstract => {
                value = entity
                    .and_then(|entity| entity.virtuals.get())
                    .is_some_and(|virtuals| virtuals.pure_count.get() != 0)
            }
            GnuTrait::IsFinal => value = entity.is_some_and(|entity| entity.is_final.get()),
            GnuTrait::IsAggregate => {
                value = ty.kind == TypeKind::Array
                    || ty.unqualified_type().kind == TypeKind::Vector
                    || entity.is_some_and(IsAggregateClass)
            }
            GnuTrait::IsTrivial => {
                value = cpp_try!(self.trivially_copyable(ty))
                    && cpp_try!(self.trivially_default_constructible(ty))
            }
            GnuTrait::IsTriviallyCopyable => value = cpp_try!(self.trivially_copyable(ty)),
            GnuTrait::HasUniqueObjectRepresentations => {
                value = cpp_try!(self.unique_object_representations(ty))
            }
            GnuTrait::IsStandardLayout => value = cpp_try!(self.standard_layout(ty)),
            GnuTrait::IsPod => {
                value = cpp_try!(self.trivially_copyable(ty))
                    && cpp_try!(self.trivially_default_constructible(ty))
                    && cpp_try!(self.standard_layout(ty))
            }
            GnuTrait::IsLiteralType => value = cpp_try!(self.trait_literal_type(ty)),
            GnuTrait::HasTrivialDestructor => {
                if ty.is_reference()
                    || (cpp_try!(self.trivially_copyable(ty))
                        && cpp_try!(self.trivially_default_constructible(ty)))
                {
                    value = true;
                } else {
                    let object = ClassType(WithoutArrays(ty));
                    value = object.is_some_and(|object| {
                        object
                            .destructor
                            .get()
                            .is_none_or(|dtor| dtor.trivial.get())
                    });
                }
            }
            GnuTrait::HasVirtualDestructor => {
                value = entity
                    .and_then(|entity| entity.destructor.get())
                    .is_some_and(|dtor| dtor.is_virtual.get())
            }
            GnuTrait::IsDestructible
            | GnuTrait::IsNothrowDestructible
            | GnuTrait::IsTriviallyDestructible => {
                let (mut nothrow, mut trivial) = (false, false);
                value = cpp_try!(self.trait_destructible(
                    ty,
                    location,
                    scope,
                    &mut nothrow,
                    &mut trivial,
                ));
                if tr == GnuTrait::IsNothrowDestructible {
                    value = value && nothrow;
                } else if tr == GnuTrait::IsTriviallyDestructible {
                    value = value && trivial;
                }
            }
            GnuTrait::HasTrivialConstructor
            | GnuTrait::HasTrivialCopy
            | GnuTrait::HasTrivialAssign
            | GnuTrait::HasNothrowConstructor
            | GnuTrait::HasNothrowCopy
            | GnuTrait::HasNothrowAssign => value = cpp_try!(self.legacy_trait(tr, ty)),
            GnuTrait::ArrayRank => {
                let mut rank = 0u64;
                let mut array = ty;
                while array.kind == TypeKind::Array {
                    rank = rank.wrapping_add(1);
                    array = array.array_element().must();
                }
                *out = rank;
                return Ok(true);
            }
            GnuTrait::IsSame => value = ty.canonical.ptr() == types[1].canonical.ptr(),
            GnuTrait::TypesCompatible => {
                value = cpp_try!(
                    self.conversions()
                        .c_type_compatible(types[0], types[1], true)
                );
            }
            GnuTrait::IsBaseOf => {
                let base = if ty.is_reference() { None } else { entity };
                let derived_type = types[1];
                let derived = if derived_type.is_reference() {
                    None
                } else {
                    ClassType(derived_type)
                };
                if let (Some(base), Some(derived)) = (base, derived)
                    && !IsUnion(base)
                    && !IsUnion(derived)
                {
                    if ptr::eq(base, derived) {
                        value = true;
                    } else {
                        if !cpp_try!(self.require_complete(Some(derived))) {
                            return Self::substitution_error(
                                self,
                                location,
                                Message::new(c"__is_base_of of an incomplete derived class"),
                                false,
                            );
                        }
                        value = cpp_try!(self.conversions().is_base_of(Some(base), Some(derived)));
                    }
                }
            }
            GnuTrait::IsAssignable
            | GnuTrait::IsNothrowAssignable
            | GnuTrait::IsTriviallyAssignable => {
                let (mut nothrow, mut trivial) = (false, false);
                value = cpp_try!(self.trait_assignable(
                    types[0],
                    types[1],
                    location,
                    scope,
                    &mut nothrow,
                    &mut trivial,
                ));
                if tr == GnuTrait::IsNothrowAssignable {
                    value = value && nothrow;
                } else if tr == GnuTrait::IsTriviallyAssignable {
                    value = value && trivial;
                }
            }
            GnuTrait::IsConvertible
            | GnuTrait::IsConvertibleTo
            | GnuTrait::IsNothrowConvertible => {
                let mut nothrow = false;
                value = cpp_try!(self.trait_convertible(
                    types[0],
                    types[1],
                    location,
                    scope,
                    &mut nothrow,
                ));
                if tr == GnuTrait::IsNothrowConvertible {
                    value = value && nothrow;
                }
            }
            GnuTrait::ReferenceBindsToTemporary
            | GnuTrait::ReferenceConstructsFromTemporary
            | GnuTrait::ReferenceConvertsFromTemporary => {
                value =
                    cpp_try!(self.trait_temporary_binding(tr, types[0], types[1], location, scope))
            }
            GnuTrait::IsConstructible
            | GnuTrait::IsNothrowConstructible
            | GnuTrait::IsTriviallyConstructible => {
                let (mut nothrow, mut trivial) = (false, false);
                value = cpp_try!(self.trait_constructible(
                    types[0],
                    &types[1..],
                    location,
                    scope,
                    &mut nothrow,
                    &mut trivial,
                ));
                if tr == GnuTrait::IsNothrowConstructible {
                    value = value && nothrow;
                } else if tr == GnuTrait::IsTriviallyConstructible {
                    value = value && trivial;
                }
            }
            GnuTrait::IsInvocable | GnuTrait::IsNothrowInvocable => {
                let mut nothrow = false;
                value = cpp_try!(self.trait_invocable(types, location, scope, &mut nothrow));
                if tr == GnuTrait::IsNothrowInvocable {
                    value = value && nothrow;
                }
            }
            _ => return Ok(false),
        }
        *out = u64::from(value);
        Ok(true)
    }

    pub(super) fn offsetof_value(
        &self,
        expr: Node<'a, BuiltinTraitExpr>,
        scope: ArenaNode<'a, Scope>,
        offset: &mut u64,
        mut terms: Option<&mut Option<&'a OffsetofTerm>>,
    ) -> Result<bool, AnalyzerFailure> {
        let designator = cpp_try!(self.typed(expr.get().operand.get(), scope));
        if designator.is_none() || self.failed() {
            return Ok(false);
        }
        *offset = 0;
        let mut e = expr.get().operand.get().must();
        while e.kind != ExprKind::BuiltinTrait {
            if let Some(sub) = e.downcast::<SubscriptExpr>() {
                if sub
                    .get()
                    .base
                    .get()
                    .must()
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .kind
                    != TypeKind::Array
                {
                    return Self::substitution_error(
                        self,
                        e.location,
                        Message::new(c"an offsetof subscript requires an array member"),
                        false,
                    );
                }
                let (mut size, mut alignment) = (0, 0);
                if !cpp_try!(self.type_size(
                    e.get().facts.get().must().r#type.get().must(),
                    &mut size,
                    &mut alignment,
                    e.location,
                )) {
                    return Ok(false);
                }
                let mut index = Constant::zero();
                if let Some(index_expr) = sub.get().index.get()
                    && cpp_try!(self.integral_constant(index_expr, Some(scope), &mut index))
                {
                    *offset = (*offset).wrapping_add(index.bits.wrapping_mul(size));
                } else if let Some(terms) = terms.as_deref_mut() {
                    let term = cpp_try!(OffsetofTerm::alloc_in(
                        self.arena_,
                        sub.get().index.get(),
                        size,
                        *terms,
                    ));
                    *terms = Some(term.as_ref());
                } else if self.c_source_.get() {
                    return Ok(false);
                } else {
                    return Self::substitution_error(
                        self,
                        e.location,
                        Message::new(c"an offsetof subscript that is no constant"),
                        false,
                    );
                }
                e = sub.get().base.get().must();
                continue;
            }
            let access = e.cast::<MemberExpr>();
            let cls = ClassOfRef(
                access
                    .get()
                    .base
                    .node()
                    .must()
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
            );
            let member = e.get().facts.get().must().entity.handle();
            let mut bytes = 0;
            let Some(cls) = cls else {
                return Self::substitution_error(
                    self,
                    e.location,
                    Message::new(c"an offsetof designator naming no data member"),
                    false,
                );
            };
            let Some(member) = member.filter(|m| m.kind() == EntityKind::Variable) else {
                return Self::substitution_error(
                    self,
                    e.location,
                    Message::new(c"an offsetof designator naming no data member"),
                    false,
                );
            };
            if !cpp_try!(self.trait_member_offset(cls, member, &mut bytes, e.location)) {
                return Self::substitution_error(
                    self,
                    e.location,
                    Message::new(c"an offsetof designator naming no data member"),
                    false,
                );
            }
            *offset = (*offset).wrapping_add(bytes);
            e = access.get().base.node().must();
        }
        Ok(true)
    }

    pub(super) fn trait_member_offset(
        &self,
        cls: &'a ClassEntity,
        member: GraphRef<'a, Entity>,
        bytes: &mut u64,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let (mut size, mut alignment) = (0, 0);
        if !cpp_try!(self.type_size(
            cls.base.r#type.get().must(),
            &mut size,
            &mut alignment,
            location,
        )) {
            return Ok(false);
        }
        let variable = member.cast::<VariableEntity>();
        let alias = AnonymousFieldOf(variable);
        if let Some(alias) = alias
            && variable.base.owner.ptr() == cls.scope.ptr()
        {
            if variable.bit_field.get() {
                return Self::substitution_error(
                    self,
                    location,
                    Message::new(c"offsetof of a bit-field"),
                    false,
                );
            }
            let mut offset = 0u64;
            let field = VisitAnonymousFieldRef(alias, &mut |storage| {
                offset = offset.wrapping_add(storage.data_member.get().must().offset.get() / 8);
                Ok::<(), std::convert::Infallible>(())
            })
            .unwrap();
            *bytes = offset.wrapping_add(field.data_member.get().must().offset.get() / 8);
            return Ok(true);
        }
        let mut next_data = cls.members.get();
        while let Some(data) = next_data {
            if data.variable.ptr().cast_const() == member.as_ptr().cast_const() {
                if data.bit_field.get() {
                    return Self::substitution_error(
                        self,
                        location,
                        Message::new(c"offsetof of a bit-field"),
                        false,
                    );
                }
                *bytes = data.offset.get() / 8;
                return Ok(true);
            }
            let anonymous = if data.variable.get().must().name.get().is_null() {
                ClassType(data.variable.get().must().r#type.get().must())
            } else {
                None
            };
            let mut inner = 0;
            if let Some(anonymous) = anonymous
                && cpp_try!(self.trait_member_offset(anonymous, member, &mut inner, location))
            {
                *bytes = (data.offset.get() / 8).wrapping_add(inner);
                return Ok(true);
            }
            next_data = data.next.get();
        }
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base {
            let mut inner = 0;
            if !base.is_virtual.get()
                && let Some(base_cls) = ClassType(base.entity().r#type.get().must())
                && cpp_try!(self.trait_member_offset(base_cls, member, &mut inner, location))
            {
                *bytes = base.offset.get().wrapping_add(inner);
                return Ok(true);
            }
            next_base = base.next.get();
        }
        Ok(false)
    }

    fn shape_trait(tr: GnuTrait, ty: &Type) -> bool {
        let bare = ty.unqualified_type();
        let function = ty.kind == TypeKind::Function;
        let void_type = IsVoid(ty);
        let fundamental = IsArithmetic(bare) || void_type || IsNullptrType(bare);
        let class = || ty.unqualified_type().class_entity();
        match tr {
            GnuTrait::IsClass => class().is_some() && !IsUnion(class().must()),
            GnuTrait::IsEnum => bare.kind == TypeKind::Enum,
            GnuTrait::IsUnion => class().is_some() && IsUnion(class().must()),
            GnuTrait::IsVoid => void_type,
            GnuTrait::IsNullPointer => IsNullptrType(bare),
            GnuTrait::IsIntegral => IsIntegralType(bare),
            GnuTrait::IsFloatingPoint => IsFloating(bare),
            GnuTrait::IsArray => ty.kind == TypeKind::Array && !ty.zero_length_array(),
            GnuTrait::IsBoundedArray => {
                ty.kind == TypeKind::Array && (ty.bound != 0 || !ty.owner.is_null())
            }
            GnuTrait::IsUnboundedArray => {
                ty.kind == TypeKind::Array && !ty.has_array_bound() && ty.owner.is_null()
            }
            GnuTrait::IsPointer => bare.kind == TypeKind::Pointer,
            GnuTrait::IsLvalueReference => ty.kind == TypeKind::LValueReference,
            GnuTrait::IsRvalueReference => ty.kind == TypeKind::RValueReference,
            GnuTrait::IsReference => ty.is_reference(),
            GnuTrait::IsMemberObjectPointer => {
                bare.kind == TypeKind::MemberPointer
                    && bare.element_type().must().kind != TypeKind::Function
            }
            GnuTrait::IsMemberFunctionPointer => {
                bare.kind == TypeKind::MemberPointer
                    && bare.element_type().must().kind == TypeKind::Function
            }
            GnuTrait::IsMemberPointer => bare.kind == TypeKind::MemberPointer,
            GnuTrait::IsFunction => function,
            GnuTrait::IsArithmetic => IsArithmetic(bare),
            GnuTrait::IsFundamental => fundamental,
            GnuTrait::IsObject => !function && !ty.is_reference() && !void_type,
            GnuTrait::IsScalar => IsScalar(bare),
            GnuTrait::IsCompound => !fundamental,
            GnuTrait::IsConst => WithoutArrays(ty).cv & kConst != 0 && !ty.is_reference(),
            GnuTrait::IsVolatile => WithoutArrays(ty).cv & kVolatile != 0 && !ty.is_reference(),
            GnuTrait::IsSigned | GnuTrait::IsUnsigned => {
                let mut kind = IntegralKind::new(0, false, false, false);
                if IsFloating(bare) {
                    return tr == GnuTrait::IsSigned;
                }
                if !IsIntegralType(bare) || !IntegralKindOf(bare, &mut kind) {
                    return false;
                }
                kind.is_signed == (tr == GnuTrait::IsSigned)
            }
            GnuTrait::IsReferenceable => {
                !void_type && !(function && (ty.function_cv != 0 || ty.r#ref != RefQualifier::None))
            }
            GnuTrait::IsScopedEnum => bare.kind == TypeKind::Enum && IsScopedEnumeration(bare),
            _ => false,
        }
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn trivially_copyable(&self, ty: &'a Type) -> Result<bool, AnalyzerFailure> {
        let ty = WithoutArrays(ty);
        if ScalarLike(ty) {
            return Ok(true);
        }
        let Some(entity) = ClassType(ty) else {
            return Ok(false);
        };
        if ty.is_reference()
            || !cpp_try!(self.require_complete(Some(entity)))
            || entity.scope.is_null()
        {
            return Ok(false);
        }
        if entity
            .destructor
            .get()
            .is_some_and(|dtor| !dtor.trivial.get())
        {
            return Ok(false);
        }
        let mut members = SmallList::<&'a FunctionEntity, 8>::new();
        cpp_try!(self.copy_members(entity, false, &mut members));
        cpp_try!(self.copy_members(entity, true, &mut members));
        for &function in members.as_slice() {
            if !cpp_try!(self.copy_member_trivial(function, entity)) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn unique_object_representations(
        &self,
        ty: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = WithoutArrays(ty);
        let (mut bits, mut size, mut alignment) = (0, 0, 0);
        Ok(cpp_try!(self.representation_bits(ty, &mut bits))
            && cpp_try!(self.object_layout(ty, &mut size, &mut alignment))
            && size <= u64::MAX / 8
            && bits == size.wrapping_mul(8))
    }

    pub(super) fn representation_bits(
        &self,
        ty: &'a Type,
        bits: &mut u64,
    ) -> Result<bool, AnalyzerFailure> {
        cpp_try!(Self::check_stack(self, 0));
        let ty = ty.unqualified_type();
        if let Some(entity) = ClassType(ty) {
            let (mut size, mut alignment) = (0, 0);
            if !cpp_try!(self.object_layout(ty, &mut size, &mut alignment)) {
                return Ok(false);
            }
            let known = self
                .representation_index_
                .find(ptr::from_ref(entity).cast());
            if known != PointerMap::kMissing {
                *bits = self.representation_bits_.at(known as usize);
                return Ok(*bits != u64::MAX);
            }
            *bits = 0;
            if !cpp_try!(self.trivially_copyable(ty))
                || !cpp_try!(self.class_representation_bits(entity, bits))
            {
                *bits = u64::MAX;
            }
            cpp_try!(self.representation_index_.set(
                ptr::from_ref(entity).cast(),
                self.representation_bits_.len() as u32
            ));
            cpp_try!(self.representation_bits_.push(*bits));
            return Ok(*bits != u64::MAX);
        }
        if ty.kind == TypeKind::Array {
            if !ty.has_array_bound()
                || !cpp_try!(self.unique_object_representations(ty.element_type().must()))
            {
                return Ok(false);
            }
        } else if ty.kind == TypeKind::Vector {
            if !IsIntegralType(ty.element_type().must()) {
                return Ok(false);
            }
        } else if !IsIntegralType(ty)
            && ty.kind != TypeKind::Enum
            && ty.kind != TypeKind::Pointer
            && ty.kind != TypeKind::MemberPointer
            && ty.kind != TypeKind::BlockPointer
        {
            return Ok(false);
        }
        let (mut size, mut alignment) = (0, 0);
        if !cpp_try!(self.object_layout(ty, &mut size, &mut alignment)) || size > u64::MAX / 8 {
            return Ok(false);
        }
        *bits = size.wrapping_mul(8);
        Ok(true)
    }

    pub(super) fn class_representation_bits(
        &self,
        entity: &'a ClassEntity,
        bits: &mut u64,
    ) -> Result<bool, AnalyzerFailure> {
        *bits = 0;
        let mut next_base = entity.bases.get();
        while let Some(base) = next_base {
            let mut payload = 0;
            if !cpp_try!(self.representation_bits(base.entity().r#type.get().must(), &mut payload))
                || payload > u64::MAX - *bits
            {
                return Ok(false);
            }
            *bits = (*bits).wrapping_add(payload);
            next_base = base.next.get();
        }
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            if member.bit_field.get() && member.variable.get().must().name.get().is_null() {
                next_member = member.next.get();
                continue;
            }
            let ty = member.variable.get().must().r#type.get().must();
            let mut payload = 0;
            if !cpp_try!(self.unique_object_representations(ty))
                || !cpp_try!(self.representation_bits(ty, &mut payload))
            {
                return Ok(false);
            }
            if member.bit_field.get() {
                payload = payload.min(member.width.get());
            }
            if IsUnion(entity) {
                if entity.size.get() > u64::MAX / 8 || payload != entity.size.get().wrapping_mul(8)
                {
                    return Ok(false);
                }
                *bits = payload;
            } else {
                if payload > u64::MAX - *bits {
                    return Ok(false);
                }
                *bits = (*bits).wrapping_add(payload);
            }
            next_member = member.next.get();
        }
        Ok(true)
    }

    // Itanium non-triviality for calls depends only on usable copy/move
    // constructors and destruction. Assignment does not affect the ABI.
    pub(super) fn trivially_passable_constructors(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let mut constructors = SmallList::<&'a FunctionEntity, 8>::new();
        self.copy_members(entity, false, &mut constructors)?;
        let mut usable = false;
        for f in constructors.as_slice() {
            if !f.deleted.get() {
                if !f.trivial.get() {
                    return Ok(false);
                }
                usable = true;
            }
        }
        Ok(usable)
    }

    #[inline(never)]
    fn copy_members(
        &self,
        entity: &'a ClassEntity,
        assignment: bool,
        out: &mut SmallList<&'a FunctionEntity, 8>,
    ) -> Result<(), AnalyzerFailure> {
        let start = out.len();
        cpp_try!(self.implicit_copy_members(entity));
        let entry = entity.scope.get().and_then(|scope| {
            self.names_.find(
                scope,
                if assignment {
                    self.assign_key_.get().must()
                } else {
                    self.constructor_key_.get().must()
                },
            )
        });
        let mut next = entry.and_then(|entry| entry.functions).map(|f| f.as_ref());
        while let Some(node) = next {
            let function = node
                .binding
                .get()
                .must()
                .entity
                .get_as::<FunctionEntity>()
                .must();
            if function.copy_kind.get() != CopyKind::None {
                cpp_try!(out.push(function));
            }
            next = node.next.get();
        }
        let implicit = [
            if assignment {
                entity.copy_assignment.get()
            } else {
                entity.copy_constructor.get()
            },
            if assignment {
                entity.move_assignment.get()
            } else {
                entity.move_constructor.get()
            },
        ];
        for function in implicit.into_iter().flatten() {
            if !out.iter().any(|&existing| ptr::eq(existing, function)) {
                cpp_try!(out.push(function));
            }
        }
        if self.cxx20_.get()
            && out.as_slice()[start..]
                .iter()
                .any(|f| self.function_constraint(Some(f)).is_some())
        {
            cpp_try!(self.eligible_copy_members(out, start));
        }
        Ok(())
    }

    fn eligible_copy_members(
        &self,
        out: &mut SmallList<&'a FunctionEntity, 8>,
        start: usize,
    ) -> Result<(), AnalyzerFailure> {
        let mut viable = SmallList::<&'a FunctionEntity, 8>::new();
        for &f in &out.as_slice()[start..] {
            if cpp_try!(self.function_constraints_satisfied(Some(f))) {
                cpp_try!(viable.push(f));
            }
        }
        out.truncate(start);
        'member: for &f in viable.as_slice() {
            for &g in viable.as_slice() {
                if !ptr::eq(f, g)
                    && f.copy_kind.get() == g.copy_kind.get()
                    && f.signature.ptr() == g.signature.ptr()
                    && cpp_try!(self.function_constraints_subsume(Some(g), Some(f)))
                    && !cpp_try!(self.function_constraints_subsume(Some(f), Some(g)))
                {
                    continue 'member;
                }
            }
            cpp_try!(out.push(f));
        }
        Ok(())
    }

    pub(super) fn copy_member_trivial(
        &self,
        function: &'a FunctionEntity,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = function.base.r#type.get().must().canonical_type();
        Ok(if function.deleted.get() {
            ty.param_count() == 1
                && ty.param_list()[0].is_reference()
                && cpp_try!(self.subobjects_member(entity, function.copy_kind.get(), false))
        } else {
            function.trivial.get()
        })
    }

    pub(super) fn selected_copy_member(
        &self,
        entity: &'a ClassEntity,
        kind: CopyKind,
    ) -> Result<Option<&'a FunctionEntity>, AnalyzerFailure> {
        if !cpp_try!(self.require_complete(Some(entity))) || entity.scope.is_null() {
            return Ok(None);
        }
        let assignment = kind == CopyKind::CopyAssignment || kind == CopyKind::MoveAssignment;
        let mut members = SmallList::<&'a FunctionEntity, 8>::new();
        cpp_try!(self.copy_members(entity, assignment, &mut members));
        let fallback = if assignment {
            CopyKind::CopyAssignment
        } else {
            CopyKind::CopyConstructor
        };
        let mut found: Option<&'a FunctionEntity> = None;
        for &record in members.as_slice() {
            if record.copy_kind.get() == kind {
                return Ok(Some(record));
            }
            if record.copy_kind.get() == fallback && found.is_none() {
                found = Some(record);
            }
        }
        Ok(found)
    }

    fn copy_selection(
        &self,
        entity: &'a ClassEntity,
        kind: CopyKind,
        best: &mut SmallList<&'a FunctionEntity, 8>,
    ) -> Result<bool, AnalyzerFailure> {
        if kind != CopyKind::CopyConstructor && kind != CopyKind::CopyAssignment {
            return Ok(false);
        }
        let mut members = SmallList::<&'a FunctionEntity, 8>::new();
        cpp_try!(self.copy_members(entity, kind == CopyKind::CopyAssignment, &mut members));
        let mut const_reference = false;
        for &function in members.as_slice() {
            if function.copy_kind.get() == kind
                && let Some(referee) = function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .param_list()[0]
                    .referee()
                && referee.cv == kConst
                && function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .function_cv
                    & kVolatile
                    == 0
            {
                const_reference = true;
            }
        }
        for &record in members.as_slice() {
            if record.copy_kind.get() != kind {
                continue;
            }
            let parameter = record
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_list()[0];
            let viable = parameter.referee().is_none_or(|referee| {
                referee.cv & kConst != 0 && (referee.cv == kConst || !const_reference)
            });
            if viable {
                cpp_try!(best.push(record));
            }
        }
        Ok(!best.is_empty())
    }

    pub(super) fn subobjects_member(
        &self,
        entity: &'a ClassEntity,
        kind: CopyKind,
        nothrow: bool,
    ) -> Result<bool, AnalyzerFailure> {
        cpp_try!(Self::check_stack(self, 0));
        if !nothrow && (entity.dynamic.get() || entity.polymorphic.get()) {
            return Ok(false);
        }
        let bit = 2 * ((u32::from(kind.0).wrapping_sub(1)) * 2 + u32::from(nothrow));
        let key = ptr::from_ref(entity).cast();
        let mut known = self.copy_subobject_answers_.find(key);
        if known == PointerMap::kMissing {
            known = 0;
        }
        if (known >> bit) & 1 != 0 {
            return Ok(((known >> (bit + 1)) & 1) != 0);
        }
        let answer = cpp_try!(self.subobject_members_select(entity, kind, nothrow));
        known = self.copy_subobject_answers_.find(key);
        cpp_try!(self.copy_subobject_answers_.set(
            key,
            (if known == PointerMap::kMissing {
                0
            } else {
                known
            }) | 1u32 << bit
                | (if answer { 2u32 } else { 0 }) << bit,
        ));
        Ok(answer)
    }

    pub(super) fn subobject_members_select(
        &self,
        entity: &'a ClassEntity,
        kind: CopyKind,
        nothrow: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let selects = |ty: &'a Type| -> Result<bool, AnalyzerFailure> {
            let cls = if ty.is_reference() {
                None
            } else {
                ClassType(WithoutArrays(ty))
            };
            let Some(cls) = cls else {
                return Ok(true);
            };
            let mut member = cpp_try!(self.selected_copy_member(cls, kind));
            let mut best = SmallList::<&'a FunctionEntity, 8>::new();
            if member.is_some() && cpp_try!(self.copy_selection(cls, kind, &mut best)) {
                if best.len() > 1 {
                    if nothrow {
                        return Ok(true);
                    }
                    for &tied in best.as_slice() {
                        if !tied.deleted.get() && !cpp_try!(self.copy_member_trivial(tied, cls)) {
                            return Ok(false);
                        }
                    }
                    return Ok(true);
                }
                member = Some(best[0]);
            }
            let Some(member) = member else {
                return Ok(false);
            };
            Ok(cpp_try!(self.copy_member_trivial(member, cls))
                || (nothrow
                    && if member.deleted.get() && member.implicit.get() {
                        cpp_try!(self.subobjects_member(cls, kind, true))
                    } else {
                        cpp_try!(self.function_nothrow(member))
                    }))
        };
        let mut next_base = entity.bases.get();
        while let Some(base) = next_base {
            if !cpp_try!(selects(base.entity().r#type.get().must())) {
                return Ok(false);
            }
            next_base = base.next.get();
        }
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            if member.variable.get().must().kind() == EntityKind::Variable
                && !cpp_try!(selects(member.variable.get().must().r#type.get().must()))
            {
                return Ok(false);
            }
            next_member = member.next.get();
        }
        Ok(true)
    }

    pub(super) fn legacy_trait(&self, tr: GnuTrait, ty: &'a Type) -> Result<bool, AnalyzerFailure> {
        let assign = tr == GnuTrait::HasTrivialAssign || tr == GnuTrait::HasNothrowAssign;
        let copy = tr == GnuTrait::HasTrivialCopy || tr == GnuTrait::HasNothrowCopy;
        let nothrow = tr >= GnuTrait::HasNothrowConstructor;
        if assign && (ty.is_reference() || WithoutArrays(ty).cv & kConst != 0) {
            return Ok(false);
        }
        if copy && ty.is_reference() {
            return Ok(true);
        }
        if if assign || copy {
            cpp_try!(self.trivially_copyable(ty))
        } else {
            cpp_try!(self.trivially_copyable(ty))
                && cpp_try!(self.trivially_default_constructible(ty))
        } {
            return Ok(true);
        }
        let Some(entity) = ClassType(if assign || copy {
            ty
        } else {
            WithoutArrays(ty)
        }) else {
            return Ok(false);
        };
        if !cpp_try!(self.require_complete(Some(entity))) || entity.scope.is_null() {
            return Ok(false);
        }
        if !assign && !copy {
            let Some(constructor) = cpp_try!(self.queried_default_constructor(entity)) else {
                return Ok(false);
            };
            return Ok(cpp_try!(self.gnu_trivial_default_constructor(entity))
                || (nothrow && cpp_try!(self.function_nothrow(constructor))));
        }
        let mut members = SmallList::<&'a FunctionEntity, 8>::new();
        cpp_try!(self.copy_members(entity, assign, &mut members));
        let kind = if assign {
            CopyKind::CopyAssignment
        } else {
            CopyKind::CopyConstructor
        };
        let mut found = false;
        for &function in members.as_slice() {
            if (assign || copy) && function.copy_kind.get() != kind {
                continue;
            }
            found = true;
            let throws = if function.deleted.get() && function.implicit.get() {
                !cpp_try!(self.subobjects_member(entity, function.copy_kind.get(), true))
            } else {
                !cpp_try!(self.function_nothrow(function))
            };
            if if nothrow {
                throws && !cpp_try!(self.copy_member_trivial(function, entity))
            } else {
                !cpp_try!(self.copy_member_trivial(function, entity))
            } {
                return Ok(false);
            }
        }
        Ok(found)
    }

    pub(super) fn gnu_trivial_default_constructor(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let key = ptr::from_ref(entity).cast();
        let known = self.trivial_default_classes_.find(key);
        if known != PointerMap::kMissing {
            return Ok(known != 0);
        }
        let constructor = cpp_try!(self.queried_default_constructor(entity));
        let trivial = match constructor {
            Some(constructor) => {
                constructor.trivial.get()
                    || (constructor.deleted.get()
                        && !UserProvidedConstructor(constructor)
                        && cpp_try!(self.subobjects_default_trivially(entity)))
            }
            None => false,
        };
        cpp_try!(self.trivial_default_classes_.set(key, u32::from(trivial)));
        Ok(trivial)
    }

    pub(super) fn default_constructor_shape_trivial(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        cpp_try!(Self::check_stack(self, 0));
        if !cpp_try!(self.require_complete(Some(entity)))
            || entity.scope.is_null()
            || entity.dynamic.get()
            || entity.polymorphic.get()
        {
            return Ok(false);
        }
        let key = ptr::from_ref(entity).cast();
        let known = self.trivial_shape_classes_.find(key);
        if known != PointerMap::kMissing {
            return Ok(known != 0);
        }
        let trivial = cpp_try!(self.default_constructor_declarations_trivial(entity));
        cpp_try!(self.trivial_shape_classes_.set(key, u32::from(trivial)));
        Ok(trivial)
    }

    pub(super) fn default_constructor_declarations_trivial(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let entry = self.names_.find(
            entity.scope.get().must(),
            self.constructor_key_.get().must(),
        );
        let (mut declared, mut found) = (false, false);
        let mut next = entry.and_then(|entry| entry.functions).map(|f| f.as_ref());
        while let Some(node) = next {
            let function = node
                .binding
                .get()
                .must()
                .entity
                .get_as::<FunctionEntity>()
                .must();
            if function.implicit.get() || !function.inherited.is_null() {
                next = node.next.get();
                continue;
            }
            declared = true;
            let ty = function.base.r#type.get().must().canonical_type();
            let mut callable = !function.templated.get();
            let mut i = 0;
            while callable && i < ty.param_count() {
                callable = function
                    .default_arguments_slice()
                    .is_some_and(|defaults| !defaults[i as usize].is_null());
                i += 1;
            }
            if !callable {
                next = node.next.get();
                continue;
            }
            if UserProvidedConstructor(function) {
                return Ok(false);
            }
            found = true;
            next = node.next.get();
        }
        if declared && !found {
            return Ok(false);
        }
        let trivial = |ty: &'a Type| -> Result<bool, AnalyzerFailure> {
            let cls = if ty.is_reference() {
                None
            } else {
                ClassType(WithoutArrays(ty))
            };
            Ok(match cls {
                None => true,
                Some(cls) => cpp_try!(self.default_constructor_shape_trivial(cls)),
            })
        };
        let mut next_base = entity.bases.get();
        while let Some(base) = next_base {
            let ty = base.entity().r#type.get().must();
            if !cpp_try!(trivial(ty)) {
                return Ok(false);
            }
            next_base = base.next.get();
        }
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let Some(variable) = member.variable.get_as::<VariableEntity>() else {
                next_member = member.next.get();
                continue;
            };
            if !variable.member_initializer.is_null()
                || !cpp_try!(trivial(variable.base.r#type.get().must()))
            {
                return Ok(false);
            }
            next_member = member.next.get();
        }
        Ok(true)
    }

    pub(super) fn subobjects_default_trivially(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        if entity.dynamic.get() || entity.polymorphic.get() {
            return Ok(false);
        }
        let mut next_base = entity.bases.get();
        while let Some(base) = next_base {
            if !cpp_try!(self.legacy_trait(
                GnuTrait::HasTrivialConstructor,
                base.entity().r#type.get().must(),
            )) {
                return Ok(false);
            }
            next_base = base.next.get();
        }
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let Some(variable) = member.variable.get_as::<VariableEntity>() else {
                next_member = member.next.get();
                continue;
            };
            if !variable.member_initializer.is_null() {
                return Ok(false);
            }
            let var_ty = variable.base.r#type.get().must();
            let element = WithoutArrays(var_ty);
            if ClassType(element).is_some()
                && !var_ty.is_reference()
                && !cpp_try!(self.legacy_trait(GnuTrait::HasTrivialConstructor, element))
            {
                return Ok(false);
            }
            next_member = member.next.get();
        }
        Ok(true)
    }

    pub(super) fn subobjects_copy_trivially(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        if entity.dynamic.get() || entity.polymorphic.get() {
            return Ok(false);
        }
        let mut next_base = entity.bases.get();
        while let Some(base) = next_base {
            if !cpp_try!(self.trivially_copyable(base.entity().r#type.get().must())) {
                return Ok(false);
            }
            next_base = base.next.get();
        }
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let var = member.variable.get().must();
            let ty = var.r#type.get().must();
            if var.kind() == EntityKind::Variable
                && !ty.is_reference()
                && !cpp_try!(self.trivially_copyable(ty))
            {
                return Ok(false);
            }
            next_member = member.next.get();
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn trait_literal_type(&self, ty: &'a Type) -> Result<bool, AnalyzerFailure> {
        if ty.kind == TypeKind::Function {
            return Ok(false);
        }
        if cpp_try!(self.literal_type(ty)) {
            return Ok(true);
        }
        let Some(entity) = ClassType(WithoutArrays(ty)) else {
            return Ok(false);
        };
        if !cpp_try!(self.require_complete(Some(entity))) || entity.scope.is_null() {
            return Ok(false);
        }
        let key = ptr::from_ref(entity).cast();
        let known = self.trait_literal_classes_.find(key);
        if known != PointerMap::kMissing {
            return Ok(known != 0);
        }
        let mut literal = entity
            .destructor
            .get()
            .is_none_or(|dtor| dtor.trivial.get())
            && cpp_try!(self.default_constructor_shape_trivial(entity));
        let mut next_base = entity.bases.get();
        while literal && let Some(base) = next_base {
            literal = !base.is_virtual.get()
                && cpp_try!(self.trait_literal_type(base.entity().r#type.get().must()));
            next_base = base.next.get();
        }
        let mut next_member = entity.members.get();
        while literal && let Some(member) = next_member {
            let var = member.variable.get().must();
            let member_type = var.r#type.get().must();
            literal = var.kind() != EntityKind::Variable
                || member_type.is_reference()
                || (cpp_try!(self.trait_literal_type(member_type))
                    && WithoutArrays(member_type).cv & kVolatile == 0);
            next_member = member.next.get();
        }
        cpp_try!(self.trait_literal_classes_.set(key, u32::from(literal)));
        Ok(literal)
    }

    pub(super) fn trivially_default_constructible(
        &self,
        ty: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = WithoutArrays(ty);
        if ScalarLike(ty) {
            return Ok(true);
        }
        let Some(entity) = ClassType(ty) else {
            return Ok(false);
        };
        if ty.is_reference()
            || !cpp_try!(self.require_complete(Some(entity)))
            || entity.scope.is_null()
        {
            return Ok(false);
        }
        let constructor = cpp_try!(self.queried_default_constructor(entity));
        Ok(constructor
            .is_some_and(|constructor| constructor.trivial.get() && !constructor.deleted.get()))
    }

    pub(super) fn standard_layout(&self, ty: &'a Type) -> Result<bool, AnalyzerFailure> {
        let ty = WithoutArrays(ty);
        if ScalarLike(ty) {
            return Ok(true);
        }
        let Some(entity) = ClassType(ty) else {
            return Ok(false);
        };
        if ty.is_reference() || !cpp_try!(self.require_complete(Some(entity))) {
            return Ok(false);
        }
        self.standard_layout_class(entity, 0)
    }

    pub(super) fn standard_layout_class(
        &self,
        entity: &'a ClassEntity,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        cpp_try!(Self::check_stack(self, 0));
        if entity.dynamic.get() || entity.polymorphic.get() {
            return Ok(false);
        }
        let mut first: Option<&'a DataMember> = None;
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let var = member.variable.get().must();
            if var.kind() != EntityKind::Variable {
                next_member = member.next.get();
                continue;
            }
            if let Some(first) = first {
                if member.access.get() != first.access.get() {
                    return Ok(false);
                }
            } else {
                first = Some(member);
            }
            if !cpp_try!(self.standard_layout(var.r#type.get().must())) {
                return Ok(false);
            }
            next_member = member.next.get();
        }
        let mut base_has_members = false;
        let mut next_base = entity.bases.get();
        while let Some(base) = next_base {
            let Some(base_class) = ClassType(base.entity().r#type.get().must()) else {
                return Ok(false);
            };
            if base.is_virtual.get()
                || !cpp_try!(self.standard_layout_class(base_class, depth.wrapping_add(1)))
            {
                return Ok(false);
            }
            if Self::has_data_members(base_class) {
                if base_has_members || first.is_some() {
                    return Ok(false);
                }
                base_has_members = true;
            }
            if let Some(first) = first
                && ClassType(WithoutArrays(
                    first.variable.get().must().r#type.get().must(),
                ))
                .is_some_and(|first_cls| ptr::eq(first_cls, base_class))
            {
                return Ok(false);
            }
            next_base = base.next.get();
        }
        Ok(true)
    }

    fn has_data_members(entity: &ClassEntity) -> bool {
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            if member.variable.get().must().kind() == EntityKind::Variable {
                return true;
            }
            next_member = member.next.get();
        }
        let mut next_base = entity.bases.get();
        while let Some(base) = next_base {
            if base
                .entity()
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .is_some_and(Self::has_data_members)
            {
                return true;
            }
            next_base = base.next.get();
        }
        false
    }

    pub(super) fn declval_operand(
        &self,
        ty: &'a Type,
        location: u32,
        prvalue: bool,
    ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let mut operand = cpp_try!(
            self.arena_
                .as_discard_arena()
                .alloc_zeroed::<BuiltinTraitExpr>()
        );
        operand
            .sub_mut(|o| &o.base_)
            .set(|b| &b.kind, ExprKind::BuiltinTrait);
        operand.sub_mut(|o| &o.base_).set(|b| &b.location, location);
        operand.set(
            |o| &o.r#trait,
            if prvalue {
                GnuTrait::DeclvalPrvalue
            } else {
                GnuTrait::Declval
            },
        );
        operand.set_link_ref(|o| &o.r#type, Some(ty));
        Ok(operand.publish_derived().upcast())
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn trait_destructible(
        &self,
        ty: &'a Type,
        location: u32,
        scope: ArenaNode<'a, Scope>,
        nothrow: &mut bool,
        trivial: &mut bool,
    ) -> Result<bool, AnalyzerFailure> {
        *nothrow = true;
        *trivial = true;
        if ty.is_reference() {
            return Ok(true);
        }
        if IsVoid(ty)
            || ty.kind == TypeKind::Function
            || (ty.kind == TypeKind::Array && !ty.has_array_bound() && ty.owner.is_null())
        {
            return Ok(false);
        }
        let object = WithoutArrays(ty);
        let Some(cls) = ClassType(object) else {
            return Ok(true);
        };
        if !cpp_try!(self.require_complete(Some(cls))) || cls.scope.is_null() {
            return Ok(false);
        }
        {
            let soft = SoftSubstitution::new(self);
            cpp_try!(self.check_destruction(object, scope.as_ref(), location));
            if soft.failed() {
                return Ok(false);
            }
        }
        if let Some(destructor) = cls.destructor.get() {
            *nothrow = cpp_try!(self.function_nothrow(destructor));
            *trivial = destructor.trivial.get();
        }
        Ok(true)
    }

    pub(super) fn trait_convertible(
        &self,
        from: &'a Type,
        to: &'a Type,
        location: u32,
        scope: ArenaNode<'a, Scope>,
        nothrow: &mut bool,
    ) -> Result<bool, AnalyzerFailure> {
        *nothrow = true;
        if IsVoid(to) || IsVoid(from) {
            return Ok(IsVoid(to) && IsVoid(from));
        }
        if to.kind == TypeKind::Array || to.kind == TypeKind::Function {
            return Ok(false);
        }
        if from.kind == TypeKind::Function
            && (from.function_cv != 0 || from.r#ref != RefQualifier::None)
        {
            return Ok(false);
        }
        let returned = if to.is_reference() {
            None
        } else {
            ClassType(to)
        };
        if let Some(returned) = returned
            && cpp_try!(self.require_complete(Some(returned)))
            && returned
                .virtuals
                .get()
                .is_some_and(|virtuals| virtuals.pure_count.get() != 0)
        {
            return Ok(false);
        }
        let operand = cpp_try!(self.declval_operand(from, location, false));
        let args = [Some(operand)];
        {
            let soft = SoftSubstitution::new(self);
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(1));
            let saved_throwing = self.potentially_throwing_.get();
            let constructor = self.with_body_context_if_null(BodyContext::zeroed, || {
                let constructor = cpp_try!(self.initialize_object(
                    to,
                    InitializerKind::Assign,
                    Some(operand),
                    &args,
                    scope,
                    location,
                ));
                if !soft.failed() {
                    cpp_try!(self.check_destruction(to, scope.as_ref(), location));
                }
                let destroyed = if to.is_reference() {
                    None
                } else {
                    ClassType(WithoutArrays(to))
                };
                if let Some(destroyed) = destroyed
                    && let Some(destructor) = destroyed.destructor.get()
                    && !cpp_try!(self.function_nothrow(destructor))
                {
                    *nothrow = false;
                }
                Ok::<_, AnalyzerFailure>(constructor)
            })?;
            self.potentially_throwing_.set(saved_throwing);
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(1));
            if soft.failed() {
                return Ok(false);
            }
            *nothrow = *nothrow
                && match constructor {
                    None => true,
                    Some(constructor) => cpp_try!(self.function_nothrow(constructor.as_ref())),
                };
        }
        let conversion = operand
            .get()
            .facts
            .get()
            .and_then(|facts| facts.conversion.borrow());
        *nothrow = *nothrow
            && (conversion.is_none() || !cpp_try!(self.conversion_may_throw(conversion, 0)));
        Ok(true)
    }

    pub(super) fn trait_temporary_binding(
        &self,
        tr: GnuTrait,
        target: &'a Type,
        mut source: &'a Type,
        location: u32,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        if !target.is_reference() || IsVoid(source) || source.kind == TypeKind::Function {
            return Ok(false);
        }
        let prvalue = !source.is_reference();
        if prvalue && source.kind != TypeKind::Array && ClassType(source).is_none() {
            source = source.unqualified_type();
        }
        let operand = cpp_try!(self.declval_operand(source, location, prvalue));
        let args = [Some(operand)];
        let init_kind = if tr == GnuTrait::ReferenceConvertsFromTemporary {
            InitializerKind::Assign
        } else {
            InitializerKind::Parenthesized
        };
        {
            let soft = SoftSubstitution::new(self);
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(1));
            self.with_body_context_if_null(BodyContext::zeroed, || {
                cpp_try!(self.initialize_object(
                    target,
                    init_kind,
                    Some(operand),
                    &args,
                    scope,
                    location,
                ));
                Ok::<_, AnalyzerFailure>(())
            })?;
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(1));
            if soft.failed() {
                return Ok(false);
            }
        }
        let binding = operand
            .get()
            .facts
            .get()
            .and_then(|facts| facts.conversion.borrow());
        let Some(binding) = binding.filter(|b| b.form == ConversionForm::Reference) else {
            return Ok(false);
        };
        let referee = WithoutArrays(source);
        Ok(binding.temporary
            || (prvalue
                && (source.kind == TypeKind::Array || ClassType(referee).is_some())
                && target.element_type().must().kind != TypeKind::Function))
    }

    pub(super) fn trait_invocable(
        &self,
        types: &[&'a Type],
        location: u32,
        scope: ArenaNode<'a, Scope>,
        nothrow: &mut bool,
    ) -> Result<bool, AnalyzerFailure> {
        *nothrow = false;
        for (i, &ty) in types.iter().enumerate() {
            if IsVoid(ty) || (ty.kind == TypeKind::Function && i != 0) {
                return Ok(false);
            }
        }
        if !types.is_empty()
            && types[0].kind == TypeKind::Function
            && (types[0].function_cv != 0 || types[0].r#ref != RefQualifier::None)
        {
            return Ok(false);
        }
        let callee = ClassType(types[0]);
        if callee.is_some() && !types[0].is_reference() && !cpp_try!(self.require_complete(callee))
        {
            return Self::substitution_error(
                self,
                location,
                Message::new(c"a type trait of an incomplete class type"),
                false,
            );
        }
        let arguments = cpp_try!(self.arena_.try_alloc_draft_slice_with(
            types.len(),
            |i| -> Result<DraftVal<'a, OptChild<Expr>>, AnalyzerFailure> {
                let operand = cpp_try!(self.declval_operand(types[i], location, false));
                let mut slot = DraftVal::<'a, OptChild<Expr>>::zeroed();
                slot.set_child(|c| c, Some(operand));
                Ok(slot)
            },
        ))
        .publish();
        let mut call = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<CallExpr>());
        call.sub_mut(|c| &c.base_).set(|b| &b.kind, ExprKind::Call);
        call.sub_mut(|c| &c.base_).set(|b| &b.location, location);
        call.set_opt_child_list_cell(|c| &c.arguments, arguments);
        let call = call.publish_derived();
        {
            let soft = SoftSubstitution::new(self);
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(1));
            let saved_throwing = self.potentially_throwing_.get();
            let facts = self.with_body_context_if_null(BodyContext::zeroed, || {
                self.builtin_invoke(call, scope)
            })?;
            self.potentially_throwing_.set(saved_throwing);
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(1));
            if facts.is_none() || soft.failed() {
                return Ok(false);
            }
        }
        *nothrow = !cpp_try!(self.may_throw(call.upcast(), 0));
        Ok(true)
    }

    pub(super) fn trait_constructible(
        &self,
        target: &'a Type,
        arguments: &[&'a Type],
        location: u32,
        scope: ArenaNode<'a, Scope>,
        nothrow: &mut bool,
        trivial: &mut bool,
    ) -> Result<bool, AnalyzerFailure> {
        *nothrow = true;
        *trivial = true;
        let count = arguments.len() as u32;
        for &ty in arguments {
            if IsVoid(ty)
                || (ty.kind == TypeKind::Function
                    && (ty.function_cv != 0 || ty.r#ref != RefQualifier::None))
            {
                return Ok(false);
            }
        }
        let ty = target;
        if IsVoid(ty) || ty.kind == TypeKind::Function {
            return Ok(false);
        }
        if ty.kind == TypeKind::Array {
            if ty.bound == 0 || count != 0 {
                return Ok(false);
            }
            return self.trait_constructible(
                WithoutArrays(ty),
                &[],
                location,
                scope,
                nothrow,
                trivial,
            );
        }
        if if ty.is_reference() {
            count != 1
        } else {
            ClassType(ty).is_none() && count > 1
        } {
            return Ok(false);
        }
        let entity = if ty.is_reference() {
            None
        } else {
            ClassType(ty)
        };
        if let Some(class) = entity
            && (!cpp_try!(self.require_complete(Some(class)))
                || class.scope.is_null()
                || class
                    .virtuals
                    .get()
                    .is_some_and(|virtuals| virtuals.pure_count.get() != 0))
        {
            return Ok(false);
        }
        let mut operand_nodes = SmallList::<Option<Node<'a, Expr>>, 4>::new();
        for &argument in arguments {
            let operand = cpp_try!(self.declval_operand(argument, location, false));
            cpp_try!(operand_nodes.push(Some(operand)));
        }
        let mut constructor = None;
        let mut destroyed: Option<&'a Type> = Some(target);
        {
            let soft = SoftSubstitution::new(self);
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(1));
            let saved_throwing = self.potentially_throwing_.get();
            self.with_body_context_if_null(BodyContext::zeroed, || {
                constructor = cpp_try!(self.initialize_object(
                    target,
                    InitializerKind::Parenthesized,
                    None,
                    operand_nodes.as_slice(),
                    scope,
                    location,
                ));
                if ty.is_reference() {
                    let operand = operand_nodes[0].must();
                    let binding = operand
                        .get()
                        .facts
                        .get()
                        .and_then(|facts| facts.conversion.borrow());
                    destroyed = binding
                        .filter(|binding| {
                            binding.form == ConversionForm::Reference && binding.temporary
                        })
                        .and_then(|binding| binding.result.borrow());
                }
                if let Some(destroyed) = destroyed
                    && !soft.failed()
                {
                    cpp_try!(self.check_destruction(destroyed, scope.as_ref(), location));
                }
                Ok::<_, AnalyzerFailure>(())
            })?;
            self.potentially_throwing_.set(saved_throwing);
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(1));
            if soft.failed() {
                return Ok(false);
            }
        }
        if let Some(function) = constructor.map(ArenaNode::as_ref) {
            *nothrow = cpp_try!(self.function_nothrow(function));
            *trivial = function.trivial.get();
            let parameters = function.base.r#type.get().must().canonical_type();
            let mut i = count;
            if let Some(defaults) = function.default_arguments_slice() {
                while *nothrow && i < parameters.param_count() {
                    *nothrow = match defaults[i as usize].node() {
                        None => true,
                        Some(argument) => !cpp_try!(self.may_throw(argument, 0)),
                    };
                    i += 1;
                }
            }
        }
        let destroyed_class = destroyed.and_then(|destroyed| ClassType(WithoutArrays(destroyed)));
        if let Some(class) = destroyed_class
            && let Some(destructor) = class.destructor.get()
            && !cpp_try!(self.function_nothrow(destructor))
        {
            *nothrow = false;
        }
        let object = if ty.is_reference() {
            None
        } else {
            ClassType(WithoutArrays(ty))
        };
        if object
            .and_then(|class| class.destructor.get())
            .is_some_and(|destructor| !destructor.trivial.get())
        {
            *trivial = false;
        } else if entity.is_some() && count == 0 {
            *trivial = cpp_try!(self.trivially_default_constructible(target));
        }
        for operand in operand_nodes.as_slice() {
            let operand = operand.must();
            let conversion = operand
                .get()
                .facts
                .get()
                .and_then(|facts| facts.conversion.borrow());
            if let Some(conversion) = conversion
                && let Some(constructor) = conversion.constructor.borrow()
            {
                *trivial = false;
                *nothrow = *nothrow && cpp_try!(self.function_nothrow(constructor));
            }
        }
        Ok(true)
    }

    pub(super) fn trait_assignable(
        &self,
        target: &'a Type,
        source: &'a Type,
        location: u32,
        scope: ArenaNode<'a, Scope>,
        nothrow: &mut bool,
        trivial: &mut bool,
    ) -> Result<bool, AnalyzerFailure> {
        *nothrow = false;
        *trivial = false;
        if IsVoid(target)
            || IsVoid(source)
            || target.kind == TypeKind::Function
            || (source.kind == TypeKind::Function
                && (source.function_cv != 0 || source.r#ref != RefQualifier::None))
        {
            return Ok(false);
        }
        let left = cpp_try!(self.declval_operand(target, location, false));
        let right = cpp_try!(self.declval_operand(source, location, false));
        let mut assignment = cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<BinaryExpr>());
        assignment
            .sub_mut(|a| &a.base_)
            .set(|b| &b.kind, ExprKind::Assign);
        assignment
            .sub_mut(|a| &a.base_)
            .set(|b| &b.location, location);
        assignment.set(|a| &a.op, TokenKind::OP_ASS);
        assignment.set_child(|a| &a.left, Some(left));
        assignment.set_child(|a| &a.right, Some(right));
        let assignment = assignment.publish_derived();
        {
            let soft = SoftSubstitution::new(self);
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_add(1));
            let saved_throwing = self.potentially_throwing_.get();
            let facts = self.with_body_context_if_null(BodyContext::zeroed, || {
                self.typed(Some(assignment.upcast()), scope)
            })?;
            self.potentially_throwing_.set(saved_throwing);
            self.unevaluated_
                .set(self.unevaluated_.get().wrapping_sub(1));
            if facts.is_none() || soft.failed() {
                return Ok(false);
            }
        }
        *nothrow = !cpp_try!(self.may_throw(assignment.upcast(), 0));
        let facts = assignment.get().base_.facts.get().must();
        let function = if facts.flags() & kOperatorCall != 0 {
            facts.entity.get_as::<FunctionEntity>()
        } else {
            None
        };
        *trivial = match function {
            Some(function) => function.trivial.get(),
            None => facts.flags() & kOperatorCall == 0,
        };
        let conversion = assignment
            .get()
            .right
            .get()
            .must()
            .get()
            .facts
            .get()
            .and_then(|facts| facts.conversion.borrow());
        if conversion.is_some_and(|c| !c.constructor.is_null()) {
            *trivial = false;
        }
        Ok(true)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn runtime_type_operand(
        &self,
        operand: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
        for_typeof: bool,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let first = self.deferred_uses_.len();
        let saved = self.deferring_.get();
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_add(1));
        self.deferring_.set(self.unevaluated_.get());
        let facts = self.typed_value(operand, scope)?;
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_sub(1));
        self.deferring_.set(saved);
        let evaluated = facts
            .and_then(|facts| facts.r#type.get())
            .is_some_and(|ty| {
                if for_typeof {
                    ty.layout_flags.c_variably_modified()
                } else {
                    ty.runtime_array()
                }
            });
        if evaluated && self.deferring() {
            return Ok(facts);
        }
        if evaluated {
            self.replay_uses(first)?;
        }
        self.deferred_uses_.truncate(first);
        Ok(facts)
    }
}
