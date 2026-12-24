//! A small open-addressing set whose rare paths are marked by calls of
//! `#[cold]` functions. A program that uses it compiles its generic code
//! with those marks.

use std::sync::atomic::{AtomicU32, Ordering};

/// Marks the path that calls it as a rare one, and does nothing.
#[cold]
#[inline(always)]
fn rare() {}

/// `usual`, which is mostly true.
#[inline(always)]
pub fn mostly(usual: bool) -> bool {
    if !usual {
        rare();
    }
    usual
}

static GROWN: AtomicU32 = AtomicU32::new(0);

/// How often a set has grown, this time too.
#[cold]
fn count_growth() -> u32 {
    GROWN.fetch_add(1, Ordering::Relaxed) + 1
}

/// The size after `slots`.
#[cold]
pub const fn larger(slots: usize) -> usize {
    slots * 2
}

/// What a set of `slots` says of itself.
#[cold]
#[inline]
pub fn describe(slots: usize) -> String {
    format!("{slots} slots, grown {} times", GROWN.load(Ordering::Relaxed))
}

pub struct Set<T> {
    slots: Vec<Option<T>>,
    used: usize,
}

impl<T: Copy + PartialEq> Set<T> {
    pub fn new() -> Self {
        Set { slots: vec![None; 4], used: 0 }
    }

    pub fn slots(&self) -> usize {
        self.slots.len()
    }

    /// The slot of `item`, or the first empty one from its place on.
    fn place(&self, item: T, hash: fn(T) -> usize) -> usize {
        let mut at = hash(item) % self.slots.len();
        while !mostly(self.slots[at].is_none_or(|other| other == item)) {
            at = (at + 1) % self.slots.len();
        }
        at
    }

    /// Whether `item` was new.
    pub fn insert(&mut self, item: T, hash: fn(T) -> usize) -> bool {
        if !mostly(self.used + 1 < self.slots.len()) {
            count_growth();
            let empty = vec![None; larger(self.slots.len())];
            for old in std::mem::replace(&mut self.slots, empty).into_iter().flatten() {
                let at = self.place(old, hash);
                self.slots[at] = Some(old);
            }
        }
        let at = self.place(item, hash);
        let new = self.slots[at].replace(item).is_none();
        self.used += usize::from(new);
        new
    }
}
