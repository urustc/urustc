//! Translation of dev/src/wasm/object_cursor.h.

use super::{
    wasm_bytes_h::{Bytes, validate_name},
    wasm_mir_h::{Error, WasmError},
};
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

pub struct Cursor<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    pub fn from_bytes(bytes: &'a Bytes) -> Self {
        Self::new(&bytes.data)
    }

    #[inline(always)]
    pub fn byte(&mut self) -> Result<u8, Error> {
        if self.position == self.data.len() {
            return Err(WasmError::from_literal(b"truncated Wasm object")?.into());
        }
        let byte = self.data[self.position];
        self.position += 1;
        Ok(byte)
    }

    #[inline(always)]
    pub fn u32(&mut self) -> Result<u32, Error> {
        Ok(self.unsigned_leb(32)? as u32)
    }

    #[inline(always)]
    pub fn unsigned_leb(&mut self, bits: u32) -> Result<u64, Error> {
        let mut value = 0u64;
        for shift in (0..bits).step_by(7) {
            let part = self.byte()?;
            let payload = u32::from(part & 0x7f);
            if bits - shift < 7 && payload >= 1u32 << (bits - shift) {
                return Err(WasmError::from_literal(
                    b"Wasm object has an overflowing unsigned LEB",
                )?
                .into());
            }
            value |= u64::from(payload) << shift;
            if (part & 0x80) == 0 {
                return Ok(value);
            }
        }
        Err(WasmError::from_literal(b"Wasm object has an unterminated unsigned LEB")?.into())
    }

    #[inline(always)]
    pub fn signed_leb(&mut self, bits: u32) -> Result<i64, Error> {
        let mut value = 0u64;
        let mut shift = 0;
        for i in 0..bits.div_ceil(7) {
            let part = self.byte()?;
            if i == bits.div_ceil(7) - 1 {
                let significant = bits - i * 7;
                let extra = ((0x7f << significant) & 0x7f) as u8;
                let expected = if (part & (1u8 << (significant - 1))) != 0 {
                    extra
                } else {
                    0
                };
                if (part & extra) != expected {
                    return Err(WasmError::from_literal(
                        b"Wasm object has an overflowing signed LEB",
                    )?
                    .into());
                }
            }
            value |= u64::from(part & 0x7f) << shift;
            shift += 7;
            if (part & 0x80) == 0 {
                if shift < 64 && (part & 0x40) != 0 {
                    value |= !0u64 << shift;
                }
                return Ok(value as i64);
            }
        }
        Err(WasmError::from_literal(b"Wasm object has an unterminated signed LEB")?.into())
    }

    pub fn take(&mut self, bytes: usize) -> Result<Self, Error> {
        if bytes > self.data.len() - self.position {
            return Err(WasmError::from_literal(
                b"Wasm object length exceeds its enclosing section",
            )?
            .into());
        }
        let result = Self::new(&self.data[self.position..self.position + bytes]);
        self.position += bytes;
        Ok(result)
    }

    pub fn string(&mut self) -> Result<ByteString, Error> {
        let bytes = self.u32()?;
        let text = self.take(bytes as usize)?;
        validate_name(text.data)?;
        Ok(ByteString::from_bytes(text.data)?)
    }

    pub fn bytes(&mut self) -> Result<Bytes, BadAlloc> {
        let mut result = Bytes::default();
        vector::assign_copy(&mut result.data, &self.data[self.position..])?;
        self.position = self.data.len();
        Ok(result)
    }

    pub fn consumed(&self, start: u32) -> Result<Bytes, Error> {
        if start as usize > self.position {
            return Err(WasmError::from_literal(b"invalid Wasm byte range")?.into());
        }
        let mut result = Bytes::default();
        vector::assign_copy(&mut result.data, &self.data[start as usize..self.position])?;
        Ok(result)
    }

    pub fn done(&self) -> Result<(), Error> {
        if !self.empty() {
            return Err(WasmError::from_literal(
                b"unexpected trailing data in Wasm object section",
            )?
            .into());
        }
        Ok(())
    }

    pub fn empty(&self) -> bool {
        self.position == self.data.len()
    }

    pub fn position(&self) -> u32 {
        self.position as u32
    }
}
