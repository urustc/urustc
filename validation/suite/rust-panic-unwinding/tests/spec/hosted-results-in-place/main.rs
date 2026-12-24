//! Every call here can panic, and most give a large result. A result is made
//! where it is wanted all the same: only a value that a panic must leave as
//! it was is replaced by a copy.

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Table {
    cells: [u32; 9],
}

thread_local!(static DROPPED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) });

/// A record that says when it is destroyed.
pub struct Record {
    id: u32,
    table: Table,
}

impl Drop for Record {
    fn drop(&mut self) {
        DROPPED.with(|d| d.borrow_mut().push(self.id));
    }
}

/// Panics for one number.
#[inline(never)]
fn pass(n: u32, bad: u32) -> u32 {
    assert_ne!(n, bad);
    n
}

#[inline(never)]
fn table(n: u32, bad: u32) -> Table {
    Table { cells: [pass(n, bad); 9] }
}

#[inline(never)]
fn record(id: u32, bad: u32) -> Record {
    Record { id, table: table(id, bad) }
}

/// The binding is the caller's object.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn u_named(n: u32, bad: u32) -> Table {
    let mut made = table(n, bad);
    made.cells[2] += pass(2, bad);
    made
}

/// So is what the first binding is moved to.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn u_moved(bad: u32) -> Record {
    let first = record(1, bad);
    pass(2, bad);
    let second = first;
    pass(3, bad);
    second
}

/// And what each arm makes.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn u_arms(kind: u32, bad: u32) -> Record {
    let made = match kind {
        0 => record(1, bad),
        _ => {
            let _guard = record(20, bad);
            record(2, bad)
        }
    };
    pass(3, bad);
    made
}

/// One object for each binding.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn u_two(bad: u32) -> u32 {
    let one = table(1, bad);
    let two = table(one.cells[0] + 1, bad);
    one.cells[3] + two.cells[4]
}

/// The caller sees the old table when the new one is not made.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn u_replaced(at: &mut Table, bad: u32) {
    *at = table(at.cells[0] + 1, bad);
}

/// The old record is destroyed once: by the assignment, or by the panic.
#[inline(never)]
fn reassigned(bad: u32) -> Record {
    let mut kept = record(1, bad);
    kept = record(2, bad);
    pass(3, bad);
    kept
}

/// Records made in a loop, some of which stay.
#[inline(never)]
fn looped(bad: u32) -> u32 {
    let mut last = record(10, bad);
    for id in 1..4 {
        let next = record(id, bad);
        if id == 2 {
            last = next;
        }
    }
    last.table.cells[8]
}

fn shown<T>(name: &str, make: impl FnOnce() -> T, show: impl Fn(&T) -> u32) {
    let result = catch_unwind(AssertUnwindSafe(make));
    let result = result.map(|made| show(&made)).ok();
    let dropped = DROPPED.with(|d| d.take());
    println!("{name}: {result:?}, dropped {dropped:?}");
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    println!("{:?} {}", u_named(5, 0), u_two(0));
    for bad in 0..5 {
        println!("panic at {bad}");
        shown("  moved", || u_moved(bad), |r| r.table.cells[7]);
        shown("  first arm", || u_arms(0, bad), |r| r.table.cells[7]);
        shown("  other arm", || u_arms(1, bad), |r| r.table.cells[7]);
        shown("  reassigned", || reassigned(bad), |r| r.table.cells[7]);
        shown("  looped", || looped(bad), |n| *n);
        let mut at = table(3, 0);
        let replaced = catch_unwind(AssertUnwindSafe(|| u_replaced(&mut at, bad)));
        println!("  replaced: {} {:?}", replaced.is_ok(), at.cells);
    }
}
