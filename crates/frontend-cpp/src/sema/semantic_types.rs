//! Translation of dev/src/sema/semantic_types.h.
//! Interned identities and parameter arrays belong to the unit's semantic arena.
//! No node reference may span a graph demand that mutates its cached fields.
#![forbid(unsafe_code)]
use super::ast_expressions_h::Expr;
use super::entity_records_h::{ClassEntity, Entity, EnumEntity};
use super::fundamental_type_h::FundamentalType;
use super::subobject_address_h::SubobjectAddress;
use super::target_model_h::Target;
use crate::compat::arena_h::InArena;
use crate::compat::arena_link::{IdentityLink, RequiredCellLink, SameArenaLink};
use crate::compat::arena_slice::PackedRefSlice;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::zeroed::Zeroed;
use std::cell::Cell;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeKind(pub u8);
impl TypeKind {
    pub const Fundamental: Self = Self(0);
    pub const Class: Self = Self(1);
    pub const Enum: Self = Self(2);
    pub const TemplateParameter: Self = Self(3);
    pub const TemplateTemplateParameter: Self = Self(4);
    pub const Pointer: Self = Self(5);
    pub const LValueReference: Self = Self(6);
    pub const RValueReference: Self = Self(7);
    pub const MemberPointer: Self = Self(8);
    pub const Array: Self = Self(9);
    pub const Function: Self = Self(10);
    pub const Value: Self = Self(11);
    pub const Pack: Self = Self(12);
    pub const Expansion: Self = Self(13);
    pub const Template: Self = Self(14);
    pub const BoundPack: Self = Self(15);
    pub const Vector: Self = Self(16);
    pub const Complex: Self = Self(17);
    pub const BlockPointer: Self = Self(18);
    pub const Mode: Self = Self(19);
    pub const BitInt: Self = Self(20);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Access(pub u8);
impl Access {
    pub const Public: Self = Self(0);
    pub const Protected: Self = Self(1);
    pub const Private: Self = Self(2);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefQualifier(pub u8);
impl RefQualifier {
    pub const None: Self = Self(0);
    pub const LValue: Self = Self(1);
    pub const RValue: Self = Self(2);
}

pub const kConst: u8 = 1;
pub const kVolatile: u8 = 2;
pub const kAtomic: u8 = 4;
pub const kRestrict: u8 = 8;

// Source bit-fields share one byte.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct TypeLayoutFlags(pub(super) u8);
impl TypeLayoutFlags {
    pub const fn from_plain_char_unsigned(value: bool) -> Self {
        Self(value as u8)
    }

    #[inline]
    pub const fn plain_char_unsigned(self) -> bool {
        (self.0 & 1) != 0
    }

    #[inline]
    pub const fn target(self) -> Target {
        Target((self.0 >> 1) & 15)
    }

    #[inline]
    pub const fn binary128(self) -> bool {
        (self.0 & 32) != 0
    }

    #[inline]
    pub const fn c_variably_modified(self) -> bool {
        (self.0 & 64) != 0
    }

    #[inline]
    pub const fn c_runtime_size(self) -> bool {
        (self.0 & 128) != 0
    }

    pub fn set_target(&mut self, target: Target) {
        self.0 = (self.0 & !(15 << 1)) | ((target.0 & 15) << 1);
    }

    pub fn set_binary128(&mut self, value: bool) {
        self.0 = (self.0 & !32) | (u8::from(value) << 5);
    }

    pub fn set_c_variably_modified(&mut self, value: bool) {
        self.0 = (self.0 & !64) | (u8::from(value) << 6);
    }

    pub fn set_c_runtime_size(&mut self, value: bool) {
        self.0 = (self.0 & !128) | (u8::from(value) << 7);
    }
}

/// An interned type. The type table (`TypeTable`, type_table_cpp.rs) is the
/// only maker of these records (`Type::new_in_table` is sealed to `super`),
/// and every published record lives stationary in the table's monotonic arena
/// for the life of the semantic unit.
///
/// - `canonical` and `unqualified` are non-null `RequiredCellLink<Type>` links
///   pointing to published records of the same table (zero null test on read).
/// - `element` and `owner` are nullable `IdentityLink<Type>` links pointing to
///   published records of the same table.
/// - `entity` is a nullable `Link<Entity>` holding whole-record provenance.
/// - `params` packs the parameter/pack/aggregate `&Type` slice (or a
///   `SubobjectAddress` extra or a raw `*const Expr` runtime array bound when
///   `len == 0`) alongside the 32-bit interning hash in `params.aux`.
#[repr(C)]
pub struct Type {
    pub kind: TypeKind,
    pub cv: u8,
    pub function_cv: u8,
    pub r#ref: RefQualifier,
    pub variadic: bool,
    pub fundamental: FundamentalType,
    pub layout_flags: TypeLayoutFlags,
    pub dependence: Cell<u8>,
    pub bound: u64,
    pub canonical: RequiredCellLink<Type>,
    pub unqualified: RequiredCellLink<Type>,
    pub element: IdentityLink<Type>,
    pub owner: IdentityLink<Type>,
    pub entity: SameArenaLink<Entity>,
    // With zero parameters this slot can also carry a linked runtime array
    // bound (`Node<'_, Expr>`) or a `SubobjectAddress` extra; `params.aux`
    // stores the interning hash.
    pub params: PackedRefSlice<Type, u32, SubobjectAddress, Expr>,
    interned: InternedType,
}
const _: () = assert!(
    std::mem::size_of::<Type>() == urc_memory::host_layout(48, 72)
        && std::mem::align_of::<Type>() == 8
);

impl Type {
    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    pub(super) fn new_in_table(
        kind: TypeKind,
        cv: u8,
        function_cv: u8,
        r#ref: RefQualifier,
        variadic: bool,
        fundamental: FundamentalType,
        layout_flags: TypeLayoutFlags,
        dependence: u8,
        bound: u64,
        canonical: RequiredCellLink<Type>,
        unqualified: RequiredCellLink<Type>,
        params: PackedRefSlice<Type, u32, SubobjectAddress, Expr>,
    ) -> Self {
        Self {
            kind,
            cv,
            function_cv,
            r#ref,
            variadic,
            fundamental,
            layout_flags,
            dependence: Cell::new(dependence),
            bound,
            canonical,
            unqualified,
            element: IdentityLink::null(),
            owner: IdentityLink::null(),
            entity: SameArenaLink::null(),
            params,
            interned: InternedType,
        }
    }

    #[inline]
    pub fn is(&self, k: TypeKind) -> bool {
        self.kind == k
    }

    #[inline]
    pub fn runtime_array(&self) -> bool {
        self.layout_flags.c_runtime_size()
    }

    #[inline]
    pub fn has_array_bound(&self) -> bool {
        self.bound != 0 || self.function_cv != 0
    }

    #[inline]
    pub fn zero_length_array(&self) -> bool {
        self.kind == TypeKind::Array && self.function_cv == 1
    }

    #[inline]
    pub fn c_array_star(&self) -> bool {
        self.kind == TypeKind::Array && self.function_cv == 2
    }

    #[inline]
    pub fn constant_array_bound(&self) -> bool {
        self.has_array_bound() && !self.c_array_star()
    }

    #[inline]
    pub fn extended_vector(&self) -> bool {
        self.kind == TypeKind::Vector && self.function_cv != 0
    }

    #[inline]
    pub fn transparent_union(&self) -> bool {
        self.kind == TypeKind::Class && self.function_cv != 0
    }

    #[inline]
    pub fn is_reference(&self) -> bool {
        self.kind == TypeKind::LValueReference || self.kind == TypeKind::RValueReference
    }

    #[inline]
    pub fn c_unprototyped(&self) -> bool {
        self.kind == TypeKind::Function && self.bound != 0
    }

    #[inline]
    pub fn is_nothrow_function(&self) -> bool {
        self.kind == TypeKind::Function
            && self
                .owner_type()
                .is_some_and(|owner| owner.kind == TypeKind::Value && owner.bound != 0)
    }

    /// The canonical type.
    #[inline(always)]
    pub fn canonical_type(&self) -> &Type {
        self.canonical.get()
    }

    /// The type without its top-level qualifiers.
    #[inline(always)]
    pub fn unqualified_type(&self) -> &Type {
        self.unqualified.get()
    }

    /// The element (pointee, referee, array element, result, ...), or None.
    #[inline(always)]
    pub fn element_type(&self) -> Option<&Type> {
        self.element.borrow()
    }

    /// The owner (member pointer class, exception specification, dependent
    /// bound, ...), or None.
    #[inline(always)]
    pub fn owner_type(&self) -> Option<&Type> {
        self.owner.borrow()
    }

    /// Number of parameter/pack/aggregate elements (branchless).
    #[inline(always)]
    pub fn param_count(&self) -> u32 {
        self.params.len()
    }

    /// The parameters, pack elements or aggregate elements, borrowed from the
    /// record: safe `len`, indexing and check-free iteration.
    #[inline(always)]
    pub fn param_list(&self) -> &[&Type] {
        self.params.as_ref_slice()
    }

    /// The 32-bit interning hash of this type.
    #[inline(always)]
    pub fn hash(&self) -> u32 {
        self.params.aux
    }

    #[inline(always)]
    pub fn runtime_bound(&self) -> *const Expr {
        self.params.raw_payload().cast()
    }

    #[inline(always)]
    pub fn runtime_bound_node(&self) -> Option<Node<'_, Expr>> {
        self.params.as_extra2_node()
    }

    /// The element of an array, after the C++ kind test (None for another kind).
    #[inline(always)]
    pub fn array_element(&self) -> Option<&Type> {
        if self.kind == TypeKind::Array {
            self.element.borrow()
        } else {
            None
        }
    }

    /// The referee of an lvalue or rvalue reference, after the C++ is_reference test.
    #[inline(always)]
    pub fn referee(&self) -> Option<&Type> {
        if self.is_reference() {
            self.element.borrow()
        } else {
            None
        }
    }

    /// The pointee of a pointer, after the C++ kind test (None for another kind).
    #[inline(always)]
    pub fn pointee(&self) -> Option<&Type> {
        if self.kind == TypeKind::Pointer {
            self.element.borrow()
        } else {
            None
        }
    }

    /// The component of a complex type, after the C++ kind test.
    #[inline(always)]
    pub fn complex_element(&self) -> Option<&Type> {
        if self.kind == TypeKind::Complex {
            self.element.borrow()
        } else {
            None
        }
    }

    /// The class of a Class type, after the C++ kind test (None for another kind).
    #[inline(always)]
    pub fn class_entity(&self) -> Option<&ClassEntity> {
        if self.kind == TypeKind::Class {
            self.entity.get_as::<ClassEntity>()
        } else {
            None
        }
    }

    /// The enumeration of an Enum type, after the C++ kind test (None for another kind).
    #[inline(always)]
    pub fn enum_entity(&self) -> Option<&EnumEntity> {
        if self.kind == TypeKind::Enum {
            self.entity.get_as::<EnumEntity>()
        } else {
            None
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Constant<'a> {
    pub bits: u64,
    pub r#type: Option<&'a Type>,
}
const _: () =
    assert!(std::mem::size_of::<Constant<'_>>() == 16 && std::mem::align_of::<Constant<'_>>() == 8);

impl<'a> Constant<'a> {
    #[inline(always)]
    pub const fn zero() -> Self {
        Self {
            bits: 0,
            r#type: None,
        }
    }
}

#[repr(C)]
pub struct ConstantCell {
    pub bits: Cell<u64>,
    pub r#type: IdentityLink<Type>,
}
const _: () =
    assert!(std::mem::size_of::<ConstantCell>() == 16 && std::mem::align_of::<ConstantCell>() == 8);

impl ConstantCell {
    #[inline(always)]
    pub const fn null() -> Self {
        Self {
            bits: Cell::new(0),
            r#type: IdentityLink::null(),
        }
    }

    #[inline(always)]
    pub fn get(&self) -> Constant<'_> {
        Constant {
            bits: self.bits.get(),
            r#type: self.r#type.borrow(),
        }
    }

    #[inline(always)]
    pub fn type_ref(&self) -> Option<&Type> {
        self.r#type.borrow()
    }

    #[inline(always)]
    pub fn set_bits(&self, bits: u64) {
        self.bits.set(bits);
    }

    #[inline(always)]
    pub fn set_in_arena<'a, T: 'a>(
        holder: InArena<'a, T>,
        field: impl for<'h> Fn(&'h T) -> &'h Self,
        value: Constant<'a>,
    ) {
        field(holder.as_ref()).bits.set(value.bits);
        holder.set_identity_link(|t| &field(t).r#type, value.r#type);
    }
}

impl Zeroed for ConstantCell {
    const ZEROED: Self = Self::null();
}

#[inline]
pub fn ClassTemplateValue(r#type: &Type) -> bool {
    r#type.kind == TypeKind::Value && r#type.element_type().must().kind == TypeKind::Class
}

#[inline]
pub fn DeducedClassParameter(r#type: &Type) -> bool {
    r#type.kind == TypeKind::Template && !r#type.entity.is_null()
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for Type {
    type Reach = crate::compat::arena_link::reach::Narrow;
}

// Only the type interner can create a complete record.
struct InternedType;
