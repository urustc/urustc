//! Functions with a variable number of arguments, on both sides. A list on Arm64 Linux has a
//! place for each kind of register and one for the stack.
#![feature(c_variadic)]

use std::ffi::{CStr, VaList, c_char, c_double, c_int, c_long};

unsafe extern "C" {
    fn snprintf(buffer: *mut c_char, size: usize, format: *const c_char, ...) -> c_int;
    fn vsnprintf(buffer: *mut c_char, size: usize, format: *const c_char, args: VaList) -> c_int;
}

/// Reads an argument for each letter of `kinds`.
unsafe extern "C" fn total(kinds: *const c_char, mut args: ...) -> f64 {
    let mut sum = 0.0;
    for kind in unsafe { CStr::from_ptr(kinds) }.to_bytes() {
        sum = sum * 2.0
            + match kind {
                b'i' => f64::from(unsafe { args.next_arg::<c_int>() }),
                b'l' => (unsafe { args.next_arg::<c_long>() }) as f64,
                b'd' => unsafe { args.next_arg::<c_double>() },
                b'p' => f64::from(unsafe { *args.next_arg::<*const u8>() }),
                _ => unreachable!(),
            };
    }
    sum
}

unsafe extern "C" fn formatted(buffer: &mut [u8; 128], format: *const c_char, args: ...) -> c_int {
    unsafe { vsnprintf(buffer.as_mut_ptr().cast(), buffer.len(), format, args) }
}

/// Reads the same arguments twice.
unsafe extern "C" fn twice(count: usize, mut args: ...) -> (i64, i64) {
    let mut copy = args.clone();
    let first = (0..count).map(|_| unsafe { args.next_arg::<i64>() }).sum();
    let second = (0..count)
        .map(|_| unsafe { copy.next_arg::<i64>() })
        .fold(0, |a, b| a * 3 + b);
    (first, second)
}

fn text(buffer: &[u8]) -> &str {
    CStr::from_bytes_until_nul(buffer)
        .unwrap()
        .to_str()
        .unwrap()
}

fn main() {
    let mut buffer = [0u8; 128];
    unsafe {
        let size = snprintf(
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            c"%d %.2f %s %ld %c %g %x".as_ptr(),
            -7 as c_int,
            2.5f64,
            c"text".as_ptr(),
            1i64 << 40,
            b'z' as c_int,
            0.125f64,
            0xbeefu32,
        );
        println!("{size} {}", text(&buffer));

        // More than eight of each kind: the rest is on the stack, in one sequence.
        println!(
            "{}",
            total(
                c"ididididididididlp".as_ptr(),
                1i32,
                1.5f64,
                2i32,
                2.5f64,
                3i32,
                3.5f64,
                4i32,
                4.5f64,
                5i32,
                5.5f64,
                6i32,
                6.5f64,
                7i32,
                7.5f64,
                8i32,
                8.5f64,
                -9i64,
                &10u8 as *const u8,
            )
        );
        println!(
            "{}",
            total(
                c"dddddddddii".as_ptr(),
                1.0,
                2.0,
                3.0,
                4.0,
                5.0,
                6.0,
                7.0,
                8.0,
                9.0,
                10,
                11
            )
        );

        let size = formatted(
            &mut buffer,
            c"%s/%d/%.1f/%lu".as_ptr(),
            c"list".as_ptr(),
            5i32,
            6.5f64,
            u64::MAX,
        );
        println!("{size} {}", text(&buffer));
        println!(
            "{:?}",
            twice(9, 1i64, 2i64, 3i64, 4i64, 5i64, 6i64, 7i64, 8i64, 9i64)
        );

        let pointer: unsafe extern "C" fn(*const c_char, ...) -> f64 = total;
        println!("{}", pointer(c"ip".as_ptr(), 3i32, &4u8 as *const u8));
    }
}
