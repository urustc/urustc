//! Thin native caller for the Rust frontend.
#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    let request = urc_frontend_rust::Request::parse(std::env::args_os().skip(1));
    match request.and_then(|request| {
        request.run(&urc_frontend_rust::LocalFiles, |program, level| {
            urc_codegen_native::native_program::compile_object(program, level, true)
        })
    }) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => error.report(),
    }
}
