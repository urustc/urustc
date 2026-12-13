//! Translation of dev/src/preprocess/source/source_files.cpp.

use super::arena_h::CoPool;
use super::identifier_table_h::Identifier;
use super::preprocess_error_h::PreprocessError;
use super::source_buffer_h::{SourceBuffer, SourceTranslation};
use super::source_files_h::*;
use crate::compat::BadAlloc;
use crate::compat::algorithm::lower_bound;
use crate::compat::byte_string::ByteString;
use crate::compat::file_input::{FileInput, path_prefix, stat_path};
use crate::compat::hash_map::UnorderedMap;
use crate::compat::vector;
use std::cell::{Cell, Ref, RefCell, RefMut};

pub fn GetFileIdentity(path: &ByteString, identity: &mut FileIdentity) -> bool {
    let Some(info) = stat_path(path_prefix(path)) else {
        return false;
    };
    if info.mode & 0o170000 != 0o100000 {
        return false;
    }
    identity.device = info.device;
    identity.inode = info.inode;
    true
}

impl SourceFileData {
    pub fn physical_line(&self, offset: u32) -> Result<u32, BadAlloc> {
        let line_starts = &self.line_starts_;
        if line_starts.is_empty() {
            let data = self.buffer_.data();
            let size = self.buffer_.size();
            crate::compat::cpp_try!(line_starts.push(self.buffer_.begin_offset()));
            let mut at = self.buffer_.begin_offset();
            while at < size {
                let found = data[at as usize..size as usize]
                    .iter()
                    .position(|&c| c == b'\n');
                let Some(found) = found else {
                    break;
                };
                at = (at + found as u32).wrapping_add(1);
                crate::compat::cpp_try!(line_starts.push(at));
            }
        }
        Ok(line_starts.upper_bound(offset) as u32)
    }

    pub fn physical_column(&self, offset: u32) -> Result<u32, BadAlloc> {
        let line = crate::compat::cpp_try!(self.physical_line(offset));
        let start = self
            .line_starts_
            .at(if line == 0 { 0 } else { line - 1 } as usize);
        Ok(if offset > start {
            (offset - start).wrapping_add(1)
        } else {
            1
        })
    }
}

impl<'a> SourceFiles<'a> {
    pub fn new(files: CoPool<'a, Identifier, SourceFileData>) -> Self {
        Self::with_translation(files, SourceTranslation::default())
    }

    pub fn with_translation(
        files: CoPool<'a, Identifier, SourceFileData>,
        translation: SourceTranslation,
    ) -> Self {
        Self {
            files_: files,
            by_identity_: RefCell::new(UnorderedMap::new()),
            by_path_: RefCell::new(UnorderedMap::new()),
            inclusions_: RefCell::new(Vec::new()),
            next_base_: Cell::new(0),
            translation_: translation,
            #[cfg(not(feature = "telemetry-off"))]
            bytes_read_: Cell::new(0),
            #[cfg(feature = "telemetry-off")]
            bytes_read_: Cell::new(super::telemetry_h::Counter::from_value(0)),
        }
    }

    fn record_bytes(&self, size: u32) {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.bytes_read_
                .set(self.bytes_read_.get().wrapping_add(size as u64));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.bytes_read_.get();
            counter.add_value(size as u64);
            self.bytes_read_.set(counter);
        }
    }

    pub fn open(
        &self,
        path: &ByteString,
    ) -> Result<Option<SourceFileHandle<'a>>, SourceFilesFailure> {
        if let Some(cached) = self.by_path_.borrow().find(path.as_bytes()) {
            return Ok(cached);
        }
        let file = crate::compat::cpp_try!(self.find_or_read(path));
        crate::compat::cpp_try!(self.by_path_.borrow_mut().emplace(path.as_bytes(), file));
        Ok(file)
    }

    pub fn open_primary(
        &self,
        path: &ByteString,
    ) -> Result<Option<SourceFileHandle<'a>>, SourceFilesFailure> {
        if let Some(regular) = self.open(path)? {
            return Ok(Some(regular));
        }
        let Some(info) = stat_path(path_prefix(path)) else {
            return Ok(None);
        };
        if info.mode & 0o170000 != 0o020000 {
            return Ok(None);
        }
        let Some(mut stream) = FileInput::open(path)? else {
            return Ok(None);
        };
        let mut text = ByteString::new();
        let mut cursor = 0;
        while let Some(byte) = stream
            .next_byte(&mut cursor)
            .map_err(SourceFilesFailure::File)?
        {
            text.push_back(byte)?;
        }
        self.add_text(ByteString::from_bytes(path.as_bytes())?, text)
            .map(Some)
    }

    fn find_or_read(
        &self,
        path: &ByteString,
    ) -> Result<Option<SourceFileHandle<'a>>, SourceFilesFailure> {
        let mut identity = FileIdentity {
            device: 0,
            inode: 0,
        };
        if !GetFileIdentity(path, &mut identity) {
            return Ok(None);
        }
        if let Some(found) = self.by_identity_.borrow().find(&identity) {
            return Ok(Some(found));
        }
        let Some(mut input) = crate::compat::cpp_try!(FileInput::open(path)) else {
            return Ok(None);
        };
        let file = crate::compat::cpp_try!(self.files_.try_push_leaking_on_oom(
            || -> Result<_, SourceFilesFailure> {
                let buffer = crate::compat::cpp_try!(SourceBuffer::ReadFrom_with_translation(
                    &mut input,
                    self.translation_
                ));
                Ok(SourceFileData::new(
                    crate::compat::cpp_try!(ByteString::from_bytes(path.as_bytes())),
                    &identity,
                    true,
                    buffer,
                ))
            }
        ));
        self.record_bytes(file.buffer().size());
        crate::compat::cpp_try!(self.by_identity_.borrow_mut().emplace(&identity, file));
        Ok(Some(file))
    }

    pub fn add_text(
        &self,
        name: ByteString,
        text: ByteString,
    ) -> Result<SourceFileHandle<'a>, SourceFilesFailure> {
        let file = crate::compat::cpp_try!(self.files_.try_push_leaking_on_oom(
            || -> Result<_, SourceFilesFailure> {
                Ok(SourceFileData::new(
                    name,
                    &FileIdentity {
                        device: 0,
                        inode: 0,
                    },
                    false,
                    crate::compat::cpp_try!(SourceBuffer::with_translation(
                        text,
                        self.translation_
                    )),
                ))
            }
        ));
        self.record_bytes(file.buffer().size());
        Ok(file)
    }

    pub fn enter(
        &self,
        file: SourceFileHandle<'a>,
        presumed_name: ByteString,
        parent: u32,
        included_at: u32,
    ) -> Result<u32, SourceFilesFailure> {
        let base = self.next_base_.get();
        let end = base as u64 + file.buffer().size() as u64 + 1;
        if end > u32::MAX as u64 {
            return Err(SourceFilesFailure::Preprocess(crate::compat::cpp_try!(
                PreprocessError::new(0, c"the translation unit exceeds the source location space",)
            )));
        }
        let mut inclusions = self.inclusions_.borrow_mut();
        crate::compat::cpp_try!(vector::push(
            &mut inclusions,
            SourceInclusion {
                base,
                parent,
                file,
                presumed_name,
                line_delta: 0,
                file_literal: Cell::new(None),
                included_at,
                earlier: Vec::new(),
                system_from: kNoLocation,
            },
        ));
        self.next_base_.set(end as u32);
        Ok((inclusions.len() - 1) as u32)
    }

    #[inline]
    #[doc(hidden)]
    pub fn inclusion_at_mut_view(&self, location: u32) -> RefMut<'_, SourceInclusion<'a>> {
        RefMut::map(self.inclusions_.borrow_mut(), |inclusions| {
            let index = Self::inclusions_through_slice(inclusions, location).wrapping_sub(1);
            &mut inclusions[index]
        })
    }

    pub fn inclusion_at(&self, location: u32) -> Ref<'_, SourceInclusion<'a>> {
        Ref::map(self.inclusions_.borrow(), |inclusions| {
            let index = Self::inclusions_through_slice(inclusions, location).wrapping_sub(1);
            &inclusions[index]
        })
    }

    #[inline(always)]
    pub fn inclusions_through_slice(inclusions: &[SourceInclusion<'a>], location: u32) -> usize {
        lower_bound(inclusions, &location, &|inclusion, value| {
            *value >= inclusion.base
        })
    }
}
