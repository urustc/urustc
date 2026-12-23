//! `urc` with a Rust source runs the `urustc` beside it.
#![cfg(all(unix, feature = "rust"))]

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn urc(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_urc"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that does not read its input may have exited.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

#[test]
fn a_rust_source_runs_the_rust_command() {
    // Cargo builds the program that `urc` starts.
    assert!(std::path::Path::new(env!("CARGO_BIN_EXE_urustc")).exists());
    let named = urc(&["-O2", "some-tool.rs"], "");
    assert!(!named.status.success());
    let message = String::from_utf8(named.stderr).unwrap();
    assert!(message.contains("some-tool.rs"), "{message}");

    let tokens = urc(&["--emit-tokens", "-x", "rust", "-"], "fn");
    assert!(tokens.status.success());
    assert!(tokens.stdout.starts_with(b"identifier 0 2 \"fn\"\n"));
}

#[test]
fn a_cpp_source_stays_with_urc() {
    let folder = std::env::temp_dir().join(format!("urc-rust-command-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let (source, output) = (folder.join("main.rs"), folder.join("main.lowir"));
    std::fs::write(&source, "int main() { return 0; }\n").unwrap();
    let paths = [&source, &output].map(|path| path.to_str().unwrap());
    let built = urc(&["--emit-lowir", "-x", "c++", "-o", paths[1], paths[0]], "");
    let text = std::fs::read_to_string(&output);
    std::fs::remove_dir_all(&folder).unwrap();
    let message = String::from_utf8_lossy(&built.stderr);
    assert!(built.status.success(), "{message}");
    assert!(text.unwrap().contains("function @main"));
}
