use crate::compat::byte_string::ByteString;
use crate::*;

/// The host's unsigned long conversion, with its original overflow/errno rules.
pub fn unsigned_long(text: &ByteString) -> u64 {
    crate::compat::host_integer::unsigned_long_terminated(text.as_bytes_with_nul())
}
