// SPDX-License-Identifier: Apache-2.0
//! The start-up emergency exception pool is the process's first `malloc`,
//! of exactly 73,728 bytes, made before main and whatever the environment.
//! This binary defines `malloc` itself, logging the size of each call and
//! forwarding it to the C library's allocator, so the request made from the
//! start-up initializer list is seen.
#![cfg(not(miri))]
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static SIZES: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
static CALLS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: glibc's own allocator entry, with the C malloc signature.
unsafe extern "C" {
    fn __libc_malloc(size: usize) -> *mut c_void;
}

// SAFETY: this binary defines no other malloc. The definition keeps the C
// signature, forwards every call to the C library's own allocator (so free,
// realloc and the rest stay consistent), and before main uses nothing but
// atomics, which need no initialization.
#[unsafe(no_mangle)]
pub extern "C" fn malloc(size: usize) -> *mut c_void {
    let call = CALLS.fetch_add(1, Relaxed);
    if let Some(slot) = SIZES.get(call) {
        slot.store(size, Relaxed);
    }
    // SAFETY: glibc's __libc_malloc takes any size and has no preconditions.
    unsafe { __libc_malloc(size) }
}

const POOL_BYTES: usize = 73_728;

#[test]
fn the_pool_is_the_first_malloc() {
    // Referencing the process ABI keeps its codegen unit, and so the
    // initializer, linked in every build profile.
    let terminate: fn(_) -> ! = urc_driver::compat::process::terminate;
    std::hint::black_box(terminate);
    let first: Vec<usize> = SIZES.iter().map(|size| size.load(Relaxed)).collect();
    assert_eq!(
        first[0], POOL_BYTES,
        "malloc sizes from start-up: {first:?}"
    );
    assert_eq!(
        first[1..]
            .iter()
            .filter(|&&size| size == POOL_BYTES)
            .count(),
        0
    );
}

#[test]
fn the_pool_ignores_the_tunables_environment() {
    let executable = std::env::current_exe().unwrap();
    for tunables in [
        "glibcxx.eh_pool.obj_count=1",
        "glibcxx.eh_pool.obj_count=0",
        "glibcxx.eh_pool.obj_size=100",
        "glibcxx.eh_pool.obj_size=2:glibcxx.eh_pool.obj_count=3",
    ] {
        let status = std::process::Command::new(&executable)
            .args(["--exact", "the_pool_is_the_first_malloc", "--quiet"])
            .env("GLIBCXX_TUNABLES", tunables)
            .stdout(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "GLIBCXX_TUNABLES={tunables}");
    }
}
