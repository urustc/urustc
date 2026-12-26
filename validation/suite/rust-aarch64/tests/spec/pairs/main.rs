//! Values of two words, which pass through functions as one `i128`: slices, strings, options,
//! trait objects and `u128`, whose halves are read, change places and live across calls.

use std::fmt::Display;
use std::hint::black_box;
use std::panic::catch_unwind;

/// Both words arrive, and two others go back.
#[inline(never)]
fn cut(text: &str, from: usize) -> &str {
    &text[from.min(text.len())..]
}

#[inline(never)]
fn find(bytes: &[u8], wanted: u8) -> Option<usize> {
    bytes.iter().position(|&byte| byte == wanted)
}

#[inline(never)]
fn swap(pair: (u64, u64)) -> (u64, u64) {
    (pair.1, pair.0)
}

/// Results change places on their way to the next call.
#[inline(never)]
fn twice_swapped(pair: (u64, u64)) -> (u64, u64) {
    let (a, b) = swap(pair);
    let (c, d) = swap((b, a + 1));
    swap((d * 2, c))
}

/// The first four pairs arrive in registers, the others on the stack.
#[inline(never)]
fn joined(a: &str, b: &str, c: &str, d: &str, e: &str, f: &str, last: Option<u64>) -> String {
    let lengths = [a, b, c, d, e, f].map(str::len);
    format!("{f}{e}{d}{c}{b}{a} {lengths:?} {last:?}")
}

#[inline(never)]
fn passed_on(first: &str, second: &str, count: u64) -> String {
    joined(
        second,
        first,
        "",
        cut(first, 2),
        second,
        cut(second, 1),
        Some(count),
    )
}

/// One word of each result lives on, the other does not.
#[inline(never)]
fn words(line: &[u8]) -> usize {
    let mut rest = line;
    let mut sum = 0;
    while let Some(space) = find(rest, b' ') {
        sum = sum * 10 + space;
        rest = &rest[space + 1..];
    }
    sum * 10 + rest.len()
}

/// The pair is a different one on each way through the loop.
#[inline(never)]
fn turns(mut pair: (u64, u64), count: u64) -> (u64, u64) {
    for step in 0..count {
        pair = match pair.0 % 3 {
            0 => swap(pair),
            1 => (pair.0 + step, pair.1),
            _ => (pair.1, pair.0 / 2),
        };
    }
    pair
}

#[inline(never)]
fn wide(a: u128, b: u128) -> u128 {
    let product = (a as u64 as u128) * (b >> 64);
    (product << 64 | a >> 64) ^ (b << 17) ^ (a >> 77) ^ (b as u32 as u128)
}

/// A trait object is a pair too, and it goes through a function pointer.
#[inline(never)]
fn shown(value: &dyn Display, how: fn(&dyn Display) -> String) -> String {
    how(value) + &how(&cut("--end", 2))
}

/// The slice is needed again after unwinding.
#[inline(never)]
fn checked(values: &[u64], at: usize) -> Result<u64, usize> {
    catch_unwind(|| black_box(values)[at]).map_err(|_| values.len())
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    println!("{:?} {:?}", cut("two words", 4), cut("none", 9));
    println!("{:?} {:?}", find(b"pair", b'r'), find(b"pair", b'x'));
    println!("{:?} {:?}", swap((1, 2)), twice_swapped((5, 7)));
    println!("{}", passed_on("first", "second", 9));
    println!("{}", words(b"a pair is two words"));
    println!("{:?} {:?}", turns((6, 11), 1), turns((6, 11), 9));
    let (a, b) = (3 << 100 | 5 << 62 | 7, 11 << 90 | 13 << 31 | 17);
    println!("{:x} {:x}", wide(a, b), wide(b, a));
    println!("{}", shown(&2.5, |value| format!("[{value}]")));
    println!("{:?} {:?}", checked(&[4, 5], 1), checked(&[4, 5], 2));
}
