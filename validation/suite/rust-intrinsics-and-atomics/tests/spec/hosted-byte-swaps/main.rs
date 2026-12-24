// The byte swap is one operation (`unary bswap`) at 16, 32 and 64 bits, one
// for each half at 128 bits, and nothing at 8 bits. Bytes read in the other
// order go through it as well. Each named function is checked against a
// reversal byte by byte. Prints one checksum line.
#![feature(core_intrinsics)]
#![allow(internal_features)]
use std::intrinsics::bswap;

macro_rules! swaps {
    ($($name:ident $ty:ty;)*) => {$(
        #[unsafe(no_mangle)]
        pub fn $name(x: $ty) -> $ty {
            bswap(x)
        }
    )*};
}

swaps! {
    swap8 u8;
    swap16 u16;
    swap32 u32;
    swap64 u64;
    swap128 u128;
    signed16 i16;
    signed32 i32;
    signed64 i64;
    signed128 i128;
}

#[inline(never)]
fn big_endian(bytes: &[u8]) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(..4)?.try_into().ok()?))
}

fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// The low `count` bytes of `x` in reverse order.
fn reversed(x: u128, count: u32) -> u128 {
    (0..count).fold(0, |all, at| all << 8 | x >> (8 * at) & 0xff)
}

struct Tally {
    sum: u64,
    wrong: u32,
}

impl Tally {
    fn check(&mut self, what: &str, x: u128, got: u128, count: u32) {
        let want = reversed(x, count);
        self.sum = self.sum.rotate_left(7) ^ got as u64 ^ (got >> 64) as u64;
        if got != want {
            println!("{what} of {x:#x}: {got:#x} is not {want:#x}");
            self.wrong += 1;
        }
    }
}

fn main() {
    let mut tally = Tally { sum: 0, wrong: 0 };
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut values: Vec<u128> = vec![0, u128::MAX];
    values.extend((0..16).map(|byte| 0x81 << (8 * byte)));
    for _ in 0..500 {
        values.push((next(&mut state) as u128) << 64 | next(&mut state) as u128);
    }
    for &x in &values {
        tally.check("u8", x, swap8(x as u8) as u128, 1);
        tally.check("u16", x, swap16(x as u16) as u128, 2);
        tally.check("u32", x, swap32(x as u32) as u128, 4);
        tally.check("u64", x, swap64(x as u64) as u128, 8);
        tally.check("u128", x, swap128(x), 16);
        tally.check("i16", x, signed16(x as i16) as u16 as u128, 2);
        tally.check("i32", x, signed32(x as i32) as u32 as u128, 4);
        tally.check("i64", x, signed64(x as i64) as u64 as u128, 8);
        tally.check("i128", x, signed128(x as i128) as u128, 16);
        let bytes = x.to_le_bytes();
        for at in 0..13 {
            let word = big_endian(&bytes[at..]).unwrap();
            tally.check("bytes", x >> (8 * at) & 0xffff_ffff, word as u128, 4);
        }
        if big_endian(&bytes[13..]).is_some() {
            tally.wrong += 1;
        }
    }
    println!("byte swaps: checksum {:016x}, {} wrong", tally.sum, tally.wrong);
    if tally.wrong != 0 {
        std::process::exit(1);
    }
}
