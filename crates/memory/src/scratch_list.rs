//! List storage primitives: the syntax scratch stack and the inline-first
//! SmallList owner from the support library.

use super::arena_h::{Arena, MonotonicArena};
use super::arena_slice::{ArenaSlice, Slice};
use super::node::{Child, DraftVal, Node, OptChild, OptRef, RefNode, index_out_of_bounds};
use super::stage::{Carry, Liftable, Outlives, Spec, Speculated, StageArena, StageHost};
use super::storage_slot::StorageSlot;
use super::{BadAlloc, vector};
use std::convert::Infallible;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;

// Every frozen parser instantiation is a trivially moved AST record, enum or
// pointer with no Drop glue, as the arena's byte copy requires.
//
// The stacks are members of the parser state, which is re-entered (see
// ParserState): frames hold a shared borrow of their stack while the grammar
// reaches the same state through `&self`, so the items live in a StorageSlot. A
// frame's methods borrow the vector exclusively for that one call; they call
// nothing but the global allocator and copy items bitwise, so no other
// reference into the vector exists meanwhile.
pub struct ScratchStack<T> {
    // Private: only frames change the stack, so a live frame's start stays
    // within it (ListFrame::new's contract).
    items: StorageSlot<Vec<T>>,
}
impl<T> Default for ScratchStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> ScratchStack<T> {
    pub const fn new() -> Self {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "ScratchStack requires no Drop glue"
            )
        };
        Self {
            items: StorageSlot::new(Vec::new()),
        }
    }
    /// Run `body` with a strictly stack-nested [`ListFrame`] that automatically
    /// truncates back to its start on return or unwind.
    ///
    /// # Safety
    /// [`ListFrame::new`]'s contract, apart from the order of ends, which the
    /// closure keeps: in particular `body` changes no checked frame of this
    /// stack (a [`RecordFrame`], [`NodeFrame`], [`RefFrame`] or [`ChildFrame`])
    /// that was open before the call while the `ListFrame` is open, and the
    /// `ListFrame` changes the stack only while no checked frame opened inside
    /// `body` is open. (This was a safe function; a `ListFrame` owns
    /// everything above its start and checks nothing, so a safe one beside a
    /// `RecordFrame` let either frame truncate the other's records.) An outer
    /// `ListFrame` may still pop or take below this one's start under the
    /// condition [`ListFrame::new`] states.
    #[inline(always)]
    pub unsafe fn with_frame<R>(&self, body: impl FnOnce(&mut ListFrame<'_, T>) -> R) -> R {
        // SAFETY: the frame cannot escape `body` or be forgotten before an
        // outer frame drops, so nested frames end in strict LIFO order; the
        // caller meets the rest of new's contract (an outer ListFrame's pop or
        // take below this frame's start is allowed there).
        let mut frame = unsafe { ListFrame::new(self) };
        body(&mut frame)
    }
    /// The number of items on the stack.
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The stack's capacity (observed by the probes).
    pub fn capacity(&self) -> usize {
        self.items.capacity()
    }
    /// The vector's address (C++ `&stack.items`). Obtaining it is safe; a
    /// dereference must exclude every other live reference into the vector
    /// and must not shrink it below a live frame's start.
    pub fn raw(&self) -> *mut Vec<T> {
        self.items.raw()
    }
}

pub struct ListFrame<'s, T> {
    stack_: &'s ScratchStack<T>,
    start_: usize,
}
impl<'s, T> ListFrame<'s, T> {
    /// # Safety
    /// Frames on one stack, of both kinds (this type and the checked frames:
    /// the [`RecordFrame`]s of [`ScratchStack::with_records`] and the
    /// [`NodeFrame`]s, [`RefFrame`]s and [`ChildFrame`]s of the pointer
    /// stacks), nest as C++ scoped frames do:
    /// * this frame is dropped, never forgotten, before any frame that was
    ///   created earlier on the same stack, and no dereference of
    ///   [`ScratchStack::raw`] shrinks the stack while it is open;
    /// * while this frame is open, no checked frame created before it changes
    ///   the stack (its push, pop, take or end);
    /// * this frame changes the stack or writes an item (push, pop, set, take,
    ///   at, back) only while no checked frame created after it is open. A
    ///   checked frame relies on this: it checks that it is innermost by the
    ///   stack's length, which a `ListFrame` below it could otherwise move
    ///   or overwrite without its knowing.
    ///
    /// Another `ListFrame` created earlier can still pop or take below this
    /// frame's start while this frame is open, provided no checked frame
    /// created before this frame is open meanwhile (this frame's `pop` would
    /// otherwise walk down into that frame's records). Nothing then reads
    /// past the vector: `size` reports a wrapped count (an overflow panic in a
    /// debug build), `get`, `set`, `last` and `pop` stay within the vector's
    /// length, the safe taker panics, drop's truncation does nothing, and the
    /// unsafe [`Self::take`] makes its caller exclude it.
    #[inline]
    pub unsafe fn new(stack: &'s ScratchStack<T>) -> Self {
        Self {
            stack_: stack,
            start_: stack.len(),
        }
    }
    #[inline]
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    #[inline]
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
    #[inline]
    pub fn push(&mut self, item: T) -> Result<(), BadAlloc> {
        // SAFETY: the exclusive borrow lasts for this push only (StorageSlot's
        // contract, above); growth calls just the global allocator and the
        // item moves in bitwise, so nothing can reach the stack meanwhile.
        vector::push(unsafe { &mut *self.stack_.items.raw() }, item)
    }
    #[inline]
    pub fn size(&self) -> u32 {
        // Wraps only if an earlier frame shrank the stack below start_ (see
        // new); the takers check that before copying.
        (self.stack_.len() - self.start_) as u32
    }

    /// Panic if an earlier frame popped or took below this frame's start,
    /// before a taker copies `size()` items from it.
    #[inline(always)]
    fn assert_holds_start(&self) {
        if self.stack_.len() < self.start_ {
            scratch_frame_lifo_violation();
        }
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.stack_.len() == self.start_
    }

    #[inline(always)]
    pub fn get(&self, index: u32) -> T
    where
        T: Copy,
    {
        if index >= self.size() {
            index_out_of_bounds();
        }
        self.stack_.items.at(self.start_ + index as usize)
    }

    #[inline(always)]
    pub fn set(&mut self, index: u32, value: T)
    where
        T: Copy,
    {
        if index >= self.size() {
            index_out_of_bounds();
        }
        self.stack_
            .items
            .set_at(self.start_ + index as usize, value);
    }

    #[inline(always)]
    pub fn last(&self) -> Option<T>
    where
        T: Copy,
    {
        if self.is_empty() {
            None
        } else {
            self.stack_.items.last()
        }
    }

    #[inline(always)]
    pub fn pop(&mut self) -> Option<T>
    where
        T: Copy,
    {
        if self.is_empty() {
            None
        } else {
            self.stack_.items.pop()
        }
    }

    /// Moves this frame's items into the monotonic arena (an
    /// [`ArenaSlice<'id, T>`]; nothing is requested for an empty frame, as in
    /// `ListFrame::take`) and truncates the frame back to its start.
    #[inline]
    pub fn take_into_monotonic<'id>(
        &mut self,
        arena: MonotonicArena<'id>,
    ) -> Result<ArenaSlice<'id, T>, BadAlloc>
    where
        T: Copy + 'id,
    {
        self.assert_holds_start();
        let count = self.size();
        if count == 0 {
            return Ok(ArenaSlice::empty());
        }
        let start = self.start_;
        // SAFETY: brief exclusive borrow of the vector; no user code runs.
        let items = unsafe { &mut *self.stack_.items.raw() };
        // SAFETY: `items[start..start + count]` is initialized and disjoint from `arena`.
        let dst = unsafe { arena.copy_records(items.as_ptr().add(start), count as usize)? };
        items.truncate(start);
        // SAFETY: `dst` holds `count` initialized immutable `'id` elements.
        Ok(unsafe { ArenaSlice::from_raw_parts(dst, count) })
    }
    // The caller may dereference only a live element of the frame and must
    // use the pointer before any operation that can remove or move it.
    #[inline]
    pub fn at(&mut self, index: u32) -> *mut T {
        // SAFETY: a borrow for the pointer computation only (StorageSlot's contract).
        let items = unsafe { &mut *self.stack_.items.raw() };
        items
            .as_mut_ptr()
            .wrapping_add(self.start_.wrapping_add(index as usize))
    }
    // The source T& is an lvalue identity, not a persistent Rust reference.
    // wrapping_sub leaves an invalid empty back undereferenced, like the
    // source's caller precondition; callers must use a live element.
    #[inline]
    pub fn back(&mut self) -> *mut T {
        // SAFETY: a borrow for the pointer computation only (StorageSlot's contract).
        let items = unsafe { &mut *self.stack_.items.raw() };
        items.as_mut_ptr().wrapping_add(items.len().wrapping_sub(1))
    }
    /// # Safety
    /// The handle returned names an array in `arena`: `arena` outlives every
    /// read through that handle and through its copies. The stack still holds
    /// this frame's start: no frame created earlier on it has popped or taken
    /// below that start while this frame is open (see [`Self::new`]).
    #[inline]
    pub unsafe fn take(&mut self, arena: &mut Arena) -> Result<Slice<T>, BadAlloc> {
        let count = self.size();
        if count == 0 {
            return Ok(Slice::none());
        }
        let start = self.start_;
        // SAFETY: the borrow lasts for this call (StorageSlot's contract); arena is
        // the caller's and cannot be the slot, and copying runs no user code.
        let items = unsafe { &mut *self.stack_.items.raw() };
        // SAFETY: the caller keeps start_ within the stack, so
        // items[start_..start_ + count] is initialized and live (count is the
        // narrowed length past start_); arena storage is disjoint from vector
        // storage. Copy exactly the
        // narrowed source count; allocation failure returns before
        // truncation, retaining the unfinished suffix. ScratchStack::new
        // asserts `!needs_drop::<T>()`, and truncating immediately moves the
        // values into the arena without duplicating them.
        let slice = unsafe {
            Slice::from_raw_parts(
                arena.copy_records(items.as_ptr().add(start), count as usize)?,
                count,
            )
        };
        items.truncate(start);
        Ok(slice)
    }
}
impl<T> Drop for ListFrame<'_, T> {
    #[inline]
    fn drop(&mut self) {
        // Frames end in reverse order (new's contract), so C++ resize(start_)
        // only shrinks; if an earlier frame already shrank the stack below
        // start_, truncate does nothing. Scratch items have no destructors and
        // the vector retains its capacity.
        // SAFETY: a borrow for the truncation only (StorageSlot's contract, above).
        unsafe { (*self.stack_.items.raw()).truncate(self.start_) }
    }
}

impl<V> ScratchStack<V> {
    /// A frame of records that link into the tree at brand `'s` (the staged
    /// form of `ListFrame` over this stack, see [`RecordFrame`]): `body`
    /// pushes drafts, and [`RecordFrame::take`] moves them into the staged
    /// arena of the same brand. The frame ends when `body` returns, and its
    /// records are removed from the stack then (also on unwind).
    #[inline(always)]
    pub fn with_records<'s, R>(
        &self,
        body: impl for<'f> FnOnce(&mut RecordFrame<'f, 's, V>) -> R,
    ) -> R {
        let start = self.items.len();
        let mut frame = RecordFrame {
            stack: self,
            start,
            top: start,
            _brand: PhantomData,
        };
        body(&mut frame)
    }
}

#[cold]
#[inline(never)]
fn record_frame_not_on_top() -> ! {
    panic!("scratch record frame used while it is not the innermost frame")
}

/// The records one frame has pushed onto a [`ScratchStack`]: the staged
/// form of `ListFrame` (C++ `ListFrame<T>`), branded with the arena brand
/// `'s` its records link into.
///
/// All frames of one kind share one stack, and a frame of an enclosing
/// brand can be passed down into code that opens a frame of an inner brand
/// on the same stack. So a frame does not own "everything above its start"
/// as `ListFrame` does: it keeps the end of the records it pushed itself
/// (`top`), reads only those, and each operation that changes the stack
/// (`push`, `take`, and the end of the frame) first checks that the frame is
/// the innermost one (`len == top`). The open frames then always tile the
/// stack, in nesting order, and a frame only ever hands out records it was
/// given at its own brand. A check fails only where the C++ would hand an
/// entry of an inner frame to an outer one or let an inner frame drop an
/// entry of an outer one.
///
/// The check on `push` is needed: with checks on `take` and the end only, an
/// outer frame's `take` can empty the stack below an open inner frame, whose
/// next push then lands below its start, where a later `take` of the outer
/// frame, after the inner region was rewound (a caught panic), would move
/// it into the outer arena.
///
/// The tiling holds against [`ListFrame`]s on the same stack only because
/// a `ListFrame` is made by unsafe code ([`ListFrame::new`],
/// [`ScratchStack::with_frame`]) whose contract keeps it from changing the
/// stack while a later checked frame is open, keeps earlier checked frames
/// from changing the stack while it is open, and lets an earlier `ListFrame`
/// shrink the stack below it only while no checked frame below both is
/// open. A `ListFrame` checks nothing and truncates to
/// its own start, so a safe one beside a `RecordFrame` would let an outer
/// frame's stale `top` match again and lift an inner region's record (the
/// review's r40 to r42), or let a `take` truncate below an open `ListFrame`
/// (r48). With `RecordFrame`s alone the tiling is checked; a bounded model
/// of frames, two hosts and a region finds no path from an inner brand's
/// record to an outer frame's `take`.
///
/// What the checks keep is the tiling, not the death of a frame: a frame
/// whose stack was cut below its top fails its checks only while the stack
/// is not at its top, and becomes usable again if the stack comes back to
/// it (an outer frame pushes as many records again), as can a frame left
/// stale by a caught panic. It then reads only records that were pushed at
/// its own brand above its start, which is all the tiling promises (review
/// K2, r71). A failure is a panic, raised before the frame's records are
/// truncated: a frame whose end check fails leaves its records on the stack
/// until the stack is dropped (they are plain values, `V` has no drop glue,
/// and every frame opened later starts above them). An end check that fails
/// while the thread is already unwinding panics again, which aborts the
/// process; that needs a stale frame from an earlier caught panic (r73).
pub struct RecordFrame<'f, 's, V> {
    stack: &'f ScratchStack<V>,
    start: usize,
    // start + the number of records this frame holds.
    top: usize,
    // Invariant in the brand and in V: a frame is never retyped to another
    // brand, and the records it holds are only ever V.
    _brand: crate::ScopeBrand<'s, V>,
}

impl<'s, V> RecordFrame<'_, 's, V> {
    #[inline(always)]
    fn check_top(&self) {
        if self.stack.items.len() != self.top {
            record_frame_not_on_top();
        }
    }

    /// The number of records this frame holds (C++ `size()`, which narrows
    /// the vector's count to `uint32_t` as `ListFrame::size` does).
    #[inline(always)]
    pub fn size(&self) -> u32 {
        (self.top - self.start) as u32
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.top == self.start
    }

    /// C++ `push_back`.
    #[inline(always)]
    pub fn push(&mut self, record: DraftVal<'s, V>) -> Result<(), BadAlloc> {
        self.check_top();
        // SAFETY: StorageSlot's contract (ScratchStack): the exclusive borrow
        // lasts for this push only; growth calls just the global allocator
        // and the record moves in bitwise, so nothing can reach the stack
        // meanwhile.
        vector::push(unsafe { &mut *self.stack.items.raw() }, record.into_inner())?;
        self.top += 1;
        Ok(())
    }

    /// C++ `ListFrame::take`: moves this frame's records into the arena (no
    /// request when there are none, else `Arena::copy_records`) and empties
    /// the frame.
    #[inline(always)]
    pub fn take(&mut self, arena: &mut StageArena<'_, 's>) -> Result<ArenaSlice<'s, V>, BadAlloc> {
        self.check_top();
        let count = self.size();
        if count == 0 {
            return Ok(ArenaSlice::empty());
        }
        // SAFETY: StorageSlot's contract, as in push: the borrow lasts for
        // this call, and copying runs nothing but the arena's allocator.
        let items = unsafe { &mut *self.stack.items.raw() };
        // SAFETY: the check above makes items[start..top] exactly this
        // frame's records, and count is at most top - start. Each was pushed
        // as a DraftVal<'s, V>, so its links are valid for 's, the brand of
        // the arena. The arena is the loan's (a live Arena with no reference
        // to its record during the call), disjoint from the vector. The
        // records are moved: the stack forgets them (V has no drop glue,
        // ScratchStack::new) and the arena copy is the only one left.
        let slice = unsafe {
            let data =
                (*arena.as_ptr()).copy_records(items.as_ptr().add(self.start), count as usize)?;
            ArenaSlice::from_raw_parts(data, count)
        };
        items.truncate(self.start);
        self.top = self.start;
        Ok(slice)
    }

    /// C++ `operator[]` as an lvalue (`(*list.at(index)).member = ..`):
    /// `update` gets record `index` of this frame as a draft of the frame's
    /// brand, and what the draft holds when `update` returns, or unwinds,
    /// is the record from then on. Panics when `index` is past this frame's
    /// own records (`index out of bounds`), as [`NodeFrame::get`] does.
    ///
    /// The record is moved out of the stack for the call and moved back
    /// afterwards (also on unwind), so no reference into the stack is live
    /// while `update` runs: it may open frames on the same stack, push
    /// until the stack's storage moves, or panic. Exactly one copy of the
    /// record is reachable at any time (the stack's stale bits are not, as
    /// this frame is borrowed and every other frame reads only its own
    /// records), so a record that owns something through a shared reference
    /// (a cell) is moved, never duplicated. A draft swapped or replaced
    /// inside `update` is the one moved back; the one taken out is the
    /// caller's. The frame does not have to be the innermost one (the
    /// stack's length does not change, as for [`NodeFrame::set`]).
    ///
    /// A link written through the draft must outlive the frame's brand,
    /// so a region cannot store one of its nodes in a record of an
    /// enclosing frame:
    ///
    /// ```compile_fail,E0521
    /// # use urc_memory::arena_h::{Arena, Mark};
    /// # use urc_memory::node::{DraftVal, OptRef, RefNode};
    /// # use urc_memory::scratch_list_h::ScratchStack;
    /// # use urc_memory::stage::*;
    /// # use urc_memory::zeroed::Zeroed;
    /// # #[derive(Clone, Copy)]
    /// # struct Leaf { value: u64 }
    /// # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
    /// # struct Rec { child: OptRef<Leaf> }
    /// # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
    /// # struct Host<'a> { core: StageCore<'a> }
    /// # unsafe impl StageHost for Host<'_> {
    /// #     type Checkpoint = Mark;
    /// #     type RestoreError = ();
    /// #     fn stage(&self) -> &StageCore<'_> { &self.core }
    /// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
    /// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
    /// #         unsafe { self.core.rewind(mark) };
    /// #         Ok(())
    /// #     }
    /// #     fn restore_failed(_: ()) -> ! { unreachable!() }
    /// # }
    /// # fn leaf<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Leaf> {
    /// #     let mut draft = p.arena().alloc_zeroed::<Leaf>().unwrap();
    /// #     draft.set(|leaf| &leaf.value, value);
    /// #     draft.publish_ref()
    /// # }
    /// fn smuggle<'s>(mut p: Spec<'_, 's, Host<'_>>, stack: &ScratchStack<Rec>) {
    ///     stack.with_records(|outer| {
    ///         outer.push(DraftVal::<'s, Rec>::zeroed()).unwrap();
    ///         let _ = p.rb().speculate::<(), (), ()>(
    ///             |q, _| {
    ///                 let node = leaf(&q, 1);
    ///                 outer.update_at(0, |d| d.set_opt_ref(|r| &r.child, Some(node)));
    ///                 Ok(Speculated::Rewound(()))
    ///             },
    ///             |_, _| Ok(()),
    ///         );
    ///         let _ = outer.take(&mut p.arena());
    ///     });
    /// }
    /// ```
    #[inline(always)]
    pub fn update_at<R>(
        &mut self,
        index: u32,
        update: impl FnOnce(&mut DraftVal<'s, V>) -> R,
    ) -> R {
        if index >= self.size() {
            index_out_of_bounds();
        }
        let mut held = self.hold(self.start + index as usize);
        update(&mut held.record)
    }

    /// C++ `back()` as an lvalue: [`RecordFrame::update_at`] on this frame's
    /// last record; `None` (and `update` is not called) when the frame holds
    /// none. (C++ `back()` on an empty frame names the record of an outer
    /// frame, or nothing; every C++ caller pushes first.)
    #[inline(always)]
    pub fn update_last<R>(&mut self, update: impl FnOnce(&mut DraftVal<'s, V>) -> R) -> Option<R> {
        if self.is_empty() {
            return None;
        }
        let mut held = self.hold(self.top - 1);
        Some(update(&mut held.record))
    }

    /// C++ `operator[]` read: `read` gets record `index` of this frame.
    /// Panics past this frame's own records.
    ///
    /// It takes `&mut self` and moves the record out and back as
    /// [`RecordFrame::update_at`] does, because a record can change through
    /// a shared reference (a cell member): a second read of the same frame
    /// from inside `read` would otherwise find the stack's stale bits as a
    /// second copy.
    ///
    /// ```compile_fail,E0499
    /// # use urc_memory::node::DraftVal;
    /// # use urc_memory::scratch_list_h::ScratchStack;
    /// let stack = ScratchStack::<u64>::new();
    /// stack.with_records(|frame| {
    ///     frame.push(DraftVal::from_copy(1)).unwrap();
    ///     let again = &mut *frame;
    ///     frame.get(0, |_| again.get(0, |_| ()));
    /// });
    /// ```
    ///
    /// Nothing borrowed from the record leaves `read` (only values that do
    /// not borrow the moved-out copy, such as a link's target at the
    /// frame's brand through [`DraftVal::as_view`]):
    ///
    /// ```compile_fail
    /// # use urc_memory::node::DraftVal;
    /// # use urc_memory::scratch_list_h::ScratchStack;
    /// let stack = ScratchStack::<u64>::new();
    /// stack.with_records(|frame| {
    ///     frame.push(DraftVal::from_copy(1)).unwrap();
    ///     let kept = frame.get(0, |record| record);
    ///     let _ = **kept;
    /// });
    /// ```
    #[inline(always)]
    pub fn get<R>(&mut self, index: u32, read: impl FnOnce(&DraftVal<'s, V>) -> R) -> R {
        self.update_at(index, |record| read(record))
    }

    /// C++ `back()` read: `read` gets this frame's last record; `None` when
    /// the frame holds none. As [`RecordFrame::get`].
    #[inline(always)]
    pub fn last<R>(&mut self, read: impl FnOnce(&DraftVal<'s, V>) -> R) -> Option<R> {
        self.update_last(|record| read(record))
    }

    /// A tentative region ([`Spec::speculate_with`]) whose records go on in
    /// this frame when it is kept: the C++ `Tentative` with a `ListFrame`
    /// opened inside it and taken after its `commit()` (a range-`for`'s
    /// specifiers, taken after the statement node is made).
    ///
    /// `body` gets the region's handle and a frame of the region's brand
    /// that starts at this frame's top, as a frame opened there by
    /// [`ScratchStack::with_records`] would. When `body` returns
    /// `Ok(Kept(_))` that frame's records become this frame's last records
    /// (the region is kept, so what they link stays for `'s`, as a kept
    /// value is lifted); otherwise (`Rewound`, an error, a panic) they are
    /// removed when the region's frame ends, before the region is restored.
    /// `kept` runs after that, as in [`Spec::speculate_with`].
    ///
    /// Panics (before the region opens) if this frame is not the innermost
    /// one, as [`RecordFrame::push`] does.
    ///
    /// The region's frame cannot leave `body`, this frame cannot be used
    /// inside it, and a draft of this frame's brand cannot be pushed into
    /// the region's frame (a draft's brand is invariant):
    ///
    /// ```compile_fail
    /// # use urc_memory::arena_h::{Arena, Mark};
    /// # use urc_memory::node::DraftVal;
    /// # use urc_memory::scratch_list_h::{RecordFrame, ScratchStack};
    /// # use urc_memory::stage::*;
    /// # struct Host<'a> { core: StageCore<'a> }
    /// # unsafe impl StageHost for Host<'_> {
    /// #     type Checkpoint = Mark;
    /// #     type RestoreError = ();
    /// #     fn stage(&self) -> &StageCore<'_> { &self.core }
    /// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
    /// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
    /// #         unsafe { self.core.rewind(mark) };
    /// #         Ok(())
    /// #     }
    /// #     fn restore_failed(_: ()) -> ! { unreachable!() }
    /// # }
    /// fn escape<'s>(p: Spec<'_, 's, Host<'_>>, stack: &ScratchStack<u64>) {
    ///     stack.with_records(|frame| {
    ///         let mut out = None;
    ///         let _ = frame.speculate_with::<_, (), (), (), ()>(
    ///             p,
    ///             (),
    ///             |_, region, (), _| {
    ///                 out = Some(region);
    ///                 Ok(Speculated::Rewound(()))
    ///             },
    ///             |_, _| Ok(()),
    ///         );
    ///         let _ = out.map(|region| region.size());
    ///     });
    /// }
    /// ```
    ///
    /// ```compile_fail,E0499
    /// # use urc_memory::arena_h::{Arena, Mark};
    /// # use urc_memory::node::DraftVal;
    /// # use urc_memory::scratch_list_h::ScratchStack;
    /// # use urc_memory::stage::*;
    /// # struct Host<'a> { core: StageCore<'a> }
    /// # unsafe impl StageHost for Host<'_> {
    /// #     type Checkpoint = Mark;
    /// #     type RestoreError = ();
    /// #     fn stage(&self) -> &StageCore<'_> { &self.core }
    /// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
    /// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
    /// #         unsafe { self.core.rewind(mark) };
    /// #         Ok(())
    /// #     }
    /// #     fn restore_failed(_: ()) -> ! { unreachable!() }
    /// # }
    /// fn outer_inside<'s>(p: Spec<'_, 's, Host<'_>>, stack: &ScratchStack<u64>) {
    ///     stack.with_records(|frame| {
    ///         let inner = &mut *frame;
    ///         let _ = frame.speculate_with::<_, (), (), (), ()>(
    ///             p,
    ///             (),
    ///             |_, _, (), _| {
    ///                 inner.push(DraftVal::from_copy(1)).unwrap();
    ///                 Ok(Speculated::Rewound(()))
    ///             },
    ///             |_, _| Ok(()),
    ///         );
    ///     });
    /// }
    /// ```
    ///
    /// ```compile_fail
    /// # use urc_memory::arena_h::{Arena, Mark};
    /// # use urc_memory::node::{DraftVal, OptRef};
    /// # use urc_memory::scratch_list_h::ScratchStack;
    /// # use urc_memory::stage::*;
    /// # use urc_memory::zeroed::Zeroed;
    /// # struct Rec { child: OptRef<u64> }
    /// # impl Zeroed for Rec { const ZEROED: Self = Self { child: OptRef::null() }; }
    /// # struct Host<'a> { core: StageCore<'a> }
    /// # unsafe impl StageHost for Host<'_> {
    /// #     type Checkpoint = Mark;
    /// #     type RestoreError = ();
    /// #     fn stage(&self) -> &StageCore<'_> { &self.core }
    /// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
    /// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
    /// #         unsafe { self.core.rewind(mark) };
    /// #         Ok(())
    /// #     }
    /// #     fn restore_failed(_: ()) -> ! { unreachable!() }
    /// # }
    /// fn outer_draft<'s>(p: Spec<'_, 's, Host<'_>>, stack: &ScratchStack<Rec>, d: DraftVal<'s, Rec>) {
    ///     stack.with_records(|frame| {
    ///         let _ = frame.speculate_with::<_, (), (), (), ()>(
    ///             p,
    ///             (),
    ///             |_, region, (), _| {
    ///                 region.push(d).unwrap();
    ///                 Ok(Speculated::Rewound(()))
    ///             },
    ///             |_, _| Ok(()),
    ///         );
    ///     });
    /// }
    /// ```
    #[inline(always)]
    pub fn speculate_with<'p, H, C, L, R, E>(
        &mut self,
        handle: Spec<'p, 's, H>,
        carried: C::At<'s>,
        body: impl for<'i, 'g> FnOnce(
            Spec<'_, 'i, H>,
            &mut RecordFrame<'g, 'i, V>,
            C::At<'i>,
            Outlives<'s, 'i>,
        ) -> Result<Speculated<L::At<'i>, R>, E>,
        kept: impl FnOnce(Spec<'_, 's, H>, &H::Checkpoint) -> Result<(), E>,
    ) -> Result<Speculated<L::At<'s>, R>, E>
    where
        H: StageHost + 's,
        C: Carry + 's,
        L: Liftable + 's,
    {
        // The region's frame opens at the end of the stack, as every frame
        // does.
        self.check_top();
        let stack = self.stack;
        let top = &mut self.top;
        handle.speculate_with::<C, L, R, E>(
            carried,
            |inner, carried, outlives| {
                let mut region = RecordFrame {
                    stack,
                    start: *top,
                    top: *top,
                    _brand: PhantomData,
                };
                let outcome = body(inner, &mut region, carried, outlives);
                if let Ok(Speculated::Kept(_)) = outcome {
                    // Spec::speculate_with keeps the region for this
                    // outcome (nothing runs between here and its commit
                    // to keeping): the region's records, which only the
                    // region's frame pushed (RecordFrame's tiling), link
                    // storage that stays for 's. They become this frame's,
                    // above its own; the region's frame ends without
                    // truncating them.
                    *top = region.top;
                    std::mem::forget(region);
                }
                outcome
            },
            kept,
        )
    }

    // Moves the record at `slot` (one of this frame's: start <= slot < top)
    // out of the stack into a guard that moves it back when dropped.
    #[inline(always)]
    fn hold(&mut self, slot: usize) -> HeldRecord<'_, 's, V> {
        // SAFETY: StorageSlot's contract (ScratchStack): the exclusive
        // borrow lasts for this read only. The checked index stays inside
        // the vector; slot is one of this frame's records, so the vector
        // holds a V pushed as a DraftVal<'s, V> (RecordFrame's text), whose
        // links are valid for 's. The read is a move: the stack keeps stale
        // bits that nothing reads until HeldRecord's drop writes the record
        // back over them (this frame is borrowed meanwhile, and every other
        // frame reads only its own records), so one copy is reachable.
        let record = unsafe {
            let items = &*self.stack.items.raw();
            match items.get(slot) {
                Some(record) => std::ptr::read(record),
                None => index_out_of_bounds(),
            }
        };
        HeldRecord {
            stack: self.stack,
            slot,
            record: std::mem::ManuallyDrop::new(DraftVal::new(record)),
            _frame: PhantomData,
        }
    }
}

// A record moved out of its frame's slot for the length of one update; it
// goes back into the slot when the guard drops, on return or on unwind.
struct HeldRecord<'r, 's, V> {
    stack: &'r ScratchStack<V>,
    slot: usize,
    record: std::mem::ManuallyDrop<DraftVal<'s, V>>,
    // The frame stays borrowed while its record is out.
    _frame: PhantomData<&'r mut ()>,
}

impl<V> Drop for HeldRecord<'_, '_, V> {
    #[inline(always)]
    fn drop(&mut self) {
        // SAFETY: StorageSlot's contract, for this write only; whatever ran
        // while the record was out (frames opened, records pushed, the
        // storage grown or moved) has ended, so no reference into the
        // vector is live. The slot is still the frame's and inside the
        // vector: while a frame holds records nothing but the frame itself
        // shortens the stack below its top (an outer frame's change fails
        // its check, and an inner frame ends at a start at least that top),
        // and the frame is borrowed by the update. The record is moved back
        // over the stale bits without dropping them (V has no drop glue,
        // ScratchStack::new, and those bits are the record taken out). The
        // checked index makes a broken invariant a leak, not a write out of
        // bounds.
        unsafe {
            let record = std::mem::ManuallyDrop::take(&mut self.record).into_inner();
            let items = &mut *self.stack.items.raw();
            if let Some(place) = items.get_mut(self.slot) {
                std::ptr::write(place, record);
            }
        }
    }
}

impl<'s, V> RecordFrame<'_, 's, V> {
    /// The migration seam's staged-to-raw direction (step K, item D): a raw
    /// receiver of a frame passed across a call (C++ `ListFrame<T>& list`)
    /// gets this frame as a [`ListFrame`] over the same records. `body`'s
    /// pushes, pops and writes are this frame's afterwards: its count is the
    /// stack's length when `body` returns or unwinds. The lent frame is not
    /// dropped (its drop would truncate to the start), so the records stay.
    ///
    /// # Safety
    /// [`ListFrame::new`]'s contract for the lent frame, as if it were opened
    /// now with this frame's start (no frame created after this one is open
    /// now, which the end check below confirms), and every record that
    /// `body` leaves in the frame is a valid `V` whose links are valid at
    /// `'s` (a raw receiver called with a handle of brand `'s` pushes such
    /// records under its own contract). This checked frame stays open while
    /// `body` runs, so the contract's allowance (an earlier `ListFrame`
    /// popping or taking below a later one's start) does not hold inside
    /// `body`: neither the lent frame nor a frame `body` opens goes below
    /// the start of a frame opened after it, and none goes below this
    /// frame's start.
    #[inline(always)]
    pub unsafe fn with_raw_list<R>(&mut self, body: impl FnOnce(&mut ListFrame<'_, V>) -> R) -> R {
        struct Recount<'r, 'f, 's, V>(&'r mut RecordFrame<'f, 's, V>);
        impl<V> Drop for Recount<'_, '_, '_, V> {
            #[inline(always)]
            fn drop(&mut self) {
                self.0.top = self.0.stack.items.len();
            }
        }
        self.check_top();
        let mut list = ManuallyDrop::new(ListFrame {
            stack_: self.stack,
            start_: self.start,
        });
        let _recount = Recount(self);
        body(&mut list)
    }
}

impl<'l, T> ListFrame<'l, T> {
    /// The migration seam's raw-to-staged direction (step K, item D): a raw
    /// caller's frame (C++ `ListFrame<T> list`, passed to a callee by
    /// reference) as a [`RecordFrame`] of brand `'s` for a staged receiver.
    /// The record frame is not dropped: it does not end the raw frame, which
    /// its owner ends; its records (and whatever `body` leaves) stay.
    ///
    /// # Safety
    /// No frame created after this one is open (this frame is innermost on
    /// its stack, as [`ListFrame::new`]'s third rule requires of a frame that
    /// changes the stack), the stack is not shorter than this frame's start
    /// (no earlier `ListFrame` popped or took below it, as the contract's
    /// allowance would let one), and every record in the frame is a valid
    /// `T` whose links are valid at `'s` (records a raw caller made under a
    /// handle of brand `'s`, or older).
    #[inline(always)]
    pub unsafe fn with_record_frame<'s, R>(
        &mut self,
        body: impl for<'f> FnOnce(&mut RecordFrame<'f, 's, T>) -> R,
    ) -> R {
        let mut frame = ManuallyDrop::new(RecordFrame {
            stack: self.stack_,
            start: self.start_,
            top: self.stack_.items.len(),
            _brand: PhantomData,
        });
        let result = body(&mut frame);
        frame.check_top();
        result
    }
}

impl<'l, T> ListFrame<'l, *mut T> {
    /// [`ListFrame::with_record_frame`] for a frame of family nodes (C++
    /// `ListFrame<Expr*>`, `parse_expression_list`'s `list`): a
    /// [`NodeFrame`] of brand `'s`.
    ///
    /// # Safety
    /// As [`ListFrame::with_record_frame`]; every item is null or a linked
    /// node valid at `'s`.
    #[inline(always)]
    pub unsafe fn with_node_frame<'s, R>(
        &mut self,
        body: impl for<'f> FnOnce(&mut NodeFrame<'f, 's, T>) -> R,
    ) -> R {
        let mut frame = ManuallyDrop::new(NodeFrame(PointerFrame {
            stack: self.stack_,
            start: self.start_,
            top: self.stack_.items.len(),
            _brand: PhantomData,
        }));
        let result = body(&mut frame);
        frame.0.check_top();
        result
    }
}

impl<'s, T> NodeFrame<'_, 's, T> {
    /// [`RecordFrame::with_raw_list`] for a frame of family nodes.
    ///
    /// # Safety
    /// As [`RecordFrame::with_raw_list`]; every item `body` leaves is null
    /// or a linked node valid at `'s`.
    #[inline(always)]
    pub unsafe fn with_raw_list<R>(
        &mut self,
        body: impl FnOnce(&mut ListFrame<'_, *mut T>) -> R,
    ) -> R {
        struct Recount<'r, 'f, 's, T>(&'r mut NodeFrame<'f, 's, T>);
        impl<T> Drop for Recount<'_, '_, '_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.0.0.top = self.0.0.stack.items.len();
            }
        }
        self.0.check_top();
        let mut list = ManuallyDrop::new(ListFrame {
            stack_: self.0.stack,
            start_: self.0.start,
        });
        let _recount = Recount(self);
        body(&mut list)
    }
}

impl<V> Drop for RecordFrame<'_, '_, V> {
    #[inline(always)]
    fn drop(&mut self) {
        // The end of the frame is a change of the stack too: an outer frame
        // that pushed while this one was empty would otherwise lose its
        // record here and keep counting it. (A failure while unwinding
        // aborts, which is sound.)
        self.check_top();
        // SAFETY: StorageSlot's contract, for the truncation only; V has no
        // drop glue (ScratchStack::new), so nothing runs.
        unsafe { (*self.stack.items.raw()).truncate(self.start) }
    }
}

impl<T> ScratchStack<*mut T> {
    /// A frame of family nodes (`Expr`, `Stmt`, `Decl`) of brand `'s` on a
    /// stack of node pointers: the staged form of `ListFrame<T*>`, with
    /// [`RecordFrame`]'s checks (see [`NodeFrame`]). A null entry is `None`.
    #[inline(always)]
    pub fn with_nodes<'s, R>(
        &self,
        body: impl for<'f> FnOnce(&mut NodeFrame<'f, 's, T>) -> R,
    ) -> R {
        let mut frame = NodeFrame(PointerFrame::open(self));
        body(&mut frame)
    }

    /// As [`ScratchStack::with_nodes`], for records that are not family
    /// nodes (`TypeId`, `ParameterDeclaration`, `TemplateParameter`), held as
    /// [`RefNode`]s (see [`RefFrame`]).
    #[inline(always)]
    pub fn with_refs<'s, R>(&self, body: impl for<'f> FnOnce(&mut RefFrame<'f, 's, T>) -> R) -> R {
        let mut frame = RefFrame(PointerFrame::open(self));
        body(&mut frame)
    }
}

/// The pointers one frame has pushed onto a `ScratchStack<*mut T>`: the part
/// [`NodeFrame`] and [`RefFrame`] share. Its invariant is [`RecordFrame`]'s:
/// the frame reads only `stack[start..top]`, the entries it pushed itself,
/// and every change of the stack (push, pop, take, the end) first checks
/// that the frame is the innermost one (`len == top`), so the open frames
/// tile the stack in nesting order. Every entry in `stack[start..top]` is
/// null or a node of brand `'s` of the frame's kind (a family node for a
/// `NodeFrame`, a record for a `RefFrame`, a family node and never null for
/// a `ChildFrame`): the three wrappers are its only writers, and each
/// writes only its own kind.
///
/// While the frame is open and holds entries, the stack is at least `top`
/// long: only the frame itself removes its entries (an outer frame's change
/// fails its check, since `len >= top > start >= outer top`), and an inner
/// frame ends at its start, which is at least `top`. So `get` and `set`,
/// which do not change the stack's length, need no top check, only the
/// bound by the frame's own count.
struct PointerFrame<'f, 's, T> {
    stack: &'f ScratchStack<*mut T>,
    start: usize,
    top: usize,
    // Invariant in the brand (as RecordFrame's) and in T.
    _brand: crate::ScopeBrand<'s, T>,
}

impl<'f, T> PointerFrame<'f, '_, T> {
    #[inline(always)]
    fn open(stack: &'f ScratchStack<*mut T>) -> Self {
        let start = stack.items.len();
        Self {
            stack,
            start,
            top: start,
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    fn check_top(&self) {
        if self.stack.items.len() != self.top {
            record_frame_not_on_top();
        }
    }

    #[inline(always)]
    fn size(&self) -> u32 {
        (self.top - self.start) as u32
    }

    #[inline(always)]
    fn push(&mut self, pointer: *mut T) -> Result<(), BadAlloc> {
        self.check_top();
        // SAFETY: StorageSlot's contract (ScratchStack): the exclusive borrow
        // lasts for this push only; growth calls just the global allocator.
        vector::push(unsafe { &mut *self.stack.items.raw() }, pointer)?;
        self.top += 1;
        Ok(())
    }

    #[inline(always)]
    fn pop(&mut self) -> Option<*mut T> {
        self.check_top();
        if self.top == self.start {
            return None;
        }
        self.top -= 1;
        self.stack.items.pop()
    }

    // The entry at `index` of this frame, bounded by the frame's count (as
    // ListFrame::get is by the stack's); see the type's text for why the
    // stack holds it.
    #[inline(always)]
    fn get(&self, index: u32) -> *mut T {
        if index >= self.size() {
            index_out_of_bounds();
        }
        self.stack.items.at(self.start + index as usize)
    }

    #[inline(always)]
    fn set(&mut self, index: u32, pointer: *mut T) {
        if index >= self.size() {
            index_out_of_bounds();
        }
        self.stack
            .items
            .set_at(self.start + index as usize, pointer);
    }

    // Moves this frame's pointers into the arena as records of `L`, the
    // transparent nullable pointer link of the frame's kind, and empties it.
    #[inline(always)]
    fn take<'s, L>(
        &mut self,
        arena: &mut StageArena<'_, 's>,
    ) -> Result<ArenaSlice<'s, L>, BadAlloc> {
        const {
            assert!(
                size_of::<*mut T>() == size_of::<L>() && align_of::<*mut T>() == align_of::<L>()
            );
        }
        self.check_top();
        let count = self.size();
        if count == 0 {
            return Ok(ArenaSlice::empty());
        }
        // SAFETY: StorageSlot's contract, as in push: the borrow lasts for
        // this call, and copying runs nothing but the arena's allocator.
        let items = unsafe { &mut *self.stack.items.raw() };
        // SAFETY: the check above makes items[start..top] exactly this
        // frame's entries, each null or a node of brand 's of the frame's
        // kind. The caller (NodeFrame, RefFrame or ChildFrame, the only
        // ones) picks L as the link of that kind, a #[repr(transparent)]
        // pointer (OptChild<T>, OptRef<T>; Child<T> for a ChildFrame, whose
        // entries are never null) that holds such a pointer as its value, so
        // the copies are valid L values for 's, the arena's brand. The arena is the loan's (no reference to its record
        // during the call), disjoint from the vector; a pointer has no drop
        // glue, so truncating after the copy duplicates nothing.
        let slice = unsafe {
            let data = (*arena.as_ptr())
                .copy_records(items.as_ptr().add(self.start).cast::<L>(), count as usize)?;
            ArenaSlice::from_raw_parts(data, count)
        };
        items.truncate(self.start);
        self.top = self.start;
        Ok(slice)
    }
}

impl<T> Drop for PointerFrame<'_, '_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        // As RecordFrame's end: a change of the stack, so checked first. (A
        // failure while unwinding aborts, which is sound.)
        self.check_top();
        self.stack.items.truncate(self.start);
    }
}

/// A frame of family nodes of brand `'s` on a `ScratchStack<*mut T>` (C++
/// `ListFrame<T*>` over `exprs_`, `stmts_`, `decls_`): entries are
/// `Option<Node<'s, T>>` (C++ null is `None`), and
/// [`NodeFrame::take_opt_children`] moves them into the staged arena as the
/// `OptChild<T>` records of an `OptChildList<T>`. The checks are
/// [`RecordFrame`]'s.
pub struct NodeFrame<'f, 's, T>(PointerFrame<'f, 's, T>);

impl<'s, T> NodeFrame<'_, 's, T> {
    /// C++ `size()`.
    #[inline(always)]
    pub fn size(&self) -> u32 {
        self.0.size()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.top == self.0.start
    }

    /// C++ `push_back`.
    #[inline(always)]
    pub fn push(&mut self, node: Option<Node<'s, T>>) -> Result<(), BadAlloc> {
        self.0.push(node.map_or(std::ptr::null_mut(), Node::as_ptr))
    }

    /// C++ `back()` then `pop_back()`; `None` when the frame is empty.
    #[inline(always)]
    pub fn pop(&mut self) -> Option<Option<Node<'s, T>>> {
        // SAFETY: every entry of this frame is null or a family node of
        // brand 's (push and set, below, are its only writers).
        self.0
            .pop()
            .map(|pointer| unsafe { Node::from_nullable(pointer) })
    }

    /// C++ `operator[]`, bounded by this frame's count.
    #[inline(always)]
    pub fn get(&self, index: u32) -> Option<Node<'s, T>> {
        // SAFETY: as in pop.
        unsafe { Node::from_nullable(self.0.get(index)) }
    }

    /// C++ `operator[]` as an lvalue.
    #[inline(always)]
    pub fn set(&mut self, index: u32, node: Option<Node<'s, T>>) {
        self.0
            .set(index, node.map_or(std::ptr::null_mut(), Node::as_ptr))
    }

    /// C++ `take`: the entries as an `OptChildList` array (no request when
    /// the frame is empty, else `Arena::copy_records`); the frame is empty
    /// afterwards.
    #[inline(always)]
    pub fn take_opt_children(
        &mut self,
        arena: &mut StageArena<'_, 's>,
    ) -> Result<ArenaSlice<'s, OptChild<T>>, BadAlloc> {
        self.0.take::<OptChild<T>>(arena)
    }
}

/// As [`NodeFrame`], for records that are not family nodes (C++
/// `ListFrame<T*>` over `type_ids_`, `params_`, `template_params_`): entries
/// are `Option<RefNode<'s, T>>`, taken as the `OptRef<T>` records of an
/// `OptRefList<T>`.
pub struct RefFrame<'f, 's, T>(PointerFrame<'f, 's, T>);

impl<'s, T> RefFrame<'_, 's, T> {
    /// C++ `size()`.
    #[inline(always)]
    pub fn size(&self) -> u32 {
        self.0.size()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.top == self.0.start
    }

    /// C++ `push_back`.
    #[inline(always)]
    pub fn push(&mut self, node: Option<RefNode<'s, T>>) -> Result<(), BadAlloc> {
        self.0
            .push(node.map_or(std::ptr::null_mut(), RefNode::as_ptr))
    }

    /// C++ `back()` then `pop_back()`; `None` when the frame is empty.
    #[inline(always)]
    pub fn pop(&mut self) -> Option<Option<RefNode<'s, T>>> {
        // SAFETY: every entry of this frame is null or a record of brand 's
        // (push and set, below, are its only writers).
        self.0
            .pop()
            .map(|pointer| unsafe { RefNode::from_nullable(pointer) })
    }

    /// C++ `operator[]`, bounded by this frame's count.
    #[inline(always)]
    pub fn get(&self, index: u32) -> Option<RefNode<'s, T>> {
        // SAFETY: as in pop.
        unsafe { RefNode::from_nullable(self.0.get(index)) }
    }

    /// C++ `operator[]` as an lvalue.
    #[inline(always)]
    pub fn set(&mut self, index: u32, node: Option<RefNode<'s, T>>) {
        self.0
            .set(index, node.map_or(std::ptr::null_mut(), RefNode::as_ptr))
    }

    /// C++ `take`: the entries as an `OptRefList` array; the frame is empty
    /// afterwards.
    #[inline(always)]
    pub fn take_opt_refs(
        &mut self,
        arena: &mut StageArena<'_, 's>,
    ) -> Result<ArenaSlice<'s, OptRef<T>>, BadAlloc> {
        self.0.take::<OptRef<T>>(arena)
    }
}

impl<T> ScratchStack<*mut T> {
    /// A frame of family nodes that are always there (C++ `ListFrame<T*>`
    /// over `stmts_`, taken into a `CompoundItems` list of required
    /// children): as [`ScratchStack::with_nodes`], but every entry is a node,
    /// never null, so [`ChildFrame::take_children`] gives `Child<T>` records
    /// with no test (see [`ChildFrame`]).
    #[inline(always)]
    pub fn with_children<'s, R>(
        &self,
        body: impl for<'f> FnOnce(&mut ChildFrame<'f, 's, T>) -> R,
    ) -> R {
        let mut frame = ChildFrame(PointerFrame::open(self));
        body(&mut frame)
    }
}

/// A frame of family nodes of brand `'s`, none of them null, on a
/// `ScratchStack<*mut T>`: the C++ `ListFrame<Stmt*>` of a compound
/// statement, whose `take` fills a list of required children
/// (`LocatedChildList`, read without a null test). The checks are
/// [`RecordFrame`]'s; frames of this kind and [`NodeFrame`]s may share a
/// stack, since each frame reads only the entries it pushed itself.
///
/// `push` takes a [`Node`], so every entry is a node and the take needs no
/// test (a `take_children` on [`NodeFrame`], whose entries may be null,
/// would have to test each one). A null cannot be pushed:
///
/// ```compile_fail,E0308
/// # use urc_memory::scratch_list_h::ScratchStack;
/// let stack = ScratchStack::<*mut u64>::new();
/// stack.with_children(|frame| frame.push(None).unwrap());
/// ```
///
/// and a region cannot push one of its nodes into an enclosing frame:
///
/// ```compile_fail,E0521
/// # use urc_memory::arena_h::{Arena, Mark};
/// # use urc_memory::node::Node;
/// # use urc_memory::scratch_list_h::ScratchStack;
/// # use urc_memory::stage::*;
/// # use urc_memory::zeroed::Zeroed;
/// # #[derive(Clone, Copy)]
/// # struct Leaf { value: u64 }
/// # impl Zeroed for Leaf { const ZEROED: Self = Self { value: 0 }; }
/// # struct Host<'a> { core: StageCore<'a> }
/// # unsafe impl StageHost for Host<'_> {
/// #     type Checkpoint = Mark;
/// #     type RestoreError = ();
/// #     fn stage(&self) -> &StageCore<'_> { &self.core }
/// #     fn save(&self, _: SaveToken) -> Mark { self.core.mark() }
/// #     unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
/// #         unsafe { self.core.rewind(mark) };
/// #         Ok(())
/// #     }
/// #     fn restore_failed(_: ()) -> ! { unreachable!() }
/// # }
/// fn smuggle<'s>(
///     mut p: Spec<'_, 's, Host<'_>>,
///     stack: &ScratchStack<*mut Leaf>,
///     node: impl for<'x> Fn(&Spec<'_, 'x, Host<'_>>) -> Node<'x, Leaf>,
/// ) {
///     stack.with_children(|outer| {
///         let _ = p.rb().speculate::<(), (), ()>(
///             |q, _| {
///                 outer.push(node(&q)).unwrap();
///                 Ok(Speculated::Rewound(()))
///             },
///             |_, _| Ok(()),
///         );
///         let _ = outer.take_children(&mut p.arena());
///     });
/// }
/// ```
pub struct ChildFrame<'f, 's, T>(PointerFrame<'f, 's, T>);

impl<'s, T> ChildFrame<'_, 's, T> {
    /// C++ `size()`.
    #[inline(always)]
    pub fn size(&self) -> u32 {
        self.0.size()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.top == self.0.start
    }

    /// C++ `push_back` of a node the caller has tested.
    #[inline(always)]
    pub fn push(&mut self, node: Node<'s, T>) -> Result<(), BadAlloc> {
        self.0.push(node.as_ptr())
    }

    /// C++ `take` into a list of required children: the entries as
    /// `Child<T>` records (no request when the frame is empty, else
    /// `Arena::copy_records`); the frame is empty afterwards.
    #[inline(always)]
    pub fn take_children(
        &mut self,
        arena: &mut StageArena<'_, 's>,
    ) -> Result<ArenaSlice<'s, Child<T>>, BadAlloc> {
        self.0.take::<Child<T>>(arena)
    }
}

#[cold]
#[inline(never)]
fn scratch_frame_lifo_violation() -> ! {
    panic!("scratch stack frame accessed out of LIFO order")
}

// Inline-first fixed-size list storage from dev/src/support/small_list.h.
use super::CppDefault;
use std::alloc::{Layout, alloc, dealloc};
use std::ffi::{c_int, c_void};
use std::mem::{MaybeUninit, align_of, size_of};
use std::ptr;

// SAFETY: standard host C ABI byte comparison, with no retained pointers,
// allocation ownership or reference compiler implementation.
unsafe extern "C" {
    fn memcmp(left: *const c_void, right: *const c_void, count: usize) -> c_int;
}

/// Invariant (the fields are private, so only this file can break it; every
/// unsafe function below names the part its caller must keep):
///  - storage: `data_` is null and the storage is `inline_` (N slots), or
///    `data_` is a heap block of `allocation_bytes_` bytes at alignment 16
///    that this list alone owns, with room for at least `capacity_` slots;
///  - `size_ <= capacity_`, and `capacity_` is N while the storage is inline;
///  - slots `[0, size_)` hold initialized values of T.
///
/// The safe methods (`as_slice`, `iter`, `get`, `push`, `pop` and the rest of
/// the second half of this file) rest on that invariant and on the borrow of
/// the list alone.
///
/// Raw owner demands preserve C++ aliases without overlapping Rust references.
/// Keep one common raw origin while identities are retained. Inline pointers
/// expire on owner movement; heap pointers expire on growth/drop. Initialized
/// inline elements remain live through growth until owner movement/drop. No conflicting
/// references/accesses may span a demand. Slots at and past the size may hold
/// indeterminate bytes; returning a pointer never reads its value.
pub struct SmallList<T: CppDefault, const N: usize> {
    // Null means inline_: derive its address on demand so Rust moves are valid.
    data_: *mut T,
    size_: u32,
    capacity_: u32,
    inline_: [MaybeUninit<T>; N],
    // Keep the full allocation size before u32 capacity narrowing. Every
    // allocation uses the pinned ordinary-new alignment (16), so storing it
    // again is unnecessary. Inline elements remain separate and live on growth.
    allocation_bytes_: usize,
}

impl<T: CppDefault, const N: usize> Default for SmallList<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: CppDefault, const N: usize> SmallList<T, N> {
    #[inline]
    pub fn new() -> Self {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "SmallList requires no Drop glue"
            );
            assert!(N <= u32::MAX as usize);
            assert!(size_of::<T>() != 0);
            assert!(align_of::<T>() <= 16);
        }
        Self {
            data_: ptr::null_mut(),
            size_: 0,
            capacity_: N as u32,
            inline_: std::array::from_fn(|_| T::cpp_default()),
            allocation_bytes_: 0,
        }
    }
}

impl<T: Copy + CppDefault, const N: usize> SmallList<T, N> {
    /// # Safety
    /// value must address an initialized T that stays readable for the
    /// complete resize.
    #[inline]
    pub unsafe fn with_count(count: usize, value: *const T) -> Result<Self, BadAlloc> {
        let mut result = Self::new();
        // SAFETY: result is a live, uniquely accessed owner disjoint from the
        // caller's fill value. No inline identity survives the returned move.
        unsafe { Self::resize(ptr::addr_of_mut!(result), count, value)? };
        Ok(result)
    }

    /// # Safety
    /// other must be a live owner with no overlapping mutation during this copy.
    #[inline]
    pub unsafe fn from_other(other: *const Self) -> Result<Self, BadAlloc> {
        let mut result = Self::new();
        // SAFETY: other retains readable storage disjoint from result through
        // reserve/copy. Raw copying preserves indeterminate members and padding.
        unsafe {
            Self::assign(
                ptr::addr_of_mut!(result),
                Self::data_const(other),
                (*other).size_ as usize,
            )?;
        }
        Ok(result)
    }
}

impl<T: CppDefault, const N: usize> Drop for SmallList<T, N> {
    #[inline]
    fn drop(&mut self) {
        if !self.data_.is_null() {
            std::hint::cold_path();
            // SAFETY: nonnull data_ uniquely owns the allocation with its exact
            // original layout. All external accesses have ended before Drop.
            // SmallList::new asserts `!needs_drop::<T>()`; inline storage is never freed.
            unsafe {
                let layout = Layout::from_size_align_unchecked(self.allocation_bytes_, 16);
                dealloc(self.data_.cast(), layout);
            };
        }
    }
}

impl<T: CppDefault, const N: usize> SmallList<T, N> {
    /// # Safety
    /// owner must be live; exclude conflicting mutation during observation.
    #[inline]
    pub unsafe fn size(owner: *const Self) -> usize {
        // SAFETY: caller retains the initialized owner through this field read.
        unsafe { (*owner).size_ as usize }
    }
    /// # Safety
    /// owner must be live; exclude conflicting mutation during observation.
    #[inline]
    pub unsafe fn empty(owner: *const Self) -> bool {
        // SAFETY: caller retains the initialized owner through this field read.
        unsafe { (*owner).size_ == 0 }
    }
    /// # Safety
    /// owner must be live, accessed from its common raw origin. The pointer may
    /// be used only within its original storage bound. Growth invalidates heap
    /// pointers; inline elements stay live until owner movement/drop. A write
    /// through the pointer to a slot below the size stores an initialized T
    /// (the same holds for every pointer `index`, `begin`, `end` and `back`
    /// derive from this one).
    #[inline]
    pub unsafe fn data(owner: *mut Self) -> *mut T {
        // SAFETY: caller retains owner. Field projections create no references;
        // deriving an inline address does not read uninitialized element bytes.
        unsafe {
            if (*owner).data_.is_null() {
                ptr::addr_of_mut!((*owner).inline_).cast()
            } else {
                (*owner).data_
            }
        }
    }
    /// # Safety
    /// owner must be live with no concurrent mutation. Pointer use is bounded
    /// by capacity, growth/drop and inline owner movement, as for data.
    #[inline]
    pub unsafe fn data_const(owner: *const Self) -> *const T {
        // SAFETY: caller retains owner; raw projections borrow no elements and
        // do not interpret the potentially indeterminate inline bytes.
        unsafe {
            if (*owner).data_.is_null() {
                ptr::addr_of!((*owner).inline_).cast()
            } else {
                (*owner).data_
            }
        }
    }
    /// # Safety
    /// data's owner/access/lifetime requirements apply. Dereference requires a
    /// valid slot and initialized fields; no reference survives another demand.
    #[inline]
    pub unsafe fn index(owner: *mut Self, index: usize) -> *mut T {
        // SAFETY: caller supplies data's live common raw origin.
        unsafe { Self::data(owner).wrapping_add(index) }
    }
    /// # Safety
    /// data_const's owner/access/lifetime requirements apply; read only live,
    /// initialized fields of valid slots through the returned identity.
    #[inline]
    pub unsafe fn index_const(owner: *const Self, index: usize) -> *const T {
        // SAFETY: caller supplies data_const's live raw owner.
        unsafe { Self::data_const(owner).wrapping_add(index) }
    }
    /// # Safety
    /// data's owner/access/lifetime requirements apply.
    #[inline]
    pub unsafe fn begin(owner: *mut Self) -> *mut T {
        // SAFETY: caller supplies data's live common raw origin.
        unsafe { Self::data(owner) }
    }
    /// # Safety
    /// data's requirements apply. The returned one-past pointer is not readable.
    #[inline]
    pub unsafe fn end(owner: *mut Self) -> *mut T {
        // SAFETY: caller retains the initialized owner for both demands.
        unsafe { Self::data(owner).wrapping_add((*owner).size_ as usize) }
    }
    /// # Safety
    /// data_const's owner/access/lifetime requirements apply.
    #[inline]
    pub unsafe fn begin_const(owner: *const Self) -> *const T {
        // SAFETY: caller supplies data_const's live raw owner.
        unsafe { Self::data_const(owner) }
    }
    /// # Safety
    /// data_const's requirements apply; one-past is not readable.
    #[inline]
    pub unsafe fn end_const(owner: *const Self) -> *const T {
        // SAFETY: caller retains the initialized owner for both demands.
        unsafe { Self::data_const(owner).wrapping_add((*owner).size_ as usize) }
    }
    /// # Safety
    /// data's requirements apply. Dereferencing requires a nonempty list and
    /// initialized fields in its last element.
    #[inline]
    pub unsafe fn back(owner: *mut Self) -> *mut T {
        // SAFETY: caller retains owner; wrapping arithmetic forms no reference
        // and does not read an invalid element when the source is empty.
        unsafe { Self::data(owner).wrapping_add((*owner).size_.wrapping_sub(1) as usize) }
    }
    /// # Safety
    /// owner must be live and nonempty, with no conflicting references/accesses.
    #[inline]
    pub unsafe fn pop_back(owner: *mut Self) {
        // SAFETY: caller retains exclusive access to this live size field.
        unsafe { (*owner).size_ = (*owner).size_.wrapping_sub(1) };
    }
    /// # Safety
    /// owner must be live, with no conflicting references/accesses.
    #[inline]
    pub unsafe fn clear(owner: *mut Self) {
        // SAFETY: caller retains exclusive access; elements have no drops.
        unsafe { (*owner).size_ = 0 };
    }
    /// # Safety
    /// owner must be live with sequential raw access; no reference may span
    /// growth. count must describe valid source storage bounds.
    #[inline]
    unsafe fn reserve(owner: *mut Self, count: usize) -> Result<(), BadAlloc> {
        // SAFETY: owner retains initialized fields and unique allocation
        // ownership. Raw inline projections do not invalidate retained element
        // identities. Growth moves elements bitwise before freeing; failure
        // publishes no changes.
        unsafe {
            if count <= (*owner).capacity_ as usize {
                return Ok(());
            }
            // uint32_t multiplication precedes conversion to size_t in C++.
            let mut capacity = (*owner).capacity_.wrapping_mul(2) as usize;
            if capacity < count {
                capacity = count;
            }
            let bytes = size_of::<T>().checked_mul(capacity).ok_or(BadAlloc)?;
            let layout = Layout::from_size_align(bytes, 16).map_err(|_| BadAlloc)?;
            // Nonzero checked layout fits capacity slots with ordinary new's
            // host alignment; null transfers no ownership or source state.
            let grown = alloc(layout).cast::<T>();
            if grown.is_null() {
                return Err(BadAlloc);
            }
            if (*owner).size_ != 0 {
                ptr::copy_nonoverlapping(Self::data_const(owner), grown, (*owner).size_ as usize);
            }
            if !(*owner).data_.is_null() {
                let old_layout = Layout::from_size_align_unchecked((*owner).allocation_bytes_, 16);
                dealloc((*owner).data_.cast(), old_layout);
            }
            (*owner).data_ = grown;
            (*owner).capacity_ = capacity as u32;
            (*owner).allocation_bytes_ = layout.size();
        }
        Ok(())
    }
}

impl<T: Copy + CppDefault, const N: usize> SmallList<T, N> {
    /// # Safety
    /// owner/other must be live owners with sequential access from common raw
    /// origins. They may be identical; distinct owners must have disjoint storage.
    #[inline]
    pub unsafe fn copy_assign(owner: *mut Self, other: *const Self) -> Result<*mut Self, BadAlloc> {
        if !ptr::eq(owner, other) {
            // SAFETY: distinct source remains live/disjoint through reserve;
            // caller excludes conflicting accesses. Test self before clearing.
            unsafe { Self::assign(owner, Self::data_const(other), (*other).size_ as usize)? };
        }
        Ok(owner)
    }

    /// # Safety
    /// owner must be live with sequential raw access. value must address an
    /// initialized T that is readable after reserve. An inline slot survives
    /// growth; a heap source must survive any reallocation. Assignment permits
    /// an initialized source slot to be its own target (for example, after
    /// pop_back). The resulting size must be valid
    /// in the source (no u32 size wrap or out-of-allocation access).
    #[inline]
    pub unsafe fn push_back(owner: *mut Self, value: *const T) -> Result<(), BadAlloc> {
        // SAFETY: caller supplies a live owner and surviving readable value.
        // No Rust reference retags inline storage. Overlap-safe raw copying
        // preserves C++ self assignment; reserve precedes the size increment.
        unsafe {
            if (*owner).size_ == (*owner).capacity_ {
                std::hint::cold_path();
                Self::reserve(owner, (*owner).size_.wrapping_add(1) as usize)?;
            }
            let index = (*owner).size_;
            (*owner).size_ = (*owner).size_.wrapping_add(1);
            ptr::copy(value, Self::data(owner).add(index as usize), 1);
        }
        Ok(())
    }

    /// # Safety
    /// owner must be live with sequential raw access. value must address an
    /// initialized T that survives reserve and remains readable throughout the
    /// fill. Assigning a slot to itself is valid; count must describe a valid
    /// C++ array. The caller supplies T() for the source default argument.
    #[inline]
    pub unsafe fn resize(owner: *mut Self, count: usize, value: *const T) -> Result<(), BadAlloc> {
        // SAFETY: caller supplies valid bounds and a surviving fill value.
        // Reserve provides all slots before writes; shrink does not read value.
        unsafe {
            Self::reserve(owner, count)?;
            for i in (*owner).size_ as usize..count {
                ptr::copy(value, Self::data(owner).add(i), 1);
            }
            (*owner).size_ = count as u32;
        }
        Ok(())
    }

    /// # Safety
    /// owner must be live with sequential raw access. For nonzero count, values
    /// must address count initialized T values, disjoint from destination,
    /// that survive reserve. Zero permits null. Source array bounds must be
    /// valid.
    #[inline]
    pub unsafe fn assign(owner: *mut Self, values: *const T, count: usize) -> Result<(), BadAlloc> {
        // SAFETY: caller supplies live owner and disjoint surviving raw input.
        // The source clears size even when reserve then fails; copying never
        // constructs a typed read of potentially indeterminate members/padding.
        unsafe {
            (*owner).size_ = 0;
            Self::reserve(owner, count)?;
            if count != 0 {
                ptr::copy_nonoverlapping(values, Self::data(owner), count);
            }
            (*owner).size_ = count as u32;
        }
        Ok(())
    }

    /// # Safety
    /// Both owners must be live without overlapping mutation. When equal
    /// nonzero sizes reach memcmp, all live representation bytes must be
    /// initialized/readable, including padding. Pointer targets are not read.
    #[inline]
    pub unsafe fn equals(owner: *const Self, other: *const Self) -> bool {
        // SAFETY: owners are live; short circuits avoid byte demands for empty
        // or unequal sizes. Caller guarantees readable bytes for the C compare.
        unsafe {
            (*owner).size_ == (*other).size_
                && ((*owner).size_ == 0
                    || memcmp(
                        Self::data_const(owner).cast(),
                        Self::data_const(other).cast(),
                        size_of::<T>() * (*owner).size_ as usize,
                    ) == 0)
        }
    }
    /// # Safety
    /// equals' owner/access/representation-byte requirements apply.
    #[inline]
    pub unsafe fn not_equals(owner: *const Self, other: *const Self) -> bool {
        // SAFETY: caller supplies precisely equals' byte-read requirements.
        !unsafe { Self::equals(owner, other) }
    }
}

// The safe interface, beside the raw demands above. Every method rests on the
// invariant stated at the type and on its own borrow of the list: a shared
// borrow excludes every safe mutation while it lasts, an exclusive borrow
// every other safe access, and the raw demands exclude references across a
// demand by their own contracts. The requests and the growth rule are the raw
// ones: each growing method calls the same `reserve`.
impl<T: CppDefault, const N: usize> SmallList<T, N> {
    /// size().
    #[inline]
    pub fn len(&self) -> usize {
        self.size_ as usize
    }

    /// empty().
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.size_ == 0
    }

    // The storage's first slot, as data_const: null selects the inline slots.
    #[inline(always)]
    fn storage(&self) -> *const T {
        if self.data_.is_null() {
            self.inline_.as_ptr().cast()
        } else {
            self.data_
        }
    }

    // The storage's first slot for writing, as data.
    #[inline(always)]
    fn storage_mut(&mut self) -> *mut T {
        if self.data_.is_null() {
            self.inline_.as_mut_ptr().cast()
        } else {
            self.data_
        }
    }

    /// The elements in order: data() and size() as one slice.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: the type's invariant: the storage holds size_ initialized
        // values of T, in the list itself or in the heap block it owns. The
        // block is released or replaced only through an exclusive borrow or a
        // raw demand, neither of which may overlap this shared borrow.
        unsafe { std::slice::from_raw_parts(self.storage(), self.size_ as usize) }
    }

    /// The elements in order, for writing in place.
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        let size = self.size_ as usize;
        // SAFETY: the type's invariant, as for as_slice; the exclusive borrow
        // of the list is the only access to its storage while the slice lives.
        unsafe { std::slice::from_raw_parts_mut(self.storage_mut(), size) }
    }

    /// begin() to end().
    #[inline]
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.as_slice().iter()
    }

    /// The element at index, or None at or past the size.
    #[inline]
    pub fn get(&self, index: usize) -> Option<&T> {
        self.as_slice().get(index)
    }

    /// push_back(value). The value is copied in before any growth, so it
    /// cannot name a slot that growth releases.
    ///
    /// At u32::MAX elements the C++ request `size_ + 1` wraps to zero and the
    /// store runs past the storage (undefined); here that growth fails.
    #[inline]
    pub fn push(&mut self, value: T) -> Result<(), BadAlloc> {
        if self.size_ == self.capacity_ {
            std::hint::cold_path();
            if self.size_ == u32::MAX {
                return Err(BadAlloc);
            }
            // SAFETY: an exclusive borrow of a live list is reserve's
            // sequential raw access, and no reference spans the growth.
            unsafe { Self::reserve(self, self.size_ as usize + 1)? };
        }
        let index = self.size_ as usize;
        // SAFETY: the type's invariant gives capacity_ slots of live storage
        // and size_ <= capacity_. They were unequal, or reserve just returned
        // with capacity_ >= size_ + 1 (the request is at most u32::MAX, so no
        // capacity was narrowed), so slot index is inside the storage.
        unsafe { self.storage_mut().add(index).write(value) };
        self.size_ = self.size_.wrapping_add(1);
        Ok(())
    }

    /// back() and pop_back() of a list tested nonempty: the last element,
    /// removed, or None when the list is empty.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        if self.size_ == 0 {
            return None;
        }
        self.size_ = self.size_.wrapping_sub(1);
        // SAFETY: the type's invariant: the slot below the previous size is
        // inside the storage and holds an initialized T.
        Some(unsafe { self.storage().add(self.size_ as usize).read() })
    }

    /// Drops the elements at and past len (clear() is truncate(0)); a len at
    /// or past the size changes nothing.
    #[inline]
    pub fn truncate(&mut self, len: usize) {
        if len < self.size_ as usize {
            self.size_ = len as u32;
        }
    }

    /// Move all elements bitwise into `arena` and return the resulting `Slice<T>`.
    ///
    /// # Safety
    /// `arena` outlives every read through the returned `Slice<T>` and its copies.
    #[inline]
    pub unsafe fn move_into_arena(mut self, arena: &mut Arena) -> Result<Slice<T>, BadAlloc> {
        let count = self.size_;
        if count == 0 {
            return Ok(Slice::none());
        }
        // SAFETY: `self.storage()` holds `count` initialized `T` values without
        // Drop glue; copying them into `arena` and clearing `self.size_` moves
        // each element once without duplicating `!Copy` links.
        let slice = unsafe {
            Slice::from_raw_parts(arena.copy_records(self.storage(), count as usize)?, count)
        };
        self.size_ = 0;
        Ok(slice)
    }
}

impl<T: Copy + CppDefault, const N: usize> SmallList<T, N> {
    /// resize(count, value): reserve, fill the new slots, set the size (the
    /// C++ narrows a count above u32::MAX when it stores the size, and so
    /// does this).
    #[inline]
    pub fn try_resize(&mut self, count: usize, value: T) -> Result<(), BadAlloc> {
        // SAFETY: an exclusive borrow of a live list is reserve's sequential
        // raw access, and no reference spans the growth.
        unsafe { Self::reserve(self, count)? };
        let data = self.storage_mut();
        for i in self.size_ as usize..count {
            // SAFETY: reserve returned with room for count slots: either
            // count <= capacity_, which the type's invariant backs with
            // storage, or a new block of max(2 * capacity_, count) slots.
            unsafe { data.add(i).write(value) };
        }
        // Slots [0, count) are initialized now. A count above u32::MAX took
        // reserve's growth with exactly count slots, so the narrowed size
        // equals the narrowed capacity; any other count is at most capacity_.
        self.size_ = count as u32;
        Ok(())
    }

    /// SmallList(count, value).
    #[inline]
    pub fn try_with_len(count: usize, value: T) -> Result<Self, BadAlloc> {
        let mut result = Self::new();
        result.try_resize(count, value)?;
        Ok(result)
    }

    /// assign(values.data(), values.size()): the size is cleared before the
    /// request, as in C++, so a failed request leaves the list empty.
    #[inline]
    pub fn try_assign(&mut self, values: &[T]) -> Result<(), BadAlloc> {
        self.size_ = 0;
        // SAFETY: an exclusive borrow of a live list is reserve's sequential
        // raw access, and no reference spans the growth.
        unsafe { Self::reserve(self, values.len())? };
        // SAFETY: reserve returned with room for values.len() slots, as in
        // try_resize. values is a live slice of initialized elements, and it
        // cannot overlap storage that this exclusive borrow owns.
        unsafe { ptr::copy_nonoverlapping(values.as_ptr(), self.storage_mut(), values.len()) };
        self.size_ = values.len() as u32;
        Ok(())
    }

    /// The copy constructor: a new list assigned from this one.
    #[inline]
    pub fn try_clone(&self) -> Result<Self, BadAlloc> {
        let mut result = Self::new();
        result.try_assign(self.as_slice())?;
        Ok(result)
    }

    /// Copy assignment from another list (the borrows make them distinct, so
    /// the C++ self-assignment test has nothing to exclude).
    #[inline]
    pub fn try_clone_from(&mut self, other: &Self) -> Result<(), BadAlloc> {
        self.try_assign(other.as_slice())
    }
}

impl<T: CppDefault, const N: usize> std::ops::Deref for SmallList<T, N> {
    type Target = [T];
    #[inline]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T: CppDefault, const N: usize> std::ops::DerefMut for SmallList<T, N> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<'s, T: CppDefault, const N: usize> IntoIterator for &'s SmallList<T, N> {
    type Item = &'s T;
    type IntoIter = std::slice::Iter<'s, T>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

impl<'s, T: CppDefault, const N: usize> IntoIterator for &'s mut SmallList<T, N> {
    type Item = &'s mut T;
    type IntoIter = std::slice::IterMut<'s, T>;
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.as_mut_slice().iter_mut()
    }
}

impl<T: CppDefault, const N: usize, I: std::slice::SliceIndex<[T]>> std::ops::Index<I>
    for SmallList<T, N>
{
    type Output = I::Output;
    #[inline(always)]
    fn index(&self, index: I) -> &Self::Output {
        match self.as_slice().get(index) {
            Some(value) => value,
            None => crate::node::index_out_of_bounds(),
        }
    }
}

impl<T: CppDefault, const N: usize, I: std::slice::SliceIndex<[T]>> std::ops::IndexMut<I>
    for SmallList<T, N>
{
    #[inline(always)]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        match self.as_mut_slice().get_mut(index) {
            Some(value) => value,
            None => crate::node::index_out_of_bounds(),
        }
    }
}

#[cfg(test)]
mod list_frame_tests {
    use super::*;
    use crate::arena_h::MonotonicArenaStorage;

    /// The migration seam's frame bridges (step K, item D): a raw receiver
    /// pushes into a staged caller's frame, and a staged receiver into a
    /// raw caller's; the counts follow, and an unwinding receiver leaves a
    /// frame its owner still ends.
    #[test]
    fn frame_bridges_pass_miri() {
        use crate::zeroed::Zeroed;
        #[repr(C)]
        struct Item {
            tag: u32,
            child: crate::node::OptRef<u64>,
        }
        impl crate::zeroed::Zeroed for Item {
            const ZEROED: Self = Self {
                tag: 0,
                child: crate::node::OptRef::null(),
            };
        }
        let stack = ScratchStack::<Item>::new();
        stack.with_records(|frame| {
            let mut first = DraftVal::<Item>::zeroed();
            first.set(|i| &i.tag, 1);
            frame.push(first).unwrap();
            // SAFETY: the frame is innermost; the raw receiver pushes a
            // record with no links.
            unsafe {
                frame.with_raw_list(|list| {
                    assert_eq!(list.size(), 1);
                    list.push(Item::ZEROED).unwrap();
                })
            };
            assert_eq!(frame.size(), 2);
            let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                // SAFETY: the frame is still innermost; the raw receiver
                // pushes a record with no links before it unwinds.
                unsafe {
                    frame.with_raw_list(|list| {
                        list.push(Item::ZEROED).unwrap();
                        panic!("in the raw receiver")
                    })
                }
            }));
            assert!(unwound.is_err());
            assert_eq!(frame.size(), 3);
        });
        assert_eq!(stack.len(), 0);
        // SAFETY: the only frame of the stack; a record with no links.
        unsafe {
            stack.with_frame(|list| {
                list.push(Item::ZEROED).unwrap();
                list.with_record_frame(|frame| {
                    assert_eq!(frame.size(), 1);
                    frame.push(DraftVal::<Item>::zeroed()).unwrap();
                });
                assert_eq!(list.size(), 2);
            })
        };
        assert_eq!(stack.len(), 0);
        let nodes = ScratchStack::<*mut u64>::new();
        // SAFETY: the only frame of the stack; null items.
        unsafe {
            nodes.with_frame(|list| {
                list.push(ptr::null_mut()).unwrap();
                list.with_node_frame(|frame| {
                    assert_eq!(frame.size(), 1);
                    frame.push(None).unwrap();
                    frame.with_raw_list(|inner| inner.push(ptr::null_mut()).unwrap());
                    assert_eq!(frame.size(), 3);
                });
                assert_eq!(list.size(), 3);
            })
        };
        assert_eq!(nodes.len(), 0);
    }

    #[test]
    fn list_frame_shrunk_below_its_start_by_an_outer_frame_takes_nothing() {
        // An outer frame takes (or pops) below an open inner frame's start.
        // The inner frame's safe taker panics instead of copying a wrapped
        // count; its bounded readers stay within the vector; its end is a
        // no-op.
        let mut storage = MonotonicArenaStorage::new();
        let arena = storage.monotonic();
        let stack = ScratchStack::<u32>::new();
        let mut ends = Vec::new();
        // SAFETY: only ListFrames use this stack (no checked frame is ever
        // open on it), the closures end the frames in reverse order, and no
        // one dereferences ScratchStack::raw: the outer frame's take and pop
        // below the inner frames' starts are what ListFrame::new allows.
        unsafe {
            stack.with_frame(|outer| {
                outer.push(1).unwrap();
                outer.push(2).unwrap();
                stack.with_frame(|inner| {
                    assert_eq!(
                        outer.take_into_monotonic(arena).unwrap().as_slice(),
                        &[1, 2]
                    );
                    let taken = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let _ = inner.take_into_monotonic(arena);
                    }));
                    ends.push(taken.is_err());
                    assert_eq!(inner.pop(), None);
                    assert_eq!(inner.last(), None);
                });
                outer.push(3).unwrap();
                stack.with_frame(|inner| {
                    assert_eq!(outer.pop(), Some(3));
                    let taken = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let _ = inner.take_into_monotonic(arena);
                    }));
                    ends.push(taken.is_err());
                });
                assert!(outer.is_empty());
            });
        }
        assert_eq!(ends, [true, true]);
        assert_eq!(stack.len(), 0);
    }
}
