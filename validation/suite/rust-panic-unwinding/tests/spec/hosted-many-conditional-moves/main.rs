// A function owns 1,000 values and moves some of them on one branch only.
// A panic after the last one drops those left, each once, newest first.

use std::cell::{Cell, RefCell};
use std::hint::black_box;
use std::panic::{self, AssertUnwindSafe};

struct Log {
    made: Cell<u32>,
    taken: Cell<u32>,
    dropped: RefCell<Vec<u32>>,
}

struct Value<'a>(u32, &'a Log);

impl Drop for Value<'_> {
    fn drop(&mut self) {
        self.1.dropped.borrow_mut().push(self.0);
    }
}

fn make(log: &Log) -> Value<'_> {
    let number = log.made.get();
    log.made.set(number + 1);
    Value(number, log)
}

fn take(value: Value<'_>) {
    value.1.taken.set(value.1.taken.get() + 1);
}

macro_rules! one {
    ($log:ident) => {
        let value = make($log);
        if black_box(value.0) % 3 == 0 {
            take(value);
        }
    };
}

macro_rules! ten {
    ($each:ident $log:ident) => {
        $each!($log); $each!($log); $each!($log); $each!($log); $each!($log);
        $each!($log); $each!($log); $each!($log); $each!($log); $each!($log);
    };
}

macro_rules! tens {
    ($log:ident) => { ten!(one $log); };
}

macro_rules! hundreds {
    ($log:ident) => { ten!(tens $log); };
}

fn thousand(log: &Log, stop: bool) {
    ten!(hundreds log);
    if stop {
        panic!("stopped");
    }
}

fn main() {
    panic::set_hook(Box::new(|_| {}));
    for stop in [false, true] {
        let log = Log { made: Cell::new(0), taken: Cell::new(0), dropped: RefCell::default() };
        let result = panic::catch_unwind(AssertUnwindSafe(|| thousand(&log, black_box(stop))));
        let dropped = log.dropped.borrow();
        let left = &dropped[log.taken.get() as usize..];
        println!("{} {} {}", result.is_err(), log.made.get(), log.taken.get());
        println!("{} {:?} {:?}", dropped.len(), &left[..3], &left[left.len() - 3..]);
        println!("{}", left.iter().rev().is_sorted());
    }
}
