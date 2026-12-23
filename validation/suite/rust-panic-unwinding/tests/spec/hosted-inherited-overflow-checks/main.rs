//! The standard library's arithmetic checks overflow as the crate that
//! uses it does: in its closures, and through its inline functions.
use std::hint::black_box as opaque;
use std::panic;

fn run<T: std::fmt::Debug>(name: &str, call: impl FnOnce() -> T) {
    let result = panic::catch_unwind(panic::AssertUnwindSafe(call));
    println!("{name}: {:?}", result.ok());
}

fn main() {
    panic::set_hook(Box::new(|info| {
        println!("  {}", info.payload_as_str().unwrap());
    }));
    let bytes = opaque([200u8, 55]);
    let more = opaque([200u8, 56]);
    run("sum", || bytes.iter().sum::<u8>());
    run("sum", || more.iter().sum::<u8>());
    run("sum of values", || more.into_iter().sum::<u8>());
    run("product", || more.iter().product::<u8>());
    run("signed sum", || std::iter::repeat_n(opaque(100i8), 2).sum::<i8>());
    run("add", || std::ops::Add::add(opaque(200u8), 56));
    run("add references", || &opaque(200u8) + &opaque(56));
    run("add assign", || {
        let mut sum = opaque(200u8);
        sum += &opaque(56);
        sum
    });
    run("negate a reference", || -&opaque(i8::MIN));
    run("shift by a reference", || opaque(1u8) << &opaque(8u32));
    run("power", || opaque(20u8).pow(2));
    run("wrapping", || opaque(200u8).wrapping_add(56));
}
