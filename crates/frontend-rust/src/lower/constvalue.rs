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
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::rc::Rc;

use super::data::Write;

/// A constant value, shared by the constants and objects that hold it.
#[derive(Clone, Default)]
pub(super) struct Value(Repr);

/// What a value holds. Most are a scalar or a pointer.
#[derive(Clone, Default)]
enum Repr {
    #[default]
    Empty,
    One(Write),
    Many(Rc<Held>),
}

struct Held {
    writes: Vec<Write>,
    /// How the parts of the value are found, once one is read.
    order: OnceCell<Order>,
}

impl Clone for Held {
    /// A copy to change, whose order is found again.
    fn clone(&self) -> Held {
        Held::new(self.writes.clone())
    }
}

impl Held {
    fn new(writes: Vec<Write>) -> Held {
        Held {
            writes,
            order: OnceCell::new(),
        }
    }
}

enum Order {
    /// The writes are in order.
    Kept,
    /// The same writes in order.
    Sorted(Value),
}

impl Value {
    pub(super) fn new(writes: Vec<Write>) -> Value {
        Value(match writes[..] {
            [] => Repr::Empty,
            [write] => Repr::One(write),
            _ => Repr::Many(Rc::new(Held::new(writes))),
        })
    }

    /// A value of one write.
    pub(super) fn one(write: Write) -> Value {
        Value(Repr::One(write))
    }

    /// A scalar of `bytes` bytes. Zero bits are not written.
    pub(super) fn scalar(bits: u128, bytes: u32) -> Value {
        Value(match bits {
            0 => Repr::Empty,
            _ => Repr::One(Write {
                offset: 0,
                bytes: bytes as u8,
                bits,
            }),
        })
    }

    /// The value with its writes sorted by offset.
    pub(super) fn sorted(&self) -> &Value {
        let Repr::Many(held) = &self.0 else {
            return self;
        };
        let order = held.order.get_or_init(|| {
            if disjoint(&held.writes) {
                return Order::Kept;
            }
            let mut writes = held.writes.clone();
            writes.sort_unstable_by_key(|w| w.offset);
            debug_assert!(disjoint(&writes));
            let sorted = Held::new(writes);
            let _ = sorted.order.set(Order::Kept);
            Order::Sorted(Value(Repr::Many(Rc::new(sorted))))
        });
        match order {
            Order::Kept => self,
            Order::Sorted(sorted) => sorted,
        }
    }

    /// Bytes `[offset, offset + size)`, relative to `offset`; `None` when
    /// that cuts a relocation.
    pub(super) fn part(&self, offset: u64, size: u64) -> Option<Value> {
        super::image::part(self.sorted(), offset, size)
    }

    /// The writes to change, this value's own from then on.
    pub(super) fn writes_mut(&mut self) -> &mut Vec<Write> {
        if !matches!(self.0, Repr::Many(_)) {
            self.0 = Repr::Many(Rc::new(Held::new(self.to_vec())));
        }
        let Repr::Many(held) = &mut self.0 else {
            unreachable!("the value was made shared")
        };
        let held = Rc::make_mut(held);
        held.order = OnceCell::new();
        &mut held.writes
    }

    pub(super) fn into_writes(self) -> Vec<Write> {
        match self.0 {
            Repr::Empty => Vec::new(),
            Repr::One(write) => vec![write],
            Repr::Many(held) => match Rc::try_unwrap(held) {
                Ok(held) => held.writes,
                Err(held) => held.writes.clone(),
            },
        }
    }

    /// Whether both are one value, not merely equal ones; those of one
    /// write are told apart by it alone.
    pub(super) fn is(&self, other: &Value) -> bool {
        match (&self.0, &other.0) {
            (Repr::Empty, Repr::Empty) => true,
            (Repr::One(a), Repr::One(b)) => a == b,
            (Repr::Many(a), Repr::Many(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// Equal values have the same writes in the same order.
impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        self.is(other) || self[..] == other[..]
    }
}

impl Eq for Value {}

impl Hash for Value {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self[..].hash(state);
    }
}

impl Deref for Value {
    type Target = [Write];

    fn deref(&self) -> &[Write] {
        match &self.0 {
            Repr::Empty => &[],
            Repr::One(write) => std::slice::from_ref(write),
            Repr::Many(held) => &held.writes,
        }
    }
}

/// Whether `writes` are in order: a value's never overlap.
fn disjoint(writes: &[Write]) -> bool {
    (writes.windows(2)).all(|w| w[0].offset + w[0].width() <= w[1].offset)
}
