use super::*;

impl<'out, T> DraftView<'out, T> {
    /// Borrow an `'out`-lived record as `&'out DraftView<'out, T>`.
    #[inline(always)]
    pub const fn from_ref(value: &'out T) -> &'out Self {
        // SAFETY: `DraftView<'out, T>` is `#[repr(transparent)]` over `T`, and
        // every link/slice inside `&'out T` outlives `'out`.
        unsafe { &*std::ptr::from_ref(value).cast::<Self>() }
    }

    #[inline(always)]
    pub const fn get(&self) -> &T {
        &self.value
    }

    #[inline(always)]
    pub fn link_ref<U, K>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
    ) -> Option<&'out U> {
        let slot = project_view_field(&self.value, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // any non-null target in `Link<U>` is live, unmoved, and shareable for
        // `'out`.
        unsafe { slot.ptr().as_ref() }
    }

    #[inline(always)]
    pub fn link_handle<U>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U>,
    ) -> Option<crate::derived::GraphRef<'out, U>>
    where
        U: crate::arena_link::LinkTarget<Reach = crate::arena_link::reach::Whole>,
    {
        let slot = project_view_field(&self.value, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // any non-null target in `Link<U>` is a live graph record with
        // whole-record provenance for `'out`.
        unsafe { crate::derived::GraphRef::from_nullable(slot.ptr()) }
    }

    #[inline(always)]
    pub fn link_node<U>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U>,
    ) -> Option<Node<'out, U>>
    where
        U: crate::arena_link::LinkTarget<Reach = crate::arena_link::reach::Whole>,
    {
        let slot = project_view_field(&self.value, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // any non-null target in `Link<U>` is a linked AST node with
        // whole-record provenance for `'out`.
        unsafe { Node::from_nullable(slot.ptr()) }
    }

    #[inline(always)]
    pub fn link_ref_node<U, K>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
    ) -> Option<RefNode<'out, U>> {
        self.link_ref(field).map(RefNode::from_ref)
    }

    /// Store an optional linked AST [`Node<'t, U>`] (`'t: 'out`) into a direct
    /// [`Link<U>`] member of this `'out` view, preserving full derived-node
    /// provenance.
    #[inline(always)]
    pub fn set_link_node<'t: 'out, U, K>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::Link<U, K>,
        target: Option<Node<'t, U>>,
    ) {
        let slot = project_view_field(&self.value, field);
        let target_ptr = target.map_or(std::ptr::null(), |n| n.as_ptr().cast_const());
        // SAFETY: `slot` lies physically inside this `'out`-branded view, and
        // `target` is null or a linked AST node outliving `'t: 'out` with full
        // whole-record provenance.
        unsafe { slot.set(target_ptr) };
    }

    #[inline(always)]
    pub fn identity_ref<U>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::IdentityLink<U>,
    ) -> Option<&'out U> {
        let slot = project_view_field(&self.value, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // any non-null target in `IdentityLink<U>` is live and shareable for
        // `'out`.
        unsafe { slot.ptr().as_ref() }
    }

    #[inline(always)]
    pub fn value_link_ref<U, K>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::ValueLink<U, K>,
    ) -> Option<&'out U> {
        let slot = project_view_field(&self.value, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // any non-null target in `ValueLink<U>` is live and shareable for
        // `'out`.
        unsafe { slot.ptr().as_ref() }
    }

    #[inline(always)]
    pub fn value_link_handle<U>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_link::ValueLink<U>,
    ) -> Option<crate::derived::GraphRef<'out, U>>
    where
        U: crate::arena_link::LinkTarget<Reach = crate::arena_link::reach::Whole>,
    {
        let slot = project_view_field(&self.value, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // any non-null target in `ValueLink<U>` is a live graph record with
        // whole-record provenance for `'out`.
        unsafe { crate::derived::GraphRef::from_nullable(slot.ptr()) }
    }

    #[inline(always)]
    pub fn opt_child<E>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptChild<E>,
    ) -> Option<Node<'out, E>> {
        let slot = project_view_field(&self.value, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // any non-null target in `OptChild<E>` is a linked AST node with
        // whole-record provenance for `'out`.
        unsafe { Node::from_nullable(slot.ptr()) }
    }

    #[inline(always)]
    pub fn opt_child_nodes<E>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::OptChildList<E>,
    ) -> &'out [Option<Node<'out, E>>] {
        const {
            assert!(
                size_of::<OptChild<E>>() == size_of::<Option<Node<'_, E>>>()
                    && align_of::<OptChild<E>>() == align_of::<Option<Node<'_, E>>>()
            );
        }
        let slot = project_view_field(&self.value, field);
        let len = slot.len() as usize;
        if len == 0 {
            return &[];
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view; its
        // non-empty array and linked children live for `'out`, and `OptChild<E>`
        // has the exact nullable-pointer layout of `Option<Node<'out, E>>`.
        unsafe { std::slice::from_raw_parts(slot.as_ptr().cast::<Option<Node<'out, E>>>(), len) }
    }

    #[inline(always)]
    pub fn opt_child_cell_nodes<E>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::OptChildListCell<E>,
    ) -> &'out [Option<Node<'out, E>>] {
        const {
            assert!(
                size_of::<OptChild<E>>() == size_of::<Option<Node<'_, E>>>()
                    && align_of::<OptChild<E>>() == align_of::<Option<Node<'_, E>>>()
            );
        }
        let slot = project_view_field(&self.value, field);
        // SAFETY: snapshot the current handle once; by `OptChildListCell`'s
        // contract any array installed stays allocated, in place, and unchanged
        // for `'out`.
        let raw = unsafe { slot.slice() };
        if raw.empty() {
            return &[];
        }
        // SAFETY: `raw` is non-empty and its array + linked children live for
        // `'out`; `Option<Node<'out, E>>` has the exact layout of `*mut E`.
        unsafe {
            std::slice::from_raw_parts(
                raw.as_ptr().cast::<Option<Node<'out, E>>>(),
                raw.len() as usize,
            )
        }
    }

    #[inline(always)]
    pub fn opt_ref<E>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptRef<E>,
    ) -> Option<RefNode<'out, E>> {
        let slot = project_view_field(&self.value, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // any non-null target in `OptRef<E>` is a live immutable `E` for `'out`.
        unsafe { RefNode::from_nullable(slot.ptr()) }
    }

    #[inline(always)]
    pub fn opt_ident<I>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h OptIdent<I>,
    ) -> Option<&'out I> {
        let slot = project_view_field(&self.value, field);
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // any non-null target in `OptIdent<I>` is a live immutable `I` for `'out`.
        unsafe { slot.ptr().as_ref() }
    }

    #[inline(always)]
    pub fn list_slice<U>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::ListLink<U>,
    ) -> &'out [U] {
        let slot = project_view_field(&self.value, field);
        let len = slot.len() as usize;
        if len == 0 {
            return &[];
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // its non-empty element array stays allocated and shareable for `'out`.
        unsafe { std::slice::from_raw_parts(slot.as_ptr(), len) }
    }

    #[inline(always)]
    pub fn packed_cell_slice<U, Aux>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h crate::arena_slice::PackedCellSlice<U, Aux>,
    ) -> &'out [U] {
        let slot = project_view_field(&self.value, field);
        let len = slot.len() as usize;
        if len == 0 {
            return &[];
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view;
        // `len > 0` guarantees `as_ptr()` addresses `len` initialized `U`
        // elements living for `'out`.
        unsafe { std::slice::from_raw_parts(slot.as_ptr(), len) }
    }

    #[inline(always)]
    pub fn split_a<H1, H2, A, N1, N2, N3, N4>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
    ) -> Option<&'out A> {
        let slot = project_view_field(&self.value, field);
        if slot.arm != TAGGED_ARM_A {
            return None;
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view, so
        // arm-A target lives for `'out`.
        unsafe { slot.ptr.cast::<A>().as_ref() }
    }

    #[inline(always)]
    pub fn split_n1<H1, H2, A, N1, N2, N3, N4>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
    ) -> Option<Node<'out, N1>> {
        let slot = project_view_field(&self.value, field);
        if slot.arm != TAGGED_ARM_N1 {
            return None;
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view.
        unsafe { Node::from_nullable(slot.ptr.cast::<N1>()) }
    }

    #[inline(always)]
    pub fn split_n2<H1, H2, A, N1, N2, N3, N4>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
    ) -> Option<Node<'out, N2>> {
        let slot = project_view_field(&self.value, field);
        if slot.arm != TAGGED_ARM_N2 {
            return None;
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view.
        unsafe { Node::from_nullable(slot.ptr.cast::<N2>()) }
    }

    #[inline(always)]
    pub fn split_r1<H1, H2, A, N1, N2, N3, N4>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
    ) -> Option<RefNode<'out, N1>> {
        let slot = project_view_field(&self.value, field);
        if slot.arm != TAGGED_ARM_N1 {
            return None;
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view.
        unsafe { RefNode::from_nullable(slot.ptr.cast::<N1>()) }
    }

    #[inline(always)]
    pub fn split_r3<H1, H2, A, N1, N2, N3, N4>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
    ) -> Option<RefNode<'out, N3>> {
        let slot = project_view_field(&self.value, field);
        if slot.arm != TAGGED_ARM_N3 {
            return None;
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view.
        unsafe { RefNode::from_nullable(slot.ptr.cast::<N3>()) }
    }

    #[inline(always)]
    pub fn split_r4<H1, H2, A, N1, N2, N3, N4>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrSplit<H1, H2, A, N1, N2, N3, N4>,
    ) -> Option<RefNode<'out, N4>> {
        let slot = project_view_field(&self.value, field);
        if slot.arm != TAGGED_ARM_N4 {
            return None;
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view.
        unsafe { RefNode::from_nullable(slot.ptr.cast::<N4>()) }
    }

    #[inline(always)]
    pub fn tail_a<H, Tail, A, N1, N2, N3, N4>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
    ) -> Option<&'out A> {
        let slot = project_view_field(&self.value, field);
        if slot.arm != TAGGED_ARM_A {
            return None;
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view.
        unsafe { slot.ptr.cast::<A>().as_ref() }
    }

    #[inline(always)]
    pub fn tail_r1<H, Tail, A, N1, N2, N3, N4>(
        &self,
        field: impl for<'h> FnOnce(&'h T) -> &'h TaggedPtrTail<H, Tail, A, N1, N2, N3, N4>,
    ) -> Option<RefNode<'out, N1>> {
        let slot = project_view_field(&self.value, field);
        if slot.arm != TAGGED_ARM_N1 {
            return None;
        }
        // SAFETY: `slot` lies physically inside this `'out`-branded view.
        unsafe { RefNode::from_nullable(slot.ptr.cast::<N1>()) }
    }
}
