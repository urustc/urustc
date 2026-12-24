use super::{arena_h::Arena, owned::Owned};

// A dense name identity; 0 is "no name".
pub type NameId = u32;

/// A spelling table either owns its arena or borrows the parser's arena
/// exclusively. No table operation can give out mutable arena metadata.
pub struct NameTable<A = Owned<Arena>> {
    pub(super) entries_: Vec<Entry>,
    pub(super) index_: Vec<NameId>,
    // Last: the index and entries end before the spelling arena.
    pub(super) arena_: A,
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
        self.entries_[name as usize].spelling
    }

    pub fn length(&self, name: NameId) -> u32 {
        self.entries_[name as usize].length
    }

    /// The spelling of name, without its terminator.
    #[inline]
    pub fn spelling_bytes(&self, name: NameId) -> &[u8] {
        let entry = &self.entries_[name as usize];
        // SAFETY: the table owns or exclusively borrows its arena. Entries
        // are initialized with length immutable bytes followed by a NUL;
        // mutation or destruction of the backing arena cannot overlap this loan.
        unsafe { std::slice::from_raw_parts(entry.spelling, entry.length as usize) }
    }

    /// The spelling with its terminator.
    #[inline]
    pub fn spelling_with_nul(&self, name: NameId) -> &[u8] {
        let entry = &self.entries_[name as usize];
        // SAFETY: as spelling_bytes; the terminator follows the length bytes.
        unsafe { std::slice::from_raw_parts(entry.spelling, entry.length as usize + 1) }
    }

    /// The spelling read as a C string, up to its first NUL, as the C++
    /// reads it (CStr::from_ptr scans with libc strlen, as the C++ does).
    #[inline]
    pub fn spelling_cstr(&self, name: NameId) -> &std::ffi::CStr {
        let entry = &self.entries_[name as usize];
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
        self.entries_.len() as u32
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
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(std::mem::size_of::<Entry>() == 16);
    assert!(std::mem::size_of::<NameTable>() == 56);
    assert!(std::mem::size_of::<NameTable<&mut Arena>>() == 56);
};
