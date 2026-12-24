use super::arena_h::Arena;
use super::lowir_name_table_h::{Entry, Layers, NameId, NameTable};
use super::{BadAlloc, owned::Owned, vector};
use std::{mem, slice};

// Keep the original cold exception edges when compiling the table in the leaf.
macro_rules! cpp_try {
    ($expression:expr) => {
        match $expression {
            Ok(value) => value,
            Err(error) => {
                std::hint::cold_path();
                return Err(error);
            }
        }
    };
}

const INITIAL_INDEX_SIZE: usize = 1024;

// The constructors below are the only ways to create a populated table.
mod sealed {
    use super::{Arena, Owned};
    pub trait Sealed {}
    impl Sealed for Owned<Arena> {}
    impl Sealed for &mut Arena {}
}

#[doc(hidden)]
pub trait NameArena: sealed::Sealed {
    fn arena_mut(&mut self) -> &mut Arena;
}

impl NameArena for Owned<Arena> {
    #[inline(always)]
    fn arena_mut(&mut self) -> &mut Arena {
        self.get_mut()
    }
}

impl NameArena for &mut Arena {
    #[inline(always)]
    fn arena_mut(&mut self) -> &mut Arena {
        self
    }
}

impl NameTable {
    pub fn new_owned() -> Result<Self, BadAlloc> {
        let arena = cpp_try!(Owned::try_new_with(|| Ok::<_, BadAlloc>(Arena::new())));
        Self::with_arena(arena)
    }
}

impl<'a> NameTable<&'a mut Arena> {
    pub fn new_borrowed(arena: &'a mut Arena) -> Result<Self, BadAlloc> {
        Self::with_arena(arena)
    }
}

impl<A: NameArena> NameTable<A> {
    fn with_arena(arena: A) -> Result<Self, BadAlloc> {
        let mut result = Self {
            entries_: Vec::new(),
            index_: Vec::new(),
            layers_: None,
            arena_: arena,
        };
        cpp_try!(
            result
                .index_
                .try_reserve_exact(INITIAL_INDEX_SIZE)
                .map_err(|_| BadAlloc)
        );
        result.index_.resize(INITIAL_INDEX_SIZE, 0);
        cpp_try!(
            result
                .entries_
                .try_reserve_exact(INITIAL_INDEX_SIZE / 2)
                .map_err(|_| BadAlloc)
        );
        let spelling = cpp_try!(result.arena_.arena_mut().copy_bytes(b""));
        cpp_try!(vector::push(
            &mut result.entries_,
            Entry {
                spelling,
                length: 0,
                hash: Self::hash_of(b"", 0),
            },
        ));
        Ok(result)
    }

    fn hash_of(text: &[u8], length: u32) -> u32 {
        let mut hash = 2166136261u32;
        for i in 0..length {
            hash ^= text[i as usize] as u32;
            hash = hash.wrapping_mul(16777619);
        }
        hash
    }

    fn position_of(&self, text: &[u8], length: u32, hash: u32) -> u32 {
        let mask = (self.index_.len() as u32).wrapping_sub(1);
        let mut position = hash & mask;
        loop {
            let id = self.index_[position as usize];
            if id == 0 {
                return position;
            }
            let entry = &self.entries_[id as usize];
            if entry.hash == hash && entry.length == length && {
                // SAFETY: only the table can allocate through its backing
                // arena, and each populated entry keeps length initialized bytes
                // live and unchanged. The scan cannot reach arena metadata.
                unsafe { slice::from_raw_parts(entry.spelling, length as usize) == text }
            } {
                return position;
            }
            position = position.wrapping_add(1) & mask;
        }
    }

    /// find for a borrowed spelling; the length is text.len() as u32, as the
    /// C++ callers pass it.
    pub fn find_bytes(&self, text: &[u8]) -> NameId {
        let length = text.len() as u32;
        if length == 0 {
            return 0;
        }
        let text = &text[..length as usize];
        if let Some(layers) = &self.layers_ {
            return match layers.below.find_bytes(text) {
                0 => layers.identity(layers.added.find_bytes(text)),
                known => known,
            };
        }
        self.index_[self.position_of(text, length, Self::hash_of(text, length)) as usize]
    }

    /// # Safety
    /// For nonzero length, text supplies length immutable readable bytes
    /// disjoint from mutated table/arena metadata and new arena storage.
    /// Existing spelling allocations may be passed back as input.
    pub unsafe fn intern(&mut self, text: *const u8, length: u32) -> Result<NameId, BadAlloc> {
        if length == 0 {
            return Ok(0);
        }
        // SAFETY: caller supplies immutable length bytes for this call, disjoint
        // from mutations. Zero-length/null input returned before this borrow.
        self.intern_bytes(unsafe { slice::from_raw_parts(text, length as usize) })
    }

    /// intern for a borrowed spelling; the length is text.len() as u32, as
    /// the C++ callers pass it.
    pub fn intern_bytes(&mut self, text: &[u8]) -> Result<NameId, BadAlloc> {
        let length = text.len() as u32;
        if length == 0 {
            return Ok(0);
        }
        let bytes = &text[..length as usize];
        if let Some(layers) = &mut self.layers_ {
            return match layers.below.find_bytes(bytes) {
                0 => {
                    let added = cpp_try!(layers.added.intern_bytes(bytes));
                    Ok(layers.identity(added))
                }
                known => Ok(known),
            };
        }
        let hash = Self::hash_of(bytes, length);
        let position = self.position_of(bytes, length, hash);
        if self.index_[position as usize] != 0 {
            return Ok(self.index_[position as usize]);
        }
        let created = self.entries_.len() as NameId;
        let spelling = cpp_try!(self.arena_.arena_mut().copy_bytes(bytes));
        cpp_try!(vector::push(
            &mut self.entries_,
            Entry {
                spelling,
                length,
                hash,
            },
        ));
        self.index_[position as usize] = created;
        if self.entries_.len() * 2 > self.index_.len() {
            cpp_try!(self.grow());
        }
        Ok(created)
    }

    fn grow(&mut self) -> Result<(), BadAlloc> {
        let mut index = Vec::new();
        let size = cpp_try!(self.index_.len().checked_mul(2).ok_or(BadAlloc));
        cpp_try!(index.try_reserve_exact(size).map_err(|_| BadAlloc));
        index.resize(size, 0);
        let mask = (index.len() as u32).wrapping_sub(1);
        let mut id: NameId = 1;
        while (id as usize) < self.entries_.len() {
            let mut position = self.entries_[id as usize].hash & mask;
            while index[position as usize] != 0 {
                position = position.wrapping_add(1) & mask;
            }
            index[position as usize] = id;
            id = id.wrapping_add(1);
        }
        mem::swap(&mut self.index_, &mut index);
        Ok(())
    }
}

impl Layers {
    /// The identity in the whole table of a name of `added`.
    fn identity(&self, added: NameId) -> NameId {
        if added == 0 {
            0
        } else {
            self.below.size() + added - 1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_share_names_and_keep_their_identities() {
        let mut names = NameTable::new_owned().unwrap();
        let first = names.intern_bytes(b"first").unwrap();
        names.share().unwrap();
        let mut other = names.over().unwrap();
        let mut ids = Vec::new();
        for table in [&mut names, &mut other] {
            assert_eq!(table.intern_bytes(b"first").unwrap(), first);
            assert_eq!(table.find_bytes(b"second"), 0);
            let second = table.intern_bytes(b"second").unwrap();
            assert_eq!((table.find_bytes(b"second"), table.size()), (second, 3));
            assert_eq!(table.spelling_bytes(first), b"first");
            assert_eq!(table.spelling_bytes(second), b"second");
            ids.push(second);
        }
        assert_eq!(ids[0], ids[1]);
        drop(other);
        names.settle().unwrap();
        assert_eq!(names.find_bytes(b"second"), ids[0]);
        assert_eq!(names.intern_bytes(b"third").unwrap(), ids[0] + 1);
    }

    #[test]
    fn name_table_keeps_spellings_live_in_both_backings() {
        fn check<A: NameArena>(mut names: NameTable<A>) {
            assert_eq!(names.intern_bytes(b"").unwrap(), 0);
            assert_eq!(names.spelling_with_nul(0), b"\0");
            let id = names.intern_bytes(b"a\0b").unwrap();
            let pointer = names.spelling(id);
            let mut name = [b'x'; 64];
            // Cross the first index and arena-block growth boundaries with an
            // existing spelling's address still outstanding.
            for i in 0..550u16 {
                name[..2].copy_from_slice(&i.to_le_bytes());
                let new = names.intern_bytes(&name).unwrap();
                assert_eq!(names.find_bytes(&name), new);
            }
            assert_eq!(names.spelling(id), pointer);
            assert_eq!(names.spelling_bytes(id), b"a\0b");
            assert_eq!(names.spelling_with_nul(id), b"a\0b\0");
            assert_eq!(names.spelling_cstr(id), c"a");
            assert!(names.spelling_is(id, c"a"));
            // SAFETY: pointer still addresses id's three immutable bytes in
            // this table. Interning can only append disjoint spelling bytes.
            let duplicate = unsafe { names.intern(pointer, 3) }.unwrap();
            assert_eq!(duplicate, id);
            assert_eq!(names.size(), 552);
        }

        check(NameTable::new_owned().unwrap());
        let mut arena = Arena::new();
        let first = arena.copy_bytes(b"before").unwrap();
        check(NameTable::new_borrowed(&mut arena).unwrap());
        assert!(arena.bytes_reserved() > 16 * 1024);
        assert_ne!(arena.copy_bytes(b"after").unwrap(), first);
    }
}
