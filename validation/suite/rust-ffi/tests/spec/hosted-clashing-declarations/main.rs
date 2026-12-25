//! One symbol may be declared with several signatures, and defined with
//! another: the linker compares none. Each call passes its own.
#![allow(clashing_extern_declarations)]

use std::ffi::c_long;

mod declared {
    pub mod narrow {
        unsafe extern "C" {
            pub fn abs(n: i32) -> i32;
            pub static environ: *const *const u8;
        }
    }
    pub mod unsigned {
        unsafe extern "C" {
            pub fn abs(n: u32) -> u32;
            pub static environ: u8;
        }
    }
    pub mod variadic {
        unsafe extern "C" {
            pub fn abs(n: i32, ...) -> i32;
            pub static mut environ: [usize; 1];
        }
    }
    pub mod own {
        use crate::Pair;
        unsafe extern "C" {
            pub fn half(n: u64) -> u64;
            pub fn sum(pair: Pair) -> u64;
            pub static table: u32;
        }
    }
    // The compiler calls these itself, with other parameters.
    pub mod library {
        unsafe extern "C" {
            pub fn floor(x: f64, spare: i32) -> f64;
            pub fn memcpy(to: *mut u8, from: *const u8, count: i32) -> i32;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pair {
    a: u64,
    b: u64,
}

#[unsafe(no_mangle)]
extern "C" fn half(n: u32) -> u32 {
    n / 2
}

#[unsafe(no_mangle)]
extern "C" fn sum(a: u64, b: u64) -> u64 {
    a + b
}

#[unsafe(no_mangle)]
static table: [u32; 2] = [7, 9];

/// std calls the C library's own with a variable number of arguments, from
/// functions that are compiled into this crate.
#[unsafe(no_mangle)]
unsafe extern "C" fn syscall(
    number: c_long,
    _: c_long,
    _: c_long,
    _: c_long,
    _: c_long,
    _: c_long,
    _: c_long,
) -> c_long {
    number
}

static WIDE: unsafe extern "C" fn(u64) -> u64 = declared::own::half;
static NARROW: extern "C" fn(u32) -> u32 = half;

#[inline(never)]
fn floor(x: f64) -> f64 {
    x.floor()
}

#[inline(never)]
fn copy(to: &mut [u8], from: &[u8]) {
    to.copy_from_slice(from);
}

fn main() {
    use declared::{library, narrow, own, unsigned, variadic};
    std::thread::current().unpark();
    let (from, mut to, mut four) = ([3u8; 40], [0u8; 40], [0u8; 4]);
    copy(&mut to, &from);
    unsafe {
        println!("{} {} {}", narrow::abs(-1), unsigned::abs(2), variadic::abs(-3, 9i32));
        println!("{} {} {}", own::half(8), half(6), own::sum(Pair { a: 3, b: 4 }));
        println!("{} {}", WIDE(10), WIDE as usize == NARROW as usize);
        println!("{} {}", library::floor(2.5, 0), floor(1.5));
        library::memcpy(four.as_mut_ptr(), from.as_ptr(), 4);
        println!("{} {}", to[39], four[3]);
        let all = [
            &raw const narrow::environ as usize,
            &raw const unsigned::environ as usize,
            &raw const variadic::environ as usize,
        ];
        println!("{} {}", all[0] == all[1] && all[1] == all[2], own::table);
        println!("{}", syscall(7, 0, 0, 0, 0, 0, 0));
    }
}
