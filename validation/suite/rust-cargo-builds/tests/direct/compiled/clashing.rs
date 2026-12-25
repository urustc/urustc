//! Declares C functions and a static that its clients know otherwise.
use std::ffi::{c_int, c_long};

unsafe extern "C" {
    fn twice(n: c_int, ...) -> c_int;
    fn abs(n: c_int) -> c_int;
    static table: u32;
}

#[inline]
pub fn variadic(n: c_int) -> c_int {
    unsafe { twice(n, 0 as c_int) }
}

#[inline]
pub fn absolute(n: c_int) -> c_int {
    unsafe { abs(n) }
}

#[inline]
pub fn first() -> u32 {
    unsafe { table }
}

pub mod c {
    unsafe extern "C" {
        pub fn labs(n: super::c_long) -> super::c_long;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn next(n: u32) -> u32 {
    n + 1
}
