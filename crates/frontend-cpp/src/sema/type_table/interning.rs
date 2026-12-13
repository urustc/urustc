//! Translation of dev/src/sema/type_table.cpp.
//! Every interned `Type` and copied parameter slice lives in the table's
//! monotonic `'g` arena. Slot and scratch ownership remains in `TypeTable`.
#![forbid(unsafe_code)]
use super::ast_expressions_h::Expr;
use super::entity_records_h::{ClassEntity, DataMember, Entity, TemplateParameterEntity};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::fundamental_type_h::{FundamentalType, kFundamentalTypeCount};
use super::semantic_types_h::{RefQualifier, Type, TypeKind, TypeLayoutFlags, kAtomic};
use super::subobject_address_h::{
    SubobjectAddress, SubobjectAddressKey, UnionSelection, UnionSelectionKey,
};
use super::target_model_h::{ExtendedFloat, Target, data_layout};
use super::type_table_h::{
    InternedTypeHash, Slot, SlotStorage, SubobjectAddressHash, TypeTable, UnionSelectionHash,
};
use crate::compat::BadAlloc;
use crate::compat::arena_h::{ArenaNode, MonotonicArena};
use crate::compat::arena_slice::PackedRefSlice;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use std::{cell::Cell, mem, ptr};

#[repr(transparent)]
#[derive(Clone, Copy)]
pub(super) struct InternedTypeKey<'g>(&'g Type);

impl PartialEq for InternedTypeKey<'_> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        ptr::eq(self.0, other.0)
    }
}

impl<'g> InternedTypeKey<'g> {
    #[inline(always)]
    pub(super) fn new(ty: &'g Type) -> Self {
        Self(ty)
    }

    #[inline(always)]
    pub(super) fn get(self) -> &'g Type {
        self.0
    }
}

impl crate::compat::CppDefault for InternedTypeKey<'_> {
    fn cpp_default() -> mem::MaybeUninit<Self> {
        mem::MaybeUninit::uninit()
    }
}

impl<'g> FlatMapHash<InternedTypeKey<'g>> for InternedTypeHash {
    #[inline(always)]
    fn hash(&self, key: &InternedTypeKey<'g>) -> u64 {
        key.0.hash() as u64
    }
}

// Added by the types-owners lane: a holder's owner member lends the table it
// addresses as &TypeTable (the analyzer's types_, as `self.types_.pointer(..)`).
// Every TypeTable method takes &self and lends no reference into a changing
// member past its call, so shared borrows of the table may overlap freely.
impl crate::compat::reentrant::SharedOwnerTarget for TypeTable<'_> {}

#[inline(always)]
fn Mix(hash: u64, value: u64) -> u64 {
    (hash.rotate_left(5) ^ value).wrapping_mul(0x517cc1b727220a95)
}

#[inline(always)]
fn Bits<T>(pointer: *const T) -> u64 {
    pointer.addr() as u64
}

#[derive(Clone, Copy)]
enum KeyPayload<'g> {
    None,
    RuntimeBound(Node<'g, Expr>),
    Subobject(&'g SubobjectAddress),
}

#[derive(Clone, Copy)]
enum KeyEntity<'g> {
    None,
    Node(ArenaNode<'g, Entity>),
    FromType(&'g Type),
    Graph(GraphRef<'g, Entity>),
}

/// Stack-local scratch key for probing and inserting into `TypeTable`.
/// The first 8 bytes mirror `Type`'s 1-byte header fields contiguously so
/// `key_prefix` compiles to a single 64-bit load. Keys never leave this file.
#[repr(C)]
#[derive(Clone, Copy)]
struct TypeKey<'g> {
    kind: TypeKind,
    cv: u8,
    function_cv: u8,
    r#ref: RefQualifier,
    variadic: bool,
    fundamental: FundamentalType,
    layout_flags: TypeLayoutFlags,
    dependence: u8,
    bound: u64,
    element: Option<&'g Type>,
    owner: Option<&'g Type>,
    entity_ptr: *mut Entity,
    entity: KeyEntity<'g>,
    payload: KeyPayload<'g>,
}

impl<'g> TypeKey<'g> {
    /// A published type's members, as the C++ copies a type into a key for
    /// a variant of it (the copy's links keep their targets).
    #[inline(always)]
    fn of(r#type: &'g Type) -> Self {
        let payload = if r#type.kind == TypeKind::Value
            && let Some(subobject) = r#type.params.as_extra()
        {
            KeyPayload::Subobject(subobject)
        } else if r#type.kind == TypeKind::Array
            && let Some(bound) = r#type.runtime_bound_node()
        {
            KeyPayload::RuntimeBound(bound)
        } else {
            KeyPayload::None
        };
        Self {
            kind: r#type.kind,
            cv: r#type.cv,
            function_cv: r#type.function_cv,
            r#ref: r#type.r#ref,
            variadic: r#type.variadic,
            fundamental: r#type.fundamental,
            layout_flags: r#type.layout_flags,
            dependence: r#type.dependence.get(),
            bound: r#type.bound,
            element: r#type.element.borrow(),
            owner: r#type.owner.borrow(),
            entity_ptr: r#type.entity.ptr(),
            entity: KeyEntity::FromType(r#type),
            payload,
        }
    }

    #[inline(always)]
    fn of_node(node: ArenaNode<'g, Type>) -> Self {
        let mut key = Self::of(node.as_ref());
        key.set_entity_node_opt(node.get_same_link(|t| &t.entity));
        key
    }

    /// A published type's members when the caller statically knows `r#type`
    /// carries neither a `TypeKind::Value` subobject payload nor a
    /// `TypeKind::Array` runtime bound.
    #[inline(always)]
    fn of_plain(r#type: &'g Type) -> Self {
        debug_assert!(r#type.kind != TypeKind::Value && r#type.kind != TypeKind::Array);
        Self {
            kind: r#type.kind,
            cv: r#type.cv,
            function_cv: r#type.function_cv,
            r#ref: r#type.r#ref,
            variadic: r#type.variadic,
            fundamental: r#type.fundamental,
            layout_flags: r#type.layout_flags,
            dependence: r#type.dependence.get(),
            bound: r#type.bound,
            element: r#type.element.borrow(),
            owner: r#type.owner.borrow(),
            entity_ptr: r#type.entity.ptr(),
            entity: KeyEntity::FromType(r#type),
            payload: KeyPayload::None,
        }
    }

    #[inline(always)]
    fn set_entity_node(&mut self, entity: ArenaNode<'g, Entity>) {
        self.entity_ptr = entity.as_ptr();
        self.entity = KeyEntity::Node(entity);
    }

    #[inline(always)]
    fn set_entity_node_opt(&mut self, entity: Option<ArenaNode<'g, Entity>>) {
        self.entity_ptr = entity.map_or(ptr::null_mut(), ArenaNode::as_ptr);
        self.entity = entity.map_or(KeyEntity::None, KeyEntity::Node);
    }

    #[inline(always)]
    fn set_entity_graph(&mut self, entity: GraphRef<'g, Entity>) {
        self.entity_ptr = entity.as_ptr();
        self.entity = KeyEntity::Graph(entity);
    }

    #[inline(always)]
    fn set_entity_graph_opt(&mut self, entity: Option<GraphRef<'g, Entity>>) {
        self.entity_ptr = entity.map_or(ptr::null_mut(), GraphRef::as_ptr);
        self.entity = entity.map_or(KeyEntity::None, KeyEntity::Graph);
    }

    #[inline(always)]
    fn set_entity_from_type(&mut self, source: &'g Type) {
        self.entity_ptr = source.entity.ptr();
        self.entity = KeyEntity::FromType(source);
    }

    #[inline(always)]
    fn runtime_bound(&self) -> *const Expr {
        match self.payload {
            KeyPayload::RuntimeBound(expr) => expr.as_ptr().cast_const(),
            _ => ptr::null(),
        }
    }

    #[inline(always)]
    fn has_array_bound(&self) -> bool {
        self.bound != 0 || self.function_cv != 0
    }

    #[inline(always)]
    fn element_ptr(&self) -> *const Type {
        self.element.map_or(ptr::null(), ptr::from_ref)
    }

    #[inline(always)]
    fn owner_ptr(&self) -> *const Type {
        self.owner.map_or(ptr::null(), ptr::from_ref)
    }

    #[inline(always)]
    fn entity_ptr(&self) -> *mut Entity {
        self.entity_ptr
    }
}

#[inline(always)]
fn Key<'g>(kind: TypeKind) -> TypeKey<'g> {
    TypeKey {
        kind,
        cv: 0,
        function_cv: 0,
        r#ref: RefQualifier(0),
        variadic: false,
        fundamental: FundamentalType(0),
        layout_flags: TypeLayoutFlags::from_plain_char_unsigned(false),
        dependence: 0,
        bound: 0,
        element: None,
        owner: None,
        entity_ptr: ptr::null_mut(),
        entity: KeyEntity::None,
        payload: KeyPayload::None,
    }
}

/// An implicit C89 result type and its issuing table. No caller-supplied
/// pointer is accepted by the interning demand.
pub(super) struct CImplicitResult<'tables, 'g> {
    table: &'tables TypeTable<'g>,
    ty: &'g Type,
}

impl<'g> CImplicitResult<'_, 'g> {
    pub(super) fn identity(&self) -> &'g Type {
        self.ty
    }

    pub(super) fn unprototyped(self) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Function);
        key.element = Some(self.ty);
        let function = crate::compat::cpp_try!(self.table.intern(&key, &[], ptr::null()));
        let mut unprototyped = TypeKey::of_plain(function);
        unprototyped.bound = 1;
        Ok(crate::compat::cpp_try!(self.table.intern(
            &unprototyped,
            &[],
            ptr::null()
        )))
    }
}

/// Linear token for a freshly allocated `Type` written into `slots_` whose
/// `unqualified` and `canonical` links are about to be finalized.
struct PendingInsert<'g> {
    node: ArenaNode<'g, Type>,
    copied: &'g [&'g Type],
}

impl<'g> TypeTable<'g> {
    #[inline]
    pub(super) fn c_implicit_result(&self) -> CImplicitResult<'_, 'g> {
        CImplicitResult {
            table: self,
            ty: self.fundamental_ref(FundamentalType::Int).must(),
        }
    }

    /// The hosted C main checks intern these two pointer records in order,
    /// only after counting the canonical parameters.
    #[inline]
    pub(super) fn c_argv_type_ref(&self) -> Result<&'g Type, BadAlloc> {
        let character = self.fundamental_ref(FundamentalType::Char).must();
        let mut key = Key(TypeKind::Pointer);
        key.element = Some(character);
        key.layout_flags
            .set_c_variably_modified(character.layout_flags.c_variably_modified());
        let argument = crate::compat::cpp_try!(self.intern(&key, &[], ptr::null()));
        let mut key = Key(TypeKind::Pointer);
        key.element = Some(argument);
        key.layout_flags
            .set_c_variably_modified(argument.layout_flags.c_variably_modified());
        self.intern(&key, &[], ptr::null())
    }

    #[inline]
    pub(super) fn c_argv_type(&self) -> Result<*const Type, BadAlloc> {
        Ok(ptr::from_ref(crate::compat::cpp_try!(
            self.c_argv_type_ref()
        )))
    }

    pub fn new(arena: MonotonicArena<'g>, plain_char_unsigned: bool) -> Result<Self, BadAlloc> {
        Self::new_for_target(arena, plain_char_unsigned, Target::Linux)
    }

    pub fn array(
        &self,
        element: &'g Type,
        bound: u64,
        dependent_bound: Option<&'g Type>,
    ) -> Result<&'g Type, BadAlloc> {
        self.array_with_bound(element, bound, dependent_bound, None, false)
    }

    pub fn array_with_runtime_bound(
        &self,
        element: &'g Type,
        bound: u64,
        dependent_bound: Option<&'g Type>,
        runtime_bound: Option<Node<'g, Expr>>,
    ) -> Result<&'g Type, BadAlloc> {
        self.array_with_bound(element, bound, dependent_bound, runtime_bound, false)
    }

    pub fn vector(
        &self,
        lane: &'g Type,
        lanes: u64,
        dependent_size: Option<&'g Type>,
        bytes: bool,
    ) -> Result<&'g Type, BadAlloc> {
        self.vector_with_kind(lane, lanes, dependent_size, bytes, false)
    }

    pub fn function(
        &self,
        result: &'g Type,
        params: &[&'g Type],
        variadic: bool,
        cv: u8,
        r#ref: RefQualifier,
    ) -> Result<&'g Type, BadAlloc> {
        self.function_with_exception(result, params, variadic, cv, r#ref, None)
    }

    #[inline]
    pub fn qualified(&self, r#type: &'g Type, cv: u8) -> Result<&'g Type, BadAlloc> {
        if cv == 0 || (r#type.cv | cv) == r#type.cv {
            Ok(r#type)
        } else {
            self.qualified_anew(r#type, cv)
        }
    }

    #[inline]
    pub fn qualified_opt(
        &self,
        r#type: Option<&'g Type>,
        cv: u8,
    ) -> Result<Option<&'g Type>, BadAlloc> {
        match r#type {
            Some(ty) => Ok(Some(self.qualified(ty, cv)?)),
            None => Ok(None),
        }
    }

    #[inline(never)]
    pub fn new_for_target(
        arena: MonotonicArena<'g>,
        plain_char_unsigned: bool,
        target: Target,
    ) -> Result<Self, BadAlloc> {
        let table = Self {
            arena_: arena,
            target_: target,
            slots_: crate::compat::cpp_try!(SlotStorage::new_power_of_two(256)),
            count_: Cell::new(0),
            // The char8_t slot stays None until the selected dialect enables it.
            fundamentals_: [const { Cell::new(None) }; kFundamentalTypeCount as usize],
            scratch_: crate::compat::reentrant::Slot::new(Vec::new()),
            union_selections_: crate::compat::reentrant::Slot::new(FlatMap::new()),
            subobject_addresses_: crate::compat::reentrant::Slot::new(FlatMap::new()),
            c_unqualified_arrays_: crate::compat::reentrant::Slot::new(FlatMap::new()),
        };
        for i in 0..FundamentalType::Char8T.0 {
            let mut key = Key(TypeKind::Fundamental);
            key.fundamental = FundamentalType(i);
            key.dependence = 1;
            key.layout_flags = TypeLayoutFlags::from_plain_char_unsigned(
                plain_char_unsigned && key.fundamental == FundamentalType::Char,
            );
            key.layout_flags.set_binary128(
                key.fundamental == FundamentalType::Float128
                    || key.fundamental == FundamentalType::GnuFloat128
                    || ((key.fundamental == FundamentalType::LongDouble
                        || key.fundamental == FundamentalType::Float64x)
                        && data_layout(table.target_).long_double_format
                            == ExtendedFloat::Binary128),
            );
            table.fundamentals_[i as usize].set(Some(crate::compat::cpp_try!(table.intern(
                &key,
                &[],
                ptr::null()
            ))));
        }
        Ok(table)
    }

    pub fn enable_char8(&self) -> Result<(), BadAlloc> {
        let index = FundamentalType::Char8T.0 as usize;
        if self.fundamentals_[index].get().is_some() {
            return Ok(());
        }
        let mut key = Key(TypeKind::Fundamental);
        key.fundamental = FundamentalType::Char8T;
        key.dependence = 1;
        self.fundamentals_[index].set(Some(crate::compat::cpp_try!(self.intern(
            &key,
            &[],
            ptr::null()
        ))));
        Ok(())
    }

    #[inline(always)]
    fn hash_of(r#type: &TypeKey<'g>, params: &[&'g Type], runtime_bound: *const Expr) -> u32 {
        let mut wide = r#type.kind.0 as u64
            | (r#type.cv as u64) << 9
            | (r#type.function_cv as u64) << 18
            | (r#type.r#ref.0 as u64) << 27
            | (r#type.variadic as u64) << 36
            | (r#type.fundamental.0 as u64) << 45
            | (r#type.layout_flags.plain_char_unsigned() as u64) << 54;
        wide = Mix(wide, r#type.bound);
        wide = Mix(wide, Bits(r#type.element_ptr()));
        wide = Mix(wide, Bits(r#type.owner_ptr()));
        wide = Mix(wide, Bits(r#type.entity_ptr()));
        if !runtime_bound.is_null() {
            wide = Mix(wide, Bits(runtime_bound));
        }
        for &param in params {
            wide = Mix(wide, Bits(ptr::from_ref(param)));
        }
        let mut hash = (wide ^ (wide >> 32)) as u32;
        hash ^= hash >> 16;
        hash = hash.wrapping_mul(0x7feb352d);
        hash ^= hash >> 15;
        hash = hash.wrapping_mul(0x846ca68b);
        hash ^ (hash >> 16)
    }

    #[inline(always)]
    fn key_prefix(key: &TypeKey<'_>) -> u64 {
        u64::from_ne_bytes([
            key.kind.0,
            key.cv,
            key.function_cv,
            key.r#ref.0,
            u8::from(key.variadic),
            key.fundamental.0,
            u8::from(key.layout_flags.plain_char_unsigned()),
            0,
        ])
    }

    #[inline(always)]
    fn type_prefix(r#type: &Type) -> u64 {
        u64::from_ne_bytes([
            r#type.kind.0,
            r#type.cv,
            r#type.function_cv,
            r#type.r#ref.0,
            u8::from(r#type.variadic),
            r#type.fundamental.0,
            u8::from(r#type.layout_flags.plain_char_unsigned()),
            0,
        ])
    }

    #[inline(always)]
    fn same(a: &Type, b: &TypeKey<'g>, b_params: &[&'g Type], b_prefix: u64) -> bool {
        if Self::type_prefix(a) != b_prefix
            || a.bound != b.bound
            || a.element.get() != b.element_ptr()
            || a.owner.get() != b.owner_ptr()
            || a.entity.ptr() != b.entity_ptr()
        {
            return false;
        }
        if b.kind == TypeKind::Array && a.runtime_bound() != b.runtime_bound() {
            return false;
        }
        if b_params.is_empty() {
            return a.param_count() == 0;
        }
        let a_params = a.param_list();
        if a_params.len() != b_params.len() {
            return false;
        }
        if ptr::eq(a_params.as_ptr(), b_params.as_ptr()) {
            return true;
        }
        for (&ap, &bp) in a_params.iter().zip(b_params.iter()) {
            if !ptr::eq(ap, bp) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub(super) fn node_of(&self, ty: &'g Type) -> ArenaNode<'g, Type> {
        let hash = ty.params.aux;
        let slots = self.slots_.probe_window();
        let mut index = hash as usize;
        loop {
            let slot = slots.copy_at(index);
            let candidate = slot.second.must();
            if ptr::eq(candidate.as_ref(), ty) {
                return candidate;
            }
            index = index.wrapping_add(1);
        }
    }

    #[inline]
    pub(super) fn entity_node(&self, ty: &'g Type) -> Option<ArenaNode<'g, Entity>> {
        if ty.entity.is_null() {
            return None;
        }
        self.node_of(ty).get_same_link(|t| &t.entity)
    }

    #[inline]
    pub(super) fn class_node(&self, ty: &'g Type) -> Option<ArenaNode<'g, ClassEntity>> {
        if ty.kind != TypeKind::Class || ty.entity.is_null() {
            return None;
        }
        self.node_of(ty)
            .get_same_link(|t| &t.entity)
            .and_then(ArenaNode::downcast::<ClassEntity>)
    }

    #[inline]
    pub(super) fn template_param_node(
        &self,
        ty: &'g Type,
    ) -> Option<ArenaNode<'g, TemplateParameterEntity>> {
        if ty.entity.is_null() {
            return None;
        }
        self.node_of(ty)
            .get_same_link(|t| &t.entity)
            .and_then(ArenaNode::downcast::<TemplateParameterEntity>)
    }

    #[inline(never)]
    fn grow(&self) -> Result<(), BadAlloc> {
        let new_len = self.slots_.len().wrapping_mul(2);
        self.slots_.grow_rehash_by_first(new_len)?;
        Ok(())
    }

    #[inline(always)]
    fn probe(
        &self,
        key: &TypeKey<'g>,
        params: &[&'g Type],
        hash: u32,
        prefix: u64,
    ) -> Result<&'g Type, usize> {
        let slots = self.slots_.probe_window();
        let mut index = hash as usize;
        loop {
            let slot = slots.copy_at(index);
            let Some(candidate) = slot.second else {
                return Err(index);
            };
            let candidate_ref = candidate.as_ref();
            if slot.first == hash && Self::same(candidate_ref, key, params, prefix) {
                return Ok(candidate_ref);
            }
            index = index.wrapping_add(1);
        }
    }

    // The constructor knows most fields of a fresh key. Keep hashing
    // visible so LLVM can fold the constant fields into the original hash.
    #[inline(always)]
    fn intern(
        &self,
        key: &TypeKey<'g>,
        params: &[&'g Type],
        runtime_bound: *const Expr,
    ) -> Result<&'g Type, BadAlloc> {
        let hash = Self::hash_of(key, params, runtime_bound);
        let prefix = Self::key_prefix(key);
        match self.probe(key, params, hash, prefix) {
            Ok(existing) => Ok(existing),
            Err(index) => self.insert(key, params, hash, index),
        }
    }

    #[inline(always)]
    fn insert_storage(
        &self,
        key: &TypeKey<'g>,
        params: &[&'g Type],
        hash: u32,
        index: usize,
    ) -> Result<PendingInsert<'g>, BadAlloc> {
        // Preserve exact C++ allocation order: Type record first, params slice second.
        let slot = crate::compat::cpp_try!(self.arena_.allocate_uninit::<Type>());
        let copied: &'g [&'g Type] = if !params.is_empty() {
            crate::compat::cpp_try!(self.arena_.copy_slice(params))
        } else {
            &[]
        };
        debug_assert!(copied.is_empty() || matches!(key.payload, KeyPayload::None));
        let mut layout_flags = key.layout_flags;
        layout_flags.set_target(self.target_);
        if key.kind == TypeKind::Function {
            layout_flags.set_c_variably_modified(
                key.element
                    .is_some_and(|element| element.layout_flags.c_variably_modified()),
            );
        }
        let entity_node = match key.entity {
            KeyEntity::None => None,
            KeyEntity::Node(node) => Some(node),
            KeyEntity::FromType(src) => self.entity_node(src),
            KeyEntity::Graph(graph) => Some(self.arena_.own_graph(graph)),
        };
        debug_assert_eq!(
            entity_node.map_or(ptr::null_mut(), ArenaNode::as_ptr),
            key.entity_ptr
        );
        let node = slot.write_draft_with_self(|self_slot| {
            let mut draft = crate::compat::node::DraftVal::new(Type::new_in_table(
                key.kind,
                key.cv,
                key.function_cv,
                key.r#ref,
                key.variadic,
                key.fundamental,
                layout_flags,
                key.dependence,
                key.bound,
                self_slot.as_required_cell_link(),
                self_slot.as_required_cell_link(),
                PackedRefSlice::empty(hash),
            ));
            draft.set_identity_link(|t| &t.element, key.element);
            draft.set_identity_link(|t| &t.owner, key.owner);
            draft.set_same_link(|t| &t.entity, entity_node);
            if !copied.is_empty() {
                draft.set_ref_slice(|t| &t.params, copied);
            } else {
                match key.payload {
                    KeyPayload::None => {}
                    KeyPayload::Subobject(subobject) => {
                        draft.set_ref_extra(|t| &t.params, subobject);
                    }
                    KeyPayload::RuntimeBound(expr) => {
                        draft.set_ref_extra2_node(|t| &t.params, expr);
                    }
                }
            }
            draft
        });
        self.slots_
            .probe_window()
            .set_at(index, Slot::new(hash, Some(node)));
        self.count_.set(self.count_.get().wrapping_add(1));
        if self.count_.get().wrapping_mul(2) as usize > self.slots_.len() {
            crate::compat::cpp_try!(self.grow());
        }
        Ok(PendingInsert { node, copied })
    }

    #[inline(always)]
    fn finish_insert(&self, pending: PendingInsert<'g>) -> Result<&'g Type, BadAlloc> {
        let node = pending.node;
        let ty = node.as_ref();
        if ty.cv != 0 {
            let mut bare = TypeKey::of_node(node);
            bare.cv = 0;
            let unqualified =
                crate::compat::cpp_try!(self.intern(&bare, pending.copied, ptr::null()));
            node.set_required_link_ref(|t| &t.unqualified, unqualified);
        }
        let canonical = crate::compat::cpp_try!(self.canonical_of(node, pending.copied));
        node.set_required_link_ref(|t| &t.canonical, canonical);
        Ok(ty)
    }

    #[inline(never)]
    fn insert(
        &self,
        key: &TypeKey<'g>,
        params: &[&'g Type],
        hash: u32,
        index: usize,
    ) -> Result<&'g Type, BadAlloc> {
        let pending = crate::compat::cpp_try!(self.insert_storage(key, params, hash, index));
        self.finish_insert(pending)
    }

    #[inline(never)]
    fn intern_scratch(&self, key: &TypeKey<'g>, base: usize) -> Result<&'g Type, BadAlloc> {
        // Move `self.scratch_` out by swap across hashing, probing, and copying
        // into the arena, then restore it on every path before recursing.
        let mut buf = Vec::new();
        self.scratch_.swap(&mut buf);
        let probe_or_insert = {
            let params = &buf[base..];
            let hash = Self::hash_of(key, params, ptr::null());
            let prefix = Self::key_prefix(key);
            match self.probe(key, params, hash, prefix) {
                Ok(existing) => Ok(Ok(existing)),
                Err(index) => self.insert_storage(key, params, hash, index).map(Err),
            }
        };
        self.scratch_.swap(&mut buf);
        let pending = match crate::compat::cpp_try!(probe_or_insert) {
            Ok(existing) => return Ok(existing),
            Err(pending) => pending,
        };
        self.finish_insert(pending)
    }

    #[inline(never)]
    fn canonical_of(
        &self,
        node: ArenaNode<'g, Type>,
        copied: &'g [&'g Type],
    ) -> Result<&'g Type, BadAlloc> {
        let r#type = node.as_ref();
        if (r#type.kind == TypeKind::TemplateParameter
            || r#type.kind == TypeKind::TemplateTemplateParameter)
            && let Some(parameter) = node
                .get_same_link(|t| &t.entity)
                .and_then(ArenaNode::downcast::<TemplateParameterEntity>)
        {
            let Some(canonical_param) = parameter.get_same_link(|p| &p.canonical) else {
                return Ok(r#type);
            };
            if canonical_param == parameter {
                return Ok(r#type);
            }
            let mut key = TypeKey::of_plain(r#type);
            key.set_entity_node(canonical_param.upcast());
            return self.intern(&key, &[], ptr::null());
        }
        let new_element = r#type.element_type().and_then(|element| {
            let canonical = element.canonical_type();
            (!ptr::eq(canonical, element)).then_some(canonical)
        });
        let new_owner = r#type.owner_type().and_then(|owner| {
            let canonical = owner.canonical_type();
            (!ptr::eq(canonical, owner)).then_some(canonical)
        });
        let mut changed = new_element.is_some() || new_owner.is_some();
        if r#type.kind == TypeKind::Pack && !copied.is_empty() {
            let base = self.scratch_.len();
            for &parameter in copied {
                let canonical = parameter.canonical_type();
                changed = changed || !ptr::eq(canonical, parameter);
                crate::compat::cpp_try!(self.scratch_.push(canonical));
            }
            let mut result: &'g Type = r#type;
            if changed {
                let mut key = TypeKey::of_plain(r#type);
                if let Some(element) = new_element {
                    key.element = Some(element);
                }
                if let Some(owner) = new_owner {
                    key.owner = Some(owner);
                }
                result = crate::compat::cpp_try!(self.intern_scratch(&key, base));
            }
            self.scratch_.truncate(base);
            return Ok(result);
        }
        if r#type.kind == TypeKind::Function && !copied.is_empty() {
            let base = self.scratch_.len();
            for &parameter in copied {
                let adjusted = crate::compat::cpp_try!(self.adjusted_parameter(parameter));
                changed = changed || !ptr::eq(adjusted, parameter);
                crate::compat::cpp_try!(self.scratch_.push(adjusted));
            }
            let mut result: &'g Type = r#type;
            if changed {
                let mut key = TypeKey::of_plain(r#type);
                if let Some(element) = new_element {
                    key.element = Some(element);
                }
                if let Some(owner) = new_owner {
                    key.owner = Some(owner);
                }
                result = crate::compat::cpp_try!(self.intern_scratch(&key, base));
            }
            self.scratch_.truncate(base);
            return Ok(result);
        }
        if !changed {
            return Ok(r#type);
        }
        let mut key = TypeKey::of_node(node);
        if let Some(element) = new_element {
            key.element = Some(element);
        }
        if let Some(owner) = new_owner {
            key.owner = Some(owner);
        }
        if key.kind == TypeKind::Array {
            return self.intern(&key, &[], key.runtime_bound());
        }
        self.intern(&key, copied, ptr::null())
    }

    pub fn adjusted_parameter(&self, r#type: &'g Type) -> Result<&'g Type, BadAlloc> {
        let canonical = r#type.canonical_type();
        if let Some(element) = canonical.array_element() {
            return self.pointer(element);
        }
        if canonical.kind == TypeKind::Function {
            return self.pointer(canonical);
        }
        Ok(canonical.unqualified_type())
    }

    #[inline(never)]
    pub fn qualified_anew(&self, r#type: &'g Type, cv: u8) -> Result<&'g Type, BadAlloc> {
        match r#type.kind {
            TypeKind::Array => {
                let element =
                    crate::compat::cpp_try!(self.qualified(r#type.element.borrow().must(), cv));
                if r#type.c_array_star() {
                    return self.c_array_star(element);
                }
                return self.array_with_bound(
                    element,
                    r#type.bound,
                    r#type.owner.borrow(),
                    r#type.runtime_bound_node(),
                    r#type.zero_length_array(),
                );
            }
            TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::Function
            | TypeKind::Value
            | TypeKind::Pack
            | TypeKind::Expansion => return Ok(r#type),
            _ => {}
        }
        let mut key = TypeKey::of(r#type);
        key.cv = r#type.cv | cv;
        debug_assert!(r#type.param_count() == 0);
        self.intern(&key, &[], ptr::null())
    }

    #[inline(never)]
    pub fn c_typeof_unqualified(&self, mut r#type: &'g Type) -> Result<&'g Type, BadAlloc> {
        if r#type.kind != TypeKind::Array {
            return Ok(r#type.unqualified_type());
        }
        let base = self.scratch_.len();
        while r#type.kind == TypeKind::Array {
            let key = InternedTypeKey::new(r#type);
            if let Some(known) = self.c_unqualified_arrays_.find(&key) {
                r#type = known.get();
                break;
            }
            crate::compat::cpp_try!(self.scratch_.push(r#type));
            r#type = r#type.element.borrow().must();
        }
        if r#type.kind != TypeKind::Array && r#type.cv & !kAtomic != 0 {
            r#type = crate::compat::cpp_try!(
                self.qualified(r#type.unqualified_type(), r#type.cv & kAtomic)
            );
        }
        while self.scratch_.len() != base {
            let original = self.scratch_.pop().must();
            if ptr::eq(r#type, original.element.get()) {
                r#type = original;
            } else if original.c_array_star() {
                r#type = crate::compat::cpp_try!(self.c_array_star(r#type));
            } else {
                r#type = crate::compat::cpp_try!(self.array_with_bound(
                    r#type,
                    original.bound,
                    original.owner.borrow(),
                    original.runtime_bound_node(),
                    original.zero_length_array(),
                ));
            }
            let key = InternedTypeKey::new(original);
            let value = InternedTypeKey::new(r#type);
            crate::compat::cpp_try!(self.c_unqualified_arrays_.insert(&key, &value));
        }
        Ok(r#type)
    }

    #[inline(never)]
    pub fn pointer(&self, pointee: &'g Type) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Pointer);
        key.element = Some(pointee);
        key.layout_flags
            .set_c_variably_modified(pointee.layout_flags.c_variably_modified());
        self.intern(&key, &[], ptr::null())
    }

    #[inline(never)]
    pub fn reference(&self, mut referee: &'g Type, mut rvalue: bool) -> Result<&'g Type, BadAlloc> {
        if let Some(inner) = referee.referee() {
            rvalue = rvalue && referee.kind == TypeKind::RValueReference;
            referee = inner;
        }
        let mut key = Key(if rvalue {
            TypeKind::RValueReference
        } else {
            TypeKind::LValueReference
        });
        key.element = Some(referee);
        self.intern(&key, &[], ptr::null())
    }

    pub fn member_pointer(&self, owner: &'g Type, member: &'g Type) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::MemberPointer);
        key.owner = Some(owner);
        key.element = Some(member);
        self.intern(&key, &[], ptr::null())
    }

    pub fn array_with_bound(
        &self,
        element: &'g Type,
        bound: u64,
        dependent_bound: Option<&'g Type>,
        runtime_bound: Option<Node<'g, Expr>>,
        zero_length: bool,
    ) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Array);
        key.element = Some(element);
        key.bound = bound;
        key.function_cv = u8::from(zero_length);
        key.owner = dependent_bound;
        let raw_bound = match runtime_bound {
            Some(expr) => {
                key.payload = KeyPayload::RuntimeBound(expr);
                expr.as_ptr().cast_const()
            }
            None => ptr::null(),
        };
        key.layout_flags.set_c_variably_modified(
            runtime_bound.is_some() || element.layout_flags.c_variably_modified(),
        );
        key.layout_flags.set_c_runtime_size(
            runtime_bound.is_some() || (key.has_array_bound() && element.runtime_array()),
        );
        self.intern(&key, &[], raw_bound)
    }

    pub fn c_array_star(&self, element: &'g Type) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Array);
        key.element = Some(element);
        key.function_cv = 2;
        key.layout_flags.set_c_variably_modified(true);
        key.layout_flags.set_c_runtime_size(true);
        self.intern(&key, &[], ptr::null())
    }

    #[inline(never)]
    pub fn vector_with_kind(
        &self,
        lane: &'g Type,
        lanes: u64,
        dependent_size: Option<&'g Type>,
        bytes: bool,
        extended: bool,
    ) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Vector);
        key.element = Some(lane);
        key.bound = lanes;
        key.owner = dependent_size;
        key.variadic = dependent_size.is_some() && bytes;
        key.function_cv = u8::from(extended);
        self.intern(&key, &[], ptr::null())
    }

    pub fn block_pointer(&self, function: &'g Type) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::BlockPointer);
        key.element = Some(function);
        self.intern(&key, &[], ptr::null())
    }

    pub fn mode(
        &self,
        element: &'g Type,
        target: FundamentalType,
        complex_mode: bool,
    ) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Mode);
        key.element = Some(element);
        key.fundamental = target;
        key.bound = if complex_mode { 1 } else { 0 };
        key.dependence = 2;
        self.intern(&key, &[], ptr::null())
    }

    pub fn complex(&self, element: &'g Type) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Complex);
        key.element = Some(element);
        self.intern(&key, &[], ptr::null())
    }

    pub fn bit_int(&self, width: u32, is_unsigned: bool) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::BitInt);
        key.bound = width as u64;
        key.fundamental = if is_unsigned {
            FundamentalType::UnsignedInt
        } else {
            FundamentalType::Int
        };
        key.dependence = 1;
        self.intern(&key, &[], ptr::null())
    }

    #[inline(never)]
    pub fn function_with_exception(
        &self,
        result: &'g Type,
        params: &[&'g Type],
        variadic: bool,
        cv: u8,
        r#ref: RefQualifier,
        exception: Option<&'g Type>,
    ) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Function);
        key.element = Some(result);
        key.variadic = variadic;
        key.function_cv = cv;
        key.r#ref = r#ref;
        key.owner = match exception {
            Some(ex) if ex.kind == TypeKind::Value && ex.bound == 0 => None,
            other => other,
        };
        self.intern(&key, params, ptr::null())
    }

    pub fn c_unprototyped(&self, function: &'g Type) -> Result<&'g Type, BadAlloc> {
        let mut key = TypeKey::of_plain(function);
        key.bound = 1;
        self.intern(&key, function.param_list(), ptr::null())
    }

    #[inline(never)]
    pub fn find_function(
        &self,
        result: &'g Type,
        params: &[&'g Type],
        variadic: bool,
        cv: u8,
        r#ref: RefQualifier,
    ) -> Option<&'g Type> {
        let mut key = Key(TypeKind::Function);
        key.element = Some(result);
        key.variadic = variadic;
        key.function_cv = cv;
        key.r#ref = r#ref;
        let hash = Self::hash_of(&key, params, ptr::null());
        let prefix = Self::key_prefix(&key);
        self.probe(&key, params, hash, prefix).ok()
    }

    pub fn transparent_union(&self, r#type: &'g Type) -> Result<&'g Type, BadAlloc> {
        let mut key = TypeKey::of_plain(r#type);
        key.function_cv = 1;
        self.intern(&key, r#type.param_list(), ptr::null())
    }

    pub fn named(
        &self,
        kind: TypeKind,
        entity: ArenaNode<'g, Entity>,
    ) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(kind);
        key.set_entity_node(entity);
        self.intern(&key, &[], ptr::null())
    }

    pub fn value(&self, r#type: &'g Type, bits: u64) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Value);
        key.element = Some(r#type);
        key.bound = bits;
        self.intern(&key, &[], ptr::null())
    }

    pub fn aggregate_value(
        &self,
        r#type: &'g Type,
        elements: &[&'g Type],
        active_member: u32,
    ) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Value);
        key.element = Some(r#type);
        key.bound = active_member as u64;
        self.intern(&key, elements, ptr::null())
    }

    pub fn address(
        &self,
        r#type: &'g Type,
        entity: Option<GraphRef<'g, Entity>>,
    ) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Value);
        key.element = Some(r#type);
        key.set_entity_graph_opt(entity);
        self.intern(&key, &[], ptr::null())
    }

    #[inline(never)]
    pub fn union_selection(
        &self,
        outer: Option<&'g UnionSelection>,
        member: &'g DataMember,
        offset: i64,
    ) -> Result<&'g UnionSelection, BadAlloc> {
        let selection = UnionSelectionKey {
            outer,
            member: Some(member),
            offset,
        };
        if let Some(found) = self.union_selections_.find(&selection) {
            return Ok(found.as_ref());
        }
        let stored = crate::compat::cpp_try!(UnionSelection::alloc_in(self.arena_, &selection));
        crate::compat::cpp_try!(self.union_selections_.insert(&selection, &stored));
        Ok(stored.as_ref())
    }

    #[inline(never)]
    pub fn subobject_address(
        &self,
        r#type: &'g Type,
        root: GraphRef<'g, Entity>,
        address: &SubobjectAddressKey<'g>,
    ) -> Result<&'g Type, BadAlloc> {
        let designated: &'g SubobjectAddress = if let Some(found) =
            self.subobject_addresses_.find(address)
        {
            found.as_ref()
        } else {
            let stored = crate::compat::cpp_try!(SubobjectAddress::alloc_in(self.arena_, address));
            crate::compat::cpp_try!(self.subobject_addresses_.insert(address, &stored));
            stored.as_ref()
        };
        let mut key = Key(TypeKind::Value);
        key.element = Some(r#type);
        key.set_entity_graph(root);
        key.bound = Bits(ptr::from_ref(designated));
        key.payload = KeyPayload::Subobject(designated);
        self.intern(&key, &[], ptr::null())
    }

    pub fn pack(&self, elements: &[&'g Type]) -> Result<&'g Type, BadAlloc> {
        let key = Key(TypeKind::Pack);
        self.intern(&key, elements, ptr::null())
    }

    pub fn expansion(&self, pattern: &'g Type) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Expansion);
        key.element = Some(pattern);
        self.intern(&key, &[], ptr::null())
    }

    pub fn address_from_type(
        &self,
        r#type: &'g Type,
        source: &'g Type,
    ) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::Value);
        key.element = Some(r#type);
        key.set_entity_from_type(source);
        self.intern(&key, &[], ptr::null())
    }

    pub fn subobject_address_from_type(
        &self,
        r#type: &'g Type,
        source: &'g Type,
        address: &SubobjectAddressKey<'g>,
    ) -> Result<&'g Type, BadAlloc> {
        let designated: &'g SubobjectAddress = if let Some(found) =
            self.subobject_addresses_.find(address)
        {
            found.as_ref()
        } else {
            let stored = crate::compat::cpp_try!(SubobjectAddress::alloc_in(self.arena_, address));
            crate::compat::cpp_try!(self.subobject_addresses_.insert(address, &stored));
            stored.as_ref()
        };
        let mut key = Key(TypeKind::Value);
        key.element = Some(r#type);
        key.set_entity_from_type(source);
        key.bound = Bits(ptr::from_ref(designated));
        key.payload = KeyPayload::Subobject(designated);
        self.intern(&key, &[], ptr::null())
    }

    pub fn bound_pack(
        &self,
        pack: &'g Type,
        parameter: Option<ArenaNode<'g, Entity>>,
        level: u32,
    ) -> Result<&'g Type, BadAlloc> {
        let mut key = Key(TypeKind::BoundPack);
        key.element = Some(pack);
        key.set_entity_node_opt(parameter);
        key.bound = level as u64;
        self.intern(&key, &[], ptr::null())
    }
}

impl<'g> FlatMapHash<UnionSelectionKey<'g>> for UnionSelectionHash {
    fn hash(&self, selection: &UnionSelectionKey<'g>) -> u64 {
        Mix(
            Mix(
                Bits(selection.outer.map_or(ptr::null(), ptr::from_ref)),
                Bits(selection.member.map_or(ptr::null(), ptr::from_ref)),
            ),
            selection.offset as u64,
        )
    }
}

impl<'g> FlatMapHash<SubobjectAddressKey<'g>> for SubobjectAddressHash {
    fn hash(&self, address: &SubobjectAddressKey<'g>) -> u64 {
        Mix(
            Mix(
                Mix(
                    Bits(address.referent.map_or(ptr::null(), ptr::from_ref)),
                    Bits(address.variant.map_or(ptr::null(), ptr::from_ref)),
                ),
                address.offset as u64,
            ),
            Bits(address.storage.map_or(ptr::null(), ptr::from_ref)) ^ u64::from(address.one_past),
        )
    }
}
