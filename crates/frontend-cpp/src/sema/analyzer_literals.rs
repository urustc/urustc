#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_literals.cpp.
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_expressions_h::{
    BitIntLiteralExpr, Expr, ExprKind, FloatingLiteralExpr, ImaginaryLiteralExpr,
    KeywordLiteralExpr, LiteralExpr,
};
use super::conversions_h::ClassOfRef;
use super::entity_records_h::TemplateParameterEntity;
use super::expression_facts_h::*;
use super::function_records_h::{FunctionEntity, head_ref, kLiteralOperatorPrefix};
use super::fundamental_type_h::FundamentalType;
use super::instantiation_context_h::SoftSubstitution;
use super::integral_arithmetic_h::{ConvertIntegral, IntegralKind, IntegralKindOf};
use super::lookup_h::LookupFilter;
use super::number_literal_h::{
    ClassifyNumberForTarget, NumberLiteral, NumberLiteralKind, UserIntegerValue,
};
use super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{DeducedClassParameter, Type, TypeKind, kConst};
use super::string_literals_h::{AnalyzeStringLiteralWithMode, CCharacterType, StringLiteralFacts};
use super::template_records_h::TypeList;
use super::text_literal_h::{
    CharacterDialect, CharacterLiteralValue, EncodingPrefix, EvaluateCharacterLiteralForEdition,
    SplitTextLiteral, TextLiteralParts,
};
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::reentrant::Slot;
use crate::compat::{byte_string::ByteString, vector};
use std::ptr;

struct VecSwapGuard<'s, T: Copy> {
    slot: &'s Slot<Vec<T>>,
    vec: Vec<T>,
}

impl<'s, T: Copy> VecSwapGuard<'s, T> {
    fn take(slot: &'s Slot<Vec<T>>) -> Self {
        let mut vec = Vec::new();
        slot.swap(&mut vec);
        Self { slot, vec }
    }
}

impl<T: Copy> Drop for VecSwapGuard<'_, T> {
    fn drop(&mut self) {
        if self.vec.capacity() >= self.slot.capacity() {
            self.slot.swap(&mut self.vec);
        }
    }
}

fn literal_character(ty: &Type) -> bool {
    ty.kind == TypeKind::Fundamental
        && matches!(
            ty.fundamental,
            FundamentalType::Char
                | FundamentalType::Char8T
                | FundamentalType::WcharT
                | FundamentalType::Char16T
                | FundamentalType::Char32T
        )
}

fn string_literal_parameter(parameter: &TemplateParameterEntity) -> Option<&Type> {
    if !parameter.pack.get()
        && let Some(ty) = parameter.value_type.get()
        && (ClassOfRef(ty).is_some() || DeducedClassParameter(ty))
    {
        Some(ty)
    } else {
        None
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn literal_operator_declaration(
        &self,
        function: &FunctionEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if function.base.owner.get().must().kind != ScopeKind::Namespace {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a literal operator must be a namespace-scope function"),
            ));
        }
        if function.c_linkage.get() {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a literal operator cannot have C language linkage"),
            ));
        }
        let ty = function.base.r#type.get().must().canonical_type();
        if function.templated.get() {
            let parameter = (self.template_entities_.len() == 1)
                .then(|| self.template_entities_.at(0).as_ref());
            let string = if self.cxx20_.get() {
                parameter.and_then(string_literal_parameter)
            } else {
                None
            };
            let numeric = parameter.is_some_and(|parameter| {
                parameter.pack.get()
                    && parameter.value_type.get().is_some_and(|vt| {
                        ptr::eq(
                            vt.unqualified_type(),
                            self.types_.fundamental_ref(FundamentalType::Char).must(),
                        )
                    })
            });
            if ty.param_count() != 0 || ty.variadic || (!numeric && string.is_none()) {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(
                        c"a literal operator template needs no function parameters and a char pack or a structural class parameter",
                    ),
                ));
            }
            if let Some(string) = string
                && !DeducedClassParameter(string)
                && !self.dependent_type(string)
                && !crate::compat::cpp_try!(self.structural_class_type(string))
            {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(
                        c"a string literal operator template requires a structural class parameter",
                    ),
                ));
            }
            return Ok(());
        }
        if ty.variadic || (ty.param_count() != 1 && ty.param_count() != 2) {
            return Err(Self::error(
                self,
                location,
                Message::new(c"invalid literal operator parameter clause"),
            ));
        }
        let first = ty.param_list()[0].unqualified_type();
        let pointee = (first.kind == TypeKind::Pointer).then(|| first.element_type().must());
        let character_pointer = pointee.is_some_and(|p| p.cv == kConst && literal_character(p));
        if ty.param_count() == 1 {
            if self
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongLongInt)
                .is_some_and(|ull| ptr::eq(first, ull))
                || self
                    .types_
                    .fundamental_ref(FundamentalType::LongDouble)
                    .is_some_and(|ld| ptr::eq(first, ld))
                || literal_character(first)
                || (character_pointer
                    && pointee.is_some_and(|p| p.fundamental == FundamentalType::Char))
            {
                return Ok(());
            }
        } else if character_pointer
            && self
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt)
                .is_some_and(|ul| ptr::eq(ty.param_list()[1].unqualified_type(), ul))
        {
            return Ok(());
        }
        Err(Self::error(
            self,
            location,
            Message::new(c"invalid literal operator parameter types"),
        ))
    }

    #[inline(never)]
    pub(super) fn literal(
        &self,
        expr: Node<'a, LiteralExpr>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if let Some((header, _)) = LiteralExpr::encoded_string(expr) {
            let types = self.types_;
            let element = types
                .fundamental_ref(CCharacterType(header.aux_a, types.target()))
                .must();
            let array =
                crate::compat::cpp_try!(types.array(element, u64::from(header.count), None));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(array),
                ValueCategory::LValue,
            ));
            return Ok(Some(facts.as_ref()));
        }
        if expr.floating {
            let floating = expr.downcast::<FloatingLiteralExpr>().must();
            let ty = self.types_.fundamental_ref(floating.r#type);
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                ty,
                ValueCategory::PRValue,
            ));
            return Ok(Some(facts.as_ref()));
        }
        if expr.imaginary {
            let imaginary = expr.downcast::<ImaginaryLiteralExpr>().must();
            let types = self.types_;
            let component = types.fundamental_ref(imaginary.component_type).must();
            let ty = crate::compat::cpp_try!(types.complex(component));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ));
            facts.set_value(imaginary.value);
            return Ok(Some(facts.as_ref()));
        }
        if expr.bit_int {
            let literal = expr.downcast::<BitIntLiteralExpr>().must();
            let ty = crate::compat::cpp_try!(
                self.types_
                    .bit_int(u32::from(literal.width), literal.is_unsigned)
            );
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ));
            facts.set_value(literal.low);
            if literal.low == 0 && LiteralExpr::integer_high_bits(expr) == 0 {
                facts.or_flags(kNullLiteral);
            }
            return Ok(Some(facts.as_ref()));
        }
        let bytes = expr.get().spelling.bytes();
        let spelling_len = bytes.len() as u32;
        let mut parts = TextLiteralParts {
            prefix: EncodingPrefix::None,
            raw: false,
            quote: 0,
            body_begin: 0,
            body_end: 0,
            suffix_begin: 0,
        };
        if SplitTextLiteral(bytes, spelling_len, &mut parts) {
            if parts.quote == b'\'' as i8 {
                let character = EvaluateCharacterLiteralForEdition(
                    bytes,
                    spelling_len,
                    CharacterDialect::Gnu,
                    true,
                    if self.c23_.get() {
                        20
                    } else {
                        self.cxx_edition_.get()
                    },
                    self.short_wchar_.get(),
                );
                if character.valid && character.suffix_begin != spelling_len {
                    return self.user_character_literal(expr, &character);
                }
                if !character.valid || character.suffix_begin != spelling_len {
                    return Err(Self::error(
                        self,
                        expr.base_.location,
                        Message::new(c"invalid or user-defined character literal"),
                    ));
                }
                let ty = self
                    .types_
                    .fundamental_ref(if self.c_source_.get() {
                        if parts.prefix == EncodingPrefix::None {
                            FundamentalType::Int
                        } else {
                            CCharacterType(character.r#type, self.types_.target())
                        }
                    } else {
                        character.r#type
                    })
                    .must();
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(ty),
                    ValueCategory::PRValue,
                ));
                let mut kind = IntegralKind::new(0, false, false, false);
                IntegralKindOf(ty, &mut kind);
                facts.set_value(ConvertIntegral(character.code_point as u64, kind));
                return Ok(Some(facts.as_ref()));
            }
            let Some(string) =
                crate::compat::cpp_try!(AnalyzeStringLiteralWithMode(bytes, self.cxx20_.get()))
            else {
                return Err(Self::error(
                    self,
                    expr.base_.location,
                    Message::new(c"invalid string literal"),
                ));
            };
            let element_type = self
                .types_
                .fundamental_ref(if self.c_source_.get() {
                    CCharacterType(string.element, self.types_.target())
                } else {
                    string.element
                })
                .must();
            let cv = if self.c_source_.get() { 0 } else { kConst };
            let element = crate::compat::cpp_try!(self.types_.qualified(element_type, cv));
            let array = crate::compat::cpp_try!(self.types_.array(element, string.units, None));
            if !string.suffix.is_empty() {
                return self.user_string_literal(expr, array, &string);
            }
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(array),
                ValueCategory::LValue,
            ));
            return Ok(Some(facts.as_ref()));
        }
        let number = crate::compat::cpp_try!(ClassifyNumberForTarget(
            bytes,
            spelling_len,
            self.number_dialect_.get(),
            self.types_.target(),
        ));
        if number.kind == NumberLiteralKind::Integer {
            let ty = self.types_.fundamental_ref(number.r#type);
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                ty,
                ValueCategory::PRValue,
            ));
            facts.set_value(number.integer);
            if number.integer == 0 {
                facts.or_flags(kNullLiteral);
            }
            return Ok(Some(facts.as_ref()));
        }
        if number.kind == NumberLiteralKind::Floating {
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                self.types_.fundamental_ref(number.r#type),
                ValueCategory::PRValue,
            ));
            facts.set_value(u64::from(number.suffix_begin));
            return Ok(Some(facts.as_ref()));
        }
        if number.kind == NumberLiteralKind::UserDefinedInteger
            || number.kind == NumberLiteralKind::UserDefinedFloating
        {
            return self.user_numeric_literal(expr, &number);
        }
        Err(Self::error(
            self,
            expr.base_.location,
            Message::new(c"invalid numeric literal"),
        ))
    }

    pub(super) fn user_numeric_literal(
        &self,
        expr: Node<'a, LiteralExpr>,
        number: &NumberLiteral,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let spelling = expr.get().spelling.bytes();
        let suffix = crate::compat::cpp_try!(ByteString::from_bytes(
            &spelling[number.suffix_begin as usize..]
        ));
        let mut key_text = crate::compat::cpp_try!(ByteString::from_bytes(b"operator\"\" "));
        crate::compat::cpp_try!(key_text.append(suffix.as_bytes()));
        let key = crate::compat::cpp_try!(self.special_key_ref(key_text.as_c_str()));
        drop(key_text);
        let found = crate::compat::cpp_try!(self.names_.unqualified(
            self.expression_scope_.get().must().as_ref(),
            key,
            LookupFilter::Ordinary,
        ));
        if found
            .binding
            .is_none_or(|binding| binding.kind != BindingKind::Function)
        {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"no literal operator for the user-defined literal"),
            ));
        }
        let cooked = self
            .types_
            .fundamental_ref(if number.kind == NumberLiteralKind::UserDefinedInteger {
                FundamentalType::UnsignedLongLongInt
            } else {
                FundamentalType::LongDouble
            })
            .must();
        let mut function: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut form = kLiteralCallCooked;
        let mut node = found.functions;
        while let Some(current) = node {
            let binding = current.get_same_link(|n| &n.binding).must();
            let candidate = binding
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<FunctionEntity>();
            let ty = candidate.base.r#type.get().must().canonical_type();
            if !binding.invisible()
                && !candidate.templated.get()
                && ty.param_count() == 1
                && !ty.variadic
                && ptr::eq(ty.param_list()[0].unqualified_type(), cooked)
            {
                if function.is_some_and(|prev| !ptr::eq(prev.as_ref(), candidate.as_ref())) {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr.base_.location,
                        Message::new(c"ambiguous literal operator lookup"),
                        false,
                    ));
                }
                function = Some(candidate);
            }
            node = current.get_same_link(|n| &n.next);
        }
        let character = self.types_.fundamental_ref(FundamentalType::Char).must();
        let constant = crate::compat::cpp_try!(self.types_.qualified(character, kConst));
        let raw = crate::compat::cpp_try!(self.types_.pointer(constant));
        node = found.functions;
        while let Some(current) = node {
            if function.is_some() {
                break;
            }
            let binding = current.get_same_link(|n| &n.binding).must();
            let candidate = binding
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<FunctionEntity>();
            let ty = candidate.base.r#type.get().must().canonical_type();
            if !binding.invisible()
                && !candidate.templated.get()
                && ty.param_count() == 1
                && !ty.variadic
                && ptr::eq(ty.param_list()[0].unqualified_type(), raw)
            {
                function = Some(candidate);
                form = kLiteralCallRaw;
            }
            node = current.get_same_link(|n| &n.next);
        }
        node = found.functions;
        while let Some(current) = node {
            if function.is_some() {
                break;
            }
            let primary = current
                .get_same_link(|n| &n.binding)
                .must()
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<FunctionEntity>();
            let head = head_ref(primary.as_ref());
            let valid_template = primary.templated.get()
                && head.is_some_and(|head| {
                    head.parameter_count() == 1
                        && head.parameter_list()[0].pack.get()
                        && head.parameter_list()[0].value_type.get().is_some_and(|vt| {
                            ptr::eq(
                                vt.unqualified_type(),
                                self.types_.fundamental_ref(FundamentalType::Char).must(),
                            )
                        })
                });
            if !valid_template {
                node = current.get_same_link(|n| &n.next);
                continue;
            }
            let mut characters = super::small_list_h::SmallList::<&'a Type, 4>::new();
            for &byte in &spelling[..number.suffix_begin as usize] {
                let char_type = self.types_.fundamental_ref(FundamentalType::Char).must();
                let value = crate::compat::cpp_try!(self.types_.value(
                    char_type,
                    ConvertIntegral(
                        byte as i8 as i64 as u64,
                        IntegralKind::new(8, true, false, false),
                    ),
                ));
                crate::compat::cpp_try!(characters.push(value));
            }
            let mut arguments = TypeList::new();
            let pack = crate::compat::cpp_try!(self.types_.pack(characters.as_slice()));
            crate::compat::cpp_try!(arguments.push(Some(pack)));
            function = crate::compat::cpp_try!(self.specialize(primary, &arguments));
            form = kLiteralCallTemplate;
            node = current.get_same_link(|n| &n.next);
        }
        let Some(function) = function else {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"no literal operator the user-defined literal can call"),
            ));
        };
        let mut digits = 0;
        if form == kLiteralCallCooked
            && number.kind == NumberLiteralKind::UserDefinedInteger
            && !UserIntegerValue(spelling, number.suffix_begin, &mut digits)
        {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"a user-defined integer literal beyond unsigned long long"),
            ));
        }
        self.literal_call(expr, function, form | (u64::from(number.suffix_begin) << 8))
    }

    pub(super) fn literal_call(
        &self,
        expr: Node<'a, LiteralExpr>,
        function: ArenaNode<'a, FunctionEntity>,
        form: u64,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let func_ref = function.as_ref();
        crate::compat::cpp_try!(self.check_not_deleted(func_ref, expr.base_.location));
        if !crate::compat::cpp_try!(self.require_deduced(func_ref, expr.base_.location)) {
            return Ok(None);
        }
        crate::compat::cpp_try!(self.odr_use_node(function, true, None));
        if !func_ref.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        let mut category = ValueCategory::PRValue;
        let result = Self::result_category(
            func_ref
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must(),
            &mut category,
        );
        let facts =
            crate::compat::cpp_try!(self.new_facts_node(expr.upcast(), Some(result), category,));
        facts.set_link(|f| &f.entity, Some(function.upcast()));
        facts.or_flags(kDirectCall | kUserLiteral);
        facts.set_value(form);
        if func_ref.is_consteval().get() {
            crate::compat::cpp_try!(self.immediate_invocation(expr.upcast(), func_ref));
        }
        Ok(Some(facts.as_ref()))
    }

    pub(super) fn user_character_literal(
        &self,
        expr: Node<'a, LiteralExpr>,
        character: &CharacterLiteralValue,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let spelling = expr.get().spelling.bytes();
        let suffix = crate::compat::cpp_try!(ByteString::from_bytes(
            &spelling[character.suffix_begin as usize..],
        ));
        let key_text = crate::compat::cpp_try!(ByteString::concat(
            &kLiteralOperatorPrefix[..11],
            suffix.as_bytes(),
        ));
        let key = crate::compat::cpp_try!(self.special_key_ref(key_text.as_c_str()));
        drop(key_text);
        let found = crate::compat::cpp_try!(self.names_.unqualified(
            self.expression_scope_.get().must().as_ref(),
            key,
            LookupFilter::Ordinary,
        ));
        if found
            .binding
            .is_none_or(|binding| binding.kind != BindingKind::Function)
        {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"no literal operator for the user-defined character literal"),
            ));
        }
        let mut value =
            crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<LiteralExpr>());
        value
            .sub_mut(|l| &l.base_)
            .set(|e| &e.kind, ExprKind::Literal);
        value
            .sub_mut(|l| &l.base_)
            .set(|e| &e.location, expr.base_.location);
        value.set_spelling(
            |l| &l.spelling,
            &spelling[..character.suffix_begin as usize],
        );
        let value = value.publish_derived();
        let ty = self.types_.fundamental_ref(character.r#type).must();
        let mut kind = IntegralKind::new(0, false, false, false);
        IntegralKindOf(ty, &mut kind);
        {
            let stored = ConvertIntegral(character.code_point as u64, kind);
            let value_facts = crate::compat::cpp_try!(self.new_facts_node(
                value.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ));
            value_facts.set_value(stored);
        }
        let call_arguments = [Some(value.upcast())];
        let _ = crate::compat::cpp_try!(
            self.arena_
                .as_discard_arena()
                .copy_opt_child_slice(&call_arguments)
        );
        let mut set = VecSwapGuard::take(&self.overload_set_);
        set.vec.clear();
        let mut node = found.functions;
        while let Some(current) = node {
            let binding = current.get_same_link(|n| &n.binding).must();
            if !binding.invisible() {
                let candidate = binding
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                crate::compat::cpp_try!(vector::push(&mut set.vec, candidate));
            }
            node = current.get_same_link(|n| &n.next);
        }
        let chosen = crate::compat::cpp_try!(self.best_viable(
            &call_arguments,
            expr.base_.location,
            &set.vec,
            None,
            false,
            (None, false),
        ));
        drop(set);
        let function = chosen.function.must();
        let mut parameter = IntegralKind::new(0, false, false, false);
        IntegralKindOf(
            function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_list()[0],
            &mut parameter,
        );
        let argument = ConvertIntegral(
            ConvertIntegral(u64::from(character.code_point), kind),
            parameter,
        );
        self.literal_call(
            expr,
            function,
            kLiteralCallCharacter | (u64::from(argument as u32) << 8),
        )
    }

    pub(super) fn user_string_literal(
        &self,
        expr: Node<'a, LiteralExpr>,
        array: &'a Type,
        string: &StringLiteralFacts<'_>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let scope = self.expression_scope_.get().must();
        let suffix = crate::compat::cpp_try!(ByteString::from_bytes(string.suffix));
        let mut key_text = crate::compat::cpp_try!(ByteString::from_bytes(b"operator\"\" "));
        crate::compat::cpp_try!(key_text.append(suffix.as_bytes()));
        let key = crate::compat::cpp_try!(self.special_key_ref(key_text.as_c_str()));
        drop(key_text);
        drop(suffix);
        let found = crate::compat::cpp_try!(self.names_.unqualified(
            scope.as_ref(),
            key,
            LookupFilter::Ordinary,
        ));
        if found
            .binding
            .is_none_or(|binding| binding.kind != BindingKind::Function)
        {
            return Err(Self::error(
                self,
                expr.base_.location,
                Message::new(c"no literal operator for the user-defined string literal"),
            ));
        }
        let mut text =
            crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<LiteralExpr>());
        text.sub_mut(|l| &l.base_)
            .set(|e| &e.kind, ExprKind::Literal);
        text.sub_mut(|l| &l.base_)
            .set(|e| &e.location, expr.base_.location);
        text.set_spelling(|l| &l.spelling, expr.get().spelling.bytes());
        let text = text.publish_derived();
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            text.upcast(),
            Some(array),
            ValueCategory::LValue,
        ));
        facts.or_flags(kImplicit);
        if self.cxx20_.get() {
            let mut chosen: Option<ArenaNode<'a, FunctionEntity>> = None;
            let mut node = found.functions;
            while let Some(current) = node {
                let binding = current.get_same_link(|n| &n.binding).must();
                let primary = binding
                    .get_same_link(|b| &b.entity)
                    .and_then(ArenaNode::downcast::<FunctionEntity>)
                    .must();
                let head = head_ref(primary.as_ref());
                if binding.invisible() || head.is_none_or(|head| head.parameter_count() != 1) {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                }
                let Some(target) = string_literal_parameter(head.must().parameter_list()[0]) else {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                };
                let candidate = {
                    let probe = SoftSubstitution::new(self);
                    let argument = crate::compat::cpp_try!(self.class_template_argument(
                        text.upcast(),
                        scope,
                        Some(target),
                    ));
                    let mut candidate = None;
                    if let Some(argument) = argument {
                        let mut arguments = TypeList::new();
                        crate::compat::cpp_try!(arguments.push(Some(argument)));
                        candidate = crate::compat::cpp_try!(self.specialize(primary, &arguments));
                    }
                    if probe.failed() { None } else { candidate }
                };
                let Some(candidate) = candidate else {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                };
                if chosen.is_some_and(|prev| !ptr::eq(prev.as_ref(), candidate.as_ref())) {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr.base_.location,
                        Message::new(c"ambiguous string literal operator"),
                        false,
                    ));
                    return Ok(None);
                }
                chosen = Some(candidate);
                node = current.get_same_link(|n| &n.next);
            }
            if let Some(chosen) = chosen {
                return self.literal_call(expr, chosen, kLiteralCallTemplate);
            }
        }
        let mut length =
            crate::compat::cpp_try!(self.arena_.as_discard_arena().alloc_zeroed::<LiteralExpr>());
        length
            .sub_mut(|l| &l.base_)
            .set(|e| &e.kind, ExprKind::Literal);
        length
            .sub_mut(|l| &l.base_)
            .set(|e| &e.location, expr.base_.location);
        let length = length.publish_derived();
        crate::compat::cpp_try!(
            self.new_facts_node(
                length.upcast(),
                self.types_
                    .fundamental_ref(FundamentalType::UnsignedLongInt),
                ValueCategory::PRValue,
            )
        );
        let call_arguments = [Some(text.upcast()), Some(length.upcast())];
        let _ = crate::compat::cpp_try!(
            self.arena_
                .as_discard_arena()
                .copy_opt_child_slice(&call_arguments)
        );
        let mut set = VecSwapGuard::take(&self.overload_set_);
        set.vec.clear();
        let mut node = found.functions;
        while let Some(current) = node {
            let binding = current.get_same_link(|n| &n.binding).must();
            if !binding.invisible() {
                let candidate = binding
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                crate::compat::cpp_try!(vector::push(&mut set.vec, candidate));
            }
            node = current.get_same_link(|n| &n.next);
        }
        let chosen = crate::compat::cpp_try!(self.best_viable(
            &call_arguments,
            expr.base_.location,
            &set.vec,
            None,
            false,
            (None, false),
        ));
        drop(set);
        let function = chosen.function.must();
        let func_ref = function.as_ref();
        crate::compat::cpp_try!(self.check_not_deleted(func_ref, expr.base_.location));
        crate::compat::cpp_try!(self.odr_use_node(function, true, None));
        if !func_ref.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        let mut category = ValueCategory::PRValue;
        let result = Self::result_category(
            func_ref
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must(),
            &mut category,
        );
        let facts =
            crate::compat::cpp_try!(self.new_facts_node(expr.upcast(), Some(result), category,));
        facts.set_link(|f| &f.entity, Some(function.upcast()));
        facts.or_flags(kDirectCall | kUserLiteral);
        facts.set_value(kLiteralCallString | (string.units.wrapping_sub(1) << 8));
        if func_ref.is_consteval().get() {
            crate::compat::cpp_try!(self.immediate_invocation(expr.upcast(), func_ref));
        }
        Ok(Some(facts.as_ref()))
    }

    #[inline(never)]
    pub(super) fn keyword_literal(
        &self,
        expr: Node<'a, KeywordLiteralExpr>,
        _scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        match expr.keyword {
            TokenKind::KW_TRUE | TokenKind::KW_FALSE => {
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    self.types_.fundamental_ref(FundamentalType::Bool),
                    ValueCategory::PRValue,
                ));
                facts.set_value(u64::from(expr.keyword == TokenKind::KW_TRUE));
                Ok(Some(facts.as_ref()))
            }
            TokenKind::KW_NULLPTR => Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    self.types_.fundamental_ref(FundamentalType::NullptrT),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            )),
            _ => {
                self.names_.note_dependent_use();
                let facts = crate::compat::cpp_try!(self.this_expression(expr.base_.location));
                self.arena_.set_ast_link(expr.upcast(), |e| &e.facts, facts);
                Ok(facts)
            }
        }
    }
}

// The decoder owns policy. This boundary only admits borrowed spelling and
// tagged payloads.
pub(super) mod literal_views {
    use super::super::ast_expressions_h::{Expr, LiteralExpr, ParenExpr};
    use super::super::fundamental_type_h::FundamentalType;
    use super::super::string_literals_cpp::{
        builtin_nan, builtin_nan_payload, builtin_nan_text, builtin_signaling_nan, decode_literal,
    };
    use super::super::string_literals_h::{StringCodeUnits, StringLiteralFacts};
    use crate::compat::arena_slice::CountedByteHeader;
    use crate::compat::byte_string::StringError;
    use crate::compat::cpp_try;
    use crate::compat::long_double::LongDouble;
    use crate::compat::node::Node;

    #[derive(Clone, Copy)]
    pub(in super::super) struct LiteralInput<'s>(Node<'s, LiteralExpr>);

    pub(in super::super) struct EncodedLiteral<'s>(
        &'s CountedByteHeader<FundamentalType, bool>,
        &'s [u8],
    );

    impl<'s> LiteralInput<'s> {
        #[inline(always)]
        pub(in super::super) fn linked(literal: Node<'s, LiteralExpr>) -> Self {
            Self(literal)
        }

        #[inline(always)]
        pub(in super::super) fn spelling(self) -> &'s [u8] {
            self.0.get().spelling.bytes()
        }

        #[inline(always)]
        pub(in super::super) fn encoded(self) -> Option<EncodedLiteral<'s>> {
            let (header, bytes) = LiteralExpr::encoded_string(self.0)?;
            Some(EncodedLiteral(header, bytes))
        }
    }

    impl<'s> EncodedLiteral<'s> {
        #[inline(always)]
        pub(in super::super) fn facts(&self) -> StringLiteralFacts<'s> {
            StringLiteralFacts {
                element: self.0.aux_a,
                numeric_escapes: self.0.aux_b,
                units: u64::from(self.0.count),
                suffix: &[],
            }
        }

        #[inline(always)]
        pub(in super::super) fn units(&self) -> StringCodeUnits<'s> {
            match self.0.width {
                1 => StringCodeUnits::One(self.1),
                2 => {
                    let (chunks, rem) = self.1.as_chunks::<2>();
                    debug_assert!(rem.is_empty());
                    StringCodeUnits::Two(chunks)
                }
                4 => {
                    let (chunks, rem) = self.1.as_chunks::<4>();
                    debug_assert!(rem.is_empty());
                    StringCodeUnits::Four(chunks)
                }
                _ => unreachable!("invalid encoded code-unit width"),
            }
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct NanSyntax<'s>(Option<Node<'s, Expr>>);

    impl<'s> NanSyntax<'s> {
        #[inline(always)]
        pub(in super::super) fn linked(expr: Node<'s, Expr>) -> Self {
            Self(Some(expr))
        }

        pub(in super::super) fn parenthesized(self) -> Option<Self> {
            let expr = self.0?;
            let paren = expr.downcast::<ParenExpr>()?;
            Some(Self(Some(paren.get().inner.get())))
        }

        pub(in super::super) fn literal(self) -> Option<LiteralInput<'s>> {
            let expr = self.0?;
            let literal = expr.downcast::<LiteralExpr>()?;
            Some(LiteralInput(literal))
        }
    }

    pub fn AnalyzeStringLiteral<'a>(
        spelling: &'a [u8],
    ) -> Result<Option<StringLiteralFacts<'a>>, StringError> {
        AnalyzeStringLiteralWithMode(spelling, false)
    }

    pub fn AnalyzeStringLiteralWithMode<'a>(
        spelling: &'a [u8],
        cxx20: bool,
    ) -> Result<Option<StringLiteralFacts<'a>>, StringError> {
        DecodeStringLiteral(spelling, None, cxx20)
    }

    pub fn StringLiteralUnits<'a>(
        spelling: &'a [u8],
        units: &mut Vec<u64>,
    ) -> Result<Option<StringLiteralFacts<'a>>, StringError> {
        units.clear();
        DecodeStringLiteral(spelling, Some(units), false)
    }

    pub fn AnalyzeLiteralExprString<'a>(
        literal: Node<'a, LiteralExpr>,
        cxx20: bool,
    ) -> Result<Option<StringLiteralFacts<'a>>, StringError> {
        let literal = LiteralInput::linked(literal);
        if let Some(value) = literal.encoded() {
            return Ok(Some(value.facts()));
        }
        decode_literal(literal.spelling(), None, cxx20)
    }

    pub fn ReadStringCodeUnits<'s>(
        literal: Node<'s, LiteralExpr>,
        scratch: &'s mut Vec<u64>,
        facts: Option<&mut StringLiteralFacts<'s>>,
    ) -> Result<StringCodeUnits<'s>, StringError> {
        let literal = LiteralInput::linked(literal);
        if let Some(value) = literal.encoded() {
            if let Some(facts) = facts {
                *facts = value.facts();
            }
            return Ok(value.units());
        }
        scratch.clear();
        let Some(done) = cpp_try!(decode_literal(literal.spelling(), Some(scratch), false)) else {
            return Ok(StringCodeUnits::empty());
        };
        if let Some(facts) = facts {
            *facts = done;
        }
        Ok(StringCodeUnits::from_scratch(scratch))
    }

    pub fn BuiltinNan(
        r#type: FundamentalType,
        text: Node<'_, Expr>,
    ) -> Result<LongDouble, StringError> {
        builtin_nan(r#type, NanSyntax::linked(text))
    }

    pub fn BuiltinSignalingNan(
        r#type: FundamentalType,
        text: Node<'_, Expr>,
    ) -> Result<LongDouble, StringError> {
        builtin_signaling_nan(r#type, NanSyntax::linked(text))
    }

    pub fn BuiltinNanPayload(text: Node<'_, Expr>) -> Result<u64, StringError> {
        builtin_nan_payload(NanSyntax::linked(text))
    }

    pub fn BuiltinNanText(
        text: Option<Node<'_, Expr>>,
        payload: &mut u64,
    ) -> Result<bool, StringError> {
        builtin_nan_text(NanSyntax(text), payload)
    }

    pub fn DecodeStringLiteral<'a>(
        spelling: &'a [u8],
        values: Option<&mut Vec<u64>>,
        cxx20: bool,
    ) -> Result<Option<StringLiteralFacts<'a>>, StringError> {
        decode_literal(spelling, values, cxx20)
    }
}
