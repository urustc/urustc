//! An address in an assembly block adds its terms in any order. The scale
//! stands before or after its register, and a constant can be a product.

use std::arch::asm;

/// The element at `index` and the one two places behind it.
fn pair(table: &[u64], index: usize) -> (u64, u64) {
    assert!(index + 2 < table.len());
    let (first, second);
    unsafe {
        asm!(
            "mov {first}, [{table} + 8*{index}]",
            "mov {second}, [{table} + {index}*8 + 2*8]",
            table = in(reg) table.as_ptr(),
            index = in(reg) index,
            first = out(reg) first,
            second = out(reg) second,
            options(readonly, nostack, preserves_flags),
        );
    }
    (first, second)
}

/// `5 * x + 7`, and `4 * x - 1`, which has no register without a scale.
fn sums(x: u64) -> (u64, u64) {
    let (a, b);
    unsafe {
        asm!(
            "lea {a}, [4 * {x} + {x} + 10 - 3]",
            "lea {b}, [4*{x} - 1]",
            x = in(reg) x,
            a = out(reg) a,
            b = out(reg) b,
            options(pure, nomem, nostack),
        );
    }
    (a, b)
}

/// The byte `FIELD` words and one more byte behind `x`.
fn field<const FIELD: usize>(x: usize) -> usize {
    let place;
    unsafe {
        asm!(
            "lea {place}, [(3 - 2) + {x} + {field}*8]",
            x = in(reg) x,
            place = out(reg) place,
            field = const FIELD,
            options(pure, nomem, nostack),
        );
    }
    place
}

fn main() {
    let table = [10, 11, 12, 13, 14, 15];
    println!("{:?} {:?}", pair(&table, 0), pair(&table, 3));
    println!("{:?}", sums(100));
    println!("{} {}", field::<0>(1000), field::<5>(1000));
}
