use super::machine_register_pressure_h::PressureTree;
use crate::compat::indexed::BinaryTreeSpace;
use crate::compat::{BadAlloc, vector};

impl PressureTree {
    #[inline]
    pub fn covers(&self, slot: u32) -> bool {
        (slot as usize) < self.size_
    }

    pub fn build(&mut self, base: &[i32]) -> Result<(), BadAlloc> {
        self.size_ = 1;
        while self.size_ < base.len() {
            self.size_ <<= 1;
        }
        crate::compat::cpp_try!(vector::assign(&mut self.max_, 2 * self.size_, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.add_, 2 * self.size_, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.cover_, 2 * self.size_, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.below_, 2 * self.size_, 0));
        let size = self.size_;
        let max = self.max_.as_mut_slice();
        let (mut unbuilt, mut children) = max.split_at_mut(size);
        children[..base.len()].copy_from_slice(base);
        // Each level's nodes get one adjacent pair from the level below.
        // Walking the levels and their pairs backward preserves the descending
        // parent indices of the original pass.
        while unbuilt.len() > 1 {
            let (earlier, parents) = unbuilt.split_at_mut(unbuilt.len() / 2);
            let (pairs, _) = children.as_chunks::<2>();
            for (parent, &[left, right]) in parents.iter_mut().zip(pairs).rev() {
                *parent = if left > right { left } else { right };
            }
            children = parents;
            unbuilt = earlier;
        }
        Ok(())
    }
    #[inline]
    pub fn max(&self, first: u32, last: u32) -> i32 {
        if let Some(value) = BinaryTreeSpace::try_with_pair_bounds(
            self.size_,
            &self.max_,
            &self.add_,
            first,
            last,
            |mut range, mut la, mut ra, max, add| {
                let none = i32::MIN / 2;
                let (mut left, mut right) = (none, none);
                while let Some((l_node, r_node)) = range.step() {
                    if let Some(l) = l_node {
                        let value = max[l];
                        if value > left {
                            left = value;
                        }
                    }
                    if let Some(r) = r_node {
                        let value = max[r];
                        if value > right {
                            right = value;
                        }
                    }
                    let la_idx = la.step_up();
                    let ra_idx = ra.step_up();
                    if la.is_nonzero() && left != none {
                        left += add[la_idx];
                    }
                    if ra.is_nonzero() && right != none {
                        right += add[ra_idx];
                    }
                }
                while la.gt_root() && left != none {
                    left += add[la.step_up()];
                }
                while ra.gt_root() && right != none {
                    right += add[ra.step_up()];
                }
                if left > right { left } else { right }
            },
        ) {
            return value;
        }
        self.query(1, 0, self.size_ - 1, first as usize, last as usize)
    }
    /// The C++ definition lives in its own translation unit and is called,
    /// not inlined, by the register chooser; this entry keeps that call
    /// structure where the surrounding loop is short of registers.
    #[inline(never)]
    pub fn max_call(&self, first: u32, last: u32) -> i32 {
        self.max(first, last)
    }
    #[inline]
    pub fn add(&mut self, first: u32, last: u32, delta: i32, regs: u32) {
        if BinaryTreeSpace::try_with_quad_parents_mut(
            self.size_,
            (&mut self.max_, &mut self.add_),
            (&mut self.cover_, &mut self.below_),
            first,
            last,
            |mut range, mut left, mut right, mut max, mut add, mut cover, mut below| {
                while let Some((l_node, r_node)) = range.step() {
                    if let Some(l) = l_node {
                        max[l] += delta;
                        add[l] += delta;
                        cover[l] |= regs;
                        below[l] |= regs;
                    }
                    if let Some(r) = r_node {
                        max[r] += delta;
                        add[r] += delta;
                        cover[r] |= regs;
                        below[r] |= regs;
                    }
                }
                macro_rules! pull {
                    ($node:expr) => {{
                        let node = $node;
                        let n = node.node();
                        let lc = node.left_child();
                        let rc = node.right_child();
                        max[n] = max[lc].max(max[rc]) + add[n];
                        below[n] = below[lc] | below[rc] | cover[n];
                    }};
                }
                while left != right {
                    pull!(left);
                    pull!(right);
                    left = left.parent();
                    right = right.parent();
                }
                while left.is_nonzero() {
                    pull!(left);
                    left = left.parent();
                }
            },
        )
        .is_some()
        {
            return;
        }
        self.update(
            1,
            (0, self.size_ - 1),
            (first as usize, last as usize),
            delta,
            regs,
        );
    }
    pub fn build_regs(&mut self, slots: usize) -> Result<(), BadAlloc> {
        self.size_ = 1;
        while self.size_ < slots {
            self.size_ <<= 1;
        }
        crate::compat::cpp_try!(vector::assign(&mut self.cover_, 2 * self.size_, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.below_, 2 * self.size_, 0));
        Ok(())
    }

    #[inline]
    pub fn add_regs(&mut self, first: u32, mut last: u32, regs: u32) {
        if first > last {
            return;
        }
        if last as usize >= self.size_ {
            last = (self.size_ - 1) as u32;
        }
        if BinaryTreeSpace::try_with_pair_parents_mut(
            self.size_,
            &mut self.cover_,
            &mut self.below_,
            first,
            last,
            |mut range, mut left, mut right, mut cover, mut below| {
                while let Some((l_node, r_node)) = range.step() {
                    if let Some(l) = l_node {
                        cover[l] |= regs;
                        below[l] |= regs;
                    }
                    if let Some(r) = r_node {
                        cover[r] |= regs;
                        below[r] |= regs;
                    }
                }
                while left.is_nonzero() {
                    below[left.node()] |= regs;
                    left = left.parent();
                }
                while right.is_nonzero() {
                    below[right.node()] |= regs;
                    right = right.parent();
                }
            },
        )
        .is_none()
        {
            self.add_regs_checked(first, last, regs);
        }
    }

    #[cold]
    #[inline(never)]
    fn add_regs_checked(&mut self, first: u32, last: u32, regs: u32) {
        BinaryTreeSpace::with(self.size_, |tree, nodes| {
            let mut cover = nodes.slice_mut(&mut self.cover_);
            let mut below = nodes.slice_mut(&mut self.below_);
            let (mut range, mut left, mut right) = tree.leaf_range_with_parents(first, last);
            while let Some((l_node, r_node)) = range.step() {
                if let Some(l) = l_node {
                    cover[l] |= regs;
                    below[l] |= regs;
                }
                if let Some(r) = r_node {
                    cover[r] |= regs;
                    below[r] |= regs;
                }
            }
            while left.is_nonzero() {
                below[left.node()] |= regs;
                left = left.parent();
            }
            while right.is_nonzero() {
                below[right.node()] |= regs;
                right = right.parent();
            }
        });
    }

    #[inline]
    pub fn regs(&self, first: u32, last: u32) -> u32 {
        if let Some(mask) = BinaryTreeSpace::try_with_pair_bounds(
            self.size_,
            &self.cover_,
            &self.below_,
            first,
            last,
            |mut range, mut la, mut ra, cover, below| {
                let mut mask = 0;
                let (mut left, mut right) = (false, false);
                while let Some((l_node, r_node)) = range.step() {
                    if let Some(l) = l_node {
                        mask |= below[l];
                        left = true;
                    }
                    if let Some(r) = r_node {
                        mask |= below[r];
                        right = true;
                    }
                    let la_idx = la.step_up();
                    let ra_idx = ra.step_up();
                    if left && la.is_nonzero() {
                        mask |= cover[la_idx];
                    }
                    if right && ra.is_nonzero() {
                        mask |= cover[ra_idx];
                    }
                }
                while la.gt_root() && left {
                    mask |= cover[la.step_up()];
                }
                while ra.gt_root() && right {
                    mask |= cover[ra.step_up()];
                }
                mask
            },
        ) {
            return mask;
        }
        self.regs_of(1, 0, self.size_ - 1, first as usize, last as usize)
    }
    /// Out-of-line entry for the register chooser; see max_call.
    #[inline(never)]
    pub fn regs_call(&self, first: u32, last: u32) -> u32 {
        self.regs(first, last)
    }
    fn query(&self, node: usize, lo: usize, hi: usize, first: usize, last: usize) -> i32 {
        if last < lo || hi < first {
            return i32::MIN / 2;
        }
        if first <= lo && hi <= last {
            return self.max_[node];
        }
        let mid = (lo + hi) / 2;
        let a = self.query(2 * node, lo, mid, first, last);
        let b = self.query(2 * node + 1, mid + 1, hi, first, last);
        (if a > b { a } else { b }) + self.add_[node]
    }
    fn update(
        &mut self,
        node: usize,
        (lo, hi): (usize, usize),
        (first, last): (usize, usize),
        delta: i32,
        regs: u32,
    ) {
        if last < lo || hi < first {
            return;
        }
        if first <= lo && hi <= last {
            self.max_[node] += delta;
            self.add_[node] += delta;
            self.cover_[node] |= regs;
            self.below_[node] |= regs;
            return;
        }
        let mid = (lo + hi) / 2;
        self.update(2 * node, (lo, mid), (first, last), delta, regs);
        self.update(2 * node + 1, (mid + 1, hi), (first, last), delta, regs);
        self.max_[node] = (if self.max_[2 * node] > self.max_[2 * node + 1] {
            self.max_[2 * node]
        } else {
            self.max_[2 * node + 1]
        }) + self.add_[node];
        self.below_[node] = self.below_[2 * node] | self.below_[2 * node + 1] | self.cover_[node];
    }
    fn regs_of(&self, node: usize, lo: usize, hi: usize, first: usize, last: usize) -> u32 {
        if last < lo || hi < first {
            return 0;
        }
        if first <= lo && hi <= last {
            return self.below_[node];
        }
        let mid = (lo + hi) / 2;
        self.regs_of(2 * node, lo, mid, first, last)
            | self.regs_of(2 * node + 1, mid + 1, hi, first, last)
            | self.cover_[node]
    }
}
