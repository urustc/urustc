#![forbid(unsafe_code)]
//! Source-order translation of dev/src/lower/statement_lowering.cpp.
use super::aggregates_h::LaneList;
use super::ast_declarations_h::{Decl, DeclKind, InitDeclarator, SimpleDecl};
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, CastExpr, ConditionalExpr, CoroutineExpr, Expr, ExprKind,
    FunctionalCastExpr, LiteralExpr, StatementExpr, ThrowExpr, UnaryExpr,
};
use super::ast_statements_h::{
    AmbiguousStmt, AsmStmt, CaseStmt, ChosenReading, CompoundStmt, ConditionDeclaration,
    ConditionalLoopStmt, DeclarationStmt, DoStmt, ExpressionStmt, ForStmt, GotoStmt, IfStmt,
    LabeledStmt, LiveElse, LiveThen, RangeForStmt, StatementExprValue, Stmt, StmtKind, TryStmt,
    ValueStmt,
};
use super::ast_types_h::{Declarator, Initializer, InitializerKind};
use super::binding_records_h::VariableInitializer;
use super::conversions_h::{IsFloating, IsVoid};
use super::entity_records_h::{ClassEntity, ConstantState, Entity, VariableEntity};
use super::expression_facts_h::{Conversion, ValueCategory, ValueConversion};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    AddressPath, AddressPathRoot, AsmOutputCapture, BaseAccess, BitField, BitFieldUpdate,
    BitFieldUpdateKind, CallMark, Cleanup, ContextReturns, ConversionContext, DebugScope,
    FunctionLowering, HiddenBase, InitElement, JumpTargets, LexicalScope, LiveNode, Local, Place,
    RValue, SwitchLabels, TrackedLifetimes,
};
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::lowir_instruction_h::{
    BlockId, InstId, Instruction, Literal, Value, Value as IrValue, kNoId,
};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{Opcode, Type as IrType, TypeKind as IrKind};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{LoweringError, ProgramLowering, SoftFloat, SoftFloatOf};
use super::semantic_graph_h::{Binding, BindingKind};
use super::semantic_types_h::{Type, TypeKind, kAtomic, kConst, kVolatile};
use super::string_literals_h::ReadStringCodeUnits;
use super::symbol_lowering_cpp::SymbolFailure;
use super::token_kind_h::TokenKind;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node, RefNode};
use crate::compat::vector;
use std::convert::Infallible;
use std::ptr;

#[derive(Clone, Copy)]
struct LocalInit<'u> {
    declarator: Option<RefNode<'u, Declarator>>,
    initializer: Option<RefNode<'u, Initializer>>,
    declared: Option<&'u Binding>,
    source: Option<&'u InitDeclarator>,
}

impl<'u> LocalInit<'u> {
    fn from_init(init: &'u InitDeclarator) -> Self {
        Self {
            declarator: init.declarator.get(),
            initializer: init.initializer.get(),
            declared: init.declared.get(),
            source: Some(init),
        }
    }

    fn empty() -> Self {
        Self {
            declarator: None,
            initializer: None,
            declared: None,
            source: None,
        }
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn initialize_object(
        &self,
        ty: &'u Type,
        base: Value,
        init: Node<'u, Expr>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if init.kind == ExprKind::BracedInit
            && let Some(plan) = super::c_initializer_h::CInitializerOf(Some(init))
        {
            let path = AddressPath {
                root: AddressPathRoot::Value,
                base,
                first_step: self.path_steps_.len(),
            };
            return self.c_initialize(plan, None, &path, ty.cv, location, false);
        }
        if ty.kind == TypeKind::Array
            && ty.bound > 8
            && ty.element_type().must().kind != TypeKind::Array
            && ty
                .element_type()
                .must()
                .unqualified_type()
                .class_entity()
                .is_none()
        {
            let mut item = WithoutParentheses(init);
            let mut written = ty.bound;
            if item.kind == ExprKind::BracedInit {
                let list = item.cast::<BracedInitList>();
                written = u64::from(list.elements.len());
                if written == 1 {
                    item = WithoutParentheses(list.get().elements.get(0).must().get().must());
                }
            }
            if item.kind == ExprKind::Literal
                && item.get().facts.get().must().r#type.get().must().kind == TypeKind::Array
            {
                written = item.get().facts.get().must().r#type.get().must().bound;
            }
            if written < ty.bound && ty.bound - written > 8 {
                return self.structured_single_item(ty, base, init, location, false, false);
            }
        }
        let mut elements = Vec::new();
        crate::compat::cpp_try!(self.flatten_initializer(
            ty,
            Some(init),
            0,
            location,
            &mut elements
        ));
        for element in &elements {
            let mut place: Place = crate::compat::zeroed::zeroed();
            Self::qualify(&mut place, element.r#type);
            if element.offset == 0 {
                place.storage = base;
            } else {
                let offset = crate::compat::cpp_try!(
                    self.integer(IrType::scalar(IrKind::I64), element.offset)
                );
                place.storage = crate::compat::cpp_try!(self.index(
                    IrType::scalar(IrKind::I8),
                    super::ir_symbol_model_h::IPK_NONE.0,
                    base,
                    &offset,
                ))
                .value;
            }
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element.r#type));
            let value = if let Some(expr) = element.expr
                && element.r#type.is_reference()
            {
                RValue {
                    value: crate::compat::cpp_try!(self.bind_reference(
                        expr,
                        element.r#type,
                        ConversionContext::Initialization,
                        false,
                    )),
                    r#type: storage,
                }
            } else if let Some(expr) = element.expr
                && expr.kind == ExprKind::BracedInit
            {
                crate::compat::cpp_try!(
                    self.vector_list(element.r#type, expr.cast::<BracedInitList>())
                )
            } else if let Some(expr) = element.expr {
                let value =
                    crate::compat::cpp_try!(self.operand(expr, ConversionContext::Initialization));
                crate::compat::cpp_try!(self.fit(&value, element.r#type))
            } else if element.has_unit {
                crate::compat::cpp_try!(self.integer(storage, element.unit))
            } else {
                crate::compat::cpp_try!(self.zero_value(element.r#type))
            };
            crate::compat::cpp_try!(self.store_initializer(storage, &value, &place));
        }
        Ok(())
    }

    pub fn flatten_initializer(
        &self,
        ty: &'u Type,
        mut init: Option<Node<'u, Expr>>,
        offset: u64,
        location: u32,
        out: &mut Vec<InitElement<'u>>,
    ) -> Result<(), EmissionFailure> {
        if ty.kind == TypeKind::Array {
            let element = ty.element_type().must();
            let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
            let mut literal = init.map(WithoutParentheses);
            if let Some(lit) = literal
                && lit.kind == ExprKind::BracedInit
            {
                let list = lit.cast::<BracedInitList>();
                if list.elements.len() == 1
                    && let Some(first_elem) = list.get().elements.get(0).must().get()
                    && WithoutParentheses(first_elem).kind == ExprKind::Literal
                    && first_elem.get().facts.get().must().r#type.get().must().kind
                        == TypeKind::Array
                {
                    literal = Some(WithoutParentheses(first_elem));
                } else {
                    for i in 0..ty.bound {
                        let item = if i < u64::from(list.elements.len()) {
                            list.get().elements.get(i as u32).must().get()
                        } else {
                            None
                        };
                        crate::compat::cpp_try!(self.flatten_initializer(
                            element,
                            item,
                            offset.wrapping_add(i.wrapping_mul(size)),
                            location,
                            out,
                        ));
                    }
                    return Ok(());
                }
            }
            if let Some(lit) = literal
                && lit.kind == ExprKind::Literal
            {
                let mut scratch = Vec::new();
                let units = crate::compat::cpp_try!(
                    ReadStringCodeUnits(lit.cast::<LiteralExpr>(), &mut scratch, None)
                        .map_err(SymbolFailure::from)
                );
                if !units.has_units() {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        location,
                        c"an invalid string literal",
                    ))
                    .into());
                }
                for i in 0..ty.bound {
                    crate::compat::cpp_try!(vector::push(
                        out,
                        InitElement {
                            expr: None,
                            r#type: element,
                            offset: offset.wrapping_add(i.wrapping_mul(size)),
                            has_unit: true,
                            unit: if i < units.size() as u64 {
                                units.unit(i as usize)
                            } else {
                                0
                            },
                        },
                    ));
                }
                return Ok(());
            }
            if literal.is_some() {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"an array initialized from an expression",
                ))
                .into());
            }
            for i in 0..ty.bound {
                crate::compat::cpp_try!(self.flatten_initializer(
                    element,
                    None,
                    offset.wrapping_add(i.wrapping_mul(size)),
                    location,
                    out,
                ));
            }
            return Ok(());
        }
        if ty.unqualified_type().kind == TypeKind::Class {
            let entity = ty.unqualified_type().class_entity().must();
            let list = init
                .filter(|expr| expr.kind == ExprKind::BracedInit)
                .map(|expr| expr.cast::<BracedInitList>());
            if init.is_some() && list.is_none() {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"copying a class object here is not supported",
                ))
                .into());
            }
            let mut next = 0u32;
            let mut member = entity.members.get();
            while let Some(current) = member {
                let variable = current.variable.get_as::<VariableEntity>().must();
                if current.bit_field.get() {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        location,
                        c"a bit-field in a flattened initializer is not supported",
                    ))
                    .into());
                }
                let item = if let Some(list) = list
                    && next < list.elements.len()
                {
                    let item = list.get().elements.get(next).must().get();
                    next += 1;
                    item
                } else {
                    None
                };
                let member_type = crate::compat::cpp_try!(
                    self.lowering_
                        .unit_graph()
                        .types
                        .qualified(variable.base.r#type.get().must(), ty.cv & kVolatile)
                );
                let member_offset =
                    crate::compat::cpp_try!(self.lowering_.member_offset(variable, location));
                crate::compat::cpp_try!(self.flatten_initializer(
                    member_type,
                    item,
                    offset.wrapping_add(member_offset),
                    location,
                    out,
                ));
                member = current.next.get();
            }
            return Ok(());
        }
        if let Some(expr) = init
            && expr.kind == ExprKind::BracedInit
            && !LaneList(ty, Some(expr.cast::<BracedInitList>()))
        {
            let list = expr.cast::<BracedInitList>();
            init = if list.elements.is_empty() {
                None
            } else {
                list.get().elements.get(0).must().get()
            };
        }
        crate::compat::cpp_try!(vector::push(
            out,
            InitElement {
                expr: init,
                r#type: ty,
                offset,
                has_unit: false,
                unit: 0,
            },
        ));
        Ok(())
    }

    #[inline(never)]
    pub fn initialize_storage(
        &self,
        ty: &'u Type,
        place: &Place,
        initializer: RefNode<'u, Initializer>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let init_ref = initializer.get();
        if init_ref.array_copy.get() {
            return self.initialize_array_copy(ty, place, initializer, None, location);
        }
        let expr = if init_ref.kind == InitializerKind::Parenthesized {
            if init_ref.arguments.len() == 1 {
                init_ref.arguments.get(0).must().get()
            } else {
                None
            }
        } else {
            init_ref.expression.get()
        };
        let Some(mut expr) = expr else {
            if init_ref.kind != InitializerKind::Parenthesized || !init_ref.arguments.is_empty() {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"an initializer outside the procedural lowering slice",
                ))
                .into());
            }
            if ty.kind == TypeKind::Array {
                let base = crate::compat::cpp_try!(self.address_of(place));
                let path = AddressPath {
                    root: AddressPathRoot::Value,
                    base,
                    first_step: self.path_steps_.len(),
                };
                crate::compat::cpp_try!(self.aggregate_array(ty, &path, None, location));
            } else {
                let value = crate::compat::cpp_try!(self.zero_value(ty));
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
                crate::compat::cpp_try!(self.store_initializer(storage, &value, place));
            }
            return Ok(());
        };
        if ty.kind == TypeKind::Array && ty.element_type().must().kind == TypeKind::Array {
            let address = crate::compat::cpp_try!(self.address_of(place));
            crate::compat::cpp_try!(
                self.structured_single_item(ty, address, expr, location, false, false)
            );
            return Ok(());
        }
        if ty.kind == TypeKind::Array || ty.unqualified_type().kind == TypeKind::Class {
            let address = crate::compat::cpp_try!(self.address_of(place));
            crate::compat::cpp_try!(self.initialize_object(ty, address, expr, location));
            return Ok(());
        }
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        if expr.kind == ExprKind::BracedInit {
            let list = expr.cast::<BracedInitList>();
            if list.elements.is_empty() {
                let value = crate::compat::cpp_try!(self.zero_value(ty));
                crate::compat::cpp_try!(self.store_initializer(storage, &value, place));
                return Ok(());
            }
            if LaneList(ty, Some(list)) {
                let value = crate::compat::cpp_try!(self.vector_list(ty, list));
                crate::compat::cpp_try!(self.store(storage, &value, place));
                return Ok(());
            }
            expr = list.get().elements.get(0).must().get().must();
        }
        let value = crate::compat::cpp_try!(self.operand(expr, ConversionContext::Initialization));
        let value = crate::compat::cpp_try!(self.fit(&value, ty));
        crate::compat::cpp_try!(self.store_initializer(storage, &value, place));
        Ok(())
    }
}

// The original nested ExpressionScope lives in this body file. It holds a Copy
// FunctionLowering handle through construction, nested lowering and Drop (every
// member it saves and restores is a slot); Vec owns precisely the source
// call-mark swap buffer. `element_count_` is scoped separately via
// `ScopedMutSlot::with_cleared` in `statement_expression`.
struct ExpressionScope<'p, 'a, 'u> {
    f: FunctionLowering<'p, 'a, 'u>,
    marks: Vec<CallMark>,
    choice_root: Option<Node<'u, Expr>>,
    guard_scopes: u32,
    guarded_branches: u32,
    unreachable_operands: u32,
    regions_opened: u32,
    reopened_choices: u32,
    guard_block: BlockId,
    guard_after: InstId,
    full_expression: bool,
    region_segment: bool,
    nothrow_segment: bool,
    segment_temporaries: bool,
    deferred_region: bool,
    hidden_eh: bool,
    hidden_context: bool,
    construction: bool,
    construction_depth: usize,
    split_block: BlockId,
    declaring: bool,
    declared_construction: bool,
    zero_data_only: bool,
    passing_empty: bool,
    eager_call: bool,
    static_local: bool,
    aggregate_extension: Option<GraphRef<'u, Entity>>,
    scope_extension: Option<GraphRef<'u, Entity>>,
    aggregate_members: usize,
    member_regions: bool,
    counted_item: bool,
    bit_unit: u64,
    bit_high: u64,
    bit_limit: u64,
    hidden_base: HiddenBase,
    call_object_class: Option<&'u ClassEntity>,
    conditional_slot: Value,
    tracked: TrackedLifetimes,
}

impl<'p, 'a, 'u> ExpressionScope<'p, 'a, 'u> {
    fn new(f: FunctionLowering<'p, 'a, 'u>) -> Result<Self, EmissionFailure> {
        // The first fallible close finishes before buffer/state capture.
        crate::compat::cpp_try!(f.close_region());
        f.drop_segment_floor();
        let mut marks = Vec::new();
        f.call_marks_.swap(&mut marks);
        let choice_root = f.choice_root_.get();
        let guard_scopes = f.guard_scopes_.get();
        let guarded_branches = f.guarded_branches_.get();
        let unreachable_operands = f.unreachable_operands_.get();
        let regions_opened = f.regions_opened_.get();
        let reopened_choices = f.reopened_choices_.get();
        let guard_block = f.guard_block_.get();
        let guard_after = f.guard_after_.get();
        let full_expression = f.full_expression_.get();
        let region_segment = f.region_segment_.get();
        let nothrow_segment = f.nothrow_segment_.get();
        let segment_temporaries = f.segment_temporaries_.get();
        let deferred_region = f.deferred_region_.get();
        let hidden_eh = f.hidden_eh_.get();
        let hidden_context = f.hidden_context_.get();
        let construction = f.construction_.get();
        let construction_depth = f.construction_depth_.get();
        let split_block = f.split_block_.get();
        let declaring = f.declaring_.get();
        let declared_construction = f.declared_construction_.get();
        let zero_data_only = f.zero_data_only_.get();
        let passing_empty = f.passing_empty_.get();
        let eager_call = f.eager_call_.get();
        let static_local = f.static_local_.get();
        let aggregate_extension = f.aggregate_extension_.get();
        let scope_extension = f.scope_extension_.get();
        let aggregate_members = f.aggregate_members_.get();
        let member_regions = f.member_regions_.get();
        let counted_item = f.counted_item_.get();
        let bit_unit = f.bit_unit_.get();
        let bit_high = f.bit_high_.get();
        let bit_limit = f.bit_limit_.get();
        let hidden_base = f.hidden_base_.get();
        let call_object_class = f.call_object_class_.get();
        let conditional_slot = f.conditional_slot_.get();
        let tracked = f.tracked_.get();
        {
            let mut value = f.tracked_.get();
            value.active = false;
            f.tracked_.set(value);
        }
        f.choice_root_.set(None);
        f.guard_scopes_.set(0);
        f.guarded_branches_.set(0);
        f.unreachable_operands_.set(0);
        f.reopened_choices_.set(0);
        f.full_expression_.set(false);
        f.region_segment_.set(false);
        f.nothrow_segment_.set(false);
        f.segment_temporaries_.set(false);
        f.deferred_region_.set(false);
        f.hidden_eh_.set(false);
        f.hidden_context_.set(false);
        f.construction_.set(false);
        f.split_block_.set(kNoId);
        f.declaring_.set(false);
        f.declared_construction_.set(false);
        f.zero_data_only_.set(false);
        f.passing_empty_.set(false);
        f.eager_call_.set(false);
        f.static_local_.set(false);
        f.aggregate_extension_.set(None);
        f.scope_extension_.set(None);
        f.aggregate_members_.set(usize::MAX);
        f.member_regions_.set(false);
        f.counted_item_.set(false);
        f.bit_unit_.set(0);
        f.bit_high_.set(0);
        f.bit_limit_.set(u64::MAX);
        {
            let mut value = f.hidden_base_.get();
            value.active = false;
            f.hidden_base_.set(value);
        }
        f.call_object_class_.set(None);
        Ok(Self {
            f,
            marks,
            choice_root,
            guard_scopes,
            guarded_branches,
            unreachable_operands,
            regions_opened,
            reopened_choices,
            guard_block,
            guard_after,
            full_expression,
            region_segment,
            nothrow_segment,
            segment_temporaries,
            deferred_region,
            hidden_eh,
            hidden_context,
            construction,
            construction_depth,
            split_block,
            declaring,
            declared_construction,
            zero_data_only,
            passing_empty,
            eager_call,
            static_local,
            aggregate_extension,
            scope_extension,
            aggregate_members,
            member_regions,
            counted_item,
            bit_unit,
            bit_high,
            bit_limit,
            hidden_base,
            call_object_class,
            conditional_slot,
            tracked,
        })
    }

    #[allow(dead_code)]
    fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }

    #[allow(dead_code)]
    fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
}

impl Drop for ExpressionScope<'_, '_, '_> {
    fn drop(&mut self) {
        let f = self.f;
        f.call_marks_.swap(&mut self.marks);
        f.move_expression_region_start();
        f.choice_root_.set(self.choice_root);
        f.guard_scopes_.set(self.guard_scopes);
        f.guarded_branches_.set(self.guarded_branches);
        f.unreachable_operands_.set(self.unreachable_operands);
        f.regions_opened_.set(self.regions_opened);
        f.reopened_choices_.set(self.reopened_choices);
        f.guard_block_.set(self.guard_block);
        f.guard_after_.set(self.guard_after);
        f.full_expression_.set(self.full_expression);
        f.region_segment_.set(self.region_segment);
        f.nothrow_segment_.set(self.nothrow_segment);
        f.segment_temporaries_.set(self.segment_temporaries);
        f.deferred_region_.set(self.deferred_region);
        f.hidden_eh_.set(self.hidden_eh);
        f.hidden_context_.set(self.hidden_context);
        f.construction_.set(self.construction);
        f.construction_depth_.set(self.construction_depth);
        f.split_block_.set(self.split_block);
        f.declaring_.set(self.declaring);
        f.declared_construction_.set(self.declared_construction);
        f.zero_data_only_.set(self.zero_data_only);
        f.passing_empty_.set(self.passing_empty);
        f.eager_call_.set(self.eager_call);
        f.static_local_.set(self.static_local);
        f.aggregate_extension_.set(self.aggregate_extension);
        f.scope_extension_.set(self.scope_extension);
        f.aggregate_members_.set(self.aggregate_members);
        f.member_regions_.set(self.member_regions);
        f.counted_item_.set(self.counted_item);
        f.bit_unit_.set(self.bit_unit);
        f.bit_high_.set(self.bit_high);
        f.bit_limit_.set(self.bit_limit);
        f.hidden_base_.set(self.hidden_base);
        f.call_object_class_.set(self.call_object_class);
        f.conditional_slot_.set(self.conditional_slot);
        f.tracked_.set(self.tracked);
    }
}

struct FloatScope<'p, 'a, 'u> {
    lowering: FunctionLowering<'p, 'a, 'u>,
    saved: u8,
}

impl<'p, 'a, 'u> FloatScope<'p, 'a, 'u> {
    fn new(lowering: FunctionLowering<'p, 'a, 'u>, stmt: &CompoundStmt) -> Self {
        let saved = lowering.c_float_settings_.get();
        let mut state = stmt.base_.c_float_settings;
        if state & Stmt::FloatContract != 0
            && (state & Stmt::FenvAccess != 0
                || !super::target_model_h::is_aarch64(lowering.program_.target()))
        {
            state &= !Stmt::FloatContract;
        }
        lowering.c_float_settings_.set(state);
        Self { lowering, saved }
    }
}

impl Drop for FloatScope<'_, '_, '_> {
    fn drop(&mut self) {
        self.lowering.c_float_settings_.set(self.saved);
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn statement_expression(
        &self,
        expr: Node<'u, StatementExpr>,
        object: Value,
    ) -> Result<RValue, EmissionFailure> {
        let _lexical = crate::compat::cpp_try!(LexicalScope::new(self, true));
        let _scope = crate::compat::cpp_try!(ExpressionScope::new(*self));
        self.element_count_.with_cleared(|| {
            let block = expr.get().body.get().must();
            let _floating = FloatScope::new(*self, block.get());
            let depth = self.cleanups_.len();
            if !block.get().items.is_empty() {
                let contexts = self.scan_contexts_.get();
                let context = self.scan_context_.get();
                self.scan_contexts_.set(self.eh_contexts_.len() as u32);
                self.scan_context_
                    .set(self.eh_contexts_.last().map_or(ptr::null(), |c| c.key));
                self.scan_floor_.set(depth.wrapping_add(1) as u32);
                crate::compat::cpp_try!(self.count_returns(block.upcast(), Self::kNoLive));
                self.scan_floor_.set(0);
                self.scan_contexts_.set(contexts);
                self.scan_context_.set(context);
            }
            let expr_type = expr.get().base_.facts.get().must().r#type.get().must();
            let last = if IsVoid(expr_type) {
                None
            } else {
                StatementExprValue(expr)
            };
            let value = last.and_then(|stmt| stmt.get().expression.get());
            let statements = if value.is_some() {
                block.get().items.len() - 1
            } else {
                block.get().items.len()
            };
            for item in block.get().items.iter().take(statements as usize) {
                crate::compat::cpp_try!(self.statement(item));
            }
            let mut item = if value.is_some() {
                Some(ChosenReading(block.get().items.iter().next_back().must()))
            } else {
                None
            };
            while let Some(current) = item
                && current.kind == StmtKind::Labeled
            {
                let labeled = current.cast::<LabeledStmt>();
                let label =
                    crate::compat::cpp_try!(self.goto_label(labeled.get().label.get().must()));
                crate::compat::cpp_try!(self.enter_label(label));
                item = Some(ChosenReading(labeled.get().body.get().must()));
            }
            let mut result: RValue = crate::compat::zeroed::zeroed();
            if let Some(value) = value
                && !self.terminated_.get()
            {
                let first = self.cleanups_.len();
                let region =
                    crate::compat::cpp_try!(self.begin_full_expression(Some(value), false, false));
                let saved = self.full_root(Some(value));
                if object.kind != super::lowir_types_h::ValueKind::None {
                    crate::compat::cpp_try!(self.initialize_from(
                        value,
                        value.get().facts.get().must().conversion.borrow(),
                        object,
                        expr.base_.location,
                    ));
                } else {
                    result = crate::compat::cpp_try!(
                        self.operand(value, ConversionContext::Initialization)
                    );
                }
                self.choice_root_.set(saved);
                crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
                crate::compat::cpp_try!(self.end_full_expression(region));
            }
            crate::compat::cpp_try!(self.leave_scope_block(depth, block));
            crate::compat::cpp_try!(self.close_region());
            if self.terminated_.get() {
                let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
                crate::compat::cpp_try!(self.place(block));
                self.terminated_.set(false);
                if object.kind == super::lowir_types_h::ValueKind::None && !IsVoid(expr_type) {
                    result = crate::compat::cpp_try!(self.zero_value(expr_type));
                }
            }
            Ok(result)
        })
    }

    #[inline(never)]
    pub fn leave_scope_block(
        &self,
        depth: usize,
        block: Node<'u, CompoundStmt>,
    ) -> Result<(), EmissionFailure> {
        if self.debug_
            && !self.terminated_.get()
            && self.cleanups_.len() > depth
            && block.items.closing_location != 0
        {
            let _end = crate::compat::cpp_try!(DebugScope::new(self, block.items.closing_location));
            crate::compat::cpp_try!(self.leave_scope(depth));
        } else {
            crate::compat::cpp_try!(self.leave_scope(depth));
        }
        Ok(())
    }

    pub fn enter_label(&self, block: BlockId) -> Result<(), EmissionFailure> {
        if self.auto_init_current_.get() != 0 {
            let mut flow = self.auto_init_flow_.try_borrow_mut().must();
            let labels = &mut flow.get_mut().must().labels;
            if labels.len() <= block as usize {
                crate::compat::cpp_try!(vector::resize_default(
                    labels,
                    block.wrapping_add(1) as usize,
                ));
            }
            labels[block as usize] = self.auto_init_current_.get();
        }
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.jump(block));
        }
        crate::compat::cpp_try!(self.place(block));
        Ok(())
    }

    pub fn goto_label(&self, label: &'u Identifier) -> Result<BlockId, EmissionFailure> {
        let key = ptr::from_ref(label).cast();
        let found = self.labels_.find(key);
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let block = crate::compat::cpp_try!(self.new_block(BlockKind::Goto));
        crate::compat::cpp_try!(self.labels_.set(key, block));
        Ok(block)
    }

    fn count_returns_declaration(
        &self,
        decl: Node<'u, Decl>,
        mut live: u32,
    ) -> Result<u32, EmissionFailure> {
        let Some(simple) = decl.downcast::<SimpleDecl>() else {
            return Ok(live);
        };
        for init in simple.get().declarators.iter() {
            let initializer = if let Some(declared) = init.declared.get() {
                VariableInitializer(
                    declared.entity.handle(),
                    init.initializer.get().map(RefNode::get),
                )
            } else {
                init.initializer.get().map(RefNode::get)
            };
            live =
                crate::compat::cpp_try!(self.declared_live(init.declared.get(), initializer, live));
        }
        Ok(live)
    }

    pub fn count_returns(&self, stmt: Node<'u, Stmt>, live: u32) -> Result<u32, EmissionFailure> {
        crate::compat::cpp_try!(self.check_stack(stmt.location));
        match stmt.kind {
            StmtKind::Compound => {
                let mut inner = live;
                for item in stmt.cast::<CompoundStmt>().get().items.iter() {
                    inner = crate::compat::cpp_try!(self.count_returns(item, inner));
                }
                Ok(live)
            }
            StmtKind::Ambiguous => {
                self.count_returns(AmbiguousStmt::reading(stmt.cast::<AmbiguousStmt>()), live)
            }
            StmtKind::Declaration => {
                let decl = stmt
                    .cast::<DeclarationStmt>()
                    .get()
                    .declaration
                    .get()
                    .must();
                self.count_returns_declaration(decl, live)
            }
            StmtKind::Return => {
                if live == Self::kNoLive {
                    return Ok(live);
                }
                let innermost = ptr::from_ref(self.live_nodes_.at(live as usize).variable);
                if self.scan_contexts_.get() != 0 {
                    for i in 0..self.context_returns_.len() {
                        let mut known = self.context_returns_.at(i);
                        if known.variable == innermost && known.context == self.scan_context_.get()
                        {
                            known.count = known.count.wrapping_add(1);
                            self.context_returns_.set_at(i, known);
                            return Ok(live);
                        }
                    }
                    crate::compat::cpp_try!(self.context_returns_.push(ContextReturns {
                        variable: innermost,
                        context: self.scan_context_.get(),
                        count: 1,
                    }));
                    return Ok(live);
                }
                let known = self.return_counts_.find(innermost.cast());
                crate::compat::cpp_try!(self.return_counts_.set(
                    innermost.cast(),
                    if known == PointerMap::kMissing {
                        1
                    } else {
                        known.wrapping_add(1)
                    },
                ));
                Ok(live)
            }
            StmtKind::If => {
                let branch = stmt.cast::<IfStmt>();
                let inner = if let Some(condition) = branch.get().condition.declaration.get() {
                    let condition = condition.get();
                    crate::compat::cpp_try!(self.declared_live(
                        condition.declared.get(),
                        condition.initializer.get().map(RefNode::get),
                        live,
                    ))
                } else {
                    live
                };
                if !LiveThen(branch.get()).is_null() {
                    crate::compat::cpp_try!(
                        self.count_returns(branch.get().then_branch.get().must(), inner)
                    );
                }
                if !LiveElse(branch.get()).is_null() {
                    crate::compat::cpp_try!(
                        self.count_returns(branch.get().else_branch.get().must(), inner)
                    );
                }
                Ok(live)
            }
            StmtKind::While | StmtKind::Switch => {
                let lp = stmt.cast::<ConditionalLoopStmt>();
                let inner = if let Some(condition) = lp.get().condition.declaration.get() {
                    let condition = condition.get();
                    crate::compat::cpp_try!(self.declared_live(
                        condition.declared.get(),
                        condition.initializer.get().map(RefNode::get),
                        live,
                    ))
                } else {
                    live
                };
                crate::compat::cpp_try!(self.count_returns(lp.get().body.get().must(), inner));
                Ok(live)
            }
            StmtKind::Do => {
                crate::compat::cpp_try!(
                    self.count_returns(stmt.cast::<DoStmt>().get().body.get().must(), live)
                );
                Ok(live)
            }
            StmtKind::For => {
                let lp = stmt.cast::<ForStmt>();
                let mut inner = live;
                if let Some(init_decl) = lp.get().init_declaration.get() {
                    crate::compat::cpp_try!(self.check_stack(stmt.location));
                    inner =
                        crate::compat::cpp_try!(self.count_returns_declaration(init_decl, inner));
                }
                if let Some(condition) = lp.get().condition.get()
                    && let Some(declaration) = condition.get().declaration.get()
                {
                    let declaration = declaration.get();
                    inner = crate::compat::cpp_try!(self.declared_live(
                        declaration.declared.get(),
                        declaration.initializer.get().map(RefNode::get),
                        inner,
                    ));
                }
                crate::compat::cpp_try!(self.count_returns(lp.get().body.get().must(), inner));
                Ok(live)
            }
            StmtKind::RangeFor => {
                let lp = stmt.cast::<RangeForStmt>();
                let facts = lp.get().facts.get().must();
                let mut inner = live;
                if let Some(range) = facts.range.get() {
                    inner = crate::compat::cpp_try!(self.declared_live(
                        range.declared.get(),
                        range.initializer.get().map(RefNode::get),
                        inner,
                    ));
                }
                let begin = facts.begin.get().must();
                inner = crate::compat::cpp_try!(self.declared_live(
                    begin.declared.get(),
                    begin.initializer.get().map(RefNode::get),
                    inner,
                ));
                if let Some(end) = facts.end.get() {
                    inner = crate::compat::cpp_try!(self.declared_live(
                        end.declared.get(),
                        end.initializer.get().map(RefNode::get),
                        inner,
                    ));
                }
                inner = crate::compat::cpp_try!(self.declared_live(
                    facts.declaration.declared.get(),
                    facts.declaration.initializer.get().map(RefNode::get),
                    inner,
                ));
                crate::compat::cpp_try!(self.count_returns(lp.get().body.get().must(), inner));
                Ok(live)
            }
            StmtKind::Case => {
                self.count_returns(stmt.cast::<CaseStmt>().get().body.get().must(), live)
            }
            StmtKind::Labeled => {
                let labeled = stmt.cast::<LabeledStmt>();
                let label_key = labeled.label.ptr().cast();
                crate::compat::cpp_try!(self.label_live_.set(
                    label_key,
                    if live == Self::kNoLive {
                        0
                    } else {
                        live.wrapping_add(1)
                    },
                ));
                crate::compat::cpp_try!(
                    self.label_contexts_
                        .set(label_key, self.scan_contexts_.get())
                );
                if self.scan_floor_.get() != 0 {
                    crate::compat::cpp_try!(
                        self.label_floors_.set(label_key, self.scan_floor_.get())
                    );
                }
                self.count_returns(labeled.get().body.get().must(), live)
            }
            StmtKind::Default => {
                self.count_returns(stmt.cast::<LabeledStmt>().get().body.get().must(), live)
            }
            StmtKind::Try => {
                let attempt = stmt.cast::<TryStmt>();
                let context = self.scan_context_.get();
                self.scan_contexts_
                    .set(self.scan_contexts_.get().wrapping_add(1));
                self.scan_context_.set(attempt.as_ptr().cast());
                crate::compat::cpp_try!(
                    self.count_returns(attempt.get().body.get().must().upcast(), live)
                );
                for handler in attempt.get().handlers.iter() {
                    self.scan_context_.set(ptr::from_ref(handler).cast());
                    let inner = crate::compat::cpp_try!(self.declared_live(
                        handler.exception.declared.get(),
                        None,
                        live,
                    ));
                    crate::compat::cpp_try!(
                        self.count_returns(handler.body.get().must().upcast(), inner)
                    );
                }
                self.scan_context_.set(context);
                self.scan_contexts_
                    .set(self.scan_contexts_.get().wrapping_sub(1));
                Ok(live)
            }
            _ => Ok(live),
        }
    }

    pub fn declared_live(
        &self,
        binding: Option<&'u Binding>,
        initializer: Option<&'u Initializer>,
        live: u32,
    ) -> Result<u32, EmissionFailure> {
        let Some(binding) = binding else {
            return Ok(live);
        };
        if binding.kind != BindingKind::Variable {
            return Ok(live);
        }
        let variable = binding.entity.get_as::<VariableEntity>().must();
        if variable.is_extern.get()
            || variable.is_static.get()
            || variable.is_thread_local().get()
            || variable.base.owner.get().must().kind
                == super::semantic_graph_h::ScopeKind::Namespace
        {
            return Ok(live);
        }
        let ty = variable.base.r#type.get().must();
        let mut alive = variable.c_scope_cleanup().get()
            || ty.runtime_array()
            || (Self::needs_destruction(ty)
                && (ty.kind == TypeKind::Array
                    || !crate::compat::cpp_try!(
                        self.lowering_
                            .destructor_does_nothing(Self::object_class(ty).must(), false)
                    )));
        if !alive && let Some(initializer) = initializer {
            let single = if initializer.kind == InitializerKind::Parenthesized {
                if initializer.arguments.len() == 1 {
                    initializer.arguments.get(0).must().get()
                } else {
                    None
                }
            } else {
                initializer.expression.get()
            };
            if let Some(single) = single {
                if ty.is_reference() {
                    alive = crate::compat::cpp_try!(
                        self.extends_temporary(Self::reference_initializer(single))
                    );
                } else if single.kind == ExprKind::BracedInit
                    && Self::object_class(ty).is_some()
                    && variable.constructor.is_null()
                {
                    alive = crate::compat::cpp_try!(self.aggregate_extends(single));
                }
            }
        }
        if !alive {
            return Ok(live);
        }
        crate::compat::cpp_try!(self.live_nodes_.push(LiveNode {
            variable: &variable.base,
            parent: live,
        }));
        Ok(self.live_nodes_.len() as u32 - 1)
    }

    pub fn scan_body(&self) -> Result<(), EmissionFailure> {
        if self.body_scanned_.get() {
            return Ok(());
        }
        self.body_scanned_.set(true);
        let body = self.function().and_then(|function| function.body.borrow());
        let live = Self::kNoLive;
        if let Some(body) = body
            && super::function_records_h::UsesFunctionBody(self.function().must())
        {
            let root: Node<'u, Stmt> = if let Some(try_block) = body.try_block.get() {
                try_block.upcast()
            } else {
                body.body.get().must().upcast()
            };
            crate::compat::cpp_try!(self.count_returns(root, live));
        }
        Ok(())
    }

    pub fn shared_return(&self, contexts: bool) -> Result<bool, EmissionFailure> {
        let mut innermost = self.cleanups_.len();
        while innermost > 0 && self.cleanups_.at(innermost - 1).result {
            innermost -= 1;
        }
        if innermost == 0
            || self.destructor_region_.get()
            || (!self.eh_contexts_.is_empty() && !contexts)
        {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.scan_body());
        let var_ptr = self
            .cleanups_
            .at(innermost - 1)
            .variable
            .map_or(ptr::null(), |v| v.as_ptr().cast_const());
        if !self.eh_contexts_.is_empty() {
            let key = self.eh_contexts_.last().must().key;
            for i in 0..self.context_returns_.len() {
                let known = self.context_returns_.at(i);
                if known.variable == var_ptr && known.context == key {
                    return Ok(known.count > 1);
                }
            }
            return Ok(false);
        }
        let count = self.return_counts_.find(var_ptr.cast());
        Ok(count != PointerMap::kMissing && count > 1)
    }

    #[inline(never)]
    pub(super) fn goto_statement(&self, stmt: Node<'u, GotoStmt>) -> Result<(), EmissionFailure> {
        if let Some(target_expr) = stmt.get().target.get() {
            let target = crate::compat::cpp_try!(self.rvalue(target_expr));
            let mut jump = super::lowir_builder_cpp::make_instruction(
                Opcode::IndirectJump,
                IrType::scalar(IrKind::Void),
            );
            jump.ops[0] = target.value;
            crate::compat::cpp_try!(self.terminate(&jump));
            if self.lowering_.zero_automatic_variables_.get() {
                crate::compat::cpp_try!(self.record_auto_init_edge());
            }
            return Ok(());
        }
        let label = stmt.get().label.get().must();
        if self.cleanups_.is_empty() && self.eh_contexts_.is_empty() {
            let target = crate::compat::cpp_try!(self.goto_label(label));
            crate::compat::cpp_try!(self.jump(target));
            if self.lowering_.zero_automatic_variables_.get() {
                crate::compat::cpp_try!(self.record_auto_init_edge());
            }
            return Ok(());
        }
        crate::compat::cpp_try!(self.scan_body());
        let label_key = ptr::from_ref(label).cast();
        let contexts = self.label_contexts_.find(label_key);
        let found = self.label_live_.find(label_key);
        let mut common = 0;
        let mut node = if found == PointerMap::kMissing || found == 0 {
            Self::kNoLive
        } else {
            found - 1
        };
        while node != Self::kNoLive {
            let live = self.live_nodes_.at(node as usize);
            let index = self.local_index_.find(ptr::from_ref(live.variable).cast());
            let depth = if index != PointerMap::kMissing {
                self.locals_.at(index as usize).depth
            } else {
                0
            };
            if depth != 0
                && depth <= self.cleanups_.len()
                && self
                    .cleanups_
                    .at(depth - 1)
                    .variable
                    .is_some_and(|v| ptr::eq(v.get(), live.variable))
            {
                common = depth;
                break;
            }
            node = self.live_nodes_.at(node as usize).parent;
        }
        let floor = self.label_floors_.find(label_key);
        if floor != PointerMap::kMissing && common < (floor - 1) as usize {
            common = (floor - 1) as usize;
        }
        crate::compat::cpp_try!(self.destroy_cleanups(
            common,
            false,
            if contexts == PointerMap::kMissing {
                0
            } else {
                contexts as usize
            },
        ));
        let target = crate::compat::cpp_try!(self.goto_label(label));
        crate::compat::cpp_try!(self.jump(target));
        if self.lowering_.zero_automatic_variables_.get() {
            crate::compat::cpp_try!(self.record_auto_init_edge());
        }
        Ok(())
    }
}

// A single analyzed asm statement and the active emission owner. The
// invariant brand keeps its operands, captured places and constant-address
// rows from being used with another body or surviving this statement.
type AsmBrand<'id> = std::marker::PhantomData<fn(&'id ()) -> &'id ()>;

pub(super) struct AsmEmission<'p, 'a, 'u, 'id> {
    lowering: FunctionLowering<'p, 'a, 'u>,
    stmt: Node<'u, AsmStmt>,
    brand: AsmBrand<'id>,
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub(super) struct AsmInput<'u, 'id>(Node<'u, Expr>, AsmBrand<'id>);

#[repr(transparent)]
#[derive(Default)]
pub(super) struct AsmCapture<'u, 'id>(AsmOutputCapture<'u>, AsmBrand<'id>);

pub(super) struct AsmAddressRows<'u, 'id> {
    addresses: &'u [super::constant_values_h::ConstValue],
    brand: AsmBrand<'id>,
}

pub(super) struct AsmAddress<'u, 'id>(&'u super::constant_values_h::ConstValue, AsmBrand<'id>);

pub(super) struct AsmInputType<'u, 'id>(&'u Type, AsmBrand<'id>);

impl AsmInputType<'_, '_> {
    pub(super) fn kind(&self) -> TypeKind {
        self.0.kind
    }
}

impl<'u, 'id> AsmInput<'u, 'id> {
    pub(super) fn expression(self) -> &'u Expr {
        self.0.get()
    }

    pub(super) fn unqualified_type(self) -> AsmInputType<'u, 'id> {
        AsmInputType(
            self.expression()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type(),
            self.1,
        )
    }
}

pub(super) struct CompletedAsmCapture<'cap, 'u, 'id>(&'cap AsmCapture<'u, 'id>);

pub(super) struct CompletedAsmField<'cap, 'u, 'id>(&'cap BitField<'u>, AsmBrand<'id>);

impl<'cap, 'u, 'id> CompletedAsmCapture<'cap, 'u, 'id> {
    pub(super) fn record(&self) -> &'cap AsmOutputCapture<'u> {
        &self.0.0
    }

    pub(super) fn field(&self, i: usize) -> Option<CompletedAsmField<'cap, 'u, 'id>> {
        self.record().cases[i]
            .field
            .as_ref()
            .map(|field| CompletedAsmField(field, self.0.1))
    }
}

impl<'u, 'id> AsmCapture<'u, 'id> {
    pub(super) fn result_slot(&self) -> Value {
        self.0.result_slot
    }

    pub(super) fn completed(&self) -> Option<CompletedAsmCapture<'_, 'u, 'id>> {
        (!self.0.cases.is_empty()).then_some(CompletedAsmCapture(self))
    }
}

impl<'u, 'id> AsmAddressRows<'u, 'id> {
    pub(super) fn pointer_at(&self, i: usize) -> Option<AsmAddress<'u, 'id>> {
        let address = self.addresses.get(i)?;
        if address.kind() == super::constant_values_h::ValueKind::Pointer {
            Some(AsmAddress(address, self.brand))
        } else {
            None
        }
    }
}

impl<'p, 'a, 'u, 'id> AsmEmission<'p, 'a, 'u, 'id> {
    pub(super) fn lowering(&self) -> FunctionLowering<'p, 'a, 'u> {
        self.lowering
    }

    pub(super) fn statement(&self) -> &'u AsmStmt {
        self.stmt.get()
    }

    pub(super) fn outputs(&self) -> impl Iterator<Item = AsmInput<'u, 'id>> + use<'u, 'id> {
        let brand = self.brand;
        self.statement()
            .outputs
            .as_slice()
            .iter()
            .map(move |op| AsmInput(op.expression.get().must(), brand))
    }

    pub(super) fn inputs(&self) -> impl Iterator<Item = AsmInput<'u, 'id>> + use<'u, 'id> {
        let brand = self.brand;
        self.statement()
            .inputs
            .as_slice()
            .iter()
            .map(move |op| AsmInput(op.expression.get().must(), brand))
    }

    pub(super) fn addresses(&self) -> AsmAddressRows<'u, 'id> {
        let program = self.statement().program.get().must();
        AsmAddressRows {
            addresses: program.addresses(),
            brand: self.brand,
        }
    }

    pub(super) fn creates_temporaries(
        &self,
        input: AsmInput<'u, 'id>,
    ) -> Result<bool, EmissionFailure> {
        self.lowering
            .creates_temporaries(Some(input.0), None, false, None)
    }

    pub(super) fn may_throw(&self, input: AsmInput<'u, 'id>) -> Result<bool, EmissionFailure> {
        self.lowering.may_throw(Some(input.0))
    }

    pub(super) fn branch_temporaries(
        &self,
        input: AsmInput<'u, 'id>,
    ) -> Result<bool, EmissionFailure> {
        self.lowering.branch_temporaries(Some(input.0), 0)
    }

    pub(super) fn begin_full_expression(
        &self,
        input: Option<AsmInput<'u, 'id>>,
        throws: bool,
    ) -> Result<bool, EmissionFailure> {
        self.lowering
            .begin_full_expression(input.map(|input| input.0), true, throws)
    }

    pub(super) fn begin_tracking(
        &self,
        inputs: &[AsmInput<'u, 'id>],
    ) -> Result<(), EmissionFailure> {
        let mut exprs = Vec::new();
        vector::reserve(&mut exprs, inputs.len())?;
        for input in inputs {
            vector::push(&mut exprs, Some(input.0))?;
        }
        self.lowering.begin_tracking(&exprs, true, true)
    }

    pub(super) fn storage_type(&self, ty: AsmInputType<'u, 'id>) -> Result<IrType, SymbolFailure> {
        self.lowering.lowering_.storage_type(ty.0)
    }

    pub(super) fn address(&self, input: AsmInput<'u, 'id>) -> Result<Value, EmissionFailure> {
        self.lowering.address(input.0)
    }

    pub(super) fn argument(&self, input: AsmInput<'u, 'id>) -> Result<RValue, EmissionFailure> {
        self.lowering.operand(input.0, ConversionContext::Argument)
    }

    pub(super) fn constant_address(
        &self,
        address: AsmAddress<'u, 'id>,
        out: &mut Value,
        location: u32,
    ) -> Result<bool, EmissionFailure> {
        self.lowering
            .constant_address(&address.0.to_draft(), out, location)
    }

    pub(super) fn capture_output(
        &self,
        operand: AsmInput<'u, 'id>,
        capture: &mut AsmCapture<'u, 'id>,
        ty: IrType,
        read: bool,
    ) -> Result<RValue, EmissionFailure> {
        let capture = &mut capture.0;
        capture.result_slot = Value::slot(self.lowering.generated_slot(SlotKind::Asm, ty)?);
        capture.pointer_slot = Value::slot(
            self.lowering
                .generated_slot(SlotKind::Asm, self.lowering.program_.pointer_type())?,
        );
        capture.selector_slot = Value::slot(
            self.lowering
                .generated_slot(SlotKind::Asm, IrType::scalar(IrKind::I32))?,
        );
        capture.empty = self.lowering.integer(ty, 0)?;
        capture.read = read;
        let mut update = BitFieldUpdate {
            kind: BitFieldUpdateKind::Capture,
            op: 0,
            decrement: false,
            prefix: false,
            source: None,
            r#type: None,
            operation: None,
            evaluated: false,
            right: crate::compat::zeroed::zeroed(),
            location: 0,
        };
        self.lowering
            .update_bit_field(operand.0, &mut update, Some(capture))
    }

    pub(super) fn write_completed_field(
        &self,
        field: CompletedAsmField<'_, 'u, 'id>,
        destination: &Place,
        value: &RValue,
    ) -> Result<(), EmissionFailure> {
        let field = field.0;
        let fitted = self.lowering.to_unit(
            field,
            value,
            field
                .variable
                .must()
                .base
                .r#type
                .get()
                .must()
                .unqualified_type(),
        )?;
        self.lowering
            .write_bit_field(field, destination, &fitted, true)?;
        Ok(())
    }

    pub(super) fn destroy_temporaries(&self, first: usize) -> Result<(), EmissionFailure> {
        self.lowering.destroy_temporaries(first, true, None)
    }
}

fn emit_analyzed_asm<'p, 'a, 'u, R>(
    lowering: FunctionLowering<'p, 'a, 'u>,
    stmt: Node<'u, AsmStmt>,
    emit: impl for<'id> FnOnce(AsmEmission<'p, 'a, 'u, 'id>) -> R,
) -> R {
    emit(AsmEmission {
        lowering,
        stmt,
        brand: std::marker::PhantomData,
    })
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn statement(&self, stmt: Node<'u, Stmt>) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.check_stack(stmt.location));
        let _debug = crate::compat::cpp_try!(DebugScope::new(self, stmt.location));
        if self.terminated_.get() && !crate::compat::cpp_try!(self.reachable_label(stmt)) {
            let chosen = ChosenReading(stmt);
            if chosen.kind == StmtKind::Declaration {
                crate::compat::cpp_try!(
                    self.unreachable_declaration(
                        chosen
                            .cast::<DeclarationStmt>()
                            .get()
                            .declaration
                            .get()
                            .must(),
                    )
                );
            }
            return Ok(());
        }
        match stmt.kind {
            StmtKind::Ambiguous => self.statement(AmbiguousStmt::reading(stmt.cast())),
            StmtKind::Compound => self.compound(stmt.cast()),
            StmtKind::Expression => {
                let expr = stmt.cast::<ExpressionStmt>().get().expression.get();
                let root = expr.map(WithoutParentheses);
                if let Some(root) = root
                    && root.kind == ExprKind::Throw
                {
                    return self.throw_statement(
                        root.cast::<ThrowExpr>().get().operand.get(),
                        root.location,
                    );
                }
                if let Some(root) = root
                    && root.kind == ExprKind::Coroutine
                {
                    let coroutine = root.cast::<CoroutineExpr>();
                    if coroutine.operation == TokenKind::KW_CO_RETURN {
                        return self.coroutine_return(coroutine);
                    }
                }
                if let Some(expr) = expr {
                    let first = self.cleanups_.len();
                    let region = crate::compat::cpp_try!(self.begin_full_expression(
                        Some(expr),
                        true,
                        false
                    ));
                    let saved = self.full_root(Some(expr));
                    crate::compat::cpp_try!(self.discard(expr));
                    self.choice_root_.set(saved);
                    crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
                    crate::compat::cpp_try!(self.end_full_expression(region));
                }
                Ok(())
            }
            StmtKind::Declaration => self.declaration_statement(
                stmt.cast::<DeclarationStmt>()
                    .get()
                    .declaration
                    .get()
                    .must(),
            ),
            StmtKind::Asm => {
                emit_analyzed_asm(*self, stmt.cast::<AsmStmt>(), |asm| asm.asm_statement())
            }
            StmtKind::If => self.if_statement(stmt.cast()),
            StmtKind::While => self.while_statement(stmt.cast()),
            StmtKind::Do => self.do_statement(stmt.cast()),
            StmtKind::For => self.for_statement(stmt.cast()),
            StmtKind::RangeFor => self.range_for_statement(stmt.cast()),
            StmtKind::Switch => self.switch_statement(stmt.cast()),
            StmtKind::Case | StmtKind::Default => {
                let label = crate::compat::cpp_try!(self.switch_label(stmt));
                crate::compat::cpp_try!(self.enter_label(label));
                let body = if stmt.kind == StmtKind::Case {
                    stmt.cast::<CaseStmt>().get().body.get().must()
                } else {
                    stmt.cast::<LabeledStmt>().get().body.get().must()
                };
                self.statement(body)
            }
            StmtKind::Labeled => {
                let labeled = stmt.cast::<LabeledStmt>();
                let block =
                    crate::compat::cpp_try!(self.goto_label(labeled.get().label.get().must()));
                crate::compat::cpp_try!(self.enter_label(block));
                self.statement(labeled.get().body.get().must())
            }
            StmtKind::Goto => self.goto_statement(stmt.cast::<GotoStmt>()),
            StmtKind::Break => {
                let target = self.jumps_.last().must();
                crate::compat::cpp_try!(self.destroy_cleanups(
                    target.cleanup_depth,
                    false,
                    target.context_depth,
                ));
                self.jump(self.jumps_.last().must().break_target)
            }
            StmtKind::Continue => {
                let mut i = self.jumps_.len();
                while i != 0 {
                    i -= 1;
                    if self.jumps_.at(i).continue_target != kNoId {
                        let cleanup_depth = self.jumps_.at(i).cleanup_depth;
                        let context_depth = self.jumps_.at(i).context_depth;
                        crate::compat::cpp_try!(self.destroy_cleanups(
                            cleanup_depth,
                            false,
                            context_depth,
                        ));
                        return self.jump(self.jumps_.at(i).continue_target);
                    }
                }
                Err(crate::compat::cpp_try!(LoweringError::new(
                    stmt.location,
                    c"continue outside a loop",
                ))
                .into())
            }
            StmtKind::Return => self.return_statement(stmt.cast()),
            StmtKind::Try => self.try_statement(stmt.cast()),
            StmtKind::Throw => {
                self.throw_statement(stmt.cast::<ValueStmt>().get().value.get(), stmt.location)
            }
            _ => Err(crate::compat::cpp_try!(LoweringError::new(
                stmt.location,
                c"a statement outside the procedural lowering slice",
            ))
            .into()),
        }
    }

    pub fn reachable_label(&self, stmt: Node<'u, Stmt>) -> Result<bool, EmissionFailure> {
        match stmt.kind {
            StmtKind::Ambiguous => self.reachable_label(AmbiguousStmt::reading(stmt.cast())),
            StmtKind::Case | StmtKind::Default | StmtKind::Labeled => Ok(true),
            StmtKind::Compound => {
                let known = self.label_memo_.find(stmt.as_ptr().cast());
                if known != PointerMap::kMissing {
                    return Ok(known != 0);
                }
                let mut found = false;
                let block = stmt.cast::<CompoundStmt>();
                for item in block.get().items.iter() {
                    if crate::compat::cpp_try!(self.reachable_label(item)) {
                        found = true;
                        break;
                    }
                }
                crate::compat::cpp_try!(
                    self.label_memo_.set(stmt.as_ptr().cast(), u32::from(found))
                );
                Ok(found)
            }
            StmtKind::If => {
                let branch = stmt.cast::<IfStmt>();
                Ok((!LiveThen(branch.get()).is_null()
                    && crate::compat::cpp_try!(
                        self.reachable_label(branch.get().then_branch.get().must())
                    ))
                    || (!LiveElse(branch.get()).is_null()
                        && crate::compat::cpp_try!(
                            self.reachable_label(branch.get().else_branch.get().must())
                        )))
            }
            StmtKind::While | StmtKind::Switch => {
                self.reachable_label(stmt.cast::<ConditionalLoopStmt>().get().body.get().must())
            }
            StmtKind::Do => self.reachable_label(stmt.cast::<DoStmt>().get().body.get().must()),
            StmtKind::For => self.reachable_label(stmt.cast::<ForStmt>().get().body.get().must()),
            StmtKind::RangeFor => {
                self.reachable_label(stmt.cast::<RangeForStmt>().get().body.get().must())
            }
            _ => Ok(false),
        }
    }

    pub fn compound(&self, stmt: Node<'u, CompoundStmt>) -> Result<(), EmissionFailure> {
        let _lexical = crate::compat::cpp_try!(LexicalScope::new(self, true));
        let _floating = FloatScope::new(*self, stmt.get());
        let depth = self.cleanups_.len();
        for item in stmt.get().items.iter() {
            crate::compat::cpp_try!(self.statement(item));
        }
        self.leave_scope_block(depth, stmt)
    }

    pub fn substatement(&self, stmt: Node<'u, Stmt>) -> Result<(), EmissionFailure> {
        let _lexical =
            crate::compat::cpp_try!(LexicalScope::new(self, stmt.kind != StmtKind::Compound));
        let depth = self.cleanups_.len();
        crate::compat::cpp_try!(self.statement(stmt));
        self.leave_scope(depth)
    }

    pub fn if_statement(&self, stmt: Node<'u, IfStmt>) -> Result<(), EmissionFailure> {
        let _lexical = crate::compat::cpp_try!(LexicalScope::new(self, true));
        if stmt.constexpr_value.get() != 0 {
            let depth = self.cleanups_.len();
            let selected = if stmt.constexpr_value.get() == 2 {
                stmt.get().then_branch.get()
            } else {
                stmt.get().else_branch.get()
            };
            if let Some(selected) = selected {
                crate::compat::cpp_try!(self.substatement(selected));
            }
            crate::compat::cpp_try!(self.leave_scope(depth));
            return Ok(());
        }
        let then_block = crate::compat::cpp_try!(self.new_block(BlockKind::IfThen));
        let else_block = crate::compat::cpp_try!(self.new_block(BlockKind::IfElse));
        let mut end_block = kNoId;
        let depth = self.cleanups_.len();
        if let Some(declaration) = stmt.get().condition.declaration.get() {
            let mut region = false;
            let value = crate::compat::cpp_try!(self.condition_variable(
                declaration.get(),
                true,
                &mut region,
            ));
            crate::compat::cpp_try!(self.branch(&value, then_block, else_block));
            crate::compat::cpp_try!(self.end_full_expression(region));
        } else {
            crate::compat::cpp_try!(self.condition_branch(
                stmt.get().condition.expression.get().must(),
                then_block,
                else_block,
                true,
            ));
        }
        crate::compat::cpp_try!(self.place(then_block));
        crate::compat::cpp_try!(self.substatement(stmt.get().then_branch.get().must()));
        if !self.terminated_.get() {
            end_block = crate::compat::cpp_try!(self.new_block(BlockKind::IfEnd));
            crate::compat::cpp_try!(self.jump(end_block));
        }
        crate::compat::cpp_try!(self.place(else_block));
        if let Some(else_branch) = stmt.get().else_branch.get() {
            crate::compat::cpp_try!(self.substatement(else_branch));
        }
        if !self.terminated_.get() {
            if end_block == kNoId {
                end_block = crate::compat::cpp_try!(self.new_block(BlockKind::IfEnd));
            }
            crate::compat::cpp_try!(self.jump(end_block));
        }
        if end_block != kNoId {
            crate::compat::cpp_try!(self.place(end_block));
        }
        crate::compat::cpp_try!(self.leave_scope(depth));
        Ok(())
    }

    pub fn condition_branch(
        &self,
        expr: Node<'u, Expr>,
        if_true: BlockId,
        if_false: BlockId,
        fold_literals: bool,
    ) -> Result<(), EmissionFailure> {
        let first = self.cleanups_.len();
        self.hidden_context_.set(true);
        let region = crate::compat::cpp_try!(self.begin_full_expression(Some(expr), false, false));
        let saved = self.full_root(Some(expr));
        let top = WithoutParentheses(expr);
        let prediction = crate::compat::cpp_try!(self.expected_branch(expr));
        let logical_top =
            top.kind == ExprKind::Binary
                && (top.cast::<BinaryExpr>().op == TokenKind::OP_LAND
                    || top.cast::<BinaryExpr>().op == TokenKind::OP_LOR)
                && top.get().facts.get().is_none_or(|facts| {
                    facts.flags() & super::expression_facts_h::kOperatorCall == 0
                });
        if logical_top
            && !self.chain_empty()
            && crate::compat::cpp_try!(self.may_throw(Some(expr)))
            && !crate::compat::cpp_try!(self.creates_temporaries(Some(expr), None, true, None))
        {
            let value = crate::compat::cpp_try!(self.truth(expr));
            self.choice_root_.set(saved);
            crate::compat::cpp_try!(self.end_full_expression(region));
            crate::compat::cpp_try!(
                self.branch_with_prediction(&value, if_true, if_false, prediction)
            );
            return Ok(());
        }
        if !crate::compat::cpp_try!(self.creates_temporaries(Some(expr), None, true, None)) {
            crate::compat::cpp_try!(self.branch_condition(expr, if_true, if_false, fold_literals));
            self.choice_root_.set(saved);
            crate::compat::cpp_try!(self.end_full_expression(region));
            return Ok(());
        }
        let value = crate::compat::cpp_try!(self.truth(expr));
        self.choice_root_.set(saved);
        let root = WithoutParentheses(expr);
        let logical = if root.kind == ExprKind::Binary
            && (root.cast::<BinaryExpr>().op == TokenKind::OP_LAND
                || root.cast::<BinaryExpr>().op == TokenKind::OP_LOR)
        {
            Some(root.cast::<BinaryExpr>())
        } else {
            None
        };
        let mut constant = false;
        if let Some(logical) = logical
            && (self.cleanups_.len() == first
                || crate::compat::cpp_try!(
                    self.literal_truth(logical.get().left.get().must(), &mut constant)
                ))
        {
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
            crate::compat::cpp_try!(
                self.branch_with_prediction(&value, if_true, if_false, prediction)
            );
            return Ok(());
        }
        let true_cleanup = crate::compat::cpp_try!(self.new_block(BlockKind::CondTrueCleanup));
        let false_cleanup = crate::compat::cpp_try!(self.new_block(BlockKind::CondFalseCleanup));
        crate::compat::cpp_try!(self.branch_with_prediction(
            &value,
            true_cleanup,
            false_cleanup,
            prediction,
        ));
        crate::compat::cpp_try!(self.end_full_expression(region));
        crate::compat::cpp_try!(self.place(true_cleanup));
        crate::compat::cpp_try!(self.destroy_temporaries(first, false, None));
        crate::compat::cpp_try!(self.jump(if_true));
        crate::compat::cpp_try!(self.place(false_cleanup));
        crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        crate::compat::cpp_try!(self.jump(if_false));
        Ok(())
    }

    #[inline(never)]
    pub fn switch_statement(
        &self,
        stmt: Node<'u, ConditionalLoopStmt>,
    ) -> Result<(), EmissionFailure> {
        let _lexical = crate::compat::cpp_try!(LexicalScope::new(self, true));
        let selector;
        let depth = self.cleanups_.len();
        if let Some(declaration) = stmt.get().condition.declaration.get() {
            let mut region = false;
            selector = crate::compat::cpp_try!(self.condition_variable(
                declaration.get(),
                false,
                &mut region,
            ));
            crate::compat::cpp_try!(self.end_full_expression(region));
        } else {
            let expr = stmt.get().condition.expression.get().must();
            let first = self.cleanups_.len();
            let region =
                crate::compat::cpp_try!(self.begin_full_expression(Some(expr), false, false));
            selector = crate::compat::cpp_try!(self.operand(expr, ConversionContext::Operand));
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
        }
        let dispatch = crate::compat::cpp_try!(self.new_block(BlockKind::SwitchDispatch));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::SwitchEnd));
        let saved_first = self.switch_first_.get();
        self.switch_first_.set(self.switch_labels_.len());
        crate::compat::cpp_try!(self.scan_switch_labels(stmt.get().body.get().must()));
        let mut default_block = end;
        let mut has_ranges = false;
        self.scratch_.clear();
        let mut i = self.switch_first_.get();
        while i < self.switch_labels_.len() {
            let label = self.switch_labels_.at(i).statement;
            if label.kind == StmtKind::Default {
                default_block = self.switch_labels_.at(i).block;
                i += 1;
                continue;
            }
            let label_case = label.cast::<CaseStmt>();
            if !label_case.range_end.is_null() {
                has_ranges = true;
                i += 1;
                continue;
            }
            let value = if selector.r#type.kind() == IrKind::I128 {
                crate::compat::cpp_try!(self.integer_bits(
                    selector.r#type,
                    &Literal {
                        low: label_case.converted.get(),
                        high: label_case.converted_high.get(),
                    },
                ))
            } else {
                crate::compat::cpp_try!(self.integer(selector.r#type, label_case.converted.get()))
            };
            crate::compat::cpp_try!(self.scratch_.push(value.value));
            let block = self.switch_labels_.at(i).block;
            crate::compat::cpp_try!(self.scratch_.push(IrValue::block(block)));
            i += 1;
        }
        crate::compat::cpp_try!(self.jump(dispatch));
        crate::compat::cpp_try!(self.place(dispatch));
        if has_ranges {
            self.switch_range_branches(&selector)?;
        }
        if selector.r#type.kind() == IrKind::I128 && self.lowering_.analyzer().c_source() {
            let mut i = 0;
            while i < self.scratch_.len() {
                let label = RValue {
                    value: self.scratch_.at(i),
                    r#type: selector.r#type,
                };
                let target = self.scratch_.at(i + 1).index;
                let next = crate::compat::cpp_try!(self.new_block(BlockKind::SwitchDispatch));
                let matches = crate::compat::cpp_try!(self.compare(
                    super::lowir_types_h::ComparePredicate::Eq,
                    selector.r#type,
                    &selector,
                    &label,
                ));
                crate::compat::cpp_try!(self.branch(&matches, target, next));
                if self.lowering_.zero_automatic_variables_.get() {
                    crate::compat::cpp_try!(self.record_auto_init_edge());
                }
                crate::compat::cpp_try!(self.place(next));
                i += 2;
            }
            crate::compat::cpp_try!(self.jump(default_block));
        } else {
            let mut inst = super::lowir_builder_cpp::make_instruction(
                Opcode::Switch,
                IrType::scalar(IrKind::Void),
            );
            inst.ops[0] = selector.value;
            inst.ops[1] = IrValue::block(default_block);
            inst.extra_first = crate::compat::cpp_try!(
                self.scratch_
                    .with_slice(|ops| self.builder_.add_operands(ops))
            );
            inst.extra_count = self.scratch_.len() as u32;
            crate::compat::cpp_try!(self.terminate(&inst));
        }
        if self.lowering_.zero_automatic_variables_.get() {
            crate::compat::cpp_try!(self.record_auto_init_edge());
        }
        let jump = JumpTargets {
            break_target: end,
            continue_target: kNoId,
            cleanup_depth: self.cleanups_.len(),
            context_depth: self.eh_contexts_.len(),
        };
        crate::compat::cpp_try!(self.jumps_.push(jump));
        crate::compat::cpp_try!(self.substatement(stmt.get().body.get().must()));
        self.jumps_.pop();
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.jump(end));
        }
        crate::compat::cpp_try!(self.place(end));
        let first = self.switch_first_.get();
        self.switch_labels_.truncate(first);
        self.switch_first_.set(saved_first);
        crate::compat::cpp_try!(self.leave_scope(depth));
        Ok(())
    }

    fn switch_range_branches(&self, selector: &RValue) -> Result<(), EmissionFailure> {
        let ty = selector.r#type;
        for i in self.switch_first_.get()..self.switch_labels_.len() {
            let label = self.switch_labels_.at(i);
            if label.statement.kind != StmtKind::Case {
                continue;
            }
            let range = label.statement.cast::<CaseStmt>();
            let Some(end) = range.get().range_end.get() else {
                continue;
            };
            let end = end.get();
            let target = label.block;
            let first =
                (u128::from(range.converted_high.get()) << 64) | u128::from(range.converted.get());
            let last =
                (u128::from(end.converted_high.get()) << 64) | u128::from(end.converted.get());
            let count = last.wrapping_sub(first);
            let constant = |this: &Self, value: u128| {
                if ty.kind() == IrKind::I128 {
                    this.integer_bits(
                        ty,
                        &Literal {
                            low: value as u64,
                            high: (value >> 64) as u64,
                        },
                    )
                } else {
                    this.integer(ty, value as u64)
                }
            };
            // Wrapping subtraction handles both signed and unsigned ranges.
            let first = constant(self, first)?;
            let delta =
                self.binary(super::lowir_types_h::BinaryOp::Sub, ty, selector, &first, 0)?;
            let next = self.new_block(BlockKind::SwitchDispatch)?;
            let count = constant(self, count)?;
            let matches = self.compare(
                super::lowir_types_h::ComparePredicate::Ule,
                ty,
                &delta,
                &count,
            )?;
            self.branch(&matches, target, next)?;
            if self.lowering_.zero_automatic_variables_.get() {
                crate::compat::cpp_try!(self.record_auto_init_edge());
            }
            self.place(next)?;
        }
        Ok(())
    }

    pub fn scan_switch_labels(&self, stmt: Node<'u, Stmt>) -> Result<(), EmissionFailure> {
        match stmt.kind {
            StmtKind::Case => {
                let block = crate::compat::cpp_try!(self.new_block(BlockKind::SwitchCase));
                crate::compat::cpp_try!(self.switch_labels_.push(SwitchLabels {
                    statement: stmt,
                    block,
                }));
                crate::compat::cpp_try!(self.switch_blocks_.set(stmt.as_ptr().cast(), block));
                self.scan_switch_labels(stmt.cast::<CaseStmt>().get().body.get().must())
            }
            StmtKind::Default => {
                let block = crate::compat::cpp_try!(self.new_block(BlockKind::SwitchDefault));
                crate::compat::cpp_try!(self.switch_labels_.push(SwitchLabels {
                    statement: stmt,
                    block,
                }));
                crate::compat::cpp_try!(self.switch_blocks_.set(stmt.as_ptr().cast(), block));
                self.scan_switch_labels(stmt.cast::<LabeledStmt>().get().body.get().must())
            }
            StmtKind::Labeled => {
                self.scan_switch_labels(stmt.cast::<LabeledStmt>().get().body.get().must())
            }
            StmtKind::Ambiguous => self.scan_switch_labels(AmbiguousStmt::reading(stmt.cast())),
            StmtKind::Compound => {
                for item in stmt.cast::<CompoundStmt>().get().items.iter() {
                    crate::compat::cpp_try!(self.scan_switch_labels(item));
                }
                Ok(())
            }
            StmtKind::If => {
                let branch = stmt.cast::<IfStmt>();
                if !LiveThen(branch.get()).is_null() {
                    crate::compat::cpp_try!(
                        self.scan_switch_labels(branch.get().then_branch.get().must())
                    );
                }
                if !LiveElse(branch.get()).is_null() {
                    crate::compat::cpp_try!(
                        self.scan_switch_labels(branch.get().else_branch.get().must())
                    );
                }
                Ok(())
            }
            StmtKind::While => {
                self.scan_switch_labels(stmt.cast::<ConditionalLoopStmt>().get().body.get().must())
            }
            StmtKind::Do => self.scan_switch_labels(stmt.cast::<DoStmt>().get().body.get().must()),
            StmtKind::For => {
                self.scan_switch_labels(stmt.cast::<ForStmt>().get().body.get().must())
            }
            StmtKind::RangeFor => {
                self.scan_switch_labels(stmt.cast::<RangeForStmt>().get().body.get().must())
            }
            _ => Ok(()),
        }
    }

    pub fn switch_label(&self, stmt: Node<'_, Stmt>) -> Result<BlockId, EmissionFailure> {
        let block = self.switch_blocks_.find(stmt.as_ptr().cast());
        if block == PointerMap::kMissing {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                stmt.location,
                c"a case label outside a switch statement",
            ))
            .into());
        }
        Ok(block)
    }

    pub fn while_statement(
        &self,
        stmt: Node<'u, ConditionalLoopStmt>,
    ) -> Result<(), EmissionFailure> {
        let _lexical = crate::compat::cpp_try!(LexicalScope::new(self, true));
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::WhileCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::WhileBody));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::WhileEnd));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let depth = self.cleanups_.len();
        let mut exit = end;
        if let Some(declaration) = stmt.get().condition.declaration.get() {
            let mut region = false;
            let value = crate::compat::cpp_try!(self.condition_variable(
                declaration.get(),
                true,
                &mut region,
            ));
            if self.cleanups_.len() > depth {
                exit = crate::compat::cpp_try!(self.new_block(BlockKind::CondFalseCleanup));
            }
            crate::compat::cpp_try!(self.branch(&value, body, exit));
            crate::compat::cpp_try!(self.end_full_expression(region));
        } else {
            crate::compat::cpp_try!(self.condition_branch(
                stmt.get().condition.expression.get().must(),
                body,
                end,
                false,
            ));
        }
        crate::compat::cpp_try!(self.place(body));
        let targets = JumpTargets {
            break_target: end,
            continue_target: condition,
            cleanup_depth: depth,
            context_depth: self.eh_contexts_.len(),
        };
        crate::compat::cpp_try!(self.jumps_.push(targets));
        crate::compat::cpp_try!(self.substatement(stmt.get().body.get().must()));
        self.jumps_.pop();
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.destroy_cleanups(depth, false, usize::MAX));
            crate::compat::cpp_try!(self.jump(condition));
        }
        if exit != end {
            crate::compat::cpp_try!(self.place(exit));
            crate::compat::cpp_try!(self.destroy_cleanups(depth, false, usize::MAX));
            crate::compat::cpp_try!(self.jump(end));
        }
        self.cleanups_.truncate(depth);
        crate::compat::cpp_try!(self.place(end));
        Ok(())
    }

    pub fn do_statement(&self, stmt: Node<'u, DoStmt>) -> Result<(), EmissionFailure> {
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::DoBody));
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::DoCond));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::DoEnd));
        crate::compat::cpp_try!(self.jump(body));
        crate::compat::cpp_try!(self.place(body));
        let targets = JumpTargets {
            break_target: end,
            continue_target: condition,
            cleanup_depth: self.cleanups_.len(),
            context_depth: self.eh_contexts_.len(),
        };
        crate::compat::cpp_try!(self.jumps_.push(targets));
        crate::compat::cpp_try!(self.substatement(stmt.get().body.get().must()));
        self.jumps_.pop();
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.jump(condition));
        }
        crate::compat::cpp_try!(self.place(condition));
        crate::compat::cpp_try!(self.condition_branch(
            stmt.get().condition.get().must(),
            body,
            end,
            false,
        ));
        crate::compat::cpp_try!(self.place(end));
        Ok(())
    }

    pub fn for_statement(&self, stmt: Node<'u, ForStmt>) -> Result<(), EmissionFailure> {
        let _lexical = crate::compat::cpp_try!(LexicalScope::new(self, true));
        let depth = self.cleanups_.len();
        if let Some(init_decl) = stmt.get().init_declaration.get() {
            crate::compat::cpp_try!(self.declaration_statement(init_decl));
        } else if let Some(init_expr) = stmt.get().init_expression.get() {
            let first = self.cleanups_.len();
            let region =
                crate::compat::cpp_try!(self.begin_full_expression(Some(init_expr), true, false));
            crate::compat::cpp_try!(self.discard(init_expr));
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
        }
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::ForCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::ForBody));
        let iteration = crate::compat::cpp_try!(self.new_block(BlockKind::ForIter));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::ForEnd));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let scope = self.cleanups_.len();
        let mut exit = end;
        if let Some(cond) = stmt.get().condition.get() {
            let cond = cond.get();
            if let Some(declaration) = cond.declaration.get() {
                let mut region = false;
                let value = crate::compat::cpp_try!(self.condition_variable(
                    declaration.get(),
                    true,
                    &mut region,
                ));
                if self.cleanups_.len() > scope {
                    exit = crate::compat::cpp_try!(self.new_block(BlockKind::CondFalseCleanup));
                }
                crate::compat::cpp_try!(self.branch(&value, body, exit));
                crate::compat::cpp_try!(self.end_full_expression(region));
            } else {
                crate::compat::cpp_try!(self.condition_branch(
                    cond.expression.get().must(),
                    body,
                    end,
                    false,
                ));
            }
        } else {
            crate::compat::cpp_try!(self.jump(body));
        }
        crate::compat::cpp_try!(self.place(body));
        let targets = JumpTargets {
            break_target: exit,
            continue_target: iteration,
            cleanup_depth: self.cleanups_.len(),
            context_depth: self.eh_contexts_.len(),
        };
        crate::compat::cpp_try!(self.jumps_.push(targets));
        crate::compat::cpp_try!(self.substatement(stmt.get().body.get().must()));
        self.jumps_.pop();
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.jump(iteration));
        }
        crate::compat::cpp_try!(self.place(iteration));
        if let Some(iter_expr) = stmt.get().iteration.get() {
            let first = self.cleanups_.len();
            let region =
                crate::compat::cpp_try!(self.begin_full_expression(Some(iter_expr), true, false));
            crate::compat::cpp_try!(self.discard(iter_expr));
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
        }
        crate::compat::cpp_try!(self.destroy_cleanups(scope, false, usize::MAX));
        crate::compat::cpp_try!(self.jump(condition));
        if exit != end {
            crate::compat::cpp_try!(self.place(exit));
            crate::compat::cpp_try!(self.destroy_cleanups(scope, false, usize::MAX));
            crate::compat::cpp_try!(self.jump(end));
        }
        self.cleanups_.truncate(scope);
        crate::compat::cpp_try!(self.place(end));
        crate::compat::cpp_try!(self.leave_scope(depth));
        Ok(())
    }

    pub fn range_for_statement(&self, stmt: Node<'u, RangeForStmt>) -> Result<(), EmissionFailure> {
        let _lexical = crate::compat::cpp_try!(LexicalScope::new(self, true));
        let facts = stmt.get().facts.get().must();
        let depth = self.cleanups_.len();
        if let Some(range) = facts.range.get() {
            crate::compat::cpp_try!(self.range_variable(range));
        }
        crate::compat::cpp_try!(
            self.local_variable(LocalInit::from_init(facts.begin.get().must()), false)
        );
        if let Some(end) = facts.end.get() {
            crate::compat::cpp_try!(self.local_variable(LocalInit::from_init(end), false));
        }
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::ForCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::ForBody));
        let iteration = crate::compat::cpp_try!(self.new_block(BlockKind::ForIter));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::ForEnd));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        {
            let cond_expr = facts.condition.node().must();
            let first = self.cleanups_.len();
            let region =
                crate::compat::cpp_try!(self.begin_full_expression(Some(cond_expr), true, false));
            crate::compat::cpp_try!(self.condition_branch(cond_expr, body, end, false));
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
        }
        crate::compat::cpp_try!(self.place(body));
        let scope = self.cleanups_.len();
        let targets = JumpTargets {
            break_target: end,
            continue_target: iteration,
            cleanup_depth: scope,
            context_depth: self.eh_contexts_.len(),
        };
        crate::compat::cpp_try!(self.jumps_.push(targets));
        crate::compat::cpp_try!(
            self.local_variable(LocalInit::from_init(&facts.declaration), false)
        );
        crate::compat::cpp_try!(self.substatement(stmt.get().body.get().must()));
        crate::compat::cpp_try!(self.leave_scope(scope));
        self.jumps_.pop();
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.jump(iteration));
        }
        crate::compat::cpp_try!(self.place(iteration));
        let incr_expr = facts.increment.node().must();
        let first = self.cleanups_.len();
        let region =
            crate::compat::cpp_try!(self.begin_full_expression(Some(incr_expr), true, false));
        crate::compat::cpp_try!(self.discard(incr_expr));
        crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        crate::compat::cpp_try!(self.end_full_expression(region));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(end));
        crate::compat::cpp_try!(self.leave_scope(depth));
        Ok(())
    }

    pub fn range_variable(&self, range: &'u InitDeclarator) -> Result<(), EmissionFailure> {
        let variable = range
            .declared
            .get()
            .must()
            .entity
            .handle()
            .must()
            .cast::<VariableEntity>();
        let var_ref = variable.get();
        let source =
            WithoutParentheses(range.initializer.get().must().get().expression.get().must());
        let mut ty = var_ref.base.r#type.get().must();
        if !ty.is_reference()
            || source.get().facts.get().must().category() != ValueCategory::PRValue
            || source
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .is_none()
        {
            crate::compat::cpp_try!(self.local_variable(LocalInit::from_init(range), false));
            return Ok(());
        }
        ty = ty.element_type().must();
        let mut local = Local {
            slot: 0,
            reference: false,
            captured: false,
            address: Value::none(),
            depth: 0,
        };
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        let bytes = var_ref.base.name.borrow().must().spelling_cstr().to_bytes();
        let name = crate::compat::cpp_try!(self.lowering_.intern_bytes(bytes));
        local.slot = crate::compat::cpp_try!(self.new_slot(name, storage));
        crate::compat::cpp_try!(
            self.local_index_
                .set(ptr::from_ref(var_ref).cast(), self.locals_.len() as u32)
        );
        crate::compat::cpp_try!(self.locals_.push(local));
        let index = self.locals_.len() as u32 - 1;
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(local.slot);
        crate::compat::cpp_try!(self.local_object(
            variable,
            &place,
            range.initializer.get(),
            source.location,
            Some(ty),
            None,
        ));
        {
            let stored = self.cleanups_.len();
            let mut updated = self.locals_.at(index as usize);
            updated.depth = stored;
            self.locals_.set_at(index as usize, updated);
        }
        Ok(())
    }
}

// The statement owner admits the published plans and their tagged arms.
// Runtime-array lowering operates on these live views and copied rows.
mod runtime_array_boundary {
    use crate::ast_expressions_h::Expr;
    use crate::compat::cpp_try;
    use crate::compat::derived::GraphRef;
    use crate::compat::node::{Must as _, Node};
    use crate::declaration_records_h::{RuntimeTypeEvaluation, RuntimeTypeEvaluationPayload};
    use crate::entity_records_h::VariableEntity;
    use crate::function_lowering_cpp::EmissionFailure;
    use crate::function_lowering_h::{Cleanup, ConversionContext, FunctionLowering, RValue};
    use crate::fundamental_type_h::FundamentalType;
    use crate::lowir_instruction_h::{Value, kNoId};
    use crate::lowir_types_h::Type as IrType;
    use crate::semantic_types_h::Type;

    #[derive(Clone, Copy)]
    pub(in super::super) struct RuntimeArrays<'p, 'a, 'u>(FunctionLowering<'p, 'a, 'u>);

    #[derive(Clone, Copy)]
    pub(in super::super) struct RuntimePlan<'u>(&'u RuntimeTypeEvaluation);

    pub(in super::super) enum RuntimeStep<'u> {
        Operand(Node<'u, Expr>),
        Sequence(Option<RuntimePlan<'u>>),
        Repeated,
        Bound(RuntimeBound<'u>),
    }

    pub(in super::super) struct RuntimeBound<'u> {
        array: &'u Type,
        bound: Node<'u, Expr>,
    }

    pub(in super::super) struct RuntimeStackTypes<'p, 'a, 'u> {
        lower: FunctionLowering<'p, 'a, 'u>,
        size: &'u Type,
        pointer: &'u Type,
    }

    pub(in super::super) struct RuntimeLocal<'p, 'a, 'u> {
        arrays: RuntimeArrays<'p, 'a, 'u>,
        variable: GraphRef<'u, VariableEntity>,
        ty: &'u Type,
        bounds: Option<RuntimePlan<'u>>,
    }

    impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
        pub(in super::super) fn runtime_arrays(&self) -> RuntimeArrays<'p, 'a, 'u> {
            RuntimeArrays(*self)
        }

        pub(in super::super) fn runtime_array_size(
            &self,
            ty: &'u Type,
            location: u32,
        ) -> Result<RValue, EmissionFailure> {
            self.runtime_arrays().array_size(ty, location)
        }

        pub(in super::super) fn evaluate_runtime_bounds(
            &self,
            bounds: Option<&'u RuntimeTypeEvaluation>,
            result: Option<&'u Type>,
            location: u32,
        ) -> Result<RValue, EmissionFailure> {
            self.runtime_arrays()
                .evaluate_bounds(bounds.map(RuntimePlan), result, location)
        }

        pub(in super::super) fn local_runtime_array(
            &self,
            variable: GraphRef<'u, VariableEntity>,
            bounds: Option<&'u RuntimeTypeEvaluation>,
            zero_initialize: bool,
            location: u32,
        ) -> Result<(), EmissionFailure> {
            let ty = variable.get().base.r#type.get().must();
            RuntimeLocal {
                arrays: self.runtime_arrays(),
                variable,
                ty,
                bounds: bounds.map(RuntimePlan),
            }
            .emit_local(zero_initialize, location)
        }
    }

    impl<'u> RuntimePlan<'u> {
        pub(in super::super) fn step(&self) -> RuntimeStep<'u> {
            let plan = self.0;
            match &plan.payload {
                RuntimeTypeEvaluationPayload::Operand(operand) => {
                    RuntimeStep::Operand(operand.get().must())
                }
                RuntimeTypeEvaluationPayload::Sequence(sequence) => {
                    RuntimeStep::Sequence(sequence.get().map(RuntimePlan))
                }
                RuntimeTypeEvaluationPayload::Repeated(_) => RuntimeStep::Repeated,
                RuntimeTypeEvaluationPayload::ArrayBound(array) => {
                    let array = array.get().must();
                    RuntimeStep::Bound(RuntimeBound {
                        array,
                        bound: array.runtime_bound_node().must(),
                    })
                }
            }
        }

        pub(in super::super) fn next(&self) -> Option<RuntimePlan<'u>> {
            self.0.next.get().map(RuntimePlan)
        }
    }

    impl<'u> RuntimeBound<'u> {
        pub(in super::super) fn array(&self) -> &'u Type {
            self.array
        }

        pub(in super::super) fn identity(&self) -> *const Expr {
            self.bound.as_ptr().cast_const()
        }
    }

    impl<'p, 'a, 'u> RuntimeArrays<'p, 'a, 'u> {
        pub(in super::super) fn lower(&self) -> FunctionLowering<'p, 'a, 'u> {
            self.0
        }

        pub(in super::super) fn size_type(&self) -> &'u Type {
            self.0
                .lowering_
                .unit_graph()
                .types
                .fundamental_ref(FundamentalType::UnsignedLongInt)
                .must()
        }

        pub(in super::super) fn size_storage(
            &self,
            size: &'u Type,
        ) -> Result<IrType, EmissionFailure> {
            self.0.lowering_.storage_type(size).map_err(Into::into)
        }

        pub(in super::super) fn stack_types(
            &self,
        ) -> Result<RuntimeStackTypes<'p, 'a, 'u>, EmissionFailure> {
            let types = &self.0.lowering_.unit_graph().types;
            let size = types
                .fundamental_ref(FundamentalType::UnsignedLongInt)
                .must();
            let pointer =
                cpp_try!(types.pointer(types.fundamental_ref(FundamentalType::Void).must()));
            Ok(RuntimeStackTypes {
                lower: self.0,
                size,
                pointer,
            })
        }

        pub(in super::super) fn discard_operand(
            &self,
            expr: Node<'u, Expr>,
        ) -> Result<(), EmissionFailure> {
            self.0.discard(expr)
        }

        pub(in super::super) fn bound_count(
            &self,
            bound: &RuntimeBound<'u>,
            size: &'u Type,
        ) -> Result<(RValue, Node<'u, Expr>), EmissionFailure> {
            let expr = bound.bound;
            let value = cpp_try!(self.0.rvalue(expr));
            let source = expr.get().facts.get().must().r#type.get().must();
            let count = cpp_try!(self.0.convert(
                &value,
                source,
                size,
                ConversionContext::Initialization,
                false,
            ));
            Ok((count, expr))
        }

        pub(in super::super) fn element_bytes(
            &self,
            element: &'u Type,
            location: u32,
        ) -> Result<u64, EmissionFailure> {
            self.0
                .lowering_
                .size_of(element, location)
                .map_err(Into::into)
        }
    }

    impl RuntimeStackTypes<'_, '_, '_> {
        pub(in super::super) fn cast(
            &self,
            value: &RValue,
            to_pointer: bool,
        ) -> Result<RValue, EmissionFailure> {
            let (from, to) = if to_pointer {
                (self.size, self.pointer)
            } else {
                (self.pointer, self.size)
            };
            self.lower
                .convert(value, from, to, ConversionContext::Cast, false)
        }
    }

    impl<'p, 'a, 'u> RuntimeLocal<'p, 'a, 'u> {
        pub(in super::super) fn arrays(&self) -> RuntimeArrays<'p, 'a, 'u> {
            self.arrays
        }

        pub(in super::super) fn r#type(&self) -> &'u Type {
            self.ty
        }

        pub(in super::super) fn bounds(&self) -> Option<RuntimePlan<'u>> {
            self.bounds
        }

        pub(in super::super) fn variable(&self) -> &'u VariableEntity {
            self.variable.get()
        }

        pub(in super::super) fn alignment(&self, location: u32) -> Result<u64, EmissionFailure> {
            self.arrays
                .0
                .lowering_
                .alignment_of(self.ty, location)
                .map_err(Into::into)
        }

        pub(in super::super) fn stack_cleanup(&self, mark: Value) -> Cleanup<'u> {
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = mark;
            cleanup.r#type = Some(self.ty);
            cleanup.variable = Some(self.variable.upcast());
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.restores_stack = true;
            cleanup
        }
    }
}

pub(super) use runtime_array_boundary::{RuntimeArrays, RuntimeLocal, RuntimePlan, RuntimeStep};

#[path = "statement_lowering/local_objects.rs"]
mod local_objects;
use local_objects::{BFloatArithmeticIn, ScalarImageArray};
