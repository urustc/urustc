//! Translation of dev/src/aarch64/runtime.cpp.
use super::aarch64_mir_h::{Fixup, Function, Op, encode};
use super::allocation_cpp::Error;
use super::lowir_instruction_h::kNoId;
use super::object_file_h::{Binding, ObjectFile, SectionKind, Symbol, SymbolType};
use super::runtime_library_h::{
    kEntrySymbol, kFiniArrayEnd, kFiniArrayStart, kInitArrayEnd, kInitArrayStart,
};
use super::target_model_h::Architecture;
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

fn load_symbol(f: &mut Function, reg: u32, id: u32) -> Result<(), BadAlloc> {
    f.reference(Op::Adrp, Fixup::Page, id, reg, 0)?;
    f.reference(Op::AddI, Fixup::PageOffset, id, reg, reg)
}

// x19 and x20 survive each callback. Walk the finalizer table backwards.
fn run_array(
    f: &mut Function,
    label: u32,
    first: u32,
    last: u32,
    reverse: bool,
) -> Result<(), BadAlloc> {
    load_symbol(f, 19, first)?;
    load_symbol(f, 20, last)?;
    f.bind(label);
    f.emit(Op::Sub, 9, 20, 19, 0)?;
    f.reference(Op::Cbz, Fixup::Block, label + 1, 9, 0)?;
    if reverse {
        f.emit(Op::SubI, 20, 20, 0, 8 << 10)?;
    }
    f.emit(Op::LdrX, 9, if reverse { 20 } else { 19 }, 0, 0)?;
    f.emit(Op::Blr, 0, 9, 0, 0)?;
    if !reverse {
        f.emit(Op::AddI, 19, 19, 0, 8 << 10)?;
    }
    f.reference(Op::B, Fixup::Block, label, 0, 0)?;
    f.bind(label + 1);
    Ok(())
}

pub fn add_startup(objects: &mut Vec<ObjectFile>, darwin: bool) -> Result<(), Error> {
    let mut objects = crate::link_inputs::LinkObjects::new(objects);
    add_link_startup(&mut objects, darwin)
}

pub(super) fn add_link_startup(
    objects: &mut crate::link_inputs::LinkObjects<'_>,
    darwin: bool,
) -> Result<(), Error> {
    let object = objects.append_with(ObjectFile::new)?;
    object.path.assign(if darwin {
        b"arm64 macOS startup"
    } else {
        b"AArch64 Linux startup"
    })?;
    object.architecture = Architecture::AArch64;
    let section = object.add_section_name(c".text", SectionKind::Text, 4)?;
    let mut symbols = Vec::new();
    for name in [
        b"main",
        kInitArrayStart,
        kInitArrayEnd,
        kFiniArrayStart,
        kFiniArrayEnd,
    ] {
        let symbol = Symbol {
            // The single-argument C++ overload constructs a temporary string.
            name: object.add_string_string(&ByteString::from_bytes(name)?)?,
            binding: Binding::Global,
            ..Symbol::default()
        };
        vector::push(&mut symbols, object.add_symbol(&symbol)?)?;
    }
    let mut f = Function::default();
    vector::resize(&mut f.labels, 4, 0)?;
    if darwin {
        f.emit(Op::SubI, 31, 31, 0, 96 << 10)?;
        for reg in 19..=23 {
            f.emit(Op::StrX, reg, 31, 0, (reg - 19) << 10)?;
        }
        f.emit(Op::StrX, 29, 31, 0, 10 << 10)?;
        f.emit(Op::StrX, 30, 31, 0, 11 << 10)?;
        f.emit(Op::AddI, 29, 31, 0, 80 << 10)?;
        for reg in 0..4 {
            f.emit(Op::StrX, reg, 31, 0, (5 + reg) << 10)?;
        }
    }
    run_array(&mut f, 0, 1, 2, false)?;
    if darwin {
        for reg in 0..4 {
            f.emit(Op::LdrX, reg, 31, 0, (5 + reg) << 10)?;
        }
    } else {
        f.emit(Op::LdrX, 0, 31, 0, 0)?; // argc
        f.emit(Op::AddI, 1, 31, 0, 8 << 10)?; // argv
        f.emit(Op::Add, 2, 1, 0, 3 << 10)?; // argv + argc
        f.emit(Op::AddI, 2, 2, 0, 8 << 10)?; // envp
    }
    f.reference(Op::Bl, Fixup::Call, 0, 0, 0)?;
    f.emit(Op::Orr, 21, 31, 0, 0)?;
    run_array(&mut f, 2, 3, 4, true)?;
    f.emit(Op::Orr, 0, 31, 21, 0)?;
    if darwin {
        for reg in 19..=23 {
            f.emit(Op::LdrX, reg, 31, 0, (reg - 19) << 10)?;
        }
        f.emit(Op::LdrX, 29, 31, 0, 10 << 10)?;
        f.emit(Op::LdrX, 30, 31, 0, 11 << 10)?;
        f.emit(Op::AddI, 31, 31, 0, 96 << 10)?;
        f.emit(Op::Ret, 0, 30, 0, 0)?;
    } else {
        f.emit(Op::MovZ, 8, 0, 0, 94 << 5)?; // Linux exit_group
        f.emit(Op::Svc, 0, 0, 0, 0)?;
    }
    encode(&f, &symbols, object, section, kNoId, None)?;
    let symbol = Symbol {
        name: object.add_string_string(&ByteString::from_bytes(kEntrySymbol)?)?,
        binding: Binding::Global,
        r#type: SymbolType::Function,
        section,
        size: object.sections[section as usize].size,
        ..Symbol::default()
    };
    object.add_symbol(&symbol)?;
    Ok(())
}
