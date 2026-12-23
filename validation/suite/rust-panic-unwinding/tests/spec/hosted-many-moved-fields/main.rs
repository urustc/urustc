// One value has 1,000 owning fields. Some are moved out, each on one branch
// only. A panic after any of them drops the fields that are left, in order.

use std::cell::{Cell, RefCell};
use std::panic::{self, AssertUnwindSafe};

#[derive(Default)]
struct Log {
    calls: Cell<u32>,
    dropped: RefCell<Vec<u32>>,
}

struct Value<'a>(u32, &'a Log);

impl Drop for Value<'_> {
    fn drop(&mut self) {
        self.1.dropped.borrow_mut().push(self.0);
    }
}

struct Ten<T> { a: T, b: T, c: T, d: T, e: T, f: T, g: T, h: T, i: T, j: T }

fn ten<T>(mut make: impl FnMut() -> T) -> Ten<T> {
    Ten {
        a: make(), b: make(), c: make(), d: make(), e: make(),
        f: make(), g: make(), h: make(), i: make(), j: make(),
    }
}

// Takes every third value, and panics at one call.
fn wanted(log: &Log, stop: u32) -> bool {
    let call = log.calls.replace(log.calls.get() + 1);
    assert!(call != stop);
    call % 3 == 0
}

macro_rules! each_field {
    ($each:ident $log:ident $stop:ident $($value:tt)*) => {
        $each!($log $stop $($value)*.a); $each!($log $stop $($value)*.b);
        $each!($log $stop $($value)*.c); $each!($log $stop $($value)*.d);
        $each!($log $stop $($value)*.e); $each!($log $stop $($value)*.f);
        $each!($log $stop $($value)*.g); $each!($log $stop $($value)*.h);
        $each!($log $stop $($value)*.i); $each!($log $stop $($value)*.j);
    };
}

macro_rules! take {
    ($log:ident $stop:ident $($value:tt)*) => {
        if wanted($log, $stop) {
            drop($($value)*);
        }
    };
}

macro_rules! tens {
    ($($value:tt)*) => { each_field!(take $($value)*); };
}

macro_rules! hundreds {
    ($($value:tt)*) => { each_field!(tens $($value)*); };
}

fn thousand(log: &Log, stop: u32, value: Ten<Ten<Ten<Value<'_>>>>) {
    each_field!(hundreds log stop value);
}

fn main() {
    panic::set_hook(Box::new(|_| {}));
    for stop in [0, 10, 995, 2000] {
        let log = Log::default();
        let mut made = 0;
        let mut make = || {
            made += 1;
            Value(made - 1, &log)
        };
        let value = ten(|| ten(|| ten(&mut make)));
        let result = panic::catch_unwind(AssertUnwindSafe(|| thousand(&log, stop, value)));
        let dropped = log.dropped.borrow();
        let left = &dropped[stop.min(1000).div_ceil(3) as usize..];
        println!("{} {} {}", result.is_err(), dropped.len(), left.is_sorted());
        println!("{:?} {:?}", &left[..5], &left[left.len() - 3..]);
    }
}
