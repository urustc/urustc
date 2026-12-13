//! Translation of dev/src/wasm/runtime_inputs.cpp.

use super::{
    backend_options_h::Options,
    target_model_h::Target,
    wasm_mir_h::{Error, WasmError},
    wasm_object_h::{LinkInputs, read_link_inputs},
};
use crate::compat::byte_string::ByteString;

pub fn add_runtime_inputs(inputs: &mut LinkInputs, options: &Options) -> Result<(), Error> {
    if options.target == Target::Wasi && !options.no_startfiles {
        if !options.sysroot.is_empty() {
            let path = ByteString::concat(
                options.sysroot.as_bytes(),
                b"/lib/wasm32-wasip1/crt1-command.o",
            )?;
            read_link_inputs(&path, inputs, true)?;
        } else {
            let mut entry = false;
            for object in &inputs.objects {
                if !object.archive_member {
                    for symbol in &object.symbols {
                        entry = entry
                            || (symbol.kind == 0
                                && !symbol.undefined()
                                && symbol.name.as_bytes() == b"_start");
                    }
                }
            }
            if !entry {
                return Err(WasmError::from_literal(
                    b"WASI command startup requires --sysroot or an explicit _start definition; use -nostartfiles to link a reactor",
                )?.into());
            }
        }
    }
    if options.no_standard_libraries {
        return Ok(());
    }
    if options.target == Target::Emscripten {
        if !options.sysroot.is_empty() || !options.resource_directory.is_empty() {
            return Err(WasmError::from_literal(
                b"Emscripten links require explicit runtime archives and -nostdlib or -nodefaultlibs",
            )?.into());
        }
        return Ok(());
    }
    if !options.sysroot.is_empty() {
        let root = ByteString::concat(options.sysroot.as_bytes(), b"/lib/wasm32-wasip1/")?;
        if options.cxx_runtime {
            let cxx = ByteString::concat(
                root.as_bytes(),
                if options.exceptions { b"eh/" } else { b"noeh/" },
            )?;
            read_link_inputs(
                &ByteString::concat(cxx.as_bytes(), b"libc++.a")?,
                inputs,
                true,
            )?;
            read_link_inputs(
                &ByteString::concat(cxx.as_bytes(), b"libc++abi.a")?,
                inputs,
                true,
            )?;
            if options.exceptions {
                read_link_inputs(
                    &ByteString::concat(cxx.as_bytes(), b"libunwind.a")?,
                    inputs,
                    true,
                )?;
            }
        }
        read_link_inputs(
            &ByteString::concat(root.as_bytes(), b"libc.a")?,
            inputs,
            true,
        )?;
    }
    if !options.resource_directory.is_empty() {
        let path = ByteString::concat(
            options.resource_directory.as_bytes(),
            b"/lib/wasm32-unknown-wasip1/libclang_rt.builtins.a",
        )?;
        read_link_inputs(&path, inputs, true)?;
    }
    Ok(())
}
