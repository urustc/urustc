//! Every atomic operation and ordering, on each width that Armv8-A has, with the exclusive
//! loads and stores of the baseline and with the instructions of `lse`.
#![feature(integer_atomics)]

use std::fmt::Debug;
use std::sync::atomic::*;
use std::thread;

const LOADS: [Ordering; 3] = [Ordering::Relaxed, Ordering::Acquire, Ordering::SeqCst];
const STORES: [Ordering; 3] = [Ordering::Relaxed, Ordering::Release, Ordering::SeqCst];
const BOTH: [Ordering; 5] = [
    Ordering::Relaxed,
    Ordering::Acquire,
    Ordering::Release,
    Ordering::AcqRel,
    Ordering::SeqCst,
];

macro_rules! each_width {
    ($($run:ident $atomic:ident $int:ident;)*) => { $(
        #[inline(always)]
        fn $run(low: $int) -> impl Debug {
            let cell = $atomic::new(low);
            let mut seen = Vec::new();
            for order in STORES {
                cell.store(cell.load(Ordering::Relaxed) ^ 3, order);
            }
            for order in LOADS {
                seen.push(cell.load(order));
            }
            for order in BOTH {
                seen.push(cell.fetch_add(100, order));
                seen.push(cell.fetch_sub(29, order));
                seen.push(cell.fetch_and(!4, order));
                seen.push(cell.fetch_or(8, order));
                seen.push(cell.fetch_xor(0x55, order));
                seen.push(cell.fetch_nand(0x7e, order));
                seen.push(cell.fetch_max(3, order));
                seen.push(cell.fetch_min(77, order));
                seen.push(cell.swap(low, order));
                for failure in LOADS {
                    let now = cell.load(Ordering::Relaxed);
                    let fine = cell.compare_exchange(now, now ^ 1, order, failure);
                    assert_eq!(fine, Ok(now));
                    let not = cell.compare_exchange(now, 0, order, failure);
                    assert_eq!(not, Err(now ^ 1));
                    while cell.compare_exchange_weak(now ^ 1, now, order, failure).is_err() {}
                }
            }
            seen.iter().map(|value| *value as u128).fold(0u128, |sum, value| {
                sum.wrapping_mul(31).wrapping_add(value)
            })
        }
    )* };
}

each_width! {
    unsigned8 AtomicU8 u8;
    signed8 AtomicI8 i8;
    unsigned16 AtomicU16 u16;
    signed16 AtomicI16 i16;
    unsigned32 AtomicU32 u32;
    signed32 AtomicI32 i32;
    unsigned64 AtomicU64 u64;
    signed64 AtomicI64 i64;
    unsigned128 AtomicU128 u128;
    signed128 AtomicI128 i128;
}

#[inline(always)]
fn all() -> Vec<String> {
    vec![
        format!("{:x?} {:x?}", unsigned8(200), signed8(-100)),
        format!("{:x?} {:x?}", unsigned16(60000), signed16(-30000)),
        format!(
            "{:x?} {:x?}",
            unsigned32(4_000_000_000),
            signed32(-2_000_000_000)
        ),
        format!(
            "{:x?} {:x?}",
            unsigned64(u64::MAX - 5),
            signed64(i64::MIN + 9)
        ),
        format!(
            "{:x?} {:x?}",
            unsigned128(u128::MAX - 5),
            signed128(i128::MIN + 9)
        ),
    ]
}

#[target_feature(enable = "lse")]
fn with_lse() -> Vec<String> {
    all()
}

/// Passes a value through a pair of flags, and counts with threads that disagree.
fn threads() -> (usize, u64, u128) {
    static READY: AtomicBool = AtomicBool::new(false);
    static VALUE: AtomicUsize = AtomicUsize::new(0);
    static WIDE: AtomicU128 = AtomicU128::new(0);
    let counter = AtomicU64::new(0);
    let received = thread::scope(|scope| {
        let receiver = scope.spawn(|| {
            while !READY.load(Ordering::Relaxed) {
                std::hint::spin_loop();
            }
            fence(Ordering::Acquire);
            VALUE.load(Ordering::Relaxed)
        });
        VALUE.store(42, Ordering::Relaxed);
        fence(Ordering::Release);
        READY.store(true, Ordering::Relaxed);
        for step in 1..5 {
            let counter = &counter;
            scope.spawn(move || {
                for _ in 0..1000 {
                    counter.fetch_add(step, Ordering::Relaxed);
                    WIDE.fetch_add(u128::from(step) << 60, Ordering::SeqCst);
                }
            });
        }
        receiver.join().unwrap()
    });
    compiler_fence(Ordering::SeqCst);
    (received, counter.into_inner(), WIDE.load(Ordering::SeqCst))
}

fn main() {
    let lines = all();
    println!("{}", lines.join("\n"));
    if std::arch::is_aarch64_feature_detected!("lse") {
        assert_eq!(lines, unsafe { with_lse() });
    }
    println!("{:x?}", threads());
}
