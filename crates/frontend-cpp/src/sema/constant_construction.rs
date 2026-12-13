//! Translation of dev/src/sema/constant_construction.cpp.
//! Preserve frozen control flow, shared interpreter state and storage lifetimes.
#![forbid(unsafe_code)]

use crate::aggregates_h::{
    InitializesSubaggregate, IsAggregateClass, IsSubaggregate, LaneList, ListUnionMember,
};
use crate::analyzer_h::{AnalyzerFailure, Message};
use crate::ast_expressions_h::*;
use crate::ast_types_h::{Initializer, InitializerKind};
use crate::c_initializer_h::*;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, OptChild};
use crate::compat::rewind_pool::TaggedPoolAddr;
use crate::compat::{cpp_try, vector};
use crate::constant_interpreter_cpp::InitializerView;
use crate::constant_interpreter_h::{
    Argument, CArrayInitialization, ConstEvalResult, ConstantInterpreter, FoldingScope, Frame,
    ObjectStorage, SourceSiteScope,
};
use crate::constant_values_h::*;
use crate::conversions_h::IsComplex;
use crate::entity_records_h::{ClassEntity, SubobjectValues, VariableEntity};
use crate::expression_facts_h::*;
use crate::function_records_h::{CopyKind, FunctionEntity, SubobjectInit};
use crate::fundamental_type_h::FundamentalType;
use crate::gnu_builtins_h::GnuTrait;
use crate::pointer_map_h::PointerMap;
use crate::semantic_types_h::{Type, TypeKind, kVolatile};
use crate::small_list_h::SmallList;
use crate::token_kind_h::TokenKind;
use std::ptr;

#[derive(Clone, Copy)]
enum ConstructArgs<'a> {
    None,
    Slice(&'a [OptChild<Expr>]),
    Single(Node<'a, Expr>),
}

impl<'a> ConstructArgs<'a> {
    #[inline(always)]
    fn len(self) -> usize {
        match self {
            Self::None => 0,
            Self::Slice(slice) => slice.len(),
            Self::Single(_) => 1,
        }
    }

    #[inline(always)]
    fn first(self) -> Option<Node<'a, Expr>> {
        match self {
            Self::None => None,
            Self::Slice(slice) => slice.first().and_then(OptChild::get),
            Self::Single(expr) => Some(expr),
        }
    }
}

#[derive(Clone, Copy)]
enum ConstructInit<'a> {
    View(InitializerView<'a>),
    Assign(Node<'a, Expr>),
    Parenthesized(ConstructArgs<'a>),
}

impl<'a> ConstructInit<'a> {
    #[inline(always)]
    fn kind(self) -> InitializerKind {
        match self {
            Self::View(InitializerView::Initializer(init)) => init.kind,
            Self::View(InitializerView::MemInitializer(mem)) => {
                if mem.braced {
                    InitializerKind::Braced
                } else {
                    InitializerKind::Parenthesized
                }
            }
            Self::View(InitializerView::Braced(_, _)) => InitializerKind::Braced,
            Self::View(InitializerView::Assign(_, _)) | Self::Assign(_) => InitializerKind::Assign,
            Self::Parenthesized(_) => InitializerKind::Parenthesized,
        }
    }

    #[inline(always)]
    fn expression(self) -> Option<Node<'a, Expr>> {
        match self {
            Self::View(InitializerView::Initializer(init)) => init.expression.get(),
            Self::View(InitializerView::MemInitializer(mem)) => mem.list.get().map(Node::upcast),
            Self::View(InitializerView::Braced(list, _)) => Some(list.upcast()),
            Self::View(InitializerView::Assign(expr, _)) | Self::Assign(expr) => Some(expr),
            Self::Parenthesized(_) => None,
        }
    }

    #[inline(always)]
    fn arguments(self) -> ConstructArgs<'a> {
        match self {
            Self::View(InitializerView::Initializer(init)) => {
                ConstructArgs::Slice(init.arguments.as_slice())
            }
            Self::View(InitializerView::MemInitializer(mem)) => {
                ConstructArgs::Slice(mem.arguments.as_slice())
            }
            Self::View(InitializerView::Braced(_, _) | InitializerView::Assign(_, _))
            | Self::Assign(_) => ConstructArgs::None,
            Self::Parenthesized(args) => args,
        }
    }

    #[inline(always)]
    fn as_initializer(self) -> Option<&'a Initializer> {
        match self {
            Self::View(InitializerView::Initializer(init)) => Some(init),
            _ => None,
        }
    }

    /// The braced list a braced or `= {..}` initializer writes, else None.
    #[inline(always)]
    fn braced_list(self) -> Option<Node<'a, BracedInitList>> {
        match self.kind() {
            InitializerKind::Braced => self.expression().map(Node::cast::<BracedInitList>),
            InitializerKind::Assign => self.expression()?.downcast::<BracedInitList>(),
            _ => None,
        }
    }
}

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

fn ConversionFunction(conversion: Option<&Conversion>) -> bool {
    conversion
        .and_then(|conversion| conversion.constructor.borrow())
        .is_some_and(|function| !function.constructor.get())
}

fn array_copy_source<'a>(initializer: &'a Initializer) -> Node<'a, Expr> {
    if initializer.kind == InitializerKind::Parenthesized {
        return initializer.arguments.as_slice()[0].get().must();
    }
    let source = initializer.expression.get().must();
    if let Some(braced) = source.downcast::<BracedInitList>() {
        braced.get().elements.as_slice()[0].get().must()
    } else {
        source
    }
}

fn UserProvidedFunction(function: &FunctionEntity) -> bool {
    !function.implicit.get() && !function.defaulted.get()
}

fn CopiesStorage(function: &FunctionEntity) -> bool {
    function.trivial.get()
        && (function.copy_kind.get() == CopyKind::CopyConstructor
            || function.copy_kind.get() == CopyKind::MoveConstructor)
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    pub(super) fn temporary(
        &mut self,
        expr: Node<'a, Expr>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        if let Some(selection) = e.downcast::<SelectionExpr>() {
            return self.temporary(selection.get().selected.node().must(), out);
        }
        let ty = e.get().facts.get().must().r#type.get().must();
        let array = ty.kind == TypeKind::Array;
        let prefix = array || ty.unqualified_type().class_entity().is_some();
        if array && !Self::scalar_array(ty) && !cpp_try!(self.analyzer_.trait_literal_type(ty)) {
            return Ok(self.fail(
                e.location,
                Message::new(c"a nonliteral array temporary in a constant expression"),
            ));
        }
        let form = if self.analyzer_.cxx20_.get() {
            ObjectStorage::Temporary
        } else if prefix {
            ObjectStorage::Prefix
        } else {
            ObjectStorage::Complete
        };
        if !cpp_try!(self.new_object(ty, out, e.location, form))
            || !cpp_try!(self.materialize(e, out))
        {
            return Ok(false);
        }
        cpp_try!(self.register_temporary(out, e.location));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn materialize(
        &mut self,
        expr: Node<'a, Expr>,
        target: &ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let node = WithoutParentheses(expr);
        let Some(facts) = node.get().facts.get() else {
            return Ok(self.fail(
                node.location,
                Message::new(c"an expression outside constant evaluation"),
            ));
        };
        let Some(ty) = facts.r#type.get() else {
            return Ok(self.fail(
                node.location,
                Message::new(c"an expression outside constant evaluation"),
            ));
        };
        if !cpp_try!(self.step(node.location)) {
            return Ok(false);
        }
        if facts.flags() & kImmediateValue != 0 {
            let Some(value) = cpp_try!(self.immediate_result(node)) else {
                return Ok(false);
            };
            let draft = value.to_draft();
            return self.write(target, &draft, node.location);
        }
        let constructor = facts.entity.get_as::<FunctionEntity>();
        if node.kind == ExprKind::Binary
            && facts.flags() & (kRewrittenComparison | kUserConverted | kImmediateValue)
                == kRewrittenComparison
        {
            return self.materialize(facts.replacement().must(), target);
        }
        if let Some(binary) = node.downcast::<BinaryExpr>()
            && binary.op == TokenKind::OP_SPACESHIP
            && facts.flags() & (kOperatorCall | kUserConverted) == 0
        {
            let values = binary
                .get()
                .base_
                .facts
                .get()
                .must()
                .comparison()
                .must()
                .value_nodes();
            return self.materialize_comparison(
                binary,
                values,
                |this, child, out| this.operand(child.must(), out),
                |this, op, left, right, location| {
                    let mut result = ConstValueDraft::zero();
                    if !cpp_try!(this.scalar_comparison(op, left, right, &mut result, location)) {
                        return Ok(None);
                    }
                    // The scalar comparator published an initialized bool.
                    Ok(Some(result.bits() != 0))
                },
                |this, value| {
                    let value = value.must();
                    this.initialize_from(
                        value,
                        value.get().facts.get().must().conversion.borrow(),
                        target,
                    )
                },
            );
        }
        if facts.category() != ValueCategory::PRValue {
            let mut source = ConstPlace::zero();
            let mut value = ConstValueDraft::zero();
            if !cpp_try!(self.glvalue(node, &mut source))
                || !cpp_try!(self.read(&source, &mut value, node.location))
            {
                return Ok(false);
            }
            return self.write(target, &value, node.location);
        }
        match node.kind {
            ExprKind::Lambda => return self.closure_object(node.cast::<LambdaExpr>(), target),
            ExprKind::FunctionalCast => {
                let cast = node.cast::<FunctionalCastExpr>().get();
                let init = if let Some(braced) = cast.braced.get() {
                    ConstructInit::View(InitializerView::Braced(braced, node.location))
                } else {
                    ConstructInit::Parenthesized(ConstructArgs::Slice(cast.arguments.as_slice()))
                };
                return self.construct_init(ty, target, Some(init), constructor, node.location);
            }
            ExprKind::BracedInit => {
                let init = ConstructInit::Assign(node);
                return self.construct_init(ty, target, Some(init), constructor, node.location);
            }
            ExprKind::Cast => {
                if let Some(plan) = CInitializerOf(Some(node)) {
                    return self.c_initialize(plan, target, node.location, false);
                }
                let operand = node.cast::<CastExpr>().get().operand.get().must();
                let init = ConstructInit::Parenthesized(ConstructArgs::Single(operand));
                return self.construct_init(ty, target, Some(init), constructor, node.location);
            }
            ExprKind::Call => {
                let call = node.cast::<CallExpr>();
                if call.get().callee.get().must().facts.is_null() {
                    let init = ConstructInit::Parenthesized(ConstructArgs::Slice(
                        call.get().arguments.as_slice(),
                    ));
                    return self.construct_init(ty, target, Some(init), constructor, node.location);
                }
                let mut result = ConstEvalResult::zero();
                result.target = Some(*target);
                return self.call(call, &mut result);
            }
            ExprKind::BuiltinTrait => {
                let tr = node.cast::<BuiltinTraitExpr>();
                if tr.r#trait == GnuTrait::BitCast {
                    let mut value = ConstValueDraft::zero();
                    return Ok(cpp_try!(self.bit_cast(tr, &mut value))
                        && cpp_try!(self.write(target, &value, node.location)));
                }
            }
            ExprKind::Conditional => {
                let choice = node.cast::<ConditionalExpr>().get();
                let mut selected = false;
                if !cpp_try!(self.truth(choice.condition.get().must(), &mut selected,)) {
                    return Ok(false);
                }
                let chosen = if selected {
                    choice.then_expr.get().must()
                } else {
                    choice.else_expr.get().must()
                };
                let conv = WithoutParentheses(chosen)
                    .get()
                    .facts
                    .get()
                    .must()
                    .conversion
                    .borrow();
                if choice.base_.facts.get().must().value() != 0 {
                    let mut folding = FoldingScope::new(self, true);
                    return folding.initialize_from(chosen, conv, target);
                }
                return self.initialize_from(chosen, conv, target);
            }
            ExprKind::Binary => {
                let bin = node.cast::<BinaryExpr>().get();
                if bin.op == TokenKind::OP_COMMA && facts.flags() & kOperatorCall == 0 {
                    return Ok(cpp_try!(self.discard(bin.left.get()))
                        && cpp_try!(self.materialize(bin.right.get().must(), target,)));
                }
            }
            _ => {}
        }
        if facts.flags() & kOperatorCall != 0 || facts.flags() & kUserLiteral != 0 {
            let mut result = ConstEvalResult::zero();
            result.target = Some(*target);
            return self.operator_call(node, &mut result);
        }
        if facts.flags() & kUserConverted != 0 {
            let mut result = ConstEvalResult::zero();
            result.target = Some(*target);
            return self.conversion_call(
                node,
                facts.original().must(),
                facts.entity.get_as::<FunctionEntity>().must(),
                &mut result,
            );
        }
        Ok(self.fail(
            node.location,
            Message::new(c"a class prvalue outside constant evaluation"),
        ))
    }

    #[inline(never)]
    pub(super) fn initialize_from(
        &mut self,
        expr: Node<'a, Expr>,
        conversion: Option<&'a Conversion>,
        target: &ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        if ConversionFunction(conversion) {
            let conversion = conversion.must();
            let function = conversion.constructor.borrow().must();
            let after = conversion.after.borrow();
            let constructor = after.and_then(|after| after.constructor.borrow());
            let mut result = ConstEvalResult::zero();
            let Some(constructor) = constructor else {
                result.target = Some(*target);
                return self.conversion_call(e, e.get().facts.get().must(), function, &mut result);
            };
            let returned = function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must();
            let mut source = ConstPlace::zero();
            if returned.kind == TypeKind::LValueReference
                || returned.kind == TypeKind::RValueReference
            {
                if !cpp_try!(self.conversion_call(
                    e,
                    e.get().facts.get().must(),
                    function,
                    &mut result,
                )) {
                    return Ok(false);
                }
                source = result.place;
            } else {
                if !cpp_try!(self.new_object(
                    returned,
                    &mut source,
                    e.location,
                    ObjectStorage::Temporary,
                )) {
                    return Ok(false);
                }
                result.target = Some(source);
                if !cpp_try!(self.conversion_call(
                    e,
                    e.get().facts.get().must(),
                    function,
                    &mut result,
                )) {
                    return Ok(false);
                }
                cpp_try!(self.register_temporary(&source, e.location));
            }
            let parameter = constructor
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_list()[0];
            let after = after.must();
            if let Some(arg_conv) = after.argument.borrow()
                && arg_conv.second == ValueConversion::DerivedToBase
                && !cpp_try!(
                    self.adjust_to_base(
                        &mut source,
                        parameter
                            .element_type()
                            .must()
                            .unqualified_type()
                            .class_entity()
                            .must(),
                        e.location,
                    )
                )
            {
                return Ok(false);
            }
            let argument = Argument {
                expr: None,
                conversion: None,
                bound: true,
                place: source,
                valued: false,
                value: ConstValueDraft::zero(),
            };
            return self.run_constructor(constructor, target, &[argument], e.location);
        }
        if let Some(conversion) = conversion
            && let Some(constructor) = conversion.constructor.borrow()
        {
            let argument = Argument {
                expr: Some(expr),
                conversion: conversion.argument.borrow(),
                bound: false,
                place: ConstPlace::zero(),
                valued: false,
                value: ConstValueDraft::zero(),
            };
            return self.run_constructor(constructor, target, &[argument], e.location);
        }
        if e.get().facts.get().must().category() != ValueCategory::PRValue {
            let mut source = ConstPlace::zero();
            let mut value = ConstValueDraft::zero();
            if !cpp_try!(self.glvalue(e, &mut source)) {
                return Ok(false);
            }
            let to = conversion
                .and_then(|conversion| conversion.result.borrow())
                .unwrap_or_else(|| e.get().facts.get().must().r#type.get().must())
                .unqualified_type()
                .class_entity();
            if let Some(to) = to
                && source
                    .r#type()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .is_none_or(|c| !ptr::eq(c, to))
                && !cpp_try!(self.adjust_to_base(&mut source, to, e.location))
            {
                return Ok(false);
            }
            return Ok(cpp_try!(self.read(&source, &mut value, e.location))
                && cpp_try!(self.write(target, &value, e.location)));
        }
        self.materialize(e, target)
    }

    #[inline(never)]
    pub(super) fn construct(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        init: Option<InitializerView<'a>>,
        constructor: Option<&'a FunctionEntity>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        self.construct_init(
            ty,
            target,
            init.map(ConstructInit::View),
            constructor,
            location,
        )
    }

    fn construct_init(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        init: Option<ConstructInit<'a>>,
        constructor: Option<&'a FunctionEntity>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !cpp_try!(self.step(location)) {
            return Ok(false);
        }
        if let Some(init_view) = init.and_then(ConstructInit::as_initializer)
            && init_view.array_copy.get()
        {
            let expression = array_copy_source(init_view);
            if expression.get().facts.get().must().category() == ValueCategory::PRValue {
                return self.materialize(expression, target);
            }
            let mut source = ConstPlace::zero();
            return Ok(cpp_try!(self.object_place(expression, &mut source))
                && cpp_try!(self.copy_initialized_value(
                    ty,
                    constructor,
                    target,
                    &source,
                    location,
                    init_view.array_element.node(),
                )));
        }
        let cls = if ty.kind == TypeKind::LValueReference
            || ty.kind == TypeKind::RValueReference
            || ty.kind == TypeKind::Array
        {
            None
        } else {
            ty.unqualified_type().class_entity()
        };
        let Some(class) = cls else {
            if let Some(init) = init {
                return self.initialize_object_init(ty, target, init, location);
            }
            let mut element = ty;
            while let Some(next) = element.array_element() {
                element = next;
            }
            if ty.kind != TypeKind::Array
                || constructor.is_none_or(|function| function.trivial.get())
            {
                return Ok(true);
            }
            let constructor = constructor.must();
            let size = cpp_try!(self.size_of(element, location));
            let total = cpp_try!(self.size_of(ty, location));
            let mut offset = 0u64;
            while size != 0 && offset < total {
                let mut place = *target;
                place.offset = place.offset.wrapping_add(offset as i64);
                place.set_type(Some(element));
                let first = self.temporary_mark();
                if !cpp_try!(self.constructor_call(
                    constructor,
                    &place,
                    ConstructArgs::None,
                    location,
                )) || !cpp_try!(self.end_full_expression(first))
                {
                    return Ok(false);
                }
                offset = offset.wrapping_add(size);
            }
            return Ok(true);
        };
        let Some(init) = init else {
            if let Some(constructor) = constructor
                && !constructor.trivial.get()
            {
                return self.constructor_call(constructor, target, ConstructArgs::None, location);
            }
            return Ok(true);
        };
        if let Some(list) = init.braced_list() {
            if let Some(source) = list.get().result_source.node() {
                return self.materialize(source, target);
            }
            if constructor.is_none()
                && list
                    .get()
                    .base_
                    .facts
                    .get()
                    .is_some_and(|facts| facts.single_class_element())
            {
                return self.materialize(
                    list.get().elements.get(0).and_then(OptChild::get).must(),
                    target,
                );
            }
            if constructor.is_none() && IsAggregateClass(class) {
                return self.aggregate(ty, target, list, location);
            }
            if list.elements.is_empty()
                && list
                    .get()
                    .base_
                    .facts
                    .get()
                    .is_none_or(|facts| facts.flags() & kInitializerList == 0)
            {
                return self.value_initialize(ty, target, constructor, location);
            }
            if constructor.is_none()
                && list
                    .get()
                    .base_
                    .facts
                    .get()
                    .is_some_and(|facts| facts.flags() & kInitializerList != 0)
            {
                return self.list_object(class, target, list, location);
            }
            let Some(constructor) = constructor else {
                return Ok(self.fail(
                    location,
                    Message::new(c"a list-initialization outside constant evaluation"),
                ));
            };
            if list
                .get()
                .base_
                .facts
                .get()
                .is_some_and(|facts| facts.flags() & kInitializerList != 0)
            {
                return self.constructor_call(
                    constructor,
                    target,
                    ConstructArgs::Single(list.upcast()),
                    location,
                );
            }
            return self.constructor_call(
                constructor,
                target,
                ConstructArgs::Slice(list.get().elements.as_slice()),
                location,
            );
        }
        if init.kind() == InitializerKind::Parenthesized {
            let args = init.arguments();
            if args.len() == 0 {
                return self.value_initialize(ty, target, constructor, location);
            }
            if let Some(constructor) = constructor {
                return self.constructor_call(constructor, target, args, location);
            }
            let argument = args.first().must();
            let conversion = RecordedConversion(argument);
            if ConversionFunction(conversion) {
                return self.initialize_from(argument, conversion, target);
            }
            return self.materialize(argument, target);
        }
        if init.kind() != InitializerKind::Assign {
            return Ok(self.fail(
                location,
                Message::new(c"an initializer outside constant evaluation"),
            ));
        }
        let expr = init.expression().must();
        let Some(constructor) = constructor else {
            let conversion = RecordedConversion(expr);
            if ConversionFunction(conversion) {
                return self.initialize_from(expr, conversion, target);
            }
            return self.materialize(expr, target);
        };
        self.constructor_call(constructor, target, ConstructArgs::Single(expr), location)
    }

    #[inline(never)]
    pub(super) fn value_initialize(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        constructor: Option<&'a FunctionEntity>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if ty.kind == TypeKind::Array {
            let Some(value) = cpp_try!(self.locate_mut(target, location)) else {
                return Ok(false);
            };
            if self.pool_get(value).flags & kArrayPrefix != 0 {
                return self.aggregate_empty_array(ty, target, location);
            }
            let elem_ty = ty.element_type().must();
            let size = cpp_try!(self.size_of(elem_ty, location));
            for i in 0..ty.bound {
                let mut place = *target;
                place.offset = place.offset.wrapping_add(i.wrapping_mul(size) as i64);
                place.set_type(Some(elem_ty));
                let first = self.temporary_mark();
                if !cpp_try!(self.value_initialize(elem_ty, &place, constructor, location))
                    || !cpp_try!(self.end_full_expression(first))
                {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        if let Some(constructor) = constructor
            && UserProvidedFunction(constructor)
        {
            return self.constructor_call(constructor, target, ConstructArgs::None, location);
        }
        let Some(value) = cpp_try!(self.locate_mut(target, location)) else {
            return Ok(false);
        };
        cpp_try!(self.zero_into(value));
        if let Some(constructor) = constructor
            && !constructor.trivial.get()
        {
            return self.constructor_call(constructor, target, ConstructArgs::None, location);
        }
        Ok(true)
    }

    pub(super) fn reference_initializer(init: InitializerView<'a>) -> Option<Node<'a, Expr>> {
        Self::reference_initializer_init(ConstructInit::View(init))
    }

    fn reference_initializer_init(init: ConstructInit<'a>) -> Option<Node<'a, Expr>> {
        let expr = match init.kind() {
            InitializerKind::Assign | InitializerKind::Braced => init.expression(),
            InitializerKind::Parenthesized if init.arguments().len() == 1 => {
                init.arguments().first()
            }
            _ => None,
        };
        if let Some(expr) = expr
            && let Some(list) = expr.downcast::<BracedInitList>()
            && let Some(facts) = list.get().base_.facts.get()
            && let Some(ty) = facts.r#type.get()
            && ty.is_reference()
        {
            return if list.elements.len() == 1 {
                list.get().elements.get(0).and_then(OptChild::get)
            } else {
                None
            };
        }
        expr
    }

    #[inline(never)]
    pub(super) fn initialize_object(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        init: InitializerView<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        self.initialize_object_init(ty, target, ConstructInit::View(init), location)
    }

    fn initialize_object_init(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        init: ConstructInit<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let list = init.braced_list();
        if ty.is_reference() && list.is_some() {
            return self.initialize_scalar(
                ty,
                target,
                Self::reference_initializer_init(init),
                location,
                false,
            );
        }
        let mut single: Option<Node<'a, Expr>> = None;
        if let Some(list) = list {
            if ty.kind == TypeKind::Array {
                if let Some(plan) = CInitializerOf(Some(list.upcast())) {
                    return self.c_initialize(plan, target, location, false);
                }
                if list.elements.len() == 1 {
                    let first = list.get().elements.get(0).and_then(OptChild::get).must();
                    let inner = WithoutParentheses(first);
                    if inner.kind == ExprKind::Literal
                        && inner.get().facts.get().must().r#type.get().must().kind
                            == TypeKind::Array
                    {
                        return self.string_array(ty, target, first, location);
                    }
                }
                return self.aggregate(ty, target, list, location);
            }
            if list.elements.len() == 2 && IsComplex(ty) {
                let mut value = ConstValueDraft::zero();
                return Ok(cpp_try!(self.part_list(
                    list.get().elements.as_slice(),
                    ty,
                    &mut value,
                    location,
                )) && cpp_try!(self.write(target, &value, location)));
            }
            if ty.unqualified_type().kind == TypeKind::Vector
                && LaneList(ty, Some(list))
                && !list.elements.is_empty()
            {
                let mut value = ConstValueDraft::zero();
                return Ok(cpp_try!(self.lane_list(
                    list.get().elements.as_slice(),
                    ty,
                    &mut value,
                    location,
                )) && cpp_try!(self.write(target, &value, location)));
            }
            if list.elements.len() > 1 {
                return Ok(self.fail(
                    location,
                    Message::new(c"a scalar initialized from several values"),
                ));
            }
            if !list.elements.is_empty() {
                single = list.get().elements.get(0).and_then(OptChild::get);
            }
        } else if init.kind() == InitializerKind::Parenthesized {
            let args = init.arguments();
            if args.len() > 1 {
                return Ok(self.fail(
                    location,
                    Message::new(c"a scalar initialized from several values"),
                ));
            }
            if args.len() != 0 {
                single = args.first();
            }
            if single.is_none() && ty.kind == TypeKind::Array {
                return self.value_initialize(ty, target, None, location);
            }
        } else if init.kind() == InitializerKind::Assign {
            single = init.expression();
        } else {
            return Ok(self.fail(
                location,
                Message::new(c"an initializer outside constant evaluation"),
            ));
        }
        if ty.kind == TypeKind::Array {
            if let Some(single) = single
                && WithoutParentheses(single).kind == ExprKind::Literal
            {
                return self.string_array(ty, target, single, location);
            }
            return Ok(self.fail(
                location,
                Message::new(c"an array initialized from an expression"),
            ));
        }
        self.initialize_scalar(ty, target, single, location, false)
    }

    pub(super) fn initialize_scalar(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        single: Option<Node<'a, Expr>>,
        location: u32,
        extend: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let mut value = ConstValueDraft::zero();
        if ty.kind == TypeKind::LValueReference || ty.kind == TypeKind::RValueReference {
            let mut referent = ConstPlace::zero();
            let conversion = single.and_then(RecordedConversion);
            let first = if extend { self.temporary_mark() } else { 0 };
            let Some(single_expr) = single else {
                return Ok(self.fail(
                    location,
                    Message::new(c"a reference without an initializer"),
                ));
            };
            if !cpp_try!(self.bind(single_expr, conversion, ty, &mut referent)) {
                return Ok(true);
            }
            if extend && referent.root == RootKind::Object {
                if self.static_variable_place(target)
                    && cpp_try!(Self::binds_temporary(single_expr, conversion))
                {
                    if !cpp_try!(self.extend_temporary(&mut referent, location)) {
                        return Ok(false);
                    }
                } else if self.analyzer_.cxx20_.get() {
                    cpp_try!(self.extend_local_temporary(
                        &referent,
                        first,
                        single_expr,
                        conversion,
                        Some(target),
                    ));
                }
            }
            value = PointerTo(&referent, Some(ty));
        } else if let Some(single_expr) = single {
            if !cpp_try!(self.operand(single_expr, &mut value))
                || !cpp_try!(self.convert_scalar(&mut value, ty, location))
            {
                return Ok(false);
            }
        } else {
            value.set_type(Some(ty.unqualified_type()));
            cpp_try!(self.zero_scalar_draft(&mut value));
            value.flags = 0;
        }
        value.flags &= !kValueZeroed;
        self.write(target, &value, location)
    }

    pub(super) fn string_array(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        literal: Node<'a, Expr>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(literal).cast::<LiteralExpr>();
        let Some(units) = cpp_try!(self.literal_object(e, location)) else {
            return Ok(false);
        };
        let Some(array) = cpp_try!(self.locate_mut(target, location)) else {
            return Ok(false);
        };
        if self.pool_get(array).kind != ValueKind::Array {
            return Ok(false);
        }
        if self.pool_get(array).flags & kArrayPrefix != 0 {
            let count = ty.bound.min(u64::from(units.count())) as u32;
            let elements = cpp_try!(
                self.arena_
                    .alloc_slice_fill(count as usize, ConstValueDraft::zero())
            );
            self.pool_with_mut(array, |v| {
                v.set_pool_elements(elements, count);
                v.flags |= kArrayTailZero;
            });
        }
        let array_draft = self.pool_get(array);
        let (elems_addr, count) = array_draft.pool_elements().must();
        let elem_ty = ty.element_type().must().unqualified_type();
        let unit_elems = units.published_elements().unwrap_or(&[]);
        for i in 0..count {
            let bits = unit_elems.get(i as usize).map_or(0, ConstValue::bits);
            self.pool_set(elems_addr.offset(i), IntegerValue(Some(elem_ty), bits));
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn list_object(
        &mut self,
        entity: &'a ClassEntity,
        target: &ConstPlace<'a>,
        list: Node<'a, BracedInitList>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let first = entity.members.get();
        let second = first.and_then(|first| first.next.get());
        let (Some(first), Some(second)) = (first, second) else {
            return Ok(self.fail(
                location,
                Message::new(
                    c"a std::initializer_list without its array's address and size members",
                ),
            ));
        };
        let (Some(first_var), Some(second_var)) = (
            first
                .variable
                .handle()
                .and_then(|e| e.downcast::<VariableEntity>()),
            second
                .variable
                .handle()
                .and_then(|e| e.downcast::<VariableEntity>()),
        ) else {
            return Ok(self.fail(
                location,
                Message::new(
                    c"a std::initializer_list without its array's address and size members",
                ),
            ));
        };
        let array = list.get().base_.facts.get().must().target().must();
        let mut elements = ConstPlace::zero();
        let first_temporary = self.temporary_mark();
        if !cpp_try!(self.new_object(array, &mut elements, location, ObjectStorage::Tracked))
            || !cpp_try!(self.aggregate(array, &elements, list, location))
        {
            return Ok(false);
        }
        if self.static_variable_place(target) {
            if !cpp_try!(self.extend_temporary(&mut elements, location)) {
                return Ok(false);
            }
        } else if self.analyzer_.cxx20_.get() {
            cpp_try!(self.register_temporary(&elements, location));
            cpp_try!(self.extend_with_owner(&elements, first_temporary, target));
        }
        elements.set_type(array.element_type());
        let members = [first_var, second_var];
        let mut places = [ConstPlace::zero(); 2];
        for i in 0..2 {
            if !cpp_try!(self.member_slot(target, members[i], &mut places[i], location)) {
                return Ok(false);
            }
        }
        let address = PointerTo(
            &elements,
            Some(members[0].get().base.r#type.get().must().unqualified_type()),
        );
        Ok(cpp_try!(self.write(&places[0], &address, location))
            && cpp_try!(self.write(
                &places[1],
                &IntegerValue(
                    Some(members[1].get().base.r#type.get().must().unqualified_type(),),
                    u64::from(list.elements.len()),
                ),
                location,
            )))
    }

    pub(super) fn aggregate(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        list: Node<'a, BracedInitList>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if let Some(plan) = CInitializerOf(Some(list.upcast())) {
            return self.c_initialize(plan, target, location, false);
        }
        if let Some(source) = list.get().result_source.node() {
            return self.materialize(source, target);
        }
        let mut next = 0;
        if ty.kind == TypeKind::Array {
            if !cpp_try!(self.aggregate_array(ty, target, list, &mut next, location)) {
                return Ok(false);
            }
        } else if !cpp_try!(self.aggregate_members(
            ty.unqualified_type().class_entity().must(),
            target,
            Some(list),
            &mut next,
            location,
        )) {
            return Ok(false);
        }
        Ok(next >= list.elements.len()
            || self.fail(
                location,
                Message::new(c"too many initializers for the aggregate"),
            ))
    }

    #[inline(never)]
    pub(super) fn aggregate_members(
        &mut self,
        entity: &'a ClassEntity,
        target: &ConstPlace<'a>,
        list: Option<Node<'a, BracedInitList>>,
        next: &mut u32,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let list_len = list.map_or(0, |list| list.elements.len());
        if *next >= list_len && cpp_try!(self.zero_array_tail(entity.base.r#type.get().must(), 0)) {
            let Some(value) = cpp_try!(self.locate_mut(target, location)) else {
                return Ok(false);
            };
            cpp_try!(self.zero_into(value));
            return Ok(true);
        }
        let mut base = entity.bases.get();
        while let Some(current) = base {
            let mut place = *target;
            place.offset = place.offset.wrapping_add(current.offset.get() as i64);
            let base_ty = current.entity().r#type.get().must();
            place.set_type(Some(base_ty));
            let ok = if let Some(list) = list {
                cpp_try!(self.aggregate_element(base_ty, &place, list, next, location))
            } else {
                cpp_try!(self.aggregate_omitted_element(base_ty, &place, location))
            };
            if !ok {
                return Ok(false);
            }
            base = current.next.get();
        }
        let selected = if entity.key.get() == TokenKind::KW_UNION {
            ListUnionMember(entity, list, *next)
        } else {
            ptr::null()
        };
        let mut member = entity.members.get();
        while let Some(current) = member {
            let var_entity = current.variable.handle().must();
            if !(current.bit_field.get() && var_entity.get().name.is_null())
                && (selected.is_null() || ptr::eq(current, selected))
                && let Some(variable) = var_entity.downcast::<VariableEntity>()
            {
                let mut place = ConstPlace::zero();
                if !cpp_try!(self.member_slot(target, variable, &mut place, location)) {
                    return Ok(false);
                }
                let var = variable.get();
                let var_ty = var.base.r#type.get().must();
                if *next >= list_len
                    && let Some(default_init) = var.member_initializer.get()
                {
                    let frame = Frame {
                        function: None,
                        has_this: true,
                        self_place: *target,
                        first_local: self.locals_.len(),
                        peak_depth: 0,
                    };
                    cpp_try!(self.frames_.push(frame));
                    let mut site = SourceSiteScope::new(self, location, false);
                    let done = cpp_try!(site.construct(
                        var_ty,
                        &place,
                        Some(InitializerView::Initializer(default_init)),
                        var.constructor.get(),
                        location,
                    ));
                    site.frames_.pop();
                    if !done {
                        return Ok(false);
                    }
                } else {
                    let ok = if let Some(list) = list {
                        cpp_try!(self.aggregate_element(var_ty, &place, list, next, location))
                    } else {
                        cpp_try!(self.aggregate_omitted_element(var_ty, &place, location))
                    };
                    if !ok {
                        return Ok(false);
                    }
                }
                if entity.key.get() == TokenKind::KW_UNION {
                    break;
                }
            }
            member = current.next.get();
        }
        Ok(true)
    }

    fn aggregate_empty_array(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(value_addr) = cpp_try!(self.locate_mut(target, location)) else {
            return Ok(false);
        };
        let prefix = self.pool_get(value_addr).flags & kArrayPrefix != 0;
        let mut count = ty.bound;
        if prefix {
            count = 0;
            let capacity = ty.bound.min(1);
            if capacity > Self::kValueBudget
                || capacity > self.step_limit_.wrapping_sub(self.steps_)
            {
                return Ok(self.fail(
                    location,
                    Message::new(c"constant evaluation exceeds its storage budget"),
                ));
            }
            let mut use_mutable = false;
            if self.frames_.len() != self.first_frame_ {
                let Some(root) = cpp_try!(self.root_type(target, location)) else {
                    return Ok(false);
                };
                if target.offset != 0 || !ptr::eq(root.unqualified_type(), ty.unqualified_type()) {
                    cpp_try!(self.retain_mutable_allocation());
                    use_mutable = true;
                }
            }
            let elements = if use_mutable {
                cpp_try!(
                    cpp_try!(self.class_storage())
                        .mutable_arena
                        .alloc_slice_fill(capacity as usize, ConstValueDraft::zero())
                )
            } else {
                cpp_try!(
                    self.arena_
                        .alloc_slice_fill(capacity as usize, ConstValueDraft::zero())
                )
            };
            self.pool_with_mut(value_addr, |v| {
                v.set_pool_elements(elements, 0);
            });
        }
        let element_ty = ty.element_type().must();
        let size = cpp_try!(self.size_of(element_ty, location));
        let initialize = |this: &mut Self,
                          value_addr: TaggedPoolAddr,
                          index: u64|
         -> Result<bool, AnalyzerFailure> {
            if prefix && index >= u64::from(this.pool_get(value_addr).count()) {
                let element = cpp_try!(this.prefix_skeleton(element_ty, 0));
                let (elems_addr, _) = this.pool_get(value_addr).pool_elements().must();
                this.pool_set(elems_addr.offset(index as u32), element);
                this.pool_with_mut(value_addr, |v| {
                    v.set_count(index.wrapping_add(1) as u32);
                });
                if this.steps_ >= this.step_limit_ {
                    return Ok(this.fail(
                        location,
                        Message::new(c"constant evaluation exceeds its storage budget"),
                    ));
                }
            }
            let mut place = *target;
            place.offset = place.offset.wrapping_add(index.wrapping_mul(size) as i64);
            place.set_type(Some(element_ty));
            this.aggregate_omitted_element(element_ty, &place, location)
        };
        let mut made = 0u64;
        while made < count {
            if !cpp_try!(initialize(self, value_addr, made)) {
                return Ok(false);
            }
            made += 1;
        }
        if prefix {
            if made < ty.bound && !cpp_try!(self.zero_array_tail(element_ty, 0)) {
                let omitted = made;
                made += 1;
                if !cpp_try!(initialize(self, value_addr, omitted)) {
                    return Ok(false);
                }
                self.pool_with_mut(value_addr, |v| {
                    v.set_count(made as u32);
                });
                self.mutable_root(target);
                if !cpp_try!(self.expand_array(value_addr, ty, location)) {
                    return Ok(false);
                }
                while made < ty.bound {
                    let omitted = made;
                    made += 1;
                    if !cpp_try!(initialize(self, value_addr, omitted)) {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
            self.pool_with_mut(value_addr, |v| {
                v.set_count(made as u32);
                v.flags |= kArrayTailZero;
            });
        }
        Ok(true)
    }

    fn aggregate_omitted_element(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if ty.kind == TypeKind::LValueReference || ty.kind == TypeKind::RValueReference {
            return Ok(self.fail(
                location,
                Message::new(c"a reference member without an initializer"),
            ));
        }
        let mut object = ty;
        while let Some(element) = object.array_element() {
            object = element;
        }
        let cls = object.unqualified_type().class_entity();
        if let Some(cls) = cls
            && IsAggregateClass(cls)
        {
            if ty.kind == TypeKind::Array {
                if !cpp_try!(self.zero_array_tail(ty, 0)) {
                    return self.aggregate_empty_array(ty, target, location);
                }
                let Some(value) = cpp_try!(self.locate_mut(target, location)) else {
                    return Ok(false);
                };
                cpp_try!(self.zero_into(value));
                return Ok(true);
            }
            let mut none = 0;
            return self.aggregate_members(cls, target, None, &mut none, location);
        }
        let constructor = if let Some(cls) = cls {
            cpp_try!(self.analyzer_.implicit_constructor(cls)).map(ArenaNode::as_ref)
        } else {
            None
        };
        self.value_initialize(ty, target, constructor, location)
    }

    #[inline(never)]
    pub(super) fn aggregate_element(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        list: Node<'a, BracedInitList>,
        next: &mut u32,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if *next >= list.elements.len() {
            return self.aggregate_omitted_element(ty, target, location);
        }
        let element = list.get().elements.as_slice()[*next as usize].get().must();
        if let Some(inner) = element.downcast::<BracedInitList>() {
            *next = next.wrapping_add(1);
            let view = InitializerView::Braced(inner, element.location);
            if ty.is_reference() {
                return self.initialize_scalar(
                    ty,
                    target,
                    Self::reference_initializer(view),
                    element.location,
                    true,
                );
            }
            let cls = if ty.kind == TypeKind::LValueReference
                || ty.kind == TypeKind::RValueReference
                || ty.kind == TypeKind::Array
            {
                None
            } else {
                ty.unqualified_type().class_entity()
            };
            let constructor = if cls.is_some() {
                inner
                    .get()
                    .base_
                    .facts
                    .get()
                    .and_then(|facts| facts.entity.get_as::<FunctionEntity>())
            } else {
                None
            };
            return self.construct(ty, target, Some(view), constructor, element.location);
        }
        if IsSubaggregate(ty) && !InitializesSubaggregate(ty, element) {
            if ty.kind == TypeKind::Array {
                return self.aggregate_array(ty, target, list, next, location);
            }
            return self.aggregate_members(
                ty.unqualified_type().class_entity().must(),
                target,
                Some(list),
                next,
                location,
            );
        }
        *next = (*next).wrapping_add(1);
        if ty.kind != TypeKind::LValueReference
            && ty.kind != TypeKind::RValueReference
            && ty.kind == TypeKind::Array
        {
            return self.string_array(ty, target, element, location);
        }
        if ty.kind != TypeKind::LValueReference
            && ty.kind != TypeKind::RValueReference
            && ty.unqualified_type().class_entity().is_some()
        {
            return self.initialize_from(element, RecordedConversion(element), target);
        }
        self.initialize_scalar(ty, target, Some(element), location, true)
    }

    fn constructor_call(
        &mut self,
        constructor: &'a FunctionEntity,
        target: &ConstPlace<'a>,
        written: ConstructArgs<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let mut arguments = SmallList::<Argument<'a>, 4>::new();
        let mut push_expr = |expr: Node<'a, Expr>| -> Result<(), AnalyzerFailure> {
            let argument = Argument {
                expr: Some(expr),
                conversion: RecordedConversion(expr),
                bound: false,
                place: ConstPlace::zero(),
                valued: false,
                value: ConstValueDraft::zero(),
            };
            cpp_try!(arguments.push(argument));
            Ok(())
        };
        match written {
            ConstructArgs::None => {}
            ConstructArgs::Single(expr) => cpp_try!(push_expr(expr)),
            ConstructArgs::Slice(slice) => {
                for child in slice {
                    cpp_try!(push_expr(child.get().must()));
                }
            }
        }
        self.run_constructor(constructor, target, arguments.as_slice(), location)
    }

    #[inline(never)]
    pub(super) fn run_constructor(
        &mut self,
        constructor: &'a FunctionEntity,
        target: &ConstPlace<'a>,
        arguments: &[Argument<'a>],
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let owner_class = || {
            constructor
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
                .must()
        };
        if CopiesStorage(constructor) && arguments.len() == 1 {
            let argument = &arguments[0];
            let mut source = ConstPlace::zero();
            if argument.bound {
                source = argument.place;
            } else {
                let arg_expr = argument.expr.must();
                let e = WithoutParentheses(arg_expr);
                let e_facts = e.get().facts.get().must();
                if e_facts.category() == ValueCategory::PRValue
                    && e_facts
                        .r#type
                        .get()
                        .must()
                        .unqualified_type()
                        .class_entity()
                        .is_some_and(|c| ptr::eq(c, owner_class()))
                {
                    return self.materialize(e, target);
                }
                if !cpp_try!(
                    self.bind(
                        arg_expr,
                        argument.conversion,
                        constructor
                            .base
                            .r#type
                            .get()
                            .must()
                            .canonical_type()
                            .param_list()[0],
                        &mut source,
                    )
                ) {
                    return Ok(false);
                }
            }
            if (source.root == RootKind::Variable || source.root == RootKind::Parameter)
                && source.flags & (kPastEnd | kInvalidView | kMutableSubobject) == 0
                && source.r#type().must().cv & kVolatile == 0
            {
                let cls = owner_class();
                if cls.empty.get() {
                    return Ok(true);
                }
                let cls_ty = cls.base.r#type.get().must();
                if cls.subobject_values.get() == SubobjectValues::None
                    || (cls.subobject_values.get() == SubobjectValues::Unknown
                        && cpp_try!(self.analyzer_.copied_subobject_values(cls_ty, 0))
                            == SubobjectValues::None)
                {
                    let value = cpp_try!(self.prefix_value(cls_ty, 0, true));
                    return self.write(target, &value, location);
                }
            }
            let mut value = ConstValueDraft::zero();
            return Ok(cpp_try!(self.read(&source, &mut value, location))
                && cpp_try!(self.write(target, &value, location)));
        }
        if constructor.copy_kind.get() != CopyKind::None
            && (!UserProvidedFunction(constructor) || constructor.synthesized.get())
            && !arguments.is_empty()
        {
            let mut source = ConstPlace::zero();
            return Ok(cpp_try!(
                self.argument_place(
                    &arguments[0],
                    constructor
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .param_list()[0],
                    &mut source,
                    location,
                )
            ) && cpp_try!(
                self.copy_subobjects(constructor, target, &source, location,)
            ));
        }
        if !cpp_try!(self.evaluable(constructor, location)) {
            return Ok(false);
        }
        let home = owner_class();
        let initialized = self.is_constructing_place(target);
        if !initialized && !cpp_try!(self.analyzer_.literal_type(home.base.r#type.get().must())) {
            return Ok(self.fail(
                location,
                Message::new(
                    c"a constructor of a class that is not a literal type in a constant expression",
                ),
            ));
        }
        let locals = self.locals_.len();
        if !cpp_try!(self.bind_parameters(constructor, arguments, location)) {
            return Ok(false);
        }
        let mut lexical_site = SourceSiteScope::new(self, Self::kNoSourceSite, true);
        let mut folding = FoldingScope::new(&mut lexical_site, false);
        let mut callee = folding.region();
        callee.locals = locals;
        let frame = Frame {
            function: Some(constructor),
            has_this: true,
            self_place: *target,
            first_local: locals,
            peak_depth: 0,
        };
        cpp_try!(folding.frames_.push(frame));
        let swaps = Self::suspend_swaps(folding.analyzer_.arena_, folding.stacks_);
        let mut done = if let Some(delegation) = constructor.delegation.get() {
            let first = folding.temporary_mark();
            cpp_try!(folding.construct(
                home.base.r#type.get().must(),
                target,
                Some(InitializerView::MemInitializer(delegation)),
                constructor.delegate.get(),
                location,
            )) && cpp_try!(folding.end_full_expression(first))
        } else {
            cpp_try!(folding.subobjects(constructor, target, location))
        };
        if done
            && constructor
                .body
                .borrow()
                .is_some_and(|body| !body.body.is_null())
        {
            let mut result = ConstEvalResult::zero();
            done = cpp_try!(folding.body(constructor, &mut result, location));
        }
        folding.resume_swaps(swaps);
        folding.frames_.pop();
        folding.end_parameters(constructor, locals);
        Ok(cpp_try!(folding.release(&callee)) && done)
    }

    pub(super) fn argument_place(
        &mut self,
        argument: &Argument<'a>,
        parameter: &'a Type,
        out: &mut ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if argument.bound {
            *out = argument.place;
            return Ok(true);
        }
        let Some(expr) = argument.expr else {
            return Ok(self.fail(
                location,
                Message::new(c"a call without an argument for a parameter"),
            ));
        };
        self.bind(expr, argument.conversion, parameter, out)
    }

    #[inline(never)]
    pub(super) fn copy_subobjects(
        &mut self,
        function: &'a FunctionEntity,
        target: &ConstPlace<'a>,
        source: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let cls = target.r#type().must().unqualified_type().class_entity();
        if cls.is_some_and(|cls| cls.key.get() == TokenKind::KW_UNION) {
            let mut value = ConstValueDraft::zero();
            return Ok(cpp_try!(self.read(source, &mut value, location))
                && cpp_try!(self.write(target, &value, location)));
        }
        for init in function.init_slice() {
            let mut to = *target;
            let mut from = *source;
            if let Some(base) = init.base.get() {
                let base = base.class();
                if !cpp_try!(self.adjust_to_base(&mut to, base, location))
                    || !cpp_try!(self.adjust_to_base(&mut from, base, location))
                {
                    return Ok(false);
                }
            } else if let Some(member) = init
                .member
                .get()
                .and_then(|m| m.variable.handle())
                .and_then(|e| e.downcast::<VariableEntity>())
            {
                if !cpp_try!(self.member_slot(target, member, &mut to, location))
                    || !cpp_try!(self.member_slot(source, member, &mut from, location))
                {
                    return Ok(false);
                }
            } else {
                continue;
            }
            let copy = init.constructor.get();
            if copy.is_none_or(|c| c.trivial.get()) {
                let mut value = ConstValueDraft::zero();
                if !cpp_try!(self.read(&from, &mut value, location))
                    || !cpp_try!(self.write(&to, &value, location))
                {
                    return Ok(false);
                }
                continue;
            }
            let copy = copy.must();
            if copy.constructor.get() {
                if !cpp_try!(self.copy_initialized_value(
                    to.r#type().must(),
                    Some(copy),
                    &to,
                    &from,
                    location,
                    None,
                )) {
                    return Ok(false);
                }
                continue;
            }
            let argument = Argument {
                expr: None,
                conversion: None,
                bound: true,
                place: from,
                valued: false,
                value: ConstValueDraft::zero(),
            };
            let mut result = ConstEvalResult::zero();
            if !cpp_try!(self.invoke(copy, Some(&to), &[argument], &mut result, location)) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn subobjects(
        &mut self,
        constructor: &'a FunctionEntity,
        self_place: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        for init in constructor.init_slice() {
            let Some(base_link) = init.base.get() else {
                if !cpp_try!(self.member_initialization(init, self_place, location)) {
                    return Ok(false);
                }
                continue;
            };
            let base = base_link.class();
            let mut place = *self_place;
            if !cpp_try!(self.adjust_to_base(&mut place, base, location)) {
                return Ok(false);
            }
            if init.forwards() {
                let mut forwarded = SmallList::<Argument<'a>, 4>::new();
                let first = self.frames_.last().unwrap().first_local;
                let mut j = first;
                while j < self.locals_.len() {
                    let argument = Argument {
                        expr: None,
                        conversion: None,
                        bound: true,
                        place: self.locals_.at(j).place,
                        valued: false,
                        value: ConstValueDraft::zero(),
                    };
                    cpp_try!(forwarded.push(argument));
                    j = j.wrapping_add(1);
                }
                if !cpp_try!(self.run_constructor(
                    init.constructor.get().must(),
                    &place,
                    forwarded.as_slice(),
                    location,
                )) {
                    return Ok(false);
                }
                continue;
            }
            let written = init
                .mem_initializer
                .get()
                .map(InitializerView::MemInitializer);
            if written.is_none()
                && init
                    .constructor
                    .get()
                    .is_none_or(|constructor| constructor.trivial.get())
            {
                continue;
            }
            let first = self.temporary_mark();
            if !cpp_try!(self.construct(
                base.base.r#type.get().must(),
                &place,
                written,
                init.constructor.get(),
                location,
            )) || !cpp_try!(self.end_full_expression(first))
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn member_initialization(
        &mut self,
        init: &'a SubobjectInit,
        self_place: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !init.inner.is_null() {
            for child in init.inner_slice() {
                if !cpp_try!(self.member_initialization(child, self_place, location)) {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        let Some(member) = init.member.get() else {
            return Ok(true);
        };
        let Some(variable) = member
            .variable
            .handle()
            .and_then(|e| e.downcast::<VariableEntity>())
        else {
            return Ok(true);
        };
        if variable.get().base.name.is_null() {
            return Ok(true);
        }
        let written = if let Some(mem_init) = init.mem_initializer.get() {
            Some(InitializerView::MemInitializer(mem_init))
        } else {
            init.default_initializer
                .get()
                .map(InitializerView::Initializer)
        };
        if written.is_none()
            && init
                .constructor
                .get()
                .is_none_or(|constructor| constructor.trivial.get())
        {
            return Ok(true);
        }
        let constructor = if self.frames_.len() > self.first_frame_ {
            self.frames_.last().unwrap().function
        } else {
            None
        };
        let site = if init.mem_initializer.is_null()
            && let Some(body) = constructor
                .and_then(|c| c.body.borrow())
                .and_then(|b| b.body.get())
        {
            body.base_.location
        } else {
            Self::kNoSourceSite
        };
        let mut site = SourceSiteScope::new(self, site, false);
        let mut place = ConstPlace::zero();
        if !cpp_try!(site.member_slot(self_place, variable, &mut place, location)) {
            return Ok(false);
        }
        let var = variable.get();
        let ty = var.base.r#type.get().must();
        if var
            .base
            .owner
            .get()
            .must()
            .entity
            .get_as::<ClassEntity>()
            .must()
            .key
            .get()
            == TokenKind::KW_UNION
            && ty.kind != TypeKind::LValueReference
            && ty.kind != TypeKind::RValueReference
            && cpp_try!(site.locate_mut(&place, location)).is_none()
        {
            return Ok(false);
        }
        let first = site.temporary_mark();
        Ok(
            cpp_try!(site.construct(ty, &place, written, init.constructor.get(), location,))
                && cpp_try!(site.end_full_expression(first)),
        )
    }
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(super) fn c_initialize(
        &mut self,
        plan: GraphRef<'a, CInitializer>,
        target: &ConstPlace<'a>,
        location: u32,
        mut inherited: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let plan_view = plan.get();
        let ty = plan_view.r#type.get().must();
        inherited = inherited && !plan_view.starts_value.get();
        if ty.kind == TypeKind::Array
            && (self.c_constexpr_initializer_ || inherited || !plan_view.value.is_null())
        {
            let prepared = self.prepare_c_array(plan, target, location, inherited)?;
            if prepared != CArrayInitialization::InPlace {
                return Ok(prepared == CArrayInitialization::Stored);
            }
        }
        if let Some(value_expr) = plan_view.value.node() {
            let mut expr = value_expr;
            if let Some(operand) = CInitializerOperand(Some(value_expr))
                && let Some(literal) = operand.downcast::<FunctionalCastExpr>()
                && literal.compound_static.get()
            {
                expr = literal.get().braced.get().must().upcast();
            }
            let init = ConstructInit::Assign(expr);
            if !self.construct_init(ty, target, Some(init), None, location)? {
                return Ok(false);
            }
            if plan_view.children.is_empty() && plan_view.projection == CInitializerProjection::None
            {
                return Ok(true);
            }
            inherited = true;
        }
        if !inherited {
            let Some(storage) = self.locate_mut(target, location)? else {
                return Ok(false);
            };
            self.zero_into(storage)?;
        }
        if ty.kind != TypeKind::Array {
            for child in plan_view.record_children() {
                let mut place = *target;
                let variable = child
                    .member
                    .get()
                    .must()
                    .variable
                    .handle()
                    .must()
                    .cast::<VariableEntity>();
                if !self.member_slot(target, variable, &mut place, location)? {
                    return Ok(false);
                }
                let child_init = child.initializer.handle().must();
                if !self.c_initialize(child_init, &place, location, inherited)? {
                    return Ok(false);
                }
            }
        } else {
            let mut saved_values = PointerMap::new();
            let mut repeated: Vec<ConstValueDraft<'a>> = Vec::new();
            let elem_ty = ty.element_type().must();
            for child in plan_view.array_children() {
                let mut place = *target;
                place.set_type(Some(elem_ty));
                place.offset =
                    place.offset.wrapping_add(
                        child.index.wrapping_mul(self.size_of(elem_ty, location)?) as i64,
                    );
                let child_init = child.initializer.handle().must();
                if child_init.get().repeat_value {
                    let mut saved = saved_values.find(child_init.as_ptr().cast());
                    let mut index = child.index;
                    let stride = self.size_of(elem_ty, location)? as i64;
                    if saved == PointerMap::kMissing {
                        if !self.c_initialize(child_init, &place, location, inherited)? {
                            return Ok(false);
                        }
                        let view = self.locate_read(&place, location)?;
                        if !view.found() {
                            return Ok(false);
                        }
                        saved = repeated.len() as u32;
                        vector::push(&mut repeated, self.storage_view_draft(view))?;
                        saved_values.set(child_init.as_ptr().cast(), saved)?;
                        index += 1;
                        place.offset = place.offset.wrapping_add(stride);
                    }
                    while index != child.limit {
                        if !self.step(location)? {
                            return Ok(false);
                        }
                        let Some(value) = self.locate_mut(&place, location)? else {
                            return Ok(false);
                        };
                        self.copy_into(value, &repeated[saved as usize])?;
                        index += 1;
                        place.offset = place.offset.wrapping_add(stride);
                    }
                } else if !self.c_initialize(child_init, &place, location, inherited)? {
                    return Ok(false);
                }
            }
        }
        match plan_view.projection {
            CInitializerProjection::Fields | CInitializerProjection::NestedFields => {
                self.c_initialize_field_spans(plan, target, location)
            }
            CInitializerProjection::Rectangles => {
                self.c_initialize_rectangles(plan, target, location)
            }
            CInitializerProjection::None => Ok(true),
        }
    }

    fn c_initialize_field_spans(
        &mut self,
        plan: GraphRef<'a, CInitializer>,
        target: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let element = plan.get().r#type.get().must().element_type().must();
        let stride = self.size_of(element, location)?;
        let lanes = CInitializer::field_spans(plan).unwrap_or(&[]);
        for lane in lanes {
            if lane.kind() != CInitializerFieldKind::Value {
                if !self.c_select_variant(lane, target, stride, location)? {
                    return Ok(false);
                }
                continue;
            }
            let variable = lane
                .member
                .get()
                .map(|member| member.variable.handle().must().cast::<VariableEntity>());
            let mut saved = PointerMap::new();
            let mut values = Vec::new();
            for span in lane.spans() {
                let span_init = span.initializer.handle().must();
                let mut entry = saved.find(span_init.as_ptr().cast());
                for index in span.index..span.limit {
                    let mut field = *target;
                    field.set_type(if variable.is_none() {
                        span_init.get().r#type.get()
                    } else {
                        lane.owner.get()
                    });
                    field.offset = field
                        .offset
                        .wrapping_add(index.wrapping_mul(stride).wrapping_add(lane.offset) as i64);
                    if !self.step(location)? {
                        return Ok(false);
                    }
                    if let Some(variable) = variable {
                        let base = field;
                        if !self.member_slot(&base, variable, &mut field, location)? {
                            return Ok(false);
                        }
                    }
                    if !self.c_initialize_shared(
                        span_init,
                        &field,
                        location,
                        &mut entry,
                        &mut saved,
                        &mut values,
                    )? {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }

    fn c_select_variant(
        &mut self,
        lane: &'a CInitializerFieldSpans,
        target: &ConstPlace<'a>,
        stride: u64,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        for span in lane.spans() {
            for index in span.index..span.limit {
                let mut place = *target;
                place.offset = place
                    .offset
                    .wrapping_add(index.wrapping_mul(stride).wrapping_add(lane.offset) as i64);
                if !self.c_select_variant_at(lane, place, location)? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    pub(super) fn c_select_variant_at(
        &mut self,
        lane: &'a CInitializerFieldSpans,
        mut place: ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let owner_ty = lane.owner.get().must();
        place.set_type(Some(owner_ty));
        if !self.step(location)? {
            return Ok(false);
        }
        let Some(storage) = self.locate_mut(&place, location)? else {
            return Ok(false);
        };
        let storage_draft = self.pool_get(storage);
        if storage_draft.kind != ValueKind::Class {
            return Ok(self.fail(
                location,
                Message::new(c"a union initializer outside the designated object"),
            ));
        }
        let member = lane.member.get().must();
        let ordinal = member.ordinal.get();
        if storage_draft.extra() != ordinal.wrapping_add(1)
            && lane.kind() == CInitializerFieldKind::PreserveVariant
        {
            return Ok(self.fail(
                location,
                Message::new(c"a union initializer that preserves bytes of a different member"),
            ));
        }
        if storage_draft.extra() != ordinal.wrapping_add(1)
            || lane.kind() == CInitializerFieldKind::ResetVariant
        {
            self.pool_with_mut(storage, |v| {
                v.set_extra(ordinal.wrapping_add(1));
            });
            let owner = owner_ty.unqualified_type().class_entity().must();
            let value =
                self.prefix_value(member.variable.get().must().r#type.get().must(), 0, true)?;
            let (elems, _) = self.pool_get(storage).pool_elements().must();
            self.pool_set(
                elems.offset(owner.base_count.get().wrapping_add(ordinal)),
                value,
            );
        }
        Ok(true)
    }

    fn c_initialize_rectangles(
        &mut self,
        plan: GraphRef<'a, CInitializer>,
        target: &ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let row_type = plan.get().r#type.get().must().element_type().must();
        let cell_type = row_type.element_type().must();
        let row_stride = self.size_of(row_type, location)?;
        let cell_stride = self.size_of(cell_type, location)?;
        let mut saved = PointerMap::new();
        let mut values = Vec::new();
        let rectangles = CInitializer::rectangles(plan).unwrap_or(&[]);
        for rectangle in rectangles {
            let rect_init = rectangle.initializer.handle().must();
            let mut entry = saved.find(rect_init.as_ptr().cast());
            for row in rectangle.row..rectangle.row_limit {
                let mut cell = *target;
                cell.set_type(Some(cell_type));
                cell.offset = cell.offset.wrapping_add(
                    row.wrapping_mul(row_stride)
                        .wrapping_add(rectangle.column.wrapping_mul(cell_stride))
                        as i64,
                );
                for _ in rectangle.column..rectangle.column_limit {
                    if !self.step(location)?
                        || !self.c_initialize_shared(
                            rect_init,
                            &cell,
                            location,
                            &mut entry,
                            &mut saved,
                            &mut values,
                        )?
                    {
                        return Ok(false);
                    }
                    cell.offset = cell.offset.wrapping_add(cell_stride as i64);
                }
            }
        }
        Ok(true)
    }

    fn c_initialize_shared(
        &mut self,
        initializer: GraphRef<'a, CInitializer>,
        target: &ConstPlace<'a>,
        location: u32,
        entry: &mut u32,
        saved: &mut PointerMap,
        values: &mut Vec<ConstValueDraft<'a>>,
    ) -> Result<bool, AnalyzerFailure> {
        if *entry == PointerMap::kMissing {
            if !self.c_initialize(initializer, target, location, false)? {
                return Ok(false);
            }
            let view = self.locate_read(target, location)?;
            if !view.found() {
                return Ok(false);
            }
            *entry = values.len() as u32;
            saved.set(initializer.as_ptr().cast(), *entry)?;
            vector::push(values, self.storage_view_draft(view))?;
        } else {
            let Some(value) = self.locate_mut(target, location)? else {
                return Ok(false);
            };
            self.copy_into(value, &values[*entry as usize])?;
        }
        Ok(true)
    }
}
