// Addresses of elements. A step with `add`, `sub` or an index stays inside its
// array, so that its scaling does not wrap; one with `wrapping_add` may leave
// it. A distance is a whole number of elements.
use std::hint::black_box;

#[derive(Clone, Copy)]
struct Wide([u32; 3]);

#[unsafe(no_mangle)]
#[inline(never)]
fn stepped(first: *const Wide, at: usize) -> u32 {
    unsafe { (*first.add(at)).0[1] }
}

#[unsafe(no_mangle)]
#[inline(never)]
fn stepped_back(end: *const Wide, by: usize) -> u32 {
    unsafe { (*end.sub(by)).0[2] }
}

#[unsafe(no_mangle)]
#[inline(never)]
fn indexed(rows: &[Wide], at: usize) -> u32 {
    rows[at].0[0]
}

/// The address goes around the address space and comes back.
#[unsafe(no_mangle)]
#[inline(never)]
fn around(first: *const Wide, away: usize) -> *const Wide {
    first.wrapping_add(away)
}

#[unsafe(no_mangle)]
#[inline(never)]
fn distance(end: *const Wide, first: *const Wide) -> isize {
    unsafe { end.offset_from(first) }
}

/// The length comes back from the two ends of the range.
#[unsafe(no_mangle)]
#[inline(never)]
fn length(rows: &[u64]) -> usize {
    let ends = rows.as_ptr_range();
    unsafe { ends.end.offset_from_unsigned(ends.start) }
}

/// A sum fits an `i32` here, and a `u64` only says so unsigned.
#[unsafe(no_mangle)]
#[inline(never)]
fn unchecked(a: i32, b: i32, c: u64, d: u64) -> (i32, u64) {
    unsafe { (a.unchecked_add(b), c.unchecked_add(d)) }
}

fn main() {
    let rows = black_box([Wide([1, 2, 3]), Wide([4, 5, 6]), Wide([7, 8, 9])]);
    let first = rows.as_ptr();
    let end = rows.as_ptr_range().end;
    println!("{} {}", stepped(first, 0), stepped(first, black_box(2)));
    println!("{} {}", stepped_back(end, 1), stepped_back(end, black_box(3)));
    println!("{}", indexed(&rows, black_box(1)));

    // 2^62 rows of 12 bytes are 3 * 2^64 bytes.
    let turned = around(first, black_box(1 << 62));
    println!("{}", turned == first);
    let far = around(first, black_box(usize::MAX));
    println!("{}", stepped(far.wrapping_add(2), 0));

    println!("{} {}", distance(end, first), distance(first, end));
    println!("{} {}", length(&[]), length(black_box(&[1; 7])));
    println!("{:?}", unchecked(-5, 3, u64::MAX / 2, 9));
}
