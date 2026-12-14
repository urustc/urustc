//! Translation of dev/src/sema/binding_records.h.
//! Arena records retain typed arena links and packed slices.
//! No reference may span a demand that mutates a reachable record.
#![forbid(unsafe_code)]

use super::ast_types_h::Initializer;
use super::entity_records_h::{Entity, VariableEntity};
use super::semantic_types_h::Type;
use crate::compat::CppDefault;
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::PackedCellSlice;
use crate::compat::derived::{EntityRecord, GraphRef};
use crate::compat::zeroed::Zeroed;
use std::cell::Cell;
use std::mem::MaybeUninit;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DecompositionForm(pub u8);
impl DecompositionForm {
    pub const Array: Self = Self(0);
    pub const Tuple: Self = Self(1);
    pub const Members: Self = Self(2);
}
impl Zeroed for DecompositionForm {
    const ZEROED: Self = Self::Array;
}

#[repr(C)]
pub struct Decomposition {
    pub object: Link<VariableEntity>,
    pub r#type: Link<Type>,
    // Binding links (`len` = binding count) with `aux` = `DecompositionForm`
    // (exact 32-byte record layout).
    pub bindings: PackedCellSlice<Link<BindingEntity>, Cell<DecompositionForm>>,
}
const _: () = assert!(
    size_of::<Decomposition>() == urc_memory::host_layout(20, 32)
        && align_of::<Decomposition>() == size_of::<usize>()
);
impl Decomposition {
    #[inline(always)]
    pub fn form(&self) -> DecompositionForm {
        self.bindings.aux.get()
    }

    #[inline(always)]
    pub fn set_form(&self, form: DecompositionForm) {
        self.bindings.aux.set(form);
    }

    #[inline(always)]
    pub fn count(&self) -> u32 {
        self.bindings.len()
    }

    #[inline(always)]
    pub fn binding_slice(&self) -> &[Link<BindingEntity>] {
        self.bindings.as_slice()
    }
}
impl Zeroed for Decomposition {
    const ZEROED: Self = Self {
        object: Link::null(),
        r#type: Link::null(),
        bindings: PackedCellSlice::empty(Cell::new(DecompositionForm::Array)),
    };
}
impl CppDefault for Decomposition {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct BindingFields {
    pub decomposition: Link<Decomposition>,
    pub index: Cell<u32>,
    pub referenced: Link<Type>,
    pub member: Link<VariableEntity>,
    pub initializer: Link<Initializer>,
}
pub type BindingEntity = EntityRecord<VariableEntity, BindingFields>;
const _: () = assert!(
    size_of::<BindingEntity>() == urc_memory::host_layout(96, 144)
        && align_of::<BindingEntity>() == 8
);

#[inline(always)]
fn structured_binding(entity: Option<GraphRef<'_, Entity>>) -> Option<GraphRef<'_, BindingEntity>> {
    entity?
        .downcast::<VariableEntity>()?
        .downcast::<BindingEntity>()
}

#[inline(always)]
pub fn BindingAlias(entity: Option<GraphRef<'_, Entity>>) -> Option<GraphRef<'_, BindingEntity>> {
    structured_binding(entity).filter(|binding| binding.initializer.is_null())
}

#[inline(always)]
pub fn VariableInitializer<'a>(
    entity: Option<GraphRef<'a, Entity>>,
    written: Option<&'a Initializer>,
) -> Option<&'a Initializer> {
    if let Some(binding) = structured_binding(entity) {
        binding.get().initializer.get()
    } else {
        written
    }
}
