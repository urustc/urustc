//! A client uses the bounds of a library's `impl Trait` result and the loans
//! that it captures. The hidden type decides its size, how it is dropped and
//! whether it can move to another thread.
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => unreachable!(),
    }
}

fn main() {
    // `String` has several `as_ref`, the declared bound only one.
    println!("{}", shapes::text().as_ref().len());

    let list = [1, 2, 3];
    let larger = {
        let limit = 1;
        shapes::larger(&list, &limit)
    };
    println!("{:?} {:?}", larger.collect::<Vec<_>>(), wrappers::sums(&list).collect::<Vec<_>>());

    let mut add = shapes::adder(1);
    println!("{} {}", add(1), std::mem::size_of_val(&add));
    add = shapes::adder(2);
    println!("{}", add(1));

    let pair = wrappers::pair("moved");
    std::thread::spawn(move || println!("{pair:?}")).join().unwrap();
    let named = shapes::named("kept");
    println!("{:?}", named.clone());

    println!("{}", run(wrappers::lengths(&["a", "bcd"])));
}
