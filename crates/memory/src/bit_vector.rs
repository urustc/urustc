// SPDX-License-Identifier: Apache-2.0
//! A packed bit sequence with the growth rule and error messages of the
//! pinned C++ library's `std::vector<bool>`.
//!
//! Bit `i` lives in word `i / 64` at bit position `i % 64`, counting from the
//! least significant bit. The word vector's capacity is the allocated word
//! count, so the bit capacity is 64 times that. Its length is always
//! `ceil(len / 64)`: every word below that index has been written since the
//! storage was obtained, and no word at or beyond it is ever read. Grown
//! storage is not zero-filled; a word is written whole when the length first
//! enters it, and bits at or beyond the length are never observable.

use super::{BadAlloc, RuntimeError, byte_string::StringError};

/// The modelled `max_size()`: `PTRDIFF_MAX - 63` bits.
const MAX_BITS: usize = isize::MAX as usize - 63;
const WORD_BITS: usize = 64;

pub struct BitVector {
    words: Vec<u64>,
    bits: usize,
}

const _: () = assert!(std::mem::size_of::<BitVector>() == 4 * size_of::<usize>());

/// A word with every bit set to `value`.
fn pattern(value: bool) -> u64 {
    if value { u64::MAX } else { 0 }
}

/// A C++ length error carrying `message`, or the allocation error from
/// building that message.
fn length_error(message: &[u8]) -> StringError {
    match RuntimeError::new(message) {
        Ok(error) => StringError::Length(error),
        Err(error) => StringError::Allocation(error),
    }
}

impl Default for BitVector {
    fn default() -> Self {
        Self::new()
    }
}

impl BitVector {
    pub fn new() -> Self {
        Self {
            words: Vec::new(),
            bits: 0,
        }
    }

    pub fn filled(length: usize, value: bool) -> Result<Self, super::BadAlloc> {
        let count = length.div_ceil(WORD_BITS);
        let mut words = Vec::new();
        words.try_reserve_exact(count).map_err(|_| BadAlloc)?;
        words.resize(count, pattern(value));
        Ok(Self {
            words,
            bits: length,
        })
    }

    pub fn len(&self) -> usize {
        self.bits
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn capacity(&self) -> usize {
        self.words.capacity() * WORD_BITS
    }

    pub fn clear(&mut self) {
        self.bits = 0;
        self.words.clear();
    }

    pub fn back(&self) -> bool {
        // The last word is the one holding bit len - 1; it exists exactly
        // when the vector is nonempty.
        let word = self
            .words
            .last()
            .expect("BitVector::back on an empty vector");
        (word >> ((self.bits - 1) % WORD_BITS)) & 1 != 0
    }

    pub fn set_back(&mut self, value: bool) {
        let shift = self.bits.wrapping_sub(1) % WORD_BITS;
        let word = self
            .words
            .last_mut()
            .expect("BitVector::set_back on an empty vector");
        *word = (*word & !(1 << shift)) | (u64::from(value) << shift);
    }

    pub fn push(&mut self, value: bool) -> Result<(), StringError> {
        let bits = self.bits;
        let shift = bits % WORD_BITS;
        if shift == 0 {
            // The new bit enters a fresh word, which is written whole.
            if self.words.len() == self.words.capacity() {
                self.grow_for_push()?;
            }
            self.words.push(u64::from(value));
        } else {
            // A partly used last word lies below the capacity.
            let word = self
                .words
                .last_mut()
                .expect("a nonzero bit offset implies a written last word");
            *word = (*word & !(1 << shift)) | (u64::from(value) << shift);
        }
        self.bits = bits + 1;
        Ok(())
    }

    /// The reallocation of `push` on a full vector (`len == capacity`).
    fn grow_for_push(&mut self) -> Result<(), StringError> {
        let bits = self.bits;
        if bits >= MAX_BITS {
            return Err(length_error(b"vector<bool>::_M_insert_aux"));
        }
        let capacity = (bits + bits.max(1)).min(MAX_BITS);
        self.reallocate(capacity).map_err(StringError::Allocation)
    }

    /// Requests `ceil(bit_capacity / 64)` words, copies the written words and
    /// then releases the old storage.
    fn reallocate(&mut self, bit_capacity: usize) -> Result<(), BadAlloc> {
        let mut words = Vec::new();
        words
            .try_reserve_exact(bit_capacity.div_ceil(WORD_BITS))
            .map_err(|_| BadAlloc)?;
        words.extend_from_slice(&self.words);
        self.words = words;
        Ok(())
    }

    pub fn resize(&mut self, size: usize, value: bool) -> Result<(), StringError> {
        let bits = self.bits;
        if size <= bits {
            self.words.truncate(size.div_ceil(WORD_BITS));
            self.bits = size;
            return Ok(());
        }
        if size > self.capacity() {
            let added = size - bits;
            if added > MAX_BITS.wrapping_sub(bits) {
                return Err(length_error(b"vector<bool>::_M_fill_insert"));
            }
            let capacity = bits.saturating_add(bits.max(added)).min(MAX_BITS);
            self.reallocate(capacity).map_err(StringError::Allocation)?;
        }
        let fill = pattern(value);
        let shift = bits % WORD_BITS;
        if shift != 0 {
            // The partly used last word keeps its bits below the old length.
            let word = self
                .words
                .last_mut()
                .expect("a nonzero bit offset implies a written last word");
            let mask = u64::MAX << shift;
            *word = (*word & !mask) | (fill & mask);
        }
        // Every word the length newly enters is written whole, within the
        // capacity reserved above.
        self.words.resize(size.div_ceil(WORD_BITS), fill);
        self.bits = size;
        Ok(())
    }

    #[inline(always)]
    pub fn get(&self, index: usize) -> bool {
        if index >= self.bits {
            bit_vector_index_out_of_range();
        }
        debug_assert!(index / WORD_BITS < self.words.len());
        // SAFETY: the word vector's length is ceil(bits / 64), and index < bits
        // (checked above), so index / 64 is below that length.
        let word = unsafe { *self.words.get_unchecked(index / WORD_BITS) };
        (word >> (index % WORD_BITS)) & 1 != 0
    }

    #[inline(always)]
    pub fn set(&mut self, index: usize, value: bool) {
        if index >= self.bits {
            bit_vector_index_out_of_range();
        }
        debug_assert!(index / WORD_BITS < self.words.len());
        // SAFETY: as in get: index < bits, and the word vector's length is
        // ceil(bits / 64), so index / 64 is a written word.
        let word = unsafe { self.words.get_unchecked_mut(index / WORD_BITS) };
        let shift = index % WORD_BITS;
        *word = (*word & !(1 << shift)) | (u64::from(value) << shift);
    }

    pub fn pop(&mut self) {
        assert!(self.bits != 0, "BitVector::pop on an empty vector");
        self.bits -= 1;
        self.words.truncate(self.bits.div_ceil(WORD_BITS));
    }
}

#[cold]
#[inline(never)]
fn bit_vector_index_out_of_range() -> ! {
    panic!("BitVector index out of range")
}
