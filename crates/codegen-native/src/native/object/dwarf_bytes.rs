//! Translation of dev/src/native/object/dwarf_bytes.h.
// The source reference observes a caller-owned vector; the borrow lasts as long
// as the writer, and callers that also write the vector directly do so through
// bytes_.
pub struct DwarfBytes<'a> {
    pub(crate) bytes_: &'a mut Vec<u8>,
}
impl<'a> DwarfBytes<'a> {
    pub fn new(bytes: &'a mut Vec<u8>) -> Self {
        Self { bytes_: bytes }
    }
}
