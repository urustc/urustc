//! Translation of dev/src/sema/analyzer_access.cpp.
//! Member access, qualified declaration context, friendship and deferred checks.
#![forbid(unsafe_code)]
use super::analyzer_h::{
    AccessPoint, Analyzer, AnalyzerFailure, BaseWalkFrame, Message, SubstitutionContext,
};
use super::analyzer_keys_h::{EntityPair, EntityPairHash};
use super::ast_types_h::Declarator;
use super::entity_records_h::{
    BaseClass, ClassEntity, ClassList, Entity, EntityKind, VariableEntity,
};
use super::function_records_h::{FunctionEntity, pattern_view};
use super::lookup_h::LookupFilter;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, FunctionList, Scope, ScopeKind};
use super::semantic_types_h::Access;
use super::source_language_h::CEdition;
use super::template_records_h::TemplateRole;
use super::token_kind_h::TokenKind;
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::Link;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::RefNode;
use crate::compat::reentrant::Slot;
use std::ptr;

const kPendingAccess: u32 = 0xfe;

#[inline(always)]
fn AutomaticObject(binding: &Binding, scope: &Scope) -> bool {
    if binding.kind != BindingKind::Variable {
        return false;
    }
    let Some(variable) = binding.entity.get_as::<VariableEntity>() else {
        return false;
    };
    variable
        .base
        .owner
        .get()
        .is_some_and(|owner| ptr::eq(owner, scope))
        && !variable.is_extern.get()
        && !variable.is_static.get()
        && !variable.is_thread_local().get()
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn check_base_access(
        &self,
        derived: Option<&'a ClassEntity>,
        base: Option<&'a ClassEntity>,
        scope: Option<&'a Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let (Some(derived), Some(base), Some(scope)) = (derived, base, scope) else {
            return Ok(());
        };
        let point = self.access_point_of(AccessPoint::Scope(scope));
        self.base_leads_.clear();
        self.base_leads_target_.set(Some(base));
        let mut cls = derived;
        while !ptr::eq(cls, base) {
            let mut edge = cls.bases.get();
            if let Some(first_edge) = edge
                && !first_edge.next.is_null()
            {
                if let Some(direct) = crate::compat::cpp_try!(self.base_specifier(cls, base)) {
                    edge = Some(direct);
                }
                while let Some(current) = edge
                    && !crate::compat::cpp_try!(self.leads_to_base(current.class(), base))
                {
                    edge = current.next.get();
                }
            }
            let Some(edge) = edge else {
                return Ok(());
            };
            if !crate::compat::cpp_try!(
                self.base_accessible_at(cls, edge, Some(point), None, None,)
            ) {
                if crate::compat::cpp_try!(self.base_path_facts(base, derived, location))
                    & Self::kVirtualBasePath
                    == 0
                    || !crate::compat::cpp_try!(self.accessible_at(
                        derived,
                        base,
                        Access::Public,
                        Some(point),
                        None,
                        location,
                        None,
                    ))
                {
                    crate::compat::cpp_try!(self.substitution_error(
                        location,
                        Message::new(c"conversion to an inaccessible base class"),
                        false,
                    ));
                }
                return Ok(());
            }
            cls = edge.class();
        }
        Ok(())
    }

    pub(super) fn direct_base(
        &self,
        cls: &'a ClassEntity,
        base: &ClassEntity,
    ) -> Result<Option<&'a BaseClass>, BadAlloc> {
        let found = crate::compat::cpp_try!(self.base_specifier(cls, base));
        Ok(found.filter(|edge| !edge.is_virtual.get()))
    }

    #[inline(never)]
    pub(super) fn base_specifier(
        &self,
        cls: &'a ClassEntity,
        base: &ClassEntity,
    ) -> Result<Option<&'a BaseClass>, BadAlloc> {
        const kIndexed: u32 = 8;
        let mut found: Option<&'a BaseClass> = None;
        if cls.base_count.get() < kIndexed || !cls.complete.get() {
            let mut step = cls.bases.get();
            while let Some(current) = step
                && found.is_none()
            {
                if ptr::eq(current.class(), base) {
                    found = Some(current);
                }
                step = current.next.get();
            }
        } else {
            if self.direct_base_classes_.find(ptr::from_ref(cls).cast()) == PointerMap::kMissing {
                crate::compat::cpp_try!(
                    self.direct_base_classes_.set(ptr::from_ref(cls).cast(), 1)
                );
                let mut step = cls.bases.get();
                while let Some(current) = step {
                    let key = EntityPair {
                        first: ptr::from_ref(&cls.base),
                        second: ptr::from_ref(current.entity()),
                    };
                    if !self.direct_bases_.contains(&key) {
                        crate::compat::cpp_try!(self.direct_bases_.insert(&key, &current));
                    }
                    step = current.next.get();
                }
            }
            found = self.direct_bases_.find(&EntityPair {
                first: ptr::from_ref(&cls.base),
                second: ptr::from_ref(&base.base),
            });
        }
        Ok(found)
    }

    pub(super) fn leads_to_base(
        &self,
        cls: &'a ClassEntity,
        base: &'a ClassEntity,
    ) -> Result<bool, BadAlloc> {
        if ptr::eq(cls, base) || cls.bases.is_null() {
            return Ok(ptr::eq(cls, base));
        }
        if self
            .base_leads_target_
            .get()
            .is_none_or(|target| !ptr::eq(target, base))
        {
            self.base_leads_.clear();
            self.base_leads_target_.set(Some(base));
        }
        let known = self.base_leads_.find(ptr::from_ref(cls).cast());
        if known != PointerMap::kMissing {
            return Ok(known != 0);
        }
        let first = self.base_frames_.len();
        let mut leads = crate::compat::cpp_try!(self.leads_chain(cls, base));
        while leads == kPendingAccess {
            let top = self.base_frames_.len() - 1;
            let mut frame = self.base_frames_.at(top);
            let Some(edge) = frame.next else {
                self.base_frames_.pop();
                crate::compat::cpp_try!(
                    self.base_leads_.set(ptr::from_ref(frame.bottom).cast(), 0)
                );
                crate::compat::cpp_try!(self.base_leads_.set(ptr::from_ref(frame.top).cast(), 0));
                if self.base_frames_.len() == first {
                    leads = 0;
                }
                continue;
            };
            frame.next = edge.next.get();
            self.base_frames_.set_at(top, frame);
            let inner = edge.class();
            let mut through = if ptr::eq(inner, base) {
                1
            } else if inner.bases.is_null() {
                0
            } else {
                self.base_leads_.find(ptr::from_ref(inner).cast())
            };
            if through == PointerMap::kMissing {
                through = crate::compat::cpp_try!(self.leads_chain(inner, base));
            }
            if through == 1 {
                let mut i = first;
                while i < self.base_frames_.len() {
                    let entry = self.base_frames_.at(i);
                    crate::compat::cpp_try!(
                        self.base_leads_.set(ptr::from_ref(entry.bottom).cast(), 1)
                    );
                    crate::compat::cpp_try!(
                        self.base_leads_.set(ptr::from_ref(entry.top).cast(), 1)
                    );
                    i += 1;
                }
                self.base_frames_.truncate(first);
                leads = 1;
            }
        }
        Ok(leads != 0)
    }

    pub(super) fn leads_chain(
        &self,
        top: &'a ClassEntity,
        base: &'a ClassEntity,
    ) -> Result<u32, BadAlloc> {
        let mut cls = top;
        while !ptr::eq(cls, base)
            && let Some(edge) = cls.bases.get()
            && edge.next.is_null()
        {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.graph_
                    .base_steps
                    .set(self.graph_.base_steps.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.graph_
                    .base_steps
                    .update(|mut counter| *counter.pre_increment());
            }
            cls = edge.class();
        }
        let mut leads = if ptr::eq(cls, base) { 1 } else { 0 };
        if leads == 0
            && let Some(first_edge) = cls.bases.get()
        {
            leads = if !ptr::eq(cls, top) {
                self.base_leads_.find(ptr::from_ref(cls).cast())
            } else {
                PointerMap::kMissing
            };
            if leads == PointerMap::kMissing {
                crate::compat::cpp_try!(self.base_frames_.push(BaseWalkFrame {
                    top,
                    bottom: cls,
                    next: Some(first_edge),
                    path: Access::Public,
                    best: Access::Public,
                    found: false,
                }));
                return Ok(kPendingAccess);
            }
        }
        crate::compat::cpp_try!(self.base_leads_.set(ptr::from_ref(top).cast(), leads));
        Ok(leads)
    }

    pub(super) fn member_access(&self) -> Access {
        if self.current_access_.get() == TokenKind::KW_PRIVATE {
            Access::Private
        } else if self.current_access_.get() == TokenKind::KW_PROTECTED {
            Access::Protected
        } else {
            Access::Public
        }
    }

    #[inline(never)]
    pub(super) fn declare_in(
        &self,
        scope: ArenaNode<'a, Scope>,
        binding: ArenaNode<'a, Binding>,
    ) -> Result<(), AnalyzerFailure> {
        binding.set_same_link(|b| &b.declared_in, Some(scope));
        let scope_ref = scope.as_ref();
        let binding_ref = binding.as_ref();
        if scope_ref.kind == ScopeKind::Class {
            binding_ref.access.set(
                if self
                    .member_scope_
                    .get()
                    .is_some_and(|member| ptr::eq(member, scope_ref))
                {
                    self.member_access()
                } else {
                    self.redeclared_access(scope_ref, binding_ref)
                },
            );
            if binding_ref.kind == BindingKind::Function
                && let Some(function) = binding_ref.entity.get_as::<FunctionEntity>()
                && function
                    .base
                    .owner
                    .get()
                    .is_some_and(|owner| ptr::eq(owner, scope_ref))
            {
                function
                    .public_special_access
                    .set(binding_ref.access.get() == Access::Public);
            }
        }
        if scope_ref.kind == ScopeKind::Block {
            binding_ref.set_dependent(true);
        }
        let mut tag_only = false;
        if self.c_source_.get() {
            if self
                .c_for_initializer_
                .get()
                .scope
                .is_some_and(|s| ptr::eq(scope_ref, s))
                && !binding_ref.name.is_null()
                && !AutomaticObject(binding_ref, scope_ref)
            {
                let message = c"a for initializer declaration of an identifier other than an auto or register object";
                if let Some(positions) = self.positions_.get() {
                    let location = self.c_for_initializer_.get().location;
                    if !crate::compat::cpp_try!(positions.allow_c_extension(
                        location,
                        CEdition::C23,
                        message,
                    )) {
                        return Err(self.error(
                            self.c_for_initializer_.get().location,
                            Message::new(message),
                        ));
                    }
                }
            }
            tag_only = binding_ref.kind == BindingKind::Type
                && binding_ref.entity.get().is_some_and(|entity| {
                    matches!(entity.kind(), EntityKind::Class | EntityKind::Enum)
                });
        }
        crate::compat::cpp_try!(
            self.names_
                .declare_with_tag_policy(scope_ref, binding, tag_only,)
        );
        Ok(())
    }

    pub(super) fn redeclared_access(&self, scope: &'a Scope, binding: &Binding) -> Access {
        let Some(entity) = binding.entity.handle() else {
            return Access::Public;
        };
        let Some(name) = binding.name.borrow() else {
            return Access::Public;
        };
        if binding.kind == BindingKind::Function {
            let Some(function) = entity.downcast::<FunctionEntity>() else {
                return Access::Public;
            };
            let same = if function.templated.get() {
                None
            } else {
                self.names_.overload(
                    scope,
                    name,
                    function.signature.ptr().cast_const(),
                    ptr::null(),
                )
            };
            return if let Some(same) = same
                && let Some(same_binding) = same.binding.get()
                && same_binding.entity.ptr() == entity.as_ptr()
            {
                same_binding.access.get()
            } else {
                Access::Public
            };
        }
        let entry = self.names_.find(scope, name);
        if let Some(entry) = entry
            && let Some(value) = entry.value
            && value.entity.ptr() == entity.as_ptr()
        {
            return value.access.get();
        }
        Access::Public
    }
}

impl EntityPairHash {
    pub fn hash(&self, key: &EntityPair) -> usize {
        key.first
            .addr()
            .wrapping_mul(0x9E3779B97F4A7C15u64 as usize)
            ^ key.second.addr()
    }
}

fn Stricter(a: Access, b: Access) -> Access {
    if a.0 > b.0 { a } else { b }
}

#[inline(always)]
fn NonStaticMember(entity: GraphRef<'_, Entity>) -> bool {
    if let Some(variable) = entity.downcast::<VariableEntity>() {
        return variable.member.get();
    }
    if let Some(function) = entity.downcast::<FunctionEntity>() {
        return function.member.get() && !function.is_static.get();
    }
    false
}

#[inline(always)]
fn Befriending<'a>(
    point: AccessPoint<'a>,
) -> (Option<&'a ClassEntity>, [Option<&'a ClassList>; 2]) {
    match point {
        AccessPoint::Scope(s) => {
            if s.kind == ScopeKind::Class {
                if let Some(cls) = s.entity.get_as::<ClassEntity>() {
                    let second = cls
                        .templ
                        .get()
                        .filter(|t| t.role.get() == TemplateRole::Specialization)
                        .and_then(|t| t.pattern.get())
                        .and_then(|p| p.befriending.get());
                    return (Some(cls), [cls.befriending.get(), second]);
                }
            } else if s.kind == ScopeKind::Function
                && let Some(function) = s.entity.get_as::<FunctionEntity>()
            {
                let second = function.primary.get().and_then(|p| p.befriending.get());
                return (None, [function.befriending.get(), second]);
            }
            (None, [None, None])
        }
        AccessPoint::Class { class, .. } => {
            let second = class
                .templ
                .get()
                .filter(|t| t.role.get() == TemplateRole::Specialization)
                .and_then(|t| t.pattern.get())
                .and_then(|p| p.befriending.get());
            (Some(class), [class.befriending.get(), second])
        }
        AccessPoint::Function { function, .. } => {
            let second = function.primary.get().and_then(|p| p.befriending.get());
            (None, [function.befriending.get(), second])
        }
    }
}

fn ChainMember(
    top: &ClassEntity,
    end: &ClassEntity,
    path: Access,
    declared: Access,
    out: &mut Access,
) -> bool {
    if !ptr::eq(end, top) && declared == Access::Private {
        return false;
    }
    *out = Stricter(path, declared);
    true
}

impl<'a> Analyzer<'a> {
    /// The entities are address-only keys, never dereferenced.
    pub(super) fn record_friend(
        &self,
        befriending: &ClassEntity,
        befriended: &Entity,
    ) -> Result<(), BadAlloc> {
        let key = EntityPair {
            first: ptr::from_ref(&befriending.base),
            second: ptr::from_ref(befriended),
        };
        if !self.friendships_.contains(&key) {
            crate::compat::cpp_try!(self.friendships_.insert(&key, &true));
        }
        Ok(())
    }

    /// The entities are address-only keys, never dereferenced.
    pub(super) fn befriends(&self, befriending: &ClassEntity, befriended: &Entity) -> bool {
        self.friendships_.contains(&EntityPair {
            first: ptr::from_ref(&befriending.base),
            second: ptr::from_ref(befriended),
        })
    }

    pub(super) fn access_point(&self, scope: Option<&'a Scope>) -> Option<&'a Scope> {
        let Some(target_point) = self.access_point_.get() else {
            return scope;
        };
        let Some(target_scope) = self.access_scope_.get() else {
            return scope;
        };
        let mut current = scope;
        while let Some(s) = current {
            if ptr::eq(s, target_scope) {
                return match target_point {
                    AccessPoint::Scope(point_scope) => Some(point_scope),
                    AccessPoint::Class { .. } | AccessPoint::Function { .. } => scope,
                };
            }
            current = s.parent.get();
        }
        scope
    }

    #[inline(always)]
    fn access_point_of(&self, point: AccessPoint<'a>) -> AccessPoint<'a> {
        let Some(target_point) = self.access_point_.get() else {
            return point;
        };
        let Some(target_scope) = self.access_scope_.get() else {
            return point;
        };
        let mut current = match point {
            AccessPoint::Scope(scope) => Some(scope),
            AccessPoint::Class { parent, .. } | AccessPoint::Function { parent, .. } => parent,
        };
        while let Some(scope) = current {
            if ptr::eq(scope, target_scope) {
                return target_point;
            }
            current = scope.parent.get();
        }
        point
    }

    #[inline(always)]
    fn function_is_friend(&self, entity: &ClassEntity, function: &FunctionEntity) -> bool {
        self.befriends(entity, &function.base)
            || function
                .primary
                .get()
                .is_some_and(|primary| self.befriends(entity, &primary.base))
            || pattern_view(function).is_some_and(|pattern| self.befriends(entity, &pattern.base))
    }

    pub(super) fn member_or_friend_of(
        &self,
        entity: &ClassEntity,
        scope: Option<&'a Scope>,
    ) -> bool {
        self.member_or_friend_of_at(entity, scope.map(AccessPoint::Scope))
    }

    fn member_or_friend_of_at(&self, entity: &ClassEntity, point: Option<AccessPoint<'a>>) -> bool {
        if let Some(decl_class) = self.declaration_class_.get()
            && let Some(AccessPoint::Scope(scope)) = point
            && scope.kind == ScopeKind::Namespace
            && self.member_or_friend_of(entity, Some(decl_class))
        {
            return true;
        }
        let mut current = point;
        while let Some(step) = current {
            match step {
                AccessPoint::Scope(s) => {
                    if s.kind == ScopeKind::Class {
                        if let Some(cls) = s.entity.get_as::<ClassEntity>()
                            && (ptr::eq(cls, entity)
                                || self.befriends(entity, &cls.base)
                                || cls.templ.get().is_some_and(|templ| {
                                    templ.role.get() == TemplateRole::Specialization
                                        && templ.pattern.get().is_some_and(|pattern| {
                                            self.befriends(entity, &pattern.base)
                                        })
                                }))
                        {
                            return true;
                        }
                    } else if s.kind == ScopeKind::Function
                        && let Some(function) = s.entity.get_as::<FunctionEntity>()
                        && self.function_is_friend(entity, function)
                    {
                        return true;
                    }
                }
                AccessPoint::Class { class: cls, .. } => {
                    if ptr::eq(cls, entity)
                        || self.befriends(entity, &cls.base)
                        || cls.templ.get().is_some_and(|templ| {
                            templ.role.get() == TemplateRole::Specialization
                                && templ
                                    .pattern
                                    .get()
                                    .is_some_and(|pattern| self.befriends(entity, &pattern.base))
                        })
                    {
                        return true;
                    }
                }
                AccessPoint::Function { function, .. } => {
                    if self.function_is_friend(entity, function) {
                        return true;
                    }
                }
            }
            current = step.parent();
        }
        false
    }

    /// The classes are compared and hashed by address only.
    pub(super) fn access_blocked(&self, cls: &ClassEntity, declaring: &ClassEntity) -> bool {
        self.access_target_
            .get()
            .is_some_and(|target| ptr::eq(target, declaring))
            && !ptr::eq(cls, declaring)
            && self.access_frontier_.find(ptr::from_ref(cls).cast()) == 1
    }

    pub(super) fn access_as_member(
        &self,
        naming: &'a ClassEntity,
        declaring: &'a ClassEntity,
        declared: Access,
        out: &mut Access,
    ) -> Result<bool, BadAlloc> {
        self.access_paths_.clear();
        self.access_walk(naming, declaring, declared, out, &self.access_paths_)
    }

    pub(super) fn access_walk(
        &self,
        naming: &'a ClassEntity,
        declaring: &'a ClassEntity,
        declared: Access,
        out: &mut Access,
        paths: &Slot<PointerMap>,
    ) -> Result<bool, BadAlloc> {
        if declared == Access::Private && !ptr::eq(naming, declaring) {
            return Ok(false);
        }
        let first = self.base_frames_.len();
        let mut access = crate::compat::cpp_try!(self.access_chain(naming, declaring, declared));
        let mut known = kPendingAccess;
        while self.base_frames_.len() > first {
            let frame_idx = self.base_frames_.len() - 1;
            let mut frame = self.base_frames_.at(frame_idx);
            let mut base = frame.next;
            while let Some(edge) = base {
                if known == kPendingAccess {
                    known = declared.0 as u32;
                    let inner = edge.class();
                    if !ptr::eq(inner, declaring) {
                        known = if inner.bases.is_null() || self.access_blocked(inner, declaring) {
                            Self::kNoAccess
                        } else {
                            paths.find(ptr::from_ref(inner).cast())
                        };
                    }
                    if known == PointerMap::kMissing {
                        frame.next = Some(edge);
                        self.base_frames_.set_at(frame_idx, frame);
                        known =
                            crate::compat::cpp_try!(self.access_chain(inner, declaring, declared));
                        if known == kPendingAccess {
                            break;
                        }
                        crate::compat::cpp_try!(paths.set(ptr::from_ref(inner).cast(), known));
                    }
                }
                if known != Self::kNoAccess && known != Access::Private.0 as u32 {
                    let candidate = Stricter(Access(known as u8), edge.access.get());
                    if !frame.found || candidate.0 < frame.best.0 {
                        frame.best = candidate;
                    }
                    frame.found = true;
                }
                known = kPendingAccess;
                base = edge.next.get();
            }
            if base.is_some() {
                continue;
            }
            self.base_frames_.pop();
            let mut through = Access::Public;
            access = if frame.found
                && ChainMember(
                    frame.top,
                    frame.bottom,
                    frame.path,
                    frame.best,
                    &mut through,
                ) {
                through.0 as u32
            } else {
                Self::kNoAccess
            };
            if self.base_frames_.len() > first {
                crate::compat::cpp_try!(paths.set(ptr::from_ref(frame.top).cast(), access));
                known = access;
            }
        }
        if access == Self::kNoAccess {
            return Ok(false);
        }
        *out = Access(access as u8);
        Ok(true)
    }

    pub(super) fn access_chain(
        &self,
        top: &'a ClassEntity,
        declaring: &'a ClassEntity,
        declared: Access,
    ) -> Result<u32, BadAlloc> {
        let mut path = Access::Public;
        let mut cls = top;
        let mut access = Access::Public;
        while !ptr::eq(cls, declaring) {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.graph_
                    .base_steps
                    .set(self.graph_.base_steps.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.graph_
                    .base_steps
                    .update(|mut counter| *counter.pre_increment());
            }
            let Some(base) = cls.bases.get() else {
                return Ok(Self::kNoAccess);
            };
            if !base.next.is_null() {
                let direct = crate::compat::cpp_try!(self.base_specifier(cls, declaring));
                let Some(direct) = direct else {
                    crate::compat::cpp_try!(self.base_frames_.push(BaseWalkFrame {
                        top,
                        bottom: cls,
                        next: Some(base),
                        path,
                        best: Access::Private,
                        found: false,
                    }));
                    return Ok(kPendingAccess);
                };
                if direct.access.get() != Access::Public
                    && (direct.is_virtual.get()
                        || !crate::compat::cpp_try!(self.simple_hierarchy(cls)))
                {
                    crate::compat::cpp_try!(self.base_frames_.push(BaseWalkFrame {
                        top,
                        bottom: cls,
                        next: Some(base),
                        path,
                        best: Access::Private,
                        found: false,
                    }));
                    return Ok(kPendingAccess);
                }
                if declared == Access::Private {
                    return Ok(Self::kNoAccess);
                }
                return Ok(
                    if ChainMember(
                        top,
                        cls,
                        path,
                        Stricter(declared, direct.access.get()),
                        &mut access,
                    ) {
                        access.0 as u32
                    } else {
                        Self::kNoAccess
                    },
                );
            }
            if !ptr::eq(cls, top) && base.access.get() == Access::Private {
                return Ok(Self::kNoAccess);
            }
            path = Stricter(path, base.access.get());
            cls = base.class();
            if self.access_blocked(cls, declaring) {
                return Ok(Self::kNoAccess);
            }
        }
        Ok(if ChainMember(top, cls, path, declared, &mut access) {
            access.0 as u32
        } else {
            Self::kNoAccess
        })
    }

    pub(super) fn member_declaration(
        &self,
        cls: &'a ClassEntity,
        binding: &Binding,
    ) -> Option<&'a Binding> {
        let scope = cls.scope.get()?;
        let name = binding.name.borrow()?;
        let entry = self.names_.find(scope, name)?;
        let entity = binding.entity.ptr();
        if let Some(value) = entry.value
            && value.entity.ptr() == entity
        {
            return Some(value.as_ref());
        }
        if let Some(ty) = entry.r#type
            && ty.entity.ptr() == entity
        {
            return Some(ty.as_ref());
        }
        if let Some(tag) = entry.tag
            && tag.entity.ptr() == entity
        {
            return Some(tag.as_ref());
        }
        let mut next_node = entry.functions.map(ArenaNode::as_ref);
        while let Some(node) = next_node {
            if let Some(node_binding) = node.binding.get()
                && node_binding.entity.ptr() == entity
            {
                return Some(node_binding);
            }
            next_node = node.next.get();
        }
        None
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn access_object(
        &self,
        privilege: &'a ClassEntity,
        object: Option<&'a ClassEntity>,
        via: Option<&mut Option<&'a ClassEntity>>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(object) = object else {
            return Ok(true);
        };
        if ptr::eq(object, privilege)
            || crate::compat::cpp_try!(self.conversions().is_base_of(Some(privilege), Some(object)))
        {
            return Ok(true);
        }
        if let Some(via) = via {
            *via = Some(privilege);
        }
        Ok(false)
    }

    pub(super) fn base_accessible(
        &self,
        derived: &'a ClassEntity,
        base: &'a BaseClass,
        scope: Option<&'a Scope>,
        object: Option<&'a ClassEntity>,
        via: Option<&mut Option<&'a ClassEntity>>,
    ) -> Result<bool, AnalyzerFailure> {
        self.base_accessible_at(derived, base, scope.map(AccessPoint::Scope), object, via)
    }

    fn base_accessible_at(
        &self,
        derived: &'a ClassEntity,
        base: &'a BaseClass,
        point: Option<AccessPoint<'a>>,
        object: Option<&'a ClassEntity>,
        mut via: Option<&mut Option<&'a ClassEntity>>,
    ) -> Result<bool, AnalyzerFailure> {
        if base.access.get() == Access::Public || self.member_or_friend_of_at(derived, point) {
            return Ok(true);
        }
        if base.access.get() != Access::Protected {
            return Ok(false);
        }
        let mut access = Access::Public;
        let mut current = point;
        while let Some(step) = current {
            let (cls, lists) = Befriending(step);
            if let Some(cls) = cls
                && crate::compat::cpp_try!(self.access_as_member(
                    cls,
                    derived,
                    Access::Protected,
                    &mut access,
                ))
                && crate::compat::cpp_try!(self.access_object(cls, object, via.as_deref_mut(),))
            {
                return Ok(true);
            }
            for list in lists {
                let mut node = list;
                while let Some(entry) = node {
                    if let Some(friend_cls) = entry.entity.get()
                        && crate::compat::cpp_try!(self.access_as_member(
                            friend_cls,
                            derived,
                            Access::Protected,
                            &mut access,
                        ))
                        && crate::compat::cpp_try!(self.access_object(
                            friend_cls,
                            object,
                            via.as_deref_mut(),
                        ))
                    {
                        return Ok(true);
                    }
                    node = entry.next.get();
                }
            }
            current = step.parent();
        }
        Ok(false)
    }

    pub(super) fn derived_context(
        &self,
        (naming, declaring, declared): (&'a ClassEntity, &'a ClassEntity, Access),
        scope: Option<&'a Scope>,
        object: Option<&'a ClassEntity>,
        via: Option<&mut Option<&'a ClassEntity>>,
        public_path: bool,
        object_context: &mut bool,
    ) -> Result<Option<&'a ClassEntity>, AnalyzerFailure> {
        self.derived_context_at(
            naming,
            declaring,
            declared,
            scope.map(AccessPoint::Scope),
            object,
            via,
            public_path,
            object_context,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn derived_context_at(
        &self,
        naming: &'a ClassEntity,
        declaring: &'a ClassEntity,
        declared: Access,
        point: Option<AccessPoint<'a>>,
        object: Option<&'a ClassEntity>,
        mut via: Option<&mut Option<&'a ClassEntity>>,
        mut public_path: bool,
        object_context: &mut bool,
    ) -> Result<Option<&'a ClassEntity>, AnalyzerFailure> {
        *object_context = object.is_none()
            || (self.declaration_class_.get().is_some()
                && matches!(point, Some(AccessPoint::Scope(s)) if s.kind == ScopeKind::Namespace));
        public_path = public_path && object.is_some();
        let mut permits = |candidate: &'a ClassEntity,
                           object_context: &mut bool|
         -> Result<bool, AnalyzerFailure> {
            let derived = public_path
                || crate::compat::cpp_try!(
                    self.conversions().is_base_of(Some(naming), Some(candidate))
                );
            if !derived && object.is_none() {
                return Ok(false);
            }
            let mut access = Access::Public;
            if !crate::compat::cpp_try!(self.access_walk(
                candidate,
                declaring,
                declared,
                &mut access,
                &self.member_paths_,
            )) || !crate::compat::cpp_try!(self.access_object(
                candidate,
                object,
                if derived { via.as_deref_mut() } else { None },
            )) {
                return Ok(false);
            }
            *object_context = true;
            Ok(derived)
        };
        let mut current = point;
        while let Some(step) = current {
            let (direct, candidates) = Befriending(step);
            if let Some(direct) = direct
                && crate::compat::cpp_try!(permits(direct, object_context))
            {
                return Ok(Some(direct));
            }
            for list in candidates {
                let mut node = list;
                while let Some(entry) = node {
                    if let Some(friend_cls) = entry.entity.get()
                        && crate::compat::cpp_try!(permits(friend_cls, object_context))
                    {
                        return Ok(Some(friend_cls));
                    }
                    node = entry.next.get();
                }
            }
            if object.is_some() {
                let function = match step {
                    AccessPoint::Scope(s) if s.kind == ScopeKind::Function => {
                        s.entity.get_as::<FunctionEntity>()
                    }
                    AccessPoint::Function { function, .. } => Some(function),
                    _ => None,
                };
                if let Some(function) = function
                    && let Some(pattern) = pattern_view(function)
                    && !pattern.befriending.is_null()
                {
                    *object_context = true;
                }
            }
            current = step.parent();
        }
        Ok(None)
    }

    #[inline(never)]
    pub(super) fn accessible(
        &self,
        (naming, declaring, declared): (&'a ClassEntity, &'a ClassEntity, Access),
        scope: Option<&'a Scope>,
        via: Option<&mut Option<&'a ClassEntity>>,
        location: u32,
        object: Option<&'a ClassEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        self.accessible_at(
            naming,
            declaring,
            declared,
            scope.map(AccessPoint::Scope),
            via,
            location,
            object,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn accessible_at(
        &self,
        naming: &'a ClassEntity,
        declaring: &'a ClassEntity,
        declared: Access,
        mut point: Option<AccessPoint<'a>>,
        via: Option<&mut Option<&'a ClassEntity>>,
        location: u32,
        object: Option<&'a ClassEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        if let Some(decl_class) = self.declaration_class_.get()
            && matches!(point, Some(AccessPoint::Scope(s)) if s.kind == ScopeKind::Namespace)
        {
            point = Some(AccessPoint::Scope(decl_class));
        }
        self.access_location_.set(location);
        self.member_paths_.clear();
        self.access_unreached_.clear();
        self.base_leads_.clear();
        self.base_leads_target_.set(Some(declaring));
        self.accessible_below_at(naming, declaring, declared, point, via, object)
    }

    pub(super) fn accessible_below(
        &self,
        naming: &'a ClassEntity,
        declaring: &'a ClassEntity,
        declared: Access,
        scope: Option<&'a Scope>,
        via: Option<&mut Option<&'a ClassEntity>>,
        object: Option<&'a ClassEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        self.accessible_below_at(
            naming,
            declaring,
            declared,
            scope.map(AccessPoint::Scope),
            via,
            object,
        )
    }

    fn accessible_below_at(
        &self,
        naming: &'a ClassEntity,
        declaring: &'a ClassEntity,
        declared: Access,
        point: Option<AccessPoint<'a>>,
        mut via: Option<&mut Option<&'a ClassEntity>>,
        object: Option<&'a ClassEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut edges = 0u32;
        let mut deepest_private = 0u32;
        let mut deepest_restricted = 0u32;
        let mut bottom = naming;
        while !ptr::eq(bottom, declaring)
            && let Some(edge) = bottom.bases.get()
            && edge.next.is_null()
        {
            edges = edges.wrapping_add(1);
            let edge_access = edge.access.get();
            if edge_access == Access::Private {
                deepest_private = edges;
            }
            if edge_access != Access::Public {
                deepest_restricted = edges;
            }
            bottom = edge.class();
            if self.access_blocked(bottom, declaring) {
                return Ok(false);
            }
        }
        let mut bottom_access = declared;
        let bottom_member = ptr::eq(bottom, declaring)
            || crate::compat::cpp_try!(self.access_walk(
                bottom,
                declaring,
                declared,
                &mut bottom_access,
                &self.member_paths_,
            ));
        let mut cls = naming;
        let mut level = 0u32;
        loop {
            let mut member = bottom_member;
            let mut access = bottom_access;
            if level < edges {
                member = member
                    && bottom_access != Access::Private
                    && deepest_private <= level.wrapping_add(1);
                access = Stricter(
                    access,
                    if deepest_private > level {
                        Access::Private
                    } else if deepest_restricted > level {
                        Access::Protected
                    } else {
                        Access::Public
                    },
                );
            }
            if member && (access == Access::Public || self.member_or_friend_of_at(cls, point)) {
                return Ok(true);
            }
            if member && access == Access::Protected {
                let mut object_context = false;
                let derived = crate::compat::cpp_try!(self.derived_context_at(
                    cls,
                    declaring,
                    declared,
                    point,
                    object,
                    via.as_deref_mut(),
                    ptr::eq(bottom, declaring) && deepest_restricted == 0,
                    &mut object_context,
                ));
                if let Some(derived) = derived {
                    if let Some(via) = via.as_mut() {
                        **via = Some(derived);
                    }
                    return Ok(true);
                }
                if !object_context {
                    return Ok(false);
                }
            }
            if level == edges {
                break;
            }
            let Some(edge) = cls.bases.get() else {
                return Ok(false);
            };
            if !crate::compat::cpp_try!(self.base_accessible_at(
                cls,
                edge,
                point,
                object,
                via.as_deref_mut(),
            )) {
                return Ok(false);
            }
            cls = edge.class();
            level = level.wrapping_add(1);
        }
        if ptr::eq(bottom, declaring) {
            return Ok(false);
        }
        let mut base = bottom.bases.get();
        while let Some(edge) = base {
            let inner = edge.class();
            if !ptr::eq(inner, declaring)
                && (self.access_blocked(inner, declaring)
                    || self.access_unreached_.find(ptr::from_ref(inner).cast())
                        != PointerMap::kMissing
                    || !crate::compat::cpp_try!(self.leads_to_base(inner, declaring)))
            {
                base = edge.next.get();
                continue;
            }
            if !crate::compat::cpp_try!(self.base_accessible_at(
                bottom,
                edge,
                point,
                object,
                via.as_deref_mut(),
            )) {
                base = edge.next.get();
                continue;
            }
            crate::compat::cpp_try!(self.check_stack(self.access_location_.get()));
            if crate::compat::cpp_try!(self.accessible_below_at(
                inner,
                declaring,
                declared,
                point,
                via.as_deref_mut(),
                object,
            )) {
                return Ok(true);
            }
            if !ptr::eq(inner, declaring) {
                crate::compat::cpp_try!(self.access_unreached_.set(ptr::from_ref(inner).cast(), 1));
            }
            base = edge.next.get();
        }
        Ok(false)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn befriend_class(
        &self,
        friend_class: Option<ArenaNode<'a, ClassEntity>>,
        scope: &'a Scope,
    ) -> Result<(), BadAlloc> {
        let where_ = self.declaration_scope(scope);
        let (Some(friend_class), Some(befriending)) = (
            friend_class,
            (where_.kind == ScopeKind::Class)
                .then(|| {
                    where_
                        .entity
                        .handle()
                        .and_then(GraphRef::downcast::<ClassEntity>)
                })
                .flatten(),
        ) else {
            return Ok(());
        };
        crate::compat::cpp_try!(self.record_friend(befriending.get(), &friend_class.as_ref().base));
        let befriending_node = self
            .types_
            .class_node(befriending.get().base.r#type.get().must())
            .must();
        let reverse = crate::compat::cpp_try!(self.arena_.alloc_node(ClassList {
            entity: crate::compat::arena_link::SameArenaLink::null(),
            next: crate::compat::arena_link::SameArenaLink::null(),
        }));
        reverse.set_same_link(|c| &c.entity, Some(befriending_node));
        friend_class.copy_same_link(|c| &c.befriending, reverse, |c| &c.next);
        friend_class.set_same_link(|c| &c.befriending, Some(reverse));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn befriend_function(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        befriending: GraphRef<'a, ClassEntity>,
    ) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.record_friend(befriending.get(), &function.as_ref().base));
        let befriending_node = self
            .types_
            .class_node(befriending.get().base.r#type.get().must())
            .must();
        let edge = crate::compat::cpp_try!(self.arena_.alloc_node(ClassList {
            entity: crate::compat::arena_link::SameArenaLink::null(),
            next: crate::compat::arena_link::SameArenaLink::null(),
        }));
        edge.set_same_link(|c| &c.entity, Some(befriending_node));
        function.copy_same_link(|f| &f.befriending, edge, |c| &c.next);
        function.set_same_link(|f| &f.befriending, Some(edge));
        Ok(())
    }

    pub(super) fn accessible_declarations(
        &self,
        binding: &'a Binding,
        naming: &'a ClassEntity,
        scope: Option<&'a Scope>,
        via: Option<&mut Option<&'a ClassEntity>>,
        location: u32,
        object: Option<&'a ClassEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        self.accessible_declarations_at(
            binding,
            naming,
            scope.map(AccessPoint::Scope),
            via,
            location,
            object,
        )
    }

    fn accessible_declarations_at(
        &self,
        binding: &'a Binding,
        naming: &'a ClassEntity,
        point: Option<AccessPoint<'a>>,
        mut via: Option<&mut Option<&'a ClassEntity>>,
        location: u32,
        object: Option<&'a ClassEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(home) = binding
            .declared_in
            .get()
            .and_then(|s| s.entity.get_as::<ClassEntity>())
        else {
            return Ok(false);
        };
        let Some(naming_scope) = naming.scope.get() else {
            return self.accessible_at(
                naming,
                home,
                binding.access.get(),
                point,
                via,
                location,
                object,
            );
        };
        if let Some(name) = binding.name.borrow() {
            let found = crate::compat::cpp_try!(self.names_.qualified(
                naming_scope,
                name,
                LookupFilter::Ordinary,
            ));
            if let Some(found_binding) = found.binding
                && !found.redeclared
                && (found_binding.kind == BindingKind::Function
                    || found_binding.entity.ptr() == binding.entity.ptr())
            {
                return self.accessible_at(
                    naming,
                    home,
                    binding.access.get(),
                    point,
                    via,
                    location,
                    object,
                );
            }
        }
        let owner = binding.entity.get().and_then(|e| e.owner.get());
        let every = match owner {
            None => true,
            Some(owner) => {
                owner.kind != ScopeKind::Class
                    || owner
                        .entity
                        .get_as::<ClassEntity>()
                        .is_none_or(|cls| cls.anonymous.get())
            }
        };
        self.access_frontier_.clear();
        self.access_declarations_.clear();
        crate::compat::cpp_try!(self.access_classes_.assign(1, naming));
        while let Some(top) = self.access_classes_.pop() {
            if !top.bases.is_null() {
                if self.access_frontier_.find(ptr::from_ref(top).cast()) != PointerMap::kMissing {
                    continue;
                }
                crate::compat::cpp_try!(self.access_frontier_.set(ptr::from_ref(top).cast(), 0));
            }
            let mut cls = top;
            loop {
                let declaration = if let Some(own) = cls.scope.get()
                    && (every || owner.is_some_and(|o| ptr::eq(own, o)) || own.using_members())
                {
                    self.member_declaration(cls, binding)
                } else {
                    None
                };
                if let Some(declaration) = declaration {
                    if self.access_frontier_.find(ptr::from_ref(cls).cast()) != 1 {
                        crate::compat::cpp_try!(
                            self.access_frontier_.set(ptr::from_ref(cls).cast(), 1)
                        );
                        crate::compat::cpp_try!(self.access_declarations_.push((cls, declaration)));
                    }
                    break;
                }
                let Some(mut base) = cls.bases.get() else {
                    break;
                };
                if base.next.is_null() {
                    cls = base.class();
                    continue;
                }
                if !ptr::eq(cls, top) {
                    if self.access_frontier_.find(ptr::from_ref(cls).cast()) != PointerMap::kMissing
                    {
                        break;
                    }
                    crate::compat::cpp_try!(
                        self.access_frontier_.set(ptr::from_ref(cls).cast(), 0)
                    );
                }
                loop {
                    crate::compat::cpp_try!(self.access_classes_.push(base.class()));
                    let Some(next) = base.next.get() else {
                        break;
                    };
                    base = next;
                }
                break;
            }
        }
        if self.access_declarations_.len() < 2 {
            let (declaring, declared) = if !self.access_declarations_.is_empty() {
                let (cls, decl) = self.access_declarations_.at(0);
                (cls, decl.access.get())
            } else {
                (home, binding.access.get())
            };
            return self.accessible_at(naming, declaring, declared, point, via, location, object);
        }
        let mut reached = false;
        let mut i = 0;
        while i < self.access_declarations_.len() && !reached {
            let (target, decl) = self.access_declarations_.at(i);
            self.access_target_.set(Some(target));
            reached = crate::compat::cpp_try!(self.accessible_at(
                naming,
                target,
                decl.access.get(),
                point,
                via.as_deref_mut(),
                location,
                object,
            ));
            i += 1;
        }
        self.access_target_.set(None);
        Ok(reached)
    }

    #[inline(never)]
    pub(super) fn check_access(
        &self,
        binding: Option<&'a Binding>,
        naming: Option<&'a ClassEntity>,
        object: Option<&'a ClassEntity>,
        scope: Option<&'a Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let (Some(binding), Some(naming), Some(scope)) = (binding, naming, scope) else {
            return Ok(());
        };
        self.check_access_at(binding, naming, object, AccessPoint::Scope(scope), location)
    }

    /// Member access check evaluated in a transient template substitution
    /// context (`FunctionEntity` or `ClassEntity`) without synthesizing a
    /// stack `Scope`.
    pub(super) fn check_access_in_context(
        &self,
        binding: Option<&'a Binding>,
        naming: Option<&'a ClassEntity>,
        object: Option<&'a ClassEntity>,
        context: SubstitutionContext<'a>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let (Some(binding), Some(naming)) = (binding, naming) else {
            return Ok(());
        };
        self.check_access_at(
            binding,
            naming,
            object,
            AccessPoint::from_context(context),
            location,
        )
    }

    fn check_access_at(
        &self,
        binding: &'a Binding,
        naming: &'a ClassEntity,
        object: Option<&'a ClassEntity>,
        point: AccessPoint<'a>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let Some(declared_in) = binding.declared_in.get() else {
            return Ok(());
        };
        if declared_in.kind != ScopeKind::Class {
            return Ok(());
        }
        let Some(declaring) = declared_in.entity.get_as::<ClassEntity>() else {
            return Ok(());
        };
        if binding.access.get() == Access::Public && ptr::eq(naming, declaring) {
            return Ok(());
        }
        let point = self.access_point_of(point);
        let mut via: Option<&'a ClassEntity> = None;
        let receiver = if binding.entity.handle().is_some_and(NonStaticMember) {
            object
        } else {
            None
        };
        let reached = if !binding.entity.is_null()
            && let Some(name) = binding.name.borrow()
            && (name.id() as usize) < self.using_names_.len()
            && self.using_names_.get_bit(name.id() as usize)
        {
            crate::compat::cpp_try!(self.accessible_declarations_at(
                binding,
                naming,
                Some(point),
                Some(&mut via),
                location,
                receiver,
            ))
        } else {
            crate::compat::cpp_try!(self.accessible_at(
                naming,
                declaring,
                binding.access.get(),
                Some(point),
                Some(&mut via),
                location,
                receiver,
            ))
        };
        if !reached {
            if self.fixed_access_probe_.get().is_some()
                && self.fixed_access_depth_.get() == self.instantiation_depth_.get()
            {
                self.fixed_access_probe_.set(Some(true));
                return Ok(());
            }
            if via.is_none()
                && self.soft_substitution_.get() == 0
                && let AccessPoint::Scope(scope) = point
                && crate::compat::cpp_try!(self.defer_access(
                    binding,
                    naming,
                    object,
                    Some(scope),
                    location,
                ))
            {
                return Ok(());
            }
            crate::compat::cpp_try!(self.substitution_error(
                location,
                Message::new(if via.is_some() {
                    c"protected member accessed through an object of another class"
                } else {
                    c"inaccessible member"
                }),
                false,
            ));
            return Ok(());
        }
        Ok(())
    }

    pub(super) fn check_unqualified_access(
        &self,
        binding: &'a Binding,
        scope: Option<&'a Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let Some(declared_in) = binding.declared_in.get() else {
            return Ok(());
        };
        if declared_in.kind != ScopeKind::Class {
            return Ok(());
        }
        let Some(home) = declared_in.entity.get_as::<ClassEntity>() else {
            return Ok(());
        };
        let Some(scope) = scope else {
            return Ok(());
        };
        let naming = crate::compat::cpp_try!(self.naming_class(home, Some(scope)));
        self.check_access(Some(binding), Some(naming), None, Some(scope), location)
    }

    pub(super) fn check_function_access(
        &self,
        function: Option<&'a FunctionEntity>,
        mut functions: Option<&'a FunctionList>,
        naming: Option<&'a ClassEntity>,
        object: Option<&'a ClassEntity>,
        scope: Option<&'a Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let Some(function) = function else {
            return Ok(());
        };
        if !function.member.get() {
            return Ok(());
        }
        let declared = function.primary.get().unwrap_or(function);
        while let Some(node) = functions {
            if let Some(binding) = node.binding.get() {
                let entity_ptr = binding.entity.ptr().cast_const();
                if ptr::eq(entity_ptr, ptr::from_ref(&function.base))
                    || ptr::eq(entity_ptr, ptr::from_ref(&declared.base))
                {
                    crate::compat::cpp_try!(self.check_access(
                        Some(binding),
                        naming,
                        object,
                        scope,
                        location,
                    ));
                    return Ok(());
                }
            }
            functions = node.next.get();
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_special_access(
        &self,
        function: Option<&'a FunctionEntity>,
        entity: Option<&'a ClassEntity>,
        scope: Option<&'a Scope>,
        location: u32,
        object: Option<&'a ClassEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let (Some(function), Some(entity)) = (function, entity) else {
            return Ok(());
        };
        if function.implicit.get() && function.inherited.is_null() {
            return Ok(());
        }
        let Some(entity_scope) = entity.scope.get() else {
            return Ok(());
        };
        if function.public_special_access.get()
            && function.inherited.is_null()
            && function
                .base
                .owner
                .get()
                .is_some_and(|owner| ptr::eq(owner, entity_scope))
        {
            return Ok(());
        }
        let acted = object.or_else(|| self.base_object_.get()).unwrap_or(entity);
        if let Some(inherited) = function.inherited.get() {
            let root = self.graph_.inherited_root(function).unwrap_or(inherited);
            let owner_class = root
                .base
                .owner
                .get()
                .and_then(|s| s.entity.get())
                .and_then(|e| e.r#type.get())
                .and_then(|t| t.unqualified_type().class_entity());
            return self.check_special_access(
                Some(root),
                owner_class,
                scope,
                location,
                Some(acted),
            );
        }
        let key = if function.destructor.get() {
            self.destructor_key_.get()
        } else {
            self.constructor_key_.get()
        };
        let Some(key) = key else {
            return Ok(());
        };
        let same = if function.templated.get() {
            None
        } else {
            self.names_.overload(
                entity_scope,
                key,
                function.signature.ptr().cast_const(),
                ptr::null(),
            )
        };
        if let Some(same) = same
            && let Some(binding) = same.as_ref().binding.get()
            && ptr::eq(
                binding.entity.ptr().cast_const(),
                ptr::from_ref(&function.base),
            )
        {
            crate::compat::cpp_try!(self.check_access(
                Some(binding),
                Some(entity),
                Some(acted),
                scope,
                location,
            ));
            return Ok(());
        }
        let inherited = self.graph_.inherited_root(function);
        let declared = if let Some(primary) = function.primary.get() {
            primary
        } else if let Some(inherited) = inherited
            && let Some(primary) = inherited.primary.get()
        {
            primary
        } else {
            function
        };
        let entry = self.names_.find(entity_scope, key);
        let mut node = entry
            .and_then(|entry| entry.functions)
            .map(ArenaNode::as_ref);
        while let Some(current) = node {
            if let Some(binding) = current.binding.get()
                && ptr::eq(
                    binding.entity.ptr().cast_const(),
                    ptr::from_ref(&declared.base),
                )
            {
                crate::compat::cpp_try!(self.check_access(
                    Some(binding),
                    Some(entity),
                    Some(acted),
                    scope,
                    location,
                ));
                return Ok(());
            }
            node = current.next.get();
        }
        Ok(())
    }

    pub(super) fn begin_declaration_access(&self, scope: &'a Scope) -> usize {
        self.access_deferral_.set(
            if scope.kind == ScopeKind::Namespace
                && self.declaration_class_.get().is_none()
                && self.semantic()
                && self.template_depth_.get() == 0
            {
                Some(scope)
            } else {
                None
            },
        );
        self.pending_access_.len()
    }

    pub(super) fn defer_access(
        &self,
        binding: &'a Binding,
        naming: &'a ClassEntity,
        object: Option<&'a ClassEntity>,
        scope: Option<&'a Scope>,
        location: u32,
    ) -> Result<bool, BadAlloc> {
        let Some(deferral) = self.access_deferral_.get() else {
            return Ok(false);
        };
        let mut s = scope;
        while let Some(current) = s
            && current.kind == ScopeKind::Function
            && current.entity.is_null()
        {
            s = current.parent.get();
        }
        if !s.is_some_and(|current| ptr::eq(current, deferral)) {
            return Ok(false);
        }
        let Some(scope) = scope else {
            return Ok(false);
        };
        crate::compat::cpp_try!(self.pending_access_.push(
            super::analysis_records_h::PendingAccess {
                binding,
                naming,
                object,
                scope,
                location,
            },
        ));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn settle_declaration_access(
        &self,
        first: usize,
        keep: usize,
        declared: Option<&'a Binding>,
    ) -> Result<(), AnalyzerFailure> {
        let saved = self.access_deferral_.get();
        self.access_deferral_.set(None);
        let function = declared.and_then(|b| b.entity.get_as::<FunctionEntity>());
        let mut i = first;
        while i < self.pending_access_.len() {
            let pending = self.pending_access_.at(i);
            let Some(function) = function else {
                return Err(self.error(pending.location, Message::new(c"inaccessible member")));
            };
            crate::compat::cpp_try!(self.check_access_at(
                pending.binding,
                pending.naming,
                pending.object,
                AccessPoint::Function {
                    parent: Some(pending.scope),
                    function,
                },
                pending.location,
            ));
            i += 1;
        }
        self.pending_access_.truncate(keep);
        self.access_deferral_.set(saved);
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn member_declaration_class(
        &self,
        mut named: Option<&'a Declarator>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Scope>, AnalyzerFailure> {
        while let Some(current) = named
            && current.name.is_null()
        {
            named = current.nested.get().map(RefNode::get);
        }
        let Some(name) = named
            .and_then(|current| current.name.get())
            .map(RefNode::get)
        else {
            return Ok(None);
        };
        if !name.qualified() || !self.semantic() || self.template_depth_.get() != 0 {
            return Ok(None);
        }
        let saved = self.last_prefix_.get();
        let prefix = crate::compat::cpp_try!(self.name_prefix_of(name, scope, true));
        self.last_prefix_.set(saved);
        Ok(prefix
            .scope
            .filter(|s| s.kind == ScopeKind::Class)
            .map(GraphRef::get))
    }
}
