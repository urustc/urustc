//! The registers and stack words that carry the arguments of `extern "C"` functions. `keep`
//! stores what it gets and returns with its registers unchanged, so that a value passed in
//! the registers of a result comes back.

use std::arch::global_asm;
use std::ffi::c_void;

/// `x0` to `x8`, `d0` to `d7`, and the first words of the stack.
#[repr(C)]
struct Kept {
    general: [u64; 9],
    float: [f64; 8],
    stack: [u64; 6],
}

static mut KEPT: Kept = Kept {
    general: [0; 9],
    float: [0.0; 8],
    stack: [0; 6],
};

global_asm!(
    ".globl keep",
    "keep:",
    "adrp x16, {kept}",
    "add x16, x16, :lo12:{kept}",
    "stp x0, x1, [x16]",
    "stp x2, x3, [x16, #16]",
    "stp x4, x5, [x16, #32]",
    "stp x6, x7, [x16, #48]",
    "str x8, [x16, #64]",
    "stp d0, d1, [x16, #72]",
    "stp d2, d3, [x16, #88]",
    "stp d4, d5, [x16, #104]",
    "stp d6, d7, [x16, #120]",
    "ldp x9, x10, [sp]",
    "stp x9, x10, [x16, #136]",
    "ldp x9, x10, [sp, #16]",
    "stp x9, x10, [x16, #152]",
    "ldp x9, x10, [sp, #32]",
    "stp x9, x10, [x16, #168]",
    "ret",
    // Writes the numbers from `x0` on to the result's place, which is not a parameter.
    ".globl count",
    "count:",
    "stp x0, x8, [x8]",
    "add x0, x0, #1",
    "str x0, [x8, #16]",
    "ret",
    kept = sym KEPT,
);

fn general(count: usize) -> Vec<u64> {
    unsafe { (&raw const KEPT.general).read()[..count].to_vec() }
}

fn float(count: usize) -> Vec<f64> {
    unsafe { (&raw const KEPT.float).read()[..count].to_vec() }
}

/// The low halves of the vector registers.
fn single(count: usize) -> Vec<f32> {
    float(count)
        .iter()
        .map(|value| f32::from_bits(value.to_bits() as u32))
        .collect()
}

fn stack(count: usize) -> Vec<u64> {
    unsafe { (&raw const KEPT.stack).read()[..count].to_vec() }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair(u64, u32);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bytes([u8; 11]);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wide(u128);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mixed(f32, u32);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point(f32, f32, f32);

/// Four floats in an array and a structure are as good as four fields.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Nested(Point, [f32; 1]);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Doubles([f64; 4]);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Five([f32; 5]);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Three(u64, u64, u64);

#[allow(clashing_extern_declarations)]
unsafe extern "C" {
    #[link_name = "keep"]
    safe fn pair(first: u8, pair: Pair) -> u8;
    #[link_name = "keep"]
    safe fn same_pair(pair: Pair) -> Pair;
    #[link_name = "keep"]
    safe fn same_bytes(bytes: Bytes) -> Bytes;
    #[link_name = "keep"]
    safe fn wide(first: u32, wide: Wide, last: u32);
    #[link_name = "keep"]
    safe fn same_wide(wide: u128) -> u128;
    #[link_name = "keep"]
    safe fn same_mixed(mixed: Mixed) -> Mixed;
    #[link_name = "keep"]
    safe fn same_nested(nested: Nested) -> Nested;
    #[link_name = "keep"]
    safe fn same_doubles(doubles: Doubles) -> Doubles;
    #[link_name = "keep"]
    safe fn five(first: f32, five: Five, second: u16);
    #[link_name = "keep"]
    safe fn three(three: Three, last: u64);
    #[link_name = "keep"]
    safe fn full(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, pair: Pair, last: u64);
    #[link_name = "keep"]
    safe fn full_floats(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, point: Point, last: f64);
    #[link_name = "keep"]
    safe fn stacked(a: Wide, b: Wide, c: Wide, d: Wide, e: u32, f: Wide);
    #[link_name = "keep"]
    safe fn variadic(format: *const c_void, ...);
    safe fn count(first: u64) -> Three;
}

// UEFI has Microsoft's convention on x86-64, and the usual one here.
#[allow(clashing_extern_declarations)]
unsafe extern "efiapi" {
    #[link_name = "keep"]
    safe fn firmware(point: Point, pair: Pair, last: u16) -> Point;
}

extern "efiapi" fn sums(three: Three, pair: Pair, point: Point) -> Three {
    Three(
        three.0 + pair.0,
        three.1 + pair.1 as u64,
        three.2 + point.2 as u64,
    )
}

/// The same from the other side: assembly calls this with `x0` to `x7`, `d0` to `d7` and the
/// stack filled in.
extern "C" fn callee(
    a: u8,
    pair: Pair,
    b: i16,
    point: Point,
    wide: Wide,
    c: f64,
    d: u64,
    e: u8,
) -> Doubles {
    println!("{a} {pair:?} {b} {point:?} {wide:x?} {c} {d:x} {e}");
    Doubles([c, a as f64, b as f64, e as f64])
}

global_asm!(
    ".globl call",
    "call:",
    "stp x29, x30, [sp, #-16]!",
    "mov x29, sp",
    "sub sp, sp, #16",
    // What lies above a narrow argument is not specified.
    "mov x0, #0x1207",
    "mov x1, #8",
    "mov x2, #-1",
    "bfi x2, x1, #0, #32",
    "mov x3, #-2",
    // The pair of an aligned argument starts in an even register.
    "mov x4, #0x44",
    "mov x5, #0x55",
    "mov x6, #0x66",
    "mov x7, #0x7701",
    "fmov s0, #1.5",
    "fmov s1, #2.5",
    "fmov s2, #3.5",
    "fmov d3, #4.5",
    "bl {callee}",
    "fadd d0, d0, d1",
    "fadd d2, d2, d3",
    "fsub d0, d0, d2",
    "mov sp, x29",
    "ldp x29, x30, [sp], #16",
    "ret",
    callee = sym callee,
);

unsafe extern "C" {
    safe fn call() -> f64;
}

fn main() {
    pair(3, Pair(4, 5));
    println!(
        "a pair after a byte: {} {:?}",
        general(1)[0] as u8,
        &general(2)[1..]
    );
    println!("{}", general(3)[2] as u32);
    assert_eq!(same_pair(Pair(6, 7)), Pair(6, 7));
    let bytes = Bytes(*b"eleven here");
    assert_eq!(same_bytes(bytes), bytes);
    println!(
        "eleven bytes: {:x} {:x}",
        general(1)[0],
        general(2)[1] & 0xffffff
    );
    wide(1, Wide(2 << 64 | 3), 4);
    println!(
        "an aligned value: {:?} {}",
        &general(4)[2..],
        general(5)[4] as u32
    );
    assert_eq!(same_wide(5 << 100), 5 << 100);
    assert_eq!(same_mixed(Mixed(0.5, 9)), Mixed(0.5, 9));
    println!("a float and an integer: {:x}", general(1)[0]);
    let nested = Nested(Point(1.0, 2.0, 3.0), [4.0]);
    assert_eq!(same_nested(nested), nested);
    println!("four floats: {:?}", single(4));
    let doubles = Doubles([1.25, 2.25, 3.25, 4.25]);
    assert_eq!(same_doubles(doubles), doubles);
    println!("four doubles: {:?}", float(4));
    five(8.0, Five([1.0; 5]), 6);
    println!(
        "five floats: {:?} {} by address: {}",
        single(1),
        general(2)[1] as u16,
        general(1)[0] > 4096
    );
    three(Three(1, 2, 3), 4);
    println!(
        "three words: {} by address: {}",
        general(2)[1],
        general(1)[0] > 4096
    );
    full(1, 2, 3, 4, 5, 6, 7, Pair(8, 9), 10);
    println!(
        "no pair is split: {:?} {:?} {}",
        general(7),
        &stack(1),
        stack(2)[1] as u32
    );
    println!("and no register is used after it: {}", stack(3)[2]);
    full_floats(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, Point(7.0, 8.0, 9.0), 10.0);
    let words = stack(3);
    let point = [words[0] as u32, (words[0] >> 32) as u32, words[1] as u32].map(f32::from_bits);
    println!(
        "the same for floats: {:?} {point:?} {}",
        float(6),
        f64::from_bits(words[2])
    );
    stacked(Wide(1), Wide(2), Wide(3), Wide(4), 5, Wide(6));
    println!(
        "aligned on the stack: {} {:?}",
        stack(1)[0] as u32,
        &stack(4)[2..]
    );
    variadic(std::ptr::null(), 1u64, 2.5f64, 3i32, 4.5f64);
    println!(
        "variadic: {} {} {:?}",
        general(2)[1],
        general(3)[2] as i32,
        float(2)
    );
    let counted = count(41);
    let own = &raw const counted;
    println!(
        "a large result: {} {} {}",
        counted.0,
        counted.2,
        counted.1 != 41 && !own.is_null()
    );
    println!("{}", call());
    let point = Point(1.0, 2.0, 3.0);
    assert_eq!(firmware(point, Pair(4, 5), 6), point);
    println!(
        "UEFI: {:?} {} {}",
        single(3),
        general(1)[0],
        general(3)[2] as u16
    );
    let sums: extern "efiapi" fn(Three, Pair, Point) -> Three = std::hint::black_box(sums);
    println!("{:?}", sums(Three(1, 2, 3), Pair(10, 20), point));
}
