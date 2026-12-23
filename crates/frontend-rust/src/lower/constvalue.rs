//! The values constant evaluation computes.
//!
//! A value is shared, not copied: a constant's by every use of it, a
//! local's by the objects its borrows make. Its writes are in the order
//! its aggregates were built, which is not always that of their offsets (a
//! struct's fields are laid out by alignment). Reading a part of it looks
//! the part up in the writes by offset, sorted once per value: a constant
//! that is the base of many others (`CARD { name, ..BLANK }`) is passed over
//! once, not for each field each of them takes.

use std::cell::OnceCell;
use std::ops::Deref;
use std::rc::Rc;

use super::data::Write;

/// A constant value, shared by the constants and objects that hold it.
#[derive(Clone, Default)]
pub(super) struct Value(Rc<Held>);

#[derive(Clone, Default)]
struct Held {
    writes: Vec<Write>,
    /// How the parts of the value are found, once one is read.
    order: OnceCell<Order>,
}

#[derive(Clone)]
enum Order {
    /// The writes are in order.
    Kept,
    /// The same writes in order.
    Sorted(Value),
}

impl Value {
    pub(super) fn new(writes: Vec<Write>) -> Value {
        Value(Rc::new(Held {
            writes,
            order: OnceCell::new(),
        }))
    }

    /// The value with its writes sorted by offset.
    pub(super) fn sorted(&self) -> &Value {
        let order = self.0.order.get_or_init(|| {
            if disjoint(self) {
                return Order::Kept;
            }
            let mut writes = self.0.writes.clone();
            writes.sort_unstable_by_key(|w| w.offset);
            debug_assert!(disjoint(&writes));
            let sorted = Value::new(writes);
            let _ = sorted.0.order.set(Order::Kept);
            Order::Sorted(sorted)
        });
        match order {
            Order::Kept => self,
            Order::Sorted(sorted) => sorted,
        }
    }

    /// Bytes `[offset, offset + size)`, relative to `offset`; `None` when
    /// that cuts a relocation.
    pub(super) fn window(&self, offset: u64, size: u64) -> Option<Vec<Write>> {
        super::image::window(self.sorted(), offset, size)
    }

    /// The writes to change, this value's own from then on.
    pub(super) fn writes_mut(&mut self) -> &mut Vec<Write> {
        let held = Rc::make_mut(&mut self.0);
        held.order = OnceCell::new();
        &mut held.writes
    }

    pub(super) fn into_writes(self) -> Vec<Write> {
        Rc::unwrap_or_clone(self.0).writes
    }

    /// Whether both are one value, not merely equal ones.
    pub(super) fn is(&self, other: &Value) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Deref for Value {
    type Target = [Write];

    fn deref(&self) -> &[Write] {
        &self.0.writes
    }
}

/// Whether `writes` are in order: a value's never overlap.
fn disjoint(writes: &[Write]) -> bool {
    (writes.windows(2)).all(|w| w[0].offset + w[0].width() <= w[1].offset)
}
