//! `asm!` operands on Arm64: the two register classes, the names that a modifier gives a
//! register, registers by name, constants, symbols and labels.
#![feature(f16, f128)]

use std::arch::aarch64::*;
use std::arch::asm;

fn general(a: u64, b: i32, c: u16) -> [u64; 4] {
    let (sum, extended, low, same): (u64, u64, u32, u64);
    unsafe {
        asm!("add {}, {}, {}", out(reg) sum, in(reg) a, in(reg) a, options(pure, nomem, nostack));
        // `w` names the low half, and `x` is the default.
        asm!("add {0:x}, {1:x}, {2:w}, sxtw", out(reg) extended, in(reg) a, in(reg) b);
        asm!("ubfx {0:w}, {1:w}, #4, #8", lateout(reg) low, in(reg) c);
        asm!("eor {0}, {0}, {1}", inlateout(reg) a => same, in(reg) a);
    }
    [sum, extended, u64::from(low), same]
}

fn floats(half: f16, single: f32, double: f64, quad: f128) -> (u16, f32, f64, u128, u64) {
    let (h, s, d, q, bits);
    unsafe {
        asm!("fadd {0:s}, {1:s}, {1:s}", out(vreg) s, in(vreg) single);
        // Only `v0` to `v15` can be the index of some instructions.
        asm!("fmul {0:d}, {1:d}, {2:v}.d[0]", out(vreg) d, in(vreg) double, in(vreg_low16) double);
        asm!("mov {0:v}.16b, {1:v}.16b", out(vreg) h, in(vreg) half);
        asm!("mov {0:v}.16b, {1:v}.16b", out(vreg) q, in(vreg) quad);
        // A double fits a general register too.
        asm!("mov {}, {}", out(reg) bits, in(reg) double);
    }
    (f16::to_bits(h), s, d, f128::to_bits(q), bits)
}

fn vectors(bytes: uint8x8_t, words: int32x4_t) -> ([u8; 8], [i32; 4], u8, u16, [u64; 2]) {
    let (doubled, negated, least, widest, whole): (uint8x8_t, int32x4_t, u8, u16, uint64x2_t);
    unsafe {
        asm!("add {0:v}.8b, {1:v}.8b, {1:v}.8b", out(vreg) doubled, in(vreg) bytes);
        asm!("neg {0:v}.4s, {1:v}.4s", out(vreg) negated, in(vreg) words);
        asm!("uminv {0:b}, {1:v}.8b", out(vreg) least, in(vreg) bytes);
        asm!("uaddlv {0:h}, {1:v}.8b", out(vreg) widest, in(vreg) bytes);
        asm!("ldr {0:q}, [{1}]", out(vreg) whole, in(reg) &[1u64, 2]);
        (
            std::mem::transmute(doubled),
            std::mem::transmute(negated),
            least,
            widest,
            std::mem::transmute(whole),
        )
    }
}

/// Registers by name, among them some that a caller expects to find as they were.
fn named(first: u64) -> (u64, u64, f64) {
    let mut next = first;
    let (sum, float): (u64, f64);
    unsafe {
        asm!(
            "add x9, x9, #1",
            "add x20, x9, x3",
            "scvtf d8, x20",
            "mov x28, #0",
            "movi v15.2d, #0",
            inout("x9") next,
            in("x3") 5u64,
            out("x20") sum,
            out("d8") float,
            out("w28") _,
            out("v15") _,
            out("p1") _,
            out("ffr") _,
        );
    }
    (next, sum, float)
}

extern "C" fn callee(a: u64, b: u64) -> u64 {
    a * 100 + b
}

/// A call destroys what its convention does not keep. The values around it live elsewhere.
fn calls(a: u64, b: u64) -> (u64, u64, f64) {
    let (integer, float) = (a ^ 0x55, b as f64 * 1.5);
    let result;
    unsafe { asm!("bl {}", sym callee, inlateout("x0") a => result, in("x1") b, clobber_abi("C")) }
    (result, integer, float)
}

static TABLE: [u32; 4] = [11, 22, 33, 44];

fn symbol(at: usize) -> u32 {
    let result;
    unsafe {
        asm!(
            "adrp {place}, {table}",
            "add {place}, {place}, :lo12:{table}",
            "ldr {result:w}, [{place}, {at}, lsl #{shift}]",
            place = out(reg) _,
            table = sym TABLE,
            result = lateout(reg) result,
            at = in(reg) at,
            shift = const size_of::<u32>().ilog2(),
            options(pure, readonly, nostack, preserves_flags),
        );
    }
    result
}

/// The loop's label is local to the block. Another block may have the same.
fn looped(mut count: u64) -> u64 {
    let mut sum = 0u64;
    unsafe {
        asm!(
            "2:",
            "add {sum}, {sum}, {count}",
            "subs {count}, {count}, #1",
            "b.ne 2b",
            sum = inout(reg) sum,
            count = inout(reg) count,
        );
        asm!("cbz {0}, 2f", "add {1}, {1}, #1000", "2:", in(reg) count, inout(reg) sum);
    }
    sum
}

fn branched(value: u64) -> &'static str {
    unsafe {
        asm!(
            "tbnz {value}, #63, {negative}",
            "cbz {value}, {zero}",
            value = in(reg) value,
            negative = label { return "negative" },
            zero = label { return "zero" },
        );
    }
    "positive"
}

/// Each of these blocks uses instructions that its function's features allow.
#[target_feature(enable = "sha3,lse")]
fn featured(value: u64) -> (u64, u64) {
    let mut counter = 5u64;
    let (rotated, before): (uint64x2_t, u64);
    unsafe {
        asm!("rax1 {0:v}.2d, {1:v}.2d, {1:v}.2d", out(vreg) rotated, in(vreg) vdupq_n_u64(value));
        asm!("ldaddal {}, {}, [{}]", in(reg) value, out(reg) before, in(reg) &raw mut counter);
        (vgetq_lane_u64::<0>(rotated), before * 100 + counter)
    }
}

fn process() -> u64 {
    let id;
    unsafe { asm!("svc #0", in("x8") 172, lateout("x0") id, options(nostack)) }
    id
}

fn main() {
    println!("{:?}", general(10, -3, 0xabcd));
    let (half, single, double, quad, bits) = floats(2.5, 1.5, 3.0, 7.25);
    println!("{half:x} {single} {double} {quad:x} {bits:x}");
    unsafe {
        let words = vld1q_s32([1, -2, 3, i32::MIN].as_ptr());
        println!("{:?}", vectors(vcreate_u8(0x0807_0605_0403_0201), words));
    }
    println!("{:?} {:?}", named(7), calls(3, 4));
    println!(
        "{:?} {}",
        std::array::from_fn::<_, 4, _>(symbol),
        looped(10)
    );
    println!("{:?}", [1, 0, u64::MAX].map(branched));
    println!("{:?}", unsafe { featured(3) });
    println!("{}", process() == u64::from(std::process::id()));
}
