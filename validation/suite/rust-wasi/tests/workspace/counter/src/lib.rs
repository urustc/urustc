//! A module without `main`: a host calls its functions.

use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static SEEN: RefCell<BTreeMap<u32, u64>> = const { RefCell::new(BTreeMap::new()) };
}

/// How often it was called with a number up to this one.
#[unsafe(no_mangle)]
pub extern "C" fn count(number: u32) -> u64 {
    SEEN.with_borrow_mut(|seen| {
        *seen.entry(number).or_default() += 1;
        seen.range(..=number).map(|(_, times)| times).sum()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn scaled(number: i64, scale: f64) -> f64 {
    println!("scaled {number} by {scale}");
    number as f64 * scale
}
