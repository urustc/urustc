// SPDX-License-Identifier: Apache-2.0
//! Deferred links (request S-5): a store into a late link member of a
//! record that predates the innermost open region.
//!
//! C++ appends behind the last record of a list even when that record was
//! allocated before the innermost open region (a parser's pending
//! attributes, extended by a tentative reading). Storing a record of the
//! region into the older record's member at once would be unsound in safe
//! code: outer code holding the older record at its own brand reads the
//! member and carries the region's record out of the region. Here the store
//! is recorded in the core instead ([`Spec::tail_link`] gives a
//! [`DeferredHead`] for it) and made when it is sound: at the close (kept,
//! or rewound with the store's records surviving, as C++ keeps the store)
//! after which the holder is in the innermost region, or with none open
//! was handed out since the core claimed the arena; a rewind that frees
//! the holder or the value drops it. Until then the core's reads see
//! through the table ([`Spec::linked`], [`Spec::unlink_next`]); a plain
//! read of the member sees the value from before the deferred store.
//!
//! The arena requests and their order do not change; only the time of the
//! one store does. A region's close does no table work while the table is
//! empty.
//!
//! An entry's holder is outside the innermost region while the entry
//! exists (or it is not a record of the core's arena at all): it was when
//! the entry was made, a later open only narrows the innermost region, and
//! every close stores and removes the entries whose holder it brings
//! inside. So a holder with an entry never passes
//! [`StageCore::allocated_in_innermost`]: no physical store into a member
//! coexists with an entry for it.
//!
//! ```
//! # use urc_memory::arena_h::{Arena, Mark};
//! # use urc_memory::node::{OptRefCell, RefNode};
//! # use urc_memory::stage::*;
//! # use urc_memory::zeroed::Zeroed;
//! # struct Item { value: u64, next: OptRefCell<Item> }
//! # impl Zeroed for Item {
//! #     const ZEROED: Self = Self { value: 0, next: OptRefCell::null() };
//! # }
//! # struct Host<'a> { core: StageCore<'a> }
//! # unsafe impl StageHost for Host<'_> {
//! #     type Checkpoint = (Mark, RegionMark);
//! #     type RestoreError = ();
//! #     fn stage(&self) -> &StageCore<'_> { &self.core }
//! #     fn save(&self, _: SaveToken) -> (Mark, RegionMark) {
//! #         (self.core.mark(), self.core.open_region())
//! #     }
//! #     unsafe fn restore(&self, (mark, region): &(Mark, RegionMark)) -> Result<(), ()> {
//! #         unsafe { self.core.rewind_region(region, mark) };
//! #         Ok(())
//! #     }
//! #     fn restore_failed(_: ()) -> ! { unreachable!() }
//! # }
//! # fn item<'s>(p: &Spec<'_, 's, Host<'_>>, value: u64) -> RefNode<'s, Item> {
//! #     let mut draft = p.arena().alloc_zeroed::<Item>().unwrap();
//! #     draft.set(|i| &i.value, value);
//! #     draft.publish_ref()
//! # }
//! fn append_in_region(mut p: Spec<'_, '_, Host<'_>>) {
//!     let older = item(&p, 1);
//!     let kept = p.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
//!         older,
//!         |q, older, _| {
//!             let TailLink::Deferred(head) = q.tail_link(older, |i| &i.next).unwrap() else {
//!                 unreachable!()
//!             };
//!             head.set(Some(item(&q, 2)));
//!             // The member is not stored yet; the core's read sees the link.
//!             assert!(older.next.get().is_none());
//!             assert_eq!(q.linked(older, |i| &i.next).map(|i| i.value), Some(2));
//!             Ok(Speculated::Kept(()))
//!         },
//!         |_, _| Ok(()),
//!     );
//!     assert_eq!(kept, Ok(Speculated::Kept(())));
//!     // The close of the kept region made the store.
//!     assert_eq!(older.next.get().map(|i| i.value), Some(2));
//! }
//! # let mut arena = Arena::new();
//! # let mut host = Host { core: StageCore::new(&mut arena) };
//! # append_in_region(Spec::root(&mut host));
//! ```
//!
//! A [`DeferredHead`] takes nodes of its own brand:
//!
//! ```
//! # use urc_memory::node::RefNode;
//! # use urc_memory::stage::DeferredHead;
//! fn same<'o>(head: &DeferredHead<'o, u64>, node: RefNode<'o, u64>) {
//!     head.set(Some(node));
//! }
//! fn keep<'o>(head: DeferredHead<'o, u64>) -> DeferredHead<'o, u64> {
//!     head
//! }
//! ```
//!
//! and only those, so a region cannot put a node of a region inside it in
//! the table:
//!
//! ```compile_fail
//! # use urc_memory::node::RefNode;
//! # use urc_memory::stage::DeferredHead;
//! fn shorter<'o: 'i, 'i>(head: &DeferredHead<'o, u64>, node: RefNode<'i, u64>) {
//!     head.set(Some(node));
//! }
//! ```
//!
//! It cannot be shortened to a region's brand:
//!
//! ```compile_fail
//! # use urc_memory::stage::DeferredHead;
//! fn shorten<'o: 'i, 'i>(head: DeferredHead<'o, u64>) -> DeferredHead<'i, u64> {
//!     head
//! }
//! ```
//!
//! Nor copied:
//!
//! ```compile_fail,E0382
//! # use urc_memory::stage::DeferredHead;
//! fn twice(head: DeferredHead<'_, u64>) -> [DeferredHead<'_, u64>; 2] {
//!     [head, head]
//! }
//! ```
//!
//! Nor sent to another thread:
//!
//! ```compile_fail,E0277
//! # use urc_memory::stage::DeferredHead;
//! fn send<T: Send>(_: T) {}
//! fn away(head: DeferredHead<'static, u64>) {
//!     send(head);
//! }
//! ```
//!
//! A [`RegionMark`](super::RegionMark) is not copied either, so a region is
//! closed through one value:
//!
//! ```compile_fail,E0382
//! # use urc_memory::stage::RegionMark;
//! fn twice(region: RegionMark) -> [RegionMark; 2] {
//!     [region, region]
//! }
//! ```
//!
//! Even another arena's token of the same depth cannot close a region
//! from safe code.
//!
//! ```compile_fail,E0599
//! # use urc_memory::stage::{RegionMark, StageCore};
//! fn foreign(core: &StageCore<'_>, region: &RegionMark) {
//!     core.finish_kept(region);
//! }
//! ```

use super::{Mark, Spec, StageCore, StageHost};
use crate::BadAlloc;
use crate::node::{LateFill, LateRecord, OptRefCell, RefNode, member_offset};
use std::any::TypeId;
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::ptr::{self, NonNull};
use std::rc::Rc;

/// The value of a deferred store, shared by its entry and its
/// [`DeferredHead`].
type Head = Rc<Cell<*mut ()>>;

/// The core's table: entries in the order of their C++ stores (a lookup
/// takes the latest entry of a member, a settle stores them in order, so
/// the last store wins).
pub(super) struct Links {
    entries: RefCell<Vec<Entry>>,
    /// `entries.len()`, read on the hot paths (every close and rewind)
    /// without a borrow.
    len: Cell<usize>,
}

/// A deferred store `*member = head`.
struct Entry {
    /// The holder's link member (an `OptRefCell<T>`, a `Cell` of a
    /// pointer), inside the holder.
    member: NonNull<Cell<*mut ()>>,
    /// The holder, for the address checks of a rewind.
    holder: *const u8,
    /// `T`, so that a lookup matches the member's type as well as its
    /// address.
    ty: TypeId,
    /// The value to store, shared with the [`DeferredHead`] that writes it.
    head: Head,
}

impl Links {
    pub(super) const fn new() -> Self {
        Self {
            entries: RefCell::new(Vec::new()),
            len: Cell::new(0),
        }
    }

    /// A new entry for `member` of `holder`, with no head yet.
    fn push<T: 'static>(&self, holder: *const T, member: &OptRefCell<T>) -> Result<Head, BadAlloc> {
        let mut entries = self.entries.borrow_mut();
        entries.try_reserve(1).map_err(|_| BadAlloc)?;
        let head = Rc::new(Cell::new(ptr::null_mut()));
        entries.push(Entry {
            member: NonNull::from(member).cast(),
            holder: holder.cast(),
            ty: TypeId::of::<T>(),
            head: Rc::clone(&head),
        });
        self.len.set(entries.len());
        Ok(head)
    }

    /// The latest entry's value cell for `member` of type `T`.
    #[inline(always)]
    fn latest<T: 'static>(&self, member: &OptRefCell<T>) -> Option<Head> {
        if self.len.get() == 0 {
            return None;
        }
        self.latest_cold(NonNull::from(member).cast(), TypeId::of::<T>())
    }

    #[cold]
    #[inline(never)]
    fn latest_cold(&self, member: NonNull<Cell<*mut ()>>, ty: TypeId) -> Option<Head> {
        self.entries
            .borrow()
            .iter()
            .rev()
            .find(|entry| entry.member == member && entry.ty == ty)
            .map(|entry| Rc::clone(&entry.head))
    }

    /// After a close: each entry whose holder is now in the innermost
    /// region (with none open: was handed out since the core claimed the
    /// arena) is stored, in order (the last C++ store wins), and removed;
    /// the others stay (a holder outside the arena until the next root
    /// borrow).
    #[inline(always)]
    pub(super) fn settle(&self, core: &StageCore<'_>) {
        if self.len.get() != 0 {
            self.settle_cold(core);
        }
    }

    #[cold]
    #[inline(never)]
    fn settle_cold(&self, core: &StageCore<'_>) {
        let mut entries = self.entries.borrow_mut();
        entries.retain(|entry| {
            if !core.allocated_in_innermost(entry.holder) {
                return true;
            }
            // SAFETY: the member is the `OptRefCell` of the holder (checked
            // when the entry was made), whose storage is live: a rewind
            // that frees the holder drops the entry first. The holder was
            // allocated in the innermost open region (or, with none open,
            // since the core claimed the arena): a record of the innermost
            // brand exactly. The head is null or a record that was valid at
            // the brand of a handle of a region now closed, or of one still
            // open: every closed one was kept, or rewound without freeing
            // the head (a rewind drops every entry whose head it frees), so
            // by the module text the head is valid at the innermost brand,
            // which the holder's storage does not outlive. Readers read the
            // member through its cell.
            unsafe { entry.member.as_ref().set(entry.head.get()) };
            false
        });
        self.len.set(entries.len());
    }

    /// The rewind to `mark`, before the arena is rewound: every entry whose
    /// holder or head the rewind frees is dropped (C++ leaves that member
    /// pointing into the rewound storage; Rust leaves its value from before
    /// the store, and only an undefined read sees the difference).
    #[inline(always)]
    pub(super) fn drop_rewound(&self, core: &StageCore<'_>, mark: &Mark) {
        if self.len.get() != 0 {
            self.drop_rewound_cold(core, mark);
        }
    }

    #[cold]
    #[inline(never)]
    fn drop_rewound_cold(&self, core: &StageCore<'_>, mark: &Mark) {
        let mut entries = self.entries.borrow_mut();
        entries.retain(|entry| {
            !(core.allocated_since(mark, entry.holder)
                || core.allocated_since(mark, entry.head.get()))
        });
        self.len.set(entries.len());
    }

    /// Every entry (a root borrow begins).
    #[inline(always)]
    pub(super) fn clear(&self) {
        if self.len.get() != 0 {
            self.entries.borrow_mut().clear();
            self.len.set(0);
        }
    }
}

/// The member `field` names, which must lie inside `holder` (a member of
/// another record that the holder links stops the program, with the check
/// of `set_ref_cell`).
#[inline(always)]
fn member_of<'h, T>(
    holder: &'h T,
    field: impl FnOnce(&'h T) -> &'h OptRefCell<T>,
) -> &'h OptRefCell<T> {
    let member = field(holder);
    member_offset(holder, member);
    member
}

/// How [`Spec::tail_link`] stores into a member: at once, or deferred.
pub enum TailLink<'s, T> {
    /// The holder was allocated in the innermost open region, at the
    /// handle's brand exactly: an ordinary late fill.
    Fill(LateFill<'s, T>),
    /// The holder predates the innermost open region: the store waits in
    /// the core.
    Deferred(DeferredHead<'s, T>),
}

/// The right to set the value of one deferred store ([`Spec::tail_link`])
/// with nodes of brand `'s`. Invariant in `'s` and `T`, neither `Copy` nor
/// `Clone`, `Send` nor `Sync`, and not liftable or carried into a region:
/// the value is a node of the brand of the region the entry belongs to.
pub struct DeferredHead<'s, T> {
    head: Head,
    _brand: crate::ScopeBrand<'s, T>,
}

impl<'s, T> DeferredHead<'s, T> {
    /// The deferred store's value (C++ `*tail = head`, at the time of that
    /// store). After the entry is gone (the region was closed or rewound),
    /// it is written nowhere.
    #[inline(always)]
    pub fn set(&self, head: Option<RefNode<'s, T>>) {
        self.head
            .set(head.map_or(ptr::null_mut(), |head| head.as_ptr().cast()));
    }
}

impl<T> std::fmt::Debug for DeferredHead<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DeferredHead({:p})", self.head.get())
    }
}

impl<'p, 's: 'p, H: StageHost + 's> Spec<'p, 's, H> {
    /// The latest entry for `member` in this host's table, with its value
    /// at this handle's brand.
    #[inline(always)]
    fn entry_of<T: 'static>(
        &self,
        member: &OptRefCell<T>,
    ) -> Option<(Head, Option<RefNode<'s, T>>)> {
        let head = self.host.stage().links.latest(member)?;
        // SAFETY: an entry of an arena holder exists only until the close
        // that brings the holder into the innermost region, one of a holder
        // outside the arena until the next root borrow (its value cannot
        // outlive that root borrow's brand). Its value was set at the brand
        // of a then live handle
        // (DeferredHead's brand, or unlink_next's handle), so it is a node
        // allocated in that handle's region (or one kept into it) or valid
        // at an enclosing brand. Every region closed since was kept, or
        // rewound without freeing the node (a rewind drops every entry whose
        // head it frees), so by the module text the node is valid at the
        // brand of the region that is innermost now, or of the root, which
        // is `'s` (a usable handle is the innermost live one). The entry's
        // type is `T` (lookups match it).
        let value = unsafe { RefNode::from_nullable(head.get().cast::<T>().cast_const()) };
        Some((head, value))
    }

    /// The right to fill a published record's late members, when it was
    /// allocated by this region or a nested one kept into it. An older
    /// record, a foreign arena or a local must not take a region's links.
    #[inline(always)]
    pub fn late_record<R: 's>(&self, holder: RefNode<'s, R>) -> Option<LateRecord<'s, R>> {
        if !self.host.stage().allocated_in_innermost(holder.as_ptr()) {
            return None;
        }
        // SAFETY: the holder is a shared R live for 's. Its address lies
        // inside storage allocated since the innermost mark (or the root
        // claim), so no reference to it can survive that brand. Its members
        // may be updated only through their cells. This is exactly the
        // brand of this handle, even when the region that allocated the
        // record was nested and has since been kept.
        Some(unsafe { LateRecord::from_raw(NonNull::from(holder.get())) })
    }

    /// C++ assignment to a link, including one on a list held by an
    /// enclosing region. Update an outstanding deferred assignment in
    /// place. A null assignment needs no lifetime extension.
    pub fn store_link<T: 'static>(
        &self,
        holder: RefNode<'s, T>,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRefCell<T>,
        value: Option<RefNode<'s, T>>,
    ) -> Result<(), BadAlloc> {
        let member = member_of(holder.get(), field);
        let core = self.host.stage();
        let target = value.map_or(ptr::null_mut(), RefNode::as_ptr);
        if let Some(head) = core.links.latest(member) {
            head.set(target.cast());
        } else if target.is_null() || core.allocated_in_innermost(holder.as_ptr()) {
            // SAFETY: the null target is valid at every brand. A non-null
            // target lives for 's, the exact brand of this member because
            // its holder was allocated after the innermost region opened.
            // The checked projection names the holder's cell.
            unsafe { member.set(target) };
        } else {
            core.links.push(holder.as_ptr(), member)?.set(target.cast());
        }
        Ok(())
    }

    /// The store C++ makes through `&holder->field` (a tail pointer) from
    /// now on: [`TailLink::Fill`] when `holder` was allocated in the
    /// innermost open region (with none open: in the arena, since the core
    /// claimed it), so the member may take any node of brand `'s`;
    /// otherwise [`TailLink::Deferred`], an entry in the core that the
    /// close bringing `holder` into the innermost region stores, and a
    /// rewind that frees the holder or the value drops. `field` must name a
    /// member of `holder`.
    pub fn tail_link<T: 'static>(
        &self,
        holder: RefNode<'s, T>,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRefCell<T>,
    ) -> Result<TailLink<'s, T>, BadAlloc> {
        let core = self.host.stage();
        let member = member_of(holder.get(), field);
        if core.allocated_in_innermost(holder.as_ptr()) {
            // SAFETY: the member lies inside `holder`, a record allocated
            // since the innermost open region's mark (or, with none open,
            // since the core claimed the arena): a record of the innermost
            // brand exactly, which is this handle's (the usable handle is
            // the innermost region's), freed by no rewind that keeps a node
            // of `'s`. No entry exists for its member (module text). Its
            // readers read the member through the cell.
            return Ok(TailLink::Fill(unsafe { LateFill::from_cell(member) }));
        }
        let head = core.links.push(holder.as_ptr(), member)?;
        Ok(TailLink::Deferred(DeferredHead {
            head,
            _brand: PhantomData,
        }))
    }

    /// C++ `holder->field`: the value of the latest deferred store into the
    /// member, else the member itself. `field` must name a member of
    /// `holder`.
    #[inline(always)]
    pub fn linked<T: 'static>(
        &self,
        holder: RefNode<'s, T>,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRefCell<T>,
    ) -> Option<RefNode<'s, T>> {
        let member = member_of(holder.get(), field);
        match self.entry_of(member) {
            Some((_, value)) => value,
            None => member.get(),
        }
    }

    /// C++ `removed = holder->field; if (removed) holder->field =
    /// removed->field;`, returning `removed` (in-place unlinking from a
    /// list). Both reads see through the table ([`Spec::linked`]). The store
    /// goes to the latest entry of `holder`'s member if it has one; else
    /// it is made at once when `removed`'s
    /// member had no entry (the value came through stored links, which
    /// target records that outlive their holder) or `holder` was allocated
    /// in the innermost region; else it is a new entry for `holder`.
    /// `removed`'s own member, and its entry, stay as they are.
    pub fn unlink_next<T: 'static>(
        &self,
        holder: RefNode<'s, T>,
        field: impl for<'h> Fn(&'h T) -> &'h OptRefCell<T>,
    ) -> Result<Option<RefNode<'s, T>>, BadAlloc> {
        let member = member_of(holder.get(), &field);
        let (holder_entry, removed) = match self.entry_of(member) {
            Some((head, value)) => (Some(head), value),
            None => (None, member.get()),
        };
        let Some(removed) = removed else {
            return Ok(None);
        };
        let removed_member = member_of(removed.get(), &field);
        let (removed_entry, next) = match self.entry_of(removed_member) {
            Some((head, value)) => (Some(head), value),
            None => (None, removed_member.get()),
        };
        let next_ptr = next.map_or(ptr::null_mut(), RefNode::as_ptr);
        match (holder_entry, removed_entry) {
            (Some(head), _) => head.set(next_ptr.cast()),
            (None, None) => {
                // SAFETY: `removed` came from `holder`'s member and `next`
                // from `removed`'s, both stored links: a stored link targets
                // a record that outlives every read of the record holding it
                // (OptRefCell's invariant), so `next` outlives every read of
                // `removed`, hence of `holder`. Readers read the member
                // through its cell.
                unsafe { member.set(next_ptr) }
            }
            (None, Some(_)) => match self.tail_link(holder, &field)? {
                TailLink::Fill(mut fill) => fill.fill(next),
                TailLink::Deferred(head) => head.set(next),
            },
        }
        Ok(Some(removed))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{RegionMark, SaveToken, Speculated};
    use super::*;
    use crate::arena_h::Arena;
    use crate::stage::LiftRefNode;
    use crate::zeroed::Zeroed;

    struct Item {
        value: u64,
        next: OptRefCell<Item>,
    }
    impl Zeroed for Item {
        const ZEROED: Self = Self {
            value: 0,
            next: OptRefCell::null(),
        };
    }

    /// A host that opens and closes its regions in the core, as the parser
    /// does: the kept callback `commit` closes the region.
    struct RegionHost<'a> {
        core: StageCore<'a>,
    }
    // SAFETY: stage returns the one core this host owns, and restore
    // rewinds it to the mark save took.
    unsafe impl StageHost for RegionHost<'_> {
        type Checkpoint = (Mark, RegionMark);
        type RestoreError = ();
        fn stage(&self) -> &StageCore<'_> {
            &self.core
        }
        fn save(&self, _: SaveToken) -> (Mark, RegionMark) {
            (self.core.mark(), self.core.open_region())
        }
        /// # Safety
        /// The checkpoint belongs to this host's innermost open region,
        /// and no records to be rewound are used after the restore.
        unsafe fn restore(&self, (mark, region): &(Mark, RegionMark)) -> Result<(), ()> {
            // SAFETY: restore's contract: the mark of the save being undone.
            unsafe { self.core.rewind_region(region, mark) };
            Ok(())
        }
        fn restore_failed(_: ()) -> ! {
            unreachable!()
        }
    }

    /// A host that does not register its regions (it marks and rewinds the
    /// arena itself): the core counts them for it.
    struct MarkHost<'a> {
        core: StageCore<'a>,
    }
    // SAFETY: this host owns its one core and restores the arena to
    // exactly the mark it returned from save. No other state is exposed.
    unsafe impl StageHost for MarkHost<'_> {
        type Checkpoint = Mark;
        type RestoreError = ();
        fn stage(&self) -> &StageCore<'_> {
            &self.core
        }
        fn save(&self, _: SaveToken) -> Mark {
            self.core.mark()
        }
        /// # Safety
        /// The checkpoint belongs to this host's innermost open region,
        /// and no records to be rewound are used after the restore.
        unsafe fn restore(&self, mark: &Mark) -> Result<(), ()> {
            // SAFETY: restore's contract: the mark of the save being undone.
            unsafe { self.core.rewind(mark) };
            Ok(())
        }
        fn restore_failed(_: ()) -> ! {
            unreachable!()
        }
    }

    type P<'p, 's, 'a> = Spec<'p, 's, RegionHost<'a>>;

    fn item<'s, H: StageHost>(p: &Spec<'_, 's, H>, value: u64) -> RefNode<'s, Item> {
        let mut draft = p.arena().alloc_zeroed::<Item>().unwrap();
        draft.set(|i| &i.value, value);
        draft.publish_ref()
    }

    /// Enough records at the handle's brand to take a fresh arena block, so
    /// that a rewind past them frees memory (Miri reports a later read).
    fn fill_block<H: StageHost>(p: &Spec<'_, '_, H>) {
        for value in 0..2100 {
            let _ = item(p, value);
        }
    }

    fn values(mut at: Option<RefNode<'_, Item>>) -> Vec<u64> {
        let mut out = Vec::new();
        while let Some(i) = at {
            out.push(i.get().value);
            at = i.get().next.get();
        }
        out
    }

    fn seen<'s, H: StageHost>(p: &Spec<'_, 's, H>, mut at: Option<RefNode<'s, Item>>) -> Vec<u64> {
        let mut out = Vec::new();
        while let Some(i) = at {
            out.push(i.get().value);
            at = p.linked(i, |i| &i.next);
        }
        out
    }

    fn commit(p: P<'_, '_, '_>, (_, region): &(Mark, RegionMark)) -> Result<(), ()> {
        p.host().core.finish_kept(region);
        Ok(())
    }

    fn deferred<'s, H: StageHost>(
        p: &Spec<'_, 's, H>,
        holder: RefNode<'s, Item>,
    ) -> DeferredHead<'s, Item> {
        match p.tail_link(holder, |i| &i.next).unwrap() {
            TailLink::Deferred(head) => head,
            TailLink::Fill(_) => panic!("expected a deferred link"),
        }
    }

    fn filled<'s, H: StageHost>(
        p: &Spec<'_, 's, H>,
        holder: RefNode<'s, Item>,
    ) -> LateFill<'s, Item> {
        match p.tail_link(holder, |i| &i.next).unwrap() {
            TailLink::Fill(fill) => fill,
            TailLink::Deferred(_) => panic!("expected a fill"),
        }
    }

    fn stopped(attempt: impl FnOnce()) -> bool {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
    }

    fn entries(p: &Spec<'_, '_, impl StageHost>) -> usize {
        p.host().stage().links.len.get()
    }

    fn depth(p: &Spec<'_, '_, impl StageHost>) -> u32 {
        p.host().stage().depth.get()
    }

    #[test]
    fn regions_close_innermost_first_and_once() {
        let mut arena = Arena::new();
        let core = StageCore::new(&mut arena);
        let outer = core.open_region();
        let inner = core.open_region();
        assert!(stopped(|| core.finish_kept(&outer)));
        core.finish_kept(&inner);
        assert!(stopped(|| core.finish_kept(&inner)));
        let mark = core.mark();
        // SAFETY: nothing was allocated since the mark.
        assert!(stopped(|| unsafe { core.rewind_region(&inner, &mark) }));
        // Two siblings at one depth and one cursor: the first's token is
        // taken, so it cannot close the second.
        let first = core.open_region();
        core.finish_kept(&first);
        let second = core.open_region();
        assert!(stopped(|| core.finish_kept(&first)));
        // SAFETY: this is the open sibling's mark. No allocation has
        // occurred since recording it and the region is the innermost.
        unsafe { core.rewind_region(&second, &mark) };
        core.finish_kept(&outer);
        assert_eq!(core.depth.get(), 0);
    }

    #[test]
    fn a_fill_in_the_innermost_region_and_a_deferred_link_behind_an_older_holder() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let outer = item(&p, 1);
        filled(&p, outer).fill(Some(item(&p, 2)));
        assert_eq!(values(Some(outer)), [1, 2]);
        let kept = p
            .rb()
            .speculate_with::<LiftRefNode<Item>, LiftRefNode<Item>, (), ()>(
                outer.next.get().unwrap(),
                |q, last, _| {
                    fill_block(&q);
                    let head = deferred(&q, last);
                    let own = item(&q, 3);
                    head.set(Some(own));
                    filled(&q, own).fill(Some(item(&q, 4)));
                    assert_eq!(values(Some(last)), [2]);
                    assert_eq!(seen(&q, Some(last)), [2, 3, 4]);
                    Ok(Speculated::Kept(own))
                },
                commit,
            );
        let Ok(Speculated::Kept(own)) = kept else {
            panic!("kept")
        };
        assert_eq!(entries(&p), 0);
        assert_eq!(values(Some(outer)), [1, 2, 3, 4]);
        assert_eq!(own.value, 3);
    }

    #[test]
    fn published_records_and_direct_stores_obey_the_innermost_mark() {
        let local = Item::ZEROED;
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        assert!(p.late_record(RefNode::from_ref(&local)).is_none());
        let older = item(&p, 1);
        p.late_record(older)
            .unwrap()
            .fill_ref(|i| &i.next, Some(item(&p, 2)));
        let kept = p
            .rb()
            .speculate_with::<LiftRefNode<Item>, LiftRefNode<Item>, (), ()>(
                older,
                |q, older, _| {
                    assert!(q.late_record(older).is_none());
                    let own = item(&q, 3);
                    q.store_link(older, |i| &i.next, Some(item(&q, 4))).unwrap();
                    assert_eq!(seen(&q, Some(older)), [1, 4]);
                    q.store_link(older, |i| &i.next, Some(own)).unwrap();
                    q.store_link(own, |i| &i.next, Some(item(&q, 5))).unwrap();
                    assert_eq!(seen(&q, Some(older)), [1, 3, 5]);
                    assert_eq!(values(Some(older)), [1, 2]);
                    Ok(Speculated::Kept(own))
                },
                commit,
            )
            .unwrap()
            .kept()
            .unwrap();
        assert_eq!(values(Some(older)), [1, 3, 5]);
        p.late_record(kept).unwrap().fill_ref(|i| &i.next, None);
        let rewound = p.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
            older,
            |q, older, _| {
                q.store_link(older, |i| &i.next, None).unwrap();
                assert!(older.next.get().is_none());
                q.store_link(older, |i| &i.next, Some(item(&q, 6))).unwrap();
                Ok(Speculated::Rewound(()))
            },
            commit,
        );
        assert_eq!(rewound, Ok(Speculated::Rewound(())));
        assert!(older.next.get().is_none());
    }

    #[test]
    fn a_rewind_drops_the_links_whose_records_it_frees() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let outer = item(&p, 1);
        let rewound = p.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
            outer,
            |q, outer, _| {
                fill_block(&q);
                deferred(&q, outer).set(Some(item(&q, 2)));
                assert_eq!(seen(&q, Some(outer)), [1, 2]);
                Ok(Speculated::Rewound(()))
            },
            commit,
        );
        assert_eq!(rewound, Ok(Speculated::Rewound(())));
        assert_eq!(entries(&p), 0);
        assert_eq!(values(Some(outer)), [1]);
        assert_eq!(seen(&p, Some(outer)), [1]);
        // The storage is handed out again; the holder never named it.
        fill_block(&p);
        assert_eq!(values(Some(outer)), [1]);
    }

    /// C++ keeps a store that a rewind does not free (an older record, or
    /// null): it is made at the close, rewound or kept, after which its
    /// holder is innermost.
    #[test]
    fn a_rewind_keeps_a_store_it_does_not_free() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let a = item(&p, 1);
        let b = item(&p, 2);
        let rewound = p
            .rb()
            .speculate_with::<(LiftRefNode<Item>, LiftRefNode<Item>), (), (), ()>(
                (a, b),
                |mut q, (a, b), _| {
                    fill_block(&q);
                    let m = item(&q, 3);
                    let n = item(&q, 4);
                    type Two = (LiftRefNode<Item>, LiftRefNode<Item>);
                    let inner = q.rb().speculate_with::<(Two, Two), (), (), ()>(
                        ((a, b), (m, n)),
                        |r, ((a, b), (m, n)), _| {
                            fill_block(&r);
                            deferred(&r, a).set(Some(b));
                            deferred(&r, m).set(Some(n));
                            Ok(Speculated::Rewound(()))
                        },
                        commit,
                    );
                    assert_eq!(inner, Ok(Speculated::Rewound(())));
                    // Both kept by the inner rewind: the holder of this
                    // region's is innermost now, so it is stored; the older
                    // one is seen through, not stored yet.
                    assert_eq!(values(Some(m)), [3, 4]);
                    assert_eq!(entries(&q), 1);
                    assert_eq!(seen(&q, Some(a)), [1, 2]);
                    assert_eq!(values(Some(a)), [1]);
                    Ok(Speculated::Rewound(()))
                },
                commit,
            );
        assert_eq!(rewound, Ok(Speculated::Rewound(())));
        assert_eq!(entries(&p), 0);
        assert_eq!(values(Some(a)), [1, 2]);
    }

    #[test]
    fn links_wait_until_their_holder_is_innermost() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        for keep in [true, false] {
            let outer = item(&p, 1);
            let result = p.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
                outer,
                |mut q, outer, _| {
                    fill_block(&q);
                    // A sibling rewound before the one that links.
                    let _ = q.rb().speculate::<(), (), ()>(
                        |r, _| {
                            fill_block(&r);
                            Ok(Speculated::Rewound(()))
                        },
                        commit,
                    );
                    let inner = q.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
                        outer,
                        |r, outer, _| {
                            fill_block(&r);
                            deferred(&r, outer).set(Some(item(&r, 2)));
                            Ok(Speculated::Kept(()))
                        },
                        commit,
                    );
                    assert_eq!(inner, Ok(Speculated::Kept(())));
                    assert_eq!(entries(&q), 1);
                    assert_eq!(values(Some(outer)), [1]);
                    assert_eq!(seen(&q, Some(outer)), [1, 2]);
                    // A later sibling, rewound or kept, neither stores nor
                    // drops it.
                    let _ = q.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
                        outer,
                        |r, outer, _| {
                            fill_block(&r);
                            assert_eq!(seen(&r, Some(outer)), [1, 2]);
                            Ok(Speculated::Rewound(()))
                        },
                        commit,
                    );
                    let _ = q
                        .rb()
                        .speculate::<(), (), ()>(|_, _| Ok(Speculated::Kept(())), commit);
                    assert_eq!(entries(&q), 1);
                    Ok(if keep {
                        Speculated::Kept(())
                    } else {
                        Speculated::Rewound(())
                    })
                },
                commit,
            );
            assert!(result.is_ok());
            assert_eq!(entries(&p), 0);
            if keep {
                assert_eq!(values(Some(outer)), [1, 2]);
            } else {
                assert_eq!(values(Some(outer)), [1]);
            }
        }
    }

    /// The innermost region's mark is put back at every close: a record of
    /// the region allocated before a sibling opened and closed is still
    /// innermost (lane S's later rounds rely on it), and a link deferred
    /// in a nested region is stored at the close that brings its holder
    /// inside.
    #[test]
    fn a_holder_behind_a_closed_sibling_is_still_innermost() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let older = item(&p, 0);
        let kept = p.rb().speculate::<(), (), ()>(
            |mut q, _| {
                let early = item(&q, 1);
                assert!(q.host().core.allocated_in_innermost(early.as_ptr()));
                assert!(!q.host().core.allocated_in_innermost(older.as_ptr()));
                let _ = q.rb().speculate::<(), (), ()>(
                    |r, _| {
                        fill_block(&r);
                        Ok(Speculated::Kept(()))
                    },
                    commit,
                );
                let _ = q.rb().speculate::<(), (), ()>(
                    |r, _| {
                        fill_block(&r);
                        Ok(Speculated::Rewound(()))
                    },
                    commit,
                );
                assert!(q.host().core.allocated_in_innermost(early.as_ptr()));
                assert!(!q.host().core.allocated_in_innermost(older.as_ptr()));
                let late = item(&q, 3);
                filled(&q, early).fill(Some(late));
                let inner = q.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
                    late,
                    |r, late, _| {
                        fill_block(&r);
                        assert!(!r.host().core.allocated_in_innermost(late.as_ptr()));
                        deferred(&r, late).set(Some(item(&r, 4)));
                        assert_eq!(values(Some(late)), [3]);
                        Ok(Speculated::Kept(()))
                    },
                    commit,
                );
                assert_eq!(inner, Ok(Speculated::Kept(())));
                // Stored by the close that made `late` innermost.
                assert_eq!(entries(&q), 0);
                assert_eq!(values(Some(early)), [1, 3, 4]);
                Ok(Speculated::Kept(()))
            },
            commit,
        );
        assert_eq!(kept, Ok(Speculated::Kept(())));
        assert_eq!(entries(&p), 0);
    }

    /// The mark's block: a record in a newer block counts, one before the
    /// open does not, whichever block holds it; a region opened on an empty
    /// arena counts every block; a nested region's close puts the mark
    /// back.
    #[test]
    fn the_innermost_mark_across_blocks() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let _ = p.rb().speculate::<(), (), ()>(
            |q, _| {
                // Opened on the empty arena.
                let first = item(&q, 1);
                assert!(q.host().core.allocated_in_innermost(first.as_ptr()));
                Ok(Speculated::Kept(()))
            },
            commit,
        );
        let before = item(&p, 2);
        let _ = p.rb().speculate::<(), (), ()>(
            |mut q, _| {
                fill_block(&q);
                let newer = item(&q, 3);
                assert!(q.host().core.allocated_in_innermost(newer.as_ptr()));
                assert!(!q.host().core.allocated_in_innermost(before.as_ptr()));
                // Nested regions in fresh blocks, rewound with them.
                let _ = q.rb().speculate::<(), (), ()>(
                    |mut r, _| {
                        fill_block(&r);
                        let _ = r.rb().speculate::<(), (), ()>(
                            |s, _| {
                                let _ = item(&s, 4);
                                Ok(Speculated::Kept(()))
                            },
                            commit,
                        );
                        Ok(Speculated::Rewound(()))
                    },
                    commit,
                );
                assert!(!q.host().core.allocated_in_innermost(before.as_ptr()));
                assert!(q.host().core.allocated_in_innermost(newer.as_ptr()));
                fill_block(&q);
                let last = item(&q, 5);
                assert!(!q.host().core.allocated_in_innermost(before.as_ptr()));
                assert!(q.host().core.allocated_in_innermost(newer.as_ptr()));
                assert!(q.host().core.allocated_in_innermost(last.as_ptr()));
                Ok(Speculated::Kept(()))
            },
            commit,
        );
        assert!(p.host().core.allocated_in_innermost(before.as_ptr()));
    }

    #[test]
    fn a_deeper_head_is_dropped_by_the_deeper_rewind() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let outer = item(&p, 1);
        let kept = p.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
            outer,
            |mut q, outer, _| {
                fill_block(&q);
                let segment = item(&q, 2);
                deferred(&q, outer).set(Some(segment));
                let _ = q
                    .rb()
                    .speculate_with::<(LiftRefNode<Item>, LiftRefNode<Item>), (), (), ()>(
                        (outer, segment),
                        |r, (outer, segment), _| {
                            fill_block(&r);
                            // segment -> deeper (an entry: the segment
                            // predates this region), then unlinking the
                            // segment sets the outer entry's head to the
                            // deeper record.
                            deferred(&r, segment).set(Some(item(&r, 3)));
                            let removed = r.unlink_next(outer, |i| &i.next).unwrap();
                            assert_eq!(removed.map(|i| i.value), Some(2));
                            assert_eq!(seen(&r, Some(outer)), [1, 3]);
                            Ok(Speculated::Rewound(()))
                        },
                        commit,
                    );
                // The deeper rewind dropped both: C++ leaves the members
                // pointing into the rewound storage.
                assert_eq!(entries(&q), 0);
                assert_eq!(seen(&q, Some(outer)), [1]);
                fill_block(&q);
                Ok(Speculated::Kept(()))
            },
            commit,
        );
        assert_eq!(kept, Ok(Speculated::Kept(())));
        assert_eq!(values(Some(outer)), [1]);
    }

    #[test]
    fn unlinking_through_the_table() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        // Both links stored: a store at once.
        let a = item(&p, 1);
        let b = item(&p, 2);
        let c = item(&p, 3);
        filled(&p, a).fill(Some(b));
        filled(&p, b).fill(Some(c));
        assert_eq!(
            p.unlink_next(a, |i| &i.next).unwrap().map(|i| i.value),
            Some(2)
        );
        assert_eq!(values(Some(a)), [1, 3]);
        assert_eq!(values(Some(b)), [2, 3]);
        // The null case.
        assert!(p.unlink_next(c, |i| &i.next).unwrap().is_none());
        let kept = p
            .rb()
            .speculate_with::<(LiftRefNode<Item>, LiftRefNode<Item>), (), (), ()>(
                (a, c),
                |q, (a, c), _| {
                    fill_block(&q);
                    // An entry at the holder: its head moves to the next record.
                    let s1 = item(&q, 4);
                    let s2 = item(&q, 5);
                    deferred(&q, c).set(Some(s1));
                    filled(&q, s1).fill(Some(s2));
                    assert_eq!(
                        q.unlink_next(c, |i| &i.next).unwrap().map(|i| i.value),
                        Some(4)
                    );
                    assert_eq!(seen(&q, Some(c)), [3, 5]);
                    assert_eq!(entries(&q), 1);
                    // An entry at the removed record, an older holder: a new
                    // entry at the holder; the removed record keeps its own.
                    assert_eq!(
                        q.unlink_next(a, |i| &i.next).unwrap().map(|i| i.value),
                        Some(3)
                    );
                    assert_eq!(entries(&q), 2);
                    assert_eq!(seen(&q, Some(a)), [1, 5]);
                    assert_eq!(seen(&q, Some(c)), [3, 5]);
                    assert_eq!(values(Some(a)), [1, 3]);
                    // An entry at the removed record, a holder of this region: a
                    // store at once.
                    let h = item(&q, 6);
                    filled(&q, h).fill(Some(c));
                    assert_eq!(
                        q.unlink_next(h, |i| &i.next).unwrap().map(|i| i.value),
                        Some(3)
                    );
                    assert_eq!(values(Some(h)), [6, 5]);
                    Ok(Speculated::Kept(()))
                },
                commit,
            );
        assert_eq!(kept, Ok(Speculated::Kept(())));
        assert_eq!(entries(&p), 0);
        assert_eq!(values(Some(a)), [1, 5]);
        assert_eq!(values(Some(c)), [3, 5]);
    }

    #[test]
    fn a_root_borrow_empties_the_table() {
        let local = Item {
            value: 9,
            next: OptRefCell::null(),
        };
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        {
            let mut p = Spec::root(&mut host);
            // A holder outside the arena gets an entry even with no region
            // open, which no close stores.
            deferred(&p, RefNode::from_ref(&local)).set(Some(item(&p, 1)));
            let _ = p
                .rb()
                .speculate::<(), (), ()>(|_, _| Ok(Speculated::Kept(())), commit);
            assert_eq!(seen(&p, Some(RefNode::from_ref(&local))), [9, 1]);
            assert_eq!(entries(&p), 1);
        }
        {
            let p = Spec::root(&mut host);
            assert_eq!(entries(&p), 0);
            assert_eq!(seen(&p, Some(RefNode::from_ref(&local))), [9]);
        }
        drop(host);
        drop(arena);
        assert!(local.next.get().is_none());
    }

    #[test]
    fn a_holder_of_another_arena_is_never_filled() {
        let mut other_arena = Arena::new();
        let mut other = RegionHost {
            core: StageCore::new(&mut other_arena),
        };
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let q = Spec::root(&mut other);
        let foreign = item(&q, 1);
        {
            let p = Spec::root(&mut host);
            deferred(&p, foreign).set(Some(item(&p, 2)));
            let _ = p.speculate::<(), (), ()>(|_, _| Ok(Speculated::Kept(())), commit);
        }
        drop(host);
        drop(arena);
        assert!(foreign.next.get().is_none());
    }

    #[test]
    fn a_host_that_does_not_register_its_regions() {
        let mut arena = Arena::new();
        let mut host = MarkHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let outer = item(&p, 1);
        let rewound = p.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
            outer,
            |q, outer, _| {
                fill_block(&q);
                assert_eq!(depth(&q), 1);
                deferred(&q, outer).set(Some(item(&q, 2)));
                Ok(Speculated::Rewound(()))
            },
            |_, _| Ok(()),
        );
        assert_eq!(rewound, Ok(Speculated::Rewound(())));
        assert_eq!(entries(&p), 0);
        assert_eq!(depth(&p), 0);
        let kept = p.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
            outer,
            |q, outer, _| {
                fill_block(&q);
                deferred(&q, outer).set(Some(item(&q, 3)));
                Ok(Speculated::Kept(()))
            },
            |_, _| Ok(()),
        );
        assert_eq!(kept, Ok(Speculated::Kept(())));
        assert_eq!(values(Some(outer)), [1, 3]);
        assert_eq!(depth(&p), 0);
    }

    #[test]
    fn a_failing_kept_callback_still_closes_the_region() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let outer = item(&p, 1);
        let failed = p.rb().speculate_with::<LiftRefNode<Item>, (), (), ()>(
            outer,
            |q, outer, _| {
                deferred(&q, outer).set(Some(item(&q, 2)));
                Ok(Speculated::Kept(()))
            },
            |_, _| Err(()),
        );
        assert_eq!(failed, Err(()));
        assert_eq!(values(Some(outer)), [1, 2]);
        assert_eq!(depth(&p), 0);
    }

    #[test]
    fn a_member_outside_the_holder_is_refused() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let p = Spec::root(&mut host);
        let a = item(&p, 1);
        let b = item(&p, 2);
        filled(&p, a).fill(Some(b));
        assert!(stopped(|| {
            let _ = p.tail_link(a, |i| &i.next.get().unwrap().get().next);
        }));
        assert!(stopped(|| {
            let _ = p.linked(a, |i| &i.next.get().unwrap().get().next);
        }));
    }

    #[test]
    fn a_region_left_open_inside_stops_before_the_rewind() {
        let mut arena = Arena::new();
        let mut host = MarkHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let inside = Cell::new(None);
        let leaked = Cell::new(None);
        assert!(stopped(|| {
            let _ = p.rb().speculate::<(), (), ()>(
                |q, _| {
                    fill_block(&q);
                    leaked.set(Some(q.host().core.open_region()));
                    inside.set(Some(q.host().core.mark().next));
                    Ok(Speculated::Rewound(()))
                },
                |_, _| Ok(()),
            );
        }));
        // Nothing was rewound, and both regions are still open.
        assert_eq!(Some(p.host().core.mark().next), inside.get());
        assert_eq!(depth(&p), 2);
        // A kept region with one left open inside stops at its close.
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let mut p = Spec::root(&mut host);
        let leaked_kept = Cell::new(None);
        assert!(stopped(|| {
            let _ = p.rb().speculate::<(), (), ()>(
                |q, _| {
                    leaked_kept.set(Some(q.host().core.open_region()));
                    Ok(Speculated::Kept(()))
                },
                commit,
            );
        }));
        assert_eq!(depth(&p), 2);
        assert!(leaked_kept.take().is_some());
    }

    #[test]
    fn a_region_left_open_stops_the_root() {
        let mut arena = Arena::new();
        let mut host = RegionHost {
            core: StageCore::new(&mut arena),
        };
        let region = host.core.open_region();
        assert!(stopped(|| {
            let _ = Spec::root(&mut host);
        }));
        host.core.finish_kept(&region);
        let _ = Spec::root(&mut host);
    }
}
