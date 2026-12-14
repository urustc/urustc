//! Translation of dev/src/preprocess/source/source_files.h.

use super::arena_h::{CoHandle, CoPool, CoRecord};
use super::identifier_table_h::Identifier;
use super::preprocess_error_h::PreprocessError;
use super::source_buffer_h::{
    ReadSourceFailure, ReadSourceFailureKind, SourceBuffer, SourceFailure, SourceTranslation,
};
use super::telemetry_h::Counter;
use crate::compat::BadAlloc;
use crate::compat::arena_slice::CompactBytes;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_input::FileReadFailure;
use crate::compat::hash_map::{MapKey, PathKey, UnorderedMap};
use crate::compat::reentrant::Slot;
use std::cell::{Cell, Ref, RefCell, RefMut};

#[derive(Clone, Copy, Debug)]
pub struct FileIdentity {
    pub device: u64,
    pub inode: u64,
}

impl PartialEq for FileIdentity {
    fn eq(&self, other: &Self) -> bool {
        self.device == other.device && self.inode == other.inode
    }
}
impl Eq for FileIdentity {}

pub struct FileIdentityHash;

impl FileIdentityHash {
    pub fn call(&self, identity: &FileIdentity) -> usize {
        (identity.inode.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ identity.device) as usize
    }
}

// Rust drops fields forward: the members are declared in reverse C++ order,
// so they are destroyed in C++ reverse declaration order.
// The static payload sits immediately after `CoRecord`'s `guard` cell so
// `SourceFile` keeps the exact 128-byte heap allocation layout.
#[repr(C)]
pub struct SourceFileData {
    // No borrow flag: the C++ member is a bare std::vector and the record is
    // 128 bytes on the heap.
    pub(super) line_starts_: Slot<Vec<u32>>,
    pub(super) buffer_: SourceBuffer,
    pub(super) has_identity_: bool,
    pub(super) identity_: FileIdentity,
    pub(super) path_: ByteString,
}

pub type SourceFile = CoRecord<Identifier, SourceFileData>;
pub type SourceFileHandle<'a> = CoHandle<'a, Identifier, SourceFileData>;

const _: () = assert!(size_of::<SourceFile>() == urc_memory::host_layout(96, 128));

impl SourceFileData {
    pub fn new(
        path: ByteString,
        identity: &FileIdentity,
        has_identity: bool,
        buffer: SourceBuffer,
    ) -> Self {
        Self {
            path_: path,
            identity_: *identity,
            has_identity_: has_identity,
            buffer_: buffer,
            line_starts_: Slot::new(Vec::new()),
        }
    }
    pub fn path(&self) -> &ByteString {
        &self.path_
    }
    pub fn buffer(&self) -> &SourceBuffer {
        &self.buffer_
    }
    pub fn has_identity(&self) -> bool {
        self.has_identity_
    }
    pub fn identity(&self) -> &FileIdentity {
        &self.identity_
    }
}

pub struct SourceLineState {
    pub until: u32,
    pub line_delta: i64,
    pub presumed_name: ByteString,
}

pub const kNoInclusion: u32 = 0xffff_ffff;
pub const kNoLocation: u32 = 0xffff_ffff;

// Members in reverse C++ order, so that the forward Rust drop order is the
// C++ reverse destruction order (earlier, then presumed_name).
pub struct SourceInclusion<'a> {
    pub system_from: u32,
    pub earlier: Vec<SourceLineState>,
    pub included_at: u32,
    // The cached __FILE__ spelling, filled on first use through a shared view.
    pub file_literal: Cell<Option<CompactBytes<'a>>>,
    pub line_delta: i64,
    pub presumed_name: ByteString,
    // Handle into the co-lived SourceFiles pool; live for all of `'a`.
    pub(super) file: SourceFileHandle<'a>,
    pub parent: u32,
    pub base: u32,
}

// Members in reverse C++ order: the forward Rust drop order destroys the
// inclusions and the non-owning caches before the co-lived pool drops.
pub struct SourceFiles<'a> {
    pub(super) bytes_read_: Cell<Counter>,
    pub(super) translation_: SourceTranslation,
    pub(super) next_base_: Cell<u32>,
    pub(super) inclusions_: RefCell<Vec<SourceInclusion<'a>>>,
    pub(super) by_path_: RefCell<UnorderedMap<PathKey, Option<SourceFileHandle<'a>>>>,
    pub(super) by_identity_: RefCell<UnorderedMap<FileIdentity, SourceFileHandle<'a>>>,
    pub(super) files_: CoPool<'a, Identifier, SourceFileData>,
}

impl<'a> SourceFiles<'a> {
    /// Publish the frame base before marking the inclusion as a system
    /// header.
    #[inline]
    #[doc(hidden)]
    pub fn publish_entry_base<R>(
        &self,
        index: u32,
        system: bool,
        publish: impl FnOnce(u32) -> R,
    ) -> (u32, R) {
        let mut inclusions = self.inclusions_.borrow_mut();
        let inclusion = &mut inclusions[index as usize];
        let base = inclusion.base;
        let result = publish(base);
        if system {
            inclusion.system_from = base;
        }
        (base, result)
    }

    pub fn inclusion(&self, index: u32) -> Ref<'_, SourceInclusion<'a>> {
        Ref::map(self.inclusions_.borrow(), |inclusions| {
            &inclusions[index as usize]
        })
    }

    pub fn inclusion_mut(&self, index: u32) -> RefMut<'_, SourceInclusion<'a>> {
        RefMut::map(self.inclusions_.borrow_mut(), |inclusions| {
            &mut inclusions[index as usize]
        })
    }

    pub fn inclusions(&self) -> Ref<'_, [SourceInclusion<'a>]> {
        Ref::map(self.inclusions_.borrow(), Vec::as_slice)
    }

    pub fn file_count(&self) -> u32 {
        self.files_.len() as u32
    }
    pub fn inclusion_count(&self) -> u32 {
        self.inclusions_.borrow().len() as u32
    }
    pub fn bytes_read(&self) -> Counter {
        self.bytes_read_.get()
    }
}

// Preserve the original functor at the STL adapter's key boundary.
impl MapKey for FileIdentity {
    type View = FileIdentity;
    const SMALL: usize = 0;
    fn view(&self) -> &FileIdentity {
        self
    }
    fn key_hash(view: &FileIdentity) -> u64 {
        FileIdentityHash.call(view) as u64
    }
    fn key_equal(left: &FileIdentity, right: &FileIdentity) -> bool {
        left == right
    }
    fn copy_key(view: &FileIdentity) -> Result<Self, StringError> {
        Ok(*view)
    }
}

impl<'a> SourceInclusion<'a> {
    #[inline(always)]
    pub fn file(&self) -> SourceFileHandle<'a> {
        self.file
    }

    pub fn is_system(&self, location: u32) -> bool {
        location >= self.system_from
    }

    pub fn entry_name(&self) -> &ByteString {
        self.earlier
            .first()
            .map_or(&self.presumed_name, |state| &state.presumed_name)
    }
}

// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum SourceFilesFailure as SourceFilesFailureKind {
        Allocation(BadAlloc),
        String(StringError),
        Source(SourceFailure),
        File(FileReadFailure),
        Preprocess(PreprocessError),
    }
}

impl From<BadAlloc> for SourceFilesFailure {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl From<StringError> for SourceFilesFailure {
    fn from(error: StringError) -> Self {
        Self::String(error)
    }
}
impl From<SourceFailure> for SourceFilesFailure {
    fn from(error: SourceFailure) -> Self {
        Self::Source(error)
    }
}
impl From<ReadSourceFailure<FileReadFailure>> for SourceFilesFailure {
    fn from(error: ReadSourceFailure<FileReadFailure>) -> Self {
        match error.into_kind() {
            ReadSourceFailureKind::Source(error) => Self::Source(error),
            ReadSourceFailureKind::Stream(error) => Self::File(error),
        }
    }
}
