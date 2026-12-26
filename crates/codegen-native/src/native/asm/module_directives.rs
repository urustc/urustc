use super::{
    aarch64_assembler_h::{AssemblyWord, append_code_padding, set_assembly_features},
    aarch64_link_h::{Abs32, Abs64, Prel32, Prel64},
    allocation_cpp::Error,
    assembly_module_expression_h::{
        ExpressionSymbols, ModuleValue, assembly_integer_expression, assembly_module_expression,
        evaluate_module_expression, parse_module_expression,
    },
    assembly_module_text_h::{ModuleCursor, ModuleError},
    backend_error_h::BackendError,
    lowir_instruction_h::kNoId,
    native_asm_environment_h::EnvironmentError,
    native_asm_module_h::{DataRelocation, DeferredSymbolValue, Literal, ModuleAssembler},
    native_asm_module_layout_h::{Fragment, Kind, ModuleLayout},
    native_asm_module_symbols_h::{ModuleSymbolLookup, ModuleSymbols},
    object_file_h::{
        self as object, Binding, ObjectFile, Relocation, Section, SectionKind, Symbol, SymbolType,
        Visibility,
    },
    target_h::Target,
    target_model_h::{is_aarch64, is_darwin},
};
use crate::compat::{byte_string::ByteString, ordered_map::OrderedMap, vector};
use std::{
    cell::RefCell,
    ffi::OsStr,
    fs::File,
    io::{Read, Seek, SeekFrom},
};

#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(target_os = "wasi")]
use std::os::wasi::ffi::OsStrExt;

const kModuleByteLimit: u64 = 64 * 1024 * 1024;

fn elf_section_default(name: &[u8]) -> SectionKind {
    if name == b".text" || name.starts_with(b".text.") || matches!(name, b".init" | b".fini") {
        SectionKind::Text
    } else if name == b".data" || name.starts_with(b".data.") {
        SectionKind::Data
    } else if name == b".bss" || name.starts_with(b".bss.") {
        SectionKind::Bss
    } else if name == b".rodata" || name.starts_with(b".rodata.") {
        SectionKind::Rodata
    } else {
        SectionKind::Metadata
    }
}

impl ModuleAssembler<'_> {
    pub(super) fn reserve(section: &mut Section, count: u64, fill: u8) -> Result<(), Error> {
        if count > kModuleByteLimit || section.size > kModuleByteLimit - count {
            return Err(BackendError::from_cstr(c"module section exceeds the byte limit")?.into());
        }
        section.size += count;
        if section.kind != SectionKind::Bss {
            vector::resize(&mut section.bytes, section.size as usize, fill)?;
        } else if fill != 0 {
            return Err(
                BackendError::from_cstr(c"nonzero initialization in module bss section")?.into(),
            );
        }
        Ok(())
    }

    pub(super) fn stage(&mut self, fragment: Fragment) -> Result<(), Error> {
        Self::stage_at(
            &mut self.layout_,
            self.section_,
            &mut self.out_.sections[self.section_ as usize],
            fragment,
        )
    }

    fn stage_at(
        layout: &mut ModuleLayout,
        id: u32,
        section: &mut Section,
        fragment: Fragment,
    ) -> Result<(), Error> {
        if matches!(section.kind, SectionKind::Bss | SectionKind::TlsBss) && fragment.fill != 0 {
            return Err(
                BackendError::from_cstr(c"nonzero initialization in module bss section")?.into(),
            );
        }
        layout.append(id, fragment)?;
        Self::reserve(section, 1, 0)
    }

    pub(super) fn fold_at(
        out: &ObjectFile,
        layout: &ModuleLayout,
        value: &mut ModuleValue,
        section: u32,
        at: u64,
    ) {
        if value.positive != 0
            && value.positive != kNoId
            && out.symbols[value.positive as usize].section == object::kAbsoluteSection
        {
            value.bits = value
                .bits
                .wrapping_add(out.symbols[value.positive as usize].value);
            value.positive = kNoId;
        }
        if value.negative != 0
            && value.negative != kNoId
            && out.symbols[value.negative as usize].section == object::kAbsoluteSection
        {
            value.bits = value
                .bits
                .wrapping_sub(out.symbols[value.negative as usize].value);
            value.negative = kNoId;
        }
        if value.positive == kNoId || value.negative == kNoId {
            return;
        }
        let plus_section = if value.positive == 0 {
            section
        } else {
            out.symbols[value.positive as usize].section
        };
        let minus_section = if value.negative == 0 {
            section
        } else {
            out.symbols[value.negative as usize].section
        };
        if plus_section != minus_section
            || plus_section == object::kUndefinedSection
            || plus_section == object::kCommonSection
        {
            return;
        }
        let plus = if value.positive == 0 {
            at
        } else {
            out.symbols[value.positive as usize].value
        };
        let minus = if value.negative == 0 {
            at
        } else {
            out.symbols[value.negative as usize].value
        };
        if layout.crosses(plus_section, minus, plus) {
            return;
        }
        value.bits = value.bits.wrapping_add(plus.wrapping_sub(minus));
        value.positive = kNoId;
        value.negative = kNoId;
    }

    pub(super) fn queue_literal(
        &mut self,
        instruction: &AssemblyWord,
        site: u64,
    ) -> Result<u32, Error> {
        if self.out_.assembly_text {
            return Err(BackendError::from_cstr(
                c"AArch64 inline assembly requires an explicit literal load and data label",
            )?
            .into());
        }
        let mut target = instruction.symbol;
        if target == 0 {
            let anchor = Symbol {
                section: self.section_,
                value: site,
                ..Symbol::default()
            };
            target = self.out_.add_symbol(&anchor)?;
        }
        let id = self.out_.add_symbol(&Symbol::default())?;
        let pool = self
            .literal_pools_
            .subscript_default(self.section_)?
            .get_mut();
        vector::push(
            pool,
            Literal {
                symbol: id,
                value_symbol: target,
                bits: instruction.addend,
                width: instruction.literal_width,
            },
        )?;
        Ok(id)
    }

    pub(super) fn literal_pool(
        out: &mut ObjectFile,
        layout: &mut ModuleLayout,
        symbols: &ModuleSymbols,
        active: &mut u32,
        pools: &OrderedMap<u32, RefCell<Vec<Literal>>>,
        section: u32,
    ) -> Result<(), Error> {
        let Some(found) = pools.find_ref(&section) else {
            return Ok(());
        };
        let mut pool = found.borrow_mut();
        if pool.is_empty() {
            return Ok(());
        }
        let previous = *active;
        *active = section;
        let mut positions = OrderedMap::<(u32, u32, i64), u64>::new();
        for literal in pool.iter() {
            let contents = &mut out.sections[section as usize];
            let key = (literal.width, literal.value_symbol, literal.bits);
            let at = contents.size;
            let (position, inserted) =
                positions.emplace_copy_entry(&key, || Ok::<_, Error>((key, at)))?;
            if inserted {
                let width = u64::from(literal.width);
                contents.align = contents.align.max(width);
                if layout.pending(section) {
                    Self::stage_at(
                        layout,
                        section,
                        contents,
                        Fragment::align(contents.size, 0, width, u64::MAX),
                    )?;
                } else {
                    Self::reserve(contents, contents.size.wrapping_neg() & (width - 1), 0)?;
                }
                let at = contents.size;
                *position = at;
                Self::reserve(contents, width, 0)?;
                if literal.value_symbol == kNoId {
                    for i in 0..literal.width {
                        contents.bytes[at as usize + i as usize] =
                            ((literal.bits as u64) >> (8 * i)) as u8;
                    }
                } else {
                    vector::push(
                        &mut contents.relocations,
                        Relocation {
                            offset: at,
                            r#type: if literal.width == 4 { Abs32 } else { Abs64 },
                            symbol: literal.value_symbol,
                            addend: literal.bits,
                        },
                    )?;
                }
            }
            symbols.define(out, literal.symbol, section, *position)?;
        }
        pool.clear();
        *active = previous;
        Ok(())
    }

    fn data(&mut self, cursor: &mut ModuleCursor<'_>, bytes: u32) -> Result<(), EnvironmentError> {
        loop {
            cursor.space();
            if cursor.current(0) == b'(' {
                let expression = parse_module_expression(cursor, self)?;
                let first = self.offset();
                Self::reserve(
                    &mut self.out_.sections[self.section_ as usize],
                    u64::from(bytes),
                    0,
                )?;
                let word = DataRelocation {
                    offset: first,
                    anchor: first,
                    addend: 0,
                    section: self.section_,
                    positive: kNoId,
                    negative: kNoId,
                    bytes,
                    absolute_type: 0,
                    expression: self.data_expressions_.len() as u32,
                };
                vector::push(&mut self.data_expressions_, expression)?;
                vector::push(&mut self.data_relocations_, word)?;
            } else {
                let value = assembly_module_expression(cursor, self)?;
                let first = self.offset();
                Self::reserve(
                    &mut self.out_.sections[self.section_ as usize],
                    u64::from(bytes),
                    0,
                )?;
                let section = &mut self.out_.sections[self.section_ as usize];
                if value.relocatable() {
                    if value.positive == kNoId
                        || section.kind == SectionKind::Bss
                        || (is_darwin(self.target_) && (value.negative != kNoId || bytes != 8))
                    {
                        return Err(cursor.fail_literal(b"module symbol data expression is unavailable for this section or target").into());
                    }
                    vector::push(
                        &mut self.data_relocations_,
                        DataRelocation {
                            offset: first,
                            anchor: first,
                            addend: value.bits,
                            section: self.section_,
                            positive: value.positive,
                            negative: value.negative,
                            bytes,
                            absolute_type: 0,
                            expression: kNoId,
                        },
                    )?;
                } else if section.kind == SectionKind::Bss {
                    if value.bits != 0 {
                        return Err(cursor
                            .fail_literal(b"nonzero module bss initializer")
                            .into());
                    }
                } else {
                    for i in 0..bytes as usize {
                        section.bytes[first as usize + i] = (value.bits >> (8 * i)) as u8;
                    }
                }
            }
            if !cursor.take(b',') {
                return Ok(());
            }
        }
    }

    fn wide_data(&mut self, cursor: &mut ModuleCursor<'_>) -> Result<(), EnvironmentError> {
        if self.out_.sections[self.section_ as usize].kind == SectionKind::Bss {
            return Err(cursor
                .fail_literal(b"128-bit data requires a file-backed section")
                .into());
        }
        loop {
            let value = cursor.wide_number()?;
            let first = self.offset() as usize;
            Self::reserve(&mut self.out_.sections[self.section_ as usize], 16, 0)?;
            let bytes = &mut self.out_.sections[self.section_ as usize].bytes;
            for i in 0..8 {
                bytes[first + i] = (value.low >> (i * 8)) as u8;
                bytes[first + 8 + i] = (value.high >> (i * 8)) as u8;
            }
            if !cursor.take(b',') {
                return Ok(());
            }
        }
    }

    fn repeat_fill(&mut self, cursor: &mut ModuleCursor<'_>) -> Result<(), EnvironmentError> {
        let expression = parse_module_expression(cursor, self)?;
        let size = if cursor.take(b',') {
            assembly_integer_expression(cursor)?
        } else {
            1
        };
        let value = if cursor.take(b',') {
            assembly_integer_expression(cursor)?
        } else {
            0
        };
        if size as i64 <= 0 {
            return Ok(());
        }
        if expression.has_symbols {
            if size != 1 {
                return Err(cursor
                    .fail_literal(b"a deferred .fill requires byte-sized elements")
                    .into());
            }
            return Ok(self.stage(Fragment::expression(
                self.offset(),
                Kind::Space,
                i16::from(value as u8),
                expression,
            ))?);
        }
        let repetitions = evaluate_module_expression(&expression, self)?.bits;
        if repetitions as i64 <= 0 {
            return Ok(());
        }
        let width = size.min(8);
        let encoded = width.min(4);
        let bits = value as u32 & (u32::MAX >> (8 * (4 - encoded)));
        if repetitions > kModuleByteLimit / width {
            return Err(cursor
                .fail_literal(b"module .fill exceeds the byte limit")
                .into());
        }
        let count = repetitions * width;
        if bits == 0 || width == 1 {
            return Ok(Self::reserve(
                &mut self.out_.sections[self.section_ as usize],
                count,
                bits as u8,
            )?);
        }
        if self.out_.sections[self.section_ as usize].kind == SectionKind::Bss {
            return Err(cursor
                .fail_literal(b"nonzero module bss initializer")
                .into());
        }
        let first = self.offset();
        Self::reserve(&mut self.out_.sections[self.section_ as usize], count, 0)?;
        let bytes = &mut self.out_.sections[self.section_ as usize].bytes;
        for i in (first..first + count).step_by(width as usize) {
            for j in 0..encoded {
                bytes[(i + j) as usize] = (bits >> (8 * j)) as u8;
            }
        }
        Ok(())
    }

    pub(super) fn finish_data(&mut self) -> Result<(), EnvironmentError> {
        if self.data_relocations_.is_empty() {
            return Ok(());
        }
        let mut section_symbols = Vec::new();
        vector::resize(&mut section_symbols, self.out_.sections.len(), 0)?;
        for word in &mut self.data_relocations_ {
            word.offset = self.layout_.position(word.section, word.offset);
            if word.positive == 0 || word.negative == 0 {
                word.anchor = self.layout_.position(word.section, word.anchor);
            }
            let section = &mut self.out_.sections[word.section as usize];
            if word.expression != kNoId {
                let kind = section.kind;
                let value = self.layout_.evaluate_fixed(
                    self.out_,
                    &self.data_expressions_[word.expression as usize],
                    word.section,
                    word.offset,
                )?;
                let section = &mut self.out_.sections[word.section as usize];
                if !value.relocatable() {
                    if kind == SectionKind::Bss {
                        if value.bits != 0 {
                            return Err(Error::from(BackendError::from_cstr(
                                c"nonzero module bss initializer",
                            )?)
                            .into());
                        }
                    } else {
                        for i in 0..word.bytes as usize {
                            section.bytes[word.offset as usize + i] = (value.bits >> (8 * i)) as u8;
                        }
                    }
                    continue;
                }
                if value.positive == kNoId
                    || kind == SectionKind::Bss
                    || (is_darwin(self.target_) && (value.negative != kNoId || word.bytes != 8))
                {
                    return Err(Error::from(BackendError::from_cstr(
                        c"module symbol data expression is unavailable for this section or target",
                    )?)
                    .into());
                }
                word.positive = value.positive;
                word.negative = value.negative;
                word.addend = value.bits;
                word.anchor = word.offset;
            }
            let mut addend = word.addend;
            let mut symbol = word.positive;
            if symbol == 0 {
                let cached = &mut section_symbols[word.section as usize];
                if *cached == 0 {
                    *cached = self.out_.add_symbol(&Symbol {
                        section: word.section,
                        r#type: SymbolType::Section,
                        ..Symbol::default()
                    })?;
                }
                symbol = *cached;
                addend = addend.wrapping_add(word.anchor);
            }
            let positive = &self.out_.symbols[symbol as usize];
            let subtract_absolute = word.negative != 0
                && word.negative != kNoId
                && self.out_.symbols[word.negative as usize].section == object::kAbsoluteSection;
            let relative = word.negative != kNoId && !subtract_absolute;
            if subtract_absolute {
                addend = addend.wrapping_sub(self.out_.symbols[word.negative as usize].value);
            }
            let section = &mut self.out_.sections[word.section as usize];
            if !relative && positive.section == object::kAbsoluteSection {
                let bits = positive.value.wrapping_add(addend);
                for i in 0..word.bytes as usize {
                    section.bytes[word.offset as usize + i] = (bits >> (8 * i)) as u8;
                }
                continue;
            }
            if relative {
                let (minus_section, minus_value) = if word.negative == 0 {
                    (word.section, word.anchor)
                } else {
                    let minus = &self.out_.symbols[word.negative as usize];
                    (minus.section, minus.value)
                };
                if positive.section == minus_section
                    && minus_section != object::kUndefinedSection
                    && minus_section != object::kCommonSection
                {
                    let bits = positive
                        .value
                        .wrapping_sub(minus_value)
                        .wrapping_add(addend);
                    if word.absolute_type == object::R_X86_64_32S
                        && bits as i64 != i64::from(bits as i32)
                    {
                        return Err(Error::from(BackendError::from_cstr(
                            c"assembly instruction symbol difference exceeds a signed 32-bit field",
                        )?)
                        .into());
                    }
                    for i in 0..word.bytes as usize {
                        section.bytes[word.offset as usize + i] = (bits >> (8 * i)) as u8;
                    }
                    continue;
                }
                if minus_section != word.section {
                    return Err(Error::from(BackendError::from_cstr(
                        c"module symbol difference has no relocation for its subtrahend",
                    )?)
                    .into());
                }
                addend = addend.wrapping_add(word.offset.wrapping_sub(minus_value));
            }
            let ty = if relative || word.absolute_type == 0 {
                data_relocation_type(word.bytes, relative, self.target_)?
            } else {
                word.absolute_type
            };
            vector::push(
                &mut section.relocations,
                Relocation {
                    offset: word.offset,
                    r#type: ty,
                    symbol,
                    addend: addend as i64,
                },
            )?;
        }
        Ok(())
    }

    fn strings(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
        terminate: bool,
    ) -> Result<(), EnvironmentError> {
        loop {
            let mut value = cursor.quoted()?;
            while cursor.quoted_start() {
                value
                    .append(cursor.quoted()?.as_bytes())
                    .map_err(Error::from)?;
            }
            let first = self.offset();
            Self::reserve(
                &mut self.out_.sections[self.section_ as usize],
                (value.len() + usize::from(terminate)) as u64,
                0,
            )?;
            let section = &mut self.out_.sections[self.section_ as usize];
            if section.kind == SectionKind::Bss {
                return Err(cursor.fail_literal(b"string in module bss").into());
            }
            let start = first as usize;
            section.bytes[start..start + value.len()].copy_from_slice(value.as_bytes());
            if self.out_.assembly_text && (!value.is_empty() || terminate) {
                vector::push(
                    &mut self.out_.assembly_strings,
                    object::AssemblyString {
                        section: self.section_,
                        offset: first,
                        size: (value.len() as u32).wrapping_add(u32::from(terminate)),
                    },
                )?;
            }
            if !cursor.take(b',') {
                break;
            }
        }
        Ok(())
    }

    fn include_binary(&mut self, cursor: &mut ModuleCursor<'_>) -> Result<(), EnvironmentError> {
        let path = cursor.quoted()?;
        if path.is_empty() || path.as_bytes().contains(&0) {
            return Err(cursor
                .fail_literal(b"invalid module binary file name")
                .into());
        }
        let skip = if cursor.take(b',') {
            assembly_integer_expression(cursor)?
        } else {
            0
        };
        let explicit_count = cursor.take(b',');
        let count = if explicit_count {
            assembly_integer_expression(cursor)?
        } else {
            0
        };
        if self.out_.sections[self.section_ as usize].kind == SectionKind::Bss {
            return Err(cursor.fail_literal(b"binary data in module bss").into());
        }
        let mut stream =
            match File::open(OsStr::from_bytes(path.as_bytes())).and_then(|mut file| {
                file.seek(SeekFrom::End(0))?;
                Ok(file)
            }) {
                Ok(stream) => stream,
                Err(_) => {
                    let message =
                        ByteString::concat(b"cannot open module binary file ", path.as_bytes())
                            .map_err(Error::from)?;
                    return Err(cursor.fail(&message).into());
                }
            };
        let Ok(size) = stream.stream_position() else {
            return Err(cursor
                .fail_literal(b"module binary offset exceeds file size")
                .into());
        };
        if skip > size {
            return Err(cursor
                .fail_literal(b"module binary offset exceeds file size")
                .into());
        }
        let available = size - skip;
        let bytes = if explicit_count { count } else { available };
        if bytes > available {
            return Err(cursor
                .fail_literal(b"module binary count exceeds file size")
                .into());
        }
        let first = self.offset();
        Self::reserve(&mut self.out_.sections[self.section_ as usize], bytes, 0)?;
        let seek = stream.seek(SeekFrom::Start(skip));
        if bytes != 0
            && seek
                .and_then(|_| {
                    let section = &mut self.out_.sections[self.section_ as usize];
                    stream.read_exact(&mut section.bytes[first as usize..(first + bytes) as usize])
                })
                .is_err()
        {
            let message = ByteString::concat(b"cannot read module binary file ", path.as_bytes())
                .map_err(Error::from)?;
            return Err(cursor.fail(&message).into());
        }
        Ok(())
    }

    fn alignment(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
        power: bool,
    ) -> Result<(), EnvironmentError> {
        let expression = assembly_module_expression(cursor, self)?;
        if expression.relocatable() {
            return Err(cursor
                .fail_literal(b"module alignment requires an absolute value")
                .into());
        }
        let mut alignment = expression.bits;
        if power {
            if alignment > 20 {
                return Err(cursor
                    .fail_literal(b"module alignment exponent exceeds limit")
                    .into());
            }
            alignment = 1u64 << alignment;
        }
        if alignment == 0 || alignment > (1 << 20) || (alignment & (alignment - 1)) != 0 {
            return Err(cursor
                .fail_literal(b"module alignment requires a bounded power of two")
                .into());
        }
        let section = &self.out_.sections[self.section_ as usize];
        let text = section.kind == SectionKind::Text;
        let mut fill = if text {
            if self.syntax_.code_bits == 16 {
                0x90
            } else {
                -1
            }
        } else {
            0
        };
        let mut maximum = u64::MAX;
        if cursor.take(b',') {
            if cursor.numeric() {
                fill = i16::from(assembly_integer_expression(cursor)? as u8);
            }
            if cursor.take(b',') {
                maximum = assembly_integer_expression(cursor)?;
            }
        }
        let section = &mut self.out_.sections[self.section_ as usize];
        section.align = section.align.max(alignment);
        if self.layout_.pending(self.section_) {
            self.stage(Fragment::align(self.offset(), fill, alignment, maximum))?;
        } else {
            let bytes = self.offset().wrapping_neg() & (alignment - 1);
            if bytes <= maximum {
                if fill < 0 && is_aarch64(self.target_) {
                    let section = &mut self.out_.sections[self.section_ as usize];
                    if section.size + bytes > kModuleByteLimit {
                        return Err(cursor
                            .fail_literal(b"module section exceeds the byte limit")
                            .into());
                    }
                    append_code_padding(&mut section.bytes, bytes)?;
                    section.size = section.bytes.len() as u64;
                } else {
                    Self::reserve(
                        &mut self.out_.sections[self.section_ as usize],
                        bytes,
                        if text && fill < 0 { 0x90 } else { fill as u8 },
                    )?;
                }
            }
        }
        Ok(())
    }

    fn declared_symbol(&mut self, cursor: &mut ModuleCursor<'_>) -> Result<u32, EnvironmentError> {
        let id = self.symbol(cursor)?;
        if self.target_ == Target::AArch64Linux {
            vector::push(&mut self.out_.assembly_symbols, id)?;
        }
        Ok(id)
    }

    fn size(&mut self, cursor: &mut ModuleCursor<'_>) -> Result<(), EnvironmentError> {
        let id = self.declared_symbol(cursor)?;
        if !cursor.take(b',') {
            return Err(cursor
                .fail_literal(b"module size requires an expression")
                .into());
        }
        let bytes = assembly_module_expression(cursor, self)?;
        if bytes.relocatable() {
            let entry = DeferredSymbolValue {
                symbol: id,
                section: self.section_,
                offset: self.offset(),
                value: bytes,
            };
            vector::push(&mut self.sizes_, entry)?;
        } else if bytes.bits > i64::MAX as u64 {
            return Err(cursor
                .fail_literal(b"module size requires a nonnegative absolute expression")
                .into());
        } else {
            self.out_.symbols[id as usize].size = bytes.bits;
        }
        Ok(())
    }

    pub(super) fn finish_symbols(&mut self) -> Result<(), Error> {
        for entry in &mut self.absolute_definitions_ {
            let at = self.layout_.position(entry.section, entry.offset);
            Self::fold_at(
                self.out_,
                &self.layout_,
                &mut entry.value,
                entry.section,
                at,
            );
            if entry.value.relocatable() {
                return Err(BackendError::from_cstr(
                    c"module symbol assignment requires an absolute value or one address",
                )?
                .into());
            }
            self.symbols_
                .define_absolute(self.out_, entry.symbol, entry.value.bits)?;
        }
        for entry in &self.raw_sizes_ {
            self.out_.symbols[entry.symbol as usize].size = self
                .layout_
                .position(entry.section, entry.end)
                .wrapping_sub(self.layout_.position(entry.section, entry.first));
        }
        for entry in &mut self.sizes_ {
            let at = self.layout_.position(entry.section, entry.offset);
            Self::fold_at(
                self.out_,
                &self.layout_,
                &mut entry.value,
                entry.section,
                at,
            );
            if entry.value.relocatable() || entry.value.bits > i64::MAX as u64 {
                return Err(BackendError::from_cstr(
                    c"module size requires a nonnegative absolute expression",
                )?
                .into());
            }
            self.out_.symbols[entry.symbol as usize].size = entry.value.bits;
        }
        Ok(())
    }

    pub(super) fn origin(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
        explicit_fill: bool,
    ) -> Result<(), EnvironmentError> {
        if self.layout_.pending(self.section_) {
            let expression = parse_module_expression(cursor, self)?;
            let fill = if explicit_fill && cursor.take(b',') {
                assembly_integer_expression(cursor)? as u8
            } else {
                0
            };
            self.stage(Fragment::expression(
                self.offset(),
                Kind::Origin,
                i16::from(fill),
                expression,
            ))?;
            return Ok(());
        }
        let mut end = assembly_module_expression(cursor, self)?;
        if end.positive != kNoId && end.negative == kNoId {
            end.negative = 0;
            self.fold_difference(&mut end)?;
            end.bits = end.bits.wrapping_add(self.offset());
        }
        if end.relocatable() || end.bits < self.offset() {
            return Err(cursor
                .fail_literal(b"module origin must advance within its section")
                .into());
        }
        let fill = if explicit_fill && cursor.take(b',') {
            assembly_integer_expression(cursor)? as u8
        } else {
            0
        };
        let count = end.bits - self.offset();
        Ok(Self::reserve(
            &mut self.out_.sections[self.section_ as usize],
            count,
            fill,
        )?)
    }

    pub(super) fn assign(
        &mut self,
        id: u32,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<(), EnvironmentError> {
        let value = assembly_module_expression(cursor, self)?;
        if value.negative != kNoId {
            let entry = DeferredSymbolValue {
                symbol: id,
                section: self.section_,
                offset: self.offset(),
                value,
            };
            vector::push(&mut self.absolute_definitions_, entry)?;
        } else if value.positive == kNoId {
            self.symbols_.define_absolute(self.out_, id, value.bits)?;
        } else if value.positive == 0 {
            let anchor = self.out_.add_symbol(&Symbol {
                section: self.section_,
                value: self.offset(),
                ..Symbol::default()
            })?;
            self.symbols_
                .alias(self.out_, id, anchor, value.bits as i64)?;
        } else {
            self.symbols_
                .alias(self.out_, id, value.positive, value.bits as i64)?;
        }
        Ok(())
    }

    fn r#type(&mut self, cursor: &mut ModuleCursor<'_>) -> Result<(), EnvironmentError> {
        let id = self.declared_symbol(cursor)?;
        cursor.take(b',');
        cursor.take(b'@');
        cursor.take(b'%');
        let kind = cursor.word()?;
        let ty = match kind.as_bytes() {
            b"function" | b"STT_FUNC" => SymbolType::Function,
            b"object" | b"STT_OBJECT" => SymbolType::Object,
            b"notype" | b"STT_NOTYPE" => SymbolType::None,
            b"gnu_indirect_function" => {
                return Err(cursor
                    .fail_literal(b"indirect function module definition is not implemented")
                    .into());
            }
            _ => {
                return Err(cursor
                    .fail_literal(b"unsupported module symbol type")
                    .into());
            }
        };
        Ok(self.symbols_.r#type(self.out_, id, ty)?)
    }

    pub(super) fn directive(
        &mut self,
        name: &[u8],
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<bool, EnvironmentError> {
        match name {
            b".text" | b".data" | b".bss" | b".rodata" => {
                self.section(
                    name,
                    match name {
                        b".text" => SectionKind::Text,
                        b".bss" => SectionKind::Bss,
                        b".rodata" => SectionKind::Rodata,
                        _ => SectionKind::Data,
                    },
                    0,
                    false,
                    false,
                    false,
                )?;
            }
            b".globl" | b".global" | b".weak" | b".weak_definition" | b".local" | b".hidden"
            | b".private_extern" => loop {
                let id = self.declared_symbol(cursor)?;
                if matches!(name, b".hidden" | b".private_extern") {
                    self.out_.symbols[id as usize].visibility = Visibility::Hidden;
                } else {
                    let binding = match name {
                        b".local" => Binding::Local,
                        b".weak" | b".weak_definition" => Binding::Weak,
                        _ => Binding::Global,
                    };
                    self.symbols_.bind(self.out_, id, binding)?;
                }
                if !cursor.take(b',') {
                    break;
                }
            },
            b".type" => self.r#type(cursor)?,
            b".size" => self.size(cursor)?,
            name if scalar_data_width(name, self.target_) != 0 => {
                self.data(cursor, scalar_data_width(name, self.target_))?;
            }
            b".octa" => self.wide_data(cursor)?,
            b".ascii" | b".asciz" | b".string" => self.strings(cursor, name != b".ascii")?,
            b".incbin" => self.include_binary(cursor)?,
            b".fill" => self.repeat_fill(cursor)?,
            b".zero" | b".space" | b".skip" => {
                let expression = parse_module_expression(cursor, self)?;
                let fill = if cursor.take(b',') {
                    assembly_integer_expression(cursor)? as u8
                } else {
                    0
                };
                if expression.has_symbols {
                    self.stage(Fragment::expression(
                        self.offset(),
                        Kind::Space,
                        i16::from(fill),
                        expression,
                    ))?;
                } else {
                    let bytes = evaluate_module_expression(&expression, self)?.bits;
                    Self::reserve(&mut self.out_.sections[self.section_ as usize], bytes, fill)?;
                }
            }
            b".org" => self.origin(cursor, true)?,
            b".ltorg" | b".pool" if is_aarch64(self.target_) => {
                let section = self.section_;
                Self::literal_pool(
                    self.out_,
                    &mut self.layout_,
                    &self.symbols_,
                    &mut self.section_,
                    &self.literal_pools_,
                    section,
                )?;
            }
            b".p2align" | b".balign" | b".align" => {
                self.alignment(
                    cursor,
                    name == b".p2align"
                        || (name == b".align"
                            && (self.target_ == Target::MacOS || is_aarch64(self.target_))),
                )?;
            }
            b".code16" | b".code16gcc" | b".code32" | b".code64" => {
                if is_aarch64(self.target_) {
                    return Err(cursor
                        .fail_literal(b"x86 assembly code mode on AArch64")
                        .into());
                }
                self.syntax_.code_bits = match name {
                    b".code64" => 64,
                    b".code32" => 32,
                    _ => 16,
                };
                self.syntax_.code16gcc = name == b".code16gcc";
            }
            b".subsections_via_symbols" => {}
            b".extern" => loop {
                cursor.word()?;
                if !cursor.take(b',') {
                    break;
                }
            },
            b".unreq" if is_aarch64(self.target_) => {
                self.symbols_
                    .remove_register_alias(cursor.word()?.as_bytes());
            }
            b".set" | b".equ" => {
                let mut position = *cursor;
                if position.word()?.as_bytes() == b"." && position.take(b',') {
                    cursor.advance(position.position() - cursor.position());
                    self.origin(cursor, false)?;
                    return Ok(true);
                }
                let id = self.symbol(cursor)?;
                if !cursor.take(b',') {
                    return Err(cursor
                        .fail_literal(b"module alias requires its target")
                        .into());
                }
                self.assign(id, cursor)?;
            }
            b".arch" | b".arch_extension" | b".cpu" if is_aarch64(self.target_) => {
                set_assembly_features(&mut self.aarch64_features_, name, cursor)?;
            }
            b".subsection" if is_aarch64(self.target_) => {
                let number = assembly_module_expression(cursor, self)?;
                if number.relocatable() || number.bits > u64::from(u32::MAX) {
                    return Err(cursor
                        .fail_literal(b"module subsection requires a nonnegative 32-bit number")
                        .into());
                }
                self.subsection(number.bits as u32)?;
            }
            b".previous" => {
                if self.previous_ == 0 {
                    return Err(cursor.fail_literal(b"no previous module section").into());
                }
                std::mem::swap(&mut self.section_, &mut self.previous_);
            }
            b".popsection" => {
                if self.section_stack_.is_empty() {
                    return Err(cursor.fail_literal(b"empty module section stack").into());
                }
                self.previous_ = self.section_;
                self.section_ = *self.section_stack_.last().unwrap();
                self.section_stack_.pop();
            }
            b".section" | b".pushsection" => {
                if name == b".pushsection" {
                    vector::push(&mut self.section_stack_, self.section_)?;
                }
                let quoted = cursor.quoted_start();
                let mut section_name = if quoted {
                    cursor.quoted()?
                } else {
                    cursor.word()?
                };
                while !quoted && cursor.take(b'-') {
                    let suffix = cursor.word()?;
                    let suffix =
                        ByteString::concat(b"-", suffix.as_bytes()).map_err(Error::from)?;
                    section_name
                        .append(suffix.as_bytes())
                        .map_err(Error::from)?;
                }
                if section_name.is_empty() {
                    return Err(cursor
                        .fail_literal(b"module section name cannot be empty")
                        .into());
                }
                let attributes = cursor.take(b',');
                let elf = !is_darwin(self.target_);
                let inherit = elf && !attributes;
                let mut kind = if inherit {
                    elf_section_default(section_name.as_bytes())
                } else {
                    SectionKind::Data
                };
                let mut merge_size = 0;
                let mut merge_strings = false;
                let mut note = false;
                if attributes {
                    if self.target_ == Target::MacOS && section_name.as_bytes().starts_with(b"__") {
                        let item = cursor.word()?;
                        kind = if section_name.as_bytes() == b"__TEXT" {
                            if item.as_bytes() == b"__text" {
                                SectionKind::Text
                            } else {
                                SectionKind::Rodata
                            }
                        } else if item.as_bytes() == b"__bss" {
                            SectionKind::Bss
                        } else {
                            SectionKind::Data
                        };
                        section_name = ByteString::from_bytes(match item.as_bytes() {
                            b"__text" => b".text",
                            b"__const" => b".rodata",
                            b"__data" => b".data",
                            b"__bss" => b".bss",
                            item => item,
                        })
                        .map_err(Error::from)?;
                        if cursor.take(b',') {
                            return Err(cursor
                                .fail_literal(b"Mach-O section attributes are not implemented yet")
                                .into());
                        }
                    } else {
                        let flags = cursor.quoted()?;
                        let flags = flags.as_bytes();
                        if flags.iter().any(|c| !b"awxMS".contains(c)) {
                            return Err(cursor
                                .fail_literal(b"module section flags are not implemented")
                                .into());
                        }
                        kind = if flags.contains(&b'x') {
                            SectionKind::Text
                        } else if flags.contains(&b'w') {
                            SectionKind::Data
                        } else if flags.contains(&b'a') {
                            SectionKind::Rodata
                        } else {
                            SectionKind::Metadata
                        };
                        let merge = flags.contains(&b'M');
                        merge_strings = flags.contains(&b'S');
                        if (merge_strings && !merge) || (merge && !elf) {
                            return Err(cursor
                                .fail_literal(b"mergeable section flags require ELF M or MS")
                                .into());
                        }
                        if cursor.take(b',') {
                            cursor.take(b'@');
                            cursor.take(b'%');
                            let section_type = cursor.word()?;
                            let section_type = section_type.as_bytes();
                            if section_type == b"nobits" {
                                kind = SectionKind::Bss;
                            } else if section_type == b"note" && elf && !merge {
                                note = true;
                            } else if section_type != b"progbits" {
                                return Err(cursor
                                    .fail_literal(b"unsupported module section type")
                                    .into());
                            }
                            if merge {
                                if section_type != b"progbits" || !cursor.take(b',') {
                                    return Err(cursor
                                        .fail_literal(
                                            b"mergeable section requires a progbits entry size",
                                        )
                                        .into());
                                }
                                let size = assembly_integer_expression(cursor)?;
                                if size == 0 || size > kModuleByteLimit {
                                    return Err(cursor
                                        .fail_literal(
                                            b"mergeable section entry size is out of range",
                                        )
                                        .into());
                                }
                                merge_size = size as u32;
                            }
                        } else if merge {
                            return Err(cursor
                                .fail_literal(
                                    b"mergeable section requires a section type and entry size",
                                )
                                .into());
                        }
                    }
                }
                match section_name.as_bytes() {
                    b".text" => kind = SectionKind::Text,
                    b".rodata" => kind = SectionKind::Rodata,
                    b".bss" => kind = SectionKind::Bss,
                    _ => {}
                }
                if note && kind == SectionKind::Bss {
                    return Err(cursor
                        .fail_literal(b"a note section requires file contents")
                        .into());
                }
                self.section(
                    section_name.as_bytes(),
                    kind,
                    merge_size,
                    merge_strings,
                    note,
                    inherit,
                )?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

impl ModuleAssembler<'_> {
    fn read_expression_symbol(
        out: &mut ObjectFile,
        symbols: &mut ModuleSymbols,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<ModuleValue, ModuleError> {
        cursor.space();
        let mut result = ModuleValue::default();
        if let Some(use_) = cursor.symbol_use().copied() {
            cursor.advance(use_.count);
            result.positive = use_.reference.symbol;
            result.bits = use_.reference.addend as u64;
        } else {
            let name = cursor.word()?;
            result.positive = if name.as_bytes() == b"." {
                0
            } else {
                symbols.named(out, &name)?
            };
        }
        if result.positive != 0
            && out.symbols[result.positive as usize].section == object::kAbsoluteSection
        {
            result.bits = result
                .bits
                .wrapping_add(out.symbols[result.positive as usize].value);
            result.positive = kNoId;
        }
        Ok(result)
    }
}
impl ExpressionSymbols for ModuleSymbolLookup<'_> {
    fn expression_symbol(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<ModuleValue, ModuleError> {
        ModuleAssembler::read_expression_symbol(self.1, self.0, cursor)
    }

    fn fold_difference(&mut self, value: &mut ModuleValue) -> Result<(), ModuleError> {
        let (layout, section, offset) = self.2.unwrap();
        ModuleAssembler::fold_at(self.1, layout, value, section, offset);
        Ok(())
    }
}

impl ExpressionSymbols for ModuleAssembler<'_> {
    fn expression_symbol(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<ModuleValue, ModuleError> {
        Self::read_expression_symbol(self.out_, &mut self.symbols_, cursor)
    }

    fn fold_difference(&mut self, value: &mut ModuleValue) -> Result<(), ModuleError> {
        Self::fold_at(
            self.out_,
            &self.layout_,
            value,
            self.section_,
            self.offset(),
        );
        Ok(())
    }
}

/// The size of each value that the directive `name` writes, or zero for
/// another directive. A word is four bytes on Arm, and `.inst` writes an
/// instruction by its number.
fn scalar_data_width(name: &[u8], target: Target) -> u32 {
    match name {
        b".xword" | b".dword" if is_aarch64(target) => 8,
        b".word" | b".inst" if is_aarch64(target) => 4,
        b".hword" if is_aarch64(target) => 2,
        b".quad" | b".8byte" => 8,
        b".long" | b".int" | b".4byte" => 4,
        b".short" | b".word" | b".value" | b".2byte" => 2,
        _ => u32::from(name == b".byte"),
    }
}

fn data_relocation_type(bytes: u32, relative: bool, target: Target) -> Result<u32, Error> {
    if is_aarch64(target) {
        return match bytes {
            4 => Ok(if relative { Prel32 } else { Abs32 }),
            8 => Ok(if relative { Prel64 } else { Abs64 }),
            _ => Err(BackendError::from_cstr(
                c"unsupported AArch64 assembly data relocation width",
            )?
            .into()),
        };
    }
    if relative {
        return Ok(match bytes {
            8 => object::R_X86_64_PC64,
            4 => object::R_X86_64_PC32,
            2 => object::R_X86_64_PC16,
            _ => object::R_X86_64_PC8,
        });
    }
    Ok(object::x86_absolute_relocation(bytes, false))
}
