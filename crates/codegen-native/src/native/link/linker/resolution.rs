//! Translation of dev/src/native/link/linker.cpp.
use super::aarch64_link_h as aarch64;
use super::allocation_cpp::Error;
use super::executable_file_h::{ExecutableLayout, layout_executable, write_executable_file};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::linker_h::LinkStats;
use super::object_file_h::{
    self as object, Binding, ObjectFile, Relocation, SectionKind, SymbolType,
};
use super::runtime_library_h::*;
use super::target_h::Target;
use super::target_model_h::{describe, is_aarch64};
use crate::compat::{CppDefault, byte_string::ByteString, decimal, host_metrics, vector};
use crate::link_inputs::LinkObjects;
use std::mem::{self, MaybeUninit};

// Bind the enabled scalar and disabled NullCounter assignment operators.
macro_rules! stat_set {
    ($field:expr, $value:expr) => {{
        #[cfg(not(feature = "telemetry-off"))]
        {
            $field = $value;
        }
        #[cfg(feature = "telemetry-off")]
        {
            $field.assign($value);
        }
    }};
}
macro_rules! stat_inc {
    ($field:expr) => {{
        #[cfg(not(feature = "telemetry-off"))]
        {
            $field = $field.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            $field.pre_increment();
        }
    }};
}

const kNone: u32 = 0xffffffff;
const kNoSlot: u64 = u64::MAX;
const kMaxAlign: u64 = 1 << 24;
const kMaxSegment: u64 = 1 << 46;
fn milliseconds_since(start: i64) -> f64 {
    host_metrics::steady_now().wrapping_sub(start) as f64 / 1_000_000.0
}
fn align_up(value: u64, align: u64) -> u64 {
    value.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1)
}

// All keys observe static literals or ObjectFile string allocations. Objects
// may move in their vector, but their string buffers stay fixed until after
// the Linker's maps and globals have been destroyed. No input strings change.
#[derive(Clone, Copy)]
struct NameKey<'a> {
    text: &'a [u8],
}
impl PartialEq for NameKey<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}
#[derive(Default)]
struct NameHash;
impl FlatMapHash<NameKey<'_>> for NameHash {
    fn hash(&self, key: &NameKey<'_>) -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        for &byte in key.text {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
        hash
    }
}
#[derive(Default)]
struct WordHash;
impl FlatMapHash<u64> for WordHash {
    fn hash(&self, key: &u64) -> u64 {
        *key
    }
}
fn key_of(text: &[u8]) -> NameKey<'_> {
    let length = text.iter().position(|&c| c == 0).unwrap_or(text.len()) as u32;
    NameKey {
        text: &text[..length as usize],
    }
}
impl CppDefault for NameKey<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl NameKey<'_> {
    fn bytes(&self) -> &[u8] {
        self.text
    }
}
fn string(file: &ObjectFile, offset: u32) -> &[u8] {
    string_in(&file.strings, offset)
}
fn string_in(strings: &[u8], offset: u32) -> &[u8] {
    let s = &strings[offset as usize..];
    &s[..s.iter().position(|&c| c == 0).unwrap()]
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Undefined,
    Common,
    Weak,
    Strong,
    Linker,
}
const kInitStart: usize = 0;
const kInitEnd: usize = 1;
const kFiniStart: usize = 2;
const kFiniEnd: usize = 3;
const kGotBase: u64 = 4;
#[derive(Clone, Copy)]
struct GlobalSymbol<'a> {
    name: NameKey<'a>,
    state: State,
    strong_reference: bool,
    object: u32,
    symbol: u32,
    referenced_from: u32,
    common_size: u64,
    common_align: u64,
    offset: u64,
    address: u64,
    got: u64,
}
const kNoSegment: u8 = 0;
const kText: u8 = 1;
const kRodata: u8 = 2;
const kData: u8 = 3;
const kBss: u8 = 4;
#[derive(Clone, Copy)]
struct Location {
    segment: u8,
    offset: u64,
}
struct Linker<'a> {
    objects_: LinkObjects<'a>,
    stats_: &'a mut LinkStats,
    error_: &'a mut ByteString,
    target_: Target,
    startup_: bool,
    default_libraries_: bool,
    names_: FlatMap<NameKey<'a>, u32, NameHash>,
    groups_: FlatMap<NameKey<'a>, u32, NameHash>,
    globals_: Vec<GlobalSymbol<'a>>,
    global_of_: Vec<Vec<u32>>,
    kept_: Vec<Vec<u8>>,
    location_: Vec<Vec<Location>>,
    local_got_: FlatMap<u64, u64, WordHash>,
    text_: Vec<u8>,
    rodata_: Vec<u8>,
    data_: Vec<u8>,
    bss_: u64,
    array_bounds_: [u64; 4],
    got_base_: u64,
    segment_align_: [u64; 5],
    layout_: ExecutableLayout,
}
impl<'a> Linker<'a> {
    fn new(
        objects: &'a mut Vec<ObjectFile>,
        stats: &'a mut LinkStats,
        error: &'a mut ByteString,
        target: Target,
        startup: bool,
        default_libraries: bool,
    ) -> Self {
        Self {
            objects_: LinkObjects::new(objects),
            stats_: stats,
            error_: error,
            target_: target,
            startup_: startup,
            default_libraries_: default_libraries,
            names_: FlatMap::new(),
            groups_: FlatMap::new(),
            globals_: Vec::new(),
            global_of_: Vec::new(),
            kept_: Vec::new(),
            location_: Vec::new(),
            local_got_: FlatMap::new(),
            text_: Vec::new(),
            rodata_: Vec::new(),
            data_: Vec::new(),
            bss_: 0,
            array_bounds_: [0; 4],
            got_base_: 0,
            segment_align_: [1; 5],
            layout_: ExecutableLayout::default(),
        }
    }
    fn fail(error: &mut ByteString, message: &ByteString) -> Result<bool, Error> {
        crate::compat::cpp_try!(error.assign(message.as_bytes()));
        Ok(false)
    }
    fn got_relocation(&self, r#type: u32) -> bool {
        if is_aarch64(self.target_) {
            return r#type == aarch64::GotPage || r#type == aarch64::GotLo12;
        }
        r#type == object::R_X86_64_GOTPCREL
            || r#type == object::R_X86_64_GOTPCRELX
            || r#type == object::R_X86_64_REX_GOTPCRELX
    }
    // Disjoint field arguments express the C++ receiver/global alias without
    // creating an overlapping &mut self and &mut self.globals_[g].
    fn define(
        objects: &[ObjectFile],
        error: &mut ByteString,
        global: &mut GlobalSymbol,
        state: State,
        object: u32,
        symbol: u32,
    ) -> Result<bool, Error> {
        if state == State::Strong && global.state == State::Strong {
            let mut message = crate::compat::cpp_try!(ByteString::from_bytes(global.name.bytes()));
            crate::compat::cpp_try!(message.insert_prefix(b"duplicate symbol: "));
            crate::compat::cpp_try!(message.append(b" (defined in "));
            crate::compat::cpp_try!(
                message.append(objects[global.object as usize].path.as_bytes())
            );
            crate::compat::cpp_try!(message.append(b" and "));
            crate::compat::cpp_try!(message.append(objects[object as usize].path.as_bytes()));
            crate::compat::cpp_try!(message.append(b")"));
            return Self::fail(error, &message);
        }
        if state == State::Strong || global.state == State::Undefined {
            global.state = state;
            global.object = object;
            global.symbol = symbol;
        }
        Ok(true)
    }
    fn add_object(&mut self, index: u32) -> Result<bool, Error> {
        let file = &self.objects_[index as usize];
        if file.architecture != describe(self.target_).architecture {
            let message = crate::compat::cpp_try!(ByteString::concat(
                file.path.as_bytes(),
                b": object architecture differs from link target",
            ));
            return Self::fail(self.error_, &message);
        }
        if is_aarch64(self.target_) {
            for symbol in &file.symbols {
                if symbol.r#type == SymbolType::Tls {
                    let message = crate::compat::cpp_try!(ByteString::concat(
                        file.path.as_bytes(),
                        b": AArch64 thread-local storage requires a hosted linker and runtime",
                    ));
                    return Self::fail(self.error_, &message);
                }
            }
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.location_[index as usize],
            file.sections.len(),
            Location {
                segment: kNoSegment,
                offset: 0,
            },
        ));
        let kept = &mut self.kept_[index as usize];
        crate::compat::cpp_try!(vector::assign(kept, file.sections.len(), 0));
        for (s, kept_entry) in kept[..file.sections.len()].iter_mut().enumerate().skip(1) {
            *kept_entry = (file.sections[s].kind != SectionKind::Null
                && file.sections[s].kind != SectionKind::Metadata
                && file.sections[s].kind != SectionKind::MetadataStrings)
                as u8;
        }
        for i in 0..file.groups.len() {
            let file = &self.objects_[index as usize];
            let offset = Self::group_signature_offset(file, &file.groups[i]);
            let key = key_of(string_in(self.objects_.strings(index as usize), offset));
            if self.groups_.find_mut(&key).is_none() {
                crate::compat::cpp_try!(self.groups_.insert(&key, &index));
                continue;
            }
            stat_inc!(self.stats_.discarded_groups);
            let (groups, sections) = self.objects_.group_sections(index as usize);
            for &member in &groups[i].sections {
                kept[member as usize] = 0;
                drop(mem::take(&mut sections[member as usize].bytes));
                drop(mem::take(&mut sections[member as usize].relocations));
            }
        }
        let global_of = &mut self.global_of_[index as usize];
        crate::compat::cpp_try!(vector::assign(
            global_of,
            self.objects_[index as usize].symbols.len(),
            kNone,
        ));
        // Reborrow the file through disjoint objects only until define needs
        // the complete vector for duplicate-definition diagnostics.
        for (s, global_id) in global_of[..self.objects_[index as usize].symbols.len()]
            .iter_mut()
            .enumerate()
            .skip(1)
        {
            let file = &self.objects_[index as usize];
            let symbol = file.symbols[s];
            if symbol.binding == Binding::Local {
                continue;
            }
            let key = key_of(string_in(
                self.objects_.strings(index as usize),
                symbol.name,
            ));
            let g = if let Some(found) = self.names_.find_mut(&key).copied() {
                found
            } else {
                let global = GlobalSymbol {
                    name: key,
                    state: State::Undefined,
                    strong_reference: false,
                    object: kNone,
                    symbol: 0,
                    referenced_from: kNone,
                    common_size: 0,
                    common_align: 0,
                    offset: 0,
                    address: 0,
                    got: kNoSlot,
                };
                crate::compat::cpp_try!(vector::push(&mut self.globals_, global));
                crate::compat::cpp_try!(
                    self.names_
                        .insert(&key, &((self.globals_.len() - 1) as u32))
                );
                *self.names_.find_mut(&key).expect("inserted symbol name")
            };
            *global_id = g;
            let global = &mut self.globals_[g as usize];
            let regular = symbol.section != object::kUndefinedSection
                && symbol.section != object::kAbsoluteSection
                && symbol.section != object::kCommonSection;
            if symbol.section == object::kCommonSection {
                if global.state == State::Undefined
                    || global.state == State::Common
                    || global.state == State::Weak
                {
                    global.state = State::Common;
                    if symbol.size > global.common_size {
                        global.common_size = symbol.size;
                    }
                    if symbol.value > global.common_align {
                        global.common_align = symbol.value;
                    }
                }
                continue;
            }
            if (symbol.section == object::kAbsoluteSection
                || (regular && kept[symbol.section as usize] != 0))
                && !crate::compat::cpp_try!(Self::define(
                    &self.objects_,
                    self.error_,
                    global,
                    if symbol.binding == Binding::Weak {
                        State::Weak
                    } else {
                        State::Strong
                    },
                    index,
                    s as u32,
                ))
            {
                return Ok(false);
            }
        }
        let file = &self.objects_[index as usize];
        for (s, kept_entry) in kept[..file.sections.len()].iter().enumerate().skip(1) {
            if *kept_entry == 0 {
                continue;
            }
            for relocation in &file.sections[s].relocations {
                if relocation.symbol as usize >= global_of.len()
                    || global_of[relocation.symbol as usize] == kNone
                    || file.symbols[relocation.symbol as usize].binding != Binding::Global
                {
                    continue;
                }
                let global = &mut self.globals_[global_of[relocation.symbol as usize] as usize];
                global.strong_reference = true;
                if global.referenced_from == kNone {
                    global.referenced_from = index;
                }
            }
        }
        Ok(true)
    }
    fn group_signature_offset(file: &ObjectFile, group: &object::Group) -> u32 {
        let symbol = &file.symbols[group.signature as usize];
        if symbol.r#type == SymbolType::Section
            && symbol.name == 0
            && (symbol.section as usize) < file.sections.len()
        {
            return file.sections[symbol.section as usize].name;
        }
        symbol.name
    }
    fn add_runtime(&mut self) -> Result<bool, Error> {
        let start = host_metrics::steady_now();
        let mut wanted = Vec::new();
        if self.default_libraries_ {
            for global in &self.globals_ {
                if global.state != State::Undefined {
                    continue;
                }
                let name = crate::compat::cpp_try!(ByteString::from_bytes(global.name.bytes()));
                if runtime_provides(name.as_bytes()) {
                    crate::compat::cpp_try!(vector::push_string_copy(&mut wanted, &name));
                }
            }
        }
        let first = self.objects_.len() as u32;
        if is_aarch64(self.target_) {
            let entry = self.names_.find_mut(&key_of(kEntrySymbol)).copied();
            if self.startup_
                && (entry.is_none() || {
                    let global = entry.unwrap();
                    self.globals_[global as usize].state == State::Undefined
                })
            {
                crate::compat::cpp_try!(super::aarch64_runtime_cpp::add_link_startup(
                    &mut self.objects_,
                    self.target_ == Target::AArch64MacOS,
                ));
            }
        } else if (self.startup_ || !wanted.is_empty())
            && !crate::compat::cpp_try!(super::runtime_library_cpp::build_link_runtime(
                &wanted,
                &mut self.objects_,
                self.error_,
                self.target_,
                self.startup_,
            ))
        {
            return Ok(false);
        }
        stat_set!(
            self.stats_.runtime_members,
            (wanted.len() + usize::from(self.startup_)) as u64
        );
        crate::compat::cpp_try!(vector::resize_default(
            &mut self.global_of_,
            self.objects_.len(),
        ));
        crate::compat::cpp_try!(vector::resize_default(&mut self.kept_, self.objects_.len(),));
        crate::compat::cpp_try!(vector::resize_default(
            &mut self.location_,
            self.objects_.len(),
        ));
        for o in first as usize..self.objects_.len() {
            if !crate::compat::cpp_try!(self.add_object(o as u32)) {
                return Ok(false);
            }
        }
        let bounds: [&[u8]; 5] = [
            kInitArrayStart,
            kInitArrayEnd,
            kFiniArrayStart,
            kFiniArrayEnd,
            b"_GLOBAL_OFFSET_TABLE_",
        ];
        for (k, bound) in bounds.iter().enumerate() {
            let found = self.names_.find_mut(&key_of(bound)).copied();
            if let Some(value) = found {
                let g = value as usize;
                if self.globals_[g].state == State::Undefined {
                    self.globals_[g].state = State::Linker;
                    self.globals_[g].offset = k as u64;
                }
            }
        }
        stat_set!(self.stats_.runtime_ms, milliseconds_since(start));
        Ok(true)
    }
    fn check_undefined(&mut self) -> Result<bool, Error> {
        let mut missing = ByteString::new();
        let mut count = 0u32;
        let mut host_eh = false;
        for global in &self.globals_ {
            if global.state != State::Undefined || !global.strong_reference {
                continue;
            }
            let name = crate::compat::cpp_try!(ByteString::from_bytes(global.name.bytes()));
            host_eh = host_eh
                || name.as_bytes() == b"__gxx_personality_v0"
                || name.as_bytes() == b"_Unwind_Resume";
            count = count.wrapping_add(1);
            if count > 8 {
                continue;
            }
            crate::compat::cpp_try!(missing.append(if missing.is_empty() { b"" } else { b", " }));
            crate::compat::cpp_try!(missing.append(global.name.bytes()));
            if global.referenced_from != kNone {
                let mut from = crate::compat::cpp_try!(ByteString::concat(
                    b" (referenced from ",
                    self.objects_[global.referenced_from as usize]
                        .path
                        .as_bytes(),
                ));
                crate::compat::cpp_try!(from.append(b")"));
                crate::compat::cpp_try!(missing.append(from.as_bytes()));
            }
        }
        if count == 0 {
            return Ok(true);
        }
        if count > 8 {
            crate::compat::cpp_try!(missing.append(b", ..."));
        }
        if host_eh {
            crate::compat::cpp_try!(missing.append(b"; an object with host EH tables needs the host C++ toolchain's link (for link mode, compile the source with cppgm -c to a *.obj course object)"));
        }
        let mut message = crate::compat::cpp_try!(ByteString::from_bytes(if count > 1 {
            b"s: "
        } else {
            b": "
        }));
        crate::compat::cpp_try!(message.insert_prefix(b"undefined symbol"));
        crate::compat::cpp_try!(message.append(missing.as_bytes()));
        Self::fail(self.error_, &message)
    }
}
fn startup_order(name: &[u8]) -> u32 {
    if name == b".preinit_array" {
        return 0;
    }
    let Some(dot) = name.iter().rposition(|&c| c == b'.') else {
        return 0x20000;
    };
    if dot == 0 || dot + 1 == name.len() {
        return 0x20000;
    }
    let mut priority = 0u32;
    for &c in &name[dot + 1..] {
        if !c.is_ascii_digit() || priority > 0xffff {
            return 0x20000;
        }
        priority = priority.wrapping_mul(10).wrapping_add((c - b'0') as u32);
    }
    1 + if priority > 0xffff { 0xffff } else { priority }
}
impl Linker<'_> {
    // segment identifies the same nullable vector argument as C++; selecting
    // its disjoint field here avoids a receiver/vector mutable alias.
    fn place(&mut self, object: u32, section: u32, segment: u8, fill: u8) -> Result<bool, Error> {
        let (path, from) = self.objects_.section(object as usize, section as usize);
        if from.align > kMaxAlign {
            let mut message = crate::compat::cpp_try!(ByteString::concat(
                path.as_bytes(),
                b": section alignment beyond ",
            ));
            crate::compat::cpp_try!(
                message.append(crate::compat::cpp_try!(decimal::unsigned(kMaxAlign)).as_bytes(),)
            );
            return Self::fail(self.error_, &message);
        }
        if from.align > self.segment_align_[segment as usize] {
            self.segment_align_[segment as usize] = from.align;
        }
        let offset;
        let buffer =
            Self::segment_buffer(&mut self.text_, &mut self.rodata_, &mut self.data_, segment);
        if let Some(buffer) = buffer {
            offset = align_up(buffer.len() as u64, from.align);
            crate::compat::cpp_try!(vector::resize(buffer, offset as usize, fill));
            crate::compat::cpp_try!(vector::insert_copy(buffer, &from.bytes));
            drop(mem::take(&mut from.bytes));
        } else {
            self.bss_ = align_up(self.bss_, from.align);
            if from.size > kMaxSegment.wrapping_sub(self.bss_) {
                let message = crate::compat::cpp_try!(ByteString::concat(
                    path.as_bytes(),
                    b": zero-filled storage beyond the address space",
                ));
                return Self::fail(self.error_, &message);
            }
            offset = self.bss_;
            self.bss_ = self.bss_.wrapping_add(from.size);
        }
        self.location_[object as usize][section as usize] = Location { segment, offset };
        stat_inc!(self.stats_.sections);
        Ok(true)
    }
    fn layout(&mut self) -> Result<bool, Error> {
        let mut sizes = [0u64; 5];
        for o in 0..self.objects_.len() {
            for s in 1..self.objects_[o].sections.len() {
                let section = &self.objects_[o].sections[s];
                if self.kept_[o][s] == 0 || section.align > kMaxAlign {
                    continue;
                }
                let segment = match section.kind {
                    SectionKind::Text => kText,
                    SectionKind::Data => kData,
                    SectionKind::Rodata | SectionKind::InitArray | SectionKind::FiniArray => {
                        kRodata
                    }
                    _ => 0,
                };
                if segment != 0 {
                    sizes[segment as usize] =
                        align_up(sizes[segment as usize], section.align).wrapping_add(section.size);
                }
            }
        }
        crate::compat::cpp_try!(vector::reserve(
            &mut self.text_,
            sizes[kText as usize] as usize,
        ));
        crate::compat::cpp_try!(vector::reserve(
            &mut self.rodata_,
            sizes[kRodata as usize].wrapping_add(16) as usize,
        ));
        crate::compat::cpp_try!(vector::reserve(
            &mut self.data_,
            sizes[kData as usize] as usize,
        ));
        for o in 0..self.objects_.len() {
            for s in 1..self.objects_[o].sections.len() {
                if self.kept_[o][s] == 0 {
                    continue;
                }
                let placed = match self.objects_[o].sections[s].kind {
                    SectionKind::Text => {
                        crate::compat::cpp_try!(self.place(o as u32, s as u32, kText, 0xcc))
                    }
                    SectionKind::Rodata => {
                        crate::compat::cpp_try!(self.place(o as u32, s as u32, kRodata, 0))
                    }
                    SectionKind::Data => {
                        crate::compat::cpp_try!(self.place(o as u32, s as u32, kData, 0))
                    }
                    SectionKind::Bss => {
                        crate::compat::cpp_try!(self.place(o as u32, s as u32, kBss, 0))
                    }
                    _ => true,
                };
                if !placed {
                    return Ok(false);
                }
            }
        }
        let mut order = Vec::new();
        for array in 0..2 {
            let kind = if array == 0 {
                SectionKind::InitArray
            } else {
                SectionKind::FiniArray
            };
            order.clear();
            for o in 0..self.objects_.len() {
                for s in 1..self.objects_[o].sections.len() {
                    let section = &self.objects_[o].sections[s];
                    if section.kind == kind && self.kept_[o][s] != 0 {
                        crate::compat::cpp_try!(vector::push(
                            &mut order,
                            (
                                startup_order(string(&self.objects_[o], section.name)) as u64,
                                ((o as u64) << 32) | s as u64,
                            ),
                        ));
                    }
                }
            }
            crate::compat::sort::sort(&mut order, |a, b| a < b);
            let size = align_up(self.rodata_.len() as u64, 8);
            crate::compat::cpp_try!(vector::resize(&mut self.rodata_, size as usize, 0));
            self.array_bounds_[if array == 0 { kInitStart } else { kFiniStart }] =
                self.rodata_.len() as u64;
            for &(_, entry) in &order {
                if !crate::compat::cpp_try!(self.place(
                    (entry >> 32) as u32,
                    entry as u32,
                    kRodata,
                    0,
                )) {
                    return Ok(false);
                }
            }
            self.array_bounds_[if array == 0 { kInitEnd } else { kFiniEnd }] =
                self.rodata_.len() as u64;
        }
        for global in &mut self.globals_ {
            if global.state != State::Common {
                continue;
            }
            let align = if global.common_align == 0 {
                1
            } else {
                global.common_align
            };
            if align > kMaxAlign
                || global.common_size > kMaxSegment.wrapping_sub(align_up(self.bss_, align))
            {
                let mut message =
                    crate::compat::cpp_try!(ByteString::from_bytes(global.name.bytes()));
                crate::compat::cpp_try!(message.insert_prefix(b"common symbol "));
                crate::compat::cpp_try!(message.append(b" is too large"));
                return Self::fail(self.error_, &message);
            }
            if align > self.segment_align_[kBss as usize] {
                self.segment_align_[kBss as usize] = align;
            }
            self.bss_ = align_up(self.bss_, align);
            global.offset = self.bss_;
            self.bss_ = self.bss_.wrapping_add(global.common_size);
        }
        crate::compat::cpp_try!(self.assign_got());
        Ok(true)
    }
    fn assign_got(&mut self) -> Result<(), Error> {
        let size = align_up(self.data_.len() as u64, 8);
        crate::compat::cpp_try!(vector::resize(&mut self.data_, size as usize, 0));
        self.got_base_ = self.data_.len() as u64;
        for o in 0..self.objects_.len() {
            let file = &self.objects_[o];
            for s in 1..file.sections.len() {
                if self.location_[o][s].segment == kNoSegment {
                    continue;
                }
                for relocation in &file.sections[s].relocations {
                    if !self.got_relocation(relocation.r#type) {
                        continue;
                    }
                    let g = self.global_of_[o][relocation.symbol as usize];
                    let size = align_up(self.data_.len() as u64, 8);
                    crate::compat::cpp_try!(vector::resize(&mut self.data_, size as usize, 0,));
                    if g != kNone {
                        if self.globals_[g as usize].got == kNoSlot {
                            self.globals_[g as usize].got = self.data_.len() as u64;
                            let size = self.data_.len() + 8;
                            crate::compat::cpp_try!(vector::resize(&mut self.data_, size, 0,));
                            stat_inc!(self.stats_.got_slots);
                        }
                        continue;
                    }
                    let key = ((o as u64) << 32) | relocation.symbol as u64;
                    if self.local_got_.find(&key).is_null() {
                        crate::compat::cpp_try!(
                            self.local_got_.insert(&key, &(self.data_.len() as u64))
                        );
                        let size = self.data_.len() + 8;
                        crate::compat::cpp_try!(vector::resize(&mut self.data_, size, 0));
                        stat_inc!(self.stats_.got_slots);
                    }
                }
            }
        }
        Ok(())
    }
    fn segment_address(layout: &ExecutableLayout, segment: u8) -> u64 {
        match segment {
            kText => layout.text_address,
            kRodata => layout.rodata_address,
            kData => layout.data_address,
            kBss => layout.bss_address,
            _ => 0,
        }
    }
    fn segment_buffer<'a>(
        text: &'a mut Vec<u8>,
        rodata: &'a mut Vec<u8>,
        data: &'a mut Vec<u8>,
        segment: u8,
    ) -> Option<&'a mut Vec<u8>> {
        match segment {
            kText => Some(text),
            kRodata => Some(rodata),
            kData => Some(data),
            _ => None,
        }
    }
    fn target_address(
        &mut self,
        object: u32,
        symbol: u32,
        address: &mut u64,
    ) -> Result<bool, Error> {
        if symbol == 0 {
            *address = 0;
            return Ok(true);
        }
        let g = self.global_of_[object as usize][symbol as usize];
        if g != kNone {
            *address = self.globals_[g as usize].address;
            return Ok(true);
        }
        let local = &self.objects_[object as usize].symbols[symbol as usize];
        if local.section == object::kAbsoluteSection {
            *address = local.value;
            return Ok(true);
        }
        if local.section == object::kUndefinedSection || local.section == object::kCommonSection {
            let message = crate::compat::cpp_try!(ByteString::concat(
                self.objects_[object as usize].path.as_bytes(),
                b": relocation against an undefined local symbol",
            ));
            return Self::fail(self.error_, &message);
        }
        let location = &self.location_[object as usize][local.section as usize];
        if location.segment == kNoSegment {
            let message = crate::compat::cpp_try!(ByteString::concat(
                self.objects_[object as usize].path.as_bytes(),
                b": relocation against a symbol in a discarded section",
            ));
            return Self::fail(self.error_, &message);
        }
        *address = Self::segment_address(&self.layout_, location.segment)
            .wrapping_add(location.offset)
            .wrapping_add(local.value);
        Ok(true)
    }
    fn assign_addresses(&mut self) {
        self.layout_ = layout_executable(
            (
                self.text_.len() as u64,
                self.rodata_.len() as u64,
                self.data_.len() as u64,
                self.bss_,
            ),
            (
                self.segment_align_[kText as usize],
                self.segment_align_[kRodata as usize],
                self.segment_align_[kData as usize],
                self.segment_align_[kBss as usize],
            ),
            self.target_,
        );
        for global in &mut self.globals_ {
            match global.state {
                State::Common => {
                    global.address = self.layout_.bss_address.wrapping_add(global.offset)
                }
                State::Linker => {
                    global.address = if global.offset == kGotBase {
                        self.layout_.data_address.wrapping_add(self.got_base_)
                    } else {
                        self.layout_
                            .rodata_address
                            .wrapping_add(self.array_bounds_[global.offset as usize])
                    }
                }
                State::Weak | State::Strong => {
                    let symbol =
                        &self.objects_[global.object as usize].symbols[global.symbol as usize];
                    if symbol.section == object::kAbsoluteSection {
                        global.address = symbol.value;
                    } else {
                        let location =
                            &self.location_[global.object as usize][symbol.section as usize];
                        global.address = Self::segment_address(&self.layout_, location.segment)
                            .wrapping_add(location.offset)
                            .wrapping_add(symbol.value);
                    }
                }
                State::Undefined => global.address = 0,
            }
            if global.got != kNoSlot {
                for k in 0..8 {
                    self.data_[global.got as usize + k] = (global.address >> (8 * k)) as u8;
                }
            }
        }
    }
    fn slides(&self, object: u32, symbol: u32) -> bool {
        if symbol == 0 {
            return false;
        }
        let g = self.global_of_[object as usize][symbol as usize];
        if g != kNone {
            let global = &self.globals_[g as usize];
            if global.state == State::Undefined {
                return false;
            }
            if global.state == State::Common || global.state == State::Linker {
                return true;
            }
            return self.objects_[global.object as usize].symbols[global.symbol as usize].section
                != object::kAbsoluteSection;
        }
        self.objects_[object as usize].symbols[symbol as usize].section != object::kAbsoluteSection
    }
    // A segment/offset represents the original writable field pointer. All
    // target/GOT side effects happen before the final field projection, so a
    // GOT write may alias that field without invalid Rust references.
    fn apply(
        &mut self,
        object: u32,
        relocation: &Relocation,
        segment: u8,
        field: usize,
        place: u64,
        room: u64,
    ) -> Result<bool, Error> {
        let mut symbol = 0u64;
        if relocation.r#type != object::R_X86_64_NONE
            && !crate::compat::cpp_try!(
                self.target_address(object, relocation.symbol, &mut symbol,)
            )
        {
            return Ok(false);
        }
        if self.got_relocation(relocation.r#type) {
            let g = self.global_of_[object as usize][relocation.symbol as usize];
            let slot;
            if g != kNone {
                slot = self.globals_[g as usize].got;
            } else {
                slot = *self
                    .local_got_
                    .find_mut(&(((object as u64) << 32) | relocation.symbol as u64))
                    .expect("assigned local GOT slot");
                for k in 0..8 {
                    self.data_[slot as usize + k] = (symbol >> (8 * k)) as u8;
                }
            }
            if self.target_ == Target::AArch64MacOS && self.slides(object, relocation.symbol) {
                let address = self.layout_.data_address.wrapping_add(slot);
                crate::compat::cpp_try!(vector::push(&mut self.layout_.rebases, address));
            }
            symbol = self.layout_.data_address.wrapping_add(slot);
        }
        if self.target_ == Target::AArch64MacOS
            && relocation.r#type == aarch64::Abs64
            && self.slides(object, relocation.symbol)
        {
            if place < self.layout_.rodata_address {
                return Self::fail(
                    self.error_,
                    &crate::compat::cpp_try!(ByteString::from_bytes(
                        b"Mach-O pointer rebase in executable text"
                    )),
                );
            }
            crate::compat::cpp_try!(vector::push(&mut self.layout_.rebases, place));
        }
        if is_aarch64(self.target_) {
            let buffer =
                Self::segment_buffer(&mut self.text_, &mut self.rodata_, &mut self.data_, segment)
                    .unwrap();
            return Ok(crate::compat::cpp_try!(aarch64::apply_relocation(
                relocation.r#type,
                &mut buffer[field..],
                room,
                symbol.wrapping_add(relocation.addend as u64),
                place,
                self.error_,
            )));
        }
        let got = self.layout_.data_address.wrapping_add(self.got_base_);
        if relocation.r#type == object::R_X86_64_GOTOFF64 {
            symbol = symbol.wrapping_sub(got);
        } else if relocation.r#type == object::R_X86_64_GOTPC32
            || relocation.r#type == object::R_X86_64_GOTPC64
        {
            symbol = got;
        }
        let value = symbol.wrapping_add(relocation.addend as u64);
        let relative = value.wrapping_sub(place) as i64;
        let bytes;
        let mut stored = value;
        let mut fits = true;
        match relocation.r#type {
            object::R_X86_64_NONE => return Ok(true),
            object::R_X86_64_64 | object::R_X86_64_GOTOFF64 => bytes = 8,
            object::R_X86_64_PC64 | object::R_X86_64_GOTPC64 => {
                bytes = 8;
                stored = relative as u64;
            }
            object::R_X86_64_PC32
            | object::R_X86_64_PLT32
            | object::R_X86_64_GOTPC32
            | object::R_X86_64_GOTPCREL
            | object::R_X86_64_GOTPCRELX
            | object::R_X86_64_REX_GOTPCRELX => {
                bytes = 4;
                stored = relative as u64;
                fits = relative >= i32::MIN as i64 && relative <= i32::MAX as i64;
            }
            object::R_X86_64_32 => {
                bytes = 4;
                fits = value <= u32::MAX as u64;
            }
            object::R_X86_64_32S => {
                bytes = 4;
                fits = value as i64 >= i32::MIN as i64 && value as i64 <= i32::MAX as i64;
            }
            object::R_X86_64_16 => {
                bytes = 2;
                fits = value <= u16::MAX as u64
                    || ((value as i64) < 0 && value as i64 >= i16::MIN as i64);
            }
            object::R_X86_64_PC16 => {
                bytes = 2;
                stored = relative as u64;
                fits = relative >= i16::MIN as i64 && relative <= i16::MAX as i64;
            }
            object::R_X86_64_8 => {
                bytes = 1;
                fits = value <= u8::MAX as u64
                    || ((value as i64) < 0 && value as i64 >= i8::MIN as i64);
            }
            object::R_X86_64_PC8 => {
                bytes = 1;
                stored = relative as u64;
                fits = relative >= i8::MIN as i64 && relative <= i8::MAX as i64;
            }
            _ => {
                let mut message = crate::compat::cpp_try!(ByteString::concat(
                    self.objects_[object as usize].path.as_bytes(),
                    b": unsupported relocation type ",
                ));
                crate::compat::cpp_try!(
                    message.append(
                        crate::compat::cpp_try!(decimal::unsigned(relocation.r#type as u64,))
                            .as_bytes(),
                    )
                );
                return Self::fail(self.error_, &message);
            }
        }
        if bytes > room {
            let message = crate::compat::cpp_try!(ByteString::concat(
                self.objects_[object as usize].path.as_bytes(),
                b": relocation outside its section",
            ));
            return Self::fail(self.error_, &message);
        }
        if !fits {
            // The pinned host evaluates the right string temporary first. It
            // stays live through fail, including a throwing error assignment.
            let name = crate::compat::cpp_try!(ByteString::from_bytes(string(
                &self.objects_[object as usize],
                self.objects_[object as usize].symbols[relocation.symbol as usize].name,
            )));
            let mut message = crate::compat::cpp_try!(ByteString::concat(
                self.objects_[object as usize].path.as_bytes(),
                b": relocation value out of range for ",
            ));
            crate::compat::cpp_try!(message.append(name.as_bytes()));
            return Self::fail(self.error_, &message);
        }
        let buffer =
            Self::segment_buffer(&mut self.text_, &mut self.rodata_, &mut self.data_, segment)
                .unwrap();
        for k in 0..bytes as usize {
            buffer[field + k] = (stored >> (8 * k)) as u8;
        }
        Ok(true)
    }
    fn relocate(&mut self) -> Result<bool, Error> {
        for o in 0..self.objects_.len() {
            for s in 1..self.objects_[o].sections.len() {
                let location = self.location_[o][s];
                let count = self.objects_[o].sections[s].relocations.len();
                if location.segment == kNoSegment || count == 0 {
                    continue;
                }
                if Self::segment_buffer(
                    &mut self.text_,
                    &mut self.rodata_,
                    &mut self.data_,
                    location.segment,
                )
                .is_none()
                {
                    let message = crate::compat::cpp_try!(ByteString::concat(
                        self.objects_[o].path.as_bytes(),
                        b": relocations in zero-filled storage",
                    ));
                    return Self::fail(self.error_, &message);
                }
                let base = Self::segment_address(&self.layout_, location.segment)
                    .wrapping_add(location.offset);
                let size = self.objects_[o].sections[s].size;
                for r in 0..count {
                    let relocation = self.objects_[o].sections[s].relocations[r];
                    if relocation.offset >= size {
                        let message = crate::compat::cpp_try!(ByteString::concat(
                            self.objects_[o].path.as_bytes(),
                            b": relocation outside its section",
                        ));
                        return Self::fail(self.error_, &message);
                    }
                    if !crate::compat::cpp_try!(self.apply(
                        o as u32,
                        &relocation,
                        location.segment,
                        location.offset.wrapping_add(relocation.offset) as usize,
                        base.wrapping_add(relocation.offset),
                        size.wrapping_sub(relocation.offset),
                    )) {
                        return Ok(false);
                    }
                    stat_inc!(self.stats_.relocations);
                }
            }
        }
        Ok(true)
    }
    fn link(&mut self, output: &ByteString) -> Result<bool, Error> {
        let start = host_metrics::steady_now();
        let capacity = self.objects_.len() + 2;
        crate::compat::cpp_try!(self.objects_.reserve_move(capacity));
        crate::compat::cpp_try!(vector::resize_default(
            &mut self.global_of_,
            self.objects_.len(),
        ));
        crate::compat::cpp_try!(vector::resize_default(&mut self.kept_, self.objects_.len(),));
        crate::compat::cpp_try!(vector::resize_default(
            &mut self.location_,
            self.objects_.len(),
        ));
        for o in 0..self.objects_.len() {
            if !crate::compat::cpp_try!(self.add_object(o as u32)) {
                return Ok(false);
            }
        }
        if !crate::compat::cpp_try!(self.add_runtime())
            || !crate::compat::cpp_try!(self.check_undefined())
        {
            return Ok(false);
        }
        if !crate::compat::cpp_try!(self.layout()) {
            return Ok(false);
        }
        self.assign_addresses();
        if !crate::compat::cpp_try!(self.relocate()) {
            return Ok(false);
        }
        let mut entry = self.names_.find_mut(&key_of(kEntrySymbol)).copied();
        if entry.is_none() && self.target_ == Target::AArch64MacOS && !self.startup_ {
            entry = self.names_.find_mut(&key_of(b"main")).copied();
        }
        let entry = entry.map(|slot| slot as usize);
        if entry.is_none() || self.globals_[entry.unwrap()].state == State::Undefined {
            return Self::fail(
                self.error_,
                &crate::compat::cpp_try!(ByteString::from_bytes(b"no process entry")),
            );
        }
        stat_set!(self.stats_.objects, self.objects_.len() as u64);
        stat_set!(self.stats_.symbols, self.globals_.len() as u64);
        stat_set!(self.stats_.text_bytes, self.text_.len() as u64);
        stat_set!(self.stats_.rodata_bytes, self.rodata_.len() as u64);
        stat_set!(self.stats_.data_bytes, self.data_.len() as u64);
        stat_set!(self.stats_.bss_bytes, self.bss_);
        let written = crate::compat::cpp_try!(write_executable_file(
            output,
            &self.layout_,
            (&self.text_, &self.rodata_, &self.data_, self.bss_),
            self.globals_[entry.unwrap()].address,
            self.error_,
        ));
        stat_set!(self.stats_.link_ms, milliseconds_since(start));
        Ok(written)
    }
}
impl Drop for Linker<'_> {
    fn drop(&mut self) {
        // C++ member destruction is in reverse declaration order.
        drop(mem::take(&mut self.layout_.rebases));
        drop(mem::take(&mut self.data_));
        drop(mem::take(&mut self.rodata_));
        drop(mem::take(&mut self.text_));
        let empty = FlatMap::new();
        drop(mem::replace(&mut self.local_got_, empty));
        drop(mem::take(&mut self.location_));
        drop(mem::take(&mut self.kept_));
        drop(mem::take(&mut self.global_of_));
        drop(mem::take(&mut self.globals_));
        let empty = FlatMap::new();
        drop(mem::replace(&mut self.groups_, empty));
        let empty = FlatMap::new();
        drop(mem::replace(&mut self.names_, empty));
    }
}
pub fn link_executable(
    objects: &mut Vec<ObjectFile>,
    output: &ByteString,
    error: &mut ByteString,
    stats: Option<&mut LinkStats>,
    target: Target,
    startup: bool,
    default_libraries: bool,
) -> Result<bool, Error> {
    if crate::target_model_h::is_wasm(target) {
        crate::compat::cpp_try!(
            error.assign(b"native executable linking requires a native target")
        );
        return Ok(false);
    }
    let mut local = LinkStats::default();
    let mut linker = Linker::new(
        objects,
        stats.unwrap_or(&mut local),
        error,
        target,
        startup,
        default_libraries,
    );
    linker.link(output)
}
