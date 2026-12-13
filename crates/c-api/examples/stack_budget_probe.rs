//! Validation-only host-call injection. No oracle code is linked into Rust.
//! This example of the C ABI crate alone defines the linker-wrap symbol; no
//! production tool links it. The wrapper's configuration and observations
//! are atomics only, so it takes no lock, allocates nothing and cannot panic.
use std::ffi::c_int;
use std::io::{self, Read};
use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU64, Ordering::Relaxed};
use urc_driver::stack_budget_h::{stack_budget_bytes, stack_bytes_used};

#[repr(C)]
struct Rlimit {
    current: u64,
    maximum: u64,
}

// What the wrapped getrlimit answers, and what it saw.
static RESULT: AtomicI32 = AtomicI32::new(0);
static CURRENT: AtomicU64 = AtomicU64::new(0);
static MAXIMUM: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU32 = AtomicU32::new(0);
static RESOURCE: AtomicI32 = AtomicI32::new(-1);

/// Sets the next answers and clears the observations.
fn configure(result: c_int, current: u64, maximum: u64) {
    RESULT.store(result, Relaxed);
    CURRENT.store(current, Relaxed);
    MAXIMUM.store(maximum, Relaxed);
    CALLS.store(0, Relaxed);
    RESOURCE.store(-1, Relaxed);
}

// SAFETY: this validation executable alone owns the linker-wrap symbol. The
// host ABI matches getrlimit on x86-64 Linux; production never links this seam.
#[unsafe(no_mangle)]
unsafe extern "C" fn __wrap_getrlimit(resource: c_int, limit: *mut Rlimit) -> c_int {
    CALLS.fetch_add(1, Relaxed);
    RESOURCE.store(resource, Relaxed);
    let result = RESULT.load(Relaxed);
    if result == 0 {
        // SAFETY: the sole wrapped call supplies aligned writable storage for
        // one repr(C) rlimit. Write both fields, retain no pointer or reference.
        unsafe {
            limit.write(Rlimit {
                current: CURRENT.load(Relaxed),
                maximum: MAXIMUM.load(Relaxed),
            });
        }
    }
    result
}

fn main() {
    println!(
        "abi {} {} {} {} {} {} {}",
        size_of::<Rlimit>(),
        align_of::<Rlimit>(),
        std::mem::offset_of!(Rlimit, current),
        std::mem::offset_of!(Rlimit, maximum),
        3,
        u64::MAX,
        size_of::<usize>()
    );
    if std::env::args().nth(1).as_deref() == Some("--native") {
        println!("native {} {}", stack_budget_bytes(), stack_budget_bytes());
        return;
    }
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut words = input.split_whitespace();
    let storage = [0u8; 4096];
    while let Some(op) = words.next() {
        match op {
            "b" => {
                let result = words.next().unwrap().parse().unwrap();
                let current = words.next().unwrap().parse().unwrap();
                let maximum = words.next().unwrap().parse().unwrap();
                configure(result, current, maximum);
                let budget = stack_budget_bytes();
                println!(
                    "b {budget} {} {}",
                    CALLS.load(Relaxed),
                    RESOURCE.load(Relaxed)
                );
            }
            "d" => {
                let base: usize = words.next().unwrap().parse().unwrap();
                let here: usize = words.next().unwrap().parse().unwrap();
                println!("d {}", stack_bytes_used(base, here));
            }
            "a" => {
                let base: usize = words.next().unwrap().parse().unwrap();
                let here: usize = words.next().unwrap().parse().unwrap();
                assert!(base <= storage.len() && here <= storage.len());
                println!(
                    "a {}",
                    stack_bytes_used(
                        storage.as_ptr().wrapping_add(base) as usize,
                        storage.as_ptr().wrapping_add(here) as usize
                    )
                );
            }
            _ => panic!("unknown probe operation"),
        }
    }
}
