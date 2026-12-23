// A library's future that is polled again after its end, or after it
// panicked, panics at its body in the library.

use std::panic::{self, AssertUnwindSafe};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn poll_twice(name: &str, future: impl Future<Output = i32>) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    for _ in 0..2 {
        let poll = AssertUnwindSafe(|| future.as_mut().poll(&mut context));
        match panic::catch_unwind(poll) {
            Ok(Poll::Ready(value)) => println!("{name}: {value}"),
            Ok(Poll::Pending) => println!("{name}: pending"),
            Err(_) => println!("{name}: caught"),
        }
    }
}

fn main() {
    panic::set_hook(Box::new(|info| {
        let place = info.location().unwrap();
        let text = info.payload_as_str().unwrap();
        println!("{text} at {}:{}", place.line(), place.column());
    }));
    poll_twice("doubled", steps::doubled(21));
    poll_twice("picked", steps::picked(vec![4, 5], 1));
    poll_twice("nothing", steps::picked(vec![4, 5], 2));
}
