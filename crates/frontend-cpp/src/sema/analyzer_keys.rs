#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer_keys.h.
//! Keys borrow identities and structural arrays from their original owners.
//! Comparing/hashing identities never reads the pointed-to graph. Structural
//! array demands have explicit unsafe contracts in their mapped body files.
use super::entity_records_h::{ClassEntity, Entity};
use super::function_records_h::FunctionEntity;
use super::identifier_table_h::Identifier;
use super::semantic_types_h::Type;
use crate::compat::CppDefault;
use crate::compat::arena_h::KeySlice;
use crate::compat::flat_map_h::{FlatMapEquiv, FlatMapHash};
pub use crate::compat::typed_key::FnvTypedKeyHash as DecltypeHash;
use crate::compat::typed_key::TypedKeyPrefixed;
use std::{ffi::c_void, mem::MaybeUninit};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlaceholderKey {
    pub qualifier: *const Type,
    pub name: *const Identifier,
}
impl PartialEq for PlaceholderKey {
    fn eq(&self, other: &Self) -> bool {
        self.qualifier == other.qualifier && self.name == other.name
    }
}
#[derive(Default)]
pub struct PlaceholderHash;

pub type DecltypeKey<'a> = TypedKeyPrefixed<'a, Type, Entity, Identifier>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubstitutionKey<'a> {
    pub placeholder: *const Entity,
    pub arguments: KeySlice<'a, Option<&'a Type>>,
    pub depth: u32,
    pub context: *const Entity,
}
impl PartialEq for SubstitutionKey<'_> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.equiv(other)
    }
}
impl FlatMapEquiv<SubstitutionKey<'_>> for SubstitutionKey<'_> {
    #[inline(always)]
    fn equiv(&self, other: &SubstitutionKey<'_>) -> bool {
        if self.placeholder != other.placeholder
            || self.depth != other.depth
            || self.context != other.context
        {
            return false;
        }
        let a = self.arguments.as_slice();
        let b = other.arguments.as_slice();
        if a.len() != b.len() {
            return false;
        }
        for (&x, &y) in a.iter().zip(b.iter()) {
            let xp = x.map_or(std::ptr::null(), std::ptr::from_ref);
            let yp = y.map_or(std::ptr::null(), std::ptr::from_ref);
            if xp != yp {
                return false;
            }
        }
        true
    }
}
#[derive(Default)]
pub struct SubstitutionHash;
impl SubstitutionHash {
    #[inline(always)]
    pub fn hash(&self, key: &SubstitutionKey<'_>) -> usize {
        let mut hash = (key.placeholder as usize).wrapping_mul(0x9E3779B97F4A7C15u64 as usize)
            ^ key.depth as usize
            ^ key.context as usize;
        for &arg in key.arguments.as_slice() {
            let addr = arg.map_or(0usize, |t| std::ptr::from_ref(t).addr());
            hash = (hash ^ addr).wrapping_mul(0x100000001B3u64 as usize);
        }
        hash
    }
}
impl FlatMapHash<SubstitutionKey<'_>> for SubstitutionHash {
    #[inline(always)]
    fn hash(&self, key: &SubstitutionKey<'_>) -> u64 {
        SubstitutionHash::hash(self, key) as u64
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultKey {
    pub r#type: *const c_void,
    pub scope: *const c_void,
}
impl PartialEq for DefaultKey {
    fn eq(&self, other: &Self) -> bool {
        self.r#type == other.r#type && self.scope == other.scope
    }
}
#[derive(Default)]
pub struct DefaultKeyHash;
impl DefaultKeyHash {
    pub fn hash(&self, key: &DefaultKey) -> usize {
        (key.r#type as usize).wrapping_mul(0x9E3779B97F4A7C15u64 as usize) ^ key.scope as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntityPair {
    pub first: *const Entity,
    pub second: *const Entity,
}
impl PartialEq for EntityPair {
    fn eq(&self, other: &Self) -> bool {
        self.first == other.first && self.second == other.second
    }
}
#[derive(Default)]
pub struct EntityPairHash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionOrderKey {
    pub first: *const FunctionEntity,
    pub second: *const FunctionEntity,
    pub first_type: *const Type,
    pub second_type: *const Type,
    pub first_head: *const c_void,
    pub second_head: *const c_void,
    pub access: *const Entity,
    pub arguments: u32,
    pub element: i32,
    pub form: u8,
}
impl PartialEq for FunctionOrderKey {
    fn eq(&self, other: &Self) -> bool {
        self.first == other.first
            && self.second == other.second
            && self.first_type == other.first_type
            && self.second_type == other.second_type
            && self.first_head == other.first_head
            && self.second_head == other.second_head
            && self.access == other.access
            && self.arguments == other.arguments
            && self.element == other.element
            && self.form == other.form
    }
}
#[derive(Default)]
pub struct FunctionOrderHash;
impl FunctionOrderHash {
    pub fn hash(&self, key: &FunctionOrderKey) -> usize {
        let mut hash = key.first as usize as u64;
        let identities: [*const c_void; 6] = [
            key.second.cast(),
            key.first_type.cast(),
            key.second_type.cast(),
            key.first_head,
            key.second_head,
            key.access.cast(),
        ];
        for identity in identities {
            hash = (hash ^ identity as usize as u64).wrapping_mul(0x9e3779b97f4a7c15);
        }
        (hash
            ^ ((key.arguments as u64) << 32)
            ^ ((key.element as u32 as u64) << 8)
            ^ key.form as u64) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChainKey {
    pub cls: *const ClassEntity,
    pub function: *const FunctionEntity,
    pub vbase: *const ClassEntity,
}
impl PartialEq for ChainKey {
    fn eq(&self, other: &Self) -> bool {
        self.cls == other.cls && self.function == other.function && self.vbase == other.vbase
    }
}
#[derive(Default)]
pub struct ChainHash;
impl ChainHash {
    pub fn hash(&self, key: &ChainKey) -> usize {
        (key.cls as usize).wrapping_mul(0x9E3779B97F4A7C15u64 as usize)
            ^ key.function as usize
            ^ (key.vbase as usize).wrapping_mul(31)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualBaseKey {
    pub cls: *const ClassEntity,
    pub base: *const ClassEntity,
}
impl PartialEq for VirtualBaseKey {
    fn eq(&self, other: &Self) -> bool {
        self.cls == other.cls && self.base == other.base
    }
}
#[derive(Default)]
pub struct VirtualBaseHash;
impl VirtualBaseHash {
    pub fn hash(&self, key: &VirtualBaseKey) -> usize {
        (key.cls as usize).wrapping_mul(0x9E3779B97F4A7C15u64 as usize)
            ^ (key.base as usize).wrapping_mul(31)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalNumberKey {
    pub function: *const FunctionEntity,
    pub key: *const c_void,
}
impl PartialEq for LocalNumberKey {
    fn eq(&self, other: &Self) -> bool {
        self.function == other.function && self.key == other.key
    }
}
#[derive(Default)]
pub struct LocalNumberHash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClosureContextKey {
    pub context: *const Entity,
    pub default_argument: u32,
    pub signature: *const c_void,
}
impl PartialEq for ClosureContextKey {
    fn eq(&self, other: &Self) -> bool {
        self.context == other.context
            && self.default_argument == other.default_argument
            && self.signature == other.signature
    }
}
#[derive(Default)]
pub struct ClosureContextHash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationKey<'a> {
    pub primary: *const Entity,
    pub arguments: KeySlice<'a, Option<&'a Type>>,
}
impl PartialEq for SpecializationKey<'_> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.equiv(other)
    }
}
impl FlatMapEquiv<SpecializationKey<'_>> for SpecializationKey<'_> {
    #[inline(always)]
    fn equiv(&self, other: &SpecializationKey<'_>) -> bool {
        if self.primary != other.primary {
            return false;
        }
        let a = self.arguments.as_slice();
        let b = other.arguments.as_slice();
        if a.len() != b.len() {
            return false;
        }
        for (&x, &y) in a.iter().zip(b.iter()) {
            let xp = x.map_or(std::ptr::null(), std::ptr::from_ref);
            let yp = y.map_or(std::ptr::null(), std::ptr::from_ref);
            if xp != yp {
                return false;
            }
        }
        true
    }
}
#[derive(Default)]
pub struct SpecializationHash;
impl SpecializationHash {
    #[inline(always)]
    pub fn hash(&self, key: &SpecializationKey<'_>) -> usize {
        let mut hash = (key.primary as usize).wrapping_mul(0x9E3779B97F4A7C15u64 as usize);
        for &arg in key.arguments.as_slice() {
            let addr = arg.map_or(0usize, |t| std::ptr::from_ref(t).addr());
            hash = (hash ^ addr).wrapping_mul(0x100000001B3u64 as usize);
        }
        hash
    }
}
impl FlatMapHash<SpecializationKey<'_>> for SpecializationHash {
    #[inline(always)]
    fn hash(&self, key: &SpecializationKey<'_>) -> u64 {
        SpecializationHash::hash(self, key) as u64
    }
}

// Each source aggregate has no member initializers. Default-initialization
// therefore writes nothing; value-initialization remains the caller's demand.
macro_rules! key_default {
    ($($key:ty),* $(,)?) => {$(
        impl CppDefault for $key {
            fn cpp_default() -> MaybeUninit<Self> {
                MaybeUninit::uninit()
            }
        }
    )*};
}
key_default!(
    PlaceholderKey,
    SubstitutionKey<'_>,
    DefaultKey,
    EntityPair,
    FunctionOrderKey,
    ChainKey,
    VirtualBaseKey,
    LocalNumberKey,
    ClosureContextKey,
    SpecializationKey<'_>,
);
