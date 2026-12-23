//! Chunked text records shared by the inspection views (`--emit-tokens`,
//! `--emit-literals`).
//!
//! Records are formatted into one owned buffer, which is written out in
//! chunks of about [`CHUNK`] bytes, so the output needs no buffering of its
//! own. A run of plain quoted bytes at least a chunk long bypasses the
//! buffer, so output memory stays bounded however long a record is.

use std::io::{self, Write};

/// The size at which the record buffer is written out. A run of plain
/// quoted bytes at least this long bypasses the buffer.
pub const CHUNK: usize = 1 << 16;

/// Why a view stopped before its EOF record.
pub enum EmitError {
    /// A source error (lexical or literal) at a normalized offset, with the
    /// result of writing the records before it.
    Source {
        offset: u32,
        message: &'static str,
        written: io::Result<()>,
    },
    /// Writing the records failed before the view finished.
    Write(io::Error),
}

impl From<io::Error> for EmitError {
    fn from(error: io::Error) -> EmitError {
        EmitError::Write(error)
    }
}

/// The record buffer and its output. Between records the buffer holds less
/// than [`CHUNK`] bytes.
pub struct Records<'out, W: Write> {
    pub(crate) buf: Vec<u8>,
    out: &'out mut W,
}

impl<'out, W: Write> Records<'out, W> {
    pub fn new(out: &'out mut W) -> Self {
        Records {
            // The longest the buffer gets: just under a chunk, a record
            // header, a plain run shorter than a chunk, and an escape or the
            // record end.
            buf: Vec::with_capacity(2 * CHUNK + 128),
            out,
        }
    }

    /// Appends record bytes that need no quoting (labels, separators).
    #[inline]
    pub fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    /// Appends `VALUE` in decimal, without a separator.
    #[inline]
    pub fn push_u32(&mut self, value: u32) {
        push_u64(&mut self.buf, u64::from(value));
    }

    /// Appends ` VALUE` in decimal.
    #[inline]
    pub fn field_u32(&mut self, value: u32) {
        self.buf.push(b' ');
        push_u64(&mut self.buf, u64::from(value));
    }

    /// Appends ` VALUE` in decimal.
    pub fn field_u128(&mut self, value: u128) {
        self.buf.push(b' ');
        push_u128(&mut self.buf, value);
    }

    /// Appends ` 0x` and the low `digits` hex digits of `value`, lowercase
    /// and zero-padded.
    pub fn field_hex(&mut self, value: u128, digits: u32) {
        self.buf.extend_from_slice(b" 0x");
        for shift in (0..digits).rev() {
            self.buf.push(HEX[((value >> (4 * shift)) & 0xF) as usize]);
        }
    }

    /// Appends ` "BYTES"` with the record escapes.
    pub fn field_quoted(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.buf.extend_from_slice(b" \"");
        self.quoted(bytes)?;
        self.buf.push(b'"');
        Ok(())
    }

    /// Ends a record with LF and writes a full chunk out.
    #[inline]
    pub fn end(&mut self) -> io::Result<()> {
        self.buf.push(b'\n');
        if self.buf.len() >= CHUNK {
            self.flush()?;
        }
        Ok(())
    }

    /// Writes out the buffered bytes.
    pub fn flush(&mut self) -> io::Result<()> {
        self.out.write_all(&self.buf)?;
        self.buf.clear();
        Ok(())
    }

    /// Writes out the buffered bytes and lends the output to a writer of
    /// its own records (which must end each record before returning).
    pub fn flushed_out(&mut self) -> io::Result<&mut W> {
        self.flush()?;
        Ok(self.out)
    }

    /// The `eof LENGTH` record that ends a successful view, then a flush.
    pub fn finish(&mut self, length: u32) -> io::Result<()> {
        self.buf.extend_from_slice(b"eof");
        self.field_u32(length);
        self.buf.push(b'\n');
        self.flush()
    }

    /// Appends `bytes` with the record escapes: `\"`, `\\`, `\n`, `\r`,
    /// `\t`, and lowercase `\xNN` for every other byte outside printable
    /// ASCII.
    pub fn quoted(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mut plain = 0;
        for (i, &b) in bytes.iter().enumerate() {
            let escape: &[u8] = match b {
                b'"' => b"\\\"",
                b'\\' => b"\\\\",
                b'\n' => b"\\n",
                b'\r' => b"\\r",
                b'\t' => b"\\t",
                0x20..=0x7E => continue,
                _ => &[
                    b'\\',
                    b'x',
                    HEX[usize::from(b >> 4)],
                    HEX[usize::from(b & 0xF)],
                ],
            };
            self.plain(&bytes[plain..i])?;
            self.buf.extend_from_slice(escape);
            plain = i + 1;
            if self.buf.len() >= CHUNK {
                self.flush()?;
            }
        }
        self.plain(&bytes[plain..])
    }

    /// Appends bytes that need no escape. A run of at least a chunk is
    /// written directly after the buffered bytes.
    fn plain(&mut self, run: &[u8]) -> io::Result<()> {
        if run.len() < CHUNK {
            self.buf.extend_from_slice(run);
            Ok(())
        } else {
            self.flush()?;
            self.out.write_all(run)
        }
    }
}

const HEX: &[u8; 16] = b"0123456789abcdef";

/// Appends the decimal digits of `value`, two at a time.
pub fn push_u64(buf: &mut Vec<u8>, mut value: u64) {
    const PAIRS: &[u8; 200] = b"\
        0001020304050607080910111213141516171819\
        2021222324252627282930313233343536373839\
        4041424344454647484950515253545556575859\
        6061626364656667686970717273747576777879\
        8081828384858687888990919293949596979899";
    // Most numbers written are an index or a small constant.
    if value < 10 {
        return buf.push(b'0' + value as u8);
    }
    if value < 100 {
        let pair = 2 * value as usize;
        return buf.extend_from_slice(&PAIRS[pair..pair + 2]);
    }
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    while value >= 100 {
        let pair = 2 * (value % 100) as usize;
        value /= 100;
        at -= 2;
        digits[at..at + 2].copy_from_slice(&PAIRS[pair..pair + 2]);
    }
    if value >= 10 {
        let pair = 2 * value as usize;
        at -= 2;
        digits[at..at + 2].copy_from_slice(&PAIRS[pair..pair + 2]);
    } else {
        at -= 1;
        digits[at] = b'0' + value as u8;
    }
    buf.extend_from_slice(&digits[at..]);
}

/// Appends the decimal digits of `value`. Values above `u64::MAX` are split
/// into 19-digit groups so each group uses the 64-bit path.
#[inline]
pub fn push_u128(buf: &mut Vec<u8>, value: u128) {
    match u64::try_from(value) {
        Ok(small) => push_u64(buf, small),
        Err(_) => push_wide(buf, value),
    }
}

/// [`push_u128`] of a value above `u64::MAX`.
#[cold]
fn push_wide(buf: &mut Vec<u8>, value: u128) {
    const GROUP: u128 = 10_000_000_000_000_000_000; // 10^19
    // `value` > u64::MAX, so the high part is nonzero and the low group is
    // zero-padded to 19 digits.
    push_u128(buf, value / GROUP);
    let mut low = (value % GROUP) as u64;
    let mut digits = [b'0'; 19];
    for digit in digits.iter_mut().rev() {
        *digit = b'0' + (low % 10) as u8;
        low /= 10;
    }
    buf.extend_from_slice(&digits);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers() {
        for value in [
            0,
            7,
            9,
            10,
            99,
            100,
            101,
            999,
            1000,
            65_536,
            4_294_967_295,
            u64::MAX,
        ] {
            let mut out = Vec::new();
            push_u64(&mut out, value);
            assert_eq!(out, value.to_string().as_bytes());
        }
        for value in [
            0,
            u128::from(u64::MAX),
            u128::from(u64::MAX) + 1,
            10u128.pow(19),
            10u128.pow(19) * 3 + 7,
            10u128.pow(38),
            10u128.pow(38) + 1,
            u128::MAX,
            u128::MAX - 1,
            170_141_183_460_469_231_731_687_303_715_884_105_728,
        ] {
            let mut out = Vec::new();
            push_u128(&mut out, value);
            assert_eq!(out, value.to_string().as_bytes(), "{value}");
        }
    }

    #[test]
    fn formats_hex_fields() {
        let mut out = Vec::new();
        let mut records = Records::new(&mut out);
        records.field_hex(0x3dcc_cccd, 8);
        records.field_hex(0x1, 4);
        records.field_hex(u128::MAX, 32);
        records.field_hex(0x7f80_0000, 16);
        records.flush().unwrap();
        assert_eq!(
            out,
            b" 0x3dcccccd 0x0001 0xffffffffffffffffffffffffffffffff 0x000000007f800000"
        );
    }

    #[test]
    fn escapes_quoted_bytes() {
        let mut out = Vec::new();
        let mut records = Records::new(&mut out);
        records
            .quoted("\"\\\n\r\t\u{b}\u{7f} é~".as_bytes())
            .unwrap();
        records.flush().unwrap();
        assert_eq!(out, b"\\\"\\\\\\n\\r\\t\\x0b\\x7f \\xc3\\xa9~");
    }
}
