//! Translation of dev/src/native/link/runtime_library.cpp.
use super::allocation_cpp::Error;
use super::assembler_h::{Assembler, FixupKind, OwnerAssembler, RM};
use super::emitter_h::RuntimeSymbols;
use super::image_h::{Image, Section};
use super::lowir_program_h::Program;
use super::object_file_h::{
    self as object, Binding, ObjectFile, Relocation, SectionKind, Symbol, SymbolType,
};
use super::registers_h::*;
use super::routine_builder_h::RuntimeProgram;
use super::runtime_h::*;
use super::runtime_support_h::*;
use super::target_h::Target;
use crate::compat::{BadAlloc, byte_string::ByteString, vector};
use std::{ffi::CStr, ptr};

pub const kInitArrayStart: &[u8] = b"__cppgm_init_array_start";
pub const kInitArrayEnd: &[u8] = b"__cppgm_init_array_end";
pub const kFiniArrayStart: &[u8] = b"__cppgm_fini_array_start";
pub const kFiniArrayEnd: &[u8] = b"__cppgm_fini_array_end";
pub const kEntrySymbol: &[u8] = b"_start";
const kEntry: u32 = 0;
const kEhCore: u32 = 1;
const kSystem: u32 = 2;
const kTerminate: u32 = 3;
const kTypeVtables: u32 = 4;
const kBuiltins: u32 = 5;
const kFundamental: u32 = 6;
const kSupport: u32 = 7;
const kMembers: u32 = kSupport + kSupportMembers.0 as u32;
struct Provided {
    name: &'static [u8],
    member: u32,
}
const kTypeVtableNames: &[&[u8]] = &[
    b"_ZTVN10__cxxabiv117__class_type_infoE",
    b"_ZTVN10__cxxabiv120__si_class_type_infoE",
    b"_ZTVN10__cxxabiv121__vmi_class_type_infoE",
    b"_ZTVN10__cxxabiv123__fundamental_type_infoE",
    b"_ZTVN10__cxxabiv119__pointer_type_infoE",
    b"_ZTVN10__cxxabiv129__pointer_to_member_type_infoE",
    b"_ZTVN10__cxxabiv120__function_type_infoE",
    b"_ZTVN10__cxxabiv117__array_type_infoE",
    b"_ZTVN10__cxxabiv116__enum_type_infoE",
];
const kFundamentalVtable: usize = 3;
const kPointerVtable: usize = 4;
const kProvided: &[Provided] = &[
    Provided {
        name: kEntrySymbol,
        member: kEntry,
    },
    Provided {
        name: b"__cppgm_exit",
        member: kEntry,
    },
    Provided {
        name: b"__cppgm_atexit_head",
        member: kEntry,
    },
    Provided {
        name: b"__cppgm_thread_atexit_head",
        member: kEntry,
    },
    Provided {
        name: b"__dso_handle",
        member: kEntry,
    },
    Provided {
        name: kEhTopSymbol.to_bytes(),
        member: kEhCore,
    },
    Provided {
        name: kEhPayloadSymbol.to_bytes(),
        member: kEhCore,
    },
    Provided {
        name: kEhSelectorSymbol.to_bytes(),
        member: kEhCore,
    },
    Provided {
        name: kEhDispatchSymbol.to_bytes(),
        member: kEhCore,
    },
    Provided {
        name: kEhUncaughtSymbol.to_bytes(),
        member: kEhCore,
    },
    Provided {
        name: b"__cppgm_mmap",
        member: kSystem,
    },
    Provided {
        name: b"__cppgm_munmap",
        member: kSystem,
    },
    Provided {
        name: b"__cppgm_mremap",
        member: kSystem,
    },
    Provided {
        name: b"_ZSt9terminatev",
        member: kTerminate,
    },
    Provided {
        name: b"__cxa_pure_virtual",
        member: kTerminate,
    },
    Provided {
        name: b"__cxa_deleted_virtual",
        member: kTerminate,
    },
    Provided {
        name: b"abort",
        member: kTerminate,
    },
    Provided {
        name: b"cppgm_builtin_strlen",
        member: kBuiltins,
    },
    Provided {
        name: b"cppgm_builtin_memcpy",
        member: kBuiltins,
    },
    Provided {
        name: b"cppgm_builtin_memmove",
        member: kBuiltins,
    },
    Provided {
        name: b"cppgm_builtin_memset",
        member: kBuiltins,
    },
    Provided {
        name: b"cppgm_builtin_memcmp",
        member: kBuiltins,
    },
    Provided {
        name: b"strlen",
        member: kBuiltins,
    },
    Provided {
        name: b"memcpy",
        member: kBuiltins,
    },
    Provided {
        name: b"memmove",
        member: kBuiltins,
    },
    Provided {
        name: b"memset",
        member: kBuiltins,
    },
    Provided {
        name: b"memcmp",
        member: kBuiltins,
    },
];
const kDependencies: [[u32; 4]; kMembers as usize] = [
    [kMembers, kMembers, kMembers, kMembers],
    [kMembers, kMembers, kMembers, kMembers],
    [kMembers, kMembers, kMembers, kMembers],
    [kMembers, kMembers, kMembers, kMembers],
    [kMembers, kMembers, kMembers, kMembers],
    [kMembers, kMembers, kMembers, kMembers],
    [kTypeVtables, kMembers, kMembers, kMembers],
    [kSystem, kTerminate, kMembers, kMembers],
    [kSupport + kAllocation.0 as u32, kEntry, kMembers, kMembers],
    [
        kSupport + kAllocation.0 as u32,
        kEhCore,
        kTerminate,
        kTypeVtables,
    ],
    [kTypeVtables, kMembers, kMembers, kMembers],
    [
        kSupport + kExceptions.0 as u32,
        kTypeVtables,
        kMembers,
        kMembers,
    ],
    [kMembers, kMembers, kMembers, kMembers],
    [kMembers, kMembers, kMembers, kMembers],
];

fn fundamental_type(code: &[u8], length: usize) -> bool {
    if length == 1 {
        // strchr also matches its terminating NUL.
        return b"vwbcahstijlmxynofde\0".contains(&code[0]);
    }
    length == 2 && code[0] == b'D' && (code[1] == b'n' || code[1] == b's' || code[1] == b'i')
}
fn runtime_type<'a>(
    code: &'a [u8],
    flags: &mut u32,
    pointee: &mut &'a [u8],
    pointer: &mut bool,
) -> bool {
    let code = &code[..code.iter().position(|&c| c == 0).unwrap_or(code.len())];
    let length = code.len();
    *pointer = false;
    *flags = 0;
    *pointee = code;
    if fundamental_type(code, length) {
        return true;
    }
    if code.first().copied().unwrap_or(0) != b'P' {
        return false;
    }
    *pointer = true;
    *pointee = &code[1..];
    if pointee.first().copied().unwrap_or(0) == b'V' {
        *flags |= 2;
        *pointee = &pointee[1..];
    }
    if pointee.first().copied().unwrap_or(0) == b'K' {
        *flags |= 1;
        *pointee = &pointee[1..];
    }
    fundamental_type(pointee, pointee.len())
}
fn runtime_type_name<'a>(name: &'a [u8], information: &mut bool) -> Option<&'a [u8]> {
    if !name.starts_with(b"_ZTI") && !name.starts_with(b"_ZTS") {
        return None;
    }
    *information = name[3] == b'I';
    let mut flags = 0;
    let mut pointee = &[][..];
    let mut pointer = false;
    if runtime_type(&name[4..], &mut flags, &mut pointee, &mut pointer) {
        Some(&name[4..])
    } else {
        None
    }
}
fn member_of(name: &[u8]) -> u32 {
    let name = &name[..name.iter().position(|&c| c == 0).unwrap_or(name.len())];
    for provided in kProvided {
        if provided.name == name {
            return provided.member;
        }
    }
    for vtable in kTypeVtableNames {
        if *vtable == name {
            return kTypeVtables;
        }
    }
    let mut information = false;
    if runtime_type_name(name, &mut information).is_some() {
        return kFundamental;
    }
    let support = support_member_of(name);
    if support == kSupportMembers {
        kMembers
    } else {
        kSupport + support.0 as u32
    }
}
struct CoreBuilder {
    image: Image,
    names_: Vec<ByteString>,
}
fn name_in_image(
    image: &mut Image,
    names: &mut Vec<ByteString>,
    name: &ByteString,
) -> Result<u32, Error> {
    for (i, name_entry) in names.iter().enumerate() {
        if name_entry.as_bytes() == name.as_bytes() {
            return Ok(Image::kLocalSymbols.wrapping_add(i as u32));
        }
    }
    // The source parameter is a string temporary even for literal names.
    crate::compat::cpp_try!(vector::push_string_copy(names, name));
    Ok(crate::compat::cpp_try!(image.add_symbol()))
}

fn define_in_image(
    image: &mut Image,
    symbol: u32,
    section: Section,
    bytes: u64,
    align: u64,
) -> Result<(), BadAlloc> {
    let at = crate::compat::cpp_try!(image.reserve(section, bytes, align));
    image.define(symbol, section, at)
}

impl CoreBuilder {
    fn named(&mut self, name: &ByteString) -> Result<u32, Error> {
        name_in_image(&mut self.image, &mut self.names_, name)
    }
    fn define_data(
        &mut self,
        symbol: u32,
        section: Section,
        bytes: u64,
        align: u64,
    ) -> Result<(), BadAlloc> {
        define_in_image(&mut self.image, symbol, section, bytes, align)
    }
    fn to_object(&self, out: &mut ObjectFile) -> Result<(), Error> {
        let text = crate::compat::cpp_try!(out.add_section_name(c".text", SectionKind::Text, 16));
        let rodata =
            crate::compat::cpp_try!(out.add_section_name(c".rodata", SectionKind::Rodata, 16,));
        let data = crate::compat::cpp_try!(out.add_section_name(c".data", SectionKind::Data, 16));
        let bss = crate::compat::cpp_try!(out.add_section_name(c".bss", SectionKind::Bss, 64));
        crate::compat::cpp_try!(vector::assign_copy(
            &mut out.sections[text as usize].bytes,
            self.image.text_const(),
        ));
        crate::compat::cpp_try!(vector::assign_copy(
            &mut out.sections[rodata as usize].bytes,
            self.image.rodata_const(),
        ));
        crate::compat::cpp_try!(vector::assign_copy(
            &mut out.sections[data as usize].bytes,
            self.image.data_const(),
        ));
        for s in [text, rodata, data] {
            out.sections[s as usize].size = out.sections[s as usize].bytes.len() as u64;
        }
        out.sections[bss as usize].size = self.image.bss_size();
        let mut symbol_of = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut symbol_of,
            self.image.local_count() as usize,
            0u32,
        ));
        for i in 0..self.image.local_count() {
            let from = self.image.symbol(Image::kLocalSymbols.wrapping_add(i));
            let defaults = Symbol::default();
            let mut symbol = Symbol {
                section: if from.section == Section::Text {
                    text
                } else if from.section == Section::Rodata {
                    rodata
                } else if from.section == Section::Data {
                    data
                } else if from.section == Section::Bss {
                    bss
                } else {
                    object::kUndefinedSection
                },
                value: from.offset,
                r#type: if from.section == Section::Text {
                    SymbolType::Function
                } else {
                    SymbolType::Object
                },
                ..defaults
            };
            if (i as usize) < self.names_.len() && !self.names_[i as usize].as_bytes().is_empty() {
                symbol.name =
                    crate::compat::cpp_try!(out.add_string(self.names_[i as usize].as_bytes()));
                symbol.binding = if symbol.section == object::kUndefinedSection {
                    Binding::Global
                } else {
                    Binding::Weak
                };
                if symbol.section == object::kUndefinedSection {
                    symbol.r#type = SymbolType::None;
                }
            }
            symbol_of[i as usize] = crate::compat::cpp_try!(out.add_symbol(&symbol));
        }
        for fixup in self.image.code_fixups() {
            let relocation = Relocation {
                offset: fixup.offset as u64,
                symbol: symbol_of[fixup.target.wrapping_sub(Image::kLocalSymbols) as usize],
                r#type: if fixup.absolute {
                    object::x86_absolute_relocation(
                        fixup.end as u32,
                        fixup.kind == FixupKind::SignedAddress,
                    )
                } else {
                    object::R_X86_64_PC32
                },
                addend: if fixup.absolute {
                    fixup.addend
                } else {
                    fixup.addend.wrapping_sub(fixup.end as i64)
                },
            };
            crate::compat::cpp_try!(vector::push(
                &mut out.sections[text as usize].relocations,
                relocation,
            ));
        }
        for fixup in self.image.data_fixups() {
            let relocation = Relocation {
                offset: fixup.offset,
                symbol: symbol_of[fixup.target.wrapping_sub(Image::kLocalSymbols) as usize],
                r#type: object::R_X86_64_64,
                addend: fixup.addend,
            };
            crate::compat::cpp_try!(vector::push(
                &mut out.sections[if fixup.section == Section::Rodata {
                    rodata
                } else {
                    data
                } as usize]
                    .relocations,
                relocation,
            ));
        }
        Ok(())
    }
}
fn align_code(image: &mut Image) -> Result<(), BadAlloc> {
    while !image.text().len().is_multiple_of(16) {
        crate::compat::cpp_try!(vector::push(image.text(), 0xcc));
    }
    Ok(())
}
fn begin(image: &mut Image, symbol: u32) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(align_code(image));
    let at = image.text().len() as u64;
    image.define(symbol, Section::Text, at)
}
fn emit_syscall(a: &mut Assembler) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(a.byte(0x0f));
    a.byte(0x05)
}

fn emit_entry(core: &mut CoreBuilder) -> Result<(), Error> {
    let names = &mut core.names_;
    let mut a = OwnerAssembler::new(&mut core.image);
    let start = crate::compat::cpp_try!(name_in_image(
        a.owner(),
        names,
        &crate::compat::cpp_try!(ByteString::from_bytes(kEntrySymbol)),
    ));
    let exit = crate::compat::cpp_try!(name_in_image(
        a.owner(),
        names,
        &crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_exit")),
    ));
    let head = crate::compat::cpp_try!(name_in_image(
        a.owner(),
        names,
        &crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_atexit_head")),
    ));
    crate::compat::cpp_try!(define_in_image(a.owner(), head, Section::Bss, 8, 8));
    let thread_head = crate::compat::cpp_try!(name_in_image(
        a.owner(),
        names,
        &crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_thread_atexit_head"))
    ));
    crate::compat::cpp_try!(define_in_image(a.owner(), thread_head, Section::Bss, 8, 8));
    let dso_name = crate::compat::cpp_try!(ByteString::from_bytes(b"__dso_handle"));
    let dso = crate::compat::cpp_try!(name_in_image(a.owner(), names, &dso_name));
    crate::compat::cpp_try!(define_in_image(a.owner(), dso, Section::Bss, 8, 8));
    drop(dso_name);
    crate::compat::cpp_try!(begin(a.owner(), start));
    let init_loop = crate::compat::cpp_try!(a.new_label());
    let init_done = crate::compat::cpp_try!(a.new_label());
    crate::compat::cpp_try!(a.mov_rr(R12, RSP));
    if a.owner().target == Target::MacOS {
        crate::compat::cpp_try!(a.alu_ri(4, &RM::r(RSP), -16, 8));
    }
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(kInitArrayStart));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(a.lea(RBX, &RM::rip(symbol, 0)));
    }
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(kInitArrayEnd));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(a.lea(R13, &RM::rip(symbol, 0)));
    }
    a.bind(init_loop);
    crate::compat::cpp_try!(a.alu_rr(7, RBX, &RM::r(R13), 8)); // cmp rbx, r13
    crate::compat::cpp_try!(a.jcc_short(CC_AE, init_done));
    crate::compat::cpp_try!(a.call_rm(&RM::m(RBX, 0, kNoReg, 1)));
    crate::compat::cpp_try!(a.alu_ri(0, &RM::r(RBX), 8, 8));
    crate::compat::cpp_try!(a.jmp_short(init_loop));
    a.bind(init_done);
    crate::compat::cpp_try!(a.mov_load(RDI, &RM::m(R12, 0, kNoReg, 1), 8, false));
    crate::compat::cpp_try!(a.lea(RSI, &RM::m(R12, 8, kNoReg, 1)));
    crate::compat::cpp_try!(a.lea(RDX, &RM::m(R12, 16, RDI, 8)));
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(b"main"));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(a.call_symbol(symbol));
    }
    crate::compat::cpp_try!(a.op(0, false, (0x8b, 1), RDI as u32, &RM::r(RAX), (false, 0),)); // mov edi, eax
    crate::compat::cpp_try!(a.call_symbol(exit));
    a.resolve_labels();
    crate::compat::cpp_try!(begin(a.owner(), exit));
    let fini_loop = crate::compat::cpp_try!(a.new_label());
    let done = crate::compat::cpp_try!(a.new_label());
    crate::compat::cpp_try!(a.push(RBP));
    crate::compat::cpp_try!(a.op(0, false, (0x8b, 1), R12 as u32, &RM::r(RDI), (false, 0),)); // mov r12d, edi
    // Each list popped one node at a time (a function may register more).
    let lists = [thread_head, head];
    for list in lists {
        let pop = crate::compat::cpp_try!(a.new_label());
        let empty = crate::compat::cpp_try!(a.new_label());
        a.bind(pop);
        crate::compat::cpp_try!(a.mov_load(RAX, &RM::rip(list, 0), 8, false));
        crate::compat::cpp_try!(a.op(0, true, (0x85, 1), RAX as u32, &RM::r(RAX), (false, 0),)); // test rax, rax
        crate::compat::cpp_try!(a.jcc_short(CC_E, empty));
        crate::compat::cpp_try!(a.mov_load(RCX, &RM::m(RAX, 8, kNoReg, 1), 8, false));
        crate::compat::cpp_try!(a.mov_store(&RM::rip(list, 0), RCX, 8));
        crate::compat::cpp_try!(a.mov_load(RDI, &RM::m(RAX, 16, kNoReg, 1), 8, false));
        crate::compat::cpp_try!(a.call_rm(&RM::m(RAX, 0, kNoReg, 1)));
        crate::compat::cpp_try!(a.jmp_short(pop));
        a.bind(empty);
    }
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(kFiniArrayEnd));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(a.lea(RBX, &RM::rip(symbol, 0)));
    }
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(kFiniArrayStart));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(a.lea(R13, &RM::rip(symbol, 0)));
    }
    a.bind(fini_loop);
    crate::compat::cpp_try!(a.alu_rr(7, RBX, &RM::r(R13), 8));
    crate::compat::cpp_try!(a.jcc_short(CC_BE, done));
    crate::compat::cpp_try!(a.alu_ri(5, &RM::r(RBX), 8, 8));
    crate::compat::cpp_try!(a.call_rm(&RM::m(RBX, 0, kNoReg, 1)));
    crate::compat::cpp_try!(a.jmp_short(fini_loop));
    a.bind(done);
    let target = a.owner().target;
    crate::compat::cpp_try!(emit_exit(&mut a, R12, target));
    a.resolve_labels();
    let (image, fixups) = a.owner_fixups();
    crate::compat::cpp_try!(image.add_code_fixups(fixups, 0));
    Ok(())
}

fn emit_eh_core(core: &mut CoreBuilder) -> Result<(), Error> {
    let defaults = RuntimeSymbols::default();
    let runtime = RuntimeSymbols {
        eh_top: crate::compat::cpp_try!(core.named(&crate::compat::cpp_try!(
            ByteString::from_bytes(kEhTopSymbol.to_bytes())
        ),)),
        eh_payload: crate::compat::cpp_try!(core.named(&crate::compat::cpp_try!(
            ByteString::from_bytes(kEhPayloadSymbol.to_bytes())
        ),)),
        eh_selector: crate::compat::cpp_try!(core.named(&crate::compat::cpp_try!(
            ByteString::from_bytes(kEhSelectorSymbol.to_bytes())
        ),)),
        eh_dispatch: crate::compat::cpp_try!(core.named(&crate::compat::cpp_try!(
            ByteString::from_bytes(kEhDispatchSymbol.to_bytes())
        ),)),
        eh_uncaught: crate::compat::cpp_try!(core.named(&crate::compat::cpp_try!(
            ByteString::from_bytes(kEhUncaughtSymbol.to_bytes())
        ),)),
        ..defaults
    };
    crate::compat::cpp_try!(core.define_data(runtime.eh_top, Section::Bss, 8, 8));
    crate::compat::cpp_try!(core.define_data(runtime.eh_payload, Section::Bss, 16, 16,));
    crate::compat::cpp_try!(core.define_data(runtime.eh_selector, Section::Bss, 8, 8,));
    crate::compat::cpp_try!(emit_dispatcher(&mut core.image, &runtime));
    Ok(())
}

fn emit_macos_remap(image: &mut Image, names: &mut Vec<ByteString>) -> Result<(), Error> {
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_mremap"));
        let symbol = crate::compat::cpp_try!(name_in_image(image, names, &name));
        crate::compat::cpp_try!(begin(image, symbol));
    }
    let mut a = OwnerAssembler::new(image);
    let done = crate::compat::cpp_try!(a.new_label());
    let copy = crate::compat::cpp_try!(a.new_label());
    for reg in [RBP, RBX, R12, R13, R14] {
        crate::compat::cpp_try!(a.push(reg));
    }
    crate::compat::cpp_try!(a.mov_rr(RBX, RDI));
    crate::compat::cpp_try!(a.mov_rr(R12, RSI));
    crate::compat::cpp_try!(a.mov_rr(R13, RDX));
    crate::compat::cpp_try!(a.mov_rr(RDI, RDX));
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_mmap"));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(a.call_symbol(symbol));
    }
    crate::compat::cpp_try!(a.op(0, true, (0x85, 1), RAX as u32, &RM::r(RAX), (false, 0)));
    crate::compat::cpp_try!(a.jcc_short(CC_E, done));
    crate::compat::cpp_try!(a.mov_rr(R14, RAX));
    crate::compat::cpp_try!(a.mov_rr(RDI, RAX));
    crate::compat::cpp_try!(a.mov_rr(RSI, RBX));
    crate::compat::cpp_try!(a.mov_rr(RCX, R12));
    crate::compat::cpp_try!(a.alu_rr(7, RCX, &RM::r(R13), 8));
    crate::compat::cpp_try!(a.jcc_short(CC_BE, copy));
    crate::compat::cpp_try!(a.mov_rr(RCX, R13));
    a.bind(copy);
    crate::compat::cpp_try!(a.byte(0xf3));
    crate::compat::cpp_try!(a.byte(0xa4)); // rep movsb
    crate::compat::cpp_try!(a.mov_rr(RDI, RBX));
    crate::compat::cpp_try!(a.mov_rr(RSI, R12));
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_munmap"));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(a.call_symbol(symbol));
    }
    crate::compat::cpp_try!(a.mov_rr(RAX, R14));
    a.bind(done);
    for reg in [R14, R13, R12, RBX, RBP] {
        crate::compat::cpp_try!(a.pop(reg));
    }
    crate::compat::cpp_try!(a.ret());
    a.resolve_labels();
    let (image, fixups) = a.owner_fixups();
    crate::compat::cpp_try!(image.add_code_fixups(fixups, 0));
    Ok(())
}

fn emit_system(core: &mut CoreBuilder) -> Result<(), Error> {
    let macos = core.image.target == Target::MacOS;
    let names = &mut core.names_;
    let mut a = OwnerAssembler::new(&mut core.image);
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_mmap"));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(begin(a.owner(), symbol));
    }
    let done = crate::compat::cpp_try!(a.new_label());
    let failed = crate::compat::cpp_try!(a.new_label());
    crate::compat::cpp_try!(a.mov_rr(RSI, RDI));
    crate::compat::cpp_try!(a.op(0, false, (0x33, 1), RDI as u32, &RM::r(RDI), (false, 0),)); // xor edi, edi
    crate::compat::cpp_try!(a.mov_ri(RDX, 3)); // PROT_READ | PROT_WRITE
    crate::compat::cpp_try!(a.mov_ri(R10, if macos { 0x1002 } else { 0x22 })); // MAP_PRIVATE | MAP_ANONYMOUS
    crate::compat::cpp_try!(a.mov_ri(R8, -1));
    crate::compat::cpp_try!(a.op(0, false, (0x33, 1), R9 as u32, &RM::r(R9), (false, 0))); // xor r9d, r9d
    crate::compat::cpp_try!(a.mov_ri(RAX, if macos { 0x20000c5 } else { 9 }));
    crate::compat::cpp_try!(emit_syscall(&mut a));
    if macos {
        crate::compat::cpp_try!(a.jcc_short(CC_B, failed)); // Darwin reports errno with CF set
        crate::compat::cpp_try!(a.jmp_short(done));
    } else {
        crate::compat::cpp_try!(a.alu_ri(7, &RM::r(RAX), -4096, 8)); // Linux returns -errno
        crate::compat::cpp_try!(a.jcc_short(CC_BE, done));
    }
    a.bind(failed);
    crate::compat::cpp_try!(a.op(0, false, (0x33, 1), RAX as u32, &RM::r(RAX), (false, 0),));
    a.bind(done);
    crate::compat::cpp_try!(a.ret());
    a.resolve_labels();
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_munmap"));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(begin(a.owner(), symbol));
    }
    crate::compat::cpp_try!(a.mov_ri(RAX, if macos { 0x2000049 } else { 11 }));
    crate::compat::cpp_try!(emit_syscall(&mut a));
    crate::compat::cpp_try!(a.ret());
    if macos {
        crate::compat::cpp_try!(emit_macos_remap(a.owner(), names));
        return Ok(());
    }
    {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_mremap"));
        let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
        crate::compat::cpp_try!(begin(a.owner(), symbol));
    }
    let moved = crate::compat::cpp_try!(a.new_label());
    crate::compat::cpp_try!(a.mov_ri(R10, 1)); // MREMAP_MAYMOVE
    crate::compat::cpp_try!(a.mov_ri(RAX, 25));
    crate::compat::cpp_try!(emit_syscall(&mut a));
    crate::compat::cpp_try!(a.alu_ri(7, &RM::r(RAX), -4096, 8));
    crate::compat::cpp_try!(a.jcc_short(CC_BE, moved));
    crate::compat::cpp_try!(a.op(0, false, (0x33, 1), RAX as u32, &RM::r(RAX), (false, 0),));
    a.bind(moved);
    crate::compat::cpp_try!(a.ret());
    a.resolve_labels();
    Ok(())
}

fn emit_terminate(core: &mut CoreBuilder) -> Result<(), Error> {
    let names = &mut core.names_;
    let mut a = OwnerAssembler::new(&mut core.image);
    let terminate = crate::compat::cpp_try!(name_in_image(
        a.owner(),
        names,
        &crate::compat::cpp_try!(ByteString::from_bytes(b"_ZSt9terminatev")),
    ));
    crate::compat::cpp_try!(begin(a.owner(), terminate));
    crate::compat::cpp_try!(a.mov_ri(RDI, 134));
    let target = a.owner().target;
    crate::compat::cpp_try!(emit_exit(&mut a, RDI, target));
    for name in [
        &b"__cxa_pure_virtual"[..],
        &b"__cxa_deleted_virtual"[..],
        &b"abort"[..],
    ] {
        {
            let name = crate::compat::cpp_try!(ByteString::from_bytes(name));
            let symbol = crate::compat::cpp_try!(name_in_image(a.owner(), names, &name));
            crate::compat::cpp_try!(begin(a.owner(), symbol));
        }
        crate::compat::cpp_try!(a.jmp_symbol(terminate));
    }
    let (image, fixups) = a.owner_fixups();
    crate::compat::cpp_try!(image.add_code_fixups(fixups, 0));
    Ok(())
}

fn emit_type_vtables(core: &mut CoreBuilder) -> Result<(), Error> {
    for &name in kTypeVtableNames {
        let name = crate::compat::cpp_try!(ByteString::from_bytes(name));
        let symbol = crate::compat::cpp_try!(core.named(&name));
        crate::compat::cpp_try!(core.define_data(symbol, Section::Rodata, 32, 16));
        drop(name);
    }
    Ok(())
}

fn emit_runtime_type(core: &mut CoreBuilder, code: &[u8]) -> Result<(), Error> {
    let type_name = crate::compat::cpp_try!(ByteString::concat(b"_ZTS", code));
    let name = crate::compat::cpp_try!(core.named(&type_name));
    drop(type_name);
    if core.image.symbol(name).section == Section::Undefined {
        let at = crate::compat::cpp_try!(core.image.reserve(
            Section::Rodata,
            code.len().wrapping_add(1) as u64,
            1,
        ));
        core.image.rodata()[at as usize..at as usize + code.len()].copy_from_slice(code);
        core.image.rodata()[at as usize + code.len()] = 0;
        crate::compat::cpp_try!(core.image.define(name, Section::Rodata, at));
    }
    let type_name = crate::compat::cpp_try!(ByteString::concat(b"_ZTI", code));
    let information = crate::compat::cpp_try!(core.named(&type_name));
    drop(type_name);
    if core.image.symbol(information).section != Section::Undefined {
        return Ok(());
    }
    let mut flags = 0;
    let mut pointee = &[][..];
    let mut pointer = false;
    runtime_type(code, &mut flags, &mut pointee, &mut pointer);
    let at = crate::compat::cpp_try!(core.image.reserve(
        Section::Rodata,
        if pointer { 32 } else { 16 },
        16,
    ));
    crate::compat::cpp_try!(core.image.define(information, Section::Rodata, at));
    let vtable_name = crate::compat::cpp_try!(ByteString::from_bytes(
        kTypeVtableNames[if pointer {
            kPointerVtable
        } else {
            kFundamentalVtable
        }],
    ));
    let vtable = crate::compat::cpp_try!(core.named(&vtable_name));
    crate::compat::cpp_try!(core.image.add_data_fixup(Section::Rodata, at, vtable, 16));
    drop(vtable_name);
    crate::compat::cpp_try!(core.image.add_data_fixup(
        Section::Rodata,
        at.wrapping_add(8),
        name,
        0,
    ));
    if !pointer {
        return Ok(());
    }
    core.image.rodata()[at.wrapping_add(16) as usize] = flags as u8;
    let pointee_string = crate::compat::cpp_try!(ByteString::from_bytes(pointee));
    let type_name = crate::compat::cpp_try!(ByteString::concat(b"_ZTI", pointee_string.as_bytes()));
    let symbol = crate::compat::cpp_try!(core.named(&type_name));
    crate::compat::cpp_try!(core.image.add_data_fixup(
        Section::Rodata,
        at.wrapping_add(24),
        symbol,
        0,
    ));
    drop(type_name);
    drop(pointee_string);
    let pointee_string = crate::compat::cpp_try!(ByteString::from_bytes(pointee));
    crate::compat::cpp_try!(emit_runtime_type(core, pointee_string.as_bytes()));
    Ok(())
}
fn build_core(
    members: &[u8],
    names: &[ByteString],
    out: &mut ObjectFile,
    target: Target,
) -> Result<(), Error> {
    let mut core_owner = CoreBuilder {
        image: Image::new(),
        names_: Vec::new(),
    };
    let core = &mut core_owner;
    {
        core.image.target = target;
        if members[kEntry as usize] != 0 {
            crate::compat::cpp_try!(emit_entry(core));
        }
        if members[kEhCore as usize] != 0 {
            crate::compat::cpp_try!(emit_eh_core(core));
        }
        if members[kSystem as usize] != 0 {
            crate::compat::cpp_try!(emit_system(core));
        }
        if members[kTerminate as usize] != 0 {
            crate::compat::cpp_try!(emit_terminate(core));
        }
        if members[kTypeVtables as usize] != 0 {
            crate::compat::cpp_try!(emit_type_vtables(core));
        }
        if members[(kSupport + kExceptions.0 as u32) as usize] != 0 {
            crate::compat::cpp_try!(emit_runtime_type(core, b"v"));
            crate::compat::cpp_try!(emit_runtime_type(core, b"Dn"));
        }
        for name in names {
            let member = member_of(name.as_bytes());
            if member == kBuiltins {
                let builtin = if name.as_bytes().starts_with(b"cppgm_builtin_") {
                    crate::compat::cpp_try!(ByteString::from_bytes(name.as_bytes()))
                } else {
                    crate::compat::cpp_try!(ByteString::concat(b"cppgm_builtin_", name.as_bytes(),))
                };
                let symbol = crate::compat::cpp_try!(core.named(name));
                crate::compat::cpp_try!(emit_builtin_routine(
                    &mut core.image,
                    symbol,
                    CStr::from_bytes_until_nul(builtin.as_bytes_with_nul()).unwrap(),
                ));
            }
            let mut information = false;
            if member == kFundamental {
                let code = runtime_type_name(name.as_bytes(), &mut information).unwrap();
                let code = &code[..code.iter().position(|&c| c == 0).unwrap_or(code.len())];
                let code = crate::compat::cpp_try!(ByteString::from_bytes(code));
                crate::compat::cpp_try!(emit_runtime_type(core, code.as_bytes()));
            }
        }
        core.to_object(out)
    }
}
pub fn runtime_provides(name: &[u8]) -> bool {
    member_of(name) != kMembers
}
/// The complete synthetic support program. Only successful support member
/// construction can publish this exclusive loan to the object compiler.
pub(super) struct CompletedSupportProgram<'a>(&'a mut Program);

impl<'a> CompletedSupportProgram<'a> {
    pub(super) fn into_program(self) -> &'a mut Program {
        self.0
    }
}

pub fn build_runtime(
    names: &[ByteString],
    out: &mut Vec<ObjectFile>,
    error: &mut ByteString,
    target: Target,
    startup: bool,
) -> Result<bool, Error> {
    let mut out = crate::link_inputs::LinkObjects::new(out);
    build_link_runtime(names, &mut out, error, target, startup)
}

pub(super) fn build_link_runtime(
    names: &[ByteString],
    out: &mut crate::link_inputs::LinkObjects<'_>,
    error: &mut ByteString,
    target: Target,
    startup: bool,
) -> Result<bool, Error> {
    let mut members = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut members, kMembers as usize, 0u8));
    let mut work = Vec::new();
    crate::compat::cpp_try!(vector::reserve(&mut work, names.len() + 1));
    if startup {
        crate::compat::cpp_try!(vector::push(&mut work, kEntry));
    }
    for name in names {
        crate::compat::cpp_try!(vector::push(&mut work, member_of(name.as_bytes())));
    }
    while !work.is_empty() {
        let member = *work.last().unwrap();
        work.pop();
        if member >= kMembers || members[member as usize] != 0 || (member == kEntry && !startup) {
            continue;
        }
        members[member as usize] = 1;
        for dependency in kDependencies[member as usize] {
            crate::compat::cpp_try!(vector::push(&mut work, dependency));
        }
    }
    let core = crate::compat::cpp_try!(out.append(crate::compat::cpp_try!(ObjectFile::new())));
    crate::compat::cpp_try!(core.path.assign(b"<runtime library>"));
    crate::compat::cpp_try!(build_core(&members, names, core, target));
    let mut support = false;
    for member in kSupport..kMembers {
        support = support || members[member as usize] != 0;
    }
    if !support {
        return Ok(true);
    }
    let mut program_owner = crate::compat::cpp_try!(Program::new());
    let mut runtime = RuntimeProgram::new(&mut program_owner);
    for member in kSupport..kMembers {
        if members[member as usize] != 0 {
            crate::compat::cpp_try!(build_support_member(
                &mut runtime,
                SupportMember((member - kSupport) as u8),
            ));
        }
    }
    let object = crate::compat::cpp_try!(out.append(crate::compat::cpp_try!(ObjectFile::new())));
    crate::compat::cpp_try!(object.path.assign(b"<runtime library>"));
    if !crate::compat::cpp_try!(super::object_compiler_cpp::compile_support_program(
        CompletedSupportProgram(&mut program_owner),
        object,
        error,
        target,
    )) {
        let prefixed =
            crate::compat::cpp_try!(ByteString::concat(b"runtime library: ", error.as_bytes(),));
        error.move_assign(prefixed);
        return Ok(false);
    }
    for symbol in &mut object.symbols {
        if symbol.binding == Binding::Global && symbol.section != object::kUndefinedSection {
            symbol.binding = Binding::Weak;
        }
    }
    Ok(true)
}
impl Drop for CoreBuilder {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.names_));
    }
}
