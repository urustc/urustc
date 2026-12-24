//! Futures that this library makes and runs, and that its clients make too.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Says when it is dropped.
pub struct Permit(pub &'static str);

impl Drop for Permit {
    fn drop(&mut self) {
        println!("{} returned", self.0);
    }
}

pub async fn load(permit: Permit) -> usize {
    permit.0.len()
}

pub fn sum(left: Permit, right: Permit) -> impl Future<Output = usize> {
    async move { load(left).await + load(right).await }
}

pub struct Task<F> {
    pub name: &'static str,
    pub work: F,
}

pub fn task(permit: Permit) -> Task<impl Future<Output = usize>> {
    let name = permit.0;
    let work = load(permit);
    Task { name, work }
}

/// Runs a future that never waits.
pub fn run<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(output) => output,
        Poll::Pending => unreachable!(),
    }
}

pub fn run_all() -> usize {
    run(load(Permit("a"))) + run(sum(Permit("bc"), Permit("d"))) + run(task(Permit("e")).work)
}
