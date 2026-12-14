//! Translation of dev/src/sema/analyzer_classes.cpp.
#![forbid(unsafe_code)]

use super::aggregates_h::MemberInitialized;
use super::analysis_records_h::BodyContext;
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message, PendingMemberInitializer};
use super::analyzer_keys_h::{
    ClosureContextHash, ClosureContextKey, LocalNumberHash, LocalNumberKey,
};
use super::ast_declarations_h::{ClassSpecifier, EnumSpecifier, Enumerator};
use super::ast_expressions_h::Expr;
use super::ast_names_h::{Name, NameComponentKind};
use super::ast_types_h::{Attribute, AttributeKind, DeclSpecifier, Declarator};
use super::constant_values_h::WideHigh;
use super::conversions_cpp::SameCRecordDefinition;
use super::conversions_h::{ClassCompleter, ClassOfRef, SameCEnumValue};
use super::declaration_records_h::Specifiers;
use super::entity_records_h::{
    BaseClass, ClassEntity, DataMember, Entity, EntityKind, EnumEntity, EnumeratorEntity,
    FactState, NamespaceEntity, VariableEntity,
};
use super::flat_map_h::FlatMap;
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{
    CommonTypeRef, ConvertIntegral, ConvertWideIntegral, HeldAsWideConstant, IntegralKind,
    IntegralKindOf, IsIntegralType, IsScopedEnumeration, IsSignedConstant, IsWideIntegral,
    PromotedTypeRef, Representable, SmallestTypeForRef,
};
use super::lookup_h::{LookupFilter, LookupResult};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Access, Constant, Type, TypeKind};
use super::source_language_h::CEdition;
use super::template_records_h::{IsClassTemplate, IsDependentMember, TemplateRole};
use super::token_kind_h::TokenKind;
use super::type_table_h::TypeTable;
use super::vtable_records_h::{VirtualBase, VirtualBaseCount, VirtualBaseView, VirtualFacts};
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::Link;
use crate::compat::byte_string::{BorrowedCStr, ByteString};
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, RefNode};
use std::cell::Cell;
use std::ffi::c_void;
use std::io::Write;
use std::ptr;
use std::sync::atomic::AtomicU8;

// C++'s escaped local static const object has a distinct address. Interior-mutable
// static storage prevents LLVM merging it with an equal immutable constant;
// it is never written, borrowed as a mutable reference or observed except as an id.
static UNNAMED_KEY: AtomicU8 = AtomicU8::new(0);

fn packed_enum(specifier: &EnumSpecifier) -> bool {
    let mut attribute = specifier.attributes.get();
    while let Some(current) = attribute {
        if current.kind == AttributeKind::Packed {
            return true;
        }
        attribute = current.get().next.get();
    }
    false
}

fn IsUnion(key: TokenKind) -> bool {
    key == TokenKind::KW_UNION
}

fn FlexibleMemberType(ty: &Type) -> bool {
    ty.kind == TypeKind::Array && !ty.has_array_bound() && !ty.runtime_array()
}

struct CRecordRedefinition<'a> {
    entity: &'a ClassEntity,
}

impl<'a> CRecordRedefinition<'a> {
    fn new(entity: &'a ClassEntity) -> Self {
        entity.c_definition_active.set(true);
        Self { entity }
    }
}

impl Drop for CRecordRedefinition<'_> {
    fn drop(&mut self) {
        self.entity.c_definition_active.set(false);
    }
}

struct CEnumDefinition<'a> {
    entity: Option<&'a EnumEntity>,
}

impl<'a> CEnumDefinition<'a> {
    fn new(entity: Option<&'a EnumEntity>) -> Self {
        if let Some(entity) = entity {
            entity.definition_active.set(true);
        }
        Self { entity }
    }
}

impl Drop for CEnumDefinition<'_> {
    fn drop(&mut self) {
        if let Some(entity) = self.entity {
            entity.definition_active.set(false);
        }
    }
}

fn CEnumFits(bits: u128, negative: bool, kind: IntegralKind) -> bool {
    if kind.is_signed {
        (negative || bits >> (kind.bits - 1) == 0) && ConvertWideIntegral(bits, kind) == bits
    } else {
        !negative && (kind.bits == 128 || bits >> kind.bits == 0)
    }
}

#[derive(Default)]
struct CEnumRange {
    least: u128,
    greatest: u128,
}

impl CEnumRange {
    fn add(&mut self, bits: u128, negative: bool) {
        if negative {
            if self.least == 0 || bits < self.least {
                self.least = bits;
            }
        } else if bits > self.greatest {
            self.greatest = bits;
        }
    }

    fn fits(&self, kind: IntegralKind) -> bool {
        CEnumFits(self.least, self.least != 0, kind) && CEnumFits(self.greatest, false, kind)
    }

    fn r#type<'g>(&self, types: &TypeTable<'g>, is_signed: bool, packed: bool) -> Option<&'g Type> {
        use FundamentalType as F;
        const SIGNED_TYPES: [F; 5] = [
            F::SignedChar,
            F::ShortInt,
            F::Int,
            F::LongInt,
            F::LongLongInt,
        ];
        const UNSIGNED_TYPES: [F; 5] = [
            F::UnsignedChar,
            F::UnsignedShortInt,
            F::UnsignedInt,
            F::UnsignedLongInt,
            F::UnsignedLongLongInt,
        ];
        let candidates = if is_signed {
            &SIGNED_TYPES
        } else {
            &UNSIGNED_TYPES
        };
        for &candidate in &candidates[if packed { 0 } else { 2 }..] {
            let ty = types.fundamental_record(candidate).must();
            let mut kind = IntegralKind::new(0, false, false, false);
            IntegralKindOf(ty, &mut kind);
            if self.fits(kind) {
                return Some(ty);
            }
        }
        None
    }
}

// Rust supplies the frozen std::hash<const Identifier*> specialization through
// the FlatMap hash parameter. The map keeps the existing fallible slot owner.
#[derive(Default)]
struct CEnumNameHash;

impl super::flat_map_h::FlatMapHash<*const Identifier> for CEnumNameHash {
    fn hash(&self, name: &*const Identifier) -> u64 {
        name.addr() as u64
    }
}

impl<'a> ClassCompleter<'a, AnalyzerFailure> for Analyzer<'a> {
    #[inline(always)]
    fn rules(&self) -> &super::conversions_h::ConversionRules<'a, AnalyzerFailure> {
        &self.conversions_
    }

    fn complete(&self, cls: &'a ClassEntity) -> Result<(), AnalyzerFailure> {
        self.require_complete(Some(cls))?;
        Ok(())
    }

    fn begin_c_composite_record(
        &self,
        prototype: &'a ClassEntity,
    ) -> Result<&'a ClassEntity, AnalyzerFailure> {
        let owner_node = prototype
            .base
            .owner
            .handle()
            .map(|h| self.arena_.own_graph(h));
        let entity = self.new_entity_node::<ClassEntity>(
            EntityKind::Class,
            prototype.base.name.borrow(),
            owner_node,
            None,
        )?;
        let ty = self.types_.named(TypeKind::Class, entity.upcast())?;
        entity.set_link_ref(|c| &c.base.r#type, Some(ty));
        let entity_ref = entity.as_ref();
        entity_ref.key.set(prototype.key.get());
        let label = prototype.label.as_cstr().map(BorrowedCStr::new);
        entity.set_cstr_link(|c| &c.label, label);
        let scope = self.new_scope_node(
            ScopeKind::Class,
            owner_node,
            None,
            Some(entity.upcast()),
            label,
        )?;
        entity.set_same_link(|c| &c.scope, Some(scope));
        entity_ref.pack.set(prototype.pack.get());
        entity_ref.packed.set(prototype.packed.get());
        entity_ref
            .alignment_request
            .set(prototype.alignment_request.get());
        entity_ref
            .alignment_request_gnu
            .set(prototype.alignment_request_gnu.get());
        entity_ref
            .c_definition_alignment
            .set(prototype.c_definition_alignment.get());
        entity_ref.anonymous.set(prototype.anonymous.get());
        entity_ref.empty.set(prototype.empty.get());
        entity_ref
            .c_has_named_member
            .set(prototype.c_has_named_member.get());
        entity_ref
            .c_contains_flexible_array
            .set(prototype.c_contains_flexible_array.get());
        entity_ref
            .c_contains_nested_flexible_array
            .set(prototype.c_contains_nested_flexible_array.get());
        entity_ref.copy_members.set(FactState::Done);
        Ok(entity_ref)
    }

    fn finish_c_composite_record(
        &self,
        record: &'a ClassEntity,
        prototype: &'a ClassEntity,
        member_types: &[&'a Type],
    ) -> Result<(), AnalyzerFailure> {
        let record_node = self.arena_.own_graph(
            record
                .base
                .r#type
                .get()
                .must()
                .entity
                .handle()
                .must()
                .cast::<ClassEntity>(),
        );
        let scope = record_node.get_same_link(|c| &c.scope).must();
        let mut original = prototype.members.get();
        while let Some(orig) = original {
            let ty = member_types[record.member_count.get() as usize];
            let earlier = orig.variable.get_as::<VariableEntity>().must();
            let earlier_ptr = ptr::from_ref(earlier);
            let variable = self.new_entity_node::<VariableEntity>(
                EntityKind::Variable,
                earlier.base.name.borrow(),
                Some(scope),
                Some(ty),
            )?;
            let variable_ref = variable.as_ref();
            let variable_ptr = ptr::from_ref(variable_ref);
            variable_ref.member.set(true);
            variable_ref.bit_field.set(orig.bit_field.get());
            variable_ref
                .alignment_request
                .set(earlier.alignment_request.get());
            let alias = self.aligned_variables_.find(earlier_ptr.cast());
            if alias != PointerMap::kMissing {
                self.aligned_variables_.set(variable_ptr.cast(), alias)?;
            }
            if ty.kind == TypeKind::Pointer {
                let pointee = self
                    .aligned_variables_
                    .find(earlier_ptr.cast::<u8>().wrapping_add(1).cast());
                if pointee != PointerMap::kMissing {
                    self.aligned_variables_
                        .set(variable_ptr.cast::<u8>().wrapping_add(1).cast(), pointee)?;
                }
            }
            let member = self.arena_.alloc_node(DataMember {
                variable: Link::null(),
                width: Cell::new(orig.width.get()),
                bit_field: Cell::new(orig.bit_field.get()),
                access: Cell::new(orig.access.get()),
                overlapping: Cell::new(false),
                packed: Cell::new(orig.packed.get()),
                offset: Cell::new(0),
                ordinal: Cell::new(record.member_count.get()),
                c_alignment: Cell::new(0),
                next: Link::null(),
                unit_offset: Cell::new(0),
                unit_bytes: Cell::new(0),
                unit_split: Cell::new(0),
                unit_shared: Cell::new(false),
            })?;
            member.set_link(|m| &m.variable, Some(variable.upcast()));
            record
                .member_count
                .set(record.member_count.get().wrapping_add(1));
            variable.set_link(|v| &v.data_member, Some(member));
            if let Some(last) = record_node.get_same_link(|c| &c.last_member) {
                last.set_link(|m| &m.next, Some(member));
            } else {
                record_node.set_link(|c| &c.members, Some(member));
            }
            record_node.set_same_link(|c| &c.last_member, Some(member));
            if let Some(var_name) = variable_ref.base.name.borrow() {
                let binding = self.new_binding_node(
                    BindingKind::Variable,
                    Some(var_name),
                    Some(variable.upcast()),
                    Some(ty),
                )?;
                Analyzer::print_in_node(scope, binding);
                Analyzer::declare_in(self, scope, binding)?;
            } else {
                let Some(child_handle) = ty
                    .unqualified_type()
                    .entity
                    .handle()
                    .and_then(|e| e.downcast::<ClassEntity>())
                else {
                    original = orig.next.get();
                    continue;
                };
                let child = child_handle.get();
                if !child.anonymous.get() {
                    self.c_anonymous_field_bindings(variable, scope, 0)?;
                    original = orig.next.get();
                    continue;
                }
                let child_node = self.arena_.own_graph(child_handle);
                if child.storage.is_null() {
                    let storage = self.new_binding_node(
                        BindingKind::Variable,
                        None,
                        Some(variable.upcast()),
                        Some(ty),
                    )?;
                    Binding::set_hidden(storage.as_ref(), true);
                    child_node.set_link(|c| &c.storage, Some(storage));
                }
                let mut field = child_node
                    .get_same_link(|c| &c.scope)
                    .must()
                    .get_same_link(|s| &s.bindings);
                while let Some(f) = field {
                    let f_ref = f.as_ref();
                    if !Binding::hidden(f_ref)
                        && !f_ref.name.is_null()
                        && f_ref.kind == BindingKind::Variable
                    {
                        let binding = self.new_binding_node(
                            BindingKind::Variable,
                            f_ref.name.borrow(),
                            f.get_same_link(|b| &b.entity),
                            f_ref.r#type.get(),
                        )?;
                        Analyzer::print_in_node(scope, binding);
                        Analyzer::declare_in(self, scope, binding)?;
                    }
                    field = f.get_same_link(|b| &b.next);
                }
            }
            original = orig.next.get();
        }
        record.complete.set(true);
        Ok(())
    }

    fn c23_alignments(&self) -> Option<&crate::compat::reentrant::Slot<PointerMap>> {
        Some(&self.aligned_variables_)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn c_named_anonymous_member(
        &self,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        alignment: u64,
        alignment_specifier: Option<RefNode<'a, Attribute>>,
    ) -> Result<(), AnalyzerFailure> {
        if !ClassOfRef(ty).must().complete.get() {
            return Err(self.error(
                location,
                Message::new(c"anonymous member has an incomplete record type"),
            ));
        }
        let where_ = self.declaration_scope_node(scope);
        let storage = self.new_entity_node::<VariableEntity>(
            EntityKind::Variable,
            None,
            Some(where_),
            Some(ty),
        )?;
        storage.member.set(true);
        if let Some(specifier) = alignment_specifier {
            self.request_alignment(storage.as_ref(), alignment, Some(specifier.get()))?;
        }
        let owner = where_
            .get_same_link(|s| &s.entity)
            .must()
            .cast::<ClassEntity>();
        self.add_data_member(owner, storage.upcast(), 0, false, location, false)?;
        self.c_anonymous_field_bindings(storage, scope, location)
    }

    fn c_anonymous_field_bindings(
        &self,
        object: ArenaNode<'a, VariableEntity>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let where_ = self.declaration_scope_node(scope);
        let record_node = self.arena_.own_graph(
            object
                .as_ref()
                .base
                .r#type
                .get()
                .must()
                .unqualified_type()
                .entity
                .handle()
                .must()
                .cast::<ClassEntity>(),
        );
        let mut member = record_node
            .get_same_link(|c| &c.scope)
            .must()
            .get_same_link(|s| &s.bindings);
        while let Some(m) = member {
            let m_ref = m.as_ref();
            if !Binding::hidden(m_ref) && m_ref.kind == BindingKind::Variable {
                let entry = self
                    .names_
                    .find(where_.as_ref(), m_ref.name.borrow().must());
                if entry.is_some_and(|entry| entry.value.is_some()) {
                    return Err(self.error(
                        location,
                        Message::new(
                            c"anonymous member conflicts with a declaration in the enclosing record",
                        ),
                    ));
                }
                let field_node = m
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<VariableEntity>();
                let field_ptr = ptr::from_ref(field_node.as_ref());
                let alias = super::entity_records_h::alloc_anonymous_field_alias_in(
                    self.arena_,
                    field_node,
                    where_,
                    object,
                )?;
                let alias_ptr = ptr::from_ref(alias.as_ref());
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.graph_
                        .entities
                        .set(self.graph_.entities.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.graph_
                        .entities
                        .update(|mut counter| *counter.pre_increment());
                }
                let alignment = self.aligned_variables_.find(field_ptr.cast());
                if alignment != PointerMap::kMissing {
                    self.aligned_variables_.set(alias_ptr.cast(), alignment)?;
                }
                let pointee = self
                    .aligned_variables_
                    .find(field_ptr.cast::<u8>().wrapping_add(1).cast());
                if pointee != PointerMap::kMissing {
                    self.aligned_variables_
                        .set(alias_ptr.cast::<u8>().wrapping_add(1).cast(), pointee)?;
                }
                let injected = self.new_binding_node(
                    BindingKind::Variable,
                    alias.as_ref().base.base.name.borrow(),
                    Some(alias.upcast().upcast()),
                    alias.as_ref().base.base.r#type.get(),
                )?;
                Self::print_in_node(scope, injected);
                Self::declare_in(self, where_, injected)?;
            }
            member = m.get_same_link(|b| &b.next);
        }
        Ok(())
    }

    pub(super) fn virtual_base_list(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
    ) -> Result<(), BadAlloc> {
        self.virtual_base_scratch_.clear_drafts();
        self.virtual_base_marks_.clear();
        let entity_ref = entity.as_ref();
        let mut base = entity_ref.bases.get();
        while let Some(edge) = base {
            let cls = edge.class();
            if edge.is_virtual.get() {
                let cls_key = ptr::from_ref(cls).cast();
                let position = self.virtual_base_marks_.find(cls_key);
                let mut vb = DraftVal::<'a, VirtualBase>::zeroed();
                vb.set_value_link_ref(|v| &v.base, Some(edge));
                vb.set(|v| &v.direct, true);
                if position == PointerMap::kMissing {
                    crate::compat::cpp_try!(
                        self.virtual_base_marks_
                            .set(cls_key, self.virtual_base_scratch_.len() as u32)
                    );
                    crate::compat::cpp_try!(self.virtual_base_scratch_.push_non_drop(vb));
                } else {
                    self.virtual_base_scratch_
                        .set_draft_at(position as usize, vb);
                }
            }
            for inherited_vb in VirtualBaseView(cls) {
                let inherited = inherited_vb.base_record();
                let inherited_cls = inherited.class();
                let inherited_key = ptr::from_ref(inherited_cls).cast();
                if self.virtual_base_marks_.find(inherited_key) != PointerMap::kMissing {
                    continue;
                }
                crate::compat::cpp_try!(
                    self.virtual_base_marks_
                        .set(inherited_key, self.virtual_base_scratch_.len() as u32)
                );
                let made = crate::compat::cpp_try!(BaseClass::alloc_in(
                    self.arena_,
                    inherited.handle(),
                    true,
                    Access::Public,
                    false,
                ));
                let mut vb = DraftVal::<'a, VirtualBase>::zeroed();
                vb.set_value_link_ref(|v| &v.base, Some(made.as_ref()));
                vb.set(|v| &v.direct, false);
                crate::compat::cpp_try!(self.virtual_base_scratch_.push_non_drop(vb));
            }
            base = edge.next.get();
        }
        if self.virtual_base_scratch_.is_empty() {
            return Ok(());
        }
        let stored =
            crate::compat::cpp_try!(self.virtual_base_scratch_.copy_drafts_to_arena(self.arena_));
        let facts = crate::compat::cpp_try!(VirtualFacts::alloc_in(self.arena_, stored));
        entity.set_same_link(|c| &c.virtuals, Some(facts));
        Ok(())
    }

    pub(super) fn distinct_direct_bases(
        &self,
        entity: &ClassEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if entity.base_count.get() < 2 {
            return Ok(());
        }
        if entity.base_count.get() <= 8 {
            let mut a = entity.bases.get();
            while let Some(first) = a {
                let mut b = first.next.get();
                while let Some(second) = b {
                    if first.base.ptr() == second.base.ptr() {
                        return Err(self.error(
                            location,
                            Message::new(c"a class named twice as a direct base class"),
                        ));
                    }
                    b = second.next.get();
                }
                a = first.next.get();
            }
            return Ok(());
        }
        let mut seen = PointerMap::new();
        let mut node = entity.bases.get();
        while let Some(base) = node {
            if seen.find(base.base.ptr().cast()) != PointerMap::kMissing {
                return Err(self.error(
                    location,
                    Message::new(c"a class named twice as a direct base class"),
                ));
            }
            crate::compat::cpp_try!(
                seen.set(base.base.ptr().cast(), 1)
                    .map_err(AnalyzerFailure::Allocation)
            );
            node = base.next.get();
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn new_class(
        &self,
        key: TokenKind,
        name: Option<&'a Identifier>,
        owner: Option<ArenaNode<'a, Scope>>,
    ) -> Result<ArenaNode<'a, ClassEntity>, BadAlloc> {
        let entity = crate::compat::cpp_try!(self.new_entity_node::<ClassEntity>(
            EntityKind::Class,
            name,
            owner,
            None,
        ));
        let entity_ref = entity.as_ref();
        entity_ref.key.set(key);
        entity.set_cstr_link(
            |c| &c.label,
            name.map(|n| BorrowedCStr::new(n.spelling_cstr())),
        );
        let ty = crate::compat::cpp_try!(self.types_.named(TypeKind::Class, entity.upcast()));
        entity.set_link_ref(|c| &c.base.r#type, Some(ty));
        if let Some(body_function) = self.body_field(|body| &body.function)
            && owner.is_some_and(|o| o.kind == ScopeKind::Block || o.kind == ScopeKind::Function)
        {
            if let Some(name) = name {
                entity_ref.local_discriminator.set(crate::compat::cpp_try!(
                    self.local_number(ptr::from_ref(name).cast())
                ));
            }
            if body_function.is_none_or(|f| !f.instantiated.get()) {
                crate::compat::cpp_try!(self.graph_.local_classes.push(entity_ref));
            }
        }
        Ok(entity)
    }

    #[inline(never)]
    pub(super) fn local_number(&self, key: *const c_void) -> Result<u16, BadAlloc> {
        let probe = LocalNumberKey {
            function: self
                .body_field(|body| &body.function)
                .flatten()
                .map_or(ptr::null(), ptr::from_ref),
            key,
        };
        let Some(earlier) = self.local_numbers_.find(&probe) else {
            crate::compat::cpp_try!(self.local_numbers_.insert(&probe, &1));
            return Ok(0);
        };
        let next = earlier.wrapping_add(1);
        crate::compat::cpp_try!(self.local_numbers_.set(&probe, &next));
        Ok(if earlier < 0xffff { earlier } else { 0xffff } as u16)
    }

    pub(super) fn number_unnamed_local_type(&self, entity: &'a Entity) -> Result<(), BadAlloc> {
        if !self.body_.is_null()
            && let Some(owner) = entity.owner.get()
            && (owner.kind == ScopeKind::Block || owner.kind == ScopeKind::Function)
        {
            let number =
                crate::compat::cpp_try!(self.local_number(ptr::from_ref(&UNNAMED_KEY).cast()));
            crate::compat::cpp_try!(
                self.graph_
                    .unnamed_local_ordinals
                    .set(ptr::from_ref(entity).cast(), number as u32)
            );
        }
        Ok(())
    }
}

impl LocalNumberHash {
    pub fn hash(&self, key: &LocalNumberKey) -> usize {
        (key.function as usize).wrapping_mul(0x9E3779B97F4A7C15u64 as usize) ^ key.key as usize
    }
}

impl ClosureContextHash {
    pub fn hash(&self, key: &ClosureContextKey) -> usize {
        (key.context as usize).wrapping_mul(0x9E3779B97F4A7C15u64 as usize)
            ^ (key.signature as usize).wrapping_add(key.default_argument as usize)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn alias_template_id(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let last = name.last_component();
        if !last.has_arguments {
            return Ok(false);
        }
        let last_ident = last.identifier().must();
        let saved = self.last_prefix_.get();
        let found = if name.qualified() {
            // `name_prefix` only inspects `0..components.len() - 1`, never the last component.
            let prefix = crate::compat::cpp_try!(self.name_prefix_of(name, scope, false));
            crate::compat::cpp_try!(self.lookup_in(&prefix, last_ident, LookupFilter::Ordinary))
        } else {
            crate::compat::cpp_try!(self.names_.unqualified(
                scope.as_ref(),
                last_ident,
                LookupFilter::Ordinary,
            ))
        };
        self.last_prefix_.set(saved);
        Ok(found.binding.is_some_and(|binding| {
            binding.kind == BindingKind::TypeAlias
                && binding
                    .entity
                    .get()
                    .is_some_and(|entity| entity.kind() == EntityKind::AliasTemplate)
        }))
    }

    pub(super) fn redeclared_enum(
        &self,
        s: &EnumSpecifier,
        target: &'a Scope,
        underlying: Option<&'a Type>,
    ) -> Result<Option<ArenaNode<'a, EnumEntity>>, AnalyzerFailure> {
        let Some(tag) = self
            .names_
            .find(
                target,
                s.name.get().must().last_component().identifier().must(),
            )
            .and_then(|entry| entry.tag)
        else {
            return Ok(None);
        };
        if tag.entity.get().must().kind() != EntityKind::Enum {
            return Err(self.error(
                s.location,
                Message::new(c"enumeration name redeclared as a different kind of type"),
            ));
        }
        let entity = tag.get_same_link(|b| &b.entity).must().cast::<EnumEntity>();
        let entity_ref = entity.as_ref();
        if self.member_scope_.get().is_some_and(|s| ptr::eq(target, s))
            && tag.access.get() != self.member_access()
        {
            return Err(self.error(
                s.location,
                Message::new(c"enumeration redeclared with different member access"),
            ));
        }
        if !s.has_body && !s.scoped && underlying.is_none() && !entity_ref.scoped.get() {
            return Ok(Some(entity));
        }
        if self.c_source_.get()
            && !entity_ref.fixed.get()
            && !s.scoped
            && !entity_ref.scoped.get()
            && underlying.is_none()
        {
            return Ok(Some(entity));
        }
        let mut expected = underlying;
        if expected.is_none() && s.scoped {
            expected = self.types_.fundamental_record(FundamentalType::Int);
        }
        if entity_ref.scoped.get() != s.scoped
            || !entity_ref.fixed.get()
            || expected.is_none()
            || entity_ref.underlying.get().must().canonical.ptr() != expected.must().canonical.ptr()
        {
            return Err(self.error(
                s.location,
                Message::new(c"enumeration redeclared differently"),
            ));
        }
        Ok(Some(entity))
    }

    #[inline(never)]
    pub(super) fn attribute_alignment_with_standard(
        &self,
        mut list: Option<RefNode<'a, Attribute>>,
        scope: Option<ArenaNode<'a, Scope>>,
        mut packed: Option<&mut bool>,
        mut no_inline: Option<&mut bool>,
        on_class: bool,
        mut c_standard: Option<&mut u32>,
    ) -> Result<u64, AnalyzerFailure> {
        let mut alignment = 0;
        while let Some(attr_node) = list {
            let attribute = attr_node.get();
            if attribute.on_class != on_class {
                list = attribute.next.get();
                continue;
            }
            match attribute.kind {
                AttributeKind::Alignas => {
                    if attribute.pack {
                        return Err(self.error(
                            attribute.location,
                            Message::new(c"an alignment expansion that names no parameter pack"),
                        ));
                    }
                    if attribute.on_type.get() && !attribute.gnu {
                        return Err(self.error(
                            attribute.location,
                            Message::new(c"an alignment-specifier applied to a type"),
                        ));
                    }
                    let value;
                    if attribute.r#type().is_none() && attribute.expression.is_null() {
                        value = 16;
                    } else if let Some(type_id) = attribute.r#type() {
                        let c_alignas = self.c_source_.get() && !attribute.gnu;
                        let scope_node = scope.must();
                        let ty = if c_alignas {
                            self.c_type_query(type_id.get(), scope_node)?
                        } else {
                            self.type_id(type_id.get(), scope_node)?
                        };
                        let alias_alignment = if c_alignas {
                            self.type_id_alignment_.get()
                        } else {
                            0
                        };
                        let Some(mut ty) = ty else {
                            return Ok(alignment);
                        };
                        if c_alignas {
                            let Some(elem) = Self::alignment_element_ref(ty, true) else {
                                return Err(self.error(
                                    attribute.location,
                                    Message::new(c"alignas of an incomplete array type"),
                                ));
                            };
                            ty = elem;
                        }
                        let mut size = 0;
                        let mut align = 0;
                        if !crate::compat::cpp_try!(self.type_size(
                            ty,
                            &mut size,
                            &mut align,
                            attribute.location,
                        )) {
                            return Err(self.error(
                                attribute.location,
                                Message::new(c"alignas of an incomplete type"),
                            ));
                        }
                        value = if alias_alignment != 0 {
                            u64::from(alias_alignment)
                        } else {
                            align
                        };
                    } else {
                        let expr = attribute.expression.get().must();
                        let mut constant = Constant::zero();
                        if self.semantic() {
                            crate::compat::cpp_try!(self.integral_constant_operand(
                                expr,
                                scope.must(),
                                None,
                            ));
                        }
                        if self.deferred_reserved_call() {
                            return Ok(alignment);
                        }
                        let evaluated = if attribute.kind == AttributeKind::Alignas {
                            self.integer_constant_expression(
                                expr,
                                scope,
                                &mut constant,
                                true,
                                None,
                                false,
                            )?
                        } else {
                            self.constant_value(Some(expr), scope, &mut constant, true)?
                        };
                        if !evaluated {
                            return Ok(alignment);
                        }
                        value = constant.bits;
                        if value & value.wrapping_sub(1) != 0 {
                            return Err(self.error(
                                attribute.location,
                                Message::new(c"an alignment that is not a power of two"),
                            ));
                        }
                        if self.c_source_.get() && !attribute.gnu && value > u64::from(u32::MAX) {
                            return Err(self.error(
                                attribute.location,
                                Message::new(c"an alignment outside the supported range"),
                            ));
                        }
                    }
                    if value > alignment {
                        alignment = value;
                    }
                    if let Some(standard) = c_standard.as_deref_mut()
                        && !attribute.gnu
                        && value > u64::from(*standard)
                    {
                        *standard = value as u32;
                    }
                }
                AttributeKind::NoInline => {
                    if let Some(slot) = no_inline.as_deref_mut() {
                        *slot = true;
                    }
                }
                AttributeKind::Packed => {
                    if let Some(slot) = packed.as_deref_mut() {
                        *slot = true;
                    }
                }
                AttributeKind::VectorSize
                | AttributeKind::ExtVectorType
                | AttributeKind::Mode
                | AttributeKind::TransparentUnion
                | AttributeKind::Cleanup
                | AttributeKind::Uninitialized
                | AttributeKind::ExcludeFromExplicitInstantiation
                | AttributeKind::AlwaysInline
                | AttributeKind::Overloadable
                | AttributeKind::Unavailable
                | AttributeKind::GnuInline
                | AttributeKind::Used
                | AttributeKind::NoReturn
                | AttributeKind::ReturnsNonNull
                | AttributeKind::Malloc
                | AttributeKind::Cold
                | AttributeKind::Naked
                | AttributeKind::Startup
                | AttributeKind::Shutdown
                | AttributeKind::WasmImportModule
                | AttributeKind::WasmImportName
                | AttributeKind::WasmExportName
                | AttributeKind::AsmLabel
                | AttributeKind::ObjectAlias
                | AttributeKind::Weak
                | AttributeKind::Section
                | AttributeKind::AbiTag
                | AttributeKind::MayAlias
                | AttributeKind::Pure
                | AttributeKind::Const
                | AttributeKind::UsingIfExists
                | AttributeKind::NoUniqueAddress => (),
                _ => (),
            }
            list = attribute.next.get();
        }
        Ok(alignment)
    }

    pub(super) fn has_may_alias(mut list: Option<RefNode<'_, Attribute>>) -> bool {
        while let Some(attr) = list {
            if attr.kind == AttributeKind::MayAlias {
                return true;
            }
            list = attr.get().next.get();
        }
        false
    }

    pub(super) fn declarator_has_may_alias(mut d: Option<RefNode<'_, Declarator>>) -> bool {
        while let Some(decl) = d {
            if Self::has_may_alias(decl.get().attributes.get()) {
                return true;
            }
            d = decl.get().nested.get();
        }
        false
    }

    pub(super) fn note_may_alias(&self, mut ty: &'a Type) -> Result<(), AnalyzerFailure> {
        if self.template_depth_.get() != 0 {
            return Ok(());
        }
        ty = ty.unqualified_type();
        while ty.kind == TypeKind::Array {
            ty = ty.element_type().must().unqualified_type();
        }
        if let Some(cls) = ClassOfRef(ty) {
            cls.may_alias.set(true);
        } else if ty.kind != TypeKind::Function && ty.kind != TypeKind::Vector {
            crate::compat::cpp_try!(self.graph_.may_alias_types.push(ty));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn check_c_record_member(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        variable: GraphRef<'a, Entity>,
        location: u32,
        quiet_c_extensions: bool,
    ) -> Result<(), AnalyzerFailure> {
        let invalid_tail =
            c"a flexible array must be the last member of a struct with another named member";
        let entity_ref = entity.as_ref();
        if entity_ref.c_contains_flexible_array.get()
            && FlexibleMemberType(
                entity_ref
                    .last_member
                    .get()
                    .must()
                    .variable
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
            )
        {
            return Err(self.error(location, Message::new(invalid_tail)));
        }
        let ty = variable.r#type.get().must();
        let is_union = IsUnion(entity_ref.key.get());
        if FlexibleMemberType(ty) {
            if is_union || !entity_ref.c_has_named_member.get() {
                return Err(self.error(location, Message::new(invalid_tail)));
            }
            if self.c_before_c99_.get() && !quiet_c_extensions {
                crate::compat::cpp_try!(self.require_c_extension(
                    location,
                    CEdition::C99,
                    c"flexible array members require C99",
                ));
            }
            entity_ref.c_contains_flexible_array.set(true);
        }
        let nested = ClassOfRef(ty);
        if let Some(nested_cls) = nested
            && nested_cls.c_contains_flexible_array.get()
        {
            let message = c"a struct member containing a flexible array is a GNU C extension";
            if !is_union
                && let Some(positions) = self.positions_.get()
                && !crate::compat::cpp_try!(positions.allow_gnu_c_extension(location, message))
            {
                return Err(self.error(location, Message::new(message)));
            }
            entity_ref.c_contains_flexible_array.set(true);
        }
        let element = if ty.kind == TypeKind::Array {
            Self::ObjectClassOf(ty)
        } else {
            nested
        };
        entity_ref.c_contains_nested_flexible_array.set(
            entity_ref.c_contains_nested_flexible_array.get()
                | element.is_some_and(|e| {
                    e.c_contains_flexible_array.get() || e.c_contains_nested_flexible_array.get()
                }),
        );
        entity_ref.c_has_named_member.set(
            entity_ref.c_has_named_member.get()
                | (!variable.name.is_null() || nested.is_some_and(|n| n.c_has_named_member.get())),
        );
        Ok(())
    }

    #[inline(never)]
    pub(super) fn class_body(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        s: RefNode<'a, ClassSpecifier>,
        parent: Option<ArenaNode<'a, Scope>>,
        print: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.as_ref();
        let scope = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::Class,
            parent,
            print,
            Some(entity.upcast()),
            entity_ref.label.as_cstr().map(BorrowedCStr::new),
        ));
        entity.set_same_link(|c| &c.scope, Some(scope));
        let s_ref = s.get();
        entity_ref.is_final.set(s_ref.r#final);
        crate::compat::cpp_try!(
            self.reject_noreturn(s_ref.attributes.get(), c"noreturn attribute on a class",)
        );
        let mut packed = false;
        let mut no_inline = false;
        if self.template_depth_.get() == 0 {
            let alignment = crate::compat::cpp_try!(self.attribute_alignment(
                s_ref.attributes.get(),
                parent,
                Some(&mut packed),
                Some(&mut no_inline),
                false,
            )) as u32;
            entity_ref
                .alignment_request
                .set(entity_ref.alignment_request.get().max(alignment));
            if alignment != 0 && self.c23_.get() {
                entity_ref.c_definition_alignment.set(alignment);
            }
            entity_ref.alignment_request_gnu.set(true);
            let mut attribute = s_ref.attributes.get();
            while let Some(attr) = attribute {
                if attr.kind == AttributeKind::Alignas && !attr.gnu && !attr.on_class {
                    entity_ref.alignment_request_gnu.set(false);
                }
                attribute = attr.get().next.get();
            }
        }
        entity_ref.pack.set(s_ref.pack);
        entity_ref.packed.set(packed);
        if Self::has_may_alias(s_ref.attributes.get()) {
            entity_ref.may_alias.set(true);
        }
        if let Some(class_name) = entity_ref.base.name.borrow()
            && !self.c_source_.get()
        {
            let injected = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Type,
                Some(class_name),
                Some(entity.upcast()),
                entity_ref.base.r#type.get(),
            ));
            Binding::set_hidden(injected.as_ref(), true);
            injected.key.set(entity_ref.key.get());
            crate::compat::cpp_try!(Self::declare_in(self, scope, injected));
        }
        crate::compat::cpp_try!(self.base_classes(entity, s_ref, parent));
        entity_ref.aggregate_bases.set(self.cxx17_.get());
        let mut base = entity_ref.bases.get();
        while let Some(edge) = base
            && entity_ref.aggregate_bases.get()
        {
            entity_ref.aggregate_bases.set(
                edge.access.get() == Access::Public
                    && !edge.is_virtual.get()
                    && VirtualBaseCount(edge.class()) == 0,
            );
            base = edge.next.get();
        }
        let first_deferred = self.deferred_.len();
        let first_throw = self.pending_throws_.len();
        let first_override = self.exception_overrides_.len();
        let saved_access = self.current_access_.get();
        let saved_member_scope = self.member_scope_.get();
        self.current_access_
            .set(if s_ref.key == TokenKind::KW_CLASS {
                TokenKind::KW_PRIVATE
            } else {
                TokenKind::KW_PUBLIC
            });
        self.member_scope_.set(Some(scope.as_ref()));
        self.class_depth_
            .set(self.class_depth_.get().wrapping_add(1));
        let unnamed = entity_ref.base.name.is_null();
        self.unnamed_class_depth_.set(
            self.unnamed_class_depth_
                .get()
                .wrapping_add(u32::from(unnamed)),
        );
        if !self.class_instantiations_.is_empty()
            && self
                .class_instantiations_
                .last_map(|e| e.copy.as_ptr())
                .unwrap()
                == s.as_ptr()
        {
            let last_idx = self.class_instantiations_.len() - 1;
            let members = s_ref.members.as_nodes();
            for (i, member) in members.iter().enumerate() {
                self.class_instantiations_.update_at(last_idx, |entry| {
                    entry.declared = i as u32;
                });
                crate::compat::cpp_try!(self.declaration(member.must(), scope));
            }
        } else {
            crate::compat::cpp_try!(self.declarations(&s_ref.members, scope));
        }
        self.class_depth_
            .set(self.class_depth_.get().wrapping_sub(1));
        self.unnamed_class_depth_.set(
            self.unnamed_class_depth_
                .get()
                .wrapping_sub(u32::from(unnamed)),
        );
        self.current_access_.set(saved_access);
        self.member_scope_.set(saved_member_scope);
        entity_ref.complete.set(true);
        if print.is_none() && self.c23_.get() {
            // This member list supplies only comparison facts. The original
            // type retains its own layout and synthesized members.
            if self.class_depth_.get() == 0 {
                crate::compat::cpp_try!(self.finish_class_exceptions(first_throw, first_override));
                crate::compat::cpp_try!(self.finish_class_nesting(first_deferred));
            }
            return Ok(());
        }
        let mut member = if entity_ref.anonymous.get() {
            entity_ref.members.get()
        } else {
            None
        };
        while let Some(m) = member
            && !entity_ref.members_initialized.get()
        {
            entity_ref.members_initialized.set(MemberInitialized(m));
            member = m.next.get();
        }
        if self.template_depth_.get() == 0 {
            crate::compat::cpp_try!(self.virtual_base_list(entity));
        }
        entity_ref
            .dynamic
            .set(entity_ref.polymorphic.get() || VirtualBaseCount(entity_ref) != 0);
        entity_ref.empty.set(!entity_ref.dynamic.get());
        member = entity_ref.members.get();
        while let Some(m) = member
            && entity_ref.empty.get()
        {
            let var = m.variable.get().must();
            let var_ty = var.r#type.get().must();
            entity_ref.empty.set(
                (m.bit_field.get() && m.width.get() == 0 && var.name.is_null())
                    || (m.overlapping.get() && ClassOfRef(var_ty).is_some_and(|c| c.empty.get())),
            );
            member = m.next.get();
        }
        let mut base = entity_ref.bases.get();
        while let Some(edge) = base
            && entity_ref.empty.get()
        {
            entity_ref
                .empty
                .set(!edge.is_virtual.get() && edge.class().empty.get());
            base = edge.next.get();
        }
        if self.semantic() && self.template_depth_.get() == 0 {
            crate::compat::cpp_try!(self.declare_destructor(entity, s_ref.location));
            if !entity_ref.inherits_constructors.is_null() {
                crate::compat::cpp_try!(self.declare_inherited_constructors(entity));
            }
            crate::compat::cpp_try!(self.classify_copy_members(entity));
            if entity_ref.polymorphic.get()
                && self.virtual_names_.find(
                    self.assign_key_
                        .get()
                        .map_or(ptr::null(), ptr::from_ref)
                        .cast(),
                ) != PointerMap::kMissing
            {
                crate::compat::cpp_try!(self.implicit_copy_members(entity_ref));
                for assignment in [
                    entity.get_same_link(|c| &c.copy_assignment),
                    entity.get_same_link(|c| &c.move_assignment),
                ] {
                    if let Some(node) = assignment
                        && node.as_ref().implicit.get()
                    {
                        crate::compat::cpp_try!(self.override_facts(node, entity, s_ref.location,));
                    }
                }
            }
            crate::compat::cpp_try!(self.virtual_facts(entity, s_ref.location));
            if entity_ref.key.get() == TokenKind::KW_UNION {
                let mut initialized = 0u32;
                let mut member = entity_ref.members.get();
                while let Some(m) = member {
                    initialized = initialized.wrapping_add(u32::from(MemberInitialized(m)));
                    member = m.next.get();
                }
                if initialized > 1 {
                    return Err(self.error(
                        s_ref.location,
                        Message::new(c"a union has several default member initializers"),
                    ));
                }
            }
        } else {
            entity_ref.copy_members.set(FactState::Done);
        }
        if entity_ref.alignment_request.get() != 0 && self.template_depth_.get() == 0 {
            let mut size = 0;
            let mut alignment = 0;
            crate::compat::cpp_try!(self.type_size(
                entity_ref.base.r#type.get().must(),
                &mut size,
                &mut alignment,
                s_ref.location,
            ));
        }
        if self.class_depth_.get() == 0 {
            crate::compat::cpp_try!(self.finish_class_exceptions(first_throw, first_override));
            crate::compat::cpp_try!(self.finish_class_nesting(first_deferred));
        }
        Ok(())
    }

    pub(super) fn base_classes(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        s: &'a ClassSpecifier,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.as_ref();
        let saved_deferral = self.access_deferral_.get();
        let pending = self.pending_access_.len();
        self.access_deferral_.set(if self.semantic() {
            scope.map(ArenaNode::as_ref)
        } else {
            None
        });
        for base in s.bases.as_slice() {
            if base.pack && self.template_depth_.get() == 0 {
                return Err(self.error(
                    base.location,
                    Message::new(c"a pack expansion outside a template"),
                ));
            }
            let name = base.name.get().must();
            let decltype_base = name.components.len() == 1
                && !name.global
                && name.last_component().kind == NameComponentKind::Decltype;
            let result = if decltype_base {
                LookupResult::default()
            } else {
                crate::compat::cpp_try!(self.lookup_name(
                    name.get(),
                    scope.must(),
                    LookupFilter::Elaborated,
                ))
            };
            if base.pack {
                base.dependent.set(true);
                entity_ref.dependent_bases.set(true);
                continue;
            }
            let ty = if decltype_base {
                crate::compat::cpp_try!(
                    self.decltype_base_type(name.get().last_component().decltype_operand(), scope)
                )
            } else if let Some(binding) = result.binding {
                crate::compat::cpp_try!(self.binding_type(binding.as_ref(), base.location))
            } else {
                None
            };
            let Some(ty) = ty else {
                return Err(self.error(
                    base.location,
                    Message::new(c"an invalid decltype-specifier as a base"),
                ));
            };
            let ty = ty.unqualified_type();
            if self.template_depth_.get() != 0 && self.dependent_type(ty) {
                base.dependent.set(true);
                entity_ref.dependent_bases.set(true);
                continue;
            }
            if ty.kind != TypeKind::Class {
                return Err(self.error(base.location, Message::new(c"base is not a class")));
            }
            let cls = ty.entity.get_as::<ClassEntity>().must();
            if !crate::compat::cpp_try!(self.require_complete(Some(cls))) {
                return Err(self.error(base.location, Message::new(c"base class is incomplete")));
            }
            entity_ref
                .dependent_bases
                .set(entity_ref.dependent_bases.get() || cls.dependent_bases.get());
            if cls.is_final.get() {
                return Err(self.error(
                    base.location,
                    Message::new(c"a final class used as a base class"),
                ));
            }
            if self.semantic()
                && self.template_depth_.get() != 0
                && !decltype_base
                && let Some(prefix_scope) = self.last_prefix_.get().scope
                && prefix_scope.kind == ScopeKind::Class
            {
                crate::compat::cpp_try!(Self::check_access(
                    self,
                    result.binding.map(ArenaNode::as_ref),
                    prefix_scope.get().entity.get_as::<ClassEntity>(),
                    None,
                    scope.map(ArenaNode::as_ref),
                    base.location,
                ));
            }
            if IsUnion(cls.key.get()) || IsUnion(entity_ref.key.get()) {
                return Err(self.error(base.location, Message::new(c"unions have no base classes")));
            }
            let access = if base.has_access {
                base.access
            } else if s.key == TokenKind::KW_CLASS {
                TokenKind::KW_PRIVATE
            } else {
                TokenKind::KW_PUBLIC
            };
            let node = crate::compat::cpp_try!(BaseClass::alloc_in(
                self.arena_,
                ty.entity
                    .handle()
                    .and_then(GraphRef::downcast::<ClassEntity>)
                    .must(),
                base.is_virtual,
                if access == TokenKind::KW_PRIVATE {
                    Access::Private
                } else if access == TokenKind::KW_PROTECTED {
                    Access::Protected
                } else {
                    Access::Public
                },
                base.dependent.get(),
            ));
            if let Some(last) = entity.get_same_link(|c| &c.last_base) {
                last.set_link(|b| &b.next, Some(node));
            } else {
                entity.set_link(|c| &c.bases, Some(node));
            }
            entity.set_same_link(|c| &c.last_base, Some(node));
            entity_ref
                .base_count
                .set(entity_ref.base_count.get().wrapping_add(1));
            entity_ref
                .polymorphic
                .set(entity_ref.polymorphic.get() || cls.polymorphic.get());
            entity_ref.has_conversion_functions.set(
                entity_ref.has_conversion_functions.get() || cls.has_conversion_functions.get(),
            );
        }
        crate::compat::cpp_try!(self.distinct_direct_bases(entity_ref, s.location));
        self.access_deferral_.set(saved_deferral);
        let mut i = pending;
        while i < self.pending_access_.len() {
            let check = self.pending_access_.at(i);
            crate::compat::cpp_try!(Self::check_access(
                self,
                Some(check.binding),
                Some(check.naming),
                check.object,
                entity_ref.scope.get(),
                check.location,
            ));
            i += 1;
        }
        self.pending_access_.truncate(pending);
        Ok(())
    }

    pub(super) fn decltype_base_type(
        &self,
        operand: Option<Node<'a, Expr>>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if self.template_depth_.get() == 0
            || crate::compat::cpp_try!(self.type_dependent(operand, scope.must()))
        {
            return self.decltype_type(operand, scope);
        }
        let depth = self.template_depth_.get();
        self.template_depth_.set(0);
        let ty = crate::compat::cpp_try!(self.decltype_type(operand, scope));
        self.template_depth_.set(depth);
        Ok(ty)
    }

    #[inline(never)]
    pub(super) fn anonymous_union(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        specifiers: &Specifiers<'a>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        alignment: u64,
        alignment_specifier: Option<RefNode<'a, Attribute>>,
    ) -> Result<(), AnalyzerFailure> {
        let where_ = self.declaration_scope_node(scope);
        let entity_ref = entity.as_ref();
        if !IsUnion(entity_ref.key.get()) && where_.kind != ScopeKind::Class {
            return Err(self.error(
                location,
                Message::new(c"declaration does not declare anything"),
            ));
        }
        if self.c_source_.get() && where_.kind == ScopeKind::Class && !specifiers.quiet_c_extensions
        {
            self.require_c_extension(
                location,
                CEdition::C11,
                c"anonymous structure and union members require C11",
            )?;
        }
        let unnamed_namespace = where_.kind == ScopeKind::Namespace
            && where_.entity.get().is_some_and(|e| e.name.is_null())
            && where_.entity.get_as::<NamespaceEntity>().must().depth.get() != 0;
        if where_.kind == ScopeKind::Namespace && !specifiers.is_static && !unnamed_namespace {
            return Err(self.error(
                location,
                Message::new(c"anonymous union in a named or the global namespace must be static"),
            ));
        }
        let class_spec = specifiers
            .type_specifier
            .must()
            .get()
            .class_specifier()
            .must();
        let label = crate::compat::cpp_try!(
            self.anonymous_class_label(class_spec.get(), !specifiers.leading_specifiers)
        );
        entity.set_cstr_link(|c| &c.label, Some(label));
        let entity_scope = entity.get_same_link(|c| &c.scope).must();
        entity_scope.set_cstr_link(|s| &s.label, Some(label));
        let mut member = entity_scope.get_same_link(|s| &s.bindings);
        while let Some(m) = member {
            let m_ref = m.as_ref();
            if Binding::hidden(m_ref) || (self.c_source_.get() && m_ref.kind == BindingKind::Type) {
                member = m.get_same_link(|b| &b.next);
                continue;
            }
            if m_ref.kind != BindingKind::Variable {
                return Err(self.error(
                    location,
                    Message::new(c"an anonymous union can only have non-static data members"),
                ));
            }
            let entry = self
                .names_
                .find(where_.as_ref(), m_ref.name.borrow().must());
            if entry.is_some_and(|entry| entry.value.is_some() || entry.r#type.is_some()) {
                return Err(self.error(
                    location,
                    Message::new(
                        c"anonymous union member conflicts with a declaration in the enclosing scope",
                    ),
                ));
            }
            let injected = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Variable,
                m_ref.name.borrow(),
                m.get_same_link(|b| &b.entity),
                m_ref.r#type.get(),
            ));
            Self::print_in_node(scope, injected);
            crate::compat::cpp_try!(Self::declare_in(self, where_, injected));
            member = m.get_same_link(|b| &b.next);
        }
        if where_.kind == ScopeKind::Class {
            let owner = where_
                .get_same_link(|s| &s.entity)
                .must()
                .cast::<ClassEntity>();
            let storage = crate::compat::cpp_try!(self.new_entity_node::<VariableEntity>(
                EntityKind::Variable,
                None,
                Some(where_),
                entity_ref.base.r#type.get(),
            ));
            if let Some(align_spec) = alignment_specifier {
                self.request_alignment(storage.as_ref(), alignment, Some(align_spec.get()))?;
            }
            crate::compat::cpp_try!(self.add_data_member(
                owner,
                storage.upcast(),
                0,
                false,
                location,
                false,
            ));
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Variable,
                None,
                Some(storage.upcast()),
                entity_ref.base.r#type.get(),
            ));
            Binding::set_hidden(binding.as_ref(), true);
            entity.set_link(|c| &c.storage, Some(binding));
            owner
                .non_pod
                .set(owner.non_pod.get() || self.current_access_.get() != TokenKind::KW_PUBLIC);
            return Ok(());
        }
        if !self.semantic() || self.template_depth_.get() != 0 {
            return Ok(());
        }
        let suffix = label
            .as_c_str()
            .to_bytes()
            .strip_prefix(b"__anonymous_union_type__")
            .must();
        let mut storage_label =
            crate::compat::cpp_try!(ByteString::from_bytes(b"__anonymous_union_storage__"));
        crate::compat::cpp_try!(storage_label.append(suffix));
        let storage = crate::compat::cpp_try!(self.new_entity_node::<VariableEntity>(
            EntityKind::Variable,
            None,
            Some(where_),
            entity_ref.base.r#type.get(),
        ));
        let storage_ref = storage.as_ref();
        storage_ref.defined.set(true);
        storage_ref.is_static.set(specifiers.is_static);
        storage_ref
            .internal_linkage
            .set(where_.kind == ScopeKind::Namespace);
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Variable,
            None,
            Some(storage.upcast()),
            entity_ref.base.r#type.get(),
        ));
        let copied_label = crate::compat::cpp_try!(self.copy_label_bytes(storage_label.as_bytes()));
        binding.set_cstr_link(|b| &b.label, Some(copied_label));
        Binding::set_hidden(binding.as_ref(), true);
        entity.set_link(|c| &c.storage, Some(binding));
        self.arena_.set_ast_ref_link_graph(
            class_spec,
            |c| &c.storage,
            Some(binding.as_graph_ref()),
        );
        self.with_body_context_if_null(BodyContext::zeroed, || {
            crate::compat::cpp_try!(self.default_initialize(
                storage_ref,
                entity_ref.base.r#type.get().must(),
                location,
            ));
            Ok::<(), AnalyzerFailure>(())
        })?;
        Ok(())
    }

    #[inline(never)]
    pub(super) fn name_unnamed_type(
        &self,
        specifiers: &mut Specifiers<'a>,
        mut name: Option<&'a Identifier>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let where_ = self.declaration_scope_node(scope);
        if where_.kind == ScopeKind::Class && !specifiers.is_typedef {
            name = None;
        }
        if self.semantic() && !specifiers.is_typedef {
            name = None;
        }
        let Some(binding) = specifiers.declared_binding else {
            return Ok(());
        };
        let declared = specifiers.declared.must();
        if declared.kind() == EntityKind::Class {
            let entity = declared.cast::<ClassEntity>();
            let label = if let Some(ident) = name {
                BorrowedCStr::new(ident.spelling_cstr())
            } else {
                crate::compat::cpp_try!(
                    self.anonymous_class_label(
                        specifiers
                            .type_specifier
                            .must()
                            .class_specifier()
                            .must()
                            .get(),
                        false,
                    )
                )
            };
            entity.set_cstr_link(|c| &c.label, Some(label));
            let entity_scope = entity.get_same_link(|c| &c.scope).must();
            entity_scope.set_cstr_link(|s| &s.label, Some(label));
            if let Some(ident) = name {
                entity.set_identity_link(|c| &c.base.name, Some(ident));
                binding.set_identity_link(|b| &b.name, Some(ident));
                Binding::set_hidden(binding.as_ref(), false);
            }
            return Ok(());
        }
        let entity = declared.cast::<EnumEntity>();
        if let Some(ident) = name {
            entity.set_identity_link(|e| &e.base.name, Some(ident));
            entity.set_cstr_link(|e| &e.label, Some(BorrowedCStr::new(ident.spelling_cstr())));
            binding.set_identity_link(|b| &b.name, Some(ident));
            Binding::set_hidden(binding.as_ref(), false);
            return Ok(());
        }
        let mut buffer = [0u8; 40];
        let mut output = &mut buffer[..];
        self.anonymous_enums_
            .set(self.anonymous_enums_.get().wrapping_add(1));
        write!(output, "__anonymous_enum{}", self.anonymous_enums_.get()).unwrap();
        let length = 40 - output.len();
        let label = crate::compat::cpp_try!(self.copy_label_bytes(&buffer[..length]));
        entity.set_cstr_link(|e| &e.label, Some(label));
        Ok(())
    }

    pub(super) fn earlier_class(
        &self,
        scope: &'a Scope,
        name: &'a Identifier,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let mut result =
            crate::compat::cpp_try!(self.names_.declared(scope, name, LookupFilter::Elaborated,));
        if !result.found()
            && let Some(tag) = self.names_.find(scope, name).and_then(|entry| entry.tag)
            && tag.invisible()
        {
            result.binding = Some(tag);
        }
        Ok(result)
    }

    #[inline(never)]
    pub(super) fn elaborated_class(
        &self,
        s: RefNode<'a, DeclSpecifier>,
        scope: ArenaNode<'a, Scope>,
        lone: bool,
        is_friend: bool,
        mut printed: Option<&mut Option<ArenaNode<'a, Binding>>>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        let specifier = s.get();
        let name = specifier.name().must();
        let written = name.get();
        let last = written.last_component();
        let key = specifier.keyword;
        if last.kind != NameComponentKind::Identifier {
            return Err(self.error(written.location, Message::new(c"invalid class name")));
        }
        let last_ident = last.identifier().must();
        let mut where_ = self.declaration_scope_node(scope);
        while self.c_source_.get() && where_.kind == ScopeKind::Class {
            where_ = where_.get_same_link(|sc| &sc.parent).must();
        }
        if last.has_arguments {
            return self.elaborated_template_id(written, scope, key, lone, is_friend);
        }
        if lone && !is_friend && !written.qualified() && Self::instance_class(Some(where_.as_ref()))
        {
            let mut declared = Specifiers::zeroed();
            if crate::compat::cpp_try!(self.declare_member_instance(
                None,
                name,
                key,
                where_,
                &mut declared,
            )) {
                if let Some(slot) = printed.as_deref_mut() {
                    *slot = declared.declared_binding;
                }
                return Ok(declared.declared);
            }
        }
        if is_friend
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()))
        {
            let parameters = &self.template_list_.get().must().get().parameters;
            for parameter in parameters.iter() {
                let parameter = parameter.get().must();
                if !parameter.default_type.is_null() || !parameter.default_value.is_null() {
                    return Err(self.error(
                        parameter.location,
                        Message::new(
                            c"a default template argument in a friend class template declaration",
                        ),
                    ));
                }
            }
        }
        if written.qualified() || !lone || is_friend {
            let mut result = LookupResult::default();
            if written.qualified() {
                result = crate::compat::cpp_try!(self.lookup_name(
                    written,
                    scope,
                    LookupFilter::Elaborated,
                ));
                if self.failed() {
                    return Ok(None);
                }
                if let Some(binding) = result.binding
                    && IsDependentMember(binding.as_ref())
                {
                    return Ok(binding.get_same_link(|b| &b.entity));
                }
            } else if is_friend {
                crate::compat::cpp_try!(self.friend_class_lookup(
                    scope,
                    last_ident,
                    written,
                    &mut result
                ));
            } else {
                if self.c_source_.get() {
                    result.binding = self.names_.c_tag(scope.as_ref(), last_ident);
                } else {
                    result = crate::compat::cpp_try!(self.names_.unqualified(
                        scope.as_ref(),
                        last_ident,
                        LookupFilter::Elaborated,
                    ));
                }
                if !self.c_source_.get() && !result.found() {
                    let mut target = where_.as_ref();
                    while !matches!(target.kind, ScopeKind::Namespace | ScopeKind::Block) {
                        target = target.parent.get().must();
                    }
                    result = crate::compat::cpp_try!(self.earlier_class(target, last_ident));
                }
            }
            if let Some(binding_node) = result.binding {
                return self.existing_elaborated_class(
                    (written, last_ident),
                    scope,
                    key,
                    is_friend,
                    result,
                    binding_node,
                );
            }
            let mut target = where_;
            while !self.c_source_.get()
                && !matches!(target.kind, ScopeKind::Namespace | ScopeKind::Block)
            {
                target = target.get_same_link(|sc| &sc.parent).must();
            }
            crate::compat::cpp_try!(self.check_type_name_conflict(
                target.as_ref(),
                last_ident,
                None,
                written.location,
            ));
            let entity =
                crate::compat::cpp_try!(self.new_class(key, Some(last_ident), Some(target),));
            if is_friend
                && self
                    .template_scope_
                    .get()
                    .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()))
            {
                crate::compat::cpp_try!(self.declare_class_template(
                    entity,
                    false,
                    written.location,
                ));
            }
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Type,
                Some(last_ident),
                Some(entity.upcast()),
                entity.as_ref().base.r#type.get(),
            ));
            binding.key.set(key);
            Binding::set_invisible(binding.as_ref(), is_friend);
            Self::print_in_node(
                if target.as_ptr() == where_.as_ptr() {
                    scope
                } else {
                    target
                },
                binding,
            );
            crate::compat::cpp_try!(Self::declare_in(self, target, binding));
            if let Some(slot) = printed.as_deref_mut() {
                *slot = Some(binding);
            }
            if is_friend {
                crate::compat::cpp_try!(Self::befriend_class(self, Some(entity), scope.as_ref()));
            }
            return Ok(Some(entity.upcast()));
        }
        self.declare_lone_class(
            (written, last_ident),
            key,
            scope,
            where_,
            is_friend,
            printed,
        )
    }

    fn declare_lone_class(
        &self,
        (written, last_ident): (&'a Name, &'a Identifier),
        key: TokenKind,
        scope: ArenaNode<'a, Scope>,
        where_: ArenaNode<'a, Scope>,
        is_friend: bool,
        printed: Option<&mut Option<ArenaNode<'a, Binding>>>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        crate::compat::cpp_try!(self.check_template_parameter_name(
            Some(scope.as_ref()),
            Some(last_ident),
            written.location,
        ));
        let entry = self.names_.find(where_.as_ref(), last_ident);
        let mut existed = false;
        let entity: ArenaNode<'a, ClassEntity> =
            if let Some(tag) = entry.and_then(|entry| entry.tag) {
                if tag.entity.get().must().kind() != EntityKind::Class {
                    return Err(self.error(
                        written.location,
                        Message::new(c"class name redeclared as a different kind of type"),
                    ));
                }
                let existing = tag
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<ClassEntity>();
                existed = true;
                if IsUnion(key) != IsUnion(existing.key.get()) {
                    return Err(self.error(
                        written.location,
                        Message::new(c"class-key does not agree with an earlier declaration"),
                    ));
                }
                existing
            } else {
                crate::compat::cpp_try!(self.check_type_name_conflict(
                    where_.as_ref(),
                    last_ident,
                    None,
                    written.location,
                ));
                crate::compat::cpp_try!(self.new_class(key, Some(last_ident), Some(where_)))
            };
        let class = entity.as_ref();
        if self
            .template_scope_
            .get()
            .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()))
        {
            if entry.is_some_and(|entry| entry.value.is_some()) {
                return Err(self.error(
                    written.location,
                    Message::new(
                        c"a class template shares its name with a declaration in its scope",
                    ),
                ));
            }
            crate::compat::cpp_try!(self.declare_class_template(entity, existed, written.location));
        } else if class
            .templ
            .get()
            .is_some_and(|facts| facts.role.get() == TemplateRole::Template)
        {
            return Err(self.error(
                written.location,
                Message::new(c"a class template redeclared as a class that is not a template"),
            ));
        } else if self.template_depth_.get() != 0 && Self::templated_class(Some(where_.as_ref())) {
            crate::compat::cpp_try!(self.class_template_facts(entity, TemplateRole::Pattern));
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Type,
            Some(last_ident),
            Some(entity.upcast()),
            class.base.r#type.get(),
        ));
        binding.key.set(key);
        Self::print_in_node(scope, binding);
        crate::compat::cpp_try!(Self::declare_in(self, where_, binding));
        if let Some(slot) = printed {
            *slot = Some(binding);
        }
        if let Some(lone_attrs) = self.lone_class_attributes_.get()
            && !is_friend
        {
            crate::compat::cpp_try!(
                self.reject_noreturn(Some(lone_attrs), c"noreturn attribute on a class",)
            );
            crate::compat::cpp_try!(self.class_linkage_attributes(
                entity.as_graph_ref().upcast(),
                Some(lone_attrs),
                true,
                existed,
                written.location,
            ));
            let mut packed = false;
            let mut no_inline = false;
            if class.scope.is_null() && self.template_depth_.get() == 0 {
                let align = crate::compat::cpp_try!(self.attribute_alignment(
                    Some(lone_attrs),
                    Some(scope),
                    Some(&mut packed),
                    Some(&mut no_inline),
                    true,
                )) as u32;
                class
                    .alignment_request
                    .set(class.alignment_request.get().max(align));
            }
        }
        Ok(Some(entity.upcast()))
    }

    fn existing_elaborated_class(
        &self,
        (written, last_ident): (&'a Name, &'a Identifier),
        scope: ArenaNode<'a, Scope>,
        key: TokenKind,
        is_friend: bool,
        result: LookupResult<'a>,
        binding_node: ArenaNode<'a, Binding>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        let friend_template = is_friend
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()));
        if result.ambiguous && !(friend_template && result.injected_template) {
            crate::compat::cpp_try!(self.substitution_error(
                written.location,
                Message::new(c"ambiguous elaborated class name"),
                false,
            ));
            return Ok(None);
        }
        let binding = binding_node.as_ref();
        let failure = if binding.kind == BindingKind::TypeAlias {
            Some(c"elaborated type specifier names a typedef")
        } else if binding.entity.get().must().kind() != EntityKind::Class {
            Some(c"elaborated type specifier names a different kind of type")
        } else if IsUnion(key) != IsUnion(binding.entity.get_as::<ClassEntity>().must().key.get()) {
            Some(c"class-key does not agree with an earlier declaration")
        } else {
            None
        };
        if let Some(message) = failure {
            crate::compat::cpp_try!(self.substitution_error(
                written.location,
                Message::new(message),
                false,
            ));
            return Ok(None);
        }
        let mut entity_node = binding_node
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<ClassEntity>();
        if friend_template {
            if binding.declared_in.ptr() == entity_node.scope.ptr()
                && let Some(templ) =
                    Self::class_template_of(Some(entity_node.as_graph_ref().upcast()))
            {
                entity_node = self.arena_.own_graph(
                    templ
                        .base
                        .r#type
                        .get()
                        .must()
                        .entity
                        .handle()
                        .must()
                        .cast::<ClassEntity>(),
                );
            }
            crate::compat::cpp_try!(self.declare_class_template(
                entity_node,
                true,
                written.location,
            ));
        }
        let class = entity_node.as_ref();
        if !is_friend && Binding::invisible(binding) {
            let new_binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Type,
                Some(last_ident),
                Some(entity_node.upcast()),
                class.base.r#type.get(),
            ));
            new_binding.key.set(key);
            crate::compat::cpp_try!(Self::declare_in(
                self,
                entity_node.get_same_link(|c| &c.base.owner).must(),
                new_binding,
            ));
        }
        if is_friend {
            crate::compat::cpp_try!(Self::befriend_class(
                self,
                Some(entity_node),
                scope.as_ref(),
            ));
        }
        Ok(Some(entity_node.upcast()))
    }

    fn friend_class_lookup(
        &self,
        scope: ArenaNode<'a, Scope>,
        last_ident: &'a Identifier,
        written: &'a Name,
        result: &mut LookupResult<'a>,
    ) -> Result<(), AnalyzerFailure> {
        crate::compat::cpp_try!(self.check_template_parameter_name(
            Some(scope.as_ref()),
            Some(last_ident),
            written.location,
        ));
        let mut cur = Some(scope.as_ref());
        while let Some(enclosing) = cur
            && !result.found()
        {
            if enclosing.kind == ScopeKind::Class {
                *result = crate::compat::cpp_try!(self.names_.declared(
                    enclosing,
                    last_ident,
                    LookupFilter::Elaborated,
                ));
                if !result.found()
                    && enclosing
                        .entity
                        .handle()
                        .must()
                        .cast::<ClassEntity>()
                        .base_count
                        .get()
                        != 0
                {
                    *result = crate::compat::cpp_try!(self.names_.qualified(
                        enclosing,
                        last_ident,
                        LookupFilter::Elaborated,
                    ));
                }
                if result
                    .binding
                    .is_some_and(|binding| binding.entity.ptr() == enclosing.entity.ptr())
                {
                    *result = LookupResult::default();
                }
                if let Some(binding) = result.binding
                    && self
                        .template_scope_
                        .get()
                        .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()))
                    && binding.entity.get().must().kind() == EntityKind::Class
                {
                    let cls = binding.entity.handle().must().cast::<ClassEntity>();
                    let templ = Self::class_template_of(Some(cls.upcast()));
                    if binding.declared_in.ptr() == cls.scope.ptr()
                        && let Some(templ) = templ
                        && !Self::encloses(
                            Some(Self::enclosing_namespace(scope.as_ref())),
                            templ.base.owner.get(),
                        )
                    {
                        *result = LookupResult::default();
                    }
                }
            } else if enclosing.kind == ScopeKind::Namespace || enclosing.kind == ScopeKind::Block {
                *result = crate::compat::cpp_try!(self.earlier_class(enclosing, last_ident));
                break;
            }
            cur = enclosing.parent.get();
        }

        Ok(())
    }

    fn elaborated_template_id(
        &self,
        written: &'a Name,
        scope: ArenaNode<'a, Scope>,
        key: TokenKind,
        lone: bool,
        is_friend: bool,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        if lone && !is_friend && self.explicit_specialization_.get() {
            self.explicit_specialization_.set(false);
            return Ok(
                crate::compat::cpp_try!(self.specialized_class(written, key, scope))
                    .map(ArenaNode::upcast),
            );
        }
        if lone
            && !is_friend
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()))
        {
            return Ok(
                crate::compat::cpp_try!(self.partial_specialization(written, key, scope))
                    .map(ArenaNode::upcast),
            );
        }
        if lone && !is_friend {
            return Err(self.error(
                    written.location,
                    Message::new(
                        c"a class template-id declared outside a class template specialization's declaration",
                    ),
                ));
        }
        if is_friend
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()))
        {
            return Err(self.error(
                written.location,
                Message::new(c"a friend declaration of a partial specialization"),
            ));
        }
        if crate::compat::cpp_try!(self.alias_template_id(written, scope)) {
            return Err(self.error(
                written.location,
                Message::new(
                    c"an elaborated-type-specifier names an alias template specialization",
                ),
            ));
        }
        let result =
            crate::compat::cpp_try!(self.lookup_name(written, scope, LookupFilter::Elaborated,));
        if self.failed() {
            return Ok(None);
        }
        let binding_node = result.binding.must();
        let class = if binding_node.kind == BindingKind::Type {
            binding_node
                .get_same_link(|b| &b.entity)
                .must()
                .downcast::<ClassEntity>()
        } else {
            None
        };
        let Some(class) = class else {
            return Err(self.error(
                written.location,
                Message::new(c"elaborated type specifier names a different kind of type"),
            ));
        };
        if IsUnion(key) != IsUnion(class.key.get()) {
            return Err(self.error(
                written.location,
                Message::new(c"class-key does not agree with an earlier declaration"),
            ));
        }
        if is_friend {
            crate::compat::cpp_try!(
                self.check_type_packs(class.as_ref().base.r#type.get(), written.location)
            );
            crate::compat::cpp_try!(Self::befriend_class(self, Some(class), scope.as_ref()));
        }
        Ok(Some(class.upcast()))
    }

    #[inline(never)]
    pub(super) fn finish_class_nesting(&self, first: usize) -> Result<(), AnalyzerFailure> {
        let saved_reserved = self.deferring_reserved_.get();
        self.deferring_reserved_.set(0);
        let mut i = first;
        while i < self.deferred_.len() {
            let entry = self.deferred_.at(i);
            let Some(variable_node) = entry.constant else {
                i += 1;
                continue;
            };
            let variable = variable_node.as_ref();
            variable.constant_deferred().set(false);
            crate::compat::cpp_try!(self.record_constant_initializer(
                variable_node,
                variable.member_initializer.get(),
                entry.parent,
            ));
            i += 1;
        }
        i = first;
        while i < self.deferred_.len() {
            let entry = self.deferred_.at(i);
            let Some(member_node) = entry.member else {
                i += 1;
                continue;
            };
            let member = member_node.as_ref();
            let facts = member
                .base
                .owner
                .get()
                .must()
                .entity
                .get_as::<ClassEntity>()
                .must()
                .templ
                .get();
            if self.template_depth_.get() == 0
                && !member.initializer_used().get()
                && let Some(facts) = facts
                && (facts.role.get() == TemplateRole::Specialization
                    || facts.role.get() == TemplateRole::MemberInstance)
                && !facts.explicit_specialization.get()
            {
                member.initializer_pending().set(true);
                crate::compat::cpp_try!(self.pending_member_initializers_.set(
                    ptr::from_ref(member).cast(),
                    self.pending_member_scopes_.len() as u32,
                ));
                crate::compat::cpp_try!(self.pending_member_scopes_.push(
                    PendingMemberInitializer {
                        scope: entry.parent.must(),
                        limit: self.names_.limit(),
                    },
                ));
                i += 1;
                continue;
            }
            let pattern =
                self.template_depth_.get() == 0 && Self::templated_class(member.base.owner.get());
            self.template_depth_
                .set(self.template_depth_.get() + u32::from(pattern));
            crate::compat::cpp_try!(
                self.member_default_initializer(member_node, entry.parent.must())
            );
            self.template_depth_
                .set(self.template_depth_.get() - u32::from(pattern));
            i += 1;
        }
        i = first;
        while i < self.deferred_.len() {
            let body = self.deferred_.at(i);
            if body.member.is_some() {
                i += 1;
                continue;
            }
            let Some(function) = body.function else {
                i += 1;
                continue;
            };
            let function_ref = function.as_ref();
            let member_template = function_ref.templated.get()
                || (self.template_depth_.get() == 0
                    && (Self::templated_class(function_ref.base.owner.get())
                        || Self::templated_class(body.print.map(ArenaNode::as_ref))));
            self.template_depth_.set(
                self.template_depth_
                    .get()
                    .wrapping_add(u32::from(member_template)),
            );
            if let Some(fn_body) = body.body {
                let reserved = crate::compat::cpp_try!(
                    self.reserved_wrapper(fn_body.get(), body.parent.must(),)
                );
                if reserved && !member_template {
                    function_ref.unanalyzed_body().set(true);
                }
                crate::compat::cpp_try!(self.wrapper_body(
                    function,
                    body.r#type,
                    (body.parameters, fn_body),
                    body.print,
                    body.parent,
                    reserved,
                ));
            } else if !member_template && let Some(parameters) = body.parameters {
                crate::compat::cpp_try!(self.type_default_arguments(
                    function,
                    parameters,
                    body.parent,
                ));
            }
            self.template_depth_.set(
                self.template_depth_
                    .get()
                    .wrapping_sub(u32::from(member_template)),
            );
            i += 1;
        }
        self.deferred_.truncate(first);
        self.deferring_reserved_.set(saved_reserved);
        Ok(())
    }

    pub(super) fn define_implicit_default_constructor(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.as_ref();
        if entity_ref.user_declared_constructor.get()
            || !entity_ref.implicit_default_constructor.is_null()
            || !entity_ref.complete.get()
            || entity_ref.anonymous.get()
        {
            return Ok(());
        }
        let class_scope = entity.get_same_link(|c| &c.scope).must();
        let ctor_scope = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::Function,
            Some(class_scope),
            Some(class_scope),
            Some(entity.upcast()),
            entity_ref.label.as_cstr().map(BorrowedCStr::new),
        ));
        entity.set_link(|c| &c.implicit_default_constructor, Some(ctor_scope));
        Ok(())
    }
}

#[path = "analyzer_classes/enumerations.rs"]
mod enumerations;
