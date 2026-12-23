use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn main() {
    println!("{}", middle::lengths(&base::Row("four".to_string())));
    let (near, far) = (base::adder(5u64), middle::adder(6));
    println!("{}", [near(2), far(2)].iter().sum::<u64>());
    // One closure is one type in every crate, for each of its arguments.
    println!("{}", middle::identity(1) == middle::id(&base::adder(1u64)));
    println!("{}", middle::identity(1) == middle::id(&base::adder(1u32)));
    println!("{:?} {:?} {:?}", middle::texts(4), middle::bytes()(), base::repeater(1i8)());
    let mut chain = pin!(middle::chain("x"));
    match chain.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => println!("{value:?}"),
        Poll::Pending => println!("pending"),
    }
}
