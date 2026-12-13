//! Tool-side ownership of the pinned host timestamp text.
use super::byte_string::{ByteString, StringError};

pub fn local_stamp() -> Result<ByteString, StringError> {
    // The host clock guard stays live through the original byte allocation.
    let stamp = urc_host::host_time::local_stamp();
    ByteString::from_bytes(stamp.as_bytes())
}
