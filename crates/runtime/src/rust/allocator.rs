//! The default allocator that the Rust driver compiles into its sysroot.

/// The source of its crate.
pub const SOURCE: &str = r#"//! The allocator of a program without a `#[global_allocator]`: the
//! functions `alloc` calls, each std's own. Compiled once with the hosted
//! libraries and linked when no crate
//! defines them.

#![no_std]
#![feature(rustc_attrs, ptr_alignment_type)]
#![allow(internal_features)]

use core::mem::Alignment;
use core::ptr::NonNull;

unsafe extern "Rust" {
    #[rustc_std_internal_symbol]
    fn __rdl_alloc(size: usize, align: usize) -> *mut u8;
    #[rustc_std_internal_symbol]
    fn __rdl_dealloc(ptr: *mut u8, size: usize, align: usize);
    #[rustc_std_internal_symbol]
    fn __rdl_realloc(ptr: *mut u8, old: usize, align: usize, size: usize) -> *mut u8;
    #[rustc_std_internal_symbol]
    fn __rdl_alloc_zeroed(size: usize, align: usize) -> *mut u8;
    #[rustc_std_internal_symbol]
    fn __rg_oom(size: usize, align: usize) -> !;
}

#[rustc_std_internal_symbol]
unsafe fn __rust_alloc(size: usize, align: Alignment) -> *mut u8 {
    unsafe { __rdl_alloc(size, align.as_usize()) }
}

#[rustc_std_internal_symbol]
unsafe fn __rust_dealloc(ptr: NonNull<u8>, size: usize, align: Alignment) {
    unsafe { __rdl_dealloc(ptr.as_ptr(), size, align.as_usize()) }
}

#[rustc_std_internal_symbol]
unsafe fn __rust_realloc(ptr: NonNull<u8>, old: usize, align: Alignment, size: usize) -> *mut u8 {
    unsafe { __rdl_realloc(ptr.as_ptr(), old, align.as_usize(), size) }
}

#[rustc_std_internal_symbol]
unsafe fn __rust_alloc_zeroed(size: usize, align: Alignment) -> *mut u8 {
    unsafe { __rdl_alloc_zeroed(size, align.as_usize()) }
}

#[rustc_std_internal_symbol]
unsafe fn __rust_alloc_error_handler(size: usize, align: usize) -> ! {
    unsafe { __rg_oom(size, align) }
}

#[rustc_std_internal_symbol]
fn __rust_no_alloc_shim_is_unstable_v2() {}
"#;
