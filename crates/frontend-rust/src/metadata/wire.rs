//! The artifact's wire primitives: little-endian integers and
//! length-prefixed strings, written to a growing buffer and read back
//! with bounds checks.

/// A malformed artifact: framing that runs past its end or holds an
/// invalid value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Malformed(pub &'static str);

pub type WResult<T> = Result<T, Malformed>;

/// Truncated framing.
pub const TRUNCATED: Malformed = Malformed("truncated metadata");

/// An artifact under construction.
#[derive(Default)]
pub struct Writer {
    pub buf: Vec<u8>,
}

/// The fixed-width writers are `#[inline]`: the encoder's hot loops call
/// them across codegen units (an out-of-line `u32` cost the core artifact
/// about 50M instructions).
impl Writer {
    #[inline]
    pub fn u8(&mut self, value: u8) {
        self.buf.push(value);
    }

    #[inline]
    pub fn u16(&mut self, value: u16) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    #[inline]
    pub fn u32(&mut self, value: u32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    #[inline]
    pub fn u64(&mut self, value: u64) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    /// Unsigned LEB128 `u32` with an inline 1-byte fast path for `< 128`.
    #[inline(always)]
    pub fn vu32(&mut self, value: u32) {
        if value < 0x80 {
            self.buf.push(value as u8);
            return;
        }
        self.vu32_slow(value);
    }

    #[inline]
    fn vu32_slow(&mut self, mut value: u32) {
        let mut tmp = [0u8; 5];
        let mut i = 0;
        while value >= 0x80 {
            tmp[i] = (value as u8) | 0x80;
            value >>= 7;
            i += 1;
        }
        tmp[i] = value as u8;
        self.buf.extend_from_slice(&tmp[..=i]);
    }

    /// Optional/sentinel `u32` where `u32::MAX` (`NONE`/`NO_DEF`) encodes as `0` (1 byte).
    #[inline(always)]
    pub fn vu32_opt(&mut self, value: u32) {
        self.vu32(value.wrapping_add(1));
    }

    /// Raw region word: rotates bit 31 (bound-region flag) into bit 0 so both
    /// `'static` (`0`) and `bound(0, 0..63)` encode in 1 byte.
    #[inline(always)]
    pub fn vregion(&mut self, raw: u32) {
        self.vu32(raw.rotate_left(1));
    }

    /// Unsigned LEB128 `u64` with an inline 1-byte fast path for `< 128`.
    #[inline(always)]
    pub fn vu64(&mut self, value: u64) {
        if value < 0x80 {
            self.buf.push(value as u8);
            return;
        }
        self.vu64_slow(value);
    }

    #[inline]
    fn vu64_slow(&mut self, mut value: u64) {
        let mut tmp = [0u8; 10];
        let mut i = 0;
        while value >= 0x80 {
            tmp[i] = (value as u8) | 0x80;
            value >>= 7;
            i += 1;
        }
        tmp[i] = value as u8;
        self.buf.extend_from_slice(&tmp[..=i]);
    }

    /// Width-tagged 128-bit value: `0` -> 1 byte, `u8` -> 2, `u16` -> 3,
    /// `u32` -> 5, `u64` -> 9, `u128` -> 17.
    #[inline]
    pub fn vbits(&mut self, value: u128) {
        if value == 0 {
            self.u8(0);
        } else if value <= u128::from(u8::MAX) {
            self.u8(1);
            self.u8(value as u8);
        } else if value <= u128::from(u16::MAX) {
            self.u8(2);
            self.u16(value as u16);
        } else if value <= u128::from(u32::MAX) {
            self.u8(3);
            self.u32(value as u32);
        } else if value <= u128::from(u64::MAX) {
            self.u8(4);
            self.u64(value as u64);
        } else {
            self.u8(5);
            self.buf.extend_from_slice(&value.to_le_bytes());
        }
    }

    /// A varint-length-prefixed byte string.
    #[inline]
    pub fn vbytes(&mut self, bytes: &[u8]) {
        self.vu32(bytes.len() as u32);
        self.buf.extend_from_slice(bytes);
    }

    /// A length-prefixed byte string.
    pub fn bytes(&mut self, bytes: &[u8]) {
        self.u32(bytes.len() as u32);
        self.buf.extend_from_slice(bytes);
    }

    pub fn str(&mut self, text: &str) {
        self.bytes(text.as_bytes());
    }

    /// How many bytes are written.
    pub fn position(&self) -> u32 {
        self.buf.len() as u32
    }
}

/// A bounds-checked cursor over an artifact's unread bytes.
#[derive(Clone, Copy)]
pub struct Reader<'a> {
    rest: &'a [u8],
    total: usize,
}

impl<'a> Reader<'a> {
    #[inline]
    pub fn new(bytes: &'a [u8], at: usize) -> Reader<'a> {
        Reader {
            rest: bytes.get(at..).unwrap_or(&[]),
            total: bytes.len(),
        }
    }

    #[inline]
    pub fn pos(&self) -> usize {
        self.total - self.rest.len()
    }

    #[inline]
    pub fn advance_to(&mut self, pos: usize) -> WResult<()> {
        let cur = self.pos();
        let delta = pos.checked_sub(cur).ok_or(TRUNCATED)?;
        self.take(delta)?;
        Ok(())
    }

    #[inline]
    pub fn take(&mut self, len: usize) -> WResult<&'a [u8]> {
        let (head, rest) = self.rest.split_at_checked(len).ok_or(TRUNCATED)?;
        self.rest = rest;
        Ok(head)
    }

    #[inline]
    pub fn u8(&mut self) -> WResult<u8> {
        let (&b, rest) = self.rest.split_first().ok_or(TRUNCATED)?;
        self.rest = rest;
        Ok(b)
    }

    #[inline]
    pub fn u16(&mut self) -> WResult<u16> {
        let (&b, rest) = self.rest.split_first_chunk::<2>().ok_or(TRUNCATED)?;
        self.rest = rest;
        Ok(u16::from_le_bytes(b))
    }

    #[inline]
    pub fn u32(&mut self) -> WResult<u32> {
        let (&b, rest) = self.rest.split_first_chunk::<4>().ok_or(TRUNCATED)?;
        self.rest = rest;
        Ok(u32::from_le_bytes(b))
    }

    #[inline]
    pub fn u64(&mut self) -> WResult<u64> {
        let (&b, rest) = self.rest.split_first_chunk::<8>().ok_or(TRUNCATED)?;
        self.rest = rest;
        Ok(u64::from_le_bytes(b))
    }

    #[inline(always)]
    pub fn vu32(&mut self) -> WResult<u32> {
        let (&b0, rest) = self.rest.split_first().ok_or(TRUNCATED)?;
        if b0 < 0x80 {
            self.rest = rest;
            return Ok(u32::from(b0));
        }
        let (&b1, rest) = rest.split_first().ok_or(TRUNCATED)?;
        if b1 < 0x80 {
            self.rest = rest;
            return Ok(u32::from(b0 & 0x7f) | (u32::from(b1) << 7));
        }
        self.rest = rest;
        self.vu32_slow(b0, b1)
    }

    #[cold]
    #[inline(never)]
    fn vu32_slow(&mut self, b0: u8, b1: u8) -> WResult<u32> {
        let mut out = u32::from(b0 & 0x7f) | (u32::from(b1 & 0x7f) << 7);
        let mut shift = 14u32;
        loop {
            let (&b, rest) = self.rest.split_first().ok_or(TRUNCATED)?;
            self.rest = rest;
            if shift == 28 && b >= 0x10 {
                return Err(Malformed("overflowing varint u32"));
            }
            out |= u32::from(b & 0x7f) << shift;
            if b < 0x80 {
                return Ok(out);
            }
            shift += 7;
        }
    }

    #[inline(always)]
    pub fn vu32_opt(&mut self) -> WResult<u32> {
        Ok(self.vu32()?.wrapping_sub(1))
    }

    #[inline(always)]
    pub fn vregion(&mut self) -> WResult<u32> {
        Ok(self.vu32()?.rotate_right(1))
    }

    #[inline(always)]
    pub fn vu64(&mut self) -> WResult<u64> {
        let (&b0, rest) = self.rest.split_first().ok_or(TRUNCATED)?;
        if b0 < 0x80 {
            self.rest = rest;
            return Ok(u64::from(b0));
        }
        self.vu64_slow()
    }

    #[inline]
    fn vu64_slow(&mut self) -> WResult<u64> {
        let mut out = 0u64;
        let mut shift = 0u32;
        loop {
            let (&b, rest) = self.rest.split_first().ok_or(TRUNCATED)?;
            self.rest = rest;
            if shift == 63 && b >= 0x02 {
                return Err(Malformed("overflowing varint u64"));
            }
            out |= u64::from(b & 0x7f) << shift;
            if b < 0x80 {
                return Ok(out);
            }
            shift += 7;
        }
    }

    #[inline]
    pub fn vbits(&mut self) -> WResult<u128> {
        match self.u8()? {
            0 => Ok(0),
            1 => Ok(u128::from(self.u8()?)),
            2 => Ok(u128::from(self.u16()?)),
            3 => Ok(u128::from(self.u32()?)),
            4 => Ok(u128::from(self.u64()?)),
            5 => {
                let (&word, rest) = self.rest.split_first_chunk::<16>().ok_or(TRUNCATED)?;
                self.rest = rest;
                Ok(u128::from_le_bytes(word))
            }
            _ => Err(Malformed("invalid metadata scalar width")),
        }
    }

    #[inline]
    pub fn vcount(&mut self, min: usize) -> WResult<u32> {
        let n = self.vu32()?;
        if (n as usize).saturating_mul(min.max(1)) > self.rest.len() {
            return Err(TRUNCATED);
        }
        Ok(n)
    }

    #[inline]
    pub fn vbytes(&mut self) -> WResult<&'a [u8]> {
        let len = self.vu32()? as usize;
        self.take(len)
    }

    /// A count of records each at least `min` bytes long, bounded by the
    /// bytes that remain (a forged count cannot reserve memory).
    #[inline]
    pub fn count(&mut self, min: usize) -> WResult<u32> {
        let n = self.u32()?;
        if (n as usize).saturating_mul(min.max(1)) > self.rest.len() {
            return Err(TRUNCATED);
        }
        Ok(n)
    }

    /// `n` items, each as `read` reads it (`n` checked, [`Self::count`]).
    #[inline]
    pub fn list<T>(
        &mut self,
        n: u32,
        mut read: impl FnMut(&mut Self) -> WResult<T>,
    ) -> WResult<Vec<T>> {
        let mut out = Vec::with_capacity(n as usize);
        for _ in 0..n {
            out.push(read(self)?);
        }
        Ok(out)
    }

    #[inline]
    pub fn bytes(&mut self) -> WResult<&'a [u8]> {
        let len = self.u32()? as usize;
        self.take(len)
    }

    #[inline]
    pub fn str(&mut self) -> WResult<&'a str> {
        std::str::from_utf8(self.bytes()?).map_err(|_| Malformed("invalid metadata string"))
    }

    #[inline]
    pub fn bool(&mut self) -> WResult<bool> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Malformed("invalid metadata flag")),
        }
    }

    /// The bytes not yet read.
    #[inline]
    pub fn rest(&self) -> &'a [u8] {
        self.rest
    }

    #[inline]
    pub fn is_done(&self) -> bool {
        self.rest.is_empty()
    }
}
