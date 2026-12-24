use super::{BadAlloc, arena_h::Arena, owned::Owned};
use std::sync::Arc;

// A dense name identity; 0 is "no name".
pub type NameId = u32;

/// A spelling table either owns its arena or borrows the parser's arena
/// exclusively. No table operation can give out mutable arena metadata.
pub struct NameTable<A = Owned<Arena>> {
    pub(super) entries_: Vec<Entry>,
    pub(super) index_: Vec<NameId>,
    /// Set while several tables read the same names; then the three tables
    /// here are empty, and an identity that is not found leads there.
    pub(super) layers_: Option<Box<Layers>>,
    // Last: the index and entries end before the spelling arena.
    pub(super) arena_: A,
}

/// Names that several tables read, and those one of them added since.
pub(super) struct Layers {
    pub(super) below: Arc<NameTable>,
    /// Name `n` here, except 0, is name `below.size() + n - 1`.
    pub(super) added: NameTable,
}

// SAFETY: the spellings lie in the arena the table owns and moves with, and
// nothing outside the table keeps a pointer into it that safe code can use.
unsafe impl Send for NameTable {}
// SAFETY: a shared table is only read: its entries, its index and the
// spellings, which no operation changes once they are written.
unsafe impl Sync for NameTable {}

#[repr(C)]
pub(super) struct Entry {
    pub(super) spelling: *const u8,
    pub(super) length: u32,
    pub(super) hash: u32,
}

impl<A> NameTable<A> {
    pub fn spelling(&self, name: NameId) -> *const u8 {
        self.entry(name).spelling
    }

    pub fn length(&self, name: NameId) -> u32 {
        self.entry(name).length
    }

    /// The spelling of name, without its terminator.
    #[inline]
    pub fn spelling_bytes(&self, name: NameId) -> &[u8] {
        let entry = self.entry(name);
        // SAFETY: the table the entry lies in, this one or one it holds, owns
        // or exclusively borrows its arena. Entries are initialized with
        // length immutable bytes followed by a NUL; mutation or destruction
        // of the backing arena cannot overlap this loan.
        unsafe { std::slice::from_raw_parts(entry.spelling, entry.length as usize) }
    }

    /// The spelling with its terminator.
    #[inline]
    pub fn spelling_with_nul(&self, name: NameId) -> &[u8] {
        let entry = self.entry(name);
        // SAFETY: as spelling_bytes; the terminator follows the length bytes.
        unsafe { std::slice::from_raw_parts(entry.spelling, entry.length as usize + 1) }
    }

    /// The spelling read as a C string, up to its first NUL, as the C++
    /// reads it (CStr::from_ptr scans with libc strlen, as the C++ does).
    #[inline]
    pub fn spelling_cstr(&self, name: NameId) -> &std::ffi::CStr {
        let entry = self.entry(name);
        // SAFETY: as spelling_bytes; a NUL follows the length bytes inside
        // the live spelling, so the scan stops within it.
        unsafe { std::ffi::CStr::from_ptr(entry.spelling.cast()) }
    }

    /// Whether the spelling read as a C string equals text, as strcmp == 0
    /// decides: the bytes of text match and a NUL follows them.
    #[inline]
    pub fn spelling_is(&self, name: NameId, text: &std::ffi::CStr) -> bool {
        let spelling = self.spelling_with_nul(name);
        let text = text.to_bytes();
        spelling.len() > text.len() && spelling[..text.len()] == *text && spelling[text.len()] == 0
    }

    pub fn size(&self) -> u32 {
        match &self.layers_ {
            None => self.entries_.len() as u32,
            Some(layers) => layers.below.size() + layers.added.size() - 1,
        }
    }

    /// The record of a name. An entry points to `length` immutable bytes and
    /// a NUL in the arena of the table it lies in, which lives as long.
    #[inline]
    fn entry(&self, name: NameId) -> &Entry {
        match self.entries_.get(name as usize) {
            Some(entry) => entry,
            None => self.layer_entry(name),
        }
    }

    #[cold]
    #[inline(never)]
    fn layer_entry(&self, name: NameId) -> &Entry {
        let layers = self.layers_.as_ref().expect("a name of the table");
        match name.checked_sub(layers.below.size()) {
            None => layers.below.entry(name),
            Some(added) => layers.added.entry(added + 1),
        }
    }
}

// C++ destroys members in reverse declaration order; Rust's automatic field
// drops run forwards. Release index_ first, then let entries_ drop normally.
impl<A> Drop for NameTable<A> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.index_));
    }
}

impl NameTable {
    pub fn arena_bytes_reserved(&self) -> usize {
        self.arena_.get().bytes_reserved()
    }

    /// Lets other tables read the names there are from now on.
    pub fn share(&mut self) -> Result<(), BadAlloc> {
        assert!(self.layers_.is_none());
        let added = Self::new_owned()?;
        let empty = Self {
            entries_: Vec::new(),
            index_: Vec::new(),
            layers_: None,
            arena_: Owned::try_new_with(|| Ok::<_, BadAlloc>(Arena::new()))?,
        };
        let below = Arc::new(std::mem::replace(self, empty));
        self.layers_ = Some(Box::new(Layers { below, added }));
        Ok(())
    }

    /// Another table over the shared names, without the added ones.
    pub fn over(&self) -> Result<Self, BadAlloc> {
        let layers = self.layers_.as_ref().expect("a shared table");
        Ok(Self {
            entries_: Vec::new(),
            index_: Vec::new(),
            layers_: Some(Box::new(Layers {
                below: Arc::clone(&layers.below),
                added: Self::new_owned()?,
            })),
            arena_: Owned::try_new_with(|| Ok::<_, BadAlloc>(Arena::new()))?,
        })
    }

    /// One table again, once no other reads the shared names. Every name
    /// keeps its identity.
    pub fn settle(&mut self) -> Result<(), BadAlloc> {
        let Some(layers) = self.layers_.take() else {
            return Ok(());
        };
        let Layers { below, added } = *layers;
        let below = Arc::try_unwrap(below);
        *self = below.unwrap_or_else(|_| panic!("a copy of the table is left"));
        for name in 1..added.size() {
            self.intern_bytes(added.spelling_bytes(name))?;
        }
        Ok(())
    }
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(std::mem::size_of::<Entry>() == 16);
    assert!(std::mem::size_of::<NameTable>() == 64);
    assert!(std::mem::size_of::<NameTable<&mut Arena>>() == 64);
};
