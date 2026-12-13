//! Append-only vector borrow (`AppendFrozenVec<'a, T>`) whose elements each own
//! a heap-backed `Vec<u8>` byte buffer that stays frozen for `'a` once published.
//!
//! Used by `LinkObjects` so symbol/section string-table slices (`&'a [u8]`)
//! survive subsequent `reserve_move`, `append` / `append_with`, and disjoint
//! field mutations (`field_mut`, `split_ref_mut`) on earlier elements without
//! any `unsafe` in the caller.

use super::{BadAlloc, vector};
use std::cell::Cell;
use std::mem::size_of;
use std::ops::Deref;
use std::ptr;

#[cold]
#[inline(never)]
fn append_frozen_oob() -> ! {
    panic!("AppendFrozenVec index out of bounds")
}

#[cold]
#[inline(never)]
fn append_frozen_field_outside() -> ! {
    panic!("AppendFrozenVec projected field must lie physically inside T")
}

#[cold]
#[inline(never)]
fn append_frozen_field_overlap() -> ! {
    panic!("AppendFrozenVec mutable field overlaps frozen or shared field")
}

#[cold]
#[inline(never)]
fn append_frozen_nondeterministic() -> ! {
    panic!("AppendFrozenVec frozen_field extractor changed field offset")
}

#[inline(always)]
fn field_offset_in<T, F>(holder: &T, field: &F) -> usize {
    const {
        assert!(
            size_of::<T>() >= size_of::<F>(),
            "AppendFrozenVec element too small for projected field"
        );
    }
    let base = ptr::from_ref(holder).addr();
    let addr = ptr::from_ref(field).addr();
    let offset = addr.wrapping_sub(base);
    if offset > size_of::<T>() - size_of::<F>() {
        append_frozen_field_outside();
    }
    offset
}

#[inline(always)]
fn ranges_disjoint(a_start: usize, a_len: usize, b_start: usize, b_len: usize) -> bool {
    a_len == 0 || b_len == 0 || a_start + a_len <= b_start || b_start + b_len <= a_start
}

/// Exclusive append-only borrow of `&'a mut Vec<T>` where each element's
/// `frozen_field: fn(&T) -> &Vec<u8>` byte buffer can be published as `&'a [u8]`.
///
/// Soundness invariants enforced by this primitive:
/// 1. Elements are never removed, shrunk, or overwritten during `'a`.
/// 2. `frozen_field` is verified to lie physically inside `T` and its byte
///    offset is locked on first observation (blocking nondeterministic closures).
/// 3. Existing elements never yield `&mut T`; [`Self::field_mut`] and
///    [`Self::split_ref_mut`] project raw sub-field pointers verified strictly
///    disjoint from the frozen `Vec<u8>` field (and from any paired `&S` field),
///    and only to `Unpin` fields, which excludes entity records.
/// 4. Only freshly appended elements ([`Self::append`] / [`Self::append_with`])
///    yield `&mut T`, and that exclusive borrow must end before [`Self::frozen_bytes`]
///    can publish the new element's buffer.
pub struct AppendFrozenVec<'a, T> {
    vec: &'a mut Vec<T>,
    frozen_field: fn(&T) -> &Vec<u8>,
    frozen_offset: Cell<Option<usize>>,
}

impl<'a, T> AppendFrozenVec<'a, T> {
    #[inline(always)]
    pub fn new(vec: &'a mut Vec<T>, frozen_field: fn(&T) -> &Vec<u8>) -> Self {
        Self {
            vec,
            frozen_field,
            frozen_offset: Cell::new(None),
        }
    }

    #[inline(always)]
    fn verified_frozen_field<'h>(&self, elem: &'h T) -> (&'h Vec<u8>, usize) {
        let field = (self.frozen_field)(elem);
        let offset = field_offset_in(elem, field);
        match self.frozen_offset.get() {
            Some(locked) => {
                if offset != locked {
                    append_frozen_nondeterministic();
                }
                (field, locked)
            }
            None => {
                self.frozen_offset.set(Some(offset));
                (field, offset)
            }
        }
    }

    #[inline(always)]
    fn verified_frozen_offset(&self, elem: &T) -> usize {
        self.verified_frozen_field(elem).1
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.vec.len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.vec.is_empty()
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        self.vec.as_slice()
    }

    /// Publish element `index`'s frozen byte buffer for the entire loan `'a`.
    ///
    /// The returned `&'a [u8]` survives subsequent [`Self::reserve_move`],
    /// [`Self::append`], [`Self::append_with`], [`Self::field_mut`],
    /// [`Self::split_ref_mut`], and dropping this `AppendFrozenVec` handle.
    #[inline]
    pub fn frozen_bytes(&self, index: usize) -> &'a [u8] {
        let Some(elem) = self.vec.get(index) else {
            append_frozen_oob()
        };
        let (bytes, _) = self.verified_frozen_field(elem);
        if bytes.is_empty() {
            return &[];
        }
        // SAFETY: `self.vec` is exclusively borrowed for `'a`, elements are
        // never removed/dropped/replaced, `frozen_field` is a direct `Vec<u8>`
        // member of `T` whose offset is locked, and no safe method can mutate
        // that `Vec<u8>` after publication. Moving `T` on vector reallocation
        // preserves the heap byte buffer's address and contents for `'a`.
        unsafe { std::slice::from_raw_parts(bytes.as_ptr(), bytes.len()) }
    }

    #[inline]
    pub fn reserve_move(&mut self, capacity: usize) -> Result<(), BadAlloc> {
        vector::reserve_move(self.vec, capacity)
    }

    /// Append a brand-new element and return `&mut T` to finish populating it
    /// before its frozen bytes can be published.
    #[inline]
    pub fn append(&mut self, value: T) -> Result<&mut T, BadAlloc> {
        vector::push(self.vec, value)?;
        Ok(self.vec.last_mut().expect("just appended an element"))
    }

    /// Construct and append a brand-new element via `build`, returning `&mut T`
    /// to finish populating it before its frozen bytes can be published.
    #[inline]
    pub fn append_with(
        &mut self,
        build: impl FnOnce() -> Result<T, BadAlloc>,
    ) -> Result<&mut T, BadAlloc> {
        vector::push_with(self.vec, build)?;
        Ok(self.vec.last_mut().expect("just appended an element"))
    }

    /// Mutably borrow one field `M` of element `index`, verified physically
    /// inside `T` and strictly disjoint from the frozen `Vec<u8>` field.
    ///
    /// `M: Unpin` keeps entity records out: a base or record is `!Unpin`, and
    /// a mutable borrow of one would let a caller swap the kind tags of two
    /// records of different types (`derived`, "family records").
    #[inline]
    pub fn field_mut<M: Unpin>(
        &mut self,
        index: usize,
        mut_field: impl for<'h> FnOnce(&'h T) -> &'h M,
    ) -> &mut M {
        if index >= self.vec.len() {
            append_frozen_oob();
        }
        let base_ptr = self.vec.as_mut_ptr();
        // SAFETY: `index < self.vec.len()`, so `elem_ptr` addresses a live `T`.
        let elem_ptr = unsafe { base_ptr.add(index) };
        let mut_off = {
            // SAFETY: brief shared borrow ends before forming `&mut M`.
            let elem = unsafe { &*elem_ptr };
            let frozen_off = self.verified_frozen_offset(elem);
            let m_off = field_offset_in(elem, mut_field(elem));
            if !ranges_disjoint(frozen_off, size_of::<Vec<u8>>(), m_off, size_of::<M>()) {
                append_frozen_field_overlap();
            }
            m_off
        };
        // SAFETY: `mut_off..mut_off + size_of::<M>()` lies inside `T`, is
        // disjoint from the frozen `Vec<u8>` field, and `&mut self` excludes
        // any concurrent borrow of `M`.
        unsafe { &mut *elem_ptr.cast::<u8>().add(mut_off).cast::<M>() }
    }

    /// Split-borrow one shared field `&S` and one mutable field `&mut M` of
    /// element `index`, verifying both lie physically inside `T` and that `M`
    /// is strictly disjoint from both `S` and the frozen `Vec<u8>` field.
    /// `M: Unpin`, as at [`Self::field_mut`].
    #[inline]
    pub fn split_ref_mut<S, M: Unpin>(
        &mut self,
        index: usize,
        shared_field: impl for<'h> FnOnce(&'h T) -> &'h S,
        mut_field: impl for<'h> FnOnce(&'h T) -> &'h M,
    ) -> (&S, &mut M) {
        if index >= self.vec.len() {
            append_frozen_oob();
        }
        let base_ptr = self.vec.as_mut_ptr();
        // SAFETY: `index < self.vec.len()`, so `elem_ptr` addresses a live `T`.
        let elem_ptr = unsafe { base_ptr.add(index) };
        let (shared_off, mut_off) = {
            // SAFETY: brief shared borrow ends before forming disjoint projections.
            let elem = unsafe { &*elem_ptr };
            let frozen_off = self.verified_frozen_offset(elem);
            let s_off = field_offset_in(elem, shared_field(elem));
            let m_off = field_offset_in(elem, mut_field(elem));
            if !ranges_disjoint(frozen_off, size_of::<Vec<u8>>(), m_off, size_of::<M>())
                || !ranges_disjoint(s_off, size_of::<S>(), m_off, size_of::<M>())
            {
                append_frozen_field_overlap();
            }
            (s_off, m_off)
        };
        // SAFETY: `s_off..s_off + size_of::<S>()` and `m_off..m_off + size_of::<M>()`
        // are strictly disjoint byte ranges inside the live `T` at `elem_ptr`,
        // `m_off` is disjoint from the frozen `Vec<u8>` field, and `&mut self`
        // excludes any other mutable access for the duration of the returned loan.
        unsafe {
            let shared_ref = &*elem_ptr.cast::<u8>().add(shared_off).cast::<S>();
            let mut_ref = &mut *elem_ptr.cast::<u8>().add(mut_off).cast::<M>();
            (shared_ref, mut_ref)
        }
    }
}

impl<T> Deref for AppendFrozenVec<'_, T> {
    type Target = [T];
    #[inline(always)]
    fn deref(&self) -> &[T] {
        self.vec.as_slice()
    }
}

#[cfg(test)]
mod append_frozen_tests {
    use super::AppendFrozenVec;
    use crate::BadAlloc;
    use std::sync::atomic::{AtomicBool, Ordering};

    struct MockSection {
        bytes: Vec<u8>,
    }

    struct MockObject {
        path: String,
        strings: Vec<u8>,
        groups: Vec<u32>,
        sections: Vec<MockSection>,
    }

    impl MockObject {
        fn new(path: &str, sym: &[u8]) -> Result<Self, BadAlloc> {
            let mut strings = vec![0u8];
            strings.extend_from_slice(sym);
            strings.push(0);
            Ok(Self {
                path: path.to_owned(),
                strings,
                groups: vec![0],
                sections: vec![MockSection { bytes: Vec::new() }],
            })
        }
    }

    #[test]
    fn frozen_bytes_survive_reserve_append_split_mut_and_handle_drop() {
        let mut objects = vec![MockObject::new("a.o", b"retained symbol").unwrap()];
        let (s0, s1) = {
            let mut inputs = AppendFrozenVec::new(&mut objects, |o| &o.strings);
            let initial_buf = inputs.as_ptr();
            let s0 = inputs.frozen_bytes(0);
            let s0_ptr = s0.as_ptr();

            // Force Vec reallocation (moves MockObject structs, keeps strings heap buffer).
            inputs.reserve_move(4).unwrap();
            assert_ne!(initial_buf, inputs.as_ptr());

            // Append via `append_with` and mutate new element before publishing.
            let added = inputs
                .append_with(|| MockObject::new("b.o", b"new symbol"))
                .unwrap();
            added.strings.extend_from_slice(b"extra\0");
            let s1 = inputs.frozen_bytes(1);

            // Append via `append`.
            let added2 = inputs
                .append(MockObject::new("c.o", b"third").unwrap())
                .unwrap();
            added2.sections[0].bytes.push(7);

            // Disjoint split_ref_mut & field_mut on earlier elements.
            let (groups, sections) = inputs.split_ref_mut(0, |o| &o.groups, |o| &o.sections);
            sections[groups[0] as usize].bytes.push(19);
            let (path, sections) = inputs.split_ref_mut(0, |o| &o.path, |o| &o.sections);
            assert_eq!(path, "a.o");
            sections[0].bytes.push(23);
            let sec_mut = inputs.field_mut(0, |o| &o.sections);
            sec_mut[0].bytes.push(29);

            // Shared projection of the frozen field itself paired with disjoint mut is valid.
            let (raw_strings, sec_mut2) = inputs.split_ref_mut(0, |o| &o.strings, |o| &o.sections);
            assert_eq!(raw_strings.as_ptr(), s0_ptr);
            sec_mut2[0].bytes.push(31);

            assert_eq!(s1, b"\0new symbol\0extra\0");
            assert_eq!(s0_ptr, inputs.frozen_bytes(0).as_ptr());

            // Drop handle while `s0` and `s1` remain live for `'a`!
            (s0, s1)
        };
        assert_eq!(s0, b"\0retained symbol\0");
        assert_eq!(s1, b"\0new symbol\0extra\0");
        // Now `'a` ends and `objects` is usable again.
        assert_eq!(objects[0].sections[0].bytes, [19, 23, 29, 31]);
        assert_eq!(objects[2].sections[0].bytes, [7]);
    }

    #[test]
    fn empty_frozen_vec_returns_empty_slice() {
        let mut objects = vec![MockObject {
            path: String::new(),
            strings: Vec::new(),
            groups: Vec::new(),
            sections: Vec::new(),
        }];
        let inputs = AppendFrozenVec::new(&mut objects, |o| &o.strings);
        assert!(inputs.frozen_bytes(0).is_empty());
    }

    #[test]
    #[should_panic(expected = "overlaps frozen or shared field")]
    fn field_mut_rejects_frozen_field() {
        let mut objects = vec![MockObject::new("a.o", b"sym").unwrap()];
        let mut inputs = AppendFrozenVec::new(&mut objects, |o| &o.strings);
        let _ = inputs.field_mut(0, |o| &o.strings);
    }

    #[test]
    #[should_panic(expected = "overlaps frozen or shared field")]
    fn split_ref_mut_rejects_same_field() {
        let mut objects = vec![MockObject::new("a.o", b"sym").unwrap()];
        let mut inputs = AppendFrozenVec::new(&mut objects, |o| &o.strings);
        let _ = inputs.split_ref_mut(0, |o| &o.sections, |o| &o.sections);
    }

    #[test]
    #[should_panic(expected = "must lie physically inside T")]
    fn field_mut_rejects_external_field() {
        static EXTERNAL: Vec<u8> = Vec::new();
        let mut objects = vec![MockObject::new("a.o", b"sym").unwrap()];
        let mut inputs = AppendFrozenVec::new(&mut objects, |o| &o.strings);
        let _ = inputs.field_mut(0, |_| &EXTERNAL);
    }

    #[test]
    #[should_panic(expected = "changed field offset")]
    fn nondeterministic_frozen_extractor_panics() {
        struct TwoVecs {
            a: Vec<u8>,
            b: Vec<u8>,
        }
        static FLIP: AtomicBool = AtomicBool::new(false);
        fn flip_extract(x: &TwoVecs) -> &Vec<u8> {
            if FLIP.fetch_xor(true, Ordering::Relaxed) {
                &x.b
            } else {
                &x.a
            }
        }
        let mut v = vec![TwoVecs {
            a: vec![1],
            b: vec![2],
        }];
        let mut inputs = AppendFrozenVec::new(&mut v, flip_extract);
        let _ = inputs.frozen_bytes(0);
        let _ = inputs.field_mut(0, |x| &x.b);
    }
}
