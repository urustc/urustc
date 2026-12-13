//! Translation of dev/src/native/target.cpp.
use super::target_h::Target;
use crate::compat::byte_string::{ByteString, StringError};
pub fn parse_target(text: &ByteString, result: &mut Target) -> Result<bool, StringError> {
    super::target_parse_cpp::parse(text, result)
}
