use super::*;

impl<'id> MonotonicArena<'id> {
    /// # Safety
    /// ArenaRef::new's contract for `'id`, and the promise of the brand:
    /// every record that a value of brand `'id` (a copy of this handle, a
    /// node, a reference or a same-brand link) can reach stays live, in place
    /// and unrewound until `'id` ends. In particular nothing drops, moves or
    /// rewinds the arena during `'id` past a record such a value can reach.
    /// (A discard scope over the arena rewinds only its own records, which
    /// carry the scope's brand, and its lock keeps copies of this handle from
    /// allocating or adopting records while it is open.) Nothing more is
    /// required: in particular another arena may carry the same brand.
    #[inline(always)]
    pub unsafe fn new(arena: *mut Arena) -> Self {
        Self {
            // SAFETY: caller supplies a live, nonnull monotonic arena.
            arena: unsafe { NonNull::new_unchecked(arena) },
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub fn from_mut(arena: &'id mut Arena) -> Self {
        Self {
            arena: NonNull::from(arena),
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub fn as_arena_ref(self) -> ArenaRef<'id> {
        // SAFETY: MonotonicArena's contract is strictly stronger than ArenaRef's.
        unsafe { ArenaRef::new(self.arena.as_ptr()) }
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *mut Arena {
        self.arena.as_ptr()
    }

    /// Borrow this monotonic `'id` arena as a [`DiscardArena<'id>`].
    ///
    /// While a [`DiscardArena::discard_scope`] is active, the underlying arena
    /// header is temporarily swapped with a locked sentinel so any permanent
    /// allocation through another `MonotonicArena<'id>` or `DiscardArena<'id>`
    /// handle panics instead of escaping a rewind.
    #[inline(always)]
    pub fn as_discard_arena(self) -> DiscardArena<'id> {
        DiscardArena {
            arena: self.arena,
            _brand: PhantomData,
        }
    }

    /// Arena::copy_array through this monotonic handle (compatibility helper
    /// for raw callers not yet migrated to safe slices).
    ///
    /// # Safety
    /// Same contract as `Arena::copy_array`.
    #[inline(always)]
    pub unsafe fn copy_array<T: Copy>(
        self,
        source: *const T,
        count: usize,
    ) -> Result<*mut T, BadAlloc> {
        // SAFETY: caller meets `Arena::copy_array`'s contract.
        unsafe { (*self.arena.as_ptr()).copy_array(source, count) }
    }

    /// Arena::copy_records through this monotonic handle.
    ///
    /// # Safety
    /// Same contract as `Arena::copy_records`.
    #[inline(always)]
    pub unsafe fn copy_records<T>(
        self,
        source: *const T,
        count: usize,
    ) -> Result<*mut T, BadAlloc> {
        // SAFETY: caller meets `Arena::copy_records`'s contract.
        unsafe { (*self.arena.as_ptr()).copy_records(source, count) }
    }

    /// Arena::copy_string through this monotonic handle.
    ///
    /// # Safety
    /// Same contract as `Arena::copy_string`.
    #[inline(always)]
    pub unsafe fn copy_string(self, text: *const u8, length: usize) -> Result<*const u8, BadAlloc> {
        // SAFETY: caller meets `Arena::copy_string`'s contract.
        unsafe { (*self.arena.as_ptr()).copy_string(text, length) }
    }

    #[inline(always)]
    pub fn bytes_reserved(self) -> usize {
        self.as_arena_ref().bytes_reserved()
    }

    #[inline(always)]
    pub fn allocate(self, size: usize, alignment: usize) -> Result<*mut u8, BadAlloc> {
        self.as_arena_ref().allocate(size, alignment)
    }

    #[inline(always)]
    pub(super) fn allocate_uninitialized_array<T>(self, count: usize) -> Result<*mut T, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        Ok(self.allocate(size, align_of::<T>())?.cast())
    }

    #[inline(always)]
    pub fn allocate_array<T: CppDefault>(self, count: usize) -> Result<*mut T, BadAlloc> {
        let storage = self
            .allocate_uninitialized_array::<T>(count)?
            .cast::<MaybeUninit<T>>();
        let actual = if count == 0 { 1 } else { count };
        for i in 0..actual {
            let value = T::cpp_default();
            // SAFETY: fresh aligned slots inside this monotonic arena.
            unsafe { storage.add(i).write(value) };
        }
        Ok(storage.cast())
    }

    #[inline(always)]
    pub fn copy_slice<T: Copy>(self, source: &[T]) -> Result<&'id [T], BadAlloc> {
        self.as_arena_ref().copy_slice(source)
    }

    #[inline(always)]
    pub fn allocate_uninit<T: 'id>(self) -> Result<MonotonicSlot<'id, T>, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let storage = self
            .as_arena_ref()
            .allocate(size_of::<T>(), align_of::<T>())?;
        Ok(MonotonicSlot {
            // SAFETY: allocate returned fresh aligned storage inside a slab that
            // lives for `'id` and is never rewound or reused.
            slot: unsafe { &mut *storage.cast::<MaybeUninit<T>>() },
            _brand: PhantomData,
        })
    }

    /// Allocate an extended record (`ExtendedRecord<B, E>`) in this monotonic
    /// `'id` arena, marking the base's projected `ExtTag<B, E, EXT>` so both
    /// `ArenaNode` and `GraphRef` can safely recover `&'id E`.
    #[inline(always)]
    pub fn alloc_extended<B: 'id, E: 'id, const EXT: u8>(
        self,
        make_base: impl FnOnce() -> B,
        tag: impl for<'h> FnOnce(&'h B) -> &'h ExtTag<B, E, EXT>,
        extra: E,
    ) -> Result<ArenaNode<'id, B>, BadAlloc> {
        self.as_arena_ref().alloc_extended(make_base, tag, extra)
    }

    #[inline(always)]
    pub fn alloc_node<T: 'id>(self, value: T) -> Result<ArenaNode<'id, T>, BadAlloc> {
        Ok(self.allocate_uninit::<T>()?.write_node(value))
    }

    #[inline(always)]
    pub fn alloc_zeroed_node<T: crate::zeroed::Zeroed + 'id>(
        self,
    ) -> Result<ArenaNode<'id, T>, BadAlloc> {
        self.alloc_node(T::ZEROED)
    }

    /// Copy `bytes` plus a trailing NUL into this monotonic `'id` arena,
    /// returning a [`BorrowedCStr<'id>`].
    #[inline(always)]
    pub fn copy_cstr(
        self,
        bytes: &[u8],
    ) -> Result<crate::byte_string::BorrowedCStr<'id>, BadAlloc> {
        let terminated = self.copy_terminated(bytes)?;
        // SAFETY: `copy_terminated` returns a non-empty NUL-terminated buffer
        // living for `'id` in this monotonic arena.
        Ok(unsafe {
            crate::byte_string::BorrowedCStr::from_raw(NonNull::new_unchecked(
                terminated.as_ptr().cast::<std::ffi::c_char>().cast_mut(),
            ))
        })
    }

    #[inline(always)]
    pub fn alloc_erased<T: EraseInArena<'id>>(
        self,
        value: T,
    ) -> Result<ArenaNode<'id, T::Stored>, BadAlloc> {
        Ok(self.allocate_uninit::<T::Stored>()?.write_erased(value))
    }

    /// Allocate `T::Stored` in this monotonic `'id` arena, passing its future
    /// stationary address as a non-readable [`SelfSlot<'id, T::Stored>`] so
    /// self-referential fields/handles can be initialized before writing the slot.
    #[inline(always)]
    pub fn try_alloc_erased_with_self<T: EraseInArena<'id>, E: From<BadAlloc>>(
        self,
        build: impl FnOnce(SelfSlot<'id, T::Stored>) -> Result<T, E>,
    ) -> Result<ArenaNode<'id, T::Stored>, E> {
        const {
            assert!(size_of::<T>() == size_of::<T::Stored>());
            assert!(align_of::<T>() == align_of::<T::Stored>());
            assert!(!needs_drop::<T::Stored>());
        }
        let storage = self
            .as_arena_ref()
            .allocate(size_of::<T::Stored>(), align_of::<T::Stored>())
            .map_err(E::from)?;
        let raw = storage.cast::<T::Stored>();
        // SAFETY: `allocate` returned fresh non-null aligned storage inside this
        // monotonic `'id` arena.
        let ptr = unsafe { NonNull::new_unchecked(raw) };
        let token = SelfSlot {
            ptr,
            _brand: PhantomData,
        };
        let value = build(token)?;
        // SAFETY: writing directly through `raw.cast::<T>()` avoids forming an
        // intermediate `&mut`, preserving `token`'s Stacked/Tree Borrows
        // provenance; `EraseInArena` guarantees identical layout for `T` and `T::Stored`.
        unsafe {
            raw.cast::<T>().write(value);
        }
        Ok(ArenaNode {
            ptr,
            _brand: PhantomData,
        })
    }

    /// Allocate `count` erased elements in this monotonic `'id` arena (reserving
    /// one slot when `count == 0`, matching `Arena::allocate_array`), populating
    /// element `i` in order via `element(i)?`.
    #[inline(always)]
    pub fn try_alloc_erased_slice_with<T: EraseInArena<'id>, E: From<BadAlloc>>(
        self,
        count: usize,
        mut element: impl FnMut(usize) -> Result<T, E>,
    ) -> Result<&'id [T::Stored], E> {
        const {
            assert!(size_of::<T>() == size_of::<T::Stored>());
            assert!(align_of::<T>() == align_of::<T::Stored>());
            assert!(!needs_drop::<T::Stored>());
        }
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T::Stored>()
            .checked_mul(actual)
            .ok_or_else(|| E::from(BadAlloc))?;
        let storage = self
            .as_arena_ref()
            .allocate(size, align_of::<T::Stored>())
            .map_err(E::from)?;
        let raw = storage.cast::<T::Stored>();
        for i in 0..count {
            let value = element(i)?;
            // SAFETY: `i < count <= actual`, `raw.add(i)` is fresh aligned storage
            // inside this monotonic `'id` arena, and `EraseInArena` guarantees
            // identical layout for `T` and `T::Stored`.
            unsafe {
                raw.add(i).cast::<T>().write(value);
            }
        }
        // SAFETY: all `count` slots are initialized in this monotonic `'id` arena
        // and exposed only as a shared slice for `'id`.
        Ok(unsafe { std::slice::from_raw_parts(raw, count) })
    }

    /// Store an optional `'id`-lived target into a direct [`Link<T>`] member of
    /// an AST [`Node<'id, N>`] after validating that the link lies inside `node`.
    #[inline(always)]
    pub fn set_ast_link<N, T: 'id, K>(
        self,
        node: crate::node::Node<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_link::Link<T, K>,
        target: Option<&'id T>,
    ) where
        K: crate::arena_link::reach::NarrowSlot<T>,
    {
        let holder = node.get();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), ptr::from_ref);
        // SAFETY: `link` is physically embedded inside the stationary AST node
        // `node`, and `target` is null or a live shareable reference for `'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Store an optional `'id`-lived target into a direct [`Link<T>`] member of
    /// a non-polymorphic AST [`RefNode<'id, N>`] after validating that the link
    /// lies inside `node`.
    #[inline(always)]
    pub fn set_ast_ref_link<N, T: 'id, K>(
        self,
        node: crate::node::RefNode<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_link::Link<T, K>,
        target: Option<&'id T>,
    ) where
        K: crate::arena_link::reach::NarrowSlot<T>,
    {
        let holder = node.get();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), ptr::from_ref);
        // SAFETY: `link` lies physically inside the stationary `'id` AST record
        // `node`, and `target` is null or a live shareable reference for `'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Store an optional linked AST [`Node<'id, T>`] into a direct [`Link<T>`]
    /// member of an AST [`Node<'id, N>`], preserving full derived-node
    /// provenance.
    #[inline(always)]
    pub fn set_ast_link_node<N, T: 'id>(
        self,
        node: crate::node::Node<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_link::Link<T>,
        target: Option<crate::node::Node<'id, T>>,
    ) {
        let holder = node.get();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), |n| n.as_ptr().cast_const());
        // SAFETY: `link` lies physically inside the stationary `'id` AST node
        // `node`, and `target` is null or a linked `'id` AST node preserving
        // full whole-record provenance.
        unsafe { link.set(target_ptr) };
    }

    /// Store an optional whole-record graph handle into a direct [`Link<T>`]
    /// member of an AST [`Node<'id, N>`] (the handle form of
    /// [`Self::set_ast_link`], for targets whose links lend handles).
    #[inline(always)]
    pub fn set_ast_link_graph<N, T: 'id, K>(
        self,
        node: crate::node::Node<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_link::Link<T, K>,
        target: Option<crate::derived::GraphRef<'id, T>>,
    ) {
        let holder = node.get();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), crate::derived::GraphRef::as_ptr);
        // SAFETY: `link` lies physically inside the stationary `'id` AST node
        // `node`, and `target` is null or a whole-record `'id` graph handle.
        unsafe { link.set(target_ptr) };
    }

    /// Store an optional whole-record graph handle into a direct [`Link<T>`]
    /// member of a non-polymorphic AST [`RefNode<'id, N>`].
    #[inline(always)]
    pub fn set_ast_ref_link_graph<N, T: 'id, K>(
        self,
        node: crate::node::RefNode<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_link::Link<T, K>,
        target: Option<crate::derived::GraphRef<'id, T>>,
    ) {
        let holder = node.get();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), crate::derived::GraphRef::as_ptr);
        // SAFETY: `link` lies physically inside the stationary `'id` AST record
        // `node`, and `target` is null or a whole-record `'id` graph handle.
        unsafe { link.set(target_ptr) };
    }

    /// Store an optional linked AST [`Node<'id, T>`] into a direct [`Link<T>`]
    /// member of a non-polymorphic AST [`RefNode<'id, N>`], preserving full
    /// derived-node provenance.
    #[inline(always)]
    pub fn set_ast_ref_link_node<N, T: 'id>(
        self,
        node: crate::node::RefNode<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_link::Link<T>,
        target: Option<crate::node::Node<'id, T>>,
    ) {
        let holder = node.get();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), |n| n.as_ptr().cast_const());
        // SAFETY: `link` lies physically inside the stationary `'id` AST record
        // `node`, and `target` is null or a linked `'id` AST node preserving
        // full whole-record provenance.
        unsafe { link.set(target_ptr) };
    }

    /// Store an optional `'id`-lived target into a direct [`IdentityLink<T>`]
    /// member of a non-polymorphic AST [`RefNode<'id, N>`].
    #[inline(always)]
    pub fn set_ast_ref_identity_link<N, T: 'id>(
        self,
        node: crate::node::RefNode<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_link::IdentityLink<T>,
        target: Option<&'id T>,
    ) {
        let holder = node.get();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), ptr::from_ref);
        // SAFETY: `link` lies physically inside the stationary `'id` AST record
        // `node`, and `target` is null or a live shareable reference for `'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Replace a [`LocatedChildList<E>`] member of an AST [`Node<'id, N>`]
    /// with an `'id`-lived [`ArenaSlice<'id, Child<E>>`], preserving
    /// `closing_location`.
    #[inline(always)]
    pub fn set_ast_located_child_list<N, E>(
        self,
        node: crate::node::Node<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_slice::LocatedChildList<E>,
        slice: crate::arena_slice::ArenaSlice<'id, crate::node::Child<E>>,
    ) {
        let holder = node.get();
        let list = field(holder);
        check_field_in_holder(holder, list);
        let raw = slice.as_raw_slice();
        // SAFETY: `list` lies physically inside the stationary `'id` AST node
        // `node`, `Child<E>` is `#[repr(transparent)]` over `*mut E`, and
        // `slice` holds live non-null linked children for `'id`.
        unsafe {
            list.set_slice(crate::arena_slice::Slice::from_raw_parts(
                raw.as_ptr().cast(),
                raw.len(),
            ));
        }
    }

    /// Replace a [`StableSliceCell<T>`] member of an AST [`Node<'id, N>`] with
    /// an immutable `'id`-lived slice `&'id [T]`.
    #[inline(always)]
    pub fn set_ast_stable_slice<N, T: 'id>(
        self,
        node: crate::node::Node<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_slice::StableSliceCell<T>,
        slice: &'id [T],
    ) {
        let len = crate::node::expect_u32_len(slice.len());
        let holder = node.get();
        let cell = field(holder);
        check_field_in_holder(holder, cell);
        let raw = if len == 0 {
            crate::arena_slice::Slice::none()
        } else {
            // SAFETY: `slice` is a live immutable `'id` slice of `len` elements.
            unsafe { crate::arena_slice::Slice::from_raw_parts(slice.as_ptr().cast_mut(), len) }
        };
        // SAFETY: `cell` lies physically inside the stationary `'id` AST node
        // `node`, and `raw` addresses immutable `'id` storage.
        unsafe { cell.set(raw) };
    }

    /// Replace an [`OptChildListCell<E>`] member of an AST [`Node<'id, N>`]
    /// with an `'id`-lived [`ArenaSlice<'id, OptChild<E>>`].
    #[inline(always)]
    pub fn set_ast_opt_child_list_cell<N, E: 'id>(
        self,
        node: crate::node::Node<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_slice::OptChildListCell<E>,
        slice: crate::arena_slice::ArenaSlice<'id, crate::node::OptChild<E>>,
    ) {
        let holder = node.get();
        let list = field(holder);
        check_field_in_holder(holder, list);
        let raw = slice.as_raw_slice();
        // SAFETY: `list` lies physically inside the stationary `'id` AST node
        // `node`, `OptChild<E>` is `#[repr(transparent)]` over `*mut E`, and
        // `slice` holds live linked children for `'id`.
        unsafe {
            list.set(crate::arena_slice::Slice::from_raw_parts(
                raw.as_ptr().cast(),
                raw.len(),
            ));
        }
    }

    /// Replace a [`PairedOptChildListCell<E, D>`] member of an AST
    /// [`Node<'id, N>`] with `'id`-lived `elements` and optional `designators`
    /// (verifying length coupling when `designators` is `Some`).
    #[inline(always)]
    pub fn set_ast_paired<N, E: 'id, D: 'id>(
        self,
        node: crate::node::Node<'id, N>,
        field: impl for<'h> FnOnce(&'h N) -> &'h crate::arena_slice::PairedOptChildListCell<E, D>,
        elements: crate::arena_slice::ArenaSlice<'id, crate::node::OptChild<E>>,
        designators: Option<crate::arena_slice::ArenaSlice<'id, D>>,
    ) {
        if let Some(d) = designators
            && d.len() < elements.len()
        {
            crate::node::index_out_of_bounds();
        }
        let holder = node.get();
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let raw_elems = elements.as_raw_slice();
        let desig_ptr = designators.map_or(ptr::null_mut(), |d| d.as_raw_slice().as_ptr());
        // SAFETY: `slot` lies physically inside the stationary `'id` AST node
        // `node`, both slices live for `'id`, and length coupling was verified.
        unsafe {
            let typed = crate::arena_slice::Slice::from_raw_parts(
                raw_elems.as_ptr().cast(),
                raw_elems.len(),
            );
            slot.set_pair(typed, desig_ptr);
        }
    }

    #[inline(always)]
    pub fn copy_erased_slice<T: EraseInArena<'id>>(
        self,
        source: &[T],
    ) -> Result<&'id [T::Stored], BadAlloc> {
        const {
            assert!(size_of::<T>() == size_of::<T::Stored>());
            assert!(align_of::<T>() == align_of::<T::Stored>());
            assert!(!needs_drop::<T::Stored>());
        }
        // SAFETY: arena is live and unborrowed across the copy; `source` is
        // valid for `source.len()` elements and disjoint from the fresh slab.
        let target = unsafe { (*self.arena.as_ptr()).copy_array(source.as_ptr(), source.len())? };
        // SAFETY: EraseInArena guarantees `T` and `T::Stored` have identical
        // representation; the fresh slice lives in this monotonic `'id` arena
        // and is returned only as a shared slice.
        Ok(unsafe { std::slice::from_raw_parts(target.cast::<T::Stored>(), source.len()) })
    }

    #[inline(always)]
    pub fn copy_terminated(self, text: &[u8]) -> Result<&'id [u8], BadAlloc> {
        self.as_arena_ref().copy_terminated(text)
    }

    /// Copies `text` plus a trailing NUL (exact C++ `Arena::copy_string`
    /// allocation) and returns the `text.len()` content bytes.
    #[inline(always)]
    pub fn copy_bytes_slice(self, text: &[u8]) -> Result<&'id [u8], BadAlloc> {
        let terminated = self.as_arena_ref().copy_terminated(text)?;
        let Some(bytes) = terminated.get(..text.len()) else {
            crate::node::index_out_of_bounds()
        };
        Ok(bytes)
    }

    /// Copy `text` plus a trailing NUL into this monotonic `'id` arena and wrap
    /// it in an `'id`-branded [`DraftVal<'id, HashedSpelling>`].
    #[inline(always)]
    pub fn copy_hashed_spelling(
        self,
        text: &[u8],
        hash: u32,
    ) -> Result<crate::node::DraftVal<'id, crate::arena_slots::HashedSpelling>, BadAlloc> {
        let len = crate::node::expect_u32_len(text.len());
        let copy = self.as_arena_ref().copy_terminated(text)?;
        // SAFETY: `copy` lives in this monotonic `'id` arena with a trailing NUL
        // at offset `len`; branding the result as `DraftVal<'id, HashedSpelling>`
        // prevents it from outliving `'id`.
        let spelling =
            unsafe { crate::arena_slots::HashedSpelling::from_raw(copy.as_ptr(), len, hash) };
        Ok(crate::node::DraftVal::new(spelling))
    }

    /// Allocate the entity record of kind `kind`, whose slot `exact` proves
    /// to be `R`, built from `parts` with that kind stamped in its base.
    /// Panics, before any request, on a kind outside `exact`. One request of
    /// `R`'s size and alignment.
    #[inline(always)]
    pub fn alloc_entity<R>(
        self,
        kind: crate::derived::KindTag<R::Family>,
        exact: crate::derived::ExactTagMatch<R::Family, R>,
        parts: R::Parts,
    ) -> Result<ArenaNode<'id, R>, BadAlloc>
    where
        R: crate::derived::EntityCompose + 'id,
    {
        const { assert!(!needs_drop::<R::Parts>(), "arena objects are not destroyed") };
        let record = crate::derived::compose_entity(kind, exact, parts);
        self.place_entity(record)
    }

    /// Allocate the entity record of variant `(KIND, VARIANT)`, built from
    /// `parts` with that tag stamped in its base. One request of `R`'s size
    /// and alignment.
    #[inline(always)]
    pub fn alloc_entity_variant<const KIND: u8, const VARIANT: u8, R>(
        self,
        parts: R::Parts,
    ) -> Result<ArenaNode<'id, R>, BadAlloc>
    where
        R: crate::derived::EntityCompose + 'id,
        R::Family: crate::derived::VariantSlot<KIND, VARIANT, Variant = R>,
        <R::Family as crate::derived::FamilySlot<KIND>>::Record: crate::derived::PrefixOf<R>,
    {
        const { assert!(!needs_drop::<R::Parts>(), "arena objects are not destroyed") };
        let record = crate::derived::compose_entity_variant::<KIND, VARIANT, R>(parts);
        self.place_entity(record)
    }

    /// Write a composed entity record into fresh storage of this arena. The
    /// record's only drop glue is the no-op of its sealing marker, which the
    /// callers establish by asserting that its parts have none.
    #[inline(always)]
    pub(super) fn place_entity<R: 'id>(self, record: R) -> Result<ArenaNode<'id, R>, BadAlloc> {
        let slot = self.allocate(size_of::<R>(), align_of::<R>())?.cast::<R>();
        // SAFETY: `slot` is fresh aligned storage for one `R` in this
        // monotonic `'id` arena, never rewound or reused, and the node keeps
        // the allocation's provenance over the whole record. The record is
        // never dropped, which skips only the marker's no-op.
        unsafe {
            slot.write(record);
            Ok(ArenaNode::from_ptr(slot))
        }
    }

    /// Allocate a bare family leaf [`LocatedBase`] in this monotonic `'id` arena.
    #[inline(always)]
    pub fn alloc_family_bare<F, const TAG: u8, Flags: 'id, Facts: 'id>(
        self,
        flags: Flags,
        location: u32,
        facts: Facts,
    ) -> Result<crate::node::FamilyDraft<'id, crate::node::LocatedBase<F, Flags, Facts>>, BadAlloc>
    where
        F: 'id + crate::node::FamilySlot<TAG, Record = crate::node::LocatedBase<F, Flags, Facts>>,
    {
        // SAFETY: `self.arena` is a live monotonic `'id` arena.
        unsafe {
            raw_alloc_family_bare::<F, TAG, Flags, Facts>(
                self.arena.as_ptr(),
                flags,
                location,
                facts,
            )
        }
    }

    /// Allocate a 1-level family [`AstRecord`] in this monotonic `'id` arena.
    #[inline(always)]
    pub fn alloc_family<F, const TAG: u8, Flags: 'id, Facts: 'id, Extra: 'id>(
        self,
        flags: Flags,
        location: u32,
        facts: Facts,
        extra: Extra,
    ) -> Result<RecordDraft<'id, F, Flags, Facts, Extra>, BadAlloc>
    where
        F: 'id
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstRecord<crate::node::LocatedBase<F, Flags, Facts>, Extra>,
            >,
    {
        // SAFETY: `self.arena` is a live monotonic `'id` arena.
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

    /// Allocate a 2-level family [`AstRecord<AstRecord<LocatedBase, E1>, E2>`] in this monotonic `'id` arena.
    #[inline(always)]
    pub fn alloc_family2<F, const TAG: u8, Flags: 'id, Facts: 'id, E1: 'id, E2: 'id>(
        self,
        flags: Flags,
        location: u32,
        facts: Facts,
        e1: E1,
        e2: E2,
    ) -> Result<NestedRecordDraft<'id, F, Flags, Facts, E1, E2>, BadAlloc>
    where
        F: 'id
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstRecord<
                    crate::node::AstRecord<crate::node::LocatedBase<F, Flags, Facts>, E1>,
                    E2,
                >,
            >,
    {
        // SAFETY: `self.arena` is a live monotonic `'id` arena.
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

    /// Allocate a standalone [`AstSubBase`] in this monotonic `'id` arena.
    #[inline(always)]
    pub fn alloc_sub_base<
        F,
        const TAG: u8,
        SubF,
        const SUB_TAG: u8,
        Flags: 'id,
        Facts: 'id,
        Lead: 'id,
        Tail: 'id,
    >(
        self,
        flags: Flags,
        location: u32,
        facts: Facts,
        lead: Lead,
        tail: Tail,
    ) -> Result<SubfamilyDraft<'id, F, Flags, Facts, SubF, Lead, Tail>, BadAlloc>
    where
        F: 'id
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
        SubF: 'id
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
        // SAFETY: `self.arena` is a live monotonic `'id` arena.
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

    /// Allocate a 1-level sub-family [`AstRecord<AstSubBase<...>, Extra>`] in this monotonic `'id` arena.
    #[inline(always)]
    pub fn alloc_sub_family<
        F,
        const TAG: u8,
        SubF,
        const SUB_TAG: u8,
        Flags: 'id,
        Facts: 'id,
        Lead: 'id,
        Tail: 'id,
        Extra: 'id,
    >(
        self,
        flags: Flags,
        location: u32,
        facts: Facts,
        lead: Lead,
        tail: Tail,
        extra: Extra,
    ) -> SubfamilyRecordAllocation<'id, F, Flags, Facts, SubF, Lead, Tail, Extra>
    where
        F: 'id
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
        SubF: 'id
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
        // SAFETY: `self.arena` is a live monotonic `'id` arena.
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

    /// Allocate a 2-level sub-family [`AstRecord<AstRecord<AstSubBase<...>, E1>, E2>`]
    /// (e.g. `WideBitIntLiteralExpr`) in this monotonic `'id` arena.
    #[inline(always)]
    pub fn alloc_sub_family2<
        F,
        const TAG: u8,
        SubF,
        const SUB_TAG: u8,
        Flags: 'id,
        Facts: 'id,
        Lead: 'id,
        Tail: 'id,
        E1: 'id,
        E2: 'id,
    >(
        self,
        flags: Flags,
        location: u32,
        facts: Facts,
        lead: Lead,
        tail: Tail,
        (e1, e2): (E1, E2),
    ) -> SubfamilyNestedAllocation<'id, F, Flags, Facts, SubF, Lead, Tail, E1, E2>
    where
        F: 'id
            + crate::node::FamilySlot<
                TAG,
                Record = crate::node::AstSubBase<
                    crate::node::LocatedBase<F, Flags, Facts>,
                    SubF,
                    Lead,
                    Tail,
                >,
            >,
        SubF: 'id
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
        // SAFETY: `self.arena` is a live monotonic `'id` arena.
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
    pub fn alloc_slice_fill<T: Copy>(
        self,
        count: usize,
        value: T,
    ) -> Result<&'id mut [T], BadAlloc> {
        self.as_arena_ref().alloc_slice_fill(count, value)
    }

    /// Allocate `count` zero-initialized `T` elements in this monotonic `'id`
    /// arena, returning an invariant [`ArenaCellSlice<'id, T>`].
    #[inline(always)]
    pub fn alloc_zeroed_cell_slice<T: crate::zeroed::Zeroed + 'id>(
        self,
        count: usize,
    ) -> Result<crate::arena_slice::ArenaCellSlice<'id, T>, BadAlloc> {
        const {
            assert!(!needs_drop::<T>());
        }
        let len = crate::node::expect_u32_len(count);
        if count == 0 {
            return Ok(crate::arena_slice::ArenaCellSlice::empty());
        }
        let Some(bytes) = size_of::<T>().checked_mul(count) else {
            crate::node::slice_len_overflow()
        };
        // SAFETY: arena is live and unborrowed across allocation; we initialize
        // all `count` slots with `T::ZEROED` before exposing the slice.
        let ptr = unsafe {
            (*self.arena.as_ptr())
                .allocate(bytes, align_of::<T>())?
                .cast::<T>()
        };
        for i in 0..count {
            // SAFETY: `i < count` lies within the fresh allocation.
            unsafe { ptr.add(i).write(T::ZEROED) };
        }
        // SAFETY: `ptr` addresses `count` initialized `T`s directly in `'id`.
        Ok(unsafe { crate::arena_slice::ArenaCellSlice::from_raw_parts(ptr, len) })
    }

    /// Prove at runtime that `target` physically lies inside this monotonic
    /// `'id` arena's slabs, returning an [`InArena<'id, T>`] handle that permits
    /// safe interior writes to `Cell`-backed links/slices without granting
    /// whole-record provenance (`downcast` / `extended_extra`).
    ///
    /// The target's type may have drop glue: nothing is created or destroyed
    /// here, and an entity record (`derived::EntityRecord`), which this must
    /// accept, has the no-op glue of its sealing marker.
    #[inline(always)]
    pub fn own_ref<T: 'id>(self, target: &'id T) -> InArena<'id, T> {
        const {
            assert!(size_of::<T>() > 0, "InArena requires non-ZST target");
        }
        let addr = ptr::from_ref(target).addr();
        let end = addr.wrapping_add(size_of::<T>());
        // SAFETY: `self.arena` is a live monotonic Arena for `'id` (and not
        // mutably borrowed during this call). Reading `head_` and `next_`
        // checks the active slab without creating references into payload bytes.
        let in_head = unsafe {
            let arena_ref = &*self.arena.as_ptr();
            let head = arena_ref.head_;
            !head.is_null()
                && end >= addr
                && addr >= head.add(1).addr()
                && end <= arena_ref.next_.addr()
        };
        if !in_head {
            self.own_ref_older_slabs(addr, end);
        }
        InArena {
            holder: target,
            _brand: PhantomData,
        }
    }

    #[inline(never)]
    #[cold]
    pub(super) fn own_ref_older_slabs(self, addr: usize, end: usize) {
        if end < addr {
            ref_outside_arena();
        }
        // SAFETY: `self.arena` is a live monotonic Arena for `'id` (and not
        // mutably borrowed during this call). Walking `(*head).next` reads only
        // each older slab's immutable `Block` header (`next`, `size`); it never
        // creates references into slab payload bytes.
        let found = unsafe {
            let arena_ref = &*self.arena.as_ptr();
            let head = arena_ref.head_;
            let mut block = if head.is_null() {
                ptr::null_mut()
            } else {
                (*head).next
            };
            let mut found = false;
            while !block.is_null() {
                let start = block.add(1).addr();
                let limit = block.addr().wrapping_add((*block).size);
                if addr >= start && end <= limit {
                    found = true;
                    break;
                }
                block = (*block).next;
            }
            found
        };
        if !found {
            ref_outside_arena();
        }
    }

    /// A whole-record handle for a plain reference into this arena: the
    /// address is re-derived from the slab that holds it, so the handle
    /// carries that slab's provenance rather than the `size_of::<T>()` bytes
    /// a `&T` lends. For the cold paths that hold only a reference where the
    /// C++ kept a pointer (`set_link_graph` then takes it). Panics, as
    /// [`Self::own_ref`] does, when `target` is not in this arena's slabs.
    ///
    /// The target's type may have drop glue, as for [`Self::own_ref`]:
    /// nothing is created or destroyed here, and an entity record
    /// (`derived::EntityRecord`), which this must accept, has the no-op glue
    /// of its sealing marker.
    #[inline(never)]
    pub fn graph_of<T: 'id>(self, target: &'id T) -> crate::derived::GraphRef<'id, T> {
        const {
            assert!(size_of::<T>() > 0, "GraphRef requires non-ZST target");
        }
        let addr = ptr::from_ref(target).addr();
        let end = addr.wrapping_add(size_of::<T>());
        if end < addr {
            ref_outside_arena();
        }
        // SAFETY: `self.arena` is a live monotonic Arena for `'id` (and not
        // mutably borrowed during this call). Walking the slab list reads only
        // each slab's immutable `Block` header (`next`, `size`) and the arena's
        // `head_`/`next_`; it never creates references into payload bytes.
        let slab = unsafe {
            let arena_ref = &*self.arena.as_ptr();
            let head = arena_ref.head_;
            let mut block = head;
            let mut limit = arena_ref.next_.addr();
            let mut found = ptr::null_mut::<Block>();
            while !block.is_null() {
                if addr >= block.add(1).addr() && end <= limit {
                    found = block;
                    break;
                }
                block = (*block).next;
                if !block.is_null() {
                    limit = block.addr().wrapping_add((*block).size);
                }
            }
            found
        };
        if slab.is_null() {
            ref_outside_arena();
        }
        // SAFETY: `slab` is the live `'id` slab allocation whose payload holds
        // `target`'s bytes, so `with_addr` gives a pointer to the same `T`
        // carrying the whole slab's provenance (a superset of the record's).
        // The `T` is live, shareable and unmoved for `'id` (it is `&'id T`).
        // Every read past `T` through the handle is gated by the record's own
        // proof: `Derived::matches` (a matching base is the first member of a
        // live `D`; for an entity record, its kind and variant, which only
        // this crate's entity allocators write) or an `ExtTag` equal to `EXT`,
        // which only the extended allocators write, at the head of an
        // extended allocation.
        unsafe { crate::derived::GraphRef::from_ptr(slab.cast::<u8>().with_addr(addr).cast::<T>()) }
    }

    /// Prove at runtime that `target` (which already carries whole-record
    /// provenance via [`GraphRef`]) physically lies inside this monotonic `'id`
    /// arena's slabs, returning an [`ArenaNode<'id, T>`].
    #[inline(always)]
    pub fn own_graph<T: 'id>(self, target: crate::derived::GraphRef<'id, T>) -> ArenaNode<'id, T> {
        let _ = self.own_ref(target.get());
        // SAFETY: `own_ref` certified that `target` lies inside this `'id`
        // monotonic arena, and `GraphRef<'id, T>` guarantees whole-record
        // provenance over the stationary allocation.
        unsafe { ArenaNode::from_ptr(target.as_ptr()) }
    }

    /// Allocate an [`ExtendedRecord<B, E>`] whose extra field is supplied as a
    /// `'id`-branded [`DraftVal<'id, E>`], returning `ArenaNode<'id, B>` with
    /// full extended-record provenance.
    #[inline(always)]
    pub fn alloc_extended_with_draft_extra<B: 'id, E: 'id, const EXT: u8>(
        self,
        make_base: impl FnOnce() -> B,
        tag: impl for<'h> FnOnce(&'h B) -> &'h ExtTag<B, E, EXT>,
        extra: crate::node::DraftVal<'id, E>,
    ) -> Result<ArenaNode<'id, B>, BadAlloc> {
        const {
            assert!(!needs_drop::<B>() && !needs_drop::<E>());
            assert!(std::mem::offset_of!(ExtendedRecord<B, E>, base) == 0);
        }
        let storage = self.as_arena_ref().allocate(
            size_of::<ExtendedRecord<B, E>>(),
            align_of::<ExtendedRecord<B, E>>(),
        )?;
        let ptr = storage.cast::<ExtendedRecord<B, E>>();
        // SAFETY: `ptr` is unique aligned storage for `ExtendedRecord<B, E>`
        // inside this `'id` arena; `DraftVal<'id, E>` is `#[repr(transparent)]`
        // over `E`, and publishing `ptr.cast::<B>()` preserves full
        // `ExtendedRecord<B, E>` provenance.
        unsafe {
            ptr::addr_of_mut!((*ptr).extra)
                .cast::<crate::node::DraftVal<'id, E>>()
                .write(extra);
            ptr::addr_of_mut!((*ptr).base).write(make_base());
            seal_ext_tag(ptr.cast::<B>(), tag);
            Ok(ArenaNode::from_ptr(ptr.cast::<B>()))
        }
    }

    /// Allocate a [`DraftVal<'id, T>`] into this monotonic `'id` arena,
    /// returning a stationary [`ArenaNode<'id, T>`].
    #[inline(always)]
    pub fn alloc_draft<T: 'id>(
        self,
        val: crate::node::DraftVal<'id, T>,
    ) -> Result<ArenaNode<'id, T>, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let storage = self
            .as_arena_ref()
            .allocate(size_of::<T>(), align_of::<T>())?;
        let ptr = storage.cast::<crate::node::DraftVal<'id, T>>();
        // SAFETY: `ptr` is unique aligned storage for `T` inside this `'id`
        // arena, and `DraftVal<'id, T>` is `#[repr(transparent)]` over `T`.
        unsafe {
            ptr.write(val);
            Ok(ArenaNode::from_ptr(ptr.cast::<T>()))
        }
    }

    /// Allocate an [`ExtendedRecord<B, E>`] in this monotonic `'id` arena from
    /// [`DraftVal`]s, writing `extra` first and `make_base()` at offset 0, then
    /// marking its projected tag `EXT`, so both [`ArenaNode::extended_extra`] and
    /// [`crate::derived::GraphRef::extended_extra`] recover `&'id E`.
    #[inline(always)]
    pub fn alloc_extended_draft<B: 'id, E: 'id, const EXT: u8>(
        self,
        make_base: impl FnOnce() -> crate::node::DraftVal<'id, B>,
        tag: impl for<'h> FnOnce(&'h B) -> &'h ExtTag<B, E, EXT>,
        extra: crate::node::DraftVal<'id, E>,
    ) -> Result<ArenaNode<'id, B>, BadAlloc> {
        const {
            assert!(!needs_drop::<B>() && !needs_drop::<E>());
            assert!(std::mem::offset_of!(ExtendedRecord<B, E>, base) == 0);
        }
        let storage = self.as_arena_ref().allocate(
            size_of::<ExtendedRecord<B, E>>(),
            align_of::<ExtendedRecord<B, E>>(),
        )?;
        let ptr = storage.cast::<ExtendedRecord<B, E>>();
        // SAFETY: `ptr` is unique aligned storage for `ExtendedRecord<B, E>`
        // inside this `'id` arena; `DraftVal` is `#[repr(transparent)]` over
        // its inner type, and publishing `ptr.cast::<B>()` preserves full
        // `ExtendedRecord<B, E>` provenance.
        unsafe {
            ptr::addr_of_mut!((*ptr).extra)
                .cast::<crate::node::DraftVal<'id, E>>()
                .write(extra);
            ptr::addr_of_mut!((*ptr).base)
                .cast::<crate::node::DraftVal<'id, B>>()
                .write(make_base());
            seal_ext_tag(ptr.cast::<B>(), tag);
            Ok(ArenaNode::from_ptr(ptr.cast::<B>()))
        }
    }

    /// Allocate `count` zero-initialized [`DraftVal<'id, T>`] slots in this
    /// monotonic `'id` arena (reserving 1 slot when `count == 0`, matching C++
    /// `Arena::allocate_array`), returning a mutable [`DraftSlice<'id, T>`].
    #[inline(always)]
    pub fn alloc_zeroed_draft_slice<T: crate::zeroed::Zeroed + 'id>(
        self,
        count: usize,
    ) -> Result<DraftSlice<'id, T>, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let len = crate::node::expect_u32_len(count);
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        let storage = self.as_arena_ref().allocate(size, align_of::<T>())?;
        let raw = storage.cast::<crate::node::DraftVal<'id, T>>();
        for i in 0..actual {
            // SAFETY: `i < actual` lies within fresh aligned `'id` storage.
            unsafe { raw.add(i).write(crate::node::DraftVal::zeroed()) };
        }
        Ok(DraftSlice {
            data: raw,
            len,
            _scope: PhantomData,
        })
    }

    /// Allocate `count` [`DraftVal<'id, T>`] slots in this monotonic `'id`
    /// arena (reserving 1 slot when `count == 0`, matching C++
    /// `Arena::allocate_array`), populating index `i` with `element(i)`.
    #[inline(always)]
    pub fn alloc_draft_slice_with<T: 'id>(
        self,
        count: usize,
        mut element: impl FnMut(usize) -> crate::node::DraftVal<'id, T>,
    ) -> Result<DraftSlice<'id, T>, BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let len = crate::node::expect_u32_len(count);
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        let storage = self.as_arena_ref().allocate(size, align_of::<T>())?;
        let raw = storage.cast::<crate::node::DraftVal<'id, T>>();
        for i in 0..count {
            let val = element(i);
            // SAFETY: `i < count <= actual` lies within fresh aligned `'id` storage.
            unsafe { raw.add(i).write(val) };
        }
        Ok(DraftSlice {
            data: raw,
            len,
            _scope: PhantomData,
        })
    }

    /// Fallible twin of [`Self::alloc_draft_slice_with`].
    #[inline(always)]
    pub fn try_alloc_draft_slice_with<T: 'id, E: From<BadAlloc>>(
        self,
        count: usize,
        mut element: impl FnMut(usize) -> Result<crate::node::DraftVal<'id, T>, E>,
    ) -> Result<DraftSlice<'id, T>, E> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let len = crate::node::expect_u32_len(count);
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>()
            .checked_mul(actual)
            .ok_or_else(|| E::from(BadAlloc))?;
        let storage = self
            .as_arena_ref()
            .allocate(size, align_of::<T>())
            .map_err(E::from)?;
        let raw = storage.cast::<crate::node::DraftVal<'id, T>>();
        for i in 0..count {
            let val = element(i)?;
            // SAFETY: `i < count <= actual` lies within fresh aligned `'id` storage.
            unsafe { raw.add(i).write(val) };
        }
        Ok(DraftSlice {
            data: raw,
            len,
            _scope: PhantomData,
        })
    }

    /// The drafts `src` hold, published as one array in `Arena::copy_records`'s
    /// request (`max(1, src.len())` elements), copied member by member
    /// ([`DraftCopy`](crate::node::DraftCopy)).
    ///
    /// Takes the drafts by unique reference: a draft reached by shared
    /// reference vouches for its links only for that borrow (see
    /// [`DraftCopy`](crate::node::DraftCopy)).
    #[inline(always)]
    pub fn copy_drafts<T: crate::node::DraftCopy + 'id>(
        self,
        src: &mut [crate::node::DraftVal<'id, T>],
    ) -> Result<&'id [T], BadAlloc> {
        // SAFETY: arena is live and unborrowed across the allocation.
        let dst = unsafe { (*self.arena.as_ptr()).allocate_records::<T>(src.len())? };
        // SAFETY: `dst` is fresh storage for at least `src.len()` elements.
        unsafe { write_draft_copies(dst, src.iter().map(|draft| &**draft)) };
        // SAFETY: `dst` holds `src.len()` initialized `'id` elements in this monotonic arena.
        Ok(unsafe { std::slice::from_raw_parts(dst, src.len()) })
    }

    /// [`copy_drafts`](Self::copy_drafts) for drafts of link members: the same
    /// request and a byte copy, which [`CopyLink`](crate::node::CopyLink) allows.
    ///
    /// Takes the drafts by unique reference: a draft reached by shared
    /// reference vouches for its links only for that borrow (see
    /// [`DraftCopy`](crate::node::DraftCopy)).
    #[inline(always)]
    pub fn copy_link_drafts<M: crate::node::CopyLink + 'id>(
        self,
        src: &mut [crate::node::DraftVal<'id, M>],
    ) -> Result<&'id [M], BadAlloc> {
        const { assert!(!needs_drop::<M>(), "arena objects are not destroyed") };
        // SAFETY: arena is live and unborrowed across `copy_records`; `DraftVal<'id, M>`
        // is `#[repr(transparent)]` over `M`, disjoint from fresh storage, and a
        // byte copy of a link member is a valid member of the same scope (`CopyLink`).
        let dst =
            unsafe { (*self.arena.as_ptr()).copy_records(src.as_ptr().cast::<M>(), src.len())? };
        // SAFETY: `dst` holds `src.len()` initialized `'id` elements in this monotonic arena.
        Ok(unsafe { std::slice::from_raw_parts(dst, src.len()) })
    }

    /// Allocate `words.len() + 1` `u64` words in this monotonic `'id` arena,
    /// writing `words.len() as u64` at `[0]` and copying `words` to `[1..]`
    /// (exact C++ `kept_key` / `TemplateParameterEntity::key` layout).
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn alloc_u64_prefixed(self, words: &[u64]) -> Result<U64Prefixed<'id>, BadAlloc> {
        let len = u32::try_from(words.len()).map_err(|_| BadAlloc)?;
        let count = (len as usize).checked_add(1).ok_or(BadAlloc)?;
        let bytes = count.checked_mul(size_of::<u64>()).ok_or(BadAlloc)?;
        let ptr = self
            .as_arena_ref()
            .allocate(bytes, align_of::<u64>())?
            .cast::<u64>();
        // SAFETY: `ptr` addresses `count` fresh aligned `u64` slots in this
        // monotonic `'id` arena, disjoint from `words`; we initialize the count
        // word and all `words.len()` payload words before publishing.
        unsafe {
            ptr.write(u64::from(len));
            if !words.is_empty() {
                ptr::copy_nonoverlapping(words.as_ptr(), ptr.add(1), words.len());
            }
            Ok(U64Prefixed::from_ptr(ptr))
        }
    }

    /// Copy a slice of stationary [`ArenaNode<'id, T>`] handles into this
    /// monotonic `'id` arena as `&'id [&'id T]` (exact `Arena::copy_array`
    /// allocation, reserving 1 slot when empty).
    #[inline(always)]
    pub fn copy_node_ref_slice<T: 'id>(
        self,
        nodes: &[ArenaNode<'id, T>],
    ) -> Result<&'id [&'id T], BadAlloc> {
        self.copy_slice(arena_nodes_as_refs(nodes))
    }

    /// Allocate `count` zero-initialized `T` elements in this monotonic `'id`
    /// arena, always reserving `max(1, count)` elements to match C++
    /// `Arena::allocate_array`, returning an invariant [`ArenaCellSlice<'id, T>`]
    /// whose `as_ptr()` is non-null even when `count == 0`.
    #[inline(always)]
    pub fn alloc_zeroed_cell_array<T: crate::zeroed::Zeroed + 'id>(
        self,
        count: usize,
    ) -> Result<crate::arena_slice::ArenaCellSlice<'id, T>, BadAlloc> {
        const {
            assert!(!needs_drop::<T>(), "arena objects are not destroyed");
        }
        let len = u32::try_from(count).map_err(|_| BadAlloc)?;
        let actual = if count == 0 { 1 } else { count };
        let bytes = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        // SAFETY: arena is live and unborrowed across allocation; we initialize
        // all `actual` slots with `T::ZEROED` before exposing the slice.
        let ptr = unsafe {
            (*self.arena.as_ptr())
                .allocate(bytes, align_of::<T>())?
                .cast::<T>()
        };
        for i in 0..actual {
            // SAFETY: `i < actual` lies within the fresh allocation.
            unsafe { ptr.add(i).write(T::ZEROED) };
        }
        // SAFETY: `ptr` addresses `actual >= len` initialized `T`s directly in `'id`.
        Ok(unsafe { crate::arena_slice::ArenaCellSlice::from_raw_parts(ptr, len) })
    }

    /// Allocate `count` elements in this monotonic `'id` arena (reserving
    /// `max(1, count)` slots BEFORE invoking `element`, matching C++
    /// `Arena::allocate_array` + fill loop), returning `&'id [T]` whose
    /// `as_ptr()` is the allocated non-null arena address even when `count == 0`.
    #[inline(always)]
    pub fn alloc_slice_with<T: 'id>(
        self,
        count: usize,
        mut element: impl FnMut(usize) -> T,
    ) -> Result<&'id [T], BadAlloc> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>().checked_mul(actual).ok_or(BadAlloc)?;
        let raw = self
            .as_arena_ref()
            .allocate(size, align_of::<T>())?
            .cast::<T>();
        for i in 0..count {
            let value = element(i);
            // SAFETY: `i < count <= actual` lies within fresh aligned `'id` storage.
            unsafe { raw.add(i).write(value) };
        }
        // SAFETY: all `count` slots are initialized in this monotonic `'id`
        // arena and `raw` is non-null and aligned for `T` even when `count == 0`.
        Ok(unsafe { std::slice::from_raw_parts(raw, count) })
    }

    /// Fallible twin of [`Self::alloc_slice_with`].
    #[inline(always)]
    pub fn try_alloc_slice_with<T: 'id, E: From<BadAlloc>>(
        self,
        count: usize,
        mut element: impl FnMut(usize) -> Result<T, E>,
    ) -> Result<&'id [T], E> {
        const { assert!(!needs_drop::<T>(), "arena objects are not destroyed") };
        let actual = if count == 0 { 1 } else { count };
        let size = size_of::<T>()
            .checked_mul(actual)
            .ok_or_else(|| E::from(BadAlloc))?;
        let raw = self
            .as_arena_ref()
            .allocate(size, align_of::<T>())
            .map_err(E::from)?
            .cast::<T>();
        for i in 0..count {
            let value = element(i)?;
            // SAFETY: `i < count <= actual` lies within fresh aligned `'id` storage.
            unsafe { raw.add(i).write(value) };
        }
        // SAFETY: all `count` slots are initialized in this monotonic `'id`
        // arena and `raw` is non-null and aligned for `T` even when `count == 0`.
        Ok(unsafe { std::slice::from_raw_parts(raw, count) })
    }
}
