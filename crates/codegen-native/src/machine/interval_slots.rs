//! Translation of dev/src/machine/interval_slots.h.

use crate::compat::{BadAlloc, heap, vector};

#[derive(Default)]
pub struct IntervalSlots {
    free_: Vec<u32>,
    active_: Vec<(u32, u32)>,
}

impl IntervalSlots {
    pub fn assign<E: From<BadAlloc>>(
        &mut self,
        first: u32,
        last: u32,
        create: impl FnOnce() -> Result<u32, E>,
    ) -> Result<u32, E> {
        while let Some(&(end, id)) = self.active_.first() {
            if end >= first {
                break;
            }
            vector::push(&mut self.free_, id)?;
            heap::pop_heap(&mut self.active_, |a, b| a > b);
            self.active_.pop();
        }
        let id = match self.free_.pop() {
            Some(id) => id,
            None => create()?,
        };
        vector::push(&mut self.active_, (last, id))?;
        heap::push_heap(&mut self.active_, |a, b| a > b);
        Ok(id)
    }
}
