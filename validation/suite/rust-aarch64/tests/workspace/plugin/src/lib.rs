//! A shared object that a running program loads. Neither its statics nor
//! those of `std` in it have a fixed distance from a thread's pointer.

use std::cell::{Cell, RefCell};

thread_local! {
    static TOTAL: Cell<u64> = const { Cell::new(5) };
    static NAMES: RefCell<Vec<String>> = RefCell::new(vec!["first".to_string()]);
}

#[unsafe(no_mangle)]
pub extern "C" fn plugin_add(number: u64) -> u64 {
    TOTAL.set(TOTAL.get() * 3 + number);
    TOTAL.get()
}

/// The arguments and `scale` stay in registers while the address is computed.
#[unsafe(no_mangle)]
pub extern "C" fn plugin_mix(
    a: u64,
    b: u64,
    c: u64,
    d: u64,
    e: u64,
    f: u64,
    g: u64,
    scale: f64,
) -> f64 {
    let total = TOTAL.get();
    let mixed = a ^ (b << 1) ^ (c << 2) ^ (d << 3) ^ (e << 4) ^ (f << 5) ^ (g << 6);
    (mixed * total) as f64 * scale
}

#[unsafe(no_mangle)]
pub extern "C" fn plugin_name(number: u64) -> usize {
    NAMES.with_borrow_mut(|names| {
        names.push(format!("{number:?}"));
        names.iter().map(String::len).sum()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn plugin_threads() -> u64 {
    let threads = [1, 2, 3].map(|number| std::thread::spawn(move || plugin_add(number)));
    threads
        .into_iter()
        .map(|thread| thread.join().unwrap())
        .sum()
}

/// The C library holds the variables, which is another shared object.
#[unsafe(no_mangle)]
pub extern "C" fn plugin_variables() -> usize {
    std::env::vars_os().count()
}

/// More values are alive around each address than a function has registers
/// that calls preserve.
#[unsafe(no_mangle)]
pub extern "C" fn plugin_many(seed: u64) -> u64 {
    let numbers: [u64; 28] = std::array::from_fn(|at| seed.wrapping_mul(at as u64 * 2 + 3));
    many(std::hint::black_box(&numbers))
}

#[inline(never)]
fn many(numbers: &[u64; 28]) -> u64 {
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, rest @ ..] = *numbers;
    let [h, i, j, k, l, m, n, rest @ ..] = rest;
    let [o, p, q, r, s, t, u, v, w, x, y, z, first, last] = rest;
    if a & 1 == 0 {
        b = b.wrapping_add(h ^ o);
    } else {
        c = c.rotate_left(3) ^ TOTAL.get();
    }
    if b & 1 == 0 {
        d = d.wrapping_add(i ^ p);
    } else {
        e = e.rotate_left(5) ^ TOTAL.get();
    }
    if e & 1 == 0 {
        f = f.wrapping_add(j ^ q);
    } else {
        g = g.rotate_left(7) ^ TOTAL.get();
    }
    a = a.wrapping_add(TOTAL.get());
    let all = [
        a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r, s, t, u, v, w, x, y, z, first, last,
    ];
    all.iter().fold(0, |sum, next| sum.rotate_left(5) ^ next)
}
