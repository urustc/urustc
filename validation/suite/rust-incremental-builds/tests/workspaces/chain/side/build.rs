//! Makes a function out of the numbers in `table.txt`.

use std::path::Path;

fn main() {
    println!("cargo::rerun-if-changed=table.txt");
    let text = std::fs::read_to_string("table.txt").expect("the table");
    let numbers = text.lines().filter(|line| !line.starts_with('#'));
    let sum: u32 = numbers.map(|line| line.parse::<u32>().expect("a number")).sum();
    let folder = std::env::var_os("OUT_DIR").expect("Cargo names a folder");
    let function = format!("#[inline(never)]\npub fn table() -> u32 {{\n    {sum}\n}}\n");
    std::fs::write(Path::new(&folder).join("table.rs"), function).expect("the function");
}
