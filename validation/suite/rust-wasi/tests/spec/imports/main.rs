//! Functions that the host gives a module: `wasm_import_module` states whose they are and
//! `link_name` what it calls them. The host is asked for nothing else.

use std::ffi::c_int;

#[repr(C)]
struct Piece {
    start: *const u8,
    length: usize,
}

#[link(wasm_import_module = "wasi_snapshot_preview1")]
unsafe extern "C" {
    fn fd_write(to: u32, pieces: *const Piece, count: usize, written: *mut usize) -> u16;
    #[link_name = "random_get"]
    fn fill(buffer: *mut u8, length: usize) -> u16;
    #[link_name = "clock_res_get"]
    safe fn resolution(clock: u32, result: &mut u64) -> u16;
}

/// The C library of WASI has a function of this name, which is not the host's.
mod library {
    unsafe extern "C" {
        pub fn write(to: super::c_int, start: *const u8, length: usize) -> isize;
        pub fn sched_yield() -> super::c_int;
    }
}

mod host {
    #[link(wasm_import_module = "wasi_snapshot_preview1")]
    unsafe extern "C" {
        pub fn sched_yield() -> u32;
    }
}

#[link(wasm_import_module = "nobody")]
unsafe extern "C" {
    /// A module imports only what it calls, so no host has to know it.
    #[allow(dead_code)]
    fn missing();
}

fn main() {
    let lines = ["the first piece\n", "and another\n"];
    let pieces = lines.map(|line| Piece { start: line.as_ptr(), length: line.len() });
    let mut written = 0;
    let failure = unsafe { fd_write(1, pieces.as_ptr(), pieces.len(), &mut written) };
    println!("{failure} {written}");
    let line = "by the C library\n";
    println!("{}", unsafe { library::write(1, line.as_ptr(), line.len()) });
    let mut bytes = [0u8; 64];
    println!("{} {}", unsafe { fill(bytes.as_mut_ptr(), bytes.len()) }, bytes != [0; 64]);
    let mut step = 0;
    println!("{} {}", resolution(1, &mut step), step > 0);
    println!("{} {}", unsafe { host::sched_yield() }, unsafe { library::sched_yield() });
}
