//! A `dyn Fn` object made from another crate's constructor or function.
//! The client compiles some of these items itself (a constructor, an
//! `#[inline]` function) and calls the library's code for the others.

use orders::{Distance, Order, next, previous};

type Declare = Box<dyn Fn(Vec<(u8, u8)>) -> Order>;

fn declaration(attacking: bool) -> Declare {
    match attacking {
        true => Box::new(Order::Attack),
        false => Box::new(Order::Block),
    }
}

fn twice(f: &dyn Fn(u32) -> u32, x: u32) -> u32 {
    f(f(x))
}

fn main() {
    println!("{:?}", declaration(true)(vec![(1, 2)]));
    println!("{:?}", declaration(false)(Vec::new()));

    let once: Box<dyn FnOnce(u32) -> Order> = Box::new(Order::Wait);
    println!("{:?}", once(7));

    let mut measure: Box<dyn FnMut(f64, &'static str) -> Distance> = Box::new(Distance);
    let near = measure(4.5, "km");
    let doubled: &dyn Fn(Distance) -> Distance = &Distance::doubled;
    let far: &dyn Fn(&Distance) -> bool = &Distance::is_far;
    println!("{:?} {}", near, far(&near));
    println!("{:?}", doubled(doubled(near)));

    println!("{} {}", twice(&next, 5), twice(&previous, 5));

    // The same constructor as a generic argument, a pointer and an object.
    let waits: Vec<Order> = [1, 2].into_iter().map(Order::Wait).collect();
    let pointer: fn(u32) -> Order = Order::Wait;
    let object: &dyn Fn(u32) -> Order = &Order::Wait;
    println!("{}", waits == [pointer(1), object(2)]);
}
