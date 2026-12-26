//! Read only LowIR, with the section and loading options of a Rust unit.
use std::{env, fs, io};
use urc_codegen_native::native_program::{Placement, SectionOptions, compile_placed_object};
use urc_common::compat::{byte_string::ByteString, threads::Threads};
use urc_lowir::{lowir_program_h::Program, lowir_text_reader_cpp::read_program_files};

fn main() -> io::Result<()> {
    let [kind, level, input, output] = &env::args_os().skip(1).collect::<Vec<_>>()[..] else {
        return Err(io::Error::other(
            "expected lib|cdylib|bin LEVEL INPUT OUTPUT",
        ));
    };
    let (pic, loaded) = match kind.to_str() {
        Some("lib") => (false, true),
        Some("cdylib") => (true, true),
        Some("bin") => (false, false),
        _ => return Err(io::Error::other("unknown unit kind")),
    };
    let level = level
        .to_str()
        .and_then(|s| s.parse().ok())
        .filter(|level| *level <= 3)
        .ok_or_else(|| io::Error::other("expected an optimization level from 0 to 3"))?;
    let path = ByteString::from_bytes(input.as_encoded_bytes())
        .map_err(|_| io::Error::other("invalid path"))?;
    let mut program = Program::new().map_err(|_| io::Error::other("cannot allocate program"))?;
    let mut error = ByteString::new();
    if !read_program_files(&mut program, &[path], &mut error, None)
        .map_err(|_| io::Error::other("LowIR reader failed"))?
    {
        return Err(io::Error::other(
            String::from_utf8_lossy(error.as_bytes()).into_owned(),
        ));
    }
    let sections = SectionOptions {
        function_sections: true,
        data_sections: true,
    };
    let placement = Placement {
        pic,
        loaded,
        movable: true,
    };
    let bytes = compile_placed_object(program, level, placement, sections, Threads::exactly(1))?;
    fs::write(output, bytes)
}
