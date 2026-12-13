use super::*;

impl<'id, T: 'id> InArena<'id, T> {
    #[inline(always)]
    pub const fn as_ref(self) -> &'id T {
        self.holder
    }

    #[inline(always)]
    pub fn set_link<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<ArenaNode<'t, U>>,
    ) {
        let holder = self.holder;
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), ArenaNode::as_ptr);
        // SAFETY: `link` is embedded in this stationary `'id` arena record and
        // `target` is null or a live `ArenaNode<'t, U>` outliving `'id`.
        unsafe { link.set(target_ptr) };
    }

    #[inline(always)]
    pub fn set_link_ref<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<&'t U>,
    ) where
        K: crate::arena_link::reach::NarrowSlot<U>,
    {
        let holder = self.holder;
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), ptr::from_ref);
        // SAFETY: `link` is embedded in this stationary `'id` arena record and
        // `target` is null or a live shareable `&'t U` outliving `'id`.
        unsafe { link.set(target_ptr) };
    }

    #[inline(always)]
    pub fn set_link_graph<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<crate::derived::GraphRef<'t, U>>,
    ) {
        let holder = self.holder;
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), crate::derived::GraphRef::as_ptr);
        // SAFETY: `link` is embedded in this stationary `'id` arena record and
        // `target` is null or a whole-record `GraphRef<'t, U>` outliving `'id`.
        unsafe { link.set(target_ptr) };
    }

    #[inline(always)]
    pub fn set_link_node<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<crate::node::Node<'t, U>>,
    ) {
        let holder = self.holder;
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), crate::node::Node::as_ptr);
        // SAFETY: `link` is embedded in this stationary `'id` arena record and
        // `target` is null or a linked AST node outliving `'id`.
        unsafe { link.set(target_ptr) };
    }

    #[inline(always)]
    pub fn set_link_ref_node<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<crate::node::RefNode<'t, U>>,
    ) where
        K: crate::arena_link::reach::NarrowSlot<U>,
    {
        let holder = self.holder;
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), crate::node::RefNode::as_ptr);
        // SAFETY: `link` is embedded in this stationary `'id` arena record and
        // `target` is null or a live immutable AST record outliving `'id`.
        unsafe { link.set(target_ptr) };
    }

    #[inline(always)]
    pub fn set_identity_link<'t: 'id, U>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::IdentityLink<U>,
        target: Option<&'t U>,
    ) {
        let holder = self.holder;
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), ptr::from_ref);
        // SAFETY: `link` is embedded in this stationary `'id` arena record and
        // `target` outlives `'id`.
        unsafe { link.set(target_ptr) };
    }

    #[inline(always)]
    pub fn set_either_slice<'t: 'id, A, B>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::EitherSlice<A, B>,
        slice: crate::arena_slice::EitherSliceDraft<'t, A, B>,
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let (data, len, tag) = slice.into_raw_parts();
        // SAFETY: `slot` lies inside this stationary `'id` arena record and
        // `slice`'s target outlives `'t: 'id`.
        unsafe { slot.set_raw(data, len, tag) };
    }

    #[inline(always)]
    pub fn set_packed_cell_slice<U: 'id, Aux>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::PackedCellSlice<U, Aux>,
        slice: crate::arena_slice::ArenaCellSlice<'id, U>,
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        // SAFETY: `slot` lies inside this stationary `'id` arena record and
        // `slice` is of brand `'id`, so its elements stay live and in place
        // until `'id` ends.
        unsafe { slot.set_raw(slice.as_ptr(), slice.len()) };
    }

    #[inline(always)]
    pub fn set_opt_child_list_cell<'t: 'id, E>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::OptChildListCell<E>,
        slice: crate::arena_slice::ArenaSlice<'t, crate::node::OptChild<E>>,
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let raw = slice.as_raw_slice();
        // SAFETY: `slot` lies inside this stationary `'id` record and `slice`
        // lives for `'t: 'id`.
        unsafe {
            slot.set(crate::arena_slice::Slice::from_raw_parts(
                raw.as_ptr().cast(),
                raw.len(),
            ));
        }
    }

    #[inline(always)]
    pub fn set_located_child_list<'t: 'id, E>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::LocatedChildList<E>,
        slice: crate::arena_slice::ArenaSlice<'t, crate::node::Child<E>>,
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let raw = slice.as_raw_slice();
        // SAFETY: `slot` lies inside this stationary `'id` record and `slice`
        // lives for `'t: 'id`.
        unsafe {
            slot.set_slice(crate::arena_slice::Slice::from_raw_parts(
                raw.as_ptr().cast(),
                raw.len(),
            ));
        }
    }

    #[inline(always)]
    pub fn set_paired<'t: 'id, E, D>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::PairedOptChildListCell<E, D>,
        elements: crate::arena_slice::ArenaSlice<'t, crate::node::OptChild<E>>,
        designators: Option<crate::arena_slice::ArenaSlice<'t, D>>,
    ) {
        if let Some(d) = designators
            && d.len() < elements.len()
        {
            crate::node::index_out_of_bounds();
        }
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let raw_elems = elements.as_raw_slice();
        let desig_ptr = designators.map_or(ptr::null_mut(), |d| d.as_raw_slice().as_ptr());
        // SAFETY: `slot` lies inside this stationary `'id` record and both
        // arrays live for `'t: 'id`.
        unsafe {
            let typed = crate::arena_slice::Slice::from_raw_parts(
                raw_elems.as_ptr().cast(),
                raw_elems.len(),
            );
            slot.set_pair(typed, desig_ptr);
        }
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_tagged_node<'t: 'id, H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        ) -> &'h crate::arena_link::TaggedWordCell<
            H0,
            H1,
            Tail,
            N0,
            P0,
            P1,
            P2,
            P3,
            P4,
            P5,
            P6,
            P7,
            G0,
        >,
        target: Option<crate::node::Node<'t, N0>>,
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let target_ptr = target.map_or(ptr::null(), |n| n.as_ptr().cast_const());
        // SAFETY: `slot` lies inside this stationary `'id` record and `target`
        // is null or a linked AST node living for `'t: 'id`.
        unsafe { slot.set_node_raw(target_ptr) };
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_tagged_graph<'t: 'id, H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        ) -> &'h crate::arena_link::TaggedWordCell<
            H0,
            H1,
            Tail,
            N0,
            P0,
            P1,
            P2,
            P3,
            P4,
            P5,
            P6,
            P7,
            G0,
        >,
        target: Option<crate::derived::GraphRef<'t, G0>>,
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let target_ptr = target.map_or(ptr::null(), |g| g.as_ptr().cast_const());
        // SAFETY: `slot` lies inside this stationary `'id` record and `target`
        // is null or a whole-record `GraphRef<'t, G0>` living for `'t: 'id`.
        unsafe { slot.set_graph_raw(target_ptr) };
    }

    in_arena_tagged_setter!(set_tagged_p0, set_p0_raw, P0);
    in_arena_tagged_setter!(set_tagged_p1, set_p1_raw, P1);
    in_arena_tagged_setter!(set_tagged_p2, set_p2_raw, P2);
    in_arena_tagged_setter!(set_tagged_p3, set_p3_raw, P3);
    in_arena_tagged_setter!(set_tagged_p4, set_p4_raw, P4);
    in_arena_tagged_setter!(set_tagged_p5, set_p5_raw, P5);
    in_arena_tagged_setter!(set_tagged_p6, set_p6_raw, P6);
    in_arena_tagged_setter!(set_tagged_p7, set_p7_raw, P7);

    /// Copy a `Link<U>` from a same-scope [`DraftVal<'id, S>`] into a direct
    /// `Link<U>` field of this stationary `'id` arena record.
    ///
    /// Takes the draft by unique reference: a draft reached by shared
    /// reference vouches for its links only for that borrow (see
    /// [`DraftCopy`](crate::node::DraftCopy)).
    #[inline(always)]
    pub fn copy_link_from_draft<S, U, K>(
        self,
        dst_field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        src: &mut crate::node::DraftVal<'id, S>,
        src_field: impl for<'h> FnOnce(&'h S) -> &'h crate::arena_link::Link<U, K>,
    ) {
        let dst_holder = self.holder;
        let dst_link = dst_field(dst_holder);
        check_field_in_holder(dst_holder, dst_link);
        let src_holder: &S = src;
        let src_link = src_field(src_holder);
        check_field_in_holder(src_holder, src_link);
        // SAFETY: `src_link` lives inside an `'id`-branded `DraftVal`, so its
        // target is null or valid for `'id`; `dst_link` is a `Cell` embedded in
        // this stationary `'id` arena record.
        unsafe { dst_link.set(src_link.ptr()) };
    }

    /// Copy an `IdentityLink<U>` from a same-scope [`DraftVal<'id, S>`] into a
    /// direct `IdentityLink<U>` field of this stationary `'id` arena record.
    ///
    /// Takes the draft by unique reference: a draft reached by shared
    /// reference vouches for its links only for that borrow (see
    /// [`DraftCopy`](crate::node::DraftCopy)).
    #[inline(always)]
    pub fn copy_identity_link_from_draft<S, U>(
        self,
        dst_field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::IdentityLink<U>,
        src: &mut crate::node::DraftVal<'id, S>,
        src_field: impl for<'h> FnOnce(&'h S) -> &'h crate::arena_link::IdentityLink<U>,
    ) {
        let dst_holder = self.holder;
        let dst_link = dst_field(dst_holder);
        check_field_in_holder(dst_holder, dst_link);
        let src_holder: &S = src;
        let src_link = src_field(src_holder);
        check_field_in_holder(src_holder, src_link);
        // SAFETY: `src_link` lives inside an `'id`-branded `DraftVal`, so its
        // target is null or valid for `'id`; `dst_link` is a `Cell` embedded in
        // this stationary `'id` arena record.
        unsafe { dst_link.set(src_link.get()) };
    }

    /// Copy a `Cell`-backed [`TaggedWordCell`] from a same-scope
    /// [`DraftVal<'id, S>`] into a direct [`TaggedWordCell`] field of this
    /// stationary `'id` arena record.
    ///
    /// Takes the draft by unique reference: a draft reached by shared
    /// reference vouches for its links only for that borrow (see
    /// [`DraftCopy`](crate::node::DraftCopy)).
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn copy_tagged_word_cell_from_draft<
        S,
        H0: Copy,
        H1: Copy,
        Tail: Copy,
        N0,
        P0,
        P1,
        P2,
        P3,
        P4,
        P5,
        P6,
        P7,
        G0,
    >(
        self,
        dst_field: impl for<'h> FnOnce(
            &'h T,
        ) -> &'h crate::arena_link::TaggedWordCell<
            std::cell::Cell<H0>,
            std::cell::Cell<H1>,
            std::cell::Cell<Tail>,
            N0,
            P0,
            P1,
            P2,
            P3,
            P4,
            P5,
            P6,
            P7,
            G0,
        >,
        src: &mut crate::node::DraftVal<'id, S>,
        src_field: impl for<'h> FnOnce(
            &'h S,
        ) -> &'h crate::arena_link::TaggedWordCell<
            std::cell::Cell<H0>,
            std::cell::Cell<H1>,
            std::cell::Cell<Tail>,
            N0,
            P0,
            P1,
            P2,
            P3,
            P4,
            P5,
            P6,
            P7,
            G0,
        >,
    ) {
        let dst_holder = self.holder;
        let dst_slot = dst_field(dst_holder);
        check_field_in_holder(dst_holder, dst_slot);
        let src_holder: &S = src;
        let src_slot = src_field(src_holder);
        check_field_in_holder(src_holder, src_slot);
        // SAFETY: `src_slot` lives inside an `'id`-branded `DraftVal`, so any
        // stored pointer arm is valid for `'id`; `dst_slot` lies inside this
        // stationary `'id` arena record and updates solely through `Cell::set`.
        unsafe { dst_slot.copy_raw_from(src_slot) };
    }

    /// Safely bind a direct [`PackedRefSlice<U, Aux, Extra, Extra2>`] field on
    /// this record to a slice of `&'t U` references living for `'t: 'id`.
    #[inline(always)]
    pub fn set_ref_slice<'t: 'id, U, Aux, Extra, Extra2>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>,
        slice: &'t [&'t U],
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        if slice.len() >= crate::arena_slice::PACKED_REF_EXTRA2_TAG as usize {
            crate::node::slice_len_overflow();
        }
        // SAFETY: `slot` is embedded in this stationary `'id` record; `slice`
        // and all its `&'t U` elements live for `'t: 'id`, and
        // `slice.len() < PACKED_REF_EXTRA2_TAG`.
        unsafe { slot.set_raw_slice(slice.as_ptr().cast::<*const U>(), slice.len() as u32) };
    }

    /// Safely store an optional [`TypedKeyPrefixed<'t, P0, P1, P2>`] (`'t: 'id`)
    /// into a direct [`LengthPrefixedTypedKeyLink<P0, P1, P2>`] field on this
    /// record.
    #[inline(always)]
    pub fn set_typed_key_prefixed<'t: 'id, P0, P1, P2>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::typed_key::LengthPrefixedTypedKeyLink<P0, P1, P2>,
        value: Option<crate::typed_key::TypedKeyPrefixed<'t, P0, P1, P2>>,
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let target_ptr = value.map_or(ptr::null(), crate::typed_key::TypedKeyPrefixed::as_ptr);
        // SAFETY: `slot` lies inside this stationary `'id` record and `value`
        // is null or a live immutable `TypedKeyPrefixed` allocation whose
        // storage and pointees live for `'t: 'id`.
        unsafe { slot.set_raw(target_ptr) };
    }

    /// Copy a [`LengthPrefixedTypedKeyLink<P0, P1, P2>`] from a direct field of
    /// a `'t`-borrowed record (`'t: 'id`) into a direct field of this stationary
    /// `'id` record.
    #[inline(always)]
    pub fn copy_typed_key_prefixed<'t: 'id, S, P0, P1, P2>(
        self,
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
        let dst_holder = self.holder;
        let dst_slot = dst_field(dst_holder);
        check_field_in_holder(dst_holder, dst_slot);
        let src_slot = src_field(src);
        check_field_in_holder(src, src_slot);
        // SAFETY: `src_slot` lies inside `&'t S` (`'t: 'id`), so any stored
        // typed key lives at least `'id`; `dst_slot` lies inside this `'id`
        // record.
        unsafe { dst_slot.set_raw(src_slot.as_ptr()) };
    }

    /// Copy a [`Link<U>`] from a direct field of a `'t`-borrowed record
    /// (`'t: 'id`) into a direct field of this stationary `'id` record,
    /// preserving full stored pointer provenance.
    #[inline(always)]
    pub fn copy_link_from<'t: 'id, S, U, K>(
        self,
        dst_field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        src: &'t S,
        src_field: impl for<'h> FnOnce(&'h S) -> &'h crate::arena_link::Link<U, K>,
    ) {
        let dst_holder = self.holder;
        let dst_link = dst_field(dst_holder);
        check_field_in_holder(dst_holder, dst_link);
        let src_link = src_field(src);
        check_field_in_holder(src, src_link);
        // SAFETY: `src_link` lies inside `&'t S` (`'t: 'id`), so any stored
        // target meets `Link::set`'s contract for at least `'id`; `dst_link`
        // lies inside this stationary `'id` arena record.
        unsafe { dst_link.set(src_link.ptr()) };
    }

    /// Safely publish an optional slice of nullable references into a direct
    /// [`NullableArenaArrayRecord<U>`] field on this record (`None` writes
    /// `(null, 0)`, `Some(s)` preserves `s.as_ptr()` non-null even when empty).
    #[inline(always)]
    pub fn set_nullable_array<'t: 'id, U>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::NullableArenaArrayRecord<U>,
        slice: Option<&'t [Option<&'t U>]>,
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        match slice {
            None => {
                // SAFETY: null with zero count clears the array record.
                unsafe { slot.publish(ptr::null(), 0) };
            }
            Some(items) => {
                let len = crate::node::expect_u32_len(items.len());
                // SAFETY: `items` is an immutable slice of nullable `&'t U`
                // references (`'t: 'id`) with non-null aligned `as_ptr()`.
                unsafe { slot.publish(items.as_ptr().cast::<*const U>(), len) };
            }
        }
    }

    /// Atomically install `primary` and optional matching-length parallel
    /// arena arrays `a`, `b`, `c` into a direct [`ParallelLinkGroup3`] field.
    #[inline(always)]
    pub fn init_parallel_group3<'t: 'id, P, Aux, A: 'id, B: 'id, C: 'id>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
        primary: &'t [&'t P],
        a: Option<crate::arena_slice::ArenaCellSlice<'id, A>>,
        b: Option<crate::arena_slice::ArenaCellSlice<'id, B>>,
        c: Option<crate::arena_slice::ArenaCellSlice<'id, C>>,
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        if primary.len() >= crate::arena_slice::PACKED_REF_EXTRA2_TAG as usize {
            crate::node::slice_len_overflow();
        }
        let a_ptr = match a {
            Some(s) => {
                if s.len() as usize != primary.len() {
                    parallel_group3_len_mismatch();
                }
                s.as_ptr()
            }
            None => ptr::null(),
        };
        let b_ptr = match b {
            Some(s) => {
                if s.len() as usize != primary.len() {
                    parallel_group3_len_mismatch();
                }
                s.as_ptr()
            }
            None => ptr::null(),
        };
        let c_ptr = match c {
            Some(s) => {
                if s.len() as usize != primary.len() {
                    parallel_group3_len_mismatch();
                }
                s.as_ptr()
            }
            None => ptr::null(),
        };
        // SAFETY: `slot` lies inside this stationary `'id` record; `primary`
        // lives for `'t: 'id` with length `< PACKED_REF_EXTRA2_TAG`; each
        // non-null `a`/`b`/`c` comes from an invariant `'id` `ArenaCellSlice`
        // of exact matching length `primary.len()`.
        unsafe {
            slot.set_raw(
                primary.as_ptr().cast::<*const P>(),
                primary.len() as u32,
                a_ptr,
                b_ptr,
                c_ptr,
            );
        }
    }

    /// Allocate `primary` (`max(1, count)`), `a`, `b`, `c` (each zeroed
    /// `max(1, count)` in that exact C++ order) in `arena`, populate elements
    /// `0..count` via `fill(i, a, b, c)?`, and publish all four atomically on
    /// success (leaving `slot` untouched if `fill` returns `Err`).
    #[inline(always)]
    pub fn try_init_parallel_group3_with<
        P: 'id,
        Aux,
        A: crate::zeroed::Zeroed + 'id,
        B: crate::zeroed::Zeroed + 'id,
        C: crate::zeroed::Zeroed + 'id,
        E: From<BadAlloc>,
    >(
        self,
        arena: MonotonicArena<'id>,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
        count: usize,
        mut fill: impl FnMut(
            usize,
            crate::arena_slice::ArenaCellSlice<'id, A>,
            crate::arena_slice::ArenaCellSlice<'id, B>,
            crate::arena_slice::ArenaCellSlice<'id, C>,
        ) -> Result<&'id P, E>,
    ) -> Result<(), E> {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        if count >= crate::arena_slice::PACKED_REF_EXTRA2_TAG as usize {
            crate::node::slice_len_overflow();
        }
        let actual = if count == 0 { 1 } else { count };
        let primary_bytes = size_of::<*const P>()
            .checked_mul(actual)
            .ok_or_else(|| E::from(BadAlloc))?;
        let primary_raw = arena
            .as_arena_ref()
            .allocate(primary_bytes, align_of::<*const P>())
            .map_err(E::from)?
            .cast::<*const P>();
        let a = arena.alloc_zeroed_cell_array::<A>(count).map_err(E::from)?;
        let b = arena.alloc_zeroed_cell_array::<B>(count).map_err(E::from)?;
        let c = arena.alloc_zeroed_cell_array::<C>(count).map_err(E::from)?;
        for i in 0..count {
            let elem = fill(i, a, b, c)?;
            // SAFETY: `i < count <= actual` lies inside fresh aligned `'id`
            // storage `primary_raw`, disjoint from all prior allocations.
            unsafe { primary_raw.add(i).write(ptr::from_ref(elem)) };
        }
        // SAFETY: all `count` slots in `primary_raw` are initialized with
        // `&'id P` pointers and `a`/`b`/`c` each hold `actual >= count`
        // zero-initialized `'id` arena slots; `slot` lies inside this `'id` holder.
        unsafe {
            slot.set_raw(
                primary_raw.cast_const(),
                count as u32,
                a.as_ptr(),
                b.as_ptr(),
                c.as_ptr(),
            );
        }
        Ok(())
    }

    /// Replace `primary` of a direct [`ParallelLinkGroup3`] field with another
    /// slice of the **exact same length**, keeping existing `a`, `b`, `c` arrays.
    #[inline(always)]
    pub fn replace_parallel_primary<'t: 'id, P, Aux, A, B, C>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
        primary: &'t [&'t P],
    ) {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        if primary.len() != slot.len() as usize {
            parallel_group3_len_mismatch();
        }
        // SAFETY: `slot` lies inside this stationary `'id` record, `primary`
        // lives for `'t: 'id`, and `primary.len() == slot.len()` preserves the
        // length invariant for existing `a`/`b`/`c` arrays.
        unsafe { slot.set_raw_primary(primary.as_ptr().cast::<*const P>(), slot.len()) };
    }

    /// Recover parallel array `a` as an invariant [`ArenaCellSlice<'id, A>`]
    /// (or `None` when null) so its `Cell`-backed elements can be updated safely.
    #[inline(always)]
    pub fn parallel_a<P, Aux, A: 'id, B, C>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
    ) -> Option<crate::arena_slice::ArenaCellSlice<'id, A>> {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let ptr = slot.a_ptr();
        if ptr.is_null() {
            return None;
        }
        // SAFETY: every non-null `a` array installed on this `'id` holder via
        // `ParallelLinkGroup3` publishers lives directly in `'id` with `slot.len()` slots.
        Some(unsafe { crate::arena_slice::ArenaCellSlice::from_raw_parts(ptr, slot.len()) })
    }

    /// Recover parallel array `b` as an invariant [`ArenaCellSlice<'id, B>`]
    /// (or `None` when null).
    #[inline(always)]
    pub fn parallel_b<P, Aux, A, B: 'id, C>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
    ) -> Option<crate::arena_slice::ArenaCellSlice<'id, B>> {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let ptr = slot.b_ptr();
        if ptr.is_null() {
            return None;
        }
        // SAFETY: every non-null `b` array installed on this `'id` holder via
        // `ParallelLinkGroup3` publishers lives directly in `'id` with `slot.len()` slots.
        Some(unsafe { crate::arena_slice::ArenaCellSlice::from_raw_parts(ptr, slot.len()) })
    }

    /// Recover parallel array `c` as an invariant [`ArenaCellSlice<'id, C>`]
    /// (or `None` when null).
    #[inline(always)]
    pub fn parallel_c<P, Aux, A, B, C: 'id>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
    ) -> Option<crate::arena_slice::ArenaCellSlice<'id, C>> {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let ptr = slot.c_ptr();
        if ptr.is_null() {
            return None;
        }
        // SAFETY: every non-null `c` array installed on this `'id` holder via
        // `ParallelLinkGroup3` publishers lives directly in `'id` with `slot.len()` slots.
        Some(unsafe { crate::arena_slice::ArenaCellSlice::from_raw_parts(ptr, slot.len()) })
    }

    /// Recover an [`ArenaCellSlice<'id, U>`] of the holder's brand from a direct
    /// [`PackedCellSlice<U, Aux>`] field on this record (or `None` when null).
    #[inline(always)]
    pub fn packed_cell_slice<U: 'id, Aux>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::PackedCellSlice<U, Aux>,
    ) -> Option<crate::arena_slice::ArenaCellSlice<'id, U>> {
        let holder = self.holder;
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        let data = slot.as_ptr();
        if data.is_null() {
            return None;
        }
        // SAFETY: every non-null slice installed on this `'id` holder via
        // `set_packed_cell_slice` (or `set_raw`'s contract) is of brand `'id`,
        // so its elements stay live and in place until `'id` ends.
        Some(unsafe { crate::arena_slice::ArenaCellSlice::from_raw_parts(data, slot.len()) })
    }

    /// Safely store an `ArenaNode<'id, U>` of the holder's brand into a direct
    /// [`SameArenaLink<U>`] field.
    #[inline(always)]
    pub fn set_same_link<U: 'id>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::SameArenaLink<U>,
        target: Option<ArenaNode<'id, U>>,
    ) {
        let holder = self.holder;
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), ArenaNode::as_ptr);
        // SAFETY: `target` is null or a node of the holder's brand `'id`, so
        // it stays live and in place until `'id` ends (the brand's promise),
        // and the holder is reached only as a value of that brand.
        unsafe { link.set(target_ptr) };
    }

    /// Safely read a direct [`SameArenaLink<U>`] field back as `Option<ArenaNode<'id, U>>`.
    #[inline(always)]
    pub fn get_same_link<U: 'id>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::SameArenaLink<U>,
    ) -> Option<ArenaNode<'id, U>> {
        let holder = self.holder;
        let link = field(holder);
        check_field_in_holder(holder, link);
        // SAFETY: the link only ever receives targets of the holder's brand
        // `'id` (set_same_link), and a record a value of brand `'id` reaches
        // lives until `'id` ends (the brand's promise, MonotonicArena::new).
        unsafe { ArenaNode::from_nullable(link.ptr()) }
    }

    /// Safely copy a direct [`SameArenaLink<U>`] field into another record of
    /// the same brand `'id`.
    #[inline(always)]
    pub fn copy_same_link<T2: 'id, U: 'id>(
        self,
        src_field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::SameArenaLink<U>,
        dst: ArenaNode<'id, T2>,
        dst_field: impl for<'h> FnOnce(&'h T2) -> &'h crate::arena_link::SameArenaLink<U>,
    ) {
        dst.set_same_link(dst_field, self.get_same_link(src_field));
    }
}

impl<'id, T: 'id> ArenaNode<'id, T> {
    /// # Safety
    /// `ptr` points to a live, non-Drop `T` allocated inside the monotonic
    /// arena branded `'id`, never moved or mutably borrowed for `'id`.
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *const T) -> Self {
        Self {
            // SAFETY: caller guarantees `ptr` is nonnull.
            ptr: unsafe { NonNull::new_unchecked(ptr.cast_mut()) },
            _brand: PhantomData,
        }
    }

    /// # Safety
    /// `ptr` is null or meets the contract of [`Self::from_ptr`].
    #[inline(always)]
    pub const unsafe fn from_nullable(ptr: *const T) -> Option<Self> {
        match NonNull::new(ptr.cast_mut()) {
            Some(ptr) => Some(Self {
                ptr,
                _brand: PhantomData,
            }),
            None => None,
        }
    }

    #[inline(always)]
    pub const fn as_in_arena(self) -> InArena<'id, T> {
        InArena {
            holder: self.as_ref(),
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn as_graph_ref(self) -> crate::derived::GraphRef<'id, T> {
        // SAFETY: `ArenaNode<'id, T>` keeps whole-record provenance in a
        // stationary monotonic `'id` arena with no `&mut` after publication.
        unsafe { crate::derived::GraphRef::from_ptr(self.ptr.as_ptr()) }
    }

    #[inline(always)]
    pub fn upcast<B: 'id>(self) -> ArenaNode<'id, B>
    where
        T: crate::derived::Derived<Base = B>,
    {
        ArenaNode {
            ptr: self.ptr.cast::<B>(),
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub fn is<D: crate::derived::Derived<Base = T> + 'id>(self) -> bool {
        D::matches(self.as_ref())
    }

    #[inline(always)]
    pub fn downcast<D: crate::derived::Derived<Base = T> + 'id>(self) -> Option<ArenaNode<'id, D>> {
        if D::matches(self.as_ref()) {
            Some(ArenaNode {
                ptr: self.ptr.cast::<D>(),
                _brand: PhantomData,
            })
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn cast<D: crate::derived::Derived<Base = T> + 'id>(self) -> ArenaNode<'id, D> {
        match self.downcast::<D>() {
            Some(node) => node,
            None => arena_node_wrong_kind(),
        }
    }

    /// Safely update a direct [`RequiredCellLink<U>`] field on this record from
    /// any reference `&'t U` outliving `'id`.
    #[inline(always)]
    pub fn set_required_link_ref<'t: 'id, U>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::RequiredCellLink<U>,
        target: &'t U,
    ) {
        let holder = self.as_ref();
        let link = field(holder);
        check_field_in_holder(holder, link);
        // SAFETY: `link` is embedded in this stationary `'id` record; `target`
        // is non-null and lives for `'t: 'id`.
        unsafe { link.set(ptr::from_ref(target)) };
    }

    /// Safely update a direct [`CStrLink`] field on this record from an
    /// optional [`BorrowedCStr<'t>`] outliving `'id`.
    #[inline(always)]
    pub fn set_cstr_link<'t: 'id>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::CStrLink,
        target: Option<crate::byte_string::BorrowedCStr<'t>>,
    ) {
        let holder = self.as_ref();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), |s| s.as_ptr());
        // SAFETY: `link` is embedded in this stationary `'id` record; `target`
        // is null or a NUL-terminated C string living for `'t: 'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Safely bind a direct [`PackedRefSlice<U, Aux, Extra, Extra2>`] field on
    /// this record to a slice of `&'t U` references living for `'t: 'id`.
    #[inline(always)]
    pub fn set_ref_slice<'t: 'id, U, Aux, Extra, Extra2>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>,
        slice: &'t [&'t U],
    ) {
        let holder = self.as_ref();
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        if slice.len() >= crate::arena_slice::PACKED_REF_EXTRA2_TAG as usize {
            crate::node::slice_len_overflow();
        }
        // SAFETY: `slot` is embedded in this stationary `'id` record; `slice`
        // and all its `&'t U` elements live for `'t: 'id`, and
        // `slice.len() < PACKED_REF_EXTRA2_TAG`.
        unsafe { slot.set_raw_slice(slice.as_ptr().cast::<*const U>(), slice.len() as u32) };
    }

    /// Safely bind a direct [`PackedRefSlice<U, Aux, Extra, Extra2>`] field on
    /// this record to a single `&'t Extra` living for `'t: 'id`.
    #[inline(always)]
    pub fn set_ref_extra<'t: 'id, U, Aux, Extra, Extra2>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>,
        extra: &'t Extra,
    ) {
        let holder = self.as_ref();
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        // SAFETY: `slot` is embedded in this stationary `'id` record; `extra`
        // lives for `'t: 'id`.
        unsafe { slot.set_raw_extra(ptr::from_ref(extra)) };
    }

    /// Safely bind a direct [`PackedRefSlice<U, Aux, Extra, Extra2>`] field on
    /// this record to a single linked `Node<'t, Extra2>` living for `'t: 'id`.
    #[inline(always)]
    pub fn set_ref_extra2_node<'t: 'id, U, Aux, Extra, Extra2>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::arena_slice::PackedRefSlice<U, Aux, Extra, Extra2>,
        target: crate::node::Node<'t, Extra2>,
    ) {
        let holder = self.as_ref();
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        // SAFETY: `slot` is embedded in this stationary `'id` record; `target`
        // is a non-null linked `Extra2` node (retaining whole-record
        // provenance) living for `'t: 'id`.
        unsafe { slot.set_raw_extra2(target.as_ptr()) };
    }

    /// Safely publish an [`ArenaCellSlice<'id, U>`] of the holder's brand into a direct
    /// [`PackedCellSlice<U, Aux>`] field on this record.
    #[inline(always)]
    pub fn set_packed_cell_slice<U: 'id, Aux>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::PackedCellSlice<U, Aux>,
        slice: crate::arena_slice::ArenaCellSlice<'id, U>,
    ) {
        let holder = self.as_ref();
        let slot = field(holder);
        check_field_in_holder(holder, slot);
        // SAFETY: `slot` is embedded in this stationary `'id` record and `slice`
        // is of brand `'id`, so its elements stay live and in place until `'id`
        // ends.
        unsafe { slot.set_raw(slice.as_ptr(), slice.len()) };
    }

    /// Recover an [`ArenaCellSlice<'id, U>`] of the holder's brand from a direct
    /// [`PackedCellSlice<U, Aux>`] field on this record (or `None` when null).
    #[inline(always)]
    pub fn packed_cell_slice<U: 'id, Aux>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::PackedCellSlice<U, Aux>,
    ) -> Option<crate::arena_slice::ArenaCellSlice<'id, U>> {
        self.as_in_arena().packed_cell_slice(field)
    }

    /// Safely store an [`EitherSliceDraft<'t, A, B>`] into a direct
    /// [`EitherSlice<A, B>`] field on this record.
    #[inline(always)]
    pub fn set_either_slice<'t: 'id, A, B>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::EitherSlice<A, B>,
        slice: crate::arena_slice::EitherSliceDraft<'t, A, B>,
    ) {
        self.as_in_arena().set_either_slice(field, slice);
    }

    /// Safely store an optional polymorphic AST [`Node<'t, N0>`] into a direct
    /// [`TaggedWordCell`] field on this record.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_tagged_node<'t: 'id, H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        ) -> &'h crate::arena_link::TaggedWordCell<
            H0,
            H1,
            Tail,
            N0,
            P0,
            P1,
            P2,
            P3,
            P4,
            P5,
            P6,
            P7,
            G0,
        >,
        target: Option<crate::node::Node<'t, N0>>,
    ) {
        self.as_in_arena().set_tagged_node(field, target);
    }

    /// Safely store an optional whole-record [`GraphRef<'t, G0>`] into a direct
    /// [`TaggedWordCell`] field on this record.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_tagged_graph<'t: 'id, H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        ) -> &'h crate::arena_link::TaggedWordCell<
            H0,
            H1,
            Tail,
            N0,
            P0,
            P1,
            P2,
            P3,
            P4,
            P5,
            P6,
            P7,
            G0,
        >,
        target: Option<crate::derived::GraphRef<'t, G0>>,
    ) {
        self.as_in_arena().set_tagged_graph(field, target);
    }

    arena_node_tagged_setter!(set_tagged_p0, set_p0_raw, P0);
    arena_node_tagged_setter!(set_tagged_p1, set_p1_raw, P1);
    arena_node_tagged_setter!(set_tagged_p2, set_p2_raw, P2);
    arena_node_tagged_setter!(set_tagged_p3, set_p3_raw, P3);
    arena_node_tagged_setter!(set_tagged_p4, set_p4_raw, P4);
    arena_node_tagged_setter!(set_tagged_p5, set_p5_raw, P5);
    arena_node_tagged_setter!(set_tagged_p6, set_p6_raw, P6);
    arena_node_tagged_setter!(set_tagged_p7, set_p7_raw, P7);

    /// Safely update a direct [`IdentityLink<U>`] field on this record.
    #[inline(always)]
    pub fn set_identity_link<'t: 'id, U>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::IdentityLink<U>,
        target: Option<&'t U>,
    ) {
        let holder = self.as_ref();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), ptr::from_ref);
        // SAFETY: `link` is embedded in this stationary `'id` record; `target`
        // outlives `'t: 'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Safely store a [`GraphRef<'t, U>`] into a direct [`Link<U>`] field.
    #[inline(always)]
    pub fn set_link_graph<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<crate::derived::GraphRef<'t, U>>,
    ) {
        let holder = self.as_ref();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), crate::derived::GraphRef::as_ptr);
        // SAFETY: `target` is null or a whole-record handle living for `'t: 'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Safely store an AST [`Node<'t, U>`] into a direct [`Link<U>`] field.
    #[inline(always)]
    pub fn set_link_node<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<crate::node::Node<'t, U>>,
    ) {
        let holder = self.as_ref();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), crate::node::Node::as_ptr);
        // SAFETY: `target` is null or a linked AST node living for `'t: 'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Safely store a non-polymorphic AST [`RefNode<'t, U>`] into a direct [`Link<U>`] field.
    #[inline(always)]
    pub fn set_link_ref_node<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<crate::node::RefNode<'t, U>>,
    ) where
        K: crate::arena_link::reach::NarrowSlot<U>,
    {
        let holder = self.as_ref();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null_mut(), crate::node::RefNode::as_ptr);
        // SAFETY: `target` is null or a live immutable AST record living for `'t: 'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Safely store an `ArenaNode<'id, U>` of the holder's brand into a direct
    /// [`SameArenaLink<U>`] field.
    #[inline(always)]
    pub fn set_same_link<U: 'id>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::SameArenaLink<U>,
        target: Option<ArenaNode<'id, U>>,
    ) {
        self.as_in_arena().set_same_link(field, target);
    }

    /// Safely read a direct [`SameArenaLink<U>`] field back as `Option<ArenaNode<'id, U>>`.
    #[inline(always)]
    pub fn get_same_link<U: 'id>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::SameArenaLink<U>,
    ) -> Option<ArenaNode<'id, U>> {
        self.as_in_arena().get_same_link(field)
    }

    /// Safely copy a direct [`SameArenaLink<U>`] field into another record of
    /// the same brand `'id`.
    #[inline(always)]
    pub fn copy_same_link<T2: 'id, U: 'id>(
        self,
        src_field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::SameArenaLink<U>,
        dst: ArenaNode<'id, T2>,
        dst_field: impl for<'h> FnOnce(&'h T2) -> &'h crate::arena_link::SameArenaLink<U>,
    ) {
        self.as_in_arena().copy_same_link(src_field, dst, dst_field);
    }

    #[inline(always)]
    pub const fn as_ref(self) -> &'id T {
        // SAFETY: the record lives in the monotonic `'id` arena and is never
        // mutably borrowed after publication.
        unsafe { self.ptr.as_ref() }
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *mut T {
        self.ptr.as_ptr()
    }

    /// Safely stores `target` into a direct `Link<U>` member of this record.
    ///
    /// `'t: 'id` proves the target outlives this record's monotonic arena `'id`;
    /// the address range check proves `link` lies physically inside this
    /// stationary non-Drop record (so it can never escape `'id`), and folds
    /// away completely at compile time for direct field projections.
    #[inline(always)]
    pub fn set_link<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<ArenaNode<'t, U>>,
    ) {
        let holder = self.as_ref();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = match target {
            Some(node) => node.as_ptr(),
            None => ptr::null_mut(),
        };
        // SAFETY: `link` is physically embedded in this stationary non-Drop
        // record in arena `'id` (and `field`'s HRTB prevents borrowing out of
        // a RefCell/Mutex guard), so `link` cannot move or outlive `'id`.
        // `target` was allocated in a monotonic arena `'t: 'id`, so it stays
        // live, stationary, and un-mutably-borrowed for at least `'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Safely stores an optional `&'t U` (`'t: 'id`) into a direct `Link<U>`
    /// member of this record (for non-polymorphic targets such as `Type`,
    /// `Scope`, `TemplateHead`, `ConstraintNode`, `Binding`, or `Name`).
    #[inline(always)]
    pub fn set_link_ref<'t: 'id, U, K>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<&'t U>,
    ) where
        K: crate::arena_link::reach::NarrowSlot<U>,
    {
        let holder = self.as_ref();
        let link = field(holder);
        check_field_in_holder(holder, link);
        let target_ptr = target.map_or(ptr::null(), ptr::from_ref);
        // SAFETY: `link` lies physically inside this stationary `'id` record
        // and `target` is null or a live shareable `&'t U` outliving `'id`.
        unsafe { link.set(target_ptr) };
    }

    /// Safely copies a `Link<U>` value from a direct field of this `'id`
    /// record into a direct field of another `'id` record (`dst`).
    ///
    /// Both records live in the same monotonic `'id` scope, so any target
    /// valid for `self` (living at least `'id`) is also valid for `dst`.
    #[inline(always)]
    pub fn copy_link<T2: 'id, U, K>(
        self,
        src_field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        dst: ArenaNode<'id, T2>,
        dst_field: impl for<'h> FnOnce(&'h T2) -> &'h crate::arena_link::Link<U, K>,
    ) {
        let src_holder = self.as_ref();
        let src_link = src_field(src_holder);
        check_field_in_holder(src_holder, src_link);
        let dst_holder = dst.as_ref();
        let dst_link = dst_field(dst_holder);
        check_field_in_holder(dst_holder, dst_link);
        // SAFETY: `src_link` lives inside an `'id` arena record, so its stored
        // target is null or satisfies Link::set's contract for at least `'id`.
        // `dst_link` lives inside another stationary non-Drop `'id` arena
        // record, so storing that same target preserves Link's invariant.
        unsafe { dst_link.set(src_link.ptr()) };
    }

    /// Safely recover `&'id E` from an [`ExtendedRecord<T, E>`] allocated via
    /// [`ArenaRef::alloc_extended`] when `tag_field` proves the record's
    /// embedded [`ExtTag<T, E, EXT>`] equals `EXT`; `E` is the tag's.
    #[inline(always)]
    pub fn extended_extra<E: 'id, const EXT: u8>(
        self,
        tag_field: impl for<'h> FnOnce(&'h T) -> &'h ExtTag<T, E, EXT>,
    ) -> Option<&'id E> {
        const {
            assert!(EXT != 0, "a zeroed record must not read as extended");
            assert!(std::mem::offset_of!(ExtendedRecord<T, E>, base) == 0);
        }
        let base_ref = self.as_ref();
        let tag_ref = tag_field(base_ref);
        check_field_in_holder(base_ref, tag_ref);
        if tag_ref.0 != EXT {
            return None;
        }
        // SAFETY: an `ExtTag<T, E, EXT>` holds `EXT` only where an extended
        // allocator wrote it, into the base `T` heading the complete
        // `ExtendedRecord<T, E>` it allocated, live for `'id`; `self.ptr`
        // heads that allocation with its provenance.
        unsafe { Some(&(*self.ptr.as_ptr().cast::<ExtendedRecord<T, E>>()).extra) }
    }

    #[inline(always)]
    pub fn set_typed_key_prefixed<'t: 'id, P0, P1, P2>(
        self,
        field: impl for<'h> FnOnce(
            &'h T,
        )
            -> &'h crate::typed_key::LengthPrefixedTypedKeyLink<P0, P1, P2>,
        value: Option<crate::typed_key::TypedKeyPrefixed<'t, P0, P1, P2>>,
    ) {
        self.as_in_arena().set_typed_key_prefixed(field, value);
    }

    #[inline(always)]
    pub fn copy_typed_key_prefixed<'t: 'id, S, P0, P1, P2>(
        self,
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
        self.as_in_arena()
            .copy_typed_key_prefixed(dst_field, src, src_field);
    }

    #[inline(always)]
    pub fn copy_link_from<'t: 'id, S, U, K>(
        self,
        dst_field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        src: &'t S,
        src_field: impl for<'h> FnOnce(&'h S) -> &'h crate::arena_link::Link<U, K>,
    ) {
        self.as_in_arena().copy_link_from(dst_field, src, src_field);
    }

    #[inline(always)]
    pub fn set_nullable_array<'t: 'id, U>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::NullableArenaArrayRecord<U>,
        slice: Option<&'t [Option<&'t U>]>,
    ) {
        self.as_in_arena().set_nullable_array(field, slice);
    }

    #[inline(always)]
    pub fn init_parallel_group3<'t: 'id, P, Aux, A: 'id, B: 'id, C: 'id>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
        primary: &'t [&'t P],
        a: Option<crate::arena_slice::ArenaCellSlice<'id, A>>,
        b: Option<crate::arena_slice::ArenaCellSlice<'id, B>>,
        c: Option<crate::arena_slice::ArenaCellSlice<'id, C>>,
    ) {
        self.as_in_arena()
            .init_parallel_group3(field, primary, a, b, c);
    }

    #[inline(always)]
    pub fn try_init_parallel_group3_with<
        P: 'id,
        Aux,
        A: crate::zeroed::Zeroed + 'id,
        B: crate::zeroed::Zeroed + 'id,
        C: crate::zeroed::Zeroed + 'id,
        E: From<BadAlloc>,
    >(
        self,
        arena: MonotonicArena<'id>,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
        count: usize,
        fill: impl FnMut(
            usize,
            crate::arena_slice::ArenaCellSlice<'id, A>,
            crate::arena_slice::ArenaCellSlice<'id, B>,
            crate::arena_slice::ArenaCellSlice<'id, C>,
        ) -> Result<&'id P, E>,
    ) -> Result<(), E> {
        self.as_in_arena()
            .try_init_parallel_group3_with(arena, field, count, fill)
    }

    #[inline(always)]
    pub fn replace_parallel_primary<'t: 'id, P, Aux, A, B, C>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
        primary: &'t [&'t P],
    ) {
        self.as_in_arena().replace_parallel_primary(field, primary);
    }

    #[inline(always)]
    pub fn parallel_a<P, Aux, A: 'id, B, C>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
    ) -> Option<crate::arena_slice::ArenaCellSlice<'id, A>> {
        self.as_in_arena().parallel_a(field)
    }

    #[inline(always)]
    pub fn parallel_b<P, Aux, A, B: 'id, C>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
    ) -> Option<crate::arena_slice::ArenaCellSlice<'id, B>> {
        self.as_in_arena().parallel_b(field)
    }

    #[inline(always)]
    pub fn parallel_c<P, Aux, A, B, C: 'id>(
        self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C>,
    ) -> Option<crate::arena_slice::ArenaCellSlice<'id, C>> {
        self.as_in_arena().parallel_c(field)
    }
}
