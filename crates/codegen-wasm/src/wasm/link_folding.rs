//! Translation of dev/src/wasm/link_folding.cpp.

use super::{wasm_bytes_h::Bytes, wasm_linker_h::Linker, wasm_mir_h::Error};
use crate::compat::{hash_map::UnorderedMap, vector};

impl Linker<'_> {
    pub(super) fn forwarding_body(&self, target: u32) -> Result<Bytes, Error> {
        let reference = self.ordered_functions[target as usize];
        let object = &self.objects[reference.0 as usize];
        let ty = &object.types[object.functions[reference.1 as usize].r#type as usize];
        let mut body = Bytes::default();
        body.byte(0)?; // No additional locals.
        for i in 0..ty.parameters.len() as u32 {
            body.byte(0x20)?; // local.get
            body.unsigned_leb(u64::from(i))?;
        }
        body.byte(0x10)?; // call
        body.unsigned_leb(u64::from(target))?;
        body.byte(0x0b)?; // end
        Ok(body)
    }

    // Compare bodies after archive/COMDAT selection and relocation. Keep
    // table and export identity, and use one candidate per hash.
    pub(super) fn fold_functions(&mut self) -> Result<(), Error> {
        let mut bodies = UnorderedMap::<u64, u32>::new();
        let mut targets = Vec::new();
        vector::resize(&mut targets, self.ordered_functions.len(), 0)?;
        for (i, entry) in targets.iter_mut().enumerate() {
            let i = i as u32;
            *entry = i;
            let reference = self.ordered_functions[i as usize];
            if i < self.imported || self.weak_functions.find_ref(&reference).is_some() {
                continue;
            }
            let function = &self.objects[reference.0 as usize].functions[reference.1 as usize];
            let ty = self.type_indices[reference.0 as usize][function.r#type as usize];
            let body = self.relocated(reference.0, &function.code, false, true)?;
            let mut hash = 14695981039346656037u64 ^ u64::from(ty);
            for &byte in &body.data {
                hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
            }
            let Some(target) = bodies.emplace_or_existing(&hash, i)? else {
                continue;
            };
            let other = self.ordered_functions[target as usize];
            let definition = &self.objects[other.0 as usize].functions[other.1 as usize];
            let identical = if self.type_indices[other.0 as usize][definition.r#type as usize] == ty
            {
                // Keep the forwarding body's allocation live through the last
                // operand of the C++ condition, which can itself allocate.
                let forwarding = self.forwarding_body(target)?;
                if body.data.len() > forwarding.data.len() {
                    let previous = self.relocated(other.0, &definition.code, false, true)?;
                    body.data == previous.data
                } else {
                    false
                }
            } else {
                false
            };
            if identical {
                *entry = target;
            }
        }
        vector::swap(&mut self.folded_functions, &mut targets);
        Ok(())
    }
}
