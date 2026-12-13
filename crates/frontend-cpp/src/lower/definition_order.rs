//! Translation of dev/src/lower/definition_order.cpp.
#![forbid(unsafe_code)]
use super::entity_records_h::ClassEntity;
use super::function_records_h::{CopyKind, FunctionEntity};
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::lowir_name_table_h::NameId;
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::*;
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::{BadAlloc, byte_string::ByteString, node::Must as _, sort::sort, vector};
use std::ptr;

fn EntryRank(variant: EntryVariant) -> u8 {
    match variant {
        EntryVariant::Base => 0,
        EntryVariant::Deleting => 1,
        EntryVariant::Complete => 2,
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Placed {
    identity: u32,
    kind: u8,
    rank: u8,
    offset: i64,
    vcall: i64,
    position: u32,
    symbol: SymbolId,
}
impl Placed {
    fn same_family(&self, other: &Self) -> bool {
        self.identity == other.identity
            && self.kind == other.kind
            && self.offset == other.offset
            && self.vcall == other.vcall
    }
    fn less(&self, other: &Self) -> bool {
        if self.identity != other.identity {
            return self.identity < other.identity;
        }
        if self.kind != other.kind {
            return self.kind < other.kind;
        }
        if self.offset != other.offset {
            return self.offset < other.offset;
        }
        if self.vcall != other.vcall {
            return self.vcall < other.vcall;
        }
        self.position < other.position
    }
}
fn ByRank(a: &Placed, b: &Placed) -> bool {
    if a.rank != b.rank {
        a.rank < b.rank
    } else {
        a.position < b.position
    }
}
/// Naming and locality remain in the lowering/ABI owner. The policy asks
/// for them only on the matching source branches and after cache misses.
pub(super) struct FamilyNames<ClassLocality, ClassObject, FunctionLocal, FunctionObject> {
    pub class_locality: ClassLocality,
    pub class_object: ClassObject,
    pub function_local: FunctionLocal,
    pub function_object: FunctionObject,
}

impl ProgramLowering<'_> {
    #[inline(never)]
    pub(super) fn note_family_members<'u>(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
        symbol: SymbolId,
        base_object: NameId,
        names: FamilyNames<
            impl FnOnce(&'u ClassEntity) -> Result<Locality, BadAlloc>,
            impl FnOnce(&'u ClassEntity) -> Result<ByteString, SymbolFailure>,
            impl FnOnce() -> Result<bool, BadAlloc>,
            impl FnOnce() -> Result<ByteString, SymbolFailure>,
        >,
    ) -> Result<(), SymbolFailure> {
        if self.object_mode_.get() {
            return Ok(());
        }
        let copy = function.copy_kind.get();

        let entries = function.constructor.get() || function.destructor.get();
        let assignment = copy == CopyKind::CopyAssignment || copy == CopyKind::MoveAssignment;
        if !entries && !assignment {
            return Ok(());
        }
        if copy != CopyKind::None {
            let r#move = copy == CopyKind::MoveConstructor || copy == CopyKind::MoveAssignment;
            let class = function
                .base
                .owner
                .get()
                .must()
                .entity
                .get_as::<ClassEntity>()
                .must();
            let identity = crate::compat::cpp_try!(self.class_identity(
                class,
                names.class_locality,
                names.class_object
            ));
            crate::compat::cpp_try!(self.family_members_.push(FamilyMember {
                symbol,
                identity,
                kind: if assignment {
                    FamilyKind::AssignmentForm
                } else {
                    FamilyKind::ConstructorForm
                },
                rank: u8::from(r#move),
                offset: 0,
                vcall: 0,
            }));
        }
        if entries {
            let identity = crate::compat::cpp_try!(self.function_identity(
                ptr::from_ref(function),
                variant,
                symbol,
                base_object,
                names.function_local,
                names.function_object,
            ));
            crate::compat::cpp_try!(self.family_members_.push(FamilyMember {
                symbol,
                identity,
                kind: FamilyKind::Entries,
                rank: EntryRank(variant),
                offset: 0,
                vcall: 0,
            }));
        }
        Ok(())
    }

    pub(super) fn note_thunk_family(
        &self,
        thunk: &Thunk<'_>,
        destructor: impl FnOnce() -> bool,
        local: impl FnOnce() -> Result<bool, BadAlloc>,
        object: impl FnOnce() -> Result<ByteString, SymbolFailure>,
    ) -> Result<(), SymbolFailure> {
        if self.object_mode_.get() || !destructor() {
            return Ok(());
        }
        let identity = crate::compat::cpp_try!(self.function_identity(
            ptr::from_ref(thunk.function),
            thunk.variant,
            kNoId,
            0,
            local,
            object,
        ));
        crate::compat::cpp_try!(self.family_members_.push(FamilyMember {
            symbol: thunk.symbol,
            identity,
            kind: FamilyKind::Entries,
            rank: EntryRank(thunk.variant),
            offset: thunk.adjustment.offset,
            vcall: thunk.adjustment.vcall,
        }));
        Ok(())
    }

    fn function_identity(
        &self,
        function: *const FunctionEntity,
        variant: EntryVariant,
        symbol: SymbolId,
        mut base_object: NameId,
        local: impl FnOnce() -> Result<bool, BadAlloc>,
        object: impl FnOnce() -> Result<ByteString, SymbolFailure>,
    ) -> Result<u32, SymbolFailure> {
        let known = self.identities_.find(function.cast());
        if known != PointerMap::kMissing {
            return Ok(known);
        }

        let identity = if crate::compat::cpp_try!(local()) {
            let old = self.local_identities_.get();
            self.local_identities_.set(old.wrapping_add(1));
            kLocalIdentity.wrapping_add(old)
        } else {
            if base_object == 0 && variant == EntryVariant::Base && symbol != kNoId {
                base_object = self.symbol_objects_.at(symbol as usize);
            }
            if base_object == 0 {
                let base = self.base_symbols_.find(function.cast());
                if base != PointerMap::kMissing {
                    base_object = self.symbol_objects_.at(base as usize);
                }
            }
            if base_object == 0 {
                let object = crate::compat::cpp_try!(object());
                base_object = crate::compat::cpp_try!(self.intern_bytes(object.as_bytes()));
            }
            base_object
        };
        crate::compat::cpp_try!(self.identities_.set(function.cast(), identity));
        Ok(identity)
    }

    fn class_identity<'u>(
        &self,
        entity: &'u ClassEntity,
        locality: impl FnOnce(&'u ClassEntity) -> Result<Locality, BadAlloc>,
        object: impl FnOnce(&'u ClassEntity) -> Result<ByteString, SymbolFailure>,
    ) -> Result<u32, SymbolFailure> {
        let identity_key = ptr::from_ref(entity).cast();
        let known = self.identities_.find(identity_key);
        if known != PointerMap::kMissing {
            return Ok(known);
        }

        let identity = if crate::compat::cpp_try!(locality(entity)) != Locality::External {
            let old = self.local_identities_.get();
            self.local_identities_.set(old.wrapping_add(1));
            kLocalIdentity.wrapping_add(old)
        } else {
            let object = crate::compat::cpp_try!(object(entity));
            crate::compat::cpp_try!(self.intern_bytes(object.as_bytes()))
        };
        crate::compat::cpp_try!(self.identities_.set(identity_key, identity));
        Ok(identity)
    }

    #[inline(never)]
    pub fn order_special_member_families(
        &self,
        definitions: &mut [SymbolId],
    ) -> Result<(), BadAlloc> {
        if self.family_members_.is_empty() {
            return Ok(());
        }
        let kAbsent = 0xffffffffu32;
        let mut position = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut position,
            self.program_.symbols_len(),
            kAbsent,
        ));
        let mut i = 0u32;
        while (i as usize) < definitions.len() {
            if position[definitions[i as usize] as usize] == kAbsent {
                position[definitions[i as usize] as usize] = i;
            }
            i = i.wrapping_add(1);
        }
        let mut placed = Vec::new();
        let mut slots = Vec::new();
        for pass in 0..2 {
            placed.clear();
            for index in 0..self.family_members_.len() {
                let member = self.family_members_.at(index);
                if (member.kind == FamilyKind::Entries) != (pass == 1)
                    || member.symbol as usize >= position.len()
                    || position[member.symbol as usize] == kAbsent
                {
                    continue;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut placed,
                    Placed {
                        identity: member.identity,
                        kind: member.kind as u8,
                        rank: member.rank,
                        offset: member.offset,
                        vcall: member.vcall,
                        position: position[member.symbol as usize],
                        symbol: member.symbol,
                    },
                ));
            }
            sort(&mut placed, |a, b| a.less(&b));
            let mut first = 0;
            while first < placed.len() {
                let mut last = first + 1;
                let mut ordered = true;
                while last < placed.len() && placed[last].same_family(&placed[first]) {
                    ordered = ordered && placed[last - 1].rank <= placed[last].rank;
                    last += 1;
                }
                if !ordered {
                    slots.clear();
                    for item in &placed[first..last] {
                        crate::compat::cpp_try!(vector::push(&mut slots, item.position,));
                    }
                    sort(&mut placed[first..last], |a, b| ByRank(&a, &b));
                    for i in first..last {
                        definitions[slots[i - first] as usize] = placed[i].symbol;
                        position[placed[i].symbol as usize] = slots[i - first];
                    }
                }
                first = last;
            }
        }
        self.family_members_.clear();
        Ok(())
    }
}
