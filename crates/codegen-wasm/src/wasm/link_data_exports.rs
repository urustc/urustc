//! Translation of dev/src/wasm/link_data_exports.cpp.

use super::{
    wasm_linker_h::{Linker, ObjectRef, kAbsent},
    wasm_mir_h::{Error, WasmError},
};
use crate::compat::{algorithm::stable_partition, byte_string::ByteString, vector};

impl Linker<'_> {
    pub(super) fn request_section_boundary(&mut self, name: &[u8]) -> Result<bool, Error> {
        let start = name.starts_with(b"__start_");
        if !start && !name.starts_with(b"__stop_") {
            return Ok(false);
        }
        let section = ByteString::from_bytes(&name[if start { 8 } else { 7 }..])?;
        if section.is_empty() {
            return Ok(false);
        }
        if self.named_sections.find_ref(&section).is_some() {
            return Ok(true);
        }
        let mut found = false;
        for (object, source) in self.objects.iter().enumerate() {
            if self.active.get(object) {
                for (index, data) in source.data.iter().enumerate() {
                    let reference = (object as u32, index as u32);
                    if data.name == section && self.discarded_data.find_ref(&reference).is_none() {
                        found = true;
                        if self.data.emplace_with(reference, || Ok::<_, Error>(0))? {
                            vector::push(&mut self.ordered_data, reference)?;
                        }
                    }
                }
            }
        }
        if found {
            self.named_sections.emplace_copy(&section, || {
                Ok::<_, Error>((
                    ByteString::from_bytes(section.as_bytes())?,
                    (kAbsent, kAbsent),
                ))
            })?;
        }
        Ok(found)
    }

    pub(super) fn group_named_sections(&mut self) {
        let mut end = self.ordered_data.len();
        self.named_sections
            .try_for_each_key(|section| {
                end = stable_partition(&mut self.ordered_data[..end], |&reference| {
                    &self.objects[reference.0 as usize].data[reference.1 as usize].name != section
                });
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
    }

    pub(super) fn prepare_data_exports(&mut self) -> Result<(), Error> {
        let add = |this: &mut Self, name: &[u8], reference: ObjectRef| -> Result<(), Error> {
            let address = if reference.0 == kAbsent {
                match this.synthetic_data(name)? {
                    Some(address) => address,
                    None => {
                        return Err(WasmError::new(&ByteString::concat(
                            b"unresolved Wasm data export: ",
                            name,
                        )?)?
                        .into());
                    }
                }
            } else {
                if this.symbol(reference).kind != 1 {
                    return Ok(());
                }
                this.symbol_value(reference)?
            };
            this.data_exports.emplace_copy(name, || {
                Ok::<_, Error>((ByteString::from_bytes(name)?, (0, address)))
            })?;
            Ok(())
        };
        for name in &self.options.exports {
            let reference = self.definitions.find(name).unwrap_or((kAbsent, kAbsent));
            add(self, name.as_bytes(), reference)?;
        }
        for (object, source) in self.objects.iter().enumerate() {
            if self.active.get(object) {
                for (index, source) in source.symbols.iter().enumerate() {
                    if source.kind == 1 && (source.flags & 0x20) != 0 {
                        add(self, source.name.as_bytes(), (object as u32, index as u32))?;
                    }
                }
            }
        }
        let base = self.imported_globals.len() as u64 + 3 + self.address_globals.len() as u64;
        if base + self.data_exports.len() as u64 > u64::from(u32::MAX) {
            return Err(WasmError::from_literal(b"too many Wasm data export globals")?.into());
        }
        let mut index = base as u32;
        self.data_exports.for_each_value_mut(|entry| {
            entry.0 = index;
            index += 1;
        });
        Ok(())
    }
}
