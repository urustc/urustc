//! Assembly that jumps to a block of the function. A `label` operand's block is code of the
//! function: it can return, break, use and move variables, and what it leaves is dropped.
#![feature(asm_goto_with_outputs)]

use std::arch::asm;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Three ways out: the end and two labels.
#[inline(never)]
fn sign(value: i64) -> &'static str {
    unsafe {
        asm!(
            "test {value}, {value}",
            "jz {zero}",
            "js {negative}",
            value = in(reg) value,
            zero = label { return "zero" },
            negative = label { return "negative" },
            options(nomem, nostack),
        );
    }
    "positive"
}

/// The block has the value `()` whichever way it is left.
#[inline(always)]
fn overflows(left: i32, right: i32) -> bool {
    let mut found = false;
    unsafe {
        asm!("add {:e}, {:e}", "jo {}", inout(reg) left => _, in(reg) right, label { found = true })
    }
    found
}

/// Without a way to its end, and with labels that diverge, the block does so too.
fn divided(value: u32) -> u32 {
    unsafe {
        asm!(
            "test {:e}, 1",
            "jnz {}",
            "jmp {}",
            in(reg) value,
            label { return value * 3 + 1; },
            label { return value / 2; },
            options(noreturn),
        )
    }
}

/// Outputs have their values at every exit.
fn next_bit(bits: u32) -> Option<u32> {
    let index: u32;
    unsafe {
        asm!("bsf {:e}, {:e}", "jz {}", out(reg) index, in(reg) bits, label {
            return None;
        });
    }
    Some(index)
}

/// Leaves loops, and drops what the scopes that it leaves hold.
fn search(values: &[u32], wanted: u32) -> Option<usize> {
    let _outer = Noisy("outer");
    let mut skipped = 0;
    let found = 'search: loop {
        for (at, &value) in values.iter().enumerate() {
            let inner = Noisy("inner");
            unsafe {
                asm!("cmp {:e}, {:e}", "je {}", "ja {}", in(reg) value, in(reg) wanted,
                label {
                    drop(inner);
                    break 'search Some(at);
                },
                label {
                    skipped += 1;
                    continue;
                });
            }
            println!("{value} is less");
        }
        break None;
    };
    println!("skipped {skipped}");
    found
}

/// A nested block, and an unsafe operation, which needs `unsafe` again.
unsafe fn nested(pointer: *const u8) -> u8 {
    let mut seen = 0;
    unsafe {
        asm!("jmp {}", label {
            seen += unsafe { *pointer };
            unsafe { asm!("jmp {}", label { seen += 10 }, options(nomem)) }
        }, options(nostack));
    }
    seen
}

fn main() {
    println!("{:?}", [5, 0, -5].map(sign));
    println!("{} {}", overflows(i32::MAX, 1), overflows(1, 2));
    println!("{} {}", divided(7), divided(8));
    println!("{:?} {:?}", next_bit(0), next_bit(0b101000));
    println!("{:?}", search(&[1, 9, 4, 2], 4));
    println!("{:?}", search(&[1, 9], 4));
    println!("{} {}", counted::count::<0>(), counted::count::<3>());
    println!("{}", unsafe { nested(&7) });
}
