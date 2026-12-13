//! Translation of dev/src/target/target.cpp.
use super::target_parse_h::Target;
use crate::compat::byte_string::{ByteString, StringError};

pub fn parse(text: &ByteString, result: &mut Target) -> Result<bool, StringError> {
    let value = text.as_bytes();
    for arch in [b"arm64-apple-".as_slice(), b"aarch64-apple-"] {
        for os in [
            b"macos".as_slice(),
            b"macos11",
            b"macos11.0",
            b"macos11.0.0",
            b"darwin",
            b"darwin20",
        ] {
            let mut spelling = ByteString::from_bytes(arch)?;
            spelling.append(os)?;
            if value == spelling.as_bytes() {
                *result = Target::AArch64MacOS;
                return Ok(true);
            }
        }
    }
    if value == super::target_model_h::spelling(Target::AArch64Linux).to_bytes()
        || value == b"aarch64-unknown-linux-gnu"
    {
        *result = Target::AArch64Linux;
        return Ok(true);
    }
    if value == super::target_model_h::spelling(Target::I386Linux).to_bytes()
        || value == b"i686-linux-gnu"
        || value == b"i386-unknown-linux-gnu"
    {
        *result = Target::I386Linux;
        return Ok(true);
    }
    if value == super::target_model_h::spelling(Target::Wasm32).to_bytes() {
        *result = Target::Wasm32;
        return Ok(true);
    }
    if value == super::target_model_h::spelling(Target::Wasm64).to_bytes() {
        *result = Target::Wasm64;
        return Ok(true);
    }
    if value == super::target_model_h::spelling(Target::Wasi).to_bytes() {
        *result = Target::Wasi;
        return Ok(true);
    }
    if value == super::target_model_h::spelling(Target::Emscripten).to_bytes() {
        *result = Target::Emscripten;
        return Ok(true);
    }
    let darwin = crate::compat::cpp_try!(ByteString::from_bytes(b"x86_64-apple-darwin"));
    let macos = crate::compat::cpp_try!(ByteString::from_bytes(b"x86_64-apple-macos"));
    let text = text.as_bytes();
    if text == b"macos"
        || text == b"darwin"
        || text == b"osx"
        || text.starts_with(darwin.as_bytes())
        || text.starts_with(macos.as_bytes())
    {
        *result = Target::MacOS;
        return Ok(true);
    }
    if text == b"linux" {
        *result = Target::Linux;
        return Ok(true);
    }
    if !text.starts_with(b"x86_64-") {
        return Ok(false);
    }
    let at = text[7..]
        .windows(5)
        .position(|s| s == b"linux")
        .map_or(usize::MAX, |i| 7 + i);
    let vendor = at == 7
        || (at != usize::MAX
            && text[at - 1] == b'-'
            && text[7..].iter().position(|&b| b == b'-').map(|i| i + 7) == Some(at - 1));
    if !vendor || (at + 5 != text.len() && text[at + 5] != b'-') {
        return Ok(false);
    }
    *result = Target::Linux;
    Ok(true)
}
