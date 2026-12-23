// Futures and coroutine-like iterators whose frames fit in a register: a
// frame is reached by its address, whatever its size.
//# bin main
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Later(bool);
impl Future for Later {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        Poll::Pending
    }
}
fn run<T>(future: impl Future<Output = T>) -> (T, u32) {
    let (mut future, mut polls) = (pin!(future), 1);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return (value, polls),
            Poll::Pending => polls += 1,
        }
    }
}
async fn empty() -> u8 {
    1
}
async fn one(x: u8) -> u8 {
    x + empty().await
}
async fn held(x: u16) -> u16 {
    Later(false).await;
    x + 1
}
async fn twice() -> u32 {
    Later(false).await;
    Later(false).await;
    3
}
async fn call<F: AsyncFn(u16) -> u16>(f: F) -> u16 {
    f(1).await + f(2).await
}

fn main() {
    println!("{:?} {:?} {:?} {:?}", run(empty()), run(one(4)), run(held(9)), run(twice()));
    let base = 10;
    println!("{:?}", run(call(async |x| held(x + base).await)));
    // An async closure whose bound nothing names.
    let own = async move |x: u16| x + base;
    println!("{:?}", run(async { own(1).await + own(2).await }));
}
//# output
(1, 1) (5, 1) (10, 2) (3, 3)
(25, 3)
(23, 1)
