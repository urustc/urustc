// SPDX-License-Identifier: Apache-2.0
//! Ordered parser tables. A failed region drops only the entries it
//! introduced, in reverse insertion order. Index-bearing tables keep a
//! hole so a later insert cannot revive a stale index.
use super::*;
use crate::arena_slice::{ArenaSlice, Slice};
use crate::node::Node;

enum Entry<'a> {
    Row {
        slot: &'a Cell<u32>,
        list: usize,
        created: bool,
    },
    Record(usize),
    Definition(usize),
    Shared {
        id: u64,
        index: usize,
    },
}

struct Shared<B> {
    id: u64,
    entries: Vec<(u32, *mut B)>,
}

type SliceRows<K, A> = RefCell<Vec<Vec<(K, Slice<A>)>>>;
type TableTypes<K, A, D, B> = PhantomData<fn(K, A, D, B) -> (K, A, D, B)>;
/// The payloads in the two argument tables are immutable lists of A.
/// Rows carry plain metadata K. Definitions are D records and the scoped
/// list of shared values holds B nodes.
pub struct LinkedTables<'a, K: Copy, A, D, B> {
    records: RefCell<Vec<Slice<A>>>,
    rows: SliceRows<K, A>,
    definitions: RefCell<Vec<*mut D>>,
    shared: RefCell<Option<Shared<B>>>,
    next_list: Cell<u64>,
    undo: RefCell<Vec<Entry<'a>>>,
    active: Cell<bool>,
    _invariant: TableTypes<K, A, D, B>,
}

impl<'a, K: Copy, A, D, B> Fields for LinkedTables<'a, K, A, D, B> {
    type Saved = (bool, usize, usize);
    fn fresh() -> Self {
        Self {
            records: RefCell::new(Vec::new()),
            rows: RefCell::new(Vec::new()),
            definitions: RefCell::new(Vec::new()),
            shared: RefCell::new(None),
            next_list: Cell::new(0),
            undo: RefCell::new(Vec::new()),
            active: Cell::new(false),
            _invariant: PhantomData,
        }
    }
    fn rooted(&self, _: &Key) {
        self.records.borrow_mut().clear();
        self.rows.borrow_mut().clear();
        self.definitions.borrow_mut().clear();
        self.shared.replace(None);
        self.undo.borrow_mut().clear();
        self.active.set(false);
    }
    #[inline(always)]
    fn save(&self, _: &Key) -> Self::Saved {
        (
            self.active.replace(true),
            self.undo.borrow().len(),
            self.shared
                .borrow()
                .as_ref()
                .map_or(0, |list| list.entries.len()),
        )
    }
    #[inline(always)]
    fn kept(&self, _: &Key, saved: &Self::Saved) {
        self.active.set(saved.0);
    }
    #[inline(always)]
    fn restore(&self, _: &Key, saved: &Self::Saved, _: &StageCore<'_>, _: &Mark) {
        self.active.set(saved.0);
        if self.undo.borrow().len() > saved.1 {
            self.undo_to(saved.1);
        }
        // The list of an accepted reading is unlogged. The reading's
        // scope normally ends before an enclosing rollback. Even if a
        // caller keeps the list active, no node of the region may survive.
        if let Some(list) = self.shared.borrow_mut().as_mut() {
            for entry in list.entries.iter_mut().skip(saved.2) {
                entry.1 = ptr::null_mut();
            }
        }
    }
}

impl<'a, K: Copy, A, D, B> LinkedTables<'a, K, A, D, B> {
    #[inline(always)]
    fn log(&self, entry: Entry<'a>) -> Result<(), BadAlloc> {
        if self.active.get() {
            vector::push(&mut self.undo.borrow_mut(), entry)?;
        }
        Ok(())
    }
    #[cold]
    #[inline(never)]
    fn undo_to(&self, end: usize) {
        let mut undo = self.undo.borrow_mut();
        while undo.len() > end {
            match undo.pop().unwrap() {
                Entry::Row {
                    slot,
                    list,
                    created,
                } => {
                    let mut rows = self.rows.borrow_mut();
                    rows[list].pop();
                    if created {
                        rows.pop();
                        slot.set(0);
                    }
                }
                Entry::Record(index) => self.records.borrow_mut()[index] = Slice::none(),
                Entry::Definition(index) => self.definitions.borrow_mut()[index] = ptr::null_mut(),
                Entry::Shared { id, index } => {
                    if let Some(list) = self.shared.borrow_mut().as_mut()
                        && list.id == id
                        && let Some(entry) = list.entries.get_mut(index)
                    {
                        entry.1 = ptr::null_mut();
                    }
                }
            }
        }
    }
}

/// A borrow of the tables, no longer than the borrow of the handle.
pub struct Tables<'p, 's, 'a, K: Copy, A, D, B> {
    fields: &'p LinkedTables<'a, K, A, D, B>,
    _brand: PhantomData<fn(&'s ()) -> &'s ()>,
}

impl<'p, 's: 'p, 'a: 's, H: StageState + 's> Spec<'p, 's, ManagedStage<'a, H>> {
    #[inline(always)]
    pub fn tables<K: Copy + 'a, A: 'a, D: 'a, B: 'a>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h LinkedTables<'a, K, A, D, B>,
    ) -> Tables<'_, 's, 'a, K, A, D, B> {
        Tables {
            fields: self.field(select),
            _brand: PhantomData,
        }
    }

    pub fn with_shared_list<K: Copy + 'a, A: 'a, D: 'a, B: 'a, R>(
        &mut self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h LinkedTables<'a, K, A, D, B>,
        body: impl FnOnce(Spec<'_, 's, ManagedStage<'a, H>>) -> R,
    ) -> R {
        let fields = self.field(select);
        let id = fields.next_list.get().checked_add(1).unwrap();
        fields.next_list.set(id);
        let _restore = PutBack {
            cell: &fields.shared,
            saved: fields.shared.replace(Some(Shared {
                id,
                entries: Vec::new(),
            })),
        };
        body(self.rb())
    }

    pub fn with_window<K: Copy + 'a, A: 'a, D: 'a, B: 'a, R>(
        &mut self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h LinkedTables<'a, K, A, D, B>,
        logged: bool,
        body: impl for<'w> FnOnce(Spec<'_, 's, ManagedStage<'a, H>>, &mut Window<'w, 's, B>) -> R,
    ) -> R {
        let fields = self.field(select);
        let mut guard = PutBack {
            cell: &fields.shared,
            saved: fields.shared.take(),
        };
        let mut log = |id, index| {
            if logged {
                fields.log(Entry::Shared { id, index })?;
            }
            Ok(())
        };
        let mut window = Window {
            shared: guard.saved.as_mut(),
            log: &mut log,
            _brand: PhantomData,
        };
        body(self.rb(), &mut window)
    }
}

struct PutBack<'h, B> {
    cell: &'h RefCell<Option<Shared<B>>>,
    saved: Option<Shared<B>>,
}
impl<B> Drop for PutBack<'_, B> {
    fn drop(&mut self) {
        self.cell.replace(self.saved.take());
    }
}

type TableLifetimes<'w, 's> = PhantomData<fn(&'w (), &'s ()) -> (&'w (), &'s ())>;
/// The suspended list of a reading. Its loan cannot be exchanged with a
/// nested window, nor can a nested region store a node of its own in it.
pub struct Window<'w, 's, B> {
    shared: Option<&'w mut Shared<B>>,
    log: &'w mut dyn FnMut(u64, usize) -> Result<(), BadAlloc>,
    _brand: TableLifetimes<'w, 's>,
}
impl<'s, B: 's> Window<'_, 's, B> {
    pub fn at(&self, index: usize) -> Option<(u32, Option<Node<'s, B>>)> {
        let &(key, ptr) = self.shared.as_ref()?.entries.get(index)?;
        let node = if ptr.is_null() {
            None
        } else {
            // SAFETY: a non-null entry came from a shared node of the
            // current or an enclosing brand, or a kept region. Rollback
            // clears later entries before the arena rewind. A nested
            // region can only see this suspended list through this
            // window, whose brand cannot be shortened.
            Some(unsafe { Node::from_ptr(ptr) })
        };
        Some((key, node))
    }
    pub fn append(&mut self, key: u32, node: Node<'s, B>) -> Result<(), BadAlloc> {
        let Some(list) = self.shared.as_mut() else {
            return Ok(());
        };
        let index = list.entries.len();
        vector::push(&mut list.entries, (key, node.as_ptr()))?;
        if let Err(error) = (self.log)(list.id, index) {
            list.entries.pop();
            return Err(error);
        }
        Ok(())
    }
}

impl<'s, 'a: 's, K: Copy, A: 'a, D: 'a, B: 'a> Tables<'_, 's, 'a, K, A, D, B> {
    pub fn record_count(&self) -> usize {
        self.fields.records.borrow().len()
    }
    pub fn row_count(&self) -> usize {
        self.fields.rows.borrow().len()
    }
    pub fn definition_count(&self) -> usize {
        self.fields.definitions.borrow().len()
    }
    pub fn undo_count(&self) -> usize {
        self.fields.undo.borrow().len()
    }
    pub fn has_shared(&self) -> bool {
        self.fields.shared.borrow().is_some()
    }

    fn arguments(list: Slice<A>) -> ArenaSlice<'s, A> {
        // SAFETY: the list was inserted from an ArenaSlice at a live
        // handle's brand. A rewind past it removes the row or empties the
        // record before freeing any of its arguments.
        unsafe { ArenaSlice::from_raw_parts(list.as_ptr(), list.len()) }
    }

    pub fn record(&self, index: usize) -> ArenaSlice<'s, A> {
        Self::arguments(self.fields.records.borrow()[index])
    }
    pub fn row_len(&self, list: usize) -> usize {
        self.fields.rows.borrow()[list].len()
    }
    pub fn row(&self, list: usize, index: usize) -> (K, ArenaSlice<'s, A>) {
        let (key, list) = self.fields.rows.borrow()[list][index];
        (key, Self::arguments(list))
    }
    pub fn definition(&self, index: usize) -> Option<RefNode<'s, D>> {
        let ptr = *self.fields.definitions.borrow().get(index)?;
        // SAFETY: only published nodes enter the table. The entry is
        // emptied before a rewind of its region, or at the next root.
        unsafe { RefNode::from_nullable(ptr) }
    }
    pub fn push_definition(&self, definition: RefNode<'s, D>) -> Result<usize, BadAlloc> {
        let mut definitions = self.fields.definitions.borrow_mut();
        let index = definitions.len();
        vector::push(&mut definitions, definition.as_ptr())?;
        if let Err(error) = self.fields.log(Entry::Definition(index)) {
            definitions[index] = ptr::null_mut();
            return Err(error);
        }
        Ok(index)
    }
    pub fn push_record(&self, arguments: ArenaSlice<'s, A>) -> Result<usize, BadAlloc> {
        let mut records = self.fields.records.borrow_mut();
        let index = records.len();
        vector::push(&mut records, arguments.as_raw_slice())?;
        if let Err(error) = self.fields.log(Entry::Record(index)) {
            records[index] = Slice::none();
            return Err(error);
        }
        Ok(index)
    }
    pub fn push_row(
        &self,
        slot: &'a Cell<u32>,
        key: K,
        arguments: ArenaSlice<'s, A>,
    ) -> Result<(), BadAlloc> {
        let mut rows = self.fields.rows.borrow_mut();
        let created = slot.get() == 0;
        if created {
            vector::push(&mut rows, Vec::new())?;
            slot.set(rows.len() as u32);
        }
        let list = slot.get() as usize - 1;
        if let Err(error) = vector::push(&mut rows[list], (key, arguments.as_raw_slice())) {
            if created {
                rows.pop();
                slot.set(0);
            }
            return Err(error);
        }
        if let Err(error) = self.fields.log(Entry::Row {
            slot,
            list,
            created,
        }) {
            rows[list].pop();
            if created {
                rows.pop();
                slot.set(0);
            }
            return Err(error);
        }
        Ok(())
    }
}
