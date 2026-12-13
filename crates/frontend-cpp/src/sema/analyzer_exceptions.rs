#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_exceptions.cpp.
//! Declaration registration, lazy noexcept, throw walks, redeclaration and
//! end-of-unit/template checks retain their original Analyzer owners.
use super::analyzer_h::Analyzer;
use super::ast_expressions_h::*;
use super::ast_names_h::{Name, NameComponentKind};
use super::ast_types_h::{
    DeclSpecKind, Declarator, DeclaratorSuffix, DeclaratorSuffixKind, FunctionQualifierKind, TypeId,
};
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, OptChild, RefNode};

// The exception-declaration owner admits the original rows and graph records.
// The mapped exception-set file keeps the demands and live queue walks.
pub(super) mod exception_set_owner {
    use super::super::analyzer_h::{Analyzer, AnalyzerFailure, ExceptionOverride};
    use super::super::ast_types_h::{FunctionQualifier, TypeId};
    use super::super::conversions_h::ConversionRules;
    use super::super::entity_records_h::{BaseClass, ClassEntity, DataMember};
    use super::super::function_records_h::FunctionEntity;
    use super::super::semantic_graph_h::{Scope, ScopeKind};
    use super::super::semantic_types_h::{Access, Type};
    use super::super::vtable_records_h::{VirtualBaseCount, VirtualBaseView};
    use crate::compat::arena_h::ArenaNode;
    use crate::compat::cpp_try;
    use crate::compat::node::Must as _;
    use crate::compat::node::{DraftVal, RefNode};
    use crate::compat::{BadAlloc, CppDefault};
    use std::marker::PhantomData;
    use std::mem::MaybeUninit;
    use std::ops::Deref;
    use std::ptr;

    type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

    #[repr(transparent)]
    pub(in super::super) struct Published<'call, 'id, T> {
        record: &'call T,
        brand: Brand<'id>,
    }

    impl<T> Copy for Published<'_, '_, T> {}
    impl<T> Clone for Published<'_, '_, T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<T> Deref for Published<'_, '_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.record
        }
    }
    impl<T> CppDefault for Published<'_, '_, T> {
        // A vacant exception list element is unwritten, as for the source pointer.
        fn cpp_default() -> MaybeUninit<Self> {
            MaybeUninit::uninit()
        }
    }
    impl<'call, 'id, T> Published<'call, 'id, T> {
        fn new(record: &'call T) -> Self {
            Self {
                record,
                brand: PhantomData,
            }
        }
        fn ptr(self) -> *const T {
            ptr::from_ref(self.record)
        }
        pub(in super::super) fn same(self, other: Self) -> bool {
            self.ptr() == other.ptr()
        }
    }

    pub(in super::super) type ExceptionType<'call, 'id> = Published<'call, 'id, Type>;
    pub(in super::super) type ExceptionClass<'call, 'id> = Published<'call, 'id, ClassEntity>;
    pub(in super::super) type ExceptionFunction<'call, 'id> = Published<'call, 'id, FunctionEntity>;

    impl<'call, 'id> ExceptionType<'call, 'id> {
        pub(in super::super) fn canonical(self) -> Self {
            Self::new(self.record.canonical_type())
        }

        pub(in super::super) fn unqualified(self) -> Self {
            Self::new(self.record.unqualified_type())
        }

        pub(in super::super) fn element(self) -> Self {
            Self::new(self.record.element_type().must())
        }

        pub(in super::super) fn parameter(self, index: usize) -> Self {
            Self::new(self.record.param_list()[index])
        }

        pub(in super::super) fn class(self) -> Option<ExceptionClass<'call, 'id>> {
            self.record
                .unqualified_type()
                .class_entity()
                .map(Published::new)
        }

        pub(in super::super) fn object_class(mut self) -> Option<ExceptionClass<'call, 'id>> {
            while let Some(element) = self.record.array_element() {
                self = Self::new(element);
            }
            self.class()
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct PublicEdge<'call, 'id> {
        parent: ExceptionClass<'call, 'id>,
        edge: Published<'call, 'id, BaseClass>,
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct PublicStep<'call, 'id> {
        parent: ExceptionClass<'call, 'id>,
        base: ExceptionClass<'call, 'id>,
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct PublicPath<'call, 'id> {
        base: ExceptionClass<'call, 'id>,
        derived: ExceptionClass<'call, 'id>,
    }

    impl<'call, 'id> PublicEdge<'call, 'id> {
        pub(in super::super) fn next(self) -> Option<Self> {
            self.edge.next().map(|edge| Self { edge, ..self })
        }

        pub(in super::super) fn public_step(self) -> Option<PublicStep<'call, 'id>> {
            (self.edge.access.get() == Access::Public).then(|| PublicStep {
                parent: self.parent,
                base: self.edge.class(),
            })
        }
    }

    impl<'call, 'id> PublicStep<'call, 'id> {
        pub(in super::super) fn class(self) -> ExceptionClass<'call, 'id> {
            self.base
        }

        pub(in super::super) fn direct(
            self,
            wanted: ExceptionClass<'call, 'id>,
        ) -> Option<PublicPath<'call, 'id>> {
            self.base.same(wanted).then_some(PublicPath {
                base: wanted,
                derived: self.parent,
            })
        }

        pub(in super::super) fn extend(
            self,
            path: PublicPath<'call, 'id>,
        ) -> PublicPath<'call, 'id> {
            assert!(self.base.same(path.derived), "path through this base");
            PublicPath {
                base: path.base,
                derived: self.parent,
            }
        }
    }

    impl<'call, 'id> ExceptionClass<'call, 'id> {
        pub(in super::super) fn public_edges(self) -> Option<PublicEdge<'call, 'id>> {
            self.bases().map(|edge| PublicEdge { parent: self, edge })
        }

        pub(in super::super) fn bases(self) -> Option<Published<'call, 'id, BaseClass>> {
            self.record.bases.get().map(Published::new)
        }

        pub(in super::super) fn members(self) -> Option<Published<'call, 'id, DataMember>> {
            self.record.members.get().map(Published::new)
        }

        pub(in super::super) fn destructor(self) -> Option<ExceptionFunction<'call, 'id>> {
            self.record.destructor.get().map(Published::new)
        }

        pub(in super::super) fn virtual_count(self) -> u32 {
            VirtualBaseCount(self.record)
        }

        pub(in super::super) fn virtual_destructor(
            self,
            index: usize,
        ) -> (bool, Option<ExceptionFunction<'call, 'id>>) {
            let base = &VirtualBaseView(self.record)[index];
            let destructor = base
                .base_record()
                .class()
                .destructor
                .get()
                .map(Published::new);
            (base.direct, destructor)
        }
    }

    impl<'call, 'id> Published<'call, 'id, BaseClass> {
        pub(in super::super) fn class(self) -> ExceptionClass<'call, 'id> {
            Published::new(self.record.class())
        }

        pub(in super::super) fn next(self) -> Option<Self> {
            self.record.next.get().map(Self::new)
        }
    }

    impl<'call, 'id> Published<'call, 'id, DataMember> {
        pub(in super::super) fn member_type(self) -> ExceptionType<'call, 'id> {
            Published::new(self.record.variable.get().must().r#type.get().must())
        }

        pub(in super::super) fn next(self) -> Option<Self> {
            self.record.next.get().map(Self::new)
        }
    }

    impl<'call, 'id> ExceptionFunction<'call, 'id> {
        pub(in super::super) fn owner_class(self) -> Option<ExceptionClass<'call, 'id>> {
            let owner = self.record.base.owner.get()?;
            if owner.kind != ScopeKind::Class {
                return None;
            }
            Some(Published::new(owner.entity.get_as::<ClassEntity>().must()))
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct ThrowWork<'call, 'id> {
        pub(in super::super) function: ExceptionFunction<'call, 'id>,
        qualifier: RefNode<'call, FunctionQualifier>,
        scope: ArenaNode<'call, Scope>,
    }

    impl ThrowWork<'_, '_> {
        pub(in super::super) fn written_count(self) -> u32 {
            self.qualifier.throw_types.len()
        }
    }

    #[derive(Clone, Copy)]
    pub(in super::super) struct OverrideWork<'call, 'id> {
        raw: ExceptionOverride<'call>,
        pub(in super::super) function: ExceptionFunction<'call, 'id>,
        pub(in super::super) found: ExceptionFunction<'call, 'id>,
    }

    impl OverrideWork<'_, '_> {
        pub(in super::super) fn location(self) -> u32 {
            self.raw.location
        }
    }

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub(in super::super) struct Query<'call, 'borrow, 'id> {
        analyzer: &'borrow Analyzer<'call>,
        brand: Brand<'id>,
    }

    #[inline(always)]
    fn enter<'call, 'borrow, R>(
        analyzer: &'borrow Analyzer<'call>,
        run: impl for<'id> FnOnce(Query<'call, 'borrow, 'id>) -> R,
    ) -> R {
        run(Query {
            analyzer,
            brand: PhantomData,
        })
    }

    impl<'call, 'borrow, 'id> Query<'call, 'borrow, 'id> {
        pub(in super::super) fn analyzer(&self) -> &'borrow Analyzer<'call> {
            self.analyzer
        }

        pub(in super::super) fn require_complete(
            &self,
            class: ExceptionClass<'call, 'id>,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.require_complete(Some(class.record))
        }

        pub(in super::super) fn is_base_of(
            &self,
            base: ExceptionClass<'call, 'id>,
            derived: ExceptionClass<'call, 'id>,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer
                .conversions()
                .is_base_of(Some(base.record), Some(derived.record))
        }

        pub(in super::super) fn base_path(
            &self,
            path: PublicPath<'call, 'id>,
        ) -> Result<u32, AnalyzerFailure> {
            self.analyzer
                .base_path_facts(path.base.record, path.derived.record, 0)
        }

        pub(in super::super) fn qualification_convertible(
            &self,
            exception: ExceptionType<'call, 'id>,
            target: ExceptionType<'call, 'id>,
        ) -> bool {
            ConversionRules::<AnalyzerFailure>::qualification_convertible(&exception, &target)
        }

        pub(in super::super) fn read_throw(
            &self,
            work: ThrowWork<'call, 'id>,
            index: u32,
        ) -> Result<(RefNode<'call, TypeId>, Option<ExceptionType<'call, 'id>>), AnalyzerFailure>
        {
            let written = work
                .qualifier
                .get()
                .throw_types
                .get(index)
                .must()
                .get()
                .must();
            let typed = cpp_try!(self.analyzer.type_id(written.get(), work.scope));
            Ok((written, typed.map(Published::new)))
        }

        pub(in super::super) fn adjust(
            &self,
            ty: ExceptionType<'call, 'id>,
        ) -> Result<ExceptionType<'call, 'id>, BadAlloc> {
            let ty = Analyzer::AdjustedThrowType(self.analyzer.types_, ty.record)?;
            Ok(Published::new(ty))
        }

        pub(in super::super) fn publish(
            &self,
            function: ExceptionFunction<'call, 'id>,
            types: &[ExceptionType<'call, 'id>],
        ) -> Result<(), BadAlloc> {
            // `arena_.allocate_array<const Type*>(list.size())`: one element is
            // requested for an empty list (`throw()`) as well.
            let stored: &'call [&'call Type] = self
                .analyzer
                .arena_
                .alloc_draft_slice_with(types.len(), |i| DraftVal::new(types[i].record))?
                .publish_slice();
            self.analyzer
                .graph_
                .set_throw_specification_types(&function.record.base, stored)
        }

        pub(in super::super) fn pending_throw(&self, index: usize) -> ThrowWork<'call, 'id> {
            let pending = self.analyzer.pending_throws_.at(index);
            ThrowWork {
                function: Published::new(pending.function.as_ref()),
                qualifier: pending.qualifier,
                scope: pending.scope,
            }
        }

        pub(in super::super) fn pending_override(&self, index: usize) -> OverrideWork<'call, 'id> {
            let raw = self.analyzer.exception_overrides_.at(index);
            OverrideWork {
                raw,
                function: Published::new(raw.function),
                found: Published::new(raw.found),
            }
        }

        pub(in super::super) fn keep_override(&self, index: usize, work: OverrideWork<'call, 'id>) {
            self.analyzer.exception_overrides_.set_at(index, work.raw);
        }

        pub(in super::super) fn register_override(
            &self,
            function: ExceptionFunction<'call, 'id>,
            found: ExceptionFunction<'call, 'id>,
            location: u32,
        ) -> Result<(), BadAlloc> {
            self.analyzer.exception_overrides_.push(ExceptionOverride {
                function: function.record,
                found: found.record,
                location,
            })
        }

        pub(in super::super) fn nothrow(
            &self,
            function: ExceptionFunction<'call, 'id>,
        ) -> Result<bool, AnalyzerFailure> {
            self.analyzer.function_nothrow(function.record)
        }

        pub(in super::super) fn declared_types(
            &self,
            function: ExceptionFunction<'call, 'id>,
        ) -> Option<impl Iterator<Item = ExceptionType<'call, 'id>> + use<'call, 'id>> {
            let types = self
                .analyzer
                .graph_
                .throw_specification_types(&function.record.base)?;
            Some(types.iter().copied().map(Published::new))
        }
    }

    impl<'a> Analyzer<'a> {
        pub(in super::super) fn check_complete_throw_type(
            &self,
            ty: &'a Type,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            enter(self, |query| {
                query.check_complete_throw_type(Published::new(ty), location)
            })
        }

        #[inline(always)]
        pub(in super::super) fn resolve_throw_specification(
            &self,
            function: ArenaNode<'a, FunctionEntity>,
            qualifier: RefNode<'a, FunctionQualifier>,
            scope: ArenaNode<'a, Scope>,
        ) -> Result<(), AnalyzerFailure> {
            enter(self, |query| {
                let work = ThrowWork {
                    function: Published::new(function.as_ref()),
                    qualifier,
                    scope,
                };
                query.resolve_throw_specification(work)
            })
        }

        #[inline(always)]
        pub(in super::super) fn finish_class_exceptions(
            &self,
            first_throw: usize,
            first_override: usize,
        ) -> Result<(), AnalyzerFailure> {
            enter(self, |query| {
                query.finish_class_exceptions(first_throw, first_override)
            })
        }

        #[inline(always)]
        pub(in super::super) fn check_exception_overrides(
            &self,
            first: usize,
            final_: bool,
        ) -> Result<(), AnalyzerFailure> {
            enter(self, |query| query.check_exception_overrides(first, final_))
        }

        pub(in super::super) fn note_exception_override(
            &self,
            function: &'a FunctionEntity,
            found: &'a FunctionEntity,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            enter(self, |query| {
                query.note_exception_override(
                    Published::new(function),
                    Published::new(found),
                    location,
                )
            })
        }
    }
}

/// The expression inside any parentheses.
pub(super) fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

const K_OWN_NAMES_MAX: usize = 32;

pub(super) struct OwnNames<'a> {
    pub(super) names: [Option<&'a Identifier>; K_OWN_NAMES_MAX],
    pub(super) count: u32,
}
impl<'a> OwnNames<'a> {
    pub(super) const kMaximum: u32 = K_OWN_NAMES_MAX as u32;

    pub(super) fn new() -> Self {
        Self {
            names: [None; K_OWN_NAMES_MAX],
            count: 0,
        }
    }

    pub(super) fn push(&mut self, name: Option<&'a Identifier>) {
        if self.count < Self::kMaximum {
            self.names[self.count as usize] = name;
            self.count = self.count.wrapping_add(1);
        }
    }

    pub(super) fn has(&self, name: Option<&Identifier>) -> bool {
        let target = name.map_or(std::ptr::null(), std::ptr::from_ref);
        for &slot in &self.names[..self.count as usize] {
            if slot.map_or(std::ptr::null(), std::ptr::from_ref) == target {
                return true;
            }
        }
        false
    }
}

pub(super) fn NameNamesOwn(name: Option<&Name>, own: &OwnNames<'_>, depth: u32) -> bool {
    let Some(name) = name else {
        return false;
    };
    for (i, component) in name.components.as_slice().iter().enumerate() {
        if component.kind == NameComponentKind::Identifier
            && i == 0
            && !name.global
            && own.has(component.identifier())
        {
            return true;
        }
        if component.kind == NameComponentKind::Decltype
            && ExprNamesOwn(component.decltype_operand(), own, depth.wrapping_add(1))
        {
            return true;
        }
        for argument in component.arguments.as_slice() {
            if let Some(expr) = argument.expression.get()
                && ExprNamesOwn(Some(expr), own, depth.wrapping_add(1))
            {
                return true;
            }
            if let Some(ty) = argument.r#type.get() {
                for specifier in ty.get().specifiers.as_slice() {
                    if (specifier.kind == DeclSpecKind::Name
                        && NameNamesOwn(
                            specifier.name().map(RefNode::get),
                            own,
                            depth.wrapping_add(1),
                        ))
                        || (specifier.kind == DeclSpecKind::Decltype
                            && ExprNamesOwn(specifier.operand(), own, depth.wrapping_add(1)))
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub(super) fn TypeNamesOwn(r#type: Option<&TypeId>, own: &OwnNames<'_>, depth: u32) -> bool {
    let Some(r#type) = r#type else {
        return false;
    };
    for specifier in r#type.specifiers.as_slice() {
        if (specifier.kind == DeclSpecKind::Name
            && NameNamesOwn(
                specifier.name().map(RefNode::get),
                own,
                depth.wrapping_add(1),
            ))
            || (specifier.kind == DeclSpecKind::Decltype
                && ExprNamesOwn(specifier.operand(), own, depth.wrapping_add(1)))
        {
            return true;
        }
    }
    false
}

pub(super) fn ExprNamesOwn(expr: Option<Node<'_, Expr>>, own: &OwnNames<'_>, depth: u32) -> bool {
    let Some(expr) = expr else {
        return false;
    };
    if depth > 64 {
        return false;
    }
    match expr.kind {
        ExprKind::Id => NameNamesOwn(
            expr.cast::<IdExpr>().get().name.get().map(RefNode::get),
            own,
            depth,
        ),
        ExprKind::Paren => ExprNamesOwn(
            Some(expr.cast::<ParenExpr>().get().inner.get()),
            own,
            depth.wrapping_add(1),
        ),
        ExprKind::Binary | ExprKind::Assign => {
            let binary = expr.cast::<BinaryExpr>().get();
            ExprNamesOwn(binary.left.get(), own, depth.wrapping_add(1))
                || ExprNamesOwn(binary.right.get(), own, depth.wrapping_add(1))
        }
        ExprKind::Unary | ExprKind::Postfix => ExprNamesOwn(
            expr.cast::<UnaryExpr>().get().operand.get(),
            own,
            depth.wrapping_add(1),
        ),
        ExprKind::Conditional => {
            let choice = expr.cast::<ConditionalExpr>().get();
            ExprNamesOwn(choice.condition.get(), own, depth.wrapping_add(1))
                || ExprNamesOwn(choice.then_expr.get(), own, depth.wrapping_add(1))
                || ExprNamesOwn(choice.else_expr.get(), own, depth.wrapping_add(1))
        }
        ExprKind::Call => {
            let call = expr.cast::<CallExpr>().get();
            if ExprNamesOwn(call.callee.node(), own, depth.wrapping_add(1)) {
                return true;
            }
            for arg in call.arguments.as_slice() {
                if ExprNamesOwn(arg.get(), own, depth.wrapping_add(1)) {
                    return true;
                }
            }
            false
        }
        ExprKind::Member => ExprNamesOwn(
            expr.cast::<MemberExpr>().get().base.node(),
            own,
            depth.wrapping_add(1),
        ),
        ExprKind::Subscript => {
            let sub = expr.cast::<SubscriptExpr>().get();
            ExprNamesOwn(sub.base.get(), own, depth.wrapping_add(1))
                || ExprNamesOwn(sub.index.get(), own, depth.wrapping_add(1))
        }
        ExprKind::Cast => {
            let cast = expr.cast::<CastExpr>().get();
            TypeNamesOwn(cast.r#type.get().map(RefNode::get), own, depth)
                || ExprNamesOwn(cast.operand.get(), own, depth.wrapping_add(1))
        }
        ExprKind::Sizeof => {
            let sz = expr.cast::<SizeofExpr>().get();
            TypeNamesOwn(sz.r#type.get().map(RefNode::get), own, depth)
                || ExprNamesOwn(sz.operand.get(), own, depth.wrapping_add(1))
        }
        ExprKind::SizeofPack => own.has(expr.cast::<SizeofPackExpr>().get().pack.get()),
        ExprKind::TypeTrait => {
            let tr = expr.cast::<TypeTraitExpr>().get();
            TypeNamesOwn(tr.r#type.get().map(RefNode::get), own, depth)
                || ExprNamesOwn(tr.operand.get(), own, depth.wrapping_add(1))
        }
        ExprKind::FunctionalCast => {
            let cast = expr.cast::<FunctionalCastExpr>().get();
            for specifier in cast.r#type.as_slice() {
                if specifier.kind == DeclSpecKind::Name
                    && NameNamesOwn(
                        specifier.name().map(RefNode::get),
                        own,
                        depth.wrapping_add(1),
                    )
                {
                    return true;
                }
            }
            if let Some(braced) = cast.braced.get() {
                return ExprNamesOwn(Some(braced.upcast()), own, depth.wrapping_add(1));
            }
            for arg in cast.arguments.as_slice() {
                if ExprNamesOwn(arg.get(), own, depth.wrapping_add(1)) {
                    return true;
                }
            }
            false
        }
        ExprKind::BracedInit => {
            for elem in expr.cast::<BracedInitList>().get().elements.as_slice() {
                if ExprNamesOwn(elem.get(), own, depth.wrapping_add(1)) {
                    return true;
                }
            }
            false
        }
        ExprKind::PackExpansion => ExprNamesOwn(
            expr.cast::<PackExpansionExpr>().get().pattern.get(),
            own,
            depth.wrapping_add(1),
        ),
        ExprKind::BuiltinTrait => {
            for ty in expr.cast::<BuiltinTraitExpr>().get().types.as_slice() {
                if TypeNamesOwn(ty.get().map(RefNode::get), own, depth) {
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

pub(super) fn NoexceptOperand<'s>(suffix: Option<&'s DeclaratorSuffix>) -> Option<Node<'s, Expr>> {
    let suffix = suffix?;
    for qualifier in suffix.qualifiers.as_slice() {
        if qualifier.kind != FunctionQualifierKind::Noexcept || !qualifier.has_operand {
            continue;
        }
        let Some(raw) = qualifier.noexcept_operand.get() else {
            continue;
        };
        let operand = WithoutParentheses(raw);
        if operand
            .downcast::<KeywordLiteralExpr>()
            .is_some_and(|literal| literal.keyword == TokenKind::KW_TRUE)
        {
            return None;
        }
        return Some(raw);
    }
    None
}

impl<'a> Analyzer<'a> {
    pub(super) fn NonThrowingSpecification(suffix: Option<&DeclaratorSuffix>) -> bool {
        let Some(suffix) = suffix else {
            return false;
        };
        for qualifier in suffix.qualifiers.as_slice() {
            if qualifier.kind == FunctionQualifierKind::Throw && qualifier.throw_types.empty() {
                return true;
            }
            if qualifier.kind != FunctionQualifierKind::Noexcept {
                continue;
            }
            let operand = if qualifier.has_operand {
                qualifier.noexcept_operand.get().map(WithoutParentheses)
            } else {
                None
            };
            if operand.is_none_or(|operand| {
                operand
                    .downcast::<KeywordLiteralExpr>()
                    .is_some_and(|literal| literal.keyword == TokenKind::KW_TRUE)
            }) {
                return true;
            }
        }
        false
    }

    #[inline(never)]
    pub(super) fn function_exception_type(
        &self,
        suffix: &'a DeclaratorSuffix,
        scope: ArenaNode<'a, Scope>,
        parameters: &[&'a Type],
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let boolean = self.types_.fundamental_ref(FundamentalType::Bool).must();
        if Self::NonThrowingSpecification(Some(suffix)) {
            return Ok(Some(crate::compat::cpp_try!(self.types_.value(boolean, 1))));
        }
        let Some(operand) = NoexceptOperand(Some(suffix)) else {
            return Ok(None);
        };
        let prototype = crate::compat::cpp_try!(self.prototype_scope(
            suffix.parameters.get().must().get(),
            parameters,
            scope,
        ));
        if self.template_depth_.get() != 0
            && crate::compat::cpp_try!(self.instantiation_dependent(
                Some(operand),
                prototype.as_ref(),
                false,
            ))
        {
            return self.dependent_expression(
                operand,
                prototype,
                true,
                (Some(boolean), false),
                None,
                false,
            );
        }
        if crate::compat::cpp_try!(self.noexcept_value(None, operand, prototype)) {
            Ok(Some(crate::compat::cpp_try!(self.types_.value(boolean, 1))))
        } else {
            Ok(None)
        }
    }

    pub(super) fn HasExceptionSpecification(suffix: Option<&DeclaratorSuffix>) -> bool {
        let Some(suffix) = suffix else {
            return false;
        };
        for qualifier in suffix.qualifiers.as_slice() {
            if qualifier.kind == FunctionQualifierKind::Throw
                || qualifier.kind == FunctionQualifierKind::Noexcept
            {
                return true;
            }
        }
        false
    }

    pub(super) fn DeclaratorSpecifiesExceptions(mut declarator: Option<&Declarator>) -> bool {
        while let Some(d) = declarator {
            for suffix in d.suffixes.as_slice() {
                if suffix.kind == DeclaratorSuffixKind::Function
                    && Self::HasExceptionSpecification(Some(suffix))
                {
                    return true;
                }
            }
            declarator = d.nested.get().map(RefNode::get);
        }
        false
    }
}

use super::semantic_types_h::{Type, TypeKind};
use super::type_table_h::TypeTable;
use crate::compat::BadAlloc;
impl<'a> Analyzer<'a> {
    pub(super) fn AdjustedThrowType<'g>(
        types: &TypeTable<'g>,
        r#type: &'g Type,
    ) -> Result<&'g Type, BadAlloc> {
        if r#type.kind == TypeKind::Array {
            return types.pointer(r#type.element_type().must());
        }
        if r#type.kind == TypeKind::Function {
            return types.pointer(r#type);
        }
        Ok(if r#type.is_reference() {
            r#type
        } else {
            r#type.unqualified_type()
        })
    }
}

use super::analysis_records_h::{BodyContext, QualifiedNameFrame};
use super::analyzer_h::{
    AnalyzerFailure, Message, OptExprNode, PendingExceptionComparison, PendingNoexcept,
    PendingThrow,
};
use super::ast_clone_h::{CloneFailureKind, SyntaxCloner};
use super::ast_types_h::{FunctionQualifier, Initializer, InitializerKind, ParameterClause};
use super::conversions_h::{ClassOfRef, IsIntegralOrUnscopedEnum};
use super::declaration_records_h::DeclaratorInfo;
use super::entity_records_h::{
    ClassEntity, ConstantState, Entity, EntityKind, EnumeratorEntity, VariableEntity,
};
use super::expression_facts_h::*;
use super::function_records_h::{
    AllocationRole, BuiltinFunction, FunctionEntity, Intrinsic, arguments_slice, head_ref,
    pattern_ref,
};
use super::gnu_builtins_h::GnuTrait;
use super::instantiation_context_h::ScratchContext;
use super::lookup_h::{LookupFilter, NameLookup};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Constant, kConst, kVolatile};
use super::small_list_h::SmallList;
use super::template_packs_h::FrameExpander;
use crate::compat::arena_h::InArena;
use crate::compat::arena_slice::refs_as_opt_refs;
use crate::compat::derived::GraphRef;
use std::ptr;

impl<'a> Analyzer<'a> {
    #[cold]
    #[inline(never)]
    fn update_function_exception_type(
        &self,
        function: InArena<'a, FunctionEntity>,
        ty: &'a Type,
        nonthrowing: bool,
    ) -> Result<(), BadAlloc> {
        let exception = if nonthrowing {
            let boolean = self.types_.fundamental_ref(FundamentalType::Bool).must();
            Some(crate::compat::cpp_try!(self.types_.value(boolean, 1)))
        } else {
            None
        };
        let updated = crate::compat::cpp_try!(self.types_.function_with_exception(
            ty.element_type().must(),
            ty.param_list(),
            ty.variadic,
            ty.function_cv,
            ty.r#ref,
            exception,
        ));
        function.set_link_ref(|f| &f.base.r#type, Some(updated));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn record_function_exception_type(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
    ) -> Result<bool, BadAlloc> {
        let record = function.as_ref();
        if !self.cxx17_.get() || record.templated.get() {
            return Ok(record.nothrow.get());
        }
        let specified = record.exception_spec.get()
            || record.implicit.get()
            || record.defaulted.get()
            || record.destructor.get()
            || matches!(
                record.allocation.get(),
                AllocationRole::Delete | AllocationRole::DeleteArray
            );
        let nonthrowing = specified && record.nothrow.get();
        let ty = record.base.r#type.get().must();
        if ty.is_nothrow_function() != nonthrowing {
            crate::compat::cpp_try!(self.update_function_exception_type(
                function.as_in_arena(),
                ty,
                nonthrowing,
            ));
        }
        Ok(record.nothrow.get())
    }

    fn record_function_exception_type_ref(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<bool, BadAlloc> {
        if !self.cxx17_.get() || function.templated.get() {
            return Ok(function.nothrow.get());
        }
        let specified = function.exception_spec.get()
            || function.implicit.get()
            || function.defaulted.get()
            || function.destructor.get()
            || matches!(
                function.allocation.get(),
                AllocationRole::Delete | AllocationRole::DeleteArray
            );
        let nonthrowing = specified && function.nothrow.get();
        let ty = function.base.r#type.get().must();
        if ty.is_nothrow_function() != nonthrowing {
            crate::compat::cpp_try!(self.update_function_exception_type(
                self.arena_.own_ref(function),
                ty,
                nonthrowing,
            ));
        }
        Ok(function.nothrow.get())
    }

    #[inline(never)]
    pub(super) fn function_nothrow(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<bool, AnalyzerFailure> {
        if !self.contextual_exception_comparisons_.is_empty() && pattern_ref(function).is_some() {
            crate::compat::cpp_try!(self.check_contextual_exception_comparisons(function));
        }
        if !function.noexcept_pending.get()
            || function.templated.get()
            || Self::TemplatedClassScope(function.base.owner.get())
        {
            return Ok(crate::compat::cpp_try!(
                self.record_function_exception_type_ref(function)
            ));
        }
        function.noexcept_pending.set(false);
        if function.inherited.get().is_some() && function.constructor.get() {
            function
                .nothrow
                .set(crate::compat::cpp_try!(self.plan_nothrow(function)));
            return Ok(crate::compat::cpp_try!(
                self.record_function_exception_type_ref(function)
            ));
        }
        let primary = function.primary.get();
        let mut index = self.noexcept_index_.find(ptr::from_ref(function).cast());
        if index == PointerMap::kMissing
            && let Some(primary) = primary
        {
            index = self.noexcept_index_.find(ptr::from_ref(primary).cast());
        }
        if index == PointerMap::kMissing {
            return Ok(crate::compat::cpp_try!(
                self.record_function_exception_type_ref(function)
            ));
        }
        let pending = self.noexcepts_.at(index as usize);
        let mut operand = Some(pending.operand);
        let mut scope = pending.scope;
        if let Some(primary) = primary
            && !primary.template_parameters.is_null()
            && let Some(head_record) = head_ref(primary)
        {
            let (head, head_parent) = if scope.kind == ScopeKind::TemplateParameters {
                (scope, scope.get_same_link(|s| &s.parent).must())
            } else {
                let primary_node = if ptr::eq(pending.function.as_ref(), primary) {
                    pending.function
                } else {
                    pending.function.get_same_link(|f| &f.primary).must()
                };
                let tp = primary_node
                    .get_same_link(|f| &f.template_parameters)
                    .must();
                (tp, tp.get_same_link(|s| &s.parent).must())
            };
            let arg_count = head_record.parameter_count() as usize;
            let args_slice = refs_as_opt_refs(&arguments_slice(function)[..arg_count]);
            scope = crate::compat::cpp_try!(self.instantiation_frame(
                head,
                args_slice,
                head_parent,
                None,
                None,
            ));
            let mut expander =
                crate::compat::cpp_try!(FrameExpander::new(self, Some(scope.as_ref())));
            let has_packs = !expander.packs_.is_empty();
            let mut cloner =
                SyntaxCloner::new(self.arena_.as_discard_arena(), true, expander.get());
            let parameters = self.noexcepts_.at(index as usize).parameters;
            let copy = if parameters.is_some() && has_packs {
                crate::compat::cpp_try!(cloner.parameter_clause(parameters).map_err(|e| {
                    match e.into_kind() {
                        CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                        CloneFailureKind::Expansion(e) => e,
                    }
                }))
            } else {
                parameters
            };
            operand = crate::compat::cpp_try!(cloner.expr(operand).map_err(|e| {
                match e.into_kind() {
                    CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                    CloneFailureKind::Expansion(e) => e,
                }
            }));
            let fn_ty = function.base.r#type.get().must();
            if let Some(copy) = copy
                && copy.get().parameters.len() == fn_ty.param_count()
            {
                let parameters = parameters.must();
                let packs = crate::compat::cpp_try!(self.function_pack_scope(
                    scope,
                    parameters.get(),
                    cloner.parameter_packs().as_slice(),
                    fn_ty,
                ));
                scope = crate::compat::cpp_try!(self.prototype_scope(
                    copy.get(),
                    fn_ty.param_list(),
                    packs,
                ));
                self.prototype_dependence(
                    scope.as_ref(),
                    primary.base.r#type.get().must(),
                    parameters.get(),
                    cloner.parameter_packs().as_slice(),
                );
            }
        } else if let Some(pattern) = pattern_ref(function) {
            let parameters = self.noexcepts_.at(index as usize).parameters;
            let source = pattern.base.r#type.get().must().canonical_type();
            if let Some(parameters) = parameters
                && parameters.get().parameters.len() == source.param_count()
                && source.param_count() == function.base.r#type.get().must().param_count()
            {
                let mut expanded = false;
                for &param in source.param_list() {
                    expanded = expanded || param.kind == TypeKind::Expansion;
                }
                if !expanded {
                    self.prototype_dependence(scope.as_ref(), source, parameters.get(), &[]);
                }
            }
        }
        let limit = self.names_.limit();
        let lexical = self.lexical_limit_.get();
        let pending = self.noexcepts_.at(index as usize);
        let ordinal = pending.ordinal;
        self.names_.set_limit(if ordinal != 0 {
            ordinal
        } else {
            NameLookup::kNoLimit
        });
        self.lexical_limit_.set(pending.unit);
        function
            .nothrow
            .set(crate::compat::cpp_try!(self.noexcept_value(
                Some(function),
                operand.must(),
                scope
            )));
        self.names_.set_limit(limit);
        self.lexical_limit_.set(lexical);
        Ok(crate::compat::cpp_try!(
            self.record_function_exception_type_ref(function)
        ))
    }

    pub(super) fn noexcept_value(
        &self,
        function: Option<&'a FunctionEntity>,
        operand: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let _scratch = crate::compat::cpp_try!(ScratchContext::new(self));
        let (
            saved_demanding,
            saved_epoch,
            saved_unevaluated,
            saved_deferring,
            saved_soft,
            saved_expression,
        ) = (
            self.demanding_.get(),
            self.current_epoch_.get(),
            self.unevaluated_.get(),
            self.deferring_.get(),
            self.soft_substitution_.get(),
            self.expression_scope_.get(),
        );
        let mut context = BodyContext::zeroed();
        if let Some(function) = function {
            if function.member.get()
                && !function.is_static.get()
                && !function.constructor.get()
                && let Some(owner) = function.base.owner.get()
                && owner.kind == ScopeKind::Class
            {
                let qualified = crate::compat::cpp_try!(self.types_.qualified(
                    owner.entity.get().must().r#type.get().must(),
                    function.base.r#type.get().must().function_cv,
                ));
                context.this_type = Some(crate::compat::cpp_try!(self.types_.pointer(qualified)));
            } else if function.constructor.get()
                && let Some(owner) = function.base.owner.get()
                && owner.kind == ScopeKind::Class
            {
                context.this_type = Some(crate::compat::cpp_try!(
                    self.types_
                        .pointer(owner.entity.get().must().r#type.get().must(),)
                ));
            }
        }
        self.demanding_.set(None);
        self.current_epoch_.set(self.root_epoch_.get());
        self.unevaluated_.set(0);
        self.deferring_.set(0);
        self.soft_substitution_.set(0);
        let mut value = Constant::zero();
        crate::compat::cpp_try!(self.with_body_context(
            context,
            || -> Result<(), AnalyzerFailure> {
                crate::compat::cpp_try!(self.typed_value(Some(operand), scope));
                crate::compat::cpp_try!(self.convert_to_bool(operand));
                crate::compat::cpp_try!(self.converted_constant(Some(operand), &mut value, true));
                Ok(())
            }
        ));
        self.demanding_.set(saved_demanding);
        self.current_epoch_.set(saved_epoch);
        self.unevaluated_.set(saved_unevaluated);
        self.deferring_.set(saved_deferring);
        self.soft_substitution_.set(saved_soft);
        self.expression_scope_.set(saved_expression);
        Ok(value.bits != 0)
    }

    #[inline(never)]
    pub(super) fn note_nothrow_target(
        &self,
        entity: GraphRef<'a, Entity>,
        mut ty: &'a Type,
        mut declarator: Option<RefNode<'a, Declarator>>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        if ty.is_reference() || ty.kind == TypeKind::Pointer || ty.kind == TypeKind::MemberPointer {
            ty = ty.element_type().must();
        }
        if ty.kind != TypeKind::Function {
            return Ok(());
        }
        let mut function: Option<&'a DeclaratorSuffix> = None;
        let mut derivations = 0u32;
        while let Some(d) = declarator {
            derivations = derivations.wrapping_add(d.pointers.len());
            for suffix in d.get().suffixes.as_slice().iter().rev() {
                function = if suffix.kind == DeclaratorSuffixKind::Function {
                    Some(suffix)
                } else {
                    None
                };
                derivations = 0;
            }
            declarator = d.get().nested.get();
        }
        let Some(function) = function else {
            return Ok(());
        };
        if derivations > 1 {
            return Ok(());
        }
        let operand = NoexceptOperand(Some(function));
        let evaluates_nothrow = match (operand, scope) {
            (Some(operand), Some(scope)) if self.template_depth_.get() == 0 => {
                crate::compat::cpp_try!(self.noexcept_value(None, operand, scope))
            }
            _ => false,
        };
        if Self::NonThrowingSpecification(Some(function)) || evaluates_nothrow {
            crate::compat::cpp_try!(self.nothrow_targets_.set(entity.as_ptr().cast(), 1));
        }
        Ok(())
    }

    pub(super) fn nothrow_target(&self, callee: Node<'a, Expr>) -> Result<bool, AnalyzerFailure> {
        if self.cxx17_.get()
            && let Some(facts) = callee.facts.get()
        {
            let mut ty = facts.r#type.get();
            while let Some(current) = ty
                && (current.is_reference()
                    || matches!(current.kind, TypeKind::Pointer | TypeKind::MemberPointer))
            {
                ty = current.element_type();
            }
            if ty.is_some_and(Type::is_nothrow_function) {
                return Ok(true);
            }
        }
        let mut e = WithoutParentheses(callee);
        if e.kind == ExprKind::Unary && e.cast::<UnaryExpr>().op == TokenKind::OP_STAR {
            e = WithoutParentheses(e.cast::<UnaryExpr>().get().operand.get().must());
        }
        if e.kind == ExprKind::Binary
            && (e.cast::<BinaryExpr>().op == TokenKind::OP_DOTSTAR
                || e.cast::<BinaryExpr>().op == TokenKind::OP_ARROWSTAR)
        {
            e = WithoutParentheses(e.cast::<BinaryExpr>().get().right.get().must());
        }
        if e.kind == ExprKind::Unary
            && e.cast::<UnaryExpr>().op == TokenKind::OP_AMP
            && let Some(facts) = e.get().facts.get()
            && (facts.flags() & kOperatorCall) == 0
            && let Some(function) = facts.entity.get_as::<FunctionEntity>()
        {
            return self.function_nothrow(function);
        }
        Ok(e.facts
            .get()
            .and_then(|facts| facts.entity.get())
            .is_some_and(|entity| {
                self.nothrow_targets_.find(ptr::from_ref(entity).cast()) != PointerMap::kMissing
            }))
    }

    pub(super) fn function_may_throw(
        &self,
        function: Option<&'a FunctionEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(function) = function else {
            return Ok(false);
        };
        Ok(function.builtin.get() == BuiltinFunction::None
            && (!function.trivial.get() || function.exception_spec.get())
            && !crate::compat::cpp_try!(self.function_nothrow(function)))
    }

    pub(super) fn conversion_may_throw(
        &self,
        mut conversion: Option<&'a Conversion>,
        mut depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        while let Some(current) = conversion
            && depth < 64
        {
            if crate::compat::cpp_try!(self.function_may_throw(current.constructor.borrow())) {
                return Ok(true);
            }
            if let Some(after) = current.after.borrow()
                && crate::compat::cpp_try!(
                    self.conversion_may_throw(Some(after), depth.wrapping_add(1))
                )
            {
                return Ok(true);
            }
            conversion = current.argument.borrow();
            depth = depth.wrapping_add(1);
        }
        Ok(false)
    }

    pub(super) fn temporary_may_throw(
        &self,
        facts: &'a ExprFacts,
    ) -> Result<bool, AnalyzerFailure> {
        if facts.category() != ValueCategory::PRValue {
            return Ok(false);
        }
        let Some(ty) = facts.r#type.get() else {
            return Ok(false);
        };
        if ty.is_reference() {
            return Ok(false);
        }
        let Some(cls) = ClassOfRef(ty) else {
            return Ok(false);
        };
        let Some(destructor) = cls.destructor.get() else {
            return Ok(false);
        };
        self.function_may_throw(Some(destructor))
    }

    #[inline(never)]
    pub(super) fn may_throw(
        &self,
        expr: Node<'a, Expr>,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let e = WithoutParentheses(expr);
        let Some(facts) = e.get().facts.get() else {
            return Ok(false);
        };
        if e.kind == ExprKind::Binary
            && (facts.flags() & (kRewrittenComparison | kUserConverted | kImmediateValue))
                == kRewrittenComparison
        {
            return self.may_throw(facts.replacement().must(), depth.wrapping_add(1));
        }
        if depth > 256 {
            return Ok(false);
        }
        crate::compat::cpp_try!(Self::check_stack(self, e.location));
        if crate::compat::cpp_try!(self.conversion_may_throw(facts.conversion.borrow(), 0)) {
            return Ok(true);
        }
        if (facts.flags() & kImmediateValue) != 0 {
            return self.temporary_may_throw(facts);
        }
        if (facts.flags() & kUserConverted) != 0 {
            return Ok(crate::compat::cpp_try!(
                self.function_may_throw(facts.entity.get_as::<FunctionEntity>())
            ) || crate::compat::cpp_try!(self.temporary_may_throw(facts))
                || if let Some(original) = facts.original() {
                    original.category() == ValueCategory::PRValue
                        && crate::compat::cpp_try!(self.temporary_may_throw(original))
                } else {
                    false
                });
        }
        if (facts.flags() & (kFolded | kStaticConstant)) != 0 && e.kind != ExprKind::Member {
            return Ok(false);
        }
        if (facts.flags() & (kOperatorCall | kUserLiteral)) != 0
            && e.kind != ExprKind::Call
            && (crate::compat::cpp_try!(
                self.function_may_throw(facts.entity.get_as::<FunctionEntity>())
            ) || crate::compat::cpp_try!(self.temporary_may_throw(facts)))
        {
            return Ok(true);
        }
        let next = depth.wrapping_add(1);
        match e.kind {
            ExprKind::Throw | ExprKind::Statement => Ok(true),
            ExprKind::BuiltinTrait => {
                let t = e.cast::<BuiltinTraitExpr>().get();
                Ok((t.r#trait == GnuTrait::RealPart
                    || t.r#trait == GnuTrait::ImagPart
                    || t.r#trait == GnuTrait::ConvertVector
                    || t.r#trait == GnuTrait::BitCast)
                    && match t.operand.get() {
                        Some(operand) => crate::compat::cpp_try!(self.may_throw(operand, next)),
                        None => false,
                    })
            }
            ExprKind::Sizeof | ExprKind::SizeofPack | ExprKind::TypeTrait | ExprKind::Lambda => {
                Ok(false)
            }
            ExprKind::Call => {
                let call = e.cast::<CallExpr>().get();
                if (facts.flags() & kIntrinsic) != 0 {
                    let kind = Intrinsic(facts.value() as u8);
                    if kind == Intrinsic::CoroResume || kind == Intrinsic::CoroDestroy {
                        return Ok(true);
                    }
                    if matches!(
                        kind,
                        Intrinsic::Launder | Intrinsic::CoroDone | Intrinsic::CoroPromise
                    ) {
                        return self.may_throw(call.arguments.get(0).must().get().must(), next);
                    }
                }
                if (facts.flags() & (kIntrinsic | kPseudoDestructor)) != 0 {
                    return self.may_throw(call.callee.node().must(), next);
                }
                let function = if (facts.flags() & kDirectCall) != 0 {
                    facts.entity.get_as::<FunctionEntity>()
                } else {
                    None
                };
                let callee = call.callee.node().must();
                if (facts.flags() & kDirectCall) == 0
                    && callee.facts.get().is_some()
                    && !crate::compat::cpp_try!(self.nothrow_target(callee))
                {
                    return Ok(true);
                }
                if crate::compat::cpp_try!(self.function_may_throw(function))
                    || crate::compat::cpp_try!(self.temporary_may_throw(facts))
                    || crate::compat::cpp_try!(self.may_throw(callee, next))
                {
                    return Ok(true);
                }
                for argument in call.arguments.as_slice() {
                    if crate::compat::cpp_try!(self.may_throw(argument.get().must(), next)) {
                        return Ok(true);
                    }
                }
                let ty =
                    function.map(|function| function.base.r#type.get().must().canonical_type());
                let mut i = call.arguments.len();
                while ty.is_some_and(|ty| i < ty.param_count()) {
                    let function = function.must();
                    if let Some(argument) = function
                        .default_arguments_slice()
                        .and_then(|defaults| defaults[i as usize].node())
                        && crate::compat::cpp_try!(self.may_throw(argument, next))
                    {
                        return Ok(true);
                    }
                    i += 1;
                }
                Ok(false)
            }
            ExprKind::FunctionalCast | ExprKind::BracedInit | ExprKind::Cast => {
                let constructor = facts.entity.get_as::<FunctionEntity>();
                if ClassOfRef(facts.r#type.get().must()).is_some()
                    && facts.category() == ValueCategory::PRValue
                    && (crate::compat::cpp_try!(self.function_may_throw(constructor))
                        || crate::compat::cpp_try!(self.temporary_may_throw(facts)))
                {
                    return Ok(true);
                }
                if e.kind == ExprKind::Cast {
                    return self.may_throw(e.cast::<CastExpr>().get().operand.get().must(), next);
                }
                let operands: &'a [OptChild<Expr>] = if e.kind == ExprKind::BracedInit {
                    e.cast::<BracedInitList>().get().elements.as_slice()
                } else {
                    let cast = e.cast::<FunctionalCastExpr>().get();
                    if let Some(braced) = cast.braced.get() {
                        braced.get().elements.as_slice()
                    } else {
                        cast.arguments.as_slice()
                    }
                };
                for operand in operands {
                    if crate::compat::cpp_try!(self.may_throw(operand.get().must(), next)) {
                        return Ok(true);
                    }
                }
                let ty =
                    constructor.map(|function| function.base.r#type.get().must().canonical_type());
                let mut i = operands.len() as u32;
                while ty.is_some_and(|ty| i < ty.param_count()) {
                    let constructor = constructor.must();
                    if let Some(argument) = constructor
                        .default_arguments_slice()
                        .and_then(|defaults| defaults[i as usize].node())
                        && crate::compat::cpp_try!(self.may_throw(argument, next))
                    {
                        return Ok(true);
                    }
                    i += 1;
                }
                Ok(false)
            }
            ExprKind::New => {
                let allocation = e.cast::<NewExpr>().get();
                let allocator = facts.entity.get_as::<FunctionEntity>();
                if crate::compat::cpp_try!(self.function_may_throw(allocator))
                    || crate::compat::cpp_try!(
                        self.function_may_throw(allocation.constructor.get())
                    )
                {
                    return Ok(true);
                }
                for argument in allocation.placement.as_slice() {
                    if crate::compat::cpp_try!(self.may_throw(argument.get().must(), next)) {
                        return Ok(true);
                    }
                }
                if let Some(function) = allocator
                    && let Some(defaults) = function.default_arguments_slice()
                {
                    let first = allocation.placement.len().wrapping_add(
                        if allocation.implicit_alignment.get() != 0 {
                            2
                        } else {
                            1
                        },
                    );
                    for i in first
                        ..function
                            .base
                            .r#type
                            .get()
                            .must()
                            .canonical_type()
                            .param_count()
                    {
                        if let Some(argument) = defaults[i as usize].node()
                            && crate::compat::cpp_try!(self.may_throw(argument, next))
                        {
                            return Ok(true);
                        }
                    }
                }
                if let Some(init) = allocation.initializer.get() {
                    if let Some(expression) = init.get().expression.get()
                        && crate::compat::cpp_try!(self.may_throw(expression, next))
                    {
                        return Ok(true);
                    }
                    for argument in init.get().arguments.as_slice() {
                        if crate::compat::cpp_try!(self.may_throw(argument.get().must(), next)) {
                            return Ok(true);
                        }
                    }
                }
                Ok(false)
            }
            ExprKind::Delete => {
                let deletion = e.cast::<DeleteExpr>().get();
                let operand_node = deletion.operand.get().must();
                let operand = WithoutParentheses(operand_node);
                let pointer = operand
                    .get()
                    .facts
                    .get()
                    .and_then(|facts| facts.r#type.get())
                    .map(Type::unqualified_type);
                let cls = pointer
                    .filter(|ty| ty.kind == TypeKind::Pointer)
                    .and_then(|pointer| ClassOfRef(pointer.element_type().must()));
                Ok(crate::compat::cpp_try!(
                    self.function_may_throw(facts.entity.get_as::<FunctionEntity>())
                ) || (if let Some(cls) = cls {
                    cls.destructor.get().is_some()
                        && crate::compat::cpp_try!(self.function_may_throw(cls.destructor.get()))
                } else {
                    false
                }) || crate::compat::cpp_try!(self.may_throw(operand_node, next)))
            }
            ExprKind::Binary | ExprKind::Assign => {
                let binary = e.cast::<BinaryExpr>().get();
                Ok(
                    crate::compat::cpp_try!(self.may_throw(binary.left.get().must(), next))
                        || crate::compat::cpp_try!(self.may_throw(binary.right.get().must(), next)),
                )
            }
            ExprKind::Unary | ExprKind::Postfix => {
                self.may_throw(e.cast::<UnaryExpr>().get().operand.get().must(), next)
            }
            ExprKind::Conditional => {
                let c = e.cast::<ConditionalExpr>().get();
                Ok(
                    crate::compat::cpp_try!(self.may_throw(c.condition.get().must(), next))
                        || match c.then_expr.get() {
                            Some(then_expr) => {
                                crate::compat::cpp_try!(self.may_throw(then_expr, next))
                            }
                            None => false,
                        }
                        || crate::compat::cpp_try!(self.may_throw(c.else_expr.get().must(), next)),
                )
            }
            ExprKind::Subscript => {
                let s = e.cast::<SubscriptExpr>().get();
                Ok(
                    crate::compat::cpp_try!(self.may_throw(s.base.get().must(), next))
                        || crate::compat::cpp_try!(self.may_throw(s.index.get().must(), next)),
                )
            }
            ExprKind::Member => {
                self.may_throw(e.cast::<MemberExpr>().get().base.node().must(), next)
            }
            _ => Ok(false),
        }
    }

    pub(super) fn record_throw_specification(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        suffix: Option<RefNode<'a, DeclaratorSuffix>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let Some(suffix) = suffix else {
            return Ok(());
        };
        if self.template_depth_.get() != 0 && !function.templated.get() {
            return Ok(());
        }
        for qualifier in suffix.get().qualifiers.as_slice() {
            if qualifier.kind != FunctionQualifierKind::Throw {
                continue;
            }
            let qualifier_node = RefNode::from_ref(qualifier);
            if self.class_depth_.get() != 0
                && function.member.get()
                && self
                    .member_scope_
                    .get()
                    .is_some_and(|ms| ptr::eq(function.base.owner.ptr(), ms))
                && !function.templated.get()
                && !qualifier.throw_types.empty()
            {
                crate::compat::cpp_try!(self.pending_throws_.push(PendingThrow {
                    function,
                    qualifier: qualifier_node,
                    scope,
                }));
            } else {
                crate::compat::cpp_try!(self.resolve_throw_specification(
                    function,
                    qualifier_node,
                    scope
                ));
            }
            return Ok(());
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn pending_noexcept(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        suffix: RefNode<'a, DeclaratorSuffix>,
        parameters: Option<RefNode<'a, ParameterClause>>,
        mut scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let Some(operand) = NoexceptOperand(Some(suffix.get())) else {
            return Ok(());
        };
        if let Some(parameters) = parameters
            && !function.templated.get()
        {
            let fn_ty = function.as_ref().base.r#type.get().must();
            scope = crate::compat::cpp_try!(self.prototype_scope(
                parameters.get(),
                fn_ty.param_list(),
                scope,
            ));
        }
        crate::compat::cpp_try!(self.noexcept_index_.set(
            ptr::from_ref(function.as_ref()).cast(),
            self.noexcepts_.len() as u32,
        ));
        let in_class_instantiation = !self.class_instantiations_.is_empty();
        let unit =
            self.template_depth_.get() == 0 && !function.templated.get() && !in_class_instantiation;
        let ordinal = self.definition_point();
        crate::compat::cpp_try!(self.noexcepts_.push(PendingNoexcept {
            operand,
            scope,
            parameters,
            function,
            unit,
            in_class_instantiation,
            ordinal,
        }));
        function.noexcept_pending.set(true);
        function.nothrow.set(false);
        Ok(())
    }

    pub(super) fn check_nothrow_initializer(
        &self,
        initializer: Option<RefNode<'a, Initializer>>,
    ) -> Result<(), AnalyzerFailure> {
        let Some(initializer) = initializer else {
            return Ok(());
        };
        let init = initializer.get();
        let mut source = init.expression.get();
        if init.kind == InitializerKind::Parenthesized && init.arguments.len() == 1 {
            source = init.arguments.get(0).must().get();
        }
        if let Some(list) = source.and_then(|source| source.downcast::<BracedInitList>())
            && list.elements.len() == 1
        {
            source = list.get().elements.get(0).must().get();
        }
        let Some(source) = source else {
            return Ok(());
        };
        if source.kind == ExprKind::BracedInit {
            return Ok(());
        }
        let mut source = WithoutParentheses(source);
        if source.kind == ExprKind::Unary && source.cast::<UnaryExpr>().op == TokenKind::OP_AMP {
            source = WithoutParentheses(source.cast::<UnaryExpr>().get().operand.get().must());
        }
        let Some(entity) = source.get().facts.get().and_then(|f| f.entity.handle()) else {
            return Ok(());
        };
        let mut allows = false;
        if let Some(function) = entity.downcast::<FunctionEntity>() {
            allows = !crate::compat::cpp_try!(self.function_nothrow(function.get()));
        } else if entity.kind() == EntityKind::Variable || entity.kind() == EntityKind::Parameter {
            let mut ty = entity.get().r#type.get().must();
            if ty.is_reference()
                || ty.kind == TypeKind::Pointer
                || ty.kind == TypeKind::MemberPointer
            {
                ty = ty.element_type().must();
            }
            allows = ty.kind == TypeKind::Function
                && self.nothrow_targets_.find(entity.as_ptr().cast()) == PointerMap::kMissing;
        }
        if allows {
            return Err(Self::error(
                self,
                init.location,
                Message::new(
                    c"a function pointer or reference that allows no exceptions initialized with one that does",
                ),
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_pending_exceptions(&self) -> Result<(), AnalyzerFailure> {
        let end = self.pending_overrides_.len();
        for i in 0..end {
            let pending = self.pending_overrides_.at(i);
            if !crate::compat::cpp_try!(self.function_nothrow(pending.function)) {
                return Err(Self::error(
                    self,
                    pending.location,
                    Message::new(
                        c"an overrider allows exceptions its overridden function does not",
                    ),
                ));
            }
        }
        self.pending_overrides_.clear();
        crate::compat::cpp_try!(self.check_exception_overrides(0, true));
        let mut i = 0usize;
        while i < self.noexcepts_.len() {
            let pending = self.noexcepts_.at(i);
            if pending.unit && pending.function.noexcept_pending.get() {
                crate::compat::cpp_try!(self.function_nothrow(pending.function.as_ref()));
            } else if !pending.unit
                && !pending.in_class_instantiation
                && pending.function.templated.get()
            {
                crate::compat::cpp_try!(self.check_fixed_template_noexcept(i));
            }
            i = i.wrapping_add(1);
        }
        self.check_pending_exception_comparisons()
    }

    fn check_pending_exception_comparisons(&self) -> Result<(), AnalyzerFailure> {
        let mut i = 0;
        while i < self.exception_comparisons_.len() {
            let pending = self.exception_comparisons_.at(i);
            let mut info = DeclaratorInfo::zeroed();
            info.function_suffix = pending.suffix;
            info.parameters = pending.parameters;
            let limit = self.names_.limit();
            let lexical = self.lexical_limit_.get();
            self.names_.set_limit(if pending.ordinal != 0 {
                pending.ordinal
            } else {
                NameLookup::kNoLimit
            });
            self.lexical_limit_.set(pending.lexical);
            crate::compat::cpp_try!(self.check_redeclared_exceptions(
                pending.function,
                &info,
                pending.scope,
                pending.location,
            ));
            self.lexical_limit_.set(lexical);
            self.names_.set_limit(limit);
            i += 1;
        }
        self.exception_comparisons_.clear();
        Ok(())
    }

    pub(super) fn check_fixed_template_noexcept(
        &self,
        index: usize,
    ) -> Result<(), AnalyzerFailure> {
        let pending = self.noexcepts_.at(index);
        let function = pending.function.as_ref();
        let mut scope = pending.scope;
        if Self::TemplatedClassScope(Some(scope.as_ref())) {
            return Ok(());
        }
        let mut own = OwnNames::new();
        let mut outer = Some(scope.as_ref());
        while let Some(current) = outer {
            if current.kind != ScopeKind::TemplateParameters {
                outer = current.parent.get();
                continue;
            }
            let mut bindings = current.bindings.get();
            while let Some(binding) = bindings.filter(|_| own.count < OwnNames::kMaximum) {
                own.push(binding.name.borrow());
                bindings = binding.next.get();
            }
            outer = current.parent.get();
        }
        if let Some(parameters) = pending.parameters {
            let ty = function.base.r#type.get().must();
            if parameters.get().parameters.len() == ty.param_count() {
                let mut i = 0u32;
                while i < ty.param_count() && own.count < OwnNames::kMaximum {
                    let parameter = parameters.get().parameters.get(i).must().get().must();
                    let mut declarator = parameter.get().declarator.get();
                    while let Some(current) = declarator.filter(|current| current.name.is_null()) {
                        declarator = current.get().nested.get();
                    }
                    if let Some(name) =
                        declarator.and_then(|declarator| declarator.get().name.get())
                    {
                        let last = name.get().last_component();
                        if !name.qualified()
                            && last.kind == NameComponentKind::Identifier
                            && self.dependent_type(ty.param_list()[i as usize])
                        {
                            own.push(last.identifier());
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        if ExprNamesOwn(Some(pending.operand), &own, 0) {
            return Ok(());
        }
        if let Some(parameters) = pending.parameters {
            let fn_ty = function.base.r#type.get().must();
            if parameters.get().parameters.len() != fn_ty.param_count() {
                return Ok(());
            }
            scope = crate::compat::cpp_try!(self.prototype_scope(
                parameters.get(),
                fn_ty.param_list(),
                scope,
            ));
        }
        let limit = self.names_.limit();
        let depth = self.template_depth_.get();
        self.names_.set_limit(if pending.ordinal != 0 {
            pending.ordinal
        } else {
            NameLookup::kNoLimit
        });
        self.template_depth_.set(if depth != 0 { depth } else { 1 });
        let fixed = crate::compat::cpp_try!(self.is_fixed_expression(Some(pending.operand), scope))
            && !self.failed();
        self.template_depth_.set(depth);
        if fixed {
            crate::compat::cpp_try!(self.noexcept_value(Some(function), pending.operand, scope));
        }
        self.names_.set_limit(limit);
        Ok(())
    }

    fn defer_contextual_exception_comparison(
        &self,
        function: &'a FunctionEntity,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), BadAlloc> {
        let mut index = self
            .contextual_exception_index_
            .find(ptr::from_ref(function).cast());
        if index == PointerMap::kMissing {
            index = self.contextual_exception_comparisons_.len() as u32;
            crate::compat::cpp_try!(
                self.contextual_exception_index_
                    .set(ptr::from_ref(function).cast(), index)
            );
            crate::compat::cpp_try!(self.contextual_exception_comparisons_.push_empty_vec());
        }
        let pending = PendingExceptionComparison {
            function,
            suffix: info.function_suffix,
            parameters: info.parameters,
            scope,
            location,
            ordinal: self.definition_point(),
            lexical: self.lexical_limit_.get(),
        };
        self.contextual_exception_comparisons_
            .inner_push(index as usize, pending)
    }

    #[cold]
    #[inline(never)]
    fn check_contextual_exception_comparisons(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<(), AnalyzerFailure> {
        let mut groups = SmallList::<u32, 4>::new();
        let mut count = 0u32;
        let mut pattern = pattern_ref(function);
        while let Some(current) = pattern {
            let index = self
                .contextual_exception_index_
                .find(ptr::from_ref(current).cast());
            if index != PointerMap::kMissing {
                crate::compat::cpp_try!(groups.push(index));
                count = count.wrapping_add(
                    self.contextual_exception_comparisons_
                        .inner_len(index as usize) as u32,
                );
            }
            pattern = pattern_ref(current);
        }
        if count == 0
            || self
                .checked_contextual_exceptions_
                .find(ptr::from_ref(function).cast())
                == count
        {
            return Ok(());
        }
        crate::compat::cpp_try!(
            self.checked_contextual_exceptions_
                .set(ptr::from_ref(function).cast(), count)
        );
        for g in 0..groups.len() {
            let group = groups[g] as usize;
            let mut i = 0;
            while i < self.contextual_exception_comparisons_.inner_len(group) {
                let pending = self.contextual_exception_comparisons_.inner_at(group, i);
                let owner_node = if let Some(owner_ref) = function.base.owner.get()
                    && let Some(owner_cls) = owner_ref.entity.get_as::<ClassEntity>()
                    && let Some(ty) = owner_cls.base.r#type.get()
                    && let Some(cls_node) = self.types_.class_node(ty)
                    && let Some(scope_node) = cls_node.get_same_link(|c| &c.scope)
                {
                    scope_node
                } else {
                    self.arena_.own_graph(function.base.owner.handle().must())
                };
                let owner = owner_node.as_ref();
                let mut header = Some(pending.scope);
                while let Some(h) = header
                    && h.as_ref().kind != ScopeKind::TemplateParameters
                {
                    header = h.get_same_link(|s| &s.parent);
                }
                let scope = if header.is_some() {
                    crate::compat::cpp_try!(self.outside_frames(
                        header,
                        &[],
                        owner.entity.get_as::<ClassEntity>().must(),
                        owner_node,
                        Some(pending.scope.as_ref()),
                    ))
                } else {
                    owner_node
                };
                let mut expander =
                    crate::compat::cpp_try!(FrameExpander::new(self, Some(scope.as_ref())));
                let mut cloner =
                    SyntaxCloner::new(self.arena_.as_discard_arena(), true, expander.get());
                let src_suffix = pending.suffix.must().get();
                let src_qualifiers = src_suffix.qualifiers.as_slice();
                let suffix_slot =
                    crate::compat::cpp_try!(self.arena_.allocate_uninit::<DeclaratorSuffix>());
                let qualifiers = crate::compat::cpp_try!(self.arena_.try_alloc_draft_slice_with(
                    src_qualifiers.len(),
                    |j| -> Result<DraftVal<'a, FunctionQualifier>, AnalyzerFailure> {
                        let mut q = DraftVal::copy_of(&src_qualifiers[j]);
                        if src_qualifiers[j].kind == FunctionQualifierKind::Noexcept
                            && let Some(op) = src_qualifiers[j].noexcept_operand.get()
                        {
                            let cloned =
                                crate::compat::cpp_try!(cloner.expr(Some(op)).map_err(|e| {
                                    match e.into_kind() {
                                        CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                                        CloneFailureKind::Expansion(e) => e,
                                    }
                                }));
                            q.set_child(|fq| &fq.noexcept_operand, cloned);
                        }
                        Ok(q)
                    },
                ))
                .publish();
                let mut suffix_draft = DraftVal::copy_of(src_suffix);
                suffix_draft.set_list(|s| &s.qualifiers, qualifiers);
                let suffix = suffix_slot.write_draft_with_self(|_| suffix_draft);
                let mut info = DeclaratorInfo::zeroed();
                info.function_suffix = Some(RefNode::from_ref(suffix.as_ref()));
                info.parameters =
                    crate::compat::cpp_try!(cloner.parameter_clause(pending.parameters).map_err(
                        |e| match e.into_kind() {
                            CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                            CloneFailureKind::Expansion(e) => e,
                        }
                    ));
                let depth = self.template_depth_.get();
                let limit = self.names_.limit();
                let lexical = self.lexical_limit_.get();
                self.template_depth_.set(0);
                self.names_.set_limit(pending.ordinal);
                self.lexical_limit_.set(pending.lexical);
                crate::compat::cpp_try!(self.check_redeclared_exceptions(
                    function,
                    &info,
                    scope,
                    pending.location,
                ));
                self.lexical_limit_.set(lexical);
                self.names_.set_limit(limit);
                self.template_depth_.set(depth);
                i += 1;
            }
        }
        Ok(())
    }

    fn fixed_noexcept_constant(
        &self,
        binding: ArenaNode<'a, Binding>,
        contextual_access: Option<&mut bool>,
    ) -> Result<bool, AnalyzerFailure> {
        let variable_node = binding
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<VariableEntity>();
        let variable = variable_node.as_ref();
        let ty = variable.base.r#type.get().must();
        if variable.constant.get() == ConstantState::Value
            && !variable.constant_deferred().get()
            && !self.dependent_type(ty)
            && IsIntegralOrUnscopedEnum(ty)
        {
            return Ok(true);
        }
        let initializer = variable.member_initializer.get();
        let mut value = initializer.and_then(|init| init.expression.get());
        if let Some(init) = initializer
            && init.kind == InitializerKind::Parenthesized
        {
            value = if init.arguments.len() == 1 {
                init.arguments.get(0).must().get()
            } else {
                None
            };
        }
        let Some(value) = value else {
            return Ok(false);
        };
        if variable.constant.get() == ConstantState::Evaluating
            || !variable.is_static.get()
            || !Self::templated_class(variable.base.owner.get())
            || self.dependent_type(ty)
            || !IsIntegralOrUnscopedEnum(ty)
            || (ty.cv & (kConst | kVolatile)) != kConst
        {
            return Ok(false);
        }
        let owner_node = variable_node.get_same_link(|v| &v.base.owner).must();
        let state = variable.constant.get();
        let limit = self.names_.limit();
        let lexical = self.lexical_limit_.get();
        let precise = self.precise_dependence_.get();
        self.names_.set_limit(binding.as_ref().ordinal.get());
        self.lexical_limit_.set(true);
        self.precise_dependence_.set(true);
        variable.constant.set(ConstantState::Evaluating);
        let fixed = crate::compat::cpp_try!(self.fixed_noexcept_operand(
            value,
            owner_node,
            contextual_access,
        ));
        variable.constant.set(state);
        self.precise_dependence_.set(precise);
        if fixed && !self.failed() {
            let depth = self.template_depth_.get();
            self.template_depth_.set(0);
            let init = initializer.must();
            crate::compat::cpp_try!(self.initialize_variable(
                variable_node,
                variable.base.r#type.get().must(),
                init,
                owner_node,
                init.location,
            ));
            if !self.fixed_access_probe_.get().unwrap_or(false) {
                crate::compat::cpp_try!(self.record_constant_initializer(
                    variable_node.as_in_arena(),
                    Some(init),
                    Some(owner_node),
                ));
            }
            self.template_depth_.set(depth);
        }
        self.lexical_limit_.set(lexical);
        self.names_.set_limit(limit);
        Ok(variable.constant.get() == ConstantState::Value && !variable.constant_deferred().get())
    }

    fn fixed_noexcept_operand(
        &self,
        operand: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        contextual_access: Option<&mut bool>,
    ) -> Result<bool, AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, operand.location));
        let _qualified = QualifiedNameFrame::new(&self.qualified_names_);
        let saved_probe = self.fixed_access_probe_.get();
        let saved_depth = self.fixed_access_depth_.get();
        self.fixed_access_probe_.set(Some(false));
        self.fixed_access_depth_
            .set(self.instantiation_depth_.get());
        let classify = || -> Result<bool, AnalyzerFailure> {
            if crate::compat::cpp_try!(self.is_fixed_expression(Some(operand), scope)) {
                return Ok(true);
            }
            let mut pending = SmallList::<OptExprNode<'a>, 16>::new();
            crate::compat::cpp_try!(pending.push(OptExprNode(Some(operand))));
            let mut i = 0;
            while i < pending.len() {
                let Some(current) = pending[i].0 else {
                    i += 1;
                    continue;
                };
                let expr = WithoutParentheses(current);
                match expr.kind {
                    ExprKind::Literal | ExprKind::KeywordLiteral => (),
                    ExprKind::Id => {
                        let saved = self.last_prefix_.get();
                        let found = crate::compat::cpp_try!(self.lookup_name(
                            expr.cast::<IdExpr>().get().name.get().must().get(),
                            scope,
                            LookupFilter::Ordinary,
                        ));
                        self.last_prefix_.set(saved);
                        if self.failed()
                            || self.fixed_access_probe_.get().unwrap_or(false)
                            || found.ambiguous
                        {
                            return Ok(false);
                        }
                        let Some(binding) = found.binding else {
                            return Ok(false);
                        };
                        let Some(entity) = binding.as_ref().entity.handle() else {
                            return Ok(false);
                        };
                        if binding.kind == BindingKind::Enumerator {
                            if entity
                                .downcast::<EnumeratorEntity>()
                                .must()
                                .value_dependent
                                .get()
                                || self.dependent_type(binding.r#type.get().must())
                            {
                                return Ok(false);
                            }
                        } else if binding.kind != BindingKind::Variable {
                            return Ok(false);
                        } else {
                            let mut nested_access = false;
                            let ok = crate::compat::cpp_try!(
                                self.fixed_noexcept_constant(binding, Some(&mut nested_access),)
                            );
                            if nested_access {
                                self.fixed_access_probe_.set(Some(true));
                            }
                            if !ok {
                                return Ok(false);
                            }
                        }
                    }
                    ExprKind::Unary => {
                        let op = expr.cast::<UnaryExpr>().get().operand.get();
                        crate::compat::cpp_try!(pending.push(OptExprNode(op)));
                    }
                    ExprKind::Binary => {
                        let binary = expr.cast::<BinaryExpr>().get();
                        crate::compat::cpp_try!(pending.push(OptExprNode(binary.left.get())));
                        crate::compat::cpp_try!(pending.push(OptExprNode(binary.right.get())));
                    }
                    ExprKind::Conditional => {
                        let conditional = expr.cast::<ConditionalExpr>().get();
                        crate::compat::cpp_try!(
                            pending.push(OptExprNode(conditional.condition.get()))
                        );
                        crate::compat::cpp_try!(
                            pending.push(OptExprNode(conditional.then_expr.get()))
                        );
                        crate::compat::cpp_try!(
                            pending.push(OptExprNode(conditional.else_expr.get()))
                        );
                    }
                    _ => {
                        if !crate::compat::cpp_try!(self.is_fixed_expression(Some(expr), scope)) {
                            return Ok(false);
                        }
                    }
                }
                i += 1;
            }
            Ok(true)
        };
        let fixed = classify();
        let hit = self.fixed_access_probe_.get().unwrap_or(false);
        self.fixed_access_probe_.set(saved_probe);
        self.fixed_access_depth_.set(saved_depth);
        let fixed = crate::compat::cpp_try!(fixed);
        if hit && let Some(contextual_access) = contextual_access {
            *contextual_access = true;
        }
        Ok(fixed && !hit)
    }

    #[inline(never)]
    pub(super) fn check_redeclared_exceptions(
        &self,
        function: &'a FunctionEntity,
        info: &DeclaratorInfo<'a>,
        mut scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let function_suffix = info.function_suffix.map(RefNode::get);
        let info_parameters = info.parameters;
        let operand = NoexceptOperand(function_suffix);
        if !self.exceptions_.get()
            && function.is_operator.get()
            && (function.operator_token.get() == TokenKind::KW_NEW
                || function.operator_token.get() == TokenKind::KW_DELETE)
        {
            return Ok(());
        }
        if (operand.is_some() || function.noexcept_pending.get())
            && self.template_depth_.get() != 0
            && (function.templated.get() || Self::TemplatedClassScope(function.base.owner.get()))
        {
            let index = self.noexcept_index_.find(ptr::from_ref(function).cast());
            if index == PointerMap::kMissing {
                if let Some(info_parameters) = info_parameters {
                    scope = crate::compat::cpp_try!(self.prototype_scope(
                        info_parameters.get(),
                        function.base.r#type.get().must().param_list(),
                        scope,
                    ));
                }
                let operand = operand.must();
                let mut contextual_access = false;
                let fixed = crate::compat::cpp_try!(self.fixed_noexcept_operand(
                    operand,
                    scope,
                    Some(&mut contextual_access),
                ));
                if contextual_access && !function.templated.get() {
                    crate::compat::cpp_try!(self.defer_contextual_exception_comparison(
                        function, info, scope, location,
                    ));
                    return Ok(());
                }
                if !fixed
                    || self.failed()
                    || crate::compat::cpp_try!(self.noexcept_value(Some(function), operand, scope))
                        != crate::compat::cpp_try!(self.function_nothrow(function))
                {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"redeclaration with an incompatible exception-specification"),
                    ));
                }
                return Ok(());
            }
            let first = self.noexcepts_.at(index as usize);
            let ty = function.base.r#type.get().must();
            let earlier = if let Some(first_params) = first.parameters {
                crate::compat::cpp_try!(self.prototype_scope(
                    first_params.get(),
                    ty.param_list(),
                    first.scope,
                ))
            } else {
                first.scope
            };
            if let Some(info_parameters) = info_parameters {
                scope = crate::compat::cpp_try!(self.prototype_scope(
                    info_parameters.get(),
                    ty.param_list(),
                    scope,
                ));
            }
            let mut contextual_access = false;
            let first_fixed = crate::compat::cpp_try!(self.fixed_noexcept_operand(
                first.operand,
                earlier,
                Some(&mut contextual_access),
            )) && !self.failed();
            let next_fixed = match operand {
                None => true,
                Some(operand) => {
                    crate::compat::cpp_try!(self.fixed_noexcept_operand(
                        operand,
                        scope,
                        Some(&mut contextual_access),
                    )) && !self.failed()
                }
            };
            if contextual_access && !function.templated.get() {
                crate::compat::cpp_try!(
                    self.defer_contextual_exception_comparison(function, info, scope, location,)
                );
                return Ok(());
            }
            if first_fixed && next_fixed {
                let before = crate::compat::cpp_try!(self.noexcept_value(
                    Some(function),
                    first.operand,
                    earlier,
                ));
                let after = if let Some(operand) = operand {
                    crate::compat::cpp_try!(self.noexcept_value(Some(function), operand, scope))
                } else {
                    Self::NonThrowingSpecification(function_suffix)
                };
                if before != after {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"redeclaration with an incompatible exception-specification"),
                    ));
                }
                return Ok(());
            }
            if first_fixed != next_fixed {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"redeclaration with an incompatible exception-specification"),
                ));
            }
            let base = self.decltype_words_.len();
            let mut known =
                crate::compat::cpp_try!(self.decltype_words_plain(Some(first.operand), earlier));
            let middle = self.decltype_words_.len();
            known = known && crate::compat::cpp_try!(self.decltype_words_plain(operand, scope));
            let equivalent = self.decltype_words_.halves_equal(base, middle);
            self.decltype_words_.truncate(base);
            if known && !equivalent {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"redeclaration with an incompatible exception-specification"),
                ));
            }
            return Ok(());
        }
        if (operand.is_some() || function.noexcept_pending.get())
            && (self.template_depth_.get() != 0 || self.class_depth_.get() != 0)
        {
            if self.template_depth_.get() == 0 {
                let pending = PendingExceptionComparison {
                    function,
                    suffix: info.function_suffix,
                    parameters: info_parameters,
                    scope,
                    location,
                    ordinal: self.definition_point(),
                    lexical: self.class_instantiations_.is_empty(),
                };
                crate::compat::cpp_try!(self.exception_comparisons_.push(pending));
            }
            return Ok(());
        }
        let implicit =
            function.destructor.get() && !Self::HasExceptionSpecification(function_suffix);
        if implicit && self.template_depth_.get() != 0 {
            return Ok(());
        }
        let deallocation = function.is_operator.get()
            && function.operator_token.get() == TokenKind::KW_DELETE
            && !Self::HasExceptionSpecification(function_suffix);
        let mut redeclared = if implicit {
            crate::compat::cpp_try!(
                self.implicit_destructor_nothrow(
                    function
                        .base
                        .owner
                        .get()
                        .must()
                        .entity
                        .get_as::<ClassEntity>()
                        .must(),
                )
            )
        } else {
            deallocation || Self::NonThrowingSpecification(function_suffix)
        };
        if let Some(operand) = operand {
            if let Some(info_parameters) = info_parameters {
                scope = crate::compat::cpp_try!(self.prototype_scope(
                    info_parameters.get(),
                    function.base.r#type.get().must().param_list(),
                    scope,
                ));
            }
            redeclared =
                crate::compat::cpp_try!(self.noexcept_value(Some(function), operand, scope));
        }
        if !redeclared
            && function.system_nothrow().get()
            && !Self::HasExceptionSpecification(function_suffix)
        {
            return Ok(());
        }
        if crate::compat::cpp_try!(self.function_nothrow(function)) != redeclared {
            return Err(Self::error(
                self,
                location,
                Message::new(c"redeclaration with an incompatible exception-specification"),
            ));
        }
        if redeclared
            || implicit
            || self.template_depth_.get() != 0
            || function.templated.get()
            || function.primary.get().is_some()
        {
            return Ok(());
        }
        self.compare_throw_specifications(function, function_suffix, scope, location)
    }

    fn compare_throw_specifications(
        &self,
        function: &'a FunctionEntity,
        function_suffix: Option<&'a DeclaratorSuffix>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let first = self.graph_.throw_specification_types(&function.base);
        let mut written = None;
        if let Some(suffix) = function_suffix {
            for qualifier in suffix.qualifiers.as_slice() {
                if qualifier.kind == FunctionQualifierKind::Throw {
                    written = Some(qualifier);
                }
            }
        }
        if first.is_none() && written.is_none() {
            return Ok(());
        }
        let mut types = SmallList::<*const Type, 4>::new();
        let mut first_thrown: Option<&'a Type> = None;
        if let Some(qualifier) = written {
            for syntax in qualifier.throw_types.as_slice() {
                let syntax = syntax.get().must().get();
                let Some(ty) = crate::compat::cpp_try!(self.type_id(syntax, scope)) else {
                    return Ok(());
                };
                let adjusted = crate::compat::cpp_try!(Self::AdjustedThrowType(self.types_, ty));
                crate::compat::cpp_try!(self.check_complete_throw_type(adjusted, syntax.location));
                let adjusted = crate::compat::cpp_try!(Self::AdjustedThrowType(self.types_, ty));
                let canonical = adjusted.canonical_type();
                if types.is_empty() {
                    first_thrown = Some(canonical);
                }
                crate::compat::cpp_try!(types.push(ptr::from_ref(canonical)));
            }
        }
        let thrown = if types.len() == 1 {
            first_thrown.and_then(ClassOfRef)
        } else {
            None
        };
        if first.is_none()
            && (function.allocation.get() == AllocationRole::New
                || function.allocation.get() == AllocationRole::NewArray)
            && let Some(thrown) = thrown
            && thrown.base.name.get()
                == self.bad_alloc_key_.get().map_or(ptr::null(), ptr::from_ref)
            && self.in_std(&thrown.base)
        {
            return Ok(());
        }
        if first.is_none() != written.is_none() {
            return Err(Self::error(
                self,
                location,
                Message::new(c"redeclaration with an incompatible exception-specification"),
            ));
        }
        let mut earlier = SmallList::<*const Type, 4>::new();
        for &ty in first.must() {
            crate::compat::cpp_try!(earlier.push(ptr::from_ref(ty.canonical_type())));
        }
        let as_set = |list: &mut SmallList<*const Type, 4>| {
            let values = list.as_mut_slice();
            crate::compat::sort::sort(values, |a, b| a.addr() < b.addr());
            crate::compat::algorithm::unique(values)
        };
        let count = as_set(&mut types);
        if count != as_set(&mut earlier) || types.as_slice()[..count] != earlier.as_slice()[..count]
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"redeclaration with an incompatible exception-specification"),
            ));
        }
        Ok(())
    }

    pub(super) fn noexcept_expression(
        &self,
        expr: Node<'a, TypeTraitExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_add(1));
        let operand = crate::compat::cpp_try!(self.typed(expr.get().operand.get(), scope));
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_sub(1));
        if operand.is_none() {
            return Ok(None);
        }
        let ty = self.types_.fundamental_ref(FundamentalType::Bool).must();
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(ty),
            ValueCategory::PRValue,
        ));
        facts.or_flags(kFolded);
        facts.set_value(
            if crate::compat::cpp_try!(self.may_throw(expr.get().operand.get().must(), 0)) {
                0
            } else {
                1
            },
        );
        Ok(Some(facts.as_ref()))
    }
}
