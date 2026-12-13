//! Translation of dev/src/sema/conversions.h.
//! Rules retain the original TypeTable identity and reusable derivation stack.
//! Shared `&ConversionRules` receivers permit a completer demand to reenter the
//! same rules before the outer walk starts without holding any exclusive borrow.
#![forbid(unsafe_code)]
use super::entity_records_h::{ClassEntity, Entity};
use super::expression_facts_h::ValueCategory;
use super::flat_map_h::FlatMap;
use super::fundamental_type_h::FundamentalType;
use super::lookup_h::NameLookup;
use super::semantic_types_h::{Type, TypeKind};
use super::type_table_h::TypeTable;
use crate::compat::reentrant::Slot;
use crate::compat::{BadAlloc, CppDefault};
use std::{marker::PhantomData, mem::MaybeUninit};

pub use super::conversions_cpp::{
    ClassCompleter, IndirectVirtualBases, IsArithmetic, IsComplex, IsFloating,
    IsIntegralOrUnscopedEnum, IsObjectPointer, IsScalar, MemberClassOf, SameCEnumValue,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Operand<'a> {
    pub r#type: Option<&'a Type>,
    pub category: ValueCategory,
    pub flags: u16,
}
impl CppDefault for Operand<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub(super) struct TypeSlot<'a>(pub(super) Option<&'a Type>);

impl CppDefault for TypeSlot<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[derive(Clone, Copy, Eq)]
pub(super) struct CTagPair {
    pub(super) first: *const Entity,
    pub(super) second: *const Entity,
}

impl PartialEq for CTagPair {
    fn eq(&self, other: &Self) -> bool {
        self.first == other.first && self.second == other.second
    }
}

impl CppDefault for CTagPair {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[derive(Default)]
pub(super) struct CTagPairHash;

/// Conversion rules. Every method takes `&self`; every member written after
/// construction (the tag caches, the derivation stack, the visit counter, the
/// language flags and the C23 lookup store) is a `Slot`, and `types_` is a
/// shared `&'a TypeTable<'a>`. A shared reference to the rules may live across
/// a class-completion callback that re-enters them, as `Analyzer::conversions`
/// binds them with `self`.
pub struct ConversionRules<'a, E = BadAlloc> {
    pub(super) types_: &'a TypeTable<'a>,
    // The C++ caches are destroyed in reverse declaration order.
    pub(super) composite_tags_: Slot<FlatMap<CTagPair, TypeSlot<'a>, CTagPairHash>>,
    pub(super) compatible_tags_: Slot<FlatMap<CTagPair, bool, CTagPairHash>>,
    pub(super) base_stack_: Slot<Vec<&'a ClassEntity>>,
    pub(super) visit_: Slot<u32>,
    pub(super) arithmetic_: Slot<bool>,
    pub(super) c_source_: Slot<bool>,
    pub(super) c_extensions_: Slot<bool>,
    pub(super) c_before_c99_: Slot<bool>,
    pub(super) c23_: Slot<bool>,
    pub(super) c23_names_: Slot<Option<&'a NameLookup<'a>>>,
    _error: PhantomData<fn() -> E>,
}

impl<'a, E> ConversionRules<'a, E> {
    pub fn new(types: &'a TypeTable<'a>) -> Self {
        Self {
            types_: types,
            composite_tags_: Slot::new(FlatMap::new()),
            compatible_tags_: Slot::new(FlatMap::new()),
            base_stack_: Slot::new(Vec::new()),
            visit_: Slot::new(0),
            arithmetic_: Slot::new(false),
            c_source_: Slot::new(false),
            c_extensions_: Slot::new(false),
            c_before_c99_: Slot::new(false),
            c23_: Slot::new(false),
            c23_names_: Slot::new(None),
            _error: PhantomData,
        }
    }

    pub fn set_c_source(&self, on: bool, extensions: bool, before_c99: bool, c23: bool) {
        self.c_source_.set(on);
        self.c_extensions_.set(on && extensions);
        self.c_before_c99_.set(before_c99);
        self.c23_.set(c23);
    }

    pub(super) fn set_c23_tag_lookup(&self, names: Option<&'a NameLookup<'a>>) {
        self.c23_names_.set(names);
    }

    pub fn array_decays(&self, category: ValueCategory) -> bool {
        !self.c_before_c99_.get() || category == ValueCategory::LValue
    }

    pub fn set_arithmetic_operand(&self, on: bool) {
        self.arithmetic_.set(on);
    }

    pub fn new_visit(&self) -> u32 {
        self.visit_.set(self.visit_.get().wrapping_add(1));
        self.visit_.get()
    }

    #[inline(always)]
    pub fn unbound(&self) -> BoundConversions<'_, 'a, Self, E> {
        BoundConversions::new(self)
    }

    #[inline]
    pub fn c_type_compatible(
        &self,
        source: &Type,
        target: &Type,
        ignore_cv: bool,
    ) -> Result<bool, BadAlloc> {
        self.unbound().c_type_compatible(source, target, ignore_cv)
    }
}

#[repr(transparent)]
pub struct BoundConversions<'r, 'a, C: ClassCompleter<'a, E> + ?Sized, E = BadAlloc> {
    pub(super) host: &'r C,
    _marker: ConversionMarker<'a, E>,
}

const _: () = assert!(
    std::mem::size_of::<BoundConversions<'_, '_, ConversionRules<'_, BadAlloc>, BadAlloc>>()
        == std::mem::size_of::<usize>()
);

impl<'r, 'a, C: ClassCompleter<'a, E> + ?Sized, E> Clone for BoundConversions<'r, 'a, C, E> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<'r, 'a, C: ClassCompleter<'a, E> + ?Sized, E> Copy for BoundConversions<'r, 'a, C, E> {}

impl<'r, 'a, C: ClassCompleter<'a, E> + ?Sized, E> BoundConversions<'r, 'a, C, E> {
    #[inline(always)]
    pub fn new(host: &'r C) -> Self {
        Self {
            host,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub(super) fn rules(self) -> &'r ConversionRules<'a, E> {
        self.host.rules()
    }

    #[inline(always)]
    pub fn set_c_source(self, on: bool, extensions: bool, before_c99: bool, c23: bool) {
        self.rules().set_c_source(on, extensions, before_c99, c23);
    }

    #[inline(always)]
    pub(super) fn set_c23_tag_lookup(self, names: Option<&'a NameLookup<'a>>) {
        self.rules().set_c23_tag_lookup(names);
    }

    #[inline(always)]
    pub fn array_decays(self, category: ValueCategory) -> bool {
        self.rules().array_decays(category)
    }

    #[inline(always)]
    pub fn set_arithmetic_operand(self, on: bool) {
        self.rules().set_arithmetic_operand(on);
    }

    #[inline(always)]
    pub fn new_visit(self) -> u32 {
        self.rules().new_visit()
    }
}

pub fn IsArithmeticPointer(r#type: &Type, c_source: bool) -> bool {
    if c_source {
        r#type.unqualified_type().kind == TypeKind::Pointer
    } else {
        IsObjectPointer(r#type)
    }
}

pub fn IsVoid(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    r#type.kind == TypeKind::Fundamental && r#type.fundamental == FundamentalType::Void
}

pub fn ClassOf(mut r#type: &Type) -> *const ClassEntity {
    r#type = r#type.unqualified_type();
    if r#type.kind == TypeKind::Class {
        r#type.entity.ptr().cast()
    } else {
        std::ptr::null()
    }
}

#[inline(always)]
pub(super) fn ClassOfRef(r#type: &Type) -> Option<&ClassEntity> {
    r#type.unqualified_type().class_entity()
}

type ConversionMarker<'a, E> = PhantomData<(&'a (), fn() -> E)>;
