//! What a program sees of its target: the configuration, and the types whose shape follows
//! the platform's C compiler or the size of its addresses.

use std::ffi::{c_char, c_int, c_long, c_longlong, c_ulong, c_void};
use std::mem::{align_of, size_of};

#[cfg(all(
    target_arch = "wasm32",
    target_family = "wasm",
    target_os = "wasi",
    target_env = "p1",
    target_vendor = "unknown",
    target_pointer_width = "32",
    target_endian = "little",
    panic = "abort",
    not(any(unix, windows, target_feature = "atomics"))
))]
const SYSTEM: &str = "wasi";

/// Code for another target needs no meaning here.
#[cfg(target_arch = "x86_64")]
fn only_x86() -> u64 {
    unsafe { core::arch::x86_64::_rdtsc() }
}

macro_rules! sizes {
    ($($of:ty),* $(,)?) => { [$((stringify!($of), size_of::<$of>(), align_of::<$of>())),*] };
}

#[allow(dead_code)]
struct Mixed(u8, usize, u64);

#[allow(dead_code)]
enum Either {
    Name(String),
    Number(u64),
}

fn main() {
    println!("{SYSTEM} {} {}", std::env::consts::ARCH, std::env::consts::FAMILY);
    println!(
        "{:?} {:?} {:?}",
        std::env::consts::OS,
        std::env::consts::EXE_SUFFIX,
        std::env::consts::DLL_SUFFIX
    );
    println!("{:?}", sizes![c_char, c_int, c_long, c_ulong, c_longlong, *const c_void]);
    println!("{:?}", sizes![usize, isize, i64, i128, f64, &u8, &str, Box<dyn Fn()>]);
    println!("{:?}", sizes![Vec<u8>, String, Option<Box<u8>>, Option<&[u8]>, Mixed, Either]);
    println!("{} {} {}", usize::MAX, isize::MIN, usize::BITS);
    println!("{} {}", c_char::MIN, c_char::MAX);
    println!(
        "{:?}",
        [
            cfg!(target_has_atomic = "8"),
            cfg!(target_has_atomic = "32"),
            cfg!(target_has_atomic = "64"),
            cfg!(target_has_atomic = "128"),
        ]
    );
    println!("{:?}", ["simd128", "sign-ext", "bulk-memory", "mutable-globals"].map(|name| {
        match name {
            "simd128" => cfg!(target_feature = "simd128"),
            "sign-ext" => cfg!(target_feature = "sign-ext"),
            "bulk-memory" => cfg!(target_feature = "bulk-memory"),
            _ => cfg!(target_feature = "mutable-globals"),
        }
    }));
}
