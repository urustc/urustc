//! Stack-only cleanup for C++ placement construction of stationary owners.
//! Each published field is destroyed in reverse initialization order on error.
//!
//! (The unused `StationaryArenaHost`, a body paired with its own arena, was
//! removed.)
//!
//! ```compile_fail,E0432
//! use urc_memory::initialized_fields::StationaryArenaHost;
//! ```
use crate::{BadAlloc, owned::Owned};
use std::marker::PhantomData;
use std::mem::{ManuallyDrop, MaybeUninit};

#[inline(always)]
#[doc(hidden)]
pub fn write_uninit_field_at<T, U, const OFFSET: usize>(
    storage: &mut MaybeUninit<T>,
    field: fn(&T) -> &U,
    value: MaybeUninit<U>,
) {
    *uninit_field_at::<T, U, OFFSET>(storage, field) = value;
}

/// Lend storage for a field without borrowing the uninitialized owner.
/// The selector supplies the field type only. The offset and alignment
/// checks are sufficient even if it names a different field.
#[inline(always)]
#[doc(hidden)]
pub fn uninit_field_at<T, U, const OFFSET: usize>(
    storage: &mut MaybeUninit<T>,
    _field: fn(&T) -> &U,
) -> &mut MaybeUninit<U> {
    const {
        assert!(OFFSET <= size_of::<T>());
        assert!(size_of::<U>() <= size_of::<T>() - OFFSET);
        assert!(align_of::<T>() >= align_of::<U>());
        assert!(OFFSET.is_multiple_of(align_of::<U>()));
    }
    // SAFETY: the checks place the entire aligned field within storage.
    // The returned borrow excludes any other access to the owner for its
    // duration. MaybeUninit accepts every byte pattern, including unwritten
    // bytes, so no field value or enclosing T is assumed initialized.
    unsafe {
        &mut *storage
            .as_mut_ptr()
            .byte_add(OFFSET)
            .cast::<MaybeUninit<U>>()
    }
}

struct Field {
    address: *mut (),
    destroy: unsafe fn(*mut ()),
}
pub struct Construction<const N: usize> {
    fields: [MaybeUninit<Field>; N],
    count: usize,
}
impl<const N: usize> Default for Construction<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Construction<N> {
    pub fn new() -> Self {
        Self {
            fields: [const { MaybeUninit::uninit() }; N],
            count: 0,
        }
    }
    /// # Safety
    /// destination is aligned writable uninitialized stationary storage for T.
    /// The field is uniquely initialized here, outlives this guard, and must
    /// not move, be dropped independently or be accessed conflictingly. Fields
    /// must be registered in C++ construction order. On success call finish;
    /// otherwise every registered field is destroyed, never the whole owner.
    pub unsafe fn write<T>(&mut self, destination: *mut T, value: T) {
        assert!(self.count < N);
        unsafe fn destroy<T>(address: *mut ()) {
            // SAFETY: write registers exactly one initialized T at this address;
            // guard cleanup runs once, after all dependent field borrows end.
            unsafe { std::ptr::drop_in_place(address.cast::<T>()) };
        }
        // SAFETY: caller supplies unique uninitialized aligned field storage.
        unsafe { destination.write(value) };
        // Destroying a field without drop glue is no operation, as for a C++
        // member with a trivial destructor: it needs no cleanup record, and
        // the relative reverse order of every other field is unchanged.
        if !std::mem::needs_drop::<T>() {
            return;
        }
        self.fields[self.count].write(Field {
            address: destination.cast(),
            destroy: destroy::<T>,
        });
        self.count += 1;
    }
    pub fn finish(mut self) {
        self.count = 0;
    }

    /// # Safety
    /// destination has just been successfully initialized in place. The same
    /// storage, ordering, exclusive-access and finish contract as write applies;
    /// register it exactly once, without moving a self-referential owner.
    pub unsafe fn initialized<T>(&mut self, destination: *mut T) {
        assert!(self.count < N);
        unsafe fn destroy<T>(address: *mut ()) {
            // SAFETY: initialized registers one live T; cleanup runs once after
            // every dependent field has been destroyed and its borrows ended.
            unsafe { std::ptr::drop_in_place(address.cast::<T>()) };
        }
        self.fields[self.count].write(Field {
            address: destination.cast(),
            destroy: destroy::<T>,
        });
        self.count += 1;
    }
}
impl<const N: usize> Drop for Construction<N> {
    fn drop(&mut self) {
        while self.count != 0 {
            self.count -= 1;
            // SAFETY: the prefix below count was initialized by write, and the
            // caller keeps its fields live and inaccessible during cleanup.
            unsafe {
                let field = self.fields[self.count].assume_init_ref();
                (field.destroy)(field.address);
            }
        }
    }
}

/// A lexer family whose members borrow their frame's inline splice sink.
/// `At<'s>` is the lexer while it may use that sink for `'s`.
///
/// A frame stores its lexer as `At<'static>`, although the sink lives only as
/// long as the frame: Rust cannot name the lifetime of a field of the same
/// allocation. That name is never lent. [`SourceFrameBuild::finish`] builds the
/// lexer in a closure that must accept every sink lifetime, and
/// [`source_frame_lex`] and [`SourceFrameStorage::with_lexer`] lend it only to
/// closures that must accept every sink lifetime. Such a closure cannot store a
/// shorter-lived sink in the lexer, carry the lexer's sink loan out, or trade
/// lexers with another frame, so the lexer only ever uses its own frame's sink,
/// and it drops before that sink.
///
/// The setup of the examples below compiles when nothing outlives its loan:
///
/// ```
/// use urc_memory::BadAlloc;
/// use urc_memory::initialized_fields::{FrameLexerFamily, SourceFrameBuild, source_frame_lex};
/// use std::cell::Cell;
/// struct Lexer<'s> { sink: Option<&'s Cell<u32>> }
/// struct Family;
/// impl FrameLexerFamily for Family { type At<'s> = Lexer<'s>; }
/// let mut frame = SourceFrameBuild::<u32, Family, u32, Cell<u32>, u8, _>::new::<BadAlloc>(1, || Cell::new(0))
///     .unwrap()
///     .in_inclusion(0)
///     .at_base(0)
///     .finish::<BadAlloc>(true, 0, 0, 0u8, |_, sink| Ok(Lexer { sink }))
///     .unwrap();
/// source_frame_lex(&mut frame, |lexer, _| {
///     let own = lexer.sink;
///     lexer.sink = own;
///     lexer.sink.unwrap().set(7);
/// });
/// assert!(frame.get().with_lexer(|lexer| lexer.sink.is_some()));
/// assert_eq!(frame.get().spaced_splices.get(), 7);
/// ```
///
/// A sink that dies before the frame cannot be stored in the lexer:
///
/// ```compile_fail,E0597
/// use urc_memory::initialized_fields::{FrameLexerFamily, SourceFrameOwner, source_frame_lex};
/// use std::cell::Cell;
/// struct Lexer<'s> { sink: Option<&'s Cell<u32>> }
/// struct Family;
/// impl FrameLexerFamily for Family { type At<'s> = Lexer<'s>; }
/// fn run(frame: &mut SourceFrameOwner<u32, Family, u32, Cell<u32>, u8>) {
///     let local = Cell::new(0);
///     source_frame_lex(frame, |lexer, _| lexer.sink = Some(&local));
/// }
/// ```
///
/// The lexer's sink loan cannot leave the closure:
///
/// ```compile_fail,E0521
/// use urc_memory::initialized_fields::{FrameLexerFamily, SourceFrameOwner, source_frame_lex};
/// use std::cell::Cell;
/// struct Lexer<'s> { sink: Option<&'s Cell<u32>> }
/// struct Family;
/// impl FrameLexerFamily for Family { type At<'s> = Lexer<'s>; }
/// fn run<'x>(
///     frame: &mut SourceFrameOwner<u32, Family, u32, Cell<u32>, u8>,
///     out: &mut Option<&'x Cell<u32>>,
/// ) {
///     source_frame_lex(frame, |lexer, _| *out = lexer.sink);
/// }
/// ```
///
/// Two frames cannot trade lexers, so neither can keep the other's sink:
///
/// ```compile_fail,E0521
/// use urc_memory::initialized_fields::{FrameLexerFamily, SourceFrameOwner, source_frame_lex};
/// use std::cell::Cell;
/// struct Lexer<'s> { sink: Option<&'s Cell<u32>> }
/// struct Family;
/// impl FrameLexerFamily for Family { type At<'s> = Lexer<'s>; }
/// type Frame = SourceFrameOwner<u32, Family, u32, Cell<u32>, u8>;
/// fn run(a: &mut Frame, b: &mut Frame) {
///     source_frame_lex(a, |la, _| source_frame_lex(b, |lb, _| std::mem::swap(la, lb)));
/// }
/// ```
///
/// A read cannot carry the sink loan out either:
///
/// ```compile_fail
/// use urc_memory::initialized_fields::{FrameLexerFamily, SourceFrameStorage};
/// use std::cell::Cell;
/// struct Lexer<'s> { sink: Option<&'s Cell<u32>> }
/// struct Family;
/// impl FrameLexerFamily for Family { type At<'s> = Lexer<'s>; }
/// fn run<'f>(
///     frame: &'f SourceFrameStorage<u32, Family, u32, Cell<u32>, u8>,
/// ) -> Option<&'f Cell<u32>> {
///     frame.with_lexer(|lexer| lexer.sink)
/// }
/// ```
///
/// Construction cannot publish the sink outside the lexer, even on failure:
///
/// ```compile_fail,E0521
/// use urc_memory::BadAlloc;
/// use urc_memory::initialized_fields::{FrameLexerFamily, SourceFrameBuild};
/// use std::cell::Cell;
/// struct Lexer<'s> { sink: Option<&'s Cell<u32>> }
/// struct Family;
/// impl FrameLexerFamily for Family { type At<'s> = Lexer<'s>; }
/// fn run<'x>(out: &mut Option<&'x Cell<u32>>) {
///     let build = SourceFrameBuild::<u32, Family, u32, Cell<u32>, u8, _>::new::<BadAlloc>(1, || Cell::new(0))
///         .unwrap()
///         .in_inclusion(0)
///         .at_base(0);
///     let _ = build.finish(true, 0, 0, 0u8, |_, sink| {
///         *out = sink;
///         Err(BadAlloc)
///     });
/// }
/// ```
pub trait FrameLexerFamily {
    type At<'s>;
}

#[doc(hidden)]
pub struct SourceFrameStorage<F: Copy, L: FrameLexerFamily, I, S, G> {
    // SourceFiles owns the stationary file, which outlives every frame.
    pub file: F,
    // The lexer borrows the stationary splice-offset sink below. Private:
    // the `'static` sink loan in its type is lent only to closures that
    // accept every sink lifetime (see FrameLexerFamily). SourceFrameOwner
    // drops it first, before the generic member drops, following reverse
    // C++ member order.
    lexer: ManuallyDrop<Owned<L::At<'static>>>,
    // The inline sink stays in this stationary allocation.
    pub spaced_splices: S,
    pub inclusion: u32,
    pub base: u32,
    pub conditional_depth: usize,
    pub search_index: i32,
    // The scalars below change while shared views of the frame exist (the
    // leaving-file observer's, the directive handlers'), so they are cells;
    // a Cell has its value's size and layout.
    pub at_line_start: std::cell::Cell<bool>,
    pub extension_warnings_on_entry: std::cell::Cell<u8>,
    pub guard_state: std::cell::Cell<G>,
    pub guard: std::cell::Cell<I>,
    pub guard_depth: std::cell::Cell<usize>,
}

impl<F: Copy, L: FrameLexerFamily, I, S, G> SourceFrameStorage<F, L, I, S, G> {
    /// Lend the lexer for a read. The closure accepts every sink lifetime,
    /// so nothing it returns can carry the lexer's sink loan.
    #[inline(always)]
    pub fn with_lexer<R>(&self, body: impl for<'b, 's> FnOnce(&'b L::At<'s>) -> R) -> R {
        body(self.lexer.get())
    }
}

/// The owner of one complete stationary frame. It lends the frame only shared
/// ([`Self::get`]) or through [`source_frame_lex`], never mutably, so nothing
/// can hold the whole frame (and with it the sink) exclusively while the
/// lexer uses the sink. Its drop ends the lexer through the lexer's own
/// field first; then the remaining members drop in order.
///
/// ```compile_fail,E0599
/// use urc_memory::initialized_fields::{FrameLexerFamily, SourceFrameOwner};
/// struct Family;
/// impl FrameLexerFamily for Family { type At<'s> = &'s u32; }
/// fn run(frame: &mut SourceFrameOwner<u32, Family, u32, u32, u8>) {
///     frame.get_mut().inclusion = 0;
/// }
/// ```
#[doc(hidden)]
pub struct SourceFrameOwner<F: Copy, L: FrameLexerFamily, I, S, G> {
    storage: Owned<SourceFrameStorage<F, L, I, S, G>>,
}

impl<F: Copy, L: FrameLexerFamily, I, S, G> SourceFrameOwner<F, L, I, S, G> {
    #[inline(always)]
    pub fn get(&self) -> &SourceFrameStorage<F, L, I, S, G> {
        self.storage.get()
    }
}

impl<F: Copy, L: FrameLexerFamily, I, S, G> Drop for SourceFrameOwner<F, L, I, S, G> {
    fn drop(&mut self) {
        let frame = self.storage.as_ptr();
        // SAFETY: the frame is complete and this owner is its only handle;
        // the field is dropped once, here, and never read again (the
        // generic member drops that follow skip a ManuallyDrop). The loan
        // covers only the lexer field, not the frame or its sink, so the
        // lexer's destructor may still use the initialized sink.
        unsafe { ManuallyDrop::drop(&mut (*frame).lexer) };
    }
}

/// The frame record is borrowed separately from its lexer allocation. Keep
/// one frame address, so the file and guard are read only at their demands.
#[doc(hidden)]
pub struct SourceFrameMetadata<'s, F: Copy, L: FrameLexerFamily, I, S, G>(
    &'s SourceFrameStorage<F, L, I, S, G>,
);

impl<'s, F: Copy, L: FrameLexerFamily, I, S, G> SourceFrameMetadata<'s, F, L, I, S, G> {
    #[inline(always)]
    pub fn file(&self) -> F {
        self.0.file
    }

    #[inline(always)]
    pub fn splices(&self) -> &'s S {
        &self.0.spaced_splices
    }

    #[inline(always)]
    pub fn at_line_start(&self) -> &'s std::cell::Cell<bool> {
        &self.0.at_line_start
    }

    #[inline(always)]
    pub fn guard_state(&self) -> &'s std::cell::Cell<G> {
        &self.0.guard_state
    }
}

/// Lend the frame's lexer mutably, with a shared view of the rest of the
/// frame, to `body`. The closure accepts every sink lifetime (see
/// [`FrameLexerFamily`]).
#[doc(hidden)]
#[inline(always)]
pub fn source_frame_lex<'f, F: Copy, L: FrameLexerFamily, I, S, G, R>(
    owner: &'f mut SourceFrameOwner<F, L, I, S, G>,
    body: impl for<'b, 's> FnOnce(&'b mut L::At<'s>, SourceFrameMetadata<'f, F, L, I, S, G>) -> R,
) -> R {
    let frame = owner.storage.get();
    // SAFETY: the exclusive owner loan excludes other safe frame or lexer
    // borrows for 'f. The shared frame covers only its own allocation, not
    // the lexer reached through the raw owner handle. The metadata view
    // never lends that handle and touches only the named shared fields.
    // The separately allocated lexer continues to use the shared splice
    // sink without a mutable reference to the frame or its owner fields.
    let lexer = unsafe { &mut *frame.lexer.as_ptr() };
    body(lexer, SourceFrameMetadata(frame))
}

#[doc(hidden)]
pub struct FramePendingInclusion;
#[doc(hidden)]
pub struct FramePendingBase;
#[doc(hidden)]
pub struct FrameReady;

type OwnedFrameStorage<F, L, I, S, G> = Owned<MaybeUninit<SourceFrameStorage<F, L, I, S, G>>>;
/// Construction owns the one stationary allocation from before inclusion
/// publication. Its guard drops the initialized members before storage, just
/// as the original C++ unwind path does. No partial frame can be borrowed.
#[doc(hidden)]
pub struct SourceFrameBuild<F: Copy, L: FrameLexerFamily, I, S, G, State> {
    construction: Construction<1>,
    storage: OwnedFrameStorage<F, L, I, S, G>,
    phase: PhantomData<State>,
}

impl<F: Copy, L: FrameLexerFamily, I, S, G, State> SourceFrameBuild<F, L, I, S, G, State> {
    #[inline(always)]
    fn advance<Next>(self) -> SourceFrameBuild<F, L, I, S, G, Next> {
        SourceFrameBuild {
            construction: self.construction,
            storage: self.storage,
            phase: PhantomData,
        }
    }

    #[inline(always)]
    fn raw(&self) -> *mut SourceFrameStorage<F, L, I, S, G> {
        self.storage.as_ptr().cast()
    }
}

impl<F: Copy, L: FrameLexerFamily, I, S, G> SourceFrameBuild<F, L, I, S, G, FramePendingInclusion> {
    pub fn new<E: From<BadAlloc>>(file: F, new_sink: impl FnOnce() -> S) -> Result<Self, E> {
        let storage = Owned::try_new_with(|| Ok::<_, E>(MaybeUninit::uninit()))?;
        let mut build = Self {
            construction: Construction::new(),
            storage,
            phase: PhantomData,
        };
        let frame = build.raw();
        // SAFETY: this is fresh, correctly aligned stationary frame storage.
        // Write the file handle and splice vector in that order.
        unsafe {
            (&raw mut (*frame).file).write(file);
            build
                .construction
                .write(&raw mut (*frame).spaced_splices, new_sink());
        }
        Ok(build)
    }

    #[inline(always)]
    pub fn in_inclusion(self, inclusion: u32) -> SourceFrameBuild<F, L, I, S, G, FramePendingBase> {
        let frame = self.raw();
        // SAFETY: the draft owns this aligned still-uninitialized scalar.
        // Only this consuming transition writes it.
        unsafe { (&raw mut (*frame).inclusion).write(inclusion) };
        self.advance()
    }
}

impl<F: Copy, L: FrameLexerFamily, I, S, G> SourceFrameBuild<F, L, I, S, G, FramePendingBase> {
    #[inline(always)]
    pub fn at_base(self, base: u32) -> SourceFrameBuild<F, L, I, S, G, FrameReady> {
        let frame = self.raw();
        // SAFETY: the draft owns this aligned still-uninitialized scalar.
        // Only this consuming transition writes it.
        unsafe { (&raw mut (*frame).base).write(base) };
        self.advance()
    }
}

impl<F: Copy, L: FrameLexerFamily, I: Copy + Default, S: 'static, G: Copy>
    SourceFrameBuild<F, L, I, S, G, FrameReady>
{
    /// Allocate the lexer and build it with `attach`, which receives the file
    /// and, when `report_splices` holds, this frame's inline splice sink; then
    /// initialize the remaining scalars. `attach` accepts every sink lifetime,
    /// so it can keep the sink only in the lexer it returns.
    #[allow(clippy::type_complexity)] // The return spells the same stationary frame type.
    pub fn finish<E: From<BadAlloc>>(
        self,
        report_splices: bool,
        conditional_depth: usize,
        search_index: i32,
        initial_guard: G,
        attach: impl for<'s> FnOnce(F, Option<&'s S>) -> Result<L::At<'s>, E>,
    ) -> Result<SourceFrameOwner<F, L, I, S, G>, E> {
        use std::cell::Cell;
        let frame = self.raw();
        // SAFETY: typestate proves inclusion and base are initialized, and
        // new initialized file and the splice vector. The sink stays at this
        // address until the storage drops, after SourceFrameOwner dropped
        // the lexer. Its loan is named 'static only for `attach` and the
        // stored lexer, which accept every sink lifetime (FrameLexerFamily),
        // so neither relies on it. If `attach` fails, the construction guard
        // drops the sink before storage. No whole mutable frame reference is
        // formed. On success allocation ownership transfers once, to the
        // owner, after initializing every source field.
        unsafe {
            let sink: Option<&'static S> = if report_splices {
                Some(&(*frame).spaced_splices)
            } else {
                None
            };
            let lexer = Owned::try_new_with(|| attach((*frame).file, sink))?;
            (&raw mut (*frame).conditional_depth).write(conditional_depth);
            (&raw mut (*frame).search_index).write(search_index);
            (&raw mut (*frame).at_line_start).write(Cell::new(true));
            (&raw mut (*frame).extension_warnings_on_entry).write(Cell::new(0));
            (&raw mut (*frame).guard_state).write(Cell::new(initial_guard));
            (&raw mut (*frame).guard).write(Cell::new(I::default()));
            (&raw mut (*frame).guard_depth).write(Cell::new(0));
            // Keep the lexer owned locally through I::default. If it
            // unwinds, the lexer drops before the frame's sink guard.
            (&raw mut (*frame).lexer).write(ManuallyDrop::new(lexer));
            self.construction.finish();
            Ok(SourceFrameOwner {
                storage: Owned::from_raw(self.storage.into_raw().cast()),
            })
        }
    }
}

/// Uninitialized stationary stack storage owned by [`with_stationary`].
pub struct StationarySlot<'s, T> {
    ptr: std::ptr::NonNull<T>,
    _marker: PhantomData<&'s mut std::mem::MaybeUninit<T>>,
}

impl<'s, T> StationarySlot<'s, T> {
    #[inline(always)]
    pub fn as_mut_ptr(&self) -> *mut T {
        self.ptr.as_ptr()
    }

    /// Certify that the storage addressed by `self` has been completely
    /// initialized and is ready to be dropped in place on scope exit.
    ///
    /// # Safety
    /// Every field of `T` at `self.as_mut_ptr()` is validly initialized, and
    /// no caller-held cleanup guard will also drop the same storage.
    #[inline(always)]
    pub unsafe fn assume_initialized(self) -> Initialized<'s, T> {
        Initialized {
            ptr: self.ptr,
            _marker: PhantomData,
        }
    }

    /// Initialize a [`SharedOwnerTarget`] directly into stationary storage and
    /// run `post_init` against its stationary `&T` address (dropping in place
    /// if `post_init` fails).
    #[inline]
    pub fn init_shared<E>(
        self,
        value: T,
        post_init: impl FnOnce(&T) -> Result<(), E>,
    ) -> Result<Initialized<'s, T>, E>
    where
        T: crate::storage_slot::reentrant::SharedOwnerTarget,
    {
        let raw = self.ptr.as_ptr();
        let mut guard = Construction::<1>::new();
        // SAFETY: `raw` is fresh uninitialized aligned stationary storage;
        // `guard` drops `T` in place if `post_init` returns `Err`.
        unsafe {
            guard.write(raw, value);
            let shared = &*raw;
            post_init(shared)?;
            guard.finish();
            Ok(self.assume_initialized())
        }
    }
}

/// Proof that a [`StationarySlot`] was completely initialized.
pub struct Initialized<'s, T> {
    ptr: std::ptr::NonNull<T>,
    _marker: PhantomData<&'s mut T>,
}

/// Live, non-moving stationary owner whose fields may contain internal
/// self-references (e.g. sibling raw pointers to an arena or cursor).
///
/// Intentionally does not implement `Deref`/`DerefMut` so whole-owner
/// references cannot invalidate internal raw sibling pointers under
/// Stacked or Tree Borrows.
pub struct Stationary<'s, T> {
    ptr: std::ptr::NonNull<T>,
    _marker: PhantomData<(&'s (), *mut T)>,
}

impl<'s, T> Stationary<'s, T> {
    /// Wrap externally managed stationary storage whose lifetime is bounded by `'s`.
    ///
    /// # Safety
    /// `ptr` points to live, initialized, non-moving `T` storage that outlives `'s`
    /// and is exclusively controlled by this handle for `'s`.
    #[inline(always)]
    pub unsafe fn from_raw(ptr: *mut T) -> Self {
        // SAFETY: caller guarantees `ptr` is non-null and live for `'s`.
        let ptr = unsafe { std::ptr::NonNull::new_unchecked(ptr) };
        Self {
            ptr,
            _marker: PhantomData,
        }
    }

    /// Raw pointer to the stationary storage, preserving its original provenance.
    #[inline(always)]
    pub fn as_ptr(&self) -> *mut T {
        self.ptr.as_ptr()
    }

    /// Borrow the stationary owner as `&T` when no conflicting mutable
    /// sibling alias is active.
    ///
    /// # Safety
    /// No raw sibling pointer into `T` may perform an unsynchronized write
    /// while the returned shared reference is live.
    #[inline(always)]
    pub unsafe fn as_ref(&self) -> &T {
        // SAFETY: storage is initialized, stationary, and live for this borrow.
        unsafe { self.ptr.as_ref() }
    }

    /// Borrow the stationary owner as `&mut T` when no conflicting sibling
    /// alias is active.
    ///
    /// # Safety
    /// No raw sibling pointer into `T` is used across the returned exclusive
    /// borrow in a way that conflicts with `&mut T`.
    #[inline(always)]
    pub unsafe fn as_mut(&mut self) -> &mut T {
        // SAFETY: storage is initialized, stationary, and exclusively controlled.
        unsafe { self.ptr.as_mut() }
    }

    /// Safely borrow a stationary owner whose interior mutability follows
    /// [`crate::storage_slot::reentrant::SharedOwnerTarget`] (every post-init
    /// mutation goes through `Cell`/`StorageSlot`).
    #[inline(always)]
    pub fn shared_ref(&self) -> &T
    where
        T: crate::storage_slot::reentrant::SharedOwnerTarget,
    {
        // SAFETY: the storage is initialized, stationary and live for 's, and
        // the result borrows `self`: the only exclusive borrow of the T, from
        // the unsafe `as_mut`, needs `&mut self`, and a write through the raw
        // `as_ptr` is the caller's unsafe code under `as_ref`'s contract.
        // (The safe marker trait adds nothing to this.)
        unsafe { self.ptr.as_ref() }
    }
}

/// Initialize a stationary `T` directly on the stack, pass `Stationary<T>`
/// to `body`, and drop `T` in place on normal return or error without ever
/// moving `T` or forming a whole-object `&mut T`.
#[inline(always)]
pub fn with_stationary<T, R, E>(
    init: impl for<'s> FnOnce(StationarySlot<'s, T>) -> Result<Initialized<'s, T>, E>,
    body: impl for<'s> FnOnce(Stationary<'s, T>) -> Result<R, E>,
) -> Result<R, E> {
    struct DropInPlace<T>(*mut T);
    impl<T> Drop for DropInPlace<T> {
        #[inline]
        fn drop(&mut self) {
            // SAFETY: `Initialized` proved the storage is fully initialized and
            // exclusively owned until this guard drops after `body` ends.
            unsafe { std::ptr::drop_in_place(self.0) };
        }
    }

    let mut storage = std::mem::MaybeUninit::<T>::uninit();
    let raw = storage.as_mut_ptr();
    let slot = StationarySlot {
        // SAFETY: `storage` is a stack local, so `raw` is non-null and aligned.
        ptr: unsafe { std::ptr::NonNull::new_unchecked(raw) },
        _marker: PhantomData,
    };
    let initialized = init(slot)?;
    let _drop_guard = DropInPlace(initialized.ptr.as_ptr());
    let owner = Stationary {
        ptr: initialized.ptr,
        _marker: PhantomData,
    };
    body(owner)
}

#[cfg(test)]
mod stationary_tests {
    use super::{Construction, Stationary, StationarySlot, with_stationary};
    use std::cell::Cell;
    use std::ptr::addr_of_mut;

    struct AliasChild {
        alias: *const Cell<u32>,
        dropped: *const Cell<bool>,
    }

    impl Drop for AliasChild {
        fn drop(&mut self) {
            // SAFETY: test flag outlives `with_stationary`.
            unsafe { (*self.dropped).set(true) };
        }
    }

    struct SelfRef {
        child: AliasChild,
        counter: Cell<u32>,
    }

    #[test]
    fn with_stationary_preserves_self_reference_under_miri() {
        let dropped = Cell::new(false);
        let out: Result<u32, ()> = with_stationary(
            |slot: StationarySlot<'_, SelfRef>| {
                let p = slot.as_mut_ptr();
                let mut c = Construction::<2>::new();
                // SAFETY: `p` addresses uninitialized aligned `SelfRef` storage.
                unsafe {
                    c.write(addr_of_mut!((*p).counter), Cell::new(1));
                    let alias = addr_of_mut!((*p).counter).cast_const();
                    c.write(
                        addr_of_mut!((*p).child),
                        AliasChild {
                            alias,
                            dropped: &raw const dropped,
                        },
                    );
                    c.finish();
                    Ok(slot.assume_initialized())
                }
            },
            |s: Stationary<'_, SelfRef>| {
                let p = s.as_ptr();
                // SAFETY: mutate via sibling pointer without forming `&mut SelfRef`.
                unsafe {
                    (*(*p).child.alias).set(7);
                    Ok((*p).counter.get())
                }
            },
        );
        assert_eq!(out, Ok(7));
        assert!(dropped.get());
    }

    #[test]
    fn init_shared_and_shared_ref_pass_miri() {
        use crate::storage_slot::reentrant::SharedOwnerTarget;

        struct Body {
            tag: Cell<u32>,
            seen: Cell<u32>,
        }
        impl SharedOwnerTarget for Body {}

        let res: Result<u32, ()> = with_stationary(
            |slot: StationarySlot<'_, Body>| {
                slot.init_shared(
                    Body {
                        tag: Cell::new(3),
                        seen: Cell::new(0),
                    },
                    |body| {
                        body.seen.set(body.tag.get());
                        Ok(())
                    },
                )
            },
            |s| {
                let first = s.shared_ref();
                let second = s.shared_ref();
                first.tag.set(19);
                Ok(second.tag.get() + first.seen.get())
            },
        );
        assert_eq!(res, Ok(22));
    }

    #[test]
    fn source_frame_unwinding_guard_drops_lexer_before_sink_under_miri() {
        use super::{FrameLexerFamily, SourceFrameBuild};

        thread_local!(static SINK_SAW_LEXER_DROP: Cell<bool> = const { Cell::new(false) });
        struct Sink {
            lexer_dropped: Cell<bool>,
        }
        impl Drop for Sink {
            fn drop(&mut self) {
                SINK_SAW_LEXER_DROP.with(|result| result.set(self.lexer_dropped.get()));
            }
        }
        struct Lexer<'s>(&'s Sink);
        impl Drop for Lexer<'_> {
            fn drop(&mut self) {
                self.0.lexer_dropped.set(true);
            }
        }
        struct Family;
        impl FrameLexerFamily for Family {
            type At<'s> = Lexer<'s>;
        }
        #[derive(Clone, Copy)]
        struct Guard;
        impl Default for Guard {
            fn default() -> Self {
                panic!("guard construction failed");
            }
        }

        let result = std::panic::catch_unwind(|| {
            let frame =
                SourceFrameBuild::<u32, Family, Guard, Sink, u8, _>::new::<crate::BadAlloc>(
                    1,
                    || Sink {
                        lexer_dropped: Cell::new(false),
                    },
                )
                .unwrap();
            frame
                .in_inclusion(1)
                .at_base(0)
                .finish::<crate::BadAlloc>(true, 0, -1, 0, |_, sink| Ok(Lexer(sink.unwrap())))
        });
        assert!(result.is_err());
        assert!(SINK_SAW_LEXER_DROP.with(Cell::get));
    }

    #[test]
    fn source_frame_lexer_borrows_its_own_sink_under_miri() {
        use super::{FrameLexerFamily, SourceFrameBuild, source_frame_lex};
        use crate::storage_slot::StorageSlot;

        // The lexer keeps the frame's sink, as the source lexer's reader does,
        // and its destructor still writes it: the owner drops the lexer
        // before the sink, with no loan of the whole frame live.
        struct SinkLexer<'s> {
            file_id: u32,
            pos: u32,
            sink: Option<&'s StorageSlot<Vec<u32>>>,
            dropped: &'static std::thread::LocalKey<Cell<u32>>,
        }
        impl SinkLexer<'_> {
            fn lex(&mut self) -> u32 {
                self.pos += 1;
                if let Some(sink) = self.sink {
                    sink.push(self.file_id * 100 + self.pos).unwrap();
                }
                self.pos
            }
        }
        impl Drop for SinkLexer<'_> {
            fn drop(&mut self) {
                let seen = self.sink.map_or(0, |sink| {
                    sink.push(0).unwrap();
                    sink.len() as u32
                });
                self.dropped.with(|d| d.set(d.get() + 1 + seen));
            }
        }
        struct Family;
        impl FrameLexerFamily for Family {
            type At<'s> = SinkLexer<'s>;
        }
        thread_local!(static DROPPED: Cell<u32> = const { Cell::new(0) });
        type Build = SourceFrameBuild<
            u32,
            Family,
            u32,
            StorageSlot<Vec<u32>>,
            u8,
            super::FramePendingInclusion,
        >;

        // Failure inside attach cleanly drops `spaced_splices` with no leak.
        let err: Result<_, crate::BadAlloc> =
            Build::new::<crate::BadAlloc>(7, || StorageSlot::new(vec![1u32, 2, 3]))
                .unwrap()
                .in_inclusion(1)
                .at_base(10)
                .finish(true, 0, -1, 0u8, |_, sink| {
                    assert_eq!(sink.map(|s| s.len()), Some(3));
                    Err(crate::BadAlloc)
                });
        assert!(err.is_err());

        // Without splice reporting the lexer gets no sink.
        let mut quiet = Build::new::<crate::BadAlloc>(6, || StorageSlot::new(Vec::new()))
            .unwrap()
            .in_inclusion(1)
            .at_base(10)
            .finish::<crate::BadAlloc>(false, 0, 0, 0u8, |file_id, sink| {
                Ok(SinkLexer {
                    file_id,
                    pos: 0,
                    sink,
                    dropped: &DROPPED,
                })
            })
            .unwrap();
        assert_eq!(source_frame_lex(&mut quiet, |lexer, _| lexer.lex()), 1);
        assert_eq!(quiet.get().spaced_splices.len(), 0);
        drop(quiet);
        assert_eq!(DROPPED.with(Cell::get), 1);

        // The lexer writes the sink through its own loan while the frame's
        // shared view reads it.
        let mut frame = Build::new::<crate::BadAlloc>(5, || StorageSlot::new(Vec::new()))
            .unwrap()
            .in_inclusion(2)
            .at_base(20)
            .finish::<crate::BadAlloc>(true, 3, 4, 9u8, |file_id, sink| {
                Ok(SinkLexer {
                    file_id,
                    pos: 0,
                    sink,
                    dropped: &DROPPED,
                })
            })
            .unwrap();
        let seen = source_frame_lex(&mut frame, |lexer, metadata| {
            assert_eq!(metadata.file(), 5);
            assert_eq!(metadata.guard_state().get(), 9);
            assert_eq!(lexer.lex(), 1);
            assert_eq!(metadata.splices().len(), 1);
            assert_eq!(lexer.lex(), 2);
            metadata.at_line_start().set(false);
            (metadata.splices().at(0), metadata.splices().at(1))
        });
        assert_eq!(seen, (501, 502));
        assert_eq!(frame.get().with_lexer(|lexer| lexer.pos), 2);
        assert_eq!(
            frame
                .get()
                .with_lexer(|lexer| lexer.sink.map_or(0, |sink| sink.len())),
            2
        );
        assert!(!frame.get().at_line_start.get());
        assert_eq!(frame.get().spaced_splices.len(), 2);
        assert_eq!(frame.get().conditional_depth, 3);
        assert_eq!(frame.get().search_index, 4);
        drop(frame);
        assert_eq!(DROPPED.with(Cell::get), 1 + 1 + 3);
    }
}

#[cfg(test)]
mod field_tests {
    use super::{uninit_field_at, write_uninit_field_at};
    use std::cell::Cell;
    use std::mem::{MaybeUninit, offset_of};

    #[repr(C)]
    struct Record {
        prefix: u8,
        first: Cell<u8>,
        last: Cell<u8>,
    }

    #[test]
    fn uninit_field_at_allows_a_read_of_only_the_written_cell() {
        let mut storage = MaybeUninit::<Record>::uninit();
        let base = storage.as_ptr().addr();
        let first =
            uninit_field_at::<_, _, { offset_of!(Record, first) }>(&mut storage, |r| &r.first)
                .write(Cell::new(15));
        assert_eq!(std::ptr::from_ref(first).addr(), base + 1);
        assert_eq!(first.get(), 15);
        let last = uninit_field_at::<_, _, { offset_of!(Record, last) }>(&mut storage, |r| &r.last)
            .write(Cell::new(31));
        assert_eq!(std::ptr::from_ref(last).addr(), base + 2);
        assert_eq!(last.get(), 31);
        write_uninit_field_at::<_, _, { offset_of!(Record, first) }>(
            &mut storage,
            |r| &r.first,
            MaybeUninit::uninit(),
        );
    }
}
