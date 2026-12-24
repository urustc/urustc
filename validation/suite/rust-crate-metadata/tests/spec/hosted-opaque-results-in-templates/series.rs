//! Generic functions that call functions with `impl Trait` results. A client
//! that makes an instance of `sum` calls `adder`, whose result it never names.

/// Adds each value to `total`.
fn adder<T: Into<u64>>(total: &mut u64) -> impl FnMut(T) {
    move |value| *total += value.into()
}

pub fn sum<T: Into<u64>>(values: impl Iterator<Item = T>) -> u64 {
    let mut total = 0;
    values.for_each(adder(&mut total));
    total
}

/// Makes `sum` and `adder` for `u8` here, with another iterator type.
pub fn sum_of_bytes(bytes: Vec<u8>) -> u64 {
    sum(bytes.into_iter())
}

/// Has no type parameter, so only this crate compiles it.
fn evens(end: u32) -> impl Iterator<Item = u32> {
    (0..end).map(|n| n * 2)
}

/// The result is part of a pair, and holds another function's result.
fn numbered(end: u32) -> (usize, impl Iterator<Item = (usize, u32)>) {
    (end as usize, evens(end).enumerate())
}

pub fn visit<F: FnMut(usize, u32)>(end: u32, mut visit: F) -> usize {
    let (count, numbered) = numbered(end);
    numbered.for_each(|(at, n)| visit(at, n));
    count
}

pub fn visit_none() -> usize {
    visit(0, |_, _| {})
}
