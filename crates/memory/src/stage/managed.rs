// SPDX-License-Identifier: Apache-2.0
//! A stage that owns the association between one arena, a client's state
//! and the records visible across tentative calls. Only the leaf can take
//! and restore a checkpoint of that storage. The client's checkpoint is
//! just its own logic. Its callbacks own no part of the memory proof.

use super::{Liftable, Mark, Outlives, SaveToken, Spec, StageCore, StageHost};
use crate::arena_h::Arena;
use crate::node::{LateRecord, RefNode, member_offset};
use crate::{BadAlloc, vector};
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::{self, NonNull};

/// A reservation in a staged arena. A reservation may be rewound, so this
/// view never returns a pointer, a reference, or a handle into its storage.
#[derive(Clone, Copy)]
pub struct Reservations<'a> {
    arena: NonNull<Arena>,
    _claim: PhantomData<&'a Arena>,
}
impl Reservations<'_> {
    #[inline(always)]
    pub fn reserve<T>(self) -> Result<(), BadAlloc> {
        // SAFETY: StageCore::reservations ties this copy to its exclusive
        // arena claim. Nothing lends the arena record and the allocation
        // runs no client code. Only the request is made, as for a scope
        // record whose storage is in a separate monotonic arena.
        unsafe { (*self.arena.as_ptr()).allocate(size_of::<T>(), align_of::<T>())? };
        Ok(())
    }
}
impl<'a> StageCore<'a> {
    #[inline(always)]
    pub fn reservations(&self) -> Reservations<'a> {
        Reservations {
            arena: self.arena,
            _claim: PhantomData,
        }
    }
}

/// Safe callbacks for the part of a checkpoint that holds no branded data.
pub trait StageState: Sized {
    type Fields: StageFields;
    type Checkpoint;
    type Error;
    fn save(&self, fields: &Self::Fields) -> Self::Checkpoint;
    fn before_restore(&self, _: &Self::Checkpoint) {}
    fn restore(&self, saved: &Self::Checkpoint) -> Result<(), Self::Error>;
    fn restore_failed(error: Self::Error) -> !;
    fn rooted(&mut self) {}
}

mod sealed {
    use super::*;
    // A projection receives &Fields. Even if a caller brings the methods
    // below into scope, only the owner has a key for resetting any field.
    pub struct Key(());
    pub(super) const KEY: Key = Key(());
    pub trait Fields {
        type Saved;
        fn fresh() -> Self;
        fn rooted(&self, key: &Key);
        fn save(&self, key: &Key) -> Self::Saved;
        fn restore(&self, key: &Key, saved: &Self::Saved, core: &StageCore<'_>, mark: &Mark);
        fn kept(&self, _: &Key, _: &Self::Saved) {}
        fn rewind_runs(&self, _: &Key, _: &Self::Saved) {}
    }
}
use sealed::{Fields, KEY, Key};

/// A leaf-owned field or tuple of such fields. There is no way to insert
/// user code into the storage's rollback protocol.
pub trait StageFields: Fields {}
impl<T: Fields> StageFields for T {}
impl Fields for () {
    type Saved = ();
    fn fresh() {}
    fn rooted(&self, _: &Key) {}
    fn save(&self, _: &Key) {}
    fn restore(&self, _: &Key, _: &(), _: &StageCore<'_>, _: &Mark) {}
}

macro_rules! fields {
    ($($index:tt $name:ident),+) => {
        impl<$($name: Fields),+> Fields for ($($name,)+) {
            type Saved = ($($name::Saved,)+);
            #[inline(always)]
            fn fresh() -> Self { ($($name::fresh(),)+) }
            #[inline(always)]
            fn rooted(&self, key: &Key) { $(self.$index.rooted(key);)+ }
            #[inline(always)]
            fn save(&self, key: &Key) -> Self::Saved { ($(self.$index.save(key),)+) }
            #[inline(always)]
            fn restore(&self, key: &Key, saved: &Self::Saved, core: &StageCore<'_>, mark: &Mark) {
                $(self.$index.restore(key, &saved.$index, core, mark);)+
            }
            #[inline(always)]
            fn rewind_runs(&self, key: &Key, saved: &Self::Saved) { $(self.$index.rewind_runs(key, &saved.$index);)+ }
            #[inline(always)]
            fn kept(&self, key: &Key, saved: &Self::Saved) { $(self.$index.kept(key, &saved.$index);)+ }
        }
    }
}
fields!(0 A, 1 B);
fields!(0 A, 1 B, 2 C);
fields!(0 A, 1 B, 2 C, 3 D);
fields!(0 A, 1 B, 2 C, 3 D, 4 E);
fields!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F);
fields!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G);
fields!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H);

/// The sole owner of a speculative parse. A shared borrow exposes only
/// ordinary state and the scalar statistics of the sealed fields.
///
/// ```compile_fail,E0499
/// use urc_memory::stage::{ManagedStage, Spec, StageState};
/// fn two<H: StageState>(owner: &mut ManagedStage<'_,H>) {
///     let first = Spec::root(owner);
///     let second = Spec::root(owner);
///     std::hint::black_box((first, second));
/// }
/// ```
///
/// ```compile_fail,E0499
/// use urc_memory::stage::{ManagedStage, Spec, StageState};
/// fn nested<H: StageState>(owner: &mut ManagedStage<'_,H>) {
///     let active = Spec::root(owner);
///     let state = owner.state_mut();
///     std::hint::black_box((active, state));
/// }
/// ```
///
/// ```compile_fail
/// use urc_memory::stage::{LiftRef, ManagedStage, StageState};
/// fn escape<'a,H: StageState + 'static>(p: &mut ManagedStage<'a,H>) -> &'a H {
///     p.run::<LiftRef<H>,()>(|q,_| Ok(&**q.host())).unwrap()
/// }
/// ```
pub struct ManagedStage<'a, H: StageState> {
    state: H,
    fields: H::Fields,
    core: StageCore<'a>,
    _invariant: PhantomData<fn(H) -> H>,
}

impl<'a, H: StageState> ManagedStage<'a, H> {
    pub fn new(core: StageCore<'a>, state: H) -> Self {
        Self {
            state,
            fields: H::Fields::fresh(),
            core,
            _invariant: PhantomData,
        }
    }

    /// Read scalar statistics from the sealed records. Only the stage
    /// can reset their contents or read a branded record.
    pub fn fields(&self) -> &H::Fields {
        &self.fields
    }

    pub fn state_mut(&mut self) -> &mut H {
        &mut self.state
    }
    /// Lend an independent root brand, exporting only a result that can
    /// be kept in the arena. The borrow of the host is shorter than the
    /// brand: no reference to the host can be published alongside the tree.
    pub fn run<L: Liftable + 'a, E>(
        &mut self,
        body: impl for<'s, 'p> FnOnce(Spec<'p, 's, Self>, Outlives<'a, 's>) -> Result<L::At<'s>, E>,
    ) -> Result<L::At<'a>, E>
    where
        H: 'a,
    {
        self.core.rooted();
        self.rooted();
        let root: Spec<'_, 'a, Self> = Spec {
            host: self,
            _brand: PhantomData,
            _not_sync: PhantomData,
        };
        body(root, Outlives::new())
    }
}
impl<H: StageState> Deref for ManagedStage<'_, H> {
    type Target = H;
    #[inline(always)]
    fn deref(&self) -> &H {
        &self.state
    }
}

pub struct Saved<H: StageState> {
    pub state: H::Checkpoint,
    fields: <H::Fields as Fields>::Saved,
    mark: Mark,
}

// SAFETY: the unique core is a private member. The root and every restore
// reset every sealed field that could hold a dead record, without asking
// the client to do it. The client's ordinary data has no branded borrow.
// A root lends the stage exclusively and reborrows exclude their parent.
unsafe impl<H: StageState> StageHost for ManagedStage<'_, H> {
    type Checkpoint = Saved<H>;
    type RestoreError = H::Error;
    #[inline(always)]
    fn stage(&self) -> &StageCore<'_> {
        &self.core
    }
    #[inline(always)]
    fn save(&self, _: SaveToken) -> Saved<H> {
        let state = self.state.save(&self.fields);
        let mark = self.core.mark();
        Saved {
            state,
            mark,
            fields: self.fields.save(&KEY),
        }
    }
    /// # Safety
    /// The innermost open region is being abandoned. The checkpoint
    /// belongs to this owner and nothing retains the region's brand.
    #[inline(always)]
    unsafe fn restore(&self, saved: &Saved<H>) -> Result<(), H::Error> {
        self.state.before_restore(&saved.state);
        self.fields
            .restore(&KEY, &saved.fields, &self.core, &saved.mark);
        // SAFETY: save recorded this mark and nested regions have ended.
        // All references to its suffix were confined to the inner brand
        // or cleared above. The region guard closes the region next.
        unsafe { self.core.rewind(&saved.mark) };
        self.fields.rewind_runs(&KEY, &saved.fields);
        self.state.restore(&saved.state)
    }
    #[inline(always)]
    fn committed(&self, _: super::CommitToken, saved: &Saved<H>) {
        self.fields.kept(&KEY, &saved.fields);
    }
    fn restore_failed(error: H::Error) -> ! {
        H::restore_failed(error)
    }
    #[inline(always)]
    fn rooted(&mut self) {
        self.state.rooted();
        self.fields.rooted(&KEY)
    }
}

impl<'p, 's: 'p, 'a: 's, H: StageState + 's> Spec<'p, 's, ManagedStage<'a, H>> {
    #[inline(always)]
    fn field<F: 'p>(&self, select: impl for<'h> FnOnce(&'h H::Fields) -> &'h F) -> &'p F {
        let fields = &self.host.fields;
        let member = select(fields);
        member_offset(fields, member);
        member
    }
}

/// A non-owning reference cell. Policy 0 scopes the value to a callback,
/// 1 restores the value at the save, and 2 keeps a write unless a rewind
/// frees its node.
pub struct RegionCell<T, const POLICY: u8> {
    value: Cell<*mut T>,
    _invariant: PhantomData<fn(T) -> T>,
}
pub type ScopedCell<T> = RegionCell<T, 0>;
pub type SnapshotCell<T> = RegionCell<T, 1>;
pub type PendingCell<T> = RegionCell<T, 2>;

impl<T, const P: u8> Fields for RegionCell<T, P> {
    type Saved = *mut T;
    fn fresh() -> Self {
        Self {
            value: Cell::new(ptr::null_mut()),
            _invariant: PhantomData,
        }
    }
    #[inline(always)]
    fn rooted(&self, _: &Key) {
        self.value.set(ptr::null_mut());
    }
    #[inline(always)]
    fn save(&self, _: &Key) -> *mut T {
        if P == 1 {
            self.value.get()
        } else {
            ptr::null_mut()
        }
    }
    #[inline(always)]
    fn restore(&self, _: &Key, before: &*mut T, core: &StageCore<'_>, mark: &Mark) {
        if P == 1 {
            self.value.set(*before);
        } else if P == 2 {
            let value = self.value.get();
            if !value.is_null() && core.allocated_since(mark, value) {
                self.value.set(ptr::null_mut());
            }
        }
    }
}

/// An opaque writer to a pending cell. Neither the cell nor any read
/// through it is available from a writer.
pub struct PendingWriter<'s, T> {
    cell: NonNull<Cell<*mut T>>,
    _invariant: crate::ScopeBrand<'s, T>,
}
impl<'s, T> PendingWriter<'s, T> {
    #[inline(always)]
    pub fn set(&self, value: Option<RefNode<'s, T>>) {
        // SAFETY: a writer is confined to one handle's invariant brand.
        // Its cell stays in the borrowed host until that brand ends. It
        // cannot be lifted through run or through a region.
        unsafe {
            self.cell
                .as_ref()
                .set(value.map_or(ptr::null_mut(), RefNode::as_ptr))
        };
    }
}

/// Puts an earlier snapshot back when a scalar context guard ends.
pub struct CellRestore<'p, T> {
    cell: &'p Cell<*mut T>,
    before: *mut T,
}
impl<T> Drop for CellRestore<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        self.cell.set(self.before);
    }
}

impl<'p, 's: 'p, 'a: 's, H: StageState + 's> Spec<'p, 's, ManagedStage<'a, H>> {
    #[inline(always)]
    pub fn read_cell<T: 's, const P: u8>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h RegionCell<T, P>,
    ) -> Option<RefNode<'s, T>> {
        let cell = self.field(select);
        // SAFETY: only the setters below store branded nodes. Scoped writes
        // end on return, snapshot writes roll back, and a pending record is
        // discarded before a rewind frees it. The root clears all three.
        unsafe { RefNode::from_nullable(cell.value.get()) }
    }

    #[inline(always)]
    pub fn with_cell<T: 's, R>(
        &mut self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h ScopedCell<T>,
        value: Option<RefNode<'s, T>>,
        body: impl FnOnce(Spec<'_, 's, ManagedStage<'a, H>>) -> R,
    ) -> R {
        let cell = &self.field(select).value;
        let _restore = CellRestore {
            cell,
            before: cell.replace(value.map_or(ptr::null_mut(), RefNode::as_ptr)),
        };
        body(self.rb())
    }

    #[inline(always)]
    pub fn write_snapshot<T: 's>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h SnapshotCell<T>,
        value: Option<RefNode<'s, T>>,
    ) {
        self.field(select)
            .value
            .set(value.map_or(ptr::null_mut(), RefNode::as_ptr));
    }

    #[inline(always)]
    pub fn clear_snapshot<T: 's>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h SnapshotCell<T>,
    ) -> CellRestore<'p, T> {
        let cell = &self.field(select).value;
        CellRestore {
            cell,
            before: cell.replace(ptr::null_mut()),
        }
    }

    #[inline(always)]
    pub fn pending_writer<T: 's>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h PendingCell<T>,
    ) -> PendingWriter<'s, T> {
        PendingWriter {
            cell: NonNull::from(&self.field(select).value),
            _invariant: PhantomData,
        }
    }
}

type ManagedTypes<R, M> = PhantomData<fn(R, M) -> (R, M)>;
/// A queue of record tokens with plain metadata. An older record cannot
/// be interpreted as a writable token of a shorter-lived region. Every
/// region protects the prefix present at save until it closes.
pub struct LateQueue<R, M: Copy> {
    entries: RefCell<Vec<(NonNull<R>, M)>>,
    floor: Cell<usize>,
    _invariant: ManagedTypes<R, M>,
}

impl<R, M: Copy> LateQueue<R, M> {
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.entries.borrow().len()
    }
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.entries.borrow().is_empty()
    }
}

impl<R, M: Copy> Fields for LateQueue<R, M> {
    type Saved = (usize, usize);
    fn fresh() -> Self {
        Self {
            entries: RefCell::new(Vec::new()),
            floor: Cell::new(0),
            _invariant: PhantomData,
        }
    }
    fn rooted(&self, _: &Key) {
        self.entries.borrow_mut().clear();
        self.floor.set(0);
    }
    #[inline(always)]
    fn save(&self, _: &Key) -> Self::Saved {
        let len = self.entries.borrow().len();
        (self.floor.replace(len), len)
    }
    #[inline(always)]
    fn restore(&self, _: &Key, &(floor, len): &Self::Saved, _: &StageCore<'_>, _: &Mark) {
        self.entries.borrow_mut().truncate(len);
        self.floor.set(floor);
    }
    #[inline(always)]
    fn kept(&self, _: &Key, &(floor, _): &Self::Saved) {
        self.floor.set(floor);
    }
}

impl<'p, 's: 'p, 'a: 's, H: StageState + 's> Spec<'p, 's, ManagedStage<'a, H>> {
    #[inline(always)]
    pub fn queue_len<R: 's, M: Copy + 's>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h LateQueue<R, M>,
    ) -> usize {
        self.field(select).entries.borrow().len()
    }

    #[inline(always)]
    pub fn queue_push<R: 's, M: Copy + 's>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h LateQueue<R, M>,
        token: &LateRecord<'s, R>,
        metadata: M,
    ) -> Result<(), BadAlloc> {
        let queue = self.field(select);
        vector::push(
            &mut queue.entries.borrow_mut(),
            (NonNull::from(token.record()), metadata),
        )
    }

    #[inline(always)]
    pub fn queue_get<R: 's, M: Copy + 's>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h LateQueue<R, M>,
        index: usize,
    ) -> (LateRecord<'s, R>, M) {
        let queue = self.field(select);
        assert!(
            index >= queue.floor.get(),
            "late token belongs to an enclosing region"
        );
        let (record, metadata) = queue.entries.borrow()[index];
        // SAFETY: the token had this exact brand on insertion or was
        // committed into it. The protected prefix rules out older tokens.
        // Rollback truncates the queue before freeing the record.
        (unsafe { LateRecord::from_raw(record) }, metadata)
    }

    #[inline(always)]
    pub fn queue_truncate<R: 's, M: Copy + 's>(
        &self,
        select: impl for<'h> FnOnce(&'h H::Fields) -> &'h LateQueue<R, M>,
        len: usize,
    ) {
        let queue = self.field(select);
        assert!(
            len >= queue.floor.get(),
            "cannot replace a protected prefix"
        );
        queue.entries.borrow_mut().truncate(len);
    }
}

mod linked_tables;
pub use linked_tables::{LinkedTables, Tables, Window};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::OptRefCell;
    use crate::stage::{LiftRefNode, Speculated};
    use crate::zeroed::Zeroed;

    struct Record {
        value: u32,
        next: OptRefCell<Record>,
    }
    impl Zeroed for Record {
        const ZEROED: Self = Self {
            value: 0,
            next: OptRefCell::null(),
        };
    }
    struct Host<'a>(&'a Cell<u32>, Cell<u32>);
    impl<'a> StageState for Host<'a> {
        type Fields = (
            ScopedCell<Record>,
            SnapshotCell<Record>,
            PendingCell<Record>,
            LateQueue<Record, u32>,
            LinkedTables<'a, u32, u32, Record, Record>,
            RunQueue<Record, u32, u32>,
        );
        type Checkpoint = u32;
        type Error = ();
        fn save(&self, _: &Self::Fields) -> u32 {
            self.1.get()
        }
        fn restore(&self, saved: &u32) -> Result<(), ()> {
            self.1.set(*saved);
            Ok(())
        }
        fn restore_failed(_: ()) -> ! {
            unreachable!()
        }
    }
    type Handle<'p, 's, 'a> = Spec<'p, 's, ManagedStage<'a, Host<'a>>>;
    fn record<'s>(p: &Handle<'_, 's, '_>, value: u32) -> RefNode<'s, Record> {
        let mut draft = p.arena().alloc_zeroed::<Record>().unwrap();
        draft.set(|r| &r.value, value);
        draft.publish_ref()
    }

    #[test]
    fn snapshots_queues_and_shared_tables_follow_the_innermost_brand() {
        let key = Cell::new(0);
        let mut arena = Arena::new();
        let mut owner = ManagedStage::new(StageCore::new(&mut arena), Host(&key, Cell::new(3)));
        let mut p = Spec::root(&mut owner);
        let first = record(&p, 1);
        p.write_snapshot(|x| &x.1, Some(first));
        p.queue_push(|x| &x.3, &p.late_record(first).unwrap(), 1)
            .unwrap();
        p.with_cell(
            |x| &x.0,
            Some(first),
            |mut q| {
                assert_eq!(q.read_cell(|x| &x.0).unwrap().value, 1);
                let out = q.rb().speculate::<(), (), ()>(
                    |mut r, _| {
                        r.host().1.set(9);
                        let second = record(&r, 2);
                        r.write_snapshot(|x| &x.1, Some(second));
                        r.pending_writer(|x| &x.2).set(Some(second));
                        r.queue_push(|x| &x.3, &r.late_record(second).unwrap(), 2)
                            .unwrap();
                        assert_eq!(r.queue_get(|x| &x.3, 1).1, 2);
                        assert!(
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                || r.queue_get(|x| &x.3, 0)
                            ))
                            .is_err()
                        );
                        let table = r.tables(|x| &x.4);
                        table
                            .push_row(
                                r.host().state.0,
                                7,
                                crate::arena_slice::ArenaSlice::from_slice(&[4, 5]),
                            )
                            .unwrap();
                        table.push_definition(second).unwrap();
                        assert_eq!(table.row(0, 0).1.as_slice(), &[4, 5]);
                        assert_eq!(table.definition(0).unwrap().value, 2);
                        let own = r
                            .rb()
                            .speculate::<LiftRefNode<Record>, (), ()>(
                                |inner, _| {
                                    let third = record(&inner, 3);
                                    inner.tables(|x| &x.4).push_definition(third).unwrap();
                                    Ok(Speculated::Kept(third))
                                },
                                |_, _| Ok(()),
                            )?
                            .kept()
                            .unwrap();
                        assert_eq!(own.value, 3);
                        Ok(Speculated::Rewound(()))
                    },
                    |_, _| Ok(()),
                );
                assert_eq!(out, Ok(Speculated::Rewound(())));
            },
        );
        assert_eq!(p.host().1.get(), 3);
        assert!(p.read_cell(|x| &x.0).is_none());
        assert_eq!(p.read_cell(|x| &x.1).unwrap().value, 1);
        assert!(p.read_cell(|x| &x.2).is_none());
        assert_eq!(p.queue_len(|x| &x.3), 1);
        let tables = p.tables(|x| &x.4);
        assert_eq!(tables.definition_count(), 2);
        assert!(tables.definition(0).is_none() && tables.definition(1).is_none());
        assert_eq!(key.get(), 0);
        assert_eq!(tables.row_count(), 0);
    }

    #[test]
    fn run_queues_reject_expired_or_foreign_leases_and_replay_only_the_active_run() {
        let key = Cell::new(0);
        let mut arena = Arena::new();
        let mut other_arena = Arena::new();
        let mut owner = ManagedStage::new(StageCore::new(&mut arena), Host(&key, Cell::new(3)));
        let mut other =
            ManagedStage::new(StageCore::new(&mut other_arena), Host(&key, Cell::new(3)));
        let mut p = Spec::root(&mut owner);
        let mut foreign = Spec::root(&mut other);
        let reader = RunSlot::default();
        let stale = p
            .with_run_scope(
                |x| &x.5,
                |mut p| {
                    let holder = record(&p, 1);
                    let token = p.late_record(holder).unwrap();
                    let run = p.runs(|x| &x.5).copy(&[1, 2, 3], 17).unwrap();
                    p.runs(|x| &x.5).push(&token, &run, 9).unwrap();
                    assert!(
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            foreign.with_replay(|x| &x.5, &reader, &run, |_| ())
                        }))
                        .is_err()
                    );
                    p.with_replay(
                        |x| &x.5,
                        &reader,
                        &run,
                        |mut q| {
                            assert_eq!(reader.token(2), Some(3));
                            let sub = q.runs(|x| &x.5).subrun(1, 3).unwrap();
                            assert_eq!(sub.origin(), 18);
                            q.with_replay(
                                |x| &x.5,
                                &reader,
                                &sub,
                                |_| {
                                    assert_eq!(reader.token(0), Some(2));
                                    assert!(reader.token(2).is_none());
                                },
                            );
                            let result = q.rb().speculate::<(), (), ()>(
                                |r, _| {
                                    let tmp = r.runs(|x| &x.5).copy(&[7; 8192], 0).unwrap();
                                    assert!(
                                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                            || r.runs(|x| &x.5).get(0)
                                        ))
                                        .is_err()
                                    );
                                    assert_eq!(tmp.len(), 8192);
                                    Ok(Speculated::Rewound(()))
                                },
                                |_, _| Ok(()),
                            );
                            assert_eq!(result, Ok(Speculated::Rewound(())));
                            assert_eq!(reader.token(0), Some(1));
                        },
                    );
                    assert!(reader.token(0).is_none());
                    let (_, refreshed, key) = p.runs(|x| &x.5).get(0);
                    assert_eq!(key, 9);
                    p.with_replay(
                        |x| &x.5,
                        &reader,
                        &refreshed,
                        |_| assert_eq!(reader.token(1), Some(2)),
                    );
                    p.runs(|x| &x.5).truncate(0);
                    Ok::<_, ()>((refreshed, true))
                },
            )
            .unwrap();
        assert_eq!(p.runs(|x| &x.5).bytes_reserved(), 0);
        // A rejected handle may still report its scalar metadata.
        assert_eq!(stale.len(), 3);
        assert!(!stale.is_empty());
        assert_eq!(stale.origin(), 17);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                p.with_replay(|x| &x.5, &reader, &stale, |_| ())
            }))
            .is_err()
        );
    }

    #[test]
    fn run_publishes_only_the_arena_borrow() {
        let key = Cell::new(0);
        let mut arena = Arena::new();
        let root = {
            let mut owner = ManagedStage::new(StageCore::new(&mut arena), Host(&key, Cell::new(3)));
            let first = owner
                .run::<LiftRefNode<Record>, ()>(|mut p, _| {
                    let root = record(&p, 1);
                    let second = p
                        .rb()
                        .speculate::<LiftRefNode<Record>, (), ()>(
                            |q, _| Ok(Speculated::Kept(record(&q, 2))),
                            |_, _| Ok(()),
                        )?
                        .kept()
                        .unwrap();
                    p.late_record(root)
                        .unwrap()
                        .fill_ref(|r| &r.next, Some(second));
                    Ok(root)
                })
                .unwrap();
            let p = Spec::root(&mut owner);
            assert!(p.late_record(first).is_none());
            first
        };
        assert_eq!(root.next.get().unwrap().value, 2);
    }
}

mod runs;
pub use runs::{Run, RunQueue, RunSlot, Runs};
