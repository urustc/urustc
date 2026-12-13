//! Translation of dev/src/sema/c_designated_initialization.cpp.
#![forbid(unsafe_code)]

use super::aggregates_h::{InitializesSubaggregate, IsSubaggregate};
use super::analyzer_h::{Analyzer, AnalyzerFailure, CLegacyInitializer, Message};
use super::ast_expressions_h::{BracedInitList, CDesignator, CastExpr, Expr, ExprKind};
use super::c_initializer_h::*;
use super::c_initializer_intervals_h::*;
use super::conversions_h::IsIntegralOrUnscopedEnum;
use super::entity_records_h::{
    AnonymousFieldOf, CAnonymousField, ClassEntity, DataMember, FactState, VariableEntity,
};
use super::expression_facts_h::{ExprFacts, ValueCategory, kCInitializer, kFlexibleElements};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lookup_h::{KeyHash, LookupFilter};
use super::semantic_graph_h::{BindingKind, Scope};
use super::semantic_types_h::{Constant, Type, TypeKind, kAtomic, kVolatile};
use super::small_list_h::SmallList;
use super::string_literals_h::IsCharacterArrayElement;
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_slice::{ArenaCellSlice, EitherSliceDraft};
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node as AstNode};
use crate::compat::sort_move::sort_by_exchanges;
use crate::compat::{BadAlloc, CppDefault, sort::sort, vector};
use std::{mem::MaybeUninit, ptr};

impl<'a> Analyzer<'a> {
    #[cold]
    #[inline(never)]
    pub(super) fn c_transparent_union_type(
        &self,
        ty: &'a Type,
        location: u32,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let Some(record) = ty.unqualified_type().class_entity() else {
            return Ok(ty);
        };
        let Some(first_member) = record.members.get() else {
            return Ok(ty);
        };
        if record.key.get() != TokenKind::KW_UNION || !record.complete.get() {
            return Ok(ty);
        }
        let mut mode_size = 0;
        let mut alignment = 0;
        if !self.type_size(
            first_member.variable.get().must().r#type.get().must(),
            &mut mode_size,
            &mut alignment,
            location,
        )? {
            return Ok(ty);
        }
        let mut member = Some(first_member);
        while let Some(current) = member {
            let field = current
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type();
            let mut size = 0;
            if current.bit_field.get()
                || (field.kind != TypeKind::Pointer && !IsIntegralOrUnscopedEnum(field))
                || !self.type_size(field, &mut size, &mut alignment, location)?
                || size != mode_size
            {
                return Ok(ty);
            }
            member = current.next.get();
        }
        Ok(self.types_.transparent_union(ty)?)
    }
}

fn NextInitializableMember(mut member: Option<&DataMember>) -> Option<&DataMember> {
    while let Some(current) = member
        && current.bit_field.get()
        && current.variable.get().must().name.get().is_null()
    {
        member = current.next.get();
    }
    member
}

fn visit_anonymous_field<'a, E>(
    member: GraphRef<'a, CAnonymousField>,
    visit: &mut impl FnMut(GraphRef<'a, VariableEntity>) -> Result<(), E>,
) -> Result<GraphRef<'a, VariableEntity>, E> {
    let field = member.get().field.handle().must();
    let leaf = if let Some(alias) = field.downcast::<CAnonymousField>() {
        visit_anonymous_field(alias, visit)?
    } else {
        field
    };
    let object = member.get().object.handle().must();
    let record = object
        .get()
        .base
        .r#type
        .get()
        .must()
        .unqualified_type()
        .entity
        .handle()
        .must()
        .cast::<ClassEntity>();
    let record_scope = record.get().scope.get().must();
    let mut owner = field.get().base.owner.get();
    while let Some(owner_scope) = owner
        && !ptr::eq(owner_scope, record_scope)
    {
        let enclosing = owner_scope.entity.handle().must().cast::<ClassEntity>();
        let storage = enclosing
            .get()
            .storage
            .get()
            .must()
            .entity
            .handle()
            .must()
            .cast::<VariableEntity>();
        visit(storage)?;
        owner = storage.get().base.owner.get();
    }
    visit(object)?;
    Ok(leaf)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SubobjectKey {
    group: u32,
    index: u64,
}

impl PartialEq for SubobjectKey {
    fn eq(&self, other: &Self) -> bool {
        self.group == other.group && self.index == other.index
    }
}

impl CppDefault for SubobjectKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[derive(Default)]
struct SubobjectHash;

impl FlatMapHash<SubobjectKey> for SubobjectHash {
    fn hash(&self, key: &SubobjectKey) -> u64 {
        key.index ^ u64::from(key.group).wrapping_mul(0x9e3779b97f4a7c15)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PatchPath {
    index: u64,
    limit: u64,
    suffix: u32,
}

impl PartialEq for PatchPath {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.limit == other.limit && self.suffix == other.suffix
    }
}

impl CppDefault for PatchPath {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[derive(Default)]
struct PatchPathHash;

impl FlatMapHash<PatchPath> for PatchPathHash {
    fn hash(&self, path: &PatchPath) -> u64 {
        path.index
            ^ path.limit.wrapping_mul(0xc2b2ae3d27d4eb4f)
            ^ u64::from(path.suffix).wrapping_mul(0x9e3779b97f4a7c15)
    }
}

#[derive(Clone, Copy, Default)]
struct PatchEnd {
    path: u64,
    limit: u64,
}

// The two furthest endpoints with distinct coverage paths suffice to
// detect an earlier write whose subobjects a winning patch would discard.
fn ExtendPatchEnds(furthest: &mut PatchEnd, other: &mut PatchEnd, write: PatchEnd) {
    if write.path == furthest.path {
        furthest.limit = furthest.limit.max(write.limit);
    } else if write.limit > furthest.limit {
        *other = *furthest;
        *furthest = write;
    } else if write.limit > other.limit {
        *other = write;
    }
}

const kNone: u32 = u32::MAX;

#[repr(C)]
#[derive(Clone, Copy)]
struct Node<'a> {
    ty: &'a Type,
    value: Option<AstNode<'a, Expr>>,
    member: Option<&'a DataMember>,
    index: u64,
    count: u64,
    uses_begin: usize,
    uses_end: usize,
    parent: u32,
    group: u32,
    first: u32,
    next: u32,
    child_count: u32,
    starts_value: bool,
    has_spans: bool,
    repeat_value: bool,
    in_range: bool,
}

struct CInitializerBuilder<'e, 'a> {
    analyzer_: &'e Analyzer<'a>,
    scope_: ArenaNode<'a, Scope>,
    patch_paths_: FlatMap<PatchPath, u32, PatchPathHash>,
    node_paths_: FlatMap<u32, u32, KeyHash>,
    range_limits_: FlatMap<u32, u64, KeyHash>,
    children_: FlatMap<SubobjectKey, u32, SubobjectHash>,
    nodes_: Vec<Node<'a>>,
    group_: u32,
    location_: u32,
    has_flexible_elements_: bool,
}

impl<'e, 'a> CInitializerBuilder<'e, 'a> {
    fn new(analyzer: &'e Analyzer<'a>, scope: ArenaNode<'a, Scope>) -> Self {
        Self {
            analyzer_: analyzer,
            scope_: scope,
            nodes_: Vec::new(),
            children_: FlatMap::new(),
            range_limits_: FlatMap::new(),
            node_paths_: FlatMap::new(),
            patch_paths_: FlatMap::new(),
            group_: 0,
            location_: 0,
            has_flexible_elements_: false,
        }
    }

    fn has_flexible_elements(&self) -> bool {
        self.has_flexible_elements_
    }

    fn build(
        &mut self,
        list: AstNode<'a, BracedInitList>,
        ty: &'a Type,
        static_flexible: bool,
    ) -> Result<Option<GraphRef<'a, CInitializer>>, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        self.location_ = list.get().base_.location;
        let diagnostic = c"a C designator requires an array or complete record";
        if !IsSubaggregate(ty) {
            return Err(Analyzer::error(
                analyzer,
                self.location_,
                Message::new(diagnostic),
            ));
        }
        let record = ty.unqualified_type().class_entity();
        if record.is_some() && !analyzer.require_complete(record)? {
            return Err(Analyzer::error(
                analyzer,
                self.location_,
                Message::new(diagnostic),
            ));
        }
        let first = analyzer.deferred_uses_.len();
        let saved = analyzer.deferring_.get();
        analyzer
            .unevaluated_
            .set(analyzer.unevaluated_.get().wrapping_add(1));
        analyzer.deferring_.set(analyzer.unevaluated_.get());
        self.new_node(ty, kNone, 0, None)?;
        self.braced(0, list)?;
        analyzer
            .unevaluated_
            .set(analyzer.unevaluated_.get().wrapping_sub(1));
        analyzer.deferring_.set(saved);
        if analyzer.failed() {
            analyzer.deferred_uses_.truncate(first);
            return Ok(None);
        }
        self.check_flexible(list, static_flexible)?;
        let mut live = Vec::new();
        vector::resize(&mut live, analyzer.deferred_uses_.len() - first, 0)?;
        let plan = self.freeze(0, first, &mut live, false)?;
        let mut kept = first;
        for (i, active) in live.into_iter().enumerate() {
            if active != 0 {
                let use_record = analyzer.deferred_uses_.at(first + i);
                analyzer.deferred_uses_.set_at(kept, use_record);
                kept += 1;
            }
        }
        analyzer.deferred_uses_.truncate(kept);
        if !analyzer.deferring() {
            if analyzer.unevaluated_.get() == 0 {
                analyzer.replay_uses(first)?;
            }
            analyzer.deferred_uses_.truncate(first);
        }
        Ok(Some(plan))
    }

    fn new_node(
        &mut self,
        ty: &'a Type,
        parent: u32,
        index: u64,
        member: Option<&'a DataMember>,
    ) -> Result<u32, BadAlloc> {
        let id = self.nodes_.len() as u32;
        let in_range = parent != kNone
            && (self.nodes_[parent as usize].in_range || self.nodes_[parent as usize].repeat_value);
        self.group_ = self.group_.wrapping_add(1);
        vector::push(
            &mut self.nodes_,
            Node {
                ty,
                value: None,
                member,
                index,
                count: 0,
                uses_begin: 0,
                uses_end: 0,
                parent,
                group: self.group_,
                first: kNone,
                next: kNone,
                child_count: 0,
                starts_value: false,
                has_spans: false,
                repeat_value: false,
                in_range,
            },
        )?;
        Ok(id)
    }

    fn reset(&mut self, node: u32) {
        let target = &mut self.nodes_[node as usize];
        target.value = None;
        target.count = 0;
        target.uses_end = 0;
        target.uses_begin = target.uses_end;
        self.group_ = self.group_.wrapping_add(1);
        target.group = self.group_;
        target.first = kNone;
        target.child_count = 0;
        target.starts_value = true;
        target.has_spans = false;
    }

    fn child(
        &mut self,
        parent: u32,
        index: u64,
        member: Option<&'a DataMember>,
    ) -> Result<u32, BadAlloc> {
        let ty = self.nodes_[parent as usize].ty;
        let record = ty.unqualified_type().class_entity();
        if record.is_some_and(|record| record.key.get() == TokenKind::KW_UNION)
            && self.nodes_[parent as usize].first != kNone
            && self.nodes_[self.nodes_[parent as usize].first as usize].index != index
        {
            self.reset(parent);
        }
        let key = SubobjectKey {
            group: self.nodes_[parent as usize].group,
            index,
        };
        let reuse = !self.nodes_[parent as usize].has_spans;
        if reuse && let Some(existing) = self.children_.find_mut(&key).copied() {
            return Ok(existing);
        }
        let child_type = if let Some(member) = member {
            member.variable.get().must().r#type.get().must()
        } else {
            ty.element_type().must()
        };
        let id = self.new_node(child_type, parent, index, member)?;
        self.nodes_[id as usize].next = self.nodes_[parent as usize].first;
        let owner = &mut self.nodes_[parent as usize];
        owner.first = id;
        owner.child_count = owner.child_count.wrapping_add(1);
        owner.count = owner.count.max(index.wrapping_add(1));
        if reuse {
            self.children_.insert(&key, &id)?;
        }
        Ok(id)
    }

    fn member_child(
        &mut self,
        parent: u32,
        member: Option<&'a DataMember>,
    ) -> Result<u32, BadAlloc> {
        let Some(member) = member else {
            return Ok(kNone);
        };
        self.child(parent, member.ordinal.get() as u64, Some(member))
    }

    fn array_child(&mut self, parent: u32, index: u64) -> Result<u32, BadAlloc> {
        let ty = self.nodes_[parent as usize].ty;
        if index >= i64::MAX as u64 || (ty.has_array_bound() && index >= ty.bound) {
            Ok(kNone)
        } else {
            self.child(parent, index, None)
        }
    }

    fn first_child(&mut self, parent: u32) -> Result<u32, BadAlloc> {
        let ty = self.nodes_[parent as usize].ty;
        if ty.kind == TypeKind::Array {
            return self.array_child(parent, 0);
        }
        let member = ty
            .unqualified_type()
            .class_entity()
            .and_then(|record| NextInitializableMember(record.members.get()));
        self.member_child(parent, member)
    }

    fn successor(&mut self, mut node: u32, root: u32) -> Result<u32, BadAlloc> {
        while node != root {
            let target = self.nodes_[node as usize];
            let ty = self.nodes_[target.parent as usize].ty;
            let record = ty.unqualified_type().class_entity();
            if ty.kind == TypeKind::Array {
                let index = self.array_limit(node);
                if index < i64::MAX as u64 && (!ty.has_array_bound() || index < ty.bound) {
                    let parent = self.last_element_parent(target.parent, root)?;
                    return self.child(parent, index, None);
                }
            } else if record.must().key.get() != TokenKind::KW_UNION {
                let next = NextInitializableMember(target.member.must().next.get());
                if next.is_some() {
                    let parent = self.last_element_parent(target.parent, root)?;
                    return self.member_child(parent, next);
                }
            }
            node = target.parent;
        }
        Ok(kNone)
    }

    fn last_element_parent(&mut self, parent: u32, root: u32) -> Result<u32, BadAlloc> {
        if parent == root
            || (!self.nodes_[parent as usize].in_range
                && !self.nodes_[parent as usize].repeat_value)
        {
            return Ok(parent);
        }
        let mut suffix = SmallList::<u32, 8>::new();
        let mut base = parent;
        while base != root
            && (self.nodes_[base as usize].in_range || self.nodes_[base as usize].repeat_value)
        {
            suffix.push(base)?;
            base = self.nodes_[base as usize].parent;
        }
        while let Some(id) = suffix.pop() {
            let step = self.nodes_[id as usize];
            base = if step.parent == base && !step.repeat_value {
                id
            } else {
                let index = self.array_limit(id).wrapping_sub(1);
                self.child(base, index, step.member)?
            };
        }
        Ok(base)
    }

    fn named_child(
        &mut self,
        mut parent: u32,
        name: &Identifier,
        location: u32,
    ) -> Result<u32, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let Some(record) = self.nodes_[parent as usize]
            .ty
            .unqualified_type()
            .class_entity()
        else {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"a member designator requires a record"),
            ));
        };
        let record_scope = record.scope.get().must();
        let found = analyzer
            .names_
            .own(record_scope, name, LookupFilter::Ordinary)?;
        let message = c"a C designator names no record member";
        let Some(binding) = found
            .binding
            .filter(|binding| binding.kind == BindingKind::Variable)
        else {
            return Err(Analyzer::error(analyzer, location, Message::new(message)));
        };
        let current_ref = binding
            .as_ref()
            .entity
            .handle()
            .must()
            .cast::<VariableEntity>();
        let mut current = current_ref;
        let mut variable = current_ref;
        let mut path = SmallList::<Option<&'a DataMember>, 4>::new();
        if let Some(alias) = AnonymousFieldOf(current_ref) {
            variable = visit_anonymous_field(alias, &mut |object| {
                path.push(object.get().data_member.get())
            })?;
        }
        while current
            .get()
            .base
            .owner
            .get()
            .is_none_or(|owner| !ptr::eq(owner, record_scope))
        {
            let Some(anonymous) = current
                .get()
                .base
                .owner
                .get()
                .and_then(|owner| owner.entity.handle())
                .and_then(|entity| entity.downcast::<ClassEntity>())
            else {
                return Err(Analyzer::error(analyzer, location, Message::new(message)));
            };
            if current.get().data_member.is_null()
                || !anonymous.get().anonymous.get()
                || anonymous.get().storage.is_null()
            {
                return Err(Analyzer::error(analyzer, location, Message::new(message)));
            }
            current = anonymous
                .get()
                .storage
                .get()
                .must()
                .entity
                .handle()
                .must()
                .cast::<VariableEntity>();
            path.push(current.get().data_member.get())?;
        }
        if variable.get().data_member.is_null() {
            return Err(Analyzer::error(analyzer, location, Message::new(message)));
        }
        for &member in path.iter().rev() {
            parent = self.member_child(parent, member)?;
        }
        Ok(self.member_child(parent, variable.get().data_member.get())?)
    }

    fn array_limit(&mut self, node: u32) -> u64 {
        if self.nodes_[node as usize].repeat_value {
            // repeat_value is only published after inserting the limit; the C++
            // dereferences the find result unguarded.
            *self.range_limits_.find_mut(&node).must()
        } else {
            self.nodes_[node as usize].index.wrapping_add(1)
        }
    }

    fn subscript(
        &mut self,
        ty: &'a Type,
        index: AstNode<'a, Expr>,
    ) -> Result<u64, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let location = index.location;
        if ty.kind != TypeKind::Array {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"an array designator requires an array"),
            ));
        }
        let mut value = Constant::zero();
        if analyzer.typed(Some(index), self.scope_)?.is_none()
            || !analyzer.integer_constant_expression(
                index,
                Some(self.scope_),
                &mut value,
                true,
                None,
                false,
            )?
        {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"a C array designator requires an integer constant expression"),
            ));
        }
        let mut kind = IntegralKind::new(0, false, false, false);
        if value.r#type.is_some_and(|t| IntegralKindOf(t, &mut kind))
            && kind.is_signed
            && (value.bits as i64) < 0
        {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"a C array designator has a negative index"),
            ));
        }
        if value.bits >= i64::MAX as u64 || (ty.has_array_bound() && value.bits >= ty.bound) {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(c"a C designator is outside its aggregate"),
            ));
        }
        Ok(value.bits)
    }

    fn indexed_child(
        &mut self,
        parent: u32,
        step: &'a CDesignator,
    ) -> Result<u32, AnalyzerFailure> {
        let ty = self.nodes_[parent as usize].ty;
        let first = self.subscript(ty, step.target.index().must())?;
        let Some(range_end) = step.target.range_end() else {
            return Ok(self.child(parent, first, None)?);
        };
        let last = self.subscript(ty, range_end)?;
        if last < first {
            return Err(Analyzer::error(
                self.analyzer_,
                step.location,
                Message::new(c"a C range designator has a decreasing interval"),
            ));
        }
        if last == first {
            return Ok(self.child(parent, first, None)?);
        }
        self.check_repeated_element(ty.element_type().must(), step.location)?;
        // Keep preceding point initializers. Every subsequent write has
        // its own node, ordered by ID even when intervals overlap.
        self.nodes_[parent as usize].has_spans = true;
        self.nodes_[parent as usize].count = self.nodes_[parent as usize].count.max(last + 1);
        let result = self.child(parent, first, None)?;
        self.range_limits_.insert(&result, &(last + 1))?;
        self.nodes_[result as usize].repeat_value = true;
        Ok(result)
    }

    fn check_repeated_element(
        &mut self,
        element: &'a Type,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer_;
        if !IsSubaggregate(element) || analyzer.c_static_initializer_.get() {
            return Ok(());
        }
        let mut leaf = element;
        while leaf.kind == TypeKind::Array {
            leaf = leaf.element_type().must();
        }
        let record = leaf.unqualified_type().class_entity();
        if let Some(record) = record
            && record.layout.get() != FactState::Done
        {
            let mut size = 0;
            let mut alignment = 0;
            if !analyzer.type_size(leaf, &mut size, &mut alignment, location)? {
                return Ok(());
            }
        }
        if element.cv & kAtomic != 0
            || (element.kind == TypeKind::Array && leaf.cv & kVolatile != 0)
            || record.is_some_and(|record| record.contains_volatile.get())
        {
            return Err(Analyzer::error(
                analyzer,
                location,
                Message::new(
                    c"range initialization of atomic aggregates or aggregates with volatile subobjects is not yet supported",
                ),
            ));
        }
        Ok(())
    }

    fn braced(
        &mut self,
        root: u32,
        list: AstNode<'a, BracedInitList>,
    ) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let list_ref = list.get();
        Analyzer::check_stack(analyzer, list_ref.base_.location)?;
        self.reset(root);
        let mut previous = kNone;
        let designators = list_ref.c_designators.as_slice();
        let mut designation = 0usize;
        let mut i = 0u32;
        while i < list_ref.elements.len() && !analyzer.failed() {
            let destination = if designation < designators.len()
                && designators[designation].element == i
            {
                let mut destination = root;
                for step in designators[designation].path.iter() {
                    destination = if !step.target.is_indexed() {
                        self.named_child(destination, step.target.member().must(), step.location)?
                    } else {
                        self.indexed_child(destination, step)?
                    };
                }
                designation += 1;
                destination
            } else if previous == kNone {
                self.first_child(root)?
            } else {
                self.successor(previous, root)?
            };
            let value = list_ref.elements.get(i).must().get().must();
            if destination == kNone {
                return Err(Analyzer::error(
                    analyzer,
                    value.location,
                    Message::new(c"too many initializers for the aggregate"),
                ));
            }
            previous = self.clause(destination, value)?;
            i += 1;
        }
        Ok(())
    }

    fn completed_type(&mut self, node: Node<'a>) -> Result<&'a Type, BadAlloc> {
        if node.ty.kind == TypeKind::Array && !node.ty.has_array_bound() && node.count != 0 {
            self.analyzer_
                .types_
                .array(node.ty.element_type().must(), node.count, None)
        } else {
            Ok(node.ty)
        }
    }

    fn clause(
        &mut self,
        mut destination: u32,
        expression: AstNode<'a, Expr>,
    ) -> Result<u32, AnalyzerFailure> {
        let analyzer = self.analyzer_;
        let before = analyzer.deferred_uses_.len();
        if let Some(list) = expression.downcast::<BracedInitList>() {
            let ty = self.nodes_[destination as usize].ty;
            let element = if list.get().elements.len() == 1 {
                list.get().elements.get(0).must().get()
            } else {
                None
            };
            let string_list = ty.kind == TypeKind::Array
                && IsCharacterArrayElement(ty.element_type().must())
                && match element {
                    Some(element) => {
                        !list.get().has_c_designators.get()
                            && c_initializer_operand(element).kind == ExprKind::Literal
                            && analyzer.typed(Some(element), self.scope_)?.is_some()
                            && InitializesSubaggregate(ty, element)
                    }
                    None => false,
                };
            if IsSubaggregate(ty) && !string_list {
                self.braced(destination, list)?;
                let completed = self.completed_type(self.nodes_[destination as usize])?;
                analyzer.new_facts_node(expression, Some(completed), ValueCategory::LValue)?;
                return Ok(destination);
            }
            analyzer.list_initialize(list, ty, self.scope_, false)?;
            self.retain(destination, expression, before)?;
            if ty.kind == TypeKind::Array
                && !ty.has_array_bound()
                && let Some(facts) = expression.get().facts.get()
            {
                self.nodes_[destination as usize].count = facts.r#type.get().must().bound;
            }
            return Ok(destination);
        }
        let Some(facts) = analyzer.typed(Some(expression), self.scope_)? else {
            return Ok(destination);
        };
        let mut ty = self.nodes_[destination as usize].ty;
        while IsSubaggregate(ty) && !InitializesSubaggregate(ty, expression) {
            destination = self.first_child(destination)?;
            if destination == kNone {
                return Err(Analyzer::error(
                    analyzer,
                    expression.location,
                    Message::new(c"brace elision of an aggregate with no elements"),
                ));
            }
            ty = self.nodes_[destination as usize].ty;
        }
        analyzer.expression_scope_.set(Some(self.scope_));
        let target = ty;
        if target.kind == TypeKind::Array {
            analyzer.check_character_array(target, expression, facts, expression.location)?;
        } else {
            analyzer.convert_node(expression, target, false, false)?;
        }
        self.retain(destination, expression, before)?;
        if target.kind == TypeKind::Array && !target.has_array_bound() {
            self.nodes_[destination as usize].count = facts.r#type.get().must().bound;
        }
        Ok(destination)
    }

    fn retain(
        &mut self,
        destination: u32,
        value: AstNode<'a, Expr>,
        before: usize,
    ) -> Result<(), AnalyzerFailure> {
        let analyzer = self.analyzer_;
        if !analyzer.failed()
            && (analyzer.c_constexpr_initializer_.get()
                || analyzer.c_static_initializer_.get()
                || analyzer.c_legacy_initializer_.get() == CLegacyInitializer::AutomaticAggregate)
        {
            let target = self.nodes_[destination as usize];
            analyzer.check_c_static_initializer(
                value,
                analyzer.c_constexpr_initializer_.get().then_some(target.ty),
                target.member,
                false,
            )?;
        }
        self.reset(destination);
        let node = &mut self.nodes_[destination as usize];
        node.value = Some(value);
        node.uses_begin = before;
        node.uses_end = analyzer.deferred_uses_.len();
        Ok(())
    }

    fn flexible_member(member: Option<&DataMember>) -> bool {
        let Some(member) = member else {
            return false;
        };
        let ty = member.variable.get().must().r#type.get().must();
        ty.kind == TypeKind::Array && !ty.has_array_bound()
    }

    fn flexible_string(node: Node<'_>) -> bool {
        let Some(value) = node.value else {
            return false;
        };
        if !IsCharacterArrayElement(node.ty.element_type().must()) {
            return false;
        }
        let mut value = c_initializer_operand(value);
        if let Some(list) = value.downcast::<BracedInitList>() {
            if list.get().elements.len() != 1 || list.get().has_c_designators.get() {
                return false;
            }
            value = c_initializer_operand(list.get().elements.get(0).must().get().must());
        }
        value.kind == ExprKind::Literal
            && value.get().facts.get().must().r#type.get().must().kind == TypeKind::Array
    }

    fn compound_extent(node: Node<'_>) -> u64 {
        if node.value.is_none() || node.ty.kind != TypeKind::Class {
            return 0;
        }
        let Some(source) =
            CInitializerOf(StaticCompoundInitializer(node.value).map(AstNode::upcast))
        else {
            return 0;
        };
        CInitializer::storage_extent(source).unwrap_or(0)
    }

    fn in_array(&self, id: u32, array_ancestors: &mut Vec<u8>) -> Result<bool, BadAlloc> {
        if array_ancestors.is_empty() {
            vector::resize(array_ancestors, self.nodes_.len(), 0)?;
            for i in 1..self.nodes_.len() {
                let parent = self.nodes_[i].parent as usize;
                array_ancestors[i] = u8::from(
                    array_ancestors[parent] != 0 || self.nodes_[parent].ty.kind == TypeKind::Array,
                );
            }
        }
        Ok(array_ancestors[id as usize] != 0)
    }

    fn check_flexible(
        &mut self,
        list: AstNode<'a, BracedInitList>,
        static_flexible: bool,
    ) -> Result<(), AnalyzerFailure> {
        let mut array_ancestors = Vec::new();
        let location = list.get().base_.location;
        let nested = c"initialization of a flexible array member in a nested context";
        for i in 1..self.nodes_.len() as u32 {
            let node = self.nodes_[i as usize];
            if node.count != 0 && Self::flexible_member(node.member) {
                if !static_flexible || !node.member.must().next.is_null() {
                    return Err(Analyzer::error(
                        self.analyzer_,
                        location,
                        Message::new(
                            c"a flexible array member initialized outside the initializer of an object of static storage duration",
                        ),
                    ));
                }
                Analyzer::check_c_flexible_initializer(self.analyzer_, location)?;
                // Array elements must preserve stride.
                if node.parent != 0
                    && (node.child_count != 0
                        || !Self::flexible_string(node)
                        || self.in_array(i, &mut array_ancestors)?)
                {
                    return Err(Analyzer::error(
                        self.analyzer_,
                        location,
                        Message::new(nested),
                    ));
                }
            } else if Self::compound_extent(node) != 0 {
                if !static_flexible || self.in_array(i, &mut array_ancestors)? {
                    return Err(Analyzer::error(
                        self.analyzer_,
                        location,
                        Message::new(nested),
                    ));
                }
            } else {
                continue;
            }
            self.has_flexible_elements_ = true;
        }
        Ok(())
    }

    fn checked_size(&mut self, ty: &'a Type) -> Result<u64, AnalyzerFailure> {
        let mut size = 0;
        let mut alignment = 0;
        if !self
            .analyzer_
            .type_size(ty, &mut size, &mut alignment, self.location_)?
        {
            return Err(Analyzer::error(
                self.analyzer_,
                self.location_,
                Message::new(c"invalid object size in a flexible array initializer"),
            ));
        }
        Ok(size)
    }

    fn record_storage_extent(
        &mut self,
        id: u32,
        node: Node<'a>,
        entries: &'a [CInitializerRecordChild],
    ) -> Result<u64, AnalyzerFailure> {
        let mut ordinary = 0;
        let mut extent = Self::compound_extent(node);
        let is_union =
            node.ty.unqualified_type().class_entity().must().key.get() == TokenKind::KW_UNION;
        for entry in entries {
            let child = entry.initializer.handle().must();
            let member = entry.member.get();
            let child_type = child.get().r#type.get().must();
            let flexible = Self::flexible_member(member) && child_type.has_array_bound();
            let child_extent = if flexible {
                self.checked_size(child_type)?
            } else {
                CInitializer::storage_extent(child).unwrap_or(0)
            };
            if child_extent == 0 {
                continue;
            }
            if ordinary == 0 {
                ordinary = self.checked_size(node.ty)?;
            }
            let member = member.must();
            // A root flexible member extends past the declared record
            // size, including any tail padding.
            let offset = if id == 0 && flexible {
                ordinary
            } else {
                member.offset.get() / 8
            };
            if child_extent > (i64::MAX as u64).wrapping_sub(offset) {
                return Err(Analyzer::error(
                    self.analyzer_,
                    self.location_,
                    Message::new(c"a flexible array initializer exceeds the maximum object size"),
                ));
            }
            let end = offset.wrapping_add(child_extent);
            Analyzer::check_class_size(self.analyzer_, end, self.location_)?;
            if !is_union {
                let mut next = member.next.get();
                while let Some(cur) = next
                    && cur.bit_field.get()
                    && cur.width.get() == 0
                {
                    next = cur.next.get();
                }
                if let Some(next) = next
                    && end > next.offset.get() / 8
                {
                    return Err(Analyzer::error(
                        self.analyzer_,
                        self.location_,
                        Message::new(
                            c"a nested flexible array initializer overlaps a following member",
                        ),
                    ));
                }
            }
            extent = extent.max(ordinary.max(end));
        }
        Ok(extent)
    }

    fn freeze(
        &mut self,
        id: u32,
        first: usize,
        live: &mut [u8],
        inherited: bool,
    ) -> Result<GraphRef<'a, CInitializer>, AnalyzerFailure> {
        let node = self.nodes_[id as usize];
        let inherited = node.value.is_some() || (inherited && !node.starts_value);
        for i in node.uses_begin..node.uses_end {
            live[i - first] = 1;
        }
        let arena = self.analyzer_.arena_;
        if node.has_spans {
            let mut fields: &'a [CInitializerFieldSpans] = &[];
            let mut rectangles: &'a [CInitializerRectangle] = &[];
            let mut nested = false;
            let entries = self.freeze_spans(
                node,
                (first, live),
                inherited,
                &mut fields,
                &mut rectangles,
                &mut nested,
            )?;
            let make_base = |projection: CInitializerProjection| {
                let mut draft = DraftVal::<CInitializer>::zeroed();
                draft.set_link_node(|c| &c.value, node.value);
                draft.set_either_slice(|c| &c.children, EitherSliceDraft::from_right(entries));
                draft.starts_value.set(node.starts_value);
                draft.set(|c| &c.has_spans, true);
                draft.set(|c| &c.repeat_value, node.repeat_value);
                draft.set(|c| &c.projection, projection);
                draft
            };
            let plan = if fields.is_empty() && rectangles.is_empty() {
                CInitializer::alloc_plain(arena, make_base(CInitializerProjection::None))?
            } else if rectangles.is_empty() {
                let projection = if nested {
                    CInitializerProjection::NestedFields
                } else {
                    CInitializerProjection::Fields
                };
                CInitializer::alloc_with_fields(arena, || make_base(projection), fields)?
            } else {
                CInitializer::alloc_with_regions(
                    arena,
                    || make_base(CInitializerProjection::Rectangles),
                    rectangles,
                )?
            };
            let ty = self.completed_type(node)?;
            plan.set_link_ref(|c| &c.r#type, Some(ty));
            return Ok(plan.as_graph_ref());
        }
        let array = node.ty.kind == TypeKind::Array;
        let (children_draft, record_children): (
            EitherSliceDraft<'a, CInitializerRecordChild, CInitializerArrayChild>,
            Option<&'a [CInitializerRecordChild]>,
        ) = if array {
            let mut entries = arena
                .alloc_zeroed_draft_slice::<CInitializerArrayChild>(node.child_count as usize)?;
            let mut count = 0usize;
            let mut sub = node.first;
            while sub != kNone {
                let child = self.nodes_[sub as usize];
                let initializer = self.freeze(sub, first, live, inherited)?;
                let entry = &mut entries.as_mut_slice()[count];
                count += 1;
                entry.set_link_graph(|e| &e.initializer, Some(initializer));
                entry.set(|e| &e.limit, child.index.wrapping_add(1));
                entry.set(|e| &e.index, child.index);
                sub = self.nodes_[sub as usize].next;
            }
            if count > 1 {
                sort_by_exchanges(entries.as_mut_slice(), &mut |left, right| {
                    left.index < right.index
                });
            }
            (EitherSliceDraft::from_right(entries.publish_slice()), None)
        } else {
            let mut entries = arena
                .alloc_zeroed_draft_slice::<CInitializerRecordChild>(node.child_count as usize)?;
            let mut count = 0usize;
            let mut sub = node.first;
            while sub != kNone {
                let child = self.nodes_[sub as usize];
                let initializer = self.freeze(sub, first, live, inherited)?;
                let entry = &mut entries.as_mut_slice()[count];
                count += 1;
                entry.set_link_graph(|e| &e.initializer, Some(initializer));
                entry.set_link_ref(|e| &e.member, child.member);
                entry.set(|e| &e.index, child.index);
                sub = self.nodes_[sub as usize].next;
            }
            if count > 1 {
                sort_by_exchanges(entries.as_mut_slice(), &mut |left, right| {
                    left.index < right.index
                });
            }
            let slice = entries.publish_slice();
            (EitherSliceDraft::from_left(slice), Some(slice))
        };
        let ty = self.completed_type(node)?;
        let extent =
            if self.has_flexible_elements_ && ty.unqualified_type().class_entity().is_some() {
                self.record_storage_extent(id, node, record_children.unwrap_or(&[]))?
            } else {
                0
            };
        let make_base = || {
            let mut draft = DraftVal::<CInitializer>::zeroed();
            draft.set_link_ref(|c| &c.r#type, Some(ty));
            draft.set_link_node(|c| &c.value, node.value);
            draft.set_either_slice(|c| &c.children, children_draft);
            draft.starts_value.set(node.starts_value);
            draft.set(|c| &c.has_spans, false);
            draft.set(|c| &c.repeat_value, node.repeat_value);
            draft.set(|c| &c.projection, CInitializerProjection::None);
            draft.set(|c| &c.has_storage_extent, extent != 0);
            draft
        };
        let plan = if extent == 0 {
            CInitializer::alloc_plain(arena, make_base())?
        } else {
            CInitializer::alloc_with_extent(arena, make_base, extent)?
        };
        Ok(plan.as_graph_ref())
    }

    fn freeze_spans(
        &mut self,
        node: Node<'a>,
        (first, live): (usize, &mut [u8]),
        inherited: bool,
        fields: &mut &'a [CInitializerFieldSpans],
        rectangles: &mut &'a [CInitializerRectangle],
        nested: &mut bool,
    ) -> Result<&'a [CInitializerArrayChild], AnalyzerFailure> {
        let mut writes = Vec::new();
        vector::reserve(&mut writes, node.child_count as usize)?;
        let mut sub = node.first;
        while sub != kNone {
            vector::push(
                &mut writes,
                CArrayWrite {
                    first: self.nodes_[sub as usize].index,
                    limit: self.array_limit(sub),
                    value: sub,
                    rank: sub,
                },
            )?;
            sub = self.nodes_[sub as usize].next;
        }
        let mut spans = WinningInitializerSpans(&mut writes)?;
        let element = node.ty.element_type().must();
        if IsSubaggregate(element) && !self.independent_spans(&writes, &spans, inherited)? {
            if element.kind == TypeKind::Array {
                return self.freeze_rectangular_spans(
                    node,
                    &mut writes,
                    first,
                    live,
                    inherited,
                    rectangles,
                    fields,
                    nested,
                );
            }
            *fields =
                self.freeze_field_spans(node, &writes, &mut spans, first, live, inherited, nested)?;
        }
        Ok(self
            .freeze_interval_values(&spans, first, live, inherited, Some(element), false)?
            .as_slice())
    }

    fn freeze_interval_values(
        &mut self,
        spans: &[CArrayWrite],
        first: usize,
        live: &mut [u8],
        inherited: bool,
        zero_type: Option<&'a Type>,
        row_bases: bool,
    ) -> Result<ArenaCellSlice<'a, CInitializerArrayChild>, AnalyzerFailure> {
        let mut entries = self
            .analyzer_
            .arena_
            .alloc_zeroed_draft_slice::<CInitializerArrayChild>(spans.len())?;
        let mut frozen = FlatMap::<u32, GraphRef<'a, CInitializer>, KeyHash>::new();
        for (count, span) in spans.iter().enumerate() {
            let reused = frozen.find_mut(&span.value).copied();
            let value = if let Some(reused) = reused {
                reused
            } else {
                let value = if span.value == kNone {
                    self.empty_span(zero_type.must())?
                } else if row_bases {
                    self.freeze_row_value(span.value, first, live)?
                } else {
                    self.freeze(span.value, first, live, inherited)?
                };
                if spans.len() > 1 {
                    frozen.insert(&span.value, &value)?;
                }
                value
            };
            let slot = &mut entries.as_mut_slice()[count];
            slot.set_link_graph(|e| &e.initializer, Some(value));
            slot.set(|e| &e.limit, span.limit);
            slot.set(|e| &e.index, span.first);
        }
        Ok(entries.publish_cell_slice())
    }

    fn empty_span(&mut self, ty: &'a Type) -> Result<GraphRef<'a, CInitializer>, BadAlloc> {
        let mut draft = DraftVal::<CInitializer>::zeroed();
        draft.set_link_ref(|c| &c.r#type, Some(ty));
        draft.starts_value.set(true);
        draft.set(|c| &c.repeat_value, true);
        Ok(CInitializer::alloc_plain(self.analyzer_.arena_, draft)?.as_graph_ref())
    }

    fn freeze_row_value(
        &mut self,
        id: u32,
        first: usize,
        live: &mut [u8],
    ) -> Result<GraphRef<'a, CInitializer>, BadAlloc> {
        let row = self.nodes_[id as usize];
        for i in row.uses_begin..row.uses_end {
            live[i - first] = 1;
        }
        let mut draft = DraftVal::<CInitializer>::zeroed();
        draft.set_link_ref(|c| &c.r#type, Some(row.ty));
        draft.set_link_node(|c| &c.value, row.value);
        draft.starts_value.set(true);
        draft.set(|c| &c.repeat_value, true);
        Ok(CInitializer::alloc_plain(self.analyzer_.arena_, draft)?.as_graph_ref())
    }

    fn rectangle_writes(
        &mut self,
        node: Node<'a>,
        writes: &mut [CArrayWrite],
        whole: &mut Vec<CArrayWrite>,
        input: &mut Vec<CArrayRectangle>,
    ) -> Result<bool, AnalyzerFailure> {
        let row = node.ty.element_type().must();
        if !self.analyzer_.c_static_initializer_.get() && self.qualified_container(node) {
            return Err(Analyzer::error(
                self.analyzer_,
                self.location_,
                Message::new(
                    c"overlapping range initialization of qualified arrays is not yet supported",
                ),
            ));
        }
        sort(writes, |a, b| a.rank < b.rank);
        let mut columns = SmallList::<u32, 8>::new();
        for write in writes {
            let element = self.nodes_[write.value as usize];
            if element.starts_value {
                vector::push(whole, *write)?;
                if row.bound != 0 {
                    vector::push(
                        input,
                        CArrayRectangle {
                            row: write.first,
                            row_limit: write.limit,
                            column: 0,
                            column_limit: row.bound,
                            value: kNone,
                        },
                    )?;
                }
            }
            let mut id = element.first;
            while id != kNone {
                columns.push(id)?;
                id = self.nodes_[id as usize].next;
            }
            while let Some(id) = columns.pop() {
                if !self.nodes_[id as usize].starts_value {
                    return Ok(false);
                }
                vector::push(
                    input,
                    CArrayRectangle {
                        row: write.first,
                        row_limit: write.limit,
                        column: self.nodes_[id as usize].index,
                        column_limit: self.array_limit(id),
                        value: id,
                    },
                )?;
            }
        }
        Ok(true)
    }

    #[allow(clippy::too_many_arguments)]
    fn freeze_rectangular_spans(
        &mut self,
        node: Node<'a>,
        writes: &mut [CArrayWrite],
        first: usize,
        live: &mut [u8],
        inherited: bool,
        rectangles: &mut &'a [CInitializerRectangle],
        fields: &mut &'a [CInitializerFieldSpans],
        nested: &mut bool,
    ) -> Result<&'a [CInitializerArrayChild], AnalyzerFailure> {
        let mut whole = Vec::new();
        let mut input = Vec::new();
        if !self.rectangle_writes(node, writes, &mut whole, &mut input)? {
            return self.freeze_array_patches(node, writes, first, live, inherited, fields, nested);
        }
        let regions = WinningInitializerRectangles(&input, kNone)?;
        let mut entries = self
            .analyzer_
            .arena_
            .alloc_zeroed_draft_slice::<CInitializerRectangle>(regions.len())?;
        let mut frozen = FlatMap::<u32, GraphRef<'a, CInitializer>, KeyHash>::new();
        for (count, region) in regions.iter().enumerate() {
            let saved = frozen.find_mut(&region.value).copied();
            let plan = if let Some(saved) = saved {
                saved
            } else {
                self.freeze(region.value, first, live, false)?
            };
            if saved.is_none() {
                frozen.insert(&region.value, &plan)?;
            }
            let slot = &mut entries.as_mut_slice()[count];
            slot.set_link_graph(|r| &r.initializer, Some(plan));
            slot.set(|r| &r.row, region.row);
            slot.set(|r| &r.row_limit, region.row_limit);
            slot.set(|r| &r.column, region.column);
            slot.set(|r| &r.column_limit, region.column_limit);
        }
        *rectangles = entries.publish_slice();
        let mut spans = WinningInitializerSpans(&mut whole)?;
        if !inherited {
            spans.retain(|span| self.nodes_[span.value as usize].value.is_some());
        }
        Ok(self
            .freeze_interval_values(&spans, first, live, inherited, node.ty.element_type(), true)?
            .as_slice())
    }

    // Keep a whole repeated row as one value and describe deeper point
    // overrides by byte offset without expanding gaps or covered columns.
    #[allow(clippy::too_many_arguments)]
    fn freeze_array_patches(
        &mut self,
        node: Node<'a>,
        writes: &[CArrayWrite],
        first: usize,
        live: &mut [u8],
        inherited: bool,
        fields: &mut &'a [CInitializerFieldSpans],
        nested: &mut bool,
    ) -> Result<&'a [CInitializerArrayChild], AnalyzerFailure> {
        if !self.analyzer_.c_static_initializer_.get() {
            return Err(Analyzer::error(
                self.analyzer_,
                self.location_,
                Message::new(
                    c"a partial overwrite below two ranged array dimensions requires static storage",
                ),
            ));
        }
        let element = node.ty.element_type().must();
        let mut bases = Vec::new();
        let mut lanes = Vec::new();
        self.freeze_nested_fields(
            writes, &mut bases, element, first, live, inherited, &mut lanes, nested,
        )?;
        *fields = self.analyzer_.arena_.copy_drafts(&mut lanes)?;
        *nested |= !bases.is_empty() && !lanes.is_empty();
        Ok(self
            .freeze_interval_values(&bases, first, live, inherited, Some(element), false)?
            .as_slice())
    }

    fn qualified_container(&self, node: Node<'a>) -> bool {
        let mut owner = node;
        loop {
            if owner.ty.cv & (kVolatile | kAtomic) != 0 {
                return true;
            }
            if owner.parent == kNone {
                return false;
            }
            owner = self.nodes_[owner.parent as usize];
        }
    }

    fn expand_fields(&self, value: Node<'a>) -> bool {
        if value.value.is_some() || value.has_spans {
            return false;
        }
        value.ty.kind == TypeKind::Array || value.ty.unqualified_type().class_entity().is_some()
    }

    fn field_path(
        &mut self,
        fields: &mut FieldPaths<'a>,
        parent: u32,
        child: Node<'a>,
    ) -> Result<u32, AnalyzerFailure> {
        let key = SubobjectKey {
            group: parent,
            index: child.index,
        };
        if let Some(saved) = fields.children.find_mut(&key).copied() {
            return Ok(saved);
        }
        let owner_offset = fields.paths[parent as usize].offset;
        let next = fields.paths[parent as usize].first;
        let mut offset = u64::MAX;
        if child.member.is_none() {
            let mut size = 0;
            let mut alignment = 0;
            if !self
                .analyzer_
                .type_size(child.ty, &mut size, &mut alignment, self.location_)?
            {
                return Err(Analyzer::error(
                    self.analyzer_,
                    self.location_,
                    Message::new(c"a C range designator names an element without a layout"),
                ));
            }
            offset = owner_offset.wrapping_add(size.wrapping_mul(child.index));
        }
        let id = fields.paths.len() as u32;
        vector::push(
            &mut fields.paths,
            FieldPath {
                ty: child.ty,
                member: child.member,
                offset,
                index: child.index,
                parent,
                first: kNone,
                next,
                selections: kNone,
                writes: Vec::new(),
            },
        )?;
        fields.paths[parent as usize].first = id;
        fields.children.insert(&key, &id)?;
        Ok(id)
    }

    fn collect_field_write(
        &mut self,
        fields: &mut FieldPaths<'a>,
        path: u32,
        write: CArrayWrite,
    ) -> Result<(), AnalyzerFailure> {
        let value = self.nodes_[write.value as usize];
        if value.starts_value {
            vector::push(&mut fields.paths[path as usize].writes, write)?;
        }
        if !self.expand_fields(value) {
            if !value.starts_value {
                return Err(Analyzer::error(
                    self.analyzer_,
                    self.location_,
                    Message::new(
                        c"a partial overwrite through an overlapping nested range is not yet supported",
                    ),
                ));
            }
            return Ok(());
        }
        if value.first == kNone {
            return Ok(());
        }
        Analyzer::check_stack(self.analyzer_, self.location_)?;
        if fields.paths[path as usize].offset == u64::MAX {
            let member = fields.paths[path as usize].member.must();
            let parent = fields.paths[path as usize].parent;
            let mut offset = 0;
            if !self.analyzer_.member_offset(
                member.variable.get_as::<VariableEntity>().must(),
                &mut offset,
            )? {
                return Err(Analyzer::error(
                    self.analyzer_,
                    self.location_,
                    Message::new(c"a C range designator names a member without a layout"),
                ));
            }
            fields.paths[path as usize].offset =
                fields.paths[parent as usize].offset.wrapping_add(offset);
        }
        let record = value.ty.unqualified_type().class_entity();
        let current = &mut fields.paths[path as usize];
        if record.is_some_and(|record| record.key.get() == TokenKind::KW_UNION)
            && current.selections == kNone
        {
            current.selections = fields.variants.len() as u32;
            vector::push(&mut fields.variants, Vec::new())?;
        }
        let selections = current.selections;
        let mut id = value.first;
        while id != kNone {
            let child = self.field_path(fields, path, self.nodes_[id as usize])?;
            if selections != kNone {
                vector::push(
                    &mut fields.variants[selections as usize],
                    CArrayWrite {
                        first: write.first,
                        limit: write.limit,
                        value: child,
                        rank: write.rank,
                    },
                )?;
            }
            self.collect_field_write(
                fields,
                child,
                CArrayWrite {
                    first: write.first,
                    limit: write.limit,
                    value: id,
                    rank: write.rank,
                },
            )?;
            id = self.nodes_[id as usize].next;
        }
        Ok(())
    }

    fn retain_field_values(&self, spans: &mut Vec<CArrayWrite>, inherited: bool) -> bool {
        let mut has_value = false;
        let mut count = 0;
        for i in 0..spans.len() {
            let mut span = spans[i];
            if self.expand_fields(self.nodes_[span.value as usize]) {
                if !inherited {
                    continue;
                }
                span.value = kNone;
            } else {
                has_value = true;
            }
            spans[count] = span;
            count += 1;
        }
        spans.truncate(count);
        inherited || has_value
    }

    fn freeze_field_path(
        &mut self,
        build: &mut FieldFreeze<'_, 'a>,
        id: u32,
        ancestors: u32,
        inherited: bool,
        mut layered: bool,
        through_union: bool,
    ) -> Result<(), AnalyzerFailure> {
        let has_children = build.fields.paths[id as usize].first != kNone;
        if has_children {
            Analyzer::check_stack(self.analyzer_, self.location_)?;
        }
        let sorted;
        let winners = if build.fields.paths[id as usize].writes.len() <= 1 {
            &build.fields.paths[id as usize].writes
        } else {
            sorted = WinningInitializerSpans(&mut build.fields.paths[id as usize].writes)?;
            &sorted
        };
        let retained = &mut build.retained;
        retained.clear();
        let mut version = ancestors;
        for winner in winners {
            build.resets.clip(ancestors, *winner, retained)?;
            if has_children {
                version = build.resets.add(version, *winner)?;
            }
        }
        let child_inherits = self.retain_field_values(retained, inherited);
        if !build.retained.is_empty() {
            let path = &build.fields.paths[id as usize];
            let owner = &build.fields.paths[path.parent as usize];
            let member = path.member;
            let owner_ty = owner.ty;
            let path_ty = path.ty;
            let offset = if member.is_some() {
                owner.offset
            } else {
                path.offset
            };
            build.nested |= layered;
            let spans = self.freeze_interval_values(
                &build.retained,
                build.first,
                build.live,
                false,
                Some(path_ty),
                false,
            )?;
            let mut lane = DraftVal::<CInitializerFieldSpans>::zeroed();
            lane.set_link_ref(|f| &f.member, member);
            lane.set_link_ref(|f| &f.owner, Some(owner_ty));
            lane.set(|f| &f.offset, offset);
            lane.set_packed_cell_slice(|f| &f.spans, spans);
            lane.set(
                |f| &f.spans.aux,
                CInitializerFieldMeta {
                    kind: CInitializerFieldKind::Value,
                    through_union,
                },
            );
            vector::push(build.lanes, lane)?;
            layered = true;
        }
        self.freeze_field_children(build, id, version, child_inherits, layered, through_union)
    }

    fn variant_lane(
        &mut self,
        build: &mut FieldFreeze<'_, 'a>,
        id: u32,
        spans: &[CArrayWrite],
        kind: CInitializerFieldKind,
    ) -> Result<(), BadAlloc> {
        if spans.is_empty() {
            return Ok(());
        }
        let path = &build.fields.paths[id as usize];
        let owner = &build.fields.paths[path.parent as usize];
        let member = path.member;
        let owner_ty = owner.ty;
        let owner_offset = owner.offset;
        let mut count = 0usize;
        let mut last_limit = 0u64;
        for span in spans {
            if count == 0 || last_limit != span.first {
                count += 1;
            }
            last_limit = span.limit;
        }
        let mut entries = self
            .analyzer_
            .arena_
            .alloc_zeroed_draft_slice::<CInitializerArrayChild>(count)?;
        let mut out = 0usize;
        for span in spans {
            if out == 0 || entries.as_slice()[out - 1].limit != span.first {
                entries.as_mut_slice()[out].set(|e| &e.index, span.first);
                out += 1;
            }
            entries.as_mut_slice()[out - 1].set(|e| &e.limit, span.limit);
        }
        let published = entries.publish_cell_slice();
        let mut lane = DraftVal::<CInitializerFieldSpans>::zeroed();
        lane.set_link_ref(|f| &f.member, member);
        lane.set_link_ref(|f| &f.owner, Some(owner_ty));
        lane.set(|f| &f.offset, owner_offset);
        lane.set_packed_cell_slice(|f| &f.spans, published);
        lane.set(
            |f| &f.spans.aux,
            CInitializerFieldMeta {
                kind,
                through_union: true,
            },
        );
        vector::push(build.lanes, lane)
    }

    fn freeze_union_children(
        &mut self,
        build: &mut FieldFreeze<'_, 'a>,
        selections: u32,
        ancestors: u32,
        inherited: bool,
        layered: bool,
    ) -> Result<(), AnalyzerFailure> {
        let mut selections = WinningUnionSelections(&build.fields.variants[selections as usize])?;
        let paths = &build.fields.paths;
        sort(&mut selections, |a, b| {
            if a.selection.value == b.selection.value {
                a.selection.first < b.selection.first
            } else {
                paths[a.selection.value as usize].index < paths[b.selection.value as usize].index
            }
        });
        let mut allowed = Vec::new();
        let mut clipped = Vec::new();
        let mut preserve = Vec::new();
        let mut clear = Vec::new();
        let mut next = 0;
        while next != selections.len() {
            allowed.clear();
            let child = selections[next].selection.value;
            loop {
                let choice = selections[next];
                next += 1;
                clipped.clear();
                build
                    .resets
                    .clip(ancestors, choice.selection, &mut clipped)?;
                for mut span in clipped.iter().copied() {
                    span.rank = choice.different;
                    vector::push(&mut allowed, span)?;
                }
                if next == selections.len() || selections[next].selection.value != child {
                    break;
                }
            }
            if allowed.is_empty() {
                continue;
            }
            if inherited {
                preserve.clear();
                clear.clear();
                Self::split_union_resets(
                    build.resets,
                    ancestors,
                    &allowed,
                    &mut clipped,
                    &mut preserve,
                    &mut clear,
                )?;
                self.variant_lane(
                    build,
                    child,
                    &preserve,
                    CInitializerFieldKind::PreserveVariant,
                )?;
                self.variant_lane(build, child, &clear, CInitializerFieldKind::ResetVariant)?;
                build.nested |= !clear.is_empty();
            } else {
                self.variant_lane(build, child, &allowed, CInitializerFieldKind::SelectVariant)?;
            }
            let version = build.resets.restrict_to(ancestors, &allowed)?;
            self.freeze_field_path(build, child, version, inherited, layered, true)?;
        }
        Ok(())
    }

    fn split_union_resets(
        resets: &CInitializerResets,
        ancestors: u32,
        allowed: &[CArrayWrite],
        clipped: &mut Vec<CArrayWrite>,
        preserve: &mut Vec<CArrayWrite>,
        clear: &mut Vec<CArrayWrite>,
    ) -> Result<(), BadAlloc> {
        // A later whole-object value supersedes a switch made before it.
        // Otherwise the switch clears inherited bytes before patching.
        for span in allowed {
            clipped.clear();
            if span.rank != 0 {
                resets.clip(ancestors, *span, clipped)?;
            }
            let mut first = span.first;
            for reset in clipped.iter().copied() {
                if first != reset.first {
                    vector::push(
                        preserve,
                        CArrayWrite {
                            first,
                            limit: reset.first,
                            value: span.value,
                            rank: 0,
                        },
                    )?;
                }
                vector::push(clear, reset)?;
                first = reset.limit;
            }
            if first != span.limit {
                vector::push(
                    preserve,
                    CArrayWrite {
                        first,
                        limit: span.limit,
                        value: span.value,
                        rank: 0,
                    },
                )?;
            }
        }
        Ok(())
    }

    fn freeze_field_children(
        &mut self,
        build: &mut FieldFreeze<'_, 'a>,
        parent: u32,
        ancestors: u32,
        inherited: bool,
        layered: bool,
        through_union: bool,
    ) -> Result<(), AnalyzerFailure> {
        let selections = build.fields.paths[parent as usize].selections;
        if selections != kNone {
            return self.freeze_union_children(build, selections, ancestors, inherited, layered);
        }
        let mut sorted = SmallList::<u32, 8>::new();
        {
            let paths = &build.fields.paths;
            let mut child = paths[parent as usize].first;
            while child != kNone {
                sorted.push(child)?;
                child = paths[child as usize].next;
            }
            let ids = sorted.as_mut_slice();
            sort(ids, |a, b| {
                paths[a as usize].index < paths[b as usize].index
            });
        }
        for &id in sorted.iter() {
            self.freeze_field_path(build, id, ancestors, inherited, layered, through_union)?;
        }
        Ok(())
    }

    fn direct_field_writes(
        &mut self,
        writes: &[CArrayWrite],
        whole: &mut Vec<CArrayWrite>,
        direct: &mut Vec<DirectMemberWrite<'a>>,
    ) -> Result<bool, BadAlloc> {
        for write in writes {
            let value = self.nodes_[write.value as usize];
            if value.starts_value {
                vector::push(whole, *write)?;
            }
            if value.value.is_some() {
                continue;
            }
            let mut id = value.first;
            while id != kNone {
                let field = self.nodes_[id as usize];
                if !field.starts_value {
                    return Ok(false);
                }
                vector::push(
                    direct,
                    DirectMemberWrite {
                        member: field.member.must(),
                        write: CArrayWrite {
                            first: write.first,
                            limit: write.limit,
                            value: id,
                            rank: write.rank,
                        },
                    },
                )?;
                id = self.nodes_[id as usize].next;
            }
        }
        Ok(true)
    }

    #[allow(clippy::too_many_arguments)]
    fn freeze_direct_fields(
        &mut self,
        direct: &mut [DirectMemberWrite<'a>],
        owner: &'a Type,
        resets: &mut CInitializerResets,
        version: u32,
        first: usize,
        live: &mut [u8],
        lanes: &mut Vec<DraftVal<'a, CInitializerFieldSpans>>,
    ) -> Result<(), AnalyzerFailure> {
        sort(direct, |a, b| {
            a.member.ordinal.get() < b.member.ordinal.get()
        });
        let mut writes = Vec::new();
        let mut retained = Vec::new();
        let mut begin = 0;
        while begin != direct.len() {
            let member = direct[begin].member;
            writes.clear();
            retained.clear();
            loop {
                let write = direct[begin].write;
                begin += 1;
                vector::push(&mut writes, write)?;
                if begin == direct.len() || !ptr::eq(direct[begin].member, member) {
                    break;
                }
            }
            let sorted;
            let winners = if writes.len() == 1 {
                &writes
            } else {
                sorted = WinningInitializerSpans(&mut writes)?;
                &sorted
            };
            for winner in winners {
                resets.clip(version, *winner, &mut retained)?;
            }
            if !retained.is_empty() {
                let spans =
                    self.freeze_interval_values(&retained, first, live, false, None, false)?;
                let mut lane = DraftVal::<CInitializerFieldSpans>::zeroed();
                lane.set_link_ref(|f| &f.member, Some(member));
                lane.set_link_ref(|f| &f.owner, Some(owner));
                lane.set(|f| &f.offset, 0);
                lane.set_packed_cell_slice(|f| &f.spans, spans);
                lane.set(
                    |f| &f.spans.aux,
                    CInitializerFieldMeta {
                        kind: CInitializerFieldKind::Value,
                        through_union: false,
                    },
                );
                vector::push(lanes, lane)?;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn freeze_field_spans(
        &mut self,
        node: Node<'a>,
        writes: &[CArrayWrite],
        spans: &mut Vec<CArrayWrite>,
        first: usize,
        live: &mut [u8],
        inherited: bool,
        nested: &mut bool,
    ) -> Result<&'a [CInitializerFieldSpans], AnalyzerFailure> {
        let ty = node.ty.element_type().must();
        let record = ty.unqualified_type().class_entity();
        if record.is_none()
            || (!self.analyzer_.c_static_initializer_.get()
                && (ty.cv & (kVolatile | kAtomic) != 0 || self.qualified_container(node)))
        {
            return Err(Analyzer::error(
                self.analyzer_,
                self.location_,
                Message::new(
                    c"overlapping range initialization of these record elements is not yet supported",
                ),
            ));
        }
        let record = record.must();
        let mut lanes = Vec::new();
        let mut whole = Vec::new();
        let mut direct = Vec::new();
        if record.key.get() != TokenKind::KW_UNION
            && self.direct_field_writes(writes, &mut whole, &mut direct)?
        {
            *spans = WinningInitializerSpans(&mut whole)?;
            let mut resets = CInitializerResets::new(spans, node.count)?;
            let version = resets.root(spans)?;
            self.retain_field_values(spans, inherited);
            self.freeze_direct_fields(
                &mut direct,
                ty,
                &mut resets,
                version,
                first,
                live,
                &mut lanes,
            )?;
        } else {
            self.freeze_nested_fields(
                writes, spans, ty, first, live, inherited, &mut lanes, nested,
            )?;
        }
        Ok(self.analyzer_.arena_.copy_drafts(&mut lanes)?)
    }

    #[allow(clippy::too_many_arguments)]
    fn freeze_nested_fields(
        &mut self,
        writes: &[CArrayWrite],
        spans: &mut Vec<CArrayWrite>,
        ty: &'a Type,
        first: usize,
        live: &mut [u8],
        inherited: bool,
        lanes: &mut Vec<DraftVal<'a, CInitializerFieldSpans>>,
        nested: &mut bool,
    ) -> Result<(), AnalyzerFailure> {
        let mut fields = FieldPaths {
            paths: Vec::new(),
            children: FlatMap::new(),
            variants: Vec::new(),
        };
        vector::push(
            &mut fields.paths,
            FieldPath {
                ty,
                member: None,
                offset: 0,
                index: 0,
                parent: kNone,
                first: kNone,
                next: kNone,
                selections: kNone,
                writes: Vec::new(),
            },
        )?;
        for write in writes {
            self.collect_field_write(&mut fields, 0, *write)?;
        }
        *spans = WinningInitializerSpans(&mut fields.paths[0].writes)?;
        let mut resets = CInitializerResets::new(writes, 0)?;
        let version = resets.root(spans)?;
        let child_inherits = self.retain_field_values(spans, inherited);
        let mut build = FieldFreeze {
            fields: &mut fields,
            resets: &mut resets,
            lanes,
            retained: Vec::new(),
            first,
            live,
            nested: false,
        };
        self.freeze_field_children(&mut build, 0, version, child_inherits, false, false)?;
        *nested = build.nested;
        Ok(())
    }

    fn patch_path(&mut self, id: u32) -> Result<u32, BadAlloc> {
        let node = self.nodes_[id as usize];
        if node.starts_value {
            return Ok(0);
        }
        if node.first == kNone || (node.child_count != 1 && !node.has_spans) {
            return Ok(kNone);
        }
        if let Some(path) = self.node_paths_.find_mut(&id).copied() {
            return Ok(path);
        }
        let key = self.patch_step(node.first)?;
        let path = if key.suffix != kNone
            && self.uniform_patch(&key, self.nodes_[node.first as usize].next)?
        {
            self.intern_patch_path(&key)?
        } else {
            kNone
        };
        self.node_paths_.insert(&id, &path)?;
        Ok(path)
    }

    fn patch_step(&mut self, id: u32) -> Result<PatchPath, BadAlloc> {
        Ok(PatchPath {
            index: self.nodes_[id as usize].index,
            limit: self.array_limit(id),
            suffix: self.patch_path(id)?,
        })
    }

    fn uniform_patch(&mut self, first: &PatchPath, mut id: u32) -> Result<bool, BadAlloc> {
        while id != kNone {
            if self.patch_step(id)? != *first {
                return Ok(false);
            }
            id = self.nodes_[id as usize].next;
        }
        Ok(true)
    }

    fn intern_patch_path(&mut self, key: &PatchPath) -> Result<u32, BadAlloc> {
        let found = self.patch_paths_.find_mut(key).copied();
        let path = if let Some(found) = found {
            found
        } else {
            (self.patch_paths_.size() + 1) as u32
        };
        if found.is_none() {
            self.patch_paths_.insert(key, &path)?;
        }
        Ok(path)
    }

    fn write_path(&mut self, id: u32) -> Result<u64, BadAlloc> {
        let path = self.patch_path(id)?;
        // Patches without a single coverage path have not been compared.
        Ok(if path == kNone {
            u64::from(kNone) + u64::from(id)
        } else {
            u64::from(path)
        })
    }

    fn independent_spans(
        &mut self,
        writes: &[CArrayWrite],
        spans: &[CArrayWrite],
        inherited: bool,
    ) -> Result<bool, BadAlloc> {
        let mut next = 0;
        let mut furthest = PatchEnd::default();
        let mut other = PatchEnd::default();
        for span in spans {
            if self.nodes_[span.value as usize].starts_value {
                continue;
            }
            if inherited && self.nodes_[span.value as usize].repeat_value {
                return Ok(false);
            }
            while next != writes.len() && writes[next].first < span.limit {
                let write = writes[next];
                next += 1;
                ExtendPatchEnds(
                    &mut furthest,
                    &mut other,
                    PatchEnd {
                        path: self.write_path(write.value)?,
                        limit: write.limit,
                    },
                );
            }
            let different = if self.write_path(span.value)? == furthest.path {
                other.limit
            } else {
                furthest.limit
            };
            if different > span.first {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

struct FieldPath<'a> {
    ty: &'a Type,
    member: Option<&'a DataMember>,
    offset: u64,
    index: u64,
    parent: u32,
    first: u32,
    next: u32,
    selections: u32,
    writes: Vec<CArrayWrite>,
}

struct FieldPaths<'a> {
    variants: Vec<Vec<CArrayWrite>>,
    children: FlatMap<SubobjectKey, u32, SubobjectHash>,
    paths: Vec<FieldPath<'a>>,
}

struct FieldFreeze<'f, 'a> {
    fields: &'f mut FieldPaths<'a>,
    resets: &'f mut CInitializerResets,
    lanes: &'f mut Vec<DraftVal<'a, CInitializerFieldSpans>>,
    retained: Vec<CArrayWrite>,
    first: usize,
    live: &'f mut [u8],
    nested: bool,
}

#[derive(Clone, Copy)]
struct DirectMemberWrite<'a> {
    member: &'a DataMember,
    write: CArrayWrite,
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn c_designated_list(
        &self,
        list: AstNode<'a, BracedInitList>,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        static_flexible: bool,
    ) -> Result<(), AnalyzerFailure> {
        let mut builder = CInitializerBuilder::new(self, scope);
        let Some(plan) = builder.build(list, ty, static_flexible)? else {
            return Ok(());
        };
        let facts = self.new_facts_node(
            list.upcast(),
            plan.get().r#type.get(),
            ValueCategory::LValue,
        )?;
        facts.as_ref().or_flags(kCInitializer);
        if builder.has_flexible_elements() {
            facts.as_ref().or_flags(kFlexibleElements);
        }
        facts.set_tagged_graph(|f| &f.data, Some(plan));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn c_union_cast(
        &self,
        expr: AstNode<'a, CastExpr>,
        mut ty: &'a Type,
        record: &'a ClassEntity,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, ExprFacts>>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let location = expr_ref.base_.location;
        let message = c"casting a value to a union is a GNU C extension";
        if !self.c_explicit_extension_.get()
            && let Some(positions) = self.positions_.get()
            && !positions.allow_gnu_c_extension(location, message)?
        {
            Self::substitution_error(self, location, Message::new(message), false)?;
            return Ok(None);
        }
        let Some(operand) = self.typed(expr_ref.operand.get(), scope)? else {
            return Ok(None);
        };
        if !self.require_complete(Some(record))? {
            return Ok(None);
        }
        ty = ty.unqualified_type();
        let facts = self.new_facts_node(expr.upcast(), Some(ty), ValueCategory::PRValue)?;
        let mut plan_draft = DraftVal::<CInitializer>::zeroed();
        plan_draft.set_link_ref(|p| &p.r#type, Some(ty));
        plan_draft.set_link_node(|p| &p.value, expr_ref.operand.get());
        let plan = CInitializer::alloc_plain(self.arena_, plan_draft)?;
        let source = self.decayed(operand)?;
        let rules = self.conversions();
        if !rules.c_type_compatible(source, ty, true)? {
            let mut selected = record.members.get();
            while let Some(member) = selected {
                let variable = member.variable.get().must();
                if !variable.name.get().is_null()
                    && rules.c_type_compatible(source, variable.r#type.get().must(), true)?
                {
                    break;
                }
                selected = member.next.get();
            }
            let Some(selected) = selected else {
                Self::substitution_error(
                    self,
                    location,
                    Message::new(c"a cast to a C union requires a compatible member type"),
                    false,
                )?;
                return Ok(None);
            };
            let member_type = selected.variable.get().must().r#type.get().must();
            let operand_expr = expr_ref.operand.get().must();
            if self
                .convert_node(operand_expr, member_type, false, false)?
                .is_none()
            {
                return Ok(None);
            }
            let mut member_draft = DraftVal::<CInitializer>::zeroed();
            member_draft.set_link_ref(|p| &p.r#type, Some(member_type));
            member_draft.set_link_node(|p| &p.value, Some(operand_expr));
            let member = CInitializer::alloc_plain(self.arena_, member_draft)?;
            let mut child_draft = DraftVal::<CInitializerRecordChild>::zeroed();
            child_draft.set_link_graph(|c| &c.initializer, Some(member.as_graph_ref()));
            child_draft.set_link_ref(|c| &c.member, Some(selected));
            child_draft.set(|c| &c.index, selected.ordinal.get() as u64);
            let children = self.arena_.copy_drafts(&mut [child_draft])?;
            plan.set_link_node(|p| &p.value, None);
            plan.as_ref().starts_value.set(true);
            plan.set_either_slice(|p| &p.children, EitherSliceDraft::from_left(children));
        }
        facts.as_ref().or_flags(kCInitializer);
        facts.set_tagged_graph(|f| &f.data, Some(plan.as_graph_ref()));
        Ok(Some(facts))
    }
}

pub(super) fn CInitializerOf<'a>(
    expression: Option<AstNode<'a, Expr>>,
) -> Option<GraphRef<'a, CInitializer>> {
    let expression = expression?;
    let facts = expression.get().facts.get()?;
    if facts.flags() & kCInitializer != 0 {
        facts.c_initializer()
    } else {
        None
    }
}

pub(super) fn CInitializerOperand<'a>(
    value: Option<AstNode<'a, Expr>>,
) -> Option<AstNode<'a, Expr>> {
    value.map(c_initializer_operand)
}
