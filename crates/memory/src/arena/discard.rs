use super::*;

impl<'out> DiscardArena<'out> {
    #[inline(always)]
    pub fn from_mut(arena: &'out mut Arena) -> Self {
        Self {
            arena: NonNull::from(arena),
            _brand: PhantomData,
        }
    }

    /// # Safety
    /// `arena` addresses a live stationary `Arena` exclusively controlled by
    /// this handle for `'out`, never dropped or rewound externally while `'out`
    /// allocations are reachable.
    #[inline(always)]
    pub unsafe fn new(arena: *mut Arena) -> Self {
        debug_assert!(!arena.is_null());
        Self {
            // SAFETY: caller guarantees `arena` is non-null and live for `'out`.
            arena: unsafe { NonNull::new_unchecked(arena) },
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub fn bytes_reserved(&self) -> usize {
        // SAFETY: exclusively controlled live `Arena`.
        unsafe { (*self.arena.as_ptr()).bytes_reserved() }
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *mut Arena {
        self.arena.as_ptr()
    }

    /// Run `body` against a nested rank-2 `'tmp` arena scope (with `'out: 'tmp`);
    /// on `Ok(r)`, rewind the arena back to the saved mark (sound because `'tmp`
    /// cannot escape `body` or appear in `R`); on `Err(e)`, preserve the arena
    /// state as C++ does.
    ///
    /// Temporarily replaces the outer `Arena` header with a locked sentinel so
    /// no aliasing `MonotonicArena<'out>` or `DiscardArena<'out>` handle can
    /// allocate permanent `'out` objects that would be invalidated on rewind.
    #[inline(always)]
    pub fn discard_scope<R, E>(
        &mut self,
        body: impl for<'tmp> FnOnce(&mut DiscardScope<'tmp, 'out>) -> Result<R, E>,
    ) -> Result<R, E> {
        struct ActiveGuard {
            outer: NonNull<Arena>,
            active: Arena,
        }
        impl Drop for ActiveGuard {
            fn drop(&mut self) {
                let restored = std::mem::take(&mut self.active);
                // SAFETY: `outer` holds the locked sentinel (head_ == null);
                // replacing it restores the live slab chain with zero leaks.
                unsafe {
                    let _ = std::mem::replace(&mut *self.outer.as_ptr(), restored);
                }
            }
        }
        // SAFETY: check non-reentrancy and swap the outer arena header with
        // the locked sentinel so only `guard.active` can allocate during `body`.
        let mut guard = unsafe {
            assert!(
                !(*self.arena.as_ptr()).is_discard_locked(),
                "cannot enter DiscardScope while another DiscardScope is active"
            );
            ActiveGuard {
                outer: self.arena,
                active: std::mem::replace(&mut *self.arena.as_ptr(), Arena::locked_sentinel()),
            }
        };
        let mark = guard.active.mark();
        let mut sub = DiscardScope {
            arena: DiscardArena {
                arena: NonNull::from(&mut guard.active),
                _brand: PhantomData,
            },
            _outlives: PhantomData,
        };
        let result = body(&mut sub)?;
        // SAFETY: `sub`'s rank-2 lifetime `'tmp` has ended and cannot appear in
        // `result` or escape `body`, and `outer` was locked against permanent
        // allocations throughout `body`, so no reference from after `mark` can
        // survive this rewind.
        unsafe { guard.active.rewind(&mark) };
        drop(guard);
        Ok(result)
    }

    #[inline(always)]
    pub fn alloc_draft<T: 'out>(
        &mut self,
        val: crate::node::DraftVal<'out, T>,
    ) -> Result<crate::node::DraftNode<'out, T>, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        // SAFETY: exclusively controlled live arena.
        let raw = unsafe { (*self.arena.as_ptr()).allocate(size_of::<T>(), align_of::<T>())? };
        let ptr = raw.cast::<crate::node::DraftVal<'out, T>>();
        // SAFETY: `ptr` is unique aligned storage for `T` inside this `'out` arena.
        unsafe {
            ptr.write(val);
            Ok(crate::node::DraftNode::from_ptr(NonNull::new_unchecked(
                ptr.cast::<T>(),
            )))
        }
    }

    #[inline(always)]
    pub fn alloc_zeroed<T: crate::zeroed::Zeroed + 'out>(
        &mut self,
    ) -> Result<crate::node::DraftNode<'out, T>, BadAlloc> {
        self.alloc_draft(crate::node::DraftVal::zeroed())
    }

    /// Allocate a `#[repr(C)]` `DerivedNode` whose layout consists strictly of
    /// its `Zeroed` `Base` at offset 0 followed by a single `Child<C>` (e.g.
    /// `ParenExpr`), zero-initializing the record and writing `child` before
    /// returning a [`DraftNode<'out, T>`].
    #[inline(always)]
    pub fn alloc_derived_with_child<'t: 'out, T: crate::node::DerivedNode + 'out, C>(
        &mut self,
        child_field: impl for<'h> FnOnce(&'h T) -> &'h crate::node::Child<C>,
        child: crate::node::Node<'t, C>,
    ) -> Result<crate::node::DraftNode<'out, T>, BadAlloc>
    where
        T::Base: crate::zeroed::Zeroed,
    {
        Ok(self
            .reserve_derived_with_child::<T, C>()?
            .complete(child_field, child))
    }

    /// The storage of an [`alloc_derived_with_child`](Self::alloc_derived_with_child)
    /// record, requested now (`allocate(size_of::<T>(), align_of::<T>())`) for
    /// a record the C++ makes before its child: zeroed, with
    /// `T::Base::ZEROED` at offset 0. [`ReservedWithChild::complete`] writes
    /// the child and makes it a draft; a reservation never completed is
    /// abandoned storage, as the C++ abandons the record.
    #[inline(always)]
    pub fn reserve_derived_with_child<T: crate::node::DerivedNode + 'out, C>(
        &mut self,
    ) -> Result<ReservedWithChild<'out, T, C>, BadAlloc>
    where
        T::Base: crate::zeroed::Zeroed,
    {
        let _ = ReservedWithChild::<'out, T, C>::CHILD_OFFSET;
        // SAFETY: exclusively controlled live arena.
        let raw = unsafe { (*self.arena.as_ptr()).allocate(size_of::<T>(), align_of::<T>())? };
        let ptr = raw.cast::<T>();
        // SAFETY: `raw` is a fresh `size_of::<T>()` allocation aligned for `T`
        // that nothing else addresses; zeroing it initializes every byte, and
        // `T::Base` sits at offset 0 of `T` (`CHILD_OFFSET` asserts the layout
        // is stated: `#[repr(C)]` with the base first), so the base write is in
        // bounds and aligned.
        unsafe {
            ptr::write_bytes(raw, 0, size_of::<T>());
            ptr.cast::<T::Base>().write(crate::zeroed::Zeroed::ZEROED);
        }
        Ok(ReservedWithChild {
            // SAFETY: `allocate` returned a non-null pointer.
            ptr: unsafe { NonNull::new_unchecked(ptr) },
            _scope: PhantomData,
        })
    }

    /// A copy of the record `src` addresses, in a fresh `allocate(size_of::<T>(),
    /// align_of::<T>())` request, filled member by member
    /// ([`DraftCopy`](crate::node::DraftCopy)).
    #[inline(always)]
    pub fn copy_node<'src: 'out, T: crate::node::DraftCopy + 'out>(
        &mut self,
        src: crate::node::Node<'src, T>,
    ) -> Result<crate::node::DraftNode<'out, T>, BadAlloc> {
        self.copy_record(src.get())
    }

    /// [`copy_node`](Self::copy_node) for a record reached by reference.
    #[inline(always)]
    pub fn copy_ref<'src: 'out, T: crate::node::DraftCopy + 'out>(
        &mut self,
        src: crate::node::RefNode<'src, T>,
    ) -> Result<crate::node::DraftNode<'out, T>, BadAlloc> {
        self.copy_record(src.get())
    }

    #[inline(always)]
    pub(super) fn copy_record<'src: 'out, T: crate::node::DraftCopy + 'out>(
        &mut self,
        src: &'src T,
    ) -> Result<crate::node::DraftNode<'out, T>, BadAlloc> {
        // SAFETY: exclusively controlled live arena.
        let raw = unsafe { (*self.arena.as_ptr()).allocate(size_of::<T>(), align_of::<T>())? };
        let ptr = raw.cast::<T>();
        let value = crate::node::draft_copy_value(src);
        // SAFETY: fresh, aligned storage for one `T`; the copy's links come from
        // `src`, which outlives `'out`.
        unsafe {
            ptr.write(value);
            Ok(crate::node::DraftNode::from_ptr(NonNull::new_unchecked(
                ptr,
            )))
        }
    }

    /// The copy of a record that is its [`DerivedNode`](crate::node::DerivedNode)
    /// base followed by one [`Child`](crate::node::Child) member and nothing
    /// else (the shape [`alloc_derived_with_child`](Self::alloc_derived_with_child)
    /// builds, as `ParenExpr`), in [`copy_node`](Self::copy_node)'s request.
    ///
    /// Such a record has no [`DraftCopy`](crate::node::DraftCopy): its
    /// `copy_plain` would have to return a record holding a `Child`, and safe
    /// code has none to put there. So the copy is assembled here: the base
    /// member by member, then the child taken from `src`, at the offset that
    /// `T: DerivedNode` and the size check fix (`child_field` is checked
    /// against it on `src`; a record with any other sized member, or with a
    /// gap between the base and the child where one could sit, is refused at
    /// compile time, and [`DerivedNode`](crate::node::DerivedNode)'s contract
    /// rules out a zero-sized one, which no size shows).
    ///
    /// A member after the child:
    /// ```compile_fail,E0080
    /// use urc_memory::arena_h::DiscardArena;
    /// use urc_memory::node::{Child, DerivedNode, Node};
    /// #[repr(C)]
    /// #[derive(Clone, Copy)]
    /// struct Base { kind: u64 }
    /// #[repr(C)]
    /// struct Paren { base: Base, inner: Child<Base>, extra: u64 }
    /// unsafe impl DerivedNode for Paren {
    ///     type Base = Base;
    ///     fn matches(base: &Base) -> bool { base.kind == 1 }
    /// }
    /// fn copy<'a>(arena: &mut DiscardArena<'a>, src: Node<'a, Paren>) {
    ///     let _ = arena.copy_node_with_child(src, |p| &p.inner);
    /// }
    /// let _instantiate: for<'a> fn(&mut DiscardArena<'a>, Node<'a, Paren>) = copy;
    /// ```
    /// A member in the alignment gap before the child (the size alone fits):
    /// ```compile_fail,E0080
    /// use urc_memory::arena_h::DiscardArena;
    /// use urc_memory::node::{Child, DerivedNode, Node};
    /// #[repr(C)]
    /// #[derive(Clone, Copy)]
    /// struct Base { kind: u8 }
    /// #[repr(C)]
    /// struct Paren { base: Base, gap: [u8; 7], inner: Child<Base> }
    /// unsafe impl DerivedNode for Paren {
    ///     type Base = Base;
    ///     fn matches(base: &Base) -> bool { base.kind == 1 }
    /// }
    /// fn copy<'a>(arena: &mut DiscardArena<'a>, src: Node<'a, Paren>) {
    ///     let _ = arena.copy_node_with_child(src, |p| &p.inner);
    /// }
    /// let _instantiate: for<'a> fn(&mut DiscardArena<'a>, Node<'a, Paren>) = copy;
    /// ```
    #[inline(always)]
    pub fn copy_node_with_child<'src: 'out, T: crate::node::DerivedNode + 'out, C: 'out>(
        &mut self,
        src: crate::node::Node<'src, T>,
        child_field: impl for<'h> FnOnce(&'h T) -> &'h crate::node::Child<C>,
    ) -> Result<crate::node::DraftNode<'out, T>, BadAlloc>
    where
        T::Base: crate::node::DraftCopy,
    {
        let child_offset = const {
            assert!(!needs_drop::<T>(), "arena objects are not destroyed");
            assert!(
                T::LAYOUT_STATED,
                "copy_node_with_child requires a record whose layout is stated"
            );
            let aligned_base = (size_of::<T::Base>() + align_of::<crate::node::Child<C>>() - 1)
                & !(align_of::<crate::node::Child<C>>() - 1);
            assert!(
                size_of::<T>() == aligned_base + size_of::<crate::node::Child<C>>(),
                "copy_node_with_child requires T to contain only Base and Child<C>"
            );
            assert!(
                aligned_base == size_of::<T::Base>(),
                "copy_node_with_child requires Child<C> to follow Base with no gap"
            );
            aligned_base
        };
        let src = src.get();
        if crate::node::draft_field_offset(src, child_field) != child_offset {
            child_not_after_base();
        }
        // SAFETY: exclusively controlled live arena.
        let raw = unsafe { (*self.arena.as_ptr()).allocate(size_of::<T>(), align_of::<T>())? };
        // SAFETY: `T: DerivedNode` puts `T::Base` at offset 0, inside `src`'s record.
        let base = crate::node::draft_copy_value(unsafe { &*ptr::from_ref(src).cast::<T::Base>() });
        // SAFETY: a live `Child<C>` lies at `child_offset` inside `src` (the
        // projection said so above); a `Child` is a `CopyLink`, so its byte copy
        // is a valid member of a record of `'out`, which `'src` outlives.
        let child = unsafe {
            ptr::from_ref(src)
                .byte_add(child_offset)
                .cast::<crate::node::Child<C>>()
                .read()
        };
        // SAFETY: `raw` is fresh, aligned storage for one `T`, which is its base
        // at offset 0 and the child at `child_offset`: the size and gap checks
        // leave no room for another sized member, and `DerivedNode`'s contract
        // excludes any other member, zero-sized included, from a record of this
        // shape. Both parts are written whole, so the record is initialised but
        // for the base's own padding.
        unsafe {
            raw.cast::<T::Base>().write(base);
            raw.add(child_offset)
                .cast::<crate::node::Child<C>>()
                .write(child);
            Ok(crate::node::DraftNode::from_ptr(NonNull::new_unchecked(
                raw.cast::<T>(),
            )))
        }
    }

    /// A copy of `src` in a fresh `allocate(size_of::<T>() * src.len(),
    /// align_of::<T>())` request (none for an empty `src`), filled member by
    /// member.
    #[inline(always)]
    pub fn alloc_copied_slice<'src: 'out, T: crate::node::DraftCopy + 'out>(
        &mut self,
        src: &'src [T],
    ) -> Result<DraftSlice<'out, T>, BadAlloc> {
        if src.is_empty() {
            return Ok(DraftSlice::empty());
        }
        let len = crate::node::expect_u32_len(src.len());
        let bytes = size_of::<T>().checked_mul(src.len()).ok_or(BadAlloc)?;
        // SAFETY: exclusively controlled live arena.
        let dst = unsafe {
            (*self.arena.as_ptr())
                .allocate(bytes, align_of::<T>())?
                .cast::<T>()
        };
        // SAFETY: `dst` is fresh storage for `src.len()` elements.
        unsafe { write_draft_copies(dst, src.iter()) };
        Ok(DraftSlice {
            data: dst.cast::<crate::node::DraftVal<'out, T>>(),
            len,
            _scope: PhantomData,
        })
    }

    /// A copy of `src` in `Arena::copy_records`'s request (`max(1, src.len())`
    /// elements), filled member by member.
    #[inline(always)]
    pub fn copy_slice<'src: 'out, T: crate::node::DraftCopy + 'out>(
        &mut self,
        src: &'src [T],
    ) -> Result<DraftSlice<'out, T>, BadAlloc> {
        let len = crate::node::expect_u32_len(src.len());
        // SAFETY: exclusively controlled live arena.
        let dst = unsafe { (*self.arena.as_ptr()).allocate_records::<T>(src.len())? };
        // SAFETY: `dst` is fresh storage for at least `src.len()` elements.
        unsafe { write_draft_copies(dst, src.iter()) };
        Ok(DraftSlice {
            data: dst.cast::<crate::node::DraftVal<'out, T>>(),
            len,
            _scope: PhantomData,
        })
    }

    /// [`alloc_copied_slice`](Self::alloc_copied_slice) for a slice of link
    /// members: the same request and a byte copy, which
    /// [`CopyLink`](crate::node::CopyLink) allows for a link.
    #[inline(always)]
    pub fn alloc_copied_links<'src: 'out, M: crate::node::CopyLink + 'out>(
        &mut self,
        src: &'src [M],
    ) -> Result<DraftSlice<'out, M>, BadAlloc> {
        const { assert!(!needs_drop::<M>(), "arena objects are not destroyed") };
        if src.is_empty() {
            return Ok(DraftSlice::empty());
        }
        let len = crate::node::expect_u32_len(src.len());
        let bytes = size_of::<M>().checked_mul(src.len()).ok_or(BadAlloc)?;
        // SAFETY: exclusively controlled live arena.
        let dst = unsafe {
            (*self.arena.as_ptr())
                .allocate(bytes, align_of::<M>())?
                .cast::<M>()
        };
        // SAFETY: disjoint copy of `src.len()` link members into fresh storage;
        // `M: CopyLink`, and every link of `src` outlives `'src: 'out`.
        unsafe { ptr::copy_nonoverlapping(src.as_ptr(), dst, src.len()) };
        Ok(DraftSlice {
            data: dst.cast::<crate::node::DraftVal<'out, M>>(),
            len,
            _scope: PhantomData,
        })
    }

    /// [`copy_slice`](Self::copy_slice) for a slice of link members: the same
    /// request and a byte copy, which [`CopyLink`](crate::node::CopyLink) allows.
    #[inline(always)]
    pub fn copy_link_slice<'src: 'out, M: crate::node::CopyLink + 'out>(
        &mut self,
        src: &'src [M],
    ) -> Result<DraftSlice<'out, M>, BadAlloc> {
        const { assert!(!needs_drop::<M>(), "arena objects are not destroyed") };
        let len = crate::node::expect_u32_len(src.len());
        // SAFETY: exclusively controlled live arena; `src` is readable for its
        // length and disjoint from the fresh storage; a byte copy of a link
        // member is a valid member of a record of `'out` (`M: CopyLink`, and
        // `'src: 'out`).
        let dst = unsafe { (*self.arena.as_ptr()).copy_records(src.as_ptr(), src.len())? };
        Ok(DraftSlice {
            data: dst.cast::<crate::node::DraftVal<'out, M>>(),
            len,
            _scope: PhantomData,
        })
    }

    /// The drafts `src` hold, published as one array in `Arena::copy_records`'s
    /// request (`max(1, src.len())` elements), copied member by member.
    ///
    /// Takes the drafts by unique reference: a draft reached by shared
    /// reference vouches for its links only for that borrow (see
    /// [`DraftCopy`](crate::node::DraftCopy)).
    #[inline(always)]
    pub fn copy_drafts<T: crate::node::DraftCopy + 'out>(
        &mut self,
        src: &mut [crate::node::DraftVal<'out, T>],
    ) -> Result<crate::arena_slice::ArenaSlice<'out, T>, BadAlloc> {
        let len = crate::node::expect_u32_len(src.len());
        // SAFETY: exclusively controlled live arena.
        let dst = unsafe { (*self.arena.as_ptr()).allocate_records::<T>(src.len())? };
        // SAFETY: `dst` is fresh storage for at least `src.len()` elements.
        unsafe { write_draft_copies(dst, src.iter().map(|draft| &**draft)) };
        // SAFETY: `dst` holds `len` initialized `'out` elements.
        Ok(unsafe { crate::arena_slice::ArenaSlice::from_raw_parts(dst, len) })
    }

    /// [`copy_drafts`](Self::copy_drafts) for drafts of link members: the same
    /// request and a byte copy, which [`CopyLink`](crate::node::CopyLink) allows.
    ///
    /// Takes the drafts by unique reference: a draft reached by shared
    /// reference vouches for its links only for that borrow (see
    /// [`DraftCopy`](crate::node::DraftCopy)).
    #[inline(always)]
    pub fn copy_link_drafts<M: crate::node::CopyLink + 'out>(
        &mut self,
        src: &mut [crate::node::DraftVal<'out, M>],
    ) -> Result<crate::arena_slice::ArenaSlice<'out, M>, BadAlloc> {
        const { assert!(!needs_drop::<M>(), "arena objects are not destroyed") };
        let len = crate::node::expect_u32_len(src.len());
        // SAFETY: `DraftVal<'out, M>` is `#[repr(transparent)]` over `M`, and a
        // byte copy of a link member is a valid member of the same scope (`CopyLink`).
        let dst =
            unsafe { (*self.arena.as_ptr()).copy_records(src.as_ptr().cast::<M>(), src.len())? };
        // SAFETY: `dst` holds `len` initialized immutable `'out` elements.
        Ok(unsafe { crate::arena_slice::ArenaSlice::from_raw_parts(dst, len) })
    }

    /// Exact `Arena::copy_array` for a `Copy` slice, publishing to [`ArenaSlice<'out, T>`].
    #[inline(always)]
    pub fn copy_copy_slice<T: Copy + 'out>(
        &mut self,
        src: &[T],
    ) -> Result<crate::arena_slice::ArenaSlice<'out, T>, BadAlloc> {
        let len = crate::node::expect_u32_len(src.len());
        // SAFETY: exclusively controlled live arena; `src` is readable for `src.len()`.
        let dst = unsafe { (*self.arena.as_ptr()).copy_array(src.as_ptr(), src.len())? };
        // SAFETY: `dst` holds `len` initialized immutable `'out` elements.
        Ok(unsafe { crate::arena_slice::ArenaSlice::from_raw_parts(dst, len) })
    }

    /// Exact `Arena::allocate(size_of::<T>() * src.len(), align_of::<T>())` for a
    /// `Copy` slice (no allocation when `src.is_empty()`).
    #[inline(always)]
    pub fn alloc_copy_slice<T: Copy + 'out>(
        &mut self,
        src: &[T],
    ) -> Result<crate::arena_slice::ArenaSlice<'out, T>, BadAlloc> {
        if src.is_empty() {
            return Ok(crate::arena_slice::ArenaSlice::empty());
        }
        let len = crate::node::expect_u32_len(src.len());
        let bytes = size_of::<T>().checked_mul(src.len()).ok_or(BadAlloc)?;
        // SAFETY: exclusively controlled live arena.
        let dst = unsafe {
            (*self.arena.as_ptr())
                .allocate(bytes, align_of::<T>())?
                .cast::<T>()
        };
        // SAFETY: disjoint non-overlapping copy of `src.len()` elements.
        unsafe {
            ptr::copy_nonoverlapping(src.as_ptr(), dst, src.len());
            Ok(crate::arena_slice::ArenaSlice::from_raw_parts(dst, len))
        }
    }

    /// Exact `Arena::copy_array` for `Option<Node<'out, E>>` -> `ArenaSlice<'out, OptChild<E>>`.
    #[inline(always)]
    pub fn copy_opt_child_slice<E: 'out>(
        &mut self,
        items: &[Option<crate::node::Node<'out, E>>],
    ) -> Result<crate::arena_slice::ArenaSlice<'out, crate::node::OptChild<E>>, BadAlloc> {
        const {
            assert!(
                size_of::<Option<crate::node::Node<'_, E>>>()
                    == size_of::<crate::node::OptChild<E>>()
            );
            assert!(
                align_of::<Option<crate::node::Node<'_, E>>>()
                    == align_of::<crate::node::OptChild<E>>()
            );
        }
        let len = crate::node::expect_u32_len(items.len());
        // SAFETY: `Option<Node<'out, E>>` and `OptChild<E>` share exact `*mut E`
        // nullable representation, and all elements live for `'out`.
        let dst = unsafe {
            (*self.arena.as_ptr()).copy_records(
                items.as_ptr().cast::<crate::node::OptChild<E>>(),
                items.len(),
            )?
        };
        // SAFETY: `dst` holds `len` live `'out` `OptChild<E>` entries.
        Ok(unsafe { crate::arena_slice::ArenaSlice::from_raw_parts(dst, len) })
    }

    /// Exact `Arena::copy_array` for `Option<RefNode<'out, E>>` -> `ArenaSlice<'out, OptRef<E>>`.
    #[inline(always)]
    pub fn copy_opt_ref_slice<E: 'out>(
        &mut self,
        items: &[Option<crate::node::RefNode<'out, E>>],
    ) -> Result<crate::arena_slice::ArenaSlice<'out, crate::node::OptRef<E>>, BadAlloc> {
        const {
            assert!(
                size_of::<Option<crate::node::RefNode<'_, E>>>()
                    == size_of::<crate::node::OptRef<E>>()
            );
            assert!(
                align_of::<Option<crate::node::RefNode<'_, E>>>()
                    == align_of::<crate::node::OptRef<E>>()
            );
        }
        let len = crate::node::expect_u32_len(items.len());
        // SAFETY: `Option<RefNode<'out, E>>` and `OptRef<E>` share exact `*mut E`
        // nullable representation, and all elements live for `'out`.
        let dst = unsafe {
            (*self.arena.as_ptr())
                .copy_records(items.as_ptr().cast::<crate::node::OptRef<E>>(), items.len())?
        };
        // SAFETY: `dst` holds `len` live `'out` `OptRef<E>` entries.
        Ok(unsafe { crate::arena_slice::ArenaSlice::from_raw_parts(dst, len) })
    }

    /// Exact `Arena::copy_array` for `Node<'out, E>` -> `ArenaSlice<'out, Child<E>>`.
    #[inline(always)]
    pub fn copy_child_slice<E: 'out>(
        &mut self,
        items: &[crate::node::Node<'out, E>],
    ) -> Result<crate::arena_slice::ArenaSlice<'out, crate::node::Child<E>>, BadAlloc> {
        const {
            assert!(size_of::<crate::node::Node<'_, E>>() == size_of::<crate::node::Child<E>>());
            assert!(align_of::<crate::node::Node<'_, E>>() == align_of::<crate::node::Child<E>>());
        }
        let len = crate::node::expect_u32_len(items.len());
        // SAFETY: `Node<'out, E>` and `Child<E>` share exact `NonNull<E>`
        // representation, and all elements live for `'out`.
        let dst = unsafe {
            (*self.arena.as_ptr())
                .copy_records(items.as_ptr().cast::<crate::node::Child<E>>(), items.len())?
        };
        // SAFETY: `dst` holds `len` live `'out` `Child<E>` entries.
        Ok(unsafe { crate::arena_slice::ArenaSlice::from_raw_parts(dst, len) })
    }

    #[inline(always)]
    pub fn alloc_family_bare<F, const TAG: u8, Flags: 'out, Facts: 'out>(
        &mut self,
        flags: Flags,
        location: u32,
        facts: Facts,
    ) -> Result<crate::node::FamilyDraft<'out, crate::node::LocatedBase<F, Flags, Facts>>, BadAlloc>
    where
        F: 'out + crate::node::FamilySlot<TAG, Record = crate::node::LocatedBase<F, Flags, Facts>>,
    {
        // SAFETY: exclusively controlled live `'out` arena.
        unsafe {
            raw_alloc_family_bare::<F, TAG, Flags, Facts>(
                self.arena.as_ptr(),
                flags,
                location,
                facts,
            )
        }
    }

    #[inline(always)]
    pub fn alloc_family_bare_zeroed<
        F,
        const TAG: u8,
        Flags: crate::zeroed::Zeroed + 'out,
        Facts: crate::zeroed::Zeroed + 'out,
    >(
        &mut self,
        location: u32,
    ) -> Result<crate::node::FamilyDraft<'out, crate::node::LocatedBase<F, Flags, Facts>>, BadAlloc>
    where
        F: 'out + crate::node::FamilySlot<TAG, Record = crate::node::LocatedBase<F, Flags, Facts>>,
    {
        self.alloc_family_bare::<F, TAG, Flags, Facts>(Flags::ZEROED, location, Facts::ZEROED)
    }

    #[inline(always)]
    pub fn alloc_family<F, const TAG: u8, Flags: 'out, Facts: 'out, Extra: 'out>(
        &mut self,
        flags: Flags,
        location: u32,
        facts: Facts,
        extra: Extra,
    ) -> Result<RecordDraft<'out, F, Flags, Facts, Extra>, BadAlloc>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstRecord<crate::node::LocatedBase<F, Flags, Facts>, Extra>,
            >,
    {
        // SAFETY: exclusively controlled live `'out` arena.
        unsafe {
            raw_alloc_family::<F, TAG, Flags, Facts, Extra>(
                self.arena.as_ptr(),
                flags,
                location,
                facts,
                extra,
            )
        }
    }

    #[inline(always)]
    pub fn alloc_family_zeroed<
        F,
        const TAG: u8,
        Flags: crate::zeroed::Zeroed + 'out,
        Facts: crate::zeroed::Zeroed + 'out,
        Extra: crate::zeroed::Zeroed + 'out,
    >(
        &mut self,
        location: u32,
    ) -> Result<RecordDraft<'out, F, Flags, Facts, Extra>, BadAlloc>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstRecord<crate::node::LocatedBase<F, Flags, Facts>, Extra>,
            >,
    {
        self.alloc_family::<F, TAG, Flags, Facts, Extra>(
            Flags::ZEROED,
            location,
            Facts::ZEROED,
            Extra::ZEROED,
        )
    }

    #[inline(always)]
    pub fn alloc_family2<F, const TAG: u8, Flags: 'out, Facts: 'out, E1: 'out, E2: 'out>(
        &mut self,
        flags: Flags,
        location: u32,
        facts: Facts,
        e1: E1,
        e2: E2,
    ) -> Result<NestedRecordDraft<'out, F, Flags, Facts, E1, E2>, BadAlloc>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstRecord<
                    crate::node::AstRecord<crate::node::LocatedBase<F, Flags, Facts>, E1>,
                    E2,
                >,
            >,
    {
        // SAFETY: exclusively controlled live `'out` arena.
        unsafe {
            raw_alloc_family2::<F, TAG, Flags, Facts, E1, E2>(
                self.arena.as_ptr(),
                flags,
                location,
                facts,
                e1,
                e2,
            )
        }
    }

    #[inline(always)]
    pub fn alloc_family2_zeroed<
        F,
        const TAG: u8,
        Flags: crate::zeroed::Zeroed + 'out,
        Facts: crate::zeroed::Zeroed + 'out,
        E1: crate::zeroed::Zeroed + 'out,
        E2: crate::zeroed::Zeroed + 'out,
    >(
        &mut self,
        location: u32,
    ) -> Result<NestedRecordDraft<'out, F, Flags, Facts, E1, E2>, BadAlloc>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstRecord<
                    crate::node::AstRecord<crate::node::LocatedBase<F, Flags, Facts>, E1>,
                    E2,
                >,
            >,
    {
        self.alloc_family2::<F, TAG, Flags, Facts, E1, E2>(
            Flags::ZEROED,
            location,
            Facts::ZEROED,
            E1::ZEROED,
            E2::ZEROED,
        )
    }

    #[inline(always)]
    pub fn alloc_sub_base<
        F,
        const TAG: u8,
        SubF,
        const SUB_TAG: u8,
        Flags: 'out,
        Facts: 'out,
        Lead: 'out,
        Tail: 'out,
    >(
        &mut self,
        flags: Flags,
        location: u32,
        facts: Facts,
        lead: Lead,
        tail: Tail,
    ) -> Result<SubfamilyDraft<'out, F, Flags, Facts, SubF, Lead, Tail>, BadAlloc>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
        SubF: 'out
            + crate::node::FamilySlot<
                SUB_TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
    {
        // SAFETY: exclusively controlled live `'out` arena.
        unsafe {
            raw_alloc_sub_base::<F, TAG, SubF, SUB_TAG, Flags, Facts, Lead, Tail>(
                self.arena.as_ptr(),
                flags,
                location,
                facts,
                lead,
                tail,
            )
        }
    }

    #[inline(always)]
    pub fn alloc_sub_base_zeroed<
        F,
        const TAG: u8,
        SubF,
        const SUB_TAG: u8,
        Flags: crate::zeroed::Zeroed + 'out,
        Facts: crate::zeroed::Zeroed + 'out,
        Lead: crate::zeroed::Zeroed + 'out,
        Tail: crate::zeroed::Zeroed + 'out,
    >(
        &mut self,
        location: u32,
    ) -> Result<SubfamilyDraft<'out, F, Flags, Facts, SubF, Lead, Tail>, BadAlloc>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
        SubF: 'out
            + crate::node::FamilySlot<
                SUB_TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
    {
        self.alloc_sub_base::<F, TAG, SubF, SUB_TAG, Flags, Facts, Lead, Tail>(
            Flags::ZEROED,
            location,
            Facts::ZEROED,
            Lead::ZEROED,
            Tail::ZEROED,
        )
    }

    #[inline(always)]
    pub fn alloc_sub_family<
        F,
        const TAG: u8,
        SubF,
        const SUB_TAG: u8,
        Flags: 'out,
        Facts: 'out,
        Lead: 'out,
        Tail: 'out,
        Extra: 'out,
    >(
        &mut self,
        flags: Flags,
        location: u32,
        facts: Facts,
        lead: Lead,
        tail: Tail,
        extra: Extra,
    ) -> SubfamilyRecordAllocation<'out, F, Flags, Facts, SubF, Lead, Tail, Extra>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
        SubF: 'out
            + crate::node::FamilySlot<
                SUB_TAG,
                Record = crate::node::AstRecord<
                    crate::node::AstSubBase<
                        crate::node::LocatedBase<F, Flags, Facts>,
                        SubF,
                        Lead,
                        Tail,
                    >,
                    Extra,
                >,
            >,
    {
        // SAFETY: exclusively controlled live `'out` arena.
        unsafe {
            raw_alloc_sub_family::<F, TAG, SubF, SUB_TAG, Flags, Facts, Lead, Tail, Extra>(
                self.arena.as_ptr(),
                flags,
                location,
                facts,
                lead,
                tail,
                extra,
            )
        }
    }

    #[inline(always)]
    pub fn alloc_sub_family_zeroed<
        F,
        const TAG: u8,
        SubF,
        const SUB_TAG: u8,
        Flags: crate::zeroed::Zeroed + 'out,
        Facts: crate::zeroed::Zeroed + 'out,
        Lead: crate::zeroed::Zeroed + 'out,
        Tail: crate::zeroed::Zeroed + 'out,
        Extra: crate::zeroed::Zeroed + 'out,
    >(
        &mut self,
        location: u32,
    ) -> SubfamilyRecordAllocation<'out, F, Flags, Facts, SubF, Lead, Tail, Extra>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
        SubF: 'out
            + crate::node::FamilySlot<
                SUB_TAG,
                Record = crate::node::AstRecord<
                    crate::node::AstSubBase<
                        crate::node::LocatedBase<F, Flags, Facts>,
                        SubF,
                        Lead,
                        Tail,
                    >,
                    Extra,
                >,
            >,
    {
        self.alloc_sub_family::<F, TAG, SubF, SUB_TAG, Flags, Facts, Lead, Tail, Extra>(
            Flags::ZEROED,
            location,
            Facts::ZEROED,
            Lead::ZEROED,
            Tail::ZEROED,
            Extra::ZEROED,
        )
    }

    #[inline(always)]
    pub fn alloc_sub_family2<
        F,
        const TAG: u8,
        SubF,
        const SUB_TAG: u8,
        Flags: 'out,
        Facts: 'out,
        Lead: 'out,
        Tail: 'out,
        E1: 'out,
        E2: 'out,
    >(
        &mut self,
        flags: Flags,
        location: u32,
        facts: Facts,
        lead: Lead,
        tail: Tail,
        (e1, e2): (E1, E2),
    ) -> SubfamilyNestedAllocation<'out, F, Flags, Facts, SubF, Lead, Tail, E1, E2>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
        SubF: 'out
            + crate::node::FamilySlot<
                SUB_TAG,
                Record = crate::node::AstRecord<
                    crate::node::AstRecord<
                        crate::node::AstSubBase<
                            crate::node::LocatedBase<F, Flags, Facts>,
                            SubF,
                            Lead,
                            Tail,
                        >,
                        E1,
                    >,
                    E2,
                >,
            >,
    {
        // SAFETY: exclusively controlled live `'out` arena.
        unsafe {
            raw_alloc_sub_family2::<F, TAG, SubF, SUB_TAG, Flags, Facts, Lead, Tail, E1, E2>(
                self.arena.as_ptr(),
                flags,
                location,
                facts,
                lead,
                tail,
                (e1, e2),
            )
        }
    }

    #[inline(always)]
    pub fn alloc_sub_family2_zeroed<
        F,
        const TAG: u8,
        SubF,
        const SUB_TAG: u8,
        Flags: crate::zeroed::Zeroed + 'out,
        Facts: crate::zeroed::Zeroed + 'out,
        Lead: crate::zeroed::Zeroed + 'out,
        Tail: crate::zeroed::Zeroed + 'out,
        E1: crate::zeroed::Zeroed + 'out,
        E2: crate::zeroed::Zeroed + 'out,
    >(
        &mut self,
        location: u32,
    ) -> SubfamilyNestedAllocation<'out, F, Flags, Facts, SubF, Lead, Tail, E1, E2>
    where
        F: 'out
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
        SubF: 'out
            + crate::node::FamilySlot<
                SUB_TAG,
                Record = crate::node::AstRecord<
                    crate::node::AstRecord<
                        crate::node::AstSubBase<
                            crate::node::LocatedBase<F, Flags, Facts>,
                            SubF,
                            Lead,
                            Tail,
                        >,
                        E1,
                    >,
                    E2,
                >,
            >,
    {
        self.alloc_sub_family2::<F, TAG, SubF, SUB_TAG, Flags, Facts, Lead, Tail, E1, E2>(
            Flags::ZEROED,
            location,
            Facts::ZEROED,
            Lead::ZEROED,
            Tail::ZEROED,
            (E1::ZEROED, E2::ZEROED),
        )
    }
}
