//! Translation of dev/src/support/archive.h.

use crate::compat::byte_string::ByteString;

pub use super::archive_cpp::members;

pub struct Member {
    pub name: ByteString,
    pub offset: usize,
    pub size: usize,
}
