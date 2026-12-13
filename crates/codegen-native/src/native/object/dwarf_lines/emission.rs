//! Translation of dev/src/native/object/dwarf_lines.cpp.
use super::code_location_h::CodeLocation;
use super::dwarf_bytes_h::DwarfBytes;
use super::dwarf_format_h::{
    Attribute as A, ExtendedLineOpcode as E, Form as F, LineOpcode as L, Tag as T,
};
use super::dwarf_lines_h::{DwarfLines, Function, Variable};
use super::dwarf_scopes_h::DwarfScopes;
use super::dwarf_types_h::{DwarfTypes, EntryTargets};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::lowir_instruction_h::{DebugLocation, SymbolId, kNoId};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::Program;
use super::mir_h::{Function as MachineFunction, in_aligned_region};
use super::object_file_h::{
    Binding, ObjectFile, R_X86_64_32, R_X86_64_64, Relocation, Section, SectionKind, Symbol,
    SymbolType,
};
use crate::compat::{BadAlloc, owned::Owned, vector};
use std::ffi::CStr;

#[derive(Default)]
struct FileHash;
impl FlatMapHash<NameId> for FileHash {
    fn hash(&self, file: &NameId) -> u64 {
        u64::from(*file)
    }
}
struct LineEncoder<'a> {
    types_: Option<Owned<DwarfTypes<'a>>>,
    program_: &'a Program,
    functions_: &'a [Function],
    locations_: &'a [CodeLocation],
    symbols_: &'a [u32],
    variables_: &'a [Variable],
    files_index_: FlatMap<NameId, u32, FileHash>,
    files_: Vec<NameId>,
    line_: u32,
    info_: u32,
    strings_: u32,
    abbreviation_: u32,
    ranges_: u32,
    line_symbol_: u32,
    info_symbol_: u32,
    strings_symbol_: u32,
    abbreviation_symbol_: u32,
    ranges_symbol_: u32,
}
impl<'a> LineEncoder<'a> {
    fn new(
        program: &'a Program,
        functions: &'a [Function],
        locations: &'a [CodeLocation],
        symbols: &'a [u32],
        variables: &'a [Variable],
    ) -> Self {
        Self {
            types_: None,
            program_: program,
            functions_: functions,
            locations_: locations,
            symbols_: symbols,
            variables_: variables,
            files_index_: FlatMap::new(),
            files_: Vec::new(),
            line_: 0,
            info_: 0,
            strings_: 0,
            abbreviation_: 0,
            ranges_: 0,
            line_symbol_: 0,
            info_symbol_: 0,
            strings_symbol_: 0,
            abbreviation_symbol_: 0,
            ranges_symbol_: 0,
        }
    }
    fn file(&mut self, name: NameId) -> Result<u32, BadAlloc> {
        if name == 0 {
            return Ok(0);
        }
        let found = self.files_index_.find_mut(&name).copied();
        if let Some(value) = found {
            return Ok(value);
        }
        crate::compat::cpp_try!(vector::push(&mut self.files_, name));
        let index = self.files_.len() as u32;
        crate::compat::cpp_try!(self.files_index_.insert(&name, &index));
        Ok(index)
    }
    fn collect_files(&mut self) -> Result<(), BadAlloc> {
        for function in self.functions_ {
            if self.symbols_[function.symbol as usize] == kNoId {
                continue;
            }
            crate::compat::cpp_try!(self.file(function.declaration.file));
            for i in 0..function.count {
                crate::compat::cpp_try!(
                    self.file(
                        self.locations_[function.first.wrapping_add(i) as usize]
                            .location
                            .file,
                    )
                );
            }
        }
        Ok(())
    }
    // The source's output methods reach the object through its retained
    // reference. Here encode lends the object, and each writer receives the
    // sections it writes, borrowed disjointly: a reference into a section the
    // writer's out also covers goes through out (the source writes both
    // through the same section).
    fn section(
        &mut self,
        object: &mut ObjectFile,
        name: &CStr,
        symbol: &mut u32,
    ) -> Result<u32, BadAlloc> {
        let index =
            crate::compat::cpp_try!(object.add_section_name(name, SectionKind::Metadata, 1));
        let entry = Symbol {
            r#type: SymbolType::Section,
            section: index,
            ..Symbol::default()
        };
        *symbol = crate::compat::cpp_try!(object.add_symbol(&entry));
        Ok(index)
    }
    // out writes the referring section's bytes and relocations is its list.
    fn reference(
        out: &mut DwarfBytes,
        relocations: &mut Vec<Relocation>,
        symbol: u32,
        width: u32,
        addend: i64,
    ) -> Result<(), BadAlloc> {
        let offset = out.bytes_.len() as u64;
        crate::compat::cpp_try!(out.fixed(0, width));
        crate::compat::cpp_try!(vector::push(
            relocations,
            Relocation {
                offset,
                r#type: if width == 8 { R_X86_64_64 } else { R_X86_64_32 },
                symbol,
                addend,
            },
        ));
        Ok(())
    }
    fn abbreviations(&mut self, object: &mut ObjectFile) -> Result<(), BadAlloc> {
        let mut out = DwarfBytes::new(&mut object.sections[self.abbreviation_ as usize].bytes);
        let unit = [
            [A::Name.0, F::StringPointer.0],
            [A::Producer.0, F::StringPointer.0],
            [A::Language.0, F::Data2.0],
            [A::StatementList.0, F::SectionOffset.0],
            [A::Ranges.0, F::SectionOffset.0],
            [A::LowPc.0, F::Address.0],
        ];
        let function = [
            [A::Name.0, F::StringPointer.0],
            [A::LinkageName.0, F::StringPointer.0],
            [A::LowPc.0, F::Address.0],
            [A::HighPc.0, F::Data8.0],
            [A::DeclFile.0, F::Unsigned.0],
            [A::DeclLine.0, F::Unsigned.0],
            [A::External.0, F::Flag.0],
            [A::FrameBase.0, F::ExpressionLocation.0],
        ];
        let entry = |out: &mut DwarfBytes,
                     code: u32,
                     tag: u32,
                     children: bool,
                     attributes: &[[u32; 2]],
                     count: usize|
         -> Result<(), BadAlloc> {
            crate::compat::cpp_try!(out.uleb(u64::from(code)));
            crate::compat::cpp_try!(out.uleb(u64::from(tag)));
            crate::compat::cpp_try!(out.fixed(u64::from(children), 1));
            for attribute in attributes.iter().take(count) {
                crate::compat::cpp_try!(out.uleb(u64::from(attribute[0])));
                crate::compat::cpp_try!(out.uleb(u64::from(attribute[1])));
            }
            crate::compat::cpp_try!(out.uleb(0));
            crate::compat::cpp_try!(out.uleb(0));
            Ok(())
        };
        crate::compat::cpp_try!(entry(
            &mut out,
            1,
            T::CompileUnit.0,
            true,
            &unit,
            unit.len()
        ));
        crate::compat::cpp_try!(entry(
            &mut out,
            2,
            T::Subprogram.0,
            true,
            &function,
            function.len(),
        ));
        if let Some(types) = &mut self.types_ {
            crate::compat::cpp_try!(types.get_mut().abbreviations(&mut out));
            let lexical = [[A::Ranges.0, F::SectionOffset.0]];
            crate::compat::cpp_try!(entry(&mut out, 8, T::LexicalBlock.0, true, &lexical, 1));
        }
        crate::compat::cpp_try!(out.uleb(0));
        Ok(())
    }
    fn line_table(&mut self, object: &mut ObjectFile) -> Result<(), BadAlloc> {
        let Section {
            bytes, relocations, ..
        } = &mut object.sections[self.line_ as usize];
        let mut out = DwarfBytes::new(bytes);
        crate::compat::cpp_try!(out.fixed(0, 4));
        crate::compat::cpp_try!(out.fixed(4, 2));
        crate::compat::cpp_try!(out.fixed(0, 4));
        crate::compat::cpp_try!(out.fixed(1, 1));
        crate::compat::cpp_try!(out.fixed(1, 1));
        crate::compat::cpp_try!(out.fixed(1, 1));
        crate::compat::cpp_try!(out.fixed(0xfb, 1));
        crate::compat::cpp_try!(out.fixed(14, 1));
        crate::compat::cpp_try!(out.fixed(13, 1));
        let arguments = [0u8, 1, 1, 1, 1, 0, 0, 0, 1, 0, 0, 1];
        for count in arguments {
            crate::compat::cpp_try!(out.fixed(u64::from(count), 1));
        }
        crate::compat::cpp_try!(out.fixed(0, 1));
        for &name in &self.files_ {
            crate::compat::cpp_try!(out.text(self.program_.spelling_cstr(name)));
            crate::compat::cpp_try!(out.uleb(0));
            crate::compat::cpp_try!(out.uleb(0));
            crate::compat::cpp_try!(out.uleb(0));
        }
        crate::compat::cpp_try!(out.fixed(0, 1));
        out.patch32(6, out.size().wrapping_sub(10));
        for function in self.functions_ {
            if self.symbols_[function.symbol as usize] != kNoId {
                crate::compat::cpp_try!(self.sequence(&mut out, relocations, function));
            }
        }
        out.patch32(0, out.size().wrapping_sub(4));
        Ok(())
    }
    // out writes the line section and relocations is its list.
    fn sequence(
        &mut self,
        out: &mut DwarfBytes,
        relocations: &mut Vec<Relocation>,
        function: &Function,
    ) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(out.fixed(0, 1));
        crate::compat::cpp_try!(out.uleb(9));
        crate::compat::cpp_try!(out.fixed(u64::from(E::SetAddress.0), 1));
        crate::compat::cpp_try!(Self::reference(
            out,
            relocations,
            self.symbols_[function.symbol as usize],
            8,
            0,
        ));
        let (mut pc, mut current_file, mut column) = (0u32, 1u32, 0u32);
        let mut line = 1i64;
        for i in 0..function.count {
            let row = &self.locations_[function.first.wrapping_add(i) as usize];
            let index = crate::compat::cpp_try!(self.file(row.location.file));
            if index != current_file {
                crate::compat::cpp_try!(out.fixed(u64::from(L::SetFile.0), 1));
                crate::compat::cpp_try!(out.uleb(u64::from(index)));
                current_file = index;
            }
            if line != i64::from(row.location.line) {
                crate::compat::cpp_try!(out.fixed(u64::from(L::AdvanceLine.0), 1));
                crate::compat::cpp_try!(out.sleb(i64::from(row.location.line) - line));
                line = i64::from(row.location.line);
            }
            if column != row.location.column {
                crate::compat::cpp_try!(out.fixed(u64::from(L::SetColumn.0), 1));
                crate::compat::cpp_try!(out.uleb(u64::from(row.location.column)));
                column = row.location.column;
            }
            if pc != row.offset {
                crate::compat::cpp_try!(out.fixed(u64::from(L::AdvancePc.0), 1));
                crate::compat::cpp_try!(out.uleb(u64::from(row.offset.wrapping_sub(pc))));
                pc = row.offset;
            }
            crate::compat::cpp_try!(out.fixed(u64::from(L::Copy.0), 1));
        }
        crate::compat::cpp_try!(out.fixed(u64::from(L::AdvancePc.0), 1));
        crate::compat::cpp_try!(out.uleb(u64::from(function.size.wrapping_sub(pc))));
        crate::compat::cpp_try!(out.fixed(0, 1));
        crate::compat::cpp_try!(out.uleb(1));
        crate::compat::cpp_try!(out.fixed(u64::from(E::EndSequence.0), 1));
        Ok(())
    }
    // out writes the information section; targets holds its relocations and
    // the string section; ranges is the range section; symbols and names are
    // the object's symbol and string tables.
    fn function_info(
        &mut self,
        out: &mut DwarfBytes,
        targets: &mut EntryTargets<'_>,
        ranges: &mut Section,
        symbols: &[Symbol],
        names: &[u8],
        function: &Function,
    ) -> Result<(), BadAlloc> {
        let symbol = self.symbols_[function.symbol as usize];
        let name_offset = symbols[symbol as usize].name;
        let spelling = CStr::from_bytes_until_nul(&names[name_offset as usize..])
            .expect("symbol name inside the string table");
        let name = crate::compat::cpp_try!(DwarfBytes::new(targets.strings).text(spelling));
        crate::compat::cpp_try!(out.uleb(2));
        crate::compat::cpp_try!(Self::reference(
            out,
            targets.relocations,
            self.strings_symbol_,
            4,
            i64::from(name),
        ));
        crate::compat::cpp_try!(Self::reference(
            out,
            targets.relocations,
            self.strings_symbol_,
            4,
            i64::from(name),
        ));
        crate::compat::cpp_try!(Self::reference(out, targets.relocations, symbol, 8, 0));
        crate::compat::cpp_try!(out.fixed(u64::from(function.size), 8));
        let declared = if function.declaration.present() {
            function.declaration
        } else {
            self.locations_[function.first as usize].location
        };
        crate::compat::cpp_try!(
            out.uleb(u64::from(crate::compat::cpp_try!(self.file(declared.file))))
        );
        crate::compat::cpp_try!(out.uleb(u64::from(declared.line)));
        crate::compat::cpp_try!(out.fixed(
            u64::from(symbols[symbol as usize].binding != Binding::Local),
            1,
        ));
        crate::compat::cpp_try!(out.uleb(1));
        crate::compat::cpp_try!(out.fixed(0x9c, 1));
        if let Some(types) = self.types_.as_mut()
            && (function.symbol as usize) < self.program_.debug.get().unwrap().functions.len()
            && !self.program_.debug.get().unwrap().functions[function.symbol as usize]
                .locals
                .is_empty()
        {
            crate::compat::cpp_try!(
                crate::compat::cpp_try!(DwarfScopes::new(
                    self.program_,
                    function,
                    self.variables_,
                    self.locations_,
                ))
                .write(
                    out,
                    types.get_mut(),
                    targets,
                    ranges,
                    self.ranges_symbol_,
                    symbol,
                )
            );
        }
        crate::compat::cpp_try!(out.uleb(0));
        Ok(())
    }
    fn information(&mut self, object: &mut ObjectFile) -> Result<(), BadAlloc> {
        let ObjectFile {
            sections,
            symbols,
            strings: names,
            ..
        } = object;
        // The three sections are distinct: encode created each one.
        let [information, strings, ranges] = sections
            .get_disjoint_mut([
                self.info_ as usize,
                self.strings_ as usize,
                self.ranges_ as usize,
            ])
            .expect("distinct debug sections");
        let Section {
            bytes, relocations, ..
        } = information;
        let mut out = DwarfBytes::new(bytes);
        let mut targets = EntryTargets {
            relocations,
            strings: &mut strings.bytes,
        };
        crate::compat::cpp_try!(out.fixed(0, 4));
        crate::compat::cpp_try!(out.fixed(4, 2));
        crate::compat::cpp_try!(Self::reference(
            &mut out,
            targets.relocations,
            self.abbreviation_symbol_,
            4,
            0,
        ));
        crate::compat::cpp_try!(out.fixed(8, 1));
        crate::compat::cpp_try!(out.uleb(1));
        let name = crate::compat::cpp_try!(
            DwarfBytes::new(targets.strings).text(self.program_.spelling_cstr(self.files_[0]))
        );
        crate::compat::cpp_try!(Self::reference(
            &mut out,
            targets.relocations,
            self.strings_symbol_,
            4,
            i64::from(name),
        ));
        let producer = crate::compat::cpp_try!(DwarfBytes::new(targets.strings).text(c"cppgm"));
        crate::compat::cpp_try!(Self::reference(
            &mut out,
            targets.relocations,
            self.strings_symbol_,
            4,
            i64::from(producer),
        ));
        crate::compat::cpp_try!(out.fixed(4, 2));
        crate::compat::cpp_try!(Self::reference(
            &mut out,
            targets.relocations,
            self.line_symbol_,
            4,
            0,
        ));
        crate::compat::cpp_try!(Self::reference(
            &mut out,
            targets.relocations,
            self.ranges_symbol_,
            4,
            0,
        ));
        crate::compat::cpp_try!(out.fixed(0, 8));
        for function in self.functions_ {
            if self.symbols_[function.symbol as usize] != kNoId {
                let Section {
                    bytes, relocations, ..
                } = &mut *ranges;
                let mut range_bytes = DwarfBytes::new(bytes);
                crate::compat::cpp_try!(Self::reference(
                    &mut range_bytes,
                    relocations,
                    self.symbols_[function.symbol as usize],
                    8,
                    0,
                ));
                crate::compat::cpp_try!(Self::reference(
                    &mut range_bytes,
                    relocations,
                    self.symbols_[function.symbol as usize],
                    8,
                    i64::from(function.size),
                ));
            }
        }
        crate::compat::cpp_try!(DwarfBytes::new(&mut ranges.bytes).fixed(0, 8));
        crate::compat::cpp_try!(DwarfBytes::new(&mut ranges.bytes).fixed(0, 8));
        for function in self.functions_ {
            if self.symbols_[function.symbol as usize] != kNoId {
                crate::compat::cpp_try!(self.function_info(
                    &mut out,
                    &mut targets,
                    ranges,
                    symbols,
                    names,
                    function,
                ));
            }
        }
        if let Some(types) = &mut self.types_ {
            crate::compat::cpp_try!(types.get_mut().entries(&mut out, &mut targets));
            types.get_mut().finish(&mut out);
        }
        crate::compat::cpp_try!(out.uleb(0));
        out.patch32(0, out.size().wrapping_sub(4));
        Ok(())
    }
    fn encode(&mut self, object: &mut ObjectFile) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.collect_files());
        if self.files_.is_empty() {
            return Ok(());
        }
        let mut symbol = 0;
        self.line_ = crate::compat::cpp_try!(self.section(object, c".debug_line", &mut symbol));
        self.line_symbol_ = symbol;
        self.info_ = crate::compat::cpp_try!(self.section(object, c".debug_info", &mut symbol));
        self.info_symbol_ = symbol;
        self.strings_ = crate::compat::cpp_try!(self.section(object, c".debug_str", &mut symbol));
        self.strings_symbol_ = symbol;
        self.abbreviation_ =
            crate::compat::cpp_try!(self.section(object, c".debug_abbrev", &mut symbol));
        self.abbreviation_symbol_ = symbol;
        self.ranges_ = crate::compat::cpp_try!(self.section(object, c".debug_ranges", &mut symbol));
        self.ranges_symbol_ = symbol;
        if !self.program_.debug.is_null() {
            self.types_ = Some(crate::compat::cpp_try!(Owned::try_new_with(|| {
                DwarfTypes::new(self.program_, self.strings_symbol_)
            })));
        }
        crate::compat::cpp_try!(self.abbreviations(object));
        crate::compat::cpp_try!(self.line_table(object));
        crate::compat::cpp_try!(self.information(object));
        for section in [
            self.line_,
            self.info_,
            self.strings_,
            self.abbreviation_,
            self.ranges_,
        ] {
            let target = &mut object.sections[section as usize];
            target.size = target.bytes.len() as u64;
        }
        Ok(())
    }
}
impl Drop for LineEncoder<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.files_));
        // C++ destroys files, index, then types. Replace the map with an empty
        // nonallocating owner so its destructor runs at the original boundary.
        drop(std::mem::replace(&mut self.files_index_, FlatMap::new()));
        drop(self.types_.take());
    }
}
impl DwarfLines {
    pub fn append(
        &mut self,
        symbol: SymbolId,
        size: u32,
        declaration: DebugLocation,
        locations: &[CodeLocation],
        machine: &MachineFunction,
        frame_base: i32,
    ) -> Result<(), BadAlloc> {
        let first = self.locations_.len() as u32;
        for row in locations {
            if row.offset < size && row.location.present() {
                crate::compat::cpp_try!(vector::push(&mut self.locations_, *row));
            }
        }
        let count = (self.locations_.len() as u32).wrapping_sub(first);
        if count != 0 {
            let first_variable = self.variables_.len() as u32;
            for slot in &machine.debug_slots {
                let aligned = in_aligned_region(machine, slot.offset);
                crate::compat::cpp_try!(vector::push(
                    &mut self.variables_,
                    Variable {
                        slot: slot.slot,
                        offset: if aligned {
                            slot.offset.wrapping_sub(machine.aligned_disp)
                        } else {
                            slot.offset.wrapping_add(frame_base)
                        },
                        aligned,
                    },
                ));
            }
            crate::compat::cpp_try!(vector::push(
                &mut self.functions_,
                Function {
                    symbol,
                    size,
                    declaration,
                    first,
                    count,
                    first_variable,
                    variable_count: (self.variables_.len() as u32).wrapping_sub(first_variable),
                },
            ));
        }
        Ok(())
    }
    pub fn write(
        &self,
        object: &mut ObjectFile,
        program: &Program,
        object_symbols: &[u32],
    ) -> Result<(), BadAlloc> {
        LineEncoder::new(
            program,
            &self.functions_,
            &self.locations_,
            object_symbols,
            &self.variables_,
        )
        .encode(object)
    }
}
