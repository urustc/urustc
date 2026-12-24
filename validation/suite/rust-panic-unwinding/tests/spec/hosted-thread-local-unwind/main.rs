//! A panic in a thread drops the values its `thread_local!` keys hold, as
//! the end of the thread's function does. A panic in an initializer leaves
//! the key without a value, and the next use tries again.
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};
use std::thread;

struct Entry(&'static str);

impl Drop for Entry {
    fn drop(&mut self) {
        println!("drop {} {}", self.0, thread::panicking());
    }
}

thread_local! {
    static TRIES: Cell<u32> = const { Cell::new(0) };
    static KEPT: Entry = Entry("kept");
    static FRAGILE: Entry = {
        TRIES.set(TRIES.get() + 1);
        assert!(TRIES.get() > 2, "try {}", TRIES.get());
        Entry("fragile")
    };
    static LIST: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

fn fragile() -> String {
    let found = catch_unwind(|| FRAGILE.with(|entry| entry.0));
    match found {
        Ok(name) => name.to_string(),
        Err(cause) => cause.downcast_ref::<String>().unwrap().clone(),
    }
}

fn main() {
    set_hook(Box::new(|_| println!("panic")));
    let ended = thread::spawn(|| {
        KEPT.with(|entry| {
            let _local = Entry("local");
            if entry.0 == "kept" {
                panic!("inside");
            }
        })
    });
    println!("{:?}", ended.join().unwrap_err().downcast_ref::<&str>());

    let ended = thread::spawn(|| format!("{}, {}, {}", fragile(), fragile(), fragile()));
    println!("{}", ended.join().unwrap());

    // The panic ends the borrow.
    let pushed = catch_unwind(AssertUnwindSafe(|| {
        LIST.with_borrow_mut(|list| {
            list.push(1);
            list[list.len()]
        })
    }));
    println!("{} {:?}", pushed.is_err(), LIST.take());
}
