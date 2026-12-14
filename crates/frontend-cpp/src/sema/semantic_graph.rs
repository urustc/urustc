//! Translation of dev/src/sema/semantic_graph.h.
//! Arena records retain raw graph identities and source-owned syntax pointers.
//! No reference may span a demand that mutates a reachable record.
#![forbid(unsafe_code)]
use super::entity_records_h::{
    CAnonymousField, ClassEntity, Entity, NamespaceList, VariableEntity,
};
use super::identifier_table_h::Identifier;
use super::semantic_types_h::{Access, Type};
use super::token_kind_h::TokenKind;
use crate::compat::CppDefault;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::{CStrLink, IdentityLink, Link, SameArenaLink};
use crate::compat::derived::GraphRef;
use crate::compat::initialized_fields::uninit_field_at;
use crate::compat::node::DraftVal;
use crate::compat::node::Must as _;
use crate::compat::{BadAlloc, RuntimeError};
use std::cell::Cell;
use std::mem::MaybeUninit;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BindingKind(pub u8);
impl BindingKind {
    pub const Type: Self = Self(0);
    pub const TypeAlias: Self = Self(1);
    pub const Enumerator: Self = Self(2);
    pub const Function: Self = Self(3);
    pub const Variable: Self = Self(4);
    pub const Parameter: Self = Self(5);
    pub const TemplateValue: Self = Self(6);
    pub const Namespace: Self = Self(7);
    pub const NamespaceAlias: Self = Self(8);
    pub const Concept: Self = Self(9);
    pub const PendingType: Self = Self(10);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScopeKind(pub u8);
impl ScopeKind {
    pub const Namespace: Self = Self(0);
    pub const TemplateParameters: Self = Self(1);
    pub const Class: Self = Self(2);
    pub const Enum: Self = Self(3);
    pub const Function: Self = Self(4);
    pub const Block: Self = Self(5);
}

/// Shared-reference invariant: after construction every field is a `Cell`
/// or a `Link` (the kind is written only while the record is built), and
/// no code ever creates a `&mut` to a binding. Any number of `&Binding` may
/// therefore be live while the graph is updated through other shared
/// references or raw identities, and safe code may take it by reference.
#[repr(C)]
pub struct Binding {
    pub kind: BindingKind,
    // A class member declaration's access (a using-declaration's own).
    pub access: Cell<Access>,
    // Source one-bit flags. new_binding zeroes the record; the only
    // other producer copies an initialized Binding before changing fields.
    flags_: Cell<u8>,
    // Type lines: the class-key or enum-key this declaration wrote (and
    // whether it was a scoped enumeration's).
    pub key: Cell<TokenKind>,
    // Its place in the unit's declaration order (a redeclaration of an
    // entity in its entry keeps the first visible declaration's): a
    // template definition's lookups at instantiation see the
    // namespace-scope declarations before its definition only (14.6.4.2,
    // see NameLookup::limit).
    pub ordinal: Cell<u32>,
    pub name: IdentityLink<Identifier>,
    // The printed name when it is not `name` (operators, conversion
    // functions, destructors, a qualified enumeration definition).
    pub label: CStrLink,
    pub entity: SameArenaLink<Entity>,
    // The type this declaration gives the entity: the source form of a
    // function declaration, a parameter's declared type.
    pub r#type: Link<Type>,
    // Enumerator lines: the enumeration declaration whose spelling they
    // print.
    pub declaration: crate::compat::arena_link::RefLink<Binding>,
    // The next binding printed in the same scope.
    pub next: SameArenaLink<Binding>,
    // The scope the binding was declared in (for a member, the class whose
    // member it makes the entity).
    pub declared_in: SameArenaLink<Scope>,
}
const _: () = assert!(std::mem::size_of::<Binding>() == urc_memory::host_layout(36, 64));
impl CppDefault for Binding {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl Binding {
    #[inline(always)]
    pub const fn zeroed(kind: BindingKind, ordinal: u32) -> Self {
        Self {
            kind,
            access: Cell::new(Access::Public),
            flags_: Cell::new(0),
            key: Cell::new(TokenKind(0)),
            ordinal: Cell::new(ordinal),
            name: IdentityLink::null(),
            label: CStrLink::null(),
            entity: SameArenaLink::null(),
            r#type: Link::null(),
            declaration: Link::null(),
            next: SameArenaLink::null(),
            declared_in: SameArenaLink::null(),
        }
    }

    /// Not printed: an unnamed class's placeholder line until a declarator
    /// names the class, and the lookup-only kinds.
    #[inline(always)]
    pub fn hidden(&self) -> bool {
        self.flags_.get() & 1 != 0
    }
    #[inline(always)]
    pub fn set_hidden(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !1) | u8::from(value));
    }

    /// Not found by ordinary lookup (a friend declaration, 7.3.1.2p3); still
    /// matched by redeclarations.
    #[inline(always)]
    pub fn invisible(&self) -> bool {
        self.flags_.get() & 2 != 0
    }
    #[inline(always)]
    pub fn set_invisible(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !2) | (u8::from(value) * 2));
    }

    #[inline(always)]
    pub fn scoped(&self) -> bool {
        self.flags_.get() & 4 != 0
    }
    #[inline(always)]
    pub fn set_scoped(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !4) | (u8::from(value) * 4));
    }

    /// Declared by an instantiation with a type that may depend on its
    /// template's parameters in the pattern (a parameter of a dependent
    /// type, a block-scope declaration whose declaration named something
    /// dependent, a local class, a non-type template parameter of a
    /// dependent type bound in a frame): an expression naming it may be
    /// type-dependent in its template (14.6.2.2p3; see
    /// NameLookup::dependent_uses).
    #[inline(always)]
    pub fn dependent(&self) -> bool {
        self.flags_.get() & 8 != 0
    }
    #[inline(always)]
    pub fn set_dependent(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !8) | (u8::from(value) * 8));
    }

    /// A constant's initializer was value-dependent in its template.
    /// Naming it preserves value dependence without changing its fixed type.
    #[inline(always)]
    pub fn value_dependent(&self) -> bool {
        self.flags_.get() & 16 != 0
    }
    #[inline(always)]
    pub fn set_value_dependent(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !16) | (u8::from(value) * 16));
    }

    /// A typedef with a GNU alignment (in Analyzer::alias_alignments_).
    #[inline(always)]
    pub fn aligned_alias(&self) -> bool {
        self.flags_.get() & 32 != 0
    }
    #[inline(always)]
    pub fn set_aligned_alias(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !32) | (u8::from(value) * 32));
    }

    pub fn introduced_by_using(&self) -> bool {
        self.flags_.get() & 64 != 0
    }

    pub fn set_introduced_by_using(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !64) | (u8::from(value) * 64));
    }

    /// Member-wise snapshot of all fields into a lifetime-branded
    /// `DraftVal<'_, Self>`, but for the same-arena links (`entity`, `next`,
    /// `declared_in`), which a copy cannot take: they are null, and the caller
    /// sets them through a handle of the arena the copy is published in.
    #[inline(always)]
    pub fn snapshot(&self) -> DraftVal<'_, Self> {
        DraftVal::copy_of(self)
    }
}

/// Shared-reference invariant: after construction every field is a `Cell`
/// or a `Link` (the kind is written only while the record is built), and
/// no code ever creates a `&mut` to a scope. Any number of `&Scope` may
/// therefore be live while the graph is updated through other shared
/// references or raw identities, and safe code may take it by reference.
#[repr(C)]
pub struct Scope {
    pub kind: ScopeKind,
    // Twelve source bitfields in declaration order. The bytes have alignment
    // one, so lists immediately follows them as in the source layout.
    flags_: Cell<u8>,
    extended_flags_: Cell<u8>,
    // A template parameter scope: the template parameter lists it stands
    // for in the depth of template parameters declared below it (1 for a
    // template-head's; none for an instantiation frame's, whose parameters
    // are bound; for the bridge of an out-of-class member definition, its
    // lists beyond one per enclosing class template, which the class's own
    // scopes already count).
    pub lists: Cell<u8>,
    pub id: u32,
    // A monotonic hint for the names entered in this scope's lookup index.
    pub name_bits: Cell<u64>,
    // Where unqualified lookup continues: the lexical parent, or for an
    // out-of-class definition the scope of its class or namespace.
    pub parent: SameArenaLink<Scope>,
    // The namespace, class, enumeration or function.
    pub entity: SameArenaLink<Entity>,
    // The printed name of a namespace, class, enumeration or function scope.
    pub label: CStrLink,
    pub bindings: SameArenaLink<Binding>,
    pub last_binding: SameArenaLink<Binding>,
    pub children: SameArenaLink<Scope>,
    pub last_child: SameArenaLink<Scope>,
    pub next_sibling: SameArenaLink<Scope>,
    // Using-directives in this scope (7.3.4), with the implicit ones for
    // unnamed and inline member namespaces (7.3.1.1p1, 7.3.1p8).
    pub directives: Link<NamespaceList>,
    // Lookup traversal mark (cycle protection through directives).
    pub visit: Cell<u32>,
    // Base-graph traversal mark of a class scope (each class once per
    // derivation test).
    pub base_visit: Cell<u32>,
    // Block scopes (semantics mode): the automatic variables declared so
    // far whose initialization a jump into their scope would bypass
    // (6.7p3), and the enclosing block's count when this one began.
    pub initialized: Cell<u32>,
    pub initialized_at_entry: Cell<u32>,
}
const _: () = assert!(std::mem::size_of::<Scope>() == urc_memory::host_layout(72, 104));

/// Visit all containing storage fields from the nested alias to its owner,
/// lending shared references directly.
pub fn VisitAnonymousFieldRef<'g, E>(
    member: GraphRef<'g, CAnonymousField>,
    visit: &mut impl FnMut(&'g VariableEntity) -> Result<(), E>,
) -> Result<&'g VariableEntity, E> {
    let field = member.get().field.handle().must();
    let leaf = if let Some(alias) = field.downcast::<CAnonymousField>() {
        VisitAnonymousFieldRef(alias, visit)?
    } else {
        field.get()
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
    let mut owner = field.get().base.owner.handle();
    while owner.map_or(std::ptr::null_mut(), GraphRef::as_ptr) != record.scope.ptr() {
        let enclosing = owner
            .must()
            .get()
            .entity
            .handle()
            .must()
            .cast::<ClassEntity>();
        let storage = enclosing
            .get()
            .storage
            .get()
            .must()
            .entity
            .handle()
            .must()
            .cast::<VariableEntity>();
        visit(storage.get())?;
        owner = storage.get().base.owner.handle();
    }
    visit(object.get())?;
    Ok(leaf)
}

/// Visit all containing storage fields from the nested alias to its owner.
pub fn VisitAnonymousField<E>(
    member: GraphRef<'_, CAnonymousField>,
    visit: &mut impl FnMut(*const VariableEntity) -> Result<(), E>,
) -> Result<*const VariableEntity, E> {
    let leaf = VisitAnonymousFieldRef(member, &mut |storage| visit(std::ptr::from_ref(storage)))?;
    Ok(std::ptr::from_ref(leaf))
}

impl CppDefault for Scope {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        // Only the two source bitfield carriers are initialized here.
        // Each write returns a reference to exactly that initialized cell.
        #[cfg(test)]
        let base = storage.as_ptr().addr();
        let _flags = uninit_field_at::<Self, _, { std::mem::offset_of!(Self, flags_) }>(
            &mut storage,
            |scope| &scope.flags_,
        )
        .write(Cell::new(0));
        #[cfg(test)]
        {
            assert_eq!(std::ptr::from_ref(_flags).addr(), base + 1);
            assert_eq!(_flags.get(), 0);
        }
        let _extended =
            uninit_field_at::<Self, _, { std::mem::offset_of!(Self, extended_flags_) }>(
                &mut storage,
                |scope| &scope.extended_flags_,
            )
            .write(Cell::new(0));
        #[cfg(test)]
        {
            assert_eq!(std::ptr::from_ref(_extended).addr(), base + 2);
            assert_eq!(_extended.get(), 0);
        }
        storage
    }
}

impl Scope {
    /// Printed by the dump (the parameter scope of a template
    /// template-parameter is not).
    #[inline(always)]
    pub fn dumped(&self) -> bool {
        self.flags_.get() & 1 != 0
    }

    #[inline(always)]
    pub fn set_dumped(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !1) | u8::from(value));
    }

    /// A lexical parameter pack is visible here. Inherited when a child scope
    /// is made; declarations and pack frames set it once.
    #[inline(always)]
    pub fn has_parameter_packs(&self) -> bool {
        self.flags_.get() & 2 != 0
    }

    #[inline(always)]
    pub fn set_has_parameter_packs(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !2) | (u8::from(value) * 2));
    }

    /// The outermost block of a function body, handler or substatement: it
    /// cannot redeclare the enclosing construct's names (3.3.3p2, 3.3.3p4).
    /// A declarator's function parameter scope (Function, no entity): one
    /// of the scopes a parameter-declaration-clause's later parameters'
    /// types see its earlier parameters in (see Analyzer::apply_suffix), not
    /// the trailing return type's (see Analyzer::parameter_word).
    #[inline(always)]
    pub fn guarded(&self) -> bool {
        self.flags_.get() & 4 != 0
    }

    #[inline(always)]
    pub fn set_guarded(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !4) | (u8::from(value) * 4));
    }

    /// A try block's or handler's block (15p2), or a statement expression's
    /// (GCC): no jump enters it.
    #[inline(always)]
    pub fn handles(&self) -> bool {
        self.flags_.get() & 8 != 0
    }

    #[inline(always)]
    pub fn set_handles(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !8) | (u8::from(value) * 8));
    }

    pub fn exception_handler(&self) -> bool {
        self.flags_.get() & 16 != 0
    }

    pub fn set_exception_handler(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !16) | (u8::from(value) * 16));
    }

    /// A class scope a using-declaration introduces a member into (7.3.3p1).
    #[inline(always)]
    pub fn using_members(&self) -> bool {
        self.flags_.get() & 32 != 0
    }

    #[inline(always)]
    pub fn set_using_members(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !32) | (u8::from(value) * 32));
    }

    /// The block of a selection statement's init-statement (see
    /// syntax::Stmt::selection_init): its names are the condition's and the
    /// substatements' outermost blocks' too (C++17 [stmt.if]p3,
    /// [basic.scope.block]p3).
    #[inline(always)]
    pub fn selection_init(&self) -> bool {
        self.flags_.get() & 64 != 0
    }

    #[inline(always)]
    pub fn set_selection_init(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !64) | (u8::from(value) * 64));
    }

    /// The template parameters of a definition outside its class or
    /// namespace (a bridge, see Analyzer::qualified_lookup_scope, or an
    /// instantiation's frames of one, see Analyzer::outside_frames): an
    /// unqualified lookup that has passed them into that class searches
    /// no template parameter scope beyond it (the class definitions' are
    /// not in scope, 14.5.1p3, 14.6.1p7).
    #[inline(always)]
    pub fn bridge(&self) -> bool {
        self.flags_.get() & 128 != 0
    }

    #[inline(always)]
    pub fn set_bridge(&self, value: bool) {
        let flags = &self.flags_;
        flags.set((flags.get() & !128) | (u8::from(value) * 128));
    }

    /// A qualified member declaration without a template-head looks into
    /// its concrete class, including bases dependent in the original
    /// template (an explicit member specialization, 14.7.3p16).
    #[inline(always)]
    pub fn concrete_members(&self) -> bool {
        self.extended_flags_.get() & 1 != 0
    }

    #[inline(always)]
    pub fn set_concrete_members(&self, value: bool) {
        let flags = &self.extended_flags_;
        flags.set((flags.get() & !1) | u8::from(value));
    }
}

#[repr(C)]
pub struct FunctionList {
    pub binding: SameArenaLink<Binding>,
    pub next: SameArenaLink<FunctionList>,
}
const _: () = assert!(std::mem::size_of::<FunctionList>() == 2 * size_of::<usize>());
impl FunctionList {
    #[inline(always)]
    pub fn new(binding: SameArenaLink<Binding>, next: SameArenaLink<FunctionList>) -> Self {
        Self { binding, next }
    }
}
impl CppDefault for FunctionList {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameEntry<'g> {
    pub r#type: Option<ArenaNode<'g, Binding>>,
    pub tag: Option<ArenaNode<'g, Binding>>,
    pub value: Option<ArenaNode<'g, Binding>>,
    pub functions: Option<ArenaNode<'g, FunctionList>>,
}
const _: () = assert!(std::mem::size_of::<NameEntry<'static>>() == 4 * size_of::<usize>());
impl<'g> NameEntry<'g> {
    /// The entry a new name's slot starts with: no declarations.
    #[inline(always)]
    pub const fn null() -> Self {
        Self {
            r#type: None,
            tag: None,
            value: None,
            functions: None,
        }
    }
}
impl CppDefault for NameEntry<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// InstanceLevels is declared here; its body belongs to template_packs.cpp.

#[derive(Debug, Clone)]
pub struct SemanticError {
    pub base: RuntimeError,
    location_: u32,
}
impl SemanticError {
    // The borrowed CStr replaces the source's terminated const char* argument.
    // Build the runtime_error base before the location, preserving bad_alloc.
    pub fn new(location: u32, message: &std::ffi::CStr) -> Result<Self, BadAlloc> {
        let base = RuntimeError::new(message.to_bytes())?;
        Ok(Self {
            base,
            location_: location,
        })
    }
    pub fn location(&self) -> u32 {
        self.location_
    }
}

impl Scope {
    #[inline(always)]
    pub const fn zeroed(kind: ScopeKind, id: u32) -> Self {
        Self {
            kind,
            flags_: Cell::new(0),
            extended_flags_: Cell::new(0),
            lists: Cell::new(0),
            id,
            name_bits: Cell::new(0),
            parent: SameArenaLink::null(),
            entity: SameArenaLink::null(),
            label: CStrLink::null(),
            bindings: SameArenaLink::null(),
            last_binding: SameArenaLink::null(),
            children: SameArenaLink::null(),
            last_child: SameArenaLink::null(),
            next_sibling: SameArenaLink::null(),
            directives: Link::null(),
            visit: Cell::new(0),
            base_visit: Cell::new(0),
            initialized: Cell::new(0),
            initialized_at_entry: Cell::new(0),
        }
    }

    pub fn c_definition_parameters(&self) -> bool {
        self.extended_flags_.get() & 4 != 0
    }

    pub fn c_prototype_parameters(&self) -> bool {
        self.extended_flags_.get() & 8 != 0
    }

    pub fn set_c_definition_parameters(&self, value: bool) {
        let flags = &self.extended_flags_;
        flags.set((flags.get() & !4) | (u8::from(value) * 4));
    }

    pub fn set_c_prototype_parameters(&self, value: bool) {
        let flags = &self.extended_flags_;
        flags.set((flags.get() & !8) | (u8::from(value) * 8));
    }

    pub fn default_parameters(&self) -> bool {
        self.extended_flags_.get() & 2 != 0
    }
    pub fn set_default_parameters(&self, value: bool) {
        let flags = &self.extended_flags_;
        flags.set((flags.get() & !2) | (u8::from(value) * 2));
    }
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for Scope {
    type Reach = crate::compat::arena_link::reach::Whole;
}
impl crate::compat::arena_link::LinkTarget for Binding {
    type Reach = crate::compat::arena_link::reach::Whole;
}

impl crate::compat::node::DraftCopy for Binding {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            access: std::cell::Cell::new(src.access.get()),
            flags_: std::cell::Cell::new(src.flags_.get()),
            key: std::cell::Cell::new(src.key.get()),
            ordinal: std::cell::Cell::new(src.ordinal.get()),
            name: crate::compat::arena_link::IdentityLink::null(),
            label: crate::compat::arena_link::CStrLink::null(),
            entity: crate::compat::arena_link::SameArenaLink::null(),
            r#type: crate::compat::arena_link::Link::null(),
            declaration: crate::compat::arena_link::Link::null(),
            next: crate::compat::arena_link::SameArenaLink::null(),
            declared_in: crate::compat::arena_link::SameArenaLink::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.label);
        links.link(|r| &r.r#type);
        links.link(|r| &r.declaration);
    }
}

#[cfg(test)]
mod scope_flags {
    use super::{Scope, ScopeKind};
    use crate::compat::CppDefault;

    #[test]
    fn scope_matches_source_size_and_preserves_independent_flags() {
        assert_eq!(std::mem::size_of::<Scope>(), 104);
        assert_eq!(std::mem::align_of::<Scope>(), 8);
        assert_eq!(std::mem::offset_of!(Scope, flags_), 1);
        assert_eq!(std::mem::offset_of!(Scope, extended_flags_), 2);
        assert_eq!(std::mem::offset_of!(Scope, lists), 3);
        assert_eq!(std::mem::offset_of!(Scope, id), 4);
        assert_eq!(std::mem::offset_of!(Scope, name_bits), 8);
        assert_eq!(std::mem::offset_of!(Scope, parent), 16);
        // The all-zero record: kind 0, flags, counts and links zero.
        let owner = Scope::zeroed(ScopeKind(0), 0);
        for bits in 0..4096 {
            let name_bits = if bits & 256 != 0 { u64::MAX } else { 0 };
            owner.name_bits.set(name_bits);
            Scope::set_dumped(&owner, bits & 1 != 0);
            Scope::set_has_parameter_packs(&owner, bits & 2 != 0);
            Scope::set_guarded(&owner, bits & 4 != 0);
            Scope::set_handles(&owner, bits & 8 != 0);
            Scope::set_exception_handler(&owner, bits & 16 != 0);
            Scope::set_using_members(&owner, bits & 32 != 0);
            Scope::set_selection_init(&owner, bits & 64 != 0);
            Scope::set_bridge(&owner, bits & 128 != 0);
            Scope::set_concrete_members(&owner, bits & 256 != 0);
            Scope::set_default_parameters(&owner, bits & 512 != 0);
            Scope::set_c_definition_parameters(&owner, bits & 1024 != 0);
            Scope::set_c_prototype_parameters(&owner, bits & 2048 != 0);
            assert_eq!(Scope::dumped(&owner), bits & 1 != 0);
            assert_eq!(Scope::has_parameter_packs(&owner), bits & 2 != 0);
            assert_eq!(Scope::guarded(&owner), bits & 4 != 0);
            assert_eq!(Scope::handles(&owner), bits & 8 != 0);
            assert_eq!(Scope::exception_handler(&owner), bits & 16 != 0);
            assert_eq!(Scope::using_members(&owner), bits & 32 != 0);
            assert_eq!(Scope::selection_init(&owner), bits & 64 != 0);
            assert_eq!(Scope::bridge(&owner), bits & 128 != 0);
            assert_eq!(Scope::concrete_members(&owner), bits & 256 != 0);
            assert_eq!(Scope::default_parameters(&owner), bits & 512 != 0);
            assert_eq!(Scope::c_definition_parameters(&owner), bits & 1024 != 0);
            assert_eq!(Scope::c_prototype_parameters(&owner), bits & 2048 != 0);
            let flags = [owner.flags_.get(), owner.extended_flags_.get()];
            assert_eq!(flags, [bits as u8, (bits >> 8) as u8]);
            assert_eq!(owner.name_bits.get(), name_bits);
            assert_eq!(owner.lists.get(), 0);
            assert_eq!(owner.id, 0);
            assert!(owner.parent.is_null());
        }
    }

    #[test]
    fn partial_scope_default_initializes_only_flag_storage() {
        // The constructor checks the address and value of each cell at the
        // write, while its initialized storage is still borrowed exclusively.
        let _storage = Scope::cpp_default();
    }
}
