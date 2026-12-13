//! Translation of dev/src/support/archive.cpp.

use super::archive_h::Member;
use crate::compat::{
    byte_string::{ByteString, StringError},
    vector,
};

fn number(field: &ByteString, result: &mut usize) -> bool {
    let field = field.as_bytes();
    let Some(last) = field.iter().rposition(|&byte| byte != b' ') else {
        return false;
    };
    *result = 0;
    for &byte in &field[..=last] {
        let digit = usize::from(byte.wrapping_sub(b'0'));
        if digit > 9 || *result > (usize::MAX - digit) / 10 {
            return false;
        }
        *result = 10 * *result + digit;
    }
    true
}

pub fn members(
    bytes: &[u8],
    output: &mut Vec<Member>,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    error.assign(b"malformed archive")?;
    if !bytes.starts_with(b"!<arch>\n") {
        return Ok(false);
    }
    let mut names = ByteString::new();
    let mut pos = 8;
    while pos < bytes.len() {
        if bytes.len() - pos < 60 || bytes[pos + 58] != b'`' || bytes[pos + 59] != b'\n' {
            return Ok(false);
        }
        let header = &bytes[pos..pos + 60];
        let mut name = ByteString::from_bytes(&header[..16])?;
        name.erase_suffix(
            name.as_bytes()
                .iter()
                .rposition(|&byte| byte != b' ')
                .map_or(0, |last| last + 1),
        );
        pos += 60;
        let mut length = 0;
        if !number(&ByteString::from_bytes(&header[48..58])?, &mut length)
            || length > bytes.len() - pos
        {
            return Ok(false);
        }
        let mut at = pos;
        pos += length;
        if length & 1 != 0 {
            if pos == bytes.len() {
                return Ok(false);
            }
            let alignment = bytes[pos];
            pos += 1;
            if alignment != b'\n' {
                return Ok(false);
            }
        }
        if name.as_bytes() == b"//" {
            names.assign(&bytes[at..at + length])?;
            continue;
        }
        if name.as_bytes().starts_with(b"#1/") {
            let mut count = 0;
            if !number(&ByteString::from_bytes(&name.as_bytes()[3..])?, &mut count)
                || count > length
            {
                return Ok(false);
            }
            name.assign(&bytes[at..at + count])?;
            name.erase_suffix(
                name.as_bytes()
                    .iter()
                    .rposition(|&byte| byte != 0)
                    .map_or(0, |last| last + 1),
            );
            at += count;
            length -= count;
        } else if name.len() > 1
            && name.as_bytes()[0] == b'/'
            && name.as_bytes()[1].is_ascii_digit()
        {
            let mut off = 0;
            if !number(&ByteString::from_bytes(&name.as_bytes()[1..])?, &mut off)
                || off >= names.len()
            {
                return Ok(false);
            }
            let tail = &names.as_bytes()[off..];
            let Some(end) = tail.iter().position(|&byte| byte == b'\n') else {
                return Ok(false);
            };
            name.move_assign(ByteString::from_bytes(&tail[..end])?);
        }
        if matches!(name.as_bytes(), b"/" | b"/SYM64/") || name.as_bytes().starts_with(b"__.SYMDEF")
        {
            continue;
        }
        if name.as_bytes().last() == Some(&b'/') {
            name.erase_suffix(name.len() - 1);
        }
        vector::push(
            output,
            Member {
                name: ByteString::from_bytes(name.as_bytes())?,
                offset: at,
                size: length,
            },
        )?;
    }
    error.erase_suffix(0);
    Ok(true)
}
