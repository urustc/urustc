#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_expressions.cpp.
//! Original expression dispatch, arithmetic, members, casts and semantic demands.
use super::analyzer_h::{Analyzer, AnalyzerFailure, DeferredUse, DeferredUseKind, Message};
use super::ast_expressions_h::{
    BracedInitList, Expr, ExprKind, KeywordLiteralExpr, MemberExpr, ParenExpr, UnaryExpr,
};
use super::conversions_h::{
    ClassOfRef, ConversionRules, IsComplex, IsFloating, IsIntegralOrUnscopedEnum, IsVoid,
};
use super::entity_records_h::{ClassEntity, EntityKind, EnumEntity, VariableEntity};
use super::expression_facts_h::{
    CArrayPointerExtension, Conversion, ConversionDraft, ConversionForm, ConversionRank,
    DemandList, ExprFacts, LvalueTransform, ValueCategory, kBitField, kIntrinsic, kOverloadSet,
};
use super::function_records_h::{FunctionEntity, IgnoredByOverloadResolution, Intrinsic};
use super::fundamental_type_cpp::FloatingRank as FundamentalFloatingRank;
use super::fundamental_type_h::FundamentalType;
use super::integral_arithmetic_h::{CommonTypeRef, IntegralKind, IntegralKindOf, PromotedTypeRef};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::source_language_h::CEdition;
use super::template_records_h::TemplateRole;
use super::token_kind_h::TokenKind;
use super::type_table_h::TypeTable;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::{Link, SameArenaLink};
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, DraftView, Node, RefNode};
use crate::compat::{BadAlloc, vector};
use std::{cell::Cell, ptr};

pub(super) fn SpecializationType(r#type: &Type) -> bool {
    let bare = r#type.unqualified_type();
    bare.kind == TypeKind::Class
        && bare
            .class_entity()
            .and_then(|cls| cls.templ.get())
            .is_some_and(|templ| templ.role.get() == TemplateRole::Specialization)
}

fn CAssignableRecord(record: &ClassEntity) -> bool {
    if !record.complete.get() {
        return false;
    }
    let mut member = record.members.get();
    while let Some(current) = member {
        let mut ty = current.variable.get().must().r#type.get().must();
        while ty.kind == TypeKind::Array {
            ty = ty.element_type().must();
        }
        if ty.cv & kConst != 0 {
            return false;
        }
        if let Some(nested) = ClassOfRef(ty)
            && !CAssignableRecord(nested)
        {
            return false;
        }
        member = current.next.get();
    }
    true
}

pub(super) fn MayOverload(operand: Node<'_, Expr>) -> bool {
    let Some(facts) = operand.get().facts.get() else {
        return true;
    };
    let Some(ty) = facts.r#type.get() else {
        return true;
    };
    let kind = ty.unqualified_type().kind;
    kind == TypeKind::Class || kind == TypeKind::Enum
}

pub(super) fn IsNullptrType(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    r#type.kind == TypeKind::Fundamental && r#type.fundamental == FundamentalType::NullptrT
}

pub(super) fn IsBoolType(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    r#type.kind == TypeKind::Fundamental && r#type.fundamental == FundamentalType::Bool
}

pub(super) fn IsPointer(r#type: &Type) -> bool {
    r#type.unqualified_type().kind == TypeKind::Pointer
}

pub(super) fn IsMemberPointer(r#type: &Type) -> bool {
    r#type.unqualified_type().kind == TypeKind::MemberPointer
}

pub(super) fn IsComparison(op: TokenKind) -> bool {
    op == TokenKind::OP_EQ
        || op == TokenKind::OP_NE
        || op == TokenKind::OP_LT
        || op == TokenKind::OP_GT
        || op == TokenKind::OP_LE
        || op == TokenKind::OP_GE
}

pub(super) fn WithoutParentheses<'e>(mut expr: Option<Node<'e, Expr>>) -> Option<Node<'e, Expr>> {
    while let Some(node) = expr
        && let Some(paren) = node.downcast::<ParenExpr>()
    {
        expr = Some(paren.get().inner.get());
    }
    expr
}

pub(super) fn HashConversion(c: &ConversionDraft<'_>) -> usize {
    let mut hash = c.form.0 as usize
        | ((c.first.0 as usize) << 4)
        | ((c.second.0 as usize) << 8)
        | ((c.rank.0 as usize) << 12)
        | ((c.qualification as usize) << 16)
        | ((c.initialization as usize) << 17)
        | ((c.rvalue_reference as usize) << 18)
        | ((c.temporary as usize) << 19)
        | ((c.function_lvalue as usize) << 20)
        | ((c.initializer_list as usize) << 21)
        | ((c.ambiguous as usize) << 22);
    hash ^= c
        .target
        .map_or(0, |p| ptr::from_ref(p).addr())
        .wrapping_mul(0x9E3779B97F4A7C15u64 as usize);
    hash ^= c
        .result
        .map_or(0, |p| ptr::from_ref(p).addr())
        .wrapping_mul(0xC2B2AE3D27D4EB4Fu64 as usize);
    hash ^= c
        .constructor
        .map_or(0, |p| p.as_ptr().addr())
        .wrapping_mul(0x165667B19E3779F9u64 as usize);
    hash ^= c
        .argument
        .map_or(0, |p| ptr::from_ref(p).addr())
        .wrapping_mul(0x27D4EB2F165667C5u64 as usize);
    hash ^= c
        .after
        .map_or(0, |p| ptr::from_ref(p).addr())
        .wrapping_mul(0x94D049BB133111EBu64 as usize);
    hash ^ (hash >> 29)
}

fn HashConversionStored(c: &Conversion) -> usize {
    let mut hash = c.form.0 as usize
        | ((c.first.0 as usize) << 4)
        | ((c.second.0 as usize) << 8)
        | ((c.rank.0 as usize) << 12)
        | ((c.qualification as usize) << 16)
        | ((c.initialization as usize) << 17)
        | ((c.rvalue_reference as usize) << 18)
        | ((c.temporary as usize) << 19)
        | ((c.function_lvalue as usize) << 20)
        | ((c.initializer_list as usize) << 21)
        | ((c.ambiguous as usize) << 22);
    hash ^= c
        .target
        .ptr()
        .addr()
        .wrapping_mul(0x9E3779B97F4A7C15u64 as usize);
    hash ^= c
        .result
        .ptr()
        .addr()
        .wrapping_mul(0xC2B2AE3D27D4EB4Fu64 as usize);
    hash ^= c
        .constructor
        .ptr()
        .addr()
        .wrapping_mul(0x165667B19E3779F9u64 as usize);
    hash ^= c
        .argument
        .ptr()
        .addr()
        .wrapping_mul(0x27D4EB2F165667C5u64 as usize);
    hash ^= c
        .after
        .ptr()
        .addr()
        .wrapping_mul(0x94D049BB133111EBu64 as usize);
    hash ^ (hash >> 29)
}

pub(super) fn SameConversion(a: &Conversion, b: &ConversionDraft<'_>) -> bool {
    a.form == b.form
        && a.first == b.first
        && a.second == b.second
        && a.qualification == b.qualification
        && a.rank == b.rank
        && a.initialization == b.initialization
        && a.rvalue_reference == b.rvalue_reference
        && a.temporary == b.temporary
        && a.function_lvalue == b.function_lvalue
        && a.initializer_list == b.initializer_list
        && a.ambiguous == b.ambiguous
        && a.target.ptr() == b.target.map_or(ptr::null(), ptr::from_ref)
        && a.result.ptr() == b.result.map_or(ptr::null(), ptr::from_ref)
        && a.constructor.ptr()
            == b.constructor
                .map_or(ptr::null(), |p| p.as_ptr().cast_const())
        && a.argument.ptr() == b.argument.map_or(ptr::null(), ptr::from_ref)
        && a.after.ptr() == b.after.map_or(ptr::null(), ptr::from_ref)
}

pub(super) fn NamesThis(expr: Node<'_, MemberExpr>) -> bool {
    let mut base = WithoutParentheses(expr.get().base.node());
    if expr.op == TokenKind::OP_DOT {
        let Some(unary) = base.and_then(|node| node.downcast::<UnaryExpr>()) else {
            return false;
        };
        if unary.op != TokenKind::OP_STAR {
            return false;
        }
        base = WithoutParentheses(unary.get().operand.get());
    }
    base.and_then(|node| node.downcast::<KeywordLiteralExpr>())
        .is_some_and(|kw| kw.keyword == TokenKind::KW_THIS)
}

pub(super) fn ParameterObjectType<'g>(
    types: &TypeTable<'g>,
    r#type: &'g Type,
) -> Result<&'g Type, BadAlloc> {
    if r#type.kind == TypeKind::Array {
        return types.pointer(r#type.element_type().must());
    }
    if r#type.kind == TypeKind::Function {
        return types.pointer(r#type);
    }
    Ok(r#type)
}

impl<'a> Analyzer<'a> {
    pub(super) fn decayed(&self, facts: &'a ExprFacts) -> Result<&'a Type, BadAlloc> {
        let r#type = facts.r#type.get().must();
        if r#type.kind == TypeKind::Array {
            return if self.conversions().array_decays(facts.category()) {
                self.types_.pointer(r#type.element_type().must())
            } else {
                Ok(r#type)
            };
        }
        if r#type.kind == TypeKind::Function {
            return self.types_.pointer(r#type);
        }
        Ok(r#type.unqualified_type())
    }

    pub(super) fn promoted(&self, r#type: &'a Type) -> &'a Type {
        if self
            .types_
            .fundamental_ref(FundamentalType::StorageHalf)
            .is_some_and(|half| ptr::eq(r#type.unqualified_type(), half))
        {
            return self.types_.fundamental_ref(FundamentalType::Float).must();
        }
        if IsIntegralOrUnscopedEnum(r#type) {
            PromotedTypeRef(self.types_, r#type)
        } else {
            r#type.unqualified_type()
        }
    }

    pub(super) fn field_promoted(&self, facts: &'a ExprFacts, r#type: &'a Type) -> &'a Type {
        if facts.flags() & kBitField == 0 {
            return r#type;
        }
        let Some(variable) = facts.entity.get_as::<VariableEntity>() else {
            return r#type;
        };
        let Some(member) = variable.data_member.get() else {
            return r#type;
        };
        let mut kind = IntegralKind::new(0, false, false, false);
        if !member.bit_field.get()
            || r#type.unqualified_type().kind != TypeKind::Fundamental
            || !IntegralKindOf(r#type.unqualified_type(), &mut kind)
        {
            return r#type;
        }
        let width = member.width.get().min(u64::from(kind.bits));
        if width < 32 || (width == 32 && kind.is_signed) {
            return self.types_.fundamental_ref(FundamentalType::Int).must();
        }
        if width == 32 {
            self.types_
                .fundamental_ref(FundamentalType::UnsignedInt)
                .must()
        } else {
            r#type
        }
    }

    #[inline(never)]
    pub(super) fn usual_arithmetic(
        &self,
        mut a: &'a Type,
        mut b: &'a Type,
    ) -> Result<&'a Type, BadAlloc> {
        if IsComplex(a) || IsComplex(b) {
            let element = crate::compat::cpp_try!(self.usual_arithmetic(
                if IsComplex(a) {
                    a.unqualified_type().element_type().must()
                } else {
                    a
                },
                if IsComplex(b) {
                    b.unqualified_type().element_type().must()
                } else {
                    b
                },
            ));
            return self.types_.complex(element);
        }
        if self
            .types_
            .fundamental_ref(FundamentalType::StorageHalf)
            .is_some_and(|half| ptr::eq(a.unqualified_type(), half))
        {
            a = self.types_.fundamental_ref(FundamentalType::Float).must();
        }
        if self
            .types_
            .fundamental_ref(FundamentalType::StorageHalf)
            .is_some_and(|half| ptr::eq(b.unqualified_type(), half))
        {
            b = self.types_.fundamental_ref(FundamentalType::Float).must();
        }
        let rank_a = if IsFloating(a) {
            FundamentalFloatingRank(a.unqualified_type().fundamental)
        } else {
            0
        };
        let rank_b = if IsFloating(b) {
            FundamentalFloatingRank(b.unqualified_type().fundamental)
        } else {
            0
        };
        if rank_a != 0 || rank_b != 0 {
            if rank_a != rank_b {
                return Ok(if rank_a > rank_b {
                    a.unqualified_type()
                } else {
                    b.unqualified_type()
                });
            }
            let kind = a.unqualified_type().fundamental;
            let standard = kind == FundamentalType::Float
                || kind == FundamentalType::Double
                || kind == FundamentalType::LongDouble;
            return Ok(if standard {
                b.unqualified_type()
            } else {
                a.unqualified_type()
            });
        }
        let pa = self.promoted(a);
        let pb = self.promoted(b);
        Ok(CommonTypeRef(self.types_, pa, pb))
    }

    pub(super) fn modifiable_lvalue(&self, facts: &'a ExprFacts) -> bool {
        if facts.category() != ValueCategory::LValue {
            return false;
        }
        let Some(r#type) = facts.r#type.get() else {
            return false;
        };
        if r#type.kind == TypeKind::Array || r#type.kind == TypeKind::Function {
            return false;
        }
        if r#type.cv & kConst != 0 {
            return false;
        }
        if self.c_source_.get()
            && let Some(record) = ClassOfRef(r#type)
        {
            return CAssignableRecord(record);
        }
        !IsVoid(r#type)
    }

    pub(super) fn record_conversion(
        &self,
        facts: &'a ExprFacts,
        conversion: &ConversionDraft<'a>,
    ) -> Result<&'a Conversion, BadAlloc> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .conversions
                .set(self.graph_.conversions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .conversions
                .update(|mut counter| *counter.pre_increment());
        }
        let stored = crate::compat::cpp_try!(self.intern_conversion(conversion));
        self.arena_
            .own_ref(facts)
            .set_identity_link(|f| &f.conversion, Some(stored));
        Ok(stored)
    }

    #[inline(never)]
    pub(super) fn intern_conversion(
        &self,
        conversion: &ConversionDraft<'a>,
    ) -> Result<&'a Conversion, BadAlloc> {
        if self.conversion_count_.get().wrapping_add(1).wrapping_mul(2)
            > self.conversion_slots_.len()
        {
            std::hint::cold_path();
            let mut old = Vec::new();
            self.conversion_slots_.swap(&mut old);
            let mut grown = Vec::new();
            crate::compat::cpp_try!(vector::assign(
                &mut grown,
                if old.is_empty() {
                    256
                } else {
                    old.len().wrapping_mul(2)
                },
                None,
            ));
            let mask = grown.len() - 1;
            for entry in old {
                let Some(entry) = entry else {
                    continue;
                };
                let mut index = HashConversionStored(entry) & mask;
                while grown[index].is_some() {
                    index = index.wrapping_add(1) & mask;
                }
                grown[index] = Some(entry);
            }
            self.conversion_slots_.swap(&mut grown);
        }
        let mask = self.conversion_slots_.len() - 1;
        let mut index = HashConversion(conversion) & mask;
        while let Some(entry) = self.conversion_slots_.at(index) {
            if SameConversion(entry, conversion) {
                return Ok(entry);
            }
            index = index.wrapping_add(1) & mask;
        }
        let stored =
            crate::compat::cpp_try!(Conversion::alloc_in(self.arena_, conversion)).as_ref();
        self.conversion_slots_.set_at(index, Some(stored));
        self.conversion_count_
            .set(self.conversion_count_.get().wrapping_add(1));
        Ok(stored)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn naming_class(
        &self,
        home: &'a ClassEntity,
        mut scope: Option<&'a super::semantic_graph_h::Scope>,
    ) -> Result<&'a ClassEntity, super::analyzer_h::AnalyzerFailure> {
        while let Some(cur) = scope {
            if cur.kind != super::semantic_graph_h::ScopeKind::Class {
                scope = cur.parent.get();
                continue;
            }
            let Some(cls) = cur.entity.get_as::<ClassEntity>() else {
                scope = cur.parent.get();
                continue;
            };
            if ptr::eq(cls, home)
                || crate::compat::cpp_try!(self.conversions().is_base_of(Some(home), Some(cls)))
            {
                return Ok(cls);
            }
            scope = cur.parent.get();
        }
        Ok(home)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn check_not_deleted(
        &self,
        function: &super::function_records_h::FunctionEntity,
        location: u32,
    ) -> Result<bool, super::analyzer_h::AnalyzerFailure> {
        // Test deletion first; soft substitution records the selected failure.
        if function.deleted.get() {
            return Self::substitution_error(
                self,
                location,
                super::analyzer_h::Message::new(c"use of a deleted function"),
                false,
            );
        }
        if function.unavailable().get() {
            return Self::substitution_error(
                self,
                location,
                super::analyzer_h::Message::new(c"use of an unavailable function"),
                false,
            );
        }
        Ok(true)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn typed_value(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let Some(expr) = expr else {
            return Ok(None);
        };
        let Some(facts) = crate::compat::cpp_try!(self.typed(Some(expr), scope)) else {
            return Ok(None);
        };
        Ok(if crate::compat::cpp_try!(self.check_resolved(expr)) {
            Some(facts)
        } else {
            None
        })
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn convert_node(
        &self,
        expr: Node<'a, Expr>,
        target: &'a Type,
        direct: bool,
        operand: bool,
    ) -> Result<Option<&'a Conversion>, AnalyzerFailure> {
        let facts = expr.get().facts.get().must();
        if facts.flags() & kOverloadSet != 0 {
            let Some(function) = crate::compat::cpp_try!(self.select_overloaded(
                facts,
                target,
                expr.location,
                false,
            )) else {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(c"no overloaded function matches the target type"),
                    false,
                ));
                return Ok(None);
            };
            crate::compat::cpp_try!(self.resolve_overloaded(expr, function));
            if self.failed() {
                return Ok(None);
            }
        }
        if Self::NonstaticMemberName(Some(facts)) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.location,
                Message::new(c"a member function must be called"),
                false,
            ));
            return Ok(None);
        }
        let mut conversion = ConversionDraft::zeroed();
        self.conversions().set_arithmetic_operand(operand);
        let facts_type = facts.r#type.get().must();
        let mut converts = !IsVoid(facts_type)
            && crate::compat::cpp_try!(self.conversions().implicit(
                &Self::operand_of(facts),
                target,
                direct,
                &mut conversion,
            ));
        if !converts
            && self.c_source_.get()
            && (IsPointer(target) || IsNullptrType(target))
            && self.note_c_null_constant(expr)?
        {
            converts = self.conversions().implicit(
                &Self::operand_of(facts),
                target,
                direct,
                &mut conversion,
            )?;
        }
        self.conversions().set_arithmetic_operand(false);
        if !converts
            && (IsVoid(facts_type)
                || operand
                || !crate::compat::cpp_try!(self.lanewise_result(facts, target, &mut conversion)))
            && (IsVoid(facts_type)
                || operand
                || !crate::compat::cpp_try!(self.user_conversion(
                    DraftView::from_ref(facts),
                    target,
                    &mut conversion,
                    direct,
                )))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.location,
                Message::new(c"invalid implicit conversion"),
                false,
            ));
            return Ok(None);
        }
        self.finish_conversion(expr, &mut conversion, operand)
    }

    pub(super) fn lanewise_result(
        &self,
        facts: &'a ExprFacts,
        target: &'a Type,
        conversion: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts_type = facts.r#type.get().must();
        if facts.flags() & kIntrinsic == 0
            || facts.value() & 0xff != u64::from(Intrinsic::VectorLanewise.0)
            || !crate::compat::cpp_try!(self.integer_register(facts_type, 16))
            || !crate::compat::cpp_try!(self.integer_register(target, 16))
            || !crate::compat::cpp_try!(self.conversions().implicit(
                &Self::operand_of(facts),
                facts_type,
                false,
                conversion,
            ))
        {
            return Ok(false);
        }
        conversion.target = Some(target);
        conversion.result = Some(target);
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn finish_conversion(
        &self,
        expr: Node<'a, Expr>,
        conversion: &mut ConversionDraft<'a>,
        operand: bool,
    ) -> Result<Option<&'a Conversion>, AnalyzerFailure> {
        let facts = expr.get().facts.get().must();
        let extension = conversion.c_array_extension;
        if extension != CArrayPointerExtension::None {
            if !Self::check_c_array_pointer_extension(self, extension, expr.location)? {
                return Ok(None);
            }
            conversion.c_array_extension = CArrayPointerExtension::None;
        }
        conversion.initialization = !operand;
        if conversion.form == ConversionForm::Reference
            && facts.flags() & kBitField != 0
            && !conversion.temporary
            && !conversion.rvalue_reference
            && conversion.constructor.is_none()
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.location,
                Message::new(c"a non-const reference bound to a bit-field"),
                false,
            ));
            return Ok(None);
        }
        let potential = facts.potential_result();
        if potential {
            crate::compat::cpp_try!(self.potential_use(expr, Some(conversion), false));
        }
        if conversion.constructor.is_some() {
            crate::compat::cpp_try!(self.apply_user_conversion(
                DraftView::from_ref(facts),
                conversion,
                expr.location,
            ));
            if conversion.constructor.must().is_consteval().get() {
                crate::compat::cpp_try!(self.check_immediate_conversion(expr, conversion));
            }
        }
        crate::compat::cpp_try!(self.check_conversion_access(
            DraftView::from_ref(facts),
            conversion,
            expr.location,
            true,
        ));
        crate::compat::cpp_try!(self.check_binding_temporary(
            Some(facts),
            conversion,
            expr.location,
        ));
        if !potential {
            crate::compat::cpp_try!(self.odr_use_constants(expr, Some(conversion)));
        }
        Ok(Some(crate::compat::cpp_try!(
            self.record_conversion(facts, conversion)
        )))
    }

    pub(super) fn check_resolved(&self, expr: Node<'a, Expr>) -> Result<bool, AnalyzerFailure> {
        let facts = expr.get().facts.get().must();
        if facts.flags() & kOverloadSet != 0 {
            if crate::compat::cpp_try!(self.resolve_lone_function(expr)) {
                return Ok(!self.failed());
            }
            return Self::substitution_error(
                self,
                expr.location,
                Message::new(c"overloaded function name without a target type"),
                false,
            );
        }
        if Self::NonstaticMemberName(Some(facts)) {
            return Self::substitution_error(
                self,
                expr.location,
                Message::new(c"a member function must be called"),
                false,
            );
        }
        Ok(true)
    }

    pub(super) fn resolve_lone_function(
        &self,
        expr: Node<'a, Expr>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = expr.get().facts.get().must();
        if facts.flags() & kOverloadSet == 0 {
            return Ok(false);
        }
        let Some(functions) = facts.functions() else {
            return Ok(false);
        };
        if !functions.next.is_null() {
            return Ok(false);
        }
        let function = functions
            .binding
            .get()
            .must()
            .entity
            .handle()
            .must()
            .cast::<FunctionEntity>();
        if function.templated.get() {
            return Ok(false);
        }
        if self.require_deduced(function.get(), expr.location)? {
            self.resolve_overloaded(expr, function)?;
        }
        Ok(true)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn implicit_object(
        &self,
        mut home: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let mut current = self
            .body_this_type()
            .and_then(|this_type| this_type.element_type())
            .and_then(|ty| ty.unqualified_type().class_entity());
        while home.anonymous.get()
            && let Some(owner) = home.base.owner.get()
            && owner.kind == ScopeKind::Class
        {
            home = owner.entity.get_as::<ClassEntity>().must();
        }
        while let Some(curr) = current
            && curr.anonymous.get()
            && let Some(owner) = curr.base.owner.get()
            && owner.kind == ScopeKind::Class
        {
            current = owner.entity.get_as::<ClassEntity>();
        }
        let Some(current) = current else {
            return Ok(false);
        };
        Ok(ptr::eq(home, current)
            || crate::compat::cpp_try!(self.conversions().is_base_of(Some(home), Some(current))))
    }
}

impl<'a> Analyzer<'a> {
    #[inline(always)]
    pub(super) fn new_facts_node(
        &self,
        expr: Node<'a, Expr>,
        ty: Option<&'a Type>,
        category: ValueCategory,
    ) -> Result<ArenaNode<'a, ExprFacts>, AnalyzerFailure> {
        self.new_facts(expr, ty, category)
    }

    #[inline(never)]
    fn new_facts(
        &self,
        expr: Node<'a, Expr>,
        ty: Option<&'a Type>,
        category: ValueCategory,
    ) -> Result<ArenaNode<'a, ExprFacts>, AnalyzerFailure> {
        let facts = crate::compat::cpp_try!(self.arena_.alloc_zeroed_node::<ExprFacts>());
        facts.set_link_ref(|f| &f.r#type, ty.map(|ty| ty.canonical.get()));
        facts.as_ref().set_category(category);
        self.arena_
            .set_ast_link(expr, |e| &e.facts, Some(facts.as_ref()));
        if category == ValueCategory::PRValue
            && let Some(ty) = ty
            && let Some(cls) = ty.unqualified_type().class_entity()
            && !cls.templ.is_null()
            && self
                .decltype_call_
                .get()
                .is_none_or(|call| !ptr::eq(expr.as_ptr(), call.as_ptr()))
        {
            crate::compat::cpp_try!(self.require_complete(Some(cls)));
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .expressions
                .set(self.graph_.expressions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .expressions
                .update(|mut counter| *counter.pre_increment());
        }
        Ok(facts)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn require_function_definition(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<(), AnalyzerFailure> {
        if !self.default_argument_demand_.is_null()
            && crate::compat::cpp_try!(self.defer_default_function(function, true))
        {
            return Ok(());
        }
        function.definition_demanded.set(true);
        let node = self.function_node(function);
        crate::compat::cpp_try!(self.demanded_definitions_.push(node));
        Ok(())
    }

    pub(super) fn require_function_definition_node(
        &self,
        function_node: ArenaNode<'a, FunctionEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let function = function_node.as_ref();
        if !self.default_argument_demand_.is_null()
            && crate::compat::cpp_try!(self.defer_default_function(function, true))
        {
            return Ok(());
        }
        function.definition_demanded.set(true);
        crate::compat::cpp_try!(self.demanded_definitions_.push(function_node));
        Ok(())
    }

    #[inline(always)]
    pub(super) fn odr_use_ref(
        &self,
        function: &'a FunctionEntity,
        call: bool,
        designation: Option<Node<'a, Expr>>,
    ) -> Result<(), AnalyzerFailure> {
        self.odr_use(function, None, call, designation)
    }

    #[inline(always)]
    pub(super) fn odr_use_node(
        &self,
        function_node: ArenaNode<'a, FunctionEntity>,
        call: bool,
        designation: Option<Node<'a, Expr>>,
    ) -> Result<(), AnalyzerFailure> {
        self.odr_use(
            function_node.as_ref(),
            Some(function_node),
            call,
            designation,
        )
    }

    #[inline(never)]
    pub(super) fn odr_use(
        &self,
        function: &'a FunctionEntity,
        function_node: Option<ArenaNode<'a, FunctionEntity>>,
        call: bool,
        designation: Option<Node<'a, Expr>>,
    ) -> Result<(), AnalyzerFailure> {
        if self.unevaluated_.get() != 0 {
            if self.deferring() {
                crate::compat::cpp_try!(Self::defer_use(
                    self,
                    DeferredUse {
                        kind: DeferredUseKind::Function,
                        call,
                        expr: designation,
                        facts: None,
                        entity: None,
                        function: Some(function),
                        function_node,
                        scope: None,
                        message: None,
                        location: 0,
                    },
                ));
            }
            return Ok(());
        }
        if function.is_consteval().get() {
            if !call && !self.immediate_context() {
                if let Some(designation) = designation {
                    crate::compat::cpp_try!(self.note_immediate_name(designation));
                } else if !function.constructor.get() {
                    return Err(Self::error(
                        self,
                        0,
                        Message::new(
                            c"an immediate function named outside an immediate invocation",
                        ),
                    ));
                }
            }
            if function.instantiated.get() && !function.definition_demanded.get() && self.semantic()
            {
                if let Some(node) = function_node {
                    crate::compat::cpp_try!(self.require_function_definition_node(node));
                } else {
                    crate::compat::cpp_try!(self.require_function_definition(function));
                }
            }
            return Ok(());
        }
        if !self.default_argument_demand_.is_null()
            && crate::compat::cpp_try!(self.defer_default_function(function, call))
        {
            return Ok(());
        }
        if function.temporary_reference_initializer.get() {
            return Err(Self::error(
                self,
                0,
                Message::new(
                    c"an odr-used constructor binds a reference subobject to a temporary (CWG1696)",
                ),
            ));
        }
        if function.noexcept_pending.get() {
            crate::compat::cpp_try!(self.function_nothrow(function));
        }
        if function.instantiated.get() && !function.definition_demanded.get() && self.semantic() {
            if let Some(node) = function_node {
                crate::compat::cpp_try!(self.require_function_definition_node(node));
            } else {
                crate::compat::cpp_try!(self.require_function_definition(function));
            }
        }
        if let Some(initializing) = self.initializing_.get()
            && function.constructor.get()
            && !function.trivial.get()
            && self.body_field(|body| &body.function).flatten().is_none()
        {
            crate::compat::cpp_try!(
                self.graph_
                    .note_initializer_constructor(initializing.as_ptr(), function)
            );
        }
        if function.demand_mark.get() == self.current_epoch_.get() {
            let existing = function.demand_node.get().must();
            existing.call.set(existing.call.get() || call);
            return Ok(());
        }
        function.demand_mark.set(self.current_epoch_.get());
        let node = crate::compat::cpp_try!(self.arena_.alloc_node(DemandList {
            function: Link::null(),
            call: Cell::new(call),
            next: SameArenaLink::null(),
        }));
        node.set_link_ref(|d| &d.function, Some(function));
        if let Some(function_node) = function_node {
            function_node.set_link(|f| &f.demand_node, Some(node));
        } else {
            self.arena_
                .own_ref(function)
                .set_link(|f| &f.demand_node, Some(node));
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .demands
                .set(self.graph_.demands.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .demands
                .update(|mut counter| *counter.pre_increment());
        }
        if let Some(demanding) = self.demanding_.get() {
            if let Some(last) = demanding.get_same_link(|f| &f.last_demand) {
                last.set_same_link(|d| &d.next, Some(node));
            } else {
                demanding.set_link(|f| &f.demands, Some(node));
            }
            demanding.set_same_link(|f| &f.last_demand, Some(node));
        } else {
            self.graph_.append_root_demand(node);
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn select_overloaded(
        &self,
        facts: &'a ExprFacts,
        target: &'a Type,
        location: u32,
        explicit_cast: bool,
    ) -> Result<Option<GraphRef<'a, FunctionEntity>>, AnalyzerFailure> {
        use super::analysis_records_h::Ordering;
        let target = target.referee().unwrap_or(target).unqualified_type();
        let mut wanted: Option<&'a Type> = None;
        let mut owner: Option<&'a Type> = None;
        if target.kind == TypeKind::Pointer
            && target.element_type().must().kind == TypeKind::Function
        {
            wanted = target.element_type();
        } else if target.kind == TypeKind::Function {
            wanted = Some(target);
        } else if target.kind == TypeKind::MemberPointer
            && target.element_type().must().kind == TypeKind::Function
        {
            wanted = target.element_type();
            owner = target.owner_type();
        }
        let Some(wanted) = wanted else {
            return Ok(None);
        };
        let mut found: Option<GraphRef<'a, FunctionEntity>> = None;
        let mut found_template = false;
        let mut node = facts.functions();
        while let Some(candidate) = node {
            let binding = candidate.binding.get().must();
            let function = binding.entity.handle().must().cast::<FunctionEntity>();
            let func_ref = function.get();
            let nonstatic_member = func_ref.member.get() && !func_ref.is_static.get();
            if nonstatic_member != owner.is_some() {
                node = candidate.next.get();
                continue;
            }
            let owner_mismatch = if let Some(owner) = owner {
                let func_owner_ty = func_ref
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must();
                !ptr::eq(func_owner_ty, owner)
                    && !crate::compat::cpp_try!(
                        self.conversions()
                            .is_base_of(ClassOfRef(func_owner_ty), ClassOfRef(owner))
                    )
                    && (!explicit_cast
                        || !crate::compat::cpp_try!(
                            self.conversions()
                                .is_base_of(ClassOfRef(owner), ClassOfRef(func_owner_ty))
                        ))
            } else {
                false
            };
            if owner_mismatch || IgnoredByOverloadResolution(func_ref) {
                node = candidate.next.get();
                continue;
            }
            if func_ref.templated.get()
                || binding
                    .r#type
                    .get()
                    .is_some_and(|ty| ty.kind == TypeKind::Pack)
            {
                found_template = true;
                node = candidate.next.get();
                continue;
            }
            let ty = func_ref.base.r#type.get().must();
            if !ptr::eq(ty.canonical_type(), wanted.canonical_type())
                && !(self.c_source_.get()
                    && crate::compat::cpp_try!(
                        self.conversions().c_function_compatible(ty, wanted)
                    ))
            {
                node = candidate.next.get();
                continue;
            }
            if found.is_some_and(|prev| !ptr::eq(prev.get(), func_ref)) {
                return Ok(None);
            }
            found = Some(function);
            node = candidate.next.get();
        }
        if found.is_some() || !found_template {
            return Ok(found);
        }
        let base = self.selected_specializations_.len();
        let mut node = facts.functions();
        while let Some(candidate) = node {
            let binding = candidate.binding.get().must();
            let mut primary = binding.entity.get_as::<FunctionEntity>().must();
            if !primary.templated.get()
                && let Some(prim) = primary.primary.get()
                && binding
                    .r#type
                    .get()
                    .is_some_and(|ty| ty.kind == TypeKind::Pack)
            {
                primary = prim;
            }
            if !primary.templated.get()
                || (primary.member.get() && !primary.is_static.get()) != owner.is_some()
            {
                node = candidate.next.get();
                continue;
            }
            let given = binding.r#type.get().filter(|ty| ty.kind == TypeKind::Pack);
            let Some(function) = crate::compat::cpp_try!(self.deduce_for_target(
                self.function_node(primary),
                wanted.canonical_type(),
                given,
                location,
            )) else {
                node = candidate.next.get();
                continue;
            };
            if !ptr::eq(
                function.base.r#type.get().must().canonical_type(),
                wanted.canonical_type(),
            ) {
                node = candidate.next.get();
                continue;
            }
            let mut known = false;
            let mut i = base;
            while i < self.selected_specializations_.len() && !known {
                known = ptr::eq(
                    self.selected_specializations_.at(i).as_ref(),
                    function.as_ref(),
                );
                i = i.wrapping_add(1);
            }
            if !known {
                crate::compat::cpp_try!(self.selected_specializations_.push(function));
            }
            node = candidate.next.get();
        }
        let count = wanted.param_count();
        let form = Ordering::FunctionType;
        let mut i = base;
        while i < self.selected_specializations_.len() {
            let function = self.selected_specializations_.at(i);
            let better = match found {
                None => true,
                Some(prev) => {
                    let func_primary = function.as_ref().primary.get().must();
                    let prev_primary = prev.get().primary.get().must();
                    crate::compat::cpp_try!(self.at_least_as_specialized(
                        func_primary,
                        prev_primary,
                        count,
                        form,
                    )) && !crate::compat::cpp_try!(self.at_least_as_specialized(
                        prev_primary,
                        func_primary,
                        count,
                        form,
                    ))
                }
            };
            if better {
                found = Some(function.as_graph_ref());
            }
            i = i.wrapping_add(1);
        }
        let mut i = base;
        while i < self.selected_specializations_.len()
            && let Some(chosen) = found
        {
            let other = self.selected_specializations_.at(i);
            if !ptr::eq(other.as_ref(), chosen.get()) {
                let chosen_primary = chosen.get().primary.get().must();
                let other_primary = other.as_ref().primary.get().must();
                if !crate::compat::cpp_try!(self.at_least_as_specialized(
                    chosen_primary,
                    other_primary,
                    count,
                    form,
                )) || crate::compat::cpp_try!(self.at_least_as_specialized(
                    other_primary,
                    chosen_primary,
                    count,
                    form,
                )) {
                    found = None;
                }
            }
            i = i.wrapping_add(1);
        }
        self.selected_specializations_.truncate(base);
        Ok(found)
    }

    #[inline(never)]
    pub(super) fn resolve_overloaded(
        &self,
        expr: Node<'a, Expr>,
        function: GraphRef<'a, FunctionEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let func_ref = function.get();
        crate::compat::cpp_try!(self.check_not_deleted(func_ref, expr.location));
        let facts = expr.get().facts.get().must();
        let facts_slot = self.arena_.own_ref(facts);
        let bare = WithoutParentheses(Some(expr)).must();
        let func_ty = func_ref.base.r#type.get().must().canonical_type();
        if let Some(unary) = bare.downcast::<UnaryExpr>() {
            let inner = unary.get().operand.get().must().get().facts.get().must();
            let inner_slot = self.arena_.own_ref(inner);
            inner_slot.set_link_ref(|f| &f.r#type, Some(func_ty));
            inner_slot.set_link_graph(|f| &f.entity, Some(function.upcast()));
            inner.set_flags(inner.flags() & !kOverloadSet);
            let member = func_ref.member.get() && !func_ref.is_static.get();
            let resolved_ty = if member {
                crate::compat::cpp_try!(
                    self.types_.member_pointer(
                        func_ref
                            .base
                            .owner
                            .get()
                            .must()
                            .entity
                            .get()
                            .must()
                            .r#type
                            .get()
                            .must(),
                        func_ty,
                    )
                )
            } else {
                crate::compat::cpp_try!(self.types_.pointer(func_ty))
            };
            facts_slot.set_link_ref(|f| &f.r#type, Some(resolved_ty));
            let named = self.member_address_index_.find(unary.as_ptr().cast());
            if named != PointerMap::kMissing {
                let address = self.member_addresses_.at(named as usize);
                crate::compat::cpp_try!(Self::check_function_access(
                    self,
                    Some(func_ref),
                    address.functions.or_else(|| facts.functions()),
                    address.naming,
                    address.naming,
                    address.scope,
                    expr.location,
                ));
            }
        } else {
            facts_slot.set_link_ref(|f| &f.r#type, Some(func_ty));
            if func_ref.is_static.get() {
                facts.set_category(ValueCategory::LValue);
            }
        }
        facts_slot.set_link_graph(|f| &f.entity, Some(function.upcast()));
        facts.set_flags(facts.flags() & !kOverloadSet);
        if let Some(node) = self
            .last_callee_function_
            .get()
            .filter(|n| ptr::eq(n.as_ref(), func_ref))
        {
            self.odr_use_node(node, false, Some(expr))
        } else {
            self.odr_use_ref(func_ref, false, Some(expr))
        }
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn this_expression(
        &self,
        location: u32,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let Some(in_lambda) = self
            .with_body_ref(|body| body.this_type.is_some().then_some(body.lambda.is_some()))
            .flatten()
        else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"`this` outside a non-static member function"),
            ));
        };
        if in_lambda {
            crate::compat::cpp_try!(self.capture_this(location));
        }
        let facts = crate::compat::cpp_try!(self.arena_.alloc_zeroed_node::<ExprFacts>());
        facts.set_link_ref(|f| &f.r#type, self.body_this_type());
        facts.as_ref().set_category(ValueCategory::PRValue);
        Ok(Some(facts.as_ref()))
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn braced_list(
        &self,
        list: Node<'a, BracedInitList>,
        target: Option<&'a Type>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let mut target = target.must();
        self.empty_list_epoch_
            .set(self.empty_list_epoch_.get().wrapping_add(1));
        let mut next = 0;
        let mut count = 0u64;
        while !self.failed()
            && next < list.elements.len()
            && (!target.has_array_bound() || count < target.bound)
        {
            crate::compat::cpp_try!(self.aggregate_element(
                Some(list),
                &mut next,
                target.element_type().must(),
                Some(scope),
                true,
            ));
            count = count.wrapping_add(1);
        }
        if !self.failed() && target.has_array_bound() && count < target.bound {
            crate::compat::cpp_try!(self.aggregate_element(
                Some(list),
                &mut next,
                target.element_type().must(),
                Some(scope),
                true,
            ));
        }
        if self.failed() {
            return Ok(None);
        }
        if next < list.elements.len() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                list.base_.location,
                Message::new(c"too many initializers for the array"),
                false,
            ));
            return Ok(None);
        }
        if !target.has_array_bound() && count != 0 {
            target = crate::compat::cpp_try!(self.types_.array(
                target.element_type().must(),
                count,
                None,
            ));
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            list.upcast(),
            Some(target),
            ValueCategory::LValue,
        ));
        Ok(Some(facts.as_ref()))
    }
}

use super::ast_names_h::Name;
use super::entity_records_h::EnumeratorEntity;
use super::expression_facts_h::{
    kAnonymousMember, kBoundMember, kFolded, kImplicitThis, kStaticConstant,
};
use super::function_records_h::BuiltinFunction;
use super::lookup_h::LookupResult;
use super::semantic_graph_h::{Binding, BindingKind, FunctionList};

#[derive(Clone, Copy)]
pub(super) struct ObjectView<'a> {
    pub(super) ty: &'a Type,
    pub(super) category: ValueCategory,
    pub(super) potential_result: bool,
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn static_constant(
        &self,
        facts: ArenaNode<'a, ExprFacts>,
        variable: GraphRef<'a, VariableEntity>,
    ) -> Result<(), AnalyzerFailure> {
        use super::entity_records_h::ConstantState;
        let var_ref = variable.get();
        let var_type = var_ref.base.r#type.get().must();
        if var_ref.constant.get() == ConstantState::Unknown
            && !var_ref.templ.is_null()
            && IsIntegralOrUnscopedEnum(var_type)
            && var_type.cv & kConst != 0
        {
            crate::compat::cpp_try!(self.instantiate_variable(var_ref));
        } else if !var_ref.templ.is_null()
            && var_type.kind == TypeKind::Array
            && !var_type.has_array_bound()
            && var_type.owner.is_null()
            && self.template_depth_.get() == 0
            && crate::compat::cpp_try!(self.instantiate_variable(var_ref))
        {
            facts.set_link_ref(|f| &f.r#type, var_ref.base.r#type.get());
        }
        if self.template_arguments_.get() == 0 && !var_ref.templ.is_null() {
            crate::compat::cpp_try!(self.demand_variable(variable));
        }
        if !var_ref.defined.get()
            && var_ref.is_constexpr.get()
            && var_ref.constant.get() == ConstantState::Object
        {
            facts.as_ref().set_potential_result(true);
        }
        if var_ref.constant.get() != ConstantState::Value
            || var_ref.base.r#type.get().must().is_reference()
        {
            return Ok(());
        }
        facts.as_ref().or_flags(kStaticConstant);
        facts.as_ref().set_value(var_ref.value.get().bits);
        Ok(())
    }

    pub(super) fn member_of_object(
        &self,
        expr: Node<'a, Expr>,
        object: ObjectView<'a>,
        member_node: ArenaNode<'a, Binding>,
        functions: Option<ArenaNode<'a, FunctionList>>,
        implicit_this: bool,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let member = member_node.as_ref();
        let implicit = if implicit_this { kImplicitThis } else { 0 };
        match member.kind {
            BindingKind::Variable => {
                let variable = member.entity.handle().must().cast::<VariableEntity>();
                let var_ref = variable.get();
                let mut ty = var_ref.base.r#type.get().must();
                if !var_ref.member.get() {
                    let facts = crate::compat::cpp_try!(self.new_facts_node(
                        expr,
                        Some(ty.referee().unwrap_or(ty)),
                        ValueCategory::LValue,
                    ));
                    facts.set_link_graph(|f| &f.entity, Some(variable.upcast()));
                    facts.as_ref().or_flags(implicit);
                    crate::compat::cpp_try!(self.static_constant(facts, variable));
                    return Ok(Some(facts.as_ref()));
                }
                let mut category = if object.category == ValueCategory::LValue {
                    ValueCategory::LValue
                } else {
                    ValueCategory::XValue
                };
                if let Some(referee) = ty.referee() {
                    ty = referee;
                    category = ValueCategory::LValue;
                } else {
                    ty = crate::compat::cpp_try!(self.types_.qualified(
                        ty,
                        object.ty.cv
                            & if var_ref.is_mutable.get() {
                                !kConst
                            } else {
                                0xff
                            },
                    ));
                }
                let facts = crate::compat::cpp_try!(self.new_facts_node(expr, Some(ty), category));
                facts.set_link_graph(|f| &f.entity, Some(variable.upcast()));
                facts.as_ref().or_flags(
                    implicit
                        | if var_ref.bit_field.get() {
                            kBitField
                        } else {
                            0
                        },
                );
                facts.as_ref().set_potential_result(object.potential_result);
                Ok(Some(facts.as_ref()))
            }
            BindingKind::Function => {
                let func_node = member_node
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                let func_ref = func_node.as_ref();
                let several =
                    functions.is_some_and(|list| !list.next.is_null()) || func_ref.templated.get();
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    expr,
                    if several {
                        None
                    } else {
                        Some(func_ref.base.r#type.get().must().canonical_type())
                    },
                    if func_ref.is_static.get() && !several {
                        ValueCategory::LValue
                    } else {
                        ValueCategory::PRValue
                    },
                ));
                facts.set_link(|f| &f.entity, Some(func_node.upcast()));
                facts.set_tagged_p0(|f| &f.data, functions.map(ArenaNode::as_ref));
                self.last_functions_.set(functions);
                self.last_callee_function_.set(Some(func_node));
                facts.as_ref().or_flags(implicit | kBoundMember);
                if several {
                    facts.as_ref().or_flags(kOverloadSet);
                }
                Ok(Some(facts.as_ref()))
            }
            BindingKind::Enumerator => {
                let enumerator = member.entity.handle().must().cast::<EnumeratorEntity>();
                let enum_ref = enumerator.get();
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    expr,
                    enum_ref.value.get().r#type,
                    ValueCategory::PRValue,
                ));
                facts.set_link_graph(|f| &f.entity, Some(enumerator.upcast()));
                facts.as_ref().or_flags(kFolded);
                facts.as_ref().set_value(enum_ref.value.get().bits);
                Ok(Some(facts.as_ref()))
            }
            _ => {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(c"member name does not denote a data member or member function"),
                    false,
                ));
                Ok(None)
            }
        }
    }
}

use super::ast_expressions_h::BinaryExpr;
use super::conversions_h::{IsArithmetic, IsArithmeticPointer, IsObjectPointer};
use super::expression_facts_h::kDependentUse;
use super::fundamental_type_cpp::FundamentalTypeSize;
use super::integral_arithmetic_h::{IsIntegralType, IsScopedEnumeration};
use super::semantic_types_h::Constant;

use crate::compat::long_double::LongDouble;

use super::ast_expressions_h::SubscriptExpr;
use super::conversions_h::IsScalar;
use super::expression_facts_h::kCommuted;

use super::aggregates_h::PartList;
use super::ast_expressions_h::{CallExpr, CastExpr, FunctionalCastExpr, SizeofExpr};
use super::ast_types_h::{Initializer, InitializerKind};
use super::declaration_records_h::{NamePrefix, Specifiers};
use super::expression_facts_h::kSpecializationQuery;

use super::ast_names_h::NameComponent;
use super::expression_facts_h::kPseudoDestructor;
use super::semantic_types_h::RefQualifier;

use super::ast_expressions_h::IdExpr;
use super::ast_names_h::NameComponentKind;
use super::lookup_h::LookupFilter;

use super::analyzer_h::MemberAddress;
use super::conversions_cpp::MemberClassOf;

use super::ast_expressions_h::{
    BuiltinTraitExpr, ConditionalExpr, CoroutineExpr, DeleteExpr, LabelAddressExpr, LambdaExpr,
    LiteralExpr, NewExpr, RequiresExpr, SelectionExpr, SizeofPackExpr, StatementExpr, ThrowExpr,
    TypeTraitExpr,
};
use super::expression_facts_h::{kImplicit, kValueDependentUse};
use super::gnu_builtins_h::GnuTrait;

// The typed dispatcher owns the selection admission. Keep the checked forms
// and the association cache policy in the mapped C selection file.
pub(super) mod c_selection {
    use super::super::ast_expressions_h::{
        ChooseExpr, GenericAssociation, GenericExpr, SelectionExpr,
    };
    use super::super::semantic_types_h::Constant;
    use super::{
        Analyzer, AnalyzerFailure, ArenaNode, BadAlloc, Expr, ExprFacts, Node, Scope, Type,
    };
    use crate::compat::cpp_try;
    use crate::compat::node::Must as _;
    use std::cell::Cell;
    use std::marker::PhantomData;
    use std::ptr;

    // Types, association rows and the choice result can only come from this
    // invocation. Invariance prevents mixing them with a recursive selection
    // or with the analysis of another syntax tree.
    type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub(in super::super) struct SelectionType<'call, 'id> {
        record: &'call Type,
        brand: Brand<'id>,
    }

    impl<'call> SelectionType<'call, '_> {
        pub(in super::super) fn record(self) -> &'call Type {
            self.record
        }

        pub(in super::super) fn canonical(self) -> Self {
            Self {
                record: self.record.canonical_type(),
                ..self
            }
        }

        pub(in super::super) fn element(self) -> Self {
            Self {
                record: self.record.element_type().must(),
                ..self
            }
        }

        pub(in super::super) fn unqualified_parameter(self, index: usize) -> Self {
            Self {
                record: self.record.param_list()[index].unqualified_type(),
                ..self
            }
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct Association<'call, 'id> {
        record: &'call GenericAssociation,
        index: usize,
        brand: Brand<'id>,
    }

    impl<'call> Association<'call, '_> {
        pub(in super::super) fn has_written_type(self) -> bool {
            !self.record.r#type.is_null()
        }

        pub(in super::super) fn written_location(self) -> u32 {
            self.record.r#type.get().must().location
        }

        pub(in super::super) fn has_expression(self) -> bool {
            !self.record.expression.is_null()
        }

        pub(in super::super) fn expression_location(self) -> u32 {
            self.record.expression.get().must().location
        }
    }

    pub(in super::super) struct Control<'arena, 'id> {
        facts: &'arena ExprFacts,
        brand: Brand<'id>,
    }

    impl<'arena> Control<'arena, '_> {
        pub(in super::super) fn written_type(&self) -> Option<&'arena Type> {
            self.facts.r#type.get()
        }
    }

    pub(in super::super) struct Branch<'arena, 'id> {
        facts: &'arena ExprFacts,
        is_then: bool,
        brand: Brand<'id>,
    }

    pub(in super::super) struct Selection<'call, 'arena, 'id> {
        analyzer: &'call Analyzer<'arena>,
        syntax: Node<'arena, SelectionExpr>,
        scope: ArenaNode<'arena, Scope>,
        last_type: Cell<Option<&'arena Type>>,
        brand: Brand<'id>,
    }

    #[inline(always)]
    pub(super) fn run<'a>(
        analyzer: &Analyzer<'a>,
        selection: Node<'a, SelectionExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        fn enter<'call, 'arena, R>(
            analyzer: &'call Analyzer<'arena>,
            syntax: Node<'arena, SelectionExpr>,
            scope: ArenaNode<'arena, Scope>,
            f: impl for<'id> FnOnce(Selection<'call, 'arena, 'id>) -> R,
        ) -> R {
            f(Selection {
                analyzer,
                syntax,
                scope,
                last_type: Cell::new(None),
                brand: PhantomData,
            })
        }

        enter(analyzer, selection, scope, |selection| {
            analyzer.selection_expression(selection)
        })
    }

    impl<'call, 'arena, 'id> Selection<'call, 'arena, 'id> {
        pub(in super::super) fn syntax(&self) -> &'arena SelectionExpr {
            self.syntax.get()
        }

        fn generic(&self) -> &'arena GenericExpr {
            self.syntax.cast::<GenericExpr>().get()
        }

        pub(in super::super) fn association_count(&self) -> u32 {
            self.generic().associations.len()
        }

        pub(in super::super) fn associations(
            &self,
        ) -> impl Iterator<Item = Association<'call, 'id>> {
            self.generic()
                .associations
                .as_slice()
                .iter()
                .enumerate()
                .map(|(index, record)| Association {
                    record,
                    index,
                    brand: PhantomData,
                })
        }

        fn type_child(
            &self,
            expression: Option<Node<'arena, Expr>>,
        ) -> Result<Option<&'arena ExprFacts>, AnalyzerFailure> {
            self.analyzer.typed(expression, self.scope)
        }

        pub(in super::super) fn type_control(
            &self,
        ) -> Result<Option<Control<'arena, 'id>>, AnalyzerFailure> {
            Ok(
                cpp_try!(self.type_child(self.syntax.get().control.get())).map(|facts| Control {
                    facts,
                    brand: PhantomData,
                }),
            )
        }

        pub(in super::super) fn condition(&self) -> Result<Option<bool>, AnalyzerFailure> {
            let mut value = Constant::zero();
            let mut high = 0;
            if !cpp_try!(self.analyzer.integer_constant_expression(
                self.syntax.get().control.get().must(),
                Some(self.scope),
                &mut value,
                false,
                Some(&mut high),
                false,
            )) {
                return Ok(None);
            }
            Ok(Some(value.bits != 0 || high != 0))
        }

        fn arm(&self, is_then: bool) -> Option<Node<'arena, Expr>> {
            let choose = self.syntax.cast::<ChooseExpr>().get();
            if is_then {
                choose.then_expr.get()
            } else {
                choose.else_expr.get()
            }
        }

        pub(in super::super) fn type_arm(
            &self,
            is_then: bool,
        ) -> Result<Option<Branch<'arena, 'id>>, AnalyzerFailure> {
            Ok(
                cpp_try!(self.type_child(self.arm(is_then))).map(|facts| Branch {
                    facts,
                    is_then,
                    brand: PhantomData,
                }),
            )
        }

        pub(in super::super) fn publish_arm(
            &self,
            branch: Branch<'arena, 'id>,
        ) -> &'arena ExprFacts {
            self.analyzer.arena_.set_ast_link_node(
                self.syntax,
                |s| &s.selected,
                self.arm(branch.is_then),
            );
            self.analyzer.arena_.set_ast_link(
                self.syntax.upcast(),
                |e| &e.facts,
                Some(branch.facts),
            );
            branch.facts
        }

        pub(in super::super) fn decay_control(
            &self,
            control: Control<'arena, 'id>,
        ) -> Result<SelectionType<'call, 'id>, AnalyzerFailure> {
            assert!(!control.facts.r#type.is_null(), "typed generic control");
            let decayed = cpp_try!(self.analyzer.decayed(control.facts));
            Ok(SelectionType {
                record: decayed.unqualified_type(),
                brand: PhantomData,
            })
        }

        pub(in super::super) fn type_association(
            &self,
            association: Association<'call, 'id>,
        ) -> Result<SelectionType<'call, 'id>, AnalyzerFailure> {
            let written = self.generic().associations.as_slice()[association.index]
                .r#type
                .get()
                .must();
            let record = cpp_try!(self.analyzer.type_id(written.get(), self.scope)).must();
            self.last_type.set(Some(record));
            Ok(SelectionType {
                record,
                brand: PhantomData,
            })
        }

        pub(in super::super) fn complete_object(
            &self,
            candidate: SelectionType<'call, 'id>,
        ) -> Result<bool, AnalyzerFailure> {
            let mut bytes = 0;
            let mut alignment = 0;
            let record = self
                .last_type
                .get()
                .filter(|&ty| ptr::eq(ty, candidate.record))
                .must();
            self.analyzer
                .object_layout(record, &mut bytes, &mut alignment)
        }

        pub(in super::super) fn compatible(
            &self,
            first: SelectionType<'call, 'id>,
            second: SelectionType<'call, 'id>,
        ) -> Result<bool, BadAlloc> {
            self.analyzer
                .conversions()
                .c_type_compatible(first.record, second.record, false)
        }

        pub(in super::super) fn type_value(
            &self,
            association: Association<'call, 'id>,
        ) -> Result<Option<bool>, AnalyzerFailure> {
            let expr = self.generic().associations.as_slice()[association.index]
                .expression
                .get();
            Ok(cpp_try!(self.type_child(expr)).map(|facts| !facts.r#type.is_null()))
        }

        pub(in super::super) fn publish_association(
            &self,
            association: Option<Association<'call, 'id>>,
        ) -> Option<&'arena ExprFacts> {
            let expression = association.and_then(|row| {
                self.generic().associations.as_slice()[row.index]
                    .expression
                    .get()
            });
            self.analyzer
                .arena_
                .set_ast_link_node(self.syntax, |s| &s.selected, expression);
            let selected = self.syntax.get().selected.node()?;
            let facts = selected.get().facts.get();
            self.analyzer
                .arena_
                .set_ast_link(self.syntax.upcast(), |e| &e.facts, facts);
            facts
        }
    }
}

#[path = "analyzer_expressions/operators.rs"]
mod operators;
use operators::{ExactIn, FloatingRank, IntegerOrder, IntegerRank};
#[path = "analyzer_expressions/member_access.rs"]
mod member_access;
#[path = "analyzer_expressions/special_expressions.rs"]
mod special_expressions;
use special_expressions::{missing_scope, req_scope};
