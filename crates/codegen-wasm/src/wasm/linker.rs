//! Translation of dev/src/wasm/linker.h.

use super::{
    backend_options_h::Options,
    wasm_module_h::Signature,
    wasm_object_h::{Object, ObjectSymbol},
};
use crate::compat::{bit_vector::BitVector, byte_string::ByteString, ordered_map::OrderedMap};

pub(super) type ObjectRef = (u32, u32);
pub(super) const kAbsent: u32 = u32::MAX;

pub(super) struct Linker<'a> {
    pub(super) heap_base: u32,
    pub(super) data_base: u32,
    pub(super) stack_top: u32,
    pub(super) needs_ctors: bool,
    pub(super) ctor_index: u32,
    pub(super) imported_tags: u32,
    pub(super) imported: u32,
    pub(super) type_indices: Vec<Vec<u32>>,
    pub(super) types: Vec<Signature>,
    pub(super) initializers: Vec<(u32, ObjectRef)>,
    pub(super) imported_globals: Vec<ObjectRef>,
    pub(super) ordered_globals: Vec<ObjectRef>,
    pub(super) folded_functions: Vec<u32>,
    pub(super) ordered_tags: Vec<ObjectRef>,
    pub(super) ordered_data: Vec<ObjectRef>,
    pub(super) ordered_functions: Vec<ObjectRef>,
    pub(super) data_exports: OrderedMap<ByteString, (u32, u32)>,
    pub(super) named_sections: OrderedMap<ByteString, (u32, u32)>,
    pub(super) address_globals: OrderedMap<ObjectRef, u32>,
    pub(super) globals: OrderedMap<ObjectRef, u32>,
    pub(super) tags: OrderedMap<ObjectRef, u32>,
    pub(super) data: OrderedMap<ObjectRef, u32>,
    pub(super) functions: OrderedMap<ObjectRef, u32>,
    pub(super) weak_functions: OrderedMap<ObjectRef, ()>,
    pub(super) discarded_globals: OrderedMap<ObjectRef, ()>,
    pub(super) discarded_tags: OrderedMap<ObjectRef, ()>,
    pub(super) discarded_data: OrderedMap<ObjectRef, ()>,
    pub(super) discarded_functions: OrderedMap<ObjectRef, ()>,
    pub(super) roots: Vec<ObjectRef>,
    pub(super) next_pending: usize,
    pub(super) pending_objects: Vec<u32>,
    pub(super) typed_function_uses: Vec<Vec<u8>>,
    pub(super) active: BitVector,
    pub(super) groups: OrderedMap<ByteString, ()>,
    pub(super) archive_index: OrderedMap<ByteString, ObjectRef>,
    pub(super) definitions: OrderedMap<ByteString, ObjectRef>,
    pub(super) options: &'a Options<'a>,
    pub(super) objects: &'a [Object],
}

impl<'a> Linker<'a> {
    pub(super) fn new(objects: &'a [Object], options: &'a Options<'a>) -> Self {
        Self {
            objects,
            options,
            definitions: OrderedMap::new(),
            archive_index: OrderedMap::new(),
            groups: OrderedMap::new(),
            active: BitVector::new(),
            typed_function_uses: Vec::new(),
            pending_objects: Vec::new(),
            next_pending: 0,
            roots: Vec::new(),
            discarded_functions: OrderedMap::new(),
            discarded_data: OrderedMap::new(),
            discarded_tags: OrderedMap::new(),
            discarded_globals: OrderedMap::new(),
            weak_functions: OrderedMap::new(),
            functions: OrderedMap::new(),
            data: OrderedMap::new(),
            tags: OrderedMap::new(),
            globals: OrderedMap::new(),
            address_globals: OrderedMap::new(),
            named_sections: OrderedMap::new(),
            data_exports: OrderedMap::new(),
            ordered_functions: Vec::new(),
            ordered_data: Vec::new(),
            ordered_tags: Vec::new(),
            folded_functions: Vec::new(),
            ordered_globals: Vec::new(),
            imported_globals: Vec::new(),
            initializers: Vec::new(),
            types: Vec::new(),
            type_indices: Vec::new(),
            imported: 0,
            imported_tags: 0,
            ctor_index: kAbsent,
            needs_ctors: false,
            stack_top: 0,
            data_base: 0,
            heap_base: 0,
        }
    }

    pub(super) fn symbol(&self, reference: ObjectRef) -> &'a ObjectSymbol {
        &self.objects[reference.0 as usize].symbols[reference.1 as usize]
    }
}
