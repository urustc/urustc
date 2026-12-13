//! A variadic call has more argument types than declared parameter records.
#![cfg(not(miri))]

use std::fs;
use std::process::{self, Command};

#[test]
fn aarch64_lays_out_unnamed_arguments() {
    let dir = std::env::temp_dir().join(format!("urc-variadic-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("variadic.cpp"),
        b"extern int v(int, ...);\nint call(int n) { return v(n, n + 1, 2.0, n + 3); }\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_urc"))
        .current_dir(&dir)
        .args([
            "-O3",
            "--target=aarch64-linux-gnu",
            "-c",
            "-o",
            "call.o",
            "variadic.cpp",
        ])
        .output()
        .unwrap();
    let object = fs::read(dir.join("call.o"));
    fs::remove_dir_all(&dir).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let object = object.unwrap();
    assert_eq!(&object[..4], b"\x7fELF");
    assert_eq!(&object[18..20], &183u16.to_le_bytes());
}
