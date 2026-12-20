use crate::assembler_h::{CodeFixup, FixupKind, fits_i32, fits_operation};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::hash_map::UnorderedMap;
use crate::compat::{BadAlloc, vector};
use crate::executable_file_h::{layout_executable, write_executable_file};
use crate::image_h::{DataFixup, Image, ImageSymbol, RodataPc32Fixup, Section};
use crate::target_h::Target;

fn align_up(value: u64, align: u64) -> u64 {
    value.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1)
}

fn patch(out: &mut [u8], offset: u64, value: u64, bytes: u32) {
    for k in 0..bytes {
        out[offset.wrapping_add(k as u64) as usize] = (value >> (8 * k)) as u8;
    }
}

impl Default for Image {
    fn default() -> Self {
        Self::new()
    }
}

impl Image {
    pub fn new() -> Self {
        Self {
            target: Target::Linux,
            text_: Vec::new(),
            rodata_: Vec::new(),
            data_: Vec::new(),
            bss_size_: 0,
            symbols_: Vec::new(),
            locals_: Vec::new(),
            undefined_: ImageSymbol::default(),
            code_fixups_: Vec::new(),
            data_fixups_: Vec::new(),
            rodata_pc32_fixups_: Vec::new(),
            constants_: UnorderedMap::new(),
            text_address_: 0,
            rodata_address_: 0,
            data_address_: 0,
            bss_address_: 0,
        }
    }

    pub fn add_symbol(&mut self) -> Result<u32, BadAlloc> {
        crate::compat::cpp_try!(vector::push(&mut self.locals_, ImageSymbol::default()));
        Ok(Self::kLocalSymbols.wrapping_add(self.locals_.len().wrapping_sub(1) as u32))
    }

    pub fn define(&mut self, symbol: u32, section: Section, offset: u64) -> Result<(), BadAlloc> {
        let defined = if symbol >= Self::kLocalSymbols {
            &mut self.locals_[symbol.wrapping_sub(Self::kLocalSymbols) as usize]
        } else {
            if symbol as usize >= self.symbols_.len() {
                crate::compat::cpp_try!(vector::resize_default(
                    &mut self.symbols_,
                    symbol.wrapping_add(1) as usize,
                ));
            }
            &mut self.symbols_[symbol as usize]
        };
        defined.section = section;
        defined.offset = offset;
        Ok(())
    }

    pub fn align_code(&mut self, symbol: u32, align: u32, window: u32) {
        let code = if symbol >= Self::kLocalSymbols {
            Some(&mut self.locals_[symbol.wrapping_sub(Self::kLocalSymbols) as usize])
        } else if (symbol as usize) < self.symbols_.len() {
            Some(&mut self.symbols_[symbol as usize])
        } else {
            None
        };
        if let Some(code) = code {
            code.code_align = std::cmp::max(code.code_align, align);
            code.code_window = std::cmp::max(code.code_window, window);
        }
    }

    pub fn reserve(
        &mut self,
        section: Section,
        bytes: u64,
        mut align: u64,
    ) -> Result<u64, BadAlloc> {
        if align == 0 {
            align = 1;
        }
        let buffer = if section == Section::Text {
            Some(&mut self.text_)
        } else if section == Section::Rodata {
            Some(&mut self.rodata_)
        } else if section == Section::Data {
            Some(&mut self.data_)
        } else {
            None
        };
        let Some(buffer) = buffer else {
            self.bss_size_ = align_up(self.bss_size_, align);
            let offset = self.bss_size_;
            self.bss_size_ = self.bss_size_.wrapping_add(bytes);
            return Ok(offset);
        };
        let offset = align_up(buffer.len() as u64, align);
        crate::compat::cpp_try!(vector::resize(
            buffer,
            offset.wrapping_add(bytes) as usize,
            if section == Section::Text { 0xcc } else { 0 },
        ));
        Ok(offset)
    }

    // The source pointer/count becomes a bounded borrowed byte range; no input
    // reference escapes. Retain the source's separate uint32_t size argument.
    pub fn constant(&mut self, bytes: &[u8], size: u32, align: u32) -> Result<u32, StringError> {
        let bytes = &bytes[..size as usize];
        let mut key = crate::compat::cpp_try!(ByteString::from_bytes(bytes));
        crate::compat::cpp_try!(key.push_back(align as u8));
        if let Some(found) = self.constants_.find(key.as_bytes()) {
            return Ok(found);
        }
        let offset =
            crate::compat::cpp_try!(self.reserve(Section::Rodata, size as u64, align as u64,));
        self.rodata_[offset as usize..offset as usize + bytes.len()].copy_from_slice(bytes);
        let symbol = crate::compat::cpp_try!(self.add_symbol());
        crate::compat::cpp_try!(self.define(symbol, Section::Rodata, offset));
        // For this proven-missing key, the existing map's node/key/rehash
        // construction has the same failure boundaries as operator[](key).
        // The source's default u32 then assignment cannot throw or be observed.
        crate::compat::cpp_try!(self.constants_.emplace(key.as_bytes(), symbol));
        Ok(symbol)
    }

    pub fn add_code_fixups(&mut self, fixups: &[CodeFixup], base: u64) -> Result<(), BadAlloc> {
        for fixup_entry in fixups.iter() {
            let mut fixup = *fixup_entry;
            fixup.offset = fixup.offset.wrapping_add(base as u32);
            crate::compat::cpp_try!(vector::push(&mut self.code_fixups_, fixup));
        }
        Ok(())
    }

    pub fn add_data_fixup(
        &mut self,
        section: Section,
        offset: u64,
        target: u32,
        addend: i64,
    ) -> Result<(), BadAlloc> {
        let fixup = DataFixup {
            section,
            offset,
            target,
            addend,
        };
        vector::push(&mut self.data_fixups_, fixup)
    }

    pub fn add_rodata_pc32_fixup(&mut self, fixup: RodataPc32Fixup) -> Result<(), BadAlloc> {
        vector::push(&mut self.rodata_pc32_fixups_, fixup)
    }

    fn address_of(&self, symbol: u32) -> u64 {
        let s = self.symbol(symbol);
        match s.section {
            Section::Text => self.text_address_.wrapping_add(s.offset),
            Section::Rodata => self.rodata_address_.wrapping_add(s.offset),
            Section::Data => self.data_address_.wrapping_add(s.offset),
            Section::Bss => self.bss_address_.wrapping_add(s.offset),
            _ => 0,
        }
    }

    pub fn write_executable(
        &mut self,
        path: &ByteString,
        entry: u32,
        error: &mut ByteString,
        undefined: &mut u32,
    ) -> Result<bool, StringError> {
        let mut text_alignment = 32;
        for symbol in &self.symbols_ {
            text_alignment = std::cmp::max(
                text_alignment,
                std::cmp::max(symbol.code_align, symbol.code_window),
            );
        }
        for symbol in &self.locals_ {
            text_alignment = std::cmp::max(
                text_alignment,
                std::cmp::max(symbol.code_align, symbol.code_window),
            );
        }
        let layout = layout_executable(
            (
                self.text_.len() as u64,
                self.rodata_.len() as u64,
                self.data_.len() as u64,
                self.bss_size_,
            ),
            (text_alignment as u64, 1, 1, 64),
            self.target,
        );
        self.text_address_ = layout.text_address;
        self.rodata_address_ = layout.rodata_address;
        self.data_address_ = layout.data_address;
        self.bss_address_ = layout.bss_address;
        for i in 0..self.code_fixups_.len() {
            let fixup = &self.code_fixups_[i];
            if fixup.kind != FixupKind::Address && fixup.kind != FixupKind::SignedAddress {
                crate::compat::cpp_try!(
                    error.assign(b"a GOT or thread-pointer reference in a native image")
                );
                return Ok(false);
            }
            if self.symbol(fixup.target).section == Section::Undefined {
                crate::compat::cpp_try!(error.assign(b"undefined native symbol"));
                *undefined = fixup.target;
                return Ok(false);
            }
            let target = self
                .address_of(fixup.target)
                .wrapping_add(fixup.addend as u64);
            if fixup.absolute {
                let fits = if fixup.kind == FixupKind::SignedAddress {
                    fits_i32(target as i64)
                } else if fixup.end == 8 {
                    true
                } else if fixup.end == 4 {
                    target <= u32::MAX as u64
                } else {
                    fits_operation(target as i64, fixup.end as u32)
                };
                if !fits {
                    crate::compat::cpp_try!(
                        error.assign(b"absolute assembly reference out of range")
                    );
                    return Ok(false);
                }
                patch(
                    &mut self.text_,
                    fixup.offset as u64,
                    target,
                    fixup.end as u32,
                );
                continue;
            }
            let value = (target as i64).wrapping_sub(
                self.text_address_
                    .wrapping_add(fixup.offset as u64)
                    .wrapping_add(fixup.end as u64) as i64,
            );
            if value < i32::MIN as i64 || value > i32::MAX as i64 {
                crate::compat::cpp_try!(error.assign(b"PC-relative reference out of range"));
                return Ok(false);
            }
            patch(&mut self.text_, fixup.offset as u64, value as u64, 4);
        }
        for i in 0..self.data_fixups_.len() {
            let fixup = &self.data_fixups_[i];
            if self.symbol(fixup.target).section == Section::Undefined {
                crate::compat::cpp_try!(error.assign(b"undefined native symbol"));
                *undefined = fixup.target;
                return Ok(false);
            }
            let value = self
                .address_of(fixup.target)
                .wrapping_add(fixup.addend as u64);
            patch(
                if fixup.section == Section::Rodata {
                    &mut self.rodata_
                } else {
                    &mut self.data_
                },
                fixup.offset,
                value,
                8,
            );
        }
        write_executable_file(
            path,
            &layout,
            (&self.text_, &self.rodata_, &self.data_, self.bss_size_),
            self.address_of(entry),
            error,
        )
    }
}
