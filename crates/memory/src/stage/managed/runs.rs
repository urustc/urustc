// SPDX-License-Identifier: Apache-2.0
//! A queue paired with an arena of copied runs. Queue entries survive
//! region rollback only when the corresponding runs do. An unqueued run
//! also carries the pool's rewind count and is rejected after a rewind.
//! Replays are scoped, and a reader only copies a token of the active run.

use super::*;
use crate::arena_slice::Slice;

#[derive(Clone, Copy)]
struct Span<T: Copy> {
    tokens: Slice<T>,
    origin: u64,
}

type RunBrand<'s, T> = PhantomData<fn(&'s (), T) -> (&'s (), T)>;
/// An unpublished run, invariant in the current brand. It cannot escape
/// through a kept result or be supplied to another pool.
pub struct Run<'s, T: Copy> {
    // These bits can outlive a rewind. Construct a live slice only
    // after the owner and epoch checks succeed at publication.
    data: *mut T,
    len: u32,
    origin: u64,
    owner: *const (),
    epoch: u64,
    _invariant: RunBrand<'s, T>,
}
impl<T: Copy> Run<'_, T> {
    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.len
    }
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    #[inline(always)]
    pub fn origin(&self) -> u64 {
        self.origin
    }
}

/// A run arena and the queue that holds references into it.
pub struct RunQueue<R, M: Copy, T: Copy> {
    queue: LateQueue<R, (Span<T>, M)>,
    arena: RefCell<Arena>,
    epoch: Cell<u64>,
    current: Cell<Option<Span<T>>>,
}
impl<R, M: Copy, T: Copy> RunQueue<R, M, T> {
    pub fn bytes_reserved(&self) -> usize {
        self.arena.borrow().bytes_reserved()
    }

    fn rewind(&self, mark: &Mark) {
        self.epoch.set(self.epoch.get().checked_add(1).unwrap());
        // SAFETY: only rollback of the innermost region or a scoped run
        // rewind calls this private function. Each uses its own reachable
        // mark and has dropped or drained the corresponding queue suffix.
        // A remaining replay belongs to an enclosing scope. Escaped run
        // handles fail the epoch check before they can be used.
        unsafe { self.arena.borrow_mut().rewind(mark) };
    }
}
impl<R, M: Copy, T: Copy> Fields for RunQueue<R, M, T> {
    type Saved = ((usize, usize), Mark);
    fn fresh() -> Self {
        Self {
            queue: LateQueue::fresh(),
            arena: RefCell::new(Arena::new()),
            epoch: Cell::new(0),
            current: Cell::new(None),
        }
    }
    fn rooted(&self, key: &Key) {
        self.queue.rooted(key);
        self.current.set(None);
    }
    #[inline(always)]
    fn save(&self, key: &Key) -> Self::Saved {
        (self.queue.save(key), self.arena.borrow().mark())
    }
    #[inline(always)]
    fn restore(&self, key: &Key, saved: &Self::Saved, core: &StageCore<'_>, mark: &Mark) {
        self.queue.restore(key, &saved.0, core, mark);
    }
    #[inline(always)]
    fn rewind_runs(&self, _: &Key, saved: &Self::Saved) {
        self.rewind(&saved.1);
    }
    #[inline(always)]
    fn kept(&self, key: &Key, saved: &Self::Saved) {
        self.queue.kept(key, &saved.0);
    }
}

/// The current replay, accessed on each observation. Does not expose any
/// reference into the run arena.
pub struct RunSlot<T: Copy>(Cell<Option<Span<T>>>);
impl<T: Copy> Default for RunSlot<T> {
    fn default() -> Self {
        Self(Cell::new(None))
    }
}
impl<T: Copy> RunSlot<T> {
    #[inline(always)]
    pub fn token(&self, index: u32) -> Option<T> {
        self.0.get()?.tokens.get(index).copied()
    }
}

pub struct Runs<'p, 's, R, M: Copy, T: Copy> {
    store: &'p RunQueue<R, M, T>,
    _brand: PhantomData<fn(&'s ()) -> &'s ()>,
}

impl<'p, 's: 'p, 'a: 's, H: StageState + 's> Spec<'p, 's, ManagedStage<'a, H>> {
    #[inline(always)]
    pub fn runs<R: 'a, M: Copy + 'a, T: Copy + 'a>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h RunQueue<R, M, T>,
    ) -> Runs<'_, 's, R, M, T> {
        Runs {
            store: self.field(select),
            _brand: PhantomData,
        }
    }

    /// Snapshot the run pool around a class. An explicit rewind requires
    /// the suffix to have been drained. No callback can pop the prefix and
    /// substitute a run from inside this scope.
    pub fn with_run_scope<R: 'a, M: Copy + 'a, T: Copy + 'a, V, E>(
        &mut self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h RunQueue<R, M, T>,
        body: impl FnOnce(Spec<'_, 's, ManagedStage<'a, H>>) -> Result<(V, bool), E>,
    ) -> Result<V, E> {
        let store = self.field(select);
        let (floor, mark) = store.save(&KEY);
        struct Restore<'p>(&'p Cell<usize>, usize);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.0.set(self.1);
            }
        }
        let _restore = Restore(&store.queue.floor, floor.0);
        let (value, rewind) = body(self.rb())?;
        if rewind {
            assert!(
                store.queue.entries.borrow().len() <= floor.1,
                "queued run left at rewind"
            );
            store.rewind(&mark);
        }
        Ok(value)
    }

    pub fn with_replay<R: 'a, M: Copy + 'a, T: Copy + 'a, V>(
        &mut self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h RunQueue<R, M, T>,
        slot: &RunSlot<T>,
        run: &Run<'s, T>,
        body: impl FnOnce(Spec<'_, 's, ManagedStage<'a, H>>) -> V,
    ) -> V {
        let store = self.field(select);
        let pool = Runs {
            store,
            _brand: PhantomData,
        };
        let span = pool.checked_span(run);
        struct Restore<'p, T: Copy>(&'p Cell<Option<Span<T>>>, Option<Span<T>>);
        impl<T: Copy> Drop for Restore<'_, T> {
            fn drop(&mut self) {
                self.0.set(self.1);
            }
        }
        let _restore = Restore(&store.current, store.current.replace(Some(span)));
        let _restore_slot = Restore(&slot.0, slot.0.replace(Some(span)));
        body(self.rb())
    }
}

impl<'s, R: 's, M: Copy, T: Copy> Runs<'_, 's, R, M, T> {
    fn handle(&self, data: *mut T, len: u32, origin: u64) -> Run<'s, T> {
        Run {
            data,
            len,
            origin,
            owner: ptr::from_ref(self.store).cast(),
            epoch: self.store.epoch.get(),
            _invariant: PhantomData,
        }
    }
    fn checked_span(&self, run: &Run<'s, T>) -> Span<T> {
        assert_eq!(
            run.owner,
            ptr::from_ref(self.store).cast(),
            "foreign run queue"
        );
        assert_eq!(run.epoch, self.store.epoch.get(), "run held across rewind");
        // SAFETY: a handle describes a fresh arena copy, an in-range
        // subrun of the active replay or a queue entry. The pool has not
        // rewound since that copy or read. This private span lives only
        // in the queue or the replay guard, both cleared before the
        // corresponding storage is freed.
        let tokens = unsafe { Slice::from_raw_parts(run.data, run.len) };
        Span {
            tokens,
            origin: run.origin,
        }
    }
    pub fn copy(&self, tokens: &[T], origin: u64) -> Result<Run<'s, T>, BadAlloc> {
        let len = u32::try_from(tokens.len()).map_err(|_| BadAlloc)?;
        let elements = self.store.arena.borrow_mut().copy_elements(tokens)?;
        Ok(self.handle(elements, len, origin))
    }
    pub fn subrun(&self, begin: u32, end: u32) -> Option<Run<'s, T>> {
        let parent = self.store.current.get()?;
        let tokens = parent.tokens.subrange(begin, end)?;
        Some(self.handle(
            tokens.as_ptr(),
            tokens.len(),
            parent.origin.wrapping_add(u64::from(begin)),
        ))
    }
    #[inline(always)]
    pub fn bytes_reserved(&self) -> usize {
        self.store.arena.borrow().bytes_reserved()
    }
    #[inline(always)]
    pub fn rewinds(&self) -> u64 {
        self.store.epoch.get()
    }
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.store.queue.entries.borrow().len()
    }
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn push(
        &self,
        token: &LateRecord<'s, R>,
        run: &Run<'s, T>,
        metadata: M,
    ) -> Result<(), BadAlloc> {
        let span = self.checked_span(run);
        vector::push(
            &mut self.store.queue.entries.borrow_mut(),
            (NonNull::from(token.record()), (span, metadata)),
        )
    }
    pub fn get(&self, index: usize) -> (LateRecord<'s, R>, Run<'s, T>, M) {
        let queue = &self.store.queue;
        assert!(
            index >= queue.floor.get(),
            "run belongs to an enclosing region"
        );
        let (record, (span, metadata)) = queue.entries.borrow()[index];
        // SAFETY: queue insertion took the token at this brand or a nested
        // region kept into it. A prefix is inaccessible during every nested
        // region, and rollback removes the entire suffix before rewinding
        // the arena that owns the token.
        let token = unsafe { LateRecord::from_raw(record) };
        (
            token,
            self.handle(span.tokens.as_ptr(), span.tokens.len(), span.origin),
            metadata,
        )
    }
    pub fn truncate(&self, len: usize) {
        assert!(
            len >= self.store.queue.floor.get(),
            "protected run queue prefix"
        );
        self.store.queue.entries.borrow_mut().truncate(len);
    }
}
