use crate::compat::byte_string::ByteString;
use crate::compat::{BadAlloc, node::Must as _};
use crate::*;
use urc_memory::append_frozen::AppendFrozenVec;

/// Linker input loan. The object records can move and their sections can be
/// changed, but publishing a string-table borrow freezes its allocation for
/// the whole loan. Only newly appended records are offered for construction.
pub(crate) struct LinkObjects<'a>(AppendFrozenVec<'a, object_file_h::ObjectFile>);

impl<'a> LinkObjects<'a> {
    pub(crate) fn new(objects: &'a mut Vec<object_file_h::ObjectFile>) -> Self {
        Self(AppendFrozenVec::new(objects, |file| &file.strings))
    }

    pub(crate) fn strings(&self, index: usize) -> &'a [u8] {
        self.0.frozen_bytes(index)
    }

    pub(crate) fn reserve_move(&mut self, capacity: usize) -> Result<(), BadAlloc> {
        self.0.reserve_move(capacity)
    }

    pub(crate) fn append(
        &mut self,
        object: object_file_h::ObjectFile,
    ) -> Result<&mut object_file_h::ObjectFile, BadAlloc> {
        self.0.append(object)
    }

    pub(crate) fn append_with(
        &mut self,
        build: impl FnOnce() -> Result<object_file_h::ObjectFile, BadAlloc>,
    ) -> Result<&mut object_file_h::ObjectFile, BadAlloc> {
        self.0.append_with(build)
    }

    pub(crate) fn group_sections(
        &mut self,
        index: usize,
    ) -> (&[object_file_h::Group], &mut [object_file_h::Section]) {
        let (groups, sections) =
            self.0
                .split_ref_mut(index, |file| &file.groups, |file| &file.sections);
        (groups, sections)
    }

    pub(crate) fn section(
        &mut self,
        index: usize,
        section: usize,
    ) -> (&ByteString, &mut object_file_h::Section) {
        let (path, sections) =
            self.0
                .split_ref_mut(index, |file| &file.path, |file| &file.sections);
        (path, &mut sections[section])
    }
}

impl std::ops::Deref for LinkObjects<'_> {
    type Target = [object_file_h::ObjectFile];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(test)]
mod link_objects_tests {
    use super::LinkObjects;
    use crate::object_file_h::{Group, ObjectFile, SectionKind};

    #[test]
    fn link_object_name_loan_survives_append_and_section_edit() {
        let mut file = ObjectFile::new().unwrap();
        let name = file.add_string(b"retained symbol").unwrap() as usize;
        let index = file
            .add_section_name(c".text", SectionKind::Text, 1)
            .unwrap() as usize;
        file.groups.push(Group {
            signature: 0,
            sections: vec![index as u32],
        });
        let mut objects = vec![file];
        let strings = {
            let mut inputs = LinkObjects::new(&mut objects);
            let record = inputs.as_ptr();
            let strings = inputs.strings(0);
            let start = strings.as_ptr();
            inputs.reserve_move(3).unwrap();
            assert_ne!(record, inputs.as_ptr());
            let next = inputs.append_with(ObjectFile::new).unwrap();
            let added_name = next.add_string(b"new symbol").unwrap() as usize;
            let appended = inputs.strings(1);
            let (groups, sections) = inputs.group_sections(0);
            sections[groups[0].sections[0] as usize].bytes.push(19);
            let (_, section) = inputs.section(0, index);
            assert_eq!(section.bytes, [19]);
            section.bytes.push(23);
            assert_eq!(&appended[added_name..], b"new symbol\0");
            assert_eq!(start, inputs.strings(0).as_ptr());
            strings
        };
        assert_eq!(&strings[name..name + 16], b"retained symbol\0");
        assert_eq!(objects[0].sections[index].bytes, [19, 23]);
    }
}
