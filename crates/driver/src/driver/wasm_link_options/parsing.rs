//! Translation of dev/src/driver/wasm_link_options.cpp.
use super::backend_options_h::WasmLinkOptions;
use crate::compat::byte_string::ByteString;
use crate::failure::Failure;

pub fn parse_wasm_link_option(
    args: &[ByteString],
    index: &mut usize,
    options: &mut WasmLinkOptions,
) -> Result<bool, Failure> {
    let arg = args[*index].as_bytes();
    if arg == b"--export-table" {
        options.export_table = true;
    } else if arg == b"--export-ctors" {
        options.export_constructors = true;
    } else if arg == b"--import-function" || arg.starts_with(b"--import-function=") {
        if arg == b"--import-function" && *index + 1 >= args.len() {
            return Err(Failure::invocation(
                b"missing name after --import-function",
            )?);
        }
        let name = ByteString::from_bytes(if arg == b"--import-function" {
            *index += 1;
            args[*index].as_bytes()
        } else {
            &arg[18..]
        })?;
        if name.as_bytes().is_empty() {
            return Err(Failure::invocation(b"empty import function name")?);
        }
        options.insert_import(name)?;
    } else {
        return Ok(false);
    }
    Ok(true)
}
