#![forbid(unsafe_code)]
//! Source-order translation of dev/src/lower/object_lowering.cpp.
//! Object construction, subobject plans and lexical destruction owners.
use super::aggregates_h::{IsAggregateClass, IsSubaggregate, LaneList};
use super::ast_declarations_h::MemInitializer;
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, BuiltinTraitExpr, CallExpr, CastExpr, ConditionalExpr, Expr,
    ExprKind, FunctionalCastExpr, LambdaExpr, LiteralExpr, SelectionExpr, StatementExpr,
};
use super::ast_types_h::{Initializer, InitializerKind};
use super::c_initializer_h::CInitializerOf;
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{
    BaseClass, ClassEntity, DataMember, Entity, EntityKind, FactState, VariableEntity,
};
use super::expression_facts_h::{
    Conversion, ValueCategory, ValueConversion, kImmediateValue, kInitializerList, kIntrinsic,
    kOperatorCall, kReferenceCast, kRewrittenComparison, kUserConverted, kUserLiteral,
};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    AddressPath, AddressPathRoot, ArrayBase, BaseAccess, CallTemporaries, Cleanup,
    ConversionContext, FunctionLowering, HiddenBase, Local, OverlapScope, PathStep, PathStepKind,
    Place, RValue, StaticInitialization, Subobject,
};
use super::function_records_h::{CopyKind, FunctionEntity, SubobjectInit};
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::GnuTrait;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, Opcode, Type as IrType, TypeKind as IrKind, ValueKind,
};
use super::program_lowering_h::{
    EntryVariant, Finalizer, GuardCall, LoweringError, ProgramLowering,
};
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::{Type, TypeKind, kAtomic, kVolatile};
use super::token_kind_h::TokenKind;
use super::vtable_records_h::{NonVirtualAlignment, VirtualBaseCount, VirtualBaseView};
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::arena_link::Link;
use crate::compat::derived::{Derived, GraphRef};
use crate::compat::node::{DraftVal, Must as _, Node, RefNode};
use crate::compat::zeroed::{Zeroed, zeroed};
use std::ptr;

pub(super) fn UserProvided(function: &FunctionEntity) -> bool {
    !function.implicit.get() && !function.defaulted.get() && !function.deleted.get()
}

fn functional_cast_list<'a>(
    cast: Node<'a, FunctionalCastExpr>,
) -> Option<Node<'a, BracedInitList>> {
    cast.get()
        .braced
        .get()
        .or_else(|| cast.get().aggregate.node())
}

/// The list identity for a braced initializer. Only Assign reads the
/// expression's kind. The Braced arm forwards the link unchanged.
fn BracedList<'u>(init: RefNode<'u, Initializer>) -> Option<Node<'u, BracedInitList>> {
    if init.kind == InitializerKind::Braced {
        return init
            .get()
            .expression
            .get()
            .map(Node::cast::<BracedInitList>);
    }
    if init.kind == InitializerKind::Assign
        && init.get().expression.get().must().kind == ExprKind::BracedInit
    {
        return init
            .get()
            .expression
            .get()
            .map(Node::cast::<BracedInitList>);
    }
    None
}

fn array_copy_source<'u>(init: RefNode<'u, Initializer>) -> Node<'u, Expr> {
    if init.kind == InitializerKind::Parenthesized {
        return init.get().arguments.as_nodes()[0].must();
    }
    let source = init.get().expression.get().must();
    if let Some(braced) = source.downcast::<BracedInitList>() {
        braced.get().elements.as_nodes()[0].must()
    } else {
        source
    }
}

/// The entity handle of a record the lowering holds by reference, re-derived
/// from the unit graph's arena slab (the C++ keeps the pointer itself).
fn derived_entity_ref<'u, D: Derived<Base = Entity>>(
    arena: crate::compat::arena_h::MonotonicArena<'u>,
    target: &'u D,
) -> GraphRef<'u, Entity> {
    arena.graph_of(target).upcast()
}

/// Borrowed view over an `Initializer`, `MemInitializer`, or synthetic call/cast
/// initialization form with zero stack-fabricated AST nodes.
#[derive(Clone, Copy)]
enum InitView<'s, 'u> {
    Initializer(RefNode<'u, Initializer>),
    MemInitializer(RefNode<'u, MemInitializer>),
    Braced(Node<'u, BracedInitList>),
    Assign(Node<'u, Expr>),
    Parenthesized(&'s [Option<Node<'u, Expr>>]),
}

impl<'s, 'u: 's> InitView<'s, 'u> {
    fn kind(self) -> InitializerKind {
        match self {
            Self::Initializer(init) => init.kind,
            Self::MemInitializer(init) => {
                if init.braced {
                    InitializerKind::Braced
                } else {
                    InitializerKind::Parenthesized
                }
            }
            Self::Braced(_) => InitializerKind::Braced,
            Self::Assign(_) => InitializerKind::Assign,
            Self::Parenthesized(_) => InitializerKind::Parenthesized,
        }
    }

    fn braced_list(self) -> Option<Node<'u, BracedInitList>> {
        match self {
            Self::Initializer(init) => BracedList(init),
            Self::MemInitializer(init) => {
                if init.braced {
                    init.get().list.get()
                } else {
                    None
                }
            }
            Self::Braced(list) => Some(list),
            Self::Assign(expr) => expr.downcast::<BracedInitList>(),
            Self::Parenthesized(_) => None,
        }
    }

    fn arguments(self) -> &'s [Option<Node<'u, Expr>>] {
        match self {
            Self::Initializer(init) => init.get().arguments.as_nodes(),
            Self::MemInitializer(init) => init.get().arguments.as_nodes(),
            Self::Parenthesized(args) => args,
            Self::Braced(_) | Self::Assign(_) => &[],
        }
    }

    fn expression(self) -> Option<Node<'u, Expr>> {
        match self {
            Self::Initializer(init) => init.get().expression.get(),
            Self::MemInitializer(init) => init.get().list.get().map(Node::upcast),
            Self::Braced(list) => Some(list.upcast()),
            Self::Assign(expr) => Some(expr),
            Self::Parenthesized(_) => None,
        }
    }

    fn elided_source(self) -> Option<Node<'u, Expr>> {
        match self.kind() {
            InitializerKind::Assign => self.expression(),
            InitializerKind::Parenthesized => {
                let args = self.arguments();
                if args.len() == 1 { args[0] } else { None }
            }
            _ => None,
        }
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn object_class(mut r#type: &Type) -> Option<&ClassEntity> {
        while let Some(element) = r#type.array_element() {
            r#type = element;
        }
        r#type.unqualified_type().class_entity()
    }

    pub fn needs_destruction(r#type: &Type) -> bool {
        if r#type.is_reference() {
            return false;
        }
        let Some(entity) = Self::object_class(r#type) else {
            return false;
        };
        let Some(destructor) = entity.destructor.get() else {
            return false;
        };
        if destructor.trivial.get() {
            return false;
        }
        // A union's implicit destructor destroys no variant member.
        entity.key.get() != TokenKind::KW_UNION || !destructor.implicit.get()
    }

    pub(super) fn elidable_source(
        &self,
        expr: Node<'u, Expr>,
        constructor: Option<&'u FunctionEntity>,
    ) -> Result<bool, EmissionFailure> {
        let e = WithoutParentheses(expr);
        let Some(constructor) = constructor else {
            return Ok(false);
        };
        if crate::compat::cpp_try!(self.copies_storage(constructor)) {
            return Ok(false);
        }
        let facts = e.get().facts.get().must();
        Ok(e.kind == ExprKind::Conditional
            && facts.category() == ValueCategory::PRValue
            && constructor.copy_kind.get() != CopyKind::None
            && ClassOfRef(facts.r#type.get().must()).map(ptr::from_ref)
                == ClassOfRef(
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
                        .must(),
                )
                .map(ptr::from_ref))
    }

    pub(super) fn copies_storage(
        &self,
        function: &'u FunctionEntity,
    ) -> Result<bool, EmissionFailure> {
        if function.copy_kind.get() != CopyKind::CopyConstructor
            && function.copy_kind.get() != CopyKind::MoveConstructor
        {
            return Ok(false);
        }
        if !function.trivial.get() {
            return Ok(false);
        }
        let owner = ClassOfRef(
            function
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
        )
        .must();
        if owner.layout.get() != FactState::Done {
            crate::compat::cpp_try!(self.lowering_.size_of(owner.base.r#type.get().must(), 0));
        }
        Ok(!owner.contains_volatile.get())
    }

    pub(super) fn elides_conversion(
        constructor: &'u FunctionEntity,
        conversion: Option<&'u Conversion>,
    ) -> bool {
        if !Self::conversion_function(conversion) {
            return false;
        }
        let conversion = conversion.must();
        if conversion.constructor.borrow().must().is_explicit.get() {
            return false;
        }
        if constructor.copy_kind.get() != CopyKind::CopyConstructor
            && constructor.copy_kind.get() != CopyKind::MoveConstructor
        {
            return false;
        }
        let returned = conversion
            .constructor
            .borrow()
            .must()
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        !(returned.kind == TypeKind::LValueReference || returned.kind == TypeKind::RValueReference)
            && ptr::eq(
                returned.unqualified_type(),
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
                    .must(),
            )
    }
}

pub(super) fn ZeroedByValue(entity: &ClassEntity, depth: u32) -> bool {
    if entity.members_initialized.get() || depth > 64 {
        return false;
    }
    let mut next_base = entity.bases.get();
    while let Some(base) = next_base {
        let cls = base.class();
        if !IsAggregateClass(cls) || !ZeroedByValue(cls, depth.wrapping_add(1)) {
            return false;
        }
        next_base = base.next.get();
    }
    let mut next_member = entity.members.get();
    while let Some(member) = next_member {
        let variable = member.variable.get().must();
        let mut r#type = variable.r#type.get().must();
        while let Some(element) = r#type.array_element() {
            r#type = element;
        }
        if !r#type.is_reference()
            && let Some(cls) = r#type.unqualified_type().class_entity()
            && (!IsAggregateClass(cls) || !ZeroedByValue(cls, depth.wrapping_add(1)))
        {
            return false;
        }
        next_member = member.next.get();
    }
    true
}

impl<'g> OverlapScope<'g> {
    #[inline(never)]
    pub fn new(
        flag: &'g crate::compat::reentrant::Slot<bool>,
        member: Option<&DataMember>,
    ) -> Self {
        let saved = flag.get();
        let cls = if let Some(member) = member
            && member.overlapping.get()
        {
            member
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
        } else {
            None
        };
        flag.set(flag.get() || cls.is_some_and(|class| class.empty.get()));
        Self {
            flag_: flag,
            saved_: saved,
        }
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn virtual_base_order(
        &self,
        entity: &'u ClassEntity,
    ) -> Result<(), crate::compat::BadAlloc> {
        let start = crate::compat::cpp_try!(self.lowering_.virtual_base_order(entity));
        let count = VirtualBaseCount(entity) as usize;
        crate::compat::cpp_try!(self.virtual_order_.reserve(count));
        self.virtual_order_.clear();
        for i in 0..count {
            let base = self.lowering_.virtual_order_store_.at(start + i);
            crate::compat::cpp_try!(self.virtual_order_.push(base));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn call_special(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
        object: Value,
        written: &[Option<Node<'u, Expr>>],
        location: u32,
        elision: bool,
    ) -> Result<(), EmissionFailure> {
        let owner = function
            .base
            .owner
            .get()
            .filter(|owner| owner.kind == ScopeKind::Class)
            .and_then(|owner| owner.entity.get_as::<ClassEntity>());
        let data_only = self.zero_data_only_.get();
        self.zero_data_only_.set(false);
        if elision && !data_only && variant == EntryVariant::Complete {
            crate::compat::cpp_try!(self.materialize(written[0].must(), object, location));
            return Ok(());
        }
        if written.len() == 1
            && Self::elides_conversion(
                function,
                WithoutParentheses(written[0].must())
                    .get()
                    .facts
                    .get()
                    .must()
                    .conversion
                    .borrow(),
            )
        {
            let e = WithoutParentheses(written[0].must());
            let facts = e.get().facts.get().must();
            let conversion = facts.conversion.borrow().must();
            crate::compat::cpp_try!(self.call_conversion(
                e,
                facts,
                conversion.constructor.borrow().must(),
                object,
            ));
            return Ok(());
        }
        let declared = self.declaring_.get();
        self.declaring_.set(false);
        if written.len() == 1
            && crate::compat::cpp_try!(self.copies_storage(function))
            && !Self::conversion_function(
                WithoutParentheses(written[0].must())
                    .get()
                    .facts
                    .get()
                    .must()
                    .conversion
                    .borrow(),
            )
        {
            let e = WithoutParentheses(written[0].must());
            let facts = e.get().facts.get().must();
            if facts.category() == ValueCategory::PRValue
                && ClassOfRef(facts.r#type.get().must()).map(ptr::from_ref)
                    == owner.map(ptr::from_ref)
            {
                crate::compat::cpp_try!(self.materialize(e, object, location));
                return Ok(());
            }
        }
        if written.len() == 1
            && crate::compat::cpp_try!(self.copies_storage(function))
            && !Self::conversion_function(
                WithoutParentheses(written[0].must())
                    .get()
                    .facts
                    .get()
                    .must()
                    .conversion
                    .borrow(),
            )
        {
            let owner = owner.must();
            let first = written[0].must();
            if owner.empty.get() && Self::side_effect_free(first, false, 0) {
                return Ok(());
            }
            let source = crate::compat::cpp_try!(
                self.bind_reference(
                    first,
                    function
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .param_list()[0],
                    ConversionContext::Argument,
                    false,
                )
            );
            if !owner.empty.get() && data_only {
                let alignment = crate::compat::cpp_try!(
                    self.lowering_
                        .alignment_of(owner.base.r#type.get().must(), location)
                );
                crate::compat::cpp_try!(self.copy_span(
                    source,
                    object,
                    owner.nvsize.get(),
                    alignment,
                ));
            } else if !owner.empty.get() {
                crate::compat::cpp_try!(self.copy_object(
                    owner.base.r#type.get(),
                    source,
                    object,
                    location,
                ));
            }
            return Ok(());
        }
        let throws = !function.destructor.get()
            && crate::compat::cpp_try!(self.call_may_throw(Some(function)));
        self.declared_construction_.set(declared);
        crate::compat::cpp_try!(self.note_call_arguments(Some(function), written));
        crate::compat::cpp_try!(self.begin_call(throws));
        self.declared_construction_.set(false);
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(object));
        let hidden = ProgramLowering::HiddenBaseParameters(function, variant);
        if hidden && function.constructor.get() && !written.is_empty() {
            crate::compat::cpp_try!(self.hidden_base_vtt(location));
        }
        if function.constructor.get() {
            crate::compat::cpp_try!(self.arguments(
                written,
                function.base.r#type.get().must().canonical_type(),
                Some(function),
                location,
            ));
        }
        if hidden {
            crate::compat::cpp_try!(self.hidden_base_arguments(base, location));
        }
        crate::compat::cpp_try!(self.lowering_.demand(function, variant));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.entry_symbol(function, variant)
        ));
        crate::compat::cpp_try!(self.emit_call(
            IrType::scalar(IrKind::Void),
            callee,
            base,
            kNoId,
            throws,
            elision,
        ));
        self.end_call(throws);
        Ok(())
    }

    #[inline(never)]
    pub fn call_constructor(
        &self,
        constructor: &'u FunctionEntity,
        object: Value,
        argument: Node<'u, Expr>,
        conversion: Option<&'u Conversion>,
        location: u32,
        elision: bool,
    ) -> Result<(), EmissionFailure> {
        let signature = constructor.base.r#type.get().must().canonical_type();
        let owner = ClassOfRef(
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
                .must(),
        )
        .must();
        if elision && !self.zero_data_only_.get() {
            crate::compat::cpp_try!(self.materialize(argument, object, location));
            return Ok(());
        }
        if Self::elides_conversion(constructor, conversion) {
            let normalized = WithoutParentheses(argument);
            crate::compat::cpp_try!(self.call_conversion(
                argument,
                normalized.get().facts.get().must(),
                conversion.must().constructor.borrow().must(),
                object,
            ));
            return Ok(());
        }
        if crate::compat::cpp_try!(self.copies_storage(constructor))
            && !Self::conversion_function(conversion)
        {
            let e = WithoutParentheses(argument);
            let facts = e.get().facts.get().must();
            if facts.category() == ValueCategory::PRValue
                && ClassOfRef(facts.r#type.get().must()).is_some_and(|cls| ptr::eq(cls, owner))
            {
                crate::compat::cpp_try!(self.materialize(e, object, location));
                return Ok(());
            }
            let source = crate::compat::cpp_try!(self.bind_converted(
                argument,
                conversion,
                signature.param_list()[0],
                ConversionContext::Argument,
                false,
            ));
            if !owner.empty.get() {
                crate::compat::cpp_try!(self.copy_object(
                    owner.base.r#type.get(),
                    source,
                    object,
                    location,
                ));
            }
            return Ok(());
        }
        let throws = crate::compat::cpp_try!(self.call_may_throw(Some(constructor)));
        crate::compat::cpp_try!(self.begin_call(throws));
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(object));
        crate::compat::cpp_try!(self.push_converted(
            argument,
            if signature.param_count() != 0 {
                Some(signature.param_list()[0])
            } else {
                None
            },
            conversion,
        ));
        for i in 1..signature.param_count() {
            if constructor
                .default_arguments_slice()
                .is_none_or(|defaults| defaults[i as usize].is_null())
            {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a constructor call without an argument for a parameter",
                ))
                .into());
            }
            crate::compat::cpp_try!(self.push_default_argument(
                Some(constructor),
                i,
                signature.param_list()[i as usize],
                location,
            ));
        }
        crate::compat::cpp_try!(self.lowering_.demand(constructor, EntryVariant::Complete));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_
                .entry_symbol(constructor, EntryVariant::Complete)
        ));
        crate::compat::cpp_try!(self.emit_call(
            IrType::scalar(IrKind::Void),
            callee,
            base,
            kNoId,
            throws,
            elision,
        ));
        self.end_call(throws);
        Ok(())
    }

    #[inline(never)]
    pub fn construct_from(
        &self,
        constructor: &'u FunctionEntity,
        object: Value,
        source: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let signature = constructor.base.r#type.get().must().canonical_type();
        let owner = ClassOfRef(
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
                .must(),
        )
        .must();
        if crate::compat::cpp_try!(self.copies_storage(constructor)) {
            if !owner.empty.get() {
                crate::compat::cpp_try!(self.copy_object(
                    owner.base.r#type.get(),
                    source,
                    object,
                    location,
                ));
            }
            return Ok(());
        }
        let throws = crate::compat::cpp_try!(self.call_may_throw(Some(constructor)));
        crate::compat::cpp_try!(self.begin_call(throws));
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(object));
        crate::compat::cpp_try!(self.arguments_.push(source));
        for i in 1..signature.param_count() {
            if constructor
                .default_arguments_slice()
                .is_none_or(|defaults| defaults[i as usize].is_null())
            {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a constructor call without an argument for a parameter",
                ))
                .into());
            }
            crate::compat::cpp_try!(self.push_default_argument(
                Some(constructor),
                i,
                signature.param_list()[i as usize],
                location,
            ));
        }
        crate::compat::cpp_try!(self.lowering_.demand(constructor, EntryVariant::Complete));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_
                .entry_symbol(constructor, EntryVariant::Complete)
        ));
        crate::compat::cpp_try!(self.emit_call(
            IrType::scalar(IrKind::Void),
            callee,
            base,
            kNoId,
            throws,
            false,
        ));
        self.end_call(throws);
        Ok(())
    }

    #[inline(never)]
    pub fn materialize(
        &self,
        expr: Node<'u, Expr>,
        object: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let saved = self.aggregate_extension_.get();
        self.aggregate_extension_.set(None);
        crate::compat::cpp_try!(self.materialize_prvalue(expr, object, location));
        self.aggregate_extension_.set(saved);
        Ok(())
    }

    pub fn materialize_extended(
        &self,
        expr: Node<'u, Expr>,
        object: Value,
        owner: Option<GraphRef<'u, Entity>>,
        persistent: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if owner.is_none() && !persistent {
            return self.materialize(expr, object, location);
        }
        let saved = self.aggregate_extension_.get();
        let saved_static = self.static_object_.get();
        self.aggregate_extension_.set(owner);
        self.static_object_.set(owner.is_none());
        crate::compat::cpp_try!(self.materialize_prvalue(expr, object, location));
        self.aggregate_extension_.set(saved);
        self.static_object_.set(saved_static);
        Ok(())
    }

    pub fn slot_address_again(&self, address: Value) -> Result<Value, EmissionFailure> {
        if !address.is(ValueKind::Temp) {
            return Ok(address);
        }
        let slot = self.builder_.with_body(|body| {
            let def = body.temps[address.index as usize].def;
            if def == kNoId
                || body.instructions[def as usize].op != Opcode::Addr
                || !body.instructions[def as usize].ops[0].is(ValueKind::Slot)
            {
                None
            } else {
                Some(body.instructions[def as usize].ops[0])
            }
        });
        let Some(slot) = slot else {
            return Ok(address);
        };
        let mut place: Place = zeroed();
        place.storage = slot;
        self.address_of(&place)
    }

    #[inline(never)]
    pub fn element_address(
        &self,
        array: Value,
        element: u64,
        size: u64,
    ) -> Result<Value, EmissionFailure> {
        let i64 = IrType::scalar(IrKind::I64);
        let mut offset = crate::compat::cpp_try!(self.integer(i64, element));
        if size != 1 {
            let scale = crate::compat::cpp_try!(self.integer(i64, size));
            offset = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &offset, &scale, 0));
        }
        Ok(crate::compat::cpp_try!(self.index(
            IrType::scalar(IrKind::I8),
            super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
            array,
            &offset,
        ))
        .value)
    }

    #[inline(never)]
    pub fn destroy(
        &self,
        ty: &'u Type,
        object: Value,
        location: u32,
        row: bool,
    ) -> Result<(), EmissionFailure> {
        if ty.kind == TypeKind::Array {
            let element = ty.element_type().must();
            let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
            let i64 = IrType::scalar(IrKind::I64);
            for i in (0..ty.bound).rev() {
                let at = if row {
                    let offset = crate::compat::cpp_try!(self.integer(i64, i.wrapping_mul(size)));
                    crate::compat::cpp_try!(self.index(
                        IrType::scalar(IrKind::I8),
                        super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                        object,
                        &offset,
                    ))
                    .value
                } else {
                    crate::compat::cpp_try!(self.element_address(object, i, size))
                };
                crate::compat::cpp_try!(self.destroy(element, at, location, true));
            }
            return Ok(());
        }
        let Some(entity) = ClassOfRef(ty) else {
            return Ok(());
        };
        let Some(destructor) = entity.destructor.get().filter(|dtor| !dtor.trivial.get()) else {
            return Ok(());
        };
        self.call_special(
            destructor,
            EntryVariant::Complete,
            object,
            &[],
            location,
            false,
        )
    }
}

// Original local DeclaredStart's destructor clears this one borrowed member
// at scope exit; it borrows the member's slot shared, so no owner reference
// is held across the calls made during its life.
struct DeclaredStart<'g> {
    block: &'g crate::compat::reentrant::Slot<u32>,
}
impl Drop for DeclaredStart<'_> {
    fn drop(&mut self) {
        self.block.set(kNoId);
    }
}

// Original local destroy_local::Restore; lexical destruction includes typed errors.
struct Restore<'g> {
    flag: &'g crate::compat::reentrant::Slot<bool>,
    saved: bool,
}
impl Drop for Restore<'_> {
    fn drop(&mut self) {
        self.flag.set(self.saved);
    }
}

#[path = "object_lowering/initialization.rs"]
mod initialization;
#[path = "object_lowering/object_lifetime.rs"]
mod object_lifetime;
use object_lifetime::CaptureInitializer;
