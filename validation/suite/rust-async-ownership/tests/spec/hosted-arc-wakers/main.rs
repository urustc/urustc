//! An `Arc` of a type with `Wake` becomes a `Waker` that counts it.

use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::{Context, Poll, Wake, Waker};

struct Bell {
    rings: AtomicU32,
}

impl Wake for Bell {
    fn wake(self: Arc<Self>) {
        let before = self.rings.fetch_add(1, Ordering::Relaxed);
        println!("ring {}", before + 1);
    }
}

impl Drop for Bell {
    fn drop(&mut self) {
        println!("put away after {}", self.rings.load(Ordering::Relaxed));
    }
}

/// Wakes its task until `left` is zero.
async fn count(mut left: u32) -> &'static str {
    std::future::poll_fn(move |context| {
        if left == 0 {
            return Poll::Ready("done");
        }
        left -= 1;
        context.waker().wake_by_ref();
        Poll::Pending
    })
    .await
}

fn main() {
    let bell = Arc::new(Bell { rings: AtomicU32::new(0) });
    let waker: Waker = bell.clone().into();
    println!("held {}", Arc::strong_count(&bell));

    let mut context = Context::from_waker(&waker);
    let mut future = pin!(count(2));
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(word) => break println!("{word}"),
            Poll::Pending => println!("pending"),
        }
    }

    let second = waker.clone();
    println!("held {}", Arc::strong_count(&bell));
    second.wake();
    drop(waker);
    println!("held {}", Arc::strong_count(&bell));
}
