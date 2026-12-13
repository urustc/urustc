//! Translation of dev/src/sema/constant_statements.cpp.
//! Preserve frozen control flow, shared interpreter state and storage lifetimes.
#![forbid(unsafe_code)]

use crate::analyzer_h::{AnalyzerFailure, Message};
use crate::ast_declarations_h::{Decl, InitDeclarator, SimpleDecl};
use crate::ast_expressions_h::*;
use crate::ast_statements_h::*;
use crate::ast_types_h::Initializer;
use crate::binary128_h as binary128;
use crate::binding_records_h::VariableInitializer;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use crate::compat::rewind_pool::TaggedPoolAddr;
use crate::compat::{byte_string::ByteString, cpp_try, long_double::LongDouble, owned::Owned};
use crate::constant_floating_h::{Binary128Comparison, ConstantSine};
use crate::constant_interpreter_cpp::InitializerView;
use crate::constant_interpreter_h::{
    Argument, ConstEvalResult, ConstantInterpreter, Flow, FoldingScope, Frame, Local,
    ObjectStorage, SourceSiteScope, Swap,
};
use crate::constant_memo_h::{ConstantCallResult, ConstantMemo};
use crate::constant_values_h::*;
use crate::conversions_h::{IsComplex, IsFloating, IsVoid};
use crate::entity_records_h::{ClassEntity, Entity, NamespaceEntity, VariableEntity};
use crate::expression_facts_h::*;
use crate::function_records_h::{BuiltinFunction, CopyKind, FunctionEntity};
use crate::fundamental_type_h::{FloatingRepresentationForTarget, FundamentalType};
use crate::integral_arithmetic_h::{
    ConvertIntegral, IntegralKind, IntegralKindOf, IntegralOperation, IsIntegralType,
    IsWideIntegral,
};
use crate::interchange_float_h::{InterchangeFormat, kBinary128, kExtended80};
use crate::number_literal_h::{ScanFloatingValueForTarget, UserIntegerValue};
use crate::semantic_graph_h::{BindingKind, ScopeKind};
use crate::semantic_types_h::{Type, TypeKind, kConst};
use crate::small_list_h::SmallList;
use crate::token_kind_h::TokenKind;
use std::ptr;

const kCallDepth: usize = 512;

/// The expression inside any parentheses.
#[inline(always)]
fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

/// The conversion recorded on the expression's facts, if it has facts.
fn RecordedConversion<'a>(expr: Node<'a, Expr>) -> Option<&'a Conversion> {
    WithoutParentheses(expr)
        .get()
        .facts
        .get()
        .and_then(|facts| facts.conversion.borrow())
}

fn UserProvidedFunction(function: &FunctionEntity) -> bool {
    !function.implicit.get() && !function.defaulted.get() && !function.synthesized.get()
}

fn IsAssignment(kind: CopyKind) -> bool {
    kind == CopyKind::CopyAssignment || kind == CopyKind::MoveAssignment
}

fn SwitchTarget<'a>(
    stmt: Option<Node<'a, Stmt>>,
    value: &ConstValueDraft<'a>,
    fallback: &mut Option<Node<'a, Stmt>>,
    depth: u32,
) -> Option<Node<'a, Stmt>> {
    let stmt = stmt?;
    if depth > 256 {
        return None;
    }
    match stmt.kind {
        StmtKind::Compound => {
            let block = stmt.cast::<CompoundStmt>();
            for item in block.get().items.iter() {
                if let Some(found) =
                    SwitchTarget(Some(item), value, fallback, depth.wrapping_add(1))
                {
                    return Some(found);
                }
            }
            None
        }
        StmtKind::Case => {
            let label = stmt.cast::<CaseStmt>();
            let ty = value.r#type().must();
            if let Some(end) = label.get().range_end.get() {
                if IsWideIntegral(ty) {
                    let bits = (u128::from(value.high_bits()) << 64) | u128::from(value.bits());
                    let first = (u128::from(label.converted_high.get()) << 64)
                        | u128::from(label.converted.get());
                    let last = (u128::from(end.converted_high.get()) << 64)
                        | u128::from(end.converted.get());
                    if bits.wrapping_sub(first) <= last.wrapping_sub(first) {
                        return Some(stmt);
                    }
                } else {
                    let first = label.converted.get();
                    if value.bits().wrapping_sub(first) <= end.converted.get().wrapping_sub(first) {
                        return Some(stmt);
                    }
                }
            } else if label.converted.get() == value.bits()
                && (!IsWideIntegral(ty) || label.converted_high.get() == value.high_bits())
            {
                return Some(stmt);
            }
            SwitchTarget(
                label.get().body.get(),
                value,
                fallback,
                depth.wrapping_add(1),
            )
        }
        StmtKind::Default => {
            if fallback.is_none() {
                *fallback = Some(stmt);
            }
            SwitchTarget(
                stmt.cast::<LabeledStmt>().get().body.get(),
                value,
                fallback,
                depth.wrapping_add(1),
            )
        }
        StmtKind::Labeled => SwitchTarget(
            stmt.cast::<LabeledStmt>().get().body.get(),
            value,
            fallback,
            depth.wrapping_add(1),
        ),
        _ => None,
    }
}

fn Declares(mut stmt: Node<'_, Stmt>) -> bool {
    while stmt.kind == StmtKind::Case
        || stmt.kind == StmtKind::Default
        || stmt.kind == StmtKind::Labeled
    {
        stmt = if stmt.kind == StmtKind::Case {
            stmt.cast::<CaseStmt>().get().body.get().must()
        } else {
            stmt.cast::<LabeledStmt>().get().body.get().must()
        };
    }
    ChosenReading(stmt).kind == StmtKind::Declaration
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn call(
        &mut self,
        expr: Node<'a, CallExpr>,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = expr.get().base_.facts.get().must();
        let callee = WithoutParentheses(expr.get().callee.node().must());
        let location = expr.base_.location;
        if facts.flags() & kPseudoDestructor != 0 {
            if !self.cxx20_ {
                return Ok(self.fail(
                    location,
                    Message::new(c"a pseudo-destructor call in a constant expression"),
                ));
            }
            let mut object = ConstPlace::zero();
            return Ok(
                cpp_try!(self.member_base(callee.cast::<MemberExpr>(), Some(&mut object)))
                    && cpp_try!(self.end_lifetime(&object, location)),
            );
        }
        let mut arguments = SmallList::<Argument<'a>, 4>::new();
        for argument in expr.get().arguments.iter() {
            let written = argument.get().must();
            let argument = Argument {
                expr: Some(written),
                conversion: RecordedConversion(written),
                bound: false,
                place: ConstPlace::zero(),
                valued: false,
                value: ConstValueDraft::zero(),
            };
            cpp_try!(arguments.push(argument));
        }
        if facts.flags() & kDirectCall != 0 {
            let function = facts.entity.get_as::<FunctionEntity>().must();
            if facts.flags() & kVirtualCall != 0 {
                return Ok(self.fail(
                    location,
                    Message::new(c"a virtual function call in a constant expression"),
                ));
            }
            let mut object = ConstPlace::zero();
            let member = function.member.get() && !function.is_static.get();
            if member {
                let home = function
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .must();
                let mut located;
                if facts.flags() & kOperatorCall != 0 {
                    located = cpp_try!(self.object_place(callee, &mut object));
                } else if callee.get().facts.get().must().flags() & kImplicitThis != 0 {
                    located = cpp_try!(self.this_place(&mut object, location))
                        && cpp_try!(self.through_naming(
                            &mut object,
                            self.analyzer_.member_naming_class(expr.as_ptr().cast()),
                            location,
                        ));
                } else if let Some(access) = callee.downcast::<MemberExpr>() {
                    located = cpp_try!(self.member_base(access, Some(&mut object)));
                    located = located
                        && cpp_try!(self.through_naming(
                            &mut object,
                            self.analyzer_.member_naming_class(access.as_ptr().cast()),
                            location,
                        ));
                } else {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a member function call without its object"),
                    ));
                }
                if !located
                    || (object
                        .r#type()
                        .must()
                        .unqualified_type()
                        .class_entity()
                        .is_none_or(|c| !ptr::eq(c, home))
                        && !cpp_try!(self.adjust_to_base(&mut object, home, location)))
                {
                    return Ok(false);
                }
            } else if let Some(access) = callee.downcast::<MemberExpr>()
                && !cpp_try!(self.member_object(access))
            {
                return Ok(false);
            }
            if function.destructor.get() {
                if self.cxx20_ {
                    return self.end_lifetime(&object, location);
                }
                if function.trivial.get() {
                    return Ok(true);
                }
            }
            return self.invoke(
                function,
                member.then_some(&object),
                arguments.as_slice(),
                result,
                location,
            );
        }
        if callee.get().facts.get().must().flags() & kBoundMember != 0 {
            let Some(binary) = callee.downcast::<BinaryExpr>() else {
                return Ok(self.fail(
                    location,
                    Message::new(c"a bound member function call outside constant evaluation"),
                ));
            };
            let mut pointer = ConstValueDraft::zero();
            let mut object = ConstPlace::zero();
            if !cpp_try!(self.member_pointer_object(binary, &mut pointer, &mut object)) {
                return Ok(false);
            }
            let function = pointer
                .address_entity()
                .as_entity()
                .must()
                .cast::<FunctionEntity>()
                .get();
            if function.is_virtual.get() {
                return Ok(self.fail(
                    location,
                    Message::new(c"a virtual function call in a constant expression"),
                ));
            }
            return self.invoke(
                function,
                Some(&object),
                arguments.as_slice(),
                result,
                location,
            );
        }
        let mut place = ConstPlace::zero();
        if callee.get().facts.get().must().r#type.get().must().kind == TypeKind::Function {
            if !cpp_try!(self.glvalue(callee, &mut place)) {
                return Ok(false);
            }
        } else {
            let mut pointer = ConstValueDraft::zero();
            if !cpp_try!(self.operand(callee, &mut pointer)) {
                return Ok(false);
            }
            if pointer.kind != ValueKind::Pointer || pointer.root != RootKind::Function {
                return Ok(self.fail(
                    location,
                    Message::new(c"a call through a pointer that designates no function"),
                ));
            }
            place = PlaceOf(&pointer, pointer.r#type().and_then(Type::element_type));
        }
        if place.root != RootKind::Function {
            return Ok(self.fail(
                location,
                Message::new(c"a call of an object that is no function"),
            ));
        }
        let function = place
            .entity()
            .as_entity()
            .must()
            .cast::<FunctionEntity>()
            .get();
        if function.member.get() && !function.is_static.get() {
            return Ok(self.fail(
                location,
                Message::new(c"a member function called without its object"),
            ));
        }
        self.invoke(function, None, arguments.as_slice(), result, location)
    }

    #[inline(never)]
    pub(super) fn operator_call(
        &mut self,
        expr: Node<'a, Expr>,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        let facts = e.get().facts.get().must();
        let function = facts.entity.get_as::<FunctionEntity>().must();
        let location = e.location;
        if facts.flags() & kVirtualCall != 0 {
            return Ok(self.fail(
                location,
                Message::new(c"a virtual function call in a constant expression"),
            ));
        }
        if facts.flags() & kUserLiteral != 0 {
            return if let Some(literal) = e.downcast::<LiteralExpr>() {
                self.user_literal(literal, result)
            } else {
                Ok(self.fail(
                    location,
                    Message::new(c"a user-defined literal outside constant evaluation"),
                ))
            };
        }
        let mut operands: [Option<Node<'a, Expr>>; 2] = [None; 2];
        let count;
        let mut postfix = false;
        match e.kind {
            ExprKind::Binary | ExprKind::Assign => {
                let b = e.cast::<BinaryExpr>().get();
                operands = [b.left.get(), b.right.get()];
                count = 2;
            }
            ExprKind::Subscript => {
                let sub = e.cast::<SubscriptExpr>().get();
                operands = [sub.base.get(), sub.index.get()];
                count = 2;
            }
            ExprKind::Postfix | ExprKind::Unary => {
                postfix = e.kind == ExprKind::Postfix;
                operands[0] = e.cast::<UnaryExpr>().get().operand.get();
                count = 1;
            }
            ExprKind::Call => return self.call(e.cast::<CallExpr>(), result),
            _ => {
                return Ok(self.fail(
                    location,
                    Message::new(c"an operator call outside constant evaluation"),
                ));
            }
        }
        let member = function.member.get() && !function.is_static.get();
        let mut object = ConstPlace::zero();
        let mut first = 0;
        if member {
            let home = function
                .base
                .owner
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .must();
            if !cpp_try!(self.object_place(operands[0].must(), &mut object))
                || (object
                    .r#type()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .is_none_or(|c| !ptr::eq(c, home))
                    && !cpp_try!(self.adjust_to_base(&mut object, home, location)))
            {
                return Ok(false);
            }
            first = 1;
        }
        let mut arguments = SmallList::<Argument<'a>, 3>::new();
        for &operand in &operands[first..count] {
            let operand = operand.must();
            let argument = Argument {
                expr: Some(operand),
                conversion: WithoutParentheses(operand)
                    .get()
                    .facts
                    .get()
                    .must()
                    .conversion
                    .borrow(),
                bound: false,
                place: ConstPlace::zero(),
                valued: false,
                value: ConstValueDraft::zero(),
            };
            cpp_try!(arguments.push(argument));
        }
        if postfix {
            let zero = Argument {
                expr: None,
                conversion: None,
                bound: false,
                place: ConstPlace::zero(),
                valued: true,
                value: IntegerValue(
                    self.analyzer_.types_.fundamental_ref(FundamentalType::Int),
                    0,
                ),
            };
            cpp_try!(arguments.push(zero));
        }
        self.invoke(
            function,
            member.then_some(&object),
            arguments.as_slice(),
            result,
            location,
        )
    }

    pub(super) fn user_literal(
        &mut self,
        expr: Node<'a, LiteralExpr>,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = expr.get().base_.facts.get().must();
        let function = facts.entity.get_as::<FunctionEntity>().must();
        let parameters = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_list();
        let location = expr.base_.location;
        let mut arguments = SmallList::<Argument<'a>, 2>::new();
        let mut argument = Argument {
            expr: None,
            conversion: None,
            bound: false,
            place: ConstPlace::zero(),
            valued: true,
            value: ConstValueDraft::zero(),
        };
        if (facts.value() & 255) == kLiteralCallString {
            let Some(units) = cpp_try!(self.literal_object(expr, location)) else {
                return Ok(false);
            };
            let mut first = ConstPlace::zero();
            first.root = RootKind::Literal;
            first.set_entity(ConstEntityRef::Expr(expr.upcast()));
            first.set_type(units.r#type().and_then(Type::element_type));
            argument.value = PointerTo(&first, Some(parameters[0].unqualified_type()));
            cpp_try!(arguments.push(argument));
            argument.value = IntegerValue(
                Some(parameters[1].unqualified_type()),
                u64::from(units.count().wrapping_sub(1)),
            );
            cpp_try!(arguments.push(argument));
        } else if (facts.value() & 255) == kLiteralCallRaw {
            let Some(units) = cpp_try!(self.literal_object(expr, location)) else {
                return Ok(false);
            };
            let mut first = ConstPlace::zero();
            first.root = RootKind::Literal;
            first.set_entity(ConstEntityRef::Expr(expr.upcast()));
            first.set_type(units.r#type().and_then(Type::element_type));
            argument.value = PointerTo(&first, Some(parameters[0].unqualified_type()));
            cpp_try!(arguments.push(argument));
        } else if (facts.value() & 255) == kLiteralCallCharacter {
            let ty = parameters[0].unqualified_type();
            let mut kind = IntegralKind::new(0, false, false, false);
            IntegralKindOf(ty, &mut kind);
            argument.value = IntegerValue(Some(ty), ConvertIntegral(facts.value() >> 8, kind));
            cpp_try!(arguments.push(argument));
        } else if (facts.value() & 255) == kLiteralCallCooked {
            let text = expr.spelling.bytes();
            let length = (facts.value() >> 8) as u32;
            let mut digits = 0;
            if !IsFloating(parameters[0]) {
                if !UserIntegerValue(text, length, &mut digits) {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a user-defined integer literal beyond unsigned long long"),
                    ));
                }
                argument.value = IntegerValue(Some(parameters[0].unqualified_type()), digits);
            } else {
                let mut bytes = [0u8; 16];
                let mut scratch = ByteString::new();
                let parameter = parameters[0].unqualified_type();
                if !cpp_try!(ScanFloatingValueForTarget(
                    text,
                    length,
                    FundamentalType::LongDouble,
                    &mut scratch,
                    &mut bytes,
                    parameter.layout_flags.target(),
                )) {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a floating literal outside constant evaluation"),
                    ));
                }
                if Binary128Type(parameter) {
                    let low = u64::from_ne_bytes(bytes[..8].try_into().unwrap());
                    let high = u64::from_ne_bytes(bytes[8..].try_into().unwrap());
                    argument.value = Binary128Value(Some(parameter), low, high);
                } else {
                    let representation = FloatingRepresentationForTarget(
                        FundamentalType::LongDouble,
                        parameter.layout_flags.target(),
                    );
                    let value = if representation == FundamentalType::Double {
                        LongDouble::from_double(f64::from_ne_bytes(bytes[..8].try_into().unwrap()))
                    } else if LongDouble::PRECISION == 53 {
                        return Ok(self.fail(
                            location,
                            Message::new(
                                c"an x87 constant requires a wider host floating representation",
                            ),
                        ));
                    } else {
                        cpp_try!(crate::compat::load_extended80(
                            u64::from_ne_bytes(bytes[..8].try_into().unwrap()),
                            u16::from_ne_bytes(bytes[8..10].try_into().unwrap()),
                        ))
                    };
                    argument.value = cpp_try!(FloatingValue(parameter, value));
                }
            }
            cpp_try!(arguments.push(argument));
        }
        self.invoke(function, None, arguments.as_slice(), result, location)
    }

    #[inline(never)]
    pub(super) fn conversion_call(
        &mut self,
        expr: Node<'a, Expr>,
        facts: &'a ExprFacts,
        function: &'a FunctionEntity,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        let swap = Swap {
            node: e,
            converted: e.get().facts.get(),
            original: Some(facts),
        };
        cpp_try!(self.stacks_.push_swap(swap));
        self.analyzer_
            .arena_
            .set_ast_link(e, |node| &node.facts, Some(facts));
        let mut object = ConstPlace::zero();
        let located = cpp_try!(self.object_place(e, &mut object));
        let restored = self.stacks_.last_swap().unwrap().converted;
        self.analyzer_
            .arena_
            .set_ast_link(e, |node| &node.facts, restored);
        self.stacks_.pop_swap();
        let home = function
            .base
            .owner
            .get()
            .must()
            .entity
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        if !located
            || (object
                .r#type()
                .must()
                .unqualified_type()
                .class_entity()
                .is_none_or(|c| !ptr::eq(c, home))
                && !cpp_try!(self.adjust_to_base(&mut object, home, e.location)))
        {
            return Ok(false);
        }
        if function.is_virtual.get() {
            return Ok(self.fail(
                e.location,
                Message::new(c"a virtual conversion function in a constant expression"),
            ));
        }
        self.invoke(function, Some(&object), &[], result, e.location)
    }

    pub(super) fn call_value(
        &mut self,
        expr: Node<'a, Expr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        let mut result = ConstEvalResult::zero();
        let called = if let Some(call) = e.downcast::<CallExpr>()
            && e.get().facts.get().must().flags() & kUserLiteral == 0
        {
            cpp_try!(self.call(call, &mut result))
        } else {
            cpp_try!(self.operator_call(e, &mut result))
        };
        if !called {
            return Ok(false);
        }
        if e.get().facts.get().must().category() != ValueCategory::PRValue {
            return self.read(&result.place, out, e.location);
        }
        *out = result.value;
        Ok(true)
    }

    pub(super) fn call_place(
        &mut self,
        expr: Node<'a, Expr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        let mut result = ConstEvalResult::zero();
        let facts = e.get().facts.get().must();
        if facts.category() == ValueCategory::PRValue
            && facts
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .is_some()
        {
            return self.temporary(e, out);
        }
        let called = if let Some(call) = e.downcast::<CallExpr>() {
            cpp_try!(self.call(call, &mut result))
        } else {
            cpp_try!(self.operator_call(e, &mut result))
        };
        if !called {
            return Ok(false);
        }
        *out = result.place;
        Ok(true)
    }

    pub(crate) fn constexpr_candidate(function: &FunctionEntity) -> bool {
        if function.is_constexpr.get()
            || function.implicit.get()
            || (function.defaulted.get() && function.member.get())
        {
            return true;
        }
        if function
            .base
            .name
            .borrow()
            .is_none_or(|name| name.spelling_cstr() != c"addressof")
        {
            return false;
        }
        let ty = function.base.r#type.get().must().canonical_type();
        if ty.param_count() != 1
            || ty.param_list()[0].kind != TypeKind::LValueReference
            || ty.element_type().must().kind != TypeKind::Pointer
            || ty.element_type().must().element.ptr() != ty.param_list()[0].element.ptr()
        {
            return false;
        }
        let mut scopes = function.base.owner.get();
        while let Some(scope) = scopes.filter(|scope| scope.kind == ScopeKind::Namespace) {
            let Some(space) = scope.entity.handle() else {
                return false;
            };
            let space = space.cast::<NamespaceEntity>();
            if space
                .base
                .name
                .borrow()
                .is_some_and(|name| name.spelling_cstr() == c"std")
            {
                return scope
                    .parent
                    .get()
                    .is_some_and(|parent| parent.parent.is_null());
            }
            if !space.is_inline.get() {
                return false;
            }
            scopes = scope.parent.get();
        }
        false
    }

    pub(super) fn evaluable(
        &mut self,
        function: &'a FunctionEntity,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if function.deleted.get() {
            return Ok(self.fail(location, Message::new(c"a call of a deleted function")));
        }
        if !Self::constexpr_candidate(function) {
            return Ok(self.fail(
                location,
                Message::new(c"a call of a function that is not constexpr"),
            ));
        }
        if self.frames_.len().wrapping_sub(self.first_frame_) >= kCallDepth {
            return Ok(self.fail(location, Message::new(c"constexpr calls nested too deeply")));
        }
        if !cpp_try!(self.analyzer_.constexpr_definition(function)) {
            return Ok(self.fail(
                location,
                Message::new(c"a constexpr function called before its definition"),
            ));
        }
        Ok(Self::constexpr_candidate(function)
            || self.fail(
                location,
                Message::new(c"a call of a function that is not constexpr"),
            ))
    }

    #[inline(never)]
    pub(super) fn invoke(
        &mut self,
        function: &'a FunctionEntity,
        object: Option<&ConstPlace<'a>>,
        arguments: &[Argument<'a>],
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !cpp_try!(self.step(location)) {
            return Ok(false);
        }
        let declaration = function;
        let invoked = function.denotes.get().unwrap_or(function);
        if self.cxx20_
            && invoked.is_operator.get()
            && invoked.base.owner.ptr() == self.analyzer_.graph_.global.ptr()
            && matches!(
                invoked.operator_token.get(),
                TokenKind::KW_NEW | TokenKind::KW_DELETE
            )
        {
            return self.allocator_operation(invoked, arguments, result, location);
        }
        if invoked.builtin.get() != BuiltinFunction::None {
            return self.builtin(invoked, arguments, result, location);
        }
        if self.c_static_initializer_
            && invoked.c_linkage.get()
            && !invoked.defined.get()
            && self.hosted_strlen(invoked)
        {
            return self.library_strlen(
                invoked
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .element_type()
                    .must()
                    .unqualified_type(),
                arguments,
                result,
                location,
            );
        }
        if invoked.c_linkage.get() && !invoked.defined.get() && self.hosted_sine(invoked) {
            return self.library_sine(
                invoked
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .element_type()
                    .must()
                    .unqualified_type(),
                arguments,
                result,
                location,
            );
        }
        if invoked.conversion.get()
            && invoked.is_constexpr.get()
            && invoked.base.owner.get().must().kind == ScopeKind::Class
        {
            let owner_class = invoked
                .base
                .owner
                .get()
                .must()
                .entity
                .get_as::<ClassEntity>()
                .must();
            if let Some(closure) = self
                .analyzer_
                .graph_
                .closure_facts_ref(ptr::from_ref(owner_class))
                && closure
                    .conversion
                    .get()
                    .is_some_and(|conv| ptr::eq(conv, invoked))
            {
                let invoker = closure.invoker.handle().must();
                let mut address = ConstPlace::zero();
                if !cpp_try!(self.entity_place(
                    invoker.upcast(),
                    invoker.get().base.r#type.get().must(),
                    &mut address,
                    location,
                )) {
                    return Ok(false);
                }
                result.value = PointerTo(
                    &address,
                    invoked
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .element_type(),
                );
                return Ok(true);
            }
        }
        if invoked.constructor.get() {
            let Some(target) = result.target else {
                return Ok(self.fail(
                    location,
                    Message::new(c"a constructor call without its object"),
                ));
            };
            return self.run_constructor(invoked, &target, arguments, location);
        }
        if self.cxx20_
            && let Some(object) = object
            && matches!(object.root, RootKind::Allocation | RootKind::Object)
        {
            let storage = cpp_try!(self.locate_read(object, location));
            if !storage.found() {
                return Ok(false);
            }
            if self.storage_view_draft(storage).kind == ValueKind::OutsideLifetime {
                return Ok(self.fail(
                    location,
                    Message::new(c"a call on an object outside its lifetime"),
                ));
            }
        }
        if IsAssignment(invoked.copy_kind.get())
            && !UserProvidedFunction(invoked)
            && let Some(object) = object
            && !arguments.is_empty()
        {
            let mut source = ConstPlace::zero();
            if !cpp_try!(
                self.argument_place(
                    &arguments[0],
                    invoked
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .param_list()[0],
                    &mut source,
                    location,
                )
            ) || !cpp_try!(self.copy_subobjects(invoked, object, &source, location))
            {
                return Ok(false);
            }
            result.place = *object;
            return Ok(true);
        }
        if !cpp_try!(self.evaluable(invoked, location)) {
            return Ok(false);
        }
        let locals = self.locals_.len();
        if !cpp_try!(self.bind_parameters(declaration, arguments, location)) {
            return Ok(false);
        }
        if let Some(object) = object
            && !cpp_try!(self.bind_closure_captures(invoked, object, location))
        {
            return Ok(false);
        }
        let returns = invoked
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        let held = if returns.kind == TypeKind::LValueReference
            || returns.kind == TypeKind::RValueReference
        {
            0
        } else if IsComplex(returns) {
            2
        } else if LaneVector(returns) {
            returns.unqualified_type().bound as u32
        } else {
            0
        };
        result.held = if held != 0 {
            cpp_try!(
                self.arena_
                    .alloc_slice_fill(held as usize, ConstValueDraft::zero())
            )
        } else {
            TaggedPoolAddr::NULL
        };
        let mut callee = self.region();
        callee.locals = locals;
        let done = if self.folding_ {
            let mut folding = FoldingScope::new(self, false);
            cpp_try!(folding.invoke_body(invoked, object, locals, result, location))
        } else {
            cpp_try!(self.invoke_body(invoked, object, locals, result, location))
        };
        self.end_parameters(invoked, locals);
        Ok(cpp_try!(self.release(&callee)) && done && self.valid_pointer(&result.value, location))
    }

    pub(super) fn invoke_body(
        &mut self,
        function: &'a FunctionEntity,
        object: Option<&ConstPlace<'a>>,
        first_local: usize,
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let scalar = object.is_none() && ConstantMemo::scalar_signature(function);
        if scalar && self.memo_.is_null() {
            self.memo_.reset(Some(cpp_try!(Owned::try_new_with(|| Ok::<
                _,
                crate::compat::BadAlloc,
            >(
                ConstantMemo::new()
            )))));
        }
        let eligible = scalar && cpp_try!(self.memo_.get_mut().must().eligible(function));
        let mut arguments = SmallList::<u64, 8>::new();
        if eligible {
            for i in 0..function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_count()
            {
                let parameter = self.locals_.at(first_local.wrapping_add(i as usize)).place;
                let value = self.pool_get(self.objects_.at(parameter.object as usize).value);
                cpp_try!(arguments.push(value.bits()));
                cpp_try!(arguments.push(value.high_bits()));
            }
        }
        if eligible
            && let Some(known) = self
                .memo_
                .get_mut()
                .must()
                .cached_call(function, arguments.as_slice())
        {
            if !self.reuse_call(known.steps, known.depth, location) {
                return Ok(false);
            }
            result.value = known.value;
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.analyzer_.graph_.constant_call_reuses.set(
                    self.analyzer_
                        .graph_
                        .constant_call_reuses
                        .get()
                        .wrapping_add(1),
                );
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.analyzer_
                    .graph_
                    .constant_call_reuses
                    .update(|mut counter| *counter.pre_increment());
            }
            return Ok(true);
        }
        let frame = Frame {
            function: Some(function),
            has_this: object.is_some(),
            self_place: object.copied().unwrap_or_else(ConstPlace::zero),
            first_local,
            peak_depth: self.frames_.len().wrapping_add(1),
        };
        let parent_depth = self.frames_.len();
        let first_step = self.steps_;
        let source_uses = self.source_site_uses_;
        cpp_try!(self.frames_.push(frame));
        let swaps = Self::suspend_swaps(self.analyzer_.arena_, self.stacks_);
        let mut lexical_site = SourceSiteScope::new(self, Self::kNoSourceSite, true);
        let done = cpp_try!(lexical_site.body(function, result, location));
        lexical_site.resume_swaps(swaps);
        let peak = lexical_site.frames_.last().unwrap().peak_depth;
        lexical_site.frames_.pop();
        if lexical_site.frames_.len() > lexical_site.first_frame_ {
            let mut frame = lexical_site.frames_.last().unwrap();
            frame.peak_depth = frame.peak_depth.max(peak);
            lexical_site
                .frames_
                .set_at(lexical_site.frames_.len() - 1, frame);
        }
        if eligible
            && done
            && !lexical_site.incomplete_class_
            && result.value.kind == ValueKind::Integer
            && source_uses == lexical_site.source_site_uses_
        {
            let steps = lexical_site.steps_.wrapping_sub(first_step);
            let depth = peak.wrapping_sub(parent_depth);
            let remembered = cpp_try!(lexical_site.memo_.get_mut().must().remember(
                function,
                arguments.as_slice(),
                &ConstantCallResult {
                    value: result.value,
                    steps,
                    depth,
                },
            ));
            if remembered {
                #[cfg(not(feature = "telemetry-off"))]
                {
                    lexical_site.analyzer_.graph_.constant_call_builds.set(
                        lexical_site
                            .analyzer_
                            .graph_
                            .constant_call_builds
                            .get()
                            .wrapping_add(1),
                    );
                }
                #[cfg(feature = "telemetry-off")]
                {
                    lexical_site
                        .analyzer_
                        .graph_
                        .constant_call_builds
                        .update(|mut counter| *counter.pre_increment());
                }
            }
        }
        Ok(done)
    }
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    fn eval_converted_arg(
        &mut self,
        argument: &Argument<'a>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(expr) = argument.expr else {
            return Ok(false);
        };
        let conv = argument.conversion.map(Conversion::as_view);
        self.converted(expr, conv, out)
    }

    #[inline(never)]
    pub(super) fn builtin(
        &mut self,
        function: &'a FunctionEntity,
        arguments: &[Argument<'a>],
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = function.base.r#type.get().must().canonical_type();
        match function.builtin.get() {
            BuiltinFunction::Expect => {
                let mut value = ConstValueDraft::zero();
                let mut expected = ConstValueDraft::zero();
                if arguments.len() != 2
                    || !cpp_try!(self.eval_converted_arg(&arguments[0], &mut value))
                    || !cpp_try!(self.eval_converted_arg(&arguments[1], &mut expected))
                    || !cpp_try!(self.convert_scalar(
                        &mut value,
                        ty.element_type().must(),
                        location,
                    ))
                {
                    return Ok(false);
                }
                result.value = value;
                Ok(true)
            }
            BuiltinFunction::Strlen => self.library_strlen(
                ty.element_type().must().unqualified_type(),
                arguments,
                result,
                location,
            ),
            BuiltinFunction::Library => {
                let name = function.label.as_bytes().unwrap_or(&[]);
                if cpp_try!(self.library_comparison(function, arguments, result, location))
                    || cpp_try!(self.library_floating(function, arguments, result, location))
                {
                    return Ok(self.failure_.is_none());
                }
                let integer = name == b"__builtin_abs"
                    || name == b"__builtin_labs"
                    || name == b"__builtin_llabs";
                let floating = name.starts_with(b"__builtin_fabs");
                let mut value = ConstValueDraft::zero();
                if (!integer && !floating)
                    || arguments.len() != 1
                    || !cpp_try!(self.eval_converted_arg(&arguments[0], &mut value))
                {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a builtin function that is not a constant expression"),
                    ));
                }
                let result_type = ty.element_type().must().unqualified_type();
                if floating && value.kind == ValueKind::Binary128 {
                    result.value = value;
                    result.value.set_type(Some(result_type));
                    result.value.set_high_bits(value.high_bits() & !(1 << 63));
                    return Ok(true);
                }
                if floating && value.kind == ValueKind::Floating {
                    result.value =
                        cpp_try!(FloatingValue(result_type, value.floating().value.abs()));
                    return Ok(true);
                }
                let mut kind = IntegralKind::new(0, false, false, false);
                if !integer
                    || value.kind != ValueKind::Integer
                    || !IntegralKindOf(result_type, &mut kind)
                {
                    return Ok(self.fail(
                        location,
                        Message::new(c"an absolute value of no arithmetic constant"),
                    ));
                }
                let mut out_val = IntegerValue(Some(result_type), value.bits());
                if (value.bits() as i64) < 0 {
                    let mut negated = out_val.bits();
                    if !IntegralOperation(TokenKind::OP_MINUS, kind, 0, value.bits(), &mut negated)
                    {
                        return Ok(
                            self.fail(location, Message::new(c"an absolute value that overflows"))
                        );
                    }
                    out_val.set_bits(negated);
                }
                result.value = out_val;
                Ok(true)
            }
            _ => Ok(self.fail(
                location,
                Message::new(c"a builtin function that is not a constant expression"),
            )),
        }
    }

    pub(super) fn library_comparison(
        &mut self,
        function: &'a FunctionEntity,
        arguments: &[Argument<'a>],
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let name = function.label.as_bytes().unwrap_or(&[]);
        let bounded = name == b"__builtin_strncmp";
        if !bounded && name != b"__builtin_strcmp" {
            return Ok(false);
        }
        let mut left = ConstValueDraft::zero();
        let mut right = ConstValueDraft::zero();
        let mut limit = ConstValueDraft::zero();
        if arguments.len() != (if bounded { 3 } else { 2 }) {
            return Ok(true);
        }
        if !cpp_try!(self.eval_converted_arg(&arguments[0], &mut left))
            || !cpp_try!(self.eval_converted_arg(&arguments[1], &mut right))
            || (bounded && !cpp_try!(self.eval_converted_arg(&arguments[2], &mut limit)))
        {
            return Ok(true);
        }
        if left.kind != ValueKind::Pointer || right.kind != ValueKind::Pointer {
            self.fail(
                location,
                Message::new(c"a string comparison of no constant strings"),
            );
            return Ok(true);
        }
        let mut answer = 0i64;
        let mut i = 0u64;
        while !bounded || i < limit.bits() {
            let mut a = ConstValueDraft::zero();
            let mut b = ConstValueDraft::zero();
            if !cpp_try!(self.step(location))
                || !cpp_try!(self.read(
                    &PlaceOf(&left, left.r#type().and_then(Type::element_type)),
                    &mut a,
                    location,
                ))
                || !cpp_try!(self.read(
                    &PlaceOf(&right, right.r#type().and_then(Type::element_type)),
                    &mut b,
                    location,
                ))
            {
                return Ok(true);
            }
            let x = a.bits() & 0xff;
            let y = b.bits() & 0xff;
            if x != y || x == 0 {
                answer = if x < y {
                    -1
                } else if x > y {
                    1
                } else {
                    0
                };
                break;
            }
            if !cpp_try!(self.advance(&mut left, 1, location))
                || !cpp_try!(self.advance(&mut right, 1, location))
            {
                return Ok(true);
            }
            i = i.wrapping_add(1);
        }
        result.value = IntegerValue(
            Some(
                function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .element_type()
                    .must()
                    .unqualified_type(),
            ),
            ConvertIntegral(answer as u64, IntegralKind::new(32, true, false, false)),
        );
        Ok(true)
    }

    pub(super) fn library_floating(
        &mut self,
        function: &'a FunctionEntity,
        arguments: &[Argument<'a>],
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let full = function.label.as_bytes().unwrap_or(&[]);
        if !full.starts_with(b"__builtin_") {
            return Ok(false);
        }
        let name = &full[10..];
        let length = name.len();
        let base = if length != 0
            && (name[length - 1] == b'f' || name[length - 1] == b'l')
            && !name.starts_with(b"copysign")
        {
            length - 1
        } else {
            length
        };
        if base == 3 && name.starts_with(b"fma") {
            return self.library_fma(
                function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .element_type()
                    .must()
                    .unqualified_type(),
                arguments,
                result,
                location,
            );
        }
        if base == 3 && name.starts_with(b"sin") {
            cpp_try!(
                self.library_sine(
                    function
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .element_type()
                        .must()
                        .unqualified_type(),
                    arguments,
                    result,
                    location,
                )
            );
            return Ok(true);
        }
        let copysign = name.starts_with(b"copysign") && (length == 8 || length == 9);
        let maximum = base == 4 && name.starts_with(b"fmax");
        let minimum = base == 4 && name.starts_with(b"fmin");
        if !copysign && !maximum && !minimum {
            return Ok(false);
        }
        let mut x = ConstValueDraft::zero();
        let mut y = ConstValueDraft::zero();
        if arguments.len() != 2
            || !cpp_try!(self.eval_converted_arg(&arguments[0], &mut x))
            || !cpp_try!(self.eval_converted_arg(&arguments[1], &mut y))
        {
            return Ok(true);
        }
        if x.kind == ValueKind::Binary128 || y.kind == ValueKind::Binary128 {
            let target = function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must()
                .unqualified_type();
            if !cpp_try!(self.convert_scalar(&mut x, target, location))
                || !cpp_try!(self.convert_scalar(&mut y, target, location))
            {
                return Ok(true);
            }
            if x.kind != ValueKind::Binary128 || y.kind != ValueKind::Binary128 {
                self.fail(
                    location,
                    Message::new(c"a floating builtin with incompatible representations"),
                );
                return Ok(true);
            }
            let a = binary128::Bits {
                low: x.bits(),
                high: x.high_bits(),
            };
            let b = binary128::Bits {
                low: y.bits(),
                high: y.high_bits(),
            };
            if copysign {
                result.value = x;
                result
                    .value
                    .set_high_bits((x.high_bits() & !(1 << 63)) | (y.high_bits() & (1 << 63)));
            } else if binary128::nan(a) {
                result.value = y;
            } else if binary128::nan(b) {
                result.value = x;
            } else {
                result.value = if Binary128Comparison(
                    if maximum {
                        TokenKind::OP_GT
                    } else {
                        TokenKind::OP_LT
                    },
                    &x,
                    &y,
                ) {
                    x
                } else {
                    y
                };
            }
            return Ok(true);
        }
        if x.kind != ValueKind::Floating || y.kind != ValueKind::Floating {
            self.fail(
                location,
                Message::new(c"a floating builtin of no floating constants"),
            );
            return Ok(true);
        }
        let value = if copysign {
            x.floating().value.copy_sign(y.floating().value)
        } else if maximum {
            x.floating().value.maximum(y.floating().value)
        } else {
            x.floating().value.minimum(y.floating().value)
        };
        result.value = cpp_try!(FloatingValue(
            function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must()
                .unqualified_type(),
            value,
        ));
        Ok(true)
    }

    fn hosted_strlen(&self, function: &FunctionEntity) -> bool {
        if !self.analyzer_.hosted()
            || function.base.owner.ptr() != self.analyzer_.graph_.global.ptr()
            || function.label.as_bytes() != Some(b"strlen")
        {
            return false;
        }
        let signature = function.base.r#type.get().must().canonical_type();
        if signature.param_count() != 1
            || signature.variadic
            || !IsIntegralType(signature.element_type().must())
            || signature.param_list()[0].kind != TypeKind::Pointer
        {
            return false;
        }
        let mut result = IntegralKind::new(0, false, false, false);
        IntegralKindOf(signature.element_type().must(), &mut result);
        let element = signature.param_list()[0].element_type().must();
        result.bits == u32::from(self.analyzer_.types_.layout().pointer_bytes) * 8
            && !result.is_signed
            && element.cv == kConst
            && element.kind == TypeKind::Fundamental
            && element.fundamental == FundamentalType::Char
    }

    pub(super) fn library_strlen(
        &mut self,
        result_type: &'a Type,
        arguments: &[Argument<'a>],
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let mut pointer = ConstValueDraft::zero();
        if arguments.len() != 1
            || !cpp_try!(self.eval_converted_arg(&arguments[0], &mut pointer))
            || pointer.kind != ValueKind::Pointer
        {
            return Ok(false);
        }
        let mut length = 0u64;
        loop {
            let mut unit = ConstValueDraft::zero();
            if !cpp_try!(self.step(location))
                || !cpp_try!(self.read(
                    &PlaceOf(&pointer, pointer.r#type().and_then(Type::element_type)),
                    &mut unit,
                    location,
                ))
            {
                return Ok(false);
            }
            if unit.bits() == 0 {
                break;
            }
            length = length.wrapping_add(1);
            if !cpp_try!(self.advance(&mut pointer, 1, location)) {
                return Ok(false);
            }
        }
        result.value = IntegerValue(Some(result_type), length);
        Ok(true)
    }

    pub(super) fn hosted_sine(&self, function: &FunctionEntity) -> bool {
        if !self.analyzer_.hosted()
            || function.base.owner.ptr() != self.analyzer_.graph_.global.ptr()
        {
            return false;
        }
        let Some(label) = function.label.as_bytes() else {
            return false;
        };
        if !label.starts_with(b"sin") {
            return false;
        }
        let signature = function.base.r#type.get().must().canonical_type();
        let target = signature.element_type().must().unqualified_type();
        if signature.param_count() != 1
            || signature.variadic
            || !ptr::eq(target, signature.param_list()[0].unqualified_type())
            || target.kind != TypeKind::Fundamental
        {
            return false;
        }
        let positions = self.analyzer_.source_positions();
        (if target.fundamental == FundamentalType::Double {
            label == b"sin"
        } else if target.fundamental == FundamentalType::Float {
            label == b"sinf"
        } else {
            target.fundamental == FundamentalType::LongDouble && label == b"sinl"
        }) && positions.is_some_and(|positions| {
            function
                .parameters
                .get()
                .is_some_and(|params| positions.in_system_header(params.location))
        })
    }

    pub(super) fn library_sine(
        &mut self,
        target: &'a Type,
        arguments: &[Argument<'a>],
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if arguments.len() != 1 {
            return Ok(self.fail(
                location,
                Message::new(c"a sine with the wrong number of arguments"),
            ));
        }
        let mut input = ConstValueDraft::zero();
        if arguments[0].valued {
            input = arguments[0].value;
        } else if !cpp_try!(self.eval_converted_arg(&arguments[0], &mut input)) {
            return Ok(false);
        }
        if !cpp_try!(self.convert_scalar(&mut input, target, location)) {
            return Ok(false);
        }
        result.value = cpp_try!(ConstantSine(&input));
        Ok(result.value.kind != ValueKind::Indeterminate
            || self.fail(
                location,
                Message::new(c"a sine outside its constant range or supported precision"),
            ))
    }

    pub(super) fn library_fma(
        &mut self,
        target: &'a Type,
        arguments: &[Argument<'a>],
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if arguments.len() != 3 {
            self.fail(
                location,
                Message::new(c"a fused multiply-add with the wrong number of arguments"),
            );
            return Ok(true);
        }
        let mut inputs = [binary128::Bits::default(); 3];
        for (i, argument) in arguments.iter().enumerate() {
            let mut value = ConstValueDraft::zero();
            if !cpp_try!(self.eval_converted_arg(argument, &mut value))
                || !cpp_try!(self.convert_scalar(&mut value, target, location))
            {
                return Ok(true);
            }
            if value.kind == ValueKind::Binary128 {
                inputs[i] = binary128::Bits {
                    low: value.bits(),
                    high: value.high_bits(),
                };
            } else if value.kind != ValueKind::Floating
                || !cpp_try!(binary128::from_host(value.floating().value, &mut inputs[i]))
            {
                self.fail(
                    location,
                    Message::new(c"a fused multiply-add of no floating constants"),
                );
                return Ok(true);
            }
        }

        let representation =
            FloatingRepresentationForTarget(target.fundamental, target.layout_flags.target());
        let binary32 = InterchangeFormat {
            precision: 24,
            max_exponent: 127,
        };
        let binary64 = InterchangeFormat {
            precision: 53,
            max_exponent: 1023,
        };
        let format = match representation {
            FundamentalType::Float => &binary32,
            FundamentalType::Double => &binary64,
            FundamentalType::LongDouble => &kExtended80,
            _ => &kBinary128,
        };
        let mut answer = binary128::Bits::default();
        if !cpp_try!(binary128::fused_multiply_add(
            inputs[0],
            inputs[1],
            inputs[2],
            format,
            &mut answer
        )) {
            self.fail(
                location,
                Message::new(c"a fused multiply-add outside its constant range"),
            );
            return Ok(true);
        }

        if Binary128Type(target) {
            result.value = Binary128Value(Some(target), answer.low, answer.high);
        } else if representation == FundamentalType::Float {
            let value = LongDouble::from_float(f32::from_bits(answer.low as u32));
            result.value = cpp_try!(FloatingValue(target, value));
        } else if representation == FundamentalType::Double {
            let value = LongDouble::from_double(f64::from_bits(answer.low));
            result.value = cpp_try!(FloatingValue(target, value));
        } else {
            if LongDouble::PRECISION == 53 {
                self.fail(
                    location,
                    Message::new(c"an x87 constant requires a wider host floating representation"),
                );
                return Ok(true);
            }
            let value = cpp_try!(crate::compat::load_extended80(
                answer.low,
                answer.high as u16,
            ));
            result.value = cpp_try!(FloatingValue(target, value));
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn bind_parameters(
        &mut self,
        function: &'a FunctionEntity,
        arguments: &[Argument<'a>],
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let count = arguments.len() as u32;
        let ty = function.base.r#type.get().must().canonical_type();
        if count > ty.param_count() && !ty.variadic {
            return Ok(self.fail(
                location,
                Message::new(c"a call with more arguments than parameters"),
            ));
        }
        for i in ty.param_count()..count {
            let extra = arguments[i as usize];
            if extra.valued || extra.bound {
                continue;
            }
            let extra_expr = extra.expr.must();
            let facts = WithoutParentheses(extra_expr).get().facts.get();
            let mut value = ConstValueDraft::zero();
            if let Some(facts) = facts
                && let Some(fact_ty) = facts.r#type.get()
                && fact_ty.unqualified_type().class_entity().is_some()
            {
                let mut place = ConstPlace::zero();
                if !cpp_try!(self.new_object(
                    fact_ty,
                    &mut place,
                    location,
                    ObjectStorage::Temporary,
                )) || !cpp_try!(self.initialize_from(extra_expr, extra.conversion, &place))
                {
                    return Ok(false);
                }
                cpp_try!(self.register_temporary(&place, location));
            } else if !cpp_try!(self.eval_converted_arg(&extra, &mut value)) {
                return Ok(false);
            }
        }
        let mut entities = SmallList::<Option<GraphRef<'a, Entity>>, 8>::new();
        let definition = function.denotes.get().unwrap_or(function);
        let mut bindings = definition
            .scope
            .get()
            .and_then(|scope| scope.bindings.get());
        while let Some(binding) = bindings {
            if binding.kind == BindingKind::Parameter {
                cpp_try!(entities.push(binding.entity.handle()));
            }
            bindings = binding.next.get();
        }
        let mut bound = SmallList::<Local<'a>, 8>::new();
        for (index, &parameter) in ty.param_list().iter().enumerate() {
            let i = index as u32;
            let entity = entities.as_slice().get(index).copied().flatten();
            let mut argument = Argument::zero();
            let mut site = SourceSiteScope::new(
                self,
                if i < count {
                    Self::kNoSourceSite
                } else {
                    location
                },
                false,
            );
            if i < count {
                argument = arguments[index];
            } else {
                let Some(default_expr) = cpp_try!(site.analyzer_.default_argument(function, i))
                else {
                    return Ok(site.fail(
                        location,
                        Message::new(c"a call without an argument for a parameter"),
                    ));
                };
                argument.expr = Some(default_expr);
                argument.conversion = RecordedConversion(default_expr);
            }
            let mut local = Local {
                entity,
                place: ConstPlace::zero(),
            };
            if parameter.kind == TypeKind::LValueReference
                || parameter.kind == TypeKind::RValueReference
            {
                if !cpp_try!(site.argument_place(&argument, parameter, &mut local.place, location))
                {
                    return Ok(false);
                }
                cpp_try!(bound.push(local));
                continue;
            }
            let object = if let Some(entity) = entity
                && let Some(entity_ty) = entity.get().r#type.get()
                && entity_ty.kind != TypeKind::LValueReference
                && entity_ty.kind != TypeKind::RValueReference
                && entity_ty.kind != TypeKind::Array
                && entity_ty.kind != TypeKind::Function
            {
                entity_ty
            } else {
                parameter
            };
            let mut value = ConstValueDraft::zero();
            if let Some(cls) = parameter.unqualified_type().class_entity() {
                if !cpp_try!(site.new_object(
                    object,
                    &mut local.place,
                    location,
                    ObjectStorage::Temporary,
                )) {
                    return Ok(false);
                }
                if argument.bound {
                    let mut source = ConstValueDraft::zero();
                    if !cpp_try!(site.read(&argument.place, &mut source, location))
                        || !cpp_try!(site.write(&local.place, &source, location))
                    {
                        return Ok(false);
                    }
                } else if let Some(arg_expr) = argument.expr
                    && let Some(list) = WithoutParentheses(arg_expr).downcast::<BracedInitList>()
                    && site
                        .analyzer_
                        .initializer_list_element(Some(parameter))
                        .is_some()
                {
                    // The written list's facts can name the enclosing object.
                    // Bind its backing-array view directly to this parameter.
                    if !cpp_try!(site.list_object(cls, &local.place, list, location)) {
                        return Ok(false);
                    }
                } else if !cpp_try!(site.initialize_from(
                    argument.expr.must(),
                    argument.conversion,
                    &local.place,
                )) {
                    return Ok(false);
                }
                if cls
                    .destructor
                    .get()
                    .is_some_and(|destructor| !destructor.trivial.get())
                {
                    cpp_try!(site.register_temporary(&local.place, location));
                }
                cpp_try!(bound.push(local));
                continue;
            }
            if argument.valued {
                value = argument.value;
            } else if argument.bound {
                if !cpp_try!(site.read(&argument.place, &mut value, location)) {
                    return Ok(false);
                }
            } else if !cpp_try!(site.eval_converted_arg(&argument, &mut value)) {
                return Ok(false);
            }
            if !cpp_try!(site.convert_scalar(&mut value, parameter, location))
                || !cpp_try!(site.new_object(
                    object,
                    &mut local.place,
                    location,
                    ObjectStorage::Complete,
                ))
            {
                return Ok(false);
            }
            value.flags &= !kValueZeroed;
            if !cpp_try!(site.write(&local.place, &value, location)) {
                return Ok(false);
            }
            cpp_try!(bound.push(local));
        }
        for &local in &bound {
            cpp_try!(self.locals_.push(local));
        }
        Ok(true)
    }

    pub(super) fn end_parameters(&mut self, function: &'a FunctionEntity, first: usize) {
        let ty = function.base.r#type.get().must().canonical_type();
        let mut i = 0u32;
        while i < ty.param_count() && first.wrapping_add(i as usize) < self.locals_.len() {
            let place = self.locals_.at(first.wrapping_add(i as usize)).place;
            let parameter = ty.param_list()[i as usize];
            if parameter.kind != TypeKind::LValueReference
                && parameter.kind != TypeKind::RValueReference
                && place.root == RootKind::Object
                && (place.object as usize) < self.objects_.len()
                && self.objects_.at(place.object as usize).temporary == 0
            {
                self.stacks_
                    .generation
                    .set(self.stacks_.generation.get().wrapping_add(1));
                let mut object = self.objects_.at(place.object as usize);
                object.generation = self.stacks_.generation.get();
                self.objects_.set_at(place.object as usize, object);
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline(never)]
    pub(super) fn body(
        &mut self,
        function: &'a FunctionEntity,
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(compound) = function
            .body
            .borrow()
            .and_then(|definition| definition.body.get())
        else {
            return Ok(function.constructor.get()
                || self.fail(
                    location,
                    Message::new(c"a constexpr function without a body"),
                ));
        };
        let mut flow = Flow::Next;
        if !cpp_try!(self.compound(compound, &mut flow, result)) {
            return Ok(false);
        }
        if flow == Flow::Return
            || function.constructor.get()
            || IsVoid(
                function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .element_type()
                    .must(),
            )
        {
            return Ok(true);
        }
        Ok(self.fail(
            location,
            Message::new(c"a constexpr function flows off its end"),
        ))
    }

    pub(super) fn compound(
        &mut self,
        block: Node<'a, CompoundStmt>,
        flow: &mut Flow,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let scope = self.region();
        let mut done = true;
        for item in block.get().items.iter() {
            let statement = self.region();
            if !cpp_try!(self.execute(item, flow, result)) {
                done = false;
                break;
            }
            if !Declares(item) && !cpp_try!(self.release(&statement)) {
                done = false;
                break;
            }
            if *flow != Flow::Next {
                break;
            }
        }
        Ok(cpp_try!(self.release(&scope)) && done)
    }

    pub(super) fn execute_substatement(
        &mut self,
        stmt: Node<'a, Stmt>,
        flow: &mut Flow,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if !self.analyzer_.cxx20_.get() || !Declares(stmt) {
            return self.execute(stmt, flow, result);
        }
        let scope = self.region();
        let done = cpp_try!(self.execute(stmt, flow, result));
        Ok(cpp_try!(self.release(&scope)) && done)
    }

    pub(super) fn execute(
        &mut self,
        stmt: Node<'a, Stmt>,
        flow: &mut Flow,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if !cpp_try!(self.step(stmt.location)) {
            return Ok(false);
        }
        if let Some(seeking) = self.seeking_ {
            match stmt.kind {
                StmtKind::Compound => {
                    return self.compound(stmt.cast::<CompoundStmt>(), flow, result);
                }
                StmtKind::Case | StmtKind::Default | StmtKind::Labeled => {
                    let inner = if stmt.kind == StmtKind::Case {
                        stmt.cast::<CaseStmt>().get().body.get().must()
                    } else {
                        stmt.cast::<LabeledStmt>().get().body.get().must()
                    };
                    if stmt == seeking {
                        self.seeking_ = None;
                    }
                    return self.execute(inner, flow, result);
                }
                _ => return Ok(true),
            }
        }
        let statement = self.region();
        let location = stmt.location;
        match stmt.kind {
            StmtKind::Ambiguous => self.execute(AmbiguousStmt::reading(stmt.cast()), flow, result),
            StmtKind::Compound => self.compound(stmt.cast::<CompoundStmt>(), flow, result),
            StmtKind::Expression => {
                let expr = stmt.cast::<ExpressionStmt>().get().expression.get();
                Ok(expr.is_none() || cpp_try!(self.discard_full_expression(expr)))
            }
            StmtKind::Declaration => self.declaration(
                stmt.cast::<DeclarationStmt>()
                    .get()
                    .declaration
                    .get()
                    .must(),
            ),
            StmtKind::If => {
                let branch = stmt.cast::<IfStmt>();
                let mut selected = false;
                let mut done =
                    cpp_try!(self.condition(&branch.get().condition, &mut selected, location));
                if done && selected {
                    done = cpp_try!(self.execute_substatement(
                        branch.get().then_branch.get().must(),
                        flow,
                        result,
                    ));
                } else if done && !LiveElse(branch.get()).is_null() {
                    done = cpp_try!(self.execute_substatement(
                        branch.get().else_branch.get().must(),
                        flow,
                        result,
                    ));
                }
                Ok(cpp_try!(self.release(&statement)) && done)
            }
            StmtKind::While => {
                let lp = stmt.cast::<ConditionalLoopStmt>().get();
                loop {
                    let iteration = self.region();
                    let mut selected = false;
                    let mut leave = false;
                    if !cpp_try!(self.step(location))
                        || !cpp_try!(self.condition(&lp.condition, &mut selected, location))
                    {
                        return Ok(false);
                    }
                    if !selected {
                        break;
                    }
                    if !cpp_try!(self.loop_body(lp.body.get().must(), flow, &mut leave, result,)) {
                        return Ok(false);
                    }
                    if !cpp_try!(self.release(&iteration)) {
                        return Ok(false);
                    }
                    if leave {
                        break;
                    }
                }
                self.release(&statement)
            }
            StmtKind::Do => {
                let lp = stmt.cast::<DoStmt>().get();
                loop {
                    let iteration = self.region();
                    let mut selected = false;
                    let mut leave = false;
                    if !cpp_try!(self.step(location))
                        || !cpp_try!(
                            self.loop_body(lp.body.get().must(), flow, &mut leave, result,)
                        )
                    {
                        return Ok(false);
                    }
                    if leave {
                        break;
                    }
                    if !cpp_try!(
                        self.test_full_expression(lp.condition.get().must(), &mut selected,)
                    ) {
                        return Ok(false);
                    }
                    if !cpp_try!(self.release(&iteration)) {
                        return Ok(false);
                    }
                    if !selected {
                        break;
                    }
                }
                self.release(&statement)
            }
            StmtKind::For => {
                let lp = stmt.cast::<ForStmt>().get();
                let mut done = if let Some(init_decl) = lp.init_declaration.get() {
                    cpp_try!(self.declaration(init_decl))
                } else {
                    lp.init_expression.is_null()
                        || cpp_try!(self.discard_full_expression(lp.init_expression.get()))
                };
                while done {
                    let iteration = self.region();
                    let mut selected = true;
                    let mut leave = false;
                    if !cpp_try!(self.step(location)) {
                        done = false;
                        break;
                    }
                    if let Some(cond) = lp.condition.get()
                        && !cpp_try!(self.condition(cond.get(), &mut selected, location))
                    {
                        done = false;
                        break;
                    }
                    if !selected {
                        break;
                    }
                    if !cpp_try!(self.loop_body(lp.body.get().must(), flow, &mut leave, result,)) {
                        done = false;
                        break;
                    }
                    if leave {
                        break;
                    }
                    if let Some(iter) = lp.iteration.get()
                        && !cpp_try!(self.discard_full_expression(Some(iter)))
                    {
                        done = false;
                        break;
                    }
                    if !cpp_try!(self.release(&iteration)) {
                        return Ok(false);
                    }
                }
                Ok(cpp_try!(self.release(&statement)) && done)
            }
            StmtKind::Switch => self.switch_statement(stmt.cast(), flow, result),
            StmtKind::RangeFor => self.range_for(stmt.cast(), flow, result),
            StmtKind::Try => self.execute_substatement(
                stmt.cast::<TryStmt>().get().body.get().must().upcast(),
                flow,
                result,
            ),
            StmtKind::Case => self.execute(
                stmt.cast::<CaseStmt>().get().body.get().must(),
                flow,
                result,
            ),
            StmtKind::Default | StmtKind::Labeled => self.execute(
                stmt.cast::<LabeledStmt>().get().body.get().must(),
                flow,
                result,
            ),
            StmtKind::Break => {
                *flow = Flow::Break;
                Ok(true)
            }
            StmtKind::Continue => {
                *flow = Flow::Continue;
                Ok(true)
            }
            StmtKind::Return => {
                let first = self.temporary_mark();
                if !cpp_try!(self.returned(stmt.cast::<ValueStmt>(), result))
                    || !cpp_try!(self.end_full_expression(first))
                {
                    return Ok(false);
                }
                *flow = Flow::Return;
                Ok(true)
            }
            _ => Ok(self.fail(
                location,
                Message::new(c"a statement that is not allowed in a constexpr function"),
            )),
        }
    }

    #[inline(never)]
    pub(super) fn range_for(
        &mut self,
        stmt: Node<'a, RangeForStmt>,
        flow: &mut Flow,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let location = stmt.base_.location;
        let Some(facts) = stmt.get().facts.get() else {
            return Ok(self.fail(
                location,
                Message::new(c"a range-based for statement outside constant evaluation"),
            ));
        };
        let declare = |this: &mut Self,
                       declarator: &'a InitDeclarator|
         -> Result<bool, AnalyzerFailure> {
            let Some(binding) = declarator.declared.get() else {
                return Ok(false);
            };
            if binding.kind != BindingKind::Variable {
                return Ok(false);
            }
            let entity = binding.entity.handle().must();
            let init =
                VariableInitializer(Some(entity), declarator.initializer.get().map(RefNode::get));
            this.local_variable(entity.cast::<VariableEntity>(), init, location)
        };
        let statement = self.region();
        if let Some(range) = facts.range.get()
            && !cpp_try!(declare(self, range))
        {
            return Ok(false);
        }
        if !cpp_try!(declare(self, facts.begin.get().must())) {
            return Ok(false);
        }
        if let Some(end) = facts.end.get()
            && !cpp_try!(declare(self, end))
        {
            return Ok(false);
        }
        loop {
            let iteration = self.region();
            let mut selected = false;
            let mut leave = false;
            if !cpp_try!(self.step(location))
                || !cpp_try!(
                    self.test_full_expression(facts.condition.node().must(), &mut selected,)
                )
            {
                return Ok(false);
            }
            if !selected {
                break;
            }
            if !cpp_try!(declare(self, &facts.declaration))
                || !cpp_try!(
                    self.loop_body(stmt.get().body.get().must(), flow, &mut leave, result,)
                )
            {
                return Ok(false);
            }
            if leave {
                break;
            }
            if self.analyzer_.cxx20_.get() && !cpp_try!(self.release(&iteration)) {
                return Ok(false);
            }
            if !cpp_try!(self.discard_full_expression(facts.increment.node()))
                || !cpp_try!(self.release(&iteration))
            {
                return Ok(false);
            }
        }
        self.release(&statement)
    }

    pub(super) fn loop_body(
        &mut self,
        body: Node<'a, Stmt>,
        flow: &mut Flow,
        leave: &mut bool,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if !cpp_try!(self.execute_substatement(body, flow, result)) {
            return Ok(false);
        }
        if *flow == Flow::Break {
            *flow = Flow::Next;
            *leave = true;
        } else if *flow == Flow::Continue {
            *flow = Flow::Next;
        } else if *flow == Flow::Return {
            *leave = true;
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn switch_statement(
        &mut self,
        stmt: Node<'a, ConditionalLoopStmt>,
        flow: &mut Flow,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let statement = self.region();
        let first = self.temporary_mark();
        let mut value = ConstValueDraft::zero();
        let written = &stmt.get().condition;
        let location = stmt.base_.location;
        if let Some(decl) = written.declaration.get() {
            let decl = decl.get();
            let Some(variable) = decl
                .declared
                .get()
                .and_then(|binding| binding.entity.handle())
                .map(GraphRef::cast::<VariableEntity>)
            else {
                return Ok(false);
            };
            let mut place = ConstPlace::zero();
            if !cpp_try!(self.local_variable(
                variable,
                decl.initializer.get().map(RefNode::get),
                location,
            )) || !self.local(variable.upcast(), &mut place)
                || !cpp_try!(self.read(&place, &mut value, location))
            {
                return Ok(false);
            }
            if let Some(conversion) = decl.conversion.get()
                && let Some(conv_result) = conversion.result.borrow()
                && !cpp_try!(self.convert_scalar(&mut value, conv_result, location))
            {
                return Ok(false);
            }
        } else if !cpp_try!(self.operand(written.expression.get().must(), &mut value,)) {
            return Ok(false);
        }
        if !cpp_try!(self.end_full_expression(first)) {
            return Ok(false);
        }
        if value.kind != ValueKind::Integer {
            return Ok(self.fail(
                location,
                Message::new(c"a switch condition that is not an integer"),
            ));
        }
        let mut fallback = None;
        let mut target = SwitchTarget(stmt.get().body.get(), &value, &mut fallback, 0);
        if target.is_none() {
            target = fallback;
        }
        let mut done = true;
        if target.is_some() {
            self.seeking_ = target;
            done = cpp_try!(self.execute_substatement(stmt.get().body.get().must(), flow, result,));
            self.seeking_ = None;
            if *flow == Flow::Break {
                *flow = Flow::Next;
            }
        }
        Ok(cpp_try!(self.release(&statement)) && done)
    }

    #[inline(never)]
    pub(super) fn condition(
        &mut self,
        written: &'a Condition,
        out: &mut bool,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(decl) = written.declaration.get() else {
            return self.test_full_expression(written.expression.get().must(), out);
        };
        let decl = decl.get();
        let Some(variable) = decl
            .declared
            .get()
            .and_then(|binding| binding.entity.handle())
            .map(GraphRef::cast::<VariableEntity>)
        else {
            return Ok(false);
        };
        let mut place = ConstPlace::zero();
        let mut value = ConstValueDraft::zero();
        if !cpp_try!(self.local_variable(
            variable,
            decl.initializer.get().map(RefNode::get),
            location,
        )) || !self.local(variable.upcast(), &mut place)
            || !cpp_try!(self.read(&place, &mut value, location))
        {
            return Ok(false);
        }
        self.truth_of(&value, out, location)
    }

    #[inline(never)]
    pub(super) fn declaration(&mut self, decl: Node<'a, Decl>) -> Result<bool, AnalyzerFailure> {
        let Some(simple) = decl.downcast::<SimpleDecl>() else {
            return Ok(true);
        };
        for declarator in simple.get().declarators.as_slice() {
            let Some(binding) = declarator.declared.get() else {
                continue;
            };
            if binding.kind != BindingKind::Variable {
                continue;
            }
            let entity = binding.entity.handle().must();
            let init =
                VariableInitializer(Some(entity), declarator.initializer.get().map(RefNode::get));
            if !cpp_try!(self.local_variable(entity.cast::<VariableEntity>(), init, decl.location,))
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn local_variable(
        &mut self,
        variable: GraphRef<'a, VariableEntity>,
        initializer: Option<&'a Initializer>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let var = variable.get();
        if var.is_extern.get() || var.base.owner.get().must().kind == ScopeKind::Namespace {
            return Ok(true);
        }
        if var.is_static.get() || var.is_thread_local().get() {
            return Ok(self.fail(
                location,
                Message::new(c"a static or thread_local variable in a constant expression"),
            ));
        }
        let mut local = Local {
            entity: Some(variable.upcast()),
            place: ConstPlace::zero(),
        };
        let ty = var.base.r#type.get().must();
        let first = self.temporary_mark();
        if ty.kind == TypeKind::LValueReference || ty.kind == TypeKind::RValueReference {
            let single = initializer
                .and_then(|init| Self::reference_initializer(InitializerView::Initializer(init)));
            if let Some(single) = single
                && let Some(list) = single.downcast::<BracedInitList>()
                && let Some(facts) = list.get().base_.facts.get()
                && facts.flags() & kInitializerList != 0
            {
                let list_type = facts.r#type.get().must();
                if !cpp_try!(self.new_object(
                    list_type,
                    &mut local.place,
                    location,
                    ObjectStorage::Complete,
                )) {
                    return Ok(false);
                }
                cpp_try!(self.locals_.push(local));
                return Ok(cpp_try!(self.list_object(
                    list_type.unqualified_type().class_entity().must(),
                    &local.place,
                    list,
                    location,
                )) && cpp_try!(self.end_full_expression(first)));
            }
            let Some(single) = single else {
                return Ok(self.fail(
                    location,
                    Message::new(c"a reference variable outside constant evaluation"),
                ));
            };
            let conversion = RecordedConversion(single);
            if !cpp_try!(self.bind(single, conversion, ty, &mut local.place)) {
                return Ok(self.fail(
                    location,
                    Message::new(c"a reference variable outside constant evaluation"),
                ));
            }
            if self.analyzer_.cxx20_.get() {
                cpp_try!(self.extend_local_temporary(
                    &local.place,
                    first,
                    single,
                    conversion,
                    None,
                ));
            }
            cpp_try!(self.locals_.push(local));
            return self.end_full_expression(first);
        }
        if !cpp_try!(self.new_object(ty, &mut local.place, location, ObjectStorage::Tracked,)) {
            return Ok(false);
        }
        cpp_try!(self.locals_.push(local));
        if !cpp_try!(self.construct(
            ty,
            &local.place,
            initializer.map(InitializerView::Initializer),
            var.constructor.get(),
            location,
        )) {
            return Ok(false);
        }
        if self.analyzer_.cxx20_.get() {
            cpp_try!(self.register_destruction(&local.place, location));
        }
        self.end_full_expression(first)
    }

    #[inline(never)]
    pub(super) fn returned(
        &mut self,
        stmt: Node<'a, ValueStmt>,
        result: &mut ConstEvalResult<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let frame = self.frames_.last().unwrap();
        let value = stmt.get().value.get();
        let function = frame.function.must();
        let returns = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        let location = stmt.base_.location;
        let Some(value) = value else {
            return Ok(true);
        };
        if function.constructor.get() || IsVoid(returns) {
            return self.discard(Some(value));
        }
        let e = WithoutParentheses(value);
        if returns.kind == TypeKind::LValueReference || returns.kind == TypeKind::RValueReference {
            return self.bind(
                value,
                e.get().facts.get().and_then(|f| f.conversion.borrow()),
                returns,
                &mut result.place,
            );
        }
        if returns.unqualified_type().class_entity().is_some() {
            let Some(target) = result.target else {
                return Ok(self.fail(location, Message::new(c"a class result without its object")));
            };
            if e.kind == ExprKind::BracedInit {
                return self.materialize(e, &target);
            }
            return self.initialize_from(
                value,
                e.get().facts.get().must().conversion.borrow(),
                &target,
            );
        }
        let mut returned_value = ConstValueDraft::zero();
        if e.kind == ExprKind::BracedInit {
            if !cpp_try!(self.rvalue(e, &mut returned_value)) {
                return Ok(false);
            }
        } else if !cpp_try!(self.operand(value, &mut returned_value)) {
            return Ok(false);
        }
        if !cpp_try!(self.convert_scalar(&mut returned_value, returns, location)) {
            return Ok(false);
        }
        if !result.held.is_null()
            && returned_value.kind == ValueKind::Array
            && u64::from(returned_value.count())
                <= (if IsComplex(returns) {
                    2
                } else {
                    returns.unqualified_type().bound
                })
        {
            let count = returned_value.count();
            for i in 0..count {
                let elem = self.element_draft(&returned_value, i as usize);
                self.pool_set(result.held.offset(i), elem);
            }
            returned_value.set_pool_elements(result.held, count);
            returned_value.flags &= !kSharedElements;
        }
        returned_value.flags &= !kValueZeroed;
        result.value = returned_value;
        Ok(true)
    }
}
