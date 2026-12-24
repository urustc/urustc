//! A borrow of a promotable library function's call lives for the whole
//! program, also when the library has compiled that function itself.

use std::task::{RawWaker, RawWakerVTable, Waker};

fn largest() -> &'static u32 {
    &u32::max_value()
}

fn table<T: 'static>() -> &'static RawWakerVTable {
    unsafe fn copy<T: 'static>(data: *const ()) -> RawWaker {
        println!("clone of {} bytes", size_of::<T>());
        RawWaker::new(data, table::<T>())
    }
    unsafe fn finish<T>(_: *const ()) {
        println!("finish {} bytes", size_of::<T>());
    }
    &RawWakerVTable::new(copy::<T>, finish::<T>, finish::<T>, finish::<T>)
}

/// Writes over the stack that the functions above used.
fn overwrite(n: u32) -> u32 {
    let numbers = [n; 200];
    numbers.iter().sum()
}

fn main() {
    let (number, methods) = (largest(), table::<u64>());
    println!("{}", overwrite(7));
    println!("{number}");

    // SAFETY: the table's functions do not use the data pointer.
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), methods)) };
    println!("{}", overwrite(8));
    let second = waker.clone();
    println!("{}", overwrite(9));
    second.wake();
    println!("{}", waker.will_wake(&waker));
}
