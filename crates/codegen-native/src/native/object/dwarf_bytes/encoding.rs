//! Translation of dev/src/native/object/dwarf_bytes.cpp.
use crate::compat::{BadAlloc, vector};
use crate::dwarf_bytes_h::DwarfBytes;
use std::ffi::CStr;

impl DwarfBytes<'_> {
    pub fn size(&self) -> u32 {
        self.bytes_.len() as u32
    }
    pub fn fixed(&mut self, mut value: u64, width: u32) -> Result<(), BadAlloc> {
        for _i in 0..width {
            crate::compat::cpp_try!(vector::push(self.bytes_, value as u8));
            value >>= 8;
        }
        Ok(())
    }
    pub fn uleb(&mut self, mut value: u64) -> Result<(), BadAlloc> {
        loop {
            let byte = (value & 0x7f) as u8;
            value >>= 7;
            crate::compat::cpp_try!(vector::push(
                self.bytes_,
                byte | if value != 0 { 0x80 } else { 0 },
            ));
            if value == 0 {
                break;
            }
        }
        Ok(())
    }
    pub fn sleb(&mut self, mut value: i64) -> Result<(), BadAlloc> {
        loop {
            let byte = (value & 0x7f) as u8;
            value >>= 7;
            let done = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
            crate::compat::cpp_try!(vector::push(
                self.bytes_,
                byte | if done { 0 } else { 0x80 },
            ));
            if done {
                return Ok(());
            }
        }
    }
    pub fn text(&mut self, value: &CStr) -> Result<u32, BadAlloc> {
        let result = self.size();
        // The source pushes each byte and stops after the NUL; the bytes
        // cannot lie in the written vector, which this writer borrows.
        for &byte in value.to_bytes_with_nul() {
            crate::compat::cpp_try!(vector::push(self.bytes_, byte));
        }
        Ok(result)
    }
    pub fn patch32(&mut self, offset: u32, mut value: u32) {
        for i in 0..4u32 {
            self.bytes_[offset.wrapping_add(i) as usize] = value as u8;
            value >>= 8;
        }
    }
}
