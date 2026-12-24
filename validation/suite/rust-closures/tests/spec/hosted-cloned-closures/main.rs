//! Containers clone their closures: a closure is `Clone` and `Copy` as its
//! captures are.

use std::cell::Cell;
use std::rc::Rc;

fn main() {
    // Without captures, and with a copied one.
    let add_one = |x: u32| x + 1;
    println!("{}", [add_one, add_one].clone()[1](4));
    let step = 3;
    let steps = vec![move |x: u32| x + step; 2];
    println!("{}", steps.clone()[0](steps.to_vec()[1](4)));

    // An owned capture is cloned with its closure.
    let word = String::from("ab");
    let repeated = move |count: usize| word.repeat(count);
    let mut all = vec![repeated];
    all.extend_from_slice(&all.clone());
    println!("{} {}", all[0](1), all[1](2));

    // A shared reference is copied, so every clone counts in one place.
    let calls = Cell::new(0);
    let count = || calls.set(calls.get() + 1);
    for call in [Some(count), None, Some(count)].clone() {
        call.into_iter().for_each(|call| call());
    }
    println!("{}", calls.get());

    // `make_mut` clones the shared closure.
    let shared = Rc::new(add_one);
    let mut own = Rc::clone(&shared);
    println!("{} {}", Rc::make_mut(&mut own)(6), Rc::strong_count(&shared));
}
