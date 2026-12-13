#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_conversions.cpp.
use super::analysis_records_h::{Candidate, Ordering, Resolution};
use super::analyzer_calls_cpp::{missing_invariant, view_operand};
use super::analyzer_h::{
    Analyzer, AnalyzerFailure, ConversionSet, ConversionStep, Message, UserCandidate,
};
use super::ast_expressions_h::{
    CastExpr, ConditionalExpr, Expr, ExprKind, FunctionalCastExpr, ParenExpr,
};
use super::conversions_h::{
    ClassOfRef, IsArithmetic, IsComplex, IsIntegralOrUnscopedEnum, IsVoid, Operand,
};
use super::declaration_records_h::ConstructionKind;
use super::entity_records_h::{BaseClass, ClassEntity};
use super::expression_facts_h::{
    CArrayPointerExtension, ConversionDraft, ConversionForm, ConversionRank, ExprFacts,
    ValueCategory, ValueConversion, kBitField, kDirectCall, kNullLiteral, kOverloadSet,
    kUserConverted,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::GnuBuiltin;
use super::integral_arithmetic_h::IsScopedEnumeration;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, FunctionList, Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::source_language_h::CEdition;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::Link;
use crate::compat::derived::GraphRef;
use crate::compat::node::{DraftVal, DraftView, Node};
use crate::compat::reentrant::Slot;
use crate::compat::{bit_vector::BitVector, vector};
use std::ptr;

#[inline(always)]
fn req<T>(value: Option<T>) -> T {
    match value {
        Some(value) => value,
        None => missing_invariant(),
    }
}

struct RestoreVec<'s, T: Copy> {
    slot: &'s Slot<Vec<T>>,
    saved: Vec<T>,
}

impl<T: Copy> Drop for RestoreVec<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        self.slot.swap(&mut self.saved);
    }
}

fn ConversionBase(base: &BaseClass) -> Option<&ClassEntity> {
    let cls = base.class();
    if cls.has_conversion_functions.get() && cls.complete.get() {
        Some(cls)
    } else {
        None
    }
}

#[inline]
fn WithoutParentheses<'t>(mut expr: Node<'t, Expr>) -> Node<'t, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

impl<'a> Analyzer<'a> {
    pub(super) fn typed_c_extension(
        &self,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let saved = self.c_explicit_extension_.get();
        self.c_explicit_extension_.set(true);
        let facts = crate::compat::cpp_try!(self.typed_form(expr, Some(scope)));
        self.c_explicit_extension_.set(saved);
        Ok(facts)
    }

    #[inline(never)]
    pub(super) fn conversion_functions(
        &self,
        entity: &'a ClassEntity,
        out: &mut Vec<ArenaNode<'a, FunctionEntity>>,
        templates: bool,
    ) -> Result<(), AnalyzerFailure> {
        if !entity.has_conversion_functions.get() {
            return Ok(());
        }
        match crate::compat::cpp_try!(self.conversion_set(entity)) {
            ConversionSet::Cached(bindings) => {
                for &binding in bindings {
                    let func = req(binding.get_same_link(|b| &b.entity)).cast::<FunctionEntity>();
                    if templates || !func.templated.get() {
                        crate::compat::cpp_try!(vector::push(out, func));
                    }
                }
            }
            ConversionSet::Scratch => {
                for i in 0..self.conversion_set_scratch_.len() {
                    let binding = self.conversion_set_scratch_.at(i);
                    let func = req(binding.get_same_link(|b| &b.entity)).cast::<FunctionEntity>();
                    if templates || !func.templated.get() {
                        crate::compat::cpp_try!(vector::push(out, func));
                    }
                }
            }
        }
        Ok(())
    }

    fn append_conversion_scratch(
        &self,
        entity: &'a ClassEntity,
        templates: bool,
    ) -> Result<usize, AnalyzerFailure> {
        let base = self.conversion_scratch_.len();
        let mut scratch = Vec::new();
        self.conversion_scratch_.swap(&mut scratch);
        let mut guard = RestoreVec {
            slot: &self.conversion_scratch_,
            saved: scratch,
        };
        crate::compat::cpp_try!(self.conversion_functions(entity, &mut guard.saved, templates));
        Ok(base)
    }

    pub(super) fn conversion_set(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<ConversionSet<'a>, AnalyzerFailure> {
        let key = ptr::from_ref(entity).cast();
        let index = self.conversion_sets_.find(key);
        if index != PointerMap::kMissing {
            return Ok(ConversionSet::Cached(
                self.conversion_set_list_.at(index as usize),
            ));
        }
        crate::compat::cpp_try!(self.visible_conversions(entity));
        if !entity.complete.get() {
            return Ok(ConversionSet::Scratch);
        }
        crate::compat::cpp_try!(
            self.conversion_sets_
                .set(key, self.conversion_set_list_.len() as u32)
        );
        let bindings =
            crate::compat::cpp_try!(self.conversion_set_scratch_.copy_to_arena(self.arena_));
        crate::compat::cpp_try!(self.conversion_set_list_.push(bindings));
        Ok(ConversionSet::Cached(bindings))
    }

    pub(super) fn visible_conversions(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<(), AnalyzerFailure> {
        self.conversion_set_scratch_.clear();
        self.conversion_path_.clear();
        self.conversion_seen_.clear();
        self.conversion_hiding_[0].clear();
        self.conversion_hiding_[1].clear();
        let mut shared = false;
        let mut checked = false;
        let mut open = 0u32;
        let mut cls: Option<&'a ClassEntity> = Some(entity);
        loop {
            if let Some(current_cls) = cls {
                let cls_key = ptr::from_ref(current_cls).cast();
                let walks = self.conversion_seen_.find(cls_key);
                crate::compat::cpp_try!(self.conversion_seen_.set(
                    cls_key,
                    if walks == PointerMap::kMissing {
                        1
                    } else {
                        walks.wrapping_add(1)
                    },
                ));
                crate::compat::cpp_try!(self.closure_conversion(current_cls, true));
                let entry = current_cls
                    .scope
                    .get()
                    .and_then(|scope| self.names_.find(scope, req(self.conversion_key_.get())));
                let own_node = entry.and_then(|entry| entry.functions);
                let mut node = own_node;
                while let Some(current) = node {
                    let binding = req(current.get_same_link(|f| &f.binding));
                    let function = req(binding.as_ref().entity.get_as::<FunctionEntity>());
                    let result_type = req(req(function.base.r#type.get())
                        .canonical_type()
                        .element_type());
                    let hiders = self.conversion_hiding_[usize::from(function.templated.get())]
                        .find(ptr::from_ref(result_type).cast());
                    if hiders != PointerMap::kMissing && hiders != 0 {
                        node = current.get_same_link(|f| &f.next);
                        continue;
                    }
                    if !checked
                        && (walks != PointerMap::kMissing
                            || function.base.owner.get().map(ptr::from_ref)
                                != current_cls.scope.get().map(ptr::from_ref))
                    {
                        for i in 0..self.conversion_set_scratch_.len() {
                            let kept = self.conversion_set_scratch_.at(i);
                            crate::compat::cpp_try!(
                                self.conversion_seen_.set(kept.entity.ptr().cast(), 1)
                            );
                        }
                        checked = true;
                    }
                    let fn_key = ptr::from_ref(function).cast();
                    if checked && self.conversion_seen_.find(fn_key) != PointerMap::kMissing {
                        node = current.get_same_link(|f| &f.next);
                        continue;
                    }
                    if checked {
                        crate::compat::cpp_try!(self.conversion_seen_.set(fn_key, 1));
                    }
                    crate::compat::cpp_try!(self.conversion_set_scratch_.push(binding));
                    node = current.get_same_link(|f| &f.next);
                }
                let own = own_node.map(ArenaNode::as_ref);
                crate::compat::cpp_try!(self.count_conversion_hiders(own, 1));
                let bases = current_cls.bases.get();
                crate::compat::cpp_try!(self.conversion_path_.push(ConversionStep {
                    cls: current_cls,
                    own,
                    base: bases,
                }));
                open = open.wrapping_add(u32::from(bases.is_some()));
            }
            if self.conversion_path_.is_empty() {
                break;
            }
            let top = self.conversion_path_.len() - 1;
            let mut step = self.conversion_path_.at(top);
            open = open.wrapping_sub(u32::from(step.base.is_some()));
            cls = None;
            while let Some(cur_base) = step.base
                && cls.is_none()
            {
                let next = ConversionBase(cur_base);
                let walks = match next {
                    Some(next) => self.conversion_seen_.find(ptr::from_ref(next).cast()),
                    None => PointerMap::kMissing,
                };
                if let Some(next) = next
                    && (walks == PointerMap::kMissing || (walks < 2 && !cur_base.is_virtual.get()))
                {
                    cls = Some(next);
                    shared = shared || cur_base.is_virtual.get();
                }
                step.base = cur_base.next.get();
            }
            open = open.wrapping_add(u32::from(step.base.is_some()));
            self.conversion_path_.set_at(top, step);
            if cls.is_none() {
                if open != 0 {
                    crate::compat::cpp_try!(self.count_conversion_hiders(step.own, !0));
                }
                self.conversion_path_.pop();
            }
        }
        if shared {
            crate::compat::cpp_try!(self.dominated_conversions(entity));
        }
        Ok(())
    }

    pub(super) fn count_conversion_hiders(
        &self,
        mut own: Option<&'a FunctionList>,
        delta: u32,
    ) -> Result<(), AnalyzerFailure> {
        while let Some(current) = own {
            let function = req(req(current.binding.get()).entity.get_as::<FunctionEntity>());
            let hiding = &self.conversion_hiding_[usize::from(function.templated.get())];
            let result = req(req(function.base.r#type.get())
                .canonical_type()
                .element_type());
            let key = ptr::from_ref(result).cast();
            let hiders = hiding.find(key);
            crate::compat::cpp_try!(
                hiding.set(
                    key,
                    (if hiders == PointerMap::kMissing {
                        0u32
                    } else {
                        hiders
                    })
                    .wrapping_add(delta),
                )
            );
            own = current.next.get();
        }
        Ok(())
    }

    pub(super) fn dominated_conversions(
        &self,
        cls: &'a ClassEntity,
    ) -> Result<(), AnalyzerFailure> {
        self.conversion_hiding_[0].clear();
        let mut repeated = false;
        for i in 0..self.conversion_set_scratch_.len() {
            let binding = self.conversion_set_scratch_.at(i);
            let function = req(binding.entity.get_as::<FunctionEntity>());
            let kind = if function.templated.get() { 2u32 } else { 1 };
            let result = req(req(function.base.r#type.get())
                .canonical_type()
                .element_type());
            let key = ptr::from_ref(result).cast();
            let found = self.conversion_hiding_[0].find(key);
            let bits = if found == PointerMap::kMissing {
                0u32
            } else {
                found
            };
            repeated = repeated || bits & kind != 0;
            crate::compat::cpp_try!(
                self.conversion_hiding_[0]
                    .set(key, bits | if bits & kind != 0 { kind << 2 } else { kind },)
            );
        }
        if !repeated {
            return Ok(());
        }
        let mut found = Vec::new();
        crate::compat::cpp_try!(self.conversion_set_scratch_.assign_tail_to(0, &mut found));
        let mut collides = BitVector::new();
        crate::compat::cpp_try!(collides.resize(found.len(), false));
        for (i, &binding) in found.iter().enumerate() {
            let function = req(binding.entity.get_as::<FunctionEntity>());
            let result = req(req(function.base.r#type.get())
                .canonical_type()
                .element_type());
            collides.set(
                i,
                self.conversion_hiding_[0].find(ptr::from_ref(result).cast())
                    & ((if function.templated.get() { 2u32 } else { 1 }) << 2)
                    != 0,
            );
        }
        let mut kept = 0;
        for i in 0..found.len() {
            if !collides.get(i)
                || !crate::compat::cpp_try!(self.conversion_dominated(cls, found[i].as_ref()))
            {
                found[kept] = found[i];
                kept += 1;
            }
        }
        found.truncate(kept);
        self.conversion_set_scratch_.swap(&mut found);
        Ok(())
    }

    pub(super) fn conversion_dominated(
        &self,
        cls: &'a ClassEntity,
        binding: &'a Binding,
    ) -> Result<bool, AnalyzerFailure> {
        let function = req(binding.entity.get_as::<FunctionEntity>());
        let where_ = binding
            .declared_in
            .get()
            .or_else(|| function.base.owner.get());
        let home = where_
            .filter(|w| w.kind == ScopeKind::Class)
            .and_then(|w| w.entity.get_as::<ClassEntity>());
        let Some(home) = home else {
            return Ok(false);
        };
        if ptr::eq(home, cls)
            || crate::compat::cpp_try!(self.base_path_facts(home, cls, 0)) & Self::kVirtualBasePath
                == 0
        {
            return Ok(false);
        }
        let mut hidden = false;
        let mut base = cls.bases.get();
        while let Some(cur_base) = base {
            let Some(next) = ConversionBase(cur_base) else {
                base = cur_base.next.get();
                continue;
            };
            if !ptr::eq(next, home)
                && !crate::compat::cpp_try!(self.conversions().is_base_of(Some(home), Some(next)))
            {
                base = cur_base.next.get();
                continue;
            }
            let facts = if ptr::eq(next, home) {
                1 | Self::kNonVirtualBasePath
            } else {
                crate::compat::cpp_try!(self.base_path_facts(home, next, 0))
            };
            let shared = cur_base.is_virtual.get() || facts & Self::kVirtualBasePath != 0;
            let only_shared = cur_base.is_virtual.get() || facts & Self::kNonVirtualBasePath == 0;
            let set = crate::compat::cpp_try!(self.conversion_set(next));
            let visible = match set {
                ConversionSet::Cached(bindings) => bindings
                    .iter()
                    .any(|b| b.entity.get().is_some_and(|e| ptr::eq(e, &function.base))),
                ConversionSet::Scratch => {
                    let mut found = false;
                    let mut k = 0;
                    while k < self.conversion_set_scratch_.len() && !found {
                        found = self
                            .conversion_set_scratch_
                            .at(k)
                            .entity
                            .get()
                            .is_some_and(|e| ptr::eq(e, &function.base));
                        k += 1;
                    }
                    found
                }
            };
            if visible && !only_shared {
                return Ok(false);
            }
            hidden = hidden || (!visible && shared);
            base = cur_base.next.get();
        }
        Ok(hidden)
    }

    #[inline(never)]
    pub(super) fn user_conversion(
        &self,
        from: &DraftView<'a, ExprFacts>,
        target: &'a Type,
        out: &mut ConversionDraft<'a>,
        direct: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(from_type) = from.link_ref(|f| &f.r#type) else {
            return Ok(false);
        };
        if from.get().flags() & kOverloadSet != 0
            || Self::NonstaticMemberName(Some(from.get()))
            || IsVoid(from_type)
        {
            return Ok(false);
        }
        let reference = target.is_reference();
        let object = if reference {
            req(target.element_type())
        } else {
            target
        };
        let entity = ClassOfRef(object);
        let source = ClassOfRef(from_type);
        if let Some(entity) = entity
            && source.is_some_and(|s| ptr::eq(s, entity))
        {
            return Ok(false);
        }
        if let Some(entity) = entity
            && (!entity.templ.is_null() || !entity.complete.get())
        {
            crate::compat::cpp_try!(self.require_complete(Some(entity)));
        }
        if let Some(source) = source
            && (!source.templ.is_null() || !source.complete.get())
        {
            crate::compat::cpp_try!(self.require_complete(Some(source)));
        }
        let constructors = entity.is_some_and(|entity| {
            entity.user_declared_constructor.get() || !entity.inherits_constructors.is_null()
        });
        if !constructors && source.is_none_or(|s| !s.has_conversion_functions.get()) {
            return Ok(false);
        }
        if source.is_some()
            && entity.is_some()
            && crate::compat::cpp_try!(self.conversions().is_base_of(entity, source))
        {
            return Ok(false);
        }
        let base = self.user_candidates_.len();
        if reference
            && target.kind == TypeKind::LValueReference
            && let Some(source) = source
            && crate::compat::cpp_try!(
                self.direct_reference_conversion(from, target, source, direct, out)
            )
        {
            return Ok(true);
        }
        if constructors
            && let Some(entity) = entity
            && crate::compat::cpp_try!(self.require_complete(Some(entity)))
            && let Some(entity_scope) = entity.scope.get()
            && !(reference && target.kind == TypeKind::LValueReference && object.cv & kConst == 0)
        {
            let entry = self
                .names_
                .find(entity_scope, req(self.constructor_key_.get()));
            let mut node = entry.and_then(|entry| entry.functions);
            while let Some(current) = node {
                let ctor_node =
                    req(req(current.get_same_link(|n| &n.binding)).get_same_link(|b| &b.entity))
                        .cast::<FunctionEntity>();
                let mut constructor = Some(ctor_node);
                if let Some(ctor) = constructor
                    && ctor.templated.get()
                    && !(ctor.is_explicit.get() && !direct)
                {
                    let pattern = req(ctor.base.r#type.get()).canonical_type();
                    let pattern_params = pattern.param_list();
                    let defaults = ctor.default_arguments_slice();
                    let mut required = 0u32;
                    let mut i = 0;
                    while required < 2 && i < pattern_params.len() {
                        required += u32::from(
                            pattern_params[i].kind != TypeKind::Expansion
                                && defaults.is_none_or(|defaults| defaults[i].is_null()),
                        );
                        i += 1;
                    }
                    constructor = if required < 2 {
                        let deduced =
                            crate::compat::cpp_try!(self.deduce_for_operand(ctor_node, from));
                        crate::compat::cpp_try!(
                            self.inherited_specialization(entity, deduced, 1, 0)
                        )
                    } else {
                        None
                    };
                }
                let Some(constructor) = constructor else {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                };
                let ty = req(constructor.as_ref().base.r#type.get()).canonical_type();
                if (constructor.is_explicit.get() && !direct)
                    || constructor.templated.get()
                    || (ty.param_count() == 0 && !ty.variadic)
                {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                }
                if ty.param_count() == 0 {
                    let mut candidate = UserCandidate {
                        function: constructor,
                        first: ConversionDraft::zeroed(),
                        second: ConversionDraft::zeroed(),
                    };
                    candidate.first.form = ConversionForm::Ellipsis;
                    candidate.first.rank = ConversionRank::Ellipsis;
                    if from.link_ref(|f| &f.r#type).is_some_and(|t| !IsVoid(t)) {
                        crate::compat::cpp_try!(self.user_candidates_.push(candidate));
                    }
                    node = current.get_same_link(|n| &n.next);
                    continue;
                }
                let defaults = constructor.as_ref().default_arguments_slice();
                let mut callable = true;
                let mut i = 1;
                while callable && i < ty.param_count() {
                    callable = defaults.is_some_and(|defaults| !defaults[i as usize].is_null());
                    i += 1;
                }
                let mut candidate = UserCandidate {
                    function: constructor,
                    first: ConversionDraft::zeroed(),
                    second: ConversionDraft::zeroed(),
                };
                if callable {
                    let operand = view_operand(from);
                    if crate::compat::cpp_try!(self.conversions().implicit(
                        &operand,
                        ty.param_list()[0],
                        false,
                        &mut candidate.first,
                    )) {
                        crate::compat::cpp_try!(self.user_candidates_.push(candidate));
                    }
                }
                node = current.get_same_link(|n| &n.next);
            }
        }
        crate::compat::cpp_try!(self.collect_conversion_functions(
            source,
            entity,
            from,
            (target, object),
            reference,
            direct
        ));
        self.select_user_conversion(base, reference, target, object, out)
    }

    fn select_user_conversion(
        &self,
        base: usize,
        reference: bool,
        target: &'a Type,
        object: &'a Type,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let count = self.user_candidates_.len() - base;
        let mut best = 0;
        // Ranking can demand template substitutions. Keep the scratch
        // window by index so a nested append can grow its storage.
        for i in 1..count {
            let first = self.user_candidates_.at(base + i);
            let second = self.user_candidates_.at(base + best);
            if crate::compat::cpp_try!(self.user_candidate_order(
                first.function.as_ref(),
                &first.first,
                &first.second,
                second.function.as_ref(),
                &second.first,
                &second.second,
            )) > 0
            {
                best = i;
            }
        }
        let mut unique = count != 0;
        let mut i = 0;
        while i < count && unique {
            if i != best {
                let first = self.user_candidates_.at(base + best);
                let second = self.user_candidates_.at(base + i);
                unique = crate::compat::cpp_try!(self.user_candidate_order(
                    first.function.as_ref(),
                    &first.first,
                    &first.second,
                    second.function.as_ref(),
                    &second.first,
                    &second.second,
                )) > 0;
            }
            i += 1;
        }
        if !unique {
            self.user_candidates_.truncate(base);
            if count != 0 {
                *out = ConversionDraft::zeroed();
                out.ambiguous = true;
                out.rank = ConversionRank::UserDefined;
                out.target = Some(target);
                out.result = Some(if reference {
                    object
                } else {
                    object.unqualified_type()
                });
            }
            return Ok(false);
        }
        let chosen = self.user_candidates_.at(base + best);
        self.user_candidates_.truncate(base);
        let mut first = chosen.first;
        first.initialization = true;
        *out = ConversionDraft::zeroed();
        out.form = if reference {
            ConversionForm::Reference
        } else {
            ConversionForm::Standard
        };
        out.rank = ConversionRank::UserDefined;
        out.rvalue_reference = reference && target.kind == TypeKind::RValueReference;
        out.target = Some(target);
        out.result = Some(if reference {
            object
        } else {
            object.unqualified_type()
        });
        out.constructor = Some(chosen.function);
        out.argument = Some(crate::compat::cpp_try!(self.intern_conversion(&first)));
        if chosen.function.constructor.get() {
            out.temporary = reference;
        } else {
            let mut second = chosen.second;
            second.initialization = true;
            out.after = Some(crate::compat::cpp_try!(self.intern_conversion(&second)));
            out.temporary = reference && second.temporary;
        }
        Ok(true)
    }

    fn collect_conversion_functions(
        &self,
        source: Option<&'a ClassEntity>,
        entity: Option<&'a ClassEntity>,
        from: &DraftView<'a, ExprFacts>,
        (target, object): (&'a Type, &'a Type),
        reference: bool,
        direct: bool,
    ) -> Result<(), AnalyzerFailure> {
        if let Some(source) = source
            && crate::compat::cpp_try!(self.require_complete(Some(source)))
            && !source.scope.is_null()
        {
            let functions = crate::compat::cpp_try!(self.append_conversion_scratch(source, true));
            let required = if entity.is_some() && !reference {
                object.unqualified_type()
            } else {
                target
            };
            let mut k = functions;
            while k < self.conversion_scratch_.len() {
                let mut func_node = self.conversion_scratch_.at(k);
                let mut function = func_node.as_ref();
                if function.is_explicit.get() && !direct {
                    k += 1;
                    continue;
                }
                if function.templated.get() {
                    let Some(deduced) = crate::compat::cpp_try!(
                        self.deduce_for_conversion(func_node, required, false,)
                    ) else {
                        k += 1;
                        continue;
                    };
                    func_node = deduced;
                    function = deduced.as_ref();
                    if function.is_explicit.get() && !direct {
                        k += 1;
                        continue;
                    }
                }
                let mut candidate = UserCandidate {
                    function: func_node,
                    first: ConversionDraft::zeroed(),
                    second: ConversionDraft::zeroed(),
                };
                if !crate::compat::cpp_try!(self.object_sequence(
                    from,
                    function,
                    true,
                    &mut candidate.first,
                )) {
                    k += 1;
                    continue;
                }
                let mut category = ValueCategory::PRValue;
                let result = Self::result_category(
                    req(req(function.base.r#type.get())
                        .canonical_type()
                        .element_type()),
                    &mut category,
                );
                let produced = Operand {
                    r#type: Some(result),
                    category,
                    flags: 0,
                };
                if let Some(entity) = entity
                    && !reference
                {
                    let made = ClassOfRef(result);
                    if made.is_none_or(|made| !ptr::eq(made, entity))
                        && (made.is_none()
                            || !crate::compat::cpp_try!(
                                self.conversions().is_base_of(Some(entity), made)
                            ))
                    {
                        k += 1;
                        continue;
                    }
                }
                if !crate::compat::cpp_try!(self.conversions().implicit(
                    &produced,
                    target,
                    false,
                    &mut candidate.second,
                )) {
                    k += 1;
                    continue;
                }
                if !function.primary.is_null() && candidate.second.rank != ConversionRank::Exact {
                    k += 1;
                    continue;
                }
                if function.is_explicit.get()
                    && entity.is_none()
                    && candidate.second.second != ValueConversion::None
                {
                    k += 1;
                    continue;
                }
                crate::compat::cpp_try!(self.user_candidates_.push(candidate));
                k += 1;
            }
            self.conversion_scratch_.truncate(functions);
        }

        Ok(())
    }

    pub(super) fn direct_reference_conversion(
        &self,
        from: &DraftView<'a, ExprFacts>,
        target: &'a Type,
        source: &'a ClassEntity,
        direct: bool,
        out: &mut ConversionDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if !crate::compat::cpp_try!(self.require_complete(Some(source))) || source.scope.is_null() {
            return Ok(false);
        }
        let functions = crate::compat::cpp_try!(self.append_conversion_scratch(source, true));
        let mut best: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut best_first = ConversionDraft::zeroed();
        let mut best_second = ConversionDraft::zeroed();
        let mut ambiguous = false;
        let function_reference =
            target.is_reference() && req(target.element_type()).kind == TypeKind::Function;
        let mut k = functions;
        while k < self.conversion_scratch_.len() {
            let mut func_node = self.conversion_scratch_.at(k);
            let mut function = func_node.as_ref();
            if function.templated.get() {
                let tested = if function.is_explicit.get() && !direct {
                    None
                } else {
                    crate::compat::cpp_try!(self.deduce_for_conversion(func_node, target, false,))
                };
                let Some(deduced) = tested else {
                    k += 1;
                    continue;
                };
                func_node = deduced;
                function = deduced.as_ref();
            }
            let returned = req(req(function.base.r#type.get())
                .canonical_type()
                .element_type());
            if (function.is_explicit.get() && !direct)
                || (returned.kind != TypeKind::LValueReference
                    && (!function_reference || returned.kind != TypeKind::RValueReference))
            {
                k += 1;
                continue;
            }
            let mut first = ConversionDraft::zeroed();
            let mut second = ConversionDraft::zeroed();
            if !crate::compat::cpp_try!(self.object_sequence(from, function, true, &mut first)) {
                k += 1;
                continue;
            }
            let produced = Operand {
                r#type: returned.element_type(),
                category: ValueCategory::LValue,
                flags: 0,
            };
            if !crate::compat::cpp_try!(self.conversions().implicit(
                &produced,
                target,
                false,
                &mut second,
            )) || second.temporary
            {
                k += 1;
                continue;
            }
            if !function.primary.is_null() && second.rank != ConversionRank::Exact {
                k += 1;
                continue;
            }
            let order = match best {
                None => 1,
                Some(best_fn) => crate::compat::cpp_try!(self.user_candidate_order(
                    function,
                    &first,
                    &second,
                    best_fn.as_ref(),
                    &best_first,
                    &best_second,
                )),
            };
            if order > 0 {
                best = Some(func_node);
                best_first = first;
                best_second = second;
                ambiguous = false;
            } else if order == 0 {
                ambiguous = true;
            }
            k += 1;
        }
        self.conversion_scratch_.truncate(functions);
        let Some(best) = best else {
            return Ok(false);
        };
        if ambiguous {
            return Ok(false);
        }
        best_first.initialization = true;
        best_second.initialization = true;
        *out = ConversionDraft::zeroed();
        out.form = ConversionForm::Reference;
        out.rank = ConversionRank::UserDefined;
        out.target = Some(target);
        out.result = target.element_type();
        out.constructor = Some(best);
        out.argument = Some(crate::compat::cpp_try!(self.intern_conversion(&best_first)));
        out.after = Some(crate::compat::cpp_try!(
            self.intern_conversion(&best_second)
        ));
        Ok(true)
    }

    pub(super) fn user_candidate_order(
        &self,
        first: &'a FunctionEntity,
        a_first: &ConversionDraft<'a>,
        a_second: &ConversionDraft<'a>,
        second: &'a FunctionEntity,
        b_first: &ConversionDraft<'a>,
        b_second: &ConversionDraft<'a>,
    ) -> Result<i32, AnalyzerFailure> {
        let mut order = crate::compat::cpp_try!(self.conversions().compare(a_first, b_first));
        if order == 0 && !first.constructor.get() && !second.constructor.get() {
            order = crate::compat::cpp_try!(self.conversions().compare(a_second, b_second));
            if a_second.second == ValueConversion::MemberToDerived
                && b_second.second == ValueConversion::MemberToDerived
            {
                let mut ar = req(req(first.base.r#type.get()).canonical_type().element_type());
                let mut br = req(req(second.base.r#type.get())
                    .canonical_type()
                    .element_type());
                if ar.is_reference() {
                    ar = req(ar.element_type());
                }
                if br.is_reference() {
                    br = req(br.element_type());
                }
                let ca = ClassOfRef(req(ar.owner_type()));
                let cb = ClassOfRef(req(br.owner_type()));
                if ca.map(ptr::from_ref) != cb.map(ptr::from_ref) {
                    let rules = self.conversions();
                    order = if crate::compat::cpp_try!(rules.is_base_of(ca, cb)) {
                        -1
                    } else if crate::compat::cpp_try!(rules.is_base_of(cb, ca)) {
                        1
                    } else {
                        0
                    };
                }
            }
        }
        if order == 0
            && let Some(a_target) = a_second.target
            && a_target.is_reference()
            && req(a_target.element_type()).kind == TypeKind::Function
            && !first.constructor.get()
            && !second.constructor.get()
        {
            let target_kind = a_target.kind;
            let a_match = req(req(first.base.r#type.get()).canonical_type().element_type()).kind
                == target_kind;
            let b_match = req(req(second.base.r#type.get())
                .canonical_type()
                .element_type())
            .kind
                == target_kind;
            if a_match != b_match {
                order = if a_match { 1 } else { -1 };
            }
        }
        if order == 0 && first.primary.is_null() != second.primary.is_null() {
            order = if first.primary.is_null() { 1 } else { -1 };
        }
        if order == 0
            && let Some(first_primary) = first.primary.get()
            && let Some(second_primary) = second.primary.get()
            && !ptr::eq(first_primary, second_primary)
            && first.constructor.get() == second.constructor.get()
        {
            if !first.constructor.get() {
                return self.conversion_template_order(first_primary, second_primary);
            }
            return self.function_template_order(first_primary, second_primary, 1, Ordering::Call);
        }
        Ok(order)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn conversion_binding(
        &self,
        source: Option<&'a ClassEntity>,
        function: &'a FunctionEntity,
    ) -> Result<Option<&'a Binding>, AnalyzerFailure> {
        let declared = function.primary.get().unwrap_or(function);
        if let Some(source) = source
            && source.has_conversion_functions.get()
        {
            match crate::compat::cpp_try!(self.conversion_set(source)) {
                ConversionSet::Cached(bindings) => {
                    for &binding in bindings {
                        if let Some(e) = binding.entity.get()
                            && (ptr::eq(e, &function.base) || ptr::eq(e, &declared.base))
                        {
                            return Ok(Some(binding.as_ref()));
                        }
                    }
                }
                ConversionSet::Scratch => {
                    for i in 0..self.conversion_set_scratch_.len() {
                        let binding = self.conversion_set_scratch_.at(i);
                        if let Some(e) = binding.entity.get()
                            && (ptr::eq(e, &function.base) || ptr::eq(e, &declared.base))
                        {
                            return Ok(Some(binding.as_ref()));
                        }
                    }
                }
            }
        }
        let entry = self.names_.find(
            req(function.base.owner.get()),
            req(self.conversion_key_.get()),
        );
        let mut node = entry
            .and_then(|entry| entry.functions)
            .map(ArenaNode::as_ref);
        while let Some(current) = node {
            let binding = req(current.binding.get());
            if let Some(e) = binding.entity.get()
                && (ptr::eq(e, &function.base) || ptr::eq(e, &declared.base))
            {
                return Ok(Some(binding));
            }
            node = current.next.get();
        }
        Ok(None)
    }

    pub(super) fn conversion_subobject(
        &self,
        source: Option<&'a ClassEntity>,
        function: &'a FunctionEntity,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let home = ClassOfRef(req(req(req(function.base.owner.get()).entity.get())
            .r#type
            .get()));
        let (Some(source), Some(home)) = (source, home) else {
            return Ok(true);
        };
        if ptr::eq(home, source)
            || crate::compat::cpp_try!(self.base_path_facts(home, source, location))
                & Self::kBasePathCount
                < 2
        {
            return Ok(true);
        }
        crate::compat::cpp_try!(Self::substitution_error(
            self,
            location,
            Message::new(c"a conversion function of an ambiguous base class subobject"),
            false,
        ));
        Ok(false)
    }

    #[inline(never)]
    pub(super) fn apply_user_conversion(
        &self,
        from: &DraftView<'a, ExprFacts>,
        conversion: &mut ConversionDraft<'a>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let metadata_node = req(conversion.constructor);
        let metadata = metadata_node.as_ref();
        crate::compat::cpp_try!(self.check_not_deleted(metadata, location));
        if metadata.constructor.get() {
            let owner_type = req(req(req(metadata.base.owner.get()).entity.get())
                .r#type
                .get());
            crate::compat::cpp_try!(self.check_abstract_object(Some(owner_type), location));
            crate::compat::cpp_try!(Self::check_special_access(
                self,
                Some(metadata),
                ClassOfRef(owner_type),
                self.expression_scope_.get().map(ArenaNode::as_ref),
                location,
                None,
            ));
            if conversion.form == ConversionForm::Standard
                && let Some(result_ty) = conversion.result
                && let Some(result_cls) = ClassOfRef(result_ty)
            {
                crate::compat::cpp_try!(self.check_final_copy(result_cls, location));
            }
            let ty = req(metadata.base.r#type.get()).canonical_type();
            let parameter = ty.param_list().first().copied();
            let cls = parameter.and_then(|p| ClassOfRef(p));
            if cls.is_some() && !req(parameter).is_reference() {
                crate::compat::cpp_try!(self.check_destruction_in(
                    req(parameter),
                    self.expression_scope_.get().map(ArenaNode::as_ref),
                    location,
                ));
            }
            if let Some(cls) = cls
                && !req(parameter).is_reference()
                && let Some(arg) = conversion.argument
                && arg.form == ConversionForm::Standard
                && arg.constructor.is_null()
            {
                let mut binding = ConversionDraft::zeroed();
                let copy = crate::compat::cpp_try!(self.operand_constructor(
                    cls,
                    req(from.link_ref(|f| &f.r#type)),
                    from.get().category(),
                    ConstructionKind::Copy,
                    location,
                    &mut binding,
                ));
                if let Some(copy) = copy {
                    let mut argument = arg.to_draft();
                    argument.constructor = Some(copy);
                    argument.argument =
                        Some(crate::compat::cpp_try!(self.intern_conversion(&binding)));
                    conversion.argument =
                        Some(crate::compat::cpp_try!(self.intern_conversion(&argument)));
                }
            }
        } else {
            let source = ClassOfRef(req(from.link_ref(|f| &f.r#type)));
            if !crate::compat::cpp_try!(self.conversion_subobject(source, metadata, location)) {
                return Ok(());
            }
            let binding = crate::compat::cpp_try!(self.conversion_binding(source, metadata));
            crate::compat::cpp_try!(Self::check_access(
                self,
                binding,
                source,
                source,
                self.expression_scope_.get().map(ArenaNode::as_ref),
                location,
            ));
            if let Some(arg) = conversion.argument {
                let arg_draft = arg.to_draft();
                crate::compat::cpp_try!(
                    self.check_conversion_access(from, &arg_draft, location, true,)
                );
            }
            if conversion.form == ConversionForm::Standard
                && let Some(target_ty) = conversion.target
                && let Some(cls) = ClassOfRef(target_ty)
            {
                let mut category = ValueCategory::PRValue;
                let result = Self::result_category(
                    req(req(metadata.base.r#type.get())
                        .canonical_type()
                        .element_type()),
                    &mut category,
                );
                let mut binding = ConversionDraft::zeroed();
                let copy = crate::compat::cpp_try!(self.operand_constructor(
                    cls,
                    result,
                    category,
                    ConstructionKind::Direct,
                    location,
                    &mut binding,
                ));
                if let Some(copy) = copy {
                    let mut second = req(conversion.after).to_draft();
                    second.constructor = Some(copy);
                    second.argument =
                        Some(crate::compat::cpp_try!(self.intern_conversion(&binding)));
                    conversion.after =
                        Some(crate::compat::cpp_try!(self.intern_conversion(&second)));
                }
            }
        }
        if self.unevaluated_.get() != 0 && metadata.noexcept_pending.get() {
            crate::compat::cpp_try!(self.function_nothrow(metadata));
        }
        crate::compat::cpp_try!(self.odr_use_node(metadata_node, true, None));
        if !metadata.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        Ok(())
    }

    pub(super) fn operand_constructor(
        &self,
        entity: &'a ClassEntity,
        ty: &'a Type,
        category: ValueCategory,
        kind: ConstructionKind,
        location: u32,
        binding: &mut ConversionDraft<'a>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        if category == ValueCategory::PRValue
            && ptr::eq(ty.unqualified_type(), entity.base.r#type.ptr())
        {
            return Ok(None);
        }
        self.overload_set_.clear();
        let mut chosen = Candidate::zeroed();
        let resolution = {
            let mut set = Vec::new();
            self.overload_set_.swap(&mut set);
            let mut guard = RestoreVec {
                slot: &self.overload_set_,
                saved: set,
            };
            crate::compat::cpp_try!(self.constructor_candidates_for_type(
                entity,
                ty,
                category,
                kind,
                &mut guard.saved,
            ));
            let saved = self.standard_only_.get();
            self.standard_only_.set(true);
            let resolution = crate::compat::cpp_try!(self.resolve_synthetic(
                ty,
                category,
                &guard.saved,
                None,
                &mut chosen,
                Some(entity),
            ));
            self.standard_only_.set(saved);
            resolution
        };
        if resolution != Resolution::Selected {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(
                    c"no unambiguous constructor initializes the class object from the value",
                ),
                false,
            ));
            return Ok(None);
        }
        let selected = req(chosen.function);
        if !req(selected.base.r#type.get())
            .canonical_type()
            .param_list()[0]
            .is_reference()
        {
            return Err(Self::error(
                self,
                location,
                Message::new(
                    c"a class object initialized through a constructor's class parameter is not supported",
                ),
            ));
        }
        crate::compat::cpp_try!(self.check_not_deleted(selected.as_ref(), location));
        crate::compat::cpp_try!(Self::check_special_access(
            self,
            Some(selected.as_ref()),
            Some(entity),
            self.expression_scope_.get().map(ArenaNode::as_ref),
            location,
            None,
        ));
        crate::compat::cpp_try!(self.odr_use_node(selected, true, None));
        if !selected.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        *binding = self.sequences_.at(chosen.first as usize);
        binding.initialization = true;
        Ok(Some(selected))
    }

    pub(super) fn check_final_copy(
        &self,
        entity: &'a ClassEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if self.cxx17_.get() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.implicit_copy_members(entity));
        if entity
            .move_constructor
            .get()
            .is_some_and(|mc| !mc.deleted.get())
        {
            return Ok(());
        }
        let entity_ty = req(entity.base.r#type.get());
        self.overload_set_.clear();
        let mut chosen = Candidate::zeroed();
        let resolution = {
            let mut set = Vec::new();
            self.overload_set_.swap(&mut set);
            let mut guard = RestoreVec {
                slot: &self.overload_set_,
                saved: set,
            };
            crate::compat::cpp_try!(self.constructor_candidates_for_type(
                entity,
                entity_ty,
                ValueCategory::XValue,
                ConstructionKind::Direct,
                &mut guard.saved,
            ));
            let saved = self.standard_only_.get();
            self.standard_only_.set(true);
            let resolution = crate::compat::cpp_try!(self.resolve_synthetic(
                entity_ty,
                ValueCategory::XValue,
                &guard.saved,
                None,
                &mut chosen,
                Some(entity),
            ));
            self.standard_only_.set(saved);
            resolution
        };
        if resolution != Resolution::Selected {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(
                    c"no unambiguous constructor initializes the object from the converted temporary",
                ),
                false,
            ));
            return Ok(());
        }
        let selected = req(chosen.function).as_ref();
        crate::compat::cpp_try!(self.check_not_deleted(selected, location));
        crate::compat::cpp_try!(Self::check_special_access(
            self,
            Some(selected),
            Some(entity),
            self.expression_scope_.get().map(ArenaNode::as_ref),
            location,
            None,
        ));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn convert_class_operand(
        &self,
        expr: Node<'a, Expr>,
        function_node: ArenaNode<'a, FunctionEntity>,
    ) -> Result<&'a ExprFacts, AnalyzerFailure> {
        let function = function_node.as_ref();
        let inner = WithoutParentheses(expr);
        let original = req(inner.get().facts.get());
        let mut category = ValueCategory::PRValue;
        let ty = Self::result_category(
            req(req(function.base.r#type.get())
                .canonical_type()
                .element_type()),
            &mut category,
        );
        let facts_node = crate::compat::cpp_try!(self.new_facts_node(inner, Some(ty), category));
        let facts = facts_node.as_ref();
        facts.set_flags(kUserConverted | kDirectCall);
        facts_node.set_link(|f| &f.entity, Some(function_node.upcast()));
        facts_node.set_tagged_p3(|f| &f.data, Some(original));
        let mut node = expr;
        while !ptr::eq(node.as_ptr(), inner.as_ptr()) {
            self.arena_.set_ast_link(node, |e| &e.facts, Some(facts));
            node = node.cast::<ParenExpr>().get().inner.get();
        }
        let source = ClassOfRef(req(original.r#type.get()));
        if crate::compat::cpp_try!(self.conversion_subobject(source, function, expr.get().location))
        {
            let binding = crate::compat::cpp_try!(self.conversion_binding(source, function));
            crate::compat::cpp_try!(Self::check_access(
                self,
                binding,
                source,
                source,
                self.expression_scope_.get().map(ArenaNode::as_ref),
                expr.get().location,
            ));
        }
        crate::compat::cpp_try!(self.odr_use_node(function_node, true, None));
        if !function.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        if function.is_consteval().get() {
            crate::compat::cpp_try!(self.immediate_invocation(expr, function));
        }
        Ok(facts)
    }

    pub(super) fn convert_to_scalar(
        &self,
        expr: Node<'a, Expr>,
        target: &'a Type,
        direct: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = req(WithoutParentheses(expr).get().facts.get());
        if facts
            .r#type
            .get()
            .is_none_or(|t| t.unqualified_type().kind != TypeKind::Class)
        {
            return Ok(false);
        }
        let mut conversion = ConversionDraft::zeroed();
        if !crate::compat::cpp_try!(self.user_conversion(
            DraftView::from_ref(facts),
            target,
            &mut conversion,
            direct,
        )) || req(conversion.constructor).constructor.get()
        {
            return Ok(false);
        }
        let ctor = req(conversion.constructor);
        crate::compat::cpp_try!(self.check_not_deleted(ctor.as_ref(), expr.get().location));
        crate::compat::cpp_try!(self.convert_class_operand(expr, ctor));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn unique_conversion(
        &self,
        entity: &'a ClassEntity,
        accepts: fn(&Type) -> bool,
        from: Option<&DraftView<'a, ExprFacts>>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let functions = crate::compat::cpp_try!(self.append_conversion_scratch(entity, false));
        let mut found: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut target: Option<&'a Type> = None;
        let mut several = false;
        let mut k = functions;
        while k < self.conversion_scratch_.len() && !several {
            let func_node = self.conversion_scratch_.at(k);
            let function = func_node.as_ref();
            let mut result = req(req(function.base.r#type.get())
                .canonical_type()
                .element_type());
            if result.is_reference() {
                result = req(result.element_type());
            }
            if function.is_explicit.get() || !accepts(result.unqualified_type()) {
                k += 1;
                continue;
            }
            if self.cxx14_.get()
                && let Some(from) = from
            {
                let mut object = ConversionDraft::zeroed();
                if !crate::compat::cpp_try!(self.object_sequence(from, function, true, &mut object))
                {
                    k += 1;
                    continue;
                }
                let result_unqual = result.unqualified_type();
                several = target.is_some_and(|t| !ptr::eq(t, result_unqual));
                target = Some(result_unqual);
            } else {
                several = found.is_some();
            }
            found = Some(func_node);
            k += 1;
        }
        self.conversion_scratch_.truncate(functions);
        if !several && let Some(target) = target {
            let mut conversion = ConversionDraft::zeroed();
            return Ok(
                if crate::compat::cpp_try!(self.user_conversion(
                    req(from),
                    target,
                    &mut conversion,
                    false,
                )) {
                    conversion.constructor
                } else {
                    None
                },
            );
        }
        Ok(if several { None } else { found })
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn conversion_lookup(
        &self,
        cls: &'a ClassEntity,
        target: &'a Type,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionList>>, AnalyzerFailure> {
        let mut bindings: Vec<ArenaNode<'a, Binding>> = Vec::new();
        if cls.has_conversion_functions.get() {
            match crate::compat::cpp_try!(self.conversion_set(cls)) {
                ConversionSet::Cached(slice) => {
                    if !slice.is_empty() {
                        crate::compat::cpp_try!(vector::assign_copy(&mut bindings, slice));
                    }
                }
                ConversionSet::Scratch => {
                    if !self.conversion_set_scratch_.is_empty() {
                        crate::compat::cpp_try!(
                            self.conversion_set_scratch_
                                .assign_tail_to(0, &mut bindings)
                        );
                    }
                }
            }
        }
        let mut head: Option<ArenaNode<'a, FunctionList>> = None;
        let mut tail: Option<ArenaNode<'a, FunctionList>> = None;
        let mut declared: Option<&'a Scope> = None;
        let mut ambiguous = false;
        for &binding in &bindings {
            let function = req(binding.entity.get_as::<FunctionEntity>());
            if function.templated.get()
                || !req(req(function.base.r#type.get())
                    .canonical_type()
                    .element_type())
                .eq_ptr(target)
            {
                continue;
            }
            let binding_decl = binding.as_ref().declared_in.get();
            ambiguous = ambiguous
                || (declared.is_some()
                    && binding_decl.map(ptr::from_ref) != declared.map(ptr::from_ref));
            declared = binding_decl;
            let node = crate::compat::cpp_try!(self.arena_.alloc_node(FunctionList::new(
                crate::compat::arena_link::SameArenaLink::null(),
                crate::compat::arena_link::SameArenaLink::null(),
            )));
            node.set_same_link(|f| &f.binding, Some(binding));
            if let Some(prev) = tail {
                prev.set_same_link(|f| &f.next, Some(node));
            } else {
                head = Some(node);
            }
            tail = Some(node);
        }
        let mut found: Vec<(ArenaNode<'a, FunctionEntity>, ArenaNode<'a, Binding>)> = Vec::new();
        let mut i = 0;
        while head.is_none() && i < bindings.len() {
            let function = req(bindings[i].get_same_link(|b| &b.entity)).cast::<FunctionEntity>();
            let specialization = if function.templated.get() {
                crate::compat::cpp_try!(self.deduce_for_conversion(function, target, true))
            } else {
                None
            };
            if let Some(specialization) = specialization
                && req(req(specialization.base.r#type.get())
                    .canonical_type()
                    .element_type())
                .eq_ptr(target)
            {
                crate::compat::cpp_try!(vector::push(&mut found, (specialization, bindings[i])));
            }
            i += 1;
        }
        for i in 0..found.len() {
            let own = req(found[i].0.base.r#type.get()).canonical_type();
            let mut dominated = false;
            let mut j = 0;
            while j < found.len() && !dominated {
                let other = req(found[j].0.base.r#type.get()).canonical_type();
                dominated = j != i
                    && if found[j].0 == found[i].0 {
                        j < i
                    } else {
                        other.function_cv == own.function_cv
                            && other.r#ref == own.r#ref
                            && crate::compat::cpp_try!(self.conversion_template_order(
                                req(found[j].0.as_ref().primary.get()),
                                req(found[i].0.as_ref().primary.get()),
                            )) > 0
                    };
                j += 1;
            }
            if dominated {
                continue;
            }
            let mut snap = found[i].1.as_ref().snapshot();
            Binding::set_hidden(&snap, true);
            snap.set_same_link(|b| &b.entity, Some(found[i].0.upcast()));
            snap.set_link_ref(|b| &b.r#type, found[i].0.as_ref().base.r#type.get());
            snap.set_same_link(|b| &b.next, None);
            snap.set_same_link(
                |b| &b.declared_in,
                found[i].1.get_same_link(|b| &b.declared_in),
            );
            let binding = crate::compat::cpp_try!(self.arena_.alloc_draft(snap));
            let node = crate::compat::cpp_try!(self.arena_.alloc_node(FunctionList::new(
                crate::compat::arena_link::SameArenaLink::null(),
                crate::compat::arena_link::SameArenaLink::null(),
            )));
            node.set_same_link(|f| &f.binding, Some(binding));
            if let Some(prev) = tail {
                prev.set_same_link(|f| &f.next, Some(node));
            } else {
                head = Some(node);
            }
            tail = Some(node);
        }
        if head.is_none() || ambiguous {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(if ambiguous {
                    c"ambiguous lookup of a conversion-function-id"
                } else {
                    c"no conversion function to the named type"
                }),
                false,
            ));
            return Ok(None);
        }
        Ok(head)
    }

    pub(super) fn folding_condition(&self, expr: Node<'a, Expr>) -> bool {
        if !self.hosted_.get() {
            return false;
        }
        let mut condition = WithoutParentheses(expr);
        loop {
            if let Some(cast) = condition.downcast::<CastExpr>() {
                condition = WithoutParentheses(req(cast.get().operand.get()));
            } else if let Some(fcast) = condition.downcast::<FunctionalCastExpr>()
                && fcast.get().arguments.len() == 1
            {
                condition = WithoutParentheses(req(req(fcast.get().arguments.get(0)).get()));
            } else {
                break;
            }
        }
        condition.kind == ExprKind::Call
            && condition
                .get()
                .facts
                .get()
                .and_then(|facts| facts.entity.get_as::<FunctionEntity>())
                .is_some_and(|func| func.gnu_builtin.get() == GnuBuiltin::ConstantP)
    }

    #[inline(never)]
    pub(super) fn conditional(
        &self,
        expr: Node<'a, ConditionalExpr>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let scope_node = req(scope);
        let cond_expr = req(expr.get().condition.get());
        let Some(condition) =
            crate::compat::cpp_try!(self.typed_value(Some(cond_expr), scope_node))
        else {
            return Ok(None);
        };
        crate::compat::cpp_try!(self.convert_to_bool(cond_expr));
        let (when_true, second) = if let Some(then_expr) = expr.get().then_expr.get() {
            (
                then_expr,
                crate::compat::cpp_try!(self.typed_value(Some(then_expr), scope_node)),
            )
        } else {
            (cond_expr, Some(condition))
        };
        let else_expr = req(expr.get().else_expr.get());
        let third = if second.is_some() {
            crate::compat::cpp_try!(self.typed_value(Some(else_expr), scope_node))
        } else {
            None
        };
        let (Some(second_record), Some(third_record)) = (second, third) else {
            return Ok(None);
        };
        let second_type = req(second_record.r#type.get());
        let third_type = req(third_record.r#type.get());
        if IsVoid(second_type) || IsVoid(third_type) {
            let throws2 = WithoutParentheses(when_true).kind == ExprKind::Throw;
            let throws3 = WithoutParentheses(else_expr).kind == ExprKind::Throw;
            if throws2 != throws3 && !IsVoid(if throws2 { third_type } else { second_type }) {
                let other = if throws2 { else_expr } else { when_true };
                let facts = if throws2 { third_record } else { second_record };
                let facts_type = req(facts.r#type.get());
                if facts.category() != ValueCategory::PRValue
                    && facts_type.kind != TypeKind::Array
                    && facts_type.kind != TypeKind::Function
                {
                    let result = crate::compat::cpp_try!(self.new_facts_node(
                        expr.upcast(),
                        Some(facts_type),
                        facts.category(),
                    ));
                    result.set_flags(facts.flags() & kBitField);
                    return Ok(Some(result.as_ref()));
                }
                let mut ty = crate::compat::cpp_try!(self.decayed(facts));
                if ty.unqualified_type().kind == TypeKind::Class {
                    ty = ty.unqualified_type();
                    self.expression_scope_.set(scope);
                    crate::compat::cpp_try!(self.record_copy(
                        req(ty.entity.get_as::<ClassEntity>()),
                        (ty, other),
                        other.get().location,
                        true,
                        None,
                        true,
                    ));
                } else {
                    crate::compat::cpp_try!(self.convert_operand(other, ty));
                }
                return Ok(Some(
                    crate::compat::cpp_try!(self.new_facts_node(
                        expr.upcast(),
                        Some(ty),
                        ValueCategory::PRValue,
                    ))
                    .as_ref(),
                ));
            }
            if !IsVoid(second_type) || !IsVoid(third_type) {
                let message = if self.c_source_.get() {
                    c"a conditional expression with one void operand is a GNU extension"
                } else {
                    c"only one operand of ?: is void"
                };
                let location = expr.get().base_.location;
                let allow_c_void = if self.c_source_.get() {
                    if let Some(positions) = self.positions_.get() {
                        crate::compat::cpp_try!(positions.allow_gnu_c_extension(location, message))
                    } else {
                        true
                    }
                } else {
                    false
                };
                if !allow_c_void {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(message),
                        false,
                    ));
                    return Ok(None);
                }
            }
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    self.types_.fundamental_ref(FundamentalType::Void),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        if !self.c_source_.get()
            && second_record.category() == third_record.category()
            && second_record.category() != ValueCategory::PRValue
            && ptr::eq(
                second_type.unqualified_type(),
                third_type.unqualified_type(),
            )
            && (second_type.cv & third_type.cv) == second_type.cv.min(third_type.cv)
        {
            let ty = if second_type.cv & !third_type.cv == 0 {
                third_type
            } else {
                second_type
            };
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                second_record.category(),
            ));
            facts.set_flags((second_record.flags() | third_record.flags()) & kBitField);
            return Ok(Some(facts.as_ref()));
        }
        if (second_type.unqualified_type().kind == TypeKind::Class
            || third_type.unqualified_type().kind == TypeKind::Class)
            && !self.c_source_.get()
        {
            if !ptr::eq(
                second_type.unqualified_type(),
                third_type.unqualified_type(),
            ) {
                return self.converted_conditional(expr, scope);
            }
            let ty = if second_type.cv & !third_type.cv == 0 {
                third_type
            } else {
                second_type
            };
            let cls = req(ty.unqualified_type().entity.get_as::<ClassEntity>());
            self.expression_scope_.set(scope);
            crate::compat::cpp_try!(self.record_copy(
                cls,
                (ty, when_true),
                when_true.get().location,
                true,
                None,
                true,
            ));
            crate::compat::cpp_try!(self.record_copy(
                cls,
                (ty, else_expr),
                else_expr.get().location,
                true,
                None,
                true,
            ));
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(ty),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        self.conditional_value(expr, when_true, else_expr, second_record, third_record)
    }

    fn conditional_value(
        &self,
        expr: Node<'a, ConditionalExpr>,
        when_true: Node<'a, Expr>,
        else_expr: Node<'a, Expr>,
        second_record: &'a ExprFacts,
        third_record: &'a ExprFacts,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let left_type = crate::compat::cpp_try!(self.decayed(second_record));
        let right_type = crate::compat::cpp_try!(self.decayed(third_record));
        if left_type.kind == TypeKind::Array || right_type.kind == TypeKind::Array {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                Message::new(c"a non-lvalue array is not a conditional operand in C90"),
                false,
            ));
            return Ok(None);
        }
        let ty = if ptr::eq(left_type, right_type)
            && !(self.c_source_.get() && IsIntegralOrUnscopedEnum(left_type))
        {
            Some(left_type)
        } else if self.c23_.get()
            && left_type.kind == TypeKind::Class
            && right_type.kind == TypeKind::Class
            && self
                .conversions()
                .c_type_compatible(left_type, right_type, false)?
        {
            Some(self.conversions().c_composite_type(left_type, right_type)?)
        } else if (IsArithmetic(left_type)
            || IsIntegralOrUnscopedEnum(left_type)
            || IsComplex(left_type))
            && (IsArithmetic(right_type)
                || IsIntegralOrUnscopedEnum(right_type)
                || IsComplex(right_type))
        {
            Some(crate::compat::cpp_try!(self.usual_arithmetic(
                self.field_promoted(second_record, left_type),
                self.field_promoted(third_record, right_type),
            )))
        } else {
            let second_view = DraftView::from_ref(second_record);
            let third_view = DraftView::from_ref(third_record);
            let mut composite = self.composite_pointer_views(second_view, third_view, false)?;
            if composite.is_none()
                && self.c_source_.get()
                && ((left_type.kind == TypeKind::Pointer
                    && self.note_c_null_constant(else_expr)?)
                    || (right_type.kind == TypeKind::Pointer
                        && self.note_c_null_constant(when_true)?))
            {
                composite = self.composite_pointer_views(second_view, third_view, false)?;
            }
            composite
        };
        let Some(ty) = ty else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                Message::new(c"incompatible operands of ?:"),
                false,
            ));
            return Ok(None);
        };
        crate::compat::cpp_try!(self.convert_operand(when_true, ty));
        crate::compat::cpp_try!(self.convert_operand(else_expr, ty));
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ))
            .as_ref(),
        ))
    }

    #[cold]
    #[inline(never)]
    pub(super) fn converted_conditional(
        &self,
        expr: Node<'a, ConditionalExpr>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        self.expression_scope_.set(scope);
        let then_expr = req(expr.get().then_expr.get());
        let else_expr = req(expr.get().else_expr.get());
        let second = req(then_expr.get().facts.get());
        let third = req(else_expr.get().facts.get());
        let mut to_third = ConversionDraft::zeroed();
        let mut to_second = ConversionDraft::zeroed();
        let third_match =
            crate::compat::cpp_try!(self.conditional_match(then_expr, third, &mut to_third));
        let second_match =
            crate::compat::cpp_try!(self.conditional_match(else_expr, second, &mut to_second));
        if third_match == 0 && second_match == 0 {
            return self.builtin_conditional(expr);
        }
        if third_match != 0 && second_match != 0 {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                Message::new(c"each operand of ?: converts to the other's type"),
                false,
            ));
            return Ok(None);
        }
        let first = third_match != 0;
        let (converted, other, target, mut conversion, matched) = if first {
            (then_expr, else_expr, third, to_third, third_match)
        } else {
            (else_expr, then_expr, second, to_second, second_match)
        };
        let mut ty = req(target.r#type.get());
        if matched <= 2 {
            if matched == 2 {
                crate::compat::cpp_try!(
                    self.convert_class_operand(converted, req(conversion.constructor))
                );
            }
            let now = req(converted.get().facts.get());
            self.expression_scope_.set(scope);
            let now_cls = ClassOfRef(req(now.r#type.get()));
            let ty_cls = ClassOfRef(ty);
            if now_cls.map(ptr::from_ref) != ty_cls.map(ptr::from_ref)
                && !crate::compat::cpp_try!(self.upcast_base(
                    req(now_cls),
                    req(ty_cls),
                    true,
                    expr.get().base_.location,
                ))
            {
                return Ok(None);
            }
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                target.category(),
            ));
            facts.set_flags((now.flags() | target.flags()) & kBitField);
            return Ok(Some(facts.as_ref()));
        }
        let cls = ClassOfRef(ty);
        if matched == 3 {
            let cls = req(cls);
            crate::compat::cpp_try!(self.record_copy(
                cls,
                (ty, then_expr),
                then_expr.get().location,
                true,
                None,
                true,
            ));
            crate::compat::cpp_try!(self.record_copy(
                cls,
                (ty, else_expr),
                else_expr.get().location,
                true,
                None,
                true,
            ));
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(ty),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        let from = req(WithoutParentheses(converted).get().facts.get());
        if cls.is_none() {
            ty = crate::compat::cpp_try!(self.decayed(target));
        }
        conversion.initialization = cls.is_some();
        if conversion.constructor.is_some() {
            crate::compat::cpp_try!(self.apply_user_conversion(
                DraftView::from_ref(from),
                &mut conversion,
                converted.get().location,
            ));
        }
        if conversion
            .constructor
            .is_some_and(|c| c.is_consteval().get())
        {
            crate::compat::cpp_try!(self.check_immediate_conversion(converted, &conversion));
        }
        crate::compat::cpp_try!(self.check_conversion_access(
            DraftView::from_ref(from),
            &conversion,
            converted.get().location,
            true,
        ));
        crate::compat::cpp_try!(self.record_conversion(from, &conversion));
        if let Some(cls) = cls {
            crate::compat::cpp_try!(self.record_copy(
                cls,
                (ty, other),
                other.get().location,
                true,
                None,
                true,
            ));
        } else {
            crate::compat::cpp_try!(self.convert_operand(other, ty));
        }
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ))
            .as_ref(),
        ))
    }

    pub(super) fn conditional_match(
        &self,
        operand: Node<'a, Expr>,
        other: &'a ExprFacts,
        out: &mut ConversionDraft<'a>,
    ) -> Result<u8, AnalyzerFailure> {
        let from = req(operand.get().facts.get());
        let t1 = req(from.r#type.get());
        let t2 = req(other.r#type.get());
        if other.category() != ValueCategory::PRValue {
            let lvalue = other.category() == ValueCategory::LValue;
            let reference = crate::compat::cpp_try!(self.types_.reference(t2, !lvalue));
            let mut binding = ConversionDraft::zeroed();
            if from.category() == other.category()
                && crate::compat::cpp_try!(self.conversions().implicit(
                    &Self::operand_of(from),
                    reference,
                    false,
                    &mut binding,
                ))
                && binding.form == ConversionForm::Reference
                && !binding.temporary
            {
                return Ok(1);
            }
            if ClassOfRef(t1).is_some()
                && crate::compat::cpp_try!(self.user_conversion(
                    DraftView::from_ref(from),
                    reference,
                    &mut binding,
                    false,
                ))
                && !req(binding.constructor).constructor.get()
                && req(req(req(binding.constructor).base.r#type.get())
                    .canonical_type()
                    .element_type())
                .kind
                    == if lvalue {
                        TypeKind::LValueReference
                    } else {
                        TypeKind::RValueReference
                    }
            {
                *out = binding;
                return Ok(2);
            }
        }
        let c1 = ClassOfRef(t1);
        let c2 = ClassOfRef(t2);
        if let Some(c1) = c1
            && let Some(c2) = c2
            && (ptr::eq(c1, c2)
                || crate::compat::cpp_try!(self.conversions().is_base_of(Some(c1), Some(c2)))
                || crate::compat::cpp_try!(self.conversions().is_base_of(Some(c2), Some(c1))))
        {
            return Ok(
                if (ptr::eq(c1, c2)
                    || crate::compat::cpp_try!(self.conversions().is_base_of(Some(c2), Some(c1))))
                    && t2.cv & t1.cv == t1.cv
                {
                    3
                } else {
                    0
                },
            );
        }
        let target: &'a Type = if c2.is_some() {
            t2
        } else if t2.kind == TypeKind::Array {
            crate::compat::cpp_try!(self.types_.pointer(req(t2.element_type())))
        } else if t2.kind == TypeKind::Function {
            crate::compat::cpp_try!(self.types_.pointer(t2))
        } else {
            t2.unqualified_type()
        };
        if IsVoid(t1) {
            return Ok(0);
        }
        if crate::compat::cpp_try!(self.conversions().implicit(
            &Self::operand_of(from),
            target,
            false,
            out,
        )) {
            return Ok(4);
        }
        Ok(
            if crate::compat::cpp_try!(self.user_conversion(
                DraftView::from_ref(from),
                target,
                out,
                false,
            )) {
                4
            } else {
                0
            },
        )
    }

    #[inline(never)]
    pub(super) fn builtin_conditional(
        &self,
        expr: Node<'a, ConditionalExpr>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let operands = [
            req(expr.get().then_expr.get()),
            req(expr.get().else_expr.get()),
        ];
        let base = self.operand_options_.len();
        let mut begin = [base, base];
        let mut size = [0, 0];
        for i in 0..2 {
            begin[i] = self.operand_options_.len();
            let facts = req(operands[i].get().facts.get());
            let source = req(facts.r#type.get());
            let cls = ClassOfRef(source);
            if cls.is_none() {
                let ty: &'a Type = if source.kind == TypeKind::Array {
                    crate::compat::cpp_try!(self.types_.pointer(req(source.element_type())))
                } else if source.kind == TypeKind::Function {
                    crate::compat::cpp_try!(self.types_.pointer(source))
                } else {
                    source.unqualified_type()
                };
                crate::compat::cpp_try!(self.operand_options_.push(ty));
            }
            let functions = self.conversion_scratch_.len();
            if let Some(cls) = cls
                && crate::compat::cpp_try!(self.require_complete(Some(cls)))
            {
                let _ = crate::compat::cpp_try!(self.append_conversion_scratch(cls, false));
            }
            let mut k = functions;
            while k < self.conversion_scratch_.len() {
                let function = self.conversion_scratch_.at(k).as_ref();
                let mut returns = req(req(function.base.r#type.get())
                    .canonical_type()
                    .element_type());
                if returns.is_reference() {
                    returns = req(returns.element_type());
                }
                let result: &'a Type = if returns.kind == TypeKind::Array {
                    crate::compat::cpp_try!(self.types_.pointer(req(returns.element_type())))
                } else if returns.kind == TypeKind::Function {
                    crate::compat::cpp_try!(self.types_.pointer(returns))
                } else {
                    returns.unqualified_type()
                };
                let mut seen = function.is_explicit.get() || ClassOfRef(result).is_some();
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
            self.conversion_scratch_.truncate(functions);
            size[i] = self.operand_options_.len() - begin[i];
        }
        let mut parameters: Vec<&'a Type> = Vec::new();
        let mut sequences: Vec<ConversionDraft<'a>> = Vec::new();
        for left in 0..size[0] {
            for right in 0..size[1] {
                let mut l = self.operand_options_.at(begin[0] + left);
                let mut r = self.operand_options_.at(begin[1] + right);
                let arithmetic = (IsArithmetic(l) || IsIntegralOrUnscopedEnum(l))
                    && (IsArithmetic(r) || IsIntegralOrUnscopedEnum(r));
                if arithmetic {
                    l = self.promoted(l);
                    r = self.promoted(r);
                } else {
                    let mut view0 = DraftVal::<'a, ExprFacts>::zeroed();
                    let mut view1 = DraftVal::<'a, ExprFacts>::zeroed();
                    view0.set_link_ref(|f| &f.r#type, Some(l));
                    view1.set_link_ref(|f| &f.r#type, Some(r));
                    let f0 = req(operands[0].get().facts.get());
                    if ClassOfRef(req(f0.r#type.get())).is_none() {
                        view0.set_flags(f0.flags() & kNullLiteral);
                    }
                    let f1 = req(operands[1].get().facts.get());
                    if ClassOfRef(req(f1.r#type.get())).is_none() {
                        view1.set_flags(f1.flags() & kNullLiteral);
                    }
                    let composite = if ptr::eq(l, r) && IsScopedEnumeration(l) {
                        Some(l)
                    } else {
                        crate::compat::cpp_try!(self.composite_pointer_views(
                            view0.as_view(),
                            view1.as_view(),
                            false,
                        ))
                    };
                    let Some(composite) = composite else {
                        continue;
                    };
                    l = composite;
                    r = composite;
                }
                let mut repeated = false;
                let mut k = 0;
                while k < parameters.len() && !repeated {
                    repeated = ptr::eq(parameters[k], l) && ptr::eq(parameters[k + 1], r);
                    k += 2;
                }
                if repeated {
                    continue;
                }
                let mut first = ConversionDraft::zeroed();
                let mut second = ConversionDraft::zeroed();
                if !crate::compat::cpp_try!(self.implicit_sequence(operands[0], l, &mut first))
                    || !crate::compat::cpp_try!(self.implicit_sequence(operands[1], r, &mut second))
                {
                    continue;
                }
                crate::compat::cpp_try!(vector::push(&mut parameters, l));
                crate::compat::cpp_try!(vector::push(&mut parameters, r));
                crate::compat::cpp_try!(vector::push(&mut sequences, first));
                crate::compat::cpp_try!(vector::push(&mut sequences, second));
            }
        }
        self.operand_options_.truncate(base);
        let order = |x: usize, y: usize| -> Result<i32, AnalyzerFailure> {
            let left =
                crate::compat::cpp_try!(self.conversions().compare(&sequences[x], &sequences[y]));
            let right = crate::compat::cpp_try!(
                self.conversions()
                    .compare(&sequences[x + 1], &sequences[y + 1])
            );
            Ok(if left >= 0 && right >= 0 && (left > 0 || right > 0) {
                1
            } else if left <= 0 && right <= 0 && (left < 0 || right < 0) {
                -1
            } else {
                0
            })
        };
        let mut best = 0;
        let mut k = 2;
        while k < sequences.len() {
            if crate::compat::cpp_try!(order(k, best)) > 0 {
                best = k;
            }
            k += 2;
        }
        let mut unique = !sequences.is_empty();
        let mut k = 0;
        while k < sequences.len() && unique {
            unique = k == best || crate::compat::cpp_try!(order(best, k)) > 0;
            k += 2;
        }
        if !unique {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.get().base_.location,
                Message::new(c"incompatible operands of ?:"),
                false,
            ));
            return Ok(None);
        }
        let ty = if ptr::eq(parameters[best], parameters[best + 1]) {
            parameters[best]
        } else {
            crate::compat::cpp_try!(self.usual_arithmetic(parameters[best], parameters[best + 1]))
        };
        for i in 0..2 {
            let conversion = &sequences[best + i];
            if conversion.rank == ConversionRank::UserDefined
                && let Some(ctor) = conversion.constructor
                && !ctor.constructor.get()
            {
                crate::compat::cpp_try!(
                    self.check_not_deleted(ctor.as_ref(), operands[i].get().location)
                );
                crate::compat::cpp_try!(self.convert_class_operand(operands[i], ctor));
            }
            crate::compat::cpp_try!(self.convert_operand(operands[i], ty));
        }
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ))
            .as_ref(),
        ))
    }
}

trait TypePtrEq {
    fn eq_ptr(&self, other: &Self) -> bool;
}

impl TypePtrEq for Type {
    #[inline(always)]
    fn eq_ptr(&self, other: &Self) -> bool {
        ptr::eq(self, other)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn convert_to_bool(&self, expr: Node<'a, Expr>) -> Result<(), AnalyzerFailure> {
        let boolean = req(self.types_.fundamental_ref(FundamentalType::Bool));
        crate::compat::cpp_try!(self.convert_to_scalar(expr, boolean, true));
        crate::compat::cpp_try!(self.convert_node(expr, boolean, true, true));
        Ok(())
    }

    pub(super) fn check_c_array_pointer_extension(
        &self,
        extension: CArrayPointerExtension,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if self.c_explicit_extension_.get() {
            return Ok(true);
        }
        let new_qualification = extension == CArrayPointerExtension::C23Qualification;
        let message = if new_qualification {
            c"array pointer qualification conversion requires C23"
        } else {
            c"implicit conversion discards qualifiers of a pointed-to array"
        };
        if let Some(positions) = self.positions_.get() {
            if if new_qualification {
                positions.allow_c_extension(location, CEdition::C23, message)?
            } else {
                positions.allow_gnu_c_extension(location, message)?
            } {
                return Ok(true);
            }
        } else {
            return Ok(true);
        }
        self.substitution_error(location, Message::new(message), false)?;
        Ok(false)
    }

    pub(super) fn check_c_pointer_order(
        &self,
        left: &'a Type,
        right: &'a Type,
        composite: &'a Type,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if left.kind == TypeKind::Pointer && right.kind == TypeKind::Pointer {
            let pointee = req(composite.element_type());
            let is_void = IsVoid(pointee);
            if pointee.kind != TypeKind::Function
                && IsVoid(req(left.element_type())) == is_void
                && IsVoid(req(right.element_type())) == is_void
            {
                return Ok(true);
            }
        }
        let message = c"ordered pointer comparison requires pointers to compatible object types";
        if self.c_explicit_extension_.get() {
            return Ok(true);
        }
        if let Some(positions) = self.positions_.get() {
            if crate::compat::cpp_try!(positions.allow_gnu_c_extension(location, message)) {
                return Ok(true);
            }
        } else {
            return Ok(true);
        }
        crate::compat::cpp_try!(Self::substitution_error(
            self,
            location,
            Message::new(message),
            false,
        ));
        Ok(false)
    }
}
