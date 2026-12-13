use super::*;

impl<'out, T> DraftVal<'out, T> {
    #[inline(always)]
    pub const fn zeroed() -> Self
    where
        T: Zeroed,
    {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "draft records cannot have Drop"
            )
        };
        Self {
            val: T::ZEROED,
            _scope: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn new(val: T) -> Self {
        const {
            assert!(
                !std::mem::needs_drop::<T>(),
                "draft records cannot have Drop"
            )
        };
        Self {
            val,
            _scope: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn from_copy(val: T) -> Self
    where
        T: Copy,
    {
        Self {
            val,
            _scope: PhantomData,
        }
    }

    /// Copy a live `'src` (`'src: 'out`) record into a `'out` draft, member by
    /// member ([`DraftCopy`]).
    #[inline(always)]
    pub fn copy_of<'src: 'out>(src: &'src T) -> Self
    where
        T: DraftCopy,
    {
        Self {
            val: draft_copy_value(src),
            _scope: PhantomData,
        }
    }

    #[inline(always)]
    pub fn copy_of_node<'src: 'out>(src: Node<'src, T>) -> Self
    where
        T: DraftCopy,
    {
        Self::copy_of(src.get())
    }

    #[inline(always)]
    pub fn copy_of_ref_node<'src: 'out>(src: RefNode<'src, T>) -> Self
    where
        T: DraftCopy,
    {
        Self::copy_of(src.get())
    }

    /// Copy this `'out` draft into an independent `'out` draft, member by member.
    ///
    /// Takes the draft by unique reference: a draft reached by shared
    /// reference may be one nested in a record whose copy wrote links of a
    /// shorter scope into it (see [`DraftCopy`]), so only its owner can vouch
    /// for `'out`.
    ///
    /// ```compile_fail,E0596
    /// use urc_memory::node::{DraftCopy, DraftVal, LinkCopy, OptRef};
    /// struct Holder { link: OptRef<u64> }
    /// impl DraftCopy for Holder {
    ///     fn copy_plain(_: &Self) -> Self { Holder { link: OptRef::null() } }
    ///     fn copy_links(links: &mut LinkCopy<'_, Self>) { links.link(|h| &h.link); }
    /// }
    /// struct Outer { inner: DraftVal<'static, Holder> }
    /// let outer = DraftVal::new(Outer { inner: DraftVal::new(Holder { link: OptRef::null() }) });
    /// let _escaped: DraftVal<'static, Holder> = outer.inner.draft_copy();
    /// ```
    #[inline(always)]
    pub fn draft_copy(&mut self) -> Self
    where
        T: DraftCopy,
    {
        Self {
            val: draft_copy_value(&self.val),
            _scope: PhantomData,
        }
    }

    /// Writes the record's kind and location members (C++ `make(kind,
    /// location)`).
    #[inline(always)]
    pub fn set_head(&mut self, kind: T::Kind, location: u32)
    where
        T: NodeHead,
    {
        let raw = std::ptr::from_mut(&mut self.val).cast::<u8>();
        // SAFETY: NodeHead's contract: every T holds a T::Kind member at
        // KIND and a u32 member at LOCATION, aligned and disjoint; the
        // record is borrowed exclusively. Neither member is a link.
        unsafe {
            raw.add(T::KIND).cast::<T::Kind>().write(kind);
            raw.add(T::LOCATION).cast::<u32>().write(location);
        }
    }

    /// The record itself, for a crate container that keeps the brand
    /// (`stage::StageList`).
    #[inline(always)]
    pub(crate) fn into_inner(self) -> T {
        self.val
    }

    /// Borrow this draft as `&T`.
    #[inline(always)]
    pub const fn as_ref(&self) -> &T {
        &self.val
    }

    /// Borrow this draft as a read-only [`DraftView<'out, T>`] whose getters
    /// project `'out`-lived targets even through shorter local borrows.
    ///
    /// Takes the draft by unique reference, as [`draft_copy`](Self::draft_copy)
    /// does: a nested draft reached by shared reference lends its links for
    /// that borrow only ([`as_ref`](Self::as_ref)).
    ///
    /// ```compile_fail,E0596
    /// use urc_memory::node::{DraftVal, OptRef};
    /// struct Holder { link: OptRef<u64> }
    /// struct Outer { inner: DraftVal<'static, Holder> }
    /// let outer = DraftVal::new(Outer { inner: DraftVal::new(Holder { link: OptRef::null() }) });
    /// let _view = outer.inner.as_view();
    /// ```
    #[inline(always)]
    pub const fn as_view(&mut self) -> &DraftView<'out, T> {
        // SAFETY: `DraftView<'out, T>` is `#[repr(transparent)]` over `T`, and
        // every link/slice inside `DraftVal<'out, T>` outlives `'out`.
        unsafe { &*std::ptr::from_ref(&self.val).cast::<DraftView<'out, T>>() }
    }

    /// Borrow this draft as a non-polymorphic [`RefNode<'_, T>`].
    #[inline(always)]
    pub fn as_ref_node(&self) -> RefNode<'_, T> {
        RefNode::from_ref(&self.val)
    }

    #[inline(always)]
    pub fn set<F: Copy>(&mut self, field: impl for<'h> FnOnce(&'h T) -> &'h F, value: F) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `ptr` comes from unique `&mut self.val`; short shared reborrow
        // ends before writing through `ptr`. `F: Copy` cannot hold lifetime-erased
        // `!Copy` links.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>().add(offset).cast::<F>().write(value);
        }
    }

    /// Project a mutable [`DraftVal`] view of an embedded sub-record (`base_`,
    /// `body`, `condition`, `specifier`, etc.) with the same invariant scope `'out`.
    ///
    /// `Sub: Unpin` keeps entity records out: an entity base or record (and
    /// any array, tuple or wrapper holding one) is `!Unpin`, and a mutable
    /// borrow of one would let a caller swap the bases, and so the kind tags,
    /// of two records of different types (`derived`, "family records").
    #[inline(always)]
    pub fn sub_mut<Sub: Unpin>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h Sub,
    ) -> &mut DraftVal<'out, Sub> {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `offset` lies inside unique `&mut self.val`, and `DraftVal<'out, Sub>`
        // is `#[repr(transparent)]` over `Sub` with the same invariant scope `'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            &mut *ptr.cast::<u8>().add(offset).cast::<DraftVal<'out, Sub>>()
        }
    }

    #[inline(always)]
    pub fn set_child<'t: 'out, C>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptChild<C>,
        target: Option<Node<'t, C>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null_mut(), Node::as_ptr);
        // SAFETY: `target` is null or a linked `C` outliving `'t: 'out`; the
        // field sits inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<OptChild<C>>()
                .write(OptChild::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_opt_child<'t: 'out, C>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptChild<C>,
        target: Option<Node<'t, C>>,
    ) {
        self.set_child(field, target);
    }

    #[inline(always)]
    pub fn set_child_req<'t: 'out, C>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h Child<C>,
        target: Node<'t, C>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.as_ptr();
        // SAFETY: `target` is a non-null linked `C` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<Child<C>>()
                .write(Child::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_link_node<'t: 'out, C, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<C, K>,
        target: Option<Node<'t, C>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null_mut(), Node::as_ptr);
        // SAFETY: `target` is null or a linked `C` outliving `'t: 'out`; `field`
        // lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::Link<C, K>>()
                .write(crate::arena_link::Link::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_link_ref<'t: 'out, U, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<&'t U>,
    ) where
        K: crate::arena_link::reach::NarrowSlot<U>,
    {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null(), std::ptr::from_ref);
        // SAFETY: `target` is null or a live shareable `&'t U` outliving `'t: 'out`;
        // `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::Link<U, K>>()
                .write(crate::arena_link::Link::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_link_graph<'t: 'out, U, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<crate::derived::GraphRef<'t, U>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null_mut(), crate::derived::GraphRef::as_ptr);
        // SAFETY: `target` is null or a whole-record `GraphRef<'t, U>` outliving `'t: 'out`;
        // `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::Link<U, K>>()
                .write(crate::arena_link::Link::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_link_arena<'t: 'out, U: 't, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<crate::arena_h::ArenaNode<'t, U>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null_mut(), crate::arena_h::ArenaNode::as_ptr);
        // SAFETY: `target` is null or a stationary `ArenaNode<'t, U>` outliving `'t: 'out`;
        // `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::Link<U, K>>()
                .write(crate::arena_link::Link::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_link_ref_node<'t: 'out, U, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<RefNode<'t, U>>,
    ) where
        K: crate::arena_link::reach::NarrowSlot<U>,
    {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null_mut(), RefNode::as_ptr);
        // SAFETY: `target` is null or a live immutable `RefNode<'t, U>` outliving `'t: 'out`;
        // `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::Link<U, K>>()
                .write(crate::arena_link::Link::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_u64_prefixed<'t: 'out>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::LengthPrefixedU64Link,
        value: Option<crate::arena_h::U64Prefixed<'t>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = value.map_or(std::ptr::null(), crate::arena_h::U64Prefixed::as_ptr);
        // SAFETY: `value` is null or a live immutable length-prefixed `u64` array
        // living for `'t: 'out`; `field` lies physically inside this `'out` draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::LengthPrefixedU64Link>();
            slot.set_raw(target_ptr);
        }
    }

    #[inline(always)]
    pub fn set_typed_key_prefixed<'t: 'out, P0, P1, P2>(
        &mut self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::typed_key::LengthPrefixedTypedKeyLink<P0, P1, P2>,
        value: Option<crate::typed_key::TypedKeyPrefixed<'t, P0, P1, P2>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = value.map_or(std::ptr::null(), crate::typed_key::TypedKeyPrefixed::as_ptr);
        // SAFETY: `value` is null or a live immutable `TypedKeyPrefixed`
        // allocation living for `'t: 'out`; `field` lies physically inside this
        // `'out` draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::typed_key::LengthPrefixedTypedKeyLink<P0, P1, P2>>();
            slot.set_raw(target_ptr);
        }
    }

    #[inline(always)]
    pub fn copy_typed_key_prefixed<'t: 'out, S, P0, P1, P2>(
        &mut self,
        dst_field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::typed_key::LengthPrefixedTypedKeyLink<P0, P1, P2>,
        src: &'t S,
        src_field: impl for<'h> FnOnce(
            &'h S,
        )
            -> &'h crate::typed_key::LengthPrefixedTypedKeyLink<P0, P1, P2>,
    ) {
        let src_slot = src_field(src);
        crate::arena_h::check_field_in_holder(src, src_slot);
        let target_ptr = src_slot.as_ptr();
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `src_slot` lies physically inside `&'t S` (`'t: 'out`), so
        // `target_ptr` is null or a live immutable `TypedKeyPrefixed` allocation
        // living for at least `'out`; `dst_field` lies physically inside this
        // `'out` draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, dst_field);
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::typed_key::LengthPrefixedTypedKeyLink<P0, P1, P2>>();
            slot.set_raw(target_ptr);
        }
    }

    #[inline(always)]
    pub fn set_value_link_ref<'t: 'out, U, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::ValueLink<U, K>,
        target: Option<&'t U>,
    ) where
        K: crate::arena_link::reach::NarrowSlot<U>,
    {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null(), std::ptr::from_ref);
        // SAFETY: `target` is null or a live shareable `&'t U` outliving `'t: 'out`;
        // `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::ValueLink<U, K>>()
                .write(crate::arena_link::ValueLink::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_value_link_graph<'t: 'out, U, K>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::ValueLink<U, K>,
        target: Option<crate::derived::GraphRef<'t, U>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null(), |g| g.as_ptr().cast_const());
        // SAFETY: `target` is null or a whole-record `GraphRef<'t, U>` outliving `'t: 'out`;
        // `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::ValueLink<U, K>>()
                .write(crate::arena_link::ValueLink::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_same_link<U: 'out>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::SameArenaLink<U>,
        target: Option<crate::arena_h::ArenaNode<'out, U>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null_mut(), crate::arena_h::ArenaNode::as_ptr);
        // SAFETY: `target` is null or a node of brand `'out`, so it stays live
        // and in place until `'out` ends, which is all a reader of the link
        // relies on; `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::SameArenaLink<U>>();
            slot.set(target_ptr);
        }
    }

    #[inline(always)]
    pub fn set_cstr_link<'t: 'out>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::CStrLink,
        target: Option<crate::byte_string::BorrowedCStr<'t>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null(), crate::byte_string::BorrowedCStr::as_ptr);
        // SAFETY: `target` is null or a live NUL-terminated C string living for
        // `'t: 'out`; `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::CStrLink>();
            slot.set(target_ptr);
        }
    }

    /// Links a counted-byte record (a C string literal's value), or none.
    #[inline(always)]
    pub fn set_counted_bytes<'t: 'out, A, B>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::CountedByteLink<A, B>,
        value: Option<crate::arena_slice::CountedBytes<'t, A, B>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let record = value.map_or(std::ptr::null(), crate::arena_slice::CountedBytes::as_ptr);
        // SAFETY: `record` is null or a counted-byte record readable and never
        // written for `'t: 'out`, with provenance over the whole record
        // (MonotonicArena::copy_counted_bytes), the CountedByteLink::from_raw
        // contract for this `'out` record; `field` lies physically inside this
        // `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::CountedByteLink<A, B>>()
                .write(crate::arena_slice::CountedByteLink::from_raw(record));
        }
    }

    #[inline(always)]
    pub fn set_identity_link<'t: 'out, U>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::IdentityLink<U>,
        target: Option<&'t U>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null(), std::ptr::from_ref);
        // SAFETY: `target` is null or a live shareable `&'t U` outliving `'t: 'out`;
        // `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_link::IdentityLink<U>>();
            slot.set(target_ptr);
        }
    }

    #[inline(always)]
    pub fn set_ref_slice<'t: 'out, U, Aux, Extra, Extra2>(
        &mut self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>,
        slice: &'t [&'t U],
    ) {
        if slice.len() >= crate::arena_slice::PACKED_REF_EXTRA2_TAG as usize {
            slice_len_overflow();
        }
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `slice` and all its `&'t U` elements live for `'t: 'out`,
        // `slice.len() < PACKED_REF_EXTRA2_TAG`, and `field` lies physically
        // inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>>();
            slot.set_raw_slice(slice.as_ptr().cast::<*const U>(), slice.len() as u32);
        }
    }

    #[inline(always)]
    pub fn set_ref_extra<'t: 'out, U, Aux, Extra, Extra2>(
        &mut self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>,
        extra: &'t Extra,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `extra` lives for `'t: 'out` and `field` lies physically
        // inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>>();
            slot.set_raw_extra(std::ptr::from_ref(extra));
        }
    }

    #[inline(always)]
    pub fn set_ref_extra2_node<'t: 'out, U, Aux, Extra, Extra2>(
        &mut self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>,
        target: Node<'t, Extra2>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.as_ptr();
        // SAFETY: `target` is a non-null linked `Extra2` node (retaining full
        // whole-record provenance) outliving `'t: 'out`, and `field` lies
        // physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>>();
            slot.set_raw_extra2(target_ptr);
        }
    }

    #[inline(always)]
    pub fn set_either_slice<'t: 'out, A, B>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::EitherSlice<A, B>,
        slice: crate::arena_slice::EitherSliceDraft<'t, A, B>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let (data, len, tag) = slice.into_raw_parts();
        // SAFETY: `slice`'s target outlives `'t: 'out`; `field` lies physically
        // inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::EitherSlice<A, B>>()
                .write(crate::arena_slice::EitherSlice::from_raw(data, len, tag));
        }
    }

    #[inline(always)]
    pub fn set_packed_cell_slice<U: 'out, Aux>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::PackedCellSlice<U, Aux>,
        slice: crate::arena_slice::ArenaCellSlice<'out, U>,
    ) {
        let slot = project_view_field(&self.val, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded draft and
        // `slice` is of brand `'out`, so its elements stay live and in place
        // until `'out` ends.
        unsafe { slot.set_raw(slice.as_ptr(), slice.len()) };
    }

    #[inline(always)]
    pub fn set_ref<'t: 'out, R>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRef<R>,
        target: Option<RefNode<'t, R>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null_mut(), RefNode::as_ptr);
        // SAFETY: `target` is null or a live immutable `R` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<OptRef<R>>()
                .write(OptRef::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_opt_ref<'t: 'out, R>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRef<R>,
        target: Option<RefNode<'t, R>>,
    ) {
        self.set_ref(field, target);
    }

    /// [`DraftVal::set_ref`] for an [`OptRefCell`] member.
    #[inline(always)]
    pub fn set_ref_cell<'t: 'out, R>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRefCell<R>,
        target: Option<RefNode<'t, R>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null_mut(), RefNode::as_ptr);
        // SAFETY: `target` is null or a live immutable `R` outliving `'t: 'out`;
        // `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<OptRefCell<R>>()
                .write(OptRefCell::new(target_ptr));
        }
    }

    /// [`DraftVal::set_child`] for an [`OptChildCell`] member.
    #[inline(always)]
    pub fn set_child_cell<'t: 'out, C>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptChildCell<C>,
        target: Option<Node<'t, C>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null_mut(), Node::as_ptr);
        // SAFETY: `target` is null or a linked `C` outliving `'t: 'out`;
        // `field` lies physically inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<OptChildCell<C>>()
                .write(OptChildCell::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_ident<'t: 'out, I>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptIdent<I>,
        target: Option<&'t I>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let target_ptr = target.map_or(std::ptr::null(), std::ptr::from_ref);
        // SAFETY: `target` is null or a live immutable `I` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<OptIdent<I>>()
                .write(OptIdent::new(target_ptr));
        }
    }

    #[inline(always)]
    pub fn set_spelling<'t: 'out>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h SpellingLink,
        bytes: &'t [u8],
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let len = expect_u32_len(bytes.len());
        let text = if len == 0 {
            std::ptr::null()
        } else {
            bytes.as_ptr()
        };
        // SAFETY: `bytes` outlives `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<SpellingLink>()
                .write(SpellingLink::from_raw(text, len));
        }
    }

    #[inline(always)]
    pub fn set_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ListLink<E>,
        slice: crate::arena_slice::ArenaSlice<'t, E>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `slice` lives in `'t: 'out` storage with initialized elements.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::ListLink<E>>()
                .write(crate::arena_slice::ListLink::new(slice.as_raw_slice()));
        }
    }

    /// [`DraftVal::set_list`] for a [`ListLinkCell`](crate::arena_slice::ListLinkCell)
    /// member (its value before the record is published).
    #[inline(always)]
    pub fn set_list_cell<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ListLinkCell<E>,
        slice: crate::arena_slice::ArenaSlice<'t, E>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `slice` lives in `'t: 'out` storage with initialized
        // elements, so it meets ListLinkCell::new's contract for this
        // `'out`-branded draft (no earlier array is replaced: the member is
        // written whole); `field` lies physically inside the draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::ListLinkCell<E>>()
                .write(crate::arena_slice::ListLinkCell::new(slice.as_raw_slice()));
        }
    }

    #[inline(always)]
    pub fn set_list_slice<'t: 'out, U>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ListLink<U>,
        target: &'t [U],
    ) {
        self.set_list(field, crate::arena_slice::ArenaSlice::from_slice(target));
    }

    #[inline(always)]
    pub fn set_opt_child_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::OptChildList<E>,
        slice: crate::arena_slice::ArenaSlice<'t, OptChild<E>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let raw = slice.as_raw_slice();
        // SAFETY: `OptChild<E>` is `#[repr(transparent)]` over `*mut E`, and
        // `slice` holds live `'t: 'out` linked children.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let typed = crate::arena_slice::Slice::from_raw_parts(raw.as_ptr().cast(), raw.len());
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::OptChildList<E>>()
                .write(crate::arena_slice::OptChildList::new(typed));
        }
    }

    #[inline(always)]
    pub fn set_opt_child_nodes<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::OptChildList<E>,
        target: &'t [Option<Node<'t, E>>],
    ) {
        self.set_opt_child_list(
            field,
            crate::arena_slice::ArenaSlice::from_opt_nodes(target),
        );
    }

    #[inline(always)]
    pub fn set_opt_child_list_cell<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::OptChildListCell<E>,
        slice: crate::arena_slice::ArenaSlice<'t, OptChild<E>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let raw = slice.as_raw_slice();
        // SAFETY: `OptChild<E>` is `#[repr(transparent)]` over `*mut E`, and
        // `slice` holds live `'t: 'out` linked children.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let typed = crate::arena_slice::Slice::from_raw_parts(raw.as_ptr().cast(), raw.len());
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::OptChildListCell<E>>()
                .write(crate::arena_slice::OptChildListCell::new(typed));
        }
    }

    #[inline(always)]
    pub fn set_opt_ref_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::OptRefList<E>,
        slice: crate::arena_slice::ArenaSlice<'t, OptRef<E>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let raw = slice.as_raw_slice();
        // SAFETY: `OptRef<E>` is `#[repr(transparent)]` over `*mut E`, and
        // `slice` holds live `'t: 'out` non-polymorphic record pointers.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let typed = crate::arena_slice::Slice::from_raw_parts(raw.as_ptr().cast(), raw.len());
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::OptRefList<E>>()
                .write(crate::arena_slice::OptRefList::new(typed));
        }
    }

    #[inline(always)]
    pub fn set_child_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ChildList<E>,
        slice: crate::arena_slice::ArenaSlice<'t, Child<E>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let raw = slice.as_raw_slice();
        // SAFETY: `Child<E>` is `#[repr(transparent)]` over `NonNull<E>`, and
        // `slice` holds live `'t: 'out` non-null linked children.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let typed = crate::arena_slice::Slice::from_raw_parts(raw.as_ptr().cast(), raw.len());
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::ChildList<E>>()
                .write(crate::arena_slice::ChildList::new(typed));
        }
    }

    #[inline(always)]
    pub fn set_located_child_list<'t: 'out, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::LocatedChildList<E>,
        slice: crate::arena_slice::ArenaSlice<'t, Child<E>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let raw = slice.as_raw_slice();
        // SAFETY: `LocatedChildList::assign` updates only `data` and `size`
        // (preserving `closing_location`), and `slice` holds live `'t: 'out`
        // non-null linked children.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let typed = crate::arena_slice::Slice::from_raw_parts(raw.as_ptr().cast(), raw.len());
            let slot = ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::LocatedChildList<E>>();
            crate::arena_slice::LocatedChildList::assign(slot, typed);
        }
    }

    #[inline(always)]
    pub fn set_paired<'t: 'out, E, D>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::PairedOptChildListCell<E, D>,
        elements: crate::arena_slice::ArenaSlice<'t, OptChild<E>>,
        designators: Option<crate::arena_slice::ArenaSlice<'t, D>>,
    ) {
        if let Some(d) = designators {
            assert!(
                d.len() >= elements.len(),
                "designator slice shorter than elements"
            );
        }
        let ptr = std::ptr::from_mut(&mut self.val);
        let raw_elems = elements.as_raw_slice();
        let desig_ptr = designators.map_or(std::ptr::null_mut(), |d| d.as_raw_slice().as_ptr());
        // SAFETY: both slices live for `'t: 'out`, and length coupling was verified.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let typed = crate::arena_slice::Slice::from_raw_parts(
                raw_elems.as_ptr().cast(),
                raw_elems.len(),
            );
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::PairedOptChildListCell<E, D>>();
            slot.set_pair(typed, desig_ptr);
        }
    }

    #[inline(always)]
    pub fn set_paired_keep_designators<'t: 'out, 'd: 'out, E, D>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::PairedOptChildListCell<E, D>,
        elements: crate::arena_slice::ArenaSlice<'t, OptChild<E>>,
        source: &'d crate::arena_slice::PairedOptChildListCell<E, D>,
    ) {
        if source.has_designators() {
            assert!(
                source.elements_len() >= elements.len(),
                "retained designators shorter than elements"
            );
        }
        let ptr = std::ptr::from_mut(&mut self.val);
        let raw_elems = elements.as_raw_slice();
        let desig_ptr = source.designators_raw();
        // SAFETY: `elements` lives for `'t: 'out`, `source`'s designators live
        // for `'d: 'out`, and length coupling was verified.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let typed = crate::arena_slice::Slice::from_raw_parts(
                raw_elems.as_ptr().cast(),
                raw_elems.len(),
            );
            let slot = &*ptr
                .cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slice::PairedOptChildListCell<E, D>>();
            slot.set_pair(typed, desig_ptr);
        }
    }

    #[inline(always)]
    pub fn set_index_member_member<'t: 'out, I, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h IndexOrMember<I, E>,
        member: Option<&'t I>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let mp = member.map_or(std::ptr::null(), std::ptr::from_ref);
        // SAFETY: `member` outlives `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<IndexOrMember<I, E>>()
                .write(IndexOrMember::new_member(mp));
        }
    }

    #[inline(always)]
    pub fn set_index_member_index<'t: 'out, I, E>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h IndexOrMember<I, E>,
        index: Node<'t, E>,
        range_end: Option<Node<'t, E>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let ip = index.as_ptr();
        let rp = range_end.map_or(std::ptr::null_mut(), Node::as_ptr);
        // SAFETY: `index` and `range_end` are linked nodes outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<IndexOrMember<I, E>>()
                .write(IndexOrMember::new_index(ip, rp));
        }
    }

    #[inline(always)]
    pub fn set_prefix_reading<'t: 'out, E, C: Copy, const N: usize>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h ChildPrefix<E, C, N>,
        index: usize,
        reading: Node<'t, E>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `reading` is a non-null linked node outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr.cast::<u8>().add(offset).cast::<ChildPrefix<E, C, N>>();
            slot.set_reading_raw(index, reading.as_ptr());
        }
    }

    #[inline(always)]
    pub fn push_prefix_reading<'t: 'out, E, C: Copy, const N: usize>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h ChildPrefix<E, C, N>,
        reading: Node<'t, E>,
        category: C,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `reading` is a non-null linked node outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr.cast::<u8>().add(offset).cast::<ChildPrefix<E, C, N>>();
            slot.push_raw(reading.as_ptr(), category);
        }
    }

    #[inline(always)]
    pub fn update_tagged_head<H: TaggedHead, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtr<H, A, N1, N2, N3, N4>,
        f: impl FnOnce(&mut H),
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `update_head` preserves the tagged-pointer invariant (clearing
        // payload if the active arm changes).
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtr<H, A, N1, N2, N3, N4>>();
            slot.update_head(f);
        }
    }

    #[inline(always)]
    pub fn set_tagged_a<'t: 'out, H: TaggedHead, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtr<H, A, N1, N2, N3, N4>,
        target: Option<&'t A>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), std::ptr::from_ref);
        // SAFETY: arm checked when non-null; `target` outlives `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtr<H, A, N1, N2, N3, N4>>();
            assert!(
                tp.is_null() || slot.head.arm() == 0,
                "TaggedPtr arm mismatch (expected 0)"
            );
            slot.set_a(tp);
        }
    }

    #[inline(always)]
    pub fn set_tagged_n1<'t: 'out, H: TaggedHead, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtr<H, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N1>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null_mut(), Node::as_ptr);
        // SAFETY: arm checked when non-null; `target` is a linked `N1` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtr<H, A, N1, N2, N3, N4>>();
            assert!(
                tp.is_null() || slot.head.arm() == 1,
                "TaggedPtr arm mismatch (expected 1)"
            );
            slot.set_n1(tp);
        }
    }

    #[inline(always)]
    pub fn set_tagged_n2<'t: 'out, H: TaggedHead, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtr<H, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N2>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null_mut(), Node::as_ptr);
        // SAFETY: arm checked when non-null; `target` is a linked `N2` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtr<H, A, N1, N2, N3, N4>>();
            assert!(
                tp.is_null() || slot.head.arm() == 2,
                "TaggedPtr arm mismatch (expected 2)"
            );
            slot.set_n2(tp);
        }
    }

    #[inline(always)]
    pub fn set_tagged_r1<'t: 'out, H: TaggedHead, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtr<H, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N1>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null_mut(), RefNode::as_ptr);
        // SAFETY: arm checked when non-null; `target` is live for `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtr<H, A, N1, N2, N3, N4>>();
            assert!(
                tp.is_null() || slot.head.arm() == 1,
                "TaggedPtr arm mismatch (expected 1)"
            );
            slot.set_n1(tp);
        }
    }

    #[inline(always)]
    pub fn set_tagged_r3<'t: 'out, H: TaggedHead, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtr<H, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N3>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null_mut(), RefNode::as_ptr);
        // SAFETY: arm checked when non-null; `target` is live for `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtr<H, A, N1, N2, N3, N4>>();
            assert!(
                tp.is_null() || slot.head.arm() == 3,
                "TaggedPtr arm mismatch (expected 3)"
            );
            slot.set_n3(tp);
        }
    }

    #[inline(always)]
    pub fn set_tagged_r4<'t: 'out, H: TaggedHead, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtr<H, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N4>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null_mut(), RefNode::as_ptr);
        // SAFETY: arm checked when non-null; `target` is live for `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtr<H, A, N1, N2, N3, N4>>();
            assert!(
                tp.is_null() || slot.head.arm() == 4,
                "TaggedPtr arm mismatch (expected 4)"
            );
            slot.set_n4(tp);
        }
    }

    /// Write a `DraftVal<'out, HashedSpelling>` into a [`HashedSpelling`] field
    /// of this `'out`-branded draft.
    #[inline(always)]
    pub fn set_hashed_spelling(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slots::HashedSpelling,
        spelling: DraftVal<'out, crate::arena_slots::HashedSpelling>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `spelling` is branded with `'out` and `field` lies physically
        // inside this `'out`-branded draft.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            ptr.cast::<u8>()
                .add(offset)
                .cast::<crate::arena_slots::HashedSpelling>()
                .write(spelling.val);
        }
    }

    /// Write the private `sub_kind` tag on an embedded [`AstSubBase`] inside an
    /// unpublished `DraftVal`. Sound because `DraftNode::publish_derived`
    /// validates every embedded tag level via [`VerifiedNodeRecord`].
    #[inline(always)]
    pub fn set_sub_kind<B, SubF, Lead, Tail>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h AstSubBase<B, SubF, Lead, Tail>,
        sub_kind: KindTag<SubF>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `field` lies physically inside `&mut self.val`; writing
        // `sub_kind` on an unpublished draft is validated at `publish_derived`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let sub = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<AstSubBase<B, SubF, Lead, Tail>>();
            sub.sub_kind = sub_kind;
        }
    }

    #[inline(always)]
    pub fn clear_split_payload<H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `field` lies physically inside `&mut self.val`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.clear_payload();
        }
    }

    #[inline(always)]
    pub fn set_split_a<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<&'t A>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |r| std::ptr::from_ref(r).cast::<()>());
        // SAFETY: `target` is null or live immutable `A` outliving `'t: 'out`;
        // `set_arm_raw` updates `arm` and `ptr` atomically.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_A, tp);
        }
    }

    #[inline(always)]
    pub fn set_split_n1<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N1>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or linked `N1` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N1, tp);
        }
    }

    #[inline(always)]
    pub fn set_split_n2<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N2>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or linked `N2` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N2, tp);
        }
    }

    #[inline(always)]
    pub fn set_split_n3<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N3>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or linked `N3` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N3, tp);
        }
    }

    #[inline(always)]
    pub fn set_split_n4<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N4>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or linked `N4` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N4, tp);
        }
    }

    #[inline(always)]
    pub fn set_split_r1<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N1>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or live `N1` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N1, tp);
        }
    }

    #[inline(always)]
    pub fn set_split_r2<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N2>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or live `N2` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N2, tp);
        }
    }

    #[inline(always)]
    pub fn set_split_r3<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N3>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or live `N3` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N3, tp);
        }
    }

    #[inline(always)]
    pub fn set_split_r4<'t: 'out, H1, H2, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N4>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or live `N4` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N4, tp);
        }
    }

    #[inline(always)]
    pub fn clear_tail_payload<H, Tail, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        // SAFETY: `field` lies physically inside `&mut self.val`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>>();
            slot.clear_payload();
        }
    }

    #[inline(always)]
    pub fn set_tail_a<'t: 'out, H, Tail, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
        target: Option<&'t A>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |r| std::ptr::from_ref(r).cast::<()>());
        // SAFETY: `target` is null or live immutable `A` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_A, tp);
        }
    }

    #[inline(always)]
    pub fn set_tail_n1<'t: 'out, H, Tail, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N1>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or linked `N1` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N1, tp);
        }
    }

    #[inline(always)]
    pub fn set_tail_r1<'t: 'out, H, Tail, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N1>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or live `N1` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N1, tp);
        }
    }

    #[inline(always)]
    pub fn set_tail_n2<'t: 'out, H, Tail, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
        target: Option<Node<'t, N2>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or linked `N2` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N2, tp);
        }
    }

    #[inline(always)]
    pub fn set_tail_r2<'t: 'out, H, Tail, A, N1, N2, N3, N4>(
        &mut self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
        target: Option<RefNode<'t, N2>>,
    ) {
        let ptr = std::ptr::from_mut(&mut self.val);
        let tp = target.map_or(std::ptr::null(), |n| n.as_ptr().cast::<()>());
        // SAFETY: `target` is null or live `N2` outliving `'t: 'out`.
        unsafe {
            let offset = draft_field_offset(&*ptr, field);
            let slot = &mut *ptr
                .cast::<u8>()
                .add(offset)
                .cast::<TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>>();
            slot.set_arm_raw(TAGGED_ARM_N2, tp);
        }
    }
}
