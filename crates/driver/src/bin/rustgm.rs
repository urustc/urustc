//! Thin native caller for the Rust frontend.
#![forbid(unsafe_code)]

use std::io::{self, Write};

fn main() -> std::process::ExitCode {
    let request = urc_frontend_rust::Request::parse(std::env::args_os().skip(1));
    match request.and_then(|request| {
        request.run(&urc_frontend_rust::LocalFiles, |program, level, path| {
            let object = urc_codegen_native::native_program::compile_object(program, level, true)?;
            match path {
                Some(path) => std::fs::write(path, object),
                None => io::stdout().lock().write_all(&object),
            }
        })
    }) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => error.report(),
    }
}
