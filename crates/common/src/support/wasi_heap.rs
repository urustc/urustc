//! Translation of dev/src/support/wasi_heap.cpp.
#![cfg(all(target_arch = "wasm32", target_os = "wasi"))]

use core::arch::wasm32::{memory_grow, memory_size};
use core::ffi::{c_int, c_void};
use core::ptr::with_exposed_provenance_mut;
use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[inline(always)]
pub(crate) fn sbrk(increment: isize) -> *mut c_void {
    // The frozen command host is single-threaded. Relaxed access allows
    // shared static storage without constructing any Rust references to it.
    static POSITION: AtomicUsize = AtomicUsize::new(0);
    const PAGE: usize = 65536;
    const ENOMEM: c_int = 48;
    let mut position = POSITION.load(Relaxed);
    if position == 0 {
        position = memory_size::<0>().wrapping_mul(PAGE);
        POSITION.store(position, Relaxed);
    }
    if increment == 0 {
        return with_exposed_provenance_mut(position);
    }
    if increment < 0 || increment as usize % PAGE != 0 {
        std::process::abort();
    }
    let amount = increment as usize;
    if amount > usize::MAX - position {
        crate::compat::process::set_errno(ENOMEM);
        return with_exposed_provenance_mut(usize::MAX);
    }
    let needed = position + amount;
    let pages = memory_size::<0>();
    let available = pages as u64 * PAGE as u64;
    if needed as u64 > available {
        let required = ((needed as u64 - available + PAGE as u64 - 1) / PAGE as u64) as usize;
        let mut extra = pages / 4;
        if extra < 1 {
            extra = 1;
        }
        if extra > 256 {
            extra = 256;
        }
        if extra < required {
            extra = required;
        }
        let mut result = memory_grow::<0>(extra);
        if result == usize::MAX && extra != required {
            result = memory_grow::<0>(required);
        }
        if result == usize::MAX {
            crate::compat::process::set_errno(ENOMEM);
            return with_exposed_provenance_mut(usize::MAX);
        }
    }
    POSITION.store(needed, Relaxed);
    with_exposed_provenance_mut(position)
}

#[inline(always)]
pub(crate) fn heap_break() -> usize {
    sbrk(0).addr()
}
