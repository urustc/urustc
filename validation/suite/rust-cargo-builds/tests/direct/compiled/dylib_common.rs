use std::sync::atomic::{AtomicUsize, Ordering};
static N: AtomicUsize = AtomicUsize::new(0);
pub fn bump() -> usize { N.fetch_add(1, Ordering::Relaxed) }
