//! A scratch list that stays in place while it is short.

/// Up to `N` items in place, more on the heap: the scratch lists of
/// the hot paths, which rarely hold more than a handful, cost no
/// allocation.
pub enum Short<T: Copy, const N: usize> {
    Inline { len: usize, buf: [T; N] },
    Spilled(Vec<T>),
}

impl<T: Copy, const N: usize> Short<T, N> {
    /// An empty list; `fill` is any value of the item type.
    #[inline]
    pub fn new(fill: T) -> Short<T, N> {
        Short::Inline {
            len: 0,
            buf: [fill; N],
        }
    }

    /// The list of `items`.
    #[inline]
    pub fn of(items: &[T], fill: T) -> Short<T, N> {
        if items.len() <= N {
            let mut buf = [fill; N];
            buf[..items.len()].copy_from_slice(items);
            Short::Inline {
                len: items.len(),
                buf,
            }
        } else {
            Short::Spilled(items.to_vec())
        }
    }

    #[inline]
    pub fn push(&mut self, item: T) {
        match self {
            Short::Inline { len, buf } if *len < N => {
                buf[*len] = item;
                *len += 1;
            }
            _ => self.push_slow(item),
        }
    }

    #[cold]
    #[inline(never)]
    fn push_slow(&mut self, item: T) {
        match self {
            Short::Inline { len, buf } => {
                let mut long = Vec::with_capacity(2 * N + 1);
                long.extend_from_slice(&buf[..*len]);
                long.push(item);
                *self = Short::Spilled(long);
            }
            Short::Spilled(long) => long.push(item),
        }
    }

    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        match self {
            Short::Inline { len, buf } => {
                *len = len.checked_sub(1)?;
                Some(buf[*len])
            }
            Short::Spilled(long) => long.pop(),
        }
    }

    #[inline]
    pub fn extend(&mut self, items: impl IntoIterator<Item = T>) {
        for item in items {
            self.push(item);
        }
    }

    #[inline]
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        match self {
            Short::Inline { len, buf } => {
                let mut w = 0;
                for r in 0..*len {
                    if keep(&buf[r]) {
                        buf[w] = buf[r];
                        w += 1;
                    }
                }
                *len = w;
            }
            Short::Spilled(long) => long.retain(keep),
        }
    }

    #[inline]
    pub fn dedup(&mut self)
    where
        T: PartialEq,
    {
        match self {
            Short::Inline { len, buf } => {
                if *len <= 1 {
                    return;
                }
                let mut w = 1;
                for r in 1..*len {
                    if buf[r] != buf[w - 1] {
                        buf[w] = buf[r];
                        w += 1;
                    }
                }
                *len = w;
            }
            Short::Spilled(long) => long.dedup(),
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.as_slice().len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.as_slice().is_empty()
    }

    #[inline]
    pub fn as_slice(&self) -> &[T] {
        match self {
            Short::Inline { len, buf } => &buf[..*len],
            Short::Spilled(long) => long,
        }
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        match self {
            Short::Inline { len, buf } => &mut buf[..*len],
            Short::Spilled(long) => long,
        }
    }
}

pub enum ShortIter<T: Copy, const N: usize> {
    Inline { pos: usize, len: usize, buf: [T; N] },
    Spilled(std::vec::IntoIter<T>),
}

impl<T: Copy, const N: usize> Iterator for ShortIter<T, N> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<T> {
        match self {
            ShortIter::Inline { pos, len, buf } => {
                if *pos < *len {
                    let item = buf[*pos];
                    *pos += 1;
                    Some(item)
                } else {
                    None
                }
            }
            ShortIter::Spilled(it) => it.next(),
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            ShortIter::Inline { pos, len, .. } => {
                let rem = *len - *pos;
                (rem, Some(rem))
            }
            ShortIter::Spilled(it) => it.size_hint(),
        }
    }
}

impl<T: Copy, const N: usize> IntoIterator for Short<T, N> {
    type Item = T;
    type IntoIter = ShortIter<T, N>;

    #[inline]
    fn into_iter(self) -> ShortIter<T, N> {
        match self {
            Short::Inline { len, buf } => ShortIter::Inline { pos: 0, len, buf },
            Short::Spilled(long) => ShortIter::Spilled(long.into_iter()),
        }
    }
}

impl<T: Copy, const N: usize> std::ops::Deref for Short<T, N> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T: Copy, const N: usize> std::ops::DerefMut for Short<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::Short;

    #[test]
    fn short_lists_spill_and_keep_their_order() {
        let mut list: Short<u32, 4> = Short::new(0);
        assert!(list.is_empty() && list.pop().is_none());
        for n in 0..10 {
            list.push(n);
            assert_eq!(list.len(), n as usize + 1);
            assert_eq!(list.as_slice(), (0..=n).collect::<Vec<_>>());
        }
        for n in (0..10).rev() {
            assert_eq!(list.pop(), Some(n));
        }
        assert!(list.is_empty() && list.pop().is_none());
        list.extend([7, 8]);
        list.as_mut_slice()[0] = 9;
        assert_eq!(list.as_slice(), [9, 8]);
        assert_eq!(Short::<u32, 4>::of(&[1, 2, 3], 0).as_slice(), [1, 2, 3]);
        assert_eq!(Short::<u32, 2>::of(&[1, 2, 3], 0).as_slice(), [1, 2, 3]);
        let mut popped = Short::<u32, 2>::of(&[1, 2, 3], 0);
        assert_eq!(
            (popped.pop(), popped.pop(), popped.pop(), popped.pop()),
            (Some(3), Some(2), Some(1), None)
        );
    }
}
