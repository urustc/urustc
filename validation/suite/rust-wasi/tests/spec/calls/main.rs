//! `extern "C"` functions as WebAssembly's C compilers call them. A call through a pointer
//! traps unless the function has the exact type that the caller expects.

use std::ffi::{CStr, c_char, c_int, c_long, c_uint};
use std::hint::black_box;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct One(f64);
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Nested([One; 1], [u8; 0]);
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Pair(i32, i32);
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Large([u64; 5]);
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C, align(16))]
struct Aligned(u8);
#[derive(Clone, Copy)]
#[repr(C)]
union Word {
    signed: i32,
    float: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
enum Color {
    Red = 1,
    Blue = 200,
}

// Each parameter and result has the type `i32`, `i64`, `f32` or `f64`, or an address.
extern "C" fn small(a: i8, b: u16, c: bool, d: char) -> i8 {
    println!("{a} {b} {c} {d}");
    a.wrapping_sub(100)
}
extern "C" fn records(a: One, b: Nested, c: Pair, d: Large) -> Nested {
    println!("{a:?} {b:?} {c:?} {d:?}");
    Nested([One(a.0 + b.0[0].0 + f64::from(c.1))], [])
}
extern "C" fn pair(a: Pair, by: i64) -> Pair {
    Pair(a.1 + by as i32, a.0)
}
extern "C" fn large(a: Large, b: Pair) -> Large {
    Large(a.0.map(|x| x * b.0 as u64))
}
extern "C" fn aligned(a: Aligned, b: u32) -> Aligned {
    Aligned(a.0 + b as u8)
}
extern "C" fn word(a: Word) -> Word {
    Word { signed: unsafe { a.float } as i32 }
}
extern "C" fn color(a: Color, b: Option<&u32>) -> Color {
    if b.is_some_and(|&b| b == 5) { a } else { Color::Red }
}
extern "C" fn wide(a: u128, b: i128) -> u128 {
    a.wrapping_mul(b as u128)
}
extern "C" fn nothing(_: (), a: u32) -> () {
    println!("nothing {a}");
}

unsafe extern "C" {
    fn snprintf(to: *mut c_char, size: usize, format: *const c_char, ...) -> c_int;
    fn qsort(
        base: *mut u32,
        count: usize,
        size: usize,
        order: extern "C" fn(*const u32, *const u32) -> c_int,
    );
    fn strtoul(text: *const c_char, end: *mut *mut c_char, base: c_int) -> std::ffi::c_ulong;
    fn div(a: c_int, b: c_int) -> Pair;
    fn labs(a: c_long) -> c_long;
}

extern "C" fn descending(a: *const u32, b: *const u32) -> c_int {
    unsafe { (*b).cmp(&*a) as c_int }
}

fn main() {
    let call: extern "C" fn(i8, u16, bool, char) -> i8 = black_box(small);
    println!("{}", call(-100, 65535, true, 'é'));
    let (nested, numbers) = (Nested([One(0.25)], []), Large([1, 2, 3, 4, 5]));
    let call: extern "C" fn(One, Nested, Pair, Large) -> Nested = black_box(records);
    println!("{:?}", call(One(1.5), nested, Pair(3, 4), numbers));
    let call: extern "C" fn(Pair, i64) -> Pair = black_box(pair);
    println!("{:?}", call(Pair(3, 4), 1 << 32 | 9));
    let call: extern "C" fn(Large, Pair) -> Large = black_box(large);
    println!("{:?}", call(numbers, Pair(10, 0)));
    let call: extern "C" fn(Aligned, u32) -> Aligned = black_box(aligned);
    println!("{:?}", call(Aligned(7), 256 + 1));
    let call: extern "C" fn(Word) -> Word = black_box(word);
    println!("{}", unsafe { call(Word { float: 41.5 }).signed });
    let call: extern "C" fn(Color, Option<&u32>) -> Color = black_box(color);
    println!("{:?} {:?}", call(Color::Blue, Some(&5)), call(Color::Blue, None));
    let call: extern "C" fn(u128, i128) -> u128 = black_box(wide);
    println!("{:x}", call(u128::MAX, 1 << 100));
    let call: extern "C" fn((), u32) = black_box(nothing);
    call((), 4);

    let mut text = [0 as c_char; 64];
    let written = unsafe {
        let format = c"%d %.2f %llu %s %c".as_ptr();
        snprintf(text.as_mut_ptr(), text.len(), format, -5 as c_int, 2.125f64, u64::MAX, c"name".as_ptr(), b'!' as c_uint)
    };
    println!("{written} {:?}", unsafe { CStr::from_ptr(text.as_ptr()) });
    let mut sorted = [5, 1, 4, 2, 3];
    unsafe { qsort(sorted.as_mut_ptr(), sorted.len(), 4, descending) };
    println!("{sorted:?}");
    println!("{} {:?} {}", unsafe { strtoul(c"4294967295".as_ptr(), std::ptr::null_mut(), 10) }, unsafe { div(17, 5) }, unsafe { labs(-9) });
}
