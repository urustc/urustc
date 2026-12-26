//! Writes a table for the target. The script itself is a program for the host.

use std::env::{consts::ARCH, var};

fn main() {
    let target = var("TARGET").unwrap();
    assert_eq!(
        var("CARGO_CFG_TARGET_ARCH").unwrap(),
        target.split('-').next().unwrap()
    );
    assert_eq!(var("HOST").unwrap().split('-').next(), Some(ARCH));
    let squares: Vec<String> = (0..6u32)
        .map(|number| (number * number).to_string())
        .collect();
    let text = format!(
        "const SQUARES: [u32; {}] = [{}];\n",
        squares.len(),
        squares.join(", ")
    );
    std::fs::write(format!("{}/squares.rs", var("OUT_DIR").unwrap()), text).unwrap();
    println!("cargo::rustc-env=TARGET={target}");
    println!("cargo::rerun-if-changed=build.rs");
}
