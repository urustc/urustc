//! Translation of dev/src/driver/make_dependencies.cpp.
use super::make_dependencies_h::MakeDependencies;
use crate::compat::{
    byte_string::{ByteString, StringError},
    output_stream::OutputStream,
};

pub fn quote_make_name(name: &ByteString) -> Result<ByteString, StringError> {
    let mut quoted = ByteString::new();
    let mut backslashes = 0;
    for &c in name.as_bytes() {
        if c == b' ' || c == b'\t' {
            quoted.resize(quoted.len() + backslashes + 1, b'\\')?;
        } else if c == b'#' {
            quoted.push_back(b'\\')?;
        } else if c == b'$' {
            quoted.push_back(b'$')?;
        }
        quoted.push_back(c)?;
        backslashes = if c == b'\\' { backslashes + 1 } else { 0 };
    }
    Ok(quoted)
}

pub fn write_make_rule(
    out: &mut dyn OutputStream,
    options: &MakeDependencies,
    default_target: &ByteString,
    source: &ByteString,
    headers: &[ByteString],
) -> Result<(), StringError> {
    let mut column = 0;
    if options.targets.is_empty() {
        let quoted = quote_make_name(default_target)?;
        out.insert_bytes(quoted.as_bytes());
        column = quoted.len();
    } else {
        for target in &options.targets {
            if column != 0 {
                out.insert_char(b' ');
            }
            out.insert_bytes(target.as_bytes());
            column += target.len() + 1;
        }
    }
    out.insert_char(b':');
    column += 1;
    let mut prerequisite = |path: &ByteString| -> Result<(), StringError> {
        let quoted = quote_make_name(path)?;
        if column + 1 + quoted.len() > 75 {
            out.insert_bytes(b" \\\n");
            column = 0;
        }
        out.insert_char(b' ');
        out.insert_bytes(quoted.as_bytes());
        column += 1 + quoted.len();
        Ok(())
    };
    if !source.as_bytes().is_empty() {
        prerequisite(source)?;
    }
    for header in headers {
        prerequisite(header)?;
    }
    out.insert_char(b'\n');
    if options.phony {
        for header in headers {
            out.insert_bytes(quote_make_name(header)?.as_bytes());
            out.insert_bytes(b":\n");
        }
    }
    Ok(())
}
