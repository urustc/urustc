//! Translation of dev/src/wasm/assembly_writer.cpp.
use super::{
    wasm_bytes_h::Bytes,
    wasm_mir_h::{
        CatchKind, Error, Function, Immediate, Instruction, Op, Relocation, ValueType, WasmError,
        block_type, immediate_form, natural_memory_alignment, spelling, spelling_value_type,
        wide_relocation,
    },
    wasm_module_h::Signature,
    wasm_object_h::{Object, ObjectData, ObjectSymbol},
};
use crate::compat::{byte_string::ByteString, decimal, stdio, stream::DiagnosticStream, vector};
use std::io::Write;

fn quoted(value: &[u8]) -> Result<ByteString, Error> {
    let mut output = ByteString::from_bytes(b"\"")?;
    for &c in value {
        if c == b'"' || c == b'\\' {
            output.push_back(b'\\')?;
        }
        if (32..=126).contains(&c) {
            output.push_back(c)?;
        } else {
            output.push_back(b'\\')?;
            output.push_back(b'0' + (c >> 6))?;
            output.push_back(b'0' + ((c >> 3) & 7))?;
            output.push_back(b'0' + (c & 7))?;
        }
    }
    Ok(ByteString::concat(output.as_bytes(), b"\"")?)
}

fn name(symbol: &[u8]) -> Result<ByteString, Error> {
    if !symbol.is_empty()
        && symbol
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || b"_.$".contains(c))
        && !symbol[0].is_ascii_digit()
    {
        return Ok(ByteString::from_bytes(symbol)?);
    }
    quoted(symbol)
}

fn type_list(text: &mut ByteString, types: &[ValueType]) -> Result<(), Error> {
    text.push_back(b'(')?;
    for (i, &ty) in types.iter().enumerate() {
        if i != 0 {
            text.append(b", ")?;
        }
        text.append(spelling_value_type(ty))?;
    }
    text.push_back(b')')?;
    Ok(())
}

fn signature(text: &mut ByteString, ty: &Signature) -> Result<(), Error> {
    type_list(text, &ty.parameters)?;
    text.append(b" -> ")?;
    type_list(text, &ty.results)
}

fn reference(object: &Object, relocation: &Relocation) -> Result<ByteString, Error> {
    let mut result = name(object.symbols[relocation.index as usize].name.as_bytes())?;
    if relocation.addend > 0 {
        result.push_back(b'+')?;
    }
    if relocation.addend != 0 {
        result.append(decimal::signed(relocation.addend)?.as_bytes())?;
    }
    Ok(result)
}

fn floating(bits: u64, single: bool) -> Result<ByteString, Error> {
    let precision = if single { 23 } else { 52 };
    let mask = (1u64 << precision) - 1;
    let maximum = if single { 255 } else { 2047 };
    let exponent = (bits >> precision) & maximum;
    let mut buffer = [0; 64];
    let length = if exponent == maximum {
        let mut out = &mut buffer[..];
        if bits >> (if single { 31 } else { 63 }) != 0 {
            out.write_all(b"-").unwrap();
        }
        if bits & mask != 0 {
            write!(&mut out, "nan:0x{:x}", bits & mask).unwrap();
        } else {
            out.write_all(b"infinity").unwrap();
        }
        64 - out.len()
    } else {
        let value = if single {
            f64::from(f32::from_bits(bits as u32))
        } else {
            f64::from_bits(bits)
        };
        stdio::hexfloat(&mut buffer, value) as usize
    };
    let mut out = DiagnosticStream::new();
    out.insert(&buffer[..length]);
    Ok(out.str()?)
}

struct BodyWriter<'a> {
    function_: &'a Function,
    object_: &'a Object,
    text_: &'a mut ByteString,
    blocks_: Vec<Op>,
    next_relocation_: usize,
    first_: u32,
}

impl<'a> BodyWriter<'a> {
    fn new(function: &'a Function, object: &'a Object, text: &'a mut ByteString) -> Self {
        Self {
            function_: function,
            object_: object,
            text_: text,
            blocks_: Vec::new(),
            next_relocation_: 0,
            first_: 0,
        }
    }

    fn number(&self, i: u32) -> u64 {
        self.function_.operands[self.first_.wrapping_add(i) as usize]
    }

    fn relocation(&mut self, i: u32) -> Option<&'a Relocation> {
        if self.next_relocation_ < self.function_.relocations.len()
            && self.function_.relocations[self.next_relocation_].offset
                == self.first_.wrapping_add(i)
        {
            let result = &self.function_.relocations[self.next_relocation_];
            self.next_relocation_ += 1;
            return Some(result);
        }
        None
    }

    fn operand(&mut self, i: u32, signed_value: bool) -> Result<(), Error> {
        if let Some(fixup) = self.relocation(i) {
            self.text_
                .append(reference(self.object_, fixup)?.as_bytes())?;
        } else if signed_value {
            self.text_
                .append(decimal::signed(self.number(i) as i64)?.as_bytes())?;
        } else {
            self.text_
                .append(decimal::unsigned(self.number(i))?.as_bytes())?;
        }
        Ok(())
    }

    fn block_type(&mut self) -> Result<(), Error> {
        let ty = self.number(0) as i64;
        if ty >= 0 {
            let fixup = self.relocation(0);
            self.text_.push_back(b' ')?;
            let index = fixup.map_or(ty as u32, |fixup| fixup.index);
            signature(self.text_, &self.object_.types[index as usize])?;
        } else if ty != block_type(ValueType::Void) as i64 {
            self.text_.push_back(b' ')?;
            self.text_
                .append(spelling_value_type(ValueType((ty + 128) as u8)))?;
        }
        Ok(())
    }

    fn instruction(&mut self, inst: &Instruction) -> Result<(), Error> {
        self.first_ = inst.operands.first;
        let op = inst.op;
        let form = immediate_form(op);
        self.text_.push_back(b'\t')?;
        if op == Op::End {
            let opening = self.blocks_.pop().unwrap();
            self.text_.append(match opening {
                Op::Block => b"end_block",
                Op::If => b"end_if",
                Op::Loop => b"end_loop",
                Op::TryTable => b"end_try_table",
                _ => b"end_function",
            })?;
        } else {
            self.text_.append(spelling(op))?;
        }
        if op == Op::CallIndirect || op == Op::ReturnCallIndirect {
            let ty = self.relocation(0);
            self.text_.push_back(b' ')?;
            self.operand(1, false)?;
            self.text_.append(b", ")?;
            let index = ty.map_or_else(|| self.number(0) as usize, |ty| ty.index as usize);
            signature(self.text_, &self.object_.types[index])?;
        } else if form == Immediate::BlockType || form == Immediate::TryTable {
            vector::push(&mut self.blocks_, op)?;
            self.block_type()?;
            if form == Immediate::TryTable {
                let mut i = 2;
                while i < inst.operands.count {
                    let names: [&[u8]; 4] =
                        [b"catch ", b"catch_ref ", b"catch_all ", b"catch_all_ref "];
                    let kind = self.number(i);
                    i += 1;
                    self.text_.append(b" (")?;
                    self.text_.append(names[kind as usize])?;
                    if kind <= u64::from(CatchKind::TagRef.0) {
                        self.operand(i, false)?;
                        i += 1;
                        self.text_.push_back(b' ')?;
                    }
                    self.operand(i, false)?;
                    i += 1;
                    self.text_.push_back(b')')?;
                }
            }
        } else if form == Immediate::Memory || form == Immediate::MemoryLane {
            self.text_.push_back(b' ')?;
            self.operand(1, false)?;
            if self.number(0) != u64::from(natural_memory_alignment(op)) {
                let mut number = decimal::unsigned(self.number(0))?;
                number.insert_prefix(b":p2align=")?;
                self.text_.append(number.as_bytes())?;
            }
            if form == Immediate::MemoryLane {
                let mut number = decimal::unsigned(self.number(2))?;
                number.insert_prefix(b", ")?;
                self.text_.append(number.as_bytes())?;
            }
        } else if form == Immediate::Float32 || form == Immediate::Float64 {
            let mut number = floating(self.number(0), form == Immediate::Float32)?;
            number.insert_prefix(b" ")?;
            self.text_.append(number.as_bytes())?;
        } else if form == Immediate::Types || op == Op::RefNull {
            let ty = if form == Immediate::Types {
                self.number(0) as u8
            } else {
                (self.number(0) as i64 + 128) as u8
            };
            let mut operand = ByteString::from_bytes(b" ")?;
            operand.append(spelling_value_type(ValueType(ty)))?;
            self.text_.append(operand.as_bytes())?;
        } else {
            if form == Immediate::Table {
                self.text_.append(b" {")?;
            }
            for i in 0..inst.operands.count {
                if i != 0 {
                    self.text_.append(b", ")?;
                } else if form != Immediate::Table {
                    self.text_.push_back(b' ')?;
                }
                self.operand(i, form == Immediate::Signed)?;
            }
            if form == Immediate::Table {
                self.text_.push_back(b'}')?;
            }
        }
        self.text_.push_back(b'\n')?;
        Ok(())
    }

    fn run(&mut self) -> Result<(), Error> {
        let first = self.function_.parameter_count as usize;
        if first < self.function_.locals.len() {
            self.text_.append(b"\t.local ")?;
            for (i, &ty) in self.function_.locals[first..].iter().enumerate() {
                if i != 0 {
                    self.text_.append(b", ")?;
                }
                self.text_.append(spelling_value_type(ty))?;
            }
            self.text_.push_back(b'\n')?;
        }
        vector::push(&mut self.blocks_, Op::Nop)?;
        for inst in &self.function_.instructions {
            self.instruction(inst)?;
        }
        if self.next_relocation_ != self.function_.relocations.len() {
            return Err(WasmError::from_literal(
                b"unsupported relocation in Wasm assembly output",
            )?
            .into());
        }
        let directives = self.function_.assembly_directives.as_bytes();
        if !directives.is_empty() {
            self.text_
                .append(b"\t.section .rodata.cppgm_asm,\"\",@\n")?;
            let mut begin = 0;
            while begin < directives.len() {
                let end = begin
                    + directives[begin..]
                        .iter()
                        .position(|&byte| byte == b'\n')
                        .unwrap();
                let directive = ByteString::from_bytes(&directives[begin..end])?;
                let mut line = quoted(directive.as_bytes())?;
                line.insert_prefix(b"\t.ascii ")?;
                line.push_back(b'\n')?;
                self.text_.append(line.as_bytes())?;
                begin = end + 1;
            }
        }
        Ok(())
    }
}

fn symbol_directives(symbol: &ObjectSymbol, text: &mut ByteString) -> Result<(), Error> {
    let identity = name(symbol.name.as_bytes())?;
    if symbol.weak() {
        let mut line = ByteString::concat(b"\t.weak ", identity.as_bytes())?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
    } else if !symbol.local() && !symbol.undefined() {
        let mut line = ByteString::concat(b"\t.globl ", identity.as_bytes())?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
    }
    if symbol.flags & 4 != 0 {
        let mut line = ByteString::concat(b"\t.hidden ", identity.as_bytes())?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
    }
    if symbol.flags & 0x80 != 0 {
        let mut line = ByteString::concat(b"\t.no_dead_strip ", identity.as_bytes())?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
    }
    Ok(())
}

fn data_bytes(object: &Object, data: &ObjectData, text: &mut ByteString) -> Result<(), Error> {
    let bytes = &data.contents.bytes.data;
    let mut position = 0;
    let literal = |end: usize, position: &mut usize, text: &mut ByteString| -> Result<(), Error> {
        while *position < end {
            let length = (end - *position).min(64);
            let chunk = ByteString::from_bytes(&bytes[*position..*position + length])?;
            let mut line = quoted(chunk.as_bytes())?;
            line.insert_prefix(b"\t.ascii ")?;
            line.push_back(b'\n')?;
            text.append(line.as_bytes())?;
            *position += length;
        }
        Ok(())
    };
    for relocation in &data.contents.relocations {
        literal(relocation.offset as usize, &mut position, text)?;
        let wide = wide_relocation(relocation.kind);
        let left = ByteString::from_bytes(if wide { b"\t.int64 " } else { b"\t.int32 " })?;
        let right = reference(object, relocation)?;
        let mut line = left;
        line.append(right.as_bytes())?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
        position += if wide { 8 } else { 4 };
    }
    literal(bytes.len(), &mut position, text)
}

fn emit_data(object: &Object, text: &mut ByteString) -> Result<(), Error> {
    let mut owners = Vec::new();
    vector::resize(&mut owners, object.data.len(), None)?;
    for symbol in &object.symbols {
        if symbol.kind == 1
            && !symbol.undefined()
            && owners[symbol.index as usize].is_none()
            && symbol.offset == 0
        {
            owners[symbol.index as usize] = Some(symbol);
        }
    }
    for (i, data) in object.data.iter().enumerate() {
        let Some(symbol) = owners[i] else {
            return Err(WasmError::from_literal(
                b"Wasm assembly requires a data symbol at the start of each segment",
            )?
            .into());
        };
        let identity = name(symbol.name.as_bytes())?;
        let mut section = ByteString::from_bytes(data.name.as_bytes())?;
        if section.as_bytes().first() != Some(&b'.') {
            section.insert_prefix(b".data.")?;
        }
        let mut line = name(section.as_bytes())?;
        line.insert_prefix(b"\t.section ")?;
        line.append(b",\"\",@\n")?;
        text.append(line.as_bytes())?;
        let mut line = ByteString::concat(b"\t.type ", identity.as_bytes())?;
        line.append(b",@object\n")?;
        text.append(line.as_bytes())?;
        let mut line = decimal::unsigned(data.alignment.into())?;
        line.insert_prefix(b"\t.p2align ")?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
        let mut line = ByteString::from_bytes(identity.as_bytes())?;
        line.append(b":\n")?;
        text.append(line.as_bytes())?;
        if section.as_bytes().starts_with(b".bss")
            && data.contents.relocations.is_empty()
            && data.contents.bytes.data.iter().all(|&byte| byte == 0)
        {
            let mut line = decimal::unsigned(data.contents.bytes.data.len() as u64)?;
            line.insert_prefix(b"\t.skip ")?;
            line.push_back(b'\n')?;
            text.append(line.as_bytes())?;
        } else {
            data_bytes(object, data, text)?;
        }
        let mut line = ByteString::concat(b"\t.size ", identity.as_bytes())?;
        line.append(b", ")?;
        line.append(decimal::unsigned(symbol.size.into())?.as_bytes())?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
    }
    for symbol in &object.symbols {
        if symbol.kind == 1
            && !symbol.undefined()
            && !std::ptr::eq(symbol, owners[symbol.index as usize].unwrap())
        {
            let mut line = name(symbol.name.as_bytes())?;
            line.insert_prefix(b"\t.type ")?;
            line.append(b",@object\n")?;
            text.append(line.as_bytes())?;
            let mut line = name(symbol.name.as_bytes())?;
            line.insert_prefix(b"\t.set ")?;
            line.append(b", ")?;
            line.append(name(owners[symbol.index as usize].unwrap().name.as_bytes())?.as_bytes())?;
            text.append(line.as_bytes())?;
            if symbol.offset != 0 {
                let mut number = decimal::unsigned(symbol.offset.into())?;
                number.insert_prefix(b"+")?;
                text.append(number.as_bytes())?;
            }
            text.push_back(b'\n')?;
        }
    }
    Ok(())
}

pub fn write_assembly_body(
    function: &Function,
    object: &Object,
    output: &mut ByteString,
) -> Result<(), Error> {
    BodyWriter::new(function, object, output).run()
}

pub fn write_assembly(object: &Object, text: &mut ByteString) -> Result<(), Error> {
    text.assign(b"\t.text\n\t.tabletype __indirect_function_table, funcref\n")?;
    for global in &object.global_imports {
        let mut line = name(global.name.as_bytes())?;
        line.insert_prefix(b"\t.globaltype ")?;
        line.append(b", ")?;
        line.append(spelling_value_type(global.r#type))?;
        line.append(if global.mutable_value {
            b"\n"
        } else {
            b", immutable\n"
        })?;
        text.append(line.as_bytes())?;
    }
    for symbol in &object.symbols {
        symbol_directives(symbol, text)?;
        let identity = name(symbol.name.as_bytes())?;
        if symbol.kind == 0 {
            let function = &object.functions[symbol.index as usize];
            if function.imported && symbol.flags & 0x40 != 0 {
                let mut line = ByteString::concat(b"\t.import_module ", identity.as_bytes())?;
                line.append(b", ")?;
                line.append(name(function.module.as_bytes())?.as_bytes())?;
                line.push_back(b'\n')?;
                text.append(line.as_bytes())?;
                let mut line = ByteString::concat(b"\t.import_name ", identity.as_bytes())?;
                line.append(b", ")?;
                line.append(name(function.name.as_bytes())?.as_bytes())?;
                line.push_back(b'\n')?;
                text.append(line.as_bytes())?;
            }
            if !function.imported && function.name != symbol.name {
                let mut line = ByteString::concat(b"\t.type ", identity.as_bytes())?;
                line.append(b",@function\n")?;
                text.append(line.as_bytes())?;
                let mut line = ByteString::concat(b"\t.set ", identity.as_bytes())?;
                line.append(b", ")?;
                line.append(name(function.name.as_bytes())?.as_bytes())?;
                line.push_back(b'\n')?;
                text.append(line.as_bytes())?;
                continue;
            }
            let mut line = ByteString::concat(b"\t.functype ", identity.as_bytes())?;
            line.push_back(b' ')?;
            text.append(line.as_bytes())?;
            signature(text, &object.types[function.r#type as usize])?;
            text.push_back(b'\n')?;
        } else if symbol.kind == 4 {
            text.append(ByteString::concat(b"\t.tagtype ", identity.as_bytes())?.as_bytes())?;
            for &ty in &object.types[object.tags[symbol.index as usize].r#type as usize].parameters
            {
                let mut field = ByteString::from_bytes(b" ")?;
                field.append(spelling_value_type(ty))?;
                text.append(field.as_bytes())?;
            }
            text.push_back(b'\n')?;
        }
    }
    for entry in &object.exports {
        if entry.kind == 0 {
            let mut line = name(object.functions[entry.index as usize].name.as_bytes())?;
            line.insert_prefix(b"\t.export_name ")?;
            line.append(b", ")?;
            line.append(name(entry.name.as_bytes())?.as_bytes())?;
            line.push_back(b'\n')?;
            text.append(line.as_bytes())?;
        }
    }
    for (i, function) in object.functions.iter().enumerate() {
        if function.imported {
            continue;
        }
        let identity = name(function.name.as_bytes())?;
        let section = ByteString::concat(b".text.", function.name.as_bytes())?;
        let mut line = name(section.as_bytes())?;
        line.insert_prefix(b"\t.section ")?;
        line.append(b",\"\",@\n")?;
        text.append(line.as_bytes())?;
        let mut line = ByteString::concat(b"\t.type ", identity.as_bytes())?;
        line.append(b",@function\n")?;
        line.append(identity.as_bytes())?;
        line.append(b":\n")?;
        text.append(line.as_bytes())?;
        let mut line = ByteString::concat(b"\t.functype ", identity.as_bytes())?;
        line.push_back(b' ')?;
        text.append(line.as_bytes())?;
        signature(text, &object.types[function.r#type as usize])?;
        text.push_back(b'\n')?;
        if i >= object.assembly_bodies.len() || object.assembly_bodies[i].is_empty() {
            let message = ByteString::concat(
                b"assembly output is unavailable for generated Wasm function: ",
                function.name.as_bytes(),
            )?;
            return Err(WasmError::new(&message)?.into());
        }
        text.append(object.assembly_bodies[i].as_bytes())?;
    }
    emit_data(object, text)?;
    for &(priority, symbol) in &object.initializers {
        let mut line = decimal::unsigned(priority.into())?;
        line.insert_prefix(b"\t.section .init_array.")?;
        line.append(b",\"\",@\n")?;
        text.append(line.as_bytes())?;
        let mut line = ByteString::from_bytes(if object.wide_addresses {
            b"\t.int64 "
        } else {
            b"\t.int32 "
        })?;
        line.append(name(object.symbols[symbol as usize].name.as_bytes())?.as_bytes())?;
        line.push_back(b'\n')?;
        text.append(line.as_bytes())?;
    }
    text.append(b"\t.section .custom_section.target_features,\"\",@\n")?;
    let mut features = Bytes::default();
    features.unsigned_leb(object.features.len() as u64)?;
    for (prefix, feature) in &object.features {
        features.byte(*prefix)?;
        features.string(feature.as_bytes())?;
    }
    let features = ByteString::from_bytes(&features.data)?;
    let mut line = quoted(features.as_bytes())?;
    line.insert_prefix(b"\t.ascii ")?;
    line.push_back(b'\n')?;
    text.append(line.as_bytes())?;
    Ok(())
}
