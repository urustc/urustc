//! Translation of dev/src/sema/analyzer_copy.cpp.
//! Copy/move classification, lazy declaration, plans and candidate production.
#![forbid(unsafe_code)]

use super::analysis_records_h::{Candidate, CopyFrame, Resolution};
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_expressions_h::{BracedInitList, Expr, ExprKind};
use super::conversions_cpp::IndirectVirtualBases;
use super::conversions_h::ClassOfRef;
use super::declaration_records_h::ConstructionKind;
use super::entity_records_h::{ClassEntity, Entity, EntityKind, FactState, VariableEntity};
use super::expression_facts_h::{ConversionDraft, ExprFacts, ValueCategory};
use super::function_records_h::{CopyKind, FunctionEntity, SubobjectInit};
use super::fundamental_type_h::FundamentalType;
use super::semantic_graph_h::{Binding, BindingKind, ScopeKind};
use super::semantic_types_h::{Access, RefQualifier, Type, TypeKind, kConst};
use super::token_kind_h::TokenKind;
use super::vtable_records_h::VirtualBaseView;
use crate::compat::arena_h::ArenaNode;
use crate::compat::byte_string::BorrowedCStr;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node};
use crate::compat::reentrant::Slot;
use crate::compat::vector;
use std::ptr;

fn ObjectClass(mut r#type: &Type) -> Option<GraphRef<'_, ClassEntity>> {
    while let Some(element) = r#type.array_element() {
        r#type = element;
    }
    r#type = r#type.unqualified_type();
    if r#type.kind == TypeKind::Class {
        r#type.entity.handle()?.downcast::<ClassEntity>()
    } else {
        None
    }
}

fn ObjectCv(mut r#type: &Type) -> u8 {
    while let Some(element) = r#type.array_element() {
        r#type = element;
    }
    r#type.cv
}

fn IsAssignment(kind: CopyKind) -> bool {
    kind == CopyKind::CopyAssignment || kind == CopyKind::MoveAssignment
}

fn IsMove(kind: CopyKind) -> bool {
    kind == CopyKind::MoveConstructor || kind == CopyKind::MoveAssignment
}

fn UserProvided(function: &FunctionEntity) -> bool {
    !function.implicit.get() && !function.defaulted.get() && !function.deleted.get()
}

fn NothrowCopy(function: &FunctionEntity, nothrow: bool) -> bool {
    nothrow
        && function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_count()
            == 1
}

fn KindBit(kind: CopyKind) -> u8 {
    (1u32 << kind.0 as u32) as u8
}

fn PendingCopyMembers(cls: Option<&ClassEntity>) -> Option<&ClassEntity> {
    cls.filter(|cls| cls.complete.get() && cls.copy_members.get() == FactState::NotStarted)
}

struct SwapOverloadSet<'s, 'a> {
    slot: &'s Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    vec: Vec<ArenaNode<'a, FunctionEntity>>,
}

impl<'s, 'a> SwapOverloadSet<'s, 'a> {
    #[inline(always)]
    fn take(slot: &'s Slot<Vec<ArenaNode<'a, FunctionEntity>>>) -> Self {
        let mut vec = Vec::new();
        slot.swap(&mut vec);
        Self { slot, vec }
    }
}

impl Drop for SwapOverloadSet<'_, '_> {
    #[inline(always)]
    fn drop(&mut self) {
        self.slot.swap(&mut self.vec);
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn copy_kind(&self, function: &FunctionEntity, entity: &ClassEntity) -> CopyKind {
        if function.templated.get() || !function.inherited.is_null() {
            return CopyKind::None;
        }
        if function.base.owner.ptr() != entity.scope.ptr() {
            return CopyKind::None;
        }
        let signature = function.base.r#type.get().must().canonical_type();
        let Some(&parameter) = signature.param_list().first() else {
            return CopyKind::None;
        };
        if function.constructor.get() {
            let Some(referent) = parameter.referee() else {
                return CopyKind::None;
            };
            if ptr::from_ref(referent.unqualified_type()) != entity.base.r#type.ptr().cast_const() {
                return CopyKind::None;
            }
            if signature.param_count() > 1 {
                let Some(defaults) = function.default_arguments_slice() else {
                    return CopyKind::None;
                };
                let mut i = 1u32;
                while i < signature.param_count() {
                    if defaults[i as usize].is_null() {
                        return CopyKind::None;
                    }
                    i = i.wrapping_add(1);
                }
            }
            return if parameter.kind == TypeKind::RValueReference {
                CopyKind::MoveConstructor
            } else {
                CopyKind::CopyConstructor
            };
        }
        if function.base.name.get() != self.assign_key_.get().map_or(ptr::null(), ptr::from_ref)
            || function.is_static.get()
            || signature.param_count() != 1
            || signature.variadic
        {
            return CopyKind::None;
        }
        if parameter.kind == TypeKind::RValueReference {
            let referent = parameter.referee().must();
            return if ptr::from_ref(referent.unqualified_type())
                == entity.base.r#type.ptr().cast_const()
            {
                CopyKind::MoveAssignment
            } else {
                CopyKind::None
            };
        }
        let parameter = if parameter.kind == TypeKind::LValueReference {
            parameter.referee().must()
        } else {
            parameter
        };
        if ptr::from_ref(parameter.unqualified_type()) == entity.base.r#type.ptr().cast_const() {
            CopyKind::CopyAssignment
        } else {
            CopyKind::None
        }
    }

    pub(super) fn implicit_members_for(
        &self,
        scope: &'a super::semantic_graph_h::Scope,
        name: Option<&'a super::identifier_table_h::Identifier>,
    ) -> Result<(), AnalyzerFailure> {
        if scope.kind != ScopeKind::Class {
            return Ok(());
        }
        let Some(cls) = scope.entity.get_as::<ClassEntity>() else {
            return Ok(());
        };
        let name = name.map_or(ptr::null(), ptr::from_ref);
        if name == self.assign_key_.get().map_or(ptr::null(), ptr::from_ref) {
            crate::compat::cpp_try!(self.implicit_copy_members(cls));
        } else if name
            == self
                .conversion_key_
                .get()
                .map_or(ptr::null(), ptr::from_ref)
        {
            crate::compat::cpp_try!(self.closure_conversion(cls, true));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn classify_copy_members(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let mut declared = 0u8;
        let entity_ref = entity.as_ref();
        let scope = entity_ref.scope.get().must();
        let keys = [self.constructor_key_.get(), self.assign_key_.get()];
        for key in keys {
            let Some(key) = key else {
                continue;
            };
            let entry = self.names_.find(scope, key);
            let mut node = entry.and_then(|entry| entry.functions);
            while let Some(current) = node {
                let function = current
                    .get_same_link(|n| &n.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                let fn_ref = function.as_ref();
                let kind = self.copy_kind(fn_ref, entity_ref);
                if kind == CopyKind::None || fn_ref.copy_kind.get() != CopyKind::None {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                }
                fn_ref.copy_kind.set(kind);
                declared |= KindBit(kind);
                if fn_ref.defaulted.get() && !fn_ref.deleted.get() {
                    crate::compat::cpp_try!(self.defaulted_copy_facts(function, entity_ref, kind));
                }
                node = current.get_same_link(|n| &n.next);
            }
        }
        entity_ref.declared_copy_kinds.set(declared);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn implicit_copy_members(
        &self,
        cls: &'a ClassEntity,
    ) -> Result<(), AnalyzerFailure> {
        if cls.copy_members.get() != FactState::NotStarted
            || !cls.complete.get()
            || !self.semantic()
        {
            return Ok(());
        }
        let mut set = Vec::<ArenaNode<'a, FunctionEntity>>::new();
        let mut candidates = Vec::<Candidate<'a>>::new();
        let mut sequences = Vec::<ConversionDraft<'a>>::new();
        self.overload_set_.swap(&mut set);
        self.candidates_.swap(&mut candidates);
        self.sequences_.swap(&mut sequences);
        let saved_direct = self.direct_class_.get();
        self.direct_class_.set(None);
        let base = self.copy_frames_.len();
        cls.copy_members.set(FactState::InProgress);
        crate::compat::cpp_try!(self.copy_frames_.push(CopyFrame {
            entity: self.class_node(cls),
            base: cls.bases.get(),
            member: cls.members.get(),
        }));
        while self.copy_frames_.len() > base {
            let top = self.copy_frames_.len() - 1;
            let mut frame = self.copy_frames_.at(top);
            let mut next: Option<&'a ClassEntity> = None;
            while next.is_none() {
                let Some(edge) = frame.base else {
                    break;
                };
                next = PendingCopyMembers(Some(edge.class()));
                frame.base = edge.next.get();
            }
            while next.is_none() {
                let Some(member) = frame.member else {
                    break;
                };
                let ty = member.variable.get().must().r#type.get().must();
                next = if ty.is_reference() {
                    None
                } else {
                    PendingCopyMembers(ObjectClass(ty).map(GraphRef::get))
                };
                frame.member = member.next.get();
            }
            self.copy_frames_.set_at(top, frame);
            if let Some(next) = next {
                next.copy_members.set(FactState::InProgress);
                crate::compat::cpp_try!(self.copy_frames_.push(CopyFrame {
                    entity: self.class_node(next),
                    base: next.bases.get(),
                    member: next.members.get(),
                }));
                continue;
            }
            let done = frame.entity;
            self.copy_frames_.pop();
            crate::compat::cpp_try!(self.declare_implicit_copy_members(done));
            done.copy_members.set(FactState::Done);
        }
        self.direct_class_.set(saved_direct);
        self.overload_set_.swap(&mut set);
        self.candidates_.swap(&mut candidates);
        self.sequences_.swap(&mut sequences);
        Ok(())
    }

    pub(super) fn declare_implicit_copy_members(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.as_ref();
        let declared = entity_ref.declared_copy_kinds.get();
        let copy_constructor = declared & KindBit(CopyKind::CopyConstructor) != 0;
        let move_constructor = declared & KindBit(CopyKind::MoveConstructor) != 0;
        let copy_assignment = declared & KindBit(CopyKind::CopyAssignment) != 0;
        let move_assignment = declared & KindBit(CopyKind::MoveAssignment) != 0;
        let destructor = entity_ref
            .destructor
            .get()
            .is_some_and(|dtor| !dtor.implicit.get());
        let moves = move_constructor || move_assignment;
        let closure = self.graph_.closure_call(entity_ref).is_some();
        let undeclared = !copy_constructor
            && !move_constructor
            && !copy_assignment
            && !move_assignment
            && !destructor;
        let none = undeclared && !closure;
        if !copy_constructor {
            let member = crate::compat::cpp_try!(self.implicit_copy_member(
                entity,
                CopyKind::CopyConstructor,
                moves
            ));
            entity.set_same_link(|e| &e.copy_constructor, member);
        }
        if undeclared && (!closure || self.cxx14_.get()) {
            let member = crate::compat::cpp_try!(self.implicit_copy_member(
                entity,
                CopyKind::MoveConstructor,
                false
            ));
            entity.set_same_link(|e| &e.move_constructor, member);
        }
        if !copy_assignment {
            let member = crate::compat::cpp_try!(self.implicit_copy_member(
                entity,
                CopyKind::CopyAssignment,
                moves || closure
            ));
            entity.set_same_link(|e| &e.copy_assignment, member);
        }
        if none {
            let member = crate::compat::cpp_try!(self.implicit_copy_member(
                entity,
                CopyKind::MoveAssignment,
                false
            ));
            entity.set_same_link(|e| &e.move_assignment, member);
        }
        let assignments = [
            if copy_assignment {
                None
            } else {
                entity.get_same_link(|e| &e.copy_assignment)
            },
            if none {
                entity.get_same_link(|e| &e.move_assignment)
            } else {
                None
            },
        ];
        let scope_node = entity.get_same_link(|e| &e.scope).must();
        let scope = scope_node.as_ref();
        for function in assignments.into_iter().flatten() {
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Function,
                self.assign_key_.get(),
                Some(function.upcast()),
                function.as_ref().signature.get(),
            ));
            Binding::set_hidden(binding.as_ref(), true);
            binding.set_same_link(|b| &b.declared_in, Some(scope_node));
            binding.access.set(Access::Public);
            crate::compat::cpp_try!(self.names_.declare(scope, binding));
        }
        Ok(())
    }

    pub(super) fn implicit_copy_member(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        kind: CopyKind,
        deleted: bool,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let assignment = IsAssignment(kind);
        let entity_ref = entity.as_ref();
        let mut cv = 0;
        if !IsMove(kind) && crate::compat::cpp_try!(self.const_copy_source(entity_ref, assignment))
        {
            cv = kConst;
        }
        let entity_type = entity_ref.base.r#type.get().must();
        let qualified = crate::compat::cpp_try!(self.types_.qualified(entity_type, cv));
        let parameter = crate::compat::cpp_try!(self.types_.reference(qualified, IsMove(kind)));
        let result = if assignment {
            crate::compat::cpp_try!(self.types_.reference(entity_type, false))
        } else {
            self.types_.fundamental_ref(FundamentalType::Void).must()
        };
        let ty = crate::compat::cpp_try!(self.types_.function(
            result,
            &[parameter],
            false,
            0,
            RefQualifier::None,
        ));
        let function = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            if assignment {
                self.assign_key_.get()
            } else {
                self.constructor_key_.get()
            },
            entity.get_same_link(|c| &c.scope),
            Some(ty),
        ));
        let label = if assignment {
            Some(BorrowedCStr::new(c"operator="))
        } else if let Some(name) = entity_ref.base.name.borrow() {
            Some(BorrowedCStr::new(name.spelling_cstr()))
        } else if let Some(local) = entity_ref.local_label.as_cstr() {
            Some(BorrowedCStr::new(local))
        } else {
            entity_ref.label.as_cstr().map(BorrowedCStr::new)
        };
        function.set_cstr_link(|f| &f.label, label);
        let signature = crate::compat::cpp_try!(self.signature_of(ty));
        function.set_link_ref(|f| &f.signature, Some(signature));
        function.member.set(true);
        function.constructor.set(!assignment);
        function.is_operator.set(assignment);
        if assignment {
            function.operator_token.set(TokenKind::OP_ASS);
        }
        function.implicit.set(true);
        function.defined.set(true);
        function.is_inline.set(true);
        function.inline_member.set(true);
        function.copy_kind.set(kind);
        function.deleted.set(deleted);
        if !deleted {
            crate::compat::cpp_try!(self.defaulted_copy_facts(function, entity_ref, kind));
        }
        if function.deleted.get() && IsMove(kind) {
            return Ok(None);
        }
        Ok(Some(function))
    }

    pub(super) fn const_copy_source(
        &self,
        entity: &'a ClassEntity,
        assignment: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let mut next_base = entity.bases.get();
        while let Some(base) = next_base {
            if !crate::compat::cpp_try!(self.accepts_const_source(base.class(), assignment)) {
                return Ok(false);
            }
            next_base = base.next.get();
        }
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let ty = member.variable.get().must().r#type.get().must();
            let cls = if ty.is_reference() {
                None
            } else {
                ObjectClass(ty).map(GraphRef::get)
            };
            if let Some(cls) = cls
                && !crate::compat::cpp_try!(self.accepts_const_source(cls, assignment))
            {
                return Ok(false);
            }
            next_member = member.next.get();
        }
        Ok(true)
    }

    pub(super) fn accepts_const_source(
        &self,
        entity: &'a ClassEntity,
        assignment: bool,
    ) -> Result<bool, AnalyzerFailure> {
        crate::compat::cpp_try!(self.implicit_copy_members(entity));
        let implicit = if assignment {
            entity.copy_assignment.get()
        } else {
            entity.copy_constructor.get()
        };
        if let Some(implicit) = implicit {
            let parameter = implicit
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_list()[0];
            return Ok(parameter.element_type().must().cv & kConst != 0);
        }
        let wanted = if assignment {
            CopyKind::CopyAssignment
        } else {
            CopyKind::CopyConstructor
        };
        let key = if assignment {
            self.assign_key_.get()
        } else {
            self.constructor_key_.get()
        };
        let entry = entity
            .scope
            .get()
            .and_then(|scope| key.and_then(|key| self.names_.find(scope, key)));
        let mut node = entry
            .and_then(|entry| entry.functions)
            .map(ArenaNode::as_ref);
        while let Some(current) = node {
            let function = current
                .binding
                .get()
                .must()
                .entity
                .get_as::<FunctionEntity>()
                .must();
            if function.copy_kind.get() != wanted {
                node = current.next.get();
                continue;
            }
            let parameter = function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_list()[0];
            if !parameter.is_reference() || parameter.element_type().must().cv & kConst != 0 {
                return Ok(true);
            }
            node = current.next.get();
        }
        Ok(false)
    }

    #[inline(never)]
    pub(super) fn defaulted_copy_facts(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        entity_ref: &'a ClassEntity,
        kind: CopyKind,
    ) -> Result<(), AnalyzerFailure> {
        let assignment = IsAssignment(kind);
        let function_ref = function.as_ref();
        let parameter = function_ref
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_list()[0];
        let source_cv = parameter.element_type().must().cv;
        let count = entity_ref
            .base_count
            .get()
            .wrapping_add(entity_ref.member_count.get())
            .wrapping_add(if assignment {
                0
            } else {
                IndirectVirtualBases(entity_ref)
            });
        let inits = crate::compat::cpp_try!(
            self.arena_
                .alloc_zeroed_cell_array::<SubobjectInit>(count as usize)
        );
        let mut deleted = false;
        let mut trivial = !entity_ref.dynamic.get() && !UserProvided(function_ref);
        let mut nothrow = true;
        let union_class = entity_ref.key.get() == TokenKind::KW_UNION;
        let mut index = 0usize;
        let mut base = entity_ref.bases.get();
        while let Some(current) = base {
            let init = inits.node_at(index);
            index += 1;
            init.set_link_ref(|i| &i.base, Some(current));
            let cls_ref = current.class();
            trivial = trivial && !current.is_virtual.get();
            let selected = crate::compat::cpp_try!(self.subobject_copy(
                cls_ref,
                kind,
                (source_cv, 0),
                Some(entity_ref),
                Some(&mut deleted),
                (ConstructionKind::Direct, false),
            ));
            init.set_link(|i| &i.constructor, selected);
            crate::compat::cpp_try!(self.copy_parameter(
                init,
                cls_ref,
                kind,
                source_cv,
                entity_ref,
                &mut deleted,
            ));
            if !assignment
                && let Some(dtor) = cls_ref.destructor.get()
                && !crate::compat::cpp_try!(
                    self.subobject_destructor_usable(dtor, cls_ref, entity_ref, false)
                )
            {
                deleted = true;
            }
            base = current.next.get();
        }
        let mut member = entity_ref.members.get();
        while let Some(current) = member {
            let init = inits.node_at(index);
            index += 1;
            init.set_link_ref(|i| &i.member, Some(current));
            let ty = current.variable.get().must().r#type.get().must();
            if ty.is_reference() {
                deleted = deleted
                    || assignment
                    || (kind == CopyKind::CopyConstructor && ty.kind == TypeKind::RValueReference);
                member = current.next.get();
                continue;
            }
            let Some(cls_handle) = ObjectClass(ty) else {
                if assignment && ObjectCv(ty) & kConst != 0 {
                    deleted = true;
                }
                member = current.next.get();
                continue;
            };
            let cls_ref = cls_handle.get();
            let is_mutable = current
                .variable
                .get_as::<VariableEntity>()
                .is_some_and(|variable| variable.is_mutable.get());
            let cv = ObjectCv(ty) | if is_mutable { 0 } else { source_cv };
            let selected = crate::compat::cpp_try!(self.subobject_copy(
                cls_ref,
                kind,
                (cv, ObjectCv(ty)),
                Some(entity_ref),
                Some(&mut deleted),
                (ConstructionKind::Direct, true),
            ));
            if assignment && ObjectCv(ty) & kConst != 0 {
                deleted = true;
            }
            if union_class && selected.is_some_and(|s| !s.trivial.get()) {
                deleted = true;
            }
            let anonymous = cls_ref
                .storage
                .get()
                .is_some_and(|storage| storage.entity.ptr() == current.variable.ptr());
            if !assignment
                && !anonymous
                && let Some(dtor) = cls_ref.destructor.get()
                && !crate::compat::cpp_try!(
                    self.subobject_destructor_usable(dtor, cls_ref, entity_ref, true)
                )
            {
                deleted = true;
            }
            init.set_link(|i| &i.constructor, selected);
            crate::compat::cpp_try!(self.copy_parameter(
                init,
                cls_ref,
                kind,
                cv,
                entity_ref,
                &mut deleted,
            ));
            if let Some(selected) = selected {
                let selected_ref = selected.as_ref();
                trivial = trivial && selected_ref.trivial.get();
                nothrow = nothrow
                    && NothrowCopy(
                        selected_ref,
                        crate::compat::cpp_try!(self.function_nothrow(selected_ref)),
                    );
            }
            member = current.next.get();
        }
        if !assignment {
            for virtual_base in VirtualBaseView(entity_ref) {
                if virtual_base.direct {
                    continue;
                }
                let base = virtual_base.base_record();
                let init = inits.node_at(index);
                index += 1;
                init.set_link_ref(|i| &i.base, Some(base));
                let cls_ref = base.class();
                trivial = false;
                let selected = crate::compat::cpp_try!(self.subobject_copy(
                    cls_ref,
                    kind,
                    (source_cv, 0),
                    Some(entity_ref),
                    Some(&mut deleted),
                    (ConstructionKind::Direct, false),
                ));
                init.set_link(|i| &i.constructor, selected);
                if let Some(dtor) = cls_ref.destructor.get()
                    && !crate::compat::cpp_try!(
                        self.subobject_destructor_usable(dtor, cls_ref, entity_ref, false)
                    )
                {
                    deleted = true;
                }
            }
        }
        let base_count = entity_ref.base_count.get() as usize;
        let base_and_member_count = entity_ref
            .base_count
            .get()
            .wrapping_add(entity_ref.member_count.get())
            as usize;
        for (i, init) in inits.as_slice().iter().enumerate() {
            if (i < base_count || i >= base_and_member_count)
                && let Some(constructor) = init.constructor.get()
            {
                trivial = trivial && constructor.trivial.get();
                nothrow = nothrow
                    && NothrowCopy(
                        constructor,
                        crate::compat::cpp_try!(self.function_nothrow(constructor)),
                    );
            }
            if let Some(copy) = init.parameter_copy.get() {
                nothrow = nothrow
                    && NothrowCopy(copy, crate::compat::cpp_try!(self.function_nothrow(copy)));
            }
        }
        function.set_packed_cell_slice(|f| &f.inits, inits);
        function_ref.trivial.set(trivial);
        if !function_ref.exception_spec.get()
            && (function_ref.implicit.get() || function_ref.defaulted.get())
        {
            function_ref.nothrow.set(nothrow);
        }
        function_ref
            .deleted
            .set(function_ref.deleted.get() || deleted);
        Ok(())
    }

    fn copy_parameter(
        &self,
        init: ArenaNode<'a, SubobjectInit>,
        cls: &'a ClassEntity,
        kind: CopyKind,
        cv: u8,
        from: &'a ClassEntity,
        deleted: &mut bool,
    ) -> Result<(), AnalyzerFailure> {
        let selected = init.as_ref().constructor.get();
        if !IsAssignment(kind) {
            return Ok(());
        }
        let Some(selected) = selected else {
            return Ok(());
        };
        let parameter = selected
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_list()[0];
        if parameter.is_reference()
            || ptr::from_ref(parameter.unqualified_type()) != cls.base.r#type.ptr().cast_const()
        {
            return Ok(());
        }
        let construction = if IsMove(kind) {
            CopyKind::MoveConstructor
        } else {
            CopyKind::CopyConstructor
        };
        let copy = crate::compat::cpp_try!(self.subobject_copy(
            cls,
            construction,
            (cv, 0),
            Some(from),
            Some(deleted),
            (ConstructionKind::Copy, false),
        ));
        init.set_link(|i| &i.parameter_copy, copy);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn subobject_copy(
        &self,
        cls_ref: &'a ClassEntity,
        kind: CopyKind,
        (cv, object_cv): (u8, u8),
        from: Option<&'a ClassEntity>,
        mut deleted: Option<&mut bool>,
        (construction, member): (ConstructionKind, bool),
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let cls_ty = cls_ref.base.r#type.get().must();
        let source_ty = crate::compat::cpp_try!(self.types_.qualified(cls_ty, cv));
        let source_category = if IsMove(kind) {
            ValueCategory::XValue
        } else {
            ValueCategory::LValue
        };
        let mut set = SwapOverloadSet::take(&self.overload_set_);
        set.vec.clear();
        let assignment = IsAssignment(kind);
        let mut object_draft = DraftVal::<'a, ExprFacts>::zeroed();
        if assignment {
            let obj_ty = crate::compat::cpp_try!(self.types_.qualified(cls_ty, object_cv));
            object_draft.set_link_ref(|f| &f.r#type, Some(obj_ty));
            object_draft.set_category(ValueCategory::LValue);
            crate::compat::cpp_try!(self.assignment_candidates(cls_ref, &mut set.vec));
        } else {
            crate::compat::cpp_try!(self.constructor_candidates_for_type(
                cls_ref,
                source_ty,
                source_category,
                construction,
                &mut set.vec,
            ));
        }
        let object = assignment.then(|| object_draft.as_view());
        let mut chosen = Candidate::zeroed();
        let resolved = !set.vec.is_empty()
            && crate::compat::cpp_try!(self.resolve_synthetic(
                source_ty,
                source_category,
                &set.vec,
                object,
                &mut chosen,
                if assignment { None } else { Some(cls_ref) },
            )) == Resolution::Selected;
        drop(set);
        let Some(selected) = chosen.function.filter(|f| resolved && !f.deleted.get()) else {
            if let Some(d) = deleted.as_deref_mut() {
                *d = true;
            }
            return Ok(None);
        };
        let selected_ref = selected.as_ref();
        if !selected_ref.implicit.get()
            && let Some(scope) = cls_ref.scope.get()
        {
            let declaration: *const Entity = if !selected_ref.primary.is_null() {
                selected_ref.primary.ptr().cast()
            } else {
                ptr::from_ref(selected_ref).cast()
            };
            let key = if assignment {
                self.assign_key_.get()
            } else {
                self.constructor_key_.get()
            };
            let entry = key.and_then(|key| self.names_.find(scope, key));
            let mut node = entry
                .and_then(|entry| entry.functions)
                .map(ArenaNode::as_ref);
            while let Some(current) = node {
                let binding = current.binding.get().must();
                if binding.entity.ptr().cast_const() != declaration {
                    node = current.next.get();
                    continue;
                }
                let mut via: Option<&'a ClassEntity> = None;
                let acted = if member { Some(cls_ref) } else { from };
                if !crate::compat::cpp_try!(Self::accessible(
                    self,
                    (cls_ref, cls_ref, binding.access.get()),
                    from.and_then(|f| f.scope.get()),
                    Some(&mut via),
                    0,
                    None,
                )) {
                    if let Some(d) = deleted.as_deref_mut() {
                        *d = true;
                    }
                } else if let Some(via) = via
                    && acted.is_none_or(|acted| !ptr::eq(via, acted))
                    && !crate::compat::cpp_try!(self.conversions().is_base_of(Some(via), acted))
                    && let Some(d) = deleted.as_deref_mut()
                {
                    *d = true;
                }
                node = current.next.get();
            }
        }
        Ok(Some(selected))
    }

    #[inline(never)]
    pub(super) fn constructor_candidates(
        &self,
        entity: Option<&'a ClassEntity>,
        arguments: &[Option<Node<'a, Expr>>],
        kind: ConstructionKind,
        set: &mut Vec<ArenaNode<'a, FunctionEntity>>,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.must();
        let mut possible_copy = true;
        if arguments.len() == 1
            && kind != ConstructionKind::Converting
            && let Some(first_arg) = arguments[0]
            && first_arg.kind != ExprKind::BracedInit
            && let Some(facts) = first_arg.get().facts.get()
            && let Some(ty) = facts.r#type.get()
        {
            possible_copy = if let Some(source) = ClassOfRef(ty) {
                ptr::eq(source, entity_ref)
                    || !source.complete.get()
                    || source.has_conversion_functions.get()
                    || crate::compat::cpp_try!(
                        self.conversions()
                            .is_base_of(Some(entity_ref), Some(source))
                    )
            } else {
                false
            };
        }
        let mut copy_source = if arguments.len() == 1 {
            arguments[0]
        } else {
            None
        };
        if let Some(src) = copy_source
            && let Some(nested) = src.downcast::<BracedInitList>()
            && (kind == ConstructionKind::DirectList || kind == ConstructionKind::CopyList)
        {
            copy_source = if nested.get().elements.len() == 1
                && let Some(elem) = nested.get().elements.get(0).and_then(|c| c.get())
                && elem.kind != ExprKind::BracedInit
                && crate::compat::cpp_try!(self.same_class_source(entity_ref, elem))
            {
                Some(elem)
            } else {
                None
            };
        }
        let copies = possible_copy
            && copy_source.is_some()
            && kind != ConstructionKind::Converting
            && (kind == ConstructionKind::Direct
                || kind == ConstructionKind::DirectList
                || kind == ConstructionKind::CopyList
                || crate::compat::cpp_try!(self.same_class_source(entity_ref, copy_source.must())));
        if copies {
            crate::compat::cpp_try!(self.implicit_copy_members(entity_ref));
        }
        self.candidate_epoch_
            .set(self.candidate_epoch_.get().wrapping_add(1));
        let mark = self.candidate_epoch_.get();
        let converting = kind == ConstructionKind::Copy || kind == ConstructionKind::Converting;
        self.converting_only_.set(false);
        let entry = self.names_.find(
            entity_ref.scope.get().must(),
            self.constructor_key_.get().must(),
        );
        if let Some(entry) = entry {
            let mut node = entry.functions;
            while let Some(current) = node {
                let function = current
                    .get_same_link(|n| &n.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                if function.candidate_mark.get() == mark
                    || (converting && function.is_explicit.get())
                {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                }
                function.candidate_mark.set(mark);
                crate::compat::cpp_try!(vector::push(set, function));
                self.converting_only_
                    .set(self.converting_only_.get() || (converting && function.templated.get()));
                node = current.get_same_link(|n| &n.next);
            }
        }
        let mut class_node_cache: Option<ArenaNode<'a, ClassEntity>> = None;
        let mut get_class_node = || {
            *class_node_cache.get_or_insert_with(|| {
                self.types_
                    .class_node(entity_ref.base.r#type.get().must())
                    .must()
            })
        };
        if !entity_ref.user_declared_constructor.get()
            && arguments.is_empty()
            && crate::compat::cpp_try!(self.implicit_constructor(entity_ref)).is_some()
            && !entity_ref.default_constructor.is_null()
            && let Some(implicit) = get_class_node().get_same_link(|c| &c.default_constructor)
        {
            crate::compat::cpp_try!(vector::push(set, implicit));
        }
        if copies {
            if !entity_ref.copy_constructor.is_null()
                && let Some(copy_ctor) = get_class_node().get_same_link(|c| &c.copy_constructor)
            {
                crate::compat::cpp_try!(vector::push(set, copy_ctor));
            }
            if !entity_ref.move_constructor.is_null()
                && let Some(move_ctor) = get_class_node().get_same_link(|c| &c.move_constructor)
            {
                crate::compat::cpp_try!(vector::push(set, move_ctor));
            }
        }
        Ok(())
    }

    pub(super) fn constructor_candidates_for_type(
        &self,
        entity_ref: &'a ClassEntity,
        ty: &'a Type,
        _category: ValueCategory,
        kind: ConstructionKind,
        set: &mut Vec<ArenaNode<'a, FunctionEntity>>,
    ) -> Result<(), AnalyzerFailure> {
        let possible_copy = if kind != ConstructionKind::Converting {
            if let Some(source) = ClassOfRef(ty) {
                ptr::eq(source, entity_ref)
                    || !source.complete.get()
                    || source.has_conversion_functions.get()
                    || crate::compat::cpp_try!(
                        self.conversions()
                            .is_base_of(Some(entity_ref), Some(source))
                    )
            } else {
                false
            }
        } else {
            true
        };
        let copies = possible_copy
            && kind != ConstructionKind::Converting
            && (kind == ConstructionKind::Direct
                || kind == ConstructionKind::DirectList
                || kind == ConstructionKind::CopyList
                || match ClassOfRef(ty) {
                    Some(from) => {
                        ptr::eq(from, entity_ref)
                            || crate::compat::cpp_try!(
                                self.conversions().is_base_of(Some(entity_ref), Some(from))
                            )
                    }
                    None => false,
                });
        if copies {
            crate::compat::cpp_try!(self.implicit_copy_members(entity_ref));
        }
        self.candidate_epoch_
            .set(self.candidate_epoch_.get().wrapping_add(1));
        let mark = self.candidate_epoch_.get();
        let converting = kind == ConstructionKind::Copy || kind == ConstructionKind::Converting;
        self.converting_only_.set(false);
        let entry = self.names_.find(
            entity_ref.scope.get().must(),
            self.constructor_key_.get().must(),
        );
        if let Some(entry) = entry {
            let mut node = entry.functions;
            while let Some(current) = node {
                let function = current
                    .get_same_link(|n| &n.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                if function.candidate_mark.get() == mark
                    || (converting && function.is_explicit.get())
                {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                }
                function.candidate_mark.set(mark);
                crate::compat::cpp_try!(vector::push(set, function));
                self.converting_only_
                    .set(self.converting_only_.get() || (converting && function.templated.get()));
                node = current.get_same_link(|n| &n.next);
            }
        }
        if copies
            && (!entity_ref.copy_constructor.is_null() || !entity_ref.move_constructor.is_null())
        {
            let class_node = self
                .types_
                .class_node(entity_ref.base.r#type.get().must())
                .must();
            if let Some(copy_ctor) = class_node.get_same_link(|c| &c.copy_constructor) {
                crate::compat::cpp_try!(vector::push(set, copy_ctor));
            }
            if let Some(move_ctor) = class_node.get_same_link(|c| &c.move_constructor) {
                crate::compat::cpp_try!(vector::push(set, move_ctor));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn assignment_candidates(
        &self,
        entity_ref: &'a ClassEntity,
        set: &mut Vec<ArenaNode<'a, FunctionEntity>>,
    ) -> Result<(), AnalyzerFailure> {
        crate::compat::cpp_try!(self.implicit_copy_members(entity_ref));
        self.candidate_epoch_
            .set(self.candidate_epoch_.get().wrapping_add(1));
        let mark = self.candidate_epoch_.get();
        let entry = entity_ref.scope.get().and_then(|scope| {
            self.assign_key_
                .get()
                .and_then(|key| self.names_.find(scope, key))
        });
        if let Some(entry) = entry {
            let mut node = entry.functions;
            while let Some(current) = node {
                let function = current
                    .get_same_link(|n| &n.binding)
                    .must()
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<FunctionEntity>();
                if function.candidate_mark.get() == mark || !function.member.get() {
                    node = current.get_same_link(|n| &n.next);
                    continue;
                }
                function.candidate_mark.set(mark);
                crate::compat::cpp_try!(vector::push(set, function));
                node = current.get_same_link(|n| &n.next);
            }
        }
        let need_copy = entity_ref
            .copy_assignment
            .get()
            .is_some_and(|copy| copy.candidate_mark.get() != mark);
        let need_move = entity_ref
            .move_assignment
            .get()
            .is_some_and(|movement| movement.candidate_mark.get() != mark);
        if need_copy || need_move {
            let cls_node = self
                .types_
                .class_node(entity_ref.base.r#type.get().must())
                .must();
            if need_copy && let Some(copy) = cls_node.get_same_link(|c| &c.copy_assignment) {
                crate::compat::cpp_try!(vector::push(set, copy));
            }
            if need_move && let Some(movement) = cls_node.get_same_link(|c| &c.move_assignment) {
                crate::compat::cpp_try!(vector::push(set, movement));
            }
        }
        Ok(())
    }
}
