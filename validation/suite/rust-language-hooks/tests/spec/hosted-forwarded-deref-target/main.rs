//! The `Target` of a `Deref` implementation can be the target of the wrapped
//! value: `Logged<Box<T>>` dereferences to `T`. Method and field lookup go
//! through it while the number inside still has no type.
use std::ops::{Deref, DerefMut};

struct Logged<P>(P);

impl<P: Deref> Deref for Logged<P> {
    type Target = P::Target;
    fn deref(&self) -> &P::Target {
        &self.0
    }
}

impl<P: DerefMut> DerefMut for Logged<P> {
    fn deref_mut(&mut self) -> &mut P::Target {
        &mut self.0
    }
}

struct Slot<T> {
    value: T,
}

impl<T> Slot<T> {
    fn get(&self) -> &T {
        &self.value
    }
    fn set(&mut self, value: T) {
        self.value = value;
    }
}

fn main() {
    let mut slot = Logged(Logged(Box::new(Slot { value: 3 })));
    println!("{}", slot.get());
    slot.set(4u8);
    println!("{}", slot.value);

    let maybe = Logged(&Some(5));
    println!("{} {:?}", maybe.is_some(), maybe.map(|n: u16| n + 1));

    let list = Logged(Box::new(vec![7, 9]));
    println!("{} {:?}", list.len(), list.iter().max());
    let _: u8 = list[0];
}
