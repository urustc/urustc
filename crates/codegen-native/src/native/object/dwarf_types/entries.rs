//! Translation of dev/src/native/object/dwarf_types.cpp.
use super::dwarf_bytes_h::DwarfBytes;
use super::dwarf_format_h::{Attribute as DwarfAttribute, Form, Tag};
use super::dwarf_lines_h::Variable;
use super::dwarf_types_h::{DwarfTypes, EntryTargets, Reference};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::lowir_debug_info_h::*;
use super::lowir_instruction_h::kNoId;
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::Program;
use super::object_file_h::{R_X86_64_32, Relocation};
use crate::compat::{BadAlloc, vector};

const MName: u32 = 1;
const MType: u32 = 2;
const MBytes: u32 = 4;
const MEncoding: u32 = 8;
const MOffset: u32 = 16;
const MBits: u32 = 32;
const MBitOffset: u32 = 64;
const MConstant: u32 = 128;
const MDeclaration: u32 = 256;
const MArtificial: u32 = 512;
const MContaining: u32 = 1024;
const MVirtuality: u32 = 2048;
const MEnumClass: u32 = 4096;
const MExternal: u32 = 8192;
const MConstExpr: u32 = 16384;
pub(super) fn specification(r#type: &DebugType) -> u64 {
    let mut tag = Tag::UnspecifiedType.0;
    let mut children = false;
    let mut mask = if r#type.name != 0 { MName } else { 0 };
    if r#type.r#type != 0 {
        mask |= MType;
    }
    match r#type.kind {
        DebugKind::Base => {
            tag = Tag::BaseType.0;
            mask |= MBytes | MEncoding;
        }
        DebugKind::Pointer => {
            tag = Tag::PointerType.0;
            mask |= MBytes;
        }
        DebugKind::Reference => {
            tag = Tag::ReferenceType.0;
            mask |= MBytes;
        }
        DebugKind::RvalueReference => {
            tag = Tag::RvalueReferenceType.0;
            mask |= MBytes;
        }
        DebugKind::Const => {
            tag = Tag::ConstType.0;
        }
        DebugKind::Volatile => {
            tag = Tag::VolatileType.0;
        }
        DebugKind::Array => {
            tag = Tag::ArrayType.0;
            children = true;
        }
        DebugKind::Structure => {
            tag = Tag::StructureType.0;
            children = true;
            mask |= MBytes;
        }
        DebugKind::Union => {
            tag = Tag::UnionType.0;
            children = true;
            mask |= MBytes;
        }
        DebugKind::Enumeration => {
            tag = Tag::EnumerationType.0;
            children = true;
            mask |= MBytes;
        }
        DebugKind::Enumerator => {
            tag = Tag::Enumerator.0;
            mask |= MConstant;
        }
        DebugKind::Member => {
            tag = Tag::Member.0;
            mask |= if (r#type.flags & DF_BIT_FIELD.0) != 0 {
                MBits | MBitOffset
            } else {
                MOffset
            };
        }
        DebugKind::Inheritance => {
            tag = Tag::Inheritance.0;
            mask |= MOffset;
        }
        DebugKind::Namespace => {
            tag = Tag::Namespace.0;
            children = true;
        }
        DebugKind::Alias => {
            tag = Tag::Typedef.0;
        }
        DebugKind::Subroutine => {
            tag = Tag::SubroutineType.0;
            children = true;
        }
        DebugKind::Parameter => {
            tag = Tag::FormalParameter.0;
        }
        DebugKind::Constant => {
            tag = Tag::Member.0;
            mask |= MConstant | MDeclaration | MExternal | MConstExpr;
        }
        DebugKind::Method => {
            tag = Tag::Subprogram.0;
            children = true;
        }
        _ => {}
    }
    if (r#type.flags & DF_DECLARATION.0) != 0 {
        mask |= MDeclaration;
    }
    if (r#type.flags & DF_ARTIFICIAL.0) != 0 {
        mask |= MArtificial;
    }
    if (r#type.flags & DF_POLYMORPHIC.0) != 0 {
        mask |= MContaining;
    }
    if (r#type.flags & DF_VIRTUAL_METHOD.0) != 0 {
        mask |= MVirtuality;
    }
    if (r#type.flags & DF_SCOPED_ENUM.0) != 0 {
        mask |= MEnumClass;
    }
    (u64::from(mask) << 16) | (if children { 0x100 } else { 0 }) | u64::from(tag)
}

#[derive(Default)]
struct SpecHash;
impl FlatMapHash<u64> for SpecHash {
    fn hash(&self, key: &u64) -> u64 {
        key.wrapping_mul(0x9e3779b97f4a7c15)
    }
}
struct Attribute {
    mask: u32,
    name: u32,
    form: u32,
}
const kAttributes: &[Attribute] = &[
    Attribute {
        mask: MName,
        name: DwarfAttribute::Name.0,
        form: Form::StringPointer.0,
    },
    Attribute {
        mask: MType,
        name: DwarfAttribute::TypeReference.0,
        form: Form::Reference4.0,
    },
    Attribute {
        mask: MBytes,
        name: DwarfAttribute::ByteSize.0,
        form: Form::Unsigned.0,
    },
    Attribute {
        mask: MEncoding,
        name: DwarfAttribute::Encoding.0,
        form: Form::Data1.0,
    },
    Attribute {
        mask: MOffset,
        name: DwarfAttribute::DataMemberLocation.0,
        form: Form::Unsigned.0,
    },
    Attribute {
        mask: MBits,
        name: DwarfAttribute::BitSize.0,
        form: Form::Unsigned.0,
    },
    Attribute {
        mask: MBitOffset,
        name: DwarfAttribute::DataBitOffset.0,
        form: Form::Unsigned.0,
    },
    Attribute {
        mask: MConstant,
        name: DwarfAttribute::ConstantValue.0,
        form: Form::Data8.0,
    },
    Attribute {
        mask: MDeclaration,
        name: DwarfAttribute::Declaration.0,
        form: Form::FlagPresent.0,
    },
    Attribute {
        mask: MArtificial,
        name: DwarfAttribute::Artificial.0,
        form: Form::FlagPresent.0,
    },
    Attribute {
        mask: MContaining,
        name: DwarfAttribute::ContainingType.0,
        form: Form::Reference4.0,
    },
    Attribute {
        mask: MVirtuality,
        name: DwarfAttribute::Virtuality.0,
        form: Form::Data1.0,
    },
    Attribute {
        mask: MEnumClass,
        name: DwarfAttribute::EnumClass.0,
        form: Form::FlagPresent.0,
    },
    Attribute {
        mask: MExternal,
        name: DwarfAttribute::External.0,
        form: Form::FlagPresent.0,
    },
    Attribute {
        mask: MConstExpr,
        name: DwarfAttribute::ConstExpr.0,
        form: Form::FlagPresent.0,
    },
];
impl<'a> DwarfTypes<'a> {
    pub fn new(program: &'a Program, strings_symbol: u32) -> Result<Self, BadAlloc> {
        let debug = program.debug.get().unwrap();
        let mut result = Self {
            program_: program,
            debug_: debug,
            strings_symbol_: strings_symbol,
            specifications_: Vec::new(),
            codes_: Vec::new(),
            first_child_: Vec::new(),
            next_child_: Vec::new(),
            offsets_: Vec::new(),
            references_: Vec::new(),
        };
        let count = result.debug_.types.len() as u32;
        crate::compat::cpp_try!(vector::resize(&mut result.codes_, count as usize, 0));
        crate::compat::cpp_try!(vector::assign(
            &mut result.first_child_,
            count as usize,
            kNoId,
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut result.next_child_,
            count as usize,
            kNoId,
        ));
        crate::compat::cpp_try!(vector::resize(&mut result.offsets_, count as usize, 0));
        let mut known = FlatMap::<u64, u32, SpecHash>::new();
        for id in 1..count {
            let spec = specification(&result.debug_.types[id as usize]);
            let found = known.find_mut(&spec).copied();
            if let Some(value) = found {
                result.codes_[id as usize] = value;
            } else {
                result.codes_[id as usize] =
                    10u32.wrapping_add(result.specifications_.len() as u32);
                crate::compat::cpp_try!(known.insert(&spec, &result.codes_[id as usize]));
                crate::compat::cpp_try!(vector::push(&mut result.specifications_, spec));
            }
        }
        let mut id = count;
        loop {
            id = id.wrapping_sub(1);
            if id == 0 {
                break;
            }
            let parent = result.debug_.types[id as usize].parent;
            result.next_child_[id as usize] = result.first_child_[parent as usize];
            result.first_child_[parent as usize] = id;
        }
        Ok(result)
    }

    pub fn abbreviations(&mut self, out: &mut DwarfBytes) -> Result<(), BadAlloc> {
        {
            for code in 3..=6u32 {
                crate::compat::cpp_try!(out.uleb(code as u64));
                crate::compat::cpp_try!(out.uleb(Tag::Variable.0 as u64));
                crate::compat::cpp_try!(out.fixed(0, 1));
                crate::compat::cpp_try!(out.uleb(DwarfAttribute::Name.0 as u64));
                crate::compat::cpp_try!(out.uleb(Form::StringPointer.0 as u64));
                if code <= 4 {
                    crate::compat::cpp_try!(out.uleb(DwarfAttribute::TypeReference.0 as u64));
                    crate::compat::cpp_try!(out.uleb(Form::Reference4.0 as u64));
                }
                if (code & 1) != 0 {
                    crate::compat::cpp_try!(out.uleb(DwarfAttribute::Location.0 as u64));
                    crate::compat::cpp_try!(out.uleb(Form::ExpressionLocation.0 as u64));
                }
                crate::compat::cpp_try!(out.uleb(0));
                crate::compat::cpp_try!(out.uleb(0));
            }
            crate::compat::cpp_try!(out.uleb(7));
            crate::compat::cpp_try!(out.uleb(Tag::SubrangeType.0 as u64));
            crate::compat::cpp_try!(out.fixed(0, 1));
            crate::compat::cpp_try!(out.uleb(DwarfAttribute::Count.0 as u64));
            crate::compat::cpp_try!(out.uleb(Form::Unsigned.0 as u64));
            crate::compat::cpp_try!(out.uleb(0));
            crate::compat::cpp_try!(out.uleb(0));
            let mut i = 0u32;
            while (i as usize) < self.specifications_.len() {
                let spec = self.specifications_[i as usize];
                crate::compat::cpp_try!(out.uleb(10u32.wrapping_add(i) as u64));
                crate::compat::cpp_try!(out.uleb(spec & 0xff));
                crate::compat::cpp_try!(out.fixed(u64::from((spec & 0x100) != 0), 1));
                for attribute in kAttributes {
                    if ((spec >> 16) & attribute.mask as u64) != 0 {
                        crate::compat::cpp_try!(out.uleb(attribute.name as u64));
                        crate::compat::cpp_try!(out.uleb(attribute.form as u64));
                    }
                }
                crate::compat::cpp_try!(out.uleb(0));
                crate::compat::cpp_try!(out.uleb(0));
                i = i.wrapping_add(1);
            }
        }
        Ok(())
    }

    fn name(
        &mut self,
        out: &mut DwarfBytes,
        targets: &mut EntryTargets<'_>,
        id: NameId,
    ) -> Result<(), BadAlloc> {
        let offset = crate::compat::cpp_try!(DwarfBytes::new(targets.strings).text(if id != 0 {
            self.program_.spelling_cstr(id)
        } else {
            c""
        }));
        crate::compat::cpp_try!(vector::push(
            targets.relocations,
            Relocation {
                offset: out.size() as u64,
                r#type: R_X86_64_32,
                symbol: self.strings_symbol_,
                addend: offset as i64,
            },
        ));
        crate::compat::cpp_try!(out.fixed(0, 4));
        Ok(())
    }

    fn reference(&mut self, out: &mut DwarfBytes, id: u32) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::push(
            &mut self.references_,
            Reference {
                offset: out.size(),
                r#type: id,
            },
        ));
        crate::compat::cpp_try!(out.fixed(0, 4));
        Ok(())
    }

    fn attributes(
        &mut self,
        out: &mut DwarfBytes,
        targets: &mut EntryTargets<'_>,
        r#type: &DebugType,
        id: u32,
        mask: u32,
    ) -> Result<(), BadAlloc> {
        if (mask & MName) != 0 {
            crate::compat::cpp_try!(self.name(out, targets, r#type.name));
        }
        if (mask & MType) != 0 {
            crate::compat::cpp_try!(self.reference(out, r#type.r#type));
        }
        if (mask & MBytes) != 0 {
            crate::compat::cpp_try!(out.uleb(r#type.bytes));
        }
        if (mask & MEncoding) != 0 {
            let encodings = [0u8, 2, 5, 6, 7, 8, 4, 3, 1];
            crate::compat::cpp_try!(out.fixed(encodings[r#type.encoding.0 as usize] as u64, 1));
        }
        if (mask & MOffset) != 0 {
            crate::compat::cpp_try!(out.uleb(r#type.bit_offset / 8));
        }
        if (mask & MBits) != 0 {
            crate::compat::cpp_try!(out.uleb(r#type.count));
        }
        if (mask & MBitOffset) != 0 {
            crate::compat::cpp_try!(out.uleb(r#type.bit_offset));
        }
        if (mask & MConstant) != 0 {
            crate::compat::cpp_try!(out.fixed(r#type.constant, 8));
        }
        if (mask & MContaining) != 0 {
            crate::compat::cpp_try!(self.reference(out, id));
        }
        if (mask & MVirtuality) != 0 {
            crate::compat::cpp_try!(out.fixed(1, 1));
        }
        Ok(())
    }

    fn entry(
        &mut self,
        out: &mut DwarfBytes,
        targets: &mut EntryTargets<'_>,
        id: u32,
    ) -> Result<(), BadAlloc> {
        self.offsets_[id as usize] = out.size();
        let r#type = self.debug_.types[id as usize];
        crate::compat::cpp_try!(out.uleb(self.codes_[id as usize] as u64));
        let spec = self.specifications_[self.codes_[id as usize].wrapping_sub(10) as usize];
        crate::compat::cpp_try!(self.attributes(out, targets, &r#type, id, (spec >> 16) as u32,));
        if (spec & 0x100) != 0 {
            if r#type.kind == DebugKind::Array {
                crate::compat::cpp_try!(out.uleb(7));
                crate::compat::cpp_try!(out.uleb(r#type.count));
            }
            crate::compat::cpp_try!(self.children(out, targets, id));
            crate::compat::cpp_try!(out.uleb(0));
        }
        Ok(())
    }

    fn children(
        &mut self,
        out: &mut DwarfBytes,
        targets: &mut EntryTargets<'_>,
        parent: u32,
    ) -> Result<(), BadAlloc> {
        let mut id = self.first_child_[parent as usize];
        while id != kNoId {
            crate::compat::cpp_try!(self.entry(out, targets, id));
            id = self.next_child_[id as usize];
        }
        Ok(())
    }

    pub fn entries(
        &mut self,
        out: &mut DwarfBytes,
        targets: &mut EntryTargets<'_>,
    ) -> Result<(), BadAlloc> {
        self.children(out, targets, 0)
    }

    pub fn finish(&mut self, out: &mut DwarfBytes) {
        for reference in &self.references_ {
            out.patch32(reference.offset, self.offsets_[reference.r#type as usize]);
        }
    }

    pub fn local(
        &mut self,
        out: &mut DwarfBytes,
        targets: &mut EntryTargets<'_>,
        local: &DebugLocal,
        variable: Option<&Variable>,
    ) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(out.uleb(
            (if local.r#type != 0 { 3 } else { 5 }) + if variable.is_some() { 0 } else { 1 },
        ));
        crate::compat::cpp_try!(self.name(out, targets, local.name));
        if local.r#type != 0 {
            crate::compat::cpp_try!(self.reference(out, local.r#type));
        }
        if let Some(variable) = variable {
            let mut expression = Vec::new();
            let mut bytes = DwarfBytes::new(&mut expression);
            crate::compat::cpp_try!(bytes.fixed(if variable.aligned { 0x7c } else { 0x91 }, 1));
            crate::compat::cpp_try!(bytes.sleb(variable.offset as i64));
            crate::compat::cpp_try!(out.uleb(expression.len() as u64));
            for &byte in &expression {
                crate::compat::cpp_try!(out.fixed(byte as u64, 1));
            }
        }
        Ok(())
    }
}
