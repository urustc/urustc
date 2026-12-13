use super::*;

impl OwnedCsr {
    pub const fn new() -> Self {
        Self {
            targets: Vec::new(),
            offsets: Vec::new(),
            col_bound: INVALID_BOUND,
        }
    }

    #[inline(always)]
    pub fn offsets(&self) -> &[u32] {
        &self.offsets
    }

    #[inline(always)]
    pub fn targets(&self) -> &[u32] {
        &self.targets
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.targets.is_empty()
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.targets.len()
    }

    #[inline(always)]
    pub fn row_count(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    #[inline(always)]
    pub fn col_bound(&self) -> usize {
        self.col_bound as usize
    }

    #[inline(always)]
    pub fn is_committed(&self) -> bool {
        self.col_bound != INVALID_BOUND
    }

    #[inline(always)]
    pub fn clear(&mut self) {
        self.col_bound = INVALID_BOUND;
        self.targets.clear();
        self.offsets.clear();
    }

    /// Assign `rows + 1` zero offsets (leaving the CSR uncommitted until a
    /// builder finishes, preserving exact C++ allocation order).
    #[inline]
    pub fn assign_offsets_zero(&mut self, rows: usize) -> Result<(), BadAlloc> {
        self.col_bound = INVALID_BOUND;
        vector::assign(&mut self.offsets, rows.wrapping_add(1), 0)
    }

    /// Clear `targets` while preserving heap capacity and uncommitted state.
    #[inline(always)]
    pub fn clear_targets(&mut self) {
        self.col_bound = INVALID_BOUND;
        self.targets.clear();
    }

    /// Reserve exact target capacity (preserving C++ `reserve(2 * n)` order).
    #[inline]
    pub fn reserve_targets_exact(&mut self, needed: usize) -> Result<(), BadAlloc> {
        if needed > self.targets.capacity() {
            self.targets
                .try_reserve_exact(needed - self.targets.len())
                .map_err(|_| BadAlloc)?;
        }
        Ok(())
    }

    /// Mark an empty zero-edge CSR (`offsets` all zero, `targets` empty) as valid.
    #[inline]
    pub fn commit_empty(&mut self, rows: usize) -> Result<(), BadAlloc> {
        self.col_bound = INVALID_BOUND;
        vector::assign(&mut self.offsets, rows.wrapping_add(1), 0)?;
        self.targets.clear();
        self.col_bound = 0;
        Ok(())
    }

    /// Number of targets in `row` with a single bounds check.
    #[inline(always)]
    pub fn row_len(&self, row: u32) -> u32 {
        let r = row as usize;
        if r + 1 >= self.offsets.len() {
            index_oob(row, self.offsets.len().saturating_sub(1));
        }
        // SAFETY: `r + 1 < self.offsets.len()` was verified above.
        unsafe {
            self.offsets
                .get_unchecked(r + 1)
                .wrapping_sub(*self.offsets.get_unchecked(r))
        }
    }

    /// Slice of raw targets in `row` with a single bounds check on `row`.
    #[inline(always)]
    pub fn row_slice(&self, row: u32) -> &[u32] {
        let r = row as usize;
        if self.col_bound == INVALID_BOUND || r + 1 >= self.offsets.len() {
            invalid_csr_panic("row_slice on uncommitted or out-of-bounds OwnedCsr");
        }
        // SAFETY: Committed OwnedCsr guarantees `offsets[r] <= offsets[r + 1] <= targets.len()`.
        unsafe {
            let b = *self.offsets.get_unchecked(r) as usize;
            let e = *self.offsets.get_unchecked(r + 1) as usize;
            self.targets.get_unchecked(b..e)
        }
    }

    /// O(1) bind to `(rows, cols)` checking only 2 integers (zero O(V + E) scan).
    #[inline(always)]
    pub fn bind<'a, 'r, 'c>(
        &'a self,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'c>,
    ) -> BoundCsr<'r, 'c, 'a> {
        if self.col_bound == INVALID_BOUND
            || self.offsets.len() != rows.len().wrapping_add(1)
            || (self.col_bound as usize) > cols.len()
        {
            invalid_csr_panic("OwnedCsr::bind shape or bound mismatch");
        }
        // SAFETY: Committed OwnedCsr guarantees every element of `targets` is
        // `< col_bound <= cols.len()`, and `ValidIdx<'c>` is #[repr(transparent)] over u32.
        let targets = unsafe {
            std::slice::from_raw_parts(
                self.targets.as_ptr().cast::<ValidIdx<'c>>(),
                self.targets.len(),
            )
        };
        BoundCsr {
            offsets: &self.offsets,
            targets,
            _row: rows._brand,
        }
    }

    /// O(1) bind exposing both `'edge` index space and [`VerifiedCsr`] (zero scan).
    #[inline(always)]
    pub fn bind_edges<'a, 'r, 'c, R>(
        &'a self,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'c>,
        f: impl for<'s, 'edge> FnOnce(IndexSpace<'edge>, VerifiedCsr<'r, 'edge, 'c, 's>) -> R,
    ) -> R {
        if self.col_bound == INVALID_BOUND
            || self.offsets.len() != rows.len().wrapping_add(1)
            || (self.col_bound as usize) > cols.len()
        {
            invalid_csr_panic("OwnedCsr::bind_edges shape or bound mismatch");
        }
        let offsets: &[u32] = &self.offsets;
        // SAFETY: Committed OwnedCsr guarantees every element of `targets` is
        // `< col_bound <= cols.len()`, and `ValidIdx<'c>` is #[repr(transparent)] over u32.
        let targets = unsafe {
            std::slice::from_raw_parts(
                self.targets.as_ptr().cast::<ValidIdx<'c>>(),
                self.targets.len(),
            )
        };
        IndexSpace::with(targets.len(), |edge_space| {
            f(
                edge_space,
                VerifiedCsr {
                    offsets,
                    targets,
                    _row: rows._brand,
                    _edge: edge_space._brand,
                },
            )
        })
    }

    /// Ensure `offsets` has capacity for `rows + 1` entries using the exact same
    /// allocation request as `assign_offsets_zero`, without zero-filling elements
    /// that a subsequent `build_sequential_pair` overwrites completely.
    #[inline(always)]
    pub fn ensure_offsets_cap(&mut self, rows: usize) -> Result<(), BadAlloc> {
        self.col_bound = INVALID_BOUND;
        vector::clear_and_ensure_exact_cap(&mut self.offsets, rows.wrapping_add(1))
    }

    #[inline(always)]
    pub fn offsets_capacity(&self) -> usize {
        self.offsets.capacity()
    }

    /// Populate two CSR graphs (`self` and `other`) over the same `(rows, cols)`
    /// spaces in a single sequential pass `0..rows.len()`, writing every offset
    /// directly without per-row order checks or fast-path `NO_INDEX` checks.
    ///
    /// Panics before committing if either CSR ends with more than `u32::MAX`
    /// targets.
    #[inline(always)]
    pub fn build_sequential_pair<'r, 'c, E>(
        &mut self,
        other: &mut OwnedCsr,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'c>,
        f: impl FnMut(ValidIdx<'r>, &mut OwnedCsrRow<'c, '_>, &mut OwnedCsrRow<'c, '_>) -> Result<(), E>,
    ) -> Result<(), E> {
        self.build_sequential_pair_within::<{ u32::MAX as usize }, E>(other, rows, cols, f)
    }

    /// [`Self::build_sequential_pair`] committing only CSRs of at most
    /// `MAX_TARGETS` targets; tests inject a small `MAX_TARGETS`.
    #[inline(always)]
    pub(super) fn build_sequential_pair_within<'r, 'c, const MAX_TARGETS: usize, E>(
        &mut self,
        other: &mut OwnedCsr,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'c>,
        mut f: impl FnMut(
            ValidIdx<'r>,
            &mut OwnedCsrRow<'c, '_>,
            &mut OwnedCsrRow<'c, '_>,
        ) -> Result<(), E>,
    ) -> Result<(), E> {
        const { assert!(MAX_TARGETS <= u32::MAX as usize) };
        let n = rows.len();
        if self.offsets.capacity() <= n || other.offsets.capacity() <= n {
            invalid_csr_panic("OwnedCsr::build_sequential_pair requires pre-reserved offsets");
        }
        self.col_bound = INVALID_BOUND;
        other.col_bound = INVALID_BOUND;
        self.offsets.clear();
        other.offsets.clear();
        self.targets.clear();
        other.targets.clear();
        let self_off_ptr = self.offsets.as_mut_ptr();
        let other_off_ptr = other.offsets.as_mut_ptr();
        let mut row_a = OwnedCsrRow {
            targets: &mut self.targets,
            _col: cols._brand,
        };
        let mut row_b = OwnedCsrRow {
            targets: &mut other.targets,
            _col: cols._brand,
        };
        for r in 0..n {
            let a_start = row_a.targets.len() as u32;
            let b_start = row_b.targets.len() as u32;
            // SAFETY: `r < n < capacity()` for both cleared `offsets` buffers;
            // each index `0..=n` is written before `set_len(n + 1)` below.
            unsafe {
                self_off_ptr.add(r).write(a_start);
                other_off_ptr.add(r).write(b_start);
            }
            let idx = ValidIdx {
                raw: r as u32,
                _brand: rows._brand,
            };
            f(idx, &mut row_a, &mut row_b)?;
        }
        // `OwnedCsrRow` only appends, so each row start recorded above is at most
        // the final length; bounding the final lengths makes every `as u32` exact
        // and the committed offsets nondecreasing up to `targets.len()`.
        let (a_len, b_len) = (self.targets.len(), other.targets.len());
        if a_len > MAX_TARGETS || b_len > MAX_TARGETS {
            index_space_too_large(a_len.max(b_len));
        }
        let a_total = a_len as u32;
        let b_total = b_len as u32;
        // SAFETY: `0..n` were written in the loop above and `n < capacity()`, so
        // writing slot `n` initializes all `n + 1` elements of both `offsets` buffers.
        unsafe {
            self_off_ptr.add(n).write(a_total);
            other_off_ptr.add(n).write(b_total);
            self.offsets.set_len(n + 1);
            other.offsets.set_len(n + 1);
        }
        self.col_bound = cols.len() as u32;
        other.col_bound = cols.len() as u32;
        Ok(())
    }

    /// Begin sequential row-by-row population over pre-assigned `offsets` (`rows.len() + 1`)
    /// and cleared `targets`.
    #[inline]
    pub fn begin_sequential<'a, 'r, 'c>(
        &'a mut self,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'c>,
    ) -> OwnedCsrSeq<'r, 'c, 'a> {
        if self.offsets.len() != rows.len().wrapping_add(1) {
            invalid_csr_panic("OwnedCsr::begin_sequential requires pre-assigned offsets");
        }
        self.col_bound = INVALID_BOUND;
        self.targets.clear();
        OwnedCsrSeq {
            row_len: rows.len(),
            col_len: cols.len() as u32,
            next_row: 0,
            csr: self,
            _row: rows._brand,
            _col: cols._brand,
        }
    }

    /// Build `self` as the exact transpose of `src` (`src` rows become `self` targets,
    /// `src` targets become `self` rows), preserving C++'s exact allocation order
    /// (`offsets`, `scratch`, `targets`) with zero bounds checks in the hot loops.
    #[inline(always)]
    pub fn build_transpose(
        &mut self,
        src: &OwnedCsr,
        scratch: &mut Vec<u32>,
    ) -> Result<(), BadAlloc> {
        if src.col_bound == INVALID_BOUND || src.offsets.is_empty() {
            invalid_csr_panic("OwnedCsr::build_transpose on uncommitted source");
        }
        let src_rows = src.row_count();
        let cols = src.col_bound as usize;
        if src_rows >= NO_INDEX as usize {
            index_space_too_large(src_rows);
        }
        self.col_bound = INVALID_BOUND;
        vector::assign(&mut self.offsets, cols.wrapping_add(1), 0)?;
        {
            // SAFETY: `vector::assign` just set `self.offsets.len() == cols + 1`.
            let offsets = unsafe { self.offsets.get_unchecked_mut(..=cols) };
            for &t in &src.targets {
                debug_assert!((t as usize) < cols);
                // SAFETY: Committed `src` guarantees every target `< cols`, so `t + 1 <= cols`.
                let slot = unsafe { offsets.get_unchecked_mut(t as usize + 1) };
                *slot = slot.wrapping_add(1);
            }
            // SAFETY: `offsets.len() == cols + 1 >= 1`.
            let mut prefix = unsafe { *offsets.get_unchecked(0) };
            // SAFETY: `offsets.len() == cols + 1 >= 1`, so `1..` is in bounds.
            for slot in unsafe { offsets.get_unchecked_mut(1..) } {
                prefix = prefix.wrapping_add(*slot);
                *slot = prefix;
            }
            // SAFETY: `cols <= offsets.len()`.
            sequence::assign(scratch, unsafe { offsets.get_unchecked(..cols) })?;
        }
        let total = src.targets.len();
        vector::clear_and_ensure_exact_cap(&mut self.targets, total)?;
        debug_assert_eq!(self.offsets[cols] as usize, total);
        // SAFETY: `sequence::assign` just set `scratch.len() == cols`.
        let fill = unsafe { scratch.get_unchecked_mut(..cols) };
        let dst_ptr = self.targets.as_mut_ptr();
        for r in 0..src_rows {
            // SAFETY: Committed `src` guarantees `r + 1 < src.offsets.len()` and
            // `src.offsets[r] <= src.offsets[r + 1] <= src.targets.len()`.
            let row = unsafe {
                let b = *src.offsets.get_unchecked(r) as usize;
                let e = *src.offsets.get_unchecked(r + 1) as usize;
                src.targets.get_unchecked(b..e)
            };
            for &t in row {
                debug_assert!((t as usize) < cols);
                // SAFETY: Every `t < cols` appears exactly `self.offsets[t + 1] - self.offsets[t]`
                // times across all rows of `src`, so `fill[t]` advances monotonically within
                // `[self.offsets[t]..self.offsets[t + 1]) <= total <= self.targets.capacity()`,
                // writing every slot `0..total` exactly once.
                unsafe {
                    let next = fill.get_unchecked_mut(t as usize);
                    let at = *next as usize;
                    *next = next.wrapping_add(1);
                    debug_assert!(at < total);
                    dst_ptr.add(at).write(r as u32);
                }
            }
        }
        // SAFETY: Every element `0..total` was initialized exactly once above and
        // `total <= self.targets.capacity()`.
        unsafe { self.targets.set_len(total) };
        self.col_bound = src_rows as u32;
        Ok(())
    }

    /// Compact rows in place, dropping every row `b` where `dead[b] != 0`, matching
    /// `CfgCleanup::drop_blocks` bit-for-bit while preserving the committed invariant.
    #[inline(always)]
    pub fn compact_rows(&mut self, dead: &[u8]) {
        if self.col_bound == INVALID_BOUND || self.offsets.is_empty() {
            invalid_csr_panic("OwnedCsr::compact_rows on uncommitted CSR");
        }
        let n = self.row_count();
        if dead.len() < n {
            slice_too_short(dead.len(), n);
        }
        let mut out = 0usize;
        for b in 0..n {
            // SAFETY: `b + 1 <= n < self.offsets.len()`, `b < n <= dead.len()`, and
            // committed CSR guarantees `s0 <= s1 <= self.targets.len()` with `out <= s0`.
            let (s0, s1, is_dead) = unsafe {
                let s0 = *self.offsets.get_unchecked(b) as usize;
                let s1 = *self.offsets.get_unchecked(b + 1) as usize;
                *self.offsets.get_unchecked_mut(b) = out as u32;
                (s0, s1, *dead.get_unchecked(b) != 0)
            };
            if is_dead {
                continue;
            }
            let len = s1 - s0;
            if len > 0 {
                if out != s0 {
                    // Copy in-place with an explicit loop rather than `copy_within`:
                    // CFG rows typically have 1-2 edges and calling memmove per block
                    // adds substantial call overhead.
                    for k in s0..s1 {
                        // SAFETY: `out <= s0 <= k < s1 <= self.targets.len()`.
                        unsafe {
                            let v = *self.targets.get_unchecked(k);
                            *self.targets.get_unchecked_mut(out) = v;
                        }
                        out += 1;
                    }
                } else {
                    out += len;
                }
            }
        }
        self.offsets[n] = out as u32;
        self.targets.truncate(out);
    }

    /// Compact two same-row-count CSRs and update per-row `flags` in a single pass
    /// over `0..n`, matching `CfgCleanup::drop_blocks` bit-for-bit.
    #[inline(always)]
    pub fn compact_pair_with_flags(
        a: &mut OwnedCsr,
        b: &mut OwnedCsr,
        flags: &mut [u8],
        clear_flag: u8,
        dead: &[u8],
    ) {
        if a.col_bound == INVALID_BOUND
            || b.col_bound == INVALID_BOUND
            || a.offsets.is_empty()
            || a.offsets.len() != b.offsets.len()
        {
            invalid_csr_panic("OwnedCsr::compact_pair_with_flags shape mismatch");
        }
        let n = a.row_count();
        if flags.len() < n || dead.len() < n {
            slice_too_short(flags.len().min(dead.len()), n);
        }
        let mut out_a = 0usize;
        if b.targets.is_empty() {
            for row in 0..n {
                // SAFETY: `row + 1 <= n < a.offsets.len()`, `row < n <= flags.len(), dead.len()`,
                // and committed `a` satisfies `0 <= out_a <= a0 <= a1 <= a.targets.len()`.
                let (a0, a1, is_dead) = unsafe {
                    let a0 = *a.offsets.get_unchecked(row) as usize;
                    let a1 = *a.offsets.get_unchecked(row + 1) as usize;
                    *a.offsets.get_unchecked_mut(row) = out_a as u32;
                    let is_dead = *dead.get_unchecked(row) != 0;
                    if is_dead {
                        *flags.get_unchecked_mut(row) = 0;
                    } else {
                        *flags.get_unchecked_mut(row) &= !clear_flag;
                    }
                    (a0, a1, is_dead)
                };
                if is_dead {
                    continue;
                }
                if a1 > a0 {
                    if out_a != a0 {
                        for k in a0..a1 {
                            // SAFETY: `out_a <= a0 <= k < a1 <= a.targets.len()`.
                            unsafe {
                                let v = *a.targets.get_unchecked(k);
                                *a.targets.get_unchecked_mut(out_a) = v;
                            }
                            out_a += 1;
                        }
                    } else {
                        out_a += a1 - a0;
                    }
                }
            }
            a.offsets[n] = out_a as u32;
            a.targets.truncate(out_a);
            return;
        }
        let mut out_b = 0usize;
        for row in 0..n {
            // SAFETY: `row + 1 <= n < offsets.len()` for both committed CSRs,
            // `row < n <= flags.len(), dead.len()`, and committed CSRs satisfy
            // `0 <= out <= s0 <= s1 <= targets.len()`.
            let (a0, a1, b0, b1, is_dead) = unsafe {
                let a0 = *a.offsets.get_unchecked(row) as usize;
                let a1 = *a.offsets.get_unchecked(row + 1) as usize;
                let b0 = *b.offsets.get_unchecked(row) as usize;
                let b1 = *b.offsets.get_unchecked(row + 1) as usize;
                *a.offsets.get_unchecked_mut(row) = out_a as u32;
                *b.offsets.get_unchecked_mut(row) = out_b as u32;
                let is_dead = *dead.get_unchecked(row) != 0;
                if is_dead {
                    *flags.get_unchecked_mut(row) = 0;
                } else {
                    *flags.get_unchecked_mut(row) &= !clear_flag;
                }
                (a0, a1, b0, b1, is_dead)
            };
            if is_dead {
                continue;
            }
            if a1 > a0 {
                if out_a != a0 {
                    for k in a0..a1 {
                        // SAFETY: `out_a <= a0 <= k < a1 <= a.targets.len()`.
                        unsafe {
                            let v = *a.targets.get_unchecked(k);
                            *a.targets.get_unchecked_mut(out_a) = v;
                        }
                        out_a += 1;
                    }
                } else {
                    out_a += a1 - a0;
                }
            }
            if b1 > b0 {
                if out_b != b0 {
                    for k in b0..b1 {
                        // SAFETY: `out_b <= b0 <= k < b1 <= b.targets.len()`.
                        unsafe {
                            let v = *b.targets.get_unchecked(k);
                            *b.targets.get_unchecked_mut(out_b) = v;
                        }
                        out_b += 1;
                    }
                } else {
                    out_b += b1 - b0;
                }
            }
        }
        a.offsets[n] = out_a as u32;
        b.offsets[n] = out_b as u32;
        a.targets.truncate(out_a);
        b.targets.truncate(out_b);
    }

    /// Build `self` in place as the children CSR of `parents` visited in `order`
    /// (matching `build_dom_children` exact allocation order with zero per-edge
    /// bounds checks and zero post-build verification scan).
    ///
    /// Panics if `order` has more than `u32::MAX` entries (a per-parent `u32`
    /// count could wrap).
    #[inline(always)]
    pub fn build_from_opt_parents<'b>(
        &mut self,
        blks: IndexSpace<'b>,
        order: &[ValidIdx<'b>],
        parents: DenseSlice<'b, '_, OptIdx<'b>>,
    ) -> Result<(), BadAlloc> {
        self.build_from_opt_parents_within::<{ u32::MAX as usize }>(blks, order, parents)
    }

    /// [`Self::build_from_opt_parents`] with `order.len() <= MAX_ORDER` checked;
    /// tests inject a small `MAX_ORDER`.
    #[inline(always)]
    pub(super) fn build_from_opt_parents_within<'b, const MAX_ORDER: usize>(
        &mut self,
        blks: IndexSpace<'b>,
        order: &[ValidIdx<'b>],
        parents: DenseSlice<'b, '_, OptIdx<'b>>,
    ) -> Result<(), BadAlloc> {
        const { assert!(MAX_ORDER <= u32::MAX as usize) };
        // Every per-parent count below is at most `order.len()`, so with this
        // bound no `u32` count wraps and the second pass writes exactly `total`
        // slots.
        if order.len() > MAX_ORDER {
            index_space_too_large(order.len());
        }
        let n = blks.len();
        self.col_bound = INVALID_BOUND;
        vector::assign(&mut self.offsets, n.wrapping_add(1), 0)?;
        {
            let offsets = &mut self.offsets[..=n];
            for &b in order {
                if let Some(p) = parents[b].get() {
                    debug_assert!(p.usize() < n);
                    // SAFETY: `p` is branded by `blks` (`p < n`), so `p + 1 <= n < offsets.len()`.
                    let slot = unsafe { offsets.get_unchecked_mut(p.usize() + 1) };
                    *slot = slot.wrapping_add(1);
                }
            }
            let mut prefix = offsets[0];
            for slot in &mut offsets[1..] {
                let Some(next) = prefix.checked_add(*slot) else {
                    invalid_csr_panic("OwnedCsr::build_from_opt_parents overflowed u32");
                };
                prefix = next;
                *slot = prefix;
            }
        }
        let total = self.offsets[n] as usize;
        vector::assign(&mut self.targets, total, 0)?;
        {
            let offsets = &mut self.offsets[..=n];
            let targets = &mut self.targets[..total];
            for &b in order {
                if let Some(p) = parents[b].get() {
                    debug_assert!(p.usize() < n);
                    // SAFETY: `order` and `parents` are immutable across both passes, so every
                    // `p < n` occurs the exact number of times counted above (no count wrapped:
                    // each is at most `order.len() <= u32::MAX`), advancing `offsets[p]`
                    // monotonically within `[old_offsets[p]..old_offsets[p + 1]) <= total`.
                    unsafe {
                        let cursor = offsets.get_unchecked_mut(p.usize());
                        let at = *cursor as usize;
                        *cursor = cursor.wrapping_add(1);
                        debug_assert!(at < total);
                        *targets.get_unchecked_mut(at) = b.raw();
                    }
                }
            }
        }
        self.offsets.copy_within(..n, 1);
        self.offsets[0] = 0;
        self.col_bound = n as u32;
        Ok(())
    }

    /// Build `self` in place with zero extra `fill` allocation (matching `build_dom_children`):
    /// `count_edges` increments per-row counts in `counts[r]`, then `fill_edges` calls
    /// `writer.put(r, c)` for each edge.
    #[inline]
    pub fn build_counted_inplace<'r, 'c, E>(
        &mut self,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'c>,
        count_edges: impl FnOnce(&mut DenseSliceMut<'r, '_, u32>),
        fill_edges: impl FnOnce(&mut OwnedCsrInplaceWriter<'r, 'c, '_>) -> Result<(), E>,
    ) -> Result<(), E>
    where
        E: From<BadAlloc>,
    {
        let n = rows.len();
        self.col_bound = INVALID_BOUND;
        vector::assign(&mut self.offsets, n.wrapping_add(1), 0)?;
        {
            let mut counts = DenseSliceMut {
                data: &mut self.offsets[1..=n],
                _brand: rows._brand,
            };
            count_edges(&mut counts);
        }
        let mut prefix = self.offsets[0];
        for slot in &mut self.offsets[1..=n] {
            let Some(next) = prefix.checked_add(*slot) else {
                invalid_csr_panic("OwnedCsr::build_counted_inplace overflowed u32");
            };
            prefix = next;
            *slot = prefix;
        }
        let total = prefix as usize;
        if total > 0 && cols.is_empty() {
            invalid_csr_panic("non-empty CSR cannot target empty column space");
        }
        vector::assign(&mut self.targets, total, 0)?;
        {
            let mut writer = OwnedCsrInplaceWriter {
                offsets: &mut self.offsets[..=n],
                targets: &mut self.targets[..total],
                _row: rows._brand,
                _col: cols._brand,
            };
            fill_edges(&mut writer)?;
        }
        // Verify offsets[0..n] remained nondecreasing and ends at `total` before shifting.
        if n > 0 {
            let mut prev = self.offsets[0];
            for &v in &self.offsets[1..n] {
                if v < prev {
                    invalid_csr_panic("OwnedCsr::build_counted_inplace offsets corrupted");
                }
                prev = v;
            }
            if prev as usize != total {
                invalid_csr_panic("OwnedCsr::build_counted_inplace row count mismatch");
            }
        }
        self.offsets.copy_within(..n, 1);
        self.offsets[0] = 0;
        self.col_bound = cols.len() as u32;
        Ok(())
    }

    /// Build `self` using a caller-supplied `scratch` vector for fill cursors
    /// (matching `build_handler_predecessors` exact allocation order).
    #[inline]
    pub fn build_counted_with_scratch<'r, 'c, E>(
        &mut self,
        rows: IndexSpace<'r>,
        cols: IndexSpace<'c>,
        scratch: &mut Vec<u32>,
        count_edges: impl FnOnce(&mut DenseSliceMut<'r, '_, u32>),
        before_scratch_assign: impl FnOnce(),
        fill_edges: impl FnOnce(&mut OwnedCsrScratchWriter<'r, 'c, '_>) -> Result<(), E>,
    ) -> Result<(), E>
    where
        E: From<BadAlloc>,
    {
        let n = rows.len();
        self.col_bound = INVALID_BOUND;
        vector::assign(&mut self.offsets, n.wrapping_add(1), 0)?;
        {
            let mut counts = DenseSliceMut {
                data: &mut self.offsets[1..=n],
                _brand: rows._brand,
            };
            count_edges(&mut counts);
        }
        let mut prefix = self.offsets[0];
        for slot in &mut self.offsets[1..=n] {
            let Some(next) = prefix.checked_add(*slot) else {
                invalid_csr_panic("OwnedCsr::build_counted_with_scratch overflowed u32");
            };
            prefix = next;
            *slot = prefix;
        }
        let total = prefix as usize;
        if total > 0 && cols.is_empty() {
            invalid_csr_panic("non-empty CSR cannot target empty column space");
        }
        vector::assign(&mut self.targets, total, 0)?;
        before_scratch_assign();
        sequence::assign(scratch, &self.offsets[..n])?;
        let fill = &mut scratch[..n];
        {
            let mut writer = OwnedCsrScratchWriter {
                offsets: &self.offsets[..=n],
                fill,
                targets: &mut self.targets[..total],
                _row: rows._brand,
                _col: cols._brand,
            };
            fill_edges(&mut writer)?;
        }
        for (r, &end) in fill[..n].iter().enumerate() {
            if end != self.offsets[r + 1] {
                invalid_csr_panic("OwnedCsr::build_counted_with_scratch row underfilled");
            }
        }
        self.col_bound = cols.len() as u32;
        Ok(())
    }

    /// Build a pair of CSRs (`succ` and `pred`) simultaneously from a raw edge list,
    /// matching `build_cfg_edges` exact allocation order (`succ.offsets`, `pred.offsets`,
    /// `succ.targets`, `pred.targets`, `scratch`).
    ///
    /// Panics if `edges` has more than `u32::MAX` entries (a `u32` count or
    /// offset could wrap).
    #[inline(always)]
    pub fn build_pair_from_edges<'b>(
        succ: &mut OwnedCsr,
        pred: &mut OwnedCsr,
        blks: IndexSpace<'b>,
        edges: &[(u32, u32)],
        scratch: &mut Vec<u32>,
    ) -> Result<(), BadAlloc> {
        Self::build_pair_from_edges_within::<{ u32::MAX as usize }>(
            succ, pred, blks, edges, scratch,
        )
    }

    /// [`Self::build_pair_from_edges`] with `edges.len() <= MAX_EDGES` checked;
    /// tests inject a small `MAX_EDGES`.
    #[inline(always)]
    pub(super) fn build_pair_from_edges_within<'b, const MAX_EDGES: usize>(
        succ: &mut OwnedCsr,
        pred: &mut OwnedCsr,
        blks: IndexSpace<'b>,
        edges: &[(u32, u32)],
        scratch: &mut Vec<u32>,
    ) -> Result<(), BadAlloc> {
        const { assert!(MAX_EDGES <= u32::MAX as usize) };
        // Every per-row count and every prefix sum below is at most
        // `edges.len()`, so with this bound no `u32` wraps and both CSRs end
        // with `offsets[n] == targets.len()`.
        if edges.len() > MAX_EDGES {
            index_space_too_large(edges.len());
        }
        let n = blks.len();
        succ.col_bound = INVALID_BOUND;
        pred.col_bound = INVALID_BOUND;
        vector::assign(&mut succ.offsets, n.wrapping_add(1), 0)?;
        vector::assign(&mut pred.offsets, n.wrapping_add(1), 0)?;
        for &(from, to) in edges {
            let f = blks.expect(from).usize();
            let t = blks.expect(to).usize();
            succ.offsets[f + 1] = succ.offsets[f + 1].wrapping_add(1);
            pred.offsets[t + 1] = pred.offsets[t + 1].wrapping_add(1);
        }
        for b in 0..n {
            succ.offsets[b + 1] = succ.offsets[b + 1].wrapping_add(succ.offsets[b]);
            pred.offsets[b + 1] = pred.offsets[b + 1].wrapping_add(pred.offsets[b]);
        }
        vector::resize(&mut succ.targets, edges.len(), 0)?;
        vector::resize(&mut pred.targets, edges.len(), 0)?;
        vector::assign_copy(scratch, &succ.offsets)?;
        for &(from, to) in edges {
            let at = scratch[from as usize];
            scratch[from as usize] = at.wrapping_add(1);
            succ.targets[at as usize] = to;
        }
        vector::assign_copy(scratch, &pred.offsets)?;
        for &(from, to) in edges {
            let at = scratch[to as usize];
            scratch[to as usize] = at.wrapping_add(1);
            pred.targets[at as usize] = from;
        }
        succ.col_bound = n as u32;
        pred.col_bound = n as u32;
        Ok(())
    }
}
