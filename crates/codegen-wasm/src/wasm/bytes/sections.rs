//! Translation of dev/src/wasm/bytes.cpp.

use super::{
    utf8_h::{DecodeUtf8, Utf8DecodeStatus},
    wasm_bytes_h::Bytes,
    wasm_mir_h::{Error, WasmError},
};
use crate::compat::{BadAlloc, vector};

pub fn validate_name(data: &[u8]) -> Result<(), Error> {
    let mut offset = 0;
    while offset < data.len() {
        if data[offset] < 0x80 {
            offset += 1;
            continue;
        }
        let decoded = DecodeUtf8(&data[offset..], data.len() - offset);
        if decoded.status != Utf8DecodeStatus::Ok {
            return Err(WasmError::from_literal(b"invalid UTF-8 in Wasm name")?.into());
        }
        offset += decoded.length as usize;
    }
    Ok(())
}

impl Bytes {
    pub fn unsigned_leb(&mut self, mut value: u64) -> Result<(), BadAlloc> {
        loop {
            let part = (value & 0x7f) as u8;
            value >>= 7;
            self.byte(part | if value != 0 { 0x80 } else { 0 })?;
            if value == 0 {
                break;
            }
        }
        Ok(())
    }

    pub fn signed_leb(&mut self, mut value: i64) -> Result<(), BadAlloc> {
        loop {
            let part = (value & 0x7f) as u8;
            value >>= 7;
            let more = !((value == 0 && (part & 0x40) == 0) || (value == -1 && (part & 0x40) != 0));
            self.byte(part | if more { 0x80 } else { 0 })?;
            if !more {
                break;
            }
        }
        Ok(())
    }

    pub fn fixed(&mut self, value: u64, bytes: u32) -> Result<(), BadAlloc> {
        for i in 0..bytes {
            self.byte((value >> (8 * i)) as u8)?;
        }
        Ok(())
    }

    pub fn string(&mut self, text: &[u8]) -> Result<(), Error> {
        validate_name(text)?;
        self.unsigned_leb(text.len() as u64)?;
        vector::insert_copy(&mut self.data, text)?;
        Ok(())
    }

    pub fn append(&mut self, other: &Bytes) -> Result<(), Error> {
        if other.data.len() > u32::MAX as usize
            || self.data.len() > u32::MAX as usize - other.data.len()
        {
            return Err(
                WasmError::from_literal(b"Wasm section exceeds its 32-bit size limit")?.into(),
            );
        }
        vector::insert_copy(&mut self.data, &other.data)?;
        Ok(())
    }

    pub fn section(&mut self, id: u8, contents: &Bytes) -> Result<(), Error> {
        if contents.data.len() > u32::MAX as usize {
            return Err(
                WasmError::from_literal(b"Wasm section exceeds its 32-bit size limit")?.into(),
            );
        }
        self.byte(id)?;
        self.unsigned_leb(contents.data.len() as u64)?;
        self.append(contents)
    }
}
