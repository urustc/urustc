//! The Rust command behind `urc`. A command line with a Rust source runs
//! `urustc` in this process's place: a Rust compilation has an allocator
//! and a stack of its own, which C and C++ do without.

use crate::compat::byte_string::ByteString;
use crate::failure::Failure;

/// The options whose next argument can name a file that is no input.
const NAMES_A_FILE: [&[u8]; 6] = [b"-o", b"-include", b"-imacros", b"-MF", b"-MT", b"-MQ"];

/// `args` as `urustc` takes them, when an input is Rust: by `-x rust`, or
/// by the extension `.rs` where no `-x` says otherwise. The other options
/// are rustc's, which has another spelling for a level of `-O`.
fn arguments(args: &[ByteString]) -> Option<Vec<Vec<u8>>> {
    let mut language = &b"none"[..];
    let mut rust = false;
    let mut out = Vec::new();
    let mut rest = args.iter().map(ByteString::as_bytes);
    while let Some(arg) = rest.next() {
        match arg {
            b"-x" => {
                language = rest.next()?;
                continue;
            }
            [b'-', b'O', level] => out.push([b"-Copt-level=", &[*level][..]].concat()),
            _ => out.push(arg.to_vec()),
        }
        if NAMES_A_FILE.contains(&arg) {
            out.extend(rest.next().map(<[u8]>::to_vec));
        } else if arg == b"-" || !arg.starts_with(b"-") {
            rust |= match language {
                b"rust" => true,
                b"none" => arg.ends_with(b".rs"),
                _ => false,
            };
        }
    }
    rust.then_some(out)
}

/// Runs `urustc` for a command line with a Rust source. It returns for
/// any other command line, or with what prevents the start.
pub fn run(args: &[ByteString]) -> Result<(), Failure> {
    match arguments(args) {
        Some(args) => Err(Failure::invocation(start(&args).as_bytes())?),
        None => Ok(()),
    }
}

/// Replaces this process by the `urustc` beside it, or says why not.
#[cfg(unix)]
fn start(args: &[Vec<u8>]) -> String {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::process::CommandExt;
    let program = match std::env::current_exe() {
        Ok(this) => this.with_file_name("urustc"),
        Err(error) => return format!("cannot locate the Rust compiler: {error}"),
    };
    let error = std::process::Command::new(&program)
        .args(args.iter().map(|arg| OsStr::from_bytes(arg)))
        .exec();
    format!(
        "cannot run the Rust compiler `{}`: {error}",
        program.display()
    )
}

#[cfg(not(unix))]
fn start(_: &[Vec<u8>]) -> String {
    "a WASI command cannot start the Rust compiler: run `urustc.wasm` for a Rust source".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translated(line: &str) -> Option<String> {
        let args: Vec<_> = (line.split(' '))
            .map(|arg| ByteString::from_bytes(arg.as_bytes()).unwrap())
            .collect();
        arguments(&args).map(|args| String::from_utf8(args.join(&b' ')).unwrap())
    }

    #[test]
    fn a_rust_input_selects_the_rust_command() {
        for (line, expected) in [
            ("main.rs", "main.rs"),
            ("-O2 main.rs -o main", "-Copt-level=2 main.rs -o main"),
            ("-O --crate-type lib a.rs", "-O --crate-type lib a.rs"),
            ("-x rust -", "-"),
            ("-x rust notes.txt -o notes", "notes.txt -o notes"),
            ("-x c a.c -x none b.rs", "a.c b.rs"),
        ] {
            assert_eq!(translated(line).as_deref(), Some(expected), "{line}");
        }
    }

    #[test]
    fn other_inputs_stay_with_the_c_and_cpp_driver() {
        for line in [
            "main.cpp",
            "-c main.c -o main.rs",
            "-MD -MF main.rs main.c",
            "-x c++ main.rs",
            "-x c -",
            "-Imain.rs a.o",
            "-x",
        ] {
            assert_eq!(translated(line), None, "{line}");
        }
    }
}
