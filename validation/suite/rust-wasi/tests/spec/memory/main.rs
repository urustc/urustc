//! The memory of a module, conversions that saturate, and what the types that threads share do
//! in a program that has one.

use core::arch::wasm32::{memory_grow, memory_size};
use std::cell::{Cell, RefCell};
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::{Mutex, Once, OnceLock, RwLock, mpsc};

thread_local! {
    static COUNT: Cell<u32> = const { Cell::new(5) };
    static NAMES: RefCell<Vec<String>> = RefCell::new(vec!["first".to_string()]);
}

static TURNS: AtomicU64 = AtomicU64::new(u64::MAX - 1);
static SMALL: AtomicU8 = AtomicU8::new(250);
static LIST: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static TABLE: OnceLock<RwLock<String>> = OnceLock::new();
static ONCE: Once = Once::new();

fn saturated(x: f64) -> (i32, u32, i64, u8, i128) {
    (x as i32, x as u32, x as i64, x as u8, x as i128)
}

fn main() {
    let before = memory_size(0);
    println!("{}", memory_grow(0, 3) == before);
    println!("{}", memory_size(0) - before);
    // More than an address can name.
    println!("{}", memory_grow(0, 65536) == usize::MAX);
    let block = vec![1u8; 10 << 20];
    println!("{} {}", memory_size(0) - before >= 160, black_box(&block).iter().map(|&x| u32::from(x)).sum::<u32>());

    for x in [1e10, -1e10, f64::NAN, 3e40, -0.9] {
        println!("{:?}", saturated(black_box(x)));
    }

    // One thread still sees the order and the results of atomic operations.
    println!("{} {}", TURNS.fetch_add(3, SeqCst), TURNS.load(Acquire));
    println!("{} {}", SMALL.fetch_add(10, Relaxed), SMALL.fetch_sub(5, Relaxed));
    println!("{:?} {:?}", SMALL.compare_exchange(255, 7, AcqRel, Relaxed), SMALL.compare_exchange(1, 2, SeqCst, SeqCst));
    println!("{:?}", TURNS.fetch_update(SeqCst, SeqCst, |x| (x < 10).then_some(x * 5)));
    println!("{} {}", TURNS.fetch_max(1 << 40, Relaxed), TURNS.swap(9, Relaxed));
    let (flag, words) = (AtomicBool::new(true), AtomicUsize::new(6));
    println!("{} {}", flag.fetch_and(false, SeqCst), words.fetch_nand(3, SeqCst));
    println!("{} {:x}", flag.load(SeqCst), words.load(SeqCst));

    LIST.lock().unwrap().extend([1, 2, 3]);
    println!("{:?} {}", LIST.lock().unwrap(), LIST.try_lock().is_ok());
    TABLE.get_or_init(|| RwLock::new("table".into())).write().unwrap().push('!');
    ONCE.call_once(|| println!("once"));
    ONCE.call_once(|| println!("twice"));
    println!("{}", TABLE.get().unwrap().read().unwrap());
    let (send, receive) = mpsc::channel();
    send.send(5).unwrap();
    drop(send);
    println!("{:?}", receive.iter().collect::<Vec<u32>>());
    COUNT.set(COUNT.get() * 2);
    NAMES.with_borrow_mut(|names| names.push(COUNT.get().to_string()));
    println!("{:?}", NAMES.take());
}
