//! `thread_local!` over a target with native thread-local storage: a value is
//! made at a thread's first use, and dropped when the thread ends, the last
//! registered first.
use std::cell::{Cell, RefCell};
use std::thread;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        print!("drop {} in {:?}", self.0, NAME.try_with(|name| name.borrow().clone()));
        match self.0 {
            // Its destructor has not run yet, or has.
            "constant" => print!(", lazy {}", LAZY.try_with(|_| ()).is_ok()),
            "lazy" => print!(", constant {}", CONSTANT.try_with(|_| ()).is_ok()),
            // A destructor may make a value of another key, which is dropped too.
            "early" => LATE.with(|late| print!(", makes {}", late.0)),
            // Its own key is no longer there.
            _ => print!(", itself {}", LATE.try_with(|_| ()).is_ok()),
        }
        println!(", {} drops", DROPS.replace(DROPS.get() + 1));
    }
}

thread_local! {
    // Nothing to drop: usable to the end.
    static DROPS: Cell<u32> = const { Cell::new(0) };
    static CONSTANT: Noisy = const { Noisy("constant") };
    static LAZY: Noisy = Noisy("lazy");
    static EARLY: Noisy = const { Noisy("early") };
    static LATE: Noisy = Noisy("late");
    static NAME: RefCell<String> = RefCell::new(first_name());
}

fn first_name() -> String {
    thread::current().name().unwrap_or("no name").to_string()
}

fn use_both() {
    CONSTANT.with(|value| print!("{} ", value.0));
    LAZY.with(|value| print!("{} ", value.0));
    NAME.with_borrow_mut(|name| name.push('!'));
    println!("in {}", NAME.take());
}

fn named(name: &str, body: impl FnOnce() + Send + 'static) {
    let thread = thread::Builder::new().name(name.to_string()).spawn(body);
    thread.unwrap().join().unwrap();
}

fn main() {
    named("both", use_both);
    named("late", || EARLY.with(|_| println!("early")));
    named("unused", || println!("{}", DROPS.get()));

    // Each thread starts from the initial value.
    let mut total = 0;
    thread::scope(|scope| {
        for step in 1..4 {
            let counted = scope.spawn(move || {
                DROPS.set(DROPS.get() + step);
                DROPS.get()
            });
            total += counted.join().unwrap();
        }
    });
    println!("{total} {}", DROPS.get());

    // The main thread's values go when `main` returns.
    use_both();
    println!("end");
}
