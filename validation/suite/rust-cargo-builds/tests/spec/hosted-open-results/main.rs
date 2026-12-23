//! The use of a result decides the argument it was made with.
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};
use tasks::{constant, later, ready};

fn run<F: Future>(task: F) -> F::Output {
    match pin!(task).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the tasks never wait"),
    }
}

async fn values() -> (u8, Option<u16>, Vec<i64>, usize) {
    let number = later(200 + 45);
    let byte: u8 = number.await;
    (byte, later(None).await, ready(Vec::new()).await, size_of_val(&later(1).await))
}

fn main() {
    println!("{:?}", run(values()));
    let nine = constant(9);
    let object: &dyn Fn(u64) -> u64 = &nine;
    println!("{} {}", object(1), size_of_val(object));
    let task: Pin<Box<dyn Future<Output = u16>>> = Box::pin(later(7));
    println!("{} {}", size_of_val(&*task) >= 2, run(task));
}
