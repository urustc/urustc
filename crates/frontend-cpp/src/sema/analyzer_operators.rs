#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_operators.cpp.
//! Original operator candidates, builtin competition, ranking and conversions.
use super::analysis_records_h::Candidate;
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_expressions_h::{BinaryExpr, BracedInitList, Expr, ExprKind, UnaryExpr};
use super::ast_names_h::{Name, NameComponent, NameComponentKind};
use super::conversions_h::{
    ClassOfRef, IsArithmetic, IsIntegralOrUnscopedEnum, IsObjectPointer, IsVoid, Operand,
};
use super::declaration_records_h::NamePrefix;
use super::entity_records_h::ClassEntity;
use super::expression_facts_h::{
    ConversionDraft, ConversionRank, ExprFacts, ValueCategory, kDependentUse, kDirectCall,
    kNullLiteral, kOperatorCall, kOverloadSet, kVirtualCall,
};
use super::function_records_h::{
    FunctionEntity, IgnoredByOverloadResolution, kLiteralOperatorPrefix,
};
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::IsIntegralType;
use super::lookup_h::{LookupFilter, LookupResult};
use super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::token_kind_cpp::TokenKindSpelling;
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::byte_string::ByteString;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftView, Node, RefNode};
use crate::compat::reentrant::Slot;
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

fn ClassOrEnumeration(ty: &Type) -> bool {
    let ty = ty.unqualified_type();
    ty.kind == TypeKind::Class || ty.kind == TypeKind::Enum
}

fn IsIntType(ty: &Type) -> bool {
    let ty = ty.unqualified_type();
    ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::Int
}

fn PossibleOperatorArity(ty: &Type, expected: u32) -> bool {
    if ty.variadic {
        return false;
    }
    if ty.param_count() == expected {
        return true;
    }
    for &param in ty.param_list() {
        if param.kind == TypeKind::Expansion {
            return true;
        }
    }
    false
}

fn EnumerationParameter(mut parameter: &Type, operand: &Type) -> bool {
    let operand = operand.unqualified_type();
    if operand.kind != TypeKind::Enum {
        return false;
    }
    if let Some(referee) = parameter.referee() {
        parameter = referee;
    }
    ptr::eq(parameter.unqualified_type(), operand)
}

fn ArithmeticOperand(ty: &Type) -> bool {
    IsArithmetic(ty) || IsIntegralOrUnscopedEnum(ty)
}

fn IsPointerLikeOperand(ty: &Type) -> bool {
    ty.kind == TypeKind::Pointer
        || (ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT)
}

fn ConvertedBuiltin(op: TokenKind, count: u32) -> bool {
    match op {
        TokenKind::OP_LAND
        | TokenKind::OP_LOR
        | TokenKind::OP_LNOT
        | TokenKind::OP_COMMA
        | TokenKind::OP_ASS
        | TokenKind::OP_ARROW
        | TokenKind::OP_LPAREN
        | TokenKind::OP_AMP => count == 2 && op == TokenKind::OP_AMP,
        _ => true,
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn check_operator_declaration(
        &self,
        function: &'a FunctionEntity,
        location: u32,
        declared_parameters: Option<RefNode<'a, super::ast_types_h::ParameterClause>>,
    ) -> Result<(), AnalyzerFailure> {
        if !function.is_operator.get() {
            return Ok(());
        }
        let op = function.operator_token.get();
        if op == TokenKind::KW_CO_AWAIT {
            let ty = function.base.r#type.get().must().canonical_type();
            if ty.variadic || ty.param_count() != if function.member.get() { 0 } else { 1 } {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"operator co_await requires one operand"),
                ));
            }
            if let Some(declared_parameters) = declared_parameters
                && let Some(first) = declared_parameters.get().parameters.as_slice().first()
                && first
                    .get()
                    .is_some_and(|param| !param.default_argument.is_null())
            {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"operator co_await cannot have default arguments"),
                ));
            }
        }
        if function.member.get() || op == TokenKind::KW_NEW || op == TokenKind::KW_DELETE {
            return Ok(());
        }
        if op == TokenKind::OP_ASS
            || op == TokenKind::OP_LPAREN
            || op == TokenKind::OP_LSQUARE
            || op == TokenKind::OP_ARROW
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"this operator function must be a non-static member"),
            ));
        }
        if function.templated.get() {
            return Ok(());
        }
        let ty = function.base.r#type.get().must().canonical_type();
        let params = ty.param_list();
        for &param in &params[..ty.param_count() as usize] {
            let parameter = param.referee().unwrap_or(param);
            if ClassOrEnumeration(parameter) {
                return Ok(());
            }
        }
        Err(Self::error(
            self,
            location,
            Message::new(c"an operator function needs a parameter of class or enumeration type"),
        ))
    }

    #[inline(never)]
    pub(super) fn operator_key(
        &self,
        op: TokenKind,
    ) -> Result<Option<&'a Identifier>, AnalyzerFailure> {
        let index = op.0 as usize;
        if self.operator_keys_.len() <= index {
            crate::compat::cpp_try!(self.operator_keys_.resize(index + 1, None));
        }
        if self.operator_keys_.at(index).is_none() {
            let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"operator"));
            crate::compat::cpp_try!(spelling.append(TokenKindSpelling(op).to_bytes()));
            let key = crate::compat::cpp_try!(self.special_key_ref(spelling.as_c_str()));
            self.operator_keys_.set_at(index, Some(key));
        }
        Ok(self.operator_keys_.at(index))
    }

    #[inline(never)]
    pub(super) fn name_key(
        &self,
        component: &'a NameComponent,
    ) -> Result<&'a Identifier, AnalyzerFailure> {
        if component.kind == NameComponentKind::LiteralOperator {
            let mut spelling =
                crate::compat::cpp_try!(ByteString::from_bytes(&kLiteralOperatorPrefix[..11]));
            crate::compat::cpp_try!(
                spelling.append(component.identifier().must().spelling_bytes(),)
            );
            return self.special_key_ref(spelling.as_c_str());
        }
        if component.kind != NameComponentKind::Operator {
            return Ok(component.identifier().must());
        }
        if !component.array_form {
            return Ok(crate::compat::cpp_try!(self.operator_key(component.op)).must());
        }
        let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"operator"));
        crate::compat::cpp_try!(spelling.append(TokenKindSpelling(component.op).to_bytes()));
        crate::compat::cpp_try!(spelling.append(b"[]"));
        self.special_key_ref(spelling.as_c_str())
    }

    pub(super) fn operator_function_lookup(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let key = crate::compat::cpp_try!(self.name_key(name.last_component()));
        self.last_prefix_.set(NamePrefix::empty());
        if !name.qualified() {
            return self.unqualified(scope, key, LookupFilter::Ordinary);
        }
        self.last_prefix_.set(crate::compat::cpp_try!(
            self.name_prefix_of(name, scope, false,)
        ));
        let prefix = self.last_prefix_.get();
        self.lookup_in(&prefix, key, LookupFilter::Ordinary)
    }

    #[inline(never)]
    pub(super) fn operator_candidates(
        &self,
        key: &'a Identifier,
        operands: &[Option<Node<'a, Expr>>],
        members_only: bool,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        self.operator_set_.clear();
        let left_expr = operands[0].must();
        let left_type = left_expr.get().facts.get().must().r#type.get();
        let cls = left_type
            .filter(|ty| ty.unqualified_type().kind == TypeKind::Class)
            .and_then(|ty| ty.unqualified_type().entity.get_as::<ClassEntity>());
        if self.assign_key_.get().is_some_and(|ak| ptr::eq(key, ak))
            && let Some(cls) = cls
            && crate::compat::cpp_try!(self.require_complete(Some(cls)))
            && !cls.scope.is_null()
        {
            let mut set = VecSwapGuard::take(&self.operator_set_);
            crate::compat::cpp_try!(self.assignment_candidates(cls, &mut set.vec));
            return Ok(());
        }
        self.candidate_epoch_
            .set(self.candidate_epoch_.get().wrapping_add(1));
        let mark = self.candidate_epoch_.get();
        if let Some(cls) = cls
            && crate::compat::cpp_try!(self.require_complete(Some(cls)))
            && let Some(cls_scope) = cls.scope.get()
        {
            let members = crate::compat::cpp_try!(self.names_.qualified(
                cls_scope,
                key,
                LookupFilter::Ordinary,
            ));
            if members.ambiguous {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    left_expr.location,
                    Message::new(c"ambiguous member operator name"),
                    false,
                ));
                return Ok(());
            }
            let mut node = if members.found() {
                members.functions
            } else {
                None
            };
            while let Some(current) = node {
                let function = current
                    .get_same_link(|n| &n.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                if function.candidate_mark.get() != mark && function.member.get() {
                    function.candidate_mark.set(mark);
                    crate::compat::cpp_try!(self.operator_set_.push(function));
                }
                node = current.get_same_link(|n| &n.next);
            }
        }
        if members_only {
            return Ok(());
        }
        let mut from: Option<&'a Scope> = Some(scope.as_ref());
        while let Some(cur_scope) = from {
            let found = crate::compat::cpp_try!(self.names_.unqualified(
                cur_scope,
                key,
                LookupFilter::Ordinary,
            ));
            let Some(binding) = found
                .binding
                .filter(|binding| binding.kind == BindingKind::Function)
            else {
                break;
            };
            let first = binding.as_ref().entity.get().must();
            if let Some(owner) = first.owner.get()
                && owner.kind == ScopeKind::Class
            {
                let home = owner.entity.get_as::<ClassEntity>();
                while let Some(s) = from {
                    let matches_home = s.kind == ScopeKind::Class
                        && match (home, s.entity.get_as::<ClassEntity>()) {
                            (Some(h), Some(sc)) => {
                                ptr::eq(sc, h)
                                    || crate::compat::cpp_try!(
                                        self.conversions().is_base_of(Some(h), Some(sc))
                                    )
                            }
                            _ => false,
                        };
                    if matches_home {
                        break;
                    }
                    from = s.parent.get();
                }
                if let Some(s) = from {
                    from = s.parent.get();
                }
                continue;
            }
            let mut node = found.functions;
            while let Some(current) = node {
                let b = current.get_same_link(|n| &n.binding).must();
                let function = b
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                if !b.invisible() && !function.member.get() && function.candidate_mark.get() != mark
                {
                    function.candidate_mark.set(mark);
                    crate::compat::cpp_try!(self.operator_set_.push(function));
                }
                node = current.get_same_link(|n| &n.next);
            }
            break;
        }
        let mut bound = true;
        for &operand in operands {
            let operand = operand.must();
            bound = bound
                && operand
                    .get()
                    .facts
                    .get()
                    .is_some_and(|f| f.flags() & kDependentUse == 0);
        }
        crate::compat::cpp_try!(self.argument_dependent(operands, key, bound));
        let end = self.adl_functions_.len();
        for i in 0..end {
            let function = self.adl_functions_.at(i);
            if function.candidate_mark.get() == mark || function.member.get() {
                continue;
            }
            function.candidate_mark.set(mark);
            crate::compat::cpp_try!(self.operator_set_.push(function));
        }
        self.adl_functions_.clear();
        Ok(())
    }

    #[inline(never)]
    pub(super) fn builtin_operator(
        &self,
        op: TokenKind,
        operands: &[Operand<'a>],
        postfix: bool,
        same_enumeration_list: bool,
    ) -> Result<(u32, [Option<&'a Type>; 2]), AnalyzerFailure> {
        let mut parameters: [Option<&'a Type>; 2] = [None; 2];
        // An unresolved overload set needs a target type from a user-defined candidate.
        let Some(t1) = operands[0].r#type else {
            return Ok((0, parameters));
        };
        let boolean = self.types_.fundamental_ref(FundamentalType::Bool).must();
        if operands.len() == 1 {
            if op == TokenKind::OP_INC || op == TokenKind::OP_DEC {
                parameters[0] = Some(crate::compat::cpp_try!(self.types_.reference(t1, false)));
                let counted = if IsArithmetic(t1) {
                    op == TokenKind::OP_INC || !ptr::eq(t1.unqualified_type(), boolean)
                } else {
                    IsObjectPointer(t1) && !IsVoid(t1.unqualified_type().element_type().must())
                };
                return Ok((
                    u32::from(counted && t1.cv & kConst == 0 && t1.kind != TypeKind::Array),
                    parameters,
                ));
            }
            if postfix {
                return Ok((0, parameters));
            }
            if op == TokenKind::OP_STAR
                || (op == TokenKind::OP_PLUS && t1.unqualified_type().kind == TypeKind::Pointer)
            {
                parameters[0] = Some(t1.unqualified_type());
                return Ok((
                    u32::from(t1.unqualified_type().kind == TypeKind::Pointer),
                    parameters,
                ));
            }
            parameters[0] = Some(if op == TokenKind::OP_LNOT {
                boolean
            } else {
                self.promoted(t1)
            });
            if op == TokenKind::OP_LNOT
                || ((op == TokenKind::OP_PLUS || op == TokenKind::OP_MINUS)
                    && ArithmeticOperand(t1))
                || (op == TokenKind::OP_COMPL && IsIntegralOrUnscopedEnum(t1))
            {
                return Ok((1, parameters));
            }
            return Ok((0, parameters));
        }
        let Some(t2) = operands[1].r#type else {
            return Ok((0, parameters));
        };
        let first = t1;
        let p1: &'a Type = if first.kind == TypeKind::Array {
            crate::compat::cpp_try!(self.types_.pointer(first.element_type().must()))
        } else {
            first.unqualified_type()
        };
        let second = t2;
        let p2: &'a Type = if second.kind == TypeKind::Array {
            crate::compat::cpp_try!(self.types_.pointer(second.element_type().must()))
        } else {
            second.unqualified_type()
        };
        let left_decay = p1;
        let right_decay = p2;
        let difference = self.types_.fundamental_ref(FundamentalType::LongInt).must();
        let arithmetic = ArithmeticOperand(first) && ArithmeticOperand(second);
        let null1 = u32::from(operands[0].flags) & kNullLiteral != 0;
        let null2 = u32::from(operands[1].flags) & kNullLiteral != 0;
        let integral = IsIntegralOrUnscopedEnum(first) && IsIntegralOrUnscopedEnum(second);
        parameters[0] = Some(self.promoted(t1));
        parameters[1] = Some(self.promoted(t2));
        let arity = match op {
            TokenKind::OP_ARROWSTAR => {
                if left_decay.kind != TypeKind::Pointer
                    || right_decay.kind != TypeKind::MemberPointer
                {
                    return Ok((0, parameters));
                }
                let (Some(object), Some(owner)) = (
                    ClassOfRef(left_decay.element_type().must()),
                    ClassOfRef(right_decay.owner_type().must()),
                ) else {
                    return Ok((0, parameters));
                };
                if !ptr::eq(object, owner)
                    && !crate::compat::cpp_try!(
                        self.conversions().is_base_of(Some(owner), Some(object))
                    )
                {
                    return Ok((0, parameters));
                }
                parameters[0] = Some(p1);
                parameters[1] = Some(p2);
                2
            }
            TokenKind::OP_LT
            | TokenKind::OP_GT
            | TokenKind::OP_LE
            | TokenKind::OP_SPACESHIP
            | TokenKind::OP_GE
            | TokenKind::OP_EQ
            | TokenKind::OP_NE => {
                if ptr::eq(p1, p2) && left_decay.kind == TypeKind::Enum && !same_enumeration_list {
                    parameters[0] = Some(p1);
                    parameters[1] = Some(p1);
                    return Ok((2, parameters));
                }
                if (op == TokenKind::OP_EQ || op == TokenKind::OP_NE)
                    && (left_decay.kind == TypeKind::MemberPointer
                        || right_decay.kind == TypeKind::MemberPointer)
                {
                    let common = crate::compat::cpp_try!(self.composite_pointer(
                        operands[0],
                        operands[1],
                        true,
                    ));
                    let Some(common) = common.filter(|c| c.kind == TypeKind::MemberPointer) else {
                        return Ok((0, parameters));
                    };
                    parameters[0] = Some(common);
                    parameters[1] = Some(common);
                    return Ok((2, parameters));
                }
                if (IsPointerLikeOperand(left_decay)
                    || (null1 && right_decay.kind == TypeKind::Pointer))
                    && (IsPointerLikeOperand(right_decay)
                        || (null2 && left_decay.kind == TypeKind::Pointer))
                    && (left_decay.kind == TypeKind::Pointer
                        || right_decay.kind == TypeKind::Pointer)
                {
                    let mut common: &'a Type = if left_decay.kind == TypeKind::Pointer {
                        p1
                    } else {
                        p2
                    };
                    if left_decay.kind == TypeKind::Pointer
                        && right_decay.kind == TypeKind::Pointer
                        && !ptr::eq(p1, p2)
                    {
                        let mut conversion = ConversionDraft::zeroed();
                        if crate::compat::cpp_try!(self.conversions().implicit(
                            &Operand {
                                r#type: Some(p2),
                                category: ValueCategory::PRValue,
                                flags: 0,
                            },
                            p1,
                            false,
                            &mut conversion,
                        )) {
                            common = p1;
                        } else if crate::compat::cpp_try!(self.conversions().implicit(
                            &Operand {
                                r#type: Some(p1),
                                category: ValueCategory::PRValue,
                                flags: 0,
                            },
                            p2,
                            false,
                            &mut conversion,
                        )) {
                            common = p2;
                        } else {
                            return Ok((0, parameters));
                        }
                    }
                    parameters[0] = Some(common);
                    parameters[1] = Some(common);
                    return Ok((2, parameters));
                }
                if arithmetic { 2 } else { 0 }
            }
            TokenKind::OP_STAR | TokenKind::OP_DIV => {
                if arithmetic {
                    2
                } else {
                    0
                }
            }
            TokenKind::OP_PLUS | TokenKind::OP_MINUS => {
                if arithmetic {
                    return Ok((2, parameters));
                }
                if IsObjectPointer(left_decay) && IsIntegralOrUnscopedEnum(second) {
                    parameters[0] = Some(p1);
                    parameters[1] = Some(difference);
                    return Ok((2, parameters));
                }
                if op == TokenKind::OP_PLUS
                    && IsIntegralOrUnscopedEnum(first)
                    && IsObjectPointer(right_decay)
                {
                    parameters[0] = Some(difference);
                    parameters[1] = Some(p2);
                    return Ok((2, parameters));
                }
                if op == TokenKind::OP_MINUS
                    && IsObjectPointer(left_decay)
                    && IsObjectPointer(right_decay)
                {
                    let left_elem = left_decay.element_type().must();
                    let right_elem = right_decay.element_type().must();
                    if ptr::eq(left_elem.unqualified_type(), right_elem.unqualified_type()) {
                        let common = if left_elem.cv & !right_elem.cv != 0 {
                            p1
                        } else {
                            p2
                        };
                        parameters[0] = Some(common);
                        parameters[1] = Some(common);
                        return Ok((2, parameters));
                    }
                }
                0
            }
            TokenKind::OP_LSQUARE => {
                if IsObjectPointer(left_decay) && IsIntegralOrUnscopedEnum(second) {
                    parameters[0] = Some(p1);
                    parameters[1] = Some(difference);
                    return Ok((2, parameters));
                }
                if IsIntegralOrUnscopedEnum(first) && IsObjectPointer(right_decay) {
                    parameters[0] = Some(difference);
                    parameters[1] = Some(p2);
                    return Ok((2, parameters));
                }
                0
            }
            TokenKind::OP_MOD
            | TokenKind::OP_AMP
            | TokenKind::OP_XOR
            | TokenKind::OP_BOR
            | TokenKind::OP_LSHIFT
            | TokenKind::OP_RSHIFT => {
                if integral {
                    2
                } else {
                    0
                }
            }
            TokenKind::OP_LAND | TokenKind::OP_LOR => {
                parameters[0] = Some(boolean);
                parameters[1] = Some(boolean);
                2
            }
            TokenKind::OP_STARASS
            | TokenKind::OP_DIVASS
            | TokenKind::OP_PLUSASS
            | TokenKind::OP_MINUSASS
            | TokenKind::OP_MODASS
            | TokenKind::OP_BANDASS
            | TokenKind::OP_XORASS
            | TokenKind::OP_BORASS
            | TokenKind::OP_LSHIFTASS
            | TokenKind::OP_RSHIFTASS => {
                if first.cv & kConst != 0 || first.kind == TypeKind::Array {
                    return Ok((0, parameters));
                }
                let additive = op == TokenKind::OP_PLUSASS || op == TokenKind::OP_MINUSASS;
                let multiplicative =
                    additive || op == TokenKind::OP_STARASS || op == TokenKind::OP_DIVASS;
                parameters[0] = Some(crate::compat::cpp_try!(self.types_.reference(first, false)));
                if multiplicative && IsArithmetic(first) && ArithmeticOperand(second) {
                    return Ok((2, parameters));
                }
                if !multiplicative && IsIntegralType(first) && IsIntegralOrUnscopedEnum(second) {
                    return Ok((2, parameters));
                }
                if additive && IsObjectPointer(first) && IsIntegralOrUnscopedEnum(second) {
                    parameters[1] = Some(difference);
                    return Ok((2, parameters));
                }
                0
            }
            _ => 0,
        };
        Ok((arity, parameters))
    }

    #[inline(never)]
    pub(super) fn class_builtin_candidates(
        &self,
        op: TokenKind,
        operands: &[Option<Node<'a, Expr>>],
        postfix: bool,
    ) -> Result<(), AnalyzerFailure> {
        let count = operands.len();
        let base = self.operand_options_.len();
        let mut begin = [base, base];
        let mut size = [0usize; 2];
        for i in 0..count {
            begin[i] = self.operand_options_.len();
            let facts = operands[i].must().get().facts.get().must();
            let Some(facts_type) = facts.r#type.get() else {
                self.operand_options_.truncate(base);
                return Ok(());
            };
            let Some(cls) = ClassOfRef(facts_type) else {
                let option: &'a Type = if facts_type.kind == TypeKind::Array {
                    crate::compat::cpp_try!(self.types_.pointer(facts_type.element_type().must()))
                } else {
                    facts_type
                };
                crate::compat::cpp_try!(self.operand_options_.push(option));
                size[i] = 1;
                continue;
            };
            let mut scratch = VecSwapGuard::take(&self.conversion_scratch_);
            let functions = scratch.vec.len();
            if crate::compat::cpp_try!(self.require_complete(Some(cls))) {
                crate::compat::cpp_try!(self.conversion_functions(cls, &mut scratch.vec, true));
            }
            let mut k = functions;
            while k < scratch.vec.len() {
                let mut function = scratch.vec[k];
                if function.is_explicit.get() {
                    k += 1;
                    continue;
                }
                if function.templated.get() {
                    let mut target = if count == 2 {
                        operands[1 - i].must().get().facts.get().must().r#type.get()
                    } else {
                        None
                    };
                    if let Some(t) = target
                        && t.kind == TypeKind::Array
                    {
                        target = Some(crate::compat::cpp_try!(
                            self.types_.pointer(t.element_type().must())
                        ));
                    }
                    if op == TokenKind::OP_ARROWSTAR
                        && i == 0
                        && let Some(t) = target
                        && t.unqualified_type().kind == TypeKind::MemberPointer
                    {
                        let result = function
                            .base
                            .r#type
                            .get()
                            .must()
                            .canonical_type()
                            .element_type()
                            .must();
                        let cv = if result.kind == TypeKind::Pointer {
                            result.element_type().must().cv
                        } else {
                            0
                        };
                        let owner = crate::compat::cpp_try!(
                            self.types_.qualified(t.owner_type().must(), cv)
                        );
                        target = Some(crate::compat::cpp_try!(self.types_.pointer(owner)));
                    }
                    let Some(target) =
                        target.filter(|t| t.unqualified_type().kind == TypeKind::Pointer)
                    else {
                        k += 1;
                        continue;
                    };
                    let Some(deduced) = crate::compat::cpp_try!(self.deduce_for_conversion(
                        function,
                        target.unqualified_type(),
                        false,
                    )) else {
                        k += 1;
                        continue;
                    };
                    function = deduced;
                }
                let mut result = function
                    .as_ref()
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .element_type()
                    .must();
                let object = if result.is_reference() {
                    result.element_type().must()
                } else {
                    result
                };
                if object.kind == TypeKind::Array {
                    result =
                        crate::compat::cpp_try!(self.types_.pointer(object.element_type().must()));
                } else if !result.is_reference() {
                    result = result.unqualified_type();
                } else if object.kind == TypeKind::Function {
                    result = crate::compat::cpp_try!(self.types_.pointer(object));
                }
                if ClassOfRef(object).is_some() {
                    k += 1;
                    continue;
                }
                let mut seen = false;
                let mut j = begin[i];
                while j < self.operand_options_.len() && !seen {
                    seen = ptr::eq(self.operand_options_.at(j), result);
                    j += 1;
                }
                if !seen {
                    crate::compat::cpp_try!(self.operand_options_.push(result));
                }
                k += 1;
            }
            scratch.vec.truncate(functions);
            drop(scratch);
            size[i] = self.operand_options_.len() - begin[i];
            if size[i] == 0 {
                self.operand_options_.truncate(base);
                return Ok(());
            }
        }
        let mut converted = [Operand {
            r#type: None,
            category: ValueCategory::PRValue,
            flags: 0,
        }; 2];
        let first_candidate = self.candidates_.len();
        let second_count = if count > 1 { size[1] } else { 1 };
        for x in 0..size[0] {
            for y in 0..second_count {
                for i in 0..count {
                    let facts = operands[i].must().get().facts.get().must();
                    let option = self
                        .operand_options_
                        .at(begin[i] + if i == 0 { x } else { y });
                    let stored_type = if option.is_reference() {
                        option.element_type().must()
                    } else {
                        option
                    };
                    let stored_cat = if option.is_reference() {
                        if option.kind == TypeKind::LValueReference {
                            ValueCategory::LValue
                        } else {
                            ValueCategory::XValue
                        }
                    } else if facts.r#type.get().is_some_and(|t| ptr::eq(t, option)) {
                        facts.category()
                    } else {
                        ValueCategory::PRValue
                    };
                    let stored_flags = if ClassOfRef(facts.r#type.get().must()).is_none() {
                        (facts.flags() & kNullLiteral) as u16
                    } else {
                        0
                    };
                    converted[i] = Operand {
                        r#type: Some(stored_type),
                        category: stored_cat,
                        flags: stored_flags,
                    };
                }
                let (arity, parameters) = crate::compat::cpp_try!(self.builtin_operator(
                    op,
                    &converted[..count],
                    postfix,
                    false,
                ));
                if arity as usize != count {
                    continue;
                }
                let mut repeated = false;
                let mut k = first_candidate;
                while k < self.candidates_.len() && !repeated {
                    repeated = true;
                    let mut i = 0;
                    while i < count && repeated {
                        repeated = self
                            .sequences_
                            .at(self.candidates_.at(k).first.wrapping_add(i as u32) as usize)
                            .target
                            .is_some_and(|t| ptr::eq(t, parameters[i].must()));
                        i += 1;
                    }
                    k += 1;
                }
                k = 0;
                while k < first_candidate && !repeated {
                    let cand = self.candidates_.at(k);
                    let Some(function) = cand.function else {
                        k += 1;
                        continue;
                    };
                    if cand.from_template || function.member.get() {
                        k += 1;
                        continue;
                    }
                    let ty = function.base.r#type.get().must().canonical_type();
                    repeated = ty.param_count() == (count as u32).wrapping_add(u32::from(postfix));
                    let mut i = 0;
                    while i < count && repeated {
                        repeated = ptr::eq(ty.param_list()[i], parameters[i].must());
                        i += 1;
                    }
                    k += 1;
                }
                if repeated {
                    continue;
                }
                crate::compat::cpp_try!(self.add_builtin_candidate(operands, parameters, count));
            }
        }
        self.operand_options_.truncate(base);
        Ok(())
    }

    fn add_builtin_candidate(
        &self,
        operands: &[Option<Node<'a, Expr>>],
        parameters: [Option<&'a Type>; 2],
        count: usize,
    ) -> Result<(), AnalyzerFailure> {
        let first = self.sequences_.len() as u32;
        crate::compat::cpp_try!(
            self.sequences_
                .reserve_len(first.wrapping_add(count as u32) as usize)
        );
        let mut viable = true;
        let mut i = 0;
        while viable && i < count {
            let param = parameters[i].must();
            let mut draft = ConversionDraft::zeroed();
            viable = crate::compat::cpp_try!(self.implicit_sequence(
                operands[i].must(),
                param,
                &mut draft,
            ));
            if viable {
                draft.target = Some(param);
                crate::compat::cpp_try!(self.sequences_.push(draft));
            }
            i += 1;
        }
        if viable {
            crate::compat::cpp_try!(self.candidates_.push(Candidate {
                function: None,
                first,
                from_template: false,
                comparison: 0,
                incompatible_pointer: false,
            }));
        } else {
            self.sequences_.truncate(first as usize);
        }

        Ok(())
    }

    #[inline(never)]
    pub(super) fn overloaded_operator(
        &self,
        expr: Node<'a, Expr>,
        op: TokenKind,
        operands: &[Option<Node<'a, Expr>>],
        postfix: bool,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let mut overloadable = false;
        let mut class_operand = false;
        let mut braced = false;
        for &operand in operands {
            let operand = operand.must();
            if operand.kind == ExprKind::BracedInit {
                braced = true;
                continue;
            }
            let facts = operand.get().facts.get();
            if Self::NonstaticMemberName(facts) {
                return Ok(None);
            }
            let Some(facts) = facts else {
                continue;
            };
            let Some(ty) = facts.r#type.get() else {
                continue;
            };
            if facts.flags() & kOverloadSet != 0 {
                continue;
            }
            overloadable = overloadable || ClassOrEnumeration(ty);
            class_operand = class_operand || ty.unqualified_type().kind == TypeKind::Class;
        }
        if !overloadable {
            return Ok(None);
        }
        if self.cxx20_.get()
            && operands.len() == 2
            && super::token_kind_h::IsComparisonOperatorToken(op)
        {
            return self.overloaded_comparison(expr, op, operands, scope, class_operand);
        }
        let members_only =
            op == TokenKind::OP_ASS || op == TokenKind::OP_LSQUARE || op == TokenKind::OP_ARROW;
        let key = crate::compat::cpp_try!(self.operator_key(op)).must();
        crate::compat::cpp_try!(self.operator_candidates(key, operands, members_only, scope));
        if self.failed() {
            return Ok(None);
        }
        let count = operands.len();
        let converted_builtins = class_operand && !braced && ConvertedBuiltin(op, count as u32);
        if self.operator_set_.is_empty() && !converted_builtins {
            return Ok(None);
        }
        self.candidates_.clear();
        self.sequences_.clear();
        let set_len = self.operator_set_.len() as u64;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .resolutions
                .set(self.graph_.resolutions.get().wrapping_add(1));
            self.graph_
                .candidates
                .set(self.graph_.candidates.get().wrapping_add(set_len));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .resolutions
                .update(|mut counter| *counter.pre_increment());
            self.graph_
                .candidates
                .update(|mut counter| *counter.add_value(set_len));
        }
        let same_enumeration_list = crate::compat::cpp_try!(self.operator_function_candidates(
            op,
            operands,
            postfix,
            members_only,
            class_operand,
            0,
        ));
        if converted_builtins {
            crate::compat::cpp_try!(self.class_builtin_candidates(op, operands, postfix));
        }
        if self.candidates_.is_empty() {
            return Ok(None);
        }
        if !class_operand {
            let mut builtin_operands = [Operand {
                r#type: None,
                category: ValueCategory::PRValue,
                flags: 0,
            }; 2];
            builtin_operands[0] = Self::operand_of(operands[0].must().get().facts.get().must());
            // builtin_operator reads the right operand's facts past a typed
            // left one only.
            if count > 1 && builtin_operands[0].r#type.is_some() {
                builtin_operands[1] = Self::operand_of(operands[1].must().get().facts.get().must());
            }
            let (arity, parameters) = crate::compat::cpp_try!(self.builtin_operator(
                op,
                &builtin_operands[..count],
                postfix,
                same_enumeration_list,
            ));
            if arity as usize == count {
                let first = self.sequences_.len() as u32;
                crate::compat::cpp_try!(
                    self.sequences_
                        .reserve_len(first.wrapping_add(count as u32) as usize)
                );
                let mut viable = true;
                let mut i = 0;
                while viable && i < count {
                    let mut draft = ConversionDraft::zeroed();
                    viable = crate::compat::cpp_try!(self.implicit_sequence(
                        operands[i].must(),
                        parameters[i].must(),
                        &mut draft,
                    ));
                    if viable {
                        crate::compat::cpp_try!(self.sequences_.push(draft));
                    }
                    i += 1;
                }
                if viable {
                    crate::compat::cpp_try!(self.candidates_.push(Candidate {
                        function: None,
                        first,
                        from_template: false,
                        comparison: 0,
                        incompatible_pointer: false,
                    }));
                } else {
                    self.sequences_.truncate(first as usize);
                }
            }
        }
        let mut best = 0;
        let mut i = 1;
        while i < self.candidates_.len() {
            let current = self.candidates_.at(i);
            let chosen = self.candidates_.at(best);
            if crate::compat::cpp_try!(self.compare_candidates(
                &current,
                &chosen,
                count as u32,
                false,
            )) > 0
            {
                best = i;
            }
            i += 1;
        }
        i = 0;
        while i < self.candidates_.len() {
            if i != best {
                let chosen = self.candidates_.at(best);
                let current = self.candidates_.at(i);
                if crate::compat::cpp_try!(self.compare_candidates(
                    &chosen,
                    &current,
                    count as u32,
                    false,
                )) <= 0
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr.location,
                        Message::new(c"ambiguous overloaded operator"),
                        false,
                    ));
                    return Ok(None);
                }
            }
            i += 1;
        }
        let chosen = self.candidates_.at(best);
        if chosen.function.is_none() {
            let mut converters: [Option<ArenaNode<'a, FunctionEntity>>; 2] = [None; 2];
            for (i, converter_entry) in converters[..count].iter_mut().enumerate() {
                let sequence = self
                    .sequences_
                    .at(chosen.first.wrapping_add(i as u32) as usize);
                *converter_entry = if sequence.rank == ConversionRank::UserDefined {
                    sequence.constructor
                } else {
                    None
                };
            }
            for i in 0..count {
                if let Some(function) = converters[i]
                    && !function.constructor.get()
                {
                    crate::compat::cpp_try!(
                        self.convert_class_operand(operands[i].must(), function)
                    );
                }
            }
            return Ok(None);
        }
        self.selected_operator(expr, op, operands, &chosen, scope)
    }

    #[inline(never)]
    pub(super) fn selected_operator(
        &self,
        expr: Node<'a, Expr>,
        op: TokenKind,
        operands: &[Option<Node<'a, Expr>>],
        chosen: &Candidate<'a>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let selected = chosen.function.must();
        let selected_ref = selected.as_ref();
        crate::compat::cpp_try!(self.check_not_deleted(selected_ref, expr.location));
        if !crate::compat::cpp_try!(self.require_deduced(selected_ref, expr.location)) {
            return Ok(None);
        }
        let member = selected_ref.member.get() && !selected_ref.is_static.get();
        if member {
            let cls = ClassOfRef(
                operands[0]
                    .must()
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
            )
            .must();
            let key = crate::compat::cpp_try!(self.operator_key(op)).must();
            let members = crate::compat::cpp_try!(self.names_.qualified(
                cls.scope.get().must(),
                key,
                LookupFilter::Ordinary,
            ));
            crate::compat::cpp_try!(Self::check_function_access(
                self,
                Some(selected_ref),
                if members.found() {
                    members.functions.map(ArenaNode::as_ref)
                } else {
                    None
                },
                Some(cls),
                Some(cls),
                Some(scope.as_ref()),
                expr.location,
            ));
            if !crate::compat::cpp_try!(self.member_subobject(
                expr,
                selected.as_graph_ref().upcast(),
                cls,
                Some(cls),
                expr.location,
            )) {
                return Ok(None);
            }
        }
        crate::compat::cpp_try!(self.operator_conversions(operands, selected_ref, chosen, scope));
        if self.failed() {
            return Ok(None);
        }
        if let Some(identity) =
            crate::compat::cpp_try!(self.type_identity(expr, op, operands, Some(selected_ref),))
        {
            return Ok(Some(identity));
        }
        crate::compat::cpp_try!(self.odr_use_node(selected, true, None));
        if !selected_ref.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        let mut category = ValueCategory::PRValue;
        let result = Self::result_category(
            selected_ref
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must(),
            &mut category,
        );
        let facts = crate::compat::cpp_try!(self.new_facts_node(expr, Some(result), category));
        facts.set_link(|f| &f.entity, Some(selected.upcast()));
        facts.or_flags(kDirectCall | kOperatorCall);
        if member && selected_ref.is_virtual.get() {
            facts.or_flags(kVirtualCall);
        }
        if selected_ref.is_consteval().get() {
            crate::compat::cpp_try!(self.immediate_invocation(expr, selected_ref));
        }
        Ok(Some(facts.as_ref()))
    }

    #[inline(never)]
    pub(super) fn operator_function_candidates(
        &self,
        _op: TokenKind,
        operands: &[Option<Node<'a, Expr>>],
        postfix: bool,
        members_only: bool,
        class_operand: bool,
        rewriting: u8,
    ) -> Result<bool, AnalyzerFailure> {
        let count = operands.len();
        let left = operands[0]
            .must()
            .get()
            .facts
            .get()
            .and_then(|f| f.r#type.get());
        let right = if count > 1 {
            operands[1]
                .must()
                .get()
                .facts
                .get()
                .and_then(|f| f.r#type.get())
        } else {
            None
        };
        let mut same_enumeration_list = false;
        let end = self.operator_set_.len();
        for n in 0..end {
            let candidate = self.operator_set_.at(n);
            let cand_ref = candidate.as_ref();
            if self.cxx20_.get()
                && self
                    .body_field(|body| &body.function)
                    .flatten()
                    .is_some_and(|f| ptr::eq(cand_ref, f))
                && cand_ref.defaulted.get()
                && cand_ref.operator_token.get() != TokenKind::OP_EQ
                && cand_ref.operator_token.get() != TokenKind::OP_SPACESHIP
            {
                continue;
            }
            if IgnoredByOverloadResolution(cand_ref) {
                continue;
            }
            let member = cand_ref.member.get() && !cand_ref.is_static.get();
            let expected = (count as u32)
                .wrapping_sub(u32::from(member))
                .wrapping_add(u32::from(postfix));
            if !PossibleOperatorArity(cand_ref.base.r#type.get().must().canonical_type(), expected)
            {
                continue;
            }
            let mut function = candidate;
            if cand_ref.templated.get() {
                let call_args = if member { &operands[1..] } else { operands };
                let Some(deduced) = crate::compat::cpp_try!(self.deduce_for_call(
                    candidate,
                    super::function_templates_cpp::DeductionCalls::Nodes(call_args),
                    None,
                )) else {
                    continue;
                };
                function = deduced;
            }
            let func_ref = function.as_ref();
            let ty = func_ref.base.r#type.get().must().canonical_type();
            let parameters = ty.param_count();
            if parameters != expected || ty.variadic {
                continue;
            }
            let param_list = ty.param_list();
            if postfix && !IsIntType(param_list[parameters.wrapping_sub(1) as usize]) {
                continue;
            }
            if !class_operand {
                if left.is_none_or(|l| !EnumerationParameter(param_list[0], l))
                    && right.is_none_or(|r| !EnumerationParameter(param_list[1], r))
                {
                    continue;
                }
                if !cand_ref.templated.get()
                    && let Some(l) = left
                    && let Some(r) = right
                    && ptr::eq(param_list[0], l.unqualified_type())
                    && ptr::eq(param_list[1], r.unqualified_type())
                {
                    same_enumeration_list = true;
                }
            }
            let first = self.sequences_.len() as u32;
            crate::compat::cpp_try!(
                self.sequences_
                    .reserve_len(first.wrapping_add(count as u32) as usize)
            );
            let mut viable = true;
            let mut i = 0;
            while viable && i < count {
                let mut draft = ConversionDraft::zeroed();
                if i == 0 && member {
                    viable = crate::compat::cpp_try!(self.object_sequence(
                        DraftView::from_ref(operands[0].must().get().facts.get().must(),),
                        func_ref,
                        members_only,
                        &mut draft,
                    ));
                } else {
                    viable = crate::compat::cpp_try!(self.implicit_sequence(
                        operands[i].must(),
                        param_list[i - usize::from(member)],
                        &mut draft,
                    ));
                }
                if viable {
                    crate::compat::cpp_try!(self.sequences_.push(draft));
                }
                i += 1;
            }
            if !viable {
                self.sequences_.truncate(first as usize);
                continue;
            }
            crate::compat::cpp_try!(self.candidates_.push(Candidate {
                function: Some(function),
                first,
                from_template: cand_ref.templated.get(),
                comparison: rewriting,
                incompatible_pointer: false,
            }));
        }
        Ok(same_enumeration_list)
    }

    pub(super) fn operator_conversions(
        &self,
        operands: &[Option<Node<'a, Expr>>],
        selected: &'a FunctionEntity,
        chosen: &Candidate<'a>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let count = operands.len();
        let member = selected.member.get() && !selected.is_static.get();
        let scratch = self.argument_scratch_.len();
        for i in 0..count {
            let conversion = self
                .sequences_
                .at(chosen.first.wrapping_add(i as u32) as usize);
            crate::compat::cpp_try!(self.argument_scratch_.push(conversion));
        }
        for (i, operand_entry) in operands[..count].iter().enumerate() {
            let operand = operand_entry.must();
            let mut conversion = self.argument_scratch_.at(scratch + i);
            if let Some(list) = operand.downcast::<BracedInitList>() {
                let selected_ty = selected.base.r#type.get().must().canonical_type();
                crate::compat::cpp_try!(self.list_argument(
                    list,
                    selected_ty.param_list()[i - usize::from(member)],
                    scope,
                    operand.location,
                ));
                continue;
            }
            let operand_facts = operand.get().facts.get().must();
            if i == 0 && member {
                conversion = ConversionDraft::zeroed();
                crate::compat::cpp_try!(self.object_sequence(
                    DraftView::from_ref(operand_facts),
                    selected,
                    false,
                    &mut conversion,
                ));
            } else if operand_facts.flags() & kOverloadSet != 0 {
                self.expression_scope_.set(Some(scope));
                let selected_ty = selected.base.r#type.get().must().canonical_type();
                crate::compat::cpp_try!(self.convert_node(
                    operand,
                    selected_ty.param_list()[i - usize::from(member)],
                    false,
                    false,
                ));
                continue;
            }
            conversion.initialization = true;
            self.expression_scope_.set(Some(scope));
            if i != 0 || !member {
                crate::compat::cpp_try!(self.check_conversion_access(
                    DraftView::from_ref(operand_facts),
                    &conversion,
                    operand.location,
                    true,
                ));
            }
            crate::compat::cpp_try!(self.odr_use_constants(operand, Some(&conversion)));
            if let Some(ctor) = conversion.constructor {
                crate::compat::cpp_try!(self.apply_user_conversion(
                    DraftView::from_ref(operand_facts),
                    &mut conversion,
                    operand.location,
                ));
                if ctor.is_consteval().get() {
                    crate::compat::cpp_try!(self.check_immediate_conversion(operand, &conversion));
                }
            }
            if i != 0 || !member {
                crate::compat::cpp_try!(self.check_binding_temporary(
                    Some(operand_facts),
                    &conversion,
                    operand.location,
                ));
            } else {
                crate::compat::cpp_try!(
                    self.check_temporary_destruction(Some(operand_facts), operand.location)
                );
            }
            crate::compat::cpp_try!(self.record_conversion(operand_facts, &conversion));
            if i == 0 && member {
                continue;
            }
            let parameter = selected
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_list()[i - usize::from(member)];
            let cls = if parameter.is_reference() {
                None
            } else {
                ClassOfRef(parameter)
            };
            if let Some(cls) = cls {
                crate::compat::cpp_try!(self.check_destruction(
                    parameter,
                    scope.as_ref(),
                    operand.location,
                ));
                if crate::compat::cpp_try!(self.same_class_source(cls, operand)) {
                    self.expression_scope_.set(Some(scope));
                    crate::compat::cpp_try!(self.record_copy(
                        cls,
                        (parameter, operand),
                        operand.location,
                        false,
                        None,
                        true,
                    ));
                }
            }
        }
        self.argument_scratch_.truncate(scratch);
        Ok(())
    }

    pub(super) fn binary_operator(
        &self,
        expr: Node<'a, BinaryExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let operands = [expr.get().left.get(), expr.get().right.get()];
        self.overloaded_operator(expr.upcast(), expr.op, &operands, false, scope)
    }

    pub(super) fn unary_operator(
        &self,
        expr: Node<'a, UnaryExpr>,
        postfix: bool,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let operands = [expr.get().operand.get()];
        self.overloaded_operator(expr.upcast(), expr.op, &operands, postfix, scope)
    }
}

// Comparison semantics only sees operands, published types, lookup results
// and a private plan scoped to this analyzer. A new brand names each of the
// entry calls and does not escape with the published graph references.
pub(super) mod comparison_boundary {
    use crate::analysis_records_h::Candidate;
    use crate::analyzer_h::{Analyzer, AnalyzerFailure};
    use crate::ast_expressions_h::{BinaryExpr, Expr, ExprKind, IdExpr, UnaryExpr};
    use crate::ast_names_h::{Name, NameComponent, NameComponentKind};
    use crate::compat::arena_h::ArenaNode;
    use crate::compat::node::Must as _;
    use crate::compat::node::{DraftView, Node};
    use crate::compat::{BadAlloc, cpp_try};
    use crate::conversions_h::{ClassOfRef, IsFloating};
    use crate::entity_records_h::{ClassEntity, NamespaceEntity};
    use crate::expression_facts_h::{
        ConversionDraft, ConversionRank, ExprFacts, ThreeWayComparison, ValueCategory,
        kNullLiteral, kRewrittenComparison,
    };
    use crate::function_records_h::FunctionEntity;
    use crate::fundamental_type_h::FundamentalType;
    use crate::lookup_h::LookupFilter;
    use crate::semantic_graph_h::Scope;
    use crate::semantic_types_h::{Type, TypeKind};
    use crate::token_kind_h::TokenKind;
    use std::marker::PhantomData;
    use std::ptr;

    type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

    // `'g` is the arena/graph lifetime (`Analyzer<'g>`), `'r` is the borrow of `Analyzer`.
    pub(crate) struct ComparisonGraph<'g, 'r, 'id> {
        analyzer: &'r Analyzer<'g>,
        brand: Brand<'id>,
    }

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonScope<'g, 'id>(ArenaNode<'g, Scope>, Brand<'id>);

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonClass<'g, 'id>(&'g ClassEntity, Brand<'id>);

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonType<'g, 'id>(&'g Type, Brand<'id>);

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonPointer<'g, 'id>(Option<&'g Type>, Brand<'id>);

    pub(crate) struct ComparisonValueUse<'g, 'id>(Node<'g, Expr>, Brand<'id>);

    pub(crate) struct TypedComparisonValue<'g, 'id>(ComparisonExpr<'g, 'id>, &'g ExprFacts);

    impl<'g> TypedComparisonValue<'g, '_> {
        pub(crate) fn facts(&self) -> &'g ExprFacts {
            self.1
        }
    }

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonExpr<'g, 'id>(Node<'g, Expr>, Brand<'id>);

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonBinary<'g, 'id>(Node<'g, BinaryExpr>, Brand<'id>);

    pub(crate) struct ComparisonPlan<'g, 'id>(
        ArenaNode<'g, ThreeWayComparison>,
        [Option<Node<'g, Expr>>; 4],
        Brand<'id>,
        usize,
    );

    impl<'g> ComparisonClass<'g, '_> {
        pub(crate) fn result_type(&self) -> &'g Type {
            self.0.base.r#type.get().must()
        }
    }

    impl<'g> ComparisonType<'g, '_> {
        pub(crate) fn identity(self) -> &'g Type {
            self.0
        }

        pub(crate) fn record(self) -> &'g Type {
            self.0
        }
    }

    impl<'g, 'id> ComparisonPointer<'g, 'id> {
        pub(crate) fn object_pointer(self) -> Option<ComparisonType<'g, 'id>> {
            let ty = self.0?;
            let element = ty.pointee()?;
            (element.kind != TypeKind::Function).then_some(ComparisonType(ty, self.1))
        }
    }

    impl<'g> ComparisonExpr<'g, '_> {
        pub(crate) fn facts(self) -> &'g ExprFacts {
            self.0.get().facts.get().must()
        }
    }

    impl<'g, 'id> ComparisonBinary<'g, 'id> {
        pub(crate) fn left(self) -> ComparisonExpr<'g, 'id> {
            ComparisonExpr(self.0.get().left.get().must(), self.1)
        }

        pub(crate) fn right(self) -> ComparisonExpr<'g, 'id> {
            ComparisonExpr(self.0.get().right.get().must(), self.1)
        }

        pub(crate) fn location(self) -> u32 {
            self.0.base_.location
        }
    }

    impl<'g, 'id> ComparisonPlan<'g, 'id> {
        pub(crate) fn store(&mut self, index: usize, value: Option<ComparisonExpr<'g, 'id>>) {
            self.1[index] = value.map(|e| e.0);
        }
    }

    // Syntax is linked but may not yet have facts. In particular the overload
    // search can encounter a braced initializer among its input operands.
    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonSyntax<'g, 'id>(Node<'g, Expr>, Brand<'id>);

    impl ComparisonSyntax<'_, '_> {
        pub(crate) fn location(self) -> u32 {
            self.0.get().location
        }

        pub(crate) fn flag(self, flag: u32) {
            let facts = self.0.get().facts.get().must();
            facts.or_flags(flag);
        }
    }

    pub(crate) struct SyntheticComparison<'g, 'id>(Node<'g, BinaryExpr>, Brand<'id>);

    impl<'g, 'id> SyntheticComparison<'g, 'id> {
        pub(crate) fn syntax(&self) -> ComparisonSyntax<'g, 'id> {
            ComparisonSyntax(self.0.upcast(), self.1)
        }

        pub(crate) fn builtin_operands(&self) -> ComparisonBinary<'g, 'id> {
            let linked = self.0.get();
            assert!(
                linked
                    .left
                    .get()
                    .and_then(|node| node.get().facts.get())
                    .is_some()
            );
            assert!(
                linked
                    .right
                    .get()
                    .and_then(|node| node.get().facts.get())
                    .is_some()
            );
            ComparisonBinary(self.0, self.1)
        }
    }

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonArguments<'s, 'g, 'id>(&'s [Option<Node<'g, Expr>>], Brand<'id>);

    pub(crate) struct ComparisonPair<'g, 'id>([Option<Node<'g, Expr>>; 2], Brand<'id>);

    impl<'g, 'id> ComparisonArguments<'_, 'g, 'id> {
        pub(crate) fn ordered(self, reverse: bool) -> ComparisonPair<'g, 'id> {
            ComparisonPair(
                [self.0[usize::from(reverse)], self.0[usize::from(!reverse)]],
                self.1,
            )
        }
    }

    impl<'g, 'id> ComparisonPair<'g, 'id> {
        pub(crate) fn with_arguments<R>(
            &mut self,
            work: impl for<'s> FnOnce(ComparisonArguments<'s, 'g, 'id>) -> R,
        ) -> R {
            work(ComparisonArguments(&self.0, self.1))
        }
    }

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonSequences<'id>(usize, Brand<'id>);

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonCandidate<'id> {
        index: usize,
        first: usize,
        has_function: bool,
        comparison: u8,
        brand: Brand<'id>,
    }

    impl<'id> ComparisonCandidate<'id> {
        pub(crate) fn rewrite(self) -> u8 {
            self.comparison
        }

        pub(crate) fn has_function(self) -> bool {
            self.has_function
        }

        pub(crate) fn sequences(self) -> ComparisonSequences<'id> {
            ComparisonSequences(self.first, self.brand)
        }
    }

    #[derive(Clone, Copy)]
    pub(crate) struct ComparisonParameters<'g, 'id>([&'g Type; 2], Brand<'id>);

    pub(crate) struct ComparisonConverter<'g, 'id>(ArenaNode<'g, FunctionEntity>, Brand<'id>);

    impl ComparisonConverter<'_, '_> {
        pub(crate) fn is_constructor(&self) -> bool {
            self.0.constructor.get()
        }
    }

    impl<'g, 'r, 'id> ComparisonGraph<'g, 'r, 'id> {
        pub(crate) fn analyzer(&self) -> &'r Analyzer<'g> {
            self.analyzer
        }

        pub(crate) fn standard_namespace(
            &self,
        ) -> Result<Option<ComparisonScope<'g, 'id>>, AnalyzerFailure> {
            let space = cpp_try!(self.analyzer.names_.qualified(
                self.analyzer.graph_.global.get().must(),
                self.analyzer.std_key_.get().must(),
                LookupFilter::Namespace,
            ));
            Ok(space
                .binding
                .and_then(|binding| binding.as_ref().entity.get_as::<NamespaceEntity>())
                .and_then(|namespace| namespace.scope.handle())
                .map(|scope| ComparisonScope(self.analyzer.arena_.own_graph(scope), self.brand)))
        }

        pub(crate) fn category_member(
            &self,
            namespace: ComparisonScope<'g, 'id>,
            spelling: &[u8],
        ) -> Result<Option<ComparisonClass<'g, 'id>>, AnalyzerFailure> {
            let key = cpp_try!(self.analyzer.identifiers_.intern_bytes(spelling));
            let found = cpp_try!(self.analyzer.names_.qualified(
                namespace.0.as_ref(),
                key,
                LookupFilter::Elaborated,
            ));
            if let Some(binding) = found.binding
                && !found.ambiguous
            {
                Ok(binding
                    .as_ref()
                    .r#type
                    .get()
                    .and_then(ClassOfRef)
                    .map(|class| ComparisonClass(class, self.brand)))
            } else {
                Ok(None)
            }
        }

        pub(crate) fn complete_category(
            &self,
            category: ComparisonClass<'g, 'id>,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.require_complete(Some(category.0))
        }

        pub(crate) fn make_value_use(
            &self,
            category: ComparisonClass<'g, 'id>,
            spelling: &[u8],
            location: u32,
        ) -> Result<ComparisonValueUse<'g, 'id>, AnalyzerFailure> {
            let std_key = self.analyzer.std_key_.get();
            let cat_name = category.0.base.name.borrow();
            let value_key = cpp_try!(self.analyzer.identifiers_.intern_bytes(spelling));
            let mut arena = self.analyzer.arena_.as_discard_arena();
            let mut name = cpp_try!(arena.alloc_zeroed::<Name>());
            let mut parts = cpp_try!(
                self.analyzer
                    .arena_
                    .alloc_zeroed_draft_slice::<NameComponent>(3)
            );
            for part in parts.as_mut_slice() {
                part.update_tagged_head(
                    |c| &c.head,
                    |h| {
                        h.kind = NameComponentKind::Identifier;
                        h.location = location;
                    },
                );
            }
            parts.as_mut_slice()[0].set_tagged_a(|c| &c.head, std_key);
            parts.as_mut_slice()[1].set_tagged_a(|c| &c.head, cat_name);
            parts.as_mut_slice()[2].set_tagged_a(|c| &c.head, Some(value_key));
            let parts = parts.publish();
            name.set(|n| &n.location, location);
            name.set(|n| &n.global, true);
            name.set_list(|n| &n.components, parts);
            let name = name.publish_ref();
            let mut use_expr = cpp_try!(arena.alloc_zeroed::<IdExpr>());
            use_expr
                .sub_mut(|e| &e.base_)
                .set(|e| &e.kind, ExprKind::Id);
            use_expr
                .sub_mut(|e| &e.base_)
                .set(|e| &e.location, location);
            use_expr.set_ref(|e| &e.name, Some(name));
            Ok(ComparisonValueUse(
                use_expr.publish_derived().upcast(),
                self.brand,
            ))
        }

        pub(crate) fn type_value(
            &self,
            expr: ComparisonValueUse<'g, 'id>,
            scope: ComparisonScope<'g, 'id>,
        ) -> Result<Option<TypedComparisonValue<'g, 'id>>, AnalyzerFailure> {
            let ComparisonValueUse(node, brand) = expr;
            Ok(cpp_try!(self.analyzer.typed(Some(node), scope.0))
                .map(|facts| TypedComparisonValue(ComparisonExpr(node, brand), facts)))
        }

        pub(crate) fn potential_value_use(
            &self,
            value: TypedComparisonValue<'g, 'id>,
        ) -> Result<ComparisonExpr<'g, 'id>, AnalyzerFailure> {
            let TypedComparisonValue(expr, _) = value;
            cpp_try!(self.analyzer.potential_use(expr.0, None, false));
            Ok(expr)
        }

        pub(crate) fn decayed_operand(
            &self,
            operand: ComparisonExpr<'g, 'id>,
        ) -> Result<ComparisonType<'g, 'id>, BadAlloc> {
            let ty = cpp_try!(self.analyzer.decayed(operand.facts())).unqualified_type();
            Ok(ComparisonType(ty, self.brand))
        }

        pub(crate) fn arithmetic(
            &self,
            left: (ComparisonExpr<'g, 'id>, ComparisonType<'g, 'id>),
            right: (ComparisonExpr<'g, 'id>, ComparisonType<'g, 'id>),
        ) -> Result<Option<ComparisonType<'g, 'id>>, AnalyzerFailure> {
            let ty = cpp_try!(self.analyzer.usual_arithmetic(
                self.analyzer.field_promoted(left.0.facts(), left.1.0),
                self.analyzer.field_promoted(right.0.facts(), right.1.0),
            ));
            Ok(Some(ComparisonType(ty, self.brand)))
        }

        pub(crate) fn composite(
            &self,
            left: ComparisonExpr<'g, 'id>,
            right: ComparisonExpr<'g, 'id>,
        ) -> Result<ComparisonPointer<'g, 'id>, AnalyzerFailure> {
            let ty = cpp_try!(self.analyzer.composite_pointer_views(
                DraftView::from_ref(left.facts()),
                DraftView::from_ref(right.facts()),
                true,
            ));
            Ok(ComparisonPointer(ty, self.brand))
        }

        pub(crate) fn convert(
            &self,
            operand: ComparisonExpr<'g, 'id>,
            ty: ComparisonType<'g, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer.convert_operand(operand.0, ty.0).map(|_| ())
        }

        pub(crate) fn narrowing(
            &self,
            operand: ComparisonExpr<'g, 'id>,
            ty: ComparisonType<'g, 'id>,
            scope: ComparisonScope<'g, 'id>,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.check_narrowing(
                operand.0,
                operand.facts().conversion.borrow(),
                ty.0,
                scope.0,
            )
        }

        pub(crate) fn plan(
            &self,
            operand: ComparisonType<'g, 'id>,
        ) -> Result<ComparisonPlan<'g, 'id>, BadAlloc> {
            let plan = cpp_try!(
                self.analyzer
                    .arena_
                    .alloc_zeroed_node::<ThreeWayComparison>()
            );
            plan.set_link_ref(|p| &p.operand, Some(operand.0));
            Ok(ComparisonPlan(
                plan,
                [None; 4],
                self.brand,
                if IsFloating(operand.record()) { 4 } else { 3 },
            ))
        }

        pub(crate) fn publish(
            &self,
            syntax: ComparisonBinary<'g, 'id>,
            category: ComparisonClass<'g, 'id>,
            plan: ComparisonPlan<'g, 'id>,
        ) -> Result<Option<&'g ExprFacts>, AnalyzerFailure> {
            assert!(
                plan.1[..plan.3].iter().all(Option::is_some),
                "a published comparison requires all of its category values"
            );
            for (i, value) in plan.1.into_iter().enumerate() {
                plan.0.set_link_node(|p| &p.values[i], value);
            }
            let facts = cpp_try!(self.analyzer.new_facts_node(
                syntax.0.upcast(),
                Some(category.result_type()),
                ValueCategory::PRValue,
            ));
            facts.set_tagged_p1(|f| &f.data, Some(plan.0.as_ref()));
            Ok(Some(facts.as_ref()))
        }

        pub(crate) fn begin_overload_resolution(&self) {
            self.analyzer.candidates_.clear();
            self.analyzer.sequences_.clear();
            #[cfg(not(feature = "telemetry-off"))]
            {
                let counter = &self.analyzer.graph_.resolutions;
                counter.set(counter.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            self.analyzer
                .graph_
                .resolutions
                .update(|mut counter| *counter.pre_increment());
        }

        pub(crate) fn lookup_overloads(
            &self,
            token: TokenKind,
            arguments: ComparisonArguments<'_, 'g, 'id>,
            scope: ComparisonScope<'g, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            let key = cpp_try!(self.analyzer.operator_key(token)).must();
            self.analyzer
                .operator_candidates(key, arguments.0, false, scope.0)
        }

        pub(crate) fn record_overload_candidates(&self) {
            let analyzer = self.analyzer;
            #[cfg(not(feature = "telemetry-off"))]
            analyzer.graph_.candidates.set(
                analyzer
                    .graph_
                    .candidates
                    .get()
                    .wrapping_add(analyzer.operator_set_.len() as u64),
            );
            #[cfg(feature = "telemetry-off")]
            analyzer
                .graph_
                .candidates
                .update(|mut counter| *counter.add_value(analyzer.operator_set_.len() as u64));
        }

        pub(crate) fn overload_count(&self) -> usize {
            self.analyzer.candidates_.len()
        }

        pub(crate) fn function_overloads(
            &self,
            token: TokenKind,
            arguments: ComparisonArguments<'_, 'g, 'id>,
            class_operand: bool,
            kind: u8,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.operator_function_candidates(
                token,
                arguments.0,
                false,
                false,
                class_operand,
                kind,
            )
        }

        pub(crate) fn class_overloads(
            &self,
            token: TokenKind,
            arguments: ComparisonArguments<'_, 'g, 'id>,
        ) -> Result<(), AnalyzerFailure> {
            self.analyzer
                .class_builtin_candidates(token, arguments.0, false)
        }

        pub(crate) fn builtin_pair(
            &self,
            token: TokenKind,
            arguments: ComparisonArguments<'_, 'g, 'id>,
            same_enum: bool,
        ) -> Result<Option<ComparisonParameters<'g, 'id>>, AnalyzerFailure> {
            let operands = [
                Analyzer::operand_of(arguments.0[0].must().get().facts.get().must()),
                Analyzer::operand_of(arguments.0[1].must().get().facts.get().must()),
            ];
            let (count, parameters) = cpp_try!(
                self.analyzer
                    .builtin_operator(token, &operands, false, same_enum)
            );
            Ok((count == 2).then(|| {
                ComparisonParameters([parameters[0].must(), parameters[1].must()], self.brand)
            }))
        }

        pub(crate) fn reserve_pair(&self) -> Result<ComparisonSequences<'id>, BadAlloc> {
            let first = self.analyzer.sequences_.len();
            self.analyzer.sequences_.reserve_len(first + 2)?;
            Ok(ComparisonSequences(first, self.brand))
        }

        pub(crate) fn implicit_operand(
            &self,
            arguments: ComparisonArguments<'_, 'g, 'id>,
            parameters: ComparisonParameters<'g, 'id>,
            sequences: ComparisonSequences<'id>,
            index: usize,
        ) -> Result<bool, AnalyzerFailure> {
            let argument = arguments.0[index].must();
            let parameter = parameters.0[index];
            let slot = sequences.0 + index;
            assert!(
                slot == self.analyzer.sequences_.len(),
                "reserved conversion slot"
            );
            let mut draft = ConversionDraft::zeroed();
            let viable = self
                .analyzer
                .implicit_sequence(argument, parameter, &mut draft)?;
            if viable {
                crate::compat::cpp_try!(self.analyzer.sequences_.push(draft));
            }
            Ok(viable)
        }

        pub(crate) fn push_builtin_pair(
            &self,
            sequences: ComparisonSequences<'id>,
            kind: u8,
        ) -> Result<(), BadAlloc> {
            self.analyzer.candidates_.push(Candidate {
                function: None,
                first: sequences.0 as u32,
                from_template: false,
                comparison: kind,
                incompatible_pointer: false,
            })
        }

        pub(crate) fn discard_pair(&self, sequences: ComparisonSequences<'id>) {
            self.analyzer.sequences_.truncate(sequences.0);
        }

        pub(crate) fn mark_overload(&self, index: usize, kind: u8) {
            self.analyzer
                .candidates_
                .update_at(index, |candidate| candidate.comparison = kind);
        }

        pub(crate) fn swap_pair(&self, sequences: ComparisonSequences<'id>) {
            let a = self.analyzer.sequences_.at(sequences.0);
            let b = self.analyzer.sequences_.at(sequences.0 + 1);
            self.analyzer.sequences_.set_at(sequences.0, b);
            self.analyzer.sequences_.set_at(sequences.0 + 1, a);
        }

        pub(crate) fn overload_at(&self, index: usize) -> ComparisonCandidate<'id> {
            let cand = self.analyzer.candidates_.at(index);
            ComparisonCandidate {
                index,
                first: cand.first as usize,
                has_function: cand.function.is_some(),
                comparison: cand.comparison,
                brand: self.brand,
            }
        }

        pub(crate) fn rank_overloads(
            &self,
            left: ComparisonCandidate<'id>,
            right: ComparisonCandidate<'id>,
        ) -> Result<i32, AnalyzerFailure> {
            let left_cand = self.analyzer.candidates_.at(left.index);
            let right_cand = self.analyzer.candidates_.at(right.index);
            self.analyzer
                .compare_candidates(&left_cand, &right_cand, 2, false)
        }

        pub(crate) fn select_overload(
            &self,
            expr: ComparisonSyntax<'g, 'id>,
            token: TokenKind,
            arguments: ComparisonArguments<'_, 'g, 'id>,
            chosen: ComparisonCandidate<'id>,
            scope: ComparisonScope<'g, 'id>,
        ) -> Result<Option<&'g ExprFacts>, AnalyzerFailure> {
            assert!(chosen.has_function(), "function overload");
            let cand = self.analyzer.candidates_.at(chosen.index);
            self.analyzer
                .selected_operator(expr.0, token, arguments.0, &cand, scope.0)
        }

        pub(crate) fn builtin_converter(
            &self,
            chosen: ComparisonCandidate<'id>,
            index: usize,
        ) -> Option<ComparisonConverter<'g, 'id>> {
            let sequence = self.analyzer.sequences_.at(chosen.first + index);
            if sequence.rank == ConversionRank::UserDefined {
                sequence
                    .constructor
                    .map(|function| ComparisonConverter(function, self.brand))
            } else {
                None
            }
        }

        pub(crate) fn convert_builtin_operand(
            &self,
            arguments: ComparisonArguments<'_, 'g, 'id>,
            index: usize,
            converter: ComparisonConverter<'g, 'id>,
        ) -> Result<Option<&'g ExprFacts>, AnalyzerFailure> {
            Ok(Some(self.analyzer.convert_class_operand(
                arguments.0[index].must(),
                converter.0,
            )?))
        }

        pub(crate) fn synthetic_call(
            &self,
            arguments: ComparisonArguments<'_, 'g, 'id>,
            op: TokenKind,
            location: u32,
        ) -> Result<SyntheticComparison<'g, 'id>, AnalyzerFailure> {
            let mut node = cpp_try!(
                self.analyzer
                    .arena_
                    .as_discard_arena()
                    .alloc_zeroed::<BinaryExpr>()
            );
            node.sub_mut(|e| &e.base_)
                .set(|e| &e.kind, ExprKind::Binary);
            node.sub_mut(|e| &e.base_).set(|e| &e.location, location);
            node.set(|e| &e.op, op);
            node.set_child(|e| &e.left, arguments.0[0]);
            node.set_child(|e| &e.right, arguments.0[1]);
            Ok(SyntheticComparison(node.publish_derived(), self.brand))
        }

        pub(crate) fn returns_bool(&self, expr: ComparisonSyntax<'g, 'id>) -> bool {
            self.analyzer
                .types_
                .fundamental_ref(FundamentalType::Bool)
                .is_some_and(|bool_ty| {
                    ptr::eq(
                        expr.0
                            .get()
                            .facts
                            .get()
                            .must()
                            .r#type
                            .get()
                            .must()
                            .unqualified_type(),
                        bool_ty,
                    )
                })
        }

        pub(crate) fn negate_comparison(
            &self,
            call: ComparisonSyntax<'g, 'id>,
            location: u32,
        ) -> Result<ComparisonSyntax<'g, 'id>, AnalyzerFailure> {
            let mut node = cpp_try!(
                self.analyzer
                    .arena_
                    .as_discard_arena()
                    .alloc_zeroed::<UnaryExpr>()
            );
            node.sub_mut(|e| &e.base_).set(|e| &e.kind, ExprKind::Unary);
            node.sub_mut(|e| &e.base_).set(|e| &e.location, location);
            node.set(|e| &e.op, TokenKind::OP_LNOT);
            node.set_child(|e| &e.operand, Some(call.0));
            Ok(ComparisonSyntax(
                node.publish_derived().upcast(),
                self.brand,
            ))
        }

        pub(crate) fn compare_with_zero(
            &self,
            call: ComparisonSyntax<'g, 'id>,
            op: TokenKind,
            reversed: bool,
            location: u32,
        ) -> Result<ComparisonSyntax<'g, 'id>, AnalyzerFailure> {
            let mut node = cpp_try!(
                self.analyzer
                    .arena_
                    .as_discard_arena()
                    .alloc_zeroed::<BinaryExpr>()
            );
            node.sub_mut(|e| &e.base_)
                .set(|e| &e.kind, ExprKind::Binary);
            node.sub_mut(|e| &e.base_).set(|e| &e.location, location);
            node.set(|e| &e.op, op);
            let int = self
                .analyzer
                .types_
                .fundamental_ref(FundamentalType::Int)
                .must();
            let zero = cpp_try!(self.analyzer.implicit_constant(int, 0, location));
            ComparisonSyntax(zero, self.brand).flag(kNullLiteral);
            let (left, right) = if reversed {
                (zero, call.0)
            } else {
                (call.0, zero)
            };
            node.set_child(|e| &e.left, Some(left));
            node.set_child(|e| &e.right, Some(right));
            Ok(ComparisonSyntax(
                node.publish_derived().upcast(),
                self.brand,
            ))
        }

        pub(crate) fn publish_rewrite(
            &self,
            expr: ComparisonSyntax<'g, 'id>,
            replacement: ComparisonSyntax<'g, 'id>,
            scope: ComparisonScope<'g, 'id>,
        ) -> Result<Option<&'g ExprFacts>, AnalyzerFailure> {
            let Some(result) = cpp_try!(self.analyzer.typed(Some(replacement.0), scope.0)) else {
                return Ok(None);
            };
            let facts = cpp_try!(self.analyzer.new_facts_node(
                expr.0,
                result.r#type.get(),
                result.category(),
            ));
            facts.set_flags(kRewrittenComparison);
            facts.set_tagged_node(|f| &f.data, Some(replacement.0));
            Ok(Some(facts.as_ref()))
        }
    }

    impl<'a> Analyzer<'a> {
        fn with_comparison_graph<R>(
            &self,
            work: impl for<'id> FnOnce(ComparisonGraph<'a, '_, 'id>) -> R,
        ) -> R {
            work(ComparisonGraph {
                analyzer: self,
                brand: PhantomData,
            })
        }

        #[inline(never)]
        pub(crate) fn comparison_category(
            &self,
            category: u32,
            location: u32,
        ) -> Result<Option<&'a ClassEntity>, AnalyzerFailure> {
            self.with_comparison_graph(|graph| {
                Ok(cpp_try!(graph.find_category(category, location)).map(|category| category.0))
            })
        }

        #[inline(never)]
        pub(crate) fn comparison_value(
            &self,
            category: &'a ClassEntity,
            value: &[u8],
            scope: ArenaNode<'a, Scope>,
            location: u32,
        ) -> Result<Option<Node<'a, Expr>>, AnalyzerFailure> {
            self.with_comparison_graph(|graph| {
                let category = ComparisonClass(category, graph.brand);
                let scope = ComparisonScope(scope, graph.brand);
                Ok(
                    cpp_try!(graph.category_value(category, value, scope, location))
                        .map(|expr| expr.0),
                )
            })
        }

        #[inline(never)]
        pub(crate) fn three_way_comparison(
            &self,
            expr: Node<'a, BinaryExpr>,
            scope: ArenaNode<'a, Scope>,
        ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
            self.with_comparison_graph(|graph| {
                let syntax = ComparisonBinary(expr, graph.brand);
                graph.compare_three_way(syntax, ComparisonScope(scope, graph.brand))
            })
        }

        pub(crate) fn overloaded_comparison(
            &self,
            expr: Node<'a, Expr>,
            op: TokenKind,
            operands: &[Option<Node<'a, Expr>>],
            scope: ArenaNode<'a, Scope>,
            class_operand: bool,
        ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
            self.with_comparison_graph(|graph| {
                graph.resolve_comparison(
                    ComparisonSyntax(expr, graph.brand),
                    op,
                    ComparisonArguments(operands, graph.brand),
                    ComparisonScope(scope, graph.brand),
                    class_operand,
                )
            })
        }
    }
}
