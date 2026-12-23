//! What an activation of the constant machine holds by number: its values,
//! places and locals.
//!
//! An activation sets few of its body's numbers when it takes one arm of a
//! large `match`, and most constants set all of theirs once. A table finds
//! an entry through an index of its numbers. A finished activation's tables
//! serve the next one, which takes over their storage: emptying one costs
//! what was set, not the size of the body.

use std::ops::Index;

use crate::names::NONE;

pub(super) struct Table<T> {
    /// Per number, the position of its entry in `entries`, or [`NONE`].
    index: Vec<u32>,
    entries: Vec<(u32, T)>,
}

impl<T> Default for Table<T> {
    fn default() -> Table<T> {
        Table {
            index: Vec::new(),
            entries: Vec::new(),
        }
    }
}

impl<T> Table<T> {
    fn position(&self, number: u32) -> Option<usize> {
        let at = *self.index.get(number as usize)?;
        (at != NONE).then_some(at as usize)
    }

    pub(super) fn get(&self, number: u32) -> Option<&T> {
        self.position(number).map(|at| &self.entries[at].1)
    }

    pub(super) fn contains(&self, number: u32) -> bool {
        self.position(number).is_some()
    }

    pub(super) fn insert(&mut self, number: u32, value: T) {
        match self.position(number) {
            Some(at) => self.entries[at].1 = value,
            None => self.push(number, value),
        }
    }

    /// The entry of `number`, `new()` when it has none.
    pub(super) fn get_or_insert_with(&mut self, number: u32, new: impl FnOnce() -> T) -> &mut T {
        let at = match self.position(number) {
            Some(at) => at,
            None => {
                self.push(number, new());
                self.entries.len() - 1
            }
        };
        &mut self.entries[at].1
    }

    fn push(&mut self, number: u32, value: T) {
        let number_at = number as usize;
        if number_at >= self.index.len() {
            self.index.resize(number_at + 1, NONE);
        }
        self.index[number_at] = self.entries.len() as u32;
        self.entries.push((number, value));
    }

    pub(super) fn remove(&mut self, number: u32) -> Option<T> {
        let at = self.position(number)?;
        self.index[number as usize] = NONE;
        let (_, value) = self.entries.swap_remove(at);
        if let Some(&(moved, _)) = self.entries.get(at) {
            self.index[moved as usize] = at as u32;
        }
        Some(value)
    }

    pub(super) fn clear(&mut self) {
        for (number, _) in self.entries.drain(..) {
            self.index[number as usize] = NONE;
        }
    }
}

impl<T> Index<u32> for Table<T> {
    type Output = T;

    fn index(&self, number: u32) -> &T {
        self.get(number).expect("a set number")
    }
}

#[cfg(test)]
mod tests {
    use super::Table;

    #[test]
    fn a_cleared_table_holds_nothing_of_its_last_use() {
        let mut table = Table::default();
        for number in [7, 0, 3] {
            table.insert(number, number * 10);
        }
        table.insert(3, 31);
        assert_eq!(table.remove(7), Some(70));
        assert_eq!(table.remove(7), None);
        assert_eq!((table[0], table[3]), (0, 31));
        *table.get_or_insert_with(7, || 71) += 1;
        assert_eq!(*table.get_or_insert_with(7, || 0), 72);
        table.clear();
        assert!([0, 3, 7, 8].iter().all(|&number| !table.contains(number)));
        table.insert(8, 80);
        assert_eq!((table.get(3), table.get(8)), (None, Some(&80)));
    }
}
