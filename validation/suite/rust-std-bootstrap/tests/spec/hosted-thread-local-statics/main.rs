//! A `#[thread_local]` static is storage of the thread that uses it. The
//! type needs no `Sync`, and the address differs from thread to thread.
#![feature(thread_local)]

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

#[thread_local]
static WORDS: RefCell<Vec<String>> = RefCell::new(Vec::new());

#[thread_local]
static mut ROW: [u16; 4] = [1, 2, 3, 4];

#[thread_local]
static LIMIT: u8 = 7;

#[unsafe(no_mangle)]
#[thread_local]
static exported_level: Cell<i64> = Cell::new(-1);

unsafe extern "C" {
    #[link_name = "exported_level"]
    #[thread_local]
    static declared_level: Cell<i64>;
}

#[repr(align(64))]
struct Wide(Cell<u8>);

#[thread_local]
static WIDE: Wide = Wide(Cell::new(0));

fn count() -> u32 {
    #[thread_local]
    static CALLS: Cell<u32> = Cell::new(0);
    CALLS.set(CALLS.get() + 1);
    CALLS.get()
}

/// The addresses of several statics chosen by number.
fn chosen(at: usize) -> *const Cell<u8> {
    #[thread_local]
    static CELLS: [Cell<u8>; 2] = [Cell::new(b'a'), Cell::new(b'b')];
    #[thread_local]
    static C: Cell<u8> = Cell::new(b'c');
    #[thread_local]
    static D: Cell<u8> = Cell::new(b'd');
    match at {
        0 => &raw const CELLS[0],
        1 => &raw const CELLS[1],
        2 => &raw const C,
        3 => &raw const D,
        _ => &raw const WIDE.0,
    }
}

static FIRST: AtomicUsize = AtomicUsize::new(0);

fn work(name: &str) {
    WORDS.borrow_mut().push(name.to_string());
    let row = unsafe {
        ROW[1] += name.len() as u16;
        let row = &raw mut ROW;
        (*row)[3] *= 2;
        *row
    };
    exported_level.set(exported_level.get() * 3);
    let level = unsafe { declared_level.get() };
    println!("{name}: {:?} {row:?} {LIMIT} {level} {}", WORDS.borrow(), count() + count());

    let imported = (shared::visit(), shared::VISITS.get());
    let same = shared::address() == &raw const shared::VISITS as usize;
    println!("  {imported:?} {same} {} {}", shared::named::<u8>(), shared::named::<String>());

    WIDE.0.set(WIDE.0.get() + 60);
    let aligned = (&raw const WIDE as usize).is_multiple_of(64);
    let mut letters = String::new();
    for at in 0..5 {
        let cell = unsafe { &*chosen(at) };
        letters.push(cell.get() as char);
        cell.set(cell.get() + 1);
    }
    println!("  {letters:?} {aligned}");
}

fn main() {
    work("main");
    FIRST.store(&raw const WIDE as usize, Ordering::Release);
    thread::scope(|scope| {
        scope.spawn(|| {
            work("second");
            work("again");
            let first = FIRST.load(Ordering::Acquire) as *const Wide;
            let first = unsafe { (*first).0.get() };
            println!("  {first} {}", WIDE.0.get());
        });
    });
    work("last");
}
