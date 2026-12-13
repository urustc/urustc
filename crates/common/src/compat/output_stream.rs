// SPDX-License-Identifier: Apache-2.0
//! The ostream operations used by DebugPPTokenStream. The borrowed owner is the
//! same persistent cout for every callback; no formatter or error state is reset
//! by constructing a token-stream facade. Type names remain allocation-free.

/// Each method is one C++ ostream operation (and hence one sentry). Separating
/// formatted insertions from unformatted write preserves short-write failures.
pub trait OutputStream {
    /// Existing ostream state, also observable through the erased global stream.
    /// Stateless observation sinks have no failing host operation.
    fn rdstate(&self) -> u8 {
        0
    }

    fn insert_bytes(&mut self, bytes: &[u8]);
    fn insert_size(&mut self, value: usize);
    fn write(&mut self, bytes: &[u8]);
    fn insert_char(&mut self, byte: u8);
    fn flush(&mut self) {}
    fn clear(&mut self) {}
}

/// The two streambuf operations are distinct: ostream::put uses sputc, whereas
/// string/number insertions and ostream::write use sputn. Implementations may
/// fail differently, so a character must not be folded into a bulk write.
pub trait OutputStreamBuffer {
    fn sputn(&mut self, bytes: &[u8]) -> std::io::Result<usize>;
    fn sputc(&mut self, byte: u8) -> std::io::Result<()>;
    fn pubsync(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The ios_base state bits.
const BADBIT: u8 = 1;
const FAILBIT: u8 = 4;

/// `std::ostream` over a borrowed stream buffer, with the classic locale and
/// default flags. Each operation runs only while the state is 0 (its sentry);
/// otherwise it adds failbit and does nothing else. Strings, numbers and
/// unformatted writes are one `sputn` each, a character is one `sputc`, and
/// flush is one `pubsync`. A failing or short buffer call adds badbit. No
/// operation makes a request.
pub struct ClassicOutputStream<'a, W: OutputStreamBuffer> {
    writer: &'a mut W,
    state: u8,
}

impl<'a, W: OutputStreamBuffer> ClassicOutputStream<'a, W> {
    pub fn new(writer: &'a mut W) -> Self {
        Self { writer, state: 0 }
    }

    pub fn with_state(writer: &'a mut W, state: u8) -> Self {
        Self { writer, state }
    }

    pub fn rdstate(&self) -> u8 {
        self.state
    }

    /// The end-of-operation sync of a unit-buffered stream: `pubsync`
    /// whatever the state, adding badbit if it fails.
    pub fn unitbuf_sync(&mut self) {
        if self.writer.pubsync().is_err() {
            self.state |= BADBIT;
        }
    }

    /// One `sputn` of all of `bytes`; anything but a complete count is badbit.
    fn put_all(&mut self, bytes: &[u8]) {
        match self.writer.sputn(bytes) {
            Ok(count) if count == bytes.len() => {}
            _ => self.state |= BADBIT,
        }
    }
}

impl<W: OutputStreamBuffer> OutputStream for ClassicOutputStream<'_, W> {
    fn rdstate(&self) -> u8 {
        self.state
    }

    fn clear(&mut self) {
        self.state = 0;
    }

    fn flush(&mut self) {
        if self.state != 0 {
            self.state |= FAILBIT;
            return;
        }
        if self.writer.pubsync().is_err() {
            self.state |= BADBIT;
        }
    }

    fn insert_bytes(&mut self, bytes: &[u8]) {
        if self.state != 0 {
            self.state |= FAILBIT;
            return;
        }
        self.put_all(bytes);
    }

    fn insert_size(&mut self, value: usize) {
        if self.state != 0 {
            self.state |= FAILBIT;
            return;
        }
        let mut digits = [0; 20];
        let start = super::decimal::write_digits(value as u64, &mut digits);
        self.put_all(&digits[start..]);
    }

    fn write(&mut self, bytes: &[u8]) {
        if self.state != 0 {
            self.state |= FAILBIT;
            return;
        }
        self.put_all(bytes);
    }

    fn insert_char(&mut self, byte: u8) {
        if self.state != 0 {
            self.state |= FAILBIT;
            return;
        }
        if self.writer.sputc(byte).is_err() {
            self.state |= BADBIT;
        }
    }
}
