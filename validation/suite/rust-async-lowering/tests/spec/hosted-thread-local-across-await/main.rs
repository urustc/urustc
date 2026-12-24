//! A future can go on in another thread. Code after an `.await` uses the
//! `#[thread_local]` statics of the thread that runs it, whatever thread
//! ran the code before.
#![feature(thread_local)]

use std::cell::Cell;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;

#[thread_local]
static NUMBER: Cell<u32> = Cell::new(0);

#[thread_local]
static SEEN: [Cell<u32>; 2] = [const { Cell::new(0) }; 2];

struct Pause(bool);

impl Future for Pause {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        match std::mem::replace(&mut self.0, true) {
            true => Poll::Ready(()),
            false => Poll::Pending,
        }
    }
}

type Log = Arc<Mutex<Vec<(u32, u32)>>>;

async fn steps(log: Log) -> u32 {
    let mut sum = 0;
    for round in 0..3 {
        SEEN[0].set(SEEN[0].get() + 1);
        log.lock().unwrap().push((NUMBER.get(), SEEN[0].get()));
        Pause(false).await;
        SEEN[0].set(SEEN[0].get() + 10);
        log.lock().unwrap().push((NUMBER.get(), SEEN[0].get()));
        sum += NUMBER.get() * (round + 1);
    }
    sum
}

type Task = Pin<Box<dyn Future<Output = u32> + Send>>;

fn poll(mut task: Task) -> Result<u32, Task> {
    match task.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(sum) => Ok(sum),
        Poll::Pending => Err(task),
    }
}

fn main() {
    let log = Log::default();
    let mut task: Task = Box::pin(steps(log.clone()));
    NUMBER.set(100);
    for number in 1.. {
        let outcome = match number % 2 {
            0 => poll(task),
            _ => {
                let other = thread::spawn(move || {
                    NUMBER.set(number);
                    poll(task)
                });
                other.join().unwrap()
            }
        };
        match outcome {
            Ok(sum) => {
                println!("{sum} after {number} polls");
                break;
            }
            Err(pending) => task = pending,
        }
    }
    println!("{:?}", log.lock().unwrap());
}
